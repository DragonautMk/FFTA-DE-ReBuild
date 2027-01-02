//! EUR stock-clan Flash transport for race discovery and legacy probe saves.

use super::{
    clan_save_assets::{
        call, clear, clear_new_game_workspace, install, race_workspace_size, read_size, return_to,
        stock_size, COPY, FLASH_READ, FLASH_WRITE, GAME, LOAD_SIZE, NEW_GAME, READ_CALL,
        SAVE_BUFFER, SECTORS_BYTES, SUSPEND, WRITE_CALL,
    },
    race_assets::{RaceOwners, DISCOVERY_BYTES, DISCOVERY_START},
    thumb_asm::{cond, Asm, Label},
};
use crate::{
    asset_pack::{Extension, Segment},
    ffta_rom,
    mem::MemMap,
};

const ROM: u32 = 0x0800_0000;
const MARKER: [u8; 8] = *b"FFRACE02";
const UNBOUND_MARKER: [u8; 8] = *b"FFRACE01";
const MARKER_LOW: u32 = u32::from_le_bytes([MARKER[0], MARKER[1], MARKER[2], MARKER[3]]);
const MARKER_HIGH: u32 = u32::from_le_bytes([MARKER[4], MARKER[5], MARKER[6], MARKER[7]]);
const FLAGS: u32 = DISCOVERY_BYTES as u32;
const LOADED: u32 = DISCOVERY_START + FLAGS;
const RETRY: u32 = LOADED + FLAGS;
const TRAILER: u32 = SAVE_BUFFER + SUSPEND;
const OWNER_BINDING: u32 = TRAILER + MARKER.len() as u32;
const BINDING_BYTES: u32 = 32;
const SAVED_FLAGS: u32 = OWNER_BINDING + BINDING_BYTES;
const IMAGE_BYTES: u32 = SAVED_FLAGS + FLAGS - SAVE_BUFFER;
const PRODUCTION_TRAILER: u32 = SAVE_BUFFER + super::clan_save_assets::FIFTY_MARKER_OFFSET;
const PRODUCTION_FLAGS: u32 = PRODUCTION_TRAILER + MARKER.len() as u32 + BINDING_BYTES;
const _: () = assert!(PRODUCTION_FLAGS + FLAGS <= SAVE_BUFFER + SECTORS_BYTES);
const ACTIVATE: [(u32, bool); 2] = [(0x0813_eb48, false), (0x0813_ebe8, true)];
const KEEP_RETRY: u32 = 0x0806_7138;
const RESTORE_RETRY: u32 = 0x0806_6d4c;
const HALFWORD_COPY: u32 = 0x0814_5231;

const SECTOR_BYTES: usize = 0x1000;
const PROBE_SECTOR_OFFSET: usize = SUSPEND as usize % SECTOR_BYTES;
const PRODUCTION_SECTOR_OFFSET: usize = (PRODUCTION_TRAILER - SAVE_BUFFER) as usize % SECTOR_BYTES;

pub(crate) fn has_race_marker(flash: &[u8]) -> bool {
    flash.len() == 0x10000
        && flash.chunks_exact(SECTOR_BYTES).any(|sector| {
            [PROBE_SECTOR_OFFSET, PRODUCTION_SECTOR_OFFSET].into_iter().any(|offset| {
                let marker = &sector[offset..offset + MARKER.len()];
                marker == MARKER || marker == UNBOUND_MARKER
            })
        })
}

/// Verify that marked sectors belong to this race profile before loading.
pub fn validate_binding(flash: &[u8], binding: &[u8; 32]) -> Result<(), String> {
    validate_binding_for_layout(flash, binding, true)
}

