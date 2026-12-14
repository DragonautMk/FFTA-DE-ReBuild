//! Editable pictures of the battle maps: two layers as PNG, and their colors. Format: docs/asset_pack.md.
use super::bg_alternate_palettes::{Palettes as Alternates, BASE_KEYS};
use super::bg_graphics::{Graphics, DESTINATION_BYTES};
use super::bg_packet_data::{Family, Writes};
use super::bg_palettes::Palettes as Bases;
use super::bg_transfers::Transfers;
use super::map_assets::relink;
use super::palette_assets::{self, nearest, rgb, Palette};
use super::portrait_assets::Image;
use crate::asset_pack::{Extension, Segment};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;

pub const PALETTE_SCHEMA: &str = "ffta-map-palettes-1";
/// Pixels on each side of a layer.
pub const SIZE: usize = 512;
/// Pixels on each side of the squares that a layer is made of.
pub const SQUARE: usize = 8;
const SQUARES: usize = SIZE / SQUARE;
const LAYERS: [&str; 2] = ["front", "back"];
const TILE_BYTES: usize = 32;
/// Tiles that the game keeps for a map. Number 0 is always empty.
const TILES: usize = DESTINATION_BYTES / TILE_BYTES;
const VRAM: u32 = 0x0600_0000;
const GUEST_ROM: u32 = 0x0800_0000;
/// Places of the links in a descriptor.
const TILES_LINK: u32 = 0;
const LAYERS_LINK: u32 = 4;
const COLORS_LINK: u32 = 12;
/// Palettes of 16 colors that a map can have. Battles put their own effects in the last two, so only
/// the maps of some scenes fill them.
const BANKS: usize = 8;
const BATTLE_BANKS: usize = 6;
/// How far, of the 32 levels of a channel, a color can move when the palettes have no place for it.
const TOLERANCE: u16 = 6;
/// Code words with the address of the palettes for LCD B and for TV.
const ALTERNATE_LITERALS: [[u32; 2]; 2] = [[0x1b594, 0x1b684], [0x1b574, 0x1b668]];

type Tile = [u8; SQUARE * SQUARE];
type Bank = [u16; 16];
/// Numbers of the changed maps, then of their palettes.
pub type PaletteEdits = BTreeMap<usize, BTreeMap<String, Palette>>;
/// By number: twice the map, plus one for the back.
pub type Layers = BTreeMap<usize, Image>;

pub struct Pictures {
    pub graphics: Graphics,
    pub planes: Family,
    pub bases: Bases,
    pub alternates: Alternates,
    pub transfers: Transfers,
}

/// A map as the game loads it.
struct Look {
    /// With the first picture of the animated ones.
    tiles: Vec<Tile>,
    /// Both layers: tile in the low 10 bits, palette in the top 4.
    squares: Vec<u16>,
    /// Colors for each value of Color Mode. Some maps have only the first.
    modes: Vec<Vec<Bank>>,
    /// Tiles that the game replaces while it runs, with all their pictures.
    animated: Vec<(Range<usize>, Vec<Tile>)>,
}

/// What changes in a map.
#[derive(Debug, Default, PartialEq)]
struct Change {
    tiles: Option<Vec<u8>>,
    squares: Option<Vec<u16>>,
    modes: Vec<Option<Vec<Bank>>>,
}

pub fn layer_name(id: usize) -> String {
    format!("graphics/maps/{:04}_{}.png", id / 2, LAYERS[id % 2])
}
pub fn layer_number(name: &str) -> Option<usize> {
    let (map, layer) = name.strip_prefix("graphics/maps/")?.strip_suffix(".png")?.split_once('_')?;
    let id = map.parse::<usize>().ok()?.checked_mul(2)? + LAYERS.iter().position(|other| *other == layer)?;
    (layer_name(id) == name).then_some(id)
}

fn unpack(bytes: &[u8]) -> Vec<Tile> {
    let tile = |bytes: &[u8]| std::array::from_fn(|i| bytes[i / 2] >> (i % 2 * 4) & 15);
    bytes.chunks_exact(TILE_BYTES).map(tile).collect()
}
fn pack(tiles: &[Tile]) -> Vec<u8> {
    tiles.as_flattened().chunks_exact(2).map(|pair| pair[0] | pair[1] << 4).collect()
}
fn split(square: u16) -> (usize, usize) {
    (usize::from(square & 0x3ff), usize::from(square >> 12))
}
/// Screen colors of a square; none where it is transparent.
fn colors(tile: &Tile, bank: &Bank) -> [Option<u16>; SQUARE * SQUARE] {
    tile.map(|value| (value != 0).then(|| bank[usize::from(value)] & 0x7fff))
}

