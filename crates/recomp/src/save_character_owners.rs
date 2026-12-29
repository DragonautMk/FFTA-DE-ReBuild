//! Transactional character identities for cartridge saves.
//!
//! This backend is not yet connected to game-save writes, copies or backups.
//! Its journal is bound to the exact save bytes, and never treats unrecorded
//! provenance as known. Mod removal is refused because the save may still
//! contain that character's ID.
use gba_core::{asset_pack::CharacterOwner, rom_data::metadata14::{FIRST_AUTHORED_ID, LAST_AUTHORED_ID}};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::{BTreeMap, BTreeSet}, fs::{File, OpenOptions}, path::{Path, PathBuf}};

const SCHEMA: u32 = 1;
const MAX_SAVE: usize = 128 * 1024;
const MAX_RECORD: u64 = 128 * 1024;
pub type Owners = BTreeMap<usize, CharacterOwner>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "characters", rename_all = "snake_case")]
pub enum Ownership {
    Unknown(#[serde(deserialize_with = "read_owners")] Owners),
    Known(#[serde(deserialize_with = "read_owners")] Owners),
}

fn read_owners<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Owners, D::Error> {
    use serde::de::{Error, MapAccess, Visitor};
    struct UniqueOwners;
    impl<'de> Visitor<'de> for UniqueOwners {
        type Value = Owners;
        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result { formatter.write_str("unique character numbers and identities") }
        fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Owners, A::Error> {
            let mut owners = Owners::new();
            while let Some((key, owner)) = entries.next_entry::<String, CharacterOwner>()? {
                let number: usize = key.parse().map_err(A::Error::custom)?;
                if number.to_string() != key || owners.insert(number, owner).is_some() {
                    return Err(A::Error::custom("invalid or duplicate character number"));
                }
            }
            Ok(owners)
        }
    }
    deserializer.deserialize_map(UniqueOwners)
}

fn valid_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= 64 && !key.starts_with(['-', '_'])
        && key.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
}

fn valid_owners(owners: &Owners) -> bool {
    let mut identities = BTreeSet::new();
    owners.iter().all(|(number, owner)| (usize::from(FIRST_AUTHORED_ID)..=usize::from(LAST_AUTHORED_ID)).contains(number)
        && crate::mod_versions::check_id(&owner.mod_id).is_ok() && valid_key(&owner.key) && identities.insert(owner))
}

#[derive(Debug, PartialEq, Eq)]
pub enum Compatibility {
    Known(Owners),
    Unknown(Owners),
    Conflict { number: usize, saved: CharacterOwner, active: CharacterOwner },
    Missing { number: usize, saved: CharacterOwner },
    Moved { saved_number: usize, active_number: usize, owner: CharacterOwner },
}

/// The saved map is conservative: it records identities that may be present,
/// not a scan of the game's internal save format. A missing identity cannot be
/// discarded merely because its mod is disabled.
pub fn compare(saved: &Ownership, active: Option<&Owners>) -> Result<Compatibility, String> {
    let (saved, known) = match saved {
        Ownership::Known(owners) => (owners, true),
        Ownership::Unknown(owners) => (owners, false),
    };
    if !valid_owners(saved) || active.is_some_and(|owners| !valid_owners(owners)) {
        return Err("Invalid character ownership".into());
    }
    let mut combined = saved.clone();
    if let Some(active) = active {
        for (number, old) in saved {
            if let Some(new) = active.get(number) {
                if new != old {
                    return Ok(Compatibility::Conflict { number: *number, saved: old.clone(), active: new.clone() });
                }
            } else if let Some((&new_number, _)) = active.iter().find(|(_, identity)| *identity == old) {
                return Ok(Compatibility::Moved { saved_number: *number, active_number: new_number, owner: old.clone() });
            } else {
                return Ok(Compatibility::Missing { number: *number, saved: old.clone() });
            }
        }
        for (number, owner) in active {
            if let Some((&old_number, _)) = saved.iter().find(|(old_number, old)| *old == owner && **old_number != *number) {
                return Ok(Compatibility::Moved { saved_number: old_number, active_number: *number, owner: owner.clone() });
            }
            combined.insert(*number, owner.clone());
        }
    }
    Ok(if known && active.is_some() { Compatibility::Known(combined) } else { Compatibility::Unknown(combined) })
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

fn sibling(save: &Path, suffix: &str) -> PathBuf {
    let mut name = save.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    save.with_file_name(name)
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn read_save(path: &Path) -> Result<Option<Vec<u8>>, String> {
    use std::io::Read;
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot read cartridge save: {e}")),
    };
    let mut bytes = Vec::new();
    file.take(MAX_SAVE as u64 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.is_empty() || bytes.len() > MAX_SAVE { return Err("Cartridge save has an invalid size".into()); }
    Ok(Some(bytes))
}

fn valid_entry(entry: &Entry) -> bool {
    let digest_ok = entry.sha256.len() == 64 && entry.sha256.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
    digest_ok && match &entry.ownership {
        Ownership::Unknown(owners) | Ownership::Known(owners) => valid_owners(owners),
    }
}

fn read_journal(path: &Path) -> Result<Option<Journal>, String> {
    use std::io::Read;
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot read character ownership: {e}")),
    };
    let mut bytes = Vec::new();
    file.take(MAX_RECORD + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_RECORD { return Err("Character ownership record is too large".into()); }
    let journal: Journal = serde_json::from_slice(&bytes).map_err(|e| format!("Invalid character ownership record: {e}"))?;
    if journal.schema != SCHEMA || (journal.previous.is_none() && journal.pending.is_none())
        || journal.previous.iter().chain(&journal.pending).any(|entry| !valid_entry(entry)) {
        return Err("Invalid character ownership record".into());
    }
    if journal.operation == Operation::Replace && journal.pending.is_none() {
        return Err("Invalid character ownership transition".into());
    }
    if let (Some(before), Some(after)) = (&journal.previous, &journal.pending) {
        if before.sha256 == after.sha256 && journal.operation == Operation::Replace && before.ownership != after.ownership {
            return Err("Ambiguous character ownership transition".into());
        }
        if journal.operation == Operation::Advance {
            match (&before.ownership, &after.ownership) {
                (Ownership::Unknown(_), Ownership::Known(_)) => return Err("Invalid character ownership transition".into()),
                (Ownership::Known(old) | Ownership::Unknown(old), Ownership::Known(new) | Ownership::Unknown(new))
                    if old.iter().any(|(id, owner)| new.get(id) != Some(owner)) => return Err("Invalid character ownership transition".into()),
                _ => {}
            }
        }
    }
    Ok(Some(journal))
}

fn put_journal(path: &Path, journal: &Journal) -> Result<(), String> {
    let bytes = serde_json::to_vec(journal).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_RECORD { return Err("Character ownership record is too large".into()); }
    super::save_backups::atomic_write(path, &bytes, true)
}

/// The lock is held for inspection and publication; its file is never removed.
pub struct Locked { save: PathBuf, record: PathBuf, _lock: File }

impl Locked {
    pub fn open(save: &Path) -> Result<Self, String> {
        let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(sibling(save, ".character-owners.lock"))
            .map_err(|e| format!("Cannot open character ownership lock: {e}"))?;
        lock.try_lock().map_err(|e| format!("Character ownership is in use: {e}"))?;
        Ok(Self { save: save.into(), record: sibling(save, ".character-owners.json"), _lock: lock })
    }

    /// None means no save file. Missing metadata on existing bytes is unknown.
    pub fn inspect(&self) -> Result<(Option<Vec<u8>>, Option<Ownership>), String> {
        let bytes = read_save(&self.save)?;
        let journal = read_journal(&self.record)?;
        match (bytes, journal) {
            (None, None) => Ok((None, None)),
            (None, Some(journal)) if journal.previous.is_none() => Ok((None, None)),
            (None, Some(_)) => Err("The save associated with character ownership is missing".into()),
            (Some(bytes), None) => Ok((Some(bytes), Some(Ownership::Unknown(Owners::new())))),
            (Some(bytes), Some(journal)) => {
                let hash = digest(&bytes);
                let entry = journal.pending.iter().chain(&journal.previous).find(|entry| entry.sha256 == hash)
                    .ok_or("The save does not match its character ownership record")?;
                Ok((Some(bytes), Some(entry.ownership.clone())))
            }
        }
    }

    /// Advance the same save after checking its exact preimage. Unknown
    /// provenance requires explicit caller consent and remains unknown.
    pub fn write(&self, expected: Option<&[u8]>, bytes: &[u8], active: Option<&Owners>, allow_unknown: bool) -> Result<bool, String> {
        if bytes.is_empty() || bytes.len() > MAX_SAVE { return Err("Cartridge save has an invalid size".into()); }
        if active.is_some_and(|owners| !valid_owners(owners)) { return Err("Invalid active character ownership".into()); }
        let (old, owner) = self.inspect()?;
        if old.as_deref() != expected { return Err("The save changed. Inspect it again.".into()); }
        if old.as_ref().is_some_and(|old| old.len() != bytes.len()) { return Err("Cartridge save has an incompatible size".into()); }
        let saved = owner.unwrap_or_else(|| if active.is_some() { Ownership::Known(Owners::new()) } else { Ownership::Unknown(Owners::new()) });
        let next = Self::compatible(&saved, active, allow_unknown)?;
        self.publish(old, Some(saved), bytes, next, Operation::Advance)
    }

    fn compatible(saved: &Ownership, active: Option<&Owners>, allow_unknown: bool) -> Result<Ownership, String> {
        let reservations = match saved { Ownership::Known(owners) | Ownership::Unknown(owners) => owners };
        if active.is_none() && !reservations.is_empty() {
            return Err("Cannot verify saved character IDs without active character ownership metadata".into());
        }
        Ok(match compare(saved, active)? {
            Compatibility::Known(owners) => Ownership::Known(owners),
            Compatibility::Unknown(owners) if allow_unknown => Ownership::Unknown(owners),
            Compatibility::Unknown(_) => return Err("Character ownership is unknown; explicit confirmation is required".into()),
            Compatibility::Conflict { number, saved, active } => return Err(format!("Character {number:04} belongs to {:?}:{:?}, but the active pack assigns it to {:?}:{:?}", saved.mod_id, saved.key, active.mod_id, active.key)),
            Compatibility::Missing { number, saved } => return Err(format!("Character {number:04} from {:?}:{:?} is missing; restore its mod before loading this save", saved.mod_id, saved.key)),
            Compatibility::Moved { saved_number, active_number, owner } => return Err(format!("Character {:?}:{:?} changed from {saved_number:04} to {active_number:04}; restore its original ID", owner.mod_id, owner.key)),
        })
    }

    /// Copy a locked source save with its actual provenance. The caller must
    /// separately preserve the destination backup together with its provenance.
    pub fn copy_from(&self, source: &Locked, expected: Option<&[u8]>, active: Option<&Owners>, allow_unknown: bool) -> Result<bool, String> {
        let same_target = self.save.canonicalize().ok().zip(source.save.canonicalize().ok()).is_some_and(|(a, b)| a == b);
        if self.save == source.save || same_target { return Err("Source and destination are the same save".into()); }
        let (source_bytes, source_owner) = source.inspect()?;
        let bytes = source_bytes.ok_or("The source save is missing")?;
        let source_owner = source_owner.ok_or("The source ownership is missing")?;
        let (old, old_owner) = self.inspect()?;
        if old.as_deref() != expected { return Err("The save changed. Inspect it again.".into()); }
        if old.as_ref().is_some_and(|old| old.len() != bytes.len()) { return Err("Cartridge save has an incompatible size".into()); }
        let next = Self::compatible(&source_owner, active, allow_unknown)?;
        if old.as_deref() == Some(bytes.as_slice()) && old_owner.as_ref().is_some_and(|owner| owner != &next) {
            return Err("Identical save bytes have different character ownership; cannot safely replace".into());
        }
        self.publish(old, old_owner, &bytes, next, Operation::Replace)
    }

    fn publish(&self, old: Option<Vec<u8>>, old_owner: Option<Ownership>, bytes: &[u8], next: Ownership, operation: Operation) -> Result<bool, String> {
        let previous = old.as_ref().zip(old_owner).map(|(old, ownership)| Entry { sha256: digest(old), ownership });
        let pending = Entry { sha256: digest(bytes), ownership: next };
        put_journal(&self.record, &Journal { schema: SCHEMA, operation, previous, pending: Some(pending.clone()) })?;
        if read_save(&self.save)? != old { return Err("The save changed. Inspect it again.".into()); }
        super::save_backups::atomic_write(&self.save, bytes, old.is_some())?;
        Ok(put_journal(&self.record, &Journal { schema: SCHEMA, operation: Operation::Advance, previous: Some(pending), pending: None }).is_ok())
    }
}

#[cfg(test)]
#[path = "save_character_owners_tests.rs"]
mod tests;
