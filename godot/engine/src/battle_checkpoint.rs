//! Versioned battle state at a command boundary. The caller supplies and verifies the content identity.

use crate::battle::Battle;
use crate::rules::{ClanBonus, Random, Unit};
use crate::stock::Stock;
use crate::turns::Done;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;

const SCHEMA: &str = "ffta-godot-battle-1";

/// Files read when constructing a battle and its rules. The fingerprint is
/// deliberately sensitive to every byte, including edits to unused entries.
const CONTENT_FILES: &[&str] = &[
    "abilities.json", "ability_lists.json", "battles.json", "characters.json", "effects.json", "items.json",
    "jobs.json", "maps.json", "status_rules.json",
];

/// Identifies the selected encounter and all exported data used by the engine.
/// The caller must compute this around loading the data, and again on restore.
pub fn content_identity(folder: &Path, entry: &str) -> Result<String, String> {
    if entry.is_empty() {
        return Err("Missing battle entry.".into());
    }
    let mut hash = Sha256::new();
    hash.update(b"ffta-godot-battle-content-1\0");
    hash.update((entry.len() as u64).to_le_bytes());
    hash.update(entry.as_bytes());
    for name in CONTENT_FILES {
        let path = folder.join("data").join(name);
        let bytes = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name.as_bytes());
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    Ok(format!("{:x}", hash.finalize()))
}

/// A checkpoint contains no animations or pending events. Capture it only after an action has fully settled.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattleCheckpoint {
    schema: String,
    content: String,
    units: Vec<Unit>,
    bonus: ClanBonus,
    random: Random,
    #[serde(default)]
    gil: i32,
    #[serde(default)]
    /// Missing in checkpoints older than the items of the clan: they go on with those of the save.
    stock: Option<Stock>,
    #[serde(default)]
    day: u8,
    turn: Option<usize>,
    done: Done,
}

impl BattleCheckpoint {
    pub fn unit_count(&self) -> usize {
        self.units.len()
    }

