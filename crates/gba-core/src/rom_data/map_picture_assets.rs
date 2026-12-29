//! Editable pictures of the battle maps: two layers as PNG, and their colors. Format: docs/asset_pack.md.
use super::bg_alternate_palettes::{Palettes as Alternates, BASE_KEYS};
use super::bg_graphics::{Graphics, DESTINATION_BYTES};
use super::bg_packet_data::{Family, Writes};
use super::bg_palettes::Palettes as Bases;
use super::bg_transfers::Transfers;
use super::bg_descriptors::RECORD_BYTES;
use super::map_assets::{relink, ROOT};
use super::map_motion_assets::{self as motion, Motion, MotionEdits, Motions, MovingLayers, Place, Program, Step, LETTERS};
use super::palette_assets::{self, nearest, rgb, Palette};
use super::portrait_assets::Image;
use crate::asset_pack::{Extension, Segment};
use std::collections::{BTreeMap, BTreeSet, HashMap};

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

pub(super) type Tile = [u8; SQUARE * SQUARE];
type Bank = [u16; 16];
/// Screen colors of a square; none where it is transparent.
type Look8 = [Option<u16>; SQUARE * SQUARE];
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
    motions: Vec<Motion>,
}

/// What changes in a map.
#[derive(Debug, Default, PartialEq)]
struct Change {
    tiles: Option<Vec<u8>>,
    squares: Option<Vec<u16>>,
    modes: Vec<Option<Vec<Bank>>>,
    /// By link; none to stop it.
    motions: Vec<(usize, Option<Program>)>,
}

/// What the mods want for a map.
struct Wishes<'a> {
    layers: [Option<&'a Image>; 2],
    moving: BTreeMap<Place, &'a Image>,
    motions: Option<&'a Motions>,
    palettes: Option<&'a BTreeMap<String, Palette>>,
}

/// A square that changes.
struct Drawn {
    index: usize,
    /// One, or those of the animation.
    pictures: Vec<Look8>,
    animation: Option<usize>,
    colors: BTreeSet<u16>,
}

