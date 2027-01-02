//! Save hooks of the European game for a clan of 50.
//!
//! The four Flash sectors of a slot have no room for 26 more records. The
//! hooks serialize them next to the normal image and ask the host storage in
//! [`clan_fifty_save`](super::clan_fifty_save) to publish both together.
//!
//! The game keeps up to three copies of the clan: the live one, the one of the
//! save it loaded into its staging buffer, and the one from before a mission.
//! The additional records follow each of them.
use super::{
    clan_fifty_save::{ABORT, BEGIN, COMMIT, KEEP_RETRY_BINDINGS, READ, ROSTER_BYTES},
    clan_save_assets::*,
    race_assets::{DISCOVERY_BYTES, DISCOVERY_LOADED, DISCOVERY_RETRY, DISCOVERY_STAGE, DISCOVERY_START},
    thumb_asm::{cond, Asm, Label},
};
use crate::{
    asset_pack::{Extension, Segment},
    ffta_units::SLOT_STRIDE,
};

/// Refreshes the stored statistics of a unit, as normal saves do.
const REFRESH_UNIT: u32 = 0x0803_13e5;
const HALFWORD_COPY: u32 = 0x0814_5231;
/// Return addresses of the two writers that save an older copy of the clan.
const WRITES_LOADED: u32 = 0x0813_0079;
const WRITES_RETRY: u32 = 0x0806_6d37;
/// The loader's copies from its staging buffer to the live game.
const ACTIVATE: [(u32, bool); 2] = [(0x0813_eb48, false), (0x0813_ebe8, true)];
const KEEP_RETRY: u32 = 0x0806_7138;
const RESTORE_RETRY: u32 = 0x0806_6d4c;

/// Sends a request for the slot in r4 and leaves its result in r0.
fn request(a: &mut Asm, operation: u32) {
    a.lsl(0, 4, 8);
    a.add(0, operation as u8);
    a.ldr_word(1, FIFTY_REQUEST);
    a.str(0, 1, 0);
    a.ldr(0, 1, 4);
}

fn copy_extra(a: &mut Asm, branch: Label, to: u32, from: u32, extra_bytes: u32) {
    a.ldr_word(0, to);
    a.ldr_word(1, from);
    a.ldr_word(2, extra_bytes);
    call(a, branch, COPY);
}

