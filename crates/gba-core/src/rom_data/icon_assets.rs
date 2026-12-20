//! Editable small pictures of the menus, one file each: item icons, interface icons, job
//! labels, units, window titles, objectives and signs of the status screen. Format: docs/asset_pack.md.
use super::indexed_graphics::Archive;
use super::new_item_assets::{overlay, word};
use super::palette_assets;
use super::portrait_assets::Image;
use super::sprite_assets::numbers;
use super::text_assets::LOCALES;
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ops::Range;

const COLORS: usize = 16;
/// Size of the header of a palette table.
const HEADER: usize = 4;
/// Bytes of an archive before the place of its first picture.
const INDEX: usize = 8;
const GUEST_ROM: u32 = 0x0800_0000;
/// The words with the address of the item pictures (080CF3B0) and of their palettes (080CF3CC).
const ITEM_PICTURES: u32 = 0xc_f3c8;
const ITEM_PALETTES: u32 = 0xc_f3dc;
/// The palettes an icon can choose, first in `palette_assets::first_mode`.
pub const PALETTES: [&str; 3] = ["blue", "red", "green"];

/// A family of pictures with one size.
#[derive(Debug, PartialEq, Eq)]
pub struct Set {
    pub folder: &'static str,
    /// What a number stands for, in messages.
    pub what: &'static str,
    /// File with the palettes and its schema.
    pub details: Option<(&'static str, &'static str)>,
    pub ids: Range<usize>,
    /// Number of the archive's first picture.
    first: usize,
    /// Size in tiles, where `Icons::shaped` does not give each picture its own.
    wide: usize,
    high: usize,
    /// One folder per language.
    pub localized: bool,
    /// Value of the first palette in the table.
    base: u8,
}
pub static ITEMS: Set = Set {
    folder: "graphics/item_icons",
    what: "item",
    details: Some(("data/item_icons.json", "ffta-item-icons-1")),
    // Icon 0 is empty; 1 to 375 are the items and the rest the mission items.
    ids: 1..522,
    first: 0,
    wide: 2,
    high: 2,
    localized: false,
    base: 0,
};
pub static INTERFACE: Set = Set {
    folder: "graphics/interface_icons",
    what: "icon",
    details: Some(("data/interface_icons.json", "ffta-interface-icons-1")),
    ids: 0..62,
    first: 0,
    wide: 2,
    high: 2,
    localized: false,
    base: 13,
};
/// Face and short name of a job.
pub static JOB_LABELS: Set = Set {
    folder: "graphics/job_labels",
    what: "job",
    details: None,
    ids: 2..46,
    first: 2,
    wide: 4,
    high: 2,
    localized: true,
    base: 13,
};
/// Standing units of the clan and team menus.
pub static MENU_UNITS: Set = Set {
    folder: "graphics/menu_units",
    what: "unit",
    details: None,
    ids: 0..54,
    first: 0,
    wide: 4,
    high: 5,
    localized: false,
    base: 0,
};
/// Titles on the border of windows.
pub static WINDOW_TITLES: Set = Set {
    folder: "graphics/window_titles",
    what: "title",
    details: None,
    ids: 0..30,
    first: 0,
    wide: 6,
    high: 1,
    localized: true,
    base: 0,
};
/// What a battle asks for, on top of the screen.
pub static OBJECTIVES: Set = Set {
    folder: "graphics/objectives",
    what: "objective",
    details: None,
    ids: 0..6,
    first: 0,
    // With a corner of the frame; `objective_shape` has the text.
    wide: 14,
    high: 4,
    localized: true,
    base: 0,
};
/// Short words, bars and digits of the status screen. The panel in battle takes HP, MP and JP.
pub static STATUS_SIGNS: Set = Set {
    folder: "graphics/status_signs",
    what: "sign",
    details: None,
    ids: 0..33,
    first: 0,
    wide: 2,
    high: 1,
    localized: true,
    base: 0,
};
pub static SETS: [&Set; 7] = [&ITEMS, &INTERFACE, &JOB_LABELS, &MENU_UNITS, &WINDOW_TITLES, &OBJECTIVES, &STATUS_SIGNS];

impl Set {
    /// Folder of each language, or the only one.
    pub fn folders(&self) -> Vec<String> {
        match self.localized {
            true => LOCALES.iter().map(|locale| format!("{}/{locale}", self.folder)).collect(),
            false => vec![self.folder.into()],
        }
    }
    fn pixels(&self) -> usize {
        self.wide * self.high * 64
    }
}

