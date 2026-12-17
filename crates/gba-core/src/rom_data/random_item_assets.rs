//! Editable lists of the random items that missions give: `random_1` to `random_7` and
//! `random_mythril` of `data/missions.json`. Format: docs/asset_pack.md.
use super::record_assets::changed_runs;
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-random-items-1";
/// 080D3704 draws one of the places when it offers the mission.
pub const SOURCE: u32 = 0x6e_900c;
const LISTS: [&str; 8] = ["random_1", "random_2", "random_3", "random_4", "random_5", "random_6", "random_7", "random_mythril"];
const PLACES: usize = 20;
const LAST_ITEM: u16 = 375;

/// Content of the file: the item in each place, from `01`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RandomItems {
    pub lists: BTreeMap<String, BTreeMap<String, u16>>,
}

/// Original places of all the lists.
pub struct Table(Vec<u8>);

impl Table {
    /// Other lists follow these.
    pub fn new(bytes: &[u8]) -> Result<Self, String> {
        let bytes = bytes.get(..LISTS.len() * PLACES * 2);
        Ok(Self(bytes.ok_or("The dataset has no random items; extract the European ROM again")?.to_vec()))
    }
    pub fn export(&self) -> RandomItems {
        let list = |(name, places): (&&str, &[u8])| {
            let items = places.chunks(2).enumerate();
            (name.to_string(), items.map(|(at, item)| (format!("{:02}", at + 1), u16::from_le_bytes([item[0], item[1]]))).collect())
        };
        RandomItems { lists: LISTS.iter().zip(self.0.chunks(PLACES * 2)).map(list).collect() }
    }
    pub fn build(&self, edits: &RandomItems) -> Result<Vec<Segment>, Vec<String>> {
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
                    Some(_) if !(1..=LAST_ITEM).contains(item) => {
                        errors.push(format!("data/random_items.json {name} {key}: must be an item from 1 to {LAST_ITEM}"));
                    }
                    Some(place) => new[(list * PLACES + place - 1) * 2..][..2].copy_from_slice(&item.to_le_bytes()),
                }
            }
        }
        if errors.is_empty() { Ok(changed_runs(SOURCE, &self.0, &new)) } else { Err(errors) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn table() -> Table {
        Table::new(&[7, 0].repeat(360)).unwrap()
    }
    fn build(lists: serde_json::Value) -> Result<Vec<Segment>, String> {
        table().build(&serde_json::from_value(json!({ "lists": lists })).unwrap()).map_err(|errors| errors.join("\n"))
    }

    #[test]
    fn a_place_holds_an_item() {
        let export = table().export();
        assert_eq!((export.lists.len(), export.lists["random_mythril"].len()), (8, 20));
        assert_eq!(table().build(&export).unwrap(), []);
        let segments = build(json!({"random_1": {"20": 8}, "random_mythril": {"01": 375}})).unwrap();
        assert_eq!(segments, [
            Segment { offset: SOURCE + 38, bytes: vec![8] },
            Segment { offset: SOURCE + 280, bytes: vec![0x77, 1] },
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
}
