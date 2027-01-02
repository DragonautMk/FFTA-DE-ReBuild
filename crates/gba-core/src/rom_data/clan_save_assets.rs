//! European clan extension transport for the existing cartridge slots.
//!
//! The normal and suspend formats both use four Flash sectors. Their stock
//! ranges remain in place while three more units fit after the suspend range.
//! The additional units, save buffer and roster lists occupy distinct aliases.
use super::thumb_asm::{cond, Asm, Label};
use crate::{
    asset_pack::{Extension, Segment},
    ffta_rom,
    ffta_units::{CLAN_SLOTS, CLAN_UNITS, SLOT_STRIDE},
    mem::{MemMap, STOCK_EWRAM_BYTES},
};

pub const CLAN_CAPACITY: u32 = 27;
pub const NEXT_CLAN_CAPACITY: u32 = 50;
const EXTRA_SLOTS: u32 = CLAN_CAPACITY - CLAN_SLOTS;
pub(super) const EXTRA_BYTES: u32 = EXTRA_SLOTS * SLOT_STRIDE;
pub const ROSTER_ALIAS: u32 = 0x0240_0000 + (CLAN_UNITS - GAME);
pub const OVERFLOW: u32 = ROSTER_ALIAS + CLAN_SLOTS * SLOT_STRIDE;
pub const SAVE_BUFFER: u32 = 0x0240_4000;
pub const MENU_LIST: u32 = 0x0240_8100;
pub const DISPATCH_POINTERS: u32 = 0x0240_8200;
pub const DISPATCH_INDICES: u32 = dispatch_indices(CLAN_CAPACITY);
pub const fn dispatch_indices(capacity: u32) -> u32 {
    DISPATCH_POINTERS + (capacity * 4).next_multiple_of(16)
}
const SAVE_BUFFER_BYTES: u32 = SECTORS_BYTES + 4;
const fn workspace_regions(capacity: u32) -> [(u32, u32); 5] {
    let indices = dispatch_indices(capacity);
    let index_bytes = capacity.next_multiple_of(4);
    [
        (OVERFLOW, (capacity - CLAN_SLOTS) * SLOT_STRIDE),
        (SAVE_BUFFER, SAVE_BUFFER_BYTES),
        (MENU_LIST, index_bytes),
        (DISPATCH_POINTERS, capacity * 4),
        (indices, index_bytes),
    ]
}

/// Bytes of the records beyond the original clan with 50 members.
pub const FIFTY_EXTRA_BYTES: u32 = (NEXT_CLAN_CAPACITY - CLAN_SLOTS) * SLOT_STRIDE;
/// Serialized records of the save being written.
pub const FIFTY_STAGE: u32 = 0x0240_9000;
/// Records that belong to the save last loaded into the game's staging buffer.
pub const FIFTY_LOADED: u32 = 0x0240_b000;
/// Records that belong to the game's pre-mission copy of the clan.
pub const FIFTY_RETRY: u32 = 0x0240_d000;
/// Storage request word, followed by its result word.
pub const FIFTY_REQUEST: u32 = 0x0240_f000;
/// Generated Party icons, followed by a word requesting an OBJ upload.
pub const FIFTY_PARTY_ICONS: u32 = 0x0241_0000;
pub const PARTY_ICON_BYTES: u32 = 640;
pub(crate) const FIFTY_PARTY_UPLOAD: u32 =
    FIFTY_PARTY_ICONS + NEXT_CLAN_CAPACITY * PARTY_ICON_BYTES;