pub fn validate_binding_for_layout(flash: &[u8], binding: &[u8; 32], production: bool) -> Result<(), String> {
    super::clan_save_assets::validate_cartridge_layout_for_machine(
        flash,
        crate::ffta_units::CLAN_SLOTS,
        true,
    )?;
    if flash.len() != 0x10000 {
        return Err("The race profile requires a 64 KiB campaign save".into());
    }
    for sector in flash.chunks_exact(SECTOR_BYTES) {
        for offset in [PROBE_SECTOR_OFFSET, PRODUCTION_SECTOR_OFFSET] {
            let start = offset + MARKER.len();
            let marker = &sector[offset..start];
            if marker == UNBOUND_MARKER
                || marker == MARKER && sector[start..start + binding.len()] != binding[..]
            {
                return Err("This campaign save belongs to a different race profile".into());
            }
            if marker == MARKER && offset == PRODUCTION_SECTOR_OFFSET && !production {
                return Err("This campaign save requires a production race asset pack".into());
            }
        }
    }
    Ok(())
}

pub(crate) fn is_active(bus: &MemMap) -> bool {
    bus.ewram.len() == race_workspace_size()
        && bus.asset_pack().is_some_and(|pack| {
            pack.covers((WRITE_CALL - ROM) as usize) && pack.covers((READ_CALL - ROM) as usize)
        })
}

fn copy_flags(code: &mut Asm, branch: Label, to: u32, from: u32) {
    code.ldr_word(0, to);
    code.ldr_word(1, from);
    code.mov(2, FLAGS as u8);
    call(code, branch, COPY);
}

fn write_overlay(binding: [u8; 32], trailer: u32) -> Result<Vec<u8>, String> {
    let mut code = Asm::default();
    let branch = code.label();
    let source = code.label();
    let retry = code.label();

    code.code(0xb5f0); // push {r4-r7, lr}
    code.mov_hi(4, 8);
    clear(&mut code, branch, SAVE_BUFFER, SECTORS_BYTES);
    code.ldr_word(0, SAVE_BUFFER);
    code.mov_hi(1, 9);
    stock_size(&mut code, 2);
    call(&mut code, branch, COPY);

    // Keep the discovery state from the same world copy as the save payload.
    code.code(0x980d); // ldr r0, [sp, #0x34], the original writer's caller
    code.ldr_word(5, LOADED);
    code.ldr_word(1, 0x0813_0079);
    code.cmp_reg(0, 1);
    code.b_if(cond::EQ, source);
    code.ldr_word(1, 0x0806_6d37);
    code.cmp_reg(0, 1);
    code.b_if(cond::EQ, retry);
    code.ldr_word(5, DISCOVERY_START);
    code.b(source);
    code.at(retry);
    code.ldr_word(5, RETRY);
    code.at(source);

    code.ldr_word(0, trailer);
    code.ldr_word(1, MARKER_LOW);
    code.str(1, 0, 0);
    code.ldr_word(1, MARKER_HIGH);
    code.str(1, 0, 4);
    let owner = code.data(binding.to_vec());
    code.ldr_word(0, trailer + MARKER.len() as u32);
    code.adr(1, owner);
    code.mov(2, BINDING_BYTES as u8);
    call(&mut code, branch, COPY);
    code.ldr_word(0, trailer + MARKER.len() as u32 + BINDING_BYTES);
    code.copy(1, 5);
    code.mov(2, FLAGS as u8);
    call(&mut code, branch, COPY);
    code.copy(0, 4);
    code.ldr_word(1, SAVE_BUFFER);
    call(&mut code, branch, FLASH_WRITE);

    code.copy(4, 0);
    code.mov_hi(0, 9);
    code.ldr_word(1, SAVE_BUFFER);
    code.mov(2, 0x80);
    call(&mut code, branch, COPY);
    code.copy(0, 4);
    return_to(&mut code, WRITE_CALL + 8);
    code.at(branch);
    code.bx(3);
    code.finish()
}

