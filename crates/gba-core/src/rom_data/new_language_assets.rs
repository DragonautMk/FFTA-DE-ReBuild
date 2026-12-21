//! Languages that a mod adds after the five of the game. The saved language byte `02001F6E` stays 0 to 4: it is the
//! base of a new language, whose pictures, layouts and untranslated text the game shows. The byte after it, which the
//! original never uses, is the new language: 0 for none, 1 for the first one. Only the text selectors look at it.
//! Format: docs/asset_pack.md.
use super::text_catalogs::{ARCHIVE_READERS, POINTER_READERS};
use crate::asset_pack::{Extension, Segment};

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

#[cfg(test)]
#[path = "new_language_assets_tests.rs"]
mod tests;
