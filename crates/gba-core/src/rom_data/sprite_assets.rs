//! Editable sprites of units and weapons: one sheet of frames per sprite, and compilation of
//! edited sheets into asset-pack segments. Format: docs/asset_pack.md.
use super::obj_lists::List;
use super::palette_assets;
use super::portrait_assets::Image;
use super::unit_obj_initial_pose::{DIRECTORY, OBJECT_BASE, PIXEL_BASE};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "ffta-sprites-1";
pub const COUNT: usize = 248;
/// Frames in a row of a sheet.
const COLUMNS: usize = 16;
const COLORS: usize = 16;
/// Extra color of a sheet: the places where the game has no pixels for that frame.
const OUTSIDE: u8 = COLORS as u8;
const OUTSIDE_COLOR: [u8; 3] = [96, 0, 96];
const GUEST_ROM: u32 = 0x0800_0000;
/// Pointers to the animations of every sprite, then the directory itself.
const INDEX: u32 = 0x371494;
const DIRECTORY_END: u32 = DIRECTORY + COUNT as u32 * 4;
const END: u32 = 0xae6dac;
const SEQUENCES: u32 = 0xa512a0;
/// The places that hold data; what is left between animations is alignment.
const AREAS: [(u32, u32); 2] = [(INDEX, DIRECTORY_END), (PIXEL_BASE, END)];
/// Piece sizes in tiles, by shape and size code.
const SIZES: [[(usize, usize); 4]; 3] = [
    [(1, 1), (2, 2), (4, 4), (8, 8)],
    [(2, 1), (4, 1), (4, 2), (8, 4)],
    [(1, 2), (1, 4), (2, 4), (4, 8)],
];
const TILE_BYTES: usize = 32;

/// Sheets by sprite number.
pub type Sheets = BTreeMap<usize, Image>;

/// The bytes of the sprite archive, joined from the resources of a dataset.
pub struct Source(Vec<(u32, Vec<u8>)>);
impl Source {
    /// `spans` are ROM offsets with their bytes; other parts of the ROM are ignored.
    pub fn new(spans: impl IntoIterator<Item = (u32, Vec<u8>)>) -> Result<Self, String> {
        let mut areas: Vec<_> = AREAS.map(|(start, end)| (start, vec![0; (end - start) as usize])).into();
        let mut known: Vec<_> = areas.iter().map(|(_, bytes)| vec![false; bytes.len()]).collect();
        for (at, bytes) in spans {
            for ((start, area), known) in areas.iter_mut().zip(&mut known) {
                for (i, byte) in bytes.iter().enumerate() {
                    if let Some(place) = (at as usize + i).checked_sub(*start as usize).filter(|p| *p < area.len()) {
                        area[place] = *byte;
                        known[place] = true;
                    }
                }
            }
        }
        // Animations are read by count, so only their alignment may be missing.
        for ((start, _), known) in areas.iter().zip(&known) {
            let missing = known.iter().position(|known| !known).map(|i| start + i as u32);
            if let Some(at) = missing.filter(|at| *at < SEQUENCES - 4) {
                return Err(format!("The dataset has no sprite data at {at:#x}"));
            }
        }
        Ok(Self(areas))
    }
    fn bytes(&self, at: u32, length: usize) -> Result<&[u8], String> {
        self.0
            .iter()
            .find_map(|(start, area)| {
                let from = at.checked_sub(*start)? as usize;
                area.get(from..from + length)
            })
            .ok_or_else(|| format!("no sprite data at {at:#x}"))
    }
    fn half(&self, at: u32) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.bytes(at, 2)?.try_into().unwrap()))
    }
    fn word(&self, at: u32) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.bytes(at, 4)?.try_into().unwrap()))
    }
}

/// Who shows a sprite, and the palette used for its sheet.
pub struct User {
    pub sprite: usize,
    pub name: String,
    pub palette: String,
}

/// What a sheet contains. Shown to the reader, not editable here.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Info {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub used_by: Vec<String>,
    /// Another number with the same animations and the same sheet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub same_as: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub palette: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frames: Option<usize>,
    /// Width and height of a frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_size: Option<[usize; 2]>,
    /// The point of a frame that stands on the unit's place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<[i32; 2]>,
    /// Frames of this sheet that other sprites show too.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shared_frames: Vec<usize>,
    /// Frames of other sheets that this sprite shows.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub borrows: BTreeMap<String, Vec<usize>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Details {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sprites: BTreeMap<String, Info>,
}

