//! Animations of the sprites: the pictures of each action, their order and their time.
//! Format: docs/asset_pack.md.
use super::*;
use crate::asset_pack::Extension;
use std::collections::HashMap;

pub const SCHEMA: &str = "ffta-animations-1";
pub const FOLDER: &str = "data/animations";
/// Pointers of an action: three parts seen from the front, then from the back.
pub(super) const PARTS: usize = 6;
pub(super) const STEP: usize = 20;
/// The game copies at most this many tiles for one picture.
const MAX_TILES: usize = 24;
/// Room in video memory for units; a few large ones have more.
const USUAL_TILES: usize = 16;
/// How many ways to divide a drawing are compared.
const GRIDS: usize = 12;
const COMMANDS: [(u8, &str); 2] = [(3, "x"), (4, "y")];
const FLIPS: [&str; 4] = ["", "x", "y", "xy"];

/// Actions whose number the game takes from the state of the unit or from its weapon.
const UNIT_ACTIONS: [(usize, &str); 21] = [
    (0, "standing"),
    (1, "walking"),
    (2, "hit"),
    (3, "weak"),
    (5, "fallen"),
    (12, "bare hands, higher target"),
    (13, "bare hands, target at the same height"),
    (14, "bare hands, lower target"),
    (17, "preparing an ability"),
    (18, "using an ability"),
    (20, "blade or knife, higher target"),
    (21, "blade or knife, target at the same height"),
    (22, "blade or knife, lower target"),
    (23, "rapier or spear, higher target"),
    (24, "rapier or spear, target at the same height"),
    (25, "rapier or spear, lower target"),
    (26, "bow, higher target"),
    (27, "bow, target at the same height"),
    (28, "gun, or bow with a lower target"),
    (29, "staff, rod, mace or instrument, higher target"),
    (30, "staff, rod, mace or instrument, target at the same height"),
];
const LAST_UNIT_ACTION: (usize, &str) = (31, "staff, rod, mace or instrument, lower target");
const WEAPON_ACTIONS: [(usize, &str); 3] = [(0, "higher target"), (1, "target at the same height"), (2, "lower target")];

/// The first of the three actions that a unit attacks with, by the type of its weapon. The others
/// are for targets at the same height and lower. A gun only uses the last.
const ATTACKS: [(&[&str], usize, usize); 5] = [
    (&["knuckles", "soul"], 12, 14),
    (&["sword", "blade", "saber", "knightsword", "greatsword", "broadsword", "knife", "katana"], 20, 22),
    (&["rapier", "spear"], 23, 25),
    (&["bow", "greatbow"], 26, 28),
    (&["staff", "rod", "mace", "instrument"], 29, LAST_UNIT_ACTION.0),
];
const GUN: (&str, usize) = ("gun", 28);

/// The actions that a unit needs to attack with a weapon of this type; none for other items.
pub fn attack_actions(kind: &str) -> Vec<String> {
    let group = ATTACKS.iter().find(|(kinds, ..)| kinds.contains(&kind)).map(|(_, first, last)| *first..=*last);
    let gun = (kind == GUN.0).then_some(GUN.1..=GUN.1);
    group.or(gun).into_iter().flatten().map(action_name).collect()
}

