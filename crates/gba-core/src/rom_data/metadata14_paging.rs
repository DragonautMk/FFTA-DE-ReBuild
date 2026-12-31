//! Writable EUR character rows and snapshot-resident logical bindings.
use super::{
    build_wide_name_lookup, Catalog, EXTRA_REFERENCES, FIRST_AUTHORED_ID, FIRST_ID,
    LAST_AUTHORED_ID, RECORD_BYTES, REFERENCES,
};
use super::super::clan_fifty_save::CartridgeBindings;
use crate::{
    asset_pack::{AssetPack, Extension, Segment},
    ffta_rom,
    ffta_units::{CLAN_SLOTS, CLAN_UNITS, OTHER_SLOTS, OTHER_UNITS, SLOT_STRIDE},
    Bus, MemMap,
};
use std::collections::{BTreeMap, BTreeSet};

#[path = "metadata14_encounter.rs"]
mod encounters;
pub(crate) use encounters::{
    serve_clan_release, serve_encounter_request, serve_guest_release, serve_recruit_request, serve_speaker_request,
    CLAN_RELEASE_REQUEST, ENCOUNTER_CODE_CHANGES, ENCOUNTER_RELEASE, ENCOUNTER_REQUEST, RECRUIT_REQUEST, SPEAKER_REQUEST,
};
pub(in crate::rom_data) use encounters::{
    build_clan_release, build_recruit_offer_release, RECRUIT_CANDIDATE, SPEAKER_COMMAND,
};

const SLOT_COUNT: usize = 256;
const ROW_BYTES: usize = SLOT_COUNT * RECORD_BYTES;
const INDEX_BYTES: usize = SLOT_COUNT * 2;
const CATALOG_ROW_BYTES: usize = RECORD_BYTES + 2;
const MAGIC: &[u8; 8] = b"FFTAPAG2";
const CATALOG_HEADER: usize = MAGIC.len() + 4;
const PIN_BYTES: usize = 3;
pub(crate) const FIRST_LOGICAL_ID: u16 = FIRST_AUTHORED_ID as u16;
pub(crate) const LAST_LOGICAL_ID: u16 = FIRST_LOGICAL_ID + 9999 - 1;
pub(crate) const PAGED_TABLE: u32 = 0x0241_8000;
pub(super) const PAGED_NAMES: u32 = PAGED_TABLE + ROW_BYTES as u32;
const PAGED_IDS: u32 = PAGED_NAMES + INDEX_BYTES as u32;
const RELEASED: u16 = 0x8000;
const PINNED: u16 = 0x4000;
const ID_BITS: u16 = !(PINNED | RELEASED);
const PAGED_END: u32 = PAGED_IDS + INDEX_BYTES as u32;
const SAVED_SLOTS: u32 = PAGED_END + encounters::WORK_BYTES as u32;
const SAVED_SLOT_BYTES: usize = SLOT_COUNT / 8;
const RETRY_SLOTS: u32 = SAVED_SLOTS + SAVED_SLOT_BYTES as u32;
pub(crate) const PAGED_BYTES: usize = ROW_BYTES + INDEX_BYTES * 2 + encounters::WORK_BYTES + SAVED_SLOT_BYTES * 2;

pub struct PagedCharacter {
    pub row: [u8; RECORD_BYTES],
    pub story_name: u16,
}

/// Location of immutable definitions in the pack being compiled.
pub struct PagedCharacters {
    catalog: u32,
    last: u16,
}