fn write_overlay(extra_bytes: u32, race: bool) -> Result<Vec<u8>, String> {
    let mut a = Asm::default();
    let branch = a.label();
    let [source, save, serialize, next, abort, end] = std::array::from_fn(|_| a.label());
    a.code(0xb5f0); // push {r4-r7, lr}
    a.mov_hi(4, 8);
    clear(&mut a, branch, SAVE_BUFFER, SECTORS_BYTES);
    clear(&mut a, branch, FIFTY_STAGE, FIFTY_EXTRA_BYTES);
    a.ldr_word(0, SAVE_BUFFER);
    a.mov_hi(1, 9);
    stock_size(&mut a, 2);
    call(&mut a, branch, COPY);

    if extra_bytes != 0 {
        a.code(0x980d); // ldr r0, [sp, #0x34]: the writer's return address
        a.ldr_word(5, FIFTY_LOADED);
        a.ldr_word(1, WRITES_LOADED);
        a.cmp_reg(0, 1);
        a.b_if(cond::EQ, source);
        a.ldr_word(5, FIFTY_RETRY);
        a.ldr_word(1, WRITES_RETRY);
        a.cmp_reg(0, 1);
        a.b_if(cond::EQ, source);
        a.ldr_word(5, OVERFLOW);
        a.at(source);
        a.ldr_word(6, FIFTY_STAGE);
        a.mov(7, (extra_bytes / SLOT_STRIDE) as u8);
        a.at(save);
        a.ldrb(0, 5, 4);
        a.cmp(0, 0);
        a.b_if(cond::EQ, next);
        a.cmp(4, 2);
        a.b_if(cond::EQ, serialize);
        a.copy(0, 5);
        call(&mut a, branch, REFRESH_UNIT);
        a.at(serialize);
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
    }

    if race {
        let stage = a.label();
        a.code(0x980d); // original writer's return address
        a.ldr_word(1, DISCOVERY_LOADED);
        a.ldr_word(2, WRITES_LOADED);
        a.cmp_reg(0, 2);
        a.b_if(cond::EQ, stage);
        a.ldr_word(1, DISCOVERY_RETRY);
        a.ldr_word(2, WRITES_RETRY);
        a.cmp_reg(0, 2);
        a.b_if(cond::EQ, stage);
        a.ldr_word(1, DISCOVERY_START);
        a.at(stage);
        a.ldr_word(0, DISCOVERY_STAGE);
        a.mov(2, DISCOVERY_BYTES as u8);
        call(&mut a, branch, COPY);
    }

    request(&mut a, BEGIN);
    a.copy(5, 0);
    a.cmp(0, 1);
    a.b_if(cond::NE, end);
    a.copy(0, 4);
    a.ldr_word(1, SAVE_BUFFER);
    call(&mut a, branch, FLASH_WRITE);
    a.copy(5, 0);
    a.cmp(0, 1);
    a.b_if(cond::NE, abort);
    request(&mut a, COMMIT);
    a.copy(5, 0);
    a.cmp(0, 1);
    a.b_if(cond::EQ, end);
    a.at(abort);
    request(&mut a, ABORT);
    a.mov(5, 0);
    a.at(end);
    // The writer returns the header with the slot's sectors to its caller.
    a.mov_hi(0, 9);
    a.ldr_word(1, SAVE_BUFFER);
    a.mov(2, 0x80);
    call(&mut a, branch, COPY);
    a.copy(0, 5);
    return_to(&mut a, WRITE_CALL + 8);
    a.at(branch);
    a.bx(3);
    a.finish()
}

