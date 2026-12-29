//! The picture of the world map: the land with its roads, the relief over it, and the two parts that
//! the story adds. Format: docs/asset_pack.md.
use super::palette_assets::{self, nearest, rgb, Palette};
use super::portrait_assets::Image;
use crate::asset_pack::{Extension, Segment};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const FOLDER: &str = "graphics/world_map/";
/// Side of a square, the smallest part that a mod can own.
pub const SQUARE: usize = 8;
const PIXELS: usize = SQUARE * SQUARE;
const TILE_BYTES: usize = 32;
/// Tiles that the game loads for both layers. Number 0 is empty.
const TILES: usize = 640;
/// A layer in memory, in squares; the map is smaller.
const STRIDE: usize = 32;
const LAYER_SQUARES: usize = STRIDE * 64;
const WIDE: usize = 30;
const HIGH: usize = 44;
pub const HD_SIZE: (usize, usize) = (WIDE * SQUARE, HIGH * SQUARE);
/// Palettes of the map for LCD A, LCD B and TV.
const PALETTES: [u32; 3] = [0xb5_37a8, 0xb5_3fa8, 0xb5_3ba8];
const BANKS: usize = 3;
const COLORS: usize = 16;
/// How far, of the 32 levels of a channel, a color can move to one of the palettes.
const TOLERANCE: u16 = 6;
/// Squares as the game stores them: tile in the low 10 bits, two bits to mirror it, palette on top.
const FLIP_X: u16 = 0x400;
const FLIP_Y: u16 = 0x800;

/// Parts that the original code (0803A424, 0803A3F8) puts over the land once the story opens a place.
struct Patch {
    name: &'static str,
    source: u32,
    wide: usize,
    origin: (usize, usize),
    squares: &'static [u16],
}
const PATCHES: [Patch; 2] = [
    // At 4,18 of the land, in squares.
    Patch {
        name: "bervenia_palace",
        source: 0xb5_36b8,
        wide: 10,
        origin: (4, 18),
        squares: &[
            356, 357, 358, 545, 577, 1601, 549, 361, 362, 363, 4662, 546, 547, 548, 579, 580, 550, 551, 2331, 4662, 576, 283, 384, 385,
            386, 387, 388, 389, 2327, 573,
        ],
    },
    // At 24,8.
    Patch {
        name: "ambervale",
        source: 0xb5_36f4,
        wide: 4,
        origin: (24, 8),
        squares: &[4662, 4662, 577, 578, 4662, 4662, 575, 580, 4662, 279, 287, 4662, 405, 283, 4662, 4662],
    },
];
const LAYERS: [&str; 2] = ["land", "relief"];

type Tile = [u8; PIXELS];
type Bank = [u16; COLORS];
/// Colors of a square; none where it is transparent.
type Look = [Option<u16>; PIXELS];
/// By file name.
pub type Images = BTreeMap<String, Image>;

/// A picture and where its squares are in memory.
struct Sheet {
    name: &'static str,
    wide: usize,
    stride: usize,
    squares: Vec<u16>,
}
impl Sheet {
    fn file(&self) -> String {
        format!("{FOLDER}{}.png", self.name)
    }
    /// Places of the squares that the picture shows.
    fn shown(&self) -> impl Iterator<Item = (usize, usize, usize)> {
        let (wide, stride) = (self.wide, self.stride);
        let high = if stride == wide { self.squares.len() / wide } else { HIGH };
        (0..high).flat_map(move |y| (0..wide).map(move |x| (x, y, y * stride + x)))
    }
    fn size(&self) -> (usize, usize) {
        (self.wide * SQUARE, self.shown().count() / self.wide * SQUARE)
    }
}

/// The original data.
pub struct Pictures {
    tiles: Vec<Tile>,
    sheets: Vec<Sheet>,
    /// For each color mode.
    modes: [[Bank; BANKS]; 3],
}

fn mirror(tile: &Tile, square: u16) -> Tile {
    let x = if square & FLIP_X != 0 { SQUARE - 1 } else { 0 };
    let y = if square & FLIP_Y != 0 { SQUARE - 1 } else { 0 };
    std::array::from_fn(|i| tile[(i / SQUARE ^ y) * SQUARE + (i % SQUARE ^ x)])
}
fn number(square: u16) -> usize {
    usize::from(square & 0x3ff)
}
fn bank(square: u16) -> usize {
    usize::from(square >> 12)
}
/// The widest difference in one channel, and the sum of the squares of all.
fn distance(a: u16, b: u16) -> (u16, u16) {
    let channels = [0, 5, 10].map(|shift| (a >> shift & 31).abs_diff(b >> shift & 31));
    (channels.into_iter().max().unwrap(), channels.into_iter().map(|d| d * d).sum())
}

