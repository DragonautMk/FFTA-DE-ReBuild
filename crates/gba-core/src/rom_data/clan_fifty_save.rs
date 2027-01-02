//! Cartridge storage for records beyond the original clan and their owners.
//!
//! The caller supplies the verified logical save image assembled by the game's
//! Flash loader and serializes unit names using the original game helpers.
use super::clan_save_assets::{
    FIFTY_IMAGE_BYTES, FIFTY_LOADED, FIFTY_MARKER, FIFTY_MARKER_OFFSET, FIFTY_REQUEST, FIFTY_STAGE,
    CLAN_CAPACITY, GAME, NEXT_CLAN_CAPACITY, SAVE_BUFFER, SUSPEND,
};
use crate::{
    backup::BackupKind,
    ffta_units::{CLAN_SLOTS, CLAN_UNITS, OTHER_SLOTS, OTHER_UNITS, SLOT_STRIDE},
    mem::MemMap,
};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

use super::metadata14::{FIRST_AUTHORED_ID, FIRST_LOGICAL_ID, LAST_AUTHORED_ID, LAST_LOGICAL_ID};
use super::race_assets::{DISCOVERY_BYTES, DISCOVERY_LOADED, DISCOVERY_STAGE};

pub const LOGICAL_SLOTS: usize = 3;
pub const ROSTER_BYTES: usize = ((NEXT_CLAN_CAPACITY - CLAN_SLOTS) * SLOT_STRIDE) as usize;
const LEGACY_EXTRA_BYTES: usize = 3 * SLOT_STRIDE as usize;
const HEADER_BYTES: usize = 64;
const RECORD_META: usize = 48;
const DIGEST_BYTES: usize = 32;
const RECORD_BYTES: usize = RECORD_META + ROSTER_BYTES + DIGEST_BYTES;
pub const STORAGE_BYTES: usize = HEADER_BYTES + LOGICAL_SLOTS * 2 * RECORD_BYTES;
const BINDING_BYTES: usize = DIGEST_BYTES + (LAST_AUTHORED_ID - FIRST_AUTHORED_ID + 1) as usize * 2;
const PAGED_STORAGE_BYTES: usize = STORAGE_BYTES + LOGICAL_SLOTS * 2 * BINDING_BYTES;
pub const FLASH_BYTES: usize = 0x10000;
pub const CARTRIDGE_BYTES: usize = FLASH_BYTES + STORAGE_BYTES;
pub const PAGED_CARTRIDGE_BYTES: usize = FLASH_BYTES + PAGED_STORAGE_BYTES;
const BACKING_TRAILER: usize = DIGEST_BYTES + 1;
const IDLE: u8 = 0;
const WRITING: u8 = 1;
const ROSTER_READY: u8 = 2;
const MAGIC: &[u8; 8] = b"FFTA50X1";
const PAGED_MAGIC: &[u8; 8] = b"FFTA50X2";
const STOCK_PAGED_MAGIC: &[u8; 8] = b"FFTA24X2";
const EXPANDED_PAGED_MAGIC: &[u8; 8] = b"FFTA27X2";
const RECORD_MAGIC: &[u8; 8] = b"FFTA50R1";
const RACE_MARKER: &[u8; 8] = b"FFRACE50";
const RACE_BINDING_START: usize = SUSPEND as usize + RACE_MARKER.len();
const RACE_FLAGS_START: usize = RACE_BINDING_START + DIGEST_BYTES;
const RACE_END: usize = RACE_FLAGS_START + DISCOVERY_BYTES;
const _: () = assert!(RACE_END <= FIFTY_MARKER_OFFSET as usize);
const EMPTY: u8 = 0xff;

/// A checked in-memory extension. Publishing it with the original Flash data
/// requires a single atomic transaction owned by the eventual integration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiftySave {
    bytes: Vec<u8>,
    paged: bool,
}

/// Bindings required by the records of one save generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CartridgeBindings {
    pub pack: [u8; DIGEST_BYTES],
    pub slots: BTreeMap<u8, u16>,
}

pub struct SavedRoster<'a> {
    pub roster: &'a [u8],
    pub bindings: Option<CartridgeBindings>,
    pub race_discovery: Option<RaceDiscovery>,
}

/// Race discovery data attached to the same logical generation as the roster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RaceDiscovery {
    pub binding: [u8; DIGEST_BYTES],
    pub flags: [u8; DISCOVERY_BYTES],
}

impl RaceDiscovery {
    fn is_fifty_image(logical: &[u8]) -> bool {
        let marker = FIFTY_MARKER_OFFSET as usize;
        logical.len() == FIFTY_IMAGE_BYTES as usize
            && logical[marker..marker + FIFTY_MARKER.len()] == FIFTY_MARKER
    }

    /// Stamp a prepared 50-member image before the guest computes its Flash
    /// checksum and before the host stores the matching roster generation.
    pub fn write(&self, logical: &mut [u8]) -> Result<(), String> {
        if !Self::is_fifty_image(logical) || self.binding == [0; DIGEST_BYTES] {
            return Err("Race discovery requires an owned 50-member save image".into());
        }
        logical[SUSPEND as usize..RACE_BINDING_START].copy_from_slice(RACE_MARKER);
        logical[RACE_BINDING_START..RACE_FLAGS_START].copy_from_slice(&self.binding);
        logical[RACE_FLAGS_START..RACE_END].copy_from_slice(&self.flags);
        Ok(())
    }

    fn read(logical: &[u8]) -> Result<Option<Self>, String> {
        if !Self::is_fifty_image(logical) || logical[SUSPEND as usize..RACE_BINDING_START] != *RACE_MARKER {
            return Ok(None);
        }
        let binding = logical[RACE_BINDING_START..RACE_FLAGS_START].try_into().unwrap();
        if binding == [0; DIGEST_BYTES] {
            return Err("Missing race profile owner in the clan save generation".into());
        }
        Ok(Some(Self {
            binding,
            flags: logical[RACE_FLAGS_START..RACE_END].try_into().unwrap(),
        }))
    }
}

