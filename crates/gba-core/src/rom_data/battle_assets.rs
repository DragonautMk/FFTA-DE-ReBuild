//! Editable battles: the units that the game places in each one, and compilation of edits
//! into asset-pack segments. Format and rules: docs/asset_pack.md.
use super::ability_assets::{AbilityLists, Names, REACTION as REACTION_KIND, SUPPORT as SUPPORT_KIND};
use super::encounter_headers::{EncounterHeaders, HEADER_COUNT};
use super::encounter_unit_templates::{EncounterUnitTemplates, RECORD_BYTES, SOURCE};
use super::record_assets::{bits, byte, changed_runs, flag, Edit, Field, Fields, Kind::*, Value, LAST_JOB};
use super::metadata14;
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "ffta-battles-1";
const LAST_EQUIPMENT: u32 = 375;

const FIELDS: &[Field] = &[
    byte("character", 0x00, UpTo(94)),
    byte("job", 0x01, UpTo(LAST_JOB)),
    byte("second_job", 0x02, UpTo(LAST_JOB)),
    byte("level", 0x03, UpTo(99)),
    byte("level_variance", 0x04, UpTo(50)),
    bits("item_1", 0x08, 0, 16, UpTo(LAST_EQUIPMENT)),
    bits("item_2", 0x0a, 0, 16, UpTo(LAST_EQUIPMENT)),
    bits("item_3", 0x0c, 0, 16, UpTo(LAST_EQUIPMENT)),
    bits("item_4", 0x0e, 0, 16, UpTo(LAST_EQUIPMENT)),
    bits("item_5", 0x10, 0, 16, UpTo(LAST_EQUIPMENT)),
    // The game keeps one byte of it.
    byte("hidden_weapon", 0x12, Number(1)),
    flag("enemy", 0x2b, 7),
    flag("leader", 0x2b, 6),
    flag("guest", 0x2b, 5),
    byte("name_entry", 0x2c, UpTo(106)),
    byte("title_entry", 0x2d, Number(1)),
];
const REACTION: usize = 0x28;
const SUPPORT: usize = 0x29;
const LEARNED: std::ops::Range<usize> = 0x14..0x28;

/// One battle. Units keep their place, counted from 1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Battle<Unit> {
    /// Label: the missions that lead here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missions: Option<String>,
    #[serde(default = "BTreeMap::new")]
    pub units: BTreeMap<String, Unit>,
}
/// Battle number to its changes.
pub type BattleEdits = BTreeMap<usize, Battle<Edit>>;

pub struct Battles {
    records: Vec<u8>,
    /// First record and number of units of each battle, from battle 1.
    places: Vec<(usize, usize)>,
    people: Vec<u8>,
    missions: Vec<String>,
}

impl Battles {
    /// `people` starts at character 0. `missions` holds one label for each battle, from 0.
    pub fn new(
        units: &EncounterUnitTemplates,
        headers: &EncounterHeaders,
        people: Vec<u8>,
        missions: Vec<String>,
    ) -> Result<Self, String> {
        let mut places = Vec::new();
        for header in &headers.headers {
            let start = header.unit_templates_pointer.wrapping_sub(0x0800_0000 + SOURCE) as usize / RECORD_BYTES;
            places.push((start, header.unit_count.into()));
            if start + usize::from(header.unit_count) > units.records.len() {
                return Err(format!("battle {} has units outside the table", header.index));
            }
        }
        Ok(Self {
            records: units.records.iter().flat_map(|r| r.source_bytes()).collect(),
            places,
            people,
            missions,
        })
    }

    /// Records of a battle, which counts from 1.
    fn units(&self, battle: usize) -> Option<std::ops::Range<usize>> {
        let (start, count) = *self.places.get(battle.checked_sub(1)?)?;
        Some(start..start + count)
    }
    fn record(&self, at: usize) -> &[u8] {
        &self.records[at * RECORD_BYTES..(at + 1) * RECORD_BYTES]
    }
    /// A character keeps the race of their own base job.
    fn race(&self, lists: &AbilityLists, record: &[u8]) -> u8 {
        lists.race(match record[0] {
            0 | 1 => record[1],
            id => self.people[usize::from(id) * metadata14::RECORD_BYTES + 1],
        })
    }
    fn learned(&self, lists: &AbilityLists, record: &[u8]) -> Result<Vec<String>, String> {
        let bits = &record[LEARNED];
        let race = self.race(lists, record);
        (0..bits.len() * 8)
            .filter(|i| bits[i / 8] >> (i % 8) & 1 != 0)
            .map(|i| lists.label(race, record[1], i + 1, None))
            .collect()
    }
    fn chosen(&self, lists: &AbilityLists, record: &[u8], at: usize, kind: u8) -> Result<String, String> {
        match record[at] {
            0 => Ok("none".into()),
            row => lists.label(self.race(lists, record), record[1], row.into(), Some(kind)),
        }
    }

