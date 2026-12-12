//! Editable item icons: the 16x16 pictures of the menus, one file per item. Format:
//! docs/asset_pack.md.
use super::indexed_graphics::IndexedGraphics;
use super::palette_assets;
use super::portrait_assets::Image;
use super::sprite_assets::numbers;
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-item-icons-1";
/// Icon 0 is empty; 1 to 375 are the items and the rest the mission items.
pub const COUNT: usize = 522;
pub const SIDE: usize = 16;
pub const ATTRIBUTES_BYTES: usize = HEADER + COUNT * 2;
/// Four bits per tile with the palette, after a header with the sizes.
pub const ATTRIBUTES: u32 = 0x3bd70c;
const HEADER: usize = 4;
const ARCHIVE: u32 = 0x3bdb24;
const COLORS: usize = 16;
const PIXELS: usize = SIDE * SIDE;
const BYTES: usize = PIXELS / 2;
pub const PALETTES: [&str; 3] = ["blue", "red", "green"];

/// What `data/item_icons.json` says of an icon.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Icon {
    /// English name of the item, for reading only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub palette: Option<String>,
}
pub type IconEdits = BTreeMap<usize, Icon>;
pub type Pictures = BTreeMap<usize, Image>;

pub struct Icons {
    tiles: Vec<[u8; BYTES]>,
    palettes: Vec<usize>,
    names: Vec<String>,
    colors: [[u16; COLORS]; 3],
}

/// Picture position of each pixel: four tiles of 8x8, row by row.
fn places() -> impl Iterator<Item = usize> {
    (0..PIXELS).map(|i| {
        let (tile, pixel) = (i / 64, i % 64);
        (tile / 2 * 8 + pixel / 8) * SIDE + tile % 2 * 8 + pixel % 8
    })
}

impl Icons {
    /// `names` has the item of each icon, empty for none; `colors` the blue, red and green palettes.
    pub fn new(
        graphics: &IndexedGraphics,
        attributes: &[u8],
        names: Vec<String>,
        colors: [[u16; COLORS]; 3],
    ) -> Result<Self, String> {
        let banks = graphics.reader_banks.as_ref().ok_or("The dataset has no item icons")?;
        let archive = banks.archives.iter().find(|archive| archive.source_offset == ARCHIVE);
        let archive = archive.ok_or("The dataset has no item icons")?;
        let tiles = archive
            .programs
            .iter()
            .map(|program| program.decoded_bytes().try_into().map_err(|_| "An item icon has a wrong size".to_string()))
            .collect::<Result<Vec<[u8; BYTES]>, _>>()?;
        Self::from_parts(tiles, attributes, names, colors)
    }

