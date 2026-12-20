//! Editable lists of the random items that missions give: `random_1` to `random_7` and
//! `random_mythril` of `data/missions.json`, what clans on the map leave and what units of the
//! computer throw. Format: docs/asset_pack.md.
use super::new_item_assets::{self, DRAW_LAST as LAST_WORDS, DRAW_TABLES as RECORD_WORDS};
use super::record_assets::changed_runs;
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-random-items-1";
/// 080D3704 draws one of the places when it offers the mission. 080D6A88 draws from the lists of
/// thrown items, one for every five levels of who throws.
pub const SOURCE: u32 = 0x6e_900c;
const LISTS: [&str; 18] = [
    "random_1", "random_2", "random_3", "random_4", "random_5", "random_6", "random_7", "random_mythril",
    "thrown_from_level_01", "thrown_from_level_05", "thrown_from_level_10", "thrown_from_level_15", "thrown_from_level_20",
    "thrown_from_level_25", "thrown_from_level_30", "thrown_from_level_35", "thrown_from_level_40", "thrown_from_level_45",
];
const PLACES: usize = 20;
const LAST_ITEM: u16 = 375;

/// 080D5C34 draws the item of a battle without a mission: any item whose record has one of the
/// marks of the moment, the same that shops use. `RECORD_WORDS` have the address of the records.
#[cfg(test)]
const RECORDS: u32 = 0x086e_0bd0;
const RECORD_BYTES: usize = 32;
const MARKS: usize = 12;
/// The mark that counts at every moment.
const ALWAYS: u8 = 0x80;
const GUEST_ROM: u32 = 0x0800_0000;

/// Content of the file: the item in each place, from `01`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RandomItems {
    pub lists: BTreeMap<String, BTreeMap<String, u16>>,
    /// What a battle with a clan of the map can leave, each as likely. Absent: what shops could sell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clan_battles: Option<Vec<u16>>,
}

/// Original places of all the lists.
pub struct Table(Vec<u8>);

impl Table {
    pub fn new(bytes: &[u8]) -> Result<Self, String> {
        let bytes = bytes.get(..LISTS.len() * PLACES * 2);
        Ok(Self(bytes.ok_or("The dataset has no random items; extract the European ROM again")?.to_vec()))
    }
    pub fn export(&self) -> RandomItems {
        let list = |(name, places): (&&str, &[u8])| {
            let items = places.chunks(2).enumerate();
            (name.to_string(), items.map(|(at, item)| (format!("{:02}", at + 1), u16::from_le_bytes([item[0], item[1]]))).collect())
        };
        RandomItems { lists: LISTS.iter().zip(self.0.chunks(PLACES * 2)).map(list).collect(), clan_battles: None }
    }
    pub fn build(&self, edits: &RandomItems, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let mut new = self.0.clone();
        let mut errors = Vec::new();
        for (name, places) in &edits.lists {
            let Some(list) = LISTS.iter().position(|list| list == name) else {
                errors.push(format!("data/random_items.json: there is no list {name:?}; choose from {}", LISTS.join(", ")));
                continue;
            };
            for (key, item) in places {
                let place = key.parse().ok().filter(|n| (1..=PLACES).contains(n) && format!("{n:02}") == *key);
                match place {
                    None => errors.push(format!("data/random_items.json {name} {key}: a list has places 01 to {PLACES}")),
                    Some(_) if !possible(*item) => {
                        errors.push(format!("data/random_items.json {name} {key}: must be an item from 1 to {LAST_ITEM}"));
                    }
                    Some(place) => new[(list * PLACES + place - 1) * 2..][..2].copy_from_slice(&item.to_le_bytes()),
                }
            }
        }
        let mut segments = changed_runs(SOURCE, &self.0, &new);
        if let Some(items) = &edits.clan_battles {
            if let Err(error) = clan_battles(items, &mut segments, out) {
                errors.push(format!("data/random_items.json clan_battles: {error}"));
            }
        }
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }
}

/// An original item, or a number for new ones.
fn possible(item: u16) -> bool {
    (1..=LAST_ITEM).contains(&item) || new_item_assets::NUMBERS.contains(&item.into())
}