    pub fn export(&self, lists: &AbilityLists) -> Result<BTreeMap<String, Battle<Fields>>, String> {
        let battle = |id: usize| {
            let units = self.units(id).ok_or("no such battle")?.enumerate().map(|(i, at)| {
                let record = self.record(at);
                let mut unit = vec![("name", Value::Text(unit_name(lists, record)))];
                for field in FIELDS {
                    unit.push((field.name, field.read(record)?));
                }
                unit.push(("reaction", Value::Text(self.chosen(lists, record, REACTION, REACTION_KIND)?)));
                unit.push(("support", Value::Text(self.chosen(lists, record, SUPPORT, SUPPORT_KIND)?)));
                unit.push(("abilities", Value::List(self.learned(lists, record)?)));
                Ok((format!("{:02}", i + 1), Fields(unit)))
            });
            let units = units.collect::<Result<_, String>>()?;
            let missions = self.missions.get(id).filter(|label| !label.is_empty()).cloned();
            Ok(Battle { missions, units })
        };
        (1..=HEADER_COUNT)
            .map(|id| Ok((format!("{id:04}"), battle(id).map_err(|e: String| format!("{id:04}: {e}"))?)))
            .collect()
    }

    /// Names mean the abilities of the edited lists, or the original ones in the same place.
    pub fn build(&self, names: &Names, edits: &BattleEdits) -> Result<Vec<Segment>, Vec<String>> {
        let mut segments = Vec::new();
        let mut errors = Vec::new();
        for (&id, battle) in edits {
            let place = format!("data/battles.json battle {id:04}");
            let Some(units) = self.units(id) else {
                errors.push(format!("{place}: the game has no such battle"));
                continue;
            };
            if battle.missions.as_ref().is_some_and(|label| Some(label) != self.missions.get(id)) {
                errors.push(format!("{place}: missions is only a label; `event` in data/missions.json chooses the battle"));
            }
            for (key, unit) in &battle.units {
                let place = format!("{place} unit {key}");
                let number = key.parse::<usize>().ok().filter(|n| format!("{n:02}") == *key && (1..=units.len()).contains(n));
                let Some(number) = number else {
                    errors.push(format!("{place}: this battle has units 01 to {:02}", units.len()));
                    continue;
                };
                let at = units.start + number - 1;
                match self.edit(names, self.record(at), unit) {
                    Ok(record) => {
                        segments.extend(changed_runs(SOURCE + (at * RECORD_BYTES) as u32, self.record(at), &record))
                    }
                    Err(problems) => errors.extend(problems.into_iter().map(|e| format!("{place}: {e}"))),
                }
            }
        }
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }

    /// The changed record of one unit.
    fn edit(&self, names: &Names, original: &[u8], edit: &Edit) -> Result<Vec<u8>, Vec<String>> {
        let lists = names.original;
        let mut errors = Vec::new();
        let mut record = original.to_vec();
        for (key, value) in edit {
            match key.as_str() {
                "abilities" | "reaction" | "support" => {}
                "name" if *value == Value::Text(unit_name(lists, original)) => {}
                "name" => errors.push("name is only a label; use job, name_entry or title_entry".into()),
                "character" if *value == Value::Number(0) => {
                    errors.push("character must be 1 for an ordinary unit, or a character from 2".into())
                }
                _ => match FIELDS.iter().find(|field| field.name == key) {
                    Some(field) => match field.parse(value, &BTreeSet::new) {
                        Ok(raw) => field.set(&mut record, raw),
                        Err(error) => errors.push(format!("{key} {error}")),
                    },
                    None => errors.push(format!("unknown field {key:?}")),
                },
            }
        }
        // The three values below count rows in the list of the unit's race.
        let race = self.race(lists, &record);
        let moved = race != self.race(lists, original);
        for (key, at, kind) in [("reaction", REACTION, REACTION_KIND), ("support", SUPPORT, SUPPORT_KIND)] {
            match edit.get(key) {
                Some(value) if self.chosen(lists, original, at, kind).is_ok_and(|old| Value::Text(old) == *value) && !moved => {}
                Some(Value::Text(name)) if name == "none" => record[at] = 0,
                Some(Value::Text(name)) => match names.row(race, record[1], name, Some(kind)) {
                    Some(row) => record[at] = row as u8,
                    None => errors.push(format!("{key} {name:?} is not a {key} ability of this unit's race")),
                },
                Some(_) => errors.push(format!("{key} must be an ability name or \"none\"")),
                None if moved && original[at] != 0 => {
                    errors.push(format!("the new job belongs to another race; choose its {key} too, or \"none\""))
                }
                None => {}
            }
        }
        match edit.get("abilities") {
            Some(Value::List(list)) if moved || self.learned(lists, original).is_ok_and(|old| old != *list) => {
                record[LEARNED].fill(0);
                for name in list {
                    match names.row(race, record[1], name, None) {
                        // The game reads them with a number of its own for every race, within these bytes.
                        Some(row) if row <= LEARNED.len() * 8 => {
                            record[LEARNED.start + (row - 1) / 8] |= 1 << ((row - 1) % 8)
                        }
                        _ => errors.push(format!("{name:?} is not an ability of this unit's race")),
                    }
                }
            }
            Some(Value::List(_)) => {}
            Some(_) => errors.push("abilities must be a list of ability names".into()),
            None if moved && original[LEARNED].iter().any(|b| *b != 0) => {
                errors.push("the new job belongs to another race; give its abilities too".into())
            }
            None => {}
        }
        if errors.is_empty() { Ok(record) } else { Err(errors) }
    }
}

fn unit_name(lists: &AbilityLists, record: &[u8]) -> String {
    lists.job_names.get(usize::from(record[1])).cloned().unwrap_or_default()
}

#[cfg(test)]
#[path = "battle_assets_tests.rs"]
mod tests;
