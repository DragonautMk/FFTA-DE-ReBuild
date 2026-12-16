//! Editable palettes of units and interface: readable colors, and compilation of edits into asset-pack
//! segments. Format and rules: docs/asset_pack.md.
use super::color_mode_palettes::{Book, ColorModePalettes};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-palettes-1";
/// Color 0 of a sprite palette is never drawn.
const TRANSPARENT: &str = "transparent";
const COLORS: usize = 16;

/// Sixteen colors for each value of the game's Color Mode option. An edit may give any of
/// them; `all` stands for the modes that are absent.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lcd_a: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lcd_b: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tv: Option<Vec<String>>,
}
pub type Palettes = BTreeMap<String, Palette>;

impl Palette {
    /// The modes that an edit changes: number, label for messages, colors.
    pub(super) fn modes(&self) -> impl Iterator<Item = (usize, &'static str, &Vec<String>)> {
        [("lcd_a", &self.lcd_a), ("lcd_b", &self.lcd_b), ("tv", &self.tv)]
            .into_iter()
            .enumerate()
            .filter_map(|(mode, (label, colors))| match colors {
                Some(colors) => Some((mode, label, colors)),
                None => self.all.as_ref().map(|colors| (mode, "all", colors)),
            })
    }
}

struct Row {
    name: &'static str,
    book: Book,
    row: u32,
    /// Whether other screens carry this palette in `COPIES`.
    copied: bool,
    /// The same palette inside those of whole screens, with the modes that its own colors
    /// serve: the game reads the windows of LCD B where it reads those of LCD A.
    copies: [&'static [u32]; 3],
    one_lcd: bool,
}
const fn unit(name: &'static str, row: u32, copied: bool) -> Row {
    Row { name, book: Book::UnitBase, row, copied, copies: NONE, one_lcd: false }
}
const fn special(name: &'static str, row: u32) -> Row {
    Row { name, book: Book::SpecialUnit, row, copied: false, copies: NONE, one_lcd: false }
}
/// Colors of windows and messages. The copies of both LCD modes follow `lcd_a`.
const fn window(name: &'static str, row: u32, copies: [&'static [u32]; 3]) -> Row {
    Row { name, book: Book::CompanionBase, row, copied: false, copies, one_lcd: true }
}
const fn battle(name: &'static str, row: u32) -> Row {
    Row { name, book: Book::Supplemental, row, copied: false, copies: NONE, one_lcd: false }
}
const NONE: [&[u32]; 3] = [&[]; 3];
/// Copies of the blue, red and green palettes, in that order, inside the palettes of whole
/// screens: for LCD A, LCD B and TV. The party list and the unit screens load these.
const COPIES: [&[u32]; 3] = [
    &[0x40f630, 0xb4bf20, 0xb4bf80, 0xb53948, 0xb539a8],
    &[0xb4c720, 0xb4c780, 0xb54148, 0xb541a8],
    &[0x4101b0, 0xb4c320, 0xb4c380, 0xb53d48, 0xb53da8],
];
/// Dark versions of the same three palettes, for the units not selected in the party list.
const DIMMED: [u32; 3] = [0xb4bfe0, 0xb4c7e0, 0xb4c3e0];

/// The original dark colors are about half as bright, and 40% for TV.
fn dim(word: u16, mode: u8) -> u16 {
    let scale = |shift: u32| {
        let channel = word >> shift & 31;
        (if mode == 2 { channel * 2 / 5 } else { channel / 2 }) << shift
    };
    scale(0) | scale(5) | scale(10)
}

/// The other unit rows are empty. Special rows 0 and 1 belong to units 77–80, which have no
/// name and share a placeholder sprite, so they are not exported.
const ROWS: &[Row] = &[
    unit("units/blue", 0, true),
    unit("units/red", 1, true),
    unit("units/green", 2, true),
    unit("units/zombie", 5, false),
    unit("units/poison", 13, false),
    unit("units/berserk", 14, false),
    unit("units/grey", 15, false),
    special("special/mateus", 2),
    special("special/adrammelech", 3),
    special("special/ultima", 4),
    special("special/exodus", 5),
    special("special/famfrit", 6),
    special("special/remedi", 7),
    special("special/totema_alternate", 8),
    window("interface/message", 11, [&[0xb4bee0, 0xb53908, 0xb4c6e0, 0xb54108], &[], &[0xb4c2e0, 0xb53d08]]),
    window("interface/window", 12, [&[0xb4bf00, 0xb53928, 0xb4c700, 0xb54128], &[], &[0xb4c300, 0xb53d28]]),
    battle("interface/target", 3),
    battle("interface/objective_label", 11),
    battle("interface/objective", 12),
];

