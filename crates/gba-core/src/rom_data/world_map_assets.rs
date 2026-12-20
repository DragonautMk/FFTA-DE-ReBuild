//! Editable world map: the kind of each region, the treasures that regions placed side by side bring,
//! and how often other clans appear. Format and rules: docs/asset_pack.md.
use super::new_item_assets;
use super::palette_assets::Palette;
use super::record_assets::changed_runs;
use super::selection_byte_tables::{self as clans, ByteTables};
use super::world_map_route_assets::{Places as Positions, Roads};
use crate::asset_pack::{Extension, Segment};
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

/// Regions that the game puts on the map by itself: Bervenia Palace, Cyril, Giza Plains and Ambervale.
const FIXED_REGIONS: [usize; 4] = [1, 2, 8, 30];
/// Places where it puts them.
const FIXED_PLACES: [u8; 4] = [28, 18, 20, 9];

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
    /// Place on the map, from 1 to 30, where the region goes by itself; 0 lets the player choose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<u8>,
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
    /// Where the 30 places are.
    pub places: Positions,
    pub roads: Roads,
    /// Colors of the pictures of the map.
    pub palettes: BTreeMap<String, Palette>,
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
fn number(key: &str, last: usize) -> Option<usize> {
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
                place: (!FIXED_REGIONS.contains(&(at + 1))).then_some(0),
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
            ..WorldMap::default()
        })
    }

    pub fn build(
        &self,
        edits: &WorldMap,
        name: impl Fn(usize) -> Result<String, String>,
        out: &mut Extension,
    ) -> Result<Vec<Segment>, Vec<String>> {
        let (mut kinds, mut banks, mut clans) = (self.kinds.clone(), self.banks.clone(), self.clans.clone());
        let mut places = [0; REGIONS + 1];
        let mut errors = Vec::new();
        for (key, edit) in &edits.regions {
            let Some(at) = number(key, REGIONS) else {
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
            match edit.place {
                None | Some(0) => {}
                Some(_) if FIXED_REGIONS.contains(&(at + 1)) => {
                    errors.push(format!("regions {key}: the game puts this region on the map by itself, so it has no place"));
                }
                Some(place) if usize::from(place) > REGIONS => errors.push(format!("regions {key}: place must be a number from 0 to {REGIONS}")),
                Some(place) if FIXED_PLACES.contains(&place) => {
                    errors.push(format!("regions {key}: place {place} belongs to a region that the game puts there by itself"));
                }
                Some(place) => match places.iter().position(|other| *other == place) {
                    Some(other) => errors.push(format!("regions {key}: region {other:02} already has place {place}")),
                    None => places[at + 1] = place,
                },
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
                    Some(&at) if new_item_assets::can_be_given((*item).into()) && (*item != 0 || self.banks[at..at + 2] == [0, 0]) => {
                        banks[at..at + 2].copy_from_slice(&item.to_le_bytes());
                    }
                    Some(_) => errors.push(format!("{section} {key}: must be an item from 1 to {LAST_ITEM}")),
                    None => errors.push(format!("{section} has no {key:?}; choose from {}", places.keys().cloned().collect::<Vec<_>>().join(", "))),
                }
            }
        }
        let mut segments = Vec::new();
        if places.iter().any(|place| *place != 0) {
            if let Err(error) = put_by_itself(&places, &mut segments, out) {
                errors.push(error);
            }
        }
        if !errors.is_empty() {
            return Err(errors.into_iter().map(|error| format!("data/world_map.json {error}")).collect());
        }
        let parts = [(KINDS_SOURCE, &self.kinds, &kinds), (BANKS_SOURCE, &self.banks, &banks), (clans::SOURCE, &self.clans, &clans)];
        segments.extend(parts.into_iter().flat_map(|(source, old, new)| changed_runs(source, old, new)));
        Ok(segments)
    }
}

const GUEST_ROM: u32 = 0x0800_0000;
/// Entry of the table at 080363C4 for window 19, which shows a new region and waits until the player
/// puts it on the map (0803F358). The original code reads the address as data.
const WINDOW_WORD: u32 = 0x3_6408;
const WINDOW: u32 = 0x0803_643c;
/// Offsets inside the routine below.
const WORDS: usize = 0x78;
const PLACES: usize = 0x90;

