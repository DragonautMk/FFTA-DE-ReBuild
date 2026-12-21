//! Languages that a mod adds after the five of the game. The saved language byte `02001F6E` stays 0 to 4: it is the
//! base of a new language, whose pictures, layouts and untranslated text the game shows. The byte after it, which the
//! original never uses, is the new language: 0 for none, 1 for the first one. Only the text selectors look at it.
//! Format: docs/asset_pack.md.
use super::text_catalogs::{ARCHIVE_READERS, POINTER_READERS};
use super::palette_assets::rgb;
use super::portrait_assets::Image;
use super::sprite_assets::numbers;
use crate::asset_pack::{Extension, Segment};
use serde::Deserialize;

/// The schema of `text/<code>/language.json`.
pub const SCHEMA: &str = "ffta-language-1";

/// `text/<code>/language.json`: a language that a mod adds.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageFile {
    pub schema: String,
    /// Its name, in that language, for the chooser.
    pub name: String,
    /// The language of the game that it starts from.
    pub like: String,
}

/// Where a new language is in `text_assets::Edits`: the first one after the five of the game.
pub const FIRST_NEW: usize = 5;
/// The saved byte with the new language.
pub const LANGUAGE_BYTE: u32 = 0x0200_1f6f;
const BASE_BYTE: u32 = 0x0200_1f6e;
/// 08009AB0 gives the root of the dialogue of the language, without arguments, like the archive readers.
pub const DIALOGUE_READER: u32 = 0x0800_9ab0;
const GUEST_ROM: u32 = 0x0800_0000;
/// Readers start with `push {lr}` and four halfwords that load `02000000` and `0x1F6E`; the jump of a pack takes eight
/// bytes, and the routine goes back after them, where the original reads the byte.
const BACK: u32 = 8;

/// A language that a mod adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewLanguage {
    /// Its code, the folder of its text.
    pub code: String,
    /// Its name, in that language.
    pub name: String,
    /// The language of the game that it starts from, 0 to 4.
    pub like: usize,
}

/// The tables that a new language has of its own, as ROM offsets; the others are those of its base.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roots {
    pub strings: [Option<u32>; POINTER_READERS.len()],
    pub archives: [Option<u32>; ARCHIVE_READERS.len()],
    pub dialogue: Option<u32>,
}

/// A routine in place of each reader: with a new language that has the table, its root; otherwise the original,
/// which reads the base.
pub fn readers(languages: &[Roots], extension: &mut Extension) -> Result<Vec<Segment>, String> {
    let mut segments = Vec::new();
    let mut replace = |segments: &mut Vec<Segment>, reader: u32, routine: Vec<u8>| -> Result<(), String> {
        let at = GUEST_ROM + extension.add(segments, routine)?;
        let jump = [0x00, 0x49, 0x08, 0x47].into_iter().chain((at + 1).to_le_bytes()).collect();
        segments.push(Segment { offset: reader - GUEST_ROM, bytes: jump });
        Ok(())
    };
    for (id, &reader) in POINTER_READERS.iter().enumerate() {
        let roots: Vec<Option<u32>> = languages.iter().map(|l| l.strings[id]).collect();
        if roots.iter().any(Option::is_some) {
            replace(&mut segments, reader, pointer_reader(reader, &roots))?;
        }
    }
    let rooted = ARCHIVE_READERS.iter().enumerate().map(|(id, &reader)| (reader, languages.iter().map(|l| l.archives[id]).collect::<Vec<_>>()));
    let dialogue = (DIALOGUE_READER, languages.iter().map(|l| l.dialogue).collect());
    for (reader, roots) in rooted.chain([dialogue]) {
        if roots.iter().any(Option::is_some) {
            replace(&mut segments, reader, root_reader(reader, &roots))?;
        }
    }
    Ok(segments)
}

