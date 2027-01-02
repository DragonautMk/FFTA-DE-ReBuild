//! One transaction for item and character identities associated with a save.
//!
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
    pub race_binding: Option<[u8; 32]>,
    pub stock_race_transport: bool,
    pub items: Option<&'a items::Owners>,
    pub characters: Option<&'a characters::Owners>,
    pub clan_capacity: u32,
    pub paged_characters: bool,
}

impl<'a> Active<'a> {
    pub fn from_pack(pack: Option<&'a gba_core::asset_pack::AssetPack>) -> Self {
        Self {
            race_binding: pack.and_then(|pack| pack.race_binding()).copied(),
            stock_race_transport: pack.is_some_and(gba_core::asset_pack::AssetPack::uses_stock_race_transport),
            items: pack.and_then(|pack| pack.item_owners()),
            characters: pack.and_then(|pack| pack.character_owners()),
            clan_capacity: pack.map_or(gba_core::ffta_units::CLAN_SLOTS, |pack| pack.clan_capacity()),
            paged_characters: pack.is_some_and(gba_core::asset_pack::AssetPack::uses_paged_characters),
        }
    }
}

impl Active<'_> {
    pub fn has_characters(self) -> bool {
        self.paged_characters || self.characters.is_some_and(|owners| !owners.is_empty())
    }

    pub fn validate_layout(self, bytes: &[u8]) -> Result<(), String> {
        use gba_core::rom_data::{clan_fifty_save, clan_save_assets::NEXT_CLAN_CAPACITY};
        if let Some(binding) = self.race_binding.filter(|_| self.clan_capacity != NEXT_CLAN_CAPACITY) {
            return gba_core::rom_data::race_save_probe::validate_binding_for_layout(bytes, &binding, self.stock_race_transport);
        }
        if bytes.len() == gba_core::rom_data::clan_fifty_save::PAGED_CARTRIDGE_BYTES && !self.paged_characters {
            return Err("This cartridge save needs its paged character profile".into());
        }
        gba_core::rom_data::clan_save_assets::validate_cartridge_layout(bytes, self.clan_capacity)?;
        if self.clan_capacity == NEXT_CLAN_CAPACITY {
            clan_fifty_save::validate_race_binding(bytes, self.race_binding.as_ref())?;
        }
        Ok(())
    }

    fn validate_replacement(self, old: Option<&[u8]>, bytes: &[u8]) -> Result<(), String> {
        if self.race_binding.is_some() || self.paged_characters || self.clan_capacity == gba_core::rom_data::clan_save_assets::NEXT_CLAN_CAPACITY {
            self.validate_layout(bytes)?;
            if let Some(old) = old {
                self.validate_layout(old)?;
            }
        } else if old.is_some_and(|old| old.len() != bytes.len()) {
            return Err("Cartridge save has an incompatible size".into());
        }
        Ok(())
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
        items::Compatibility::Unknown(_) => return Err("Item ownership is unknown. Use an empty save slot or recover the matching ownership record.".into()),
        items::Compatibility::Conflict { number, saved, active } => return Err(format!("Item {number:04} belongs to {saved:?}, but the active pack assigns it to {active:?}")),
    };
    let reservations = match &saved.characters { characters::Ownership::Known(owners) | characters::Ownership::Unknown(owners) => owners };
    if active.characters.is_none() && !reservations.is_empty() {
        return Err("Cannot verify saved character IDs without active character ownership metadata".into());
    }
    let character_ownership = match characters::compare(&saved.characters, active.characters)? {
        characters::Compatibility::Known(owners) => characters::Ownership::Known(owners),
        characters::Compatibility::Unknown(owners) if allow_unknown => characters::Ownership::Unknown(owners),
        characters::Compatibility::Unknown(_) => return Err("Character ownership is unknown. Use an empty save slot or recover the matching ownership record.".into()),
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
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err("Save ownership record is not a regular file".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot read save ownership: {e}")),
    }
    let file = File::open(path).map_err(|e| format!("Cannot read save ownership: {e}"))?;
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
    sidecar_exists(save, ".mod-owners.json")
}

pub fn sidecar_exists(save: &Path, suffix: &str) -> Result<bool, String> {
    match std::fs::symlink_metadata(items::sibling(save, suffix)) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("Cannot inspect save ownership: {e}")),
    }
}

/// Take the same lock as the journal before publishing raw cartridge bytes.
pub fn lock_save(save: &Path) -> Result<File, String> {
    let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(items::sibling(save, ".mod-owners.lock"))
        .map_err(|e| format!("Cannot open save ownership lock: {e}"))?;
    lock.try_lock().map_err(|e| format!("Save ownership is in use: {e}"))?;
    Ok(lock)
}