impl PagedCharacters {
    pub fn build(
        rom_sha256: &str,
        definitions: &BTreeMap<u16, PagedCharacter>,
        pinned: &BTreeMap<u8, u16>,
        extension: &mut Extension,
        segments: &mut Vec<Segment>,
    ) -> Result<Self, String> {
        if rom_sha256 != ffta_rom::EUROPE_SHA256 {
            return Err("Paged character rows require the exact European ROM".into());
        }
        let (&first, _) = definitions.first_key_value().ok_or("Missing paged character definitions")?;
        let (&last, _) = definitions.last_key_value().unwrap();
        if first < FIRST_LOGICAL_ID || last > LAST_LOGICAL_ID {
            return Err("Paged character definition is outside the logical character range".into());
        }
        let mut bytes = vec![0; catalog_rows_end(last)];
        bytes[..MAGIC.len()].copy_from_slice(MAGIC);
        bytes[MAGIC.len()..MAGIC.len() + 2].copy_from_slice(&last.to_le_bytes());
        bytes[MAGIC.len() + 2..CATALOG_HEADER].copy_from_slice(&(pinned.len() as u16).to_le_bytes());
        for (&id, character) in definitions {
            if !(1..0x8000).contains(&character.story_name) {
                return Err("Invalid paged story name index".into());
            }
            let name = character.story_name + 1;
            let at = catalog_row(id);
            bytes[at..at + 2].copy_from_slice(&name.to_le_bytes());
            bytes[at + 2..at + CATALOG_ROW_BYTES].copy_from_slice(&character.row);
        }
        let mut identities = BTreeSet::new();
        for (&slot, &id) in pinned {
            if !(FIRST_AUTHORED_ID..=LAST_AUTHORED_ID).contains(&slot)
                || !definitions.contains_key(&id) || !identities.insert(id)
            {
                return Err("Invalid or duplicate fixed character binding".into());
            }
            bytes.push(slot);
            bytes.extend(id.to_le_bytes());
        }
        let catalog = extension.add(segments, bytes)?;
        segments.extend(REFERENCES.iter().chain(EXTRA_REFERENCES).map(|&(_, offset)| Segment {
            offset,
            bytes: PAGED_TABLE.to_le_bytes().into(),
        }));
        build_wide_name_lookup(extension, segments, true)?;
        Ok(Self { catalog, last })
    }

    fn pack<'a>(&self, bus: &'a MemMap) -> Result<&'a AssetPack, String> {
        let pack = bus.asset_pack().ok_or("No paged character asset pack is attached")?;
        if !MAGIC.iter().enumerate().all(|(i, &byte)| pack.byte(self.catalog as usize + i) == Some(byte)) {
            return Err("The attached asset pack does not contain this character catalog".into());
        }
        Ok(pack)
    }

    pub fn binding(&self, bus: &mut MemMap, slot: u8) -> Option<u16> {
        if !super::super::clan_save_assets::has_character_workspace(bus.ewram.len()) {
            return None;
        }
        let id = bus.read16(PAGED_IDS + u32::from(slot) * 2) & ID_BITS;
        (id != 0).then_some(id)
    }

    /// Update a released slot at a boundary where its script and turn copies
    /// have expired. The caller must establish that boundary. Live clan and
    /// guest records are checked again before the row can be replaced.
    pub fn bind_released(&self, bus: &mut MemMap, slot: u8, id: u16) -> Result<(), String> {
        if !(FIRST_AUTHORED_ID..=LAST_AUTHORED_ID).contains(&slot) || !(FIRST_LOGICAL_ID..=self.last).contains(&id) {
            return Err("Invalid character binding slot or logical ID".into());
        }
        if !super::super::clan_save_assets::has_character_workspace(bus.ewram.len()) {
            return Err("The paged character workspace is not installed".into());
        }
        let pack = self.pack(bus)?;
        let offset = self.catalog as usize + catalog_row(id);
        let mut row = [0; CATALOG_ROW_BYTES];
        for (i, byte) in row.iter_mut().enumerate() {
            *byte = pack.byte(offset + i).ok_or("Paged character row is missing from the asset pack")?;
        }
        let name = u16::from_le_bytes([row[0], row[1]]);
        if name == 0 {
            return Err("Paged character is not defined".into());
        }
        let binding = PAGED_IDS + u32::from(slot) * 2;
        let existing = bus.read16(binding);
        if existing & ID_BITS == id {
            bus.write16(binding, existing & !RELEASED);
            return Ok(());
        }
        if existing & PINNED != 0 {
            return Err("Character slot has a fixed binding".into());
        }
        for number in FIRST_AUTHORED_ID..=LAST_AUTHORED_ID {
            if self.binding(bus, number) == Some(id) {
                return Err("Logical character is already bound to another slot".into());
            }
        }
        if live_slots(bus)[usize::from(slot)] {
            return Err("Character slot still belongs to a live record".into());
        }
        if existing != 0 && existing & RELEASED == 0 {
            return Err("Character slot has not been released by guest cleanup".into());
        }
        let at = PAGED_TABLE + u32::from(slot) * RECORD_BYTES as u32;
        for (i, byte) in row[2..].iter().copied().enumerate() {
            bus.write8(at + i as u32, byte);
        }
        bus.write16(PAGED_NAMES + u32::from(slot) * 2, name);
        bus.write16(binding, id);
        Ok(())
    }
}

