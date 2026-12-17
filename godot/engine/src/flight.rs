//! How arrows and bullets fly, and who is in their way.
//!
//! Distances are those of the original: a cell is 32 wide, a step of height 16. Positions are (x, height, y). All
//! numbers are integers and are cut the same way as in the original, because a unit counts as struck within 12 of the
//! arrow: one unit of difference can change who is hit. `docs/battle_rules.md` has the addresses.

use crate::field::Cell;

const CELL: i32 = 32;
const STEP: i32 = 16;
/// Height of a body and how near a shot has to come to its middle.
const BODY: i32 = 0x30;
const NEAR: i32 = 12;
/// How far above the ground a shot starts and ends.
const HAND: i32 = 0x18;

pub type Point = (i32, i32, i32);

/// Who can be struck in a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Body {
    pub unit: usize,
    /// How high it stands.
    pub foot: i32,
    /// Where it is still drawn: Cover and a push change the cell of a unit before its picture moves, and the original
    /// follows bullets, but not arrows, by the picture.
    pub drawn: Cell,
}

/// What a shot can meet.
pub struct Ground<'a> {
    /// Height of the ground in a cell, in steps.
    pub height: &'a dyn Fn(Cell) -> i32,
    pub unit: &'a dyn Fn(Cell) -> Option<Body>,
}

/// The middle of a cell at a height in steps.
fn middle(cell: Cell, height: i32) -> Point {
    (cell.0 * CELL + CELL / 2, height * STEP, cell.1 * CELL + CELL / 2)
}

fn cell_of(at: Point) -> Cell {
    (at.0 >> 5, at.2 >> 5)
}

fn touches(at: Point, unit: Cell, foot: i32) -> bool {
    let (x, _, y) = middle(unit, 0);
    let foot = foot * STEP;
    foot <= at.1 && at.1 < foot + BODY && (x - at.0).abs().max((y - at.2).abs()) < NEAR
}

fn short(value: i32) -> i32 {
    i32::from(value as i16)
}

/// ArcTan2 of the GBA BIOS: a full turn is 0x10000.
fn angle(x: i32, y: i32) -> i32 {
    fn arctan(i: i32) -> i32 {
        let a = -((i * i) >> 14);
        let b = [0x390, 0x91c, 0xfb6, 0x16aa, 0x2081, 0x3651, 0xa2f9]
            .into_iter()
            .fold(0xa9, |b, term| ((b * a) >> 14) + term);
        (i * b) >> 16
    }
    let full = match (x, y) {
        (_, 0) => if x >= 0 { 0 } else { 0x8000 },
        (0, _) => if y >= 0 { 0x4000 } else { 0xc000 },
        _ if x.abs() >= y.abs() => arctan((y << 14) / x) + if x < 0 { 0x8000 } else { 0x10000 },
        _ => if y > 0 { 0x4000 - arctan((x << 14) / y) } else { 0xc000 - arctan((x << 14) / y) },
    };
    full & 0xffff
}

/// The sine table of the original: 256 steps in a turn, 256 is one.
fn sine(step: i32) -> i32 {
    (f64::from(step & 0xff) * std::f64::consts::PI / 128.0).sin().mul_add(256.0, 0.0) as i32
}

fn cosine(step: i32) -> i32 {
    sine(step + 0x40)
}

fn times(a: i64, b: i64) -> i64 {
    a.wrapping_mul(b) >> 16
}

/// `a / b` with 16 binary digits after the point.
fn over(a: i64, b: i64) -> i64 {
    if b == 0 { 0 } else { (a << 16) / b }
}

/// A smooth curve through three points, with 16 binary digits after the point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Curve {
    x: [i64; 3],
    y: [i64; 3],
    bend: [i64; 3],
}

impl Curve {
    fn through(x: [i64; 3], y: [i64; 3]) -> Self {
        let rise = |i: usize| over(y[i + 1] - y[i], x[i + 1] - x[i]);
        let bend = over(rise(1) - rise(0), 2 * (x[2] - x[0]));
        Self { x, y, bend: [0, bend, 0] }
    }