/// Remember a tile in its four directions.
fn learn(numbers: &mut HashMap<Tile, u16>, tile: &Tile, at: usize) {
    for flip in [FLIP_X | FLIP_Y, FLIP_Y, FLIP_X, 0] {
        numbers.insert(mirror(tile, flip), at as u16 | flip);
    }
}

/// Literal runs only: the game's reader takes them, and the size does not matter in an extension.
fn store(bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![0x10];
    out.extend(&(bytes.len() as u32).to_le_bytes()[..3]);
    for run in bytes.chunks(8) {
        out.push(0);
        out.extend(run);
    }
    out
}

pub fn files() -> impl Iterator<Item = String> {
    LAYERS.into_iter().chain(PATCHES.iter().map(|patch| patch.name)).map(|name| format!("{FOLDER}{name}.png"))
}

impl Pictures {
    pub fn hd_patch(index: usize) -> Option<(usize, usize, Vec<Option<u16>>, crate::hd::MapGuard)> {
        let patch = PATCHES.get(index)?;
        let (x, y) = patch.origin;
        let entries = patch.squares.iter().map(|&entry| (number(entry) != 0).then_some(entry)).collect();
        let guard = crate::hd::MapGuard::WorldPatch { x, y, entries: patch.squares.to_vec() };
        Some((patch.wide * SQUARE, patch.squares.len() / patch.wide * SQUARE, entries, guard))
    }

    /// The land and relief layers in export order. Story patches have separate images.
    pub fn hd_layer(&self, index: usize) -> Option<Vec<Option<u16>>> {
        let sheet = self.sheets.get(index).filter(|_| index < LAYERS.len())?;
        Some(sheet.shown().map(|(_, _, at)| {
            let entry = sheet.squares[at];
            (number(entry) != 0).then_some(entry)
        }).collect())
    }

    /// The unpacked tiles, relief and land, in the order in which the game loads them.
    pub fn new([tiles, relief, land]: [&[u8]; 3], byte: impl Fn(u32) -> Option<u8>) -> Result<Self, String> {
        let wrong = || "The dataset has another world map; extract the European ROM again".to_string();
        let words = |bytes: &[u8]| bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect::<Vec<_>>();
        if tiles.len() != TILES * TILE_BYTES || [relief, land].iter().any(|layer| layer.len() != LAYER_SQUARES * 2) {
            return Err(wrong());
        }
        let mut modes = [[[0; COLORS]; BANKS]; 3];
        for (mode, start) in modes.iter_mut().zip(PALETTES) {
            for (i, word) in mode.as_flattened_mut().iter_mut().enumerate() {
                let at = start + i as u32 * 2;
                *word = u16::from_le_bytes([byte(at).ok_or_else(wrong)?, byte(at + 1).ok_or_else(wrong)?]);
            }
        }
        let layers = LAYERS.into_iter().zip([land, relief]).map(|(name, squares)| Sheet { name, wide: WIDE, stride: STRIDE, squares: words(squares) });
        let patches = PATCHES.iter().map(|patch| Sheet { name: patch.name, wide: patch.wide, stride: patch.wide, squares: patch.squares.to_vec() });
        let sheets: Vec<Sheet> = layers.chain(patches).collect();
        if sheets.iter().flat_map(|sheet| &sheet.squares).any(|square| number(*square) >= TILES || bank(*square) >= BANKS) {
            return Err(wrong());
        }
        let tile = |bytes: &[u8]| std::array::from_fn(|i| bytes[i / 2] >> (i % 2 * 4) & 15);
        Ok(Self { tiles: tiles.chunks_exact(TILE_BYTES).map(tile).collect(), sheets, modes })
    }

    fn look(&self, square: u16, banks: &[Bank; BANKS]) -> Look {
        mirror(&self.tiles[number(square)], square).map(|value| (value != 0).then(|| banks[bank(square)][usize::from(value)] & 0x7fff))
    }