const WORKSPACE_REGIONS: [(u32, u32); 5] = workspace_regions(CLAN_CAPACITY);
const PAGED_STOCK_REGIONS: [(u32, u32); 4] = [
    (SAVE_BUFFER, SAVE_BUFFER_BYTES),
    (FIFTY_STAGE, FIFTY_EXTRA_BYTES),
    (FIFTY_LOADED, FIFTY_EXTRA_BYTES),
    (FIFTY_REQUEST, 8),
];
const PAGED_27_REGIONS: [(u32, u32); 9] = {
    let [a, b, c, d, e] = WORKSPACE_REGIONS;
    [a, b, c, d, e,
        (FIFTY_STAGE, FIFTY_EXTRA_BYTES),
        (FIFTY_LOADED, FIFTY_EXTRA_BYTES),
        (FIFTY_RETRY, EXTRA_BYTES),
        (FIFTY_REQUEST, 8),
    ]
};
const NEXT_WORKSPACE_REGIONS: [(u32, u32); 10] = {
    let [a, b, c, d, e] = workspace_regions(NEXT_CLAN_CAPACITY);
    [
        a,
        b,
        c,
        d,
        e,
        (FIFTY_STAGE, FIFTY_EXTRA_BYTES),
        (FIFTY_LOADED, FIFTY_EXTRA_BYTES),
        (FIFTY_RETRY, FIFTY_EXTRA_BYTES),
        (FIFTY_REQUEST, 8),
        (FIFTY_PARTY_ICONS, NEXT_CLAN_CAPACITY * PARTY_ICON_BYTES + 4),
    ]
};
const RACE_WORKSPACE_REGIONS: [(u32, u32); 2] = [
    (SAVE_BUFFER, SAVE_BUFFER_BYTES),
    (super::race_assets::DISCOVERY_START, 3 * super::race_assets::DISCOVERY_BYTES as u32),
];
const FIFTY_RACE_WORKSPACE_REGIONS: [(u32, u32); 11] = {
    let [a, b, c, d, e, f, g, h, i, j] = NEXT_WORKSPACE_REGIONS;
    [a, b, c, d, e, f, g, h, i, j,
        (super::race_assets::DISCOVERY_START, 4 * super::race_assets::DISCOVERY_BYTES as u32)]
};

fn workspace_size(regions: &[(u32, u32)]) -> usize {
    regions.iter().map(|(_, length)| *length as usize).sum()
}

fn regions_for_size(ewram_bytes: usize) -> &'static [(u32, u32)] {
    let base = if has_character_workspace(ewram_bytes) {
        ewram_bytes - super::metadata14::PAGED_BYTES
    } else {
        ewram_bytes
    };
    if base == fifty_race_workspace_size() {
        &FIFTY_RACE_WORKSPACE_REGIONS
    } else if base == STOCK_EWRAM_BYTES + workspace_size(&NEXT_WORKSPACE_REGIONS) {
        &NEXT_WORKSPACE_REGIONS
    } else if base == STOCK_EWRAM_BYTES + workspace_size(&WORKSPACE_REGIONS) {
        &WORKSPACE_REGIONS
    } else if base == STOCK_EWRAM_BYTES + workspace_size(&PAGED_STOCK_REGIONS) {
        &PAGED_STOCK_REGIONS
    } else if base == STOCK_EWRAM_BYTES + workspace_size(&PAGED_27_REGIONS) {
        &PAGED_27_REGIONS
    } else if base == race_workspace_size() {
        &RACE_WORKSPACE_REGIONS
    } else {
        &[]
    }
}

pub(crate) fn has_character_workspace(ewram_bytes: usize) -> bool {
    let start = STOCK_EWRAM_BYTES + super::metadata14::PAGED_BYTES;
    ewram_bytes == start
        || ewram_bytes == start + workspace_size(&WORKSPACE_REGIONS)
        || ewram_bytes == start + workspace_size(&NEXT_WORKSPACE_REGIONS)
        || ewram_bytes == start + workspace_size(&FIFTY_RACE_WORKSPACE_REGIONS)
        || ewram_bytes == start + workspace_size(&PAGED_STOCK_REGIONS)
        || ewram_bytes == start + workspace_size(&PAGED_27_REGIONS)
}