    fn at(&self, x: i64) -> i64 {
        let part = usize::from(x > self.x[1]);
        let (from, to) = (part, part + 1);
        let width = self.x[to] - self.x[from];
        let far = x - self.x[from];
        let (b0, b1) = (self.bend[from], self.bend[to]);
        let cube = over(times(b1 - b0, far), width);
        let slope = over(self.y[to] - self.y[from], width) - times(2 * b0 + b1, width);
        times(times(3 * b0 + cube, far) + slope, far) + self.y[from]
    }
}

/// One way for an arrow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Arc {
    from: Point,
    to: Point,
    speed: (i32, i32),
    curve: Curve,
}

impl Arc {
    /// Where the arrow is after some steps, and whether it goes on.
    pub fn at(&self, step: i32) -> (Point, bool) {
        let (vx, vy) = self.speed;
        let far = (step * vx.abs().max(vy.abs())) >> 8;
        let height = (self.curve.at(i64::from(far) << 16) >> 16) as i32;
        let (x, y) = (short((vx * step) >> 8), short((vy * step) >> 8));
        let at = (short(x + self.from.0), short(height + self.from.1), short(y + self.from.2));
        let goes_on = (self.from.0 - self.to.0).abs() > x.abs() || (self.from.2 - self.to.2).abs() > y.abs();
        (at, goes_on)
    }

    /// Follows the arrow until it strikes somebody, the ground or its end. Answers with who and the number of steps.
    pub fn fly(&self, ground: &Ground) -> (Option<usize>, i32) {
        let (mut cell, mut floor, mut unit) = (None, 0, None);
        for step in 0..0x10000 {
            let (at, goes_on) = self.at(step);
            let now = cell_of(at);
            if cell != Some(now) {
                cell = Some(now);
                floor = (ground.height)(now) * STEP;
                unit = (ground.unit)(now);
            }
            if let Some(body) = unit.filter(|body: &Body| touches(at, now, body.foot)) {
                return (Some(body.unit), step + 1);
            }
            if at.1 <= floor || !goes_on {
                return (None, step + 1);
            }
        }
        (None, -1)
    }
}

/// The one or two ways of an arrow from a cell to another, each with the height of who stands there. `range` is that of
/// the bow in cells: an arrow has to rise less the nearer it is to what the bow can do. `back` gives the way of an
/// arrow from `to` in the other direction: Return Fire.
pub fn arcs(from: (Cell, i32), to: (Cell, i32), range: i32, speed: i32, back: bool) -> Vec<Arc> {
    let (from, to) = if back { (to, from) } else { (from, to) };
    let ((x1, h1, y1), (x2, mut h2, y2)) = (middle(from.0, from.1), middle(to.0, to.1));
    let range = range * CELL;
    let wide = (x2 - x1).abs() + (y2 - y1).abs();
    let mut need = wide + h2 - h1;
    if need > range {
        h2 = short(h2 - BODY - (wide - range));
        need = range;
    }
    let spare = (range - need) >> 1;
    let (low, high) = ((range >> 1) - spare, ((range >> 1) + spare).min(range));
    let peaks = if low >= high { vec![h1 + low] } else { vec![h1 + low, h1 + high] };
    let (from, to) = ((x1, h1 + HAND, y1), (x2, h2 + HAND, y2));
    let (from, to) = if back { (to, from) } else { (from, to) };
    let (across, along) = ((x2 - x1).abs(), (y2 - y1).abs());
    let far = across.max(along);
    let way = angle(to.0 - from.0, to.2 - from.2) >> 8;
    let mut speed = speed;
    let arc = |peak: i32| {
        let peak = short(peak);
        let (top, bottom) = (peak.max(to.1).max(from.1), peak.min(to.1).min(from.1));
        if top - bottom > far {
            speed = (cosine(angle(far, short(peak - from.1)) >> 8) * speed) >> 8;
        }
        let long = |v: i32| i64::from(v) << 16;
        let curve = Curve::through([0, long(far >> 1), long(far)], [0, long(peak - from.1), long(to.1 - from.1)]);
        Arc { from, to, speed: ((cosine(way) * speed) >> 8, (sine(way) * speed) >> 8), curve }
    };
    peaks.into_iter().map(arc).collect()
}

