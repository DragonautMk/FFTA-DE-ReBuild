//! Editable jobs, abilities and missions: named bit fields of fixed-size records, and
//! compilation of edits into asset-pack segments. Format and rules: docs/asset_pack.md.
use super::item_assets::ELEMENTS;
use super::{metadata28, metadata52, mission_records70};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Flag(bool),
    Number(i64),
    Text(String),
}

/// Fields of one record in an edit; absent ones keep their original value.
pub type Edit = BTreeMap<String, Value>;
/// Record number to edit.
pub type RecordEdits = BTreeMap<usize, Edit>;

/// Exported fields, in table order.
#[derive(Debug)]
pub struct Fields(pub Vec<(&'static str, Value)>);
impl Serialize for Fields {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(name, value)| (name, value)))
    }
}

#[derive(Clone, Copy)]
enum Kind {
    /// Any value that fits; stored divided by the factor.
    Number(u32),
    /// Reference or bounded quantity: larger values have no data behind them.
    UpTo(u32),
    /// A code: only values that some original record uses.
    Code,
    /// Quest item number; stored minus 375, with 0 for none.
    QuestItem,
    Flag,
    Names(&'static [&'static str]),
}
use Kind::*;

struct Field {
    name: &'static str,
    byte: usize,
    shift: u32,
    width: u32,
    kind: Kind,
}
const fn bits(name: &'static str, byte: usize, shift: u32, width: u32, kind: Kind) -> Field {
    Field { name, byte, shift, width, kind }
}
const fn byte(name: &'static str, at: usize, kind: Kind) -> Field {
    bits(name, at, 0, 8, kind)
}
const fn flag(name: &'static str, byte: usize, bit: u32) -> Field {
    bits(name, byte, bit, 1, Flag)
}

impl Field {
    fn get(&self, record: &[u8]) -> u32 {
        let high = record.get(self.byte + 1).copied().unwrap_or(0);
        u32::from(u16::from_le_bytes([record[self.byte], high])) >> self.shift & self.mask()
    }
    fn set(&self, record: &mut [u8], value: u32) {
        let mask = self.mask() << self.shift;
        let value = value << self.shift;
        for i in 0..2 {
            let (mask, value) = ((mask >> (8 * i)) as u8, (value >> (8 * i)) as u8);
            if mask != 0 {
                record[self.byte + i] = record[self.byte + i] & !mask | value;
            }
        }
    }
    fn mask(&self) -> u32 {
        (1 << self.width) - 1
    }
    fn read(&self, record: &[u8]) -> Result<Value, String> {
        let raw = self.get(record);
        Ok(match self.kind {
            Number(factor) => Value::Number((raw * factor).into()),
            UpTo(_) | Code => Value::Number(raw.into()),
            QuestItem => Value::Number(if raw == 0 { 0 } else { raw + 375 }.into()),
            Flag => Value::Flag(raw != 0),
            Names(names) => Value::Text(
                names.get(raw as usize).ok_or_else(|| format!("{}: unknown code {raw}", self.name))?.to_string(),
            ),
        })
    }
    /// Raw field value for an edit, or the reason it cannot be stored.
    fn parse(&self, value: &Value, original: &dyn Fn() -> BTreeSet<u32>) -> Result<u32, String> {
        let number = |top: u32| match value {
            Value::Number(n) if (0..=i64::from(top)).contains(n) => Ok(*n as u32),
            _ => Err(format!("must be a number from 0 to {top}")),
        };
        match self.kind {
            Number(factor) => {
                let n = number(self.mask() * factor)?;
                if n % factor != 0 {
                    return Err(format!("must be a multiple of {factor}"));
                }
                Ok(n / factor)
            }
            UpTo(top) => number(top),
            Code => {
                let known = original();
                number(u32::MAX).ok().filter(|n| known.contains(n)).ok_or_else(|| {
                    let list: Vec<_> = known.iter().map(u32::to_string).collect();
                    format!("must be one of {}", list.join(", "))
                })
            }
            QuestItem => match number(375 + self.mask())? {
                0 => Ok(0),
                n @ 376.. => Ok(n - 375),
                _ => Err("must be 0 or a quest item from 376".into()),
            },
            Flag => match value {
                Value::Flag(on) => Ok(u32::from(*on)),
                _ => Err("must be true or false".into()),
            },
            Names(names) => match value {
                Value::Text(text) => names.iter().position(|n| n == text).map(|i| i as u32),
                _ => None,
            }
            .ok_or_else(|| format!("must be one of {}", names.join(", "))),
        }
    }
}

/// One editable record table.
pub struct RecordTable {
    /// File name under `data/` and key of the records inside the file.
    pub id: &'static str,
    pub schema: &'static str,
    pub source: u32,
    pub record_bytes: usize,
    pub count: usize,
    /// Text table that holds the record names; each record starts with its entry number.
    pub names: &'static str,
    fields: &'static [Field],
}

/// 0–4 as the damage code reads them.
const AFFINITIES: &[&str] = &["weak", "normal", "nullify", "absorb", "resist"];

