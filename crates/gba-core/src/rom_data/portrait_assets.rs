//! Editable portraits: one picture per file with its own colors, the palettes of every color
//! mode, and compilation of edits into asset-pack segments. Format: docs/asset_pack.md.
use super::indexed_graphics::IndexedGraphics;
use super::metadata14::Metadata14;
use super::obj_graphics::Graphics;
use super::obj_lists::{Lists, Object};
use super::palette_assets::{self, Palette, Palettes};
use super::record_assets::JOBS;
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "ffta-portraits-1";
pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 104;
pub const COUNT: usize = 103;
pub const PALETTE_COUNT: usize = 165;
pub const ADDITIONAL_COUNT: usize = 256 - PALETTE_COUNT;
/// Color 0 is transparent and the game fills the other 47.
const COLORS: usize = 48;
/// Portrait pixels select colors from here on in the 256-color sprite palette.
const FIRST_COLOR: u8 = 96;
/// Sprite memory and the buffers of every screen hold 64 tiles; no original list has more
/// than eight pieces.
const MAX_TILES: usize = 64;
const MAX_PIECES: usize = 8;
const TILE_BYTES: usize = 64;
const GUEST_ROM: u32 = 0x0800_0000;
/// Literals with the address of the piece-list directory.
const LIST_LITERALS: [u32; 2] = [0xcf378, 0xcf3ac];
const TILE_LITERALS: [u32; 4] = [0xcf258, 0xcf294, 0xcf2bc, 0xcf300];
const PALETTE_LITERALS: [u32; 3] = [0xcf354, 0xcf340, 0xcf330];
/// Piece sizes in tiles, by shape and size code.
const SIZES: [[(usize, usize); 4]; 3] = [
    [(1, 1), (2, 2), (4, 4), (8, 8)],
    [(2, 1), (4, 1), (4, 2), (8, 4)],
    [(1, 2), (1, 4), (2, 4), (4, 8)],
];

/// An indexed picture. Color 0 stands for every transparent pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub colors: Vec<[u8; 3]>,
    pub pixels: Vec<u8>,
}
impl Image {
    /// Whether two pictures show the same, whatever the numbers of their colors.
    pub fn looks_like(&self, other: &Image) -> bool {
        let visible = |image: &Image, value: u8| {
            (value != 0).then(|| image.colors.get(usize::from(value)).map(|c| palette_assets::nearest(*c)))
        };
        (self.width, self.height) == (other.width, other.height)
            && self.pixels.iter().zip(&other.pixels).all(|(a, b)| visible(self, *a) == visible(other, *b))
    }
    /// Add empty rows at the bottom up to a height.
    pub fn grow(&mut self, height: usize) {
        self.height = self.height.max(height);
        self.pixels.resize(self.width * self.height, 0);
    }
    /// The rectangle at a place, cut at the edges.
    pub fn part(&self, x: usize, y: usize, (width, height): (usize, usize)) -> Image {
        let (width, height) = (width.min(self.width - x), height.min(self.height - y));
        let rows = self.pixels.chunks_exact(self.width).skip(y).take(height);
        Image { width, height, colors: self.colors.clone(), pixels: rows.flat_map(|row| &row[x..x + width]).copied().collect() }
    }
    /// Copy a smaller picture to a place, adding its colors where they are missing.
    pub fn draw(&mut self, x: usize, y: usize, part: &Image) {
        for (i, &value) in part.pixels.iter().enumerate() {
            let color = part.colors.get(usize::from(value)).copied().unwrap_or_default();
            let number = match value {
                0 => 0,
                _ => (1..self.colors.len()).find(|&i| palette_assets::nearest(self.colors[i]) == palette_assets::nearest(color)).unwrap_or_else(|| {
                    self.colors.push(color);
                    self.colors.len() - 1
                }),
            };
            self.pixels[(y + i / part.width) * self.width + x + i % part.width] = number as u8;
        }
    }
}
pub type Images = BTreeMap<usize, Image>;

/// Who uses a portrait and with which palettes. Shown to the reader, not editable here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub used_by: Vec<String>,
    pub palettes: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Details {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub portraits: BTreeMap<String, Usage>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub palettes: Palettes,
}