/// Check the owner of marked Flash sectors before replacing the current save.
/// Only sectors with both format markers carry a race fingerprint.
pub fn validate_race_binding(bytes: &[u8], binding: Option<&[u8; DIGEST_BYTES]>) -> Result<(), String> {
    const SECTOR_BYTES: usize = 0x1000;
    let flash = bytes.get(..FLASH_BYTES).ok_or("Incomplete 50-member cartridge")?;
    for sector in flash.chunks_exact(SECTOR_BYTES) {
        let marker = FIFTY_MARKER_OFFSET as usize % SECTOR_BYTES;
        let race = SUSPEND as usize % SECTOR_BYTES;
        let start = RACE_BINDING_START % SECTOR_BYTES;
        let end = RACE_FLAGS_START % SECTOR_BYTES;
        if sector[marker..marker + FIFTY_MARKER.len()] == FIFTY_MARKER
            && sector[race..start] == *RACE_MARKER
            && binding.is_none_or(|expected| sector[start..end] != expected[..])
        {
            return Err("The clan save generation requires its race profile".into());
        }
    }
    Ok(())
}

impl CartridgeBindings {
    fn encode(&self) -> Result<[u8; BINDING_BYTES], String> {
        let mut bytes = [0; BINDING_BYTES];
        if self.pack == [0; DIGEST_BYTES] || self.slots.is_empty() {
            return Err("Missing paged cartridge owner or bindings".into());
        }
        bytes[..DIGEST_BYTES].copy_from_slice(&self.pack);
        let mut seen = BTreeSet::new();
        for (&slot, &id) in &self.slots {
            if !(FIRST_AUTHORED_ID..=LAST_AUTHORED_ID).contains(&slot)
                || !(FIRST_LOGICAL_ID..=LAST_LOGICAL_ID).contains(&id)
                || !seen.insert(id)
            {
                return Err("Invalid paged cartridge binding".into());
            }
            let at = DIGEST_BYTES + usize::from(slot - FIRST_AUTHORED_ID) * 2;
            bytes[at..at + 2].copy_from_slice(&id.to_le_bytes());
        }
        Ok(bytes)
    }

    fn decode(bytes: &[u8]) -> Result<Option<Self>, String> {
        if bytes.iter().all(|&b| b == 0) {
            return Ok(None);
        }
        let pack = bytes[..DIGEST_BYTES].try_into().unwrap();
        let slots = (FIRST_AUTHORED_ID..=LAST_AUTHORED_ID)
            .zip(bytes[DIGEST_BYTES..].chunks_exact(2))
            .filter_map(|(slot, entry)| {
                let id = u16::from_le_bytes([entry[0], entry[1]]);
                (id != 0).then_some((slot, id))
            })
            .collect();
        let decoded = Self { pack, slots };
        decoded.encode()?;
        Ok(Some(decoded))
    }
}

/// A legacy roster already decoded and verified by the guest save reader.
pub enum LegacyRoster<'a> {
    Stock,
    TwentySeven(&'a [u8]),
}

/// Prepare cartridge storage on a fresh EUR machine before loading a save.
pub fn prepare_cartridge(bus: &mut MemMap) -> Result<(), String> {
    prepare(bus, NEXT_CLAN_CAPACITY)
}

pub(crate) fn prepare_paged_cartridge(bus: &mut MemMap, capacity: u32) -> Result<(), String> {
    prepare(bus, capacity)
}

fn prepare(bus: &mut MemMap, capacity: u32) -> Result<(), String> {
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
    let mut store = FiftySave::default();
    if capacity != NEXT_CLAN_CAPACITY {
        store = FiftySave::paged_smaller_roster(capacity);
        super::clan_save_assets::prepare_paged_workspace(bus, capacity)?;
    } else {
        super::clan_save_assets::prepare_workspace_for_capacity(bus, capacity)?;
    }
    let data = &mut bus.flash.as_mut().unwrap().data;
    data.extend_from_slice(store.as_bytes());
    let committed = data.clone();
    let check = digest(&committed);
    data.extend_from_slice(&committed);
    data.extend_from_slice(&check);
    data.push(IDLE);
    Ok(())
}

pub(crate) fn is_prepared(bus: &MemMap) -> bool {
    bus.backup == BackupKind::Flash64
        && super::clan_save_assets::has_cartridge_workspace(bus)
        && bus
            .flash
            .as_ref()
            .is_some_and(|flash| cartridge_len(&flash.data).is_ok())
}

fn cartridge_len(data: &[u8]) -> Result<usize, String> {
    let len = data.len().saturating_sub(BACKING_TRAILER) / 2;
    if matches!(len, CARTRIDGE_BYTES | PAGED_CARTRIDGE_BYTES) && len * 2 + BACKING_TRAILER == data.len() {
        Ok(len)
    } else {
        Err("Invalid 50-member cartridge transaction length".into())
    }
}

pub(crate) fn enable_paged_cartridge(bus: &mut MemMap) -> Result<(), String> {
    if !is_prepared(bus) {
        return Ok(());
    }
    validate_snapshot(bus)?;
    let data = &mut bus.flash.as_mut().unwrap().data;
    let len = cartridge_len(data)?;
    if data[len * 2 + DIGEST_BYTES] != IDLE {
        return Err("Cannot upgrade a clan save transaction in progress".into());
    }
    if len == CARTRIDGE_BYTES {
        let mut tail = FiftySave::decode(&data[FLASH_BYTES..len])?;
        tail.enable_paged_bindings()?;
        data.truncate(FLASH_BYTES);
        data.extend_from_slice(tail.as_bytes());
        data.resize(PAGED_CARTRIDGE_BYTES * 2 + BACKING_TRAILER, 0);
        update_backup(data, PAGED_CARTRIDGE_BYTES);
    }
    Ok(())
}

/// A pending transaction exposes only the previously committed image to the
/// frontend, including periodic autosaves and controlled shutdown.
pub(crate) fn committed_cartridge(bus: &MemMap) -> Option<&[u8]> {
    let data = &bus.flash.as_ref()?.data;
    let len = cartridge_len(data).ok()?;
    match data[len * 2 + DIGEST_BYTES] {
        IDLE => Some(&data[..len]),
        WRITING | ROSTER_READY if backup_valid(data, len) => {
            Some(&data[len..len * 2])
        }
        _ => None,
    }
}

