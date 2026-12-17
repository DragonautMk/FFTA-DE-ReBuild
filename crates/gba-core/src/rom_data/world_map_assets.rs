//! Editable world map: the kind of each region, the treasures that regions placed side by side bring,
//! and how often other clans appear. Format and rules: docs/asset_pack.md.
use super::record_assets::changed_runs;
use super::selection_byte_tables::{self as clans, ByteTables};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-world-map-1";
/// Entry of `strings/names` with the name of region 1.
const FIRST_NAME: usize = 718;
/// Kinds from 1, as the table of regions has them.
pub(super) const KINDS: [&str; 8] = ["plains", "forest", "desert", "water", "mountain", "cave", "town", "jagd"];
pub const KINDS_SOURCE: u32 = 0x39_59a4;
const REGIONS: usize = 30;
/// Span of the dataset with the tables of treasures.
pub const BANKS_SOURCE: u32 = 0x39_576c;
/// Kind, 0 and item. The second number is how many of the regions around must be of that kind.
const ALIKE: [(u32, usize); 3] = [(0x39_58bc, 5), (0x39_58d0, 6), (0x39_58e8, 8)];
/// Two kinds and item.
const PAIRS: (u32, usize) = (0x39_5908, 28);
const OTHERS: (u32, usize) = (0x39_5978, 21);
/// Items, then mission items.
const LAST_ITEM: u16 = 502;
/// Other clans on the map at once, beyond which none appears.
const MOST_CLANS: usize = clans::THRESHOLD_COUNT;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Region {
    /// English name, for reading only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Decides the treasures of the regions around it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Share of the clans that appear here, against the other regions on the map.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clan_weight: Option<u8>,
}
/// Content of the file. What is absent keeps its original value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct WorldMap {
    pub regions: BTreeMap<String, Region>,
    /// Percentage, by the number of clans already on the map.
    pub clan_chances: BTreeMap<String, u8>,
    /// Item for a place with four, three or two regions of one kind around it.
    pub four_alike: BTreeMap<String, u16>,
    pub three_alike: BTreeMap<String, u16>,
    pub two_alike: BTreeMap<String, u16>,
    /// Item for two regions of one kind and two of another.
    pub two_and_two: BTreeMap<String, u16>,
    /// The game draws one of these for any other case.
    pub other_treasures: BTreeMap<String, u16>,
}

/// Original bytes of the tables.
pub struct Tables {
    kinds: Vec<u8>,
    banks: Vec<u8>,
    clans: Vec<u8>,
}

fn kind_name(kind: u8) -> Result<&'static str, String> {
    let name = KINDS.get(usize::from(kind).wrapping_sub(1));
    name.copied().ok_or_else(|| format!("unknown kind of region {kind}"))
}
/// A number from 1 written with two digits.
fn place(key: &str, last: usize) -> Option<usize> {
    key.parse().ok().filter(|n| (1..=last).contains(n) && format!("{n:02}") == key).map(|n: usize| n - 1)
}

/// Where the item of each key of a section is, from the start of the span.
type Places = BTreeMap<String, usize>;