/// A separate alias could otherwise bypass the ledger attached to a filename.
fn validate_save_path(save: &Path) -> Result<(), String> {
    let metadata = match std::fs::symlink_metadata(save) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("Cannot inspect cartridge save: {e}")),
    };
    if !metadata.is_file() {
        return Err("An ownership-aware save must be a regular file. Select its original path.".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 {
            return Err("An ownership-aware save cannot have hard links. Select an independent save file.".into());
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err("An ownership-aware save cannot be a Windows reparse point. Select its original path.".into());
        }
    }
    Ok(())
}

impl Locked {
    pub fn open(save: &Path) -> Result<Self, String> {
        validate_save_path(save)?;
        // Every shared operation takes these in the same order. try_lock fails
        // rather than waiting if a legacy writer is active.
        let item = items::Locked::open(save)?;
        let character = characters::Locked::open(save)?;
        let lock = lock_save(save)?;
        Ok(Self { save: save.into(), record: items::sibling(save, ".mod-owners.json"), item, character, _lock: lock })
    }

    /// The shared journal wins once present; older records remain untouched.
    /// Without it, read both legacy records against the same save preimage.
    pub fn inspect(&self) -> Result<(Option<Vec<u8>>, Option<Ownership>), String> {
        validate_save_path(&self.save)?;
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
        active.validate_replacement(old.as_deref(), bytes)?;
        let saved = owner.unwrap_or_else(|| blank(active));
        let next = compatible(&saved, active, allow_unknown)?;
        self.publish(old, Some(saved), bytes, next, Operation::Advance)
    }

    /// Copy the source's actual bytes and both ownership maps. The caller must
    /// preserve any destination backup and its ownership before replacing it.
    pub fn copy_from(&self, source: &Locked, expected: Option<&[u8]>, active: Active<'_>, allow_unknown: bool) -> Result<bool, String> {
        self.copy_from_checked(source, None, expected, active, allow_unknown)
    }

    /// Also require the source bytes previously observed by the caller. This
    /// keeps a prepared boot or backup name consistent with the bytes copied.
    pub fn copy_from_checked(&self, source: &Locked, expected_source: Option<&[u8]>, expected: Option<&[u8]>, active: Active<'_>, allow_unknown: bool) -> Result<bool, String> {
        let same_target = self.save.canonicalize().ok().zip(source.save.canonicalize().ok()).is_some_and(|(a, b)| a == b);
        if self.save == source.save || same_target { return Err("Source and destination are the same save".into()); }
        let (source_bytes, source_owner) = source.inspect()?;
        let bytes = source_bytes.ok_or("The source save is missing")?;
        if expected_source.is_some_and(|expected| expected != bytes.as_slice()) { return Err("The source save changed. Inspect it again.".into()); }
        let source_owner = source_owner.ok_or("The source ownership is missing")?;
        let (old, old_owner) = self.inspect()?;
        if old.as_deref() != expected { return Err("The save changed. Inspect it again.".into()); }
        active.validate_replacement(old.as_deref(), &bytes)?;
        let next = compatible(&source_owner, active, allow_unknown)?;
        if old.as_deref() == Some(bytes.as_slice()) && old_owner.as_ref().is_some_and(|owner| owner != &next) {
            return Err("Identical save bytes have different ownership; cannot safely replace".into());
        }
        self.publish(old, old_owner, &bytes, next, Operation::Replace)
    }

    /// Archive a verified save with its exact provenance. Active mods will
    /// only become reservations when the game writes live progress.
    pub fn archive_from(&self, source: &Locked, expected_source: &[u8]) -> Result<(), String> {
        let (bytes, ownership) = source.inspect()?;
        if bytes.as_deref() != Some(expected_source) {
            return Err("The save changed during backup".into());
        }
        let ownership = ownership.ok_or("Save ownership is missing")?;
        if self.inspect()?.0.is_some() {
            return Err("The backup destination already exists".into());
        }
        self.publish(None, None, expected_source, ownership, Operation::Replace)?;
        Ok(())
    }

    /// Copy current in-memory cartridge bytes without first changing the
    /// source file. The caller must protect an existing destination backup.
    pub fn copy_live_from(&self, source: &Locked, expected_source: Option<&[u8]>, bytes: &[u8], expected: Option<&[u8]>, active: Active<'_>, allow_unknown: bool) -> Result<bool, String> {
        let same_target = self.save.canonicalize().ok().zip(source.save.canonicalize().ok()).is_some_and(|(a, b)| a == b);
        if self.save == source.save || same_target { return Err("Source and destination are the same save".into()); }
        if bytes.is_empty() || bytes.len() > MAX_SAVE { return Err("Cartridge save has an invalid size".into()); }
        let (source_bytes, source_owner) = source.inspect()?;
        if source_bytes.as_deref() != expected_source { return Err("The source save changed. Inspect it again.".into()); }
        active.validate_replacement(source_bytes.as_deref(), bytes)?;
        let source_owner = source_owner.unwrap_or_else(|| blank(active));
        let next = compatible(&source_owner, active, allow_unknown)?;
        let (old, old_owner) = self.inspect()?;
        if old.as_deref() != expected { return Err("The save changed. Inspect it again.".into()); }
        active.validate_replacement(old.as_deref(), bytes)?;
        if old.as_deref() == Some(bytes) && old_owner.as_ref().is_some_and(|owner| owner != &next) {
            return Err("Identical save bytes have different ownership; cannot safely replace".into());
        }
        self.publish(old, old_owner, bytes, next, Operation::Replace)
    }