fn catalog_row(id: u16) -> usize {
    CATALOG_HEADER + usize::from(id - FIRST_LOGICAL_ID) * CATALOG_ROW_BYTES
}

fn catalog_rows_end(last: u16) -> usize {
    catalog_row(last) + CATALOG_ROW_BYTES
}

fn record_slots(bus: &MemMap) -> [bool; SLOT_COUNT] {
    let capacity = super::super::clan_save_assets::workspace_capacity(bus);
    let clan = if capacity == CLAN_SLOTS { CLAN_UNITS } else { super::super::clan_save_assets::ROSTER_ALIAS };
    let mut occupied = [false; SLOT_COUNT];
    for (base, count) in [(clan, capacity), (OTHER_UNITS, OTHER_SLOTS)] {
        for index in 0..count {
            if let Some(at) = bus.ewram_offset(base + index * SLOT_STRIDE + 4, 1) {
                occupied[usize::from(bus.ewram[at])] = true;
            }
        }
    }
    occupied
}

fn reserved_slots(bus: &MemMap) -> [u8; SAVED_SLOT_BYTES] {
    let mut reserved = [0; SAVED_SLOT_BYTES];
    if let Some(start) = bus.ewram_offset(SAVED_SLOTS, SAVED_SLOT_BYTES * 2) {
        let (saved, retry) = bus.ewram[start..start + SAVED_SLOT_BYTES * 2].split_at(SAVED_SLOT_BYTES);
        for ((flags, saved), retry) in reserved.iter_mut().zip(saved).zip(retry) {
            *flags = saved | retry;
        }
        let at = bus.ewram_offset(encounters::RECRUIT_SLOT, 4).unwrap();
        let slot = usize::from(bus.ewram[at]);
        reserved[slot / 8] |= 1 << (slot % 8);
    }
    reserved
}

fn live_slots(bus: &mut MemMap) -> [bool; SLOT_COUNT] {
    let mut occupied = record_slots(bus);
    if super::super::clan_save_assets::has_character_workspace(bus.ewram.len()) {
        let reserved = reserved_slots(bus);
        for (slot, used) in occupied.iter_mut().enumerate() {
            *used |= reserved[slot / 8] & (1 << (slot % 8)) != 0;
        }
    }
    occupied
}

fn reserve_slots(bus: &mut MemMap, address: u32, slots: impl Iterator<Item = u8>) {
    let start = bus.ewram_offset(address, SAVED_SLOT_BYTES).unwrap();
    bus.ewram[start..start + SAVED_SLOT_BYTES].fill(0);
    for slot in slots.map(usize::from) {
        bus.ewram[start + slot / 8] |= 1 << (slot % 8);
    }
}

pub(crate) fn keep_retry_bindings(bus: &mut MemMap) {
    if super::super::clan_save_assets::has_character_workspace(bus.ewram.len()) {
        let occupied = record_slots(bus);
        let slots = (FIRST_AUTHORED_ID..=LAST_AUTHORED_ID).filter(|&slot| occupied[usize::from(slot)]);
        reserve_slots(bus, RETRY_SLOTS, slots);
    }
}