fn read_overlay(binding: [u8; 32], production: bool) -> Result<Vec<u8>, String> {
    let mut code = Asm::default();
    let [branch, read, legacy, loaded, finish, failure] = std::array::from_fn(|_| code.label());
    let check_owner = code.label();
    let copy_game = code.label();

    code.code(0xb5f0); // push {r4-r7, lr}
    code.mov_hi(4, 9);
    code.copy(5, 7);
    code.ldr_word(6, SAVE_BUFFER);
    code.ldr_word(7, SAVE_BUFFER + SECTORS_BYTES);
    if production {
        let probe = code.label();
        clear(&mut code, branch, PRODUCTION_TRAILER, SECTORS_BYTES - (PRODUCTION_TRAILER - SAVE_BUFFER));
        code.ldr_word(0, SECTORS_BYTES);
        code.bl(read);
        code.ldr_word(1, PRODUCTION_TRAILER);
        code.ldr(2, 1, 0);
        code.ldr_word(3, MARKER_LOW);
        code.cmp_reg(2, 3);
        code.b_if(cond::NE, probe);
        code.ldr(2, 1, 4);
        code.ldr_word(3, MARKER_HIGH);
        code.cmp_reg(2, 3);
        code.b_if(cond::NE, failure);
        code.b(check_owner);
        code.at(probe);
    }
    clear(&mut code, branch, TRAILER, IMAGE_BYTES - SUSPEND);
    code.ldr_word(0, IMAGE_BYTES);
    code.bl(read);
    code.ldr_word(1, TRAILER);
    code.ldr(2, 1, 0);
    code.ldr_word(3, MARKER_LOW);
    code.cmp_reg(2, 3);
    code.b_if(cond::NE, legacy);
    code.ldr(2, 1, 4);
    code.ldr_word(3, MARKER_HIGH);
    code.cmp_reg(2, 3);
    code.b_if(cond::NE, failure);
    code.at(check_owner);
    code.cmp(0, 1);
    code.b_if(cond::NE, failure);
    let owner = code.data(binding.to_vec());
    if production {
        code.add(1, MARKER.len() as u8);
    } else {
        code.ldr_word(1, OWNER_BINDING);
    }
    code.adr(2, owner);
    for offset in (0..BINDING_BYTES as u16).step_by(4) {
        code.ldr(0, 1, offset);
        code.ldr(3, 2, offset);
        code.cmp_reg(0, 3);
        code.b_if(cond::NE, failure);
    }
    code.b(loaded);

    code.at(legacy);
    code.ldr(2, 1, 4);
    code.ldr_word(3, MARKER_HIGH);
    code.cmp_reg(2, 3);
    code.b_if(cond::EQ, failure);
    code.ldr_word(3, u32::from_le_bytes(*b"CE01"));
    code.cmp_reg(2, 3);
    code.b_if(cond::EQ, failure);
    stock_size(&mut code, 0);
    code.bl(read);
    code.cmp(0, 1);
    code.b_if(cond::NE, failure);
    if production {
        clear(&mut code, branch, LOADED, FLAGS);
        code.b(copy_game);
    } else {
        clear(&mut code, branch, SAVED_FLAGS, FLAGS);
    }

    code.at(loaded);
    if production {
        code.add(1, BINDING_BYTES as u8);
        code.ldr_word(0, LOADED);
        code.mov(2, FLAGS as u8);
        call(&mut code, branch, COPY);
    } else {
        copy_flags(&mut code, branch, LOADED, SAVED_FLAGS);
    }
    code.at(copy_game);
    code.copy(0, 5);
    code.copy(1, 6);
    stock_size(&mut code, 2);
    call(&mut code, branch, COPY);
    code.ldr_word(1, GAME);
    code.cmp_reg(5, 1);
    code.b_if(cond::NE, finish);
    copy_flags(&mut code, branch, DISCOVERY_START, LOADED);
    code.at(finish);
    code.mov(0, 1);
    return_to(&mut code, READ_CALL + 8);

    code.at(failure);
    clear(&mut code, branch, LOADED, FLAGS);
    code.mov(0, 0);
    code.code(0xbcf0); // pop {r4-r7}
    code.code(0xbc08); // pop {r3}
    code.mov_hi(14, 3);
    code.str_sp(0, 0);
    code.jump(3, 0x0813_f66e);

    code.at(read);
    code.str(0, 7, 0);
    code.code(0xb500); // push {lr}
    code.copy(0, 4);
    code.copy(1, 6);
    call(&mut code, branch, FLASH_READ);
    code.code(0xbd00); // pop {pc}
    code.at(branch);
    code.bx(3);
    code.finish()
}

