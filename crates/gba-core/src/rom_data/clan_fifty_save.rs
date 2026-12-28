//! Experimental storage for the 26 records beyond the original clan.
//!
//! This is an isolated codec, not a cartridge or mod integration. The caller
//! must supply the *verified logical save image* assembled by the game's Flash
//! loader, not a guessed contiguous range of physical Flash sectors. The caller
//! must also serialize unit names using the original game helpers.
use super::clan_save_assets::{
    FIFTY_IMAGE_BYTES, FIFTY_LOADED, FIFTY_MARKER, FIFTY_MARKER_OFFSET, FIFTY_REQUEST, FIFTY_STAGE,
    NEXT_CLAN_CAPACITY, SAVE_BUFFER,
};
use crate::{
    backup::BackupKind,
    ffta_units::{CLAN_SLOTS, SLOT_STRIDE},
    mem::MemMap,
};
use sha2::{Digest, Sha256};

pub const LOGICAL_SLOTS: usize = 3;
pub const ROSTER_BYTES: usize = ((NEXT_CLAN_CAPACITY - CLAN_SLOTS) * SLOT_STRIDE) as usize;
const LEGACY_EXTRA_BYTES: usize = 3 * SLOT_STRIDE as usize;
const HEADER_BYTES: usize = 64;
const RECORD_META: usize = 48;
const DIGEST_BYTES: usize = 32;
const RECORD_BYTES: usize = RECORD_META + ROSTER_BYTES + DIGEST_BYTES;
pub const STORAGE_BYTES: usize = HEADER_BYTES + LOGICAL_SLOTS * 2 * RECORD_BYTES;
pub const FLASH_BYTES: usize = 0x10000;
pub const CARTRIDGE_BYTES: usize = FLASH_BYTES + STORAGE_BYTES;
const BACKUP_HASH: usize = CARTRIDGE_BYTES * 2;
const BACKING_BYTES: usize = BACKUP_HASH + DIGEST_BYTES + 1;
const TRANSACTION_FLAG: usize = BACKING_BYTES - 1;
const IDLE: u8 = 0;
const WRITING: u8 = 1;
const ROSTER_READY: u8 = 2;
const MAGIC: &[u8; 8] = b"FFTA50X1";
const RECORD_MAGIC: &[u8; 8] = b"FFTA50R1";
const EMPTY: u8 = 0xff;

/// A checked in-memory extension. Publishing it with the original Flash data
/// requires a single atomic transaction owned by the eventual integration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiftySave {
    bytes: Vec<u8>,
}

/// A legacy roster already decoded and verified by the guest save reader.
pub enum LegacyRoster<'a> {
    Stock,
    TwentySeven(&'a [u8]),
}

/// Prepare experimental cartridge storage on a fresh EUR machine. The guest
/// save hooks, frontend migration, and durable publication are still required
/// before this may be exposed as a playable mod.
pub fn prepare_cartridge(bus: &mut MemMap) -> Result<(), String> {
    if bus.frames != 0 || bus.clock != 0 || bus.backup != BackupKind::Flash64 {
        return Err("The 50-member cartridge requires a fresh 64 KiB Flash machine".into());
    }
    if bus
        .flash
        .as_ref()
        .is_none_or(|flash| flash.data.len() != FLASH_BYTES)
    {
        return Err("The 50-member cartridge requires an unmodified Flash device".into());
    }
    super::clan_save_assets::prepare_workspace_for_capacity(bus, NEXT_CLAN_CAPACITY)?;
    let data = &mut bus.flash.as_mut().unwrap().data;
    data.extend_from_slice(FiftySave::default().as_bytes());
    let committed = data.clone();
    let check = digest(&committed);
    data.extend_from_slice(&committed);
    data.extend_from_slice(&check);
    data.push(IDLE);
    Ok(())
}

pub(crate) fn is_prepared(bus: &MemMap) -> bool {
    bus.backup == BackupKind::Flash64
        && super::clan_save_assets::has_fifty_workspace(bus)
        && bus
            .flash
            .as_ref()
            .is_some_and(|flash| flash.data.len() == BACKING_BYTES)
}

