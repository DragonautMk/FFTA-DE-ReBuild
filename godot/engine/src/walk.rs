//! How a unit moves on the screen, one picture of the game (a sixtieth of a second) at a time.
//!
//! Translated from the original: `0809EFA4` walks, hops, leaps and flies, `080A03EC` pushes. Positions are those of
//! the original too: a cell is 32 wide and a step of height is 16, see `docs/battle_rules.md`. `0809EF30` and
//! `080E6E98` teleport.
//! `tools/compare_walk.py` compares every picture with the original.

use crate::field::{Cell, Field, Mover};
use crate::rules::{towards, Status, Unit, FACINGS};
use serde::{Deserialize, Serialize};

/// Width of a cell and height of a step in the space where the units move.
pub const CELL: i32 = 32;
pub const LEVEL: i32 = 16;

/// The actions of `data/animations` that a move uses, as `0809BA84` numbers them: 0, 1, 2, 3, 4 and 5.
pub mod action {
    pub const STANDING: &str = "00";
    pub const HOPPING: &str = "01";
    pub const HIT: &str = "02";
    pub const FLYING: &str = "16";
    pub const CROUCHING: &str = "17";
    pub const SPRINGING: &str = "18";
}

/// Distance in one picture. `0812AB5C` gives these to every move in battle.
const WALK_SPEED: i32 = 2;
const FLY_SPEED: i32 = 3;
/// Flying up or down more than forward, and leaping over a cell.
const FAST_SPEED: i32 = 4;
/// Pictures of a pause, at both ends of a jump.
const PAUSE: u32 = 8;
/// How much higher than its ends a jump goes, and how much more if they are equal (`0809E930`).
const JUMP_RISE: i32 = LEVEL / 2;
const LEVEL_JUMP_RISE: i32 = LEVEL;

/// Distances from the middle of a cell between which a walking unit has one foot forward (`0809E838`).
const STRIDE: std::ops::RangeInclusive<i32> = CELL / 4..=CELL * 3 / 4 - 1;

/// A cell of a way and how high the unit stands there.
pub type Stop = (Cell, i32);

/// What a picture shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pose {
    /// Across, up and down the map.
    pub at: [i32; 3],
    pub facing: u8,
    pub action: &'static str,
    /// The step of the action that stays on the screen. Without one the action runs.
    pub step: Option<u8>,
    /// Pictures since the action began.
    pub time: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light: Option<Light>,
}

/// What a teleport shows over the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Light {
    /// How much of the colors of the unit is added to what is on the screen, and how much of the latter stays, in
    /// sixteenths.
    pub glow: [u8; 2],
    /// Only the light is there, not the unit.
    pub hidden: bool,
    /// Animation of the effect, and pictures since it began.
    pub shards: Option<(usize, u32)>,
}

