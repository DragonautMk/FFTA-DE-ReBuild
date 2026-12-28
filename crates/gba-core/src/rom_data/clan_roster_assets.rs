//! European roster readers for the expanded clan workspace.
use super::{
    clan_save_assets::{
        self, CLAN_CAPACITY, DISPATCH_POINTERS, MENU_LIST, ROSTER_ALIAS,
    },
    thumb_asm::{cond, Asm},
};
use crate::{
    asset_pack::{Extension, Segment},
    ffta_units::{CLAN_SLOTS, CLAN_UNITS, SLOT_STRIDE},
};

const LAST: u8 = CLAN_CAPACITY as u8 - 1;
const ALIAS_BASE: u32 = ROSTER_ALIAS - 0x80;
const MISSION_CLEANUP_CONTINUATION: u32 = 0x12fd10;
const STAGED_SAVE: u32 = 0x0200_3cb0;

fn word(offset: u32, value: u32) -> Segment {
    Segment {
        offset,
        bytes: value.to_le_bytes().to_vec(),
    }
}

fn halfword(offset: u32, low: u8, high: u8) -> Segment {
    Segment {
        offset,
        bytes: vec![low, high],
    }
}

fn copy_register(offset: u32, dest: u8, source: u8) -> Segment {
    halfword(offset, source << 3 | dest, 0x1c)
}

fn redirect(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
    offset: u32,
    scratch: u16,
    code: Asm,
) -> Result<(), String> {
    let target = 0x0800_0001 + extension.add(segments, code.finish()?)?;
    let mut branch = Asm::default();
    branch.jump(scratch, target);
    segments.push(Segment {
        offset,
        bytes: branch.finish()?,
    });
    Ok(())
}

const FILTER_CONTEXT_BYTES: u32 = 0x2fa0;
fn extend_ordered_readers(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
    capacity: u8,
) -> Result<(), String> {
    let index_words = capacity.div_ceil(4);
    let last = capacity - 1;
    segments.push(word(
        0x56534,
        FILTER_CONTEXT_BYTES + u32::from(index_words) * 4,
    ));
    // Both filtered-menu lists share this allocation. The original list
    // is immediately followed by the count and the current selection.
    for offset in [
        0x56664, 0x56704, 0x57860, 0x57938, 0x57c74, 0x57e14, 0x57e54, 0x57f54, 0x57fc0, 0x586a4,
        0x58a30, 0x58b68, 0x58c14, 0x58d38, 0x59110, 0x592b8, 0x592f8, 0x59420, 0x59488, 0x595f4,
        0x5966c,
    ] {
        segments.push(word(offset, FILTER_CONTEXT_BYTES));
    }
    for offset in [0x5665c, 0x566fc] {
        segments.push(word(offset, ALIAS_BASE.wrapping_sub(0x0200_20d0)));
    }
    for offset in [
        0x57864, 0x57c78, 0x586a8, 0x58b6c, 0x58d3c, 0x59114, 0x595f8, 0x59670,
    ] {
        segments.push(word(offset, ROSTER_ALIAS));
    }
    for offset in [0x57ffc, 0x59748, 0x599bc, 0x59c04, 0x59e64, 0x5a020] {
        segments.push(word(offset, ALIAS_BASE));
    }
    segments.extend([
        halfword(0x565ea, 0x80 | index_words, 0xb0),
        halfword(0x5664e, index_words, 0xb0),
        halfword(0x56648, last, 0x2d),
        halfword(0x5666a, 0x80 | index_words, 0xb0),
        halfword(0x566ee, index_words, 0xb0),
        halfword(0x566e8, last, 0x2d),
        halfword(0x59756, last, 0x29),
        // This routine uses the original list offset to derive a stats field.
        halfword(0x58ad2, ((0x58d40 - 0x58ad4) / 4) as u8, 0x4c),
    ]);
    let mut selected_index = Asm::default();
    selected_index.ldr_word(3, FILTER_CONTEXT_BYTES);
    selected_index.add3(0, 0, 3);
    selected_index.ldrb(1, 1, 0);
    selected_index.add3(0, 0, 1);
    selected_index.jump(3, 0x0805_7fe0);
    redirect(segments, extension, 0x57fd8, 3, selected_index)?;

    // The equipment list has room for 376 pointers. Its index stack and
    // per-row eligibility flags needed extra space for the larger clan.
    segments.extend([
        halfword(0x6a3fa, 0x80 | (index_words + 1), 0xb0),
        halfword(0x6a428, index_words, 0x92),
        halfword(0x6a432, index_words, 0x9a),
        halfword(0x6a460, last, 0x2e),
        halfword(0x6a466, index_words + 1, 0xb0),
        word(0x6a474, ROSTER_ALIAS),
        Segment {
            offset: 0x3978f8,
            bytes: vec![capacity],
        },
    ]);

    // The battle event's clan picker allocates its index list separately.
    // Match pointer identities in the comparison by using the same alias
    // for the original list and its roster indices.
    segments.extend([
        word(0x96624, ROSTER_ALIAS),
        halfword(0x9660e, capacity, 0x22),
        halfword(0xbb9fc, index_words * 4, 0x20),
        word(0xbba78, ROSTER_ALIAS),
        halfword(0xbba8a, last, 0x2e),
    ]);
    Ok(())
}

