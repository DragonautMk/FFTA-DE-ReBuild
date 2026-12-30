//! Writable EUR character rows and snapshot-resident logical bindings.
use super::{
    build_wide_name_lookup, Catalog, EXTRA_REFERENCES, FIRST_AUTHORED_ID, FIRST_ID,
    LAST_AUTHORED_ID, RECORD_BYTES, REFERENCES,
};
use crate::{
    asset_pack::{AssetPack, Extension, Segment},
    ffta_rom,
    ffta_units::{CLAN_SLOTS, CLAN_UNITS, OTHER_SLOTS, OTHER_UNITS, SLOT_STRIDE},
    Bus, MemMap,
};
use std::collections::BTreeMap;

#[path = "metadata14_encounter.rs"]
mod encounters;
pub(crate) use encounters::{serve_encounter_request, serve_guest_release, ENCOUNTER_CODE_CHANGES, ENCOUNTER_RELEASE, ENCOUNTER_REQUEST};

const SLOT_COUNT: usize = 256;
const ROW_BYTES: usize = SLOT_COUNT * RECORD_BYTES;
const INDEX_BYTES: usize = SLOT_COUNT * 2;
const CATALOG_ROW_BYTES: usize = RECORD_BYTES + 2;
const MAGIC: &[u8; 8] = b"FFTAPAGE";
const FIRST_LOGICAL_ID: u16 = FIRST_AUTHORED_ID as u16;
const LAST_LOGICAL_ID: u16 = FIRST_LOGICAL_ID + 9999 - 1;
pub(crate) const PAGED_TABLE: u32 = 0x0241_8000;
pub(super) const PAGED_NAMES: u32 = PAGED_TABLE + ROW_BYTES as u32;
const PAGED_IDS: u32 = PAGED_NAMES + INDEX_BYTES as u32;
const RELEASED: u16 = 0x8000;
const PAGED_END: u32 = PAGED_IDS + INDEX_BYTES as u32;
pub(crate) const PAGED_BYTES: usize = ROW_BYTES + INDEX_BYTES * 2 + encounters::WORK_BYTES;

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
        let mut bytes = vec![0; MAGIC.len() + (usize::from(last - FIRST_LOGICAL_ID) + 1) * CATALOG_ROW_BYTES];
        bytes[..MAGIC.len()].copy_from_slice(MAGIC);
        for (&id, character) in definitions {
            if character.story_name == 0 || usize::from(character.story_name) >= super::super::text_short::ENTRY_COUNT + 9999 {
                return Err("Invalid paged story name index".into());
            }
            let name = character.story_name + 1;
            let at = MAGIC.len() + usize::from(id - FIRST_LOGICAL_ID) * CATALOG_ROW_BYTES;
            bytes[at..at + 2].copy_from_slice(&name.to_le_bytes());
            bytes[at + 2..at + CATALOG_ROW_BYTES].copy_from_slice(&character.row);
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
        let id = bus.read16(PAGED_IDS + u32::from(slot) * 2) & !RELEASED;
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
        let offset = self.catalog as usize + MAGIC.len() + usize::from(id - FIRST_LOGICAL_ID) * CATALOG_ROW_BYTES;
        let mut row = [0; CATALOG_ROW_BYTES];
        for (i, byte) in row.iter_mut().enumerate() {
            *byte = pack.byte(offset + i).ok_or("Paged character row is missing from the asset pack")?;
        }
        let name = u16::from_le_bytes([row[0], row[1]]);
        if name == 0 {
            return Err("Paged character is not defined".into());
        }
        if self.binding(bus, slot) == Some(id) {
            bus.write16(PAGED_IDS + u32::from(slot) * 2, id);
            return Ok(());
        }
        for number in FIRST_AUTHORED_ID..=LAST_AUTHORED_ID {
            if self.binding(bus, number) == Some(id) {
                return Err("Logical character is already bound to another slot".into());
            }
        }
        if live_slots(bus)[usize::from(slot)] {
            return Err("Character slot still belongs to a live record".into());
        }
        let at = PAGED_TABLE + u32::from(slot) * RECORD_BYTES as u32;
        for (i, byte) in row[2..].iter().copied().enumerate() {
            bus.write8(at + i as u32, byte);
        }
        bus.write16(PAGED_NAMES + u32::from(slot) * 2, name);
        bus.write16(PAGED_IDS + u32::from(slot) * 2, id);
        Ok(())
    }
}

fn live_slots(bus: &mut MemMap) -> [bool; SLOT_COUNT] {
    let capacity = super::super::clan_save_assets::workspace_capacity(bus);
    let clan = if capacity == CLAN_SLOTS { CLAN_UNITS } else { super::super::clan_save_assets::ROSTER_ALIAS };
    let mut occupied = [false; SLOT_COUNT];
    for (base, count) in [(clan, capacity), (OTHER_UNITS, OTHER_SLOTS)] {
        for index in 0..count {
            occupied[usize::from(bus.read8(base + index * SLOT_STRIDE + 4))] = true;
        }
    }
    occupied
}

pub(crate) fn workspace_seed(pack: &AssetPack, rom: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let root = PAGED_TABLE.to_le_bytes();
    let redirected = |&(_, at): &(u32, u32)| {
        root.iter().enumerate().all(|(i, &byte)| pack.byte(at as usize + i) == Some(byte))
    };
    if !REFERENCES.iter().chain(EXTRA_REFERENCES).any(redirected) {
        return Ok(None);
    }
    if !REFERENCES.iter().chain(EXTRA_REFERENCES).all(redirected) {
        return Err("The paged character pack does not redirect all table readers".into());
    }
    let original = Catalog::from_rom(rom)?.decoded;
    let mut bytes = original.source_bytes();
    for (i, byte) in bytes.iter_mut().enumerate() {
        if let Some(edited) = pack.byte(original.source_offset as usize + i) {
            *byte = edited;
        }
    }
    Ok(Some(bytes))
}

pub(crate) fn install_workspace(bus: &mut MemMap, original: &[u8]) {
    let base = bus.ewram.len();
    bus.ewram.resize(base + PAGED_BYTES, 0);
    let start = base + usize::from(FIRST_ID) * RECORD_BYTES;
    bus.ewram[start..start + original.len()].copy_from_slice(original);
}