/// An effect of `data/visual_effects.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Effect {
    pub animations: Vec<Animation>,
    pub blends: Vec<Blend>,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Animation {
    pub start: u32,
    pub steps: Vec<Shown>,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Shown {
    pub time: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Blend {
    pub from: [u8; 2],
    pub steps: Vec<Mix>,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Mix {
    pub time: u32,
    pub to: [u8; 2],
}

/// `080E4118`, `080E415C`: from one value to another in so many pictures, without the first value.
fn fade(from: u8, to: u8, time: u32) -> impl Iterator<Item = u8> {
    let (span, time) = (i32::from(from.abs_diff(to)), time as i32);
    let (mut value, mut left) = (from, time / 2);
    (0..time).map(move |_| {
        left -= span;
        while left < 0 {
            left += time;
            value = if to < from { value - 1 } else { value + 1 };
        }
        value
    })
}

impl Blend {
    /// The mix in each picture (`080D77C4`).
    fn mixes(&self) -> Vec<[u8; 2]> {
        let mut mixes = vec![self.from];
        for step in &self.steps {
            let [unit, rest] = mixes[mixes.len() - 1];
            mixes.extend(fade(unit, step.to[0], step.time).zip(fade(rest, step.to[1], step.time)).map(|(a, b)| [a, b]));
        }
        mixes
    }
}

/// The place of a unit that stands: the middle of its cell (`0809D580`).
pub fn place((cell, height): Stop) -> [i32; 3] {
    [cell.0 * CELL + CELL / 2, height * LEVEL, cell.1 * CELL + CELL / 2]
}

/// The cell under a place.
pub fn cell_under(at: [i32; 3]) -> Cell {
    (at[0].div_euclid(CELL), at[2].div_euclid(CELL))
}

fn toward(now: i32, goal: i32, way: i32) -> i32 {
    let next = now + way;
    if (now < goal && goal < next) || (next < goal && goal < now) { goal } else { next }
}

/// The unit on the screen.
struct Figure {
    pose: Pose,
    shown: Vec<Pose>,
}

impl Figure {
    fn new(at: [i32; 3], facing: u8, walking: &'static str) -> Self {
        let pose = Pose { at, facing, action: walking, step: Some(0), time: 0, light: None };
        Self { pose, shown: Vec::new() }
    }

    /// `0809BA84`: the action starts again. `step` is where it stops, if it does not run.
    fn act(&mut self, action: &'static str, facing: u8, step: Option<u8>) {
        self.pose = Pose { at: self.pose.at, facing, action, step, time: 0, light: None };
    }

    /// `08022FAC`. Crouching and springing have one step.
    fn step(&self) -> u8 {
        self.pose.step.unwrap_or(0)
    }

    /// Ends this picture.
    fn show(&mut self) {
        self.shown.push(self.pose.clone());
        self.pose.time += 1;
    }

    fn show_for(&mut self, pictures: u32) {
        for _ in 0..pictures {
            self.show();
        }
    }
}

/// The height of a jump at each distance from its start: a cubic spline through its start, top and end. `080084E4`
/// prepares it and `08008734` reads it, with 16 bits of fraction.
fn jump_heights(length: i32, from: i32, to: i32, speed: i32) -> Vec<i32> {
    const ONE: i64 = 1 << 16;
    let top = from.max(to) + JUMP_RISE + if from == to { LEVEL_JUMP_RISE } else { 0 };
    let at = [0, i64::from(length / 2) * ONE, i64::from(length) * ONE];
    // The curve ends as much above the ground as the top is above the higher end. The last picture is on the ground.
    let height = [from, top, to + JUMP_RISE].map(|h| i64::from(h) * ONE);
    let times = |a: i64, b: i64| (a * b) >> 16;
    let over = |a: i64, b: i64| a * ONE / b;
    let slope = |i: usize| over(height[i + 1] - height[i], at[i + 1] - at[i]);
    let bend = [0, over(slope(1) - slope(0), 2 * (at[2] - at[0])), 0];
    let mut heights = Vec::new();
    for distance in (0..=length).step_by(speed as usize) {
        let x = i64::from(distance) * ONE;
        let i = usize::from(x > at[1]);
        let (wide, x) = (at[i + 1] - at[i], x - at[i]);
        let curve = 3 * bend[i] + over(times(bend[i + 1] - bend[i], x), wide);
        let linear = over(height[i + 1] - height[i], wide) - times(2 * bend[i] + bend[i + 1], wide);
        heights.push(((times(times(curve, x) + linear, x) + height[i]) >> 16) as i32);
    }
    heights
}

/// A straight line of whole points (`0809E504`, `0809E59C`).
struct Line {
    at: (i32, i32),
    to: (i32, i32),
    way: (i32, i32),
    long: (i32, i32),
    error: i32,
}

impl Line {
    fn new(at: (i32, i32), to: (i32, i32)) -> Self {
        let off = (to.0 - at.0, to.1 - at.1);
        let long = (off.0.abs(), off.1.abs());
        Self { at, to, way: (off.0.signum(), off.1.signum()), long, error: long.0.max(long.1) / 2 }
    }

    fn steep(&self) -> bool {
        self.long.1 > self.long.0
    }

    /// Goes on by up to so many points. Returns how many there were.
    fn go(&mut self, points: i32) -> i32 {
        for gone in 0..points {
            if self.at == self.to {
                return gone;
            }
            if self.long.0 > self.long.1 {
                self.at.0 += self.way.0;
                self.error -= self.long.1;
                if self.error < 0 {
                    self.error += self.long.0;
                    self.at.1 += self.way.1;
                }
            } else {
                self.at.1 += self.way.1;
                self.error -= self.long.0;
                if self.error < 0 {
                    self.error += self.long.1;
                    self.at.0 += self.way.0;
                }
            }
        }
        points
    }
}

/// A cell that a flight has to clear. `rising` and `falling` tell whether the way goes up to it or down from it.
struct Peak {
    index: usize,
    height: i32,
    rising: bool,
    falling: bool,
}

/// The cells of a way that a flight goes over, up to the highest one and down again (`080A3134`).
fn peaks(heights: &[i32]) -> Vec<Peak> {
    let mut peaks = vec![Peak { index: 0, height: heights[0], rising: true, falling: false }];
    // The first cell that sticks out of the straight line of `count` cells that climbs by `rise`.
    let first_above = |from: usize, now: i32, rise: i32, count: usize, met: &dyn Fn(i32) -> bool| {
        let ahead = &heights[from..];
        ahead.iter().enumerate().position(|(i, &h)| met(h) && rise * (i as i32 + 1) / count as i32 + now < h)
    };
    let (mut at, mut now) = (1, heights[0]);
    while at < heights.len() {
        let top = *heights[at..].iter().max().unwrap_or(&now);
        if now >= top {
            break;
        }
        let count = heights[at..].iter().rposition(|&h| h == top).unwrap_or(0) + 1;
        at += first_above(at, now, top - now, count, &|h| h > now).unwrap_or(count - 1);
        now = heights[at];
        peaks.push(Peak { index: at, height: now, rising: true, falling: false });
        at += 1;
    }
    if let Some(summit) = peaks.last_mut() {
        summit.falling = true;
    }
    while at < heights.len() {
        let count = heights.len() - at;
        at += first_above(at, now, heights[heights.len() - 1] - now, count, &|h| h <= now).unwrap_or(count - 1);
        peaks.push(Peak { index: at, height: heights[at], rising: false, falling: true });
        at += 1;
    }
    peaks
}

/// How many steps a flight stays above the cell before a peak, the peak and the cell after it: the bytes at `08398DEC`.
const CLEARANCE: [i32; 3] = [5, 6, 5];
/// Points between two of the marks that bend a flight.
const FLIGHT_POINTS: usize = 8;

/// The marks that bend a flight (`080A330C`).
fn marks(peaks: &[Peak]) -> Vec<(i32, i32)> {
    let mark = |index: usize, height: i32| (index as i32 * CELL, height * LEVEL);
    let (first, last) = (&peaks[0], &peaks[peaks.len() - 1]);
    let mut marks = vec![mark(first.index, first.height), mark(first.index, first.height + CLEARANCE[0])];
    for peak in peaks.iter().take(peaks.len() - 1).skip(1) {
        if peak.rising {
            marks.push(mark(peak.index - 1, peak.height + CLEARANCE[0]));
        }
        marks.push(mark(peak.index, peak.height + CLEARANCE[1]));
        if peak.falling {
            marks.push(mark(peak.index + 1, peak.height + CLEARANCE[2]));
        }
    }
    marks.extend([mark(last.index, last.height + CLEARANCE[0]), mark(last.index, last.height)]);
    marks
}

/// The points of a flight from its start: a uniform B-spline with both ends mirrored (`08007BD4`, `08007CE8`).
fn flight_points(marks: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let curve = |values: Vec<f64>| -> Vec<i32> {
        let n = values.len() as isize;
        let value = |i: isize| match i {
            _ if i < 0 => 2.0 * values[0] - values[-i as usize],
            _ if i >= n => 2.0 * values[n as usize - 1] - values[(2 * n - 2 - i) as usize],
            _ => values[i as usize],
        };
        let mut points = Vec::new();
        for i in 0..n - 1 {
            for part in 0..FLIGHT_POINTS {
                let t = part as f64 / FLIGHT_POINTS as f64;
                let (t2, t3) = (t * t, t * t * t);
                let weights =
                    [((t2 - t) * 3.0 - t3 + 1.0) / 6.0, (t3 * 3.0 - t2 * 6.0 + 4.0) / 6.0, ((-t3 + t2 + t) * 3.0 + 1.0) / 6.0, t3 / 6.0];
                // In the order of the original, because the last bit decides some points.
                points.push((0..4).rev().fold(0.0, |sum, k| sum + value(i + k - 1) * weights[k as usize]) as i32);
            }
        }
        points.push(values[n as usize - 1] as i32);
        points
    };
    let (x0, y0) = marks[0];
    let across = curve(marks.iter().map(|m| f64::from(m.0 - x0)).collect());
    let up = curve(marks.iter().map(|m| f64::from(m.1 - y0)).collect());
    across.into_iter().zip(up).collect()
}

/// Who walks and where.
pub struct Walker<'a> {
    pub field: &'a Field,
    pub mover: &'a Mover,
    pub facing: u8,
    /// The step of its action that is on the screen. Only wings go on from it.
    pub step: u8,
    /// The action that its feet do: 0 for everybody but two totemas, see `walking_action`.
    pub walking: &'static str,
    /// Another unit on a cell: whether it is in the way of one on foot. Friends that can move are not.
    pub blocked: &'a dyn Fn(Cell) -> Option<bool>,
    /// What a teleport shows.
    pub teleport: Option<&'a Effect>,
}

/// `0809DAB0`: Adrammelech and Famfrit walk with the action that the others use to hop.
pub fn walking_action(character: u64) -> &'static str {
    if matches!(character, 29 | 32 | 72 | 73) { action::HOPPING } else { action::STANDING }
}

struct Walk<'a> {
    who: &'a Walker<'a>,
    way: Vec<Stop>,
    /// The stop that the unit left last.
    at: usize,
    facing: u8,
    step: u8,
    figure: Figure,
}