    fn from_parts(
        tiles: Vec<[u8; BYTES]>,
        attributes: &[u8],
        names: Vec<String>,
        colors: [[u16; COLORS]; 3],
    ) -> Result<Self, String> {
        if tiles.len() != COUNT || attributes.len() != ATTRIBUTES_BYTES || names.len() != COUNT {
            return Err("Wrong number of item icons".into());
        }
        let palettes = attributes[HEADER..]
            .chunks_exact(2)
            .map(|tiles| {
                let palette = tiles[0] & 15;
                // The game reads the first tile's and the original repeats it.
                (usize::from(palette) < PALETTES.len() && tiles.iter().all(|byte| *byte == palette * 0x11))
                    .then_some(palette.into())
                    .ok_or("An item icon has an unknown palette")
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { tiles, palettes, names, colors })
    }

    fn table(&self, palette: usize) -> Vec<[u8; 3]> {
        let words = self.colors[palette][1..].iter().map(|word| palette_assets::rgb(*word));
        std::iter::once([0; 3]).chain(words).collect()
    }
    fn pixels(&self, id: usize) -> Vec<u8> {
        let mut pixels = vec![0; PIXELS];
        for (i, at) in places().enumerate() {
            pixels[at] = self.tiles[id][i / 2] >> (i % 2 * 4) & 15;
        }
        pixels
    }

    pub fn export_picture(&self, id: usize) -> Option<Image> {
        let palette = *self.palettes.get(id).filter(|_| id != 0)?;
        Some(Image { width: SIDE, height: SIDE, colors: self.table(palette), pixels: self.pixels(id) })
    }

    pub fn export_details(&self) -> IconEdits {
        (1..COUNT)
            .map(|id| {
                let name = Some(self.names[id].clone()).filter(|name| !name.is_empty());
                (id, Icon { name, palette: Some(PALETTES[self.palettes[id]].into()) })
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
        for (&id, icon) in details {
            let place = format!("data/item_icons.json icon {id:04}");
            if !(1..COUNT).contains(&id) {
                errors.push(format!("{place}: they go from 0001 to {:04}", COUNT - 1));
                continue;
            }
            if icon.name.as_ref().is_some_and(|name| *name != self.names[id]) {
                errors.push(format!("{place}: name is only a label here; edit text/<locale>/strings/names.json"));
            }
            if let Some(name) = &icon.palette {
                match PALETTES.iter().position(|palette| palette == name) {
                    Some(palette) => {
                        // The original value in a whole exported file leaves the picture free.
                        if palette != self.palettes[id] {
                            palettes.insert(id, palette);
                        }
                    }
                    None => errors.push(format!("{place}: unknown palette {name:?}; use one of: {}", PALETTES.join(", "))),
                }
            }
        }
        for (&id, picture) in pictures {
            match self.build_picture(id, picture, palettes.get(&id).copied()) {
                Ok((palette, tiles)) => {
                    if palette != self.palettes[id] {
                        palettes.insert(id, palette);
                    }
                    if tiles != self.tiles[id] {
                        // One run of literal bytes; the archive's offsets are big-endian.
                        let mut program = vec![0x80 | (BYTES - 1) as u8];
                        program.extend(tiles);
                        match out.add(&mut segments, program) {
                            Ok(moved) => segments.push(Segment {
                                offset: ARCHIVE + 8 + id as u32 * 4,
                                bytes: (moved - ARCHIVE).to_be_bytes().to_vec(),
                            }),
                            Err(error) => errors.push(format!("{}: {error}", picture_name(id))),
                        }
                    }
                }
                Err(error) => errors.push(format!("{}: {error}", picture_name(id))),
            }
        }
        segments.extend(palettes.into_iter().map(|(id, palette)| Segment {
            offset: ATTRIBUTES + (HEADER + id * 2) as u32,
            bytes: vec![palette as u8 * 0x11; 2],
        }));
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }

    /// The palette with all the colors of a picture, and its pixels.
    fn build_picture(&self, id: usize, picture: &Image, chosen: Option<usize>) -> Result<(usize, [u8; BYTES]), String> {
        if !(1..COUNT).contains(&id) {
            return Err(format!("icons go from 0001 to {:04}", COUNT - 1));
        }
        if (picture.width, picture.height) != (SIDE, SIDE) || picture.pixels.len() != PIXELS {
            return Err(format!("the icon must be {SIDE}x{SIDE}, not {}x{}", picture.width, picture.height));
        }
        let original = self.pixels(id);
        // An untouched picture whose palette changes in the other file keeps its color numbers.
        if let (Some(palette), Ok(pixels)) = (chosen, numbers(&self.table(self.palettes[id]), picture, &original)) {
            if pixels == original {
                return Ok((palette, self.tiles[id]));
            }
        }
        let first = chosen.unwrap_or(self.palettes[id]);
        let others = (0..PALETTES.len()).filter(|palette| chosen.is_none() && *palette != first);
        let mut error = String::new();
        for palette in std::iter::once(first).chain(others) {
            match numbers(&self.table(palette), picture, &original) {
                Ok(pixels) => {
                    let mut tiles = [0; BYTES];
                    for (i, at) in places().enumerate() {
                        tiles[i / 2] |= pixels[at] << (i % 2 * 4);
                    }
                    return Ok((palette, tiles));
                }
                Err(reason) if error.is_empty() => error = format!("palette {}: {reason}", PALETTES[palette]),
                Err(_) => {}
            }
        }
        Err(error)
    }
}

pub fn picture_name(id: usize) -> String {
    format!("graphics/item_icons/{id:04}.png")
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: u16 = 31;
    const BLUE: u16 = 31 << 10;

    /// Icon 1 draws color 1 in its first pixel and color 2 below, in the third tile.
    fn icons() -> Icons {
        let mut tiles = vec![[0; BYTES]; COUNT];
        (tiles[1][0], tiles[1][64]) = (1, 2);
        let mut attributes = vec![0; ATTRIBUTES_BYTES];
        attributes[HEADER + 4..HEADER + 6].fill(0x22);
        let mut names = vec![String::new(); COUNT];
        names[1] = "Sword".into();
        let mut colors = [[0; COLORS]; 3];
        (colors[0][1], colors[0][2], colors[1][1], colors[1][2]) = (RED, BLUE, RED, 31 << 5);
        Icons::from_parts(tiles, &attributes, names, colors).unwrap()
    }
    fn build(picture: Option<Image>, icon: Option<Icon>) -> Result<Vec<Segment>, String> {
        let (pictures, details) = (picture.map(|p| (1, p)), icon.map(|i| (1, i)));
        icons()
            .build(&pictures.into_iter().collect(), &details.into_iter().collect(), &mut Extension::default())
            .map_err(|e| e.join("\n"))
    }

    #[test]
    fn originals_build_nothing_and_an_edit_moves_one_icon() {
        let icons = icons();
        let pictures = (1..COUNT).map(|id| (id, icons.export_picture(id).unwrap())).collect();
        let details = icons.export_details();
        assert_eq!((details[&1].name.as_deref(), details[&2].palette.as_deref()), (Some("Sword"), Some("green")));
        assert_eq!(icons.build(&pictures, &details, &mut Extension::default()), Ok(vec![]));
        let mut picture = pictures[&1].clone();
        assert_eq!((picture.pixels[0], picture.pixels[8 * SIDE]), (1, 2));
        picture.pixels[8 * SIDE + 1] = 1;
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
}
