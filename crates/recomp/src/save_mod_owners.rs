//! One transaction for item and character identities associated with a save.
//!
//! This backend is not yet attached to gameplay writes or backup operations.
//! It acquires both legacy locks and one shared lock, imports old records only
//! when they match the save bytes, and then publishes both namespaces in one
//! recoverable journal. All future writers must use this same protocol.
use crate::{save_character_owners as characters, save_item_owners as items};
use serde::{Deserialize, Serialize};
use std::{fs::{File, OpenOptions}, path::{Path, PathBuf}};

const SCHEMA: u32 = 1;
const MAX_SAVE: usize = 128 * 1024;
const MAX_RECORD: u64 = 128 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ownership {
    pub items: items::Ownership,
    pub characters: characters::Ownership,
}

/// The selected pack's maps. None means that namespace's ownership is unknown.
#[derive(Clone, Copy)]
pub struct Active<'a> {
    pub items: Option<&'a items::Owners>,
    pub characters: Option<&'a characters::Owners>,
}

impl<'a> Active<'a> {
    pub fn from_pack(pack: Option<&'a gba_core::asset_pack::AssetPack>) -> Self {
        Self {
            items: pack.and_then(|pack| pack.item_owners()),
            characters: pack.and_then(|pack| pack.character_owners()),
        }
    }
}

fn blank(active: Active<'_>) -> Ownership {
    Ownership {
        items: if active.items.is_some() { items::Ownership::Known(items::Owners::new()) } else { items::Ownership::Unknown(items::Owners::new()) },
        characters: if active.characters.is_some() { characters::Ownership::Known(characters::Owners::new()) } else { characters::Ownership::Unknown(characters::Owners::new()) },
    }
}