/// A pending transaction exposes only the previously committed image to the
/// frontend, including periodic autosaves and controlled shutdown.
pub(crate) fn committed_cartridge(bus: &MemMap) -> Option<&[u8]> {
    let data = &bus.flash.as_ref()?.data;
    match data[TRANSACTION_FLAG] {
        IDLE => Some(&data[..CARTRIDGE_BYTES]),
        WRITING | ROSTER_READY if backup_valid(data) => {
            Some(&data[CARTRIDGE_BYTES..CARTRIDGE_BYTES * 2])
        }
        _ => None,
    }
}

pub(crate) fn validate_snapshot(bus: &MemMap) -> Result<(), String> {
    let data = &bus.flash.as_ref().ok_or("Missing Flash device")?.data;
    if data.len() != BACKING_BYTES
        || !matches!(data[TRANSACTION_FLAG], IDLE | WRITING | ROSTER_READY)
        || !backup_valid(data)
    {
        return Err("Invalid 50-member cartridge transaction".into());
    }
    FiftySave::decode(&data[FLASH_BYTES..CARTRIDGE_BYTES])?;
    FiftySave::decode(&data[CARTRIDGE_BYTES + FLASH_BYTES..CARTRIDGE_BYTES * 2])?;
    Ok(())
}

fn backup_valid(data: &[u8]) -> bool {
    digest(&data[CARTRIDGE_BYTES..BACKUP_HASH]) == data[BACKUP_HASH..BACKUP_HASH + DIGEST_BYTES]
}

fn update_backup(data: &mut [u8]) {
    data.copy_within(..CARTRIDGE_BYTES, CARTRIDGE_BYTES);
    let check = digest(&data[CARTRIDGE_BYTES..BACKUP_HASH]);
    data[BACKUP_HASH..BACKUP_HASH + DIGEST_BYTES].copy_from_slice(&check);
}

/// Start staging Flash writes while retaining a complete committed copy.
pub fn begin_transaction(bus: &mut MemMap) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    validate_snapshot(bus)?;
    let data = &mut bus.flash.as_mut().unwrap().data;
    if data[TRANSACTION_FLAG] != IDLE {
        return Err("A clan save transaction is already active".into());
    }
    update_backup(data);
    data[TRANSACTION_FLAG] = WRITING;
    Ok(())
}

/// Publish the staged in-memory image only after a roster was staged too.
pub fn commit_transaction(bus: &mut MemMap) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    validate_snapshot(bus)?;
    let data = &mut bus.flash.as_mut().unwrap().data;
    if data[TRANSACTION_FLAG] != ROSTER_READY {
        return Err("The clan save transaction has no staged roster".into());
    }
    data[TRANSACTION_FLAG] = IDLE;
    Ok(())
}

/// Restore the previously committed image after a failed guest save.
pub fn abort_transaction(bus: &mut MemMap) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    let data = &mut bus.flash.as_mut().unwrap().data;
    if !matches!(data[TRANSACTION_FLAG], WRITING | ROSTER_READY) {
        return Err("No clan save transaction is active".into());
    }
    if !backup_valid(data) {
        return Err("The committed clan save backup is damaged".into());
    }
    FiftySave::decode(&data[CARTRIDGE_BYTES + FLASH_BYTES..CARTRIDGE_BYTES * 2])?;
    data.copy_within(CARTRIDGE_BYTES..CARTRIDGE_BYTES * 2, 0);
    data[TRANSACTION_FLAG] = IDLE;
    Ok(())
}

/// Restore a legacy Flash image or an image with a checked extension. The
/// guest remains responsible for validating the original Flash contents.
pub(crate) fn load_cartridge(bus: &mut MemMap, bytes: &[u8]) -> Result<(), String> {
    let tail = match bytes.len() {
        FLASH_BYTES => {
            super::clan_save_assets::validate_flash_layout(bytes, true)?;
            FiftySave::default()
        }
        CARTRIDGE_BYTES => FiftySave::decode(&bytes[FLASH_BYTES..])?,
        _ => return Err("Invalid 50-member cartridge save size".into()),
    };
    let flash = bus.flash.as_mut().ok_or("Missing Flash device")?;
    if flash.data.len() != BACKING_BYTES || flash.data[TRANSACTION_FLAG] != IDLE {
        return Err("The 50-member cartridge is not prepared".into());
    }
    flash.data[..FLASH_BYTES].copy_from_slice(&bytes[..FLASH_BYTES]);
    flash.data[FLASH_BYTES..CARTRIDGE_BYTES].copy_from_slice(tail.as_bytes());
    update_backup(&mut flash.data);
    Ok(())
}