struct Frame {
    offset: u32,
    tiles: Vec<u8>,
    /// Each pixel of the tiles: its place relative to the origin, in storage order.
    places: Vec<(i32, i32)>,
}
impl Frame {
    fn read(source: &Source, pixels: u32, list: u32) -> Result<Self, String> {
        let list = OBJECT_BASE.checked_add(list).ok_or("invalid sprite pieces")?;
        let length = 2 + 6 * usize::from(source.half(list)?);
        let list = List::decode(list, source.bytes(list, length)?)?;
        let mut places = Vec::new();
        for piece in &list.objects {
            let sizes = SIZES.get(usize::from(piece.shape)).ok_or("unknown sprite piece")?;
            let (columns, rows) = sizes[usize::from(piece.size)];
            if piece.transform != 0 || piece.color_256 || piece.affine_mode != 0 {
                return Err("a sprite piece is not plain".into());
            }
            places.extend((0..columns * rows * 64).map(|i| {
                let (tile, pixel) = (i / 64, i % 64);
                (
                    i32::from(piece.x) + (tile % columns * 8 + pixel % 8) as i32,
                    i32::from(piece.y) + (tile / columns * 8 + pixel / 8) as i32,
                )
            }));
        }
        let offset = PIXEL_BASE.checked_add(pixels).ok_or("invalid sprite pixels")?;
        let tiles = source.bytes(offset, places.len() / 64 * TILE_BYTES)?.to_vec();
        Ok(Self { offset, tiles, places })
    }
    fn color(&self, pixel: usize) -> u8 {
        self.tiles[pixel / 2] >> (pixel % 2 * 4) & 15
    }
}

#[derive(Default)]
struct Sprite {
    frames: Vec<Frame>,
    left: i32,
    top: i32,
    width: usize,
    height: usize,
    /// Number and name of its palette.
    palette: usize,
    info: Info,
}
impl Sprite {
    fn size(&self) -> (usize, usize) {
        (self.width * self.frames.len().min(COLUMNS), self.height * self.frames.len().div_ceil(COLUMNS))
    }
    /// Where the pixels of a frame are on the sheet.
    fn sheet_places<'a>(&'a self, number: usize) -> impl Iterator<Item = usize> + 'a {
        let (x, y) = (number % COLUMNS * self.width, number / COLUMNS * self.height);
        let line = self.size().0;
        self.frames[number].places.iter().map(move |&(left, top)| {
            (y + (top - self.top) as usize) * line + x + (left - self.left) as usize
        })
    }
    fn pixels(&self) -> Vec<u8> {
        let (width, height) = self.size();
        let mut pixels = vec![OUTSIDE; width * height];
        for (number, frame) in self.frames.iter().enumerate() {
            for (i, at) in self.sheet_places(number).enumerate() {
                // Where two pieces meet, the first one is in front.
                if matches!(pixels[at], 0 | OUTSIDE) {
                    pixels[at] = frame.color(i);
                }
            }
        }
        // Free places after the last frame.
        for at in 0..pixels.len() {
            let number = at / width / self.height * COLUMNS + at % width / self.width;
            if number >= self.frames.len() {
                pixels[at] = 0;
            }
        }
        pixels
    }
}

pub struct Sprites {
    sprites: Vec<Sprite>,
    /// Name and colors, as LCD A shows them.
    palettes: Vec<(String, [u16; COLORS])>,
}

