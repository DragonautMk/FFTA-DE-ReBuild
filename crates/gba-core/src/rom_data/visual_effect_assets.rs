//! The pictures and the timing of effects on the battle map, such as a teleport. Information for other programs: the
//! build does not change them. Format: docs/asset_pack.md. Sources: docs/battle_rules.md, "Teleport".
use super::blend_programs::BlendPrograms;
use super::palette_assets::rgb;
use super::portrait_assets::Image;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const FILE: &str = "data/visual_effects.json";
pub const FOLDER: &str = "graphics/effects/";
pub const SCHEMA: &str = "ffta-visual-effects-1";

/// Where the tables of an effect are in the ROM. Everything else follows from them.
struct Layout {
    name: &'static str,
    /// What the effect copies to the video memory first (`080DB42C`): rows of 12 bytes, and how many.
    copies: (u32, u32),
    /// Its animations (`080D88FC`), each a row of 24 bytes.
    animations: &'static [u32],
    /// How it mixes what it shows with the map (`080D77C4`).
    blends: &'static [u32],
}

/// `080E6E98` plays the first animation when a unit goes and the second when it comes.
const LAYOUTS: &[Layout] =
    &[Layout { name: "teleport", copies: (0x39b080, 2), animations: &[0x39b098, 0x39b0b0], blends: &[0x39b0d0, 0x39b0da] }];

const COLORS: usize = 16;
const PIXELS: usize = 64;
const COLUMNS: usize = 16;
/// Where the tiles of the sprites begin in the video memory.
const OBJECT_TILES: u32 = 0x0601_0000;
/// Sizes of a piece in tiles, by its shape and size.
const SIZES: [[(i32, i32); 4]; 3] =
    [[(1, 1), (2, 2), (4, 4), (8, 8)], [(2, 1), (4, 1), (4, 2), (8, 4)], [(1, 2), (1, 4), (2, 4), (4, 8)]];