// Follow the original 0x7264-byte Party allocation. Move the sorted
// indices and display records together because one reader derives a
// record field from the list offset. Give icon metadata its own region.
const PARTY_LIST: u32 = 0x7266;
const PARTY_ROW_DELTA: u32 = PARTY_LIST - 0x09be;
const PARTY_FLAGS: u32 = 0x7500;
const PARTY_BYTES: u32 = PARTY_FLAGS + CLAN_CAPACITY.next_multiple_of(4);
const OBJ_BASE: u32 = 0x0601_0000;
const ICON_TILES: u16 = 20;
const EXTRA_ICON_FIRST: u16 = 4;

fn party_icon_tile(slot: u16) -> u16 {
    if slot < 8 {
        0x80 + slot * ICON_TILES
    } else if slot < CLAN_SLOTS as u16 {
        0x298 + (slot - 8) * ICON_TILES
    } else {
        EXTRA_ICON_FIRST + (slot - CLAN_SLOTS as u16) * ICON_TILES
    }
}

fn load_icon_tile(code: &mut Asm, table: u32, slot: u16, result: u16) {
    code.lsl(0, slot, 1);
    code.ldr_word(result, table);
    code.add3(result, result, 0);
    code.ldrh(result, result, 0);
}

fn extend_party_icons(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
) -> Result<(), String> {
    // Party uses the first 24 tilesets in their original positions. Use the
    // lower OBJ tiles after the map screen is hidden. Returning to the world
    // restores that range through the original graphics initializer.
    let tiles: Vec<_> = (0..CLAN_CAPACITY as u16)
        .flat_map(|slot| party_icon_tile(slot).to_le_bytes())
        .collect();
    let table = 0x0800_0000 + extension.add(segments, tiles)?;
    segments.extend([
        word(0x8a9bc, ALIAS_BASE),
        word(0x8aa40, ALIAS_BASE),
        word(0x8ab08, ALIAS_BASE),
        halfword(0x8a9a4, LAST, 0x2d),
    ]);
    // Use the same tile table in the all-unit upload, individual refresh and
    // the four draw branches. The game's shared status icons retain their tiles.
    for (offset, slot, resume) in [(0x8a940, 5, 0x0808_a94c), (0x8a9cc, 2, 0x0808_a9ee)] {
        let mut upload = Asm::default();
        let valid = upload.label();
        upload.cmp(slot, LAST);
        upload.b_if(cond::LS, valid);
        upload.jump(0, 0x0808_aa2c);
        upload.at(valid);
        load_icon_tile(&mut upload, table, slot, 4);
        upload.lsl(4, 4, 5);
        upload.ldr_word(0, OBJ_BASE);
        upload.add3(4, 4, 0);
        upload.jump(0, resume);
        redirect(segments, extension, offset, 0, upload)?;
    }
    for (offset, slot, resume) in [
        (0x73958, 5, 0x0807_3976),
        (0x73a94, 5, 0x0807_3ab8),
        (0x73f34, 4, 0x0807_3f54),
        (0x7420c, 4, 0x0807_4234),
    ] {
        let mut draw = Asm::default();
        load_icon_tile(&mut draw, table, slot, 6);
        draw.jump(0, resume);
        redirect(segments, extension, offset, 0, draw)?;
    }
    Ok(())
}