impl Walk<'_> {
    /// `0809E838`: the feet follow the distance to the next stop. True when the step changes.
    fn stride(&mut self) -> bool {
        let next = place(self.way[(self.at + 1).min(self.way.len() - 1)]);
        let now = self.figure.pose.at;
        let left = (now[0] - next[0]).abs().max((now[2] - next[2]).abs());
        let step = match (STRIDE.contains(&left), self.step) {
            (true, 1) => 2,
            (true, 3) => 0,
            (false, 0) => 1,
            (false, 2) => 3,
            (_, same) => same,
        };
        std::mem::replace(&mut self.step, step) != step
    }

    fn hold(&mut self) {
        self.figure.pose.step = Some(self.step);
    }

    fn stand(&mut self, facing: u8) {
        self.figure.act(action::STANDING, facing, None);
        self.step = if self.step <= 1 { 1 } else { 3 };
        // It runs on from this step, which the screen finds by its number.
        self.figure.pose.step = Some(self.step);
    }

    /// `0809EDE8`: goes on in a straight line. False on the stop.
    fn advance(&mut self, to: [i32; 3], speed: i32) -> bool {
        let (x, y) = FACINGS[usize::from(self.facing)];
        let at = &mut self.figure.pose.at;
        at[0] = toward(at[0], to[0], x * speed);
        at[2] = toward(at[2], to[2], y * speed);
        (at[0], at[2]) != (to[0], to[2])
    }

    fn crouch(&mut self) {
        self.figure.act(action::CROUCHING, self.facing, None);
        self.figure.show_for(PAUSE);
    }

    fn spring(&mut self) {
        self.figure.act(action::SPRINGING, self.facing, None);
        self.figure.show();
    }

    /// State 6.
    fn jump(&mut self, from: i32, to: [i32; 3], speed: i32) {
        let start = self.figure.pose.at;
        let length = (start[0] - to[0]).abs() + (start[2] - to[2]).abs();
        let heights = jump_heights(length, from, to[1], speed);
        for height in heights.into_iter().skip(1) {
            self.figure.pose.at[1] = height;
            if !self.advance(to, speed) {
                // The next thing that the unit does starts in the same picture.
                self.figure.pose.at[1] = to[1];
                break;
            }
            self.figure.show();
        }
    }

    /// The states of `0809EFA4` after state 0, which looks at the next stop.
    fn on_foot(&mut self) {
        while self.at + 1 < self.way.len() {
            let ((from, low), (to, high)) = (self.way[self.at], self.way[self.at + 1]);
            let goal = place(self.way[self.at + 1]);
            self.facing = towards(from, to);
            let leaps = (to.0 - from.0).abs() + (to.1 - from.1).abs() > 1;
            match high - low {
                0 if !leaps => self.step_to(goal),
                1 if !leaps => self.hop(low * LEVEL, goal),
                -1 if !leaps => {
                    // Going down waits for one picture.
                    self.figure.show();
                    self.hop(low * LEVEL, goal);
                }
                rise => {
                    self.crouch();
                    self.spring();
                    self.jump(low * LEVEL, goal, if leaps { FAST_SPEED } else { WALK_SPEED });
                    if leaps || rise > 0 {
                        self.crouch();
                    }
                    if leaps && rise != 0 {
                        self.recover();
                    }
                    self.figure.pose.at = goal;
                }
            }
            self.at += 1;
        }
        self.stand(self.figure.pose.facing);
        self.figure.show();
    }

    /// State 5, on level ground.
    fn step_to(&mut self, goal: [i32; 3]) {
        self.step = self.figure.step().saturating_sub(1);
        let walking = self.who.walking;
        if self.figure.pose.facing != self.facing || self.figure.pose.action != walking {
            self.figure.act(walking, self.facing, Some(0));
        }
        if self.stride() {
            self.hold();
        }
        while self.advance(goal, WALK_SPEED) {
            self.figure.show();
            if self.stride() {
                self.hold();
            }
        }
    }

    /// State 17 and a jump, one step up or down without stopping.
    fn hop(&mut self, from: i32, goal: [i32; 3]) {
        let pose = &self.figure.pose;
        if pose.action != action::HOPPING || pose.facing != self.facing {
            self.figure.act(action::HOPPING, self.facing, Some(0));
        }
        self.step = self.figure.step().saturating_sub(1);
        self.stride();
        self.step = if self.step <= 1 { 2 } else { 0 };
        self.hold();
        self.jump(from, goal, WALK_SPEED);
    }

    /// State 1A, after a leap to another height.
    fn recover(&mut self) {
        if self.figure.pose.action != action::HOPPING {
            self.figure.act(action::HOPPING, self.facing, Some(0));
        }
        self.step = if self.step <= 1 { 1 } else { 3 };
        self.hold();
        self.figure.show_for(PAUSE);
    }

    /// `0809E72C`: whether somebody who flies would be stopped on foot.
    fn needs_flight(&self) -> bool {
        let heights: Vec<i32> = self.way.iter().map(|s| s.1).collect();
        let manages = |difference| self.who.mover.climbs(difference);
        for pair in self.way.windows(2) {
            let (cell, height) = pair[1];
            if (self.who.blocked)(cell) == Some(true) || !manages(height - pair[0].1) || self.who.field.wet(cell) {
                return true;
            }
        }
        let first = |wanted: Option<&i32>| heights.iter().position(|h| Some(h) == wanted).unwrap_or(0);
        let (top, bottom) = (first(heights.iter().max()), first(heights.iter().min()));
        let range = heights[top] - heights[bottom];
        top != bottom && !manages(if top > bottom { range } else { -range })
    }

    /// `0814C45C` and the end of `080A0840`: a leap becomes two cells, and the way goes above other units.
    fn spread(&mut self) {
        let mut way = vec![self.way[0]];
        for &(to, height) in &self.way[1..] {
            let (mut cell, before) = way[way.len() - 1];
            while cell != to {
                cell = (cell.0 + (to.0 - cell.0).signum(), cell.1 + (to.1 - cell.1).signum());
                way.push((cell, if cell == to { height } else { before }));
            }
        }
        // The original counts the stops before it spreads them, so after a leap it misses the last cells.
        let end = self.way.len() - 1;
        for stop in &mut way[1..end] {
            stop.1 += i32::from((self.who.blocked)(stop.0).is_some());
        }
        self.way = way;
    }

    /// States 1 to 4.
    fn fly(&mut self) {
        self.spread();
        let heights: Vec<i32> = self.way.iter().map(|s| s.1).collect();
        let marks = marks(&peaks(&heights));
        let points = flight_points(&marks);
        // The original works out one piece of the curve in each picture.
        self.figure.show_for(marks.len() as u32 + 1);
        self.facing = towards(self.way[0].0, self.way[1].0);
        self.crouch();
        self.spring();
        self.figure.show_for(PAUSE);

        let base = marks[0].1;
        let speed_of = |line: &Line| if line.steep() { FAST_SPEED } else { FLY_SPEED };
        let mut line = Line::new((0, 0), points[0]);
        let (mut reach, mut speed) = (WALK_SPEED, speed_of(&line));
        let mut next = 0;
        let mut wait = PAUSE;
        while next < points.len() {
            if wait > 0 {
                wait -= 1;
                if wait == 0 && self.figure.pose.action != action::FLYING {
                    self.figure.act(action::FLYING, self.facing, Some(0));
                    self.figure.show();
                    continue;
                }
            }
            let start = line.at;
            let mut total = 0;
            while total < speed {
                let gone = line.go(reach);
                if gone >= reach {
                    break;
                }
                next += 1;
                if gone == 0 {
                    line.at = start;
                }
                let Some(&to) = points.get(next) else { break };
                line = Line::new(line.at, to);
                (reach, speed) = (speed, speed_of(&line));
                if gone == 0 {
                    break;
                }
                let more = line.go(gone);
                total += more;
                if more >= gone {
                    break;
                }
                total += gone;
            }
            self.at = line.at.0.div_euclid(CELL) as usize;
            let part = line.at.0.rem_euclid(CELL) & !1;
            let (cell, _) = self.way[self.at.min(self.way.len() - 1)];
            let [mut x, _, mut y] = place((cell, 0));
            if let Some(&(to, _)) = self.way.get(self.at + 1) {
                x += part * (to.0 - cell.0).signum();
                y += part * (to.1 - cell.1).signum();
                self.facing = towards(cell, to);
            }
            if self.facing != self.figure.pose.facing {
                self.figure.act(action::FLYING, self.facing, Some(self.step));
            }
            self.figure.pose.at = [x, base + line.at.1, y];
            if wait == 0 && self.stride() {
                self.hold();
            }
            self.figure.show();
        }
        self.spring();
        self.figure.show_for(PAUSE);
        self.crouch();
        self.stand(self.facing);
        self.figure.show();
    }
}