/// The last cell on the line between two that a bow reaches.
pub fn farthest(from: Cell, to: Cell, range: i32) -> Cell {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let (ax, ay) = (dx.abs(), dy.abs());
    let (long, side) = (ax.max(ay), ax.min(ay));
    let (mut left, mut at, mut last) = (long >> 1, from, from);
    while (at.0 - from.0).abs() + (at.1 - from.1).abs() <= range {
        last = at;
        if at == to {
            break;
        }
        left -= side;
        let aside = left < 0;
        if aside {
            left += long;
        }
        if ax >= ay || aside {
            at.0 += dx.signum();
        }
        if ax < ay || aside {
            at.1 += dy.signum();
        }
    }
    last
}

/// A line between two points of a grid.
struct Line {
    at: (i32, i32),
    way: (i32, i32),
    size: (i32, i32),
    left: i32,
}

impl Line {
    fn new(from: (i32, i32), to: (i32, i32)) -> Self {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let size = (dx.abs(), dy.abs());
        Self { at: from, way: (dx.signum(), dy.signum()), size, left: size.0.max(size.1) >> 1 }
    }

    /// One step on the longer side. True when it also goes on on the other.
    fn step(&mut self) -> bool {
        let wide = self.size.0 >= self.size.1;
        let (long, side) = if wide { self.size } else { (self.size.1, self.size.0) };
        self.left -= side;
        let aside = self.left < 0;
        if aside {
            self.left += long;
        }
        if wide || aside {
            self.at.0 += self.way.0;
        }
        if !wide || aside {
            self.at.1 += self.way.1;
        }
        aside
    }
}

/// Who a bullet strikes on its straight way to the middle of a cell.
pub fn bullet(from: (Cell, i32), to: (Cell, i32), ground: &Ground) -> Option<usize> {
    let quarter = |(cell, height): (Cell, i32)| {
        let (x, h, y) = middle(cell, height);
        (x >> 2, (h + HAND) >> 2, y >> 2)
    };
    let (a, b) = (quarter(from), quarter(to));
    let mut flat = Line::new((a.0, a.2), (b.0, b.2));
    let wide = flat.size.0 >= flat.size.1;
    let mut rise = if wide { Line::new((a.0, a.1), (b.0, b.1)) } else { Line::new((a.2, a.1), (b.2, b.1)) };
    let (mut cell, mut floor, mut unit) = (None, 0, None);
    let end = (b.0 * 4, b.1 * 4, b.2 * 4);
    let mut at = a;
    loop {
        let now = (at.0 * 4, at.1 * 4, at.2 * 4);
        let here = cell_of(now);
        if cell != Some(here) {
            cell = Some(here);
            floor = (ground.height)(here) * STEP;
            unit = (ground.unit)(here);
        }
        // The original also counts whoever stands in the cell where the bullet meets the ground or ends.
        if unit.is_some_and(|body: Body| touches(now, body.drawn, body.foot)) || floor > now.1 || now == end {
            return unit.map(|body| body.unit);
        }
        if rise.size.0 >= rise.size.1 {
            flat.step();
            rise.step();
        } else if rise.step() {
            flat.step();
        }
        at = (flat.at.0, rise.at.1, flat.at.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_are_those_of_the_bios() {
        assert_eq!([angle(1, 0), angle(5, 5), angle(0, 3), angle(-4, 0), angle(0, -1)], [0, 0x2000, 0x4000, 0x8000, 0xc000]);
        assert_eq!((sine(0x40), cosine(0x80), sine(1)), (256, -256, 6));
    }

    #[test]
    fn a_wall_stops_a_bullet_but_not_an_arrow() {
        let height = |cell: Cell| if cell == (2, 0) { 6 } else { 0 };
        let unit = |cell: Cell| (cell == (4, 0)).then_some(Body { unit: 7, foot: 0, drawn: cell });
        let ground = Ground { height: &height, unit: &unit };
        assert_eq!(bullet(((0, 0), 0), ((4, 0), 0), &ground), None);
        let hits: Vec<_> = arcs(((0, 0), 0), ((4, 0), 0), 6, 0x400, false).iter().map(|a| a.fly(&ground).0).collect();
        assert!(hits.contains(&Some(7)), "{hits:?}");
        let open = Ground { height: &|_| 0, unit: &unit };
        assert_eq!(bullet(((0, 0), 0), ((4, 0), 0), &open), Some(7));
    }

    #[test]
    fn a_bow_aims_at_the_last_cell_it_reaches() {
        assert_eq!(farthest((0, 0), (4, 1), 5), (4, 1));
        assert_eq!(farthest((0, 0), (9, 0), 5), (5, 0));
    }
}