pub(crate) fn validate_snapshot(bus: &MemMap) -> Result<(), String> {
    let data = &bus.flash.as_ref().ok_or("Missing Flash device")?.data;
    let len = cartridge_len(data)?;
    if !matches!(data[len * 2 + DIGEST_BYTES], IDLE | WRITING | ROSTER_READY)
        || !backup_valid(data, len)
    {
        return Err("Invalid 50-member cartridge transaction".into());
    }
    let capacity = super::clan_save_assets::workspace_capacity(bus);
    for extension in [&data[FLASH_BYTES..len], &data[len + FLASH_BYTES..len * 2]] {
        if FiftySave::decode(extension)?.capacity() != capacity {
            return Err("The cartridge transaction belongs to a different roster layout".into());
        }
    }
    Ok(())
}

fn backup_valid(data: &[u8], len: usize) -> bool {
    digest(&data[len..len * 2]) == data[len * 2..len * 2 + DIGEST_BYTES]
}

fn update_backup(data: &mut [u8], len: usize) {
    data.copy_within(..len, len);
    let check = digest(&data[len..len * 2]);
    data[len * 2..len * 2 + DIGEST_BYTES].copy_from_slice(&check);
}

/// Start staging Flash writes while retaining a complete committed copy.
pub fn begin_transaction(bus: &mut MemMap) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    validate_snapshot(bus)?;
    let data = &mut bus.flash.as_mut().unwrap().data;
    let len = cartridge_len(data)?;
    if data[len * 2 + DIGEST_BYTES] != IDLE {
        return Err("A clan save transaction is already active".into());
    }
    update_backup(data, len);
    data[len * 2 + DIGEST_BYTES] = WRITING;
    Ok(())
}

/// Publish the staged in-memory image only after a roster was staged too.
pub fn commit_transaction(bus: &mut MemMap) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    validate_snapshot(bus)?;
    let data = &mut bus.flash.as_mut().unwrap().data;
    let len = cartridge_len(data)?;
    if data[len * 2 + DIGEST_BYTES] != ROSTER_READY {
        return Err("The clan save transaction has no staged roster".into());
    }
    data[len * 2 + DIGEST_BYTES] = IDLE;
    Ok(())
}

/// Restore the previously committed image after a failed guest save.
pub fn abort_transaction(bus: &mut MemMap) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    let data = &mut bus.flash.as_mut().unwrap().data;
    let len = cartridge_len(data)?;
    if !matches!(data[len * 2 + DIGEST_BYTES], WRITING | ROSTER_READY) {
        return Err("No clan save transaction is active".into());
    }
    if !backup_valid(data, len) {
        return Err("The committed clan save backup is damaged".into());
    }
    FiftySave::decode(&data[len + FLASH_BYTES..len * 2])?;
    data.copy_within(len..len * 2, 0);
    data[len * 2 + DIGEST_BYTES] = IDLE;
    Ok(())
}

/// Restore a legacy Flash image or an image with a checked extension. The
/// guest remains responsible for validating the original Flash contents.
pub(crate) fn load_cartridge(bus: &mut MemMap, bytes: &[u8]) -> Result<(), String> {
    let capacity = super::clan_save_assets::workspace_capacity(bus);
    let mut tail = match bytes.len() {
        FLASH_BYTES => {
            super::clan_save_assets::validate_cartridge_layout(bytes, capacity)?;
            if capacity == NEXT_CLAN_CAPACITY { FiftySave::default() } else { FiftySave::paged_smaller_roster(capacity) }
        }
        CARTRIDGE_BYTES | PAGED_CARTRIDGE_BYTES => FiftySave::decode(&bytes[FLASH_BYTES..])?,
        _ => return Err("Invalid 50-member cartridge save size".into()),
    };
    if tail.capacity() != capacity {
        return Err("The cartridge save belongs to a different roster layout".into());
    }
    validate_race_binding(bytes, bus.asset_pack().and_then(|pack| pack.race_binding()))?;
    let flash = bus.flash.as_mut().ok_or("Missing Flash device")?;
    let len = cartridge_len(&flash.data)?;
    if flash.data[len * 2 + DIGEST_BYTES] != IDLE {
        return Err("The 50-member cartridge is not prepared".into());
    }
    if len == PAGED_CARTRIDGE_BYTES {
        tail.enable_paged_bindings()?;
    } else if tail.paged {
        return Err("This cartridge save needs its paged character profile".into());
    }
    flash.data[..FLASH_BYTES].copy_from_slice(&bytes[..FLASH_BYTES]);
    flash.data[FLASH_BYTES..len].copy_from_slice(tail.as_bytes());
    update_backup(&mut flash.data, len);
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
    store_roster_with_bindings(bus, slot, logical, roster, None)
}

pub fn store_roster_with_bindings(
    bus: &mut MemMap, slot: usize, logical: &[u8], roster: &[u8], bindings: Option<&CartridgeBindings>,
) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    let flash = bus.flash.as_mut().unwrap();
    let len = cartridge_len(&flash.data)?;
    if !matches!(flash.data[len * 2 + DIGEST_BYTES], WRITING | ROSTER_READY) {
        return Err("No clan save transaction is active".into());
    }
    let mut store = FiftySave::decode(&flash.data[FLASH_BYTES..len])?;
    store.put_with_bindings(slot, logical, roster, bindings)?;
    flash.data[FLASH_BYTES..len].copy_from_slice(store.as_bytes());
    flash.data[len * 2 + DIGEST_BYTES] = ROSTER_READY;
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
    let len = cartridge_len(&flash.data)?;
    if !matches!(flash.data[len * 2 + DIGEST_BYTES], WRITING | ROSTER_READY) {
        return Err("No clan save transaction is active".into());
    }
    let mut store = FiftySave::decode(&flash.data[FLASH_BYTES..len])?;
    store.import_legacy(slot, logical, legacy)?;
    flash.data[FLASH_BYTES..len].copy_from_slice(store.as_bytes());
    flash.data[len * 2 + DIGEST_BYTES] = ROSTER_READY;
    Ok(())
}