/// The widest difference in one channel, and the sum of the squares of all.
fn distance(a: u16, b: u16) -> (u16, u16) {
    let channels = [0, 5, 10].map(|shift| (a >> shift & 31).abs_diff(b >> shift & 31));
    (channels.into_iter().max().unwrap(), channels.into_iter().map(|d| d * d).sum())
}

impl Look {
    fn colors(&self, square: u16) -> [Option<u16>; SQUARE * SQUARE] {
        let (tile, bank) = split(square);
        match (self.tiles.get(tile), self.modes[0].get(bank)) {
            (Some(tile), Some(bank)) => colors(tile, bank),
            _ => [None; SQUARE * SQUARE],
        }
    }
    fn table(&self) -> Vec<u16> {
        let mut seen = BTreeSet::new();
        self.modes[0].iter().flat_map(|bank| &bank[1..]).map(|word| word & 0x7fff).filter(|word| seen.insert(*word)).collect()
    }
    fn export(&self, layer: usize) -> Image {
        let table = self.table();
        let number = |color: u16| table.iter().position(|other| *other == color).unwrap() as u8 + 1;
        let mut pixels = vec![0; SIZE * SIZE];
        for (at, &square) in self.squares[layer * SQUARES * SQUARES..][..SQUARES * SQUARES].iter().enumerate() {
            for (i, color) in self.colors(square).into_iter().enumerate() {
                let (x, y) = (at % SQUARES * SQUARE + i % SQUARE, at / SQUARES * SQUARE + i / SQUARE);
                pixels[y * SIZE + x] = color.map_or(0, number);
            }
        }
        let colors = std::iter::once([0; 3]).chain(table.iter().map(|word| rgb(*word))).collect();
        Image { width: SIZE, height: SIZE, colors, pixels }
    }

