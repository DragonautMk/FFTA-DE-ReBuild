//! Editable game font: sheets with the pictures of the letters, and their widths and
//! characters. Format: docs/asset_pack.md.
use super::fonts::{FontBank, GLYPH_COUNT};
use super::portrait_assets::Image;
use super::sprite_assets::numbers;
use super::text_assets::{self, Letters};
use super::text_short::{Glyph, GLYPH_BYTES};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::{btree_map::Entry, BTreeMap};

pub const SCHEMA: &str = "ffta-font-1";
/// Letters on each side of a sheet, so that the digits of `{g123}` are sheet, row and column.
const SIDE: usize = 16;
const PER_SHEET: usize = SIDE * SIDE;
pub const SHEETS: usize = GLYPH_COUNT.div_ceil(PER_SHEET);
/// Side of the square of a letter, in pixels; also the greatest width.
pub const CELL: usize = 16;
/// Nothing, outline, shadow and letter. Each screen has its own colors for them.
const COLORS: [[u8; 3]; 4] = [[0; 3], [248, 248, 248], [160, 160, 160], [32, 32, 32]];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Letter {
    /// How text files write it: a character, or a token such as `{g12c}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Pixels from its left side to the next letter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u8>,
}
pub type LetterEdits = BTreeMap<usize, Letter>;
pub type Sheets = BTreeMap<usize, Image>;

pub fn sheet_name(sheet: usize) -> String {
    format!("graphics/font/{sheet:04}.png")
}

/// Sheet position of each pixel of a letter, whose four tiles go column by column.
fn places(id: usize) -> impl Iterator<Item = usize> {
    let (row, column) = (id / SIDE % SIDE, id % SIDE);
    (0..CELL * CELL).map(move |i| {
        let (tile, x, y) = (i / 64, i % 8, i / 8 % 8);
        (row * CELL + tile % 2 * 8 + y) * SIDE * CELL + column * CELL + tile / 2 * 8 + x
    })
}

pub struct Font {
    glyphs: Vec<Glyph>,
}
impl Font {
    pub fn new(bank: FontBank) -> Result<Self, String> {
        bank.validate()?;
        let colors = |word: &u32| (0..8).all(|i| (word >> (i * 4) & 15) < COLORS.len() as u32);
        match bank.glyphs.iter().all(|glyph| glyph.tile_words.iter().all(colors)) {
            true => Ok(Self { glyphs: bank.glyphs }),
            false => Err("unexpected colors in the font of the dataset".into()),
        }
    }

    pub fn export_sheet(&self, sheet: usize) -> Option<Image> {
        let side = SIDE * CELL;
        let mut pixels = vec![0; side * side];
        for (id, glyph) in self.glyphs.iter().enumerate().skip(sheet * PER_SHEET).take(PER_SHEET) {
            let bytes = glyph.source_bytes();
            for (i, at) in places(id).enumerate() {
                pixels[at] = bytes[i / 2] >> (i % 2 * 4) & 15;
            }
        }
        (sheet < SHEETS).then(|| Image { width: side, height: side, colors: COLORS.into(), pixels })
    }

    /// Width of each glyph once the edits are made, in the order of the glyph numbers.
    pub fn widths(&self, letters: &LetterEdits) -> BTreeMap<u16, usize> {
        let width = |(id, glyph): (usize, &Glyph)| (glyph.index, letters.get(&id).and_then(|l| l.width).unwrap_or(glyph.width).into());
        self.glyphs.iter().enumerate().map(width).collect()
    }

    pub fn export_letters(&self) -> LetterEdits {
        let letter = |glyph: &Glyph| Letter { text: Some(text_assets::letter(glyph.index)), width: Some(glyph.width) };
        self.glyphs.iter().map(letter).enumerate().collect()
    }

    /// The characters that the edits give to letters without one.
    pub fn characters(&self, letters: &LetterEdits) -> Result<Letters, Vec<String>> {
        let (mut found, mut errors) = (Letters::new(), Vec::new());
        for (&id, letter) in letters {
            let (Some(text), Some(glyph)) = (&letter.text, self.glyphs.get(id)) else { continue };
            let original = text_assets::letter(glyph.index);
            if *text == original {
                continue;
            }
            let mut characters = text.chars();
            let error = match (characters.next(), characters.next()) {
                _ if !original.starts_with('{') => format!("text files already write it {original:?}"),
                (Some(c), None) if !c.is_whitespace() && !c.is_control() && !"{}".contains(c) => match found.entry(c) {
                    _ if text_assets::glyph_index(c).is_some() => format!("{c:?} is already a letter of the font"),
                    Entry::Occupied(other) => format!("{c:?} is also the text of letter {:04}", other.get()),
                    Entry::Vacant(free) => {
                        free.insert(glyph.index);
                        continue;
                    }
                },
                _ => format!("the text must be one character, or {original} for none"),
            };
            errors.push(format!("data/font.json letter {id:04}: {error}"));
        }
        if errors.is_empty() { Ok(found) } else { Err(errors) }
    }

