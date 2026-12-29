//! Pictures from outside the game, drawn over its tiles: HD packs.
//!
//! The PPU writes, beside each composed pixel, the tile that it comes from
//! (`source`), and how a blend or a fade changed its color (`effect`). At the end of a
//! frame `resolve` looks up the colors of those tiles, with the palette bank
//! that drew them, among the cells of the pictures that mods bring, and gives
//! for each pixel the cell of the atlas and the texel inside it. A tile drawn
//! with another palette is another picture. Docs: docs/asset_pack.md#hd-pictures.
use std::collections::{BTreeMap, HashMap};

/// Size of a tile, in pixels of the game.
pub const TILE: usize = 8;

/// Source of a pixel: 0 for none; otherwise valid bit 31, flips of the tile on
/// screen 24-25 (bit 24 horizontal), 8bpp bit 23, bank 18-22 (16 and more: OBJ),
/// 32-byte unit of VRAM 6-17, texel row 3-5 and column 0-2 inside the stored tile.
#[inline(always)]
pub fn source(address: usize, bank: usize, eight: bool, u: usize, v: usize, hflip: bool, vflip: bool) -> u32 {
    1 << 31 | (vflip as u32) << 25 | (hflip as u32) << 24 | (eight as u32) << 23 | (bank as u32) << 18
        | ((address >> 5) as u32 & 0xfff) << 6 | (v as u32) << 3 | u as u32
}

/// Value for the presenter: 0 for none; otherwise valid bit 31, whether the
/// screen shows the cell mirrored 28-29 (bit 28 horizontal), cell of the atlas
/// from `CELL_SHIFT`, texel row 3-5 and column 0-2 inside the cell, as the
/// picture shows it. A mirrored cell also mirrors the detail inside each texel.
pub const CELL_SHIFT: u32 = 6;
/// Most cells an atlas can name.
pub const MOST_CELLS: usize = 1 << 22;
/// First bit of the mirroring in a presenter value.
pub const MIRROR_SHIFT: u32 = 28;
const DIRECT_CELL: u32 = 1 << 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MapLayer {
    /// Twice the background descriptor ID, plus one for the back.
    Battle(usize),
    Motion(usize, usize, usize),
    /// Land (0) or relief (1).
    World(usize),
    WorldPatch(usize),
}

pub type MapLayers = BTreeMap<MapLayer, MapCells>;

#[derive(Clone, Debug)]
pub enum MapGuard {
    Static,
    /// Full native animation upload at its BG VRAM destination.
    Motion { start: usize, bytes: Vec<u8> },
    /// World land rectangle written by an unlock routine.
    WorldPatch { x: usize, y: usize, entries: Vec<u16> },
}

#[derive(Clone, Debug)]
pub struct MapCells {
    columns: usize,
    entries: Vec<Option<(u16, u32)>>,
    first: u32,
    count: u32,
    guard: MapGuard,
}

impl MapCells {
    pub(crate) fn active(&self, vram: &[u8]) -> bool {
        match &self.guard {
            MapGuard::Static => true,
            MapGuard::Motion { start, bytes } => vram.get(*start..start + bytes.len()) == Some(bytes.as_slice()),
            MapGuard::WorldPatch { x, y, entries } => {
                entries.iter().enumerate().all(|(i, &entry)| {
                    let at = 0x6000 + 2 * ((y + i / self.columns) * 32 + x + i % self.columns);
                    u16::from_le_bytes([vram[at], vram[at + 1]]) & 0xfff == entry & 0xfff
                })
            }
        }
    }

