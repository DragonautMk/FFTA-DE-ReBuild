//! Fixed character claims and qualified battle references for selected mod data.
use super::{asset_files, dependency_layers, merge_with_details, mod_winners, namespace_contract,
    Dataset, Files, Manifest, Resolved};
use crate::new_characters::{self, Definitions, Owners, FILE};
use gba_core::{asset_pack::CharacterOwner, rom_data::{battle_assets::BattleEdits, event_assets}};
use std::collections::{BTreeMap, BTreeSet};

const BATTLES: &str = "data/battles.json";

pub(super) fn check_api(manifest: &Manifest, edits: &asset_files::FolderEdits) -> Result<(), Vec<String>> {
    if let Some((&id, _)) = edits.new_characters.last_key_value() {
        let legacy_last = usize::from(gba_core::rom_data::metadata14::PORTRAIT_SELECTOR_LAST_ID);
        let required = if id > new_characters::LAST_FOUR_DIGIT {
            crate::mod_info::LARGE_CHARACTER_CATALOG_API
        } else if id > new_characters::LAST_DIRECT {
            crate::mod_info::LOGICAL_CHARACTER_API
        } else if id > legacy_last {
            crate::mod_info::EXPANDED_CHARACTER_API
        } else {
            6
        };
        if manifest.api != 0 && manifest.api < required {
            return Err(vec![format!("{FILE} {id:04}: this character ID needs mod API {required} or later")]);
        }
    }
    if !edits.new_characters.is_empty() || new_characters::battle_references(&edits.battles).next().is_some() {
        namespace_contract(manifest, "new-character")?;
    }
    if edits.recruits.authored_references().next().is_some() {
        namespace_contract(manifest, "authored-recruit")?;
    }
    if event_assets::speaker_references(&edits.events).next().is_some() {
        namespace_contract(manifest, "authored-speaker")?;
    }
    Ok(())
}

pub(super) fn claim(owners: &mut Owners, manifest: &Manifest, entries: &Definitions) -> Result<(), Vec<String>> {
    let mut identities: BTreeMap<_, _> = owners.iter().map(|(&id, owner)| (owner.clone(), id)).collect();
    for (&id, entry) in entries {
        let wanted = entry.owner.as_deref().unwrap_or(&manifest.id);
        let place = format!("{FILE} {id:04}");
        let identity = CharacterOwner { mod_id: wanted.into(), key: entry.key.clone() };
        if wanted == manifest.id {
            if let Some(owner) = owners.get(&id) {
                return Err(vec![format!("{place}: {:?} and {:?} both claim this ID. Choose another ID or declare an override.", owner.mod_id, manifest.id)]);
            }
            if let Some(other) = identities.insert(identity.clone(), id) {
                return Err(vec![format!("{place}: character key {:?} already occupies ID {other:04}", entry.key)]);
            }
            owners.insert(id, identity);
        } else {
            if !manifest.requires.iter().any(|need| need.id == wanted) {
                return Err(vec![format!("{place}: overriding {wanted:?} requires a direct dependency")]);
            }
            if owners.get(&id) != Some(&identity) {
                return Err(vec![format!("{place}: the selected files of {wanted:?} do not define key {:?}", entry.key)]);
            }
        }
    }
    Ok(())
}

fn reference_error(
    battles: &BattleEdits,
    owners: &Owners,
) -> Option<String> {
    let active: BTreeSet<_> = owners.values().map(new_characters::battle_reference).collect();
    new_characters::battle_references(battles)
        .find(|(_, _, reference)| !active.contains(*reference))
        .map(|(battle, unit, reference)| format!(
            "{BATTLES} battle {battle:04} unit {unit}: character {reference:?} needs a selected mod-id:key definition from this mod or a required mod"
        ))
}