/// The tiles that a picture shows, row by row. The others stay as they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shape {
    wide: usize,
    tiles: Vec<usize>,
}
impl Shape {
    /// The first tiles, in order.
    pub fn new(wide: usize, high: usize) -> Self {
        Self { wide, tiles: (0..wide * high).collect() }
    }
    fn size(&self) -> (usize, usize) {
        (self.wide * 8, self.tiles.len() / self.wide * 8)
    }
    /// For each pixel of the picture, its pixel in the tiles.
    fn places(&self) -> impl Iterator<Item = usize> + '_ {
        let (width, height) = self.size();
        (0..width * height).map(move |at| {
            let (x, y) = (at % width, at / width);
            self.tiles[y / 8 * self.wide + x / 8] * 64 + y % 8 * 8 + x % 8
        })
    }
}

/// Width of a window title from the records that show it: tiles, first tile, title. One of
/// them joins two titles and has no place for a first tile.
pub fn title_shape(contexts: &[[u8; 3]], id: usize) -> Shape {
    let shown = contexts.iter().filter(|[.., title]| usize::from(*title) == id);
    let wide = shown.map(|[wide, first, _]| usize::from(wide + first)).filter(|wide| *wide <= WINDOW_TITLES.wide).max();
    Shape::new(wide.filter(|wide| *wide != 0).unwrap_or(WINDOW_TITLES.wide), 1)
}

/// The digits from 9 to 28 are one above the other.
pub fn sign_shape(id: usize) -> Shape {
    if (9..29).contains(&id) { Shape::new(1, 2) } else { Shape::new(2, 1) }
}

/// The text of an objective inside its box of 24x4 squares: in the two middle rows, the
/// squares whose tile appears only once.
pub fn objective_shape(squares: &[u8]) -> Result<Shape, String> {
    const WIDE: usize = 24;
    const FIRST_TILE: usize = 0xe0;
    let wrong = || "wrong box of an objective in the dataset".to_string();
    let tiles: Vec<_> = squares.chunks_exact(2).map(|s| usize::from(u16::from_le_bytes([s[0], s[1]])) & 0x3ff).collect();
    if tiles.len() != WIDE * 4 {
        return Err(wrong());
    }
    let alone = |x: &usize| tiles.iter().filter(|tile| **tile == tiles[*x]).count() == 1;
    let rows = [1, 2].map(|row| (row * WIDE..(row + 1) * WIDE).filter(alone).collect::<Vec<_>>());
    let wide = rows[0].len();
    if wide == 0 || !rows[1].iter().eq(rows[0].iter().map(|x| x + WIDE).collect::<Vec<_>>().iter()) || rows[0][wide - 1] - rows[0][0] != wide - 1 {
        return Err(wrong());
    }
    let tiles = rows.concat().into_iter().map(|x| tiles[x].checked_sub(FIRST_TILE)).collect::<Option<_>>();
    Ok(Shape { wide, tiles: tiles.ok_or_else(wrong)? })
}

/// What a details file says of an icon.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Icon {
    /// English name of the item, for reading only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Absent where each screen brings its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub palette: Option<String>,
}
pub type IconEdits = BTreeMap<usize, Icon>;
pub type Pictures = BTreeMap<usize, Image>;
/// Name and colors of every palette.
pub type Colors = Vec<(String, [u16; COLORS])>;

/// Where the palettes of a set come from.
pub enum Choice<'a> {
    /// ROM offset and content of the table the game reads, two digits per tile pair.
    Table(u32, &'a [u8]),
    /// Chosen by other data; the name of the palette of each picture.
    Elsewhere(Vec<String>),
}

struct Picture {
    tiles: Vec<u8>,
    shape: Shape,
    palette: usize,
    /// Offset of its row in the palette table, where its palette can change.
    row: Option<u32>,
    name: String,
}

/// The pictures of one folder.
pub struct Icons {
    pub set: &'static Set,
    pub folder: String,
    archive: u32,
    /// The archive up to its first picture: where each picture is.
    index: Vec<u8>,
    /// The palette table of the items.
    table: Option<(u32, Vec<u8>)>,
    pictures: Vec<Picture>,
    colors: Colors,
}