/// Colors of a square in a drawing.
fn read(image: &Image, table: &[u16], at: usize) -> Look8 {
    let (x, y) = (at % SQUARES * SQUARE, at / SQUARES * SQUARE);
    std::array::from_fn(|i| {
        let value = image.pixels[(y + i / SQUARE) * SIZE + x + i % SQUARE];
        (value != 0).then(|| table.get(usize::from(value)).copied().unwrap_or_default())
    })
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
fn colors(tile: &Tile, bank: &Bank) -> Look8 {
    tile.map(|value| (value != 0).then(|| bank[usize::from(value)] & 0x7fff))
}

/// The widest difference in one channel, and the sum of the squares of all.
fn distance(a: u16, b: u16) -> (u16, u16) {
    let channels = [0, 5, 10].map(|shift| (a >> shift & 31).abs_diff(b >> shift & 31));
    (channels.into_iter().max().unwrap(), channels.into_iter().map(|d| d * d).sum())
}

impl Look {
    fn colors(&self, square: u16) -> Look8 {
        let (tile, bank) = split(square);
        match (self.tiles.get(tile), self.modes[0].get(bank)) {
            (Some(tile), Some(bank)) => colors(tile, bank),
            _ => [None; SQUARE * SQUARE],
        }
    }
    /// Colors of a square in a picture of an animation; none if the animation does not move it.
    fn moving(&self, square: u16, animation: usize, picture: usize) -> Option<Look8> {
        let (tile, bank) = split(square);
        let motion = self.motions.get(animation).filter(|motion| motion.tiles.contains(&tile))?;
        Some(colors(&motion.pictures.get(picture - 1)?[tile - motion.tiles.start], self.modes[0].get(bank)?))
    }
    fn table(&self) -> Vec<u16> {
        let mut seen = BTreeSet::new();
        self.modes[0].iter().flat_map(|bank| &bank[1..]).map(|word| word & 0x7fff).filter(|word| seen.insert(*word)).collect()
    }
    /// A layer, or one of its pictures in an animation.
    fn export(&self, layer: usize, moving: Option<(usize, usize)>) -> Image {
        let table = self.table();
        let number = |color: u16| table.iter().position(|other| *other == color).unwrap() as u8 + 1;
        let mut pixels = vec![0; SIZE * SIZE];
        for (at, &square) in self.squares[layer * SQUARES * SQUARES..][..SQUARES * SQUARES].iter().enumerate() {
            let moved = moving.and_then(|(animation, picture)| self.moving(square, animation, picture));
            for (i, color) in moved.unwrap_or_else(|| self.colors(square)).into_iter().enumerate() {
                let (x, y) = (at % SQUARES * SQUARE + i % SQUARE, at / SQUARES * SQUARE + i / SQUARE);
                pixels[y * SIZE + x] = color.map_or(0, number);
            }
        }
        let colors = std::iter::once([0; 3]).chain(table.iter().map(|word| rgb(*word))).collect();
        Image { width: SIZE, height: SIZE, colors, pixels }
    }

    fn change(&self, wishes: Wishes, map: usize) -> Result<Change, Vec<String>> {
        let mut errors = Vec::new();
        let mut modes = self.modes.clone();
        // Numbers of the colors that new ones cannot replace.
        let mut taken = [[false; 16]; BANKS];
        for (key, palette) in wishes.palettes.into_iter().flatten() {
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

        let sized = wishes.layers.iter().enumerate().filter_map(|(layer, image)| Some((layer_name(map * 2 + layer), (*image)?)));
        for (name, image) in sized.chain(wishes.moving.iter().map(|(place, image)| (motion::picture_name(*place), *image))) {
            if (image.width, image.height) != (SIZE, SIZE) {
                errors.push(format!("{name}: must have {SIZE}x{SIZE} pixels, not {}x{}", image.width, image.height));
            }
        }
        let plans = motion::plan(map, &self.motions, wishes.motions, &wishes.moving).unwrap_or_else(|more| {
            errors.extend(more);
            Default::default()
        });
        if !errors.is_empty() {
            return Err(errors);
        }

        // Squares that look as before keep their tile, animation included.
        let counts = plans.each_ref().map(|steps| motion::last(steps));
        let steps = |animation: usize| self.motions.get(animation).map_or(&[][..], |motion| &motion.steps);
        let retimed = (0..LETTERS.len()).any(|animation| plans[animation] != steps(animation));
        let table = |image: &Image| image.colors.iter().map(|color| nearest(*color)).collect::<Vec<u16>>();
        let mut squares = self.squares.clone();
        let mut drawn = Vec::new();
        for (layer, image) in wishes.layers.into_iter().enumerate() {
            let place = layer_name(map * 2 + layer);
            let image = image.map(|image| (image, table(image)));
            let moving: BTreeMap<(usize, usize), _> = wishes
                .moving
                .iter()
                .filter(|((id, ..), _)| id % 2 == layer)
                .map(|((_, animation, picture), image)| ((*animation, *picture), (*image, table(image))))
                .collect();
            let (mut crowded, mut torn) = (Vec::new(), Vec::new());
            for at in 0..SQUARES * SQUARES {
                let index = layer * SQUARES * SQUARES + at;
                let square = self.squares[index];
                let original = self.colors(square);
                let base = image.as_ref().map_or(original, |(image, table)| read(image, table, at));
                let mut kept = base == original;
                if kept && !retimed && moving.is_empty() {
                    continue;
                }
                let (mut pictures, mut animation) = (vec![base], None);
                for (i, count) in counts.into_iter().enumerate() {
                    let inside = self.motions.get(i).is_some_and(|motion| motion.tiles.contains(&split(square).0));
                    kept &= !inside || count != 0;
                    let mut others = Vec::new();
                    for picture in 2..=count {
                        let before = self.moving(square, i, picture);
                        let now = moving.get(&(i, picture)).map(|(image, table)| read(image, table, at));
                        let now = now.filter(|now| *now != before.unwrap_or(original));
                        kept &= now.is_none() && (!inside || before.is_some());
                        // What nobody draws follows the picture of the map.
                        others.push(now.or(before.filter(|_| base == original)).unwrap_or(base));
                    }
                    if others.iter().any(|other| *other != base) {
                        if animation.is_some() {
                            torn.push(format!("{},{}", at % SQUARES * SQUARE, at / SQUARES * SQUARE));
                        }
                        animation = Some(i);
                        pictures.truncate(1);
                        pictures.extend(others);
                    }
                }
                if kept {
                    continue;
                }
                let colors: BTreeSet<u16> = pictures.iter().flatten().flatten().copied().collect();
                if colors.len() > 15 {
                    crowded.push(format!("{},{}", at % SQUARES * SQUARE, at / SQUARES * SQUARE));
                }
                drawn.push(Drawn { index, pictures, animation, colors });
            }
            if let Some(first) = crowded.first() {
                errors.push(format!("{place}: {} squares of 8x8 pixels have more than 15 colors, the first at {first}", crowded.len()));
            }
            if let Some(first) = torn.first() {
                errors.push(format!("{place}: {} squares of 8x8 pixels move in two animations, the first at {first}", torn.len()));
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }

        let mut used = [false; TILES];
        used[0] = true;
        for motion in &self.motions {
            used.iter_mut().take(motion.tiles.end).skip(motion.tiles.start).for_each(|used| *used = true);
        }
        let changed: BTreeSet<usize> = drawn.iter().map(|drawn| drawn.index).collect();
        let mut kept = BTreeSet::new();
        for square in (0..squares.len()).filter(|index| !changed.contains(index)).map(|index| squares[index]) {
            if !kept.insert(square) {
                continue;
            }
            let (tile, bank) = split(square);
            if let Some(used) = used.get_mut(tile) {
                *used = true;
            }
            let moving = self.motions.iter().filter(|motion| motion.tiles.contains(&tile)).flat_map(|motion| {
                motion.pictures.iter().map(move |picture| &picture[tile - motion.tiles.start])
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
        order.sort_by_key(|i| std::cmp::Reverse((drawn[*i].colors.difference(&known).count(), drawn[*i].colors.len())));
        let mut places = vec![(0, BTreeMap::new()); drawn.len()];
        let mut filled = count;
        let mut homeless = Vec::new();
        for i in order {
            let Drawn { index, colors: set, .. } = &drawn[i];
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

        let paint = |look: &Look8, chosen: &BTreeMap<u16, usize>| look.map(|color| color.map_or(0, |color| chosen[&color] as u8));
        let drawn = drawn.into_iter().zip(places);
        for (mode, original) in modes.iter_mut().zip(&self.modes) {
            mode.truncate(filled.max(original.len()));
        }
        let modes = modes.into_iter().zip(&self.modes).map(|(new, old)| (new != *old).then_some(new)).collect();
        let drawn: Vec<(usize, Option<usize>, usize, Vec<Tile>)> = drawn
            .map(|(square, (bank, chosen))| {
                (square.index, square.animation, bank, square.pictures.iter().map(|look| paint(look, &chosen)).collect())
            })
            .collect();
        if retimed || drawn.iter().any(|(_, animation, ..)| animation.is_some()) {
            return self.arrange(map, &plans, drawn, modes);
        }

        let mut tiles = self.tiles.clone();
        tiles.resize(TILES.max(tiles.len()), [0; SQUARE * SQUARE]);
        let still = |tile: &usize| !self.motions.iter().any(|motion| motion.tiles.contains(tile));
        let mut numbers: HashMap<Tile, usize> = (1..TILES).filter(|n| used[*n]).filter(still).map(|n| (tiles[n], n)).collect();
        numbers.insert([0; SQUARE * SQUARE], 0);
        let mut free = (1..TILES).filter(|n| !used[*n]);
        let (mut added, mut lost) = (0, 0);
        for (index, _, bank, pictures) in drawn {
            let tile = pictures[0];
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
            squares[index] = if number == 0 { 0 } else { (number | bank << 12) as u16 };
        }
        if lost != 0 {
            return Err(vec![format!(
                "graphics/maps/{map:04}: {} new squares of 8x8 pixels, but there is room for {added}; repeat some of them",
                added + lost
            )]);
        }
        let last = (0..TILES).rev().find(|n| tiles[*n] != [0; SQUARE * SQUARE]).map_or(0, |n| n + 1);
        Ok(Change {
            tiles: (added != 0).then(|| pack(&tiles[..last])),
            squares: (squares != self.squares).then_some(squares),
            modes,
            motions: Vec::new(),
        })
    }

    /// Number all the tiles again: the empty one, those of each animation together, then the others.
    /// `drawn` has place, animation, palette and pictures of the squares that change.
    fn arrange(
        &self,
        map: usize,
        plans: &[Vec<Step>; LETTERS.len()],
        drawn: Vec<(usize, Option<usize>, usize, Vec<Tile>)>,
        modes: Vec<Option<Vec<Bank>>>,
    ) -> Result<Change, Vec<String>> {
        let blank = [0; SQUARE * SQUARE];
        // The last group does not move.
        let mut groups: [Vec<Vec<Tile>>; LETTERS.len() + 1] = Default::default();
        let mut numbers: [HashMap<Vec<Tile>, usize>; LETTERS.len() + 1] = Default::default();
        let mut add = |group: usize, pictures: Vec<Tile>| {
            let number = *numbers[group].entry(pictures.clone()).or_insert(groups[group].len());
            if number == groups[group].len() {
                groups[group].push(pictures);
            }
            Some((group, number))
        };
        let mut places: Vec<(Option<(usize, usize)>, usize)> = vec![(None, 0); self.squares.len()];
        let changed: BTreeSet<usize> = drawn.iter().map(|(index, ..)| *index).collect();
        for (index, animation, bank, pictures) in drawn {
            if animation.is_some() || pictures[0] != blank {
                places[index] = (add(animation.unwrap_or(LETTERS.len()), pictures), bank);
            }
        }
        for index in (0..self.squares.len()).filter(|index| !changed.contains(index)) {
            let (tile, bank) = split(self.squares[index]);
            let place = match self.motions.iter().position(|motion| motion.tiles.contains(&tile)) {
                _ if tile == 0 => None,
                Some(animation) => {
                    let motion = &self.motions[animation];
                    let pictures = motion.pictures.iter().take(motion::last(&plans[animation]));
                    add(animation, pictures.map(|picture| picture[tile - motion.tiles.start]).collect())
                }
                None => add(LETTERS.len(), vec![self.tiles.get(tile).copied().unwrap_or(blank)]),
            };
            places[index] = (place, bank);
        }

        let count = groups.iter().map(Vec::len).sum::<usize>();
        if count >= TILES {
            return Err(vec![format!(
                "graphics/maps/{map:04}: {count} different squares of 8x8 pixels, but a map has room for {}; repeat some of them",
                TILES - 1
            )]);
        }
        let mut tiles = vec![blank];
        let mut firsts = [0; LETTERS.len() + 1];
        for (first, group) in firsts.iter_mut().zip(&groups) {
            *first = tiles.len();
            tiles.extend(group.iter().map(|pictures| pictures[0]));
        }
        let slots = motion::slots(&self.motions);
        let mut motions = Vec::new();
        for (i, steps) in plans.iter().enumerate() {
            if !groups[i].is_empty() {
                let program = Program::new(firsts[i], steps, &groups[i]);
                let program = program.map_err(|e| vec![format!("data/map_animations.json map {map:04} {}: {e}", LETTERS[i])])?;
                motions.push((slots[i], Some(program)));
            } else if i < self.motions.len() {
                motions.push((slots[i], None));
            }
        }
        let squares = places.into_iter().map(|(place, bank)| place.map_or(0, |(group, number)| (firsts[group] + number | bank << 12) as u16));
        Ok(Change { tiles: Some(pack(&tiles)), squares: Some(squares.collect()), modes, motions })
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
        let mut motions = Vec::new();
        for (slot, link) in self.transfers.descriptor_links[map].iter().enumerate().filter_map(|(slot, link)| Some((slot, link.as_ref()?))) {
            let control = &self.transfers.controls[usize::from(link.control)];
            let source = unpack(&self.transfers.tiles[usize::from(link.tiles)].source_bytes());
            let motion = Motion::new(slot, (link.destination - VRAM) as usize / TILE_BYTES, control, &source)?;
            tiles.resize(tiles.len().max(motion.tiles.end), [0; SQUARE * SQUARE]);
            tiles[motion.tiles.clone()].copy_from_slice(&motion.pictures[0]);
            motions.push(motion);
        }
        let mut modes = vec![self.bases.entries[map].banks.clone()];
        // Color Mode values: 1 is LCD B, 2 is TV.
        modes.extend([1, 2].into_iter().filter_map(|mode| Some(self.alternates.get(map, mode)?.banks.to_vec())));
        Ok(Look { tiles, squares: self.squares(map)?, modes, motions })
    }

    pub fn export_layer(&self, id: usize) -> Result<Image, String> {
        Ok(self.look(id / 2)?.export(id % 2, None))
    }

    /// Static squares in export order. Moving tiles retain their original presentation.
    pub fn hd_layer(&self, id: usize) -> Result<Vec<Option<u16>>, String> {
        let look = self.look(id / 2)?;
        let first = id % 2 * SQUARES * SQUARES;
        Ok(look.squares[first..first + SQUARES * SQUARES].iter().map(|&entry| {
            let (tile, _) = split(entry);
            (tile != 0 && !look.motions.iter().any(|motion| motion.tiles.contains(&tile))).then_some(entry)
        }).collect())
    }

    pub fn hd_motion(&self, (layer, animation, picture): Place) -> Result<(Vec<Option<u16>>, crate::hd::MapGuard), String> {
        let look = self.look(layer / 2)?;
        let motion = look.motions.get(animation).ok_or("This map has no such animation")?;
        let index = picture.checked_sub(1).ok_or("Animation pictures start at 1")?;
        let tiles = motion.pictures.get(index).ok_or("This animation has no such picture")?;
        if motion.pictures.iter().enumerate().any(|(i, other)| i != index && other == tiles) {
            return Err("This animation has byte-identical pictures without distinct visible frame evidence".into());
        }
        let first = layer % 2 * SQUARES * SQUARES;
        let entries = look.squares[first..first + SQUARES * SQUARES].iter()
            .map(|&entry| motion.tiles.contains(&split(entry).0).then_some(entry)).collect();
        Ok((entries, crate::hd::MapGuard::Motion { start: motion.tiles.start * TILE_BYTES, bytes: pack(tiles) }))
    }
    /// The pictures from the second one, for each layer that has something that moves.
    pub fn moving_layers(&self) -> Result<Vec<Place>, String> {
        let mut places = Vec::new();
        for map in (0..self.count()).filter(|map| self.transfers.descriptor_links[*map].iter().any(Option::is_some)) {
            let look = self.look(map)?;
            for (layer, squares) in look.squares.chunks_exact(SQUARES * SQUARES).enumerate() {
                for (animation, motion) in look.motions.iter().enumerate() {
                    if squares.iter().any(|square| motion.tiles.contains(&split(*square).0)) {
                        places.extend((2..=motion.pictures.len()).map(|picture| (map * 2 + layer, animation, picture)));
                    }
                }
            }
        }
        Ok(places)
    }
    /// Where nothing moves, the picture is the one of the map.
    pub fn export_moving(&self, (id, animation, picture): Place) -> Result<Image, String> {
        Ok(self.look(id / 2)?.export(id % 2, Some((animation, picture))))
    }
    /// A layer, or with `moving` one of its moving pictures, in the colors of another value of
    /// Color Mode, 0 to 2. None when the map has colors only for the first.
    pub fn export_in_mode(&self, id: usize, moving: Option<Place>, mode: usize) -> Result<Option<Image>, String> {
        let mut look = self.look(id / 2)?;
        if mode >= look.modes.len() {
            return Ok(None);
        }
        look.modes.swap(0, mode);
        Ok(Some(look.export(id % 2, moving.map(|(_, animation, picture)| (animation, picture)))))
    }
    /// Only the maps with something that moves.
    pub fn export_motions(&self) -> Result<BTreeMap<String, Motions>, String> {
        let export = |map: usize| {
            let motions = self.look(map)?.motions.into_iter().zip(LETTERS);
            Ok((format!("{map:04}"), motions.map(|(motion, letter)| (letter.to_string(), motion.steps)).collect()))
        };
        (0..self.count()).map(export).filter(|map| !matches!(map, Ok((_, motions)) if Motions::is_empty(motions))).collect()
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
    pub fn build(
        &self,
        layers: &Layers,
        moving: &MovingLayers,
        motions: &MotionEdits,
        palettes: &PaletteEdits,
        out: &mut Extension,
    ) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        let mut changes = BTreeMap::new();
        let drawn = layers.keys().chain(moving.keys().map(|(id, ..)| id)).map(|id| id / 2);
        for map in drawn.chain(motions.keys().copied()).chain(palettes.keys().copied()).collect::<BTreeSet<_>>() {
            if map >= self.count() {
                errors.push(format!("map {map:04}: they go from 0000 to {:04}", self.count() - 1));
                continue;
            }
            let wishes = Wishes {
                layers: [0, 1].map(|layer| layers.get(&(map * 2 + layer))),
                moving: moving.range((map * 2, 0, 0)..(map * 2 + 2, 0, 0)).map(|(place, image)| (*place, image)).collect(),
                motions: motions.get(&map),
                palettes: palettes.get(&map),
            };
            match self.look(map).map_err(|e| vec![e]).and_then(|look| look.change(wishes, map)) {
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
        let mut programs = BTreeMap::new();
        for (map, (slot, program)) in changes.iter().flat_map(|(map, change)| change.motions.iter().map(|motion| (*map, motion))) {
            let [steps, tiles, destination] = motion::fields(*slot);
            let word = |field, word: u32| Segment { offset: ROOT + (map * RECORD_BYTES) as u32 + field, bytes: word.to_le_bytes().to_vec() };
            let Some(program) = program else {
                segments.extend([steps, tiles, destination].map(|field| word(field, 0)));
                continue;
            };
            for (field, bytes) in [(steps, program.control.clone()), (tiles, pack(&program.tiles))] {
                relink(&mut segments, &mut programs, out, (map, field), bytes).map_err(all)?;
            }
            segments.push(word(destination, VRAM + (program.first * TILE_BYTES) as u32));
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