fn words(roots: &[Option<u32>]) -> impl Iterator<Item = u32> + '_ {
    roots.iter().map(|root| root.map_or(0, |offset| GUEST_ROM + offset))
}
fn bytes(codes: &[u16], words: impl Iterator<Item = u32>) -> Vec<u8> {
    codes.iter().flat_map(|c| c.to_le_bytes()).chain(words.flat_map(u32::to_le_bytes)).collect()
}
/// `ldr rd, [pc, #]` at `at` for the word at `word`.
fn load(rd: u16, at: usize, word: usize) -> u16 {
    0x4800 | rd << 8 | ((word - ((at + 4) & !3)) / 4) as u16
}
/// `beq` at `at` to `to`.
fn beq(at: usize, to: usize) -> u16 {
    0xd000 | ((to - at - 4) / 2) as u16
}
/// `bhi` at `at` to `to`.
fn bhi(at: usize, to: usize) -> u16 {
    0xd800 | ((to - at - 4) / 2) as u16
}
/// How many languages a byte can count.
pub const MOST: usize = 255;

/// A reader without arguments that gives the root of the language: an archive, or the dialogue. A new language that
/// the mods do not have, as a save may remember, is its base.
pub(super) fn root_reader(reader: u32, roots: &[Option<u32>]) -> Vec<u8> {
    #[rustfmt::skip]
    let codes = [
        0xb500, // push {lr}
        load(0, 0x02, 0x24), // ldr r0, =02001F6E
        0x7841, // ldrb r1, [r0, #1]: the new language
        0x2900, // cmp r1, #0
        beq(0x08, 0x20),
        0x2900 | roots.len() as u16, // cmp r1, #languages
        bhi(0x0c, 0x20),
        0x3901, // sub r1, #1
        0x0089, // lsl r1, r1, #2
        0xa206, // add r2, pc, #24: the roots
        0x5852, // ldr r2, [r2, r1]
        0x2a00, // cmp r2, #0
        beq(0x18, 0x20),
        0x1c10, // add r0, r2, #0
        0xbc02, // pop {r1}
        0x4708, // bx r1
        // The original reads the base at [r0].
        load(1, 0x20, 0x28),
        0x4708, // bx r1
    ];
    bytes(&codes, [BASE_BYTE, reader + BACK + 1].into_iter().chain(words(roots)))
}

/// A reader of a table of strings: `(n)` gives word n of the table of the language.
pub(super) fn pointer_reader(reader: u32, roots: &[Option<u32>]) -> Vec<u8> {
    #[rustfmt::skip]
    let codes = [
        0xb500, // push {lr}
        0x1c01, // add r1, r0, #0: n
        load(0, 0x04, 0x2c), // ldr r0, =02001F6F
        0x7802, // ldrb r2, [r0]
        0x2a00, // cmp r2, #0
        beq(0x0a, 0x24),
        0x2a00 | roots.len() as u16, // cmp r2, #languages
        bhi(0x0e, 0x24),
        0x3a01, // sub r2, #1
        0x0092, // lsl r2, r2, #2
        0xa309, // add r3, pc, #36: the roots
        0x589b, // ldr r3, [r3, r2]
        0x2b00, // cmp r3, #0
        beq(0x1a, 0x24),
        0x0089, // lsl r1, r1, #2
        0x5858, // ldr r0, [r3, r1]
        0xbc02, // pop {r1}
        0x4708, // bx r1
        // The original adds r2 to r0 and reads the base.
        load(0, 0x24, 0x30),
        load(2, 0x26, 0x34),
        load(3, 0x28, 0x38),
        0x4718, // bx r3
    ];
    bytes(&codes, [LANGUAGE_BYTE, 0x0200_0000, BASE_BYTE - 0x0200_0000, reader + BACK + 1].into_iter().chain(words(roots)))
}

/// The language chooser at the first start. Its function `0813FECC` runs a state each frame; state 1, from here,
/// reads the keys, draws the quill and the five groups, and on A or START stores the language.
pub const CHOOSER_STATE: u32 = 0x13_ff3c;
/// What state 1 does on A or START with the language in r5: the names of the units, the clan name, the byte.
const CHOOSER_COMMIT: u32 = 0x0813_ff4a;
/// The end of the function, giving 0: the chooser stays.
const CHOOSER_DONE: u32 = 0x0814_01a6;
/// Keys: pressed at +2, repeated at +4.
const KEYS: u32 = 0x0300_0000;
const PLAY_SOUND: u32 = 0x0814_4f04;
const DIVIDE: u32 = 0x0814_6474;
/// `08001F6C(list, x, y, 0, ..., tile at sp+0x10, palette at sp+0x18)` draws an OBJ list.
const DRAW: u32 = 0x0800_1f6c;
const QUILL: u32 = 0x083a_dfc4;
/// A 32x32 flag at tile 0, palette 2.
const FLAG: u32 = 0x083a_dfd2;
/// A name of 32x16 and 16x16 at tiles 0x50 and 0x58, palette 1 when chosen and 0 otherwise.
const NAME: u32 = 0x083a_dfda;
/// The chooser uses OBJ tiles 0 to 0x93; new languages have 16 for the flag and 12 for the name after them.
const FIRST_TILE: u16 = 0x94;
pub const LANGUAGE_TILES: usize = 28;
const OBJ_TILES: u32 = 0x0601_0000;
/// The languages that fit in the OBJ tiles, after the five.
pub const MOST_IN_CHOOSER: usize = (1024 - FIRST_TILE as usize) / LANGUAGE_TILES;
const ROWS: u8 = 5;