impl Icons {
    /// `names` has the item of each picture, empty for none.
    pub fn new(
        set: &'static Set,
        folder: String,
        archive: &Archive,
        choice: Choice,
        names: Vec<String>,
        colors: Colors,
    ) -> Result<Self, String> {
        let tiles = archive.programs.iter().map(|program| program.decoded_bytes()).collect();
        let table = match choice {
            Choice::Table(offset, table) => Some((offset, table.to_vec())),
            Choice::Elsewhere(_) => None,
        };
        let mut icons = Self::from_parts(set, folder, archive.source_offset, tiles, choice, names, colors)?;
        icons.index = archive.source_bytes()?;
        icons.index.truncate(INDEX + archive.programs.len() * 4);
        icons.table = table;
        Ok(icons)
    }

    fn from_parts(
        set: &'static Set,
        folder: String,
        archive: u32,
        tiles: Vec<Vec<u8>>,
        choice: Choice,
        mut names: Vec<String>,
        colors: Colors,
    ) -> Result<Self, String> {
        let wrong = |what: &str| format!("{folder}: wrong {what} in the dataset");
        let row_bytes = set.wide * set.high / 2;
        if tiles.len() != set.ids.end - set.first || tiles.iter().any(|tiles| tiles.len() * 2 != set.pixels()) {
            return Err(wrong("pictures"));
        }
        names.resize(tiles.len(), String::new());
        let mut pictures = Vec::new();
        for (i, (tiles, name)) in tiles.into_iter().zip(names).enumerate() {
            let (palette, row) = match &choice {
                Choice::Table(offset, table) => {
                    // The game reads the first tile's palette; the original nearly always repeats it.
                    let at = HEADER + i * row_bytes;
                    let value = table.get(at).ok_or_else(|| wrong("palettes"))? >> 4;
                    match value.checked_sub(set.base).map(usize::from) {
                        Some(palette) if palette < PALETTES.len() => (palette, Some(offset + at as u32)),
                        None if value == 0 => (0, None),
                        _ => return Err(wrong("palettes")),
                    }
                }
                Choice::Elsewhere(palettes) => {
                    let name = palettes.get(i).ok_or_else(|| wrong("palettes"))?;
                    (colors.iter().position(|(other, _)| other == name).ok_or_else(|| wrong("palettes"))?, None)
                }
            };
            pictures.push(Picture { tiles, shape: Shape::new(set.wide, set.high), palette, row, name });
        }
        Ok(Self { set, folder, archive, index: Vec::new(), table: None, pictures, colors })
    }

    /// Gives each picture its own shape.
    pub fn shaped(mut self, shapes: Vec<Shape>) -> Result<Self, String> {
        let tiles = self.set.wide * self.set.high;
        if shapes.len() != self.pictures.len() || shapes.iter().any(|shape| shape.tiles.iter().any(|tile| *tile >= tiles)) {
            return Err(format!("{}: wrong shapes in the dataset", self.folder));
        }
        for (picture, shape) in self.pictures.iter_mut().zip(shapes) {
            picture.shape = shape;
        }
        Ok(self)
    }

    pub fn file(&self, id: usize) -> String {
        format!("{}/{id:04}.png", self.folder)
    }
    fn picture(&self, id: usize) -> Option<&Picture> {
        self.set.ids.contains(&id).then(|| &self.pictures[id - self.set.first])
    }
    fn range(&self) -> String {
        format!("they go from {:04} to {:04}", self.set.ids.start, self.set.ids.end - 1)
    }
    fn table(&self, palette: usize) -> Vec<[u8; 3]> {
        let words = self.colors[palette].1[1..].iter().map(|word| palette_assets::rgb(*word));
        std::iter::once([0; 3]).chain(words).collect()
    }
    fn pixels(&self, picture: &Picture) -> Vec<u8> {
        picture.shape.places().map(|at| picture.tiles[at / 2] >> (at % 2 * 4) & 15).collect()
    }

    pub fn export_picture(&self, id: usize) -> Option<Image> {
        let picture = self.picture(id)?;
        let (width, height) = picture.shape.size();
        Some(Image { width, height, colors: self.table(picture.palette), pixels: self.pixels(picture) })
    }

