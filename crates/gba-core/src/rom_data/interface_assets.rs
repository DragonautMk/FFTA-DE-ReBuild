//! Editable sheets of the interface: the pieces of panels and menus, put together as the
//! screens show them. Format: docs/asset_pack.md. Layouts: docs/rom_data_ui_graphics.md.
use super::obj_graphics::Graphic;
use super::palette_assets::rgb;
use super::portrait_assets::{compress, Image};
use super::sprite_assets::numbers;
use crate::asset_pack::{Extension, Segment};
use std::collections::{BTreeMap, BTreeSet};

pub const FOLDER: &str = "graphics/interface/";
/// Side of a square, the smallest part that a mod can own.
pub const SQUARE: usize = 8;
const TILE_BYTES: usize = 32;
/// Width of a sheet in squares.
const WIDE: usize = 32;
const COLORS: usize = 15;
/// Where the data of each sheet is, which tiles make a piece, and their palettes.
const LAYOUTS: &str = include_str!("interface_layouts.txt");

type Palette = [[u8; 3]; COLORS];

#[derive(Clone, Debug, PartialEq, Eq)]
enum Source {
    /// In the game's compressed format; the ROM offsets of the words that point to it.
    Packed(u32, Vec<u32>),
    /// Stored as it is; its length.
    Plain(u32, usize),
}

/// One picture, as written in the layouts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// Path inside `FOLDER`, with the language where there is one, without extension.
    pub name: String,
    source: Source,
    /// Squares of each piece, row by row.
    pieces: Vec<Vec<Vec<Option<usize>>>>,
    /// ROM offset of the palette of each tile that has a known one.
    palettes: BTreeMap<usize, u32>,
}

fn hex(text: &str) -> Option<u32> {
    u32::from_str_radix(text, 16).ok()
}
/// `3` or `3-7`.
fn range(text: &str) -> Option<std::ops::RangeInclusive<usize>> {
    let (first, last) = text.split_once('-').unwrap_or((text, text));
    Some(first.parse().ok()?..=last.parse().ok()?)
}
/// Rows end with `/`; `.` is an empty square.
fn piece(text: &str) -> Option<Vec<Vec<Option<usize>>>> {
    let row = |row: &str| {
        let mut squares = Vec::new();
        for part in row.split(',') {
            match part {
                "." => squares.push(None),
                _ => squares.extend(range(part)?.map(Some)),
            }
        }
        Some(squares)
    };
    text.split('/').map(row).collect()
}

/// A line for each sheet, `name packed offset pointer,pointer` or `name plain offset length`, then lines
/// of pieces, and of colors: `: palette tiles tiles`.
fn parse(text: &str) -> Result<Vec<Sheet>, String> {
    let mut sheets: Vec<Sheet> = Vec::new();
    for (number, line) in text.lines().enumerate().filter(|(_, line)| !line.is_empty() && !line.starts_with('#')) {
        let wrong = || format!("wrong interface layout, line {}", number + 1);
        if let Some(pieces) = line.strip_prefix("  ") {
            let sheet = sheets.last_mut().ok_or_else(wrong)?;
            if let Some(colors) = pieces.strip_prefix(": ") {
                let (palette, tiles) = colors.split_once(' ').ok_or_else(wrong)?;
                let palette = hex(palette).ok_or_else(wrong)?;
                for tiles in tiles.split(' ') {
                    sheet.palettes.extend(range(tiles).ok_or_else(wrong)?.map(|tile| (tile, palette)));
                }
            } else {
                for text in pieces.split(' ') {
                    sheet.pieces.push(piece(text).ok_or_else(wrong)?);
                }
            }
            continue;
        }
        let [name, kind, offset, rest] = line.split(' ').collect::<Vec<_>>()[..] else { return Err(wrong()) };
        let offset = hex(offset).ok_or_else(wrong)?;
        let source = match kind {
            "packed" => Source::Packed(offset, rest.split(',').map(hex).collect::<Option<_>>().ok_or_else(wrong)?),
            "plain" => Source::Plain(offset, rest.parse().map_err(|_| wrong())?),
            _ => return Err(wrong()),
        };
        sheets.push(Sheet { name: name.into(), source, pieces: Vec::new(), palettes: BTreeMap::new() });
    }
    Ok(sheets)
}