/// Validate both namespaces together. Missing characters cannot be discarded:
/// the save may still refer to them. Unknown provenance requires explicit
/// caller consent and never becomes known through that consent.
pub fn compatible(saved: &Ownership, active: Active<'_>, allow_unknown: bool) -> Result<Ownership, String> {
    let item_ownership = match items::compare(&saved.items, active.items)? {
        items::Compatibility::Known(owners) => items::Ownership::Known(owners),
        items::Compatibility::Unknown(owners) if allow_unknown => items::Ownership::Unknown(owners),
        items::Compatibility::Unknown(_) => return Err("Item ownership is unknown; explicit confirmation is required".into()),
        items::Compatibility::Conflict { number, saved, active } => return Err(format!("Item {number:04} belongs to {saved:?}, but the active pack assigns it to {active:?}")),
    };
    let reservations = match &saved.characters { characters::Ownership::Known(owners) | characters::Ownership::Unknown(owners) => owners };
    if active.characters.is_none() && !reservations.is_empty() {
        return Err("Cannot verify saved character IDs without active character ownership metadata".into());
    }
    let character_ownership = match characters::compare(&saved.characters, active.characters)? {
        characters::Compatibility::Known(owners) => characters::Ownership::Known(owners),
        characters::Compatibility::Unknown(owners) if allow_unknown => characters::Ownership::Unknown(owners),
        characters::Compatibility::Unknown(_) => return Err("Character ownership is unknown; explicit confirmation is required".into()),
        characters::Compatibility::Conflict { number, saved, active } => return Err(format!("Character {number:04} belongs to {:?}:{:?}, but the active pack assigns it to {:?}:{:?}", saved.mod_id, saved.key, active.mod_id, active.key)),
        characters::Compatibility::Missing { number, saved } => return Err(format!("Character {number:04} from {:?}:{:?} is missing; restore its mod before loading this save", saved.mod_id, saved.key)),
        characters::Compatibility::Moved { saved_number, active_number, owner } => return Err(format!("Character {:?}:{:?} changed from {saved_number:04} to {active_number:04}; restore its original ID", owner.mod_id, owner.key)),
    };
    Ok(Ownership { items: item_ownership, characters: character_ownership })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry { sha256: String, ownership: Ownership }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Operation { Advance, Replace }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal { schema: u32, operation: Operation, previous: Option<Entry>, pending: Option<Entry> }

fn valid_entry(entry: &Entry) -> bool {
    let hash_ok = entry.sha256.len() == 64 && entry.sha256.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
    hash_ok && items::compare(&entry.ownership.items, None).is_ok() && characters::compare(&entry.ownership.characters, None).is_ok()
}

fn item_advance(before: &items::Ownership, after: &items::Ownership) -> bool {
    let (old, old_known) = match before { items::Ownership::Known(v) => (v, true), items::Ownership::Unknown(v) => (v, false) };
    let (new, new_known) = match after { items::Ownership::Known(v) => (v, true), items::Ownership::Unknown(v) => (v, false) };
    (old_known || !new_known) && old.iter().all(|(id, owner)| new.get(id) == Some(owner))
}
fn character_advance(before: &characters::Ownership, after: &characters::Ownership) -> bool {
    let (old, old_known) = match before { characters::Ownership::Known(v) => (v, true), characters::Ownership::Unknown(v) => (v, false) };
    let (new, new_known) = match after { characters::Ownership::Known(v) => (v, true), characters::Ownership::Unknown(v) => (v, false) };
    (old_known || !new_known) && old.iter().all(|(id, owner)| new.get(id) == Some(owner))
}

fn read_journal(path: &Path) -> Result<Option<Journal>, String> {
    use std::io::Read;
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot read save ownership: {e}")),
    };
    let mut bytes = Vec::new();
    file.take(MAX_RECORD + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_RECORD { return Err("Save ownership record is too large".into()); }
    let journal: Journal = serde_json::from_slice(&bytes).map_err(|e| format!("Invalid save ownership record: {e}"))?;
    if journal.schema != SCHEMA || (journal.previous.is_none() && journal.pending.is_none())
        || journal.previous.iter().chain(&journal.pending).any(|entry| !valid_entry(entry)) {
        return Err("Invalid save ownership record".into());
    }
    if journal.operation == Operation::Replace && journal.pending.is_none() {
        return Err("Invalid save ownership transition".into());
    }
    if let (Some(before), Some(after)) = (&journal.previous, &journal.pending) {
        if before.sha256 == after.sha256 && journal.operation == Operation::Replace && before.ownership != after.ownership {
            return Err("Ambiguous save ownership transition".into());
        }
        if journal.operation == Operation::Advance && (!item_advance(&before.ownership.items, &after.ownership.items)
            || !character_advance(&before.ownership.characters, &after.ownership.characters)) {
            return Err("Invalid save ownership transition".into());
        }
    }
    Ok(Some(journal))
}

fn put_journal(path: &Path, journal: &Journal) -> Result<(), String> {
    let bytes = serde_json::to_vec(journal).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_RECORD { return Err("Save ownership record is too large".into()); }
    super::save_backups::atomic_write(path, &bytes, true)
}

/// Held through inspection and publication. Legacy locks prevent either older
/// journal writer from updating this save concurrently with the shared writer.
pub struct Locked {
    save: PathBuf,
    record: PathBuf,
    item: items::Locked,
    character: characters::Locked,
    _lock: File,
}

/// Read-only check for the shared journal's presence.
pub fn has_record(save: &Path) -> Result<bool, String> {
    items::sibling(save, ".mod-owners.json").try_exists().map_err(|e| format!("Cannot inspect save ownership: {e}"))
}

impl Locked {
    pub fn open(save: &Path) -> Result<Self, String> {
        // Every shared operation takes these in the same order. try_lock fails
        // rather than waiting if a legacy writer is active.
        let item = items::Locked::open(save)?;
        let character = characters::Locked::open(save)?;
        let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(items::sibling(save, ".mod-owners.lock"))
            .map_err(|e| format!("Cannot open save ownership lock: {e}"))?;
        lock.try_lock().map_err(|e| format!("Save ownership is in use: {e}"))?;
        Ok(Self { save: save.into(), record: items::sibling(save, ".mod-owners.json"), item, character, _lock: lock })
    }

    /// The shared journal wins once present; older records remain untouched.
    /// Without it, read both legacy records against the same save preimage.
    pub fn inspect(&self) -> Result<(Option<Vec<u8>>, Option<Ownership>), String> {
        let bytes = items::read_save(&self.save)?;
        if let Some(journal) = read_journal(&self.record)? {
            return match bytes {
                None if journal.previous.is_none() => Ok((None, None)),
                None => Err("The save associated with ownership is missing".into()),
                Some(bytes) => {
                    let hash = items::digest(&bytes);
                    let entry = journal.pending.iter().chain(&journal.previous).find(|entry| entry.sha256 == hash)
                        .ok_or("The save does not match its ownership record")?;
                    Ok((Some(bytes), Some(entry.ownership.clone())))
                }
            };
        }
        let (item_bytes, item) = self.item.inspect()?;
        let (character_bytes, character) = self.character.inspect()?;
        if item_bytes != bytes || character_bytes != bytes { return Err("The save changed during ownership inspection".into()); }
        match (bytes, item, character) {
            (None, None, None) => Ok((None, None)),
            (Some(bytes), Some(items), Some(characters)) => Ok((Some(bytes), Some(Ownership { items, characters }))),
            _ => Err("Incomplete save ownership information".into()),
        }
    }

    pub fn write(&self, expected: Option<&[u8]>, bytes: &[u8], active: Active<'_>, allow_unknown: bool) -> Result<bool, String> {
        if bytes.is_empty() || bytes.len() > MAX_SAVE { return Err("Cartridge save has an invalid size".into()); }
        let (old, owner) = self.inspect()?;
        if old.as_deref() != expected { return Err("The save changed. Inspect it again.".into()); }
        if old.as_ref().is_some_and(|old| old.len() != bytes.len()) { return Err("Cartridge save has an incompatible size".into()); }
        let saved = owner.unwrap_or_else(|| blank(active));
        let next = compatible(&saved, active, allow_unknown)?;
        self.publish(old, Some(saved), bytes, next, Operation::Advance)
    }

    /// Copy the source's actual bytes and both ownership maps. The caller must
    /// preserve any destination backup and its ownership before replacing it.
    pub fn copy_from(&self, source: &Locked, expected: Option<&[u8]>, active: Active<'_>, allow_unknown: bool) -> Result<bool, String> {
        let same_target = self.save.canonicalize().ok().zip(source.save.canonicalize().ok()).is_some_and(|(a, b)| a == b);
        if self.save == source.save || same_target { return Err("Source and destination are the same save".into()); }
        let (source_bytes, source_owner) = source.inspect()?;
        let bytes = source_bytes.ok_or("The source save is missing")?;
        let source_owner = source_owner.ok_or("The source ownership is missing")?;
        let (old, old_owner) = self.inspect()?;
        if old.as_deref() != expected { return Err("The save changed. Inspect it again.".into()); }
        if old.as_ref().is_some_and(|old| old.len() != bytes.len()) { return Err("Cartridge save has an incompatible size".into()); }
        let next = compatible(&source_owner, active, allow_unknown)?;
        if old.as_deref() == Some(bytes.as_slice()) && old_owner.as_ref().is_some_and(|owner| owner != &next) {
            return Err("Identical save bytes have different ownership; cannot safely replace".into());
        }
        self.publish(old, old_owner, &bytes, next, Operation::Replace)
    }

    fn publish(&self, old: Option<Vec<u8>>, old_owner: Option<Ownership>, bytes: &[u8], next: Ownership, operation: Operation) -> Result<bool, String> {
        let previous = old.as_ref().zip(old_owner).map(|(old, ownership)| Entry { sha256: items::digest(old), ownership });
        let pending = Entry { sha256: items::digest(bytes), ownership: next };
        put_journal(&self.record, &Journal { schema: SCHEMA, operation, previous, pending: Some(pending.clone()) })?;
        if items::read_save(&self.save)? != old { return Err("The save changed. Inspect it again.".into()); }
        super::save_backups::atomic_write(&self.save, bytes, old.is_some())?;
        Ok(put_journal(&self.record, &Journal { schema: SCHEMA, operation: Operation::Advance, previous: Some(pending), pending: None }).is_ok())
    }
}

#[cfg(test)]
#[path = "save_mod_owners_tests.rs"]
mod tests;