/// State 1 of the chooser for the five languages and `bases.len()` more, whose tiles are at `tiles`: one window of
/// five rows that follows the cursor.
pub fn chooser(bases: &[u8], tiles: u32, tile_bytes: usize) -> Result<Vec<u8>, String> {
    use super::thumb_asm::{cond, Asm};
    let total = u8::try_from(5 + bases.len()).ok().filter(|_| bases.len() <= MOST_IN_CHOOSER).ok_or("too many languages")?;
    let mut a = Asm::default();
    let [commit, down, up, up_wrapped, moved, shown, counted, top_set, row, new_row, frames, plain, copy, new_commit, go] = std::array::from_fn(|_| a.label());
    let [sound, divide, draw] = std::array::from_fn(|_| a.label());
    // r1: the chooser, r6: where its address is.
    a.ldrb(5, 1, 2);
    a.ldr_word(2, KEYS);
    a.ldrh(0, 2, 2);
    a.mov(3, 9);
    a.tst(0, 3);
    a.b_if(cond::NE, commit);
    a.ldrh(0, 2, 4);
    a.mov(3, 0x80);
    a.tst(0, 3);
    a.b_if(cond::NE, down);
    a.mov(3, 0x40);
    a.tst(0, 3);
    a.b_if(cond::NE, up);
    a.b(shown);
    a.at(down);
    a.add(5, 1);
    a.cmp(5, total);
    a.b_if(cond::CC, moved);
    a.mov(5, 0);
    a.b(moved);
    a.at(up);
    a.cmp(5, 0);
    a.b_if(cond::NE, up_wrapped);
    a.mov(5, total);
    a.at(up_wrapped);
    a.sub(5, 1);
    a.at(moved);
    a.mov(0, 0x6d);
    a.bl(sound);
    a.at(shown);
    a.ldr(1, 6, 0);
    a.strb(5, 1, 2);
    // The quill moves over 30 frames.
    a.ldrb(0, 1, 3);
    a.add(0, 1);
    a.cmp(0, 30);
    a.b_if(cond::CC, counted);
    a.mov(0, 0);
    a.at(counted);
    a.strb(0, 1, 3);
    a.mov(1, 5);
    a.bl(divide);
    a.copy(1, 0);
    a.add(1, 0x3c);
    // r4: the first row shown.
    a.mov(4, 0);
    a.cmp(5, ROWS - 1);
    a.b_if(cond::LS, top_set);
    a.copy(4, 5);
    a.sub(4, ROWS - 1);
    a.at(top_set);
    a.sub3(2, 5, 4);
    a.mov(3, 18);
    a.mul(2, 3);
    a.add(2, 0x26);
    a.mov(0, 0);
    for offset in [0, 4, 8, 12, 16, 20] {
        a.str_sp(0, offset);
    }
    a.mov(0, 3);
    a.str_sp(0, 24);
    a.ldr_word(0, QUILL);
    a.bl(draw);
    // r7: the row; r10: the tile of the name.
    a.mov(7, 0);
    a.at(row);
    a.add3(0, 4, 7);
    a.cmp(0, 5);
    a.b_if(cond::CS, new_row);
    a.lsl(2, 0, 4);
    a.lsl(3, 0, 2);
    a.copy(1, 3);
    a.lsl(3, 3, 1);
    a.add3(3, 3, 1);
    a.b(frames);
    a.at(new_row);
    a.sub(0, 5);
    a.mov(3, LANGUAGE_TILES as u8);
    a.mul(0, 3);
    a.copy(2, 0);
    a.add(2, FIRST_TILE as u8);
    a.copy(3, 2);
    // The name list starts at tile 0x50; the name of a new language is 16 tiles after its flag.
    a.sub(3, 0x50 - 16);
    a.at(frames);
    a.mov_hi(10, 3);
    a.mov(0, 0);
    for offset in [0, 4, 8, 12, 20] {
        a.str_sp(0, offset);
    }
    a.str_sp(2, 16);
    a.mov(0, 2);
    a.str_sp(0, 24);
    a.copy(2, 7);
    a.mov(3, 18);
    a.mul(2, 3);
    a.add(2, 0x1c);
    a.mov(1, 0x54);
    a.ldr_word(0, FLAG);
    a.bl(draw);
    a.mov_hi(0, 10);
    a.str_sp(0, 16);
    a.add3(0, 4, 7);
    a.mov(1, 0);
    a.cmp_reg(0, 5);
    a.b_if(cond::NE, plain);
    a.mov(1, 1);
    a.at(plain);
    a.str_sp(1, 24);
    a.copy(2, 7);
    a.mov(3, 18);
    a.mul(2, 3);
    a.add(2, 0x24);
    a.mov(1, 0x70);
    a.ldr_word(0, NAME);
    a.bl(draw);
    a.add(7, 1);
    a.cmp(7, ROWS);
    a.b_if(cond::CC, row);
    // The tiles of the new languages, each frame.
    a.ldr_word(0, OBJ_TILES + u32::from(FIRST_TILE) * 32);
    a.ldr_word(1, tiles);
    a.ldr_word(2, (tile_bytes / 4) as u32);
    a.at(copy);
    a.ldr(3, 1, 0);
    a.str(3, 0, 0);
    a.add(0, 4);
    a.add(1, 4);
    a.sub(2, 1);
    a.b_if(cond::NE, copy);
    a.jump(0, CHOOSER_DONE);
    // A or START: the new language, or 0, then the original with the base in r5.
    a.at(commit);
    a.ldr_word(0, LANGUAGE_BYTE);
    a.cmp(5, 5);
    a.b_if(cond::CS, new_commit);
    a.mov(1, 0);
    a.strb(1, 0, 0);
    a.b(go);
    a.at(new_commit);
    a.copy(1, 5);
    a.sub(1, 4);
    a.strb(1, 0, 0);
    a.sub(1, 1);
    let table = a.data(bases.to_vec());
    a.adr(2, table);
    a.ldrb_reg(5, 2, 1);
    a.at(go);
    a.jump(0, CHOOSER_COMMIT);
    // Calls to the game.
    a.at(sound);
    a.jump(3, PLAY_SOUND);
    a.at(divide);
    a.jump(3, DIVIDE);
    a.at(draw);
    a.ldr_word(3, DRAW | 1);
    a.mov_hi(12, 3);
    a.mov(3, 0);
    a.bx(12);
    a.finish()
}