    pub fn build(&self, sheets: &Sheets, letters: &LetterEdits) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        for (&id, letter) in letters {
            let place = format!("data/font.json letter {id:04}");
            match (self.glyphs.get(id), letter.width) {
                (None, _) => errors.push(format!("{place}: they go from 0000 to {:04}", GLYPH_COUNT - 1)),
                (Some(_), Some(width)) if !(1..=CELL).contains(&usize::from(width)) => {
                    errors.push(format!("{place}: width {width} must be from 1 to {CELL}"));
                }
                (Some(glyph), Some(width)) if width != glyph.width => {
                    segments.push(Segment { offset: glyph.width_offset(), bytes: vec![width] });
                }
                _ => {}
            }
        }
        for (&sheet, image) in sheets {
            if let Err(error) = self.build_sheet(sheet, image, &mut segments) {
                errors.push(format!("{}: {error}", sheet_name(sheet)));
            }
        }
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }

    fn build_sheet(&self, sheet: usize, image: &Image, segments: &mut Vec<Segment>) -> Result<(), String> {
        let Some(original) = self.export_sheet(sheet) else {
            return Err(format!("they go from 0000 to {:04}", SHEETS - 1));
        };
        if (image.width, image.height) != (original.width, original.height) || image.pixels.len() != original.pixels.len() {
            let (width, height) = (original.width, original.height);
            return Err(format!("the sheet must be {width}x{height}, not {}x{}", image.width, image.height));
        }
        let pixels = numbers(&COLORS, image, &original.pixels)?;
        let first = sheet * PER_SHEET;
        for id in first..first + PER_SHEET {
            let mut bytes = vec![0; GLYPH_BYTES];
            for (i, at) in places(id).enumerate() {
                bytes[i / 2] |= pixels[at] << (i % 2 * 4);
            }
            match self.glyphs.get(id) {
                Some(glyph) if bytes != glyph.source_bytes() => segments.push(Segment { offset: glyph.source_offset(), bytes }),
                None if bytes.iter().any(|byte| *byte != 0) => {
                    return Err(format!("something is drawn after the last letter, {:04}", GLYPH_COUNT - 1));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rom_data::text_short::{GLYPH_ROOT, WIDTH_ROOT};

    fn font() -> Font {
        let mut bank = vec![0; GLYPH_COUNT * GLYPH_BYTES];
        // Letter 0x112: body in the first pixel, shadow at the top of the second column of tiles.
        (bank[0x112 * 128], bank[0x112 * 128 + 64]) = (3, 2);
        Font::new(FontBank::decode(&bank, &[8; GLYPH_COUNT]).unwrap()).unwrap()
    }
    fn letter(text: &str, width: u8) -> Letter {
        Letter { text: Some(text.into()), width: Some(width) }
    }

    #[test]
    fn originals_build_nothing_and_edits_stay_in_place() {
        let font = font();
        let mut sheets: Sheets = (0..SHEETS).map(|sheet| (sheet, font.export_sheet(sheet).unwrap())).collect();
        assert_eq!((SHEETS, font.export_sheet(SHEETS)), (13, None));
        let letters = font.export_letters();
        assert_eq!((&letters[&0xb0], &letters[&0x123]), (&letter("A", 8), &letter("{g123}", 8)));
        assert_eq!(font.build(&sheets, &letters), Ok(vec![]));
        assert_eq!(font.characters(&letters), Ok(Letters::new()));

        let sheet = sheets.get_mut(&1).unwrap();
        let corner = 16 * 256 + 2 * 16;
        assert_eq!((sheet.pixels[corner], sheet.pixels[corner + 8]), (3, 2));
        // Bottom left tile, second pixel.
        sheet.pixels[corner + 8 * 256 + 1] = 1;
        let segments = font.build(&sheets, &LetterEdits::from([(0x112, letter("△", 5))])).unwrap();
        assert_eq!(segments[0], Segment { offset: WIDTH_ROOT + 0x112, bytes: vec![5] });
        assert_eq!((segments.len(), segments[1].offset), (2, GLYPH_ROOT + 0x112 * 128));
        assert_eq!((segments[1].bytes[0], segments[1].bytes[32], segments[1].bytes[64]), (3, 0x10, 2));
    }

    #[test]
    fn a_free_letter_takes_a_new_character() {
        let font = font();
        let edits = LetterEdits::from([(0x123, letter("Ж", 9)), (0x124, letter("{g124}", 8))]);
        assert_eq!(font.characters(&edits), Ok(Letters::from([('Ж', 0x123)])));
        let edits = [(0xb0, "Ж"), (0x123, "A"), (0x124, "ab"), (0x125, "ы"), (0x126, "ы"), (0x127, " ")];
        let errors = font.characters(&edits.map(|(id, text)| (id, letter(text, 8))).into()).unwrap_err().join("\n");
        for expected in [
            "letter 0176: text files already write it \"A\"",
            "letter 0291: 'A' is already a letter",
            "letter 0292: the text must be one character, or {g124} for none",
            "letter 0294: 'ы' is also the text of letter 0293",
            "letter 0295: the text must be",
        ] {
            assert!(errors.contains(expected), "{expected} not in:\n{errors}");
        }
    }

    #[test]
    fn mistakes_name_their_file() {
        let font = font();
        let mut last = font.export_sheet(12).unwrap();
        *last.pixels.last_mut().unwrap() = 1;
        let mut colors = font.export_sheet(1).unwrap();
        colors.colors[3] = [255, 0, 0];
        let small = Image { width: 8, height: 8, colors: COLORS.into(), pixels: vec![0; 64] };
        let sheets = Sheets::from([(0, small), (1, colors), (12, last.clone()), (13, last)]);
        let errors = font.build(&sheets, &LetterEdits::from([(1, letter("¿", 17)), (3175, letter("x", 1))])).unwrap_err().join("\n");
        for expected in [
            "letter 0001: width 17",
            "letter 3175: they go from",
            "0000.png: the sheet must be 256x256, not 8x8",
            "0001.png: 1 color(s)",
            "0012.png: something is drawn after the last letter, 3174",
            "0013.png: they go from 0000 to 0012",
        ] {
            assert!(errors.contains(expected), "{expected} not in:\n{errors}");
        }
    }
}
