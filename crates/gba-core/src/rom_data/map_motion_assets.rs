//! Moving squares of the battle maps, such as running water: their steps and file names.
//! The pictures are layers like those of `map_picture_assets`. Format: docs/asset_pack.md.
use super::bg_transfers::{Control, Frame, MAX_FRAMES, SLOTS};
use super::map_picture_assets::{layer_name, layer_number, Tile};
use super::portrait_assets::Image;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ops::Range;

pub const SCHEMA: &str = "ffta-map-animations-1";
/// The game runs four at once and breaks with one more. No original map has more than three.
pub const LETTERS: [&str; 3] = ["a", "b", "c"];
/// Highest number of a picture.
const PICTURES: usize = 64;
/// The game copies this many squares of an animation in a sixtieth of a second.
const COPIED: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// 1 is the picture of the map itself.
    pub picture: usize,
    /// In sixtieths of a second.
    pub time: u16,
}
/// The steps of each animation, by letter.
pub type Motions = BTreeMap<String, Vec<Step>>;
/// By number of the map.
pub type MotionEdits = BTreeMap<usize, Motions>;
/// Number of a layer, of an animation, and of a picture from 2.
pub type Place = (usize, usize, usize);
pub type MovingLayers = BTreeMap<Place, Image>;

pub fn picture_name((layer, animation, picture): Place) -> String {
    let layer = layer_name(layer);
    format!("{}_{}{picture}.png", layer.strip_suffix(".png").unwrap(), LETTERS[animation])
}
pub fn picture_place(name: &str) -> Option<Place> {
    picture_place_from(name, 2)
}

pub fn hd_picture_place(name: &str) -> Option<Place> {
    picture_place_from(name, 1)
}

fn picture_place_from(name: &str, first: usize) -> Option<Place> {
    let (layer, end) = name.strip_suffix(".png")?.rsplit_once('_')?;
    let animation = LETTERS.iter().position(|letter| end.starts_with(letter))?;
    let place = (layer_number(&format!("{layer}.png"))?, animation, end[1..].parse().ok()?);
    ((first..=PICTURES).contains(&place.2) && picture_name(place) == name).then_some(place)
}

/// Tiles that the game replaces while it runs.
pub(super) struct Motion {
    /// Which of the links of the map describes it.
    pub slot: usize,
    pub tiles: Range<usize>,
    pub steps: Vec<Step>,
    /// All the tiles in each picture.
    pub pictures: Vec<Vec<Tile>>,
}
impl Motion {
    pub fn new(slot: usize, first: usize, control: &Control, source: &[Tile]) -> Result<Self, String> {
        let tiles = first..first + usize::from(control.transfer_bytes) / 32;
        let mut starts: Vec<u16> = Vec::new();
        let mut steps = Vec::new();
        for frame in &control.frames {
            let picture = starts.iter().position(|start| *start == frame.source_tile).unwrap_or_else(|| {
                starts.push(frame.source_tile);
                starts.len() - 1
            });
            steps.push(Step { picture: picture + 1, time: frame.duration_ticks });
        }
        let picture = |start: &u16| source.get(usize::from(*start)..)?.get(..tiles.len()).map(<[Tile]>::to_vec);
        let pictures = starts.iter().map(picture).collect::<Option<_>>().ok_or("map animation outside its tiles")?;
        Ok(Self { slot, tiles, steps, pictures })
    }
}

/// The steps of each animation after the edits; none where there is no animation.
pub(super) fn plan(
    map: usize,
    motions: &[Motion],
    edits: Option<&Motions>,
    drawn: &BTreeMap<Place, &Image>,
) -> Result<[Vec<Step>; LETTERS.len()], Vec<String>> {
    let mut plans: [Vec<Step>; LETTERS.len()] = std::array::from_fn(|i| motions.get(i).map(|motion| motion.steps.clone()).unwrap_or_default());
    let mut errors = Vec::new();
    for (letter, steps) in edits.into_iter().flatten() {
        let place = format!("data/map_animations.json map {map:04} {letter}");
        let Some(animation) = LETTERS.iter().position(|other| other == letter) else {
            errors.push(format!("{place}: animations are called {}", LETTERS.join(", ")));
            continue;
        };
        if steps.len() > MAX_FRAMES || steps.iter().any(|step| !(1..=PICTURES).contains(&step.picture) || step.time == 0) {
            errors.push(format!("{place}: up to {MAX_FRAMES} steps, pictures 1 to {PICTURES}, and each step has a time"));
            continue;
        }
        let known = motions.get(animation).map_or(1, |motion| motion.pictures.len());
        for picture in (known + 1..=last(steps)).filter(|picture| steps.iter().any(|step| step.picture == *picture)) {
            let files = [0, 1].map(|layer| (map * 2 + layer, animation, picture));
            if !files.iter().any(|file| drawn.contains_key(file)) {
                errors.push(format!("{place}: picture {picture} needs {} or {}", picture_name(files[0]), picture_name(files[1])));
            }
        }
        plans[animation] = steps.clone();
    }
    for place in drawn.keys().filter(|place| !plans[place.1].iter().any(|step| step.picture == place.2)) {
        let letter = LETTERS[place.1];
        errors.push(format!("{}: no step of map {map:04} {letter} in data/map_animations.json shows it", picture_name(*place)));
    }
    if errors.is_empty() { Ok(plans) } else { Err(errors) }
}

/// Highest picture that the steps show.
pub(super) fn last(steps: &[Step]) -> usize {
    steps.iter().map(|step| step.picture).max().unwrap_or(0)
}

/// What the game reads to run an animation.
#[derive(Debug, PartialEq)]
pub(super) struct Program {
    pub first: usize,
    pub control: Vec<u8>,
    pub tiles: Vec<Tile>,
}
impl Program {
    /// `columns` has the pictures of each moving square.
    pub fn new(first: usize, steps: &[Step], columns: &[Vec<Tile>]) -> Result<Self, String> {
        let least = columns.len().div_ceil(COPIED);
        if steps.iter().any(|step| usize::from(step.time) < least) {
            return Err(format!("moves {} different squares of 8x8 pixels, so every step needs a time of {least} or more", columns.len()));
        }
        let frames = steps.iter().map(|step| Frame { duration_ticks: step.time, source_tile: ((step.picture - 1) * columns.len()) as u16 });
        let control = Control { relative_source: 0, transfer_bytes: (columns.len() * 32) as u16, header_byte3: 0, frames: frames.collect() };
        let tiles = (0..last(steps)).flat_map(|picture| columns.iter().map(move |column| column[picture])).collect();
        Ok(Self { first, control: control.source_bytes()?, tiles })
    }
}
/// Where the record of a map has the steps, the tiles and the destination of an animation.
pub(super) fn fields(slot: usize) -> [u32; 3] {
    match slot as u32 {
        0 => [0x14, 0x18, 0x1c],
        slot => [0x20, 0x30, 0x40].map(|field| field + (slot - 1) * 4),
    }
}
/// The link for each letter: its own, or a free one.
pub(super) fn slots(motions: &[Motion]) -> [usize; LETTERS.len()] {
    let mut free = (0..SLOTS).filter(|slot| !motions.iter().any(|motion| motion.slot == *slot));
    std::array::from_fn(|i| motions.get(i).map_or_else(|| free.next().unwrap(), |motion| motion.slot))
}