/// Store serialized guest records after the corresponding logical save has
/// been verified. Guest hooks and durable publication are not implemented.
pub fn store_roster(
    bus: &mut MemMap,
    slot: usize,
    logical: &[u8],
    roster: &[u8],
) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    let flash = bus.flash.as_mut().unwrap();
    if !matches!(flash.data[TRANSACTION_FLAG], WRITING | ROSTER_READY) {
        return Err("No clan save transaction is active".into());
    }
    let mut store = FiftySave::decode(&flash.data[FLASH_BYTES..CARTRIDGE_BYTES])?;
    store.put(slot, logical, roster)?;
    flash.data[FLASH_BYTES..CARTRIDGE_BYTES].copy_from_slice(store.as_bytes());
    flash.data[TRANSACTION_FLAG] = ROSTER_READY;
    Ok(())
}

/// Import verified legacy records into an unused experimental slot.
pub fn import_legacy_roster(
    bus: &mut MemMap,
    slot: usize,
    logical: &[u8],
    legacy: LegacyRoster<'_>,
) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    let flash = bus.flash.as_mut().unwrap();
    if !matches!(flash.data[TRANSACTION_FLAG], WRITING | ROSTER_READY) {
        return Err("No clan save transaction is active".into());
    }
    let mut store = FiftySave::decode(&flash.data[FLASH_BYTES..CARTRIDGE_BYTES])?;
    store.import_legacy(slot, logical, legacy)?;
    flash.data[FLASH_BYTES..CARTRIDGE_BYTES].copy_from_slice(store.as_bytes());
    flash.data[TRANSACTION_FLAG] = ROSTER_READY;
    Ok(())
}

/// Read a serialized roster after the guest has verified the logical save.
pub fn read_roster(bus: &MemMap, slot: usize, logical: &[u8]) -> Result<Option<Vec<u8>>, String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    let flash = bus.flash.as_ref().unwrap();
    if flash.data[TRANSACTION_FLAG] != IDLE {
        return Err("A clan save transaction is active".into());
    }
    let store = FiftySave::decode(&flash.data[FLASH_BYTES..CARTRIDGE_BYTES])?;
    Ok(store.get(slot, logical)?.map(<[u8]>::to_vec))
}

pub(super) const BEGIN: u32 = 1;
pub(super) const COMMIT: u32 = 2;
pub(super) const ABORT: u32 = 3;
pub(super) const READ: u32 = 4;

/// Serve a storage request of the save hooks. The low byte selects the
/// operation and the next one the logical slot. The result word is 1 only
/// after the whole operation succeeded.
pub(crate) fn serve_request(bus: &mut MemMap, request: u32) {
    let result = run_request(bus, request & 0xff, (request >> 8) as usize);
    if let Err(error) = &result {
        eprintln!("[clan] Save request {request:#x} failed: {error}");
    }
    let done = u32::from(result.is_ok());
    let at = workspace(bus, FIFTY_REQUEST + 4, 4).expect("the request has a result word");
    bus.ewram[at].copy_from_slice(&done.to_le_bytes());
}

fn workspace(bus: &MemMap, address: u32, bytes: usize) -> Result<std::ops::Range<usize>, String> {
    let start = bus
        .ewram_offset(address, bytes)
        .ok_or("The 50-member workspace is not prepared")?;
    Ok(start..start + bytes)
}