    fn publish(&self, old: Option<Vec<u8>>, old_owner: Option<Ownership>, bytes: &[u8], next: Ownership, operation: Operation) -> Result<bool, String> {
        let previous = old.as_ref().zip(old_owner).map(|(old, ownership)| Entry { sha256: items::digest(old), ownership });
        let pending = Entry { sha256: items::digest(bytes), ownership: next };
        put_journal(&self.record, &Journal { schema: SCHEMA, operation, previous, pending: Some(pending.clone()) })?;
        validate_save_path(&self.save)?;
        if items::read_save(&self.save)? != old { return Err("The save changed. Inspect it again.".into()); }
        super::save_backups::atomic_write(&self.save, bytes, old.is_some())?;
        Ok(put_journal(&self.record, &Journal { schema: SCHEMA, operation: Operation::Advance, previous: Some(pending), pending: None }).is_ok())
    }
}

/// Tracks the exact on-disk save observed by a running session.
pub struct Session {
    race_binding: Option<[u8; 32]>,
    stock_race_transport: bool,
    path: PathBuf,
    expected: Option<Vec<u8>>,
    items: Option<items::Owners>,
    characters: Option<characters::Owners>,
    clan_capacity: u32,
    paged_characters: bool,
    allow_unknown: bool,
}

impl Session {
    pub fn begin(path: &Path, expected: Option<&[u8]>, active: Active<'_>, allow_unknown: bool) -> Result<Self, String> {
        let ledger = Locked::open(path)?;
        let (bytes, ownership) = ledger.inspect()?;
        if bytes.as_deref() != expected { return Err("The save changed. Inspect it again.".into()); }
        if let Some(bytes) = &bytes { active.validate_layout(bytes)?; }
        compatible(&ownership.unwrap_or_else(|| blank(active)), active, allow_unknown)?;
        Ok(Self {
            race_binding: active.race_binding,
            stock_race_transport: active.stock_race_transport,
            path: path.into(), expected: bytes, items: active.items.cloned(),
            characters: active.characters.cloned(), clan_capacity: active.clan_capacity, allow_unknown,
            paged_characters: active.paged_characters,
        })
    }

    pub fn active(&self) -> Active<'_> {
        Active { items: self.items.as_ref(), characters: self.characters.as_ref(), clan_capacity: self.clan_capacity, paged_characters: self.paged_characters, race_binding: self.race_binding, stock_race_transport: self.stock_race_transport }
    }
    pub fn allow_unknown(&self) -> bool { self.allow_unknown }
    pub fn path(&self) -> &Path { &self.path }
    pub fn expected(&self) -> Option<&[u8]> { self.expected.as_deref() }

    pub fn verify(&self) -> Result<(), String> {
        let ledger = Locked::open(&self.path)?;
        let (bytes, ownership) = ledger.inspect()?;
        if bytes != self.expected { return Err("The save changed. Inspect it again.".into()); }
        compatible(&ownership.unwrap_or_else(|| blank(self.active())), self.active(), self.allow_unknown)?;
        Ok(())
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<bool, String> {
        let ledger = Locked::open(&self.path)?;
        let clean = ledger.write(self.expected(), bytes, self.active(), self.allow_unknown)?;
        self.expected = Some(bytes.to_vec());
        Ok(clean)
    }

    pub fn restart(&mut self, machine: &mut gba_core::Machine, boot: &[u8]) -> Result<(), String> {
        let bytes = machine.bus.save_data().ok_or("This cartridge has no save memory")?;
        let fresh = super::save_backups::prepare_boot(machine, boot, Some(bytes))?;
        self.write(bytes)?;
        *machine = fresh;
        Ok(())
    }

    pub fn restore(&mut self, backups: &super::save_backups::Backups, generation: u64, machine: &mut gba_core::Machine, boot: &[u8]) -> Result<(), String> {
        if backups.source() != self.path() {
            return Err("The backup belongs to a different save slot".into());
        }
        let bytes = backups.restore_owned(generation, machine, boot, self.expected(), self.active(), self.allow_unknown)?;
        self.expected = Some(bytes);
        Ok(())
    }
}

#[cfg(test)]
#[path = "save_mod_owners_tests.rs"]
mod tests;