fn extend_party(segments: &mut Vec<Segment>, extension: &mut Extension) -> Result<(), String> {
    segments.extend([
        word(0x7362c, PARTY_BYTES),
        word(0x7370c, PARTY_BYTES),
        word(0x73630, 0x0100_0000 | (PARTY_BYTES / 2)),
        word(0x73710, 0x0100_0000 | (PARTY_BYTES / 2)),
        word(0x73874, ALIAS_BASE),
        word(0x76c14, ALIAS_BASE),
        word(0x8cdb0, PARTY_LIST),
        halfword(0x7382a, LAST, 0x21),
        halfword(0x750c4, LAST, 0x2b),
        halfword(0x75156, LAST, 0x2b),
        halfword(0x74650, 0x80 | (CLAN_CAPACITY as u8 * 2), 0xb0),
        halfword(0x74abe, CLAN_CAPACITY as u8 * 2, 0xb0),
        halfword(0x7466e, LAST, 0x30),
        halfword(0x7468a, LAST, 0x23),
        halfword(0x74a4c, LAST, 0x23),
        // Read the scroll position from its original offset.
        halfword(0x73902, ((0x73c18 - 0x73904) / 4) as u8, 0x48),
    ]);
    for offset in [
        0x74726, 0x747b2, 0x7483e, 0x748d6, 0x74962, 0x749ea, 0x74a8c, 0x74aba,
    ] {
        segments.push(halfword(offset, LAST, 0x2b));
    }
    for offset in [
        0x746c4, 0x74770, 0x747fc, 0x74888, 0x74920, 0x749ac, 0x74a30, 0x74a94, 0x74acc,
    ] {
        segments.push(word(offset, ALIAS_BASE));
    }
    for offset in [
        0x73940, 0x73ee0, 0x74094, 0x75508, 0x75efc, 0x78304, 0x783e8, 0x78554, 0x78fdc, 0x790d4,
    ] {
        segments.push(word(offset, ROSTER_ALIAS));
    }
    for offset in [0x74d70, 0x74e78, 0x74f80, 0x75088] {
        segments.push(word(offset, ALIAS_BASE));
    }
    for (field, offsets) in [
        (
            0x09be,
            &[
                0x73934, 0x73e54, 0x73edc, 0x741cc, 0x74c74, 0x75128, 0x75190, 0x761d0, 0x76250,
                0x78d2c, 0x899e8,
            ][..],
        ),
        (0x09f2, &[0x73938, 0x73e58, 0x741d0, 0x75124][..]),
        (0x09f3, &[0x746cc, 0x74c78, 0x7512c][..]),
        (
            0x09f4,
            &[
                0x7393c, 0x73e5c, 0x74d74, 0x74e7c, 0x74f84, 0x7508c, 0x75130,
            ][..],
        ),
        (0x09f6, &[0x75134][..]),
        (0x09f8, &[0x73e68, 0x741dc][..]),
        (
            0x09fa,
            &[
                0x739dc, 0x73a68, 0x73b38, 0x73e6c, 0x73ecc, 0x741e0, 0x7421c, 0x74b44, 0x74c6c,
                0x74d68, 0x74e70, 0x74f78, 0x75080, 0x75184, 0x760d0, 0x76394,
            ][..],
        ),
        (
            0x09fc,
            &[
                0x73944, 0x73e60, 0x74b48, 0x74c70, 0x74d6c, 0x74e74, 0x74f7c, 0x75084, 0x75188,
                0x760cc, 0x76390,
            ][..],
        ),
    ] {
        for &offset in offsets {
            segments.push(word(offset, field + PARTY_ROW_DELTA));
        }
    }
    for (offset, register) in [(0x738ee, 4), (0x73f58, 1), (0x74238, 3), (0x8a968, 1)] {
        segments.push(halfword(offset, (PARTY_FLAGS >> 8) as u8, 0x20 | register));
        segments.push(halfword(offset + 2, register * 9, 0x02));
    }
    for (offset, resume, start_with_row) in
        [(0x76020, 0x0807_6028, false), (0x762ec, 0x0807_62fa, true)]
    {
        let mut scroll = Asm::default();
        if start_with_row {
            scroll.add3(1, 0, 2);
            scroll.mov(3, 0);
            scroll.code(0x5ecd); // ldrsh r5, [r1, r3]
        }
        scroll.ldr_word(2, 0x998);
        scroll.add3(1, 4, 2);
        scroll.mov(3, 0);
        scroll.code(0x5ec9); // ldrsh r1, [r1, r3]
        scroll.jump(3, resume);
        redirect(segments, extension, offset, 3, scroll)?;
    }
    // Pad navigation derives the selected record from the old row offset.
    // Read the relocated row and pass its roster index to the stock handler.
    let mut selected = Asm::default();
    selected.add3(0, 2, 0);
    selected.ldr_word(5, 0x09f4 + PARTY_ROW_DELTA);
    selected.add3(0, 0, 5);
    selected.ldrh(0, 0, 0);
    selected.jump(1, 0x0807_54a4);
    redirect(segments, extension, 0x7549c, 1, selected)?;
    extend_party_icons(segments, extension)
}