    fn change(&self, layers: [Option<&Image>; 2], palettes: Option<&BTreeMap<String, Palette>>, map: usize) -> Result<Change, Vec<String>> {
        let mut errors = Vec::new();
        let mut modes = self.modes.clone();
        // Numbers of the colors that new ones cannot replace.
        let mut taken = [[false; 16]; BANKS];
        for (key, palette) in palettes.into_iter().flatten() {
            let place = format!("data/map_palettes.json map {map:04} palette {key}");
            let Some(bank) = (0..self.modes[0].len()).find(|bank| bank.to_string() == *key) else {
                errors.push(format!("{place}: this map has 0 to {}", self.modes[0].len() - 1));
                continue;
            };
            for (mode, label, colors) in palette.modes() {
                let Some(original) = self.modes.get(mode) else { continue };
                match palette_assets::parse(colors, &original[bank]) {
                    Ok(words) => {
                        for (i, word) in words.iter().enumerate().filter(|(i, word)| **word != original[bank][*i]) {
                            modes[mode][bank][i] = *word;
                            taken[bank][i] = true;
                        }
                    }
                    Err(error) => errors.push(format!("{place}: {label} {error}")),
                }
            }
        }

        // Squares that look as before keep their tile, animation included.
        let mut squares = self.squares.clone();
        let mut drawn = Vec::new();
        for (layer, image) in layers.into_iter().enumerate().filter_map(|(layer, image)| Some((layer, image?))) {
            let place = layer_name(map * 2 + layer);
            if (image.width, image.height) != (SIZE, SIZE) {
                errors.push(format!("{place}: must have {SIZE}x{SIZE} pixels, not {}x{}", image.width, image.height));
                continue;
            }
            let table: Vec<u16> = image.colors.iter().map(|color| nearest(*color)).collect();
            let mut crowded = Vec::new();
            for at in 0..SQUARES * SQUARES {
                let (x, y) = (at % SQUARES * SQUARE, at / SQUARES * SQUARE);
                let new: [Option<u16>; SQUARE * SQUARE] = std::array::from_fn(|i| {
                    let value = image.pixels[(y + i / SQUARE) * SIZE + x + i % SQUARE];
                    (value != 0).then(|| table.get(usize::from(value)).copied().unwrap_or_default())
                });
                let index = layer * SQUARES * SQUARES + at;
                if new == self.colors(self.squares[index]) {
                    continue;
                }
                let set: BTreeSet<u16> = new.iter().flatten().copied().collect();
                if set.len() > 15 {
                    crowded.push(format!("{x},{y}"));
                }
                drawn.push((index, new, set));
            }
            if let Some(first) = crowded.first() {
                errors.push(format!("{place}: {} squares of 8x8 pixels have more than 15 colors, the first at {first}", crowded.len()));
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }

        let mut used = [false; TILES];
        used[0] = true;
        for (range, _) in &self.animated {
            used.iter_mut().take(range.end).skip(range.start).for_each(|used| *used = true);
        }
        let changed: BTreeSet<usize> = drawn.iter().map(|(index, ..)| *index).collect();
        let mut kept = BTreeSet::new();
        for square in (0..squares.len()).filter(|index| !changed.contains(index)).map(|index| squares[index]) {
            if !kept.insert(square) {
                continue;
            }
            let (tile, bank) = split(square);
            if let Some(used) = used.get_mut(tile) {
                *used = true;
            }
            let moving = self.animated.iter().filter(|(range, _)| range.contains(&tile)).flat_map(|(range, pictures)| {
                pictures.iter().skip(tile - range.start).step_by(range.len())
            });
            for value in self.tiles.get(tile).into_iter().chain(moving).flatten() {
                if let Some(taken) = taken.get_mut(bank) {
                    taken[usize::from(*value)] = true;
                }
            }
        }

        // First the squares with most colors that the map does not have, which nothing can stand for.
        let count = self.modes[0].len();
        let limit = count.max(BATTLE_BANKS);
        let mut original = self.modes[0].clone();
        original.resize(BANKS, [0; 16]);
        let known: BTreeSet<u16> = self.table().into_iter().collect();
        let mut order: Vec<usize> = (0..drawn.len()).collect();
        order.sort_by_key(|i| std::cmp::Reverse((drawn[*i].2.difference(&known).count(), drawn[*i].2.len())));
        let mut places = vec![(0, BTreeMap::new()); drawn.len()];
        let mut filled = count;
        let mut homeless = Vec::new();
        for i in order {
            let (index, _, set) = &drawn[i];
            let old = split(self.squares[*index]).1;
            // The numbers that a palette has for the colors, and whether the others find a place in it.
            let fit = |bank: usize, tolerance: u16| {
                let usable = |n: &usize| bank < count || taken[bank][*n];
                let nearest = |color: &u16| {
                    let near = (1..16).filter(usable).map(|n| (distance(original[bank][n] & 0x7fff, *color), n));
                    near.filter(|((widest, _), _)| *widest <= tolerance).min_by_key(|((_, sum), n)| (*sum, *n)).map(|(_, n)| n)
                };
                let numbers: BTreeMap<u16, usize> = set.iter().filter_map(|color| Some((*color, nearest(color)?))).collect();
                let room = (1..16).filter(|n| !taken[bank][*n] && !numbers.values().any(|other| other == n)).count();
                (set.len() - numbers.len() <= room).then_some(numbers)
            };
            // Prefer the palette that needs fewest new colors, then one that the map leaves empty.
            let best = (0..=TOLERANCE).find_map(|tolerance| {
                (0..limit)
                    .filter_map(|bank| Some((bank, fit(bank, tolerance)?)))
                    .min_by_key(|(bank, numbers)| {
                        let missing = set.len() - numbers.len();
                        (missing, missing != 0 && *bank < count, *bank != old, *bank)
                    })
            });
            let Some((bank, mut numbers)) = best else {
                homeless.push(*index);
                continue;
            };
            numbers.values().for_each(|n| taken[bank][*n] = true);
            for color in set {
                numbers.entry(*color).or_insert_with(|| {
                    let n = (1..16).find(|n| !taken[bank][*n]).unwrap();
                    taken[bank][n] = true;
                    original[bank][n] = *color;
                    filled = filled.max(bank + 1);
                    for mode in &mut modes {
                        mode.resize(BANKS.max(mode.len()), [0; 16]);
                        mode[bank][n] = *color;
                    }
                    n
                });
            }
            places[i] = (bank, numbers);
        }
        if let Some(first) = homeless.iter().min() {
            let (layer, at) = (first / (SQUARES * SQUARES), first % (SQUARES * SQUARES));
            return Err(vec![format!(
                "{}: too many new colors: the map has {limit} palettes of 15, a square of 8x8 pixels uses one, and {} squares find no \
                 place, the first at {},{}; use more of the colors already there, or change one in data/map_palettes.json",
                layer_name(map * 2 + layer),
                homeless.len(),
                at % SQUARES * SQUARE,
                at / SQUARES * SQUARE
            )]);
        }

        let mut tiles = self.tiles.clone();
        tiles.resize(TILES.max(tiles.len()), [0; SQUARE * SQUARE]);
        let still = |tile: &usize| !self.animated.iter().any(|(range, _)| range.contains(tile));
        let mut numbers: HashMap<Tile, usize> = (1..TILES).filter(|n| used[*n]).filter(still).map(|n| (tiles[n], n)).collect();
        numbers.insert([0; SQUARE * SQUARE], 0);
        let mut free = (1..TILES).filter(|n| !used[*n]);
        let (mut added, mut lost) = (0, 0);
        for ((index, new, _), (bank, chosen)) in drawn.iter().zip(&places) {
            let tile = new.map(|color| color.map_or(0, |color| chosen[&color] as u8));
            let number = *numbers.entry(tile).or_insert_with(|| match free.next() {
                Some(n) => {
                    tiles[n] = tile;
                    added += 1;
                    n
                }
                None => {
                    lost += 1;
                    0
                }
            });
            squares[*index] = if number == 0 { 0 } else { (number | bank << 12) as u16 };
        }
        if lost != 0 {
            return Err(vec![format!(
                "graphics/maps/{map:04}: {} new squares of 8x8 pixels, but there is room for {added}; repeat some of them",
                added + lost
            )]);
        }
        let last = (0..TILES).rev().find(|n| tiles[*n] != [0; SQUARE * SQUARE]).map_or(0, |n| n + 1);
        for (mode, original) in modes.iter_mut().zip(&self.modes) {
            mode.truncate(filled.max(original.len()));
        }
        Ok(Change {
            tiles: (added != 0).then(|| pack(&tiles[..last])),
            squares: (squares != self.squares).then_some(squares),
            modes: modes.into_iter().zip(&self.modes).map(|(new, old)| (new != *old).then_some(new)).collect(),
        })
    }
}

impl Pictures {
    pub fn count(&self) -> usize {
        self.planes.descriptor_programs.len()
    }