/// Read a serialized roster after the guest has verified the logical save.
pub fn read_roster(bus: &MemMap, slot: usize, logical: &[u8]) -> Result<Option<Vec<u8>>, String> {
    Ok(read_store(bus)?.get(slot, logical)?.map(<[u8]>::to_vec))
}

fn read_store(bus: &MemMap) -> Result<FiftySave, String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    let flash = bus.flash.as_ref().unwrap();
    let len = cartridge_len(&flash.data)?;
    if flash.data[len * 2 + DIGEST_BYTES] != IDLE {
        return Err("A clan save transaction is active".into());
    }
    FiftySave::decode(&flash.data[FLASH_BYTES..len])
}

pub(super) const BEGIN: u32 = 1;
pub(super) const COMMIT: u32 = 2;
pub(super) const ABORT: u32 = 3;
pub(super) const READ: u32 = 4;
pub(super) const KEEP_RETRY_BINDINGS: u32 = 5;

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

fn saved_character_offsets(slot: usize) -> impl Iterator<Item = usize> {
    let ids = |base: u32, count: u32| (0..count)
        .map(move |index| (base - GAME + index * SLOT_STRIDE + 4) as usize);
    let guest_count = if slot == 2 { OTHER_SLOTS } else { 0 };
    ids(CLAN_UNITS, CLAN_SLOTS).chain(ids(OTHER_UNITS, guest_count))
}

fn saved_character_slots(slot: usize, image: &[u8], extra: &[u8]) -> BTreeSet<u8> {
    saved_character_offsets(slot).map(|at| image[at])
        .chain(extra.chunks_exact(SLOT_STRIDE as usize).map(|row| row[4]))
        .filter(|id| (FIRST_AUTHORED_ID..=LAST_AUTHORED_ID).contains(id))
        .collect()
}

fn generation_digest(
    roster: &[u8],
    bindings: Option<&CartridgeBindings>,
    race: Option<&RaceDiscovery>,
) -> Result<[u8; DIGEST_BYTES], String> {
    let check = if let Some(bindings) = bindings {
        let mut hasher = Sha256::new();
        hasher.update(b"FFTA50 paged roster v2\0");
        hasher.update(roster);
        hasher.update(bindings.encode()?);
        hasher.finalize().into()
    } else {
        digest(roster)
    };
    Ok(if let Some(race) = race {
        Sha256::new().chain_update(b"FFTA50 race discovery v1\0").chain_update(check)
            .chain_update(race.binding).chain_update(race.flags).finalize().into()
    } else {
        check
    })
}

