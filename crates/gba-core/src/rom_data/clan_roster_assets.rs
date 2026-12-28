//! European roster readers for the expanded clan workspace.
use super::{
    clan_save_assets::{
        self, CLAN_CAPACITY, DISPATCH_INDICES, DISPATCH_POINTERS, MENU_LIST, ROSTER_ALIAS,
    },
    thumb_asm::{cond, Asm},
};
use crate::{
    asset_pack::{Extension, Segment},
    ffta_units::CLAN_SLOTS,
};

const LAST: u8 = CLAN_CAPACITY as u8 - 1;
const SORT_WORDS: u8 = CLAN_CAPACITY as u8 * 2;
const ALIAS_BASE: u32 = ROSTER_ALIAS - 0x80;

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
const INDEX_WORDS: u8 = CLAN_CAPACITY.div_ceil(4) as u8;

fn extend_ordered_readers(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
) -> Result<(), String> {
    segments.push(word(
        0x56534,
        FILTER_CONTEXT_BYTES + u32::from(INDEX_WORDS) * 4,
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
        halfword(0x565ea, 0x80 | INDEX_WORDS, 0xb0),
        halfword(0x5664e, INDEX_WORDS, 0xb0),
        halfword(0x56648, LAST, 0x2d),
        halfword(0x5666a, 0x80 | INDEX_WORDS, 0xb0),
        halfword(0x566ee, INDEX_WORDS, 0xb0),
        halfword(0x566e8, LAST, 0x2d),
        halfword(0x59756, LAST, 0x29),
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
        halfword(0x6a3fa, 0x80 | (INDEX_WORDS + 1), 0xb0),
        halfword(0x6a428, INDEX_WORDS, 0x92),
        halfword(0x6a432, INDEX_WORDS, 0x9a),
        halfword(0x6a460, LAST, 0x2e),
        halfword(0x6a466, INDEX_WORDS + 1, 0xb0),
        word(0x6a474, ROSTER_ALIAS),
        Segment {
            offset: 0x3978f8,
            bytes: vec![CLAN_CAPACITY as u8],
        },
    ]);

    // The battle event's clan picker allocates its index list separately.
    // Match pointer identities in the comparison by using the same alias
    // for the original list and its roster indices.
    segments.extend([
        word(0x96624, ROSTER_ALIAS),
        halfword(0x9660e, CLAN_CAPACITY as u8, 0x22),
        halfword(0xbb9fc, INDEX_WORDS * 4, 0x20),
        word(0xbba78, ROSTER_ALIAS),
        halfword(0xbba8a, LAST, 0x2e),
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

fn extend_dispatch_results(segments: &mut Vec<Segment>) {
    const CURRENT_MISSION: u32 = 0x0200_20d0;
    // The result screen matches the mission ID at unit + 0x16. Its list
    // already uses MENU_LIST. The finalizer clears the mission and away flag
    // at the end of the experience and reward sequence.
    segments.extend([
        word(0x49658, (ROSTER_ALIAS + 0x16).wrapping_sub(CURRENT_MISSION)),
        halfword(0x4960e, LAST, 0x29),
        word(0xd2d38, ROSTER_ALIAS),
        halfword(0xd2c7c, LAST, 0x21),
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

/// The save hooks and admission patches of the 50-member layout. Menus and
/// other roster consumers are still absent, so this is not a playable mod.
pub fn build_fifty_save(
    rom_sha256: &str,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    let mut segments = build_fifty_admission(rom_sha256)?;
    segments.extend(super::clan_fifty_hooks::build(extension)?);
    Ok(segments)
}

/// Build the verified EUR roster and save changes for an isolated workspace.
/// The remaining live menu and battle consumers must be covered before use
/// in a playable mod.
pub fn build(rom_sha256: &str, extension: &mut Extension) -> Result<Vec<Segment>, String> {
    let mut segments = clan_save_assets::build(rom_sha256, extension)?;
    extend_admission(&mut segments, CLAN_CAPACITY as u8);

    // The ordering modes enumerate the roster and sort eight-byte entries.
    for offset in [
        0x743a0, 0x74408, 0x74470, 0x744e4, 0x7454c, 0x745ac, 0x7460c, 0x74644,
    ] {
        segments.push(word(offset, ALIAS_BASE));
    }
    for offset in [
        0x74372, 0x743da, 0x74442, 0x744b6, 0x7451e, 0x74582, 0x74604, 0x74632,
    ] {
        segments.push(halfword(offset, LAST, 0x2b));
    }
    segments.extend([
        halfword(0x742e6, 0x80 | SORT_WORDS, 0xb0),
        halfword(0x74636, SORT_WORDS, 0xb0),
        halfword(0x742fe, LAST, 0x30),
        halfword(0x745c4, LAST, 0x23),
        halfword(0x8ab92, 0x80 | (SORT_WORDS + 2), 0xb0),
        halfword(0x8acea, SORT_WORDS + 2, 0xb0),
        halfword(0x8abac, LAST, 0x23),
        halfword(0x8ab96, SORT_WORDS, 0x91),
        halfword(0x8aba6, SORT_WORDS + 1, 0x90),
        halfword(0x8abba, SORT_WORDS, 0x9e),
        halfword(0x8ac22, SORT_WORDS, 0x98),
        halfword(0x8ac2a, SORT_WORDS, 0x99),
        halfword(0x8ac40, SORT_WORDS + 1, 0x99),
        halfword(0x8ac62, SORT_WORDS, 0x9e),
        halfword(0x8accc, SORT_WORDS, 0x98),
        halfword(0x8acd4, SORT_WORDS, 0x99),
        halfword(0x634a2, CLAN_CAPACITY as u8 * 4, 0x21),
        halfword(0x6353e, LAST, 0x2d),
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
        halfword(0x47b3a, LAST, 0x2a),
        halfword(0x47baa, LAST, 0x2b),
    ]);

    // Both dispatch callers used a 23-pointer list inside the menu context.
    // The full-size list and its temporary indices now have separate storage.
    segments.extend([
        word(0x5f4fc, DISPATCH_POINTERS),
        copy_register(0x5f494, 0, 2),
        halfword(0x5f498, CLAN_CAPACITY as u8 * 4, 0x21),
        word(0x60294, DISPATCH_POINTERS),
        copy_register(0x6024a, 1, 3),
        word(0x60298, DISPATCH_INDICES),
        copy_register(0x6024e, 2, 0),
        word(0x6053c, DISPATCH_POINTERS),
        copy_register(0x60510, 1, 0),
        word(0x60540, DISPATCH_INDICES),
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
    redirect(&mut segments, extension, 0x60ee8, 3, list_and_count)?;
    extend_ordered_readers(&mut segments, extension)?;
    extend_party(&mut segments, extension)?;
    extend_dispatch_results(&mut segments);
    Ok(segments)
}

pub(crate) const CODE_CHANGES: [(u32, std::ops::Range<u32>); 34] = [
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
];