/// Flags of a bank of animations: its offsets have two bytes, and so do the steps.
const SHORT_LISTS: u16 = 4;
const SHORT_STEPS: u16 = 8;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Step {
    pub frame: usize,
    pub time: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Animation {
    /// From the place of the unit.
    pub at: [i32; 2],
    /// Pictures before it begins.
    pub start: u32,
    pub steps: Vec<Step>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Mix {
    pub time: u32,
    /// How much of the effect and how much of what is behind it, in sixteenths.
    pub to: [u8; 2],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Blend {
    pub from: [u8; 2],
    pub steps: Vec<Mix>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Effect {
    pub frames: usize,
    pub frame_size: [usize; 2],
    /// Point of a frame that stands on the place.
    pub origin: [i32; 2],
    pub animations: Vec<Animation>,
    pub blends: Vec<Blend>,
}

/// A frame is a list of pieces, each with the three numbers of the GBA.
type Frame = Vec<[u16; 3]>;
struct Drawn {
    effect: Effect,
    image: Image,
}

/// Every effect of `LAYOUTS`.
pub struct Effects(BTreeMap<&'static str, Drawn>);

/// Reads the ROM where the dataset has it.
struct Reader<'a>(&'a dyn Fn(u32) -> Option<u8>);
impl Reader<'_> {
    fn byte(&self, at: u32) -> Result<u8, String> {
        (self.0)(at).ok_or_else(|| format!("The dataset has no byte {at:06x} of an effect; extract the European ROM again"))
    }
    fn half(&self, at: u32) -> Result<u16, String> {
        Ok(u16::from_le_bytes([self.byte(at)?, self.byte(at + 1)?]))
    }
    fn word(&self, at: u32) -> Result<u32, String> {
        Ok(u32::from(self.half(at)?) | u32::from(self.half(at + 2)?) << 16)
    }
    /// A pointer as a ROM offset.
    fn pointer(&self, at: u32) -> Result<u32, String> {
        self.word(at)?.checked_sub(0x0800_0000).ok_or_else(|| format!("{at:06x} is no pointer of an effect"))
    }
    fn bytes(&self, at: u32, length: usize) -> Result<Vec<u8>, String> {
        (at..at + length as u32).map(|at| self.byte(at)).collect()
    }
    /// The compressed format of the GBA: after the length, eight choices at a time between a byte and a copy.
    fn unpack(&self, at: u32) -> Result<Vec<u8>, String> {
        let head = self.word(at)?;
        if head & 0xff != 0x10 {
            return Err(format!("{at:06x} is not compressed"));
        }
        let (length, mut at, mut out) = ((head >> 8) as usize, at + 4, Vec::new());
        while out.len() < length {
            let choices = self.byte(at)?;
            at += 1;
            for bit in (0..8).rev() {
                if out.len() >= length {
                    break;
                }
                if choices >> bit & 1 == 0 {
                    out.push(self.byte(at)?);
                    at += 1;
                    continue;
                }
                let copy = self.half(at)?.swap_bytes();
                at += 2;
                let back = usize::from(copy & 0xfff) + 1;
                for _ in 0..(copy >> 12) + 3 {
                    out.push(*out.len().checked_sub(back).and_then(|from| out.get(from)).ok_or("wrong copy in an effect")?);
                }
            }
        }
        out.truncate(length);
        Ok(out)
    }
}

/// Tiles and colors that the sprites of an effect use.
#[derive(Default)]
struct Video {
    /// The colors of the pixels of each tile.
    tiles: BTreeMap<u16, Vec<u8>>,
    palettes: BTreeMap<u16, Vec<[u8; 3]>>,
}

impl Video {
    /// `080DB42C`. Only what the sprites use.
    fn new(rom: &Reader, (rows, count): (u32, u32)) -> Result<Self, String> {
        let mut video = Self::default();
        for row in (rows..).step_by(12).take(count as usize) {
            let (kind, length, from) = (rom.byte(row)?, rom.half(row + 2)?, rom.pointer(row + 4)?);
            match kind {
                // `080D80E0`: rows of colors without the first of each, which is transparent.
                2 => {
                    let records = rom.pointer(from + 4)?;
                    for record in (records..).step_by(8).take(rom.byte(from)?.into()) {
                        let [slot, sprites, skip, rows] = rom.bytes(record + 4, 4)?[..] else { unreachable!() };
                        let source = rom.pointer(record)?;
                        let wide = u32::from(rom.byte(source + 1)?);
                        for row in (0..rows).filter(|_| sprites != 0) {
                            let at = source + 2 + (u32::from(skip) + u32::from(row)) * wide * 2;
                            let colors = (0..wide).map(|i| Ok(rgb(rom.half(at + i * 2)?))).collect::<Result<_, String>>()?;
                            video.palettes.insert((slot + row).into(), colors);
                        }
                    }
                }
                // `080DB09C`, `080DB184`: pixels of 1 to 4 bits, compressed or not.
                3 => {
                    let source = rom.pointer(from)?;
                    let (bits, flags) = (rom.byte(source)?, rom.byte(source + 1)?);
                    let target = rom.word(row + 8)?;
                    if flags & 1 != 0 || !(1..=4).contains(&bits) || target < OBJECT_TILES {
                        return Err(format!("{row:06x} has tiles of another kind"));
                    }
                    let packed = match flags & 2 {
                        0 => rom.bytes(source + 4, usize::from(length) * usize::from(bits) / 4)?,
                        _ => rom.unpack(source + 4)?,
                    };
                    let bit = |i: usize| packed.get(i / 8).map_or(0, |byte| byte >> (i % 8) & 1);
                    // One bit stands for a color of the row.
                    let color = if bits == 1 { rom.byte(from + 4)? } else { 1 };
                    let bits = usize::from(bits);
                    let pixels: Vec<u8> =
                        (0..usize::from(length) * 2).map(|i| (0..bits).map(|b| bit(i * bits + b) << b).sum::<u8>() * color).collect();
                    let first = ((target - OBJECT_TILES) / 32) as u16;
                    video.tiles.extend((first..).zip(pixels.chunks(PIXELS).map(<[u8]>::to_vec)));
                }
                _ => return Err(format!("{row:06x} copies something of another kind")),
            }
        }
        Ok(video)
    }
}

/// The pieces of each frame of a bank, and the frames and times of one of its sequences (`08010848`, `08010E50`).
fn sequence(rom: &Reader, bank: u32, number: u32) -> Result<Vec<(Frame, u32)>, String> {
    let flags = rom.half(bank)?;
    if flags & SHORT_LISTS == 0 {
        return Err(format!("{bank:06x} has lists of another kind"));
    }
    let lists = bank + 4;
    let sequences = bank + u32::from(rom.half(bank + 2)?);
    let short = flags & SHORT_STEPS != 0;
    let start = sequences + if short { rom.half(sequences + number * 2)?.into() } else { rom.word(sequences + number * 4)? };
    let count = u32::from(rom.half(start)?);
    let step = |i: u32| {
        let (list, time) = match short {
            true => (rom.byte(start + 2 + i * 2)?.into(), rom.byte(start + 3 + i * 2)?.into()),
            false => (rom.half(start + 2 + i * 4)?, rom.half(start + 4 + i * 4)?),
        };
        let list = lists + u32::from(rom.half(lists + u32::from(list) * 2)?);
        let pieces = (0..u32::from(rom.half(list)?)).map(|i| {
            let at = list + 2 + i * 6;
            Ok([rom.half(at)?, rom.half(at + 2)?, rom.half(at + 4)?])
        });
        Ok((pieces.collect::<Result<_, String>>()?, u32::from(time)))
    };
    (0..count).map(step).collect()
}

/// Place and size in tiles of a piece.
fn bounds(piece: &[u16; 3]) -> Result<((i32, i32), (i32, i32)), String> {
    let x = i32::from(piece[1] & 0x1ff) - if piece[1] & 0x100 != 0 { 0x200 } else { 0 };
    let y = i32::from(piece[0] as u8 as i8);
    let sizes = SIZES.get(usize::from(piece[0] >> 14)).ok_or("a piece of an effect has no shape")?;
    // Bits 8 to 13: turned, hidden, see-through and 256 colors.
    if piece[0] & 0x2f00 != 0 {
        return Err("a piece of an effect is of another kind".into());
    }
    Ok(((x, y), sizes[usize::from(piece[1] >> 14)]))
}

fn draw(rom: &Reader, layout: &Layout, programs: &BlendPrograms) -> Result<Drawn, String> {
    let video = Video::new(rom, layout.copies)?;
    // A frame with the first tile and the palette that its row gives to it.
    let mut frames: Vec<(Frame, u16, u16)> = Vec::new();
    let mut animations = Vec::new();
    for &row in layout.animations {
        let signed = |at| Ok::<_, String>(i32::from(rom.half(at)? as i16));
        let (tile, palette) = (rom.half(row + 14)?, rom.half(row + 16)?);
        let mut steps = Vec::new();
        for (pieces, time) in sequence(rom, rom.pointer(row)?, rom.half(row + 4)?.into())? {
            let frame = (pieces, tile, palette);
            let known = frames.iter().position(|other| *other == frame);
            steps.push(Step {
                frame: known.unwrap_or_else(|| {
                    frames.push(frame);
                    frames.len() - 1
                }),
                time,
            });
        }
        animations.push(Animation { at: [signed(row + 8)?, signed(row + 10)?], start: rom.half(row + 22)?.into(), steps });
    }
    let pieces = frames.iter().flat_map(|(pieces, ..)| pieces).map(bounds).collect::<Result<Vec<_>, _>>()?;
    let edge = |side: &dyn Fn(&((i32, i32), (i32, i32))) -> i32| pieces.iter().map(side).max().unwrap_or(0);
    let (left, up) = (edge(&|(at, _)| -at.0), edge(&|(at, _)| -at.1));
    let (right, down) = (edge(&|(at, size)| at.0 + size.0 * 8), edge(&|(at, size)| at.1 + size.1 * 8));
    let (wide, high) = ((left + right) as usize, (up + down) as usize);
    let used: BTreeSet<u16> = frames.iter().flat_map(|(pieces, _, own)| pieces.iter().map(move |p| (p[2] >> 12) + own)).collect();
    let mut colors = vec![[0; 3]];
    for palette in &used {
        let known = video.palettes.get(palette).ok_or_else(|| format!("{} has no palette {palette}", layout.name))?;
        colors.extend((0..COLORS - 1).map(|i| known.get(i).copied().unwrap_or_default()));
    }
    let columns = frames.len().min(COLUMNS);
    let width = columns * wide;
    let height = frames.len().div_ceil(COLUMNS) * high;
    let mut pixels = vec![0; width * height];
    for (n, (pieces, first, palette)) in frames.iter().enumerate() {
        // The first piece is in front.
        for piece in pieces.iter().rev() {
            let ((x, y), (across, along)) = bounds(piece)?;
            let block = used.iter().position(|p| *p == (piece[2] >> 12) + palette).unwrap() * (COLORS - 1);
            for at in 0..across * along * PIXELS as i32 {
                let (px, py) = (at % (across * 8), at / (across * 8));
                let flip = |bit: u16, at: i32, size: i32| if piece[1] & bit != 0 { size - 1 - at } else { at };
                let (sx, sy) = (flip(0x1000, px, across * 8), flip(0x2000, py, along * 8));
                let tile = (first + (piece[2] & 0x3ff) + (sy / 8 * across + sx / 8) as u16) & 0x3ff;
                let tile = video.tiles.get(&tile).ok_or_else(|| format!("{} has no tile {tile:03x}", layout.name))?;
                let value = tile[(sy % 8 * 8 + sx % 8) as usize];
                if value != 0 {
                    let place = ((n % COLUMNS * wide) as i32 + left + x + px, (n / COLUMNS * high) as i32 + up + y + py);
                    pixels[place.1 as usize * width + place.0 as usize] = block as u8 + value;
                }
            }
        }
    }
    let blend = |at: &u32| {
        let program = programs.programs.iter().find(|program| program.source_offset == *at);
        let program = program.ok_or_else(|| format!("The dataset has no blend {at:06x}; extract the European ROM again"))?;
        let steps = program.commands.iter().map(|c| Mix { time: c.duration.into(), to: [c.first, c.second] }).collect();
        Ok(Blend { from: [program.header.initial.first, program.header.initial.second], steps })
    };
    let blends = layout.blends.iter().map(blend).collect::<Result<_, String>>()?;
    let effect = Effect { frames: frames.len(), frame_size: [wide, high], origin: [left, up], animations, blends };
    Ok(Drawn { effect, image: Image { width, height, colors, pixels } })
}

impl Effects {
    /// `byte` reads the ROM.
    pub fn new(programs: &BlendPrograms, byte: impl Fn(u32) -> Option<u8>) -> Result<Self, String> {
        let rom = Reader(&byte);
        LAYOUTS.iter().map(|layout| Ok((layout.name, draw(&rom, layout, programs)?))).collect::<Result<_, String>>().map(Self)
    }
    pub fn effects(&self) -> BTreeMap<&'static str, &Effect> {
        self.0.iter().map(|(name, drawn)| (*name, &drawn.effect)).collect()
    }
    /// The sheet with the frames of an effect.
    pub fn image(&self, file: &str) -> Option<&Image> {
        self.0.iter().find(|(name, _)| sheet(name) == file).map(|(_, drawn)| &drawn.image)
    }
}

fn sheet(name: &str) -> String {
    format!("{FOLDER}{name}.png")
}
pub fn sheets() -> impl Iterator<Item = String> {
    LAYOUTS.iter().map(|layout| sheet(layout.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compressed_bytes_are_read_again() {
        // Three bytes, then a copy of five from three before.
        let packed = [0x10, 8, 0, 0, 0x10, 1, 2, 3, 0x20, 2];
        let byte = |at: u32| packed.get(at as usize).copied();
        assert_eq!(Reader(&byte).unpack(0), Ok(vec![1, 2, 3, 1, 2, 3, 1, 2]));
        assert!(Reader(&|_| None).unpack(0).is_err());
    }

    #[test]
    fn pieces_have_signed_places() {
        assert_eq!(bounds(&[0xd8, 4, 0]), Ok(((4, -40), (1, 1))));
        assert_eq!(bounds(&[0x4003, 0x41ed, 0]), Ok(((-19, 3), (4, 1))));
        assert!(bounds(&[0x0100, 0, 0]).is_err());
    }
}