impl Sprites {
    /// The first of `palettes` serves the sprites whose users name none of them.
    pub fn new(source: &Source, users: &[User], palettes: Vec<(String, [u16; COLORS])>) -> Result<Self, String> {
        let roots = (0..COUNT as u32)
            .map(|id| Ok(source.word(DIRECTORY + id * 4)?.wrapping_sub(GUEST_ROM)))
            .collect::<Result<Vec<u32>, String>>()?;
        let mut ends: BTreeSet<u32> = roots.iter().copied().collect();
        ends.insert(DIRECTORY);
        let mut sprites: Vec<Sprite> = Vec::new();
        // Pixels to the sheet that has them.
        let mut owners: BTreeMap<u32, (usize, usize)> = BTreeMap::new();
        for (id, &root) in roots.iter().enumerate() {
            let place = |error| format!("sprite {id:04}: {error}");
            let mut sprite = Sprite::default();
            for user in users.iter().filter(|user| user.sprite == id) {
                if !sprite.info.used_by.contains(&user.name) {
                    sprite.info.used_by.push(user.name.clone());
                }
            }
            if let Some(first) = roots[..id].iter().position(|other| *other == root) {
                sprite.info.same_as = Some(format!("{first:04}"));
                sprites.push(sprite);
                continue;
            }
            let end = *ends.range(root + 1..).next().ok_or_else(|| place("invalid animations".into()))?;
            for (pixels, list) in used_frames(source, root, end).map_err(place)? {
                if let Some(&(owner, number)) = owners.get(&pixels) {
                    if owner != id {
                        sprite.info.borrows.entry(format!("{owner:04}")).or_default().push(number);
                        let shared = &mut sprites[owner].info.shared_frames;
                        if !shared.contains(&number) {
                            shared.push(number);
                        }
                    }
                    continue;
                }
                owners.insert(pixels, (id, sprite.frames.len()));
                sprite.frames.push(Frame::read(source, pixels, list).map_err(place)?);
            }
            sprite.info.borrows.values_mut().for_each(|frames| frames.sort_unstable());
            if !sprite.frames.is_empty() {
                let places = || sprite.frames.iter().flat_map(|frame| &frame.places);
                let (left, right) = (places().map(|p| p.0).min(), places().map(|p| p.0).max());
                let (top, bottom) = (places().map(|p| p.1).min(), places().map(|p| p.1).max());
                let (Some(left), Some(right), Some(top), Some(bottom)) = (left, right, top, bottom) else {
                    return Err(place("empty frames".into()));
                };
                let wanted = users.iter().filter(|user| user.sprite == id);
                let palette = wanted.filter_map(|user| palettes.iter().position(|(name, _)| *name == user.palette)).next();
                let palette = palette.unwrap_or(0);
                (sprite.left, sprite.top) = (left, top);
                (sprite.width, sprite.height) = ((right - left + 1) as usize, (bottom - top + 1) as usize);
                sprite.palette = palette;
                sprite.info.palette = palettes.get(palette).map(|(name, _)| name.clone());
                sprite.info.frames = Some(sprite.frames.len());
                sprite.info.frame_size = Some([sprite.width, sprite.height]);
                sprite.info.origin = Some([-left, -top]);
            }
            sprites.push(sprite);
        }
        sprites.iter_mut().for_each(|sprite| sprite.info.shared_frames.sort_unstable());
        if palettes.is_empty() {
            return Err("no palette for the sprites".into());
        }
        Ok(Self { sprites, palettes })
    }

    /// Numbers of the sprites with a sheet.
    pub fn sheets(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.sprites.len()).filter(|id| !self.sprites[*id].frames.is_empty())
    }

    /// Width and height of the frames on a sheet.
    pub fn frame_size(&self, id: usize) -> Option<(usize, usize)> {
        self.sprites.get(id).filter(|sprite| !sprite.frames.is_empty()).map(|sprite| (sprite.width, sprite.height))
    }

    fn colors(&self, sprite: &Sprite) -> Vec<[u8; 3]> {
        let words = &self.palettes[sprite.palette].1;
        std::iter::once([0; 3])
            .chain(words[1..].iter().map(|word| palette_assets::rgb(*word)))
            .chain([OUTSIDE_COLOR])
            .collect()
    }

    pub fn export_sheet(&self, id: usize) -> Option<Image> {
        let sprite = self.sprites.get(id).filter(|sprite| !sprite.frames.is_empty())?;
        let (width, height) = sprite.size();
        Some(Image { width, height, colors: self.colors(sprite), pixels: sprite.pixels() })
    }

    pub fn export_details(&self) -> Details {
        let sprites = self.sprites.iter().enumerate();
        Details { sprites: sprites.map(|(id, sprite)| (format!("{id:04}"), sprite.info.clone())).collect() }
    }

    pub fn build(&self, sheets: &Sheets, details: &Details) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        for (&id, sheet) in sheets {
            match self.build_sheet(id, sheet) {
                Ok(changed) => segments.extend(changed),
                Err(error) => errors.push(format!("{}: {error}", sheet_name(id))),
            }
        }
        for (id, given) in &details.sprites {
            let known = id.parse().ok().filter(|n| format!("{n:04}") == *id).and_then(|n: usize| self.sprites.get(n));
            if known.map(|sprite| &sprite.info) != Some(given) {
                errors.push(format!("data/sprites.json sprite {id}: this file only describes the sheets and cannot be edited"));
            }
        }
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }

    fn build_sheet(&self, id: usize, sheet: &Image) -> Result<Vec<Segment>, String> {
        let sprite = self.sprites.get(id).ok_or_else(|| format!("sprites go from 0000 to {:04}", COUNT - 1))?;
        if sprite.frames.is_empty() {
            let other = sprite.info.same_as.as_ref().or_else(|| sprite.info.borrows.keys().next());
            return Err(format!("this sprite has no sheet; its frames are in {}", other.map_or("another one", |o| o)));
        }
        let (width, height) = sprite.size();
        if (sheet.width, sheet.height) != (width, height) || sheet.pixels.len() != width * height {
            return Err(format!("the sheet must stay {width}x{height}, not {}x{}", sheet.width, sheet.height));
        }
        let original = sprite.pixels();
        let palette = &self.palettes[sprite.palette].0;
        let pixels = numbers(&self.colors(sprite), sheet, &original).map_err(|e| format!("palette {palette}: {e}"))?;
        let mut usable = vec![false; pixels.len()];
        (0..sprite.frames.len()).for_each(|number| sprite.sheet_places(number).for_each(|at| usable[at] = true));
        let mut outside = BTreeSet::new();
        for (at, _) in pixels.iter().enumerate().filter(|(at, color)| !usable[*at] && !matches!(**color, 0 | OUTSIDE)) {
            outside.insert(at / width / sprite.height * COLUMNS + at % width / sprite.width);
        }
        if let Some(first) = outside.first() {
            return Err(format!(
                "{} frame(s) have pixels outside their area, the dark purple one; the first is frame {first} (row {}, column {}, counted from 0)",
                outside.len(), first / COLUMNS, first % COLUMNS
            ));
        }
        let mut segments = Vec::new();
        for (number, frame) in sprite.frames.iter().enumerate() {
            let mut tiles = frame.tiles.clone();
            for (i, at) in sprite.sheet_places(number).enumerate().filter(|(_, at)| pixels[*at] != original[*at]) {
                let color = if pixels[at] == OUTSIDE { 0 } else { pixels[at] };
                let shift = i % 2 * 4;
                tiles[i / 2] = tiles[i / 2] & !(15 << shift) | color << shift;
            }
            if tiles != frame.tiles {
                segments.push(Segment { offset: frame.offset, bytes: tiles });
            }
        }
        Ok(segments)
    }
}