/// One moment of an animation.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Step {
    /// Number of a picture on the sheet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<usize>,
    /// The sheet of another sprite that has the picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    /// Move the picture from the unit's place, right and down.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<[i16; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flip: Option<String>,
    /// Order in depth among the parts of a unit; larger numbers are in front.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<i8>,
    /// Mirror the picture that is already shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide: Option<bool>,
    /// Number given to the action that waits for this moment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal: Option<u8>,
    pub time: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Action {
    /// When the game shows it. For the reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shows: Option<String>,
    /// Use the animations of another action of this sprite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub same_as: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub front: Option<Vec<Step>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub front_2: Option<Vec<Step>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub front_3: Option<Vec<Step>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back: Option<Vec<Step>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_2: Option<Vec<Step>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_3: Option<Vec<Step>>,
}
impl Action {
    pub(super) const NAMES: [&'static str; PARTS] = ["front", "front_2", "front_3", "back", "back_2", "back_3"];
    pub(super) fn parts(&self) -> [&Option<Vec<Step>>; PARTS] {
        [&self.front, &self.front_2, &self.front_3, &self.back, &self.back_2, &self.back_3]
    }
    fn parts_mut(&mut self) -> [&mut Option<Vec<Step>>; PARTS] {
        [&mut self.front, &mut self.front_2, &mut self.front_3, &mut self.back, &mut self.back_2, &mut self.back_3]
    }
}

/// Actions by two-digit number.
pub type Actions = BTreeMap<String, Action>;
/// By sprite number.
pub type Animations = BTreeMap<usize, Actions>;

pub fn file_name(id: usize) -> String {
    format!("{FOLDER}/{id:04}.json")
}
fn action_name(id: usize) -> String {
    format!("{id:02}")
}
fn unit_action(id: usize, weapon: bool) -> Option<String> {
    let names = if weapon { &WEAPON_ACTIONS[..] } else { &UNIT_ACTIONS[..] };
    let extra = [LAST_UNIT_ACTION];
    let mut names = names.iter().chain(extra.iter().filter(|_| !weapon));
    names.find(|(action, _)| *action == id).map(|(_, name)| name.to_string())
}

/// A picture as the animations refer to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Drawn {
    pub pixels: u32,
    pub list: u32,
    pub tiles: usize,
}
/// Pictures that are new or no longer in their original place, by sheet and number.
pub(super) type Redrawn = BTreeMap<(usize, usize), Drawn>;

impl Sprites {
    fn step(&self, id: usize, bytes: &[u8]) -> Result<Step, String> {
        let half = |at: usize| i16::from_le_bytes([bytes[at], bytes[at + 1]]);
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let mut step = Step { time: bytes[8], ..Step::default() };
        match bytes[9] {
            1 => {
                let (sheet, number) = *self.owners.get(&word(0)).ok_or("an animation shows an unknown picture")?;
                step.frame = Some(number);
                step.sheet = (sheet != id).then(|| format!("{sheet:04}"));
                step.at = Some([half(12), half(14)]);
                let flip = usize::from(bytes[17] != 0) + 2 * usize::from(bytes[18] != 0);
                step.flip = (flip != 0).then(|| FLIPS[flip].into());
                step.layer = (bytes[11] != 0).then_some(bytes[11] as i8);
            }
            2 => step.at = Some([half(12), half(14)]),
            6 => step.hide = Some(true),
            8 => step.signal = Some(bytes[10]),
            command => step.turn = COMMANDS.iter().find(|(number, _)| *number == command).map(|(_, axis)| axis.to_string()),
        }
        Ok(step)
    }

    fn steps(&self, id: usize, sequence: u32) -> Result<Vec<Step>, String> {
        self.sequences[&sequence][4..].chunks_exact(STEP).map(|step| self.step(id, step)).collect()
    }

    /// The first action with the same animations as this one.
    fn repeated(sprite: &Sprite, action: usize) -> Option<usize> {
        let slots = |action: usize| &sprite.slots[action * PARTS..(action + 1) * PARTS];
        if slots(action).iter().all(|slot| *slot == 0) {
            return None;
        }
        (0..action).find(|other| slots(*other) == slots(action))
    }