pub(crate) fn workspace_offset(address: u32, ewram_bytes: usize) -> Option<usize> {
    let mut offset = STOCK_EWRAM_BYTES;
    for &(start, bytes) in regions_for_size(ewram_bytes) {
        if (start..start + bytes).contains(&address) {
            return Some(offset + (address - start) as usize);
        }
        offset += bytes as usize;
    }
    let start = super::metadata14::PAGED_TABLE;
    let end = start + super::metadata14::PAGED_BYTES as u32;
    if has_character_workspace(ewram_bytes) && (start..end).contains(&address) {
        return Some(offset + (address - start) as usize);
    }
    None
}

pub(crate) fn intersects_workspace(first: u32, last: u32, ewram_bytes: usize) -> bool {
    regions_for_size(ewram_bytes)
        .iter()
        .any(|&(start, bytes)| first < start + bytes && last >= start)
        || (has_character_workspace(ewram_bytes)
            && first < super::metadata14::PAGED_TABLE + super::metadata14::PAGED_BYTES as u32
            && last >= super::metadata14::PAGED_TABLE)
}

pub(super) fn race_workspace_size() -> usize {
    STOCK_EWRAM_BYTES + workspace_size(&RACE_WORKSPACE_REGIONS)
}

fn fifty_race_workspace_size() -> usize {
    STOCK_EWRAM_BYTES + workspace_size(&FIFTY_RACE_WORKSPACE_REGIONS)
}

pub(crate) fn prepare_fifty_race_workspace(bus: &mut MemMap) {
    debug_assert_eq!(bus.ewram.len(), STOCK_EWRAM_BYTES + workspace_size(&NEXT_WORKSPACE_REGIONS));
    bus.ewram.resize(fifty_race_workspace_size(), 0);
}

pub(super) fn has_race_workspace(ewram_bytes: usize) -> bool {
    ewram_bytes == race_workspace_size() || regions_for_size(ewram_bytes) == FIFTY_RACE_WORKSPACE_REGIONS
}

/// Reserve the additional memory before running a program that uses the
/// relocated roster. Ordinarily EWRAM addresses in this range are mirrors.
pub fn prepare_workspace(bus: &mut MemMap) -> Result<(), String> {
    prepare_workspace_for_capacity(bus, CLAN_CAPACITY)
}

/// Prepare a fresh workspace for a verified capacity.
pub fn prepare_workspace_for_capacity(bus: &mut MemMap, capacity: u32) -> Result<(), String> {
    if ffta_rom::digest(&bus.rom) != ffta_rom::EUROPE_SHA256 {
        return Err("The clan roster workspace requires the exact European ROM".into());
    }
    let regions: &[(u32, u32)] = match capacity {
        CLAN_CAPACITY => &WORKSPACE_REGIONS,
        NEXT_CLAN_CAPACITY => &NEXT_WORKSPACE_REGIONS,
        _ => return Err(format!("Unsupported clan workspace capacity {capacity}")),
    };
    let size = STOCK_EWRAM_BYTES + workspace_size(regions)
        + if has_character_workspace(bus.ewram.len()) { super::metadata14::PAGED_BYTES } else { 0 };
    if bus.ewram.len() != STOCK_EWRAM_BYTES && bus.ewram.len() != size {
        return Err("Changing the clan workspace requires a fresh machine".into());
    }
    bus.ewram.resize(size, 0);
    Ok(())
}

pub(crate) fn prepare_paged_workspace(bus: &mut MemMap, capacity: u32) -> Result<(), String> {
    let regions: &[(u32, u32)] = match capacity {
        CLAN_SLOTS => &PAGED_STOCK_REGIONS,
        CLAN_CAPACITY => &PAGED_27_REGIONS,
        _ => return Err(format!("Unsupported paged workspace capacity {capacity}")),
    };
    let current = bus.ewram.len();
    let legacy = capacity == CLAN_CAPACITY && current == STOCK_EWRAM_BYTES + workspace_size(&WORKSPACE_REGIONS);
    if (current != STOCK_EWRAM_BYTES && !legacy) || ffta_rom::digest(&bus.rom) != ffta_rom::EUROPE_SHA256 {
        return Err("The paged cartridge requires a fresh European machine".into());
    }
    bus.ewram.resize(STOCK_EWRAM_BYTES + workspace_size(regions), 0);
    Ok(())
}

