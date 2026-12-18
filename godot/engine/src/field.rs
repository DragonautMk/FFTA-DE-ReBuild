//! The ground of a battle map and where a unit can go.
//!
//! Cells, water, lava and the ways of moving follow `docs/rom_data_maps.md`; the rules of the search are those of the
//! original (its "Move range" section), written anew. `tools/compare_range.py` compares the two.

use serde::Deserialize;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

pub type Cell = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ground {
    Free,
    /// Only who flies or teleports passes, without stopping.
    Blocked,
    BlockedWater,
    Water,
    Lava,
}

#[derive(Clone, Debug, Default)]
pub struct Field {
    cells: BTreeMap<Cell, (i32, Ground)>,
}

/// `mode` and `class` are `movement_mode` and `movement_class` of `data/jobs.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mover {
    pub moves: u32,
    pub jump: i32,
    pub mode: String,
    pub class: String,
}

impl Mover {
    /// Adds what a worn item changes: the values `move`, `jump` and `ability_set` of `data/items.json`.
    pub fn wear(&mut self, moves: i32, jump: i32, ability_set: u32) {
        self.moves = self.moves.saturating_add_signed(moves);
        self.jump += jump;
        match ability_set {
            // Feather Boots
            218 if matches!(self.class.as_str(), "dry" | "wade") => self.class = "water_walk".into(),
            // Galmia Shoes
            220 => self.class = "climb".into(),
            // Fairy Shoes
            221 => self.mode = "teleport".into(),
            _ => {}
        }
    }

    fn over_everything(&self) -> bool {
        matches!(self.mode.as_str(), "fly" | "teleport")
    }

    /// Going down is allowed one step deeper than going up.
    fn manages(&self, difference: i32) -> bool {
        self.over_everything() || self.class == "climb" || self.climbs(difference)
    }

    /// Whether the jump of the unit is enough for this step up or down.
    pub fn climbs(&self, difference: i32) -> bool {
        (-self.jump - 1..=self.jump).contains(&difference)
    }
}

/// One cell that a unit can pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reached {
    /// The cell before it on the best way, two cells away after a leap. The start is its own.
    pub from: Cell,
    pub steps: u32,
}

/// What a cell is for one unit.
enum Cover {
    /// It can be entered, at this height.
    Open(i32),
    /// It cannot be entered, but leapt over.
    Gap(i32),
}

#[derive(Deserialize)]
struct Map {
    heights: BTreeMap<String, String>,
    ground: BTreeMap<String, String>,
}

/// The height at which a class of unit stands on this ground.
fn enter(height: i32, ground: Ground, class: &str) -> Option<i32> {
    match (ground, class) {
        (Ground::Free, _) => Some(height),
        (Ground::Water, "wade") => Some(height - 1),
        (Ground::Water, "water_walk" | "hover") => Some(height),
        (Ground::Lava, "hover") => Some(height),
        _ => None,
    }
}