    pub fn export_details(&self) -> IconEdits {
        self.set
            .ids
            .clone()
            .map(|id| {
                let picture = self.picture(id).unwrap();
                let name = Some(picture.name.clone()).filter(|name| !name.is_empty());
                (id, Icon { name, palette: picture.row.map(|_| PALETTES[picture.palette].into()) })
            })
            .collect()
    }

    pub fn build(
        &self,
        pictures: &Pictures,
        details: &IconEdits,
        out: &mut Extension,
    ) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        let mut palettes = BTreeMap::new();
        let file = self.set.details.map_or("", |(file, _)| file);
        for (&id, icon) in details {
            let place = format!("{file} icon {id:04}");
            let Some(original) = self.picture(id) else {
                errors.push(format!("{place}: {}", self.range()));
                continue;
            };
            if icon.name.as_ref().is_some_and(|name| !super::text_assets::same_text(name, &original.name)) {
                errors.push(format!("{place}: name is only a label here; edit text/<locale>/strings/names.json"));
            }
            if let Some(name) = &icon.palette {
                match PALETTES.iter().position(|palette| palette == name) {
                    Some(_) if original.row.is_none() => {
                        errors.push(format!("{place}: the screens choose the palette of this icon"));
                    }
                    Some(palette) => {
                        // The original value in a whole exported file leaves the picture free.
                        if palette != original.palette {
                            palettes.insert(id, palette);
                        }
                    }
                    None => errors.push(format!("{place}: unknown palette {name:?}; use one of: {}", PALETTES.join(", "))),
                }
            }
        }
        for (&id, picture) in pictures {
            let Some(original) = self.picture(id) else {
                errors.push(format!("{}: {}", self.file(id), self.range()));
                continue;
            };
            match self.build_picture(original, picture, palettes.get(&id).copied()) {
                Ok((palette, tiles)) => {
                    if palette != original.palette {
                        palettes.insert(id, palette);
                    }
                    if tiles != original.tiles {
                        match out.add(&mut segments, literal_runs(&tiles)) {
                            // The archive's offsets are big-endian.
                            Ok(moved) => segments.push(Segment {
                                offset: self.archive + INDEX as u32 + (id - self.set.first) as u32 * 4,
                                bytes: (moved - self.archive).to_be_bytes().to_vec(),
                            }),
                            Err(error) => errors.push(format!("{}: {error}", self.file(id))),
                        }
                    }
                }
                Err(error) => errors.push(format!("{}: {error}", self.file(id))),
            }
        }
        segments.extend(palettes.into_iter().filter_map(|(id, palette)| {
            let bytes = vec![(self.set.base + palette as u8) * 0x11; self.set.wide * self.set.high / 2];
            Some(Segment { offset: self.picture(id)?.row?, bytes })
        }));
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }

    /// More pictures than the original: number and the original picture that each repeats, unless
    /// `pictures` has another. The index and the palettes move with the changes already `done`.
    pub fn grow(&self, models: &BTreeMap<usize, usize>, pictures: &Pictures, done: &[Segment], out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let single = |error: String| vec![format!("{}: {error}", self.folder)];
        let Some((at, table)) = self.table.as_ref().filter(|_| !self.index.is_empty()) else { return Err(single("no more pictures here".into())) };
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        let (mut index, mut table) = (self.index.clone(), table.clone());
        overlay(&mut index, self.archive, done);
        overlay(&mut table, *at, done);
        let row_bytes = self.set.wide * self.set.high / 2;
        let count = models.keys().last().map_or(0, |last| last + 1);
        let first: [u8; 4] = index[INDEX..INDEX + 4].try_into().unwrap();
        while index.len() < INDEX + count * 4 {
            index.extend(first);
        }
        table.resize(HEADER + count * row_bytes, 0);
        for (&id, &model) in models {
            index.copy_within(INDEX + model * 4..INDEX + model * 4 + 4, INDEX + id * 4);
            table.copy_within(HEADER + model * row_bytes..HEADER + (model + 1) * row_bytes, HEADER + id * row_bytes);
            let Some(picture) = pictures.get(&id) else { continue };
            let drawn = self.build_picture(&self.pictures[model], picture, None);
            match drawn.and_then(|(palette, tiles)| Ok((palette, out.add(&mut segments, literal_runs(&tiles))?))) {
                Ok((palette, moved)) => {
                    index[INDEX + id * 4..][..4].copy_from_slice(&moved.wrapping_sub(self.archive).to_be_bytes());
                    table[HEADER + id * row_bytes..][..row_bytes].fill((self.set.base + palette as u8) * 0x11);
                }
                Err(error) => errors.push(format!("{}: {error}", self.file(id))),
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        index[2..4].copy_from_slice(&(count as u16).to_be_bytes());
        // Places count from the beginning of the archive, which is now elsewhere.
        let moved = out.add(&mut segments, index).map_err(single)?;
        let index = &mut segments.last_mut().unwrap().bytes;
        for place in index[4..].chunks_exact_mut(4) {
            let from_old = u32::from_be_bytes(place.try_into().unwrap());
            place.copy_from_slice(&from_old.wrapping_add(self.archive).wrapping_sub(moved).to_be_bytes());
        }
        let table = out.add(&mut segments, table).map_err(single)?;
        segments.extend([word(ITEM_PICTURES, GUEST_ROM + moved), word(ITEM_PALETTES, GUEST_ROM + table)]);
        Ok(segments)
    }

    /// The palette with all the colors of a picture, and its tiles.
    fn build_picture(&self, original: &Picture, picture: &Image, chosen: Option<usize>) -> Result<(usize, Vec<u8>), String> {
        let (width, height) = original.shape.size();
        if (picture.width, picture.height) != (width, height) || picture.pixels.len() != width * height {
            return Err(format!("the picture must be {width}x{height}, not {}x{}", picture.width, picture.height));
        }
        let before = self.pixels(original);
        // An untouched picture whose palette changes in the other file keeps its color numbers.
        if let (Some(palette), Ok(pixels)) = (chosen, numbers(&self.table(original.palette), picture, &before)) {
            if pixels == before {
                return Ok((palette, original.tiles.clone()));
            }
        }
        let first = chosen.unwrap_or(original.palette);
        let free = chosen.is_none() && original.row.is_some();
        let others = (0..PALETTES.len()).filter(|palette| free && *palette != first);
        let mut error = String::new();
        for palette in std::iter::once(first).chain(others) {
            match numbers(&self.table(palette), picture, &before) {
                Ok(pixels) => {
                    let mut tiles = original.tiles.clone();
                    for (at, pixel) in original.shape.places().zip(pixels) {
                        let shift = at % 2 * 4;
                        tiles[at / 2] = tiles[at / 2] & !(15 << shift) | pixel << shift;
                    }
                    return Ok((palette, tiles));
                }
                Err(reason) if error.is_empty() => {
                    error = format!("palette {}: {reason}", self.colors[palette].0.trim_start_matches("units/"));
                }
                Err(_) => {}
            }
        }
        Err(error)
    }
}

/// A packed picture of runs of literal bytes.
fn literal_runs(tiles: &[u8]) -> Vec<u8> {
    tiles.chunks(128).flat_map(|run| std::iter::once(0x80 | (run.len() - 1) as u8).chain(run.iter().copied())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: u16 = 31;
    const BLUE: u16 = 31 << 10;
    const ARCHIVE: u32 = 0x3bdb24;
    const ATTRIBUTES: u32 = 0x3bd70c;

    fn colors() -> Colors {
        let mut colors: Colors = PALETTES.iter().map(|name| (format!("units/{name}"), [0; COLORS])).collect();
        (colors[0].1[1], colors[0].1[2], colors[1].1[1], colors[1].1[2]) = (RED, BLUE, RED, 31 << 5);
        colors
    }
    /// Icon 1 draws color 1 in its first pixel and color 2 below, in the third tile.
    fn icons() -> Icons {
        let mut tiles = vec![vec![0; 128]; 522];
        (tiles[1][0], tiles[1][64]) = (1, 2);
        let mut attributes = vec![0; HEADER + 522 * 2];
        attributes[HEADER + 4..HEADER + 6].fill(0x22);
        let names = vec![String::new(), "Sword".into()];
        let folder = ITEMS.folder.into();
        Icons::from_parts(&ITEMS, folder, ARCHIVE, tiles, Choice::Table(ATTRIBUTES, &attributes), names, colors()).unwrap()
    }
    fn build(picture: Option<Image>, icon: Option<Icon>) -> Result<Vec<Segment>, String> {
        let (pictures, details) = (picture.map(|p| (1, p)), icon.map(|i| (1, i)));
        icons()
            .build(&pictures.into_iter().collect(), &details.into_iter().collect(), &mut Extension::default())
            .map_err(|e| e.join("\n"))
    }
    fn originals(icons: &Icons) -> Pictures {
        icons.set.ids.clone().map(|id| (id, icons.export_picture(id).unwrap())).collect()
    }

    #[test]
    fn originals_build_nothing_and_an_edit_moves_one_icon() {
        let icons = icons();
        let pictures = originals(&icons);
        let details = icons.export_details();
        assert_eq!((details[&1].name.as_deref(), details[&2].palette.as_deref()), (Some("Sword"), Some("green")));
        assert_eq!(icons.build(&pictures, &details, &mut Extension::default()), Ok(vec![]));
        let mut picture = pictures[&1].clone();
        assert_eq!((picture.pixels[0], picture.pixels[8 * 16]), (1, 2));
        picture.pixels[8 * 16 + 1] = 1;
        let segments = build(Some(picture), details.get(&1).cloned()).unwrap();
        let moved = u32::from_be_bytes(segments[1].bytes[..].try_into().unwrap()) + ARCHIVE;
        assert_eq!((segments.len(), segments[1].offset, moved), (2, ARCHIVE + 12, segments[0].offset));
        assert_eq!((segments[0].bytes.len(), segments[0].bytes[0], segments[0].bytes[65]), (129, 0xff, 0x12));
    }

    #[test]
    fn the_palette_follows_the_colors_or_the_file() {
        let mut picture = icons().export_picture(1).unwrap();
        let red = Icon { palette: Some("red".into()), ..Default::default() };
        let attribute = Segment { offset: ATTRIBUTES + 6, bytes: vec![0x11; 2] };
        // The same pixels in another palette.
        assert_eq!(build(None, Some(red.clone())).unwrap(), [attribute.clone()]);
        assert_eq!(build(Some(picture.clone()), Some(red)).unwrap(), [attribute.clone()]);
        // Green exists in the second palette only.
        picture.colors[2] = [0, 255, 0];
        assert_eq!(build(Some(picture.clone()), None).unwrap(), [attribute]);
        picture.colors[2] = [255, 255, 0];
        assert!(build(Some(picture.clone()), None).unwrap_err().contains("palette blue: 1 color(s)"));
        picture.width = 8;
        assert!(build(Some(picture), None).unwrap_err().contains("must be 16x16, not 8x16"));
        let wrong = Icon { name: Some("Axe".into()), palette: Some("pink".into()) };
        let error = build(None, Some(wrong)).unwrap_err();
        assert!(error.contains("only a label") && error.contains("use one of: blue, red, green"));
    }

    /// The third interface icon has no palette of its own; the others have values from 13.
    #[test]
    fn an_icon_without_a_palette_cannot_choose_one() {
        let mut attributes = vec![0xee; HEADER + 62 * 2];
        attributes[HEADER + 4..HEADER + 6].fill(0);
        let choice = Choice::Table(0x3c943c, &attributes);
        let icons = Icons::from_parts(&INTERFACE, INTERFACE.folder.into(), 0x3c94bc, vec![vec![0; 128]; 62], choice, vec![], colors()).unwrap();
        let details = icons.export_details();
        assert_eq!((details[&0].palette.as_deref(), &details[&2]), (Some("red"), &Icon::default()));
        assert_eq!(icons.build(&originals(&icons), &details, &mut Extension::default()), Ok(vec![]));
        let blue = Icon { palette: Some("blue".into()), name: None };
        let edit = |id| icons.build(&Pictures::new(), &IconEdits::from([(id, blue.clone())]), &mut Extension::default());
        assert_eq!(edit(0), Ok(vec![Segment { offset: 0x3c9440, bytes: vec![0xdd; 2] }]));
        assert!(edit(2).unwrap_err()[0].contains("the screens choose"));
        assert!(edit(62).unwrap_err()[0].contains("from 0000 to 0061"));
    }

    /// Labels start at job 2; a unit needs five runs and keeps its one palette.
    #[test]
    fn larger_pictures_use_their_own_numbers_and_runs() {
        let attributes = vec![0xdd; HEADER + 44 * 4];
        let choice = Choice::Table(0x43d990, &attributes);
        let labels = Icons::from_parts(&JOB_LABELS, JOB_LABELS.folders()[0].clone(), 0x43da44, vec![vec![0; 256]; 44], choice, vec![], colors()).unwrap();
        let mut label = labels.export_picture(3).unwrap();
        assert_eq!((labels.file(3).as_str(), label.width, label.height), ("graphics/job_labels/en/0003.png", 32, 16));
        label.colors[2] = [0, 255, 0];
        label.pixels[0] = 2;
        let segments = labels.build(&Pictures::from([(3, label)]), &IconEdits::new(), &mut Extension::default()).unwrap();
        assert_eq!((segments[0].bytes.len(), segments[1].offset), (258, 0x43da44 + 12));
        assert_eq!(segments[2], Segment { offset: 0x43d994 + 4, bytes: vec![0xee; 4] });

        let choice = Choice::Elsewhere(vec!["units/red".into(); 54]);
        let units = Icons::from_parts(&MENU_UNITS, MENU_UNITS.folder.into(), 0x3b5acc, vec![vec![0; 640]; 54], choice, vec![], colors()).unwrap();
        let mut unit = units.export_picture(53).unwrap();
        unit.pixels[0] = 2;
        let built = |unit: &Image| units.build(&Pictures::from([(53, unit.clone())]), &IconEdits::new(), &mut Extension::default());
        let segments = built(&unit).unwrap();
        assert_eq!((segments.len(), segments[0].bytes.len(), segments[0].bytes[1]), (2, 645, 2));
        unit.colors[2] = [0, 0, 255];
        assert!(built(&unit).unwrap_err()[0].contains("palette red: 1 color(s)"));
    }

    /// Two columns of text in a box: the fill, the sides and the corners appear more than once.
    #[test]
    fn a_text_keeps_the_tiles_around_it() {
        let mut squares = [0u16; 96];
        squares[24..28].copy_from_slice(&[0x6108, 0x60e1, 0x60e2, 0x6508]);
        squares[48..52].copy_from_slice(&[0x6908, 0x60f9, 0x60fa, 0x6d08]);
        let bytes = |squares: &[u16]| squares.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<_>>();
        let shape = objective_shape(&bytes(&squares)).unwrap();
        assert_eq!(shape, Shape { wide: 2, tiles: vec![1, 2, 25, 26] });
        squares[50] = 0x60f9;
        assert!(objective_shape(&bytes(&squares)).is_err());

        let mut tiles = vec![vec![0; 56 * 32]; 6];
        (tiles[5][25 * 32], tiles[5][40 * 32]) = (0x21, 3);
        let choice = Choice::Elsewhere(vec!["units/red".into(); 6]);
        let folder = OBJECTIVES.folders()[3].clone();
        let texts = Icons::from_parts(&OBJECTIVES, folder, 0x46b2a4, tiles, choice, vec![], colors()).unwrap().shaped(vec![shape; 6]).unwrap();
        let mut text = texts.export_picture(5).unwrap();
        assert_eq!((texts.file(5).as_str(), text.width, text.height), ("graphics/objectives/it/0005.png", 16, 16));
        assert_eq!(text.pixels[8 * 16..8 * 16 + 2], [1, 2]);
        (text.colors[1], text.pixels[8 * 16 + 1]) = ([255, 0, 0], 1);
        let segments = texts.build(&Pictures::from([(5, text)]), &IconEdits::new(), &mut Extension::default()).unwrap();
        // One more byte for each run of 128.
        assert_eq!((segments[0].bytes[25 * 32 + 7], segments[0].bytes[40 * 32 + 11]), (0x11, 3));
        assert_eq!((segments[0].bytes.len(), segments[1].offset), (56 * 32 + 14, 0x46b2a4 + 28));
    }

    #[test]
    fn titles_and_signs_have_their_own_size() {
        // Title 6 is also shown in two parts, and 18 beside 27.
        let contexts = [[0, 0, 0], [4, 0, 0], [3, 0, 6], [2, 3, 6], [3, 0, 27], [6, 18, 27]];
        assert_eq!([0, 6, 27, 9].map(|id| title_shape(&contexts, id).size()), [(32, 8), (40, 8), (24, 8), (48, 8)]);
        assert_eq!([8, 9, 28, 29].map(|id| sign_shape(id).size()), [(16, 8), (8, 16), (8, 16), (16, 8)]);
    }
}
