//! Editable equipment sets: the types of items that the jobs of each set can wear.
//! `equipment_set` in `data/jobs.json` names the set of a job. Format: docs/asset_pack.md.
use super::conditional_property_masks::{Masks, SOURCE_OFFSET};
use super::item_assets::TYPES;
use super::record_assets::changed_runs;
use super::sprite_assets::attack_actions;
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-equipment-1";
/// Where the record of a job has its set.
pub const JOB_SET: usize = 0x2d;
/// Set 0 is for those who wear nothing, such as monsters.
pub const LAST_SET: usize = 34;
/// The game gives ribbons to viera, whatever their job, and does not let anybody wear consumables.
const BY_RACE: &str = "ribbon";
const NOT_WORN: &str = "consumable";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Set {
    /// English names of the jobs that have it, for reading only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whether these jobs can wear each type of item.
    pub types: BTreeMap<String, bool>,
}
/// Content of the file. What is absent keeps its original value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Equipment {
    pub sets: BTreeMap<String, Set>,
}

fn worn() -> impl Iterator<Item = (usize, &'static str)> {
    TYPES.into_iter().enumerate().filter(|(_, name)| ![BY_RACE, NOT_WORN].contains(name))
}

/// Weapon attack action numbers for the effective equipment set.
pub fn required_weapon_actions(masks: &Masks, edits: &Equipment, set: usize) -> Vec<String> {
    let Some(word) = masks.words.get(set).filter(|_| set != 0) else { return Vec::new() };
    let edited = edits.sets.get(&format!("{set:02}"));
    worn().filter(|(bit, name)| edited.and_then(|set| set.types.get(*name)).copied().unwrap_or(word >> bit & 1 != 0))
        .flat_map(|(_, name)| attack_actions(name)).collect()
}

pub fn export(masks: &Masks, jobs: impl Fn(usize) -> String) -> Result<Equipment, String> {
    masks.validate()?;
    let set = |at: usize| {
        let types = worn().map(|(bit, name)| (name.to_string(), masks.words[at] >> bit & 1 != 0));
        (format!("{at:02}"), Set { name: Some(jobs(at)), types: types.collect() })
    };
    Ok(Equipment { sets: (1..=LAST_SET).map(set).collect() })
}