pub const JOBS: RecordTable = RecordTable {
    id: "jobs",
    schema: "ffta-jobs-1",
    source: metadata52::SOURCE_OFFSET,
    record_bytes: metadata52::RECORD_BYTES,
    count: metadata52::RECORD_COUNT,
    names: "strings/names",
    fields: &[
        byte("move", 0x28, UpTo(8)),
        byte("jump", 0x29, UpTo(4)),
        byte("evade", 0x2a, UpTo(100)),
        byte("base_hp", 0x17, Number(1)),
        byte("base_mp", 0x18, Number(1)),
        byte("base_speed", 0x19, Number(1)),
        bits("base_attack", 0x1a, 0, 12, Number(1)),
        bits("base_defense", 0x1b, 4, 12, Number(1)),
        bits("base_magic_power", 0x1d, 0, 12, Number(1)),
        bits("base_magic_resistance", 0x1e, 4, 12, Number(1)),
        byte("growth_hp", 0x20, Number(1)),
        byte("growth_mp", 0x21, Number(1)),
        byte("growth_speed", 0x22, Number(1)),
        byte("growth_attack", 0x23, Number(1)),
        byte("growth_defense", 0x24, Number(1)),
        byte("growth_magic_power", 0x25, Number(1)),
        byte("growth_magic_resistance", 0x26, Number(1)),
        byte("status_defense", 0x16, Number(1)),
        byte("innate_element", 0x11, Names(&ELEMENTS)),
        bits("affinity_fire", 0x12, 3, 3, Names(AFFINITIES)),
        bits("affinity_wind", 0x12, 6, 3, Names(AFFINITIES)),
        bits("affinity_earth", 0x13, 1, 3, Names(AFFINITIES)),
        bits("affinity_water", 0x13, 4, 3, Names(AFFINITIES)),
        bits("affinity_ice", 0x13, 7, 3, Names(AFFINITIES)),
        bits("affinity_lightning", 0x14, 2, 3, Names(AFFINITIES)),
        bits("affinity_holy", 0x14, 5, 3, Names(AFFINITIES)),
        bits("affinity_dark", 0x15, 0, 3, Names(AFFINITIES)),
        byte("equipment_set", 0x2d, UpTo(34)),
        byte("job_requirement", 0x30, UpTo(19)),
    ],
};

pub const ABILITIES: RecordTable = RecordTable {
    id: "abilities",
    schema: "ffta-abilities-1",
    source: metadata28::SOURCE,
    record_bytes: metadata28::RECORD_BYTES,
    count: metadata28::RECORD_COUNT,
    names: "strings/menu_labels",
    fields: &[
        byte("mp_cost", 0x04, Number(1)),
        byte("ap_cost", 0x03, Number(10)),
        byte("power", 0x0b, Number(1)),
        byte("element", 0x02, Names(&ELEMENTS)),
        byte("weapon_required", 0x05, Code),
        byte("horizontal_range", 0x06, Code),
        byte("vertical_range", 0x07, Code),
        byte("targeting_mode", 0x08, Code),
        byte("horizontal_area", 0x09, Code),
        byte("vertical_area", 0x0a, Code),
        byte("effect_1", 0x0c, UpTo(208)),
        byte("effect_2", 0x0d, UpTo(208)),
        byte("effect_3", 0x0e, UpTo(208)),
        byte("effect_4", 0x0f, UpTo(208)),
        flag("self_target", 0x10, 0),
        flag("offensive", 0x10, 5),
        flag("ignore_reaction", 0x10, 6),
        flag("reflectable", 0x10, 7),
        flag("double_cast", 0x11, 0),
        flag("ignore_silence", 0x11, 1),
        flag("beastmaster", 0x11, 2),
        flag("learnable_by_hit", 0x11, 3),
        flag("blocked_by_cover", 0x11, 4),
        flag("stealable", 0x11, 6),
        flag("return_magic", 0x11, 7),
        flag("throw", 0x12, 0),
        flag("absorb_mp_trigger", 0x12, 1),
        flag("physical", 0x12, 2),
        flag("morpher", 0x12, 3),
        byte("ai_condition", 0x18, Code),
        byte("ai_behavior", 0x19, Code),
        byte("ai_priority", 0x1a, UpTo(100)),
    ],
};