/// Color numbers of an edited picture for the colors in `table`. An editor may have changed the
/// numbers or saved true color.
pub(super) fn numbers(table: &[[u8; 3]], image: &Image, original: &[u8]) -> Result<Vec<u8>, String> {
    let words = |colors: &[[u8; 3]]| colors.iter().map(|color| palette_assets::nearest(*color)).collect::<Vec<_>>();
    let (table, colors) = (words(table), words(&image.colors));
    let drawn: BTreeSet<u8> = image.pixels.iter().copied().filter(|&v| v != 0).collect();
    if drawn.iter().all(|&v| usize::from(v) < table.len() && colors.get(usize::from(v)) == table.get(usize::from(v))) {
        return Ok(image.pixels.clone());
    }
    let mut unknown = BTreeMap::new();
    let mut pixels = vec![0; image.pixels.len()];
    for (at, &value) in image.pixels.iter().enumerate().filter(|(_, v)| **v != 0) {
        let color = *colors.get(usize::from(value)).ok_or("a pixel has no color")?;
        let kept = usize::from(original[at]);
        // Equal colors of a palette can differ in another one, so the old number comes first.
        let found = (kept != 0 && table[kept] == color).then_some(kept);
        match found.or_else(|| (1..table.len()).find(|&i| table[i] == color)) {
            Some(found) => pixels[at] = found as u8,
            None => *unknown.entry(image.colors[usize::from(value)]).or_insert(0) += 1,
        }
    }
    match unknown.iter().max_by_key(|(_, count)| **count) {
        Some((&[red, green, blue], count)) => Err(format!(
            "{} color(s) are not in the palette; the most used is #{red:02x}{green:02x}{blue:02x}, on {count} pixel(s)",
            unknown.len()
        )),
        None => Ok(pixels),
    }
}

/// Pixels and pieces of every picture that the animations of a sprite show, in their order.
fn used_frames(source: &Source, root: u32, end: u32) -> Result<Vec<(u32, u32)>, String> {
    let (mut frames, mut seen) = (Vec::new(), BTreeMap::new());
    for at in (root..end).step_by(4) {
        let sequence = source.word(at)?;
        if sequence == 0 {
            continue;
        }
        let sequence = sequence.wrapping_sub(GUEST_ROM);
        for i in 0..u32::from(source.half(sequence)?) {
            let step = sequence + 4 + 20 * i;
            // Other steps are commands.
            if source.bytes(step + 9, 1)? != [1] {
                continue;
            }
            let (pixels, list) = (source.word(step)?, source.word(step + 4)?);
            match seen.insert(pixels, list) {
                None => frames.push((pixels, list)),
                Some(before) if before == list => {}
                Some(_) => return Err("one picture has two shapes".into()),
            }
        }
    }
    Ok(frames)
}

pub fn sheet_name(id: usize) -> String {
    format!("graphics/sprites/{id:04}.png")
}

#[cfg(test)]
#[path = "sprite_assets_tests.rs"]
mod tests;