pub fn build(masks: &Masks, edits: &Equipment) -> Result<Vec<Segment>, Vec<String>> {
    let old = masks.source_bytes().map_err(|e| vec![e])?;
    let mut words = masks.words.clone();
    let mut errors = Vec::new();
    for (key, set) in &edits.sets {
        let Some(at) = key.parse().ok().filter(|at| (1..=LAST_SET).contains(at) && format!("{at:02}") == *key) else {
            errors.push(format!("data/equipment.json: there is no set {key:?}; sets go from 01 to {LAST_SET}"));
            continue;
        };
        for (name, can) in &set.types {
            match worn().find(|(_, known)| known == name) {
                Some((bit, _)) => words[at] = words[at] & !(1 << bit) | u32::from(*can) << bit,
                None if name == BY_RACE => errors.push(format!("data/equipment.json {key}: ribbons are for viera, whatever the job")),
                None => {
                    let known: Vec<_> = worn().map(|(_, name)| name).collect();
                    errors.push(format!("data/equipment.json {key}: there is no type {name:?}; choose from {}", known.join(", ")));
                }
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let new: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    Ok(changed_runs(SOURCE_OFFSET, &old, &new))
}

/// Who could hold something: an equipment set, and the sprite that has to show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wearer {
    pub name: String,
    pub set: usize,
    pub sprite: usize,
}

/// Weapons that a mod allows to a unit whose sprite has no pictures for attacking with them: it
/// would not be seen while it attacks. `before` and `after` describe the same wearers. What the
/// original has wrong already is left alone.
pub fn unseen(masks: &Masks, edits: &Equipment, before: &[Wearer], after: &[Wearer], original: impl Fn(usize) -> Vec<String>, edited: impl Fn(usize) -> Vec<String>) -> Vec<String> {
    let lacking = |wearer: &Wearer, edits: Option<&Equipment>, actions: &[String]| -> Vec<(&'static str, Vec<String>)> {
        let Some(word) = masks.words.get(wearer.set).filter(|_| wearer.set != 0) else { return Vec::new() };
        let set = edits.and_then(|edits| edits.sets.get(&format!("{:02}", wearer.set)));
        worn()
            .filter(|(bit, name)| set.and_then(|set| set.types.get(*name)).copied().unwrap_or(word >> bit & 1 != 0))
            .map(|(_, name)| (name, attack_actions(name).into_iter().filter(|action| !actions.contains(action)).collect::<Vec<_>>()))
            .filter(|(_, missing)| !missing.is_empty())
            .collect()
    };
    let mut found = Vec::new();
    for (old, new) in before.iter().zip(after) {
        let known = lacking(old, None, &original(old.sprite));
        for (kind, missing) in lacking(new, Some(edits), &edited(new.sprite)) {
            if new.sprite == old.sprite && known.iter().any(|(other, _)| *other == kind) {
                continue;
            }
            found.push(format!(
                "{} can hold a {kind}, but data/animations/{:04}.json has no action {}: the unit would not be seen while it attacks",
                new.name,
                new.sprite,
                missing.join(", ")
            ));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn masks() -> Masks {
        Masks { source_offset: SOURCE_OFFSET, words: vec![0b101; 35] }
    }
    fn build(sets: serde_json::Value) -> Result<Vec<Segment>, String> {
        super::build(&masks(), &serde_json::from_value(json!({ "sets": sets })).unwrap()).map_err(|errors| errors.join("\n"))
    }

    #[test]
    fn a_type_changes_one_bit() {
        let export = export(&masks(), |set| format!("jobs of {set}")).unwrap();
        let first = &export.sets["01"];
        assert_eq!((export.sets.len(), first.types.len(), first.name.as_deref()), (34, 28, Some("jobs of 1")));
        assert_eq!((first.types["sword"], first.types["blade"], first.types["saber"]), (true, false, true));
        assert_eq!(super::build(&masks(), &export).unwrap(), []);
        let segments = build(json!({"34": {"types": {"sword": false, "blade": true, "accessory": true}}})).unwrap();
        assert_eq!(segments, [
            Segment { offset: SOURCE_OFFSET + 136, bytes: vec![0b110] },
            Segment { offset: SOURCE_OFFSET + 139, bytes: vec![0x10] },
        ]);
    }
    #[test]
    fn weapons_without_pictures_are_named() {
        let wearer = |set, sprite| Wearer { name: "Soldier".into(), set, sprite };
        let edits = |types| serde_json::from_value::<Equipment>(json!({"sets": {"01": {"types": types}}})).unwrap();
        // The sprites know how to attack with swords; sprite 7 not even with those.
        let has = |sprite: usize| if sprite == 7 { vec![] } else { ["20", "21", "22"].map(String::from).to_vec() };
        let find = |types, before: Wearer, after: Wearer| unseen(&masks(), &edits(types), &[before], &[after], has, has);
        assert_eq!(find(json!({"knife": true, "shield": true}), wearer(1, 0), wearer(1, 0)), [""; 0]);
        let gun = find(json!({"gun": true}), wearer(1, 0), wearer(1, 0));
        assert_eq!(gun, ["Soldier can hold a gun, but data/animations/0000.json has no action 28: the unit would not be seen while it attacks"]);
        assert!(find(json!({"spear": true}), wearer(1, 0), wearer(1, 0))[0].contains("no action 23, 24, 25"));
        // Another sprite, and a set that the edits leave alone.
        assert_eq!(find(json!({}), wearer(1, 0), wearer(1, 7)).len(), 2);
        assert_eq!(find(json!({"gun": true}), wearer(2, 0), wearer(2, 0)), [""; 0]);
        // The original lacks it too, or nothing can be worn.
        assert_eq!(find(json!({}), wearer(1, 7), wearer(1, 7)), [""; 0]);
        assert_eq!(find(json!({}), wearer(0, 7), wearer(0, 7)), [""; 0]);
        // A mod that adds the pictures as well.
        let more = |_| vec!["20".to_string(), "21".into(), "22".into(), "28".into()];
        assert_eq!(unseen(&masks(), &edits(json!({"gun": true})), &[wearer(1, 0)], &[wearer(1, 0)], has, more), [""; 0]);
    }
    #[test]
    fn impossible_sets_are_reported() {
        for (edit, expected) in [
            (json!({"00": {}}), "from 01 to 34"),
            (json!({"35": {}}), "from 01 to 34"),
            (json!({"1": {}}), "from 01 to 34"),
            (json!({"01": {"types": {"ribbon": true}}}), "for viera"),
            (json!({"01": {"types": {"consumable": true}}}), "there is no type"),
        ] {
            let error = build(edit).unwrap_err();
            assert!(error.contains(expected), "{expected} not in:\n{error}");
        }
    }
}