/// A rectangle of tiles inside the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Piece {
    x: usize,
    y: usize,
    shape: usize,
    size: usize,
}
impl Piece {
    fn tiles(&self) -> (usize, usize) {
        SIZES[self.shape][self.size]
    }
    /// Picture position of each pixel, in the order the sprite hardware reads them.
    fn pixels(self) -> impl Iterator<Item = usize> {
        let (columns, rows) = self.tiles();
        (0..columns * rows * TILE_BYTES).map(move |i| {
            let (tile, pixel) = (i / TILE_BYTES, i % TILE_BYTES);
            let x = self.x + tile % columns * 8 + pixel % 8;
            let y = self.y + tile / columns * 8 + pixel / 8;
            y * WIDTH + x
        })
    }
}

struct Portrait {
    tiles: Vec<u8>,
    pieces: Vec<Piece>,
    list: Vec<u8>,
    /// Palette numbers, the first user's own colors first.
    palettes: Vec<usize>,
    used_by: Vec<String>,
}
impl Portrait {
    /// Color numbers of the whole picture.
    fn pixels(&self) -> Vec<u8> {
        let mut pixels = vec![0; WIDTH * HEIGHT];
        let positions = self.pieces.iter().flat_map(|piece| piece.pixels());
        for (at, value) in positions.zip(&self.tiles) {
            pixels[at] = value.saturating_sub(FIRST_COLOR);
        }
        pixels
    }
}

pub struct Portraits {
    directory: u32,
    tile_sources: Vec<u32>,
    portraits: Vec<Portrait>,
    /// By color mode, then palette: the address of the palette's entry and its colors.
    archives: [u32; 3],
    palettes: [Vec<[u16; COLORS]>; 3],
}