fn extend_dispatch_results(segments: &mut Vec<Segment>, last: u8) {
    const CURRENT_MISSION: u32 = 0x0200_20d0;
    // The result screen matches the mission ID at unit + 0x16. Its list
    // already uses MENU_LIST. The finalizer clears the mission and away flag
    // at the end of the experience and reward sequence.
    segments.extend([
        word(0x49658, (ROSTER_ALIAS + 0x16).wrapping_sub(CURRENT_MISSION)),
        halfword(0x4960e, last, 0x29),
        word(0xd2d38, ROSTER_ALIAS),
        halfword(0xd2c7c, last, 0x21),
    ]);

    // The result branches read the returning unit for dialogue and AP. Two
    // branches also derive the address of the current mission pointer.
    for offset in [0x49784, 0x49a30, 0x49bd0, 0x4a000, 0x4b010, 0x4b088, 0x4b1f8] {
        segments.push(word(offset, ROSTER_ALIAS));
    }
    for offset in [0x49bdc, 0x4a00c] {
        segments.push(word(offset, CURRENT_MISSION.wrapping_sub(ROSTER_ALIAS)));
    }
}

fn extend_admission(segments: &mut Vec<Segment>, capacity: u8) {
    let last = capacity - 1;
    // Admission, count, lookup, average level and removal/compaction.
    for offset in [0x374ac, 0x6a550, 0xcbd70, 0xcdb18, 0x6355c, 0xcd854] {
        segments.push(word(offset, ROSTER_ALIAS));
    }
    segments.push(word(0x8c020, ALIAS_BASE));
    segments.push(word(0x098ec, ROSTER_ALIAS));
    segments.extend([
        halfword(0x374b4, last, 0x2a),
        halfword(0x6a512, last, 0x25),
        halfword(0xcbd4e, capacity, 0x24),
        halfword(0xcdae6, last, 0x23),
        halfword(0x8bfcc, last - 1, 0x25),
        halfword(0x8bfe0, capacity, 0x2e),
        halfword(0x8c036, last, 0x2d),
        // The language switch visits all occupied story and generic units.
        halfword(0xcd920, last, 0x29),
    ]);
}

/// Admission-related patches for isolated EUR 50-member experiments. This is
/// not a playable mod: save hooks, menus and other roster consumers are absent.
pub fn build_fifty_admission(rom_sha256: &str) -> Result<Vec<Segment>, String> {
    if rom_sha256 != crate::ffta_rom::EUROPE_SHA256 {
        return Err("The 50-member clan trial requires the exact European ROM".into());
    }
    let mut segments = Vec::new();
    extend_admission(&mut segments, clan_save_assets::NEXT_CLAN_CAPACITY as u8);
    Ok(segments)
}

/// Build the experimental 50-member save hooks and shared roster consumers.
/// The separate Party renderer still requires a capacity-aware implementation.
pub fn build_fifty_save(
    rom_sha256: &str,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    let mut segments = build_fifty_admission(rom_sha256)?;
    segments.extend(super::clan_fifty_hooks::build(extension)?);
    let capacity = clan_save_assets::NEXT_CLAN_CAPACITY as u8;
    extend_shared_readers(&mut segments, extension, capacity)?;
    extend_dispatch_results(&mut segments, capacity - 1);
    extend_fifty_confirmed_readers(&mut segments, extension, capacity)?;
    Ok(segments)
}

/// Build the verified EUR roster and save changes for an isolated workspace.
/// The remaining live menu and battle consumers must be covered before use
/// in a playable mod.
pub fn build(rom_sha256: &str, extension: &mut Extension) -> Result<Vec<Segment>, String> {
    let mut segments = clan_save_assets::build(rom_sha256, extension)?;
    extend_admission(&mut segments, CLAN_CAPACITY as u8);

    extend_shared_readers(&mut segments, extension, CLAN_CAPACITY as u8)?;
    extend_party(&mut segments, extension)?;
    extend_dispatch_results(&mut segments, LAST);
    Ok(segments)
}