/// Runs before the window, every frame. Once it waits for a place, and if the place of the region is
/// free, the routine brings the cursor there. When the map has stopped, it closes the window as A does,
/// and the original code goes on. If another region is there, the player chooses as usual.
const ROUTINE: [u16; WORDS / 2] = [
    0x481d, // ldr r0, =pointer to the state of the map
    0x6800, // ldr r0, [r0]
    0x491d, // ldr r1, =0a53, the step of the window
    0x5c41, // ldrb r1, [r0, r1]
    0x2903, // cmp r1, #3: it waits for a place
    0xd001, // beq go
    0x29fd, // cmp r1, #253: it closes, or has closed
    0xd330, // blo done
    // go
    0xb470, // push {r4, r5, r6}
    0x000e, // mov r6, r1
    0x6844, // ldr r4, [r0, #4]: the cursor and the map on screen
    0x218c, // mov r1, #140
    0x5c61, // ldrb r1, [r4, r1]: the new region, 0 after it has gone to its place
    0x0649, // lsl r1, #25
    0x0e49, // lsr r1, #25
    0x4a18, // ldr r2, =places
    0x5c55, // ldrb r5, [r2, r1]
    0x2d00, // cmp r5, #0
    0xd024, // beq end
    0x6801, // ldr r1, [r0]
    0x0028, // mov r0, r5
    0x4a16, // ldr r2, =which region is at a place
    0xf000, 0xf823, // bl call
    0x2800, // cmp r0, #0
    0xd11d, // bne end
    0x4810, // ldr r0, =pointer to the state of the map
    0x6800, // ldr r0, [r0]
    0x4913, // ldr r1, =067c, the table of places
    0x5841, // ldr r1, [r0, r1]
    0x1e6a, // sub r2, r5, #1
    0x2314, // mov r3, #20
    0x435a, // mul r2, r3
    0x1889, // add r1, r1, r2
    0x780a, // ldrb r2, [r1]
    0x00d2, // lsl r2, #3
    0x3208, // add r2, #8
    0x80e2, // strh r2, [r4, #6]
    0x784a, // ldrb r2, [r1, #1]
    0x00d2, // lsl r2, #3
    0x3208, // add r2, #8
    0x8122, // strh r2, [r4, #8]
    0x2e03, // cmp r6, #3
    0xd10b, // bne end
    0x7821, // ldrb r1, [r4]
    0x0849, // lsr r1, #1: the cursor already holds the region
    0xd308, // bcc end
    0x7ea1, // ldrb r1, [r4, #26]: the place under the cursor
    0x42a9, // cmp r1, r5
    0xd105, // bne end
    0x7c61, // ldrb r1, [r4, #17]: the map still has to scroll
    0x2900, // cmp r1, #0
    0xd102, // bne end
    0x4904, // ldr r1, =0a53
    0x22fd, // mov r2, #253
    0x5442, // strb r2, [r0, r1]
    0xbc70, // end: pop {r4, r5, r6}
    0x4806, // done: ldr r0, =WINDOW
    0x4700, // bx r0
    0x4710, // call: bx r2
];

fn put_by_itself(places: &[u8; REGIONS + 1], segments: &mut Vec<Segment>, out: &mut Extension) -> Result<(), String> {
    let mut bytes: Vec<u8> = ROUTINE.iter().flat_map(|code| code.to_le_bytes()).collect();
    bytes.resize(PLACES, 0);
    bytes.extend(places);
    let first = segments.len();
    let start = GUEST_ROM + out.add(segments, bytes)?;
    // Odd addresses are Thumb code.
    let words = [0x0300_2810, 0x0a53, start + PLACES as u32, 0x0803_784d, 0x067c, WINDOW + 1];
    let words: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    segments[first].bytes[WORDS..WORDS + words.len()].copy_from_slice(&words);
    segments.push(Segment { offset: WINDOW_WORD, bytes: start.to_le_bytes().to_vec() });
    Ok(())
}

#[cfg(test)]
#[path = "world_map_assets_tests.rs"]
mod tests;