    pub fn capture(battle: &Battle, turn: Option<usize>, done: Done, content: &str) -> Result<Self, String> {
        let checkpoint = Self {
            schema: SCHEMA.into(),
            content: content.into(),
            units: battle.units.clone(),
            bonus: battle.bonus,
            random: battle.random,
            gil: battle.gil,
            stock: Some(battle.stock.clone()),
            day: battle.day,
            turn,
            done,
        };
        checkpoint.validate(content)?;
        Ok(checkpoint)
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|error| error.to_string())
    }

    pub fn from_json(json: &str, content: &str) -> Result<Self, String> {
        let mut value: serde_json::Value = serde_json::from_str(json).map_err(|error| error.to_string())?;
        crate::save::whole_numbers(&mut value);
        let checkpoint: Self = serde_json::from_value(value).map_err(|error| error.to_string())?;
        checkpoint.validate(content)?;
        Ok(checkpoint)
    }

    fn validate(&self, content: &str) -> Result<(), String> {
        if self.schema != SCHEMA {
            return Err("Unsupported battle checkpoint version.".into());
        }
        if content.is_empty() || self.content != content {
            return Err("Battle checkpoint content identity does not match.".into());
        }
        if self.turn.is_some_and(|turn| turn >= self.units.len()) {
            return Err("Battle checkpoint has an invalid active unit.".into());
        }
        if self.turn.is_none() && (self.done.moved || self.done.acted) {
            return Err("Battle checkpoint has actions without an active unit.".into());
        }
        if self.units.iter().any(|unit| unit.facing > 3) {
            return Err("Battle checkpoint has an invalid facing.".into());
        }
        Ok(())
    }

    /// Rebuild with the field and tables already loaded by the caller for the checked content identity.
    /// The original battle is unchanged if validation fails.
    pub fn restore(&self, battle: &mut Battle, content: &str) -> Result<(Option<usize>, Done), String> {
        self.validate(content)?;
        if self.units.iter().any(|unit| !unit.gone && battle.field.height(unit.cell).is_none()) {
            return Err("Battle checkpoint contains a unit outside the field.".into());
        }
        let mut restored = Battle::new(battle.field.clone(), battle.tables.clone());
        restored.units = self.units.clone();
        restored.bonus = self.bonus;
        restored.random = self.random;
        (restored.gil, restored.day) = (self.gil, self.day);
        restored.stock = self.stock.clone().unwrap_or_else(|| battle.stock.clone());
        *battle = restored;
        Ok((self.turn, self.done))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Field;
    use crate::rules::{Status, Tables};

    fn battle() -> Battle {
        let field = Field::from_json(r#"{"heights":{"00":"0 0"},"ground":{"00":".."}}"#).unwrap();
        let mut battle = Battle::new(field, Tables::default());
        let mut unit = Unit { hp: 15, max_hp: 20, speed: 10, charge: 930, ..Unit::default() };
        unit.statuses.add(Status::poison);
        battle.units.push(unit);
        battle.random = Random(0x1234_5678);
        battle
    }

    #[test]
    fn round_trip_resumes_turn_and_random_stream() {
        let mut uninterrupted = battle();
        let done = Done { moved: true, acted: false };
        let json = BattleCheckpoint::capture(&uninterrupted, Some(0), done, "pack-a").unwrap().to_json().unwrap();
        let checkpoint = BattleCheckpoint::from_json(&json, "pack-a").unwrap();
        let mut restored = battle();
        restored.units[0].hp = 1;
        restored.random = Random(0);
        assert_eq!(checkpoint.restore(&mut restored, "pack-a").unwrap(), (Some(0), done));
        uninterrupted.end_turn(0, done);
        restored.end_turn(0, done);
        let (expected, events) = uninterrupted.next_turn();
        let (actual, restored_events) = restored.next_turn();
        assert_eq!(expected, Some(0));
        assert_eq!((actual, restored_events), (expected, events));
        assert_eq!(restored.units, uninterrupted.units);
        assert_eq!(restored.random, uninterrupted.random);
        assert_eq!(restored.random.next(), uninterrupted.random.next());
    }

    #[test]
    fn rejects_invalid_checkpoint_without_mutating_battle() {
        let mut battle = battle();
        let initial = battle.units.clone();
        let mut checkpoint = BattleCheckpoint::capture(&battle, Some(0), Done::default(), "pack-a").unwrap();
        assert!(checkpoint.restore(&mut battle, "pack-b").is_err());
        checkpoint.units[0].cell = (99, 99);
        assert!(checkpoint.restore(&mut battle, "pack-a").is_err());
        assert_eq!(battle.units, initial);
        checkpoint.turn = Some(3);
        assert!(checkpoint.restore(&mut battle, "pack-a").is_err());
        let json = checkpoint.to_json().unwrap().replace(SCHEMA, "ffta-godot-battle-2");
        assert!(BattleCheckpoint::from_json(&json, "pack-a").is_err());
    }

    #[test]
    fn identity_tracks_each_input_and_the_encounter() {
        let folder = tempfile::tempdir().unwrap();
        let data = folder.path().join("data");
        std::fs::create_dir(&data).unwrap();
        for name in CONTENT_FILES {
            std::fs::write(data.join(name), b"original").unwrap();
        }
        let first = content_identity(folder.path(), "0058").unwrap();
        assert_eq!(first, content_identity(folder.path(), "0058").unwrap());
        assert_ne!(first, content_identity(folder.path(), "0059").unwrap());
        for name in CONTENT_FILES {
            std::fs::write(data.join(name), b"changed").unwrap();
            assert_ne!(first, content_identity(folder.path(), "0058").unwrap());
            std::fs::write(data.join(name), b"original").unwrap();
        }
        std::fs::remove_file(data.join(CONTENT_FILES[0])).unwrap();
        assert!(content_identity(folder.path(), "0058").is_err());
    }

    #[test]
    fn accepts_whole_floats_but_rejects_fractional_state() {
        let battle = battle();
        let checkpoint = BattleCheckpoint::capture(&battle, Some(0), Done::default(), "pack-a").unwrap();
        let mut value = serde_json::to_value(&checkpoint).unwrap();
        value["units"][0]["hp"] = serde_json::json!(15.0);
        value["turn"] = serde_json::json!(0.0);
        assert!(BattleCheckpoint::from_json(&value.to_string(), "pack-a").is_ok());
        value["units"][0]["hp"] = serde_json::json!(15.5);
        assert!(BattleCheckpoint::from_json(&value.to_string(), "pack-a").is_err());
    }
}