    fn squares(&self, map: usize) -> Result<Vec<u16>, String> {
        let mut squares = vec![0; SQUARES * SQUARES * 2];
        for program in self.planes.ordered_programs(map)? {
            let Writes::Paired(writes) = &program.writes else {
                return Err("unexpected map data".into());
            };
            for packet in &writes.payload.packets {
                let pairs = packet.values.iter().flat_map(|pair| [*pair as u16, (pair >> 16) as u16]);
                for (i, value) in pairs.enumerate() {
                    *squares.get_mut(usize::from(packet.byte_offset) / 2 + i).ok_or("map data outside the layers")? = value;
                }
            }
        }
        Ok(squares)
    }

    fn look(&self, map: usize) -> Result<Look, String> {
        let graphic = self.graphics.graphic(map).ok_or("no such map")?;
        let mut bytes = vec![0; graphic.destination_offset as usize];
        bytes.extend(graphic.source_bytes());
        let mut tiles = unpack(&bytes);
        let mut animated = Vec::new();
        for link in self.transfers.descriptor_links[map].iter().flatten() {
            let control = &self.transfers.controls[usize::from(link.control)];
            let source = unpack(&self.transfers.tiles[usize::from(link.tiles)].source_bytes());
            let first = (link.destination - VRAM) as usize / TILE_BYTES;
            let range = first..first + usize::from(control.transfer_bytes) / TILE_BYTES;
            let mut pictures = Vec::new();
            for frame in &control.frames {
                let start = usize::from(frame.source_tile);
                pictures.extend(source.get(start..start + range.len()).ok_or("map animation outside its tiles")?);
            }
            tiles.resize(tiles.len().max(range.end), [0; SQUARE * SQUARE]);
            tiles[range.clone()].copy_from_slice(pictures.get(..range.len()).ok_or("map animation without pictures")?);
            animated.push((range, pictures));
        }
        let mut modes = vec![self.bases.entries[map].banks.clone()];
        // Color Mode values: 1 is LCD B, 2 is TV.
        modes.extend([1, 2].into_iter().filter_map(|mode| Some(self.alternates.get(map, mode)?.banks.to_vec())));
        Ok(Look { tiles, squares: self.squares(map)?, modes, animated })
    }

    pub fn export_layer(&self, id: usize) -> Result<Image, String> {
        Ok(self.look(id / 2)?.export(id % 2))
    }