/// Pictures without the unit between the end of the one effect and the start of the other. The original also waits for
/// the camera to come and loads the effect.
const AWAY: u32 = 2 * PAUSE;

/// Every picture of a teleport. The unit stands still and goes on looking where it looked.
fn teleport(facing: u8, [from, to]: [Stop; 2], effect: &Effect) -> Vec<Pose> {
    let [goes, comes] = &effect.animations[..] else { return Vec::new() };
    let [grows, fades] = &effect.blends[..] else { return Vec::new() };
    let mut figure = Figure::new(place(from), facing, action::HOPPING);
    figure.pose.step = Some(1);
    let mixes: Vec<_> = grows.mixes().into_iter().chain(fades.mixes()).collect();
    let turn = grows.mixes().len() as u32;
    // `shards` begin at their own time, and may last longer than the light.
    let shine = |figure: &mut Figure, i: usize, shards: &Animation, start: u32, hidden: &dyn Fn(u32) -> bool| {
        let start = start + shards.start;
        let end = start + shards.steps.iter().map(|step| step.time).sum::<u32>();
        for time in 0..end.max(mixes.len() as u32) {
            let glow = mixes[(time as usize).min(mixes.len() - 1)];
            let shards = (start..end).contains(&time).then(|| (i, time - start));
            figure.pose.light = Some(Light { glow, hidden: hidden(time), shards });
            figure.show();
        }
    };
    shine(&mut figure, 0, goes, turn, &|time| time >= turn);
    figure.pose.at = place(to);
    figure.pose.light = Some(Light { glow: [0, 16], hidden: true, shards: None });
    figure.show_for(AWAY);
    shine(&mut figure, 1, comes, 0, &|time| time < turn);
    figure.act(action::STANDING, facing, None);
    figure.show();
    figure.shown
}