pub(crate) fn capture_cartridge_bindings(
    bus: &MemMap, slots: &BTreeSet<u8>,
) -> Result<Option<CartridgeBindings>, String> {
    if !super::super::clan_save_assets::has_character_workspace(bus.ewram.len()) {
        return Ok(None);
    }
    let start = bus.ewram_offset(PAGED_IDS, INDEX_BYTES)
        .ok_or("Missing paged character bindings")?;
    let mut bindings = BTreeMap::new();
    let mut dynamic = false;
    let reserved = reserved_slots(bus);
    let live = record_slots(bus);
    for &slot in slots {
        let at = start + usize::from(slot) * 2;
        let binding = u16::from_le_bytes([bus.ewram[at], bus.ewram[at + 1]]);
        let id = binding & ID_BITS;
        let index = usize::from(slot);
        if id == 0 || (binding & RELEASED != 0 && !live[index] && reserved[index / 8] & (1 << (index % 8)) == 0) {
            return Err(format!("Character slot {slot} has no active binding in this cartridge save"));
        }
        dynamic |= binding & PINNED == 0;
        bindings.insert(slot, id);
    }
    let pack = bus.asset_pack().ok_or("Missing paged character asset pack")?;
    Ok(dynamic.then(|| CartridgeBindings { pack: pack.content_identity(), slots: bindings }))
}

pub(crate) fn restore_cartridge_bindings(
    bus: &mut MemMap, slots: &BTreeSet<u8>, bindings: Option<&CartridgeBindings>,
) -> Result<BTreeMap<u8, u8>, String> {
    let prepared = super::super::clan_save_assets::has_character_workspace(bus.ewram.len());
    let Some(bindings) = bindings else {
        if capture_cartridge_bindings(bus, slots)?.is_some() {
            return Err("The save lacks its temporary character bindings".into());
        }
        if prepared {
            reserve_slots(bus, SAVED_SLOTS, std::iter::empty());
        }
        return Ok(BTreeMap::new());
    };
    if !prepared {
        return Err("The cartridge save needs its paged character profile".into());
    }
    let pack = bus.asset_pack().ok_or("Missing paged character asset pack")?;
    if pack.content_identity() != bindings.pack || !bindings.slots.keys().eq(slots.iter()) {
        return Err("The saved character bindings do not match the active profile and roster".into());
    }
    let (catalog, bytes) = catalog_segment(pack)?;
    let last = u16::from_le_bytes(bytes[MAGIC.len()..MAGIC.len() + 2].try_into().unwrap());
    let table = PagedCharacters { catalog, last };
    let start = bus.ewram_offset(PAGED_TABLE, PAGED_BYTES).unwrap();
    let range = start..start + PAGED_BYTES;
    let before = bus.ewram[range.clone()].to_vec();
    // This load supersedes the last staged roster on success. A failed
    // load restores its reservations along with the table.
    reserve_slots(bus, SAVED_SLOTS, std::iter::empty());
    let restored = (|| {
        let authored = FIRST_AUTHORED_ID..=LAST_AUTHORED_ID;
        let mut occupied = live_slots(bus);
        let mut existing = BTreeMap::new();
        for slot in authored.clone() {
            let flags = bus.read16(PAGED_IDS + u32::from(slot) * 2);
            let id = flags & ID_BITS;
            if id != 0 {
                existing.insert(id, slot);
            }
            occupied[usize::from(slot)] |= flags != 0 && flags & RELEASED == 0;
        }

        let mut destinations = BTreeMap::new();
        // Keep existing identities and honor free original slots before
        // assigning any of the displaced identities to spare slots.
        for id in bindings.slots.values() {
            if let Some(&target) = existing.get(id) {
                occupied[usize::from(target)] = true;
            }
        }
        for (&slot, id) in &bindings.slots {
            let target = existing.get(id).copied()
                .or_else(|| (!occupied[usize::from(slot)]).then_some(slot));
            if let Some(target) = target {
                destinations.insert(slot, target);
                occupied[usize::from(target)] = true;
            }
        }
        for (&slot, &id) in &bindings.slots {
            let target = if let Some(&target) = destinations.get(&slot) {
                target
            } else {
                let target = authored.clone().find(|&at| !occupied[usize::from(at)])
                    .ok_or("No free character slot for the cartridge roster")?;
                occupied[usize::from(target)] = true;
                destinations.insert(slot, target);
                target
            };
            if existing.get(&id) != Some(&target) {
                table.bind_released(bus, target, id)?;
                // New bindings belong to the staged roster. Once the staged
                // copy is replaced, live records and retry copies keep ownership.
                bus.write16(PAGED_IDS + u32::from(target) * 2, id | RELEASED);
            }
        }
        reserve_slots(bus, SAVED_SLOTS, destinations.values().copied());
        destinations.retain(|source, target| source != target);
        Ok(destinations)
    })();
    if restored.is_err() {
        bus.ewram[range].copy_from_slice(&before);
    }
    restored
}