/// Check a layer using only its own character rows and those of required mods.
pub(super) fn inherit(
    mods: &Resolved,
    contents: &[Files],
    at: usize,
    owners: &Owners,
    edits: &mut asset_files::FolderEdits,
) -> Result<Owners, Vec<String>> {
    if edits.new_characters.is_empty() && new_characters::battle_references(&edits.battles).next().is_none()
        && edits.recruits.authored_references().next().is_none()
        && event_assets::speaker_references(&edits.events).next().is_none() {
        return Ok(Owners::new());
    }
    let needed = dependency_layers(mods, at);
    let mut scoped = Definitions::new();
    for layer in needed.iter().copied() {
        let Some(bytes) = contents[layer].get(FILE) else { continue };
        for (id, entry) in asset_files::read_new_characters(bytes).map_err(|error| vec![format!("{FILE}: {error}")])? {
            overlay(&mut scoped, id, entry);
        }
    }
    for (id, entry) in std::mem::take(&mut edits.new_characters) {
        overlay(&mut scoped, id, entry);
    }
    let allowed: Owners = owners.iter()
        .filter(|(id, owner)| scoped.contains_key(id) && (owner.mod_id == mods.layers[at].manifest.id
            || needed.iter().any(|&layer| mods.layers[layer].manifest.id == owner.mod_id)))
        .map(|(&id, owner)| (id, owner.clone())).collect();
    if let Some(error) = reference_error(&edits.battles, &allowed) {
        return Err(vec![error]);
    }
    let active: BTreeSet<_> = allowed.values().map(new_characters::battle_reference).collect();
    if let Some((list, number, reference)) = edits.recruits.authored_references()
        .find(|(_, _, reference)| !active.contains(*reference))
    {
        return Err(vec![format!("data/recruits.json {list} {number}: character {reference:?} needs a selected mod-id:key definition from this mod or a required mod")]);
    }
    if let Some((event, index, reference)) = event_assets::speaker_references(&edits.events)
        .find(|(_, _, reference)| !active.contains(*reference))
    {
        return Err(vec![format!("{} command entry {}: speaker {reference:?} needs a selected mod-id:key definition from this mod or a required mod", event_assets::file_name(event), index + 1)]);
    }
    edits.new_characters = scoped;
    Ok(allowed)
}

fn overlay(entries: &mut Definitions, id: usize, mut next: new_characters::Definition) {
    if let Some(previous) = entries.remove(&id) {
        let mut fields = previous.fields;
        fields.extend(next.fields);
        next.fields = fields;
    }
    entries.insert(id, next);
}

/// A whole-file winner can remove the character behind a valid reference.
pub(super) fn selected(
    dataset: &Dataset,
    mods: &Resolved,
    contents: &[Files],
    owners: &Owners,
) -> Result<Option<(usize, Vec<String>)>, String> {
    if owners.is_empty() || mods.winners.is_empty() {
        return Ok(None);
    }
    let mut selected: Vec<_> = mods.layers.iter().zip(contents).map(|(layer, files)| {
        let relevant = files.iter().filter(|(name, _)| matches!(name.as_str(), FILE | BATTLES))
            .map(|(name, bytes)| (name.clone(), bytes.clone())).collect();
        (layer.manifest.id.clone(), relevant)
    }).collect();
    mod_winners::settle(&mut selected, &mods.winners);
    let (files, merger) = merge_with_details(
        selected,
        |name| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes),
        |_| Ok(None),
        &BTreeMap::new(),
    )?;
    let edits = asset_files::parse(&files).map_err(|errors| errors.join("\n  "))?;
    let present: BTreeSet<_> = owners.iter().filter(|(id, _)| edits.new_characters.contains_key(id))
        .map(|(_, owner)| new_characters::battle_reference(owner)).collect();
    for (battle, unit, reference) in new_characters::battle_references(&edits.battles) {
        if present.contains(reference) {
            continue;
        }
        let place = format!("{BATTLES} battles {battle:04} units {unit} character");
        if let Some(at) = merger.owners.get(&place).and_then(|author| mods.layers.iter().position(|layer| layer.manifest.id == *author)) {
            return Ok(Some((at, vec![format!("{BATTLES} battle {battle:04} unit {unit}: character {reference:?} was removed by the selected files")])));
        }
    }
    Ok(None)
}