pub(crate) fn has_cartridge_workspace(bus: &MemMap) -> bool {
    let regions = regions_for_size(bus.ewram.len());
    regions == NEXT_WORKSPACE_REGIONS || regions == FIFTY_RACE_WORKSPACE_REGIONS
        || regions == PAGED_STOCK_REGIONS || regions == PAGED_27_REGIONS
}

pub(crate) fn workspace_capacity(bus: &MemMap) -> u32 {
    let regions = regions_for_size(bus.ewram.len());
    if regions == NEXT_WORKSPACE_REGIONS || regions == FIFTY_RACE_WORKSPACE_REGIONS {
        NEXT_CLAN_CAPACITY
    } else if regions == WORKSPACE_REGIONS || regions == PAGED_27_REGIONS {
        CLAN_CAPACITY
    } else {
        CLAN_SLOTS
    }
}

pub(super) const GAME: u32 = 0x0200_0000;
pub(crate) const NORMAL: u32 = 0x2fc4;
pub(crate) const SUSPEND: u32 = 0x3ca8;
pub(crate) const SECTORS_BYTES: u32 = 0x4000;
pub(super) const COPY: u32 = 0x0814_7dc1;
const CLEAR_HELPER_WORD: u32 = 0x0837_0eb0;
pub(super) const NAME_INDEX: u32 = 0x080c_db55;
pub(super) const NAME_POINTER: u32 = 0x080c_dc11;
pub(super) const FLASH_WRITE: u32 = 0x0813_f3b1;
pub(super) const FLASH_READ: u32 = 0x0813_f6a1;
pub(crate) const WRITE_CALL: u32 = 0x0813_f2dc;
pub(super) const READ_CALL: u32 = 0x0813_f5ac;
pub(super) const LOAD_SIZE: u32 = 0x0813_f6b4;
pub(super) const NEW_GAME: u32 = 0x0800_97f0;
pub(crate) const MARKER_OFFSET: u32 = SUSPEND + EXTRA_BYTES;
pub(crate) const MARKER: [u8; 8] = *b"FFTA27\r\n";
pub(super) const MARKER_LOW: u32 = u32::from_le_bytes([MARKER[0], MARKER[1], MARKER[2], MARKER[3]]);
pub(super) const MARKER_HIGH: u32 = u32::from_le_bytes([MARKER[4], MARKER[5], MARKER[6], MARKER[7]]);
pub(crate) const EXPANDED_BYTES: u32 = MARKER_OFFSET + MARKER.len() as u32;
const SECTOR_BYTES: usize = 0x1000;
pub(crate) const FIFTY_MARKER: [u8; 8] = *b"FFTA50\r\n";
pub(crate) const FIFTY_MARKER_OFFSET: u32 = MARKER_OFFSET;
/// The logical image of a 50-member save ends with its roster digest.
pub(crate) const FIFTY_IMAGE_BYTES: u32 = FIFTY_MARKER_OFFSET + 8 + 32;

/// Reject expanded cartridge slots before a stock session can open and overwrite them.
pub fn validate_flash_layout(flash: &[u8], expanded: bool) -> Result<(), String> {
    validate_cartridge_layout(flash, if expanded { CLAN_CAPACITY } else { CLAN_SLOTS })
}

/// Check the host-side layout before loading or preserving a cartridge save.
pub fn validate_cartridge_layout(flash: &[u8], capacity: u32) -> Result<(), String> {
    validate_cartridge_layout_for_machine(flash, capacity, false)
}