/// The palettes with their rows, for the test of published names.
#[cfg(test)]
pub(super) fn names() -> impl Iterator<Item = (u32, &'static str)> {
    ROWS.iter().enumerate().map(|(i, row)| (i as u32, row.name))
}

fn words(source: &ColorModePalettes, offset: u32) -> Result<[u16; COLORS], String> {
    let mut words = [0; COLORS];
    for (i, word) in words.iter_mut().enumerate() {
        let byte = |at| source.byte_at(at).ok_or_else(|| format!("no palette data at {at:06x}"));
        let at = offset + i as u32 * 2;
        *word = u16::from_le_bytes([byte(at)?, byte(at + 1)?]);
    }
    Ok(words)
}

/// A screen color with eight bits per channel.
pub(super) fn rgb(word: u16) -> [u8; 3] {
    [0, 5, 10].map(|shift| {
        let five = (word >> shift & 31) as u8;
        five << 3 | five >> 2
    })
}

/// The screen has 32 levels per channel, so a color becomes the nearest one it can show.
pub(super) fn nearest(rgb: [u8; 3]) -> u16 {
    let [red, green, blue] = rgb.map(|channel| (u16::from(channel) * 31 + 127) / 255);
    red | green << 5 | blue << 10
}

fn text(word: u16) -> String {
    let [red, green, blue] = rgb(word);
    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// A palette as written in the files.
pub(super) fn texts(words: &[u16]) -> Vec<String> {
    std::iter::once(TRANSPARENT.into()).chain(words[1..].iter().map(|w| text(*w))).collect()
}

fn word(text: &str) -> Option<u16> {
    let digits = text.strip_prefix('#').filter(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some(nearest([red, green, blue]))
}

/// Name and colors of each palette, as LCD A shows them.
pub fn first_mode(source: &ColorModePalettes) -> Result<Vec<(String, [u16; COLORS])>, String> {
    ROWS.iter().map(|row| Ok((row.name.to_string(), words(source, row.book.source(0, row.row))?))).collect()
}

pub fn export(source: &ColorModePalettes) -> Result<Palettes, String> {
    ROWS.iter()
        .map(|row| {
            let colors = |mode| -> Result<_, String> {
                Ok(Some(texts(&words(source, row.book.source(mode, row.row))?)))
            };
            let lcd_b = if row.one_lcd { None } else { colors(1)? };
            let palette = Palette { all: None, lcd_a: colors(0)?, lcd_b, tv: colors(2)? };
            Ok((row.name.to_string(), palette))
        })
        .collect()
}

/// New words for a palette. An equal color keeps its original word, unused bit included.
pub(super) fn parse(colors: &[String], original: &[u16]) -> Result<Vec<u16>, String> {
    if colors.len() != original.len() {
        return Err(format!("needs {} colors, not {}", original.len(), colors.len()));
    }
    if colors[0] != TRANSPARENT {
        return Err(format!("color 0 is never drawn and must stay {TRANSPARENT:?}"));
    }
    let mut words = original.to_vec();
    for (i, color) in colors.iter().enumerate().skip(1) {
        let new = word(color).ok_or_else(|| format!("color {i}: {color:?} is not written as #rrggbb"))?;
        if new != original[i] & 0x7fff {
            words[i] = new;
        }
    }
    Ok(words)
}

/// Whole colors that differ. Copies may disagree in the others, so those are left alone.
fn changed_colors(offset: u32, original: &[u16], edited: &[u16]) -> Vec<Segment> {
    let mut segments: Vec<Segment> = Vec::new();
    for i in (0..COLORS).filter(|&i| original[i] != edited[i]) {
        let (at, bytes) = (offset + i as u32 * 2, edited[i].to_le_bytes());
        match segments.last_mut().filter(|s| s.offset + s.bytes.len() as u32 == at) {
            Some(last) => last.bytes.extend(bytes),
            None => segments.push(Segment { offset: at, bytes: bytes.to_vec() }),
        }
    }
    segments
}

pub fn build(source: &ColorModePalettes, edits: &Palettes) -> Result<Vec<Segment>, Vec<String>> {
    let (mut segments, mut errors) = (Vec::new(), Vec::new());
    for (name, edit) in edits {
        let place = format!("data/palettes.json {name}");
        let Some(row) = ROWS.iter().find(|r| r.name == name) else {
            let names: Vec<_> = ROWS.iter().map(|r| r.name).collect();
            errors.push(format!("{place}: no such palette; choose one of {}", names.join(", ")));
            continue;
        };
        if row.one_lcd && edit.lcd_b.is_some() {
            errors.push(format!("{place}: lcd_b always has the colors of lcd_a; leave it out"));
            continue;
        }
        for (mode, label, colors) in edit.modes().filter(|(mode, ..)| !(row.one_lcd && *mode == 1)) {
            let mode = mode as u8;
            let offset = row.book.source(mode, row.row);
            let changes = words(source, offset).and_then(|original| Ok((original, parse(colors, &original)?)));
            let (original, edited) = match changes {
                Ok(changes) => changes,
                Err(error) => {
                    errors.push(format!("{place}: {label} {error}"));
                    continue;
                }
            };
            let copies = if row.copied { COPIES[usize::from(mode)] } else { &[] };
            let copies = copies.iter().map(|copy| copy + row.row * 32).chain(row.copies[usize::from(mode)].iter().copied());
            let bases = std::iter::once(offset).chain(copies);
            for base in bases {
                segments.extend(changed_colors(base, &original, &edited));
            }
            if row.copied {
                // The unused top bit marks a dark color as changed even if it equals the bright one.
                let dark: [u16; COLORS] = std::array::from_fn(|i| {
                    if edited[i] == original[i] { original[i] } else { dim(edited[i], mode) | 0x8000 }
                });
                let offset = DIMMED[usize::from(mode)] + row.row * 32;
                segments.extend(changed_colors(offset, &original, &dark));
            }
        }
    }
    // One wrong `all` list is one mistake, not three.
    errors.dedup();
    if errors.is_empty() { Ok(segments) } else { Err(errors) }
}

#[cfg(test)]
mod tests {
    use super::super::color_mode_palettes::{definitions, Catalog, ColorSpan};
    use super::*;

    /// Invented colors with the real layout.
    fn sample() -> ColorModePalettes {
        ColorModePalettes {
            spans: definitions()
                .into_iter()
                .map(|(book, variant, source_offset, length)| ColorSpan {
                    id: format!("color-{source_offset:06x}"),
                    book,
                    variant,
                    source_offset,
                    colors: vec![0x8421; length / 2],
                })
                .collect(),
            slice_offsets: [0; 4],
        }
    }
    fn edited(name: &str, palette: Palette) -> Result<Vec<Segment>, Vec<String>> {
        build(&sample(), &Palettes::from([(name.into(), palette)]))
    }
    fn colors(changed: &str) -> Option<Vec<String>> {
        let mut colors = vec!["#080808".to_string(); COLORS];
        colors[0] = TRANSPARENT.into();
        colors[2] = changed.into();
        Some(colors)
    }

    #[test]
    fn every_screen_color_round_trips() {
        for value in 0..0x8000 {
            assert_eq!(word(&text(value)), Some(value));
        }
        assert_eq!(word("#ffffff"), Some(0x7fff));
        assert_eq!(word("#FF0000"), Some(31));
        for bad in ["ff0000", "#ff00", "#ff00000", "#gg0000", "#+f0000", "red"] {
            assert_eq!(word(bad), None);
        }
    }

    #[test]
    fn an_edit_changes_its_modes_and_their_copies() {
        let offsets = |palette| -> Vec<_> {
            let segments = edited("units/red", palette).unwrap();
            let (dark, bright): (Vec<_>, Vec<_>) = segments.iter().partition(|s| s.bytes != [31, 0]);
            assert!(dark.iter().all(|s| DIMMED.map(|row| row + 36).contains(&s.offset) && s.bytes[0] < 16));
            bright.iter().map(|s| s.offset).collect()
        };
        // Color 2 of row 1 in the palette itself, then in each copy.
        let tv = [0x40fe10, 0x4101b0, 0xb4c320, 0xb4c380, 0xb53d48, 0xb53da8].map(|row| row + 32 + 4);
        assert_eq!(offsets(Palette { tv: colors("#ff0000"), ..Default::default() }), tv);
        assert_eq!(offsets(Palette { all: colors("#ff0000"), ..Default::default() }).len(), 17);
        let mixed = Palette { all: colors("#ff0000"), tv: colors("#080808"), ..Default::default() };
        let segments = edited("units/zombie", mixed).unwrap();
        assert_eq!(segments.iter().map(|s| s.offset).collect::<Vec<_>>(), [0x40f334, 0x410994]);
    }

    #[test]
    fn the_windows_have_one_palette_for_both_lcd_modes() {
        let segments = edited("interface/window", Palette { lcd_a: colors("#ff0000"), ..Default::default() }).unwrap();
        let rows = [0x40f610, 0xb4bf00, 0xb53928, 0xb4c700, 0xb54128];
        assert_eq!(segments.iter().map(|s| s.offset).collect::<Vec<_>>(), rows.map(|row| row + 4));
        assert_eq!(edited("interface/window", Palette { all: colors("#ff0000"), ..Default::default() }).unwrap().len(), 8);
        let error = edited("interface/message", Palette { lcd_b: colors("#ff0000"), ..Default::default() }).unwrap_err();
        assert!(error[0].contains("leave it out"));
        assert_eq!(edited("interface/objective", Palette { all: colors("#ff0000"), ..Default::default() }).unwrap().len(), 3);
    }

    #[test]
    fn mistakes_are_reported() {
        let error = |name, palette| edited(name, palette).unwrap_err().join("\n");
        assert!(error("units/pink", Palette::default()).contains("choose one of units/blue"));
        let all = |list| Palette { all: list, ..Default::default() };
        assert_eq!(
            error("units/red", all(colors("red"))),
            "data/palettes.json units/red: all color 2: \"red\" is not written as #rrggbb"
        );
        assert!(error("units/red", all(Some(vec![]))).contains("needs 16 colors, not 0"));
        assert!(error("units/red", all(Some(vec!["#000000".into(); 16]))).contains("must stay \"transparent\""));
    }

    #[test]
    #[ignore = "requires FFTA_STATE_TEST_ROM"]
    fn original_palettes_round_trip() {
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let source = Catalog::from_rom(&rom).unwrap().decoded;
        let palettes = export(&source).unwrap();
        assert_eq!(palettes.len(), ROWS.len());
        assert_eq!(build(&source, &palettes), Ok(vec![]));
        // Each copy agrees with its palette in at least nine colors, most in all of them.
        let mut different = 0;
        for (mode, copies) in COPIES.iter().enumerate() {
            for (copy, row) in copies.iter().flat_map(|copy| (0..3).map(move |row| (copy, row))) {
                let palette = words(&source, Book::UnitBase.source(mode as u8, row)).unwrap();
                let at = (copy + row * 32) as usize;
                let copy = rom[at..at + 32].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]));
                let count = (1..COLORS).zip(copy.skip(1)).filter(|(i, c)| (palette[*i] ^ c) & 0x7fff != 0).count();
                assert!(count <= 6, "copy at {at:06x}: {count} colors differ");
                different += usize::from(count != 0);
            }
        }
        assert_eq!(different, 9);
        // Only the messages of LCD B are a little darker.
        for (row, mode, at) in ROWS.iter().flat_map(|row| (0..3).flat_map(move |mode| row.copies[mode].iter().map(move |at| (row, mode, *at)))) {
            let palette = words(&source, row.book.source(mode as u8, row.row)).unwrap();
            let copy = rom[at as usize..at as usize + 32].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]));
            let count = palette.iter().zip(copy).skip(1).filter(|(a, b)| (*a ^ b) & 0x7fff != 0).count();
            assert_eq!(count, if [0xb4c6e0, 0xb54108].contains(&at) { 6 } else { 0 }, "copy at {at:06x}");
        }
    }
}