    /// Resolve a live map square to its atlas cell. Ignore palette changes,
    /// but leave rewritten tiles to the original renderer.
    pub(crate) fn cell(&self, x: i32, y: i32, entry: u16) -> Option<u32> {
        let (mut x, mut y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        if let MapGuard::WorldPatch { x: left, y: top, .. } = self.guard {
            x = x.checked_sub(left)?;
            y = y.checked_sub(top)?;
        }
        if x >= self.columns {
            return None;
        }
        let (expected, cell) = self.entries.get(y * self.columns + x).copied().flatten()?;
        (expected & 0xfff == entry & 0xfff).then_some(DIRECT_CELL | cell << CELL_SHIFT)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SpriteFrameCells {
    pub first: u32,
    pub count: u32,
    pub id: u8,
}

pub type SpriteFrames = BTreeMap<u32, SpriteFrameCells>;
const MAX_SPRITE_FRAME_TILES: u32 = 1024;

/// Sprite frame atlas assignments and the last complete uploads to OBJ VRAM.
#[derive(Default)]
pub(crate) struct SpriteUploads {
    pub frames: std::sync::Arc<SpriteFrames>,
    tiles: Vec<u32>,
    staged: Vec<u32>,
}

impl SpriteUploads {
    pub fn reset(&mut self, frames: std::sync::Arc<SpriteFrames>) {
        self.tiles = if frames.is_empty() { Vec::new() } else { vec![0; 1024] };
        self.staged = if frames.is_empty() { Vec::new() } else { vec![0; 0x40000 / 32] };
        self.frames = frames;
    }

    #[inline]
    pub fn clear(&mut self, vram: usize) {
        if !self.tiles.is_empty() && vram >= 0x10000 {
            self.tiles[(vram - 0x10000) / 32] = 0;
        }
    }

    #[inline]
    pub fn clear_staged(&mut self, at: usize, length: usize) {
        if self.staged.is_empty() || at >= 0x40000 {
            return;
        }
        let last = (at + length - 1).min(0x3ffff);
        self.staged[at / 32..=last / 32].fill(0);
    }

    fn rom_cells(&self, src: u32, bytes: u32) -> Option<u32> {
        if let Some(frame) = self.frames.get(&src).filter(|frame| bytes == frame.count * 32) {
            return Some(frame.first);
        }
        // A partial transfer must belong to exactly one frame.
        let earliest = src.saturating_sub(MAX_SPRITE_FRAME_TILES * 32);
        let mut candidates = self.frames.range(earliest..=src).filter_map(|(&start, frame)| {
            let offset = src - start;
            (offset % 32 == 0 && offset.checked_add(bytes)? <= frame.count * 32)
                .then_some(frame.first + offset / 32)
        });
        let first = candidates.next()?;
        candidates.next().is_none().then_some(first)
    }

    pub fn record(&mut self, src: u32, dst: u32, bytes: u32, src_adj: u16, dst_adj: u16) {
        let to_ewram = (0x0200_0000..0x0204_0000).contains(&dst);
        let to_obj = (0x0601_0000..0x0601_8000).contains(&dst);
        if self.tiles.is_empty() || src_adj != 0 || !matches!(dst_adj, 0 | 3)
            || dst & 31 != 0 || bytes % 32 != 0 || !(to_ewram || to_obj)
        {
            return;
        }
        let count = (bytes / 32) as usize;
        let span = |address: u32, base| {
            let at = (address.checked_sub(base)? / 32) as usize;
            Some(at..at + count)
        };
        if to_obj && (0x0200_0000..0x0204_0000).contains(&src) && src & 31 == 0 {
            if let Some((source, target)) = span(src, 0x0200_0000)
                .and_then(|range| self.staged.get(range))
                .zip(span(dst, 0x0601_0000).and_then(|range| self.tiles.get_mut(range)))
            {
                target.copy_from_slice(source);
            }
        } else if let Some(first) = (0x0800_0000..0x0a00_0000).contains(&src)
            .then(|| self.rom_cells(src, bytes)).flatten()
        {
            let target = if to_ewram {
                span(dst, 0x0200_0000).and_then(|range| self.staged.get_mut(range))
            } else {
                span(dst, 0x0601_0000).and_then(|range| self.tiles.get_mut(range))
            };
            if let Some(target) = target {
                for (index, tile) in target.iter_mut().enumerate() {
                    *tile = DIRECT_CELL | (first + index as u32) << CELL_SHIFT;
                }
            }
        }
    }

    #[inline]
    pub fn remap(&self, source: u32) -> u32 {
        if self.tiles.is_empty() || source & (1 << 23) != 0 {
            return source;
        }
        let tile = ((source >> 6 & 0xfff) as usize).wrapping_sub(0x10000 / 32);
        match self.tiles.get(tile).copied().filter(|&cell| cell != 0) {
            Some(cell) => cell | (source >> 24 & 3) << MIRROR_SHIFT | (source & 63),
            None => source,
        }
    }
}

/// How the screen changed the color of a pixel's tile, kept beside its source so that the
/// presenter changes the HD picture the same way: 0 when the pixel shows the tile's own color.
/// Kind in bits 25-26 (`EFFECT_BLEND`, `EFFECT_BRIGHTEN`, `EFFECT_DARKEN`), weight of the tile
/// 15-19, weight of the other color 20-24, both in sixteenths, and the other color, RGB555, 0-14.
/// A fade has only the weight of the tile, its brightness step.
pub const EFFECT_BLEND: u32 = 1;
/// Set in an effect for a pixel that shows the backdrop, the color behind every layer: where
/// wide pictures of mods (docs/asset_pack.md#wide-pictures) may draw. Its fade, if any, beside it.
pub const BACKDROP: u32 = 1 << 27;
pub const EFFECT_BRIGHTEN: u32 = 2;
pub const EFFECT_DARKEN: u32 = 3;

#[inline(always)]
pub fn effect(kind: u32, weight: u32, other_weight: u32, other: u16) -> u32 {
    kind << 25 | other_weight.min(16) << 20 | weight.min(16) << 15 | u32::from(other & 0x7fff)
}

/// `effect` applied to a color of 0.0 to 1.0 per channel, as the GBA blends.
pub fn apply_effect(effect: u32, rgb: [f32; 3]) -> [f32; 3] {
    apply_effect_over(effect, rgb, effect_color(effect))
}

/// The game color of the other layer of a blend, 0.0 to 1.0 per channel.
pub fn effect_color(effect: u32) -> [f32; 3] {
    [0, 5, 10].map(|shift| (effect >> shift & 31) as f32 / 31.0)
}

/// `apply_effect` with `other` for the other layer of a blend, such as its own HD picture.
pub fn apply_effect_over(effect: u32, rgb: [f32; 3], other: [f32; 3]) -> [f32; 3] {
    let weight = (effect >> 15 & 31) as f32 / 16.0;
    let other_weight = (effect >> 20 & 31) as f32 / 16.0;
    std::array::from_fn(|i| match effect >> 25 & 3 {
        EFFECT_BLEND => (rgb[i] * weight + other[i] * other_weight).min(1.0),
        EFFECT_BRIGHTEN => rgb[i] + (1.0 - rgb[i]) * weight,
        EFFECT_DARKEN => rgb[i] - rgb[i] * weight,
        _ => rgb[i],
    })
}

/// A transparent pixel of a cell.
pub const CLEAR: u16 = 0x8000;
/// One 8x8 cell of a picture, row by row: RGB555 colors, or `CLEAR`.
pub type Colors = [u16; TILE * TILE];

/// The cell as the stored tile holds it when it is drawn with a flip: bit 0 horizontal, bit 1 vertical.
fn flipped(cell: &Colors, flip: u8) -> Colors {
    std::array::from_fn(|i| {
        let (u, v) = (i % TILE, i / TILE);
        let su = if flip & 1 != 0 { TILE - 1 - u } else { u };
        let sv = if flip & 2 != 0 { TILE - 1 - v } else { v };
        cell[sv * TILE + su]
    })
}

fn key(colors: &Colors) -> u64 {
    // FNV-1a over the colors.
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &color in colors {
        for byte in color.to_le_bytes() {
            hash = (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry {
    cell: u32,
    flip: u8,
}

/// The cells that mods replace, by the colors of the tile they stand for.
#[derive(Default, Debug)]
pub struct HdTiles {
    map: HashMap<u64, Entry>,
    portraits: HashMap<u8, u32>,
    sprite_frames: std::sync::Arc<SpriteFrames>,
    map_layers: std::sync::Arc<MapLayers>,
    cells: u32,
}

impl HdTiles {
    pub fn map_layers(&self) -> std::sync::Arc<MapLayers> {
        self.map_layers.clone()
    }

    pub fn add_map_layer(&mut self, layer: MapLayer, columns: usize, squares: &[Option<u16>], guard: MapGuard) -> Option<u32> {
        let count = u32::try_from(squares.iter().flatten().count()).ok()?;
        if count == 0 || count as usize > MOST_CELLS - self.cells as usize
            || self.map_layers.contains_key(&layer)
        {
            return None;
        }
        let first = self.cells;
        let mut next = first..first + count;
        let entries = squares.iter().map(|square| square.map(|entry| (entry, next.next().unwrap()))).collect();
        std::sync::Arc::make_mut(&mut self.map_layers).insert(layer, MapCells { columns, entries, first, count, guard });
        self.cells += count;
        Some(first)
    }

    pub fn map_layer_id(&self, source: u32) -> Option<MapLayer> {
        if source >> 30 != 1 {
            return None;
        }
        let cell = source >> CELL_SHIFT & (MOST_CELLS as u32 - 1);
        self.map_layers.iter().find(|(_, layer)| (layer.first..layer.first + layer.count).contains(&cell))
            .map(|(&id, _)| id)
    }
    pub fn sprite_frames(&self) -> std::sync::Arc<SpriteFrames> {
        self.sprite_frames.clone()
    }

    pub fn add_sprite_frame(&mut self, source: u32, id: u8, count: u32) -> Option<u32> {
        if count == 0 || count > MAX_SPRITE_FRAME_TILES || self.cells + count > MOST_CELLS as u32
            || self.sprite_frames.contains_key(&source)
        {
            return None;
        }
        let first = self.cells;
        std::sync::Arc::make_mut(&mut self.sprite_frames).insert(source, SpriteFrameCells { first, count, id });
        self.cells += count;
        Some(first)
    }

    pub fn sprite_id(&self, source: u32) -> Option<u8> {
        if source >> 30 != 1 {
            return None;
        }
        let cell = source >> CELL_SHIFT & (MOST_CELLS as u32 - 1);
        self.sprite_frames.values().find(|frame| (frame.first..frame.first + frame.count).contains(&cell))
            .map(|frame| frame.id)
    }
    pub fn portrait_ids(&self) -> impl Iterator<Item = u8> + '_ {
        self.portraits.keys().copied()
    }

    pub fn add_portrait(&mut self, id: u8) -> Option<u32> {
        let count = (crate::rom_data::portrait_assets::WIDTH * crate::rom_data::portrait_assets::HEIGHT / 64) as u32;
        if self.portraits.contains_key(&id) || self.cells + count > MOST_CELLS as u32 {
            return None;
        }
        let first = self.cells;
        self.portraits.insert(id, first);
        self.cells += count;
        Some(first)
    }

    /// Number of cells, that is of pictures of tiles in the atlas.
    pub fn cells(&self) -> u32 {
        self.cells
    }

    /// Add a cell of the atlas for a tile of the game with these colors, and return its number.
    /// Empty tiles and tiles of one color are left out, as are tiles that another picture has.
    pub fn add(&mut self, colors: &Colors) -> Option<u32> {
        if colors.iter().all(|&color| color == colors[0]) {
            return None;
        }
        if self.map.contains_key(&key(colors)) || self.cells as usize >= MOST_CELLS {
            return None;
        }
        let cell = self.cells;
        self.cells += 1;
        for flip in 0..4 {
            self.map.entry(key(&flipped(colors, flip))).or_insert(Entry { cell, flip });
        }
        Some(cell)
    }

    fn find(&self, colors: &Colors) -> Option<Entry> {
        self.map.get(&key(colors)).copied()
    }

    /// The cell for a tile with these colors, and how the cell is flipped to show it
    /// (bit 0 horizontally, bit 1 vertically); None when no picture has the tile.
    pub fn cell_of(&self, colors: &Colors) -> Option<(u32, u8)> {
        self.find(colors).map(|entry| (entry.cell, entry.flip))
    }
}

/// What a frame found, for the pack's author.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    pub pixels: usize,
    pub replaced: usize,
}

/// The colors of the stored tile at this 32-byte unit of VRAM, with this bank.
fn stored(vram: &[u8], palette: &[u8], unit: usize, bank: usize, eight: bool) -> Option<Colors> {
    let start = unit * 32;
    let base = if bank >= 16 { 256 } else { 0 };
    let color = |index: usize| -> u16 {
        let at = (base + index) * 2;
        u16::from_le_bytes([palette[at], palette[at + 1]]) & 0x7fff
    };
    let mut out = [CLEAR; TILE * TILE];
    if eight {
        for (pixel, &index) in out.iter_mut().zip(vram.get(start..start + 64)?) {
            if index != 0 {
                *pixel = color(index as usize);
            }
        }
    } else {
        let first = (bank % 16) * 16;
        for (i, &byte) in vram.get(start..start + 32)?.iter().enumerate() {
            for (half, index) in [(0, byte & 15), (1, byte >> 4)] {
                if index != 0 {
                    out[i * 2 + half] = color(first + index as usize);
                }
            }
        }
    }
    Some(out)
}

/// Read the native tile and palette referenced by a captured pixel source.
pub fn source_colors(source: u32, vram: &[u8], palette: &[u8]) -> Option<Colors> {
    if source >> 30 != 2 || palette.len() < 1024 {
        return None;
    }
    let eight = source & (1 << 23) != 0;
    let bank = (source >> 18 & 31) as usize;
    let unit = (source >> 6 & 0xfff) as usize;
    stored(vram, palette, unit, bank, eight)
}

/// An identified portrait pixel carries its image coordinates instead of a VRAM address.
pub(crate) fn portrait_source(id: u8, x: usize, y: usize, hflip: bool) -> u32 {
    let columns = crate::rom_data::portrait_assets::WIDTH / TILE;
    let cell = y / TILE * columns + x / TILE;
    3 << 30 | (hflip as u32) << 24 | u32::from(id) << 13
        | (cell as u32) << 6 | ((y % TILE) as u32) << 3 | (x % TILE) as u32
}

pub fn portrait_id(source: u32) -> Option<u8> {
    (source >> 30 == 3).then_some((source >> 13 & 127) as u8)
}

/// Turns the sources of each frame into values for the presenter.
#[derive(Default)]
pub struct Resolver {
    /// Per stored tile, bank and depth in this frame: 0 none, else 1 << 31 | cell << 2 | flip.
    known: HashMap<u32, u32>,
}

impl Resolver {
    /// Fill `out` with one value per source.
    pub fn resolve(&mut self, tiles: &HdTiles, vram: &[u8], palette: &[u8], sources: &[u32], out: &mut Vec<u32>) -> Found {
        out.clear();
        out.resize(sources.len(), 0);
        self.known.clear();
        let mut found = Found::default();
        if tiles.cells == 0 {
            return found;
        }
        for (pixel, &source) in out.iter_mut().zip(sources) {
            if source == 0 {
                continue;
            }
            found.pixels += 1;
            if source >> 30 == 1 {
                let cell = source >> CELL_SHIFT & (MOST_CELLS as u32 - 1);
                if cell < tiles.cells {
                    *pixel = source ^ (DIRECT_CELL | 1 << 31);
                    found.replaced += 1;
                }
                continue;
            }
            if let Some(id) = portrait_id(source) {
                if let Some(first) = tiles.portraits.get(&id) {
                    let cell = first + (source >> 6 & 127);
                    *pixel = 1 << 31 | (source >> 24 & 1) << MIRROR_SHIFT
                        | cell << CELL_SHIFT | (source & 63);
                    found.replaced += 1;
                }
                continue;
            }
            let answer = *self.known.entry(source >> 6).or_insert_with(|| {
                source_colors(source, vram, palette)
                    .and_then(|colors| tiles.find(&colors))
                    .map_or(0, |entry| 1 << 31 | entry.cell << 2 | entry.flip as u32)
            });
            if answer == 0 {
                continue;
            }
            let (cell, flip) = (answer >> 2 & (MOST_CELLS as u32 - 1), answer & 3);
            let (mut u, mut v) = (source & 7, source >> 3 & 7);
            if flip & 1 != 0 {
                u = 7 - u;
            }
            if flip & 2 != 0 {
                v = 7 - v;
            }
            // The screen flips the stored tile, the cell is the stored tile flipped by `flip`.
            let mirror = (source >> 24 & 3) ^ flip;
            *pixel = 1 << 31 | mirror << MIRROR_SHIFT | cell << CELL_SHIFT | v << 3 | u;
            found.replaced += 1;
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flipped_tile_finds_its_cell_only_with_its_palette() {
        // Palette: BG bank 5 has colors 1..15 = 0x100 + index, bank 6 others.
        let mut palette = vec![0u8; 0x400];
        for index in 1..16 {
            palette[(5 * 16 + index) * 2..][..2].copy_from_slice(&(0x100 + index as u16).to_le_bytes());
            palette[(6 * 16 + index) * 2..][..2].copy_from_slice(&(0x200 + index as u16).to_le_bytes());
        }
        let indices: [u8; 64] = std::array::from_fn(|i| (i as u8).wrapping_mul(7) % 16);
        let picture: Colors = std::array::from_fn(|i| if indices[i] == 0 { CLEAR } else { 0x100 + indices[i] as u16 });
        let mut tiles = HdTiles::default();
        assert_eq!(tiles.add(&picture), Some(0));
        assert_eq!(tiles.add(&[3; 64]), None, "one color");
        assert_eq!(tiles.add(&picture), None, "already there");
        // VRAM holds the tile flipped horizontally, at unit 2.
        let mut vram = vec![0u8; 0x18000];
        for v in 0..8 {
            for u in 0..8 {
                let index = indices[v * 8 + 7 - u];
                vram[64 + v * 4 + u / 2] |= index << (u % 2 * 4);
            }
        }
        let sources = [0, source(64, 5, false, 1, 2, true, false), source(64, 6, false, 1, 2, false, false), source(0, 5, false, 1, 2, false, false),
            source(64, 5, false, 1, 2, false, false)];
        let mut out = Vec::new();
        let found = Resolver::default().resolve(&tiles, &vram, &palette, &sources, &mut out);
        assert_eq!(found, Found { pixels: 4, replaced: 2 });
        // Shown mirrored, from a tile that holds the cell mirrored: the screen shows the picture as drawn.
        // Shown as stored: the screen shows the picture mirrored, also inside each texel.
        assert_eq!(out, [0, 1 << 31 | 2 << 3 | 6, 0, 0, 1 << 31 | 1 << MIRROR_SHIFT | 2 << 3 | 6]);
    }
}