impl Sheet {
    pub fn file(&self) -> String {
        format!("{FOLDER}{}.png", self.name)
    }
    /// Place of each tile, in squares, and the height of the sheet.
    fn places(&self) -> (Vec<(usize, usize, usize)>, usize) {
        let (mut x, mut y, mut high) = (0, 0, 0);
        let mut places = Vec::new();
        for rows in &self.pieces {
            let wide = rows.iter().map(Vec::len).max().unwrap_or(0);
            if x + wide > WIDE {
                (x, y, high) = (0, y + high + 1, 0);
            }
            for (down, row) in rows.iter().enumerate() {
                places.extend(row.iter().enumerate().filter_map(|(right, tile)| Some((x + right, y + down, (*tile)?))));
            }
            high = high.max(rows.len());
            // Single squares, such as digits, stand together.
            x += wide + usize::from(wide > 1);
        }
        (places, y + high)
    }
}

/// Every sheet with its data.
pub struct Interface {
    sheets: Vec<(Sheet, Vec<u8>, BTreeMap<u32, Palette>)>,
}

/// Shades of grey for the tiles whose palette is not known.
fn grey() -> Palette {
    std::array::from_fn(|i| [(i as u8 + 1) * 17; 3])
}

impl Interface {
    /// `byte` reads palettes and plain pictures.
    pub fn new<'a>(banks: impl Iterator<Item = &'a Graphic>, byte: impl Fn(u32) -> Option<u8>) -> Result<Self, String> {
        Self::from_layouts(LAYOUTS, banks, byte)
    }

    fn from_layouts<'a>(layouts: &str, banks: impl Iterator<Item = &'a Graphic>, byte: impl Fn(u32) -> Option<u8>) -> Result<Self, String> {
        let banks: BTreeMap<u32, &Graphic> = banks.map(|bank| (bank.source_offset, bank)).collect();
        let sheets = parse(layouts)?.into_iter().map(|sheet| {
            let missing = || format!("The dataset has no {}; extract the European ROM again", sheet.name);
            let tiles: Vec<u8> = match &sheet.source {
                Source::Packed(offset, _) => banks.get(offset).ok_or_else(missing)?.words.iter().flat_map(|word| word.to_le_bytes()).collect(),
                Source::Plain(offset, length) => (0..*length as u32).map(|i| byte(offset + i)).collect::<Option<_>>().ok_or_else(missing)?,
            };
            let used = sheet.places().0.into_iter().map(|(.., tile)| tile).max().unwrap_or(0);
            if tiles.len() < (used + 1) * TILE_BYTES {
                return Err(missing());
            }
            let offsets: BTreeSet<u32> = sheet.palettes.values().copied().collect();
            let color = |at| Some(rgb(u16::from_le_bytes([byte(at)?, byte(at + 1)?])));
            let palettes = offsets.into_iter().map(|offset| {
                let colors: Option<Vec<_>> = (1..=COLORS as u32).map(|i| color(offset + i * 2)).collect();
                Ok((offset, colors.ok_or_else(missing)?.try_into().unwrap()))
            });
            let palettes = palettes.collect::<Result<_, String>>()?;
            Ok((sheet, tiles, palettes))
        });
        Ok(Self { sheets: sheets.collect::<Result<_, String>>()? })
    }

    pub fn files(&self) -> impl Iterator<Item = String> + '_ {
        self.sheets.iter().map(|(sheet, ..)| sheet.file())
    }

    pub fn export(&self, file: &str) -> Option<Image> {
        self.export_recolored(file, &|_| None)
    }
    /// ROM offsets of the palettes of a sheet, in the order of their blocks of colors.
    pub fn palette_offsets(&self, file: &str) -> Option<Vec<u32>> {
        let (_, _, palettes) = self.sheets.iter().find(|(sheet, ..)| sheet.file() == file)?;
        Some(palettes.keys().copied().collect())
    }
    /// A sheet with the 15 colors of some palettes, by ROM offset, taken from `colors`.
    pub fn export_recolored(&self, file: &str, colors: &dyn Fn(u32) -> Option<[[u8; 3]; COLORS]>) -> Option<Image> {
        let (sheet, tiles, palettes) = self.sheets.iter().find(|(sheet, ..)| sheet.file() == file)?;
        // A block of 15 colors for each palette, the greys last.
        let blocks: Vec<u32> = palettes.keys().copied().collect();
        let mut table = vec![[0; 3]];
        table.extend(palettes.iter().flat_map(|(offset, own)| colors(*offset).unwrap_or(*own)).chain(grey()));
        let colors = table;
        let (places, high) = sheet.places();
        let width = WIDE * SQUARE;
        let mut pixels = vec![0; width * high * SQUARE];
        for (x, y, tile) in places {
            let block = sheet.palettes.get(&tile).map_or(blocks.len(), |palette| blocks.iter().position(|b| b == palette).unwrap());
            for (i, value) in values(tiles, tile).into_iter().enumerate().filter(|(_, value)| *value != 0) {
                pixels[(y * SQUARE + i / SQUARE) * width + x * SQUARE + i % SQUARE] = (block * COLORS) as u8 + value;
            }
        }
        Some(Image { width, height: high * SQUARE, colors, pixels })
    }

    /// `pictures` by file name.
    pub fn build(&self, pictures: &BTreeMap<String, Image>, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        for (file, picture) in pictures {
            let Some((sheet, tiles, palettes)) = self.sheets.iter().find(|(sheet, ..)| sheet.file() == *file) else {
                errors.push(format!("{file}: no such sheet; export the originals to see the names"));
                continue;
            };
            match paint(sheet, tiles, palettes, picture) {
                Ok(painted) if painted == *tiles => {}
                Ok(painted) => match &sheet.source {
                    Source::Packed(_, pointers) => match out.add(&mut segments, compress(&painted)) {
                        Ok(moved) => segments.extend(pointers.iter().map(|&offset| Segment {
                            offset,
                            bytes: (0x0800_0000 + moved).to_le_bytes().to_vec(),
                        })),
                        Err(error) => errors.push(format!("{file}: {error}")),
                    },
                    Source::Plain(offset, _) => {
                        let parts = painted.chunks(TILE_BYTES).zip(tiles.chunks(TILE_BYTES)).enumerate();
                        segments.extend(parts.filter(|(_, (new, old))| new != old).map(|(i, (new, _))| Segment {
                            offset: offset + (i * TILE_BYTES) as u32,
                            bytes: new.to_vec(),
                        }));
                    }
                },
                Err(problems) => errors.extend(problems.into_iter().map(|error| format!("{file}: {error}"))),
            }
        }
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }
}