fn run_request(bus: &mut MemMap, operation: u32, slot: usize) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    let image = workspace(bus, SAVE_BUFFER, FIFTY_IMAGE_BYTES as usize)?;
    let stage = workspace(bus, FIFTY_STAGE, ROSTER_BYTES)?;
    let loaded = workspace(bus, FIFTY_LOADED, ROSTER_BYTES)?;
    let digest_at = image.start + FIFTY_MARKER_OFFSET as usize + FIFTY_MARKER.len();
    let active = bus.flash.as_ref().unwrap().data[TRANSACTION_FLAG] != IDLE;
    match operation {
        BEGIN => {
            // A reset between two requests leaves the previous one open.
            if active {
                abort_transaction(bus)?;
            }
            begin_transaction(bus)?;
            let check = digest(&bus.ewram[stage]);
            let marker = image.start + FIFTY_MARKER_OFFSET as usize;
            bus.ewram[marker..digest_at].copy_from_slice(&FIFTY_MARKER);
            bus.ewram[digest_at..image.end].copy_from_slice(&check);
            Ok(())
        }
        COMMIT => {
            let roster = bus.ewram[stage].to_vec();
            let logical = bus.ewram[image].to_vec();
            store_roster(bus, slot, &logical, &roster)?;
            commit_transaction(bus)
        }
        ABORT => abort_transaction(bus),
        READ => {
            let logical = bus.ewram[image].to_vec();
            let roster = read_roster(bus, slot, &logical)?
                .ok_or("The save has no records for its additional clan members")?;
            if digest(&roster) != logical[logical.len() - DIGEST_BYTES..] {
                return Err("The additional clan members belong to another save".into());
            }
            bus.ewram[loaded].copy_from_slice(&roster);
            Ok(())
        }
        _ => Err("Unknown clan storage request".into()),
    }
}

#[derive(Clone, Copy)]
struct Record<'a> {
    generation: u64,
    logical_hash: &'a [u8],
    roster: &'a [u8],
}

fn digest(data: &[u8]) -> [u8; DIGEST_BYTES] {
    Sha256::digest(data).into()
}

fn record_offset(slot: usize, copy: usize) -> usize {
    HEADER_BYTES + (slot * 2 + copy) * RECORD_BYTES
}

fn logical_digest(slot: usize, logical: &[u8]) -> Result<[u8; DIGEST_BYTES], String> {
    if slot >= LOGICAL_SLOTS || logical.len() < 0x17 || logical.len() > 0x4000 {
        return Err("Invalid logical clan save slot or length".into());
    }
    let mut hasher = Sha256::new();
    hasher.update(b"FFTA50 logical save v1\0");
    hasher.update([slot as u8]);
    hasher.update((logical.len() as u32).to_le_bytes());
    // The EUR Flash loader clears the five sector-list bytes before checking
    // the game's checksum (0813F764..0813F76C). The writer's buffer contains
    // the chosen physical sectors, so these bytes are not logical save data.
    hasher.update(&logical[..0x12]);
    hasher.update([0; 5]);
    hasher.update(&logical[0x17..]);
    Ok(hasher.finalize().into())
}

impl Default for FiftySave {
    fn default() -> Self {
        let mut bytes = vec![EMPTY; STORAGE_BYTES];
        bytes[..HEADER_BYTES].fill(0);
        bytes[..8].copy_from_slice(MAGIC);
        let check = digest(&bytes[..32]);
        bytes[32..64].copy_from_slice(&check);
        Self { bytes }
    }
}