impl Tables {
    pub fn new(kinds: Vec<u8>, banks: &[u8], weights: &ByteTables) -> Result<Self, String> {
        let end = (OTHERS.0 - BANKS_SOURCE) as usize + OTHERS.1 * 2;
        if kinds.len() != REGIONS * 4 || banks.len() < end {
            return Err("The dataset has other tables of regions; extract the European ROM again".into());
        }
        Ok(Self { kinds, banks: banks[..end].to_vec(), clans: weights.source_bytes() })
    }
    fn rows(&self, (source, count): (u32, usize), name: impl Fn(&[u8]) -> Result<String, String>) -> Result<Places, String> {
        let start = (source - BANKS_SOURCE) as usize;
        (0..count).map(|row| start + row * 4).map(|at| Ok((name(&self.banks[at..at + 2])?, at + 2))).collect()
    }
    /// The sections with items, in the order of the file.
    fn sections(&self) -> Result<[(&'static str, Places); 5], String> {
        let alike = |table| self.rows(table, |kinds| Ok(kind_name(kinds[0])?.into()));
        let others = (OTHERS.0 - BANKS_SOURCE) as usize;
        Ok([
            ("four_alike", alike(ALIKE[0])?),
            ("three_alike", alike(ALIKE[1])?),
            ("two_alike", alike(ALIKE[2])?),
            ("two_and_two", self.rows(PAIRS, |kinds| Ok(format!("{}_{}", kind_name(kinds[0])?, kind_name(kinds[1])?)))?),
            ("other_treasures", (0..OTHERS.1).map(|at| (format!("{:02}", at + 1), others + at * 2)).collect()),
        ])
    }

    pub fn export(&self, name: impl Fn(usize) -> Result<String, String>) -> Result<WorldMap, String> {
        let region = |at: usize| {
            let region = Region {
                name: Some(name(FIRST_NAME + at)?),
                kind: Some(kind_name(self.kinds[at * 4])?.into()),
                clan_weight: Some(self.clans[MOST_CLANS + at]),
            };
            Ok::<_, String>((format!("{:02}", at + 1), region))
        };
        let items = self.sections()?.map(|(_, places)| {
            let item = |at: usize| u16::from_le_bytes([self.banks[at], self.banks[at + 1]]);
            places.into_iter().map(|(key, at)| (key, item(at))).collect()
        });
        let [four_alike, three_alike, two_alike, two_and_two, other_treasures] = items;
        Ok(WorldMap {
            regions: (0..REGIONS).map(region).collect::<Result<_, _>>()?,
            clan_chances: self.clans[..MOST_CLANS].iter().enumerate().map(|(count, chance)| (count.to_string(), *chance)).collect(),
            four_alike,
            three_alike,
            two_alike,
            two_and_two,
            other_treasures,
        })
    }

    pub fn build(&self, edits: &WorldMap, name: impl Fn(usize) -> Result<String, String>) -> Result<Vec<Segment>, Vec<String>> {
        let (mut kinds, mut banks, mut clans) = (self.kinds.clone(), self.banks.clone(), self.clans.clone());
        let mut errors = Vec::new();
        for (key, edit) in &edits.regions {
            let Some(at) = place(key, REGIONS) else {
                errors.push(format!("there is no region {key:?}; regions go from 01 to {REGIONS}"));
                continue;
            };
            if edit.name.as_ref().is_some_and(|label| name(FIRST_NAME + at).as_ref() != Ok(label)) {
                errors.push(format!("regions {key}: name is only a label; the name is in strings/names"));
            }
            match edit.kind.as_ref().map(|kind| KINDS.iter().position(|known| known == kind)) {
                Some(Some(kind)) => kinds[at * 4] = kind as u8 + 1,
                Some(None) => errors.push(format!("regions {key}: kind must be one of {}", KINDS.join(", "))),
                None => {}
            }
            match edit.clan_weight {
                Some(weight) if weight > 100 => errors.push(format!("regions {key}: clan_weight must be a number from 0 to 100")),
                Some(weight) => clans[MOST_CLANS + at] = weight,
                None => {}
            }
        }
        for (key, &chance) in &edits.clan_chances {
            match key.parse().ok().filter(|count: &usize| *count < MOST_CLANS && count.to_string() == *key) {
                Some(_) if chance > 100 => errors.push(format!("clan_chances {key}: must be a number from 0 to 100")),
                Some(count) => clans[count] = chance,
                None => errors.push(format!("clan_chances: {key:?} is not a number of clans from 0 to {}", MOST_CLANS - 1)),
            }
        }
        let sections = self.sections().map_err(|error| vec![error])?;
        let lists = [&edits.four_alike, &edits.three_alike, &edits.two_alike, &edits.two_and_two, &edits.other_treasures];
        for ((section, places), items) in sections.iter().zip(lists) {
            for (key, item) in items {
                match places.get(key) {
                    // The original has one 0, so an export keeps it.
                    Some(&at) if *item <= LAST_ITEM && (*item != 0 || self.banks[at..at + 2] == [0, 0]) => {
                        banks[at..at + 2].copy_from_slice(&item.to_le_bytes());
                    }
                    Some(_) => errors.push(format!("{section} {key}: must be an item from 1 to {LAST_ITEM}")),
                    None => errors.push(format!("{section} has no {key:?}; choose from {}", places.keys().cloned().collect::<Vec<_>>().join(", "))),
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors.into_iter().map(|error| format!("data/world_map.json {error}")).collect());
        }
        let parts = [(KINDS_SOURCE, &self.kinds, &kinds), (BANKS_SOURCE, &self.banks, &banks), (clans::SOURCE, &self.clans, &clans)];
        Ok(parts.into_iter().flat_map(|(source, old, new)| changed_runs(source, old, new)).collect())
    }
}

#[cfg(test)]
#[path = "world_map_assets_tests.rs"]
mod tests;
