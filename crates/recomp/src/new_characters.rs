//! Authoring records for additional story characters.
use crate::{asset_files::FolderEdits, mod_versions};
use gba_core::asset_pack::CharacterOwner;
use gba_core::rom_data::{
    battle_assets::{AddedCharacter, BattleEdits},
    event_assets,
    metadata14::{FIRST_AUTHORED_ID, FIRST_ID, LAST_AUTHORED_ID, LAST_BYTE_NAME_ID, LAST_DIRECT_AUTHORED_ID, RECORD_BYTES},
    record_assets::{Edit, Value, CHARACTERS},
    text_short,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const FILE: &str = "data/new_characters.json";
pub const SCHEMA: &str = "ffta-new-characters-1";
pub const FIRST: usize = FIRST_AUTHORED_ID as usize;
pub const LAST_DIRECT: usize = LAST_DIRECT_AUTHORED_ID as usize;
pub const LAST_FOUR_DIGIT: usize = 9999;
pub const LAST: usize = FIRST + 9999 - 1;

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
pub type Slots = BTreeMap<usize, u8>;

#[derive(Default)]
pub struct Link {
    pub fixed: Slots,
    /// Logical IDs paired with their unique indices in the story-name table.
    pub paged_names: BTreeMap<usize, usize>,
}

impl File {
    pub fn definitions(self) -> Result<Definitions, String> {
        self.characters.into_iter().map(|(slot, entry)| {
            let id = slot.parse::<usize>().ok()
                .filter(|id| (FIRST..=LAST).contains(id) && format!("{id:04}") == slot)
                .ok_or_else(|| format!("{slot:?} must be an ID from {FIRST:04} to {LAST:04}, padded to at least four digits"))?;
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

pub fn portrait_reference(entry: &Definition) -> Option<&str> {
    match entry.fields.get("portrait") {
        Some(Value::Text(reference)) => Some(reference),
        _ => None,
    }
}

pub fn party_image_reference(entry: &Definition) -> Result<Option<&str>, String> {
    match entry.fields.get("party_image") {
        Some(Value::Text(reference)) => Ok(Some(reference)),
        Some(_) => Err("party_image must be a qualified mod-id:key reference".into()),
        None => Ok(None),
    }
}

pub const SPRITE_FIELDS: [&str; 2] = ["sprite", "alternate_sprite"];

pub fn sprite_references(entry: &Definition) -> impl Iterator<Item = (usize, &str)> {
    SPRITE_FIELDS.into_iter().enumerate().filter_map(|(index, field)| {
        match entry.fields.get(field) {
            Some(Value::Text(reference)) if reference.contains(':') => Some((index, reference.as_str())),
            _ => None,
        }
    })
}

pub fn row(
    source: &[u8], id: usize, entry: &Definition, portrait: Option<(u8, u8)>, sprites: [Option<u16>; 2],
) -> Result<[u8; RECORD_BYTES], String> {
    let start = entry.template * RECORD_BYTES;
    let mut row: [u8; RECORD_BYTES] = source.get(start..start + RECORD_BYTES)
        .and_then(|bytes| bytes.try_into().ok()).ok_or("missing original template")?;
    for (field, value) in &entry.fields {
        if (field == "portrait" && portrait.is_some()) || field == "party_image"
            || SPRITE_FIELDS.iter().zip(sprites).any(|(key, id)| field == key && id.is_some())
        {
            continue;
        }
        CHARACTERS.set(source, id, &mut row, field, value)?;
    }
    for (number, target) in sprites.into_iter().zip(row[4..8].chunks_exact_mut(2)) {
        if let Some(number) = number {
            target.copy_from_slice(&number.to_le_bytes());
        }
    }
    if let Some((picture, palette)) = portrait {
        if entry.fields.contains_key("portrait_palette") || entry.fields.contains_key("enemy_portrait_palette") {
            return Err("A qualified portrait supplies its own palette for both sides".into());
        }
        row[11..14].copy_from_slice(&[picture, palette, palette]);
    }
    if id > usize::from(LAST_AUTHORED_ID) {
        return Err("Character slot exceeds the supported range".into());
    }
    // The widened constructor uses the actual slot for entries above 255.
    row[0] = u8::try_from(name_entry(id)).unwrap_or(0);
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

/// Direct IDs keep their slots. Link referenced logical IDs in numeric order,
/// assigning from the top of the legacy range before using extended slots.
pub fn last_slot(api: i64) -> u8 {
    if api >= crate::mod_info::WIDE_CHARACTER_NAMES_API {
        LAST_AUTHORED_ID
    } else if api >= crate::mod_info::EXTENDED_CHARACTER_POOL_API {
        LAST_BYTE_NAME_ID
    } else {
        LAST_DIRECT_AUTHORED_ID
    }
}

pub fn link(edits: &FolderEdits, owners: &Owners, api: i64) -> Result<Slots, Vec<String>> {
    let references: BTreeSet<_> = battle_references(&edits.battles).map(|(_, _, reference)| reference)
        .chain(edits.recruits.authored_references().map(|(_, _, reference)| reference))
        .chain(event_assets::speaker_references(&edits.events).map(|(_, _, reference)| reference))
        .collect();
    fixed_slots(edits, owners, api, &references)
}

fn fixed_slots(edits: &FolderEdits, owners: &Owners, api: i64, references: &BTreeSet<&str>) -> Result<Slots, Vec<String>> {
    let mut slots: Slots = edits.new_characters.range(..=LAST_DIRECT)
        .map(|(&id, _)| (id, id as u8)).collect();
    let last = last_slot(api);
    let mut free = (FIRST_AUTHORED_ID..=LAST_DIRECT_AUTHORED_ID).rev()
        .filter(|&slot| !edits.new_characters.contains_key(&usize::from(slot)))
        .chain((LAST_DIRECT_AUTHORED_ID + 1..=last.min(LAST_BYTE_NAME_ID)).rev())
        .chain((LAST_BYTE_NAME_ID + 1..=last).rev());
    for (&id, _) in edits.new_characters.range(LAST_DIRECT + 1..) {
        let Some(owner) = owners.get(&id) else { continue };
        let reference = battle_reference(owner);
        if references.contains(reference.as_str()) {
            let slot = free.next().ok_or_else(|| {
                let note = match last {
                    LAST_DIRECT_AUTHORED_ID => " API 13 enables the expanded pool.",
                    LAST_BYTE_NAME_ID => " API 15 enables the widened pool.",
                    _ => "",
                };
                vec![format!(
                    "{FILE} {id:04} ({reference}): no free character slot. A profile can link up to {} additional characters.{note}",
                    usize::from(last) - FIRST + 1
                )]
            })?;
            slots.insert(id, slot);
        }
    }
    Ok(slots)
}

pub fn link_profile(edits: &FolderEdits, owners: &Owners, api: i64) -> Result<Link, Vec<String>> {
    match link(edits, owners, api) {
        Ok(fixed) => return Ok(Link { fixed, ..Link::default() }),
        Err(errors) if api < crate::mod_info::WIDE_CHARACTER_NAMES_API => return Err(errors),
        Err(_) => {}
    }
    let named: BTreeMap<_, _> = owners.iter().map(|(&id, owner)| (battle_reference(owner), id)).collect();
    let speakers = || event_assets::speaker_references(&edits.events).map(|(_, _, reference)| reference);
    // The starting clan survives encounters and Party art is indexed by slot.
    let mut required: BTreeSet<_> = battle_references(&edits.battles).filter_map(|(battle, _, reference)| {
        (battle == 28 || named.get(reference).and_then(|id| edits.new_characters.get(id))
            .is_some_and(|entry| entry.fields.contains_key("party_image"))).then_some(reference)
    }).collect();
    let recruits = || edits.recruits.authored_references().map(|(_, _, reference)| reference);
    required.extend(recruits().chain(speakers()).filter(|reference| {
        named.get(*reference).and_then(|id| edits.new_characters.get(id))
            .is_some_and(|entry| entry.fields.contains_key("party_image"))
    }));
    let fixed = fixed_slots(edits, owners, api, &required)?;
    let mut ordered: BTreeSet<_> = BTreeSet::new();
    for (battle, _, reference) in battle_references(&edits.battles) {
        if let Some(&id) = named.get(reference).filter(|id| !fixed.contains_key(id)) {
            ordered.insert((battle, id));
        }
    }
    let remaining = usize::from(LAST_AUTHORED_ID) - FIRST + 1 - fixed.len();
    let mut paged = BTreeSet::new();
    let mut encounter = None;
    let mut used = 0;
    for (battle, id) in ordered {
        if encounter != Some(battle) {
            encounter = Some(battle);
            used = 0;
        }
        used += 1;
        if used > remaining {
            return Err(vec![format!("data/battles.json battle {battle:04}: not enough temporary character slots")]);
        }
        paged.insert(id);
    }
    let other_pages = recruits().chain(speakers())
        .filter_map(|reference| named.get(reference).copied())
        .filter(|id| !fixed.contains_key(id));
    paged.extend(other_pages);
    if remaining == 0 && !paged.is_empty() {
        return Err(vec!["The profile has no slots for temporary authored characters".into()]);
    }
    // Keep every fixed slot's historical name index, including 244–254.
    let paged_names = paged.into_iter().zip(name_entry(usize::from(LAST_AUTHORED_ID)) + 1..).collect();
    Ok(Link { fixed, paged_names })
}

pub fn linked_owners(owners: &Owners, slots: &Slots) -> Owners {
    slots.iter().filter_map(|(id, &slot)| owners.get(id).map(|owner| (usize::from(slot), owner.clone()))).collect()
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
