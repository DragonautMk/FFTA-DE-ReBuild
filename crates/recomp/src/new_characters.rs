//! Authoring records for additional story characters.
use crate::mod_versions;
use gba_core::asset_pack::CharacterOwner;
use gba_core::rom_data::{
    battle_assets::{AddedCharacter, BattleEdits},
    metadata14::{FIRST_AUTHORED_ID, FIRST_ID, LAST_AUTHORED_ID, RECORD_BYTES},
    record_assets::{Edit, Value, CHARACTERS},
    text_short,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FILE: &str = "data/new_characters.json";
pub const SCHEMA: &str = "ffta-new-characters-1";
pub const FIRST: usize = FIRST_AUTHORED_ID as usize;
pub const LAST: usize = LAST_AUTHORED_ID as usize;

#[derive(Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub characters: BTreeMap<String, Definition>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    pub template: usize,
    pub name: String,
    #[serde(default)]
    pub fields: Edit,
}

pub type Definitions = BTreeMap<usize, Definition>;
pub type Owners = BTreeMap<usize, CharacterOwner>;

impl File {
    pub fn definitions(self) -> Result<Definitions, String> {
        self.characters.into_iter().map(|(slot, entry)| {
            let id = slot.parse::<usize>().ok()
                .filter(|id| (FIRST..=LAST).contains(id) && format!("{id:04}") == slot)
                .ok_or_else(|| format!("{slot:?} must be a four-digit ID from {FIRST:04} to {LAST:04}"))?;
            mod_versions::check_id(&entry.key).map_err(|error| format!("{slot} key {error}"))?;
            if let Some(owner) = &entry.owner {
                mod_versions::check_id(owner).map_err(|error| format!("{slot} owner {error}"))?;
            }
            if !(usize::from(FIRST_ID)..FIRST).contains(&entry.template) {
                return Err(format!("{slot}: template must be an original character from {FIRST_ID} to {}", FIRST - 1));
            }
            if entry.name.trim().is_empty() || entry.name.contains(['{', '}']) || entry.name.chars().any(char::is_control) {
                return Err(format!("{slot}: name must be nonempty plain text"));
            }
            if entry.fields.contains_key("name_entry") {
                return Err(format!("{slot}: name_entry is assigned from the character ID. Set name instead."));
            }
            Ok((id, entry))
        }).collect()
    }
}

pub fn name_entry(id: usize) -> usize {
    text_short::ENTRY_COUNT + id - FIRST
}

pub fn row(source: &[u8], id: usize, entry: &Definition) -> Result<[u8; RECORD_BYTES], String> {
    let start = entry.template * RECORD_BYTES;
    let mut row: [u8; RECORD_BYTES] = source.get(start..start + RECORD_BYTES)
        .and_then(|bytes| bytes.try_into().ok()).ok_or("missing original template")?;
    for (field, value) in &entry.fields {
        CHARACTERS.set(source, id, &mut row, field, value)?;
    }
    row[0] = u8::try_from(name_entry(id)).map_err(|_| "story name index exceeds one byte")?;
    Ok(row)
}

pub fn battle_reference(owner: &CharacterOwner) -> String {
    format!("{}:{}", owner.mod_id, owner.key)
}

pub fn battle_references(battles: &BattleEdits) -> impl Iterator<Item = (usize, &str, &str)> {
    battles.iter().flat_map(|(&battle, edit)| {
        edit.units.iter().filter_map(move |(number, unit)| match unit.get("character") {
            Some(Value::Text(reference)) => Some((battle, number.as_str(), reference.as_str())),
            _ => None,
        })
    })
}

pub fn battle_characters(
    owners: &Owners,
    rows: &BTreeMap<u8, [u8; RECORD_BYTES]>,
) -> BTreeMap<String, AddedCharacter> {
    owners.iter().filter_map(|(&id, owner)| {
        let id = u8::try_from(id).ok()?;
        let row = rows.get(&id)?;
        Some((battle_reference(owner), AddedCharacter { id, base_job: row[1], job: row[2] }))
    }).collect()
}