    /// Numbers of the sprites with animations of their own.
    pub fn animated(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.sprites.len()).filter(|id| !self.sprites[*id].slots.is_empty())
    }

    /// Numbers of the actions that a sprite has.
    pub fn actions(&self, id: usize) -> Vec<String> {
        let slots = self.sprites.get(id).map_or(&[][..], |sprite| &sprite.slots);
        slots.chunks_exact(PARTS).enumerate().filter(|(_, slots)| slots.iter().any(|slot| *slot != 0)).map(|(number, _)| action_name(number)).collect()
    }

    pub fn export_animations(&self, id: usize) -> Result<Actions, String> {
        let sprite = self.sprites.get(id).filter(|sprite| !sprite.slots.is_empty()).ok_or("this sprite has no animations")?;
        let mut actions = Actions::new();
        for (number, slots) in sprite.slots.chunks_exact(PARTS).enumerate().filter(|(_, slots)| slots.iter().any(|slot| *slot != 0)) {
            let mut action = Action::default();
            if !sprite.info.used_by.is_empty() {
                action.shows = unit_action(number, sprite.weapon);
            }
            if let Some(other) = Self::repeated(sprite, number) {
                action.same_as = Some(action_name(other));
            } else {
                for (part, slot) in action.parts_mut().into_iter().zip(slots).filter(|(_, slot)| **slot != 0) {
                    *part = Some(self.steps(id, *slot)?);
                }
            }
            actions.insert(action_name(number), action);
        }
        Ok(actions)
    }

    pub(super) fn encode(&self, id: usize, room: usize, step: &Step, redrawn: &Redrawn) -> Result<[u8; STEP], String> {
        let mut bytes = [0; STEP];
        bytes[8] = step.time;
        if step.time == 0 {
            return Err("`time` goes from 1 to 255".into());
        }
        let kinds = [step.frame.is_some(), step.turn.is_some(), step.hide.is_some(), step.signal.is_some()];
        let kinds = kinds.iter().filter(|given| **given).count();
        if kinds > 1 || step.at.is_some() && step.frame.is_none() && kinds != 0 {
            return Err("a step has one of `frame`, `turn`, `hide`, `signal`, or `at` alone".into());
        }
        if step.frame.is_none() && (step.sheet.is_some() || step.flip.is_some() || step.layer.is_some()) {
            return Err("`sheet`, `flip` and `layer` need a `frame`".into());
        }
        if let Some([x, y]) = step.at {
            if !(-255..=255).contains(&x) || !(-255..=255).contains(&y) {
                return Err("`at` goes from -255 to 255".into());
            }
            bytes[12..14].copy_from_slice(&x.to_le_bytes());
            bytes[14..16].copy_from_slice(&y.to_le_bytes());
        }
        if let Some(number) = step.frame {
            let sheet = match &step.sheet {
                None => id,
                Some(name) => super::sprite_number(name).ok_or_else(|| format!("unknown sheet {name:?}; use four digits, like \"0007\""))?,
            };
            let drawn = self.drawn(sheet, number, redrawn).ok_or_else(|| {
                let count = self.sprites.get(sheet).map_or(0, |sprite| sprite.frames.len());
                format!("frame {number} is not on sheet {sheet:04}, which has {count} and what you draw after them")
            })?;
            if drawn.tiles > room {
                return Err(format!("frame {number} of sheet {sheet:04} needs {} squares of 8x8 pixels; this sprite has room for {room}", drawn.tiles));
            }
            bytes[..4].copy_from_slice(&drawn.pixels.to_le_bytes());
            bytes[4..8].copy_from_slice(&drawn.list.to_le_bytes());
            bytes[9] = 1;
            bytes[11] = step.layer.unwrap_or(0) as u8;
            let flip = step.flip.as_deref().unwrap_or("");
            let flip = FLIPS.iter().position(|name| *name == flip).ok_or("`flip` is \"x\", \"y\" or \"xy\"")?;
            (bytes[17], bytes[18]) = (flip as u8 & 1, flip as u8 >> 1);
        } else if let Some(axis) = &step.turn {
            bytes[9] = COMMANDS.iter().find(|(_, name)| name == axis).ok_or("`turn` is \"x\" or \"y\"")?.0;
        } else if let Some(hide) = step.hide {
            if !hide {
                return Err("`hide` can only be true; show a `frame` to end it".into());
            }
            bytes[9] = 6;
        } else if let Some(signal) = step.signal {
            if signal > 3 {
                return Err("`signal` goes from 0 to 3".into());
            }
            (bytes[9], bytes[10]) = (8, signal);
        } else if step.at.is_some() {
            bytes[9] = 2;
        }
        Ok(bytes)
    }

    fn drawn(&self, sheet: usize, number: usize, redrawn: &Redrawn) -> Option<Drawn> {
        redrawn.get(&(sheet, number)).copied().or_else(|| {
            let frame = self.sprites.get(sheet)?.frames.get(number)?;
            Some(Drawn { pixels: frame.offset - PIXEL_BASE, list: frame.list, tiles: frame.tiles.len() / TILE_BYTES })
        })
    }

    /// New animations, and the original ones with the pictures that moved.
    pub(super) fn build_animations(&self, edits: &Animations, redrawn: &Redrawn, extension: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        for (&id, actions) in edits {
            match self.build_sprite(id, actions, redrawn) {
                Ok(changes) => {
                    // Actions often share an animation.
                    let mut places = HashMap::new();
                    for (slot, bytes) in changes {
                        let place = match places.get(&bytes) {
                            Some(place) => Ok(*place),
                            None => extension.add(&mut segments, bytes.clone()),
                        };
                        match place {
                            Ok(place) => {
                                places.insert(bytes, place);
                                let offset = self.sprites[id].root + slot as u32 * 4;
                                segments.push(Segment { offset, bytes: (GUEST_ROM + place).to_le_bytes().into() });
                            }
                            Err(error) => errors.push(error),
                        }
                    }
                }
                Err(found) => errors.extend(found.into_iter().map(|error| format!("{}: {error}", file_name(id)))),
            }
        }
        // Who else shows a picture that is no longer in its place.
        let mut too_large = BTreeSet::new();
        for (&offset, bytes) in &self.sequences {
            let mut moved = bytes.clone();
            for step in moved[4..].chunks_exact_mut(STEP).filter(|step| step[9] == 1) {
                let pixels = u32::from_le_bytes(step[..4].try_into().unwrap());
                let place = self.owners.get(&pixels);
                let Some((&(sheet, number), drawn)) = place.and_then(|place| Some((place, redrawn.get(place)?))) else { continue };
                step[..4].copy_from_slice(&drawn.pixels.to_le_bytes());
                step[4..8].copy_from_slice(&drawn.list.to_le_bytes());
                let room = self.sprites.iter().filter(|sprite| sprite.slots.contains(&offset)).map(|sprite| sprite.room).min();
                if let Some(room) = room.filter(|room| drawn.tiles > *room) {
                    too_large.insert((sheet, number, drawn.tiles, room));
                }
            }
            if moved != *bytes {
                segments.push(Segment { offset, bytes: moved });
            }
        }
        errors.extend(too_large.into_iter().map(|(sheet, number, tiles, room)| {
            format!("{}: frame {number} needs {tiles} squares of 8x8 pixels; there is room for {room}", sheet_name(sheet))
        }));
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }

    /// Pointers to change, with the bytes of their new animation.
    fn build_sprite(&self, id: usize, edits: &Actions, redrawn: &Redrawn) -> Result<Vec<(usize, Vec<u8>)>, Vec<String>> {
        let sprite = self.sprites.get(id).ok_or_else(|| vec![format!("sprites go from 0000 to {:04}", COUNT - 1)])?;
        if sprite.slots.is_empty() {
            let other = sprite.info.same_as.as_deref().unwrap_or("another sprite");
            return Err(vec![format!("the animations of this sprite are in {other}")]);
        }
        let count = sprite.slots.len() / PARTS;
        let number = |name: &str| name.parse().ok().filter(|n| *n < count && action_name(*n) == name);
        let mut errors = Vec::new();
        // New content by pointer.
        let mut changed: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
        // Which action each one repeats, in the end.
        let mut follows: BTreeMap<usize, usize> = (0..count).filter_map(|action| Some((action, Self::repeated(sprite, action)?))).collect();
        let original = follows.clone();
        for (name, edit) in edits {
            let Some(action) = number(name) else {
                errors.push(format!("action {name:?}: this sprite has actions from \"00\" to {:?}", action_name(count - 1)));
                continue;
            };
            let known = unit_action(action, sprite.weapon).filter(|_| !sprite.info.used_by.is_empty());
            if edit.shows.is_some() && edit.shows != known {
                errors.push(format!("action {name}: `shows` only describes the action and cannot be edited"));
            }
            let own = edit.parts().iter().any(|part| part.is_some());
            match &edit.same_as {
                Some(_) if own => {
                    errors.push(format!("action {name}: give either `same_as` or the steps"));
                    continue;
                }
                Some(other) => match number(other) {
                    Some(other) if other != action => {
                        follows.insert(action, other);
                    }
                    _ => errors.push(format!("action {name}: `same_as` {other:?} is not another action of this sprite")),
                },
                None if own => {
                    follows.remove(&action);
                }
                None => {}
            }
            for (part, steps) in edit.parts().into_iter().enumerate() {
                let Some(steps) = steps else { continue };
                let slot = action * PARTS + part;
                let place = format!("action {name} {}", Action::NAMES[part]);
                match self.build_steps(id, sprite.slots[slot], steps, redrawn) {
                    Ok(Some(bytes)) => {
                        changed.insert(slot, bytes);
                    }
                    Ok(None) => {}
                    Err(error) => errors.push(format!("{place}: {error}")),
                }
            }
        }
        let mut result = changed.clone();
        for (&action, &first) in &follows {
            let mut source = first;
            for _ in 0..count {
                source = follows.get(&source).copied().unwrap_or(source);
            }
            if follows.contains_key(&source) {
                errors.push(format!("action {}: `same_as` goes round in a circle", action_name(action)));
                continue;
            }
            for part in 0..PARTS {
                let (from, to) = (source * PARTS + part, action * PARTS + part);
                if let Some(bytes) = changed.get(&from) {
                    result.insert(to, bytes.clone());
                } else if original.get(&action) != Some(&first) && sprite.slots[from] != sprite.slots[to] {
                    match sprite.slots[from] {
                        0 => errors.push(format!("action {}: action {} has no {}", action_name(action), action_name(source), Action::NAMES[part])),
                        slot => {
                            result.insert(to, self.moved(slot, redrawn));
                        }
                    }
                }
            }
        }
        if errors.is_empty() { Ok(result.into_iter().collect()) } else { Err(errors) }
    }

    /// The bytes of an original animation, with the pictures that moved.
    fn moved(&self, sequence: u32, redrawn: &Redrawn) -> Vec<u8> {
        let mut bytes = self.sequences[&sequence].clone();
        for step in bytes[4..].chunks_exact_mut(STEP).filter(|step| step[9] == 1) {
            let pixels = u32::from_le_bytes(step[..4].try_into().unwrap());
            if let Some(drawn) = self.owners.get(&pixels).and_then(|place| redrawn.get(place)) {
                step[..4].copy_from_slice(&drawn.pixels.to_le_bytes());
                step[4..8].copy_from_slice(&drawn.list.to_le_bytes());
            }
        }
        bytes
    }

    /// None if the steps are the original ones.
    fn build_steps(&self, id: usize, sequence: u32, steps: &[Step], redrawn: &Redrawn) -> Result<Option<Vec<u8>>, String> {
        if steps.is_empty() {
            return Err("an animation needs at least one step".into());
        }
        let original = if sequence == 0 { Vec::new() } else { self.steps(id, sequence)? };
        if original == steps {
            return Ok(None);
        }
        let mut bytes = (u16::try_from(steps.len()).map_err(|_| "too many steps")? as u32).to_le_bytes().to_vec();
        for (i, step) in steps.iter().enumerate() {
            bytes.extend(self.encode(id, self.sprites[id].room, step, redrawn).map_err(|e| format!("step {}: {e}", i + 1))?);
        }
        let signals = |steps: &[Step]| steps.iter().filter_map(|step| step.signal).collect::<BTreeSet<_>>();
        if let Some(lost) = signals(&original).difference(&signals(steps)).next() {
            return Err(format!("the step with `signal` {lost} is missing; the game waits for it and would stop"));
        }
        Ok(Some(bytes))
    }
}