pub(crate) fn validate_cartridge_layout_for_machine(
    flash: &[u8],
    capacity: u32,
    race_probe: bool,
) -> Result<(), String> {
    use super::clan_fifty_save::{CARTRIDGE_BYTES, PAGED_CARTRIDGE_BYTES, FLASH_BYTES, FiftySave};
    if matches!(flash.len(), CARTRIDGE_BYTES | PAGED_CARTRIDGE_BYTES) {
        let expected = FiftySave::decode(&flash[FLASH_BYTES..])?.capacity();
        return if expected == capacity { Ok(()) } else {
            Err(format!("This cartridge save requires its {expected}-member clan profile"))
        };
    }
    if capacity == NEXT_CLAN_CAPACITY && flash.len() != FLASH_BYTES {
        return Err("Invalid 50-member cartridge save size".into());
    }
    let marker_in_sector = MARKER_OFFSET as usize % SECTOR_BYTES;
    let has = |marker: [u8; 8]| {
        flash.len() == FLASH_BYTES
            && flash.chunks_exact(SECTOR_BYTES).any(|sector| {
                sector[marker_in_sector..marker_in_sector + marker.len()] == marker
            })
    };
    if has(FIFTY_MARKER) {
        return Err("This cartridge save lost its clan extension. Restore a complete copy.".into());
    }
    if has(MARKER) && capacity == CLAN_SLOTS {
        return Err("This cartridge uses the legacy 27-member save format. Open it with Clan Expansion 50 to migrate it.".into());
    }
    if super::race_save_probe::has_race_marker(flash) && !race_probe {
        return Err("This cartridge save requires the EUR race discovery probe".into());
    }
    Ok(())
}

/// An extended cartridge can also import the original 64 KiB Flash image.
pub fn cartridge_size_matches(expected: usize, actual: usize) -> bool {
    use super::clan_fifty_save::{CARTRIDGE_BYTES, PAGED_CARTRIDGE_BYTES, FLASH_BYTES};
    expected != 0 && (actual == expected
        || (matches!(expected, CARTRIDGE_BYTES | PAGED_CARTRIDGE_BYTES) && actual == FLASH_BYTES)
        || (expected == PAGED_CARTRIDGE_BYTES && actual == CARTRIDGE_BYTES))
}

pub(super) fn call(a: &mut Asm, branch: Label, target: u32) {
    a.ldr_word(3, target);
    a.bl(branch);
}
pub(super) fn clear(a: &mut Asm, branch: Label, address: u32, length: u32) {
    a.ldr_word(0, address);
    a.ldr_word(1, length);
    a.ldr_word(3, CLEAR_HELPER_WORD);
    a.ldr(3, 3, 0);
    a.bl(branch);
}
// The caller's slot number stays in r4.
pub(super) fn stock_size(a: &mut Asm, reg: u16) {
    let normal = a.label();
    a.ldr_word(reg, NORMAL);
    a.cmp(4, 1);
    a.b_if(cond::LS, normal);
    a.ldr_word(reg, SUSPEND);
    a.at(normal);
}