fn run_request(bus: &mut MemMap, operation: u32, slot: usize) -> Result<(), String> {
    if !is_prepared(bus) {
        return Err("The 50-member cartridge is not prepared".into());
    }
    let image = workspace(bus, SAVE_BUFFER, FIFTY_IMAGE_BYTES as usize)?;
    let stage = workspace(bus, FIFTY_STAGE, ROSTER_BYTES)?;
    let loaded = workspace(bus, FIFTY_LOADED, ROSTER_BYTES)?;
    let digest_at = image.start + FIFTY_MARKER_OFFSET as usize + FIFTY_MARKER.len();
    let active = bus.flash.as_ref().unwrap().data.last() != Some(&IDLE);
    let race_binding = bus.asset_pack().and_then(|pack| pack.race_binding()).copied();
    match operation {
        BEGIN => {
            // A reset between two requests leaves the previous one open.
            if active {
                abort_transaction(bus)?;
            }
            let roster = &bus.ewram[stage];
            let slots = saved_character_slots(slot, &bus.ewram[image.clone()], roster);
            let bindings = super::metadata14::capture_cartridge_bindings(bus, &slots)?;
            let race = race_binding.map(|binding| {
                let at = workspace(bus, DISCOVERY_STAGE, DISCOVERY_BYTES)?;
                Ok::<_, String>(RaceDiscovery { binding, flags: bus.ewram[at].try_into().unwrap() })
            }).transpose()?;
            let check = generation_digest(roster, bindings.as_ref(), race.as_ref())?;
            let marker = image.start + FIFTY_MARKER_OFFSET as usize;
            bus.ewram[marker..digest_at].copy_from_slice(&FIFTY_MARKER);
            bus.ewram[digest_at..image.end].copy_from_slice(&check);
            if let Some(race) = race {
                race.write(&mut bus.ewram[image])?;
            }
            begin_transaction(bus)
        }
        COMMIT => {
            let roster = bus.ewram[stage].to_vec();
            let logical = bus.ewram[image.clone()].to_vec();
            let slots = saved_character_slots(slot, &logical, &roster);
            let bindings = super::metadata14::capture_cartridge_bindings(bus, &slots)?;
            let race = RaceDiscovery::read(&logical)?;
            if race.as_ref().map(|race| race.binding) != race_binding
                || generation_digest(&roster, bindings.as_ref(), race.as_ref())? != bus.ewram[digest_at..image.end]
            {
                return Err("The clan or character bindings changed during the save".into());
            }
            store_roster_with_bindings(bus, slot, &logical, &roster, bindings.as_ref())?;
            commit_transaction(bus)
        }
        ABORT => abort_transaction(bus),
        KEEP_RETRY_BINDINGS => {
            super::metadata14::keep_retry_bindings(bus);
            Ok(())
        }
        READ => {
            let logical = &bus.ewram[image.clone()];
            let store = read_store(bus)?;
            let record = store.get_with_bindings(slot, logical)?
                .ok_or("The save has no records for its additional clan members")?;
            let race = record.race_discovery;
            if race.as_ref().is_some_and(|race| Some(race.binding) != race_binding) {
                return Err("The clan save generation requires its race profile".into());
            }
            if generation_digest(record.roster, record.bindings.as_ref(), race.as_ref())? != logical[logical.len() - DIGEST_BYTES..] {
                return Err("The additional clan members belong to another save".into());
            }
            let slots = saved_character_slots(slot, logical, record.roster);
            let mut roster = record.roster.to_vec();
            let race_loaded = race_binding.map(|_| workspace(bus, DISCOVERY_LOADED, DISCOVERY_BYTES)).transpose()?;
            let changed = super::metadata14::restore_cartridge_bindings(bus, &slots, record.bindings.as_ref())?;
            for at in saved_character_offsets(slot) {
                let id = &mut bus.ewram[image.start + at];
                if let Some(&target) = changed.get(id) {
                    *id = target;
                }
            }
            for row in roster.chunks_exact_mut(SLOT_STRIDE as usize) {
                if let Some(&target) = changed.get(&row[4]) {
                    row[4] = target;
                }
            }
            bus.ewram[loaded].copy_from_slice(&roster);
            if let Some(range) = race_loaded {
                bus.ewram[range].copy_from_slice(&race.map_or([0; DISCOVERY_BYTES], |race| race.flags));
            }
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
    bindings: &'a [u8],
}

fn digest(data: &[u8]) -> [u8; DIGEST_BYTES] {
    Sha256::digest(data).into()
}

fn record_offset(slot: usize, copy: usize, size: usize) -> usize {
    HEADER_BYTES + (slot * 2 + copy) * size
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
        Self { bytes, paged: false }
    }
}

impl FiftySave {
    fn paged_smaller_roster(capacity: u32) -> Self {
        let mut bytes = vec![EMPTY; PAGED_STORAGE_BYTES];
        bytes[..HEADER_BYTES].fill(0);
        let magic = if capacity == CLAN_CAPACITY { EXPANDED_PAGED_MAGIC } else { STOCK_PAGED_MAGIC };
        bytes[..8].copy_from_slice(magic);
        let check = digest(&bytes[..32]);
        bytes[32..64].copy_from_slice(&check);
        Self { bytes, paged: true }
    }

    pub fn capacity(&self) -> u32 {
        if self.bytes.starts_with(STOCK_PAGED_MAGIC) {
            CLAN_SLOTS
        } else if self.bytes.starts_with(EXPANDED_PAGED_MAGIC) {
            CLAN_CAPACITY
        } else {
            NEXT_CLAN_CAPACITY
        }
    }

    /// Extend a legacy store without changing either saved generation.
    pub fn enable_paged_bindings(&mut self) -> Result<(), String> {
        if self.paged {
            return Ok(());
        }
        let mut bytes = vec![EMPTY; PAGED_STORAGE_BYTES];
        bytes[..HEADER_BYTES].copy_from_slice(&self.bytes[..HEADER_BYTES]);
        bytes[..8].copy_from_slice(PAGED_MAGIC);
        let check = digest(&bytes[..32]);
        bytes[32..64].copy_from_slice(&check);
        for slot in 0..LOGICAL_SLOTS {
            for copy in 0..2 {
                if self.record(slot, copy)?.is_some() {
                    let start = record_offset(slot, copy, RECORD_BYTES);
                    let next = record_offset(slot, copy, RECORD_BYTES + BINDING_BYTES);
                    let payload_end = next + RECORD_META + ROSTER_BYTES;
                    bytes[next..payload_end].copy_from_slice(&self.bytes[start..start + RECORD_META + ROSTER_BYTES]);
                    let check_start = payload_end + BINDING_BYTES;
                    bytes[payload_end..check_start].fill(0);
                    let check = digest(&bytes[next..check_start]);
                    bytes[check_start..check_start + DIGEST_BYTES].copy_from_slice(&check);
                }
            }
        }
        *self = Self::decode(&bytes)?;
        Ok(())
    }

    fn record_size(&self) -> usize {
        RECORD_BYTES + if self.paged { BINDING_BYTES } else { 0 }
    }

    /// Validate every slot before accepting bytes from storage.
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let paged = match bytes.len() {
            STORAGE_BYTES if &bytes[..8] == MAGIC => false,
            PAGED_STORAGE_BYTES if [PAGED_MAGIC, STOCK_PAGED_MAGIC, EXPANDED_PAGED_MAGIC]
                .iter().any(|magic| bytes.starts_with(*magic)) => true,
            _ => return Err("Invalid 50-member clan extension format".into()),
        };
        if digest(&bytes[..32]) != bytes[32..64] {
            return Err("Invalid 50-member clan extension header".into());
        }
        let result = Self {
            bytes: bytes.to_vec(),
            paged,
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
                if a.logical_hash == b.logical_hash && (a.roster, a.bindings) != (b.roster, b.bindings) {
                    return Err("One logical save has conflicting clan records".into());
                }
            }
        }
        Ok(result)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    fn record(&self, slot: usize, copy: usize) -> Result<Option<Record<'_>>, String> {
        let size = self.record_size();
        let start = record_offset(slot, copy, size);
        let data = &self.bytes[start..start + size];
        if data.iter().all(|&b| b == EMPTY) {
            return Ok(None);
        }
        let check_start = size - DIGEST_BYTES;
        if &data[..8] != RECORD_MAGIC || digest(&data[..check_start]) != data[check_start..] {
            return Err("Damaged 50-member clan slot".into());
        }
        let generation = u64::from_le_bytes(data[8..16].try_into().unwrap());
        if generation == 0 {
            return Err("Invalid 50-member clan generation".into());
        }
        let roster_end = RECORD_META + ROSTER_BYTES;
        let capacity_bytes = ((self.capacity() - CLAN_SLOTS) * SLOT_STRIDE) as usize;
        if data[RECORD_META + capacity_bytes..roster_end].iter().any(|&byte| byte != 0) {
            return Err("The cartridge contains members outside its roster capacity".into());
        }
        let bindings = &data[roster_end..check_start];
        if self.paged {
            CartridgeBindings::decode(bindings)?;
        }
        Ok(Some(Record {
            generation,
            logical_hash: &data[16..48],
            roster: &data[RECORD_META..roster_end],
            bindings,
        }))
    }

    /// Find a record belonging to exactly this logical save; never silently
    /// substitute a different save generation or a damaged record.
    pub fn get(&self, slot: usize, logical: &[u8]) -> Result<Option<&[u8]>, String> {
        self.get_with_bindings(slot, logical)?.map(|record| {
            if record.race_discovery.is_some() {
                Err("The clan save generation requires its race profile".into())
            } else if record.bindings.is_some() {
                Err("The clan records require paged character bindings".into())
            } else {
                Ok(record.roster)
            }
        }).transpose()
    }

    pub fn get_with_bindings(&self, slot: usize, logical: &[u8]) -> Result<Option<SavedRoster<'_>>, String> {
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
            Ok(Some(SavedRoster {
                roster: record.roster,
                bindings: CartridgeBindings::decode(record.bindings)?,
                race_discovery: RaceDiscovery::read(logical)?,
            }))
        } else if records.iter().any(Option::is_some) {
            Err("No clan records match this logical save generation".into())
        } else {
            Ok(None)
        }
    }

    /// Prepare a new generation in memory, retaining the preceding one. Any
    /// error leaves this value unchanged. The caller owns durable publication.
    pub fn put(&mut self, slot: usize, logical: &[u8], roster: &[u8]) -> Result<(), String> {
        self.put_with_bindings(slot, logical, roster, None)
    }

    pub fn put_with_bindings(
        &mut self, slot: usize, logical: &[u8], roster: &[u8], bindings: Option<&CartridgeBindings>,
    ) -> Result<(), String> {
        let logical_hash = logical_digest(slot, logical)?;
        RaceDiscovery::read(logical)?;
        if roster.len() != ROSTER_BYTES {
            return Err("Invalid 50-member clan roster length".into());
        }
        let mapping = if self.paged {
            bindings.map(CartridgeBindings::encode).transpose()?.unwrap_or([0; BINDING_BYTES])
        } else if bindings.is_some() {
            return Err("The clan extension does not support paged character bindings".into());
        } else {
            [0; BINDING_BYTES]
        };
        let mapping = if self.paged { &mapping[..] } else { &[] };
        let first = self.record(slot, 0)?;
        let second = self.record(slot, 1)?;
        for existing in [first, second].iter().flatten() {
            if existing.logical_hash == logical_hash {
                return if existing.roster == roster && existing.bindings == mapping {
                    Ok(())
                } else {
                    Err("One logical save cannot identify different clan records".into())
                };
            }
        }
        let a = first.map_or(0, |record| record.generation);
        let b = second.map_or(0, |record| record.generation);
        let generation = a.max(b).checked_add(1).ok_or("Clan generation exhausted")?;
        let copy = usize::from(a > b);
        let mut next = self.bytes.clone();
        let size = self.record_size();
        let start = record_offset(slot, copy, size);
        let data = &mut next[start..start + size];
        data[..8].copy_from_slice(RECORD_MAGIC);
        data[8..16].copy_from_slice(&generation.to_le_bytes());
        data[16..48].copy_from_slice(&logical_hash);
        data[RECORD_META..RECORD_META + ROSTER_BYTES].copy_from_slice(roster);
        let check_start = size - DIGEST_BYTES;
        data[RECORD_META + ROSTER_BYTES..check_start].copy_from_slice(mapping);
        let check = digest(&data[..check_start]);
        data[check_start..].copy_from_slice(&check);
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
    fn race_discovery_follows_the_exact_clan_generation() {
        let mut plain = vec![0; FIFTY_IMAGE_BYTES as usize];
        let marker = FIFTY_MARKER_OFFSET as usize;
        plain[marker..marker + FIFTY_MARKER.len()].copy_from_slice(&FIFTY_MARKER);
        let mut store = FiftySave::default();
        let roster = vec![1; ROSTER_BYTES];
        store.put(0, &plain, &roster).unwrap();
        assert!(store.get_with_bindings(0, &plain).unwrap().unwrap().race_discovery.is_none());

        let first = RaceDiscovery { binding: [1; DIGEST_BYTES], flags: [0; DISCOVERY_BYTES] };
        let mut saved = plain.clone();
        first.write(&mut saved).unwrap();
        store.put(0, &saved, &roster).unwrap();
        assert!(store.get(0, &plain).unwrap().is_some());

        let mut second = first.clone();
        second.flags[DISCOVERY_BYTES - 1] = 0x80;
        let mut updated = saved.clone();
        second.write(&mut updated).unwrap();
        store.put(0, &updated, &roster).unwrap();
        let store = FiftySave::decode(store.as_bytes()).unwrap();

        for (logical, expected) in [(&saved, first), (&updated, second)] {
            let record = store.get_with_bindings(0, logical).unwrap().unwrap();
            assert_eq!(record.roster, roster);
            assert_eq!(record.race_discovery, Some(expected));
            assert!(store.get(0, logical).is_err());
        }
        assert!(store.get(0, &plain).is_err());
        updated[RACE_BINDING_START] ^= 0x80;
        assert!(store.get_with_bindings(0, &updated).is_err());
    }

    #[test]
    fn race_discovery_cannot_stamp_a_legacy_image_or_record_an_empty_owner() {
        let mut legacy = vec![0xff; super::super::clan_save_assets::EXPANDED_BYTES as usize];
        let before = legacy.clone();
        let discovery = RaceDiscovery { binding: [1; DIGEST_BYTES], flags: [0; DISCOVERY_BYTES] };
        assert!(discovery.write(&mut legacy).is_err());
        assert_eq!(legacy, before);
        let mut store = FiftySave::default();
        store.put(1, &legacy, &vec![0; ROSTER_BYTES]).unwrap();
        assert!(store.get(1, &legacy).unwrap().is_some());

        let mut logical = vec![0; FIFTY_IMAGE_BYTES as usize];
        let marker = FIFTY_MARKER_OFFSET as usize;
        logical[marker..marker + FIFTY_MARKER.len()].copy_from_slice(&FIFTY_MARKER);
        RaceDiscovery { binding: [0; DIGEST_BYTES], flags: discovery.flags }
            .write(&mut logical).unwrap_err();
        assert_eq!(logical, {
            let mut plain = vec![0; FIFTY_IMAGE_BYTES as usize];
            plain[marker..marker + FIFTY_MARKER.len()].copy_from_slice(&FIFTY_MARKER);
            plain
        });
        logical[SUSPEND as usize..RACE_BINDING_START].copy_from_slice(RACE_MARKER);
        let before = store.clone();
        assert!(store.put(1, &logical, &vec![0; ROSTER_BYTES]).is_err());
        assert_eq!(store, before);
    }

    #[test]
    #[ignore = "requires the private exact European ROM"]
    fn fifty_race_guest_saves_restore_each_slots_discovery() {
        use crate::{Bus, Machine, asset_pack::{self, AssetPack, Extension, ModAssetOwner}, ffta_rom};
        use super::super::{clan_roster_assets, race_assets::{DISCOVERY_START, RaceOwners}};
        use std::sync::Arc;

        fn run(machine: &mut Machine, entry: u32, stop: u32, regs: &[(usize, u32)]) -> u32 {
            machine.cpu.regs[13] = 0x0300_7c00;
            machine.cpu.regs[15] = entry;
            machine.cpu.cpsr = 0xbf;
            for &(reg, value) in regs {
                machine.cpu.regs[reg] = value;
            }
            for _ in 0..20_000_000 {
                machine.bus.frame_ready = false;
                machine.step();
                if machine.cpu.regs[15] == stop {
                    return machine.cpu.regs[0];
                }
            }
            panic!("call {entry:08x} stopped at {:08x}", machine.cpu.regs[15]);
        }
        let call = |machine: &mut Machine, entry: u32, [a, b, c]: [u32; 3]| {
            run(machine, entry, 0x0800_0300, &[(0, a), (1, b), (2, c), (14, 0x0800_0301)])
        };

        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let hash = ffta_rom::EUROPE_SHA256;
        let digest = std::array::from_fn(|i| u8::from_str_radix(&hash[i * 2..i * 2 + 2], 16).unwrap());
        let owner = |key: &str| ModAssetOwner { mod_id: "race-test".into(), key: key.into() };
        let owners = |key: &str| RaceOwners::new(owner(key), [(116, owner("job"))].into()).unwrap();
        let pack = |key: &str| {
            let segments = clan_roster_assets::build_fifty_party_with_discovery(hash, &mut Extension::default(), true).unwrap();
            let bytes = asset_pack::encode_fifty_race(digest, [0; 32], segments, &BTreeMap::new(), &BTreeMap::new(), &owners(key)).unwrap();
            Arc::new(AssetPack::decode(&bytes).unwrap())
        };
        let boot = |machine: &mut Machine| {
            for _ in 0..120 {
                machine.run_frame(1_000_000);
            }
            machine.bus.write16(0x0400_0208, 0);
            machine.bus.write8(0x0200_1f6e, 0);
            call(machine, 0x0800_97f0, [0; 3]);
            machine.bus.write16(0x0400_0208, 1);
        };
        let active = pack("race");
        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(Some(active.clone())).unwrap();
        boot(&mut machine);
        let flag = DISCOVERY_START + DISCOVERY_BYTES as u32 - 1;
        for (slot, bits) in [(0, 0x10), (1, 0x20), (2, 0x40)] {
            machine.bus.write8(flag, bits);
            assert_eq!(call(&mut machine, 0x0813_f1d0, [slot, GAME, 0]), 1);
        }
        let saved = machine.bus.save_data().unwrap().to_vec();
        let mut foreign = Machine::new(rom.clone());
        foreign.bus.set_asset_pack(Some(pack("other"))).unwrap();
        let before = foreign.bus.save_data().unwrap().to_vec();
        assert!(foreign.bus.load_cartridge_save(&saved).unwrap_err().contains("race profile"));
        assert_eq!(foreign.bus.save_data().unwrap(), before);

        let mut loaded = Machine::new(rom);
        loaded.bus.set_asset_pack(Some(active)).unwrap();
        loaded.bus.load_cartridge_save(&saved).unwrap();
        boot(&mut loaded);
        assert_eq!(loaded.bus.read8(flag), 0);
        for (slot, bits) in [(2, 0x40), (0, 0x10), (1, 0x20)] {
            assert_eq!(call(&mut loaded, 0x0813_f588, [slot, GAME, 0]), 1);
            assert_eq!(loaded.bus.read8(flag), bits);
        }

        const STAGING: u32 = 0x0200_3cb0;
        const RETRY_CONTEXT: u32 = 0x0202_8000;
        assert_eq!(call(&mut loaded, 0x0813_f588, [0, STAGING, 0]), 1);
        assert_eq!(loaded.bus.read8(flag), 0x20);
        for (site, stop, source) in [(0x0813_eb48, 0x0813_eb52, 6), (0x0813_ebe8, 0x0813_ebf2, 8)] {
            loaded.bus.write8(flag, 0x80);
            run(&mut loaded, site, stop, &[(source, STAGING), (4, GAME)]);
            assert_eq!(loaded.bus.read8(flag), 0x10);
        }

        loaded.bus.write32(0x0200_f450, RETRY_CONTEXT);
        run(&mut loaded, 0x0806_712c, 0x0806_7144, &[(14, 0x0800_0301)]);
        loaded.bus.write8(flag, 0x80);
        assert_eq!(run(&mut loaded, 0x0806_6d32, 0x0806_6d36, &[(0, 1), (1, RETRY_CONTEXT + 0x88c)]), 1);
        assert_eq!(loaded.bus.read8(flag), 0x80);
        run(&mut loaded, 0x0806_6d3e, 0x0806_6d54, &[(4, GAME), (6, RETRY_CONTEXT)]);
        assert_eq!(loaded.bus.read8(flag), 0x10);
        assert_eq!(call(&mut loaded, 0x0813_f588, [1, GAME, 0]), 1);
        assert_eq!(loaded.bus.read8(flag), 0x10);

        loaded.bus.write8(flag, 0x80);
        assert_eq!(call(&mut loaded, 0x0813_f588, [2, STAGING, 0]), 1);
        assert_eq!(run(&mut loaded, 0x0813_0074, 0x0813_0078, &[(0, 2), (1, STAGING)]), 1);
        assert_eq!(loaded.bus.read8(flag), 0x80);
        assert_eq!(call(&mut loaded, 0x0813_f588, [2, GAME, 0]), 1);
        assert_eq!(loaded.bus.read8(flag), 0x40);
    }

    #[test]
    fn paged_extension_retains_legacy_and_distinct_binding_generations() {
        let mut store = FiftySave::default();
        let roster = vec![4; ROSTER_BYTES];
        let old = image(b"ordinary");
        let first = image(b"first binding");
        let second = image(b"next binding");
        let original = CartridgeBindings {
            pack: [1; DIGEST_BYTES],
            slots: [(FIRST_AUTHORED_ID, FIRST_LOGICAL_ID)].into_iter().collect(),
        };
        let reused = CartridgeBindings {
            pack: original.pack,
            slots: [(FIRST_AUTHORED_ID, LAST_LOGICAL_ID)].into_iter().collect(),
        };
        store.put(0, &old, &roster).unwrap();
        store.put(1, &old, &roster).unwrap();
        assert!(store.put_with_bindings(0, &first, &roster, Some(&original)).is_err());
        store.enable_paged_bindings().unwrap();
        assert_eq!(store.get(0, &old).unwrap(), Some(roster.as_slice()));
        store.put_with_bindings(0, &first, &roster, Some(&original)).unwrap();
        store.put_with_bindings(0, &second, &roster, Some(&reused)).unwrap();
        let mut reloaded = FiftySave::decode(store.as_bytes()).unwrap();
        for (image, expected) in [(first.as_slice(), original), (second.as_slice(), reused.clone())] {
            let record = reloaded.get_with_bindings(0, image).unwrap().unwrap();
            assert_eq!(record.roster, roster);
            assert_eq!(record.bindings, Some(expected));
            assert!(reloaded.get(0, image).is_err());
        }
        assert_eq!(reloaded.get(1, &old).unwrap(), Some(roster.as_slice()));
        assert_eq!(reloaded.get(2, &old).unwrap(), None);
        assert!(reloaded.get_with_bindings(0, &old).is_err());
        assert!(reloaded.put(0, &second, &roster).is_err());
        let mut invalid = reused;
        invalid.slots.insert(LAST_AUTHORED_ID, LAST_LOGICAL_ID);
        assert!(reloaded.put_with_bindings(2, &second, &roster, Some(&invalid)).is_err());
        assert_eq!(reloaded, store);
        reloaded.enable_paged_bindings().unwrap();
        assert_eq!(reloaded, store);

        let mut damaged = store.as_bytes().to_vec();
        let start = record_offset(0, 0, store.record_size());
        damaged[start + RECORD_META + ROSTER_BYTES] ^= 1;
        assert!(FiftySave::decode(&damaged).is_err());
    }

    #[test]
    #[ignore = "requires the private exact European ROM"]
    fn paged_cartridge_keeps_bindings_in_the_committed_generation() {
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let mut machine = crate::Machine::new(rom.clone());
        prepare_cartridge(&mut machine.bus).unwrap();
        let old = machine.bus.save_data().unwrap().to_vec();
        enable_paged_cartridge(&mut machine.bus).unwrap();
        machine.bus.load_cartridge_save(&old).unwrap();
        let before = machine.bus.save_data().unwrap().to_vec();
        assert_eq!(before.len(), PAGED_CARTRIDGE_BYTES);
        assert_eq!(&before[..FLASH_BYTES], &old[..FLASH_BYTES]);
        let logical = image(b"paged");
        let roster = vec![3; ROSTER_BYTES];
        let bindings = CartridgeBindings {
            pack: [5; DIGEST_BYTES],
            slots: [(FIRST_AUTHORED_ID, LAST_LOGICAL_ID)].into_iter().collect(),
        };
        begin_transaction(&mut machine.bus).unwrap();
        store_roster_with_bindings(&mut machine.bus, 2, &logical, &roster, Some(&bindings)).unwrap();
        assert_eq!(machine.bus.save_data().unwrap(), before);
        abort_transaction(&mut machine.bus).unwrap();
        assert_eq!(machine.bus.save_data().unwrap(), before);

        begin_transaction(&mut machine.bus).unwrap();
        store_roster_with_bindings(&mut machine.bus, 2, &logical, &roster, Some(&bindings)).unwrap();
        let pending = machine.save_state().unwrap();
        let mut restored = crate::Machine::new(rom.clone());
        prepare_cartridge(&mut restored.bus).unwrap();
        enable_paged_cartridge(&mut restored.bus).unwrap();
        restored.load_state(&pending).unwrap();
        assert_eq!(restored.bus.save_data().unwrap(), before);
        commit_transaction(&mut restored.bus).unwrap();
        let saved = restored.bus.save_data().unwrap();
        let mut fresh = crate::Machine::new(rom);
        prepare_cartridge(&mut fresh.bus).unwrap();
        assert!(fresh.bus.load_cartridge_save(saved).is_err());
        enable_paged_cartridge(&mut fresh.bus).unwrap();
        fresh.bus.load_cartridge_save(saved).unwrap();
        let store = FiftySave::decode(&fresh.bus.save_data().unwrap()[FLASH_BYTES..]).unwrap();
        let record = store.get_with_bindings(2, &logical).unwrap().unwrap();
        assert_eq!(record.bindings, Some(bindings));
        assert_eq!(record.roster, roster);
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
        let first = record_offset(0, 0, RECORD_BYTES);
        bytes[first + RECORD_META + 10] ^= 1;
        assert!(FiftySave::decode(&bytes).is_err());
        bytes = store.as_bytes().to_vec();
        bytes[first..first + RECORD_BYTES].fill(EMPTY);
        assert!(FiftySave::decode(&bytes).is_err());
        assert!(FiftySave::decode(&store.as_bytes()[..STORAGE_BYTES - 1]).is_err());
        bytes = store.as_bytes().to_vec();
        bytes[8] ^= 1;
        assert!(FiftySave::decode(&bytes).is_err());
        store.put(0, &image(b"b"), &vec![8; ROSTER_BYTES]).unwrap();
        bytes = store.as_bytes().to_vec();
        let second = record_offset(0, 1, RECORD_BYTES);
        bytes[second..second + RECORD_BYTES].fill(EMPTY);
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
        *invalid.bus.flash.as_mut().unwrap().data.last_mut().unwrap() = 0xff;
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