fn extend_shared_readers(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
    capacity: u8,
) -> Result<(), String> {
    let last = capacity - 1;
    let sort_words = capacity * 2;
    let dispatch_indices = clan_save_assets::dispatch_indices(u32::from(capacity));
    // The ordering modes enumerate the roster and sort eight-byte entries.
    for offset in [
        0x743a0, 0x74408, 0x74470, 0x744e4, 0x7454c, 0x745ac, 0x7460c, 0x74644,
    ] {
        segments.push(word(offset, ALIAS_BASE));
    }
    for offset in [
        0x74372, 0x743da, 0x74442, 0x744b6, 0x7451e, 0x74582, 0x74604, 0x74632,
    ] {
        segments.push(halfword(offset, last, 0x2b));
    }
    segments.extend([
        halfword(0x742e6, 0x80 | sort_words, 0xb0),
        halfword(0x74636, sort_words, 0xb0),
        halfword(0x742fe, last, 0x30),
        halfword(0x745c4, last, 0x23),
        halfword(0x8ab92, 0x80 | (sort_words + 2), 0xb0),
        halfword(0x8acea, sort_words + 2, 0xb0),
        halfword(0x8abac, last, 0x23),
        halfword(0x8ab96, sort_words, 0x91),
        halfword(0x8aba6, sort_words + 1, 0x90),
        halfword(0x8abba, sort_words, 0x9e),
        halfword(0x8ac22, sort_words, 0x98),
        halfword(0x8ac2a, sort_words, 0x99),
        halfword(0x8ac40, sort_words + 1, 0x99),
        halfword(0x8ac62, sort_words, 0x9e),
        halfword(0x8accc, sort_words, 0x98),
        halfword(0x8acd4, sort_words, 0x99),
        halfword(0x634a2, capacity * 4, 0x21),
        halfword(0x6353e, last, 0x2d),
    ]);

    // The menu's original 24-byte list ends at its clan progress pointer.
    for offset in [
        0x49278, 0x49364, 0x49490, 0x4965c, 0x49eb0, 0x49f20, 0x4b00c, 0x4b084, 0x4b1f4,
    ] {
        segments.push(word(offset, MENU_LIST));
    }
    segments.extend([
        word(0x47b50, ALIAS_BASE),
        word(0x47bb8, ALIAS_BASE),
        halfword(0x47b3a, last, 0x2a),
        halfword(0x47baa, last, 0x2b),
    ]);

    // Both dispatch callers used a 23-pointer list inside the menu context.
    // The full-size list and its temporary indices now have separate storage.
    segments.extend([
        word(0x5f4fc, DISPATCH_POINTERS),
        copy_register(0x5f494, 0, 2),
        halfword(0x5f498, capacity * 4, 0x21),
        word(0x60294, DISPATCH_POINTERS),
        copy_register(0x6024a, 1, 3),
        word(0x60298, dispatch_indices),
        copy_register(0x6024e, 2, 0),
        word(0x6053c, DISPATCH_POINTERS),
        copy_register(0x60510, 1, 0),
        word(0x60540, dispatch_indices),
        copy_register(0x60514, 2, 3),
        word(0x60b38, DISPATCH_POINTERS),
        copy_register(0x60af0, 1, 5),
    ]);

    // One consumer formerly derived the context's count from its list offset.
    // Keep reading the count from the context after moving the list.
    let mut list_and_count = Asm::default();
    list_and_count.ldr(1, 4, 0);
    list_and_count.ldr_word(0, DISPATCH_POINTERS);
    list_and_count.ldr_word(2, 0x11a8);
    list_and_count.jump(3, 0x0806_0ef0);
    redirect(segments, extension, 0x60ee8, 3, list_and_count)?;
    extend_ordered_readers(segments, extension, capacity)
}

// The first 24 records can still reach these callers through the original
// EWRAM addresses. Normalize only that range, never the bag or guest units.
fn alias_stock_pointer(a: &mut Asm, pointer: u16, scratch: u16) {
    let done = a.label();
    a.ldr_word(scratch, CLAN_UNITS);
    a.cmp_reg(pointer, scratch);
    a.b_if(cond::CC, done);
    a.ldr_word(scratch, CLAN_UNITS + CLAN_SLOTS * SLOT_STRIDE);
    a.cmp_reg(pointer, scratch);
    a.b_if(cond::CS, done);
    a.ldr_word(scratch, ROSTER_ALIAS - CLAN_UNITS);
    a.add3(pointer, pointer, scratch);
    a.at(done);
}

