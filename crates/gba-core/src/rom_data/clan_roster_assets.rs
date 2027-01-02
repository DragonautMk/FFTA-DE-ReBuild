//! European roster readers for the expanded clan workspace.
use super::{
    clan_save_assets::{
        self, CLAN_CAPACITY, DISPATCH_POINTERS, FIFTY_PARTY_ICONS, FIFTY_PARTY_UPLOAD, MENU_LIST,
        NEXT_CLAN_CAPACITY, PARTY_ICON_BYTES, ROSTER_ALIAS,
    },
    thumb_asm::{cond, Asm},
};
use crate::{
    asset_pack::{Extension, Segment},
    ffta_units::{CLAN_SLOTS, CLAN_UNITS, SLOT_STRIDE},
    mem::MemMap,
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

pub(super) fn redirect(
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

// Keep the original Party state in the first 0x7264 bytes. Place ordered
// indices, 20-byte display records and icon metadata in disjoint regions.
const PARTY_LIST: u32 = 0x7266;
const STOCK_PARTY_ROW: u32 = 0x09ec;
const PARTY_ROW_BYTES: u32 = 20;
const PARTY_ROWS_27: u32 = 0x7294;
const PARTY_FLAGS_27: u32 = 0x7500;
const PARTY_ROWS_50: u32 = 0x72a0;
const PARTY_FLAGS_50: u32 = 0x7700;
const OBJ_BASE: u32 = 0x0601_0000;
const ICON_TILES: u16 = 20;
const EXTRA_ICON_FIRST: u16 = 4;
const PARTY_ICON_ID: u16 = 2;
const PARTY_ICON_COPY: u32 = 0x0814_5231; // CpuSet wrapper, with size in halfwords.
pub const PARTY_IMAGE_WIDTH: usize = 32;
pub const PARTY_IMAGE_HEIGHT: usize = 40;
pub(crate) const PARTY_IMAGE_CODE_CHANGE: (u32, std::ops::Range<u32>) =
    (0x8a958, 0x8a920..0x8aa4c);
pub(crate) const PARTY_SPRITE_CODE_CHANGE: (u32, std::ops::Range<u32>) =
    (0x8a960, 0x8a920..0x8aa4c);

/// Named battle sheets have no entry in the original standing-image table.
/// Use the unit's current job for the stock preview and keep its palette.
pub fn build_named_sprite_previews(extension: &mut Extension) -> Result<Vec<Segment>, String> {
    let mut segments = Vec::new();
    let mut selector = Asm::default();
    let done = selector.label();
    let call = selector.label();
    selector.code(0xb510); // push {r4, lr}
    selector.copy(4, 0);
    clan_save_assets::call(&mut selector, call, 0x0802_33a9);
    selector.cmp(0, super::sprite_assets::COUNT as u8);
    selector.b_if(cond::CC, done);
    selector.copy(0, 4);
    selector.mov(1, 4); // Sprite property of the unit's current job.
    clan_save_assets::call(&mut selector, call, 0x080c_cc49);
    selector.cmp(0, super::indexed_graphics::vram_selectors::PROGRAM_SLOTS as u8);
    selector.b_if(cond::CC, done);
    selector.mov(0, 0);
    selector.at(done);
    selector.code(0xbd10); // pop {r4, pc}
    selector.at(call);
    selector.bx(3);
    let selector = 0x0800_0001 + extension.add(&mut segments, selector.finish()?)?;

    for (offset, resume, single) in [(0x8a960, 0x0808_a968, false), (0x8aa08, 0x0808_aa10, true)] {
        let mut code = Asm::default();
        let call = code.label();
        if single {
            code.add(1, 1); // The single refresh writes the palette to sp[1].
        }
        clan_save_assets::call(&mut code, call, selector);
        if single {
            code.ldr_word(1, 0x0800_0000 + super::indexed_graphics::vram_selectors::PROGRAM_TABLE);
        } else {
            code.ldr_word(1, 0x0300_2818);
            code.ldr(2, 1, 0);
        }
        code.jump(3, resume);
        code.at(call);
        code.bx(3);
        redirect(&mut segments, extension, offset, 3, code)?;
    }
    Ok(segments)
}

/// The object list draws a 32x32 square followed by a 32x8 strip.
pub fn encode_party_image(image: &super::portrait_assets::Image) -> Result<Vec<u8>, String> {
    if (image.width, image.height) != (PARTY_IMAGE_WIDTH, PARTY_IMAGE_HEIGHT)
        || image.pixels.len() != PARTY_IMAGE_WIDTH * PARTY_IMAGE_HEIGHT
        || image.pixels.iter().any(|&pixel| pixel > 15 || usize::from(pixel) >= image.colors.len())
    {
        return Err("Party images must be 32x40 with palette indices 0–15".into());
    }
    let mut tiles = Vec::with_capacity(PARTY_ICON_BYTES as usize);
    for top in (0..PARTY_IMAGE_HEIGHT).step_by(8) {
        for left in (0..PARTY_IMAGE_WIDTH).step_by(8) {
            for y in top..top + 8 {
                let at = y * PARTY_IMAGE_WIDTH + left;
                tiles.extend(image.pixels[at..at + 8].chunks_exact(2).map(|p| p[0] | p[1] << 4));
            }
        }
    }
    Ok(tiles)
}

pub fn build_party_images(
    rom: &str,
    images: &std::collections::BTreeMap<u8, Vec<u8>>,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    build_party_images_for_field(rom, images, 4, extension)
}

/// Apply class-owned Party graphics using the live unit's active job.
pub fn build_job_party_images(
    rom: &str,
    images: &std::collections::BTreeMap<u8, Vec<u8>>,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    build_party_images_for_field(rom, images, 7, extension)
}

fn build_party_images_for_field(
    rom: &str,
    images: &std::collections::BTreeMap<u8, Vec<u8>>,
    selector: u16,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    if images.is_empty() {
        return Ok(Vec::new());
    }
    if rom != crate::ffta_rom::EUROPE_SHA256 {
        return Err("Party images require the exact European ROM".into());
    }
    let mut segments = Vec::new();
    let mut pointers = [0u32; 256];
    for (&id, tiles) in images {
        if tiles.len() != PARTY_ICON_BYTES as usize {
            return Err("Invalid Party tile length".into());
        }
        pointers[usize::from(id)] = 0x0800_0000 + extension.add(&mut segments, tiles.clone())?;
    }
    let table = 0x0800_0000 + extension.add(&mut segments, pointers.into_iter().flat_map(u32::to_le_bytes).collect())?;
    for (offset, register, unit_offset, resume) in [
        (0x8a958, 1, 6, 0x0808_a960),
        (0x8aa00, 3, 1, 0x0808_aa08),
    ] {
        // The original selector writes its palette to sp[0] or sp[1].
        // Use the third byte of the same four-byte frame for the image selector.
        let mut code = Asm::default();
        code.copy(0, register);
        code.add(0, 128);
        code.add3(0, 0, unit_offset);
        code.mov_hi(1, 13);
        code.ldrb(2, 0, selector);
        code.strb(2, 1, PARTY_ICON_ID);
        code.jump(3, resume);
        redirect(&mut segments, extension, offset, if register == 3 { 2 } else { 3 }, code)?;
    }
    for (offset, resume) in [(0x8a988, 0x0808_a994), (0x8aa20, 0x0808_aa2c)] {
        let mut code = Asm::default();
        let stock = code.label();
        let copy = code.label();
        let branch = code.label();
        code.mov_hi(1, 13);
        code.ldrb(0, 1, PARTY_ICON_ID);
        code.lsl(0, 0, 2);
        code.ldr_word(1, table);
        code.add3(0, 0, 1);
        code.ldr(0, 0, 0);
        code.cmp(0, 0);
        code.b_if(cond::EQ, stock);
        code.b(copy);
        code.at(stock);
        code.mov_hi(0, 9);
        code.at(copy);
        code.copy(1, 4);
        code.ldr_word(2, PARTY_ICON_BYTES / 2);
        clan_save_assets::call(&mut code, branch, PARTY_ICON_COPY);
        code.jump(3, resume);
        code.at(branch);
        code.bx(3);
        redirect(&mut segments, extension, offset, 0, code)?;
    }
    Ok(segments)
}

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

pub(crate) fn upload_party_icon(bus: &mut MemMap, request: u32) {
    let roster = request >> 8;
    let cache = (request & 0xff) as u16;
    if roster >= NEXT_CLAN_CAPACITY || u32::from(cache) >= CLAN_SLOTS {
        return;
    }
    let source = FIFTY_PARTY_ICONS + roster * PARTY_ICON_BYTES;
    if let Some(offset) = clan_save_assets::workspace_offset(source, bus.ewram.len()) {
        let tile = 0x10000 + usize::from(party_icon_tile(cache)) * 32;
        let length = PARTY_ICON_BYTES as usize;
        bus.vram[tile..tile + length].copy_from_slice(&bus.ewram[offset..offset + length]);
        for at in (tile..tile + length).step_by(32) {
            bus.hd_sprite_uploads.clear(at);
        }
    }
}

fn extend_fifty_party_icons(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
) -> Result<(), String> {
    let last = (NEXT_CLAN_CAPACITY - 1) as u8;
    let tiles: Vec<_> = (0..CLAN_SLOTS as u16)
        .flat_map(|slot| party_icon_tile(slot).to_le_bytes())
        .collect();
    let table = 0x0800_0000 + extension.add(segments, tiles)?;
    segments.extend([
        word(0x8a9bc, ALIAS_BASE),
        word(0x8aa40, ALIAS_BASE),
        word(0x8ab08, ALIAS_BASE),
        halfword(0x8a9a4, last, 0x2d),
        // Keep the roster index in r4 until the palette lookup.
        halfword(0x73f54, 17, 0x48), // ldr r0, [pc, #68]
        halfword(0x73f56, 0, 0x68),  // ldr r0, [r0]
        halfword(0x73f5e, 0, 0x19),  // adds r0, r0, r4
        halfword(0x7423e, 0, 0x19),
    ]);

    // Let the original routine generate every icon or refresh one icon.
    // Point its CpuSet at scratch memory so it leaves the OBJ cache alone.
    for (offset, slot, resume) in [(0x8a940, 5, 0x0808_a94c), (0x8a9cc, 2, 0x0808_a9ee)] {
        let mut upload = Asm::default();
        let valid = upload.label();
        upload.cmp(slot, last);
        upload.b_if(cond::LS, valid);
        upload.jump(0, 0x0808_aa2c);
        upload.at(valid);
        upload.lsl(4, slot, 2);
        upload.add3(4, 4, slot);
        upload.lsl(4, 4, 7);
        upload.ldr_word(0, FIFTY_PARTY_ICONS);
        upload.add3(4, 4, 0);
        upload.jump(0, resume);
        redirect(segments, extension, offset, 0, upload)?;
    }

    // Clipping permits at most five consecutive rows (20 icons) in all
    // four draw branches. Map position modulo 24 to the stock OBJ tiles.
    for (offset, roster, resume) in [
        (0x73958, 5, 0x0807_3976),
        (0x73a94, 5, 0x0807_3ab8),
        (0x73f34, 4, 0x0807_3f54),
        (0x7420c, 4, 0x0807_4234),
    ] {
        let mut draw = Asm::default();
        draw.code(0xb406); // push {r1, r2}
        if roster == 5 {
            draw.code(0x9809); // ldr r0, [sp, #36], original position at sp + 28
        } else {
            draw.mov_hi(0, 8);
        }
        for _ in 0..2 {
            let in_range = draw.label();
            draw.cmp(0, CLAN_SLOTS as u8);
            draw.b_if(cond::CC, in_range);
            draw.sub(0, CLAN_SLOTS as u8);
            draw.at(in_range);
        }
        draw.lsl(1, roster, 8);
        draw.add3(1, 1, 0);
        draw.ldr_word(2, FIFTY_PARTY_UPLOAD);
        draw.str(1, 2, 0);
        load_icon_tile(&mut draw, table, 0, 6);
        draw.code(0xbc06); // pop {r1, r2}
        draw.jump(0, resume);
        redirect(segments, extension, offset, 0, draw)?;
    }
    Ok(())
}

fn map_party_sprite(code: &mut Asm) {
    let in_range = code.label();
    code.cmp(1, CLAN_SLOTS as u8);
    code.b_if(cond::CC, in_range);
    code.add(1, 3);
    code.at(in_range);
}

fn extend_fifty_party_sprites(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
) -> Result<(), String> {
    const SPRITES: u32 = 0x0300_0e30;
    // Replay the overwritten argument setup with the row's sprite index
    // translated past the cursor/status records 24–26. The original sprite
    // context holds 64 records, so the last row can use record 52.
    let mut draw = Asm::default();
    draw.code(0x9b09); // ldr r3, [sp, #36]
    draw.lsr(1, 3, 16);
    draw.code(0x9b08); // ldr r3, [sp, #32]
    draw.add3(2, 2, 3);
    map_party_sprite(&mut draw);
    draw.jump(3, 0x0807_39a0);
    redirect(segments, extension, 0x73998, 1, draw)?;

    let mut draw = Asm::default();
    draw.ldr_word(3, SPRITES);
    draw.ldr(0, 3, 4);
    draw.code(0x9b09); // ldr r3, [sp, #36]
    draw.lsr(1, 3, 16);
    map_party_sprite(&mut draw);
    draw.jump(3, 0x0807_3a0c);
    redirect(segments, extension, 0x73a04, 3, draw)?;

    for (offset, resume) in [(0x739f0, 0x0807_39f8), (0x73b90, 0x0807_3b98)] {
        let mut hide = Asm::default();
        hide.ldr_word(4, SPRITES);
        hide.ldr(0, 4, 4);
        hide.code(0x9a09); // ldr r2, [sp, #36]
        hide.lsr(1, 2, 16);
        map_party_sprite(&mut hide);
        hide.jump(3, resume);
        redirect(segments, extension, offset, 3, hide)?;
    }

    for (offset, resume) in [
        (0x73f64, 0x0807_3f6e),
        (0x73fa8, 0x0807_3fb2),
        (0x74244, 0x0807_424e),
        (0x74288, 0x0807_4292),
    ] {
        let mut sprite = Asm::default();
        sprite.ldr_word(0, SPRITES);
        sprite.ldr(0, 0, 4);
        sprite.mov_hi(1, 8);
        map_party_sprite(&mut sprite);
        sprite.jump(3, resume);
        redirect(segments, extension, offset, 0, sprite)?;
    }

    let mut hide_selected = Asm::default();
    hide_selected.add3(1, 1, 3);
    hide_selected.ldr_word(0, SPRITES);
    hide_selected.ldr(0, 0, 4);
    hide_selected.code(0x7809); // ldrb r1, [r1]
    map_party_sprite(&mut hide_selected);
    hide_selected.jump(3, 0x0807_4018);
    redirect(segments, extension, 0x74010, 0, hide_selected)
}

fn extend_party_layout(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
    capacity: u32,
    rows: u32,
    flags: u32,
) -> Result<(), String> {
    assert!(PARTY_LIST + capacity <= rows);
    assert!(rows + capacity * PARTY_ROW_BYTES <= flags);
    assert_eq!(flags & 0xff, 0);
    let bytes = flags + capacity.next_multiple_of(4);
    let last = (capacity - 1) as u8;
    let row_delta = rows - STOCK_PARTY_ROW;
    segments.extend([
        word(0x7362c, bytes),
        word(0x7370c, bytes),
        word(0x73630, 0x0100_0000 | (bytes / 2)),
        word(0x73710, 0x0100_0000 | (bytes / 2)),
        word(0x73874, ALIAS_BASE),
        word(0x76c14, ALIAS_BASE),
        word(0x8cdb0, PARTY_LIST),
        halfword(0x7382a, last, 0x21),
        halfword(0x750c4, last, 0x2b),
        halfword(0x75156, last, 0x2b),
        halfword(0x74650, 0x80 | (capacity as u8 * 2), 0xb0),
        halfword(0x74abe, capacity as u8 * 2, 0xb0),
        halfword(0x7466e, last, 0x30),
        halfword(0x7468a, last, 0x23),
        halfword(0x74a4c, last, 0x23),
        // Read the scroll position from its original offset.
        halfword(0x73902, ((0x73c18 - 0x73904) / 4) as u8, 0x48),
    ]);
    for offset in [
        0x74726, 0x747b2, 0x7483e, 0x748d6, 0x74962, 0x749ea, 0x74a8c, 0x74aba,
    ] {
        segments.push(halfword(offset, last, 0x2b));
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
            let relocated = if field == 0x09be { PARTY_LIST } else { field + row_delta };
            segments.push(word(offset, relocated));
        }
    }
    for (offset, register) in [(0x738ee, 4), (0x73f58, 1), (0x74238, 3), (0x8a968, 1)] {
        segments.push(halfword(offset, (flags >> 8) as u8, 0x20 | register));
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
    selected.ldr_word(5, 0x09f4 + row_delta);
    selected.add3(0, 0, 5);
    selected.ldrh(0, 0, 0);
    selected.jump(1, 0x0807_54a4);
    redirect(segments, extension, 0x7549c, 1, selected)
}

/// Display the selected position, live roster size and expanded capacity.
/// This UI patch is separate from the required cartridge layout patches.
pub fn build_party_counter(
    rom_sha256: &str, capacity: u32, extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    if rom_sha256 != crate::ffta_rom::EUROPE_SHA256 || ![CLAN_CAPACITY, clan_save_assets::NEXT_CLAN_CAPACITY].contains(&capacity) {
        return Err("Party count requires an expanded European clan".into());
    }
    let mut counter = Asm::default();
    counter.ldr(2, 4, 0);
    counter.ldr_word(0, 0x095c);
    counter.add3(0, 2, 0);
    counter.ldrb(0, 0, 0);
    counter.ldr_word(1, capacity << 8);
    counter.add3(0, 0, 1);
    // The highlighted row uses the zero-based ordered-list index at +0986.
    counter.ldr_word(1, 0x0986);
    counter.add3(1, 2, 1);
    counter.ldrb(1, 1, 0);
    counter.lsl(1, 1, 16);
    counter.add3(0, 0, 1);
    counter.ldr_word(1, crate::ffta_party::COUNTER_REQUEST);
    counter.str(0, 1, 0);
    // Replay the displaced scroll-position lookup.
    counter.ldr_word(1, 0x097a);
    counter.add3(0, 2, 1);
    counter.mov(3, 0);
    counter.jump(1, 0x0807_3bcc);
    let mut segments = Vec::new();
    redirect(&mut segments, extension, 0x73bc4, 1, counter)?;
    Ok(segments)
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
    build_fifty_save_with_discovery(rom_sha256, extension, false)
}

fn build_fifty_save_with_discovery(
    rom_sha256: &str,
    extension: &mut Extension,
    race: bool,
) -> Result<Vec<Segment>, String> {
    let mut segments = build_fifty_admission(rom_sha256)?;
    segments.extend(super::clan_fifty_hooks::build(extension, race)?);
    let capacity = clan_save_assets::NEXT_CLAN_CAPACITY as u8;
    extend_shared_readers(&mut segments, extension, capacity)?;
    extend_dispatch_results(&mut segments, capacity - 1);
    extend_fifty_confirmed_readers(&mut segments, extension, capacity)?;
    extend_fifty_battle_readers(&mut segments, extension)?;
    extend_fifty_deployment(&mut segments, extension)?;
    Ok(segments)
}

fn extend_fifty_deployment(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
) -> Result<(), String> {
    const CONTEXT_BYTES: u32 = 0x2ac;
    const LIST_FIELD: u16 = 12;
    const COUNT_FIELD: u32 = 0x260;
    const ALLOCATION_BYTES: u32 = CONTEXT_BYTES + (NEXT_CLAN_CAPACITY + 12) * 4;

    segments.extend([
        halfword(0xbb99a, (ALLOCATION_BYTES / 4) as u8, 0x24),
        halfword(0xbba26, 0, 0x20), // Sorting starts at the first new entry.
    ]);

    let mut initialize = Asm::default();
    let empty = initialize.label();
    initialize.ldr_word(0, CONTEXT_BYTES);
    initialize.add3(0, 7, 0);
    initialize.str(0, 7, LIST_FIELD);
    initialize.mov(4, 0);
    initialize.mov_hi(0, 8);
    initialize.cmp(0, 0);
    initialize.b_if(cond::LE, empty);
    initialize.jump(3, 0x080b_b9bc);
    initialize.at(empty);
    initialize.jump(3, 0x080b_b9f4);
    redirect(segments, extension, 0xbb9b4, 3, initialize)?;

    // The inline array ended at +0x9c. Replace calculations of its base
    // with a pointer load, including the path that derived it from +0xb0.
    for (offset, register, context) in [
        (0xbb9de, 0, 7),
        (0xbc28c, 1, 6),
        (0xbc4d6, 1, 6),
        (0xbc5b8, 0, 6),
        (0xbc5d0, 0, 6),
        (0xbce2a, 0, 6),
        (0xbd034, 0, 6),
        (0xbd880, 1, 6),
        (0xbdd88, 7, 6),
        (0xbddaa, 0, 6),
        (0xbdf90, 1, 7),
    ] {
        segments.push(halfword(offset, 0xc0 | context << 3 | register, 0x68));
        segments.push(halfword(offset + 2, 0xc0, 0x46)); // nop
    }
    segments.push(halfword(0xbcd08, 0xf1, 0x68)); // ldr r1, [r6, #12]

    let mut sort = Asm::default();
    sort.ldr(3, 7, LIST_FIELD);
    sort.add3(3, 3, 1);
    sort.copy(5, 3);
    sort.ldr_word(0, ROSTER_ALIAS);
    sort.mov_hi(9, 0);
    sort.jump(0, 0x080b_ba4c);
    redirect(segments, extension, 0xbba44, 3, sort)?;

    // Sorting compares expanded alias pointers. Once that comparison is
    // done, publish stock pointers in the representation the battle objects
    // use, while leaving overflow pointers in the workspace.
    let mut publish = Asm::default();
    let scan = publish.label();
    let next = publish.label();
    let done = publish.label();
    publish.ldr(2, 7, LIST_FIELD);
    publish.ldr_word(1, COUNT_FIELD);
    publish.add3(1, 1, 7);
    publish.ldrb(4, 1, 0);
    publish.cmp(4, 0);
    publish.b_if(cond::EQ, done);
    publish.ldr_word(5, ROSTER_ALIAS);
    publish.ldr_word(6, clan_save_assets::OVERFLOW);
    publish.at(scan);
    publish.ldr(0, 2, 0);
    publish.cmp_reg(0, 5);
    publish.b_if(cond::CC, next);
    publish.cmp_reg(0, 6);
    publish.b_if(cond::CS, next);
    publish.ldr_word(1, ROSTER_ALIAS - CLAN_UNITS);
    publish.sub3(0, 0, 1);
    publish.str(0, 2, 0);
    publish.at(next);
    publish.add(2, 4);
    publish.sub(4, 1);
    publish.b_if(cond::NE, scan);
    publish.at(done);
    // Replay the first original widget pointer initialization.
    publish.ldr_word(1, 0x17c);
    publish.add3(1, 1, 7);
    publish.ldr_word(0, 0x0839_5060);
    publish.str(0, 1, 0);
    publish.jump(3, 0x080b_baa8);
    redirect(segments, extension, 0xbbaa0, 3, publish)
}

fn extend_fifty_battle_readers(
    segments: &mut Vec<Segment>,
    extension: &mut Extension,
) -> Result<(), String> {
    use crate::ffta_units::OTHER_UNITS;
    use clan_save_assets::{GAME, OVERFLOW};

    // The setup reset clears a battle flag on live clan and guest records.
    // Extend only the clan loop and keep the original guest bank address.
    segments.extend([
        word(0x9a3c8, ROSTER_ALIAS),
        word(0x9a3cc, OTHER_UNITS.wrapping_sub(ROSTER_ALIAS)),
        halfword(0x9a35e, (NEXT_CLAN_CAPACITY - 1) as u8, 0x24),
        halfword(0x1261d4, (NEXT_CLAN_CAPACITY - 1) as u8, 0x2d),
        halfword(0x127a8e, (NEXT_CLAN_CAPACITY - 1) as u8, 0x24),
        // Mark deployed members for the mission's AP award and reset the
        // per-member counters using the same loop over the expanded clan.
        word(0x128af0, ROSTER_ALIAS),
        halfword(0x128a92, (NEXT_CLAN_CAPACITY - 1) as u8, 0x26),
        // The script clears flagged members, then counts matching survivors.
        // The result flag and the outer 24-entry result list stay in stock RAM.
        word(0x129450, ROSTER_ALIAS),
        word(0x129454, 0x0200_3c24u32.wrapping_sub(ROSTER_ALIAS)),
        halfword(0x1293f8, (NEXT_CLAN_CAPACITY - 1) as u8, 0x25),
        word(0x2f0d4, ROSTER_ALIAS),
        halfword(0x2f04e, (NEXT_CLAN_CAPACITY - 1) as u8, 0x25),
    ]);

    // The restoration scan takes a game buffer and hands each eligible unit
    // pointer to the battle object builder. Preserve those pointer identities
    // for stock and guest units. After the live stock pass reaches the item
    // bag, run the same loop over the overflow before visiting the guest bank.
    let mut restore = Asm::default();
    let guests = restore.label();
    restore.mov_hi(0, 8);
    restore.ldr_word(1, GAME);
    restore.cmp_reg(0, 1);
    restore.b_if(cond::NE, guests);
    restore.ldr_word(1, CLAN_UNITS + CLAN_SLOTS * SLOT_STRIDE);
    restore.cmp_reg(5, 1);
    restore.b_if(cond::NE, guests);
    restore.ldr_word(5, OVERFLOW);
    restore.copy(6, 5);
    restore.add(6, 4);
    // The special-unit byte at stock game base + 0x178 is unit + 0xf8.
    restore.copy(7, 5);
    restore.add(7, 0xf8);
    restore.mov(2, (NEXT_CLAN_CAPACITY - CLAN_SLOTS - 1) as u8);
    restore.mov_hi(9, 2);
    restore.jump(3, 0x0809_ca1a);
    restore.at(guests);
    restore.copy(6, 0);
    restore.ldr_word(5, OTHER_UNITS - GAME);
    restore.add3(6, 6, 5);
    restore.copy(7, 6);
    restore.add(7, 0xf8);
    restore.add(6, 4);
    restore.jump(3, 0x0809_ca84);
    redirect(segments, extension, 0x9ca7c, 3, restore)?;

    // The script marks only the record selected by its pointer. Its pending
    // flag is a field write, so stock pointers can be compared through the alias.
    let mut mark = Asm::default();
    mark.mov_hi(2, 8);
    alias_stock_pointer(&mut mark, 2, 0);
    mark.mov_hi(8, 2);
    mark.ldr_word(2, ROSTER_ALIAS);
    mark.mov(5, 0);
    mark.jump(0, 0x0812_61d8);
    redirect(segments, extension, 0x1261c0, 0, mark)?;

    let mut clear = Asm::default();
    clear.ldr_word(2, ROSTER_ALIAS);
    clear.mov(6, 0x80);
    clear.lsl(6, 6, 3);
    clear.ldr_word(5, 0xfbff);
    clear.jump(0, 0x0812_7a8c);
    redirect(segments, extension, 0x127a84, 0, clear)?;

    // The spawn path passes pointers to the battle-object list. Keep the
    // stock pointer representation for the first 24, then scan the overflow.
    let mut spawn = Asm::default();
    let scan = spawn.label();
    let found = spawn.label();
    let overflow = spawn.label();
    spawn.ldr_word(2, CLAN_UNITS);
    spawn.mov(3, 0);
    spawn.mov(6, 178);
    spawn.mov(4, 0x80);
    spawn.lsl(4, 4, 3);
    spawn.at(scan);
    spawn.ldrh(1, 2, 0x28);
    spawn.tst(1, 4);
    spawn.b_if(cond::NE, found);
    spawn.add(3, 1);
    spawn.cmp(3, CLAN_SLOTS as u8);
    spawn.b_if(cond::EQ, overflow);
    spawn.cmp(3, NEXT_CLAN_CAPACITY as u8);
    let missing = spawn.label();
    spawn.b_if(cond::EQ, missing);
    spawn.ldr_word(0, SLOT_STRIDE);
    spawn.add3(2, 2, 0);
    spawn.b(scan);
    spawn.at(overflow);
    spawn.ldr_word(2, OVERFLOW);
    spawn.b(scan);
    spawn.at(found);
    spawn.jump(0, 0x0812_7ef0);
    spawn.at(missing);
    spawn.jump(0, 0x0812_7f04);
    redirect(segments, extension, 0x127eb4, 0, spawn)
}

/// Add Party navigation and rendering to the experimental EUR roster.
#[doc(hidden)]
pub fn build_fifty_party(
    rom_sha256: &str,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    build_fifty_party_with_discovery(rom_sha256, extension, false)
}

pub fn build_fifty_party_with_discovery(
    rom_sha256: &str,
    extension: &mut Extension,
    race: bool,
) -> Result<Vec<Segment>, String> {
    let mut segments = build_fifty_save_with_discovery(rom_sha256, extension, race)?;
    extend_party_layout(
        &mut segments, extension, clan_save_assets::NEXT_CLAN_CAPACITY, PARTY_ROWS_50, PARTY_FLAGS_50,
    )?;
    extend_fifty_party_icons(&mut segments, extension)?;
    extend_fifty_party_sprites(&mut segments, extension)?;

    // Story recruit offers each reject a character already in the live clan.
    for (literal, bound) in [
        (0xd6090, 0xd604e), (0xd6124, 0xd60d4), (0xd61b4, 0xd616a),
        (0xd6248, 0xd61f2), (0xd62d0, 0xd628e),
    ] {
        segments.push(word(literal, ALIAS_BASE));
        segments.push(halfword(bound, (NEXT_CLAN_CAPACITY - 1) as u8, 0x29));
    }

    // Rebase the occupancy cursor while keeping r5 on the original game
    // state, where the script saved the destination returned by FindEmpty.
    let mut count = Asm::default();
    count.ldr_word(2, ROSTER_ALIAS + 4);
    count.ldr_word(4, SLOT_STRIDE);
    count.mov(1, (NEXT_CLAN_CAPACITY - 1) as u8);
    count.jump(0, 0x0808_3242);
    redirect(&mut segments, extension, 0x83238, 2, count)?;
    segments.push(halfword(0x83252, (NEXT_CLAN_CAPACITY - 1) as u8, 0x2b));

    // Keep the original guest bank and retry path. Only the clan search uses
    // the expanded address range.
    let mut scan = Asm::default();
    let next = scan.label();
    let found = scan.label();
    scan.ldr_word(1, ROSTER_ALIAS);
    scan.ldr_word(4, SLOT_STRIDE);
    scan.mov(2, 0);
    scan.at(next);
    scan.ldr(0, 1, 0);
    scan.cmp_reg(0, 3);
    scan.b_if(cond::EQ, found);
    scan.add3(1, 1, 4);
    scan.add(2, 1);
    scan.cmp(2, NEXT_CLAN_CAPACITY as u8);
    scan.b_if(cond::NE, next);
    scan.jump(0, 0x080c_d7dc);
    scan.at(found);
    scan.jump(0, 0x080c_d778);
    redirect(&mut segments, extension, 0xcd7b8, 0, scan)?;

    // This result branch compares the roster's mission IDs and saves the
    // selected index. A missing match must never become a unit pointer.
    let mut mission = Asm::default();
    let next = mission.label();
    let found = mission.label();
    mission.ldr_word(1, ROSTER_ALIAS + 0x16);
    mission.mov(3, 0);
    mission.at(next);
    mission.ldrh(0, 1, 0);
    mission.ldrh(7, 4, 0);
    mission.cmp_reg(0, 7);
    mission.b_if(cond::EQ, found);
    mission.add(1, 255);
    mission.add(1, (SLOT_STRIDE - 255) as u8);
    mission.add(3, 1);
    mission.cmp(3, NEXT_CLAN_CAPACITY as u8);
    mission.b_if(cond::NE, next);
    mission.ldr_word(4, 0x0300_2810);
    mission.ldr(4, 4, 0);
    mission.jump(0, 0x0804_917c);
    mission.at(found);
    mission.code(0x8013); // strh r3, [r2]
    mission.jump(0, 0x0804_9146);
    redirect(&mut segments, extension, 0x49118, 1, mission)?;
    for offset in [0x49828, 0x49a8c] {
        segments.push(word(offset, ROSTER_ALIAS.wrapping_sub(0x0200_20d0)));
    }
    Ok(segments)
}

/// Build the verified EUR roster and save changes for an isolated workspace.
/// The remaining live menu and battle consumers must be covered before use
/// in a playable mod.
pub fn build(rom_sha256: &str, extension: &mut Extension) -> Result<Vec<Segment>, String> {
    build_twenty_seven(rom_sha256, extension, false)
}

pub fn build_paged_twenty_seven(rom_sha256: &str, extension: &mut Extension) -> Result<Vec<Segment>, String> {
    build_twenty_seven(rom_sha256, extension, true)
}

fn build_twenty_seven(rom_sha256: &str, extension: &mut Extension, paged: bool) -> Result<Vec<Segment>, String> {
    let mut segments = if paged {
        if rom_sha256 != crate::ffta_rom::EUROPE_SHA256 {
            return Err("The paged clan roster requires the exact European ROM".into());
        }
        super::clan_fifty_hooks::build_layout(extension, clan_save_assets::EXTRA_BYTES)?
    } else {
        clan_save_assets::build(rom_sha256, extension)?
    };
    extend_admission(&mut segments, CLAN_CAPACITY as u8);

    extend_shared_readers(&mut segments, extension, CLAN_CAPACITY as u8)?;
    extend_party_layout(&mut segments, extension, CLAN_CAPACITY, PARTY_ROWS_27, PARTY_FLAGS_27)?;
    extend_party_icons(&mut segments, extension)?;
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