impl Field {
    /// Reads one map of `data/maps.json`. Cells outside the field are left out.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let map: Map = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let mut cells = BTreeMap::new();
        for (key, row) in &map.heights {
            let y: i32 = key.parse().map_err(|_| format!("Row \"{key}\" is not a number"))?;
            let ground = map.ground.get(key).map(String::as_bytes).unwrap_or_default();
            for (x, height) in row.split_whitespace().enumerate() {
                let Ok(height) = height.parse() else { continue };
                let kind = match ground.get(x) {
                    Some(b'.') => Ground::Free,
                    Some(b'~') => Ground::Water,
                    Some(b'^') => Ground::Lava,
                    Some(b'#') => Ground::Blocked,
                    Some(b'%') => Ground::BlockedWater,
                    _ => continue,
                };
                cells.insert((x as i32, y), (height, kind));
            }
        }
        Ok(Self { cells })
    }

    /// Height at which a unit stands. `None` where this unit can never stand.
    pub fn standing(&self, cell: Cell, mover: &Mover) -> Option<i32> {
        let &(height, ground) = self.cells.get(&cell)?;
        enter(height, ground, &mover.class)
    }

    /// Height of the ground itself, in and out of water.
    pub fn height(&self, cell: Cell) -> Option<i32> {
        self.cells.get(&cell).map(|c| c.0)
    }

    /// Every cell of the map, the solid ones too.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + '_ {
        self.cells.keys().copied()
    }

    pub fn wet(&self, cell: Cell) -> bool {
        self.cells.get(&cell).is_some_and(|c| matches!(c.1, Ground::Water | Ground::BlockedWater))
    }

    /// Whether the cell is not solid, so a blow can arrive there.
    pub fn open(&self, cell: Cell) -> bool {
        self.cells.get(&cell).is_some_and(|c| !matches!(c.1, Ground::Blocked | Ground::BlockedWater))
    }

    /// `None` where nobody gets past: outside, solid ground and, for who walks, `enemies`.
    fn cover(&self, cell: Cell, mover: &Mover, enemies: &[Cell]) -> Option<Cover> {
        let free = mover.over_everything();
        let &(height, ground) = self.cells.get(&cell)?;
        let ground = match ground {
            Ground::Blocked | Ground::BlockedWater if !free => return None,
            Ground::Blocked => Ground::Free,
            Ground::BlockedWater => Ground::Water,
            other => other,
        };
        if !free && enemies.contains(&cell) {
            return None;
        }
        Some(enter(height, ground, &mover.class).map_or(Cover::Gap(height), Cover::Open))
    }

    /// Where the unit can pass. `enemies` stop whoever walks. Friends let through; see [`Self::can_stop`].
    ///
    /// Among ways with the same number of steps, the one with less climbing and descending wins.
    pub fn reachable(&self, start: Cell, mover: &Mover, enemies: &[Cell]) -> BTreeMap<Cell, Reached> {
        let mut reached = BTreeMap::new();
        let ground = |cell| self.cover(cell, mover, enemies);
        let Some(&(height, _)) = self.cells.get(&start) else { return reached };
        let height = self.standing(start, mover).unwrap_or(height);
        let mut queue = BinaryHeap::from([Reverse((0, 0, start, start, height))]);
        while let Some(Reverse((steps, climbed, cell, from, here))) = queue.pop() {
            if reached.contains_key(&cell) {
                continue;
            }
            reached.insert(cell, Reached { from, steps });
            let mut go = |next: Cell, steps: u32, there: i32| {
                if steps <= mover.moves && mover.manages(there - here) {
                    queue.push(Reverse((steps, climbed + (there - here).abs(), next, cell, there)));
                }
            };
            for (x, y) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let next = (cell.0 + x, cell.1 + y);
                let Some(cover) = ground(next) else { continue };
                let (middle, gap) = match cover {
                    Cover::Open(there) => {
                        go(next, steps + 1, there);
                        (there, false)
                    }
                    Cover::Gap(there) => (there, true),
                };
                // A leap over one cell: neither it nor the landing is higher than the unit.
                let landing = (next.0 + x, next.1 + y);
                let Some(Cover::Open(there)) = ground(landing) else { continue };
                if middle <= here && there <= here && (gap || middle < there) {
                    go(landing, steps + 2, there);
                }
            }
        }
        reached
    }

    /// Whether the unit can end its move there.
    pub fn can_stop(&self, cell: Cell, start: Cell, mover: &Mover, others: &[&[Cell]]) -> bool {
        cell == start || (self.standing(cell, mover).is_some() && !others.iter().any(|o| o.contains(&cell)))
    }

    /// The way to a reached cell, without the start. A leap goes on two cells at once.
    pub fn way(reached: &BTreeMap<Cell, Reached>, to: Cell) -> Vec<Cell> {
        let mut way = Vec::new();
        let mut cell = to;
        while let Some(before) = reached.get(&cell).filter(|before| before.from != cell) {
            way.push(cell);
            cell = before.from;
        }
        way.reverse();
        way
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field() -> Field {
        Field::from_json(
            r#"{"heights": {"00": "2 2 5 5 -", "01": "2 2 2 2 2", "02": "2 2 2 2 2"},
                "ground":  {"00": "....-",     "01": ".#~^.",     "02": ".....o"}}"#,
        )
        .unwrap()
    }

    fn mover(moves: u32, mode: &str, class: &str) -> Mover {
        Mover { moves, jump: 2, mode: mode.into(), class: class.into() }
    }

    fn stops(moves: u32, mode: &str, class: &str, friends: &[Cell], enemies: &[Cell]) -> Vec<Cell> {
        let (field, mover) = (field(), mover(moves, mode, class));
        let reached = field.reachable((0, 0), &mover, enemies);
        reached.into_keys().filter(|&c| field.can_stop(c, (0, 0), &mover, &[friends, enemies])).collect()
    }

    #[test]
    fn steps_heights_and_obstacles_limit_a_walk() {
        assert_eq!(stops(2, "walk", "wade", &[], &[]), [(0, 0), (0, 1), (0, 2), (1, 0)]);
        // The wall at 2,0 is too high, the pillar at 1,1 in the way, and lava stops everyone on foot.
        let far = stops(9, "walk", "wade", &[], &[]);
        assert!(far.contains(&(2, 1)) && far.contains(&(4, 1)));
        assert!(![(1, 1), (3, 1), (2, 0), (3, 0)].iter().any(|c| far.contains(c)));
        assert!(stops(9, "walk", "climb", &[], &[]).contains(&(2, 0)));
        assert!(!stops(9, "walk", "dry", &[], &[]).contains(&(2, 1)));
        assert!(stops(9, "walk", "hover", &[], &[]).contains(&(3, 1)));
    }

    #[test]
    fn friends_let_through_and_enemies_do_not() {
        let with_friend = stops(9, "walk", "wade", &[(0, 1)], &[]);
        assert!(!with_friend.contains(&(0, 1)) && with_friend.contains(&(0, 2)));
        assert_eq!(stops(9, "walk", "wade", &[], &[(0, 1)]), [(0, 0), (1, 0)]);
        let flying = stops(3, "fly", "wade", &[], &[(0, 1)]);
        assert!(flying.contains(&(0, 2)) && flying.contains(&(3, 0)) && !flying.contains(&(1, 1)));
    }

    #[test]
    fn the_way_goes_cell_by_cell() {
        let reached = field().reachable((0, 0), &mover(9, "walk", "wade"), &[]);
        assert_eq!(Field::way(&reached, (1, 2)), [(0, 1), (0, 2), (1, 2)]);
        assert!(Field::way(&reached, (0, 0)).is_empty());
    }

    fn row(heights: &str, ground: &str) -> Field {
        Field::from_json(&format!(r#"{{"heights": {{"00": "{heights}"}}, "ground": {{"00": "{ground}"}}}}"#)).unwrap()
    }

    fn steps(field: &Field, mover: &Mover, enemies: &[Cell]) -> Vec<(i32, u32)> {
        field.reachable((0, 0), mover, enemies).into_iter().map(|(cell, r)| (cell.0, r.steps)).collect()
    }

    #[test]
    fn going_down_is_one_step_deeper_than_going_up() {
        let walker = mover(9, "walk", "wade");
        assert_eq!(steps(&row("5 7 4", "..."), &walker, &[]), [(0, 0), (1, 1), (2, 2)]);
        assert_eq!(steps(&row("5 8", ".."), &walker, &[]), [(0, 0)]);
        assert_eq!(steps(&row("5 1", ".."), &walker, &[]), [(0, 0)]);
    }

    #[test]
    fn a_leap_crosses_one_cell_that_is_not_higher() {
        let walker = mover(9, "walk", "dry");
        assert_eq!(steps(&row("5 1 5", "..."), &walker, &[]), [(0, 0), (2, 2)]);
        assert_eq!(steps(&row("5 5 4", ".~."), &walker, &[]), [(0, 0), (2, 2)]);
        assert_eq!(steps(&row("5 5 6", ".~."), &walker, &[]), [(0, 0)]);
        assert_eq!(steps(&row("5 5 5 5", ".~~."), &walker, &[]), [(0, 0)]);
        assert_eq!(steps(&row("5 1 5", "..."), &walker, &[(1, 0)]), [(0, 0)]);
        let short = mover(1, "walk", "dry");
        assert_eq!(steps(&row("5 1 5", "..."), &short, &[]), [(0, 0)]);
    }

    #[test]
    fn worn_items_change_the_way_of_moving() {
        let mut unit = mover(3, "walk", "wade");
        unit.wear(1, 0, 0);
        unit.wear(0, 2, 218);
        assert_eq!((unit.moves, unit.jump, unit.class.as_str()), (4, 4, "water_walk"));
        unit.wear(0, 0, 221);
        assert!(unit.manages(30));
    }
}