fn write_overlay() -> Result<Vec<u8>, String> {
    let mut a = Asm::default();
    let branch = a.label();
    let save = a.label();
    let next = a.label();
    let end = a.label();
    a.code(0xb5f0); // push {r4-r7, lr}
    a.mov_hi(4, 8);
    clear(&mut a, branch, SAVE_BUFFER, SECTORS_BYTES);
    a.ldr_word(0, SAVE_BUFFER);
    a.mov_hi(1, 9);
    stock_size(&mut a, 2);
    call(&mut a, branch, COPY);

    a.mov_hi(0, 9);
    a.ldr_word(1, GAME);
    a.cmp_reg(0, 1);
    a.b_if(cond::NE, end);
    a.ldr_word(5, OVERFLOW);
    a.ldr_word(6, SAVE_BUFFER + SUSPEND);
    a.mov(7, EXTRA_SLOTS as u8);
    a.at(save);
    a.ldrb(0, 5, 4);
    a.cmp(0, 0);
    a.b_if(cond::EQ, next);
    a.copy(0, 6);
    a.copy(1, 5);
    a.ldr_word(2, SLOT_STRIDE);
    call(&mut a, branch, COPY);
    a.copy(0, 5);
    call(&mut a, branch, NAME_INDEX);
    a.str(0, 6, 0);
    a.at(next);
    a.ldr_word(2, SLOT_STRIDE);
    a.add3(5, 5, 2);
    a.add3(6, 6, 2);
    a.sub(7, 1);
    a.b_if(cond::NE, save);
    a.at(end);

    a.ldr_word(0, SAVE_BUFFER + MARKER_OFFSET);
    a.ldr_word(1, MARKER_LOW);
    a.str(1, 0, 0);
    a.ldr_word(1, MARKER_HIGH);
    a.str(1, 0, 4);
    a.copy(0, 4);
    a.ldr_word(1, SAVE_BUFFER);
    call(&mut a, branch, FLASH_WRITE);
    a.copy(4, 0);
    a.mov_hi(0, 9);
    a.ldr_word(1, SAVE_BUFFER);
    a.mov(2, 0x80);
    call(&mut a, branch, COPY);
    a.copy(0, 4);
    return_to(&mut a, WRITE_CALL + 8);
    a.at(branch);
    a.bx(3);
    a.finish()
}

fn read_overlay() -> Result<Vec<u8>, String> {
    let mut a = Asm::default();
    let branch = a.label();
    let loaded = a.label();
    let bind = a.label();
    let next = a.label();
    let finish = a.label();
    let failure = a.label();
    a.code(0xb5f0); // push {r4-r7, lr}
    a.mov_hi(4, 9);
    a.copy(5, 7); // Current loader's destination.
    a.ldr_word(6, SAVE_BUFFER);
    a.ldr_word(7, SAVE_BUFFER + SECTORS_BYTES);
    a.ldr_word(1, SAVE_BUFFER + MARKER_OFFSET);
    a.mov(0, 0);
    a.str(0, 1, 0);
    a.str(0, 1, 4);
    a.ldr_word(0, EXPANDED_BYTES);
    a.str(0, 7, 0);
    a.copy(0, 4);
    a.copy(1, 6);
    call(&mut a, branch, FLASH_READ);
    a.ldr_word(1, SAVE_BUFFER + MARKER_OFFSET);
    a.ldr(2, 1, 0);
    a.ldr_word(3, MARKER_LOW);
    a.cmp_reg(2, 3);
    let lower_missing = a.label();
    a.b_if(cond::NE, lower_missing);
    a.ldr(2, 1, 4);
    a.ldr_word(3, MARKER_HIGH);
    a.cmp_reg(2, 3);
    a.b_if(cond::NE, failure);
    a.cmp(0, 1);
    a.b_if(cond::NE, failure);
    a.b(loaded);
    a.at(lower_missing);
    // A surviving second word still identifies a damaged expanded slot.
    a.ldr(2, 1, 4);
    a.ldr_word(3, MARKER_HIGH);
    a.cmp_reg(2, 3);
    a.b_if(cond::EQ, failure);

    // In a stock save, validate exactly the stock size using the original code.
    stock_size(&mut a, 0);
    a.str(0, 7, 0);
    a.copy(0, 4);
    a.copy(1, 6);
    call(&mut a, branch, FLASH_READ);
    a.cmp(0, 1);
    a.b_if(cond::NE, failure);
    clear(&mut a, branch, SAVE_BUFFER + SUSPEND, EXTRA_BYTES);
    a.at(loaded);

    a.copy(0, 5);
    a.copy(1, 6);
    stock_size(&mut a, 2);
    call(&mut a, branch, COPY);
    a.ldr_word(1, GAME);
    a.cmp_reg(5, 1);
    a.b_if(cond::NE, finish);
    a.ldr_word(0, OVERFLOW);
    a.ldr_word(1, SAVE_BUFFER + SUSPEND);
    a.ldr_word(2, EXTRA_BYTES);
    call(&mut a, branch, COPY);
    a.ldr_word(5, OVERFLOW);
    a.mov(6, EXTRA_SLOTS as u8);
    a.at(bind);
    a.ldrb(0, 5, 4);
    a.cmp(0, 0);
    a.b_if(cond::EQ, next);
    a.copy(0, 5);
    call(&mut a, branch, NAME_POINTER);
    a.str(0, 5, 0);
    a.at(next);
    a.ldr_word(2, SLOT_STRIDE);
    a.add3(5, 5, 2);
    a.sub(6, 1);
    a.b_if(cond::NE, bind);
    a.at(finish);
    a.mov(0, 1);
    return_to(&mut a, READ_CALL + 8);

    // Skip the stock name-decoding loops on a failed read.
    a.at(failure);
    a.mov(0, 0);
    a.code(0xbcf0); // pop {r4-r7}
    a.code(0xbc08); // pop {r3}
    a.mov_hi(14, 3);
    a.str_sp(0, 0);
    a.jump(3, 0x0813_f66e);
    a.at(branch);
    a.bx(3);
    a.finish()
}