fn read_overlay(extra_bytes: u32, race: bool) -> Result<Vec<u8>, String> {
    let mut a = Asm::default();
    let branch = a.label();
    let [read, fifty, stock, plain, loaded, bind, next, finish, failure, fail] =
        std::array::from_fn(|_| a.label());
    a.code(0xb5f0); // push {r4-r7, lr}
    a.mov_hi(4, 9);
    a.copy(5, 7); // The loader's destination.
    a.ldr_word(6, SAVE_BUFFER);
    a.ldr_word(7, SAVE_BUFFER + SECTORS_BYTES);
    clear(&mut a, branch, SAVE_BUFFER, SECTORS_BYTES);
    clear(&mut a, branch, FIFTY_LOADED, FIFTY_EXTRA_BYTES);
    if race {
        clear(&mut a, branch, DISCOVERY_LOADED, DISCOVERY_BYTES as u32);
    }

    a.ldr_word(0, FIFTY_IMAGE_BYTES);
    a.bl(read);
    a.ldr_word(1, SAVE_BUFFER + MARKER_OFFSET);
    a.ldr(2, 1, 4);
    a.ldr(1, 1, 0);
    a.ldr_word(3, u32::from_le_bytes([
        FIFTY_MARKER[4], FIFTY_MARKER[5], FIFTY_MARKER[6], FIFTY_MARKER[7],
    ]));
    a.cmp_reg(2, 3);
    a.b_if(cond::EQ, fifty);
    a.ldr_word(3, MARKER_HIGH);
    a.cmp_reg(2, 3);
    a.b_if(cond::NE, stock);

    // A 27-member save keeps its three records after the suspended game.
    if extra_bytes != 0 {
        a.ldr_word(3, MARKER_LOW);
        a.cmp_reg(1, 3);
        a.b_if(cond::NE, failure);
        a.ldr_word(0, EXPANDED_BYTES);
        a.bl(read);
        a.cmp(0, 1);
        a.b_if(cond::NE, failure);
        a.ldr_word(0, FIFTY_LOADED);
        a.ldr_word(1, SAVE_BUFFER + SUSPEND);
        a.ldr_word(2, EXTRA_BYTES);
        call(&mut a, branch, COPY);
        a.b(loaded);
    } else {
        a.b(failure);
    }

    // Both markers start with the same word.
    a.at(fifty);
    a.ldr_word(3, MARKER_LOW);
    a.cmp_reg(1, 3);
    a.b_if(cond::NE, failure);
    a.cmp(0, 1);
    a.b_if(cond::NE, failure);
    request(&mut a, READ);
    a.cmp(0, 1);
    a.b_if(cond::NE, failure);
    a.b(loaded);
    a.at(failure);
    a.b(fail);

    // An original save is checked over exactly its original length.
    a.at(stock);
    a.ldr_word(3, MARKER_LOW);
    a.cmp_reg(1, 3);
    a.b_if(cond::EQ, failure);
    a.ldr_word(0, NORMAL);
    a.cmp(4, 1);
    a.b_if(cond::LS, plain);
    a.ldr_word(0, SUSPEND);
    a.at(plain);
    a.bl(read);
    a.cmp(0, 1);
    a.b_if(cond::NE, failure);

    a.at(loaded);
    a.copy(0, 5);
    a.copy(1, 6);
    stock_size(&mut a, 2);
    call(&mut a, branch, COPY);
    if extra_bytes != 0 {
        a.ldr_word(6, FIFTY_LOADED);
        a.mov(7, (extra_bytes / SLOT_STRIDE) as u8);
        a.at(bind);
        a.ldrb(0, 6, 4);
        a.cmp(0, 0);
        a.b_if(cond::EQ, next);
        a.copy(0, 6);
        call(&mut a, branch, NAME_POINTER);
        a.str(0, 6, 0);
        a.at(next);
        a.ldr_word(2, SLOT_STRIDE);
        a.add3(6, 6, 2);
        a.sub(7, 1);
        a.b_if(cond::NE, bind);
        a.ldr_word(1, GAME);
        a.cmp_reg(5, 1);
        a.b_if(cond::NE, finish);
        copy_extra(&mut a, branch, OVERFLOW, FIFTY_LOADED, extra_bytes);
        if race {
            copy_extra(&mut a, branch, DISCOVERY_START, DISCOVERY_LOADED, DISCOVERY_BYTES as u32);
        }
        a.at(finish);
    }
    a.mov(0, 1);
    return_to(&mut a, READ_CALL + 8);

    // Skip the stock name-decoding loops on a failed read.
    a.at(fail);
    clear(&mut a, branch, FIFTY_LOADED, FIFTY_EXTRA_BYTES);
    a.mov(0, 0);
    a.code(0xbcf0); // pop {r4-r7}
    a.code(0xbc08); // pop {r3}
    a.mov_hi(14, 3);
    a.str_sp(0, 0);
    a.jump(3, 0x0813_f66e);

    // Read r0 bytes of the slot in r4 into the save buffer.
    a.at(read);
    a.str(0, 7, 0);
    a.code(0xb500); // push {lr}
    a.copy(0, 4);
    a.copy(1, 6);
    call(&mut a, branch, FLASH_READ);
    a.code(0xbd00); // pop {pc}
    a.at(branch);
    a.bx(3);
    a.finish()
}

/// Make the additional members of the loaded save live with the others.
fn activate(site: u32, high_source: bool, extra_bytes: u32, race: bool) -> Result<Vec<u8>, String> {
    let mut a = Asm::default();
    let branch = a.label();
    if high_source {
        a.mov_hi(0, 8);
    } else {
        a.copy(0, 6);
    }
    a.copy(1, 4);
    a.ldr_word(2, SUSPEND / 2);
    call(&mut a, branch, HALFWORD_COPY);
    copy_extra(&mut a, branch, OVERFLOW, FIFTY_LOADED, extra_bytes);
    if race {
        copy_extra(&mut a, branch, DISCOVERY_START, DISCOVERY_LOADED, DISCOVERY_BYTES as u32);
    }
    a.jump(3, site + 10);
    a.at(branch);
    a.bx(3);
    a.finish()
}