/// Room for the pictures of a sprite, in tiles. `stated` is what the game reserves, where the
/// dataset knows it.
pub(super) fn room(stated: usize, frames: impl Iterator<Item = usize>) -> usize {
    frames.max().unwrap_or(0).max(if stated == 0 { USUAL_TILES } else { stated }).min(MAX_TILES)
}

/// Divide a drawing into pieces that the console can show. `dots` are its colored pixels, from the
/// origin. Returns the pieces and their tiles.
pub(super) fn pack(dots: &[(i32, i32, u8)], room: usize) -> Result<(List, Vec<u8>), String> {
    // The grid of 8x8 squares can start at any pixel. The places that need fewest squares come first.
    let mut grids: Vec<_> = (0..64)
        .map(|shift| {
            let (left, top) = (shift % 8, shift / 8);
            let cells = dots.iter().map(|(x, y, _)| ((y - top).div_euclid(8), (x - left).div_euclid(8))).collect::<BTreeSet<_>>();
            (cells, left, top)
        })
        .collect();
    grids.sort_by_key(|(cells, ..)| cells.len());
    let fewest = grids[0].0.len();
    let mut best: Option<(usize, usize, i32, i32, Vec<Piece>)> = None;
    for (cells, left, top) in grids.into_iter().take(GRIDS).filter(|(cells, ..)| cells.len() <= room) {
        // With some waste there are fewer pieces; the console draws at most 128 of them.
        let spare = room - cells.len();
        for waste in [0, spare / 2, spare] {
            let pieces = cover(&cells, waste, room);
            let tiles = pieces.iter().map(|piece| piece.tiles()).sum::<usize>();
            if best.as_ref().is_none_or(|(count, size, ..)| (pieces.len(), tiles) < (*count, *size)) {
                best = Some((pieces.len(), tiles, left, top, pieces));
            }
        }
    }
    let Some((_, tiles, left, top, pieces)) = best else {
        return Err(format!("needs {fewest} squares of 8x8 pixels; there is room for {room}"));
    };
    let mut bytes = vec![0; tiles * TILE_BYTES];
    let mut list = List { source_offset: 0, objects: Vec::new() };
    let mut first = 0;
    for piece in &pieces {
        let (x, y) = (piece.column * 8 + left, piece.row * 8 + top);
        if !(-256..256).contains(&x) || !(-128..128).contains(&y) {
            return Err("is too far from its origin".into());
        }
        for (dot_x, dot_y, color) in dots {
            let (dx, dy) = (dot_x - x, dot_y - y);
            if (0..piece.columns as i32 * 8).contains(&dx) && (0..piece.rows as i32 * 8).contains(&dy) {
                let tile = first + (dy / 8) as usize * piece.columns + (dx / 8) as usize;
                bytes[tile * TILE_BYTES + (dy % 8 * 4 + dx % 8 / 2) as usize] |= color << (dx % 2 * 4);
            }
        }
        let attributes = [(y as u8) as u16 | piece.shape << 14, (x as u16 & 511) | piece.size << 14, first as u16];
        list.objects.push(super::super::obj_lists::Object::from_attributes(attributes));
        first += piece.tiles();
    }
    Ok((list, bytes))
}