/// Every picture of a move. `way` starts with where the unit stands. Without the effect of `teleport`, who teleports is
/// just there.
pub fn walk(who: &Walker, way: &[Stop]) -> Vec<Pose> {
    if way.len() < 2 {
        return Vec::new();
    }
    if who.mover.mode == "teleport" {
        return who.teleport.map_or(Vec::new(), |effect| teleport(who.facing, [way[0], way[way.len() - 1]], effect));
    }
    let figure = Figure::new(place(way[0]), who.facing, who.walking);
    let mut walk = Walk { who, way: way.to_vec(), at: 0, facing: who.facing, step: who.step.saturating_sub(1), figure };
    if who.mover.mode == "fly" && who.mover.class != "climb" && walk.needs_flight() {
        walk.fly();
    } else {
        walk.on_foot();
    }
    walk.figure.shown
}

/// A push goes faster than a step.
const PUSH_SPEED: i32 = 4;
/// How much faster a unit falls in each picture, with 8 bits of fraction.
const GRAVITY: i32 = 0x99;
/// Pictures of a pushed unit on the new cell, before anything else happens.
const PUSH_PAUSE: u32 = 16;
const LANDING_PAUSE: u32 = 3;
/// Who floats comes down by this part of the way that is left, in each picture.
const FLOAT_PART: i32 = 6;