fn extend_fifty_confirmed_readers(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
    capacity: u8,
) -> Result<(), String> {
    let last = capacity - 1;
    // Both overworld passes use a 0x108-byte stride starting at 02000080.
    // They also visit a separate bank of guest units. Leave that bank intact.
    segments.extend([
        // The mission-name search also derives its current-mission pointer
        // from the roster literal. Keep that pointer in ordinary EWRAM.
        word(0x19fd8, ROSTER_ALIAS),
        word(0x19fdc, 0x0200_20d0u32.wrapping_sub(ROSTER_ALIAS)),
        halfword(0x19fe4, last, 0x2c),
        halfword(0x1a008, capacity, 0x2c),
        word(0x2eb40, ROSTER_ALIAS),
        halfword(0x2eaf0, last, 0x25),
        word(0x2ecac, ROSTER_ALIAS),
        halfword(0x2ec0c, last, 0x25),
        word(0x2ef10, ROSTER_ALIAS),
        word(0x2ef14, crate::ffta_units::OTHER_UNITS.wrapping_sub(ROSTER_ALIAS)),
        halfword(0x2eea6, last, 0x24),
        word(0x2f1bc, ROSTER_ALIAS),
        halfword(0x2f18c, last, 0x2c),
        // Only the inner loop walks roster records. The outer loop reads the
        // independent 24-entry list at 02003C3C.
        word(0x313b4, ROSTER_ALIAS),
        halfword(0x313c4, last, 0x2f),
        word(0x31c10, ROSTER_ALIAS),
        halfword(0x31bc0, last, 0x25),
        word(0xd06a8, ALIAS_BASE),
        halfword(0xd06b2, last, 0x2a),
        word(0xd6a6c, ALIAS_BASE),
        halfword(0xd6a4a, last, 0x21),
        word(0x127fec, ROSTER_ALIAS),
        halfword(0x127fe4, last, 0x2b),
    ]);
    // These UI predicates count occupied records but do not allocate by count.
    for (bound, literal) in [(0x79200, 0x79228), (0x7a576, 0x7a5a8), (0x7aa92, 0x7aabc), (0x7b42a, 0x7b45c)] {
        segments.push(halfword(bound, last, 0x21));
        segments.push(word(literal, ALIAS_BASE));
    }

    // Both branches compare the selected pointer with each roster record.
    // A reference to a temporary unit must continue to miss the roster.
    let mut selected = Asm::default();
    selected.ldr_word(1, 0x0200_f450);
    selected.ldr(1, 1, 0);
    selected.ldr(2, 1, 0x60);
    selected.ldr(4, 1, 0x5c);
    alias_stock_pointer(&mut selected, 2, 1);
    selected.jump(1, 0x0806_421c);
    redirect(segments, extension, 0x64214, 1, selected)?;
    segments.extend([
        word(0x6422c, ROSTER_ALIAS),
        word(0x64344, ROSTER_ALIAS),
        halfword(0x6423c, last, 0x28),
        halfword(0x6426a, last, 0x28),
    ]);

    let mut membership = Asm::default();
    alias_stock_pointer(&mut membership, 0, 1);
    membership.ldr_word(1, ROSTER_ALIAS);
    membership.ldr_word(3, SLOT_STRIDE);
    membership.mov(2, capacity);
    let scan = membership.label();
    let found = membership.label();
    membership.at(scan);
    membership.cmp_reg(1, 0);
    membership.b_if(cond::EQ, found);
    membership.add3(1, 1, 3);
    membership.sub(2, 1);
    membership.b_if(cond::NE, scan);
    membership.mov(0, 0);
    membership.bx(14);
    membership.at(found);
    membership.mov(0, 1);
    membership.bx(14);
    redirect(segments, extension, 0x135830, 1, membership)?;

    // The three known callers pass the original roster and its exact length.
    // Preserve the generic reset routine for any other buffer or count.
    let mut reset = Asm::default();
    let original = reset.label();
    let empty = reset.label();
    reset.cmp(1, CLAN_SLOTS as u8);
    reset.b_if(cond::NE, original);
    reset.ldr_word(2, CLAN_UNITS);
    reset.cmp_reg(0, 2);
    reset.b_if(cond::NE, original);
    reset.ldr_word(0, ROSTER_ALIAS);
    reset.mov(1, capacity);
    reset.at(original);
    reset.code(0xb5f0); // push {r4-r7, lr}
    reset.copy(4, 0);
    reset.cmp(1, 0);
    reset.b_if(cond::LE, empty);
    reset.jump(3, 0x0809_e070);
    reset.at(empty);
    reset.jump(3, 0x0809_e0b4);
    redirect(segments, extension, 0x9e068, 3, reset)?;

    // The guest already cleared matching mission IDs in the first 24 records
    // of the supplied save buffer. Continue with the overflow copy belonging
    // to that buffer. An unrelated buffer has only the original records.
    let mut cleanup = Asm::default();
    let loaded = cleanup.label();
    let scan = cleanup.label();
    let next = cleanup.label();
    let finish = cleanup.label();
    cleanup.mov_hi(0, 8);
    cleanup.ldr_word(1, STAGED_SAVE);
    cleanup.cmp_reg(0, 1);
    cleanup.b_if(cond::EQ, loaded);
    cleanup.ldr_word(1, CLAN_UNITS - 0x80);
    cleanup.cmp_reg(0, 1);
    cleanup.b_if(cond::NE, finish);
    cleanup.ldr_word(1, clan_save_assets::OVERFLOW + 0x16);
    cleanup.b(scan);
    cleanup.at(loaded);
    cleanup.ldr_word(1, clan_save_assets::FIFTY_LOADED + 0x16);
    cleanup.at(scan);
    cleanup.mov(4, capacity - CLAN_SLOTS as u8);
    cleanup.ldr_word(5, SLOT_STRIDE);
    let compare = cleanup.label();
    cleanup.at(compare);
    cleanup.ldrh(0, 1, 0);
    cleanup.cmp_reg(0, 3);
    cleanup.b_if(cond::NE, next);
    cleanup.code(0x800e); // strh r6, [r1]: original zero value
    cleanup.ldrh(0, 1, 0x12);
    cleanup.mov_hi(2, 9);
    cleanup.code(0x4010); // ands r0, r2: original flag mask
    cleanup.code(0x8248); // strh r0, [r1, #0x12]
    cleanup.at(next);
    cleanup.add3(1, 1, 5);
    cleanup.sub(4, 1);
    cleanup.b_if(cond::NE, compare);
    cleanup.at(finish);
    // Replay the four instructions at the continuation site.
    cleanup.code(0x9e00); // ldr r6, [sp]
    cleanup.ldrb(1, 6, 2);
    cleanup.mov(0, 7);
    cleanup.code(0x4008); // ands r0, r1
    cleanup.jump(2, 0x0800_0000 + MISSION_CLEANUP_CONTINUATION + 8);
    redirect(segments, extension, MISSION_CLEANUP_CONTINUATION, 0, cleanup)
}