    pub fn export(&self, file: &str) -> Option<Image> {
        self.export_in_mode(file, 0)
    }
    /// A picture in the colors of a value of Color Mode, 0 to 2.
    pub fn export_in_mode(&self, file: &str, mode: usize) -> Option<Image> {
        let sheet = self.sheets.iter().find(|sheet| sheet.file() == file)?;
        let mut seen = BTreeSet::new();
        let banks = self.modes.get(mode)?;
        let table: Vec<u16> = banks.iter().flat_map(|bank| &bank[1..]).map(|word| word & 0x7fff).filter(|word| seen.insert(*word)).collect();
        let (width, height) = sheet.size();
        let mut pixels = vec![0; width * height];
        for (x, y, at) in sheet.shown() {
            for (i, color) in self.look(sheet.squares[at], banks).into_iter().enumerate() {
                let value = color.map_or(0, |color| table.iter().position(|other| *other == color).unwrap() as u8 + 1);
                pixels[(y * SQUARE + i / SQUARE) * width + x * SQUARE + i % SQUARE] = value;
            }
        }
        let colors = std::iter::once([0; 3]).chain(table.into_iter().map(rgb)).collect();
        Some(Image { width, height, colors, pixels })
    }
    pub fn export_palettes(&self) -> BTreeMap<String, Palette> {
        let palette = |bank: usize| {
            let [lcd_a, lcd_b, tv] = [0, 1, 2].map(|mode| Some(palette_assets::texts(&self.modes[mode][bank])));
            (bank.to_string(), Palette { lcd_a, lcd_b, tv, ..Palette::default() })
        };
        (0..BANKS).map(palette).collect()
    }