/// The places that keep the language of the session while the saved data overwrites 02000000 (and with it the new
/// language at `LANGUAGE_BYTE`): each `ldrb` and `strb` of the byte, all with no offset, becomes an `ldrh` or `strh`,
/// which keeps the new language too.
/// - `0813F588` loads a save.
/// - `0813DD74`, the menu of the saves, loads one with `0813F588`, then copies the whole data with `CpuSet`
///   (twice: two kinds of save).
/// - `080097F0` starts a new game: it clears the data.
/// - `0813A6B4`, the options, changes the language when it differs from the chosen one. Read as a halfword, a new
///   language always differs; written as one, the five of the game clear it.
pub const KEEP_LANGUAGE: [(u32, u16); 10] = [
    (0x13_f5a2, 0x7800),
    (0x13_f660, 0x7001),
    (0x13_eb0e, 0x781d),
    (0x13_eb54, 0x7015),
    (0x13_ebc2, 0x7835),
    (0x13_ebf2, 0x7035),
    (0x00_97fc, 0x7831),
    (0x00_981a, 0x7032),
    (0x13_aad6, 0x7818),
    (0x13_aafe, 0x7008),
];

/// The chooser with the new languages, whose tiles come from `tiles` in their order, and saves that keep them.
pub fn add_chooser(languages: &[NewLanguage], tiles: Vec<u8>, extension: &mut Extension) -> Result<Vec<Segment>, String> {
    if languages.is_empty() {
        return Ok(Vec::new());
    }
    if languages.len() > MOST_IN_CHOOSER {
        return Err(format!("the language chooser has room for {MOST_IN_CHOOSER} new languages"));
    }
    let mut segments = Vec::new();
    let length = tiles.len();
    let at = GUEST_ROM + extension.add(&mut segments, tiles)?;
    let bases: Vec<u8> = languages.iter().map(|language| language.like as u8).collect();
    let routine = GUEST_ROM + extension.add(&mut segments, chooser(&bases, at, length)?)?;
    // ldr r0, [pc]; bx r0
    segments.push(Segment { offset: CHOOSER_STATE, bytes: [0x00, 0x48, 0x00, 0x47].into_iter().chain((routine + 1).to_le_bytes()).collect() });
    // ldrb and strb with no offset are 0x78.. and 0x70..; ldrh and strh 0x88.. and 0x80..
    for (offset, byte) in KEEP_LANGUAGE {
        segments.push(Segment { offset, bytes: (byte + 0x1000).to_le_bytes().to_vec() });
    }
    Ok(segments)
}