pub(super) fn return_to(a: &mut Asm, address: u32) {
    a.code(0xbcf0); // pop {r4-r7}
    a.code(0xbc08); // pop {r3}
    a.mov_hi(14, 3);
    a.jump(3, address);
}

pub(super) fn clear_roster(extra_bytes: u32) -> Result<Vec<u8>, String> {
    clear_new_game_workspace(OVERFLOW, extra_bytes)
}

pub(super) fn clear_new_game_workspace(start: u32, bytes: u32) -> Result<Vec<u8>, String> {
    clear_new_game_workspaces(&[(start, bytes)])
}

pub(super) fn clear_new_game_workspaces(regions: &[(u32, u32)]) -> Result<Vec<u8>, String> {
    let mut a = Asm::default();
    let branch = a.label();
    a.code(0xb500); // push {lr}
    for &(start, bytes) in regions {
        clear(&mut a, branch, start, bytes);
    }
    a.code(0xbc08); // pop {r3}
    a.mov_hi(14, 3);

    // Rejoin the original new-game routine after its first four instructions.
    a.code(0xb5f0); // push {r4-r7, lr}
    a.mov_hi(7, 8);
    a.code(0xb480); // push {r7}
    a.ldr_word(4, GAME);
    a.jump(3, NEW_GAME + 8);
    a.at(branch);
    a.bx(3);
    a.finish()
}

/// Compile the save transport for the exact EUR image. The calling runtime
/// must reserve the workspace and redirect the roster readers separately.
pub fn build(rom_sha256: &str, extension: &mut Extension) -> Result<Vec<Segment>, String> {
    if rom_sha256 != ffta_rom::EUROPE_SHA256 {
        return Err("The clan roster transport requires the exact European ROM".into());
    }
    let sites = [
        (WRITE_CALL, write_overlay()?),
        (READ_CALL, read_overlay()?),
        (LOAD_SIZE, read_size()?),
        (NEW_GAME, clear_roster(EXTRA_BYTES)?),
    ];
    install(extension, sites, EXPANDED_BYTES)
}

pub fn build_paged_stock(rom_sha256: &str, extension: &mut Extension) -> Result<Vec<Segment>, String> {
    if rom_sha256 != ffta_rom::EUROPE_SHA256 {
        return Err("The paged cartridge transport requires the exact European ROM".into());
    }
    super::clan_fifty_hooks::build_layout(extension, 0)
}

/// Take the length of the next Flash read from the word after the save buffer.
pub(super) fn read_size() -> Result<Vec<u8>, String> {
    let mut size = Asm::default();
    size.ldr_word(3, SAVE_BUFFER + SECTORS_BYTES);
    size.ldr(3, 3, 0);
    size.str_sp(3, 0x14);
    size.jump(3, 0x0813_f6c2);
    size.finish()
}