/// Every picture of a push to the next cell (`080A03EC`), from the moment when the unit is struck. `floats` are those
/// who fly or hover and are awake. `hurt` is whether the fall hurts: then the last picture begins the action of a blow,
/// and its end is also the end of the push.
pub fn push(way: [Stop; 2], facing: u8, floats: Option<&Mover>, hurt: bool) -> Vec<Pose> {
    let mut figure = Figure::new(place(way[0]), facing, action::HIT);
    figure.pose.step = None;
    let goal = place(way[1]);
    let (x, y) = FACINGS[usize::from(towards(way[0].0, way[1].0))];
    while {
        let at = &mut figure.pose.at;
        at[0] = toward(at[0], goal[0], x * PUSH_SPEED);
        at[2] = toward(at[2], goal[2], y * PUSH_SPEED);
        (at[0], at[2]) != (goal[0], goal[2])
    } {
        figure.show();
    }
    let drop = figure.pose.at[1] - goal[1];
    let Some(mover) = floats else {
        figure.show();
        let (mut height, mut speed) = (figure.pose.at[1] << 8, 0);
        loop {
            height += speed;
            speed -= GRAVITY;
            if goal[1] << 8 >= height && speed <= 0 {
                break;
            }
            figure.pose.at[1] = height >> 8;
            figure.show();
        }
        figure.pose.at[1] = goal[1];
        if hurt {
            figure.act(action::HIT, facing, None);
            figure.show();
        } else {
            figure.show_for(PUSH_PAUSE + 3);
        }
        return figure.shown;
    };
    if drop == 0 {
        figure.act(action::CROUCHING, facing, None);
        figure.show_for(PUSH_PAUSE + 2);
    } else {
        let middle = goal[1] + (drop >> 1);
        let half = (middle - figure.pose.at[1]).abs();
        figure.act(if mover.mode == "fly" { action::FLYING } else { action::HOPPING }, facing, None);
        figure.show();
        // Faster and faster to the middle, then slower and slower.
        loop {
            let height = &mut figure.pose.at[1];
            *height -= ((half - (middle - *height).abs()) / FLOAT_PART).max(1);
            if middle >= *height {
                *height = middle;
                figure.show();
                break;
            }
            figure.show();
        }
        loop {
            let height = &mut figure.pose.at[1];
            let part = (goal[1] - *height).abs() / FLOAT_PART;
            *height -= if part == 0 { 1 } else { part };
            if goal[1] >= *height {
                *height = goal[1];
                figure.show();
                break;
            }
            figure.show();
        }
        // Here the original waits for the end of the action, which is one step long for those who fly.
        figure.show();
        figure.act(action::SPRINGING, facing, None);
        figure.show_for(LANDING_PAUSE + 2);
        figure.act(action::CROUCHING, facing, None);
        figure.show_for(3);
    }
    figure.act(action::STANDING, facing, None);
    figure.show();
    figure.shown
}