struct Piece {
    row: i32,
    column: i32,
    columns: usize,
    rows: usize,
    shape: u16,
    size: u16,
}
impl Piece {
    fn tiles(&self) -> usize {
        self.columns * self.rows
    }
}

/// Cover all cells with few pieces, at most `waste` empty cells in all.
fn cover(cells: &BTreeSet<(i32, i32)>, mut waste: usize, room: usize) -> Vec<Piece> {
    let mut sizes: Vec<_> = SIZES.iter().enumerate().flat_map(|(shape, sizes)| sizes.iter().enumerate().map(move |(size, area)| (*area, shape, size))).collect();
    sizes.retain(|((columns, rows), ..)| columns * rows <= room);
    sizes.sort_by_key(|((columns, rows), shape, _)| (std::cmp::Reverse(columns * rows), *shape));
    let mut left = cells.clone();
    let mut pieces = Vec::new();
    while !left.is_empty() {
        // The piece with the most new cells; among equals, the smallest.
        let mut best: Option<(usize, usize, Piece)> = None;
        for &((columns, rows), shape, size) in &sizes {
            for &(row, column) in &left {
                // Also start above or before a cell, so that the piece ends on it.
                for (up, back) in [(0, 0), (rows as i32 - 1, 0), (0, columns as i32 - 1)] {
                    let (row, column) = (row - up, column - back);
                    let inside = (0..rows * columns).filter(|i| left.contains(&(row + (i / columns) as i32, column + (i % columns) as i32))).count();
                    let empty = rows * columns - inside;
                    if empty <= waste && best.as_ref().is_none_or(|(most, least, _)| inside > *most || inside == *most && empty < *least) {
                        best = Some((inside, empty, Piece { row, column, columns, rows, shape: shape as u16, size: size as u16 }));
                    }
                }
            }
        }
        let (_, empty, piece) = best.expect("a square of 8x8 always fits");
        waste -= empty;
        for i in 0..piece.tiles() {
            left.remove(&(piece.row + (i / piece.columns) as i32, piece.column + (i % piece.columns) as i32));
        }
        pieces.push(piece);
    }
    pieces
}