pub(super) fn install(
    extension: &mut Extension,
    sites: impl IntoIterator<Item = (u32, Vec<u8>)>,
    image_bytes: u32,
) -> Result<Vec<Segment>, String> {
    let mut segments = Vec::new();
    for (site, code) in sites {
        let address = 0x0800_0001 + extension.add(&mut segments, code)?;
        let bytes = [0x00, 0x4b, 0x18, 0x47]
            .into_iter()
            .chain(address.to_le_bytes())
            .collect();
        segments.push(Segment {
            offset: site - 0x0800_0000,
            bytes,
        });
    }
    let bytes = image_bytes.to_le_bytes();
    for offset in [0x13f3f4, 0x13f3f8] {
        segments.push(Segment {
            offset,
            bytes: bytes.to_vec(),
        });
    }
    Ok(segments)
}

pub(crate) const CODE_CHANGES: [(u32, std::ops::Range<u32>); 4] = [
    (WRITE_CALL - 0x0800_0000, 0x13f1d0..0x13f3b0),
    (READ_CALL - 0x0800_0000, 0x13f588..0x13f6a0),
    (LOAD_SIZE - 0x0800_0000, 0x13f6a0..0x13f7b0),
    (NEW_GAME - 0x0800_0000, 0x97f0..0x9914),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bus, Machine};

    #[test]
    fn both_workspace_layouts_are_disjoint() {
        for regions in [&WORKSPACE_REGIONS[..], &NEXT_WORKSPACE_REGIONS[..]] {
            for (index, &(start, size)) in regions.iter().enumerate() {
                assert!(size > 0);
                for &(other, other_size) in &regions[index + 1..] {
                    assert!(start + size <= other || other + other_size <= start);
                }
            }
        }
        assert_eq!(WORKSPACE_REGIONS[0].1, 3 * SLOT_STRIDE);
        assert_eq!(NEXT_WORKSPACE_REGIONS[0].1, 26 * SLOT_STRIDE);
        assert_eq!(WORKSPACE_REGIONS[4].0, DISPATCH_INDICES);
    }

    #[test]
    #[ignore = "requires the private exact European ROM"]
    fn fifty_member_workspace_preserves_stock_and_twenty_seven_member_layouts() {
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let mut expanded = Machine::new(rom.clone());
        prepare_workspace_for_capacity(&mut expanded.bus, NEXT_CLAN_CAPACITY).unwrap();
        let bag = 0x0200_1940;
        expanded.bus.write32(bag, 0x1234_5678);
        for slot in CLAN_SLOTS..NEXT_CLAN_CAPACITY {
            let address = ROSTER_ALIAS + slot * SLOT_STRIDE;
            expanded.bus.write32(address, 0x7000_0000 + slot);
        }
        for slot in CLAN_SLOTS..NEXT_CLAN_CAPACITY {
            let address = ROSTER_ALIAS + slot * SLOT_STRIDE;
            assert_eq!(expanded.bus.read32(address), 0x7000_0000 + slot);
        }
        assert_eq!(expanded.bus.read32(bag), 0x1234_5678);
        let state = expanded.save_state().unwrap();
        let mut restored = Machine::new(rom.clone());
        prepare_workspace_for_capacity(&mut restored.bus, NEXT_CLAN_CAPACITY).unwrap();
        restored.load_state(&state).unwrap();
        assert_eq!(restored.bus.read32(ROSTER_ALIAS + 49 * SLOT_STRIDE), 0x7000_0031);
        assert!(prepare_workspace(&mut restored.bus).is_err());
        let mut old = Machine::new(rom);
        prepare_workspace(&mut old.bus).unwrap();
        let old_len = old.bus.ewram.len();
        assert!(prepare_workspace_for_capacity(&mut old.bus, NEXT_CLAN_CAPACITY).is_err());
        assert_eq!(old.bus.ewram.len(), old_len);
        assert!(old.load_state(&state).is_err());
    }
}