/// The palettes of the chooser, 4 of 16 colors: names 0 (1 when chosen), flags 2.
pub const CHOOSER_PALETTES: u32 = 0x40_fd90;
/// `text/<code>/language.png`: the flag at the top left, 32x16, in the colors of the flags of the game; the name
/// below it, 48x16, in those of the names.
pub const PICTURE_SIZE: (usize, usize) = (48, 32);

/// The 28 tiles of a language: the 32x32 flag, whose middle rows the picture gives, then the 32x16 and 16x16 parts of
/// its name.
pub fn language_tiles(picture: &Image, palettes: &[[u16; 16]; 4]) -> Result<Vec<u8>, Vec<String>> {
    let (width, height) = PICTURE_SIZE;
    if (picture.width, picture.height) != (width, height) || picture.pixels.len() != width * height {
        return Err(vec![format!("the picture must be {width}x{height}, not {}x{}", picture.width, picture.height)]);
    }
    let pixel = |x: usize, y: usize| picture.pixels[y * width + x];
    let mut errors = Vec::new();
    if let Some(at) = (0..16 * width).find(|&i| i % width >= 32 && pixel(i % width, i / width) != 0) {
        errors.push(format!("pixel at {},{} is beside the flag; keep it empty", at % width, at / width));
    }
    // Color numbers in a palette: 0 stays empty.
    let part = |x0: usize, y0: usize, w: usize, palette: usize| -> Result<Vec<u8>, String> {
        let table: Vec<[u8; 3]> = palettes[palette].iter().map(|&word| rgb(word)).collect();
        let image = Image {
            width: w,
            height: 16,
            colors: picture.colors.clone(),
            pixels: (0..w * 16).map(|i| pixel(x0 + i % w, y0 + i / w)).collect(),
        };
        numbers(&table, &image, &vec![0; w * 16])
    };
    let mut tiles = vec![0u8; LANGUAGE_TILES * 32];
    let mut put = |tile: usize, x: usize, y: usize, value: u8| {
        let at = tile * 32 + y * 4 + x / 2;
        tiles[at] |= if x % 2 == 0 { value } else { value << 4 };
    };
    match part(0, 0, 32, 2) {
        // Rows 8 to 23 of the 32x32 flag: tiles 4 to 11.
        Ok(values) => values.iter().enumerate().for_each(|(i, &v)| {
            let (x, y) = (i % 32, i / 32 + 8);
            put((y / 8) * 4 + x / 8, x % 8, y % 8, v);
        }),
        Err(error) => errors.push(format!("the flag: {error}")),
    }
    match part(0, 16, 48, 0) {
        Ok(values) => values.iter().enumerate().for_each(|(i, &v)| {
            let (x, y) = (i % 48, i / 48);
            let tile = if x < 32 { (y / 8) * 4 + x / 8 } else { 8 + (y / 8) * 2 + (x - 32) / 8 };
            put(16 + tile, x % 8, y % 8, v);
        }),
        Err(error) => errors.push(format!("the name: {error}")),
    }
    if errors.is_empty() { Ok(tiles) } else { Err(errors) }
}

#[cfg(test)]
#[path = "new_language_assets_tests.rs"]
mod tests;