/// Color numbers of a tile.
fn values(tiles: &[u8], tile: usize) -> Vec<u8> {
    tiles[tile * TILE_BYTES..][..TILE_BYTES].iter().flat_map(|byte| [byte & 15, byte >> 4]).collect()
}

/// The tiles with the content of a picture.
fn paint(sheet: &Sheet, tiles: &[u8], palettes: &BTreeMap<u32, Palette>, picture: &Image) -> Result<Vec<u8>, Vec<String>> {
    const SHOWN: usize = 4;
    let (places, high) = sheet.places();
    let (width, height) = (WIDE * SQUARE, high * SQUARE);
    if (picture.width, picture.height) != (width, height) || picture.pixels.len() != width * height {
        return Err(vec![format!("the picture must be {width}x{height}, not {}x{}", picture.width, picture.height)]);
    }
    let (mut painted, mut errors) = (tiles.to_vec(), Vec::new());
    let mut outside = picture.pixels.clone();
    for (x, y, tile) in places {
        let at = |i: usize| (y * SQUARE + i / SQUARE) * width + x * SQUARE + i % SQUARE;
        let square = Image {
            width: SQUARE,
            height: SQUARE,
            colors: picture.colors.clone(),
            pixels: (0..SQUARE * SQUARE).map(|i| std::mem::take(&mut outside[at(i)])).collect(),
        };
        let palette = sheet.palettes.get(&tile).map_or_else(grey, |offset| palettes[offset]);
        let table: Vec<_> = std::iter::once([0; 3]).chain(palette).collect();
        match numbers(&table, &square, &values(tiles, tile)) {
            Ok(values) => {
                let bytes = values.chunks_exact(2).map(|pair| pair[0] | pair[1] << 4);
                painted[tile * TILE_BYTES..][..TILE_BYTES].copy_from_slice(&bytes.collect::<Vec<_>>());
            }
            Err(error) => errors.push(format!("square at {},{}: {error}", x * SQUARE, y * SQUARE)),
        }
    }
    if errors.len() > SHOWN {
        let more = errors.len() - SHOWN;
        errors.truncate(SHOWN);
        errors.push(format!("{more} more squares have wrong colors"));
    }
    let lost = outside.iter().filter(|value| **value != 0).count();
    if let Some(first) = outside.iter().position(|value| *value != 0) {
        errors.push(format!("{lost} pixel(s) are outside the pieces, the first at {},{}", first % width, first / width));
    }
    if errors.is_empty() { Ok(painted) } else { Err(errors) }
}

#[cfg(test)]
#[path = "interface_assets_tests.rs"]
mod tests;