pub(crate) const CODE_CHANGES: [(u32, std::ops::Range<u32>); 52] = [
    (0x374b4, 0x37498..0x374c0),
    (0x6a512, 0x6a50c..0x6a554),
    (0xcbd4e, 0xcbd24..0xcbd74),
    (0xcdae6, 0xcdad8..0xcdb1c),
    (0x8bfcc, 0x8bfbc..0x8c048),
    (0xcd920, 0xcd820..0xcd938),
    (0x742e6, 0x742e0..0x74648),
    (0x8ab92, 0x8ab88..0x8acfc),
    (0x634a2, 0x63488..0x63560),
    (0x47b3a, 0x47ac4..0x47b5c),
    (0x47baa, 0x47b5c..0x47bc0),
    (0x4960e, 0x48904..0x4badc),
    (0xd2c7c, 0xd2b4c..0xd2d34),
    (0x5f494, 0x5f45c..0x5f70c),
    (0x6024a, 0x601f8..0x605b8),
    (0x60af0, 0x60ac8..0x60b88),
    (0x60ee8, 0x60d0c..0x61250),
    (0x565ea, 0x565e8..0x56668),
    (0x5666a, 0x56668..0x56708),
    (0x57fd8, 0x57fc4..0x58014),
    (0x58ad2, 0x58014..0x591dc),
    (0x59756, 0x59678..0x59c90),
    (0x6a3fa, 0x6a3f8..0x6a478),
    (0xbb9fc, 0xbb988..0xbbc8c),
    (0x9660e, 0x95ea0..0x9a244),
    (0x7382a, 0x737e4..0x73894),
    (0x73902, 0x73894..0x73c20),
    (0x73f58, 0x73da4..0x742e0),
    (0x74650, 0x74648..0x74ad0),
    (0x750c4, 0x75090..0x75194),
    (0x7549c, 0x75194..0x75794),
    (0x76020, 0x75cf0..0x7673c),
    (0x8a940, 0x8a920..0x8aa4c),
    (0x8cdb0, 0x8cd98..0x8cdb4),
    (0x19fe4, 0x19fbc..0x1a030),
    (0x2eaf0, 0x2eaec..0x2ebfc),
    (0x2ec0c, 0x2ebfc..0x2ecc8),
    (0x2eea6, 0x2ee68..0x2ef28),
    (0x2f18c, 0x2f120..0x2f1d8),
    (0x313c4, 0x31324..0x313e4),
    (0x31bc0, 0x31600..0x3227c),
    (0x64214, 0x64204..0x6441c),
    (0xd06b2, 0xd0670..0xd06c0),
    (0xd6a4a, 0xd6a3c..0xd6a88),
    (0x127fe4, 0x127fa4..0x128084),
    (0x135830, 0x135830..0x135858),
    (0x9e068, 0x9e068..0x9e0c0),
    (0x79200, 0x78dd0..0x79e5c),
    (0x7a576, 0x79e5c..0x7b0bc),
    (0x7aa92, 0x79e5c..0x7b0bc),
    (0x7b42a, 0x7b0bc..0x7bba0),
    (MISSION_CLEANUP_CONTINUATION, 0x12fc54..0x12fd94),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{asset_pack, ffta_rom, rom_data::clan_fifty_save, Bus, Machine};
    use std::sync::Arc;

    #[test]
    #[ignore = "requires the private exact European ROM"]
    fn european_mission_cleanup_uses_the_matching_fifty_member_save_copy() {
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let hash = ffta_rom::digest(&rom);
        assert_eq!(hash, ffta_rom::EUROPE_SHA256);
        let digest = std::array::from_fn(|i| u8::from_str_radix(&hash[i * 2..i * 2 + 2], 16).unwrap());
        let segments = build_fifty_save(&hash, &mut Extension::default()).unwrap();
        let pack = asset_pack::encode(digest, [0; 32], segments).unwrap();
        let mut machine = Machine::new(rom);
        clan_fifty_save::prepare_cartridge(&mut machine.bus).unwrap();
        machine.bus.set_asset_pack(Some(Arc::new(asset_pack::AssetPack::decode(&pack).unwrap()))).unwrap();
        assert!(machine.bus.code_changed(0x0812_fc54));

        const MISSION_ID: u16 = 182;
        const LIVE_SAVE: u32 = CLAN_UNITS - 0x80;
        let offset = clan_save_assets::FIFTY_EXTRA_BYTES - SLOT_STRIDE + 0x16;
        let live = clan_save_assets::OVERFLOW + offset;
        let staged = clan_save_assets::FIFTY_LOADED + offset;
        let mask = machine.bus.read32(0x0812_fd84) as u16;
        assert_ne!(mask, 0xffff);

        for (base, selected) in [(STAGED_SAVE, Some(staged)), (LIVE_SAVE, Some(live)), (0x0202_4000, None)] {
            let stock = base + 0x96;
            let guard = base + 0x1940;
            machine.bus.write32(guard, 0x14e3_37b9);
            for record in [live, staged, stock] {
                machine.bus.write16(record, MISSION_ID);
                machine.bus.write16(record + 0x12, 0xffff);
            }
            for record in [live - SLOT_STRIDE, staged - SLOT_STRIDE] {
                machine.bus.write16(record, MISSION_ID + 1);
                machine.bus.write16(record + 0x12, 0xffff);
            }
            machine.cpu.cpsr = 0xbf;
            machine.cpu.regs[13] = 0x0300_7c00;
            machine.cpu.regs[15] = 0x0812_fce8;
            machine.cpu.regs[8] = base;
            machine.cpu.regs[3] = MISSION_ID.into();
            for _ in 0..4_000 {
                machine.step();
                if machine.cpu.regs[15] == 0x0812_fd18 {
                    break;
                }
            }
            assert_eq!(machine.cpu.regs[15], 0x0812_fd18);
            assert_eq!(machine.bus.read16(stock), 0);
            assert_eq!(machine.bus.read16(stock + 0x12), mask);
            assert_eq!(machine.bus.read32(guard), 0x14e3_37b9);
            for record in [live, staged] {
                let cleared = selected == Some(record);
                assert_eq!(machine.bus.read16(record), if cleared { 0 } else { MISSION_ID });
                assert_eq!(machine.bus.read16(record + 0x12), if cleared { mask } else { 0xffff });
                assert_eq!(machine.bus.read16(record - SLOT_STRIDE), MISSION_ID + 1);
            }
        }
    }
}