impl FiftySave {
    /// Validate every slot before accepting bytes from storage.
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() != STORAGE_BYTES {
            return Err("Invalid 50-member clan extension size".into());
        }
        if &bytes[..8] != MAGIC || digest(&bytes[..32]) != bytes[32..64] {
            return Err("Invalid 50-member clan extension header".into());
        }
        let result = Self {
            bytes: bytes.to_vec(),
        };
        for slot in 0..LOGICAL_SLOTS {
            let first = result.record(slot, 0)?;
            let second = result.record(slot, 1)?;
            let header_offset = 8 + slot * 8;
            let latest =
                u64::from_le_bytes(bytes[header_offset..header_offset + 8].try_into().unwrap());
            if latest == 0 && (first.is_some() || second.is_some())
                || latest != 0
                    && ![first, second]
                        .iter()
                        .flatten()
                        .any(|r| r.generation == latest)
                || [first, second]
                    .iter()
                    .flatten()
                    .any(|r| r.generation > latest)
            {
                return Err("Incomplete 50-member clan slot".into());
            }
            if let (Some(a), Some(b)) = (first, second) {
                if a.generation == b.generation {
                    return Err("Ambiguous 50-member clan generations".into());
                }
                if a.logical_hash == b.logical_hash && a.roster != b.roster {
                    return Err("One logical save has conflicting clan rosters".into());
                }
            }
        }
        Ok(result)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    fn record(&self, slot: usize, copy: usize) -> Result<Option<Record<'_>>, String> {
        let start = record_offset(slot, copy);
        let data = &self.bytes[start..start + RECORD_BYTES];
        if data.iter().all(|&b| b == EMPTY) {
            return Ok(None);
        }
        let check_start = RECORD_META + ROSTER_BYTES;
        if &data[..8] != RECORD_MAGIC || digest(&data[..check_start]) != data[check_start..] {
            return Err("Damaged 50-member clan slot".into());
        }
        let generation = u64::from_le_bytes(data[8..16].try_into().unwrap());
        if generation == 0 {
            return Err("Invalid 50-member clan generation".into());
        }
        Ok(Some(Record {
            generation,
            logical_hash: &data[16..48],
            roster: &data[RECORD_META..check_start],
        }))
    }

    /// Find a record belonging to exactly this logical save; never silently
    /// substitute a different save generation or a damaged record.
    pub fn get(&self, slot: usize, logical: &[u8]) -> Result<Option<&[u8]>, String> {
        let expected = logical_digest(slot, logical)?;
        let records = [self.record(slot, 0)?, self.record(slot, 1)?];
        let mut latest: Option<Record<'_>> = None;
        for record in records.iter().flatten().copied() {
            if record.logical_hash == expected
                && latest.is_none_or(|old| record.generation > old.generation)
            {
                latest = Some(record);
            }
        }
        if let Some(record) = latest {
            Ok(Some(record.roster))
        } else if records.iter().any(Option::is_some) {
            Err("No clan records match this logical save generation".into())
        } else {
            Ok(None)
        }
    }

    /// Prepare a new generation in memory, retaining the preceding one. Any
    /// error leaves this value unchanged. The caller owns durable publication.
    pub fn put(&mut self, slot: usize, logical: &[u8], roster: &[u8]) -> Result<(), String> {
        let logical_hash = logical_digest(slot, logical)?;
        if roster.len() != ROSTER_BYTES {
            return Err("Invalid 50-member clan roster length".into());
        }
        let first = self.record(slot, 0)?;
        let second = self.record(slot, 1)?;
        for existing in [first, second].iter().flatten() {
            if existing.logical_hash == logical_hash {
                return if existing.roster == roster {
                    Ok(())
                } else {
                    Err("One logical save cannot identify different clan rosters".into())
                };
            }
        }
        let a = first.map_or(0, |record| record.generation);
        let b = second.map_or(0, |record| record.generation);
        let generation = a.max(b).checked_add(1).ok_or("Clan generation exhausted")?;
        let copy = usize::from(a > b);
        let mut next = self.bytes.clone();
        let start = record_offset(slot, copy);
        let data = &mut next[start..start + RECORD_BYTES];
        data[..8].copy_from_slice(RECORD_MAGIC);
        data[8..16].copy_from_slice(&generation.to_le_bytes());
        data[16..48].copy_from_slice(&logical_hash);
        data[RECORD_META..RECORD_META + ROSTER_BYTES].copy_from_slice(roster);
        let check = digest(&data[..RECORD_META + ROSTER_BYTES]);
        data[RECORD_META + ROSTER_BYTES..].copy_from_slice(&check);
        let header_offset = 8 + slot * 8;
        next[header_offset..header_offset + 8].copy_from_slice(&generation.to_le_bytes());
        let check = digest(&next[..32]);
        next[32..64].copy_from_slice(&check);
        *self = Self::decode(&next)?;
        Ok(())
    }

    /// Import a verified original or 27-member slot into an unused extension
    /// slot. This does not read or modify the original cartridge save.
    pub fn import_legacy(
        &mut self,
        slot: usize,
        logical: &[u8],
        legacy: LegacyRoster<'_>,
    ) -> Result<(), String> {
        logical_digest(slot, logical)?;
        if self.record(slot, 0)?.is_some() || self.record(slot, 1)?.is_some() {
            return Err("The 50-member clan slot already has data".into());
        }
        let mut roster = vec![0; ROSTER_BYTES];
        if let LegacyRoster::TwentySeven(extra) = legacy {
            if extra.len() != LEGACY_EXTRA_BYTES {
                return Err("Invalid 27-member clan roster length".into());
            }
            roster[..LEGACY_EXTRA_BYTES].copy_from_slice(extra);
        }
        self.put(slot, logical, &roster)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(key: &[u8]) -> Vec<u8> {
        assert!(key.len() <= 16);
        let mut bytes = vec![0; 32];
        bytes[..key.len()].copy_from_slice(key);
        bytes
    }

    #[test]
    fn round_trips_three_slots_and_keeps_previous_generation() {
        let mut store = FiftySave::default();
        for slot in 0..LOGICAL_SLOTS {
            assert_eq!(store.get(slot, &image(&[slot as u8])).unwrap(), None);
            store
                .put(
                    slot,
                    &image(&[slot as u8]),
                    &vec![slot as u8 + 1; ROSTER_BYTES],
                )
                .unwrap();
        }
        store
            .put(0, &image(b"next save"), &vec![9; ROSTER_BYTES])
            .unwrap();
        let reloaded = FiftySave::decode(store.as_bytes()).unwrap();
        assert_eq!(
            reloaded.get(0, &image(&[0])).unwrap().unwrap(),
            vec![1; ROSTER_BYTES]
        );
        assert_eq!(
            reloaded.get(0, &image(b"next save")).unwrap().unwrap(),
            vec![9; ROSTER_BYTES]
        );
        assert_eq!(
            reloaded.get(1, &image(&[1])).unwrap().unwrap(),
            vec![2; ROSTER_BYTES]
        );
        assert_eq!(
            reloaded.get(2, &image(&[2])).unwrap().unwrap(),
            vec![3; ROSTER_BYTES]
        );
        assert!(reloaded.get(1, &image(b"wrong generation")).is_err());
    }

    #[test]
    fn identical_logical_saves_cannot_identify_different_rosters() {
        let mut store = FiftySave::default();
        store
            .put(1, &image(b"same"), &vec![4; ROSTER_BYTES])
            .unwrap();
        let before = store.clone();
        assert!(store
            .put(1, &image(b"same"), &vec![5; ROSTER_BYTES])
            .is_err());
        store
            .put(1, &image(b"same"), &vec![4; ROSTER_BYTES])
            .unwrap();
        assert_eq!(store, before);
        assert_eq!(
            store.get(1, &image(b"same")).unwrap().unwrap(),
            vec![4; ROSTER_BYTES]
        );
    }

    #[test]
    fn normalizes_only_the_european_sector_list() {
        let mut store = FiftySave::default();
        let logical = image(b"slot");
        store.put(0, &logical, &vec![7; ROSTER_BYTES]).unwrap();
        let mut changed = logical.clone();
        changed[0x12..0x17].fill(0xa5);
        assert_eq!(
            store.get(0, &changed).unwrap().unwrap(),
            vec![7; ROSTER_BYTES]
        );
        assert!(store.put(0, &changed, &vec![8; ROSTER_BYTES]).is_err());
        changed[0x17] ^= 1;
        assert!(store.get(0, &changed).is_err());
        assert!(store.get(0, &[0; 0x16]).is_err());
    }

    #[test]
    fn imports_stock_and_twenty_seven_member_rosters_without_overwriting() {
        let mut store = FiftySave::default();
        let extra = vec![42; LEGACY_EXTRA_BYTES];
        store
            .import_legacy(0, &image(b"stock"), LegacyRoster::Stock)
            .unwrap();
        store
            .import_legacy(1, &image(b"expanded"), LegacyRoster::TwentySeven(&extra))
            .unwrap();
        assert_eq!(
            store.get(0, &image(b"stock")).unwrap().unwrap(),
            vec![0; ROSTER_BYTES]
        );
        let migrated = store.get(1, &image(b"expanded")).unwrap().unwrap();
        assert_eq!(&migrated[..LEGACY_EXTRA_BYTES], extra);
        assert!(migrated[LEGACY_EXTRA_BYTES..].iter().all(|&b| b == 0));
        let before = store.clone();
        assert!(store
            .import_legacy(1, &image(b"different"), LegacyRoster::Stock)
            .is_err());
        assert!(store
            .import_legacy(2, &image(b"bad"), LegacyRoster::TwentySeven(&[1]))
            .is_err());
        assert_eq!(store, before);
    }

    #[test]
    fn rejects_damaged_or_incomplete_storage_without_mutating_current_value() {
        let mut store = FiftySave::default();
        store.put(0, &image(b"a"), &vec![7; ROSTER_BYTES]).unwrap();
        let before = store.clone();
        assert!(store.put(0, &image(b"b"), &[0; 5]).is_err());
        assert!(store.put(3, &image(b"b"), &vec![0; ROSTER_BYTES]).is_err());
        assert_eq!(store, before);
        let mut bytes = store.as_bytes().to_vec();
        bytes[record_offset(0, 0) + RECORD_META + 10] ^= 1;
        assert!(FiftySave::decode(&bytes).is_err());
        bytes = store.as_bytes().to_vec();
        bytes[record_offset(0, 0)..record_offset(0, 0) + RECORD_BYTES].fill(EMPTY);
        assert!(FiftySave::decode(&bytes).is_err());
        assert!(FiftySave::decode(&store.as_bytes()[..STORAGE_BYTES - 1]).is_err());
        bytes = store.as_bytes().to_vec();
        bytes[8] ^= 1;
        assert!(FiftySave::decode(&bytes).is_err());
        store.put(0, &image(b"b"), &vec![8; ROSTER_BYTES]).unwrap();
        bytes = store.as_bytes().to_vec();
        bytes[record_offset(0, 1)..record_offset(0, 1) + RECORD_BYTES].fill(EMPTY);
        assert!(FiftySave::decode(&bytes).is_err());
    }

    #[test]
    fn chip_erase_keeps_the_extension_and_erases_both_standard_banks() {
        fn erase(flash: &mut crate::backup::Flash) {
            for (address, value) in [
                (0x5555, 0xaa),
                (0x2aaa, 0x55),
                (0x5555, 0x80),
                (0x5555, 0xaa),
                (0x2aaa, 0x55),
                (0x5555, 0x10),
            ] {
                flash.write(0x0e00_0000 + address, value);
            }
        }
        let mut extended = crate::backup::Flash::new(false);
        extended.data.fill(0);
        extended.data.extend_from_slice(&[0x42; 32]);
        erase(&mut extended);
        assert!(extended.data[..FLASH_BYTES].iter().all(|&b| b == 0xff));
        assert_eq!(&extended.data[FLASH_BYTES..], &[0x42; 32]);

        let mut normal = crate::backup::Flash::new(true);
        normal.data.fill(0);
        erase(&mut normal);
        assert!(normal.data.iter().all(|&b| b == 0xff));
    }

    #[test]
    #[ignore = "requires the private exact European ROM"]
    fn experimental_cartridge_preserves_legacy_and_rejects_bad_data() {
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let mut machine = crate::Machine::new(rom.clone());
        prepare_cartridge(&mut machine.bus).unwrap();
        assert_eq!(machine.bus.save_data().unwrap().len(), CARTRIDGE_BYTES);
        let legacy = vec![0x51; FLASH_BYTES];
        machine.bus.load_cartridge_save(&legacy).unwrap();
        assert_eq!(&machine.bus.save_data().unwrap()[..FLASH_BYTES], legacy);
        let legacy_logical = image(b"legacy save");
        let extra = vec![0x33; LEGACY_EXTRA_BYTES];
        begin_transaction(&mut machine.bus).unwrap();
        import_legacy_roster(
            &mut machine.bus,
            0,
            &legacy_logical,
            LegacyRoster::TwentySeven(&extra),
        )
        .unwrap();
        commit_transaction(&mut machine.bus).unwrap();
        let migrated = read_roster(&machine.bus, 0, &legacy_logical)
            .unwrap()
            .unwrap();
        assert_eq!(&migrated[..LEGACY_EXTRA_BYTES], extra);
        assert!(migrated[LEGACY_EXTRA_BYTES..].iter().all(|&b| b == 0));
        let before = machine.bus.save_data().unwrap().to_vec();
        begin_transaction(&mut machine.bus).unwrap();
        assert!(
            import_legacy_roster(&mut machine.bus, 0, &legacy_logical, LegacyRoster::Stock)
                .is_err()
        );
        abort_transaction(&mut machine.bus).unwrap();
        assert_eq!(machine.bus.save_data().unwrap(), before);
        let logical = image(b"test save");
        assert_eq!(read_roster(&machine.bus, 1, &logical).unwrap(), None);
        let roster = vec![0x22; ROSTER_BYTES];
        begin_transaction(&mut machine.bus).unwrap();
        machine.bus.flash.as_mut().unwrap().data[0] ^= 1;
        assert_eq!(machine.bus.save_data().unwrap(), before);
        assert!(commit_transaction(&mut machine.bus).is_err());
        assert!(machine.bus.load_cartridge_save(&before).is_err());
        store_roster(&mut machine.bus, 1, &logical, &roster).unwrap();
        assert_eq!(machine.bus.save_data().unwrap(), before);
        let pending_state = machine.save_state().unwrap();
        let mut pending = crate::Machine::new(rom.clone());
        prepare_cartridge(&mut pending.bus).unwrap();
        pending.load_state(&pending_state).unwrap();
        assert_eq!(pending.bus.save_data().unwrap(), before);
        commit_transaction(&mut pending.bus).unwrap();
        commit_transaction(&mut machine.bus).unwrap();
        let saved = machine.bus.save_data().unwrap().to_vec();
        assert_eq!(pending.bus.save_data().unwrap(), saved);
        assert_ne!(saved, before);
        begin_transaction(&mut machine.bus).unwrap();
        machine.bus.flash.as_mut().unwrap().data[0] ^= 1;
        machine.bus.flash.as_mut().unwrap().data[FLASH_BYTES + HEADER_BYTES + RECORD_META] ^= 1;
        assert_eq!(machine.bus.save_data().unwrap(), saved);
        abort_transaction(&mut machine.bus).unwrap();
        assert_eq!(machine.bus.save_data().unwrap(), saved);
        assert!(abort_transaction(&mut machine.bus).is_err());
        let mut restored = crate::Machine::new(rom.clone());
        prepare_cartridge(&mut restored.bus).unwrap();
        restored.bus.load_cartridge_save(&saved).unwrap();
        assert_eq!(
            read_roster(&restored.bus, 1, &logical).unwrap(),
            Some(roster)
        );

        let state = machine.save_state().unwrap();
        restored.load_state(&state).unwrap();
        assert_eq!(restored.bus.save_data().unwrap(), saved);
        let mut invalid = crate::Machine::new(rom.clone());
        prepare_cartridge(&mut invalid.bus).unwrap();
        invalid.bus.flash.as_mut().unwrap().data[TRANSACTION_FLAG] = 0xff;
        assert!(invalid.bus.save_data().is_none());
        let invalid_state = invalid.save_state().unwrap();
        assert!(restored.load_state(&invalid_state).is_err());
        assert_eq!(restored.bus.save_data().unwrap(), saved);
        let mut damaged_backup = crate::Machine::new(rom.clone());
        prepare_cartridge(&mut damaged_backup.bus).unwrap();
        damaged_backup.bus.load_cartridge_save(&saved).unwrap();
        begin_transaction(&mut damaged_backup.bus).unwrap();
        damaged_backup.bus.flash.as_mut().unwrap().data[CARTRIDGE_BYTES] ^= 1;
        assert!(damaged_backup.bus.save_data().is_none());
        assert!(abort_transaction(&mut damaged_backup.bus).is_err());
        assert!(commit_transaction(&mut damaged_backup.bus).is_err());
        let invalid_state = damaged_backup.save_state().unwrap();
        assert!(restored.load_state(&invalid_state).is_err());
        assert_eq!(restored.bus.save_data().unwrap(), saved);
        let mut original = crate::Machine::new(rom);
        let original_save = original.bus.save_data().unwrap().to_vec();
        assert!(super::super::clan_save_assets::validate_flash_layout(&saved, false).is_err());
        assert!(super::super::clan_save_assets::validate_flash_layout(&saved, true).is_err());
        assert!(original.bus.load_cartridge_save(&saved).is_err());
        assert_eq!(original.bus.save_data().unwrap(), original_save);
        assert!(original.load_state(&state).is_err());

        let mut damaged = saved.clone();
        damaged[0] ^= 1;
        damaged[FLASH_BYTES + HEADER_BYTES + RECORD_META] ^= 1;
        assert!(restored.bus.load_cartridge_save(&damaged).is_err());
        assert_eq!(restored.bus.save_data().unwrap(), saved);
        assert!(restored
            .bus
            .load_cartridge_save(&saved[..saved.len() - 1])
            .is_err());
        assert_eq!(restored.bus.save_data().unwrap(), saved);
    }
}