pub const MISSIONS: RecordTable = RecordTable {
    id: "missions",
    schema: "ffta-missions-1",
    source: mission_records70::SOURCE,
    record_bytes: mission_records70::RECORD_BYTES,
    count: mission_records70::RECORD_COUNT,
    names: "strings/mission_names",
    fields: &[
        byte("information_fee", 0x3e, Number(200)),
        byte("reward_gil", 0x33, Number(200)),
        byte("reward_ap", 0x34, Number(10)),
        byte("reward_clan_points", 0x2a, Number(1)),
        byte("reward_combat_points", 0x2b, Number(1)),
        byte("reward_magic_points", 0x2c, Number(1)),
        byte("reward_smithing_points", 0x2d, Number(1)),
        byte("reward_craft_points", 0x2e, Number(1)),
        byte("reward_appraise_points", 0x2f, Number(1)),
        byte("reward_gather_points", 0x30, Number(1)),
        byte("reward_negotiate_points", 0x31, Number(1)),
        byte("reward_track_points", 0x32, Number(1)),
        bits("availability_days", 0x0f, 3, 8, UpTo(40)),
        bits("clear_condition", 0x10, 3, 3, Code),
        bits("clear_count", 0x10, 6, 8, UpTo(99)),
        byte("required_item_1", 0x36, QuestItem),
        byte("required_item_2", 0x37, QuestItem),
        bits("required_skill", 0x38, 0, 4, Code),
        bits("required_skill_level", 0x38, 4, 7, UpTo(50)),
        bits("dispatch_required_job", 0x39, 3, 6, UpTo(34)),
        bits("dispatch_skill", 0x3a, 1, 4, Code),
        bits("dispatch_skill_level", 0x3a, 5, 7, UpTo(99)),
        bits("dispatch_favored_job", 0x3b, 4, 6, UpTo(34)),
        bits("dispatch_blocked_job", 0x3c, 2, 6, UpTo(34)),
        bits("dispatch_threshold", 0x43, 0, 16, Number(1)),
        flag("cancellable", 0x41, 2),
        flag("hide_item_reward_1", 0x41, 6),
        flag("hide_item_reward_2", 0x41, 7),
        flag("hide_card_reward_1", 0x42, 0),
        flag("hide_card_reward_2", 0x42, 1),
    ],
};

pub const TABLES: [&RecordTable; 3] = [&JOBS, &ABILITIES, &MISSIONS];

impl RecordTable {
    fn record<'a>(&self, source: &'a [u8], id: usize) -> Option<&'a [u8]> {
        source.chunks_exact(self.record_bytes).nth(id)
    }
    /// Entry of the record's name in the `names` table.
    pub fn name_entry(&self, source: &[u8], id: usize) -> Option<usize> {
        self.record(source, id).map(|r| usize::from(u16::from_le_bytes([r[0], r[1]])))
    }
    /// Readable form of one record, or `None` for the nameless rows the game keeps unused.
    pub fn export(&self, source: &[u8], id: usize, name: &str) -> Result<Option<Fields>, String> {
        let record = self.record(source, id).ok_or("no such record")?;
        if id == 0 || name == "-" {
            return Ok(None);
        }
        let mut fields = vec![("name", Value::Text(name.into()))];
        for field in self.fields {
            fields.push((field.name, field.read(record)?));
        }
        Ok(Some(Fields(fields)))
    }
    /// Compile edits against the original table bytes. `name` gives a record's English name.
    pub fn build(
        &self,
        source: &[u8],
        edits: &RecordEdits,
        name: impl Fn(usize) -> Result<String, String>,
    ) -> Result<Vec<Segment>, Vec<String>> {
        let mut segments = Vec::new();
        let mut errors = Vec::new();
        for (&id, edit) in edits {
            let place = format!("data/{}.json entry {id:04}", self.id);
            let label = match self.record(source, id).filter(|_| id != 0).map(|_| name(id)) {
                Some(Ok(label)) if label != "-" => label,
                Some(Err(error)) => {
                    errors.push(format!("{place}: {error}"));
                    continue;
                }
                _ => {
                    errors.push(format!("{place}: the game has no such entry"));
                    continue;
                }
            };
            let original = self.record(source, id).unwrap();
            let mut record = original.to_vec();
            for (key, value) in edit {
                if key == "name" {
                    if *value != Value::Text(label.clone()) {
                        errors.push(format!(
                            "{place}: name is only a label here; edit entry {:04} of text/<locale>/{}.json",
                            self.name_entry(source, id).unwrap(),
                            self.names
                        ));
                    }
                    continue;
                }
                let Some(field) = self.fields.iter().find(|f| f.name == key) else {
                    errors.push(format!("{place}: unknown field {key:?}"));
                    continue;
                };
                let used = || source.chunks_exact(self.record_bytes).map(|r| field.get(r)).collect();
                match field.parse(value, &used) {
                    Ok(raw) => field.set(&mut record, raw),
                    Err(error) => errors.push(format!("{place}: {key} {error}")),
                }
            }
            segments.extend(changed_runs(self.source + (id * self.record_bytes) as u32, original, &record));
        }
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }
}

/// Segments for the bytes that differ, so an edit never repeats original data.
pub(super) fn changed_runs(start: u32, original: &[u8], edited: &[u8]) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut at = 0;
    while at < original.len() {
        let run = (at..original.len()).take_while(|&i| edited[i] != original[i]).count();
        if run != 0 {
            segments.push(Segment { offset: start + at as u32, bytes: edited[at..at + run].to_vec() });
        }
        at += run + 1;
    }
    segments
}

#[cfg(test)]
#[path = "record_assets_tests.rs"]
mod tests;