impl Portraits {
    /// `job_name` and `story_name` give the labels of the users.
    pub fn new(
        graphics: &Graphics,
        lists: &Lists,
        indexed: &IndexedGraphics,
        jobs: &[u8],
        characters: &Metadata14,
        job_name: impl Fn(usize) -> Result<String, String>,
        story_name: impl Fn(usize) -> Result<String, String>,
    ) -> Result<Self, String> {
        let archive = graphics.relative_archive.as_ref().ok_or("The dataset has no portrait graphics")?;
        let directory = lists.battle_directory.as_ref().ok_or("The dataset has no portrait lists")?;
        let books = indexed.color_archives.as_ref().filter(|books| books.len() == 3);
        let books = books.ok_or("The dataset has no portrait palettes")?;
        let mut users = vec![(Vec::new(), Vec::new()); COUNT];
        let mut add = |picture: u8, palettes: [u8; 2], name: String| {
            // Nameless rows and people without a portrait hold zeros.
            if let Some((names, used)) = users.get_mut(usize::from(picture)) {
                if palettes != [0, 0] && name != "-" && !names.contains(&name) {
                    names.push(name);
                }
                for palette in palettes.map(usize::from) {
                    if palettes != [0, 0] && !used.contains(&palette) {
                        used.push(palette);
                    }
                }
            }
        };
        for (id, job) in jobs.chunks_exact(JOBS.record_bytes).enumerate() {
            add(job[0x0d], [job[0x0e], job[0x0f]], job_name(id)?);
        }
        for character in &characters.records {
            let name = match character.byte00 {
                0 => format!("character {:04}", character.id),
                entry => story_name(entry.into())?,
            };
            add(character.byte0b, character.bytes0c_0d, name);
        }
        let portraits = archive
            .banks
            .iter()
            .zip(&directory.offsets)
            .zip(users)
            .map(|((bank, offset), (used_by, palettes))| {
                let at = directory.source_offset + 4 + u32::from(*offset);
                let list = lists.lists.iter().find(|l| l.source_offset == at).ok_or("missing list")?;
                let pieces = list.objects.iter().map(piece).collect::<Result<Vec<_>, _>>()?;
                let tiles = bank.decoded_bytes();
                let used: usize = pieces.iter().map(|p| p.tiles().0 * p.tiles().1 * TILE_BYTES).sum();
                if used != tiles.len() || palettes.is_empty() {
                    return Err("unexpected picture layout".to_string());
                }
                Ok(Portrait { tiles, pieces, list: list.source_bytes()?, palettes, used_by })
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("portraits: {e}"))?;
        let mut palettes: [Vec<_>; 3] = Default::default();
        for (book, palettes) in books.iter().zip(&mut palettes) {
            for program in &book.programs {
                let bytes = program.decoded_bytes();
                let words: Vec<_> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                palettes.push(words.try_into().map_err(|_| "portrait palettes: unexpected size")?);
            }
        }
        let count = palettes[0].len();
        if portraits.len() != COUNT
            || count != PALETTE_COUNT
            || palettes.iter().any(|book| book.len() != count)
            || portraits.iter().flat_map(|p| &p.palettes).any(|&p| p >= count)
        {
            return Err("portraits: unexpected count".into());
        }
        Ok(Self {
            directory: archive.source_offset,
            tile_sources: archive.banks.iter().map(|bank| bank.source_offset).collect(),
            portraits,
            archives: std::array::from_fn(|i| books[i].source_offset),
            palettes,
        })
    }

    /// The colors drawn in an exported picture: its first palette, as LCD A shows it. The
    /// extra last color belongs to the next palette row, and one original picture uses it.
    fn colors(&self, portrait: &Portrait) -> Vec<[u8; 3]> {
        let words = &self.palettes[0][portrait.palettes[0]];
        std::iter::once([0; 3])
            .chain(words[1..].iter().map(|w| palette_assets::rgb(*w)))
            .chain([[0; 3]])
            .collect()
    }

    pub fn export_image(&self, id: usize) -> Option<Image> {
        let portrait = self.portraits.get(id)?;
        let pixels = portrait.pixels();
        let mut colors = self.colors(portrait);
        if !pixels.contains(&(COLORS as u8)) {
            colors.truncate(COLORS);
        }
        Some(Image { width: WIDTH, height: HEIGHT, colors, pixels })
    }

    fn usage(&self) -> BTreeMap<String, Usage> {
        let usage = |p: &Portrait| Usage {
            used_by: p.used_by.clone(),
            palettes: p.palettes.iter().map(|p| format!("{p:04}")).collect(),
        };
        self.portraits.iter().enumerate().map(|(i, p)| (format!("{i:04}"), usage(p))).collect()
    }

    pub fn export_details(&self) -> Details {
        let colors = |mode: usize, id: usize| Some(palette_assets::texts(&self.palettes[mode][id]));
        let palettes = (0..self.palettes[0].len())
            .map(|id| {
                let palette =
                    Palette { all: None, lcd_a: colors(0, id), lcd_b: colors(1, id), tv: colors(2, id) };
                (format!("{id:04}"), palette)
            })
            .collect();
        Details { portraits: self.usage(), palettes }
    }

    pub fn build(
        &self,
        images: &Images,
        details: &Details,
        out: &mut Extension,
    ) -> Result<Vec<Segment>, Vec<String>> {
        self.build_with_additions(images, details, &[], out)
    }

    pub fn build_with_additions(
        &self,
        images: &Images,
        details: &Details,
        added: &[(&str, &Image)],
        out: &mut Extension,
    ) -> Result<Vec<Segment>, Vec<String>> {
        if added.len() > ADDITIONAL_COUNT {
            return Err(vec![format!("A profile can add at most {ADDITIONAL_COUNT} portraits")]);
        }
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        let mut palettes = self.palettes.clone();
        let mut lists = BTreeMap::new();
        let mut tile_sources = self.tile_sources.clone();
        for (&id, image) in images {
            let result = self.build_image(id, image, &mut palettes).and_then(|(pixels, pieces)| {
                let portrait = &self.portraits[id];
                if pixels == portrait.pixels() {
                    return Ok(());
                }
                let tiles: Vec<u8> = pieces.iter().flat_map(|p| p.pixels()).map(|at| pixels[at]).collect();
                let tiles: Vec<u8> =
                    tiles.iter().map(|&v| if v == 0 { 0 } else { v + FIRST_COLOR }).collect();
                let moved = out.add(&mut segments, compress(&tiles))?;
                let entry = self.directory + 4;
                if added.is_empty() {
                    segments.push(word(entry + id as u32 * 4, moved - entry));
                }
                tile_sources[id] = moved;
                if pieces != portrait.pieces {
                    lists.insert(id, list(&pieces));
                }
                Ok(())
            });
            if let Err(error) = result {
                errors.push(format!("{}: {error}", image_name(id)));
            }
        }
        self.check_usage(details, &mut errors);
        self.edit_palettes(details, &mut palettes, &mut errors);
        for &(name, image) in added {
            let result = encode_added(image).and_then(|(tiles, pieces, palette)| {
                let offset = out.add(&mut segments, compress(&tiles))?;
                lists.insert(tile_sources.len(), list(&pieces));
                tile_sources.push(offset);
                for book in &mut palettes {
                    book.push(palette);
                }
                Ok(())
            });
            if let Err(error) = result {
                errors.push(format!("Portrait {name}: {error}"));
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        self.move_lists(&lists, tile_sources.len(), out, &mut segments)
            .map_err(|error| vec![format!("graphics/portraits: {error}")])?;
        if !added.is_empty() {
            let base = out.next() + 4;
            let mut directory = vec![4, 0];
            directory.extend((tile_sources.len() as u16).to_le_bytes());
            directory.extend(tile_sources.into_iter().flat_map(|source| source.wrapping_sub(base).to_le_bytes()));
            let moved = out.add(&mut segments, directory).map_err(|error| vec![error])?;
            segments.extend(TILE_LITERALS.map(|literal| word(literal, GUEST_ROM + moved)));
            for (book, literal) in palettes.iter().zip(PALETTE_LITERALS) {
                let moved = out.add(&mut segments, pack_palette_book(book)).map_err(|error| vec![error])?;
                segments.push(word(literal, GUEST_ROM + moved));
            }
            return Ok(segments);
        }
        for (mode, book) in palettes.iter().enumerate() {
            for (id, colors) in book.iter().enumerate().filter(|(id, c)| **c != self.palettes[mode][*id]) {
                // One run of literal bytes; the archive's offsets are big-endian.
                let mut program = vec![0x80 | (COLORS * 2 - 1) as u8];
                program.extend(colors.iter().flat_map(|c| c.to_le_bytes()));
                match out.add(&mut segments, program) {
                    Ok(moved) => segments.push(Segment {
                        offset: self.archives[mode] + 8 + id as u32 * 4,
                        bytes: (moved - self.archives[mode]).to_be_bytes().to_vec(),
                    }),
                    Err(error) => errors.push(format!("data/portraits.json palette {id:04}: {error}")),
                }
            }
        }
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }

    fn check_usage(&self, details: &Details, errors: &mut Vec<String>) {
        let usage = self.usage();
        for (id, given) in &details.portraits {
            if usage.get(id) != Some(given) {
                errors.push(format!(
                    "data/portraits.json portrait {id}: this part only shows who uses the picture; \
                     edit data/jobs.json or data/characters.json"
                ));
            }
        }
    }

    /// Colors written in the file win over the ones a picture brought.
    fn edit_palettes(
        &self,
        details: &Details,
        palettes: &mut [Vec<[u16; COLORS]>; 3],
        errors: &mut Vec<String>,
    ) {
        for (key, edit) in &details.palettes {
            let place = format!("data/portraits.json palette {key}");
            let id = key.parse::<usize>().ok();
            let Some(id) = id.filter(|id| *id < self.palettes[0].len() && format!("{id:04}") == *key) else {
                errors.push(format!("{place}: they go from 0000 to {:04}", self.palettes[0].len() - 1));
                continue;
            };
            let before = errors.len();
            for (mode, label, colors) in edit.modes() {
                let original = &self.palettes[mode][id];
                match palette_assets::parse(colors, original) {
                    Ok(words) => {
                        for (i, word) in words.into_iter().enumerate().filter(|(i, w)| *w != original[*i]) {
                            palettes[mode][id][i] = word;
                        }
                    }
                    Err(error) => errors.push(format!("{place}: {label} {error}")),
                }
            }
            errors[before..].sort();
            errors.dedup();
        }
    }

    /// Color numbers and pieces of an edited picture. New colors go into `palettes`.
    fn build_image(
        &self,
        id: usize,
        image: &Image,
        palettes: &mut [Vec<[u16; COLORS]>; 3],
    ) -> Result<(Vec<u8>, Vec<Piece>), String> {
        let portrait =
            self.portraits.get(id).ok_or_else(|| format!("portraits go from 0000 to {:04}", COUNT - 1))?;
        if (image.width, image.height) != (WIDTH, HEIGHT) || image.pixels.len() != WIDTH * HEIGHT {
            return Err(format!(
                "the picture must stay {WIDTH}x{HEIGHT}, not {}x{}",
                image.width, image.height
            ));
        }
        let five = |color: [u8; 3]| palette_assets::nearest(color);
        let original = portrait.pixels();
        let table: Vec<u16> = self.colors(portrait).into_iter().map(five).collect();
        let colors: Vec<u16> = image.colors.iter().copied().map(five).collect();
        let drawn: BTreeSet<u8> = image.pixels.iter().copied().filter(|&v| v != 0).collect();
        // An untouched color table means that the numbers are the author's choice.
        let same_table = drawn.iter().all(|&v| colors.get(usize::from(v)) == table.get(usize::from(v)));
        let mut pixels = vec![0; WIDTH * HEIGHT];
        if same_table {
            pixels.copy_from_slice(&image.pixels);
        } else {
            // Match by color: keep the number of a pixel whose color did not change, then use
            // the first equal color. The remaining colors take the numbers left free.
            let mut new = BTreeMap::new();
            for (at, &value) in image.pixels.iter().enumerate().filter(|(_, v)| **v != 0) {
                let color = *colors.get(usize::from(value)).ok_or("a pixel has no color")?;
                let kept = usize::from(original[at]);
                let found = if kept != 0 && table[kept] == color {
                    Some(kept)
                } else {
                    (1..COLORS).find(|&i| table[i] == color)
                };
                match found {
                    Some(found) => pixels[at] = found as u8,
                    None => {
                        new.entry(color).or_insert_with(Vec::new).push(at);
                    }
                }
            }
            let used: BTreeSet<u8> = pixels.iter().copied().collect();
            let mut free = (1..COLORS as u8).filter(|i| !used.contains(i));
            let total = new.len() + used.iter().filter(|&&i| i != 0).count();
            for (color, places) in new {
                let number = free
                    .next()
                    .ok_or_else(|| format!("the picture has {total} colors; the limit is {}", COLORS - 1))?;
                for at in places {
                    pixels[at] = number;
                }
                for palette in &portrait.palettes {
                    for book in palettes.iter_mut() {
                        book[*palette][usize::from(number)] = color;
                    }
                }
            }
        }
        let pieces = if covers(&portrait.pieces, &pixels) { portrait.pieces.clone() } else { cut(&pixels)? };
        Ok((pixels, pieces))
    }

    /// The original directory has 16-bit offsets, so a changed list moves all of them to a
    /// copy with 32-bit offsets.
    fn move_lists(
        &self,
        changed: &BTreeMap<usize, Vec<u8>>,
        count: usize,
        out: &mut Extension,
        segments: &mut Vec<Segment>,
    ) -> Result<(), String> {
        if changed.is_empty() {
            return Ok(());
        }
        let mut bytes = vec![4, 0];
        bytes.extend((count as u16).to_le_bytes());
        let mut body: Vec<u8> = Vec::new();
        for id in 0..count {
            bytes.extend(((count * 4 + body.len()) as u32).to_le_bytes());
            let pieces = changed.get(&id).or_else(|| self.portraits.get(id).map(|p| &p.list))
                .ok_or("Missing portrait piece list")?;
            body.extend(pieces);
        }
        bytes.extend(body);
        let moved = out.add(segments, bytes)?;
        segments.extend(LIST_LITERALS.map(|literal| word(literal, GUEST_ROM + moved)));
        Ok(())
    }
}

fn pack_palette_book(book: &[[u16; COLORS]]) -> Vec<u8> {
    let start = 8 + book.len() * 4;
    let size = 1 + COLORS * 2;
    let mut bytes = vec![0x41, 0x37];
    bytes.extend((book.len() as u16).to_be_bytes());
    bytes.extend(((start + book.len() * size) as u32).to_be_bytes());
    for row in 0..book.len() {
        bytes.extend(((start + row * size) as u32).to_be_bytes());
    }
    for palette in book {
        bytes.push(0x80 | (COLORS * 2 - 1) as u8);
        bytes.extend(palette.iter().flat_map(|color| color.to_le_bytes()));
    }
    bytes.extend([0, 5, 0, (COLORS * 2) as u8]);
    bytes
}

fn encode_added(image: &Image) -> Result<(Vec<u8>, Vec<Piece>, [u16; COLORS]), String> {
    if (image.width, image.height) != (WIDTH, HEIGHT) || image.pixels.len() != WIDTH * HEIGHT {
        return Err(format!("Expected a {WIDTH}x{HEIGHT} portrait"));
    }
    let mut palette = [0; COLORS];
    let mut entries = BTreeMap::new();
    let mut pixels = Vec::with_capacity(image.pixels.len());
    for &pixel in &image.pixels {
        if pixel == 0 {
            pixels.push(0);
            continue;
        }
        let color = palette_assets::nearest(*image.colors.get(usize::from(pixel)).ok_or("A pixel has no color")?);
        let next = entries.len() + 1;
        let index = *entries.entry(color).or_insert(next);
        *palette.get_mut(index).ok_or("A portrait can use at most 47 visible colors")? = color;
        pixels.push(index as u8);
    }
    let pieces = cut(&pixels)?;
    let tiles = pieces.iter().flat_map(|piece| piece.pixels()).map(|at| {
        let pixel = pixels[at];
        if pixel == 0 { 0 } else { pixel + FIRST_COLOR }
    }).collect();
    Ok((tiles, pieces, palette))
}

pub fn image_name(id: usize) -> String {
    format!("graphics/portraits/{id:04}.png")
}

fn word(offset: u32, value: u32) -> Segment {
    Segment { offset, bytes: value.to_le_bytes().to_vec() }
}

/// Positions count from the bottom right corner of the picture.
fn piece(object: &Object) -> Result<Piece, String> {
    let (x, y) = (WIDTH as i32 + i32::from(object.x), HEIGHT as i32 + i32::from(object.y));
    let piece = Piece {
        x: x as usize,
        y: y as usize,
        shape: object.shape.into(),
        size: object.size.into(),
    };
    let inside = || {
        let (columns, rows) = piece.tiles();
        x >= 0 && y >= 0 && piece.x + columns * 8 <= WIDTH && piece.y + rows * 8 <= HEIGHT
    };
    if piece.shape < 3 && piece.size < 4 && inside() { Ok(piece) } else { Err("piece outside the picture".into()) }
}

fn list(pieces: &[Piece]) -> Vec<u8> {
    let mut bytes = (pieces.len() as u16).to_le_bytes().to_vec();
    let mut tile = 0;
    for piece in pieces {
        let y = piece.y as i32 - HEIGHT as i32;
        let x = piece.x as i32 - WIDTH as i32;
        let attributes = [
            (piece.shape << 14 | 0x2000) as u16 | (y & 0xff) as u16,
            (piece.size << 14) as u16 | (x & 0x1ff) as u16,
            tile as u16,
        ];
        bytes.extend(attributes.iter().flat_map(|a| a.to_le_bytes()));
        // Numbers count half tiles, even for 256-color pictures.
        tile += piece.tiles().0 * piece.tiles().1 * 2;
    }
    bytes
}

fn covers(pieces: &[Piece], pixels: &[u8]) -> bool {
    let mut left = pixels.to_vec();
    pieces.iter().flat_map(|p| p.pixels()).for_each(|at| left[at] = 0);
    left.iter().all(|&v| v == 0)
}

/// Cover the drawn part of a picture with few pieces and no more tiles than fit in memory.
fn cut(pixels: &[u8]) -> Result<Vec<Piece>, String> {
    const COLUMNS: usize = WIDTH / 8;
    const ROWS: usize = HEIGHT / 8;
    const ATTEMPTS: usize = 400;
    // One bit for each square, row by row.
    let mut drawn = 0u128;
    for (at, _) in pixels.iter().enumerate().filter(|(_, v)| **v != 0) {
        drawn |= 1 << (at / WIDTH / 8 * COLUMNS + at % WIDTH / 8);
    }
    let needed = drawn.count_ones() as usize;
    if needed > MAX_TILES {
        return Err(format!(
            "the picture covers {needed} squares of 8x8 pixels; the limit is {MAX_TILES}. \
             The background must be transparent"
        ));
    }
    if drawn == 0 {
        return Ok(vec![Piece { x: WIDTH - 8, y: HEIGHT - 8, shape: 0, size: 0 }]);
    }
    let mut choices = Vec::new();
    for (shape, size) in (0..3).flat_map(|shape| (0..4).map(move |size| (shape, size))) {
        let (columns, rows) = SIZES[shape][size];
        let row = (1u128 << columns) - 1;
        let mask = (0..rows).fold(0, |mask, y| mask | row << (y * COLUMNS));
        for (y, x) in (0..=ROWS - rows).flat_map(|y| (0..=COLUMNS - columns).map(move |x| (y, x))) {
            choices.push((mask << (y * COLUMNS + x), Piece { x: x * 8, y: y * 8, shape, size }));
        }
    }
    // Add one piece at a time over the first square still uncovered, and go on with the most
    // promising attempts. A blank tile is allowed, since it can save a piece.
    let mut attempts = BTreeMap::from([(drawn, (0, Vec::new()))]);
    let mut best: Option<(usize, Vec<Piece>)> = None;
    for _ in 0..MAX_PIECES {
        let mut next: BTreeMap<u128, (usize, Vec<Piece>)> = BTreeMap::new();
        for (left, (tiles, pieces)) in attempts {
            for (mask, piece) in choices.iter().filter(|(mask, _)| mask >> left.trailing_zeros() & 1 == 1) {
                let (after, tiles) = (left & !mask, tiles + mask.count_ones() as usize);
                let limit = best.as_ref().map_or(MAX_TILES + 1, |(tiles, _)| *tiles);
                if tiles + after.count_ones() as usize >= limit {
                    continue;
                }
                let better = next.get(&after).is_none_or(|(count, _)| tiles < *count);
                if better {
                    let pieces = pieces.iter().copied().chain([*piece]).collect();
                    if after == 0 {
                        best = Some((tiles, pieces));
                    } else {
                        next.insert(after, (tiles, pieces));
                    }
                }
            }
        }
        let mut ranked: Vec<_> = next.into_iter().collect();
        // `tiles + left` counts the waste so far; squares left over cost about as much.
        ranked.sort_by_key(|(left, (tiles, _))| (tiles + 2 * left.count_ones() as usize, *left));
        ranked.truncate(ATTEMPTS);
        attempts = ranked.into_iter().collect();
    }
    best.map(|(_, pieces)| pieces).ok_or_else(|| {
        format!(
            "the shape needs more than {MAX_PIECES} rectangles or {MAX_TILES} squares of 8x8 pixels; \
             remove thin or detached parts"
        )
    })
}

/// The game's own compression, limited to copied bytes and runs of zeros.
pub(super) fn compress(bytes: &[u8]) -> Vec<u8> {
    let mut encoded = (bytes.len() as u32).to_be_bytes().to_vec();
    let zeros = |at: usize| bytes[at..].iter().take(33).take_while(|b| **b == 0).count();
    let mut at = 0;
    while at < bytes.len() {
        let run = zeros(at);
        if run >= 2 {
            encoded.push(0x20 | (run - 2) as u8);
            at += run;
            continue;
        }
        let end = (at + 1..bytes.len().min(at + 64)).find(|&i| zeros(i) >= 2);
        let end = end.unwrap_or(bytes.len().min(at + 64));
        encoded.push(0x40 | (end - at - 1) as u8);
        encoded.extend(&bytes[at..end]);
        at = end;
    }
    encoded
}

#[cfg(test)]
#[path = "portrait_assets_tests.rs"]
mod tests;