    pub fn build(&self, images: &Images, palettes: &BTreeMap<String, Palette>, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        let mut modes = self.modes;
        for (key, palette) in palettes {
            let Some(bank) = (0..BANKS).find(|bank| bank.to_string() == *key) else {
                errors.push(format!("data/world_map.json palettes: there is no palette {key:?}; they go from 0 to {}", BANKS - 1));
                continue;
            };
            for (mode, label, colors) in palette.modes() {
                match palette_assets::parse(colors, &self.modes[mode][bank]) {
                    Ok(words) => modes[mode][bank].copy_from_slice(&words),
                    Err(error) => errors.push(format!("data/world_map.json palettes {key}: {label} {error}")),
                }
            }
        }
        for ((old, new), start) in self.modes.iter().zip(&modes).zip(PALETTES) {
            for (i, (_, new)) in old.as_flattened().iter().zip(new.as_flattened()).enumerate().filter(|(_, (old, new))| old != new) {
                segments.push(Segment { offset: start + i as u32 * 2, bytes: new.to_le_bytes().to_vec() });
            }
        }

        // Squares with another look: sheet, place, tile and palette.
        let mut drawn = Vec::new();
        for (file, image) in images {
            let Some(at) = self.sheets.iter().position(|sheet| sheet.file() == *file) else {
                errors.push(format!("{file}: no such picture; there are {}", files().collect::<Vec<_>>().join(", ")));
                continue;
            };
            match self.read(&self.sheets[at], image, &modes[0]) {
                Ok(squares) => drawn.extend(squares.into_iter().map(|(place, tile, bank)| (at, place, tile, bank))),
                Err(error) => errors.push(format!("{file}: {error}")),
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        if drawn.is_empty() {
            return Ok(segments);
        }

        // Tiles that nothing shows any more are free.
        let mut sheets: Vec<Vec<u16>> = self.sheets.iter().map(|sheet| sheet.squares.clone()).collect();
        let changed: BTreeSet<(usize, usize)> = drawn.iter().map(|(sheet, place, ..)| (*sheet, *place)).collect();
        let mut used = [false; TILES];
        used[0] = true;
        for (sheet, squares) in sheets.iter().enumerate() {
            for (_, square) in squares.iter().enumerate().filter(|(place, _)| !changed.contains(&(sheet, *place))) {
                used[number(*square)] = true;
            }
        }
        let mut tiles = self.tiles.clone();
        let mut numbers: HashMap<Tile, u16> = HashMap::new();
        for at in (0..TILES).rev().filter(|at| used[*at]) {
            learn(&mut numbers, &tiles[at], at);
        }
        let mut free = (1..TILES).filter(|at| !used[*at]).collect::<Vec<_>>().into_iter();
        let room = free.len();
        let mut lost = 0;
        for (sheet, place, tile, bank) in drawn {
            let square = match numbers.get(&tile) {
                Some(square) => *square,
                None => {
                    let Some(at) = free.next() else {
                        lost += 1;
                        continue;
                    };
                    tiles[at] = tile;
                    learn(&mut numbers, &tile, at);
                    at as u16
                }
            };
            sheets[sheet][place] = if number(square) == 0 { 0 } else { square | (bank as u16) << 12 };
        }
        if lost != 0 {
            return Err(vec![format!(
                "{FOLDER}: {} new squares of 8x8 pixels, but there is room for {room}; repeat some of them, also mirrored",
                room + lost
            )]);
        }

        let bytes = |squares: &[u16]| squares.iter().flat_map(|square| square.to_le_bytes()).collect::<Vec<u8>>();
        let mut move_block = |literal: u32, block: &[u8]| -> Result<(), Vec<String>> {
            let at = out.add(&mut segments, store(block)).map_err(|error| vec![format!("{FOLDER}: {error}")])?;
            segments.push(Segment { offset: literal, bytes: (0x0800_0000 + at).to_le_bytes().to_vec() });
            Ok(())
        };
        let [tiles_word, relief_word, land_word] = super::observed_lz::VRAM_LITERALS;
        if tiles != self.tiles {
            move_block(tiles_word, &tiles.as_flattened().chunks_exact(2).map(|pair| pair[0] | pair[1] << 4).collect::<Vec<_>>())?;
        }
        for (sheet, literal) in [(0, land_word), (1, relief_word)] {
            if sheets[sheet] != self.sheets[sheet].squares {
                move_block(literal, &bytes(&sheets[sheet]))?;
            }
        }
        for (patch, (sheet, new)) in PATCHES.iter().zip(self.sheets.iter().zip(&sheets).skip(LAYERS.len())) {
            segments.extend(super::record_assets::changed_runs(patch.source, &bytes(&sheet.squares), &bytes(new)));
        }
        Ok(segments)
    }

    /// The squares of an edited picture that look different.
    fn read(&self, sheet: &Sheet, image: &Image, banks: &[Bank; BANKS]) -> Result<Vec<(usize, Tile, usize)>, String> {
        let (width, height) = sheet.size();
        if (image.width, image.height) != (width, height) || image.pixels.len() != width * height {
            return Err(format!("must have {width}x{height} pixels, not {}x{}", image.width, image.height));
        }
        let table: Vec<u16> = image.colors.iter().map(|color| nearest(*color)).collect();
        let (mut squares, mut strange) = (Vec::new(), Vec::new());
        for (x, y, at) in sheet.shown() {
            let look: Look = std::array::from_fn(|i| {
                let value = image.pixels[(y * SQUARE + i / SQUARE) * width + x * SQUARE + i % SQUARE];
                (value != 0).then(|| table.get(usize::from(value)).copied().unwrap_or_default())
            });
            let old = sheet.squares[at];
            // With other palettes, a picture may still have the colors of the export.
            if look == self.look(old, banks) || look == self.look(old, &self.modes[0]) {
                continue;
            }
            let colors: BTreeSet<u16> = look.iter().flatten().copied().collect();
            let fit = |(exported, bank): (bool, usize)| -> Option<(u16, bool, bool, usize, BTreeMap<u16, u8>)> {
                let banks = if exported { &self.modes[0] } else { banks };
                let mut worst = 0;
                let mut numbers = BTreeMap::new();
                for &color in &colors {
                    let ((widest, _), value) = (1..COLORS).map(|n| (distance(banks[bank][n] & 0x7fff, color), n)).min()?;
                    worst = worst.max(widest);
                    numbers.insert(color, value as u8);
                }
                Some((worst, exported, bank != usize::from(old >> 12), bank, numbers))
            };
            let places = [false, true].into_iter().flat_map(|exported| (0..BANKS).map(move |bank| (exported, bank)));
            match places.filter_map(fit).min_by_key(|(worst, exported, other, bank, _)| (*worst, *exported, *other, *bank)) {
                Some((worst, _, _, bank, numbers)) if worst <= TOLERANCE => {
                    squares.push((at, look.map(|color| color.map_or(0, |color| numbers[&color])), bank));
                }
                _ => strange.push((x * SQUARE, y * SQUARE)),
            }
        }
        match strange.first() {
            Some((x, y)) => Err(format!(
                "{} squares of 8x8 pixels have colors that are not together in one of the {BANKS} palettes, the first at {x},{y}; use the colors of \
                 one palette in each square, or change the palettes in data/world_map.json",
                strange.len()
            )),
            None => Ok(squares),
        }
    }
}

#[cfg(test)]
#[path = "world_map_picture_assets_tests.rs"]
mod tests;