fn keep_retry(extra_bytes: u32, race: bool) -> Result<Vec<u8>, String> {
    let mut a = Asm::default();
    let branch = a.label();
    a.ldr_word(1, GAME);
    a.ldr_word(2, SUSPEND);
    a.ldr(3, 0, 0);
    a.copy(0, 5);
    a.bl(branch);
    if extra_bytes != 0 {
        copy_extra(&mut a, branch, FIFTY_RETRY, OVERFLOW, extra_bytes);
    }
    if race {
        copy_extra(&mut a, branch, DISCOVERY_RETRY, DISCOVERY_START, DISCOVERY_BYTES as u32);
    }
    a.ldr_word(0, FIFTY_REQUEST);
    a.mov(1, KEEP_RETRY_BINDINGS as u8);
    a.str(1, 0, 0);
    a.jump(3, KEEP_RETRY + 12);
    a.at(branch);
    a.bx(3);
    a.finish()
}

fn restore_retry(extra_bytes: u32, race: bool) -> Result<Vec<u8>, String> {
    let mut a = Asm::default();
    let branch = a.label();
    a.ldr(3, 5, 0);
    a.bl(branch);
    copy_extra(&mut a, branch, OVERFLOW, FIFTY_RETRY, extra_bytes);
    if race {
        copy_extra(&mut a, branch, DISCOVERY_START, DISCOVERY_RETRY, DISCOVERY_BYTES as u32);
    }
    a.mov(1, 0xca);
    a.jump(3, RESTORE_RETRY + 8);
    a.at(branch);
    a.bx(3);
    a.finish()
}

/// Compile the save hooks for the exact European image. The runtime must
/// prepare the 50-member cartridge.
pub(super) fn build(extension: &mut Extension, race: bool) -> Result<Vec<Segment>, String> {
    const { assert!(ROSTER_BYTES == FIFTY_EXTRA_BYTES as usize) };
    build_with_discovery(extension, FIFTY_EXTRA_BYTES, race)
}

pub(super) fn build_layout(extension: &mut Extension, extra_bytes: u32) -> Result<Vec<Segment>, String> {
    build_with_discovery(extension, extra_bytes, false)
}

fn build_with_discovery(extension: &mut Extension, extra_bytes: u32, race: bool) -> Result<Vec<Segment>, String> {
    let mut sites = vec![
        (WRITE_CALL, write_overlay(extra_bytes, race)?),
        (READ_CALL, read_overlay(extra_bytes, race)?),
        (LOAD_SIZE, read_size()?),
    ];
    if extra_bytes != 0 {
        let clear = if race {
            clear_new_game_workspaces(&[(OVERFLOW, extra_bytes), (DISCOVERY_START, 4 * DISCOVERY_BYTES as u32)])?
        } else {
            clear_roster(extra_bytes)?
        };
        sites.push((NEW_GAME, clear));
    }
    sites.push((KEEP_RETRY, keep_retry(extra_bytes, race)?));
    if extra_bytes != 0 {
        sites.push((RESTORE_RETRY, restore_retry(extra_bytes, race)?));
        for (site, high_source) in ACTIVATE {
            sites.push((site, activate(site, high_source, extra_bytes, race)?));
        }
    }
    install(extension, sites, FIFTY_IMAGE_BYTES)
}

pub(crate) const CODE_CHANGES: [(u32, std::ops::Range<u32>); 3] = [
    (KEEP_RETRY - 0x0800_0000, 0x6712c..0x67180),
    (RESTORE_RETRY - 0x0800_0000, 0x66d10..0x66eb0),
    (ACTIVATE[0].0 - 0x0800_0000, 0x13d5c4..0x13eee0),
];