fn catalog_segment(pack: &AssetPack) -> Result<(u32, &[u8]), String> {
    let mut catalogs = pack.segments().filter(|(at, bytes)| {
        *at >= crate::asset_pack::EXTENSION_START && bytes.starts_with(MAGIC)
    });
    let (offset, catalog) = catalogs.next().ok_or("Missing paged character catalog")?;
    if catalog.len() < CATALOG_HEADER || catalogs.next().is_some() {
        return Err("Invalid paged character catalog segment".into());
    }
    Ok((offset, catalog))
}

fn redirects_workspace(pack: &AssetPack, at: u32) -> bool {
    let root = PAGED_TABLE.to_le_bytes();
    root.iter().enumerate().all(|(i, &byte)| pack.byte(at as usize + i) == Some(byte))
}

pub(crate) fn uses_paged_workspace(pack: &AssetPack) -> bool {
    REFERENCES.iter().chain(EXTRA_REFERENCES).any(|&(_, at)| redirects_workspace(pack, at))
}

pub(crate) fn workspace_seed(pack: &AssetPack, rom: &[u8]) -> Result<Option<Vec<u8>>, String> {
    if !uses_paged_workspace(pack) {
        return Ok(None);
    }
    if !REFERENCES.iter().chain(EXTRA_REFERENCES).all(|&(_, at)| redirects_workspace(pack, at)) {
        return Err("The paged character pack does not redirect all table readers".into());
    }
    let original = Catalog::from_rom(rom)?.decoded;
    let mut workspace = vec![0; PAGED_BYTES];
    let start = usize::from(FIRST_ID) * RECORD_BYTES;
    let bytes = original.source_bytes();
    workspace[start..start + bytes.len()].copy_from_slice(&bytes);
    for (i, byte) in workspace[start..start + bytes.len()].iter_mut().enumerate() {
        if let Some(edited) = pack.byte(original.source_offset as usize + i) {
            *byte = edited;
        }
    }
    let (_, catalog) = catalog_segment(pack)?;
    let half = |at: usize| u16::from_le_bytes([catalog[at], catalog[at + 1]]);
    let last = half(MAGIC.len());
    let pinned = usize::from(half(MAGIC.len() + 2));
    if !(FIRST_LOGICAL_ID..=LAST_LOGICAL_ID).contains(&last)
        || catalog_rows_end(last) + pinned * PIN_BYTES != catalog.len()
    {
        return Err("Invalid paged character catalog size".into());
    }
    let mut slots = BTreeSet::new();
    let mut identities = BTreeSet::new();
    for entry in catalog[catalog_rows_end(last)..].chunks_exact(PIN_BYTES) {
        let slot = entry[0];
        let id = u16::from_le_bytes([entry[1], entry[2]]);
        if !(FIRST_AUTHORED_ID..=LAST_AUTHORED_ID).contains(&slot)
            || !(FIRST_LOGICAL_ID..=last).contains(&id)
            || !slots.insert(slot) || !identities.insert(id)
        {
            return Err("Invalid or duplicate fixed character binding".into());
        }
        let row = catalog_row(id);
        if half(row) == 0 {
            return Err("Fixed character has no catalog definition".into());
        }
        let index = usize::from(slot) * 2;
        let at = usize::from(slot) * RECORD_BYTES;
        workspace[at..at + RECORD_BYTES].copy_from_slice(&catalog[row + 2..row + CATALOG_ROW_BYTES]);
        workspace[ROW_BYTES + index..ROW_BYTES + index + 2].copy_from_slice(&catalog[row..row + 2]);
        let at = ROW_BYTES + INDEX_BYTES + index;
        workspace[at..at + 2].copy_from_slice(&(id | PINNED).to_le_bytes());
    }
    Ok(Some(workspace))
}