    pub fn export_palettes(&self) -> Result<BTreeMap<String, BTreeMap<String, Palette>>, String> {
        let export = |map: usize| {
            let count = self.bases.entries[map].banks.len();
            let look = self.look(map)?;
            let colors = |mode: usize, bank: usize| look.modes.get(mode).map(|banks| palette_assets::texts(&banks[bank]));
            let palette = |bank| Palette { all: None, lcd_a: colors(0, bank), lcd_b: colors(1, bank), tv: colors(2, bank) };
            Ok((format!("{map:04}"), (0..count).map(|bank| (bank.to_string(), palette(bank))).collect()))
        };
        (0..self.count()).map(export).collect()
    }

    /// Every changed map gets its own tiles, layers and colors.
    pub fn build(&self, layers: &Layers, palettes: &PaletteEdits, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        let mut changes = BTreeMap::new();
        for map in layers.keys().map(|id| id / 2).chain(palettes.keys().copied()).collect::<BTreeSet<_>>() {
            if map >= self.count() {
                errors.push(format!("map {map:04}: they go from 0000 to {:04}", self.count() - 1));
                continue;
            }
            let pictures = [0, 1].map(|layer| layers.get(&(map * 2 + layer)));
            match self.look(map).map_err(|e| vec![e]).and_then(|look| look.change(pictures, palettes.get(&map), map)) {
                Ok(change) if change.tiles.is_none() && change.squares.is_none() && change.modes.iter().all(Option::is_none) => {}
                Ok(change) => {
                    changes.insert(map, change);
                }
                Err(more) => errors.extend(more),
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        let all = |error| vec![format!("graphics/maps: {error}")];
        let mut moved = BTreeMap::new();
        let mut link = |segments: &mut Vec<Segment>, place, size: usize, body: Vec<u8>| {
            // Type 0: not compressed. Tiles and colors have their size.
            let bytes = (size as u32 * 0x100).to_le_bytes().into_iter().chain(body).collect();
            relink(segments, &mut moved, out, place, bytes)
        };
        let flat = |words: &[u16]| words.iter().flat_map(|word| word.to_le_bytes()).collect::<Vec<u8>>();
        for map in 0..self.count() {
            let change = changes.get(&map);
            if let Some(tiles) = change.and_then(|change| change.tiles.clone()) {
                link(&mut segments, (map, TILES_LINK), tiles.len(), tiles).map_err(all)?;
            }
            if let Some(banks) = change.and_then(|change| change.modes[0].as_ref()) {
                let words = flat(banks.as_flattened());
                link(&mut segments, (map, COLORS_LINK), words.len(), words).map_err(all)?;
            }
            // An untouched map must not follow the one it starts from.
            let follows = |map: &usize| changes.get(map).is_some_and(|change| change.squares.is_some());
            let parent = |map: &usize| self.planes.program(*map)?.parent_descriptor.map(usize::from);
            if std::iter::successors(Some(map), parent).any(|map| follows(&map)) {
                let new = change.and_then(|change| change.squares.clone());
                let squares = new.map_or_else(|| self.squares(map), Ok).map_err(all)?;
                link(&mut segments, (map, LAYERS_LINK), 0, flat(&squares)).map_err(all)?;
            }
        }
        for mode in [1, 2] {
            let edited = changes.iter().filter_map(|(map, change)| Some((*map, change.modes.get(mode)?.as_ref()?)));
            let edited: BTreeMap<usize, _> = edited.map(|(map, banks)| (usize::from(self.alternates.descriptor_keys[map]), banks)).collect();
            if edited.is_empty() {
                continue;
            }
            // The links of this table reach 64 KiB, so it moves as a whole.
            let originals = &self.alternates.catalogs[2 - mode];
            let mut table = Vec::new();
            let mut blocks = Vec::new();
            for (key, original) in originals.iter().enumerate() {
                table.extend(((BASE_KEYS * 2 + blocks.len()) as u16).to_le_bytes());
                let words = edited.get(&key).map_or_else(|| flat(original.banks.as_flattened()), |banks| flat(banks.as_flattened()));
                blocks.extend((words.len() as u32).to_be_bytes());
                for part in words.chunks(64) {
                    blocks.push(0x40 | (part.len() - 1) as u8);
                    blocks.extend(part);
                }
            }
            table.extend(blocks);
            let at = out.add(&mut segments, table).map_err(all)?;
            for literal in ALTERNATE_LITERALS[mode - 1] {
                segments.push(Segment { offset: literal, bytes: (GUEST_ROM + at).to_le_bytes().to_vec() });
            }
        }
        Ok(segments)
    }
}

#[cfg(test)]
#[path = "map_picture_assets_tests.rs"]
mod tests;