/// Who comes down softly from a push.
pub fn floats(unit: &Unit, mover: &Mover) -> bool {
    (mover.mode == "fly" || mover.class == "hover") && !unit.has(Status::petrify) && !unit.has(Status::stop)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELD: &str = r#"{"heights": {"00": "2 2 3 9", "01": "2 2 2 2"}, "ground": {"00": "....", "01": ".~.."}}"#;

    fn pictures(mode: &str, way: &[Stop]) -> Vec<Pose> {
        let field = Field::from_json(FIELD).unwrap();
        let mover = Mover { moves: 4, jump: 2, mode: mode.into(), class: "dry".into() };
        let walking = action::STANDING;
        walk(&Walker { field: &field, mover: &mover, facing: 0, step: 0, walking, blocked: &|_| None, teleport: None }, way)
    }

    /// `tools/compare_walk.py` is the real test. This one only needs no ROM.
    #[test]
    fn a_step_takes_sixteen_pictures_and_a_hop_has_its_own_action() {
        let level = pictures("walk", &[((0, 0), 2), ((1, 0), 2)]);
        assert_eq!(level.len(), 16);
        assert_eq!((level[0].at, level[15].at), ([18, 32, 16], [48, 32, 16]));
        assert!(level.iter().all(|p| p.facing == 3 && p.action == action::STANDING));
        let hop = pictures("walk", &[((1, 0), 2), ((2, 0), 3)]);
        assert!(hop.iter().any(|p| p.action == action::HOPPING && p.at[1] > 48));
        assert_eq!(hop.last().map(|p| (p.at, p.action)), Some(([80, 48, 16], action::STANDING)));
        assert!(pictures("teleport", &[((0, 0), 2), ((1, 0), 2)]).is_empty());
    }

    #[test]
    fn the_light_of_a_teleport_grows_and_fades() {
        // `080E415C` gave these values in the original.
        let grown: Vec<u8> = fade(0, 16, 20).collect();
        assert_eq!(grown, [1, 2, 2, 3, 4, 5, 6, 6, 7, 8, 9, 10, 10, 11, 12, 13, 14, 14, 15, 16]);
        assert_eq!(fade(16, 0, 20).collect::<Vec<_>>(), grown.iter().map(|v| 16 - v).collect::<Vec<_>>());
        let animation = |time| Animation { start: 0, steps: vec![Shown { time }] };
        let blend = |a, b| Blend { from: [a, 16], steps: vec![Mix { time: 20, to: [b, 16] }] };
        let effect = Effect { animations: vec![animation(28), animation(24)], blends: vec![blend(0, 16), blend(16, 0)] };
        let shown = teleport(1, [((0, 0), 2), ((2, 0), 3)], &effect);
        assert_eq!(shown.len(), 21 + 28 + 16 + 21 + 21 + 1);
        assert!(shown.iter().all(|p| p.facing == 1));
        assert_eq!(shown.iter().position(|p| p.light.is_some_and(|l| l.hidden)), Some(21));
        assert_eq!(shown[48].light.unwrap().shards, Some((0, 27)));
        assert_eq!(shown[65 + 23].light, Some(Light { glow: [14, 16], hidden: false, shards: Some((1, 23)) }));
        assert_eq!((shown[48].at, shown[49].at), ([16, 32, 16], [80, 48, 16]));
        assert_eq!(shown.last().map(|p| (p.action, p.light)), Some((action::STANDING, None)));
    }

    #[test]
    fn who_flies_walks_where_it_can() {
        let flies = |way: &[Stop]| pictures("fly", way).iter().any(|p| p.action == action::FLYING);
        assert!(!flies(&[((0, 0), 2), ((1, 0), 2)]));
        assert!(flies(&[((2, 0), 3), ((3, 0), 9)]) && flies(&[((0, 1), 2), ((1, 1), 2), ((2, 1), 2)]));
    }

    #[test]
    fn a_push_ends_on_the_ground() {
        let falls = push([((2, 0), 3), ((1, 0), 2)], 0, None, true);
        assert_eq!(falls.last().map(|p| (p.at, p.action, p.time)), Some((place(((1, 0), 2)), action::HIT, 0)));
    }
}