/// Give the draw records of its own, so that shops keep theirs. Only the marks in them are read.
fn clan_battles(items: &[u16], segments: &mut Vec<Segment>, out: &mut Extension) -> Result<(), String> {
    let last = items.iter().copied().max().unwrap_or(0).max(LAST_ITEM);
    let mut records = vec![0; (usize::from(last) + 1) * RECORD_BYTES];
    for item in items {
        if !possible(*item) {
            return Err(format!("{item} must be an item from 1 to {LAST_ITEM}"));
        }
        records[usize::from(*item) * RECORD_BYTES + MARKS] = ALWAYS;
    }
    let start = GUEST_ROM + out.add(segments, records)?;
    segments.extend(RECORD_WORDS.map(|offset| Segment { offset, bytes: start.to_le_bytes().to_vec() }));
    if last > LAST_ITEM {
        segments.extend(LAST_WORDS.map(|offset| new_item_assets::word(offset, last.into())));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn table() -> Table {
        Table::new(&[7, 0].repeat(360)).unwrap()
    }
    fn build(lists: serde_json::Value) -> Result<Vec<Segment>, String> {
        table().build(&serde_json::from_value(json!({ "lists": lists })).unwrap(), &mut Extension::default()).map_err(|errors| errors.join("\n"))
    }

    #[test]
    fn a_place_holds_an_item() {
        let export = table().export();
        assert_eq!((export.lists.len(), export.lists["random_mythril"].len()), (18, 20));
        assert_eq!(table().build(&export, &mut Extension::default()).unwrap(), []);
        let segments = build(json!({"random_1": {"20": 8}, "random_mythril": {"01": 375}, "thrown_from_level_45": {"20": 8}})).unwrap();
        assert_eq!(segments, [
            Segment { offset: SOURCE + 38, bytes: vec![8] },
            Segment { offset: SOURCE + 280, bytes: vec![0x77, 1] },
            Segment { offset: SOURCE + 718, bytes: vec![8] },
        ]);
    }
    #[test]
    fn impossible_places_are_reported() {
        for (edit, expected) in [
            (json!({"random_8": {}}), "there is no list"),
            (json!({"random_1": {"21": 1}}), "places 01 to 20"),
            (json!({"random_1": {"01": 0}}), "from 1 to 375"),
            (json!({"random_1": {"01": 376}}), "from 1 to 375"),
        ] {
            let error = build(edit).unwrap_err();
            assert!(error.contains(expected), "{expected} not in:\n{error}");
        }
    }
    #[test]
    fn clans_leave_only_the_items_of_their_list() {
        let build = |items: &[u16]| table().build(&RandomItems { clan_battles: Some(items.to_vec()), ..Default::default() }, &mut Extension::default());
        let segments = build(&[9, 375]).unwrap();
        let [records, first, second] = &segments[..] else { panic!("{segments:?}") };
        let marked: Vec<_> = records.bytes.chunks(RECORD_BYTES).enumerate().filter(|(_, record)| record[MARKS] != 0).map(|(item, _)| item).collect();
        assert_eq!(marked, [9, 375]);
        assert_eq!((first.offset, second.offset), (RECORD_WORDS[0], RECORD_WORDS[1]));
        assert_eq!((&first.bytes, &second.bytes), (&0x0900_0000u32.to_le_bytes().to_vec(), &first.bytes));
        let segments = build(&[9, 601]).unwrap();
        assert_eq!(segments[0].bytes[601 * RECORD_BYTES + MARKS], ALWAYS);
        assert_eq!(segments[3..], LAST_WORDS.map(|at| new_item_assets::word(at, 601)));
        assert!(build(&[0]).is_err() && build(&[376]).is_err());
    }
    #[test]
    #[ignore = "requires FFTA_STATE_TEST_ROM"]
    fn the_original_draw_reads_the_item_records() {
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let words = [RECORD_WORDS[0], RECORD_WORDS[1], 0xd_5c7c, 0xd_5cc4];
        let words = words.map(|at| u32::from_le_bytes(rom[at as usize..at as usize + 4].try_into().unwrap()));
        assert_eq!(words, [RECORDS, RECORDS, LAST_ITEM.into(), LAST_ITEM.into()]);
    }
}