fn activate(site: u32, high_source: bool) -> Result<Vec<u8>, String> {
    let mut code = Asm::default();
    let branch = code.label();
    if high_source {
        code.mov_hi(0, 8);
    } else {
        code.copy(0, 6);
    }
    code.copy(1, 4);
    code.ldr_word(2, SUSPEND / 2);
    call(&mut code, branch, HALFWORD_COPY);
    copy_flags(&mut code, branch, DISCOVERY_START, LOADED);
    code.jump(3, site + 10);
    code.at(branch);
    code.bx(3);
    code.finish()
}

fn keep_retry() -> Result<Vec<u8>, String> {
    let mut code = Asm::default();
    let branch = code.label();
    code.ldr_word(1, GAME);
    code.ldr_word(2, SUSPEND);
    code.ldr(3, 0, 0);
    code.copy(0, 5);
    code.bl(branch);
    copy_flags(&mut code, branch, RETRY, DISCOVERY_START);
    code.jump(3, KEEP_RETRY + 12);
    code.at(branch);
    code.bx(3);
    code.finish()
}

fn restore_retry() -> Result<Vec<u8>, String> {
    let mut code = Asm::default();
    let branch = code.label();
    code.ldr(3, 5, 0);
    code.bl(branch);
    copy_flags(&mut code, branch, DISCOVERY_START, RETRY);
    code.mov(1, 0xca);
    code.jump(3, RESTORE_RETRY + 8);
    code.at(branch);
    code.bx(3);
    code.finish()
}

/// Save the isolated race discovery flags alongside each stock-clan game slot.
/// The machine must have the prepared race workspace and other race hooks.
pub fn build(
    rom_sha256: &str,
    owners: &RaceOwners,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    build_with_binding(rom_sha256, owners.fingerprint(), extension, false)
}

pub fn build_production(
    rom_sha256: &str,
    owners: &RaceOwners,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    build_with_binding(rom_sha256, owners.fingerprint(), extension, true)
}

pub(crate) fn build_with_binding(
    rom_sha256: &str,
    binding: [u8; 32],
    extension: &mut Extension,
    production: bool,
) -> Result<Vec<Segment>, String> {
    if rom_sha256 != ffta_rom::EUROPE_SHA256 {
        return Err("The race cartridge probe requires the exact European ROM".into());
    }
    let mut sites = vec![
        (WRITE_CALL, write_overlay(binding, if production { PRODUCTION_TRAILER } else { TRAILER })?),
        (READ_CALL, read_overlay(binding, production)?),
        (LOAD_SIZE, read_size()?),
        (
            NEW_GAME,
            clear_new_game_workspace(DISCOVERY_START, FLAGS * 3)?,
        ),
        (KEEP_RETRY, keep_retry()?),
        (RESTORE_RETRY, restore_retry()?),
    ];
    for (site, high_source) in ACTIVATE {
        sites.push((site, activate(site, high_source)?));
    }
    install(extension, sites, if production { SECTORS_BYTES } else { IMAGE_BYTES })
}

pub(crate) const CODE_CHANGES: [(u32, std::ops::Range<u32>); 4] = [
    (KEEP_RETRY - ROM, 0x6712c..0x67180),
    (RESTORE_RETRY - ROM, 0x66d10..0x66eb0),
    (ACTIVATE[0].0 - ROM, 0x13d5c4..0x13eee0),
    (ACTIVATE[1].0 - ROM, 0x13d5c4..0x13eee0),
];
