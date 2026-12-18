//! Where the units of a battle are on the screen, in the space of `walk`. `docs/battle_rules.md` has the sources.

use crate::battle::Battle;
use crate::field::Cell;
use crate::rules::Unit;
use crate::walk::{action, cell_under, floats, place, push, walk, walking_action, Pose, Stop, Walker, LEVEL};
use serde::Serialize;

/// How much higher than another unit one has to be for its shadow to fall on that unit (`0809B61C`).
const BODY: i32 = 3 * LEVEL;

/// What the place of a unit decides about its picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Spot {
    pub at: [i32; 3],
    /// In the water up to its waist, so its other sprite shows.
    pub wet: bool,
    /// Height of what is under it, where its shadow falls.
    pub ground: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Picture {
    #[serde(flatten)]
    pub pose: Pose,
    pub wet: bool,
    pub ground: i32,
}

impl Battle {
    fn stop(&self, unit: usize, cell: Cell) -> Stop {
        (cell, self.foot(unit, cell))
    }

    /// What is true of a unit at this place.
    fn spot(&self, unit: usize, at: [i32; 3], action: &str) -> Spot {
        let cell = cell_under(at);
        let height = self.field.height(cell).unwrap_or(0);
        // `0809B11C`
        let wades = self.units[unit].mover(&self.tables).class == "wade" && action != action::FLYING;
        let wet = wades && self.field.wet(cell) && height > at[1].div_euclid(LEVEL);
        let below = |(other, u): (usize, &Unit)| {
            let top = place(self.stop(other, u.cell))[1] + BODY;
            (other != unit && !u.gone && u.cell == cell && at[1] > top).then_some(top)
        };
        let ground = self.units.iter().enumerate().find_map(below).unwrap_or(height * LEVEL);
        Spot { at, wet, ground }
    }

    /// Where a unit stands.
    pub fn stands(&self, unit: usize) -> Spot {
        self.spot(unit, place(self.stop(unit, self.units[unit].cell)), action::STANDING)
    }

    fn pictures(&self, unit: usize, poses: Vec<Pose>) -> Vec<Picture> {
        let picture = |pose: Pose| {
            let Spot { wet, ground, .. } = self.spot(unit, pose.at, pose.action);
            Picture { pose, wet, ground }
        };
        poses.into_iter().map(picture).collect()
    }

    /// Every picture of a move along a way of [`Battle::moves`], before the unit goes. `step` is the one of its action
    /// that is on the screen.
    pub fn walk(&self, unit: usize, character: u64, way: &[Cell], step: u8) -> Vec<Picture> {
        let own = &self.units[unit];
        let blocked = |cell| {
            let other = self.units.iter().enumerate().find(|(i, u)| *i != unit && !u.gone && u.cell == cell)?.1;
            Some(other.enemy != own.enemy || other.mover(&self.tables).moves == 0)
        };
        let walker = Walker {
            field: &self.field,
            mover: &own.mover(&self.tables),
            facing: own.facing,
            step,
            walking: walking_action(character),
            blocked: &blocked,
            teleport: self.tables.teleport.as_ref(),
        };
        let way: Vec<Stop> = std::iter::once(&own.cell).chain(way).map(|&cell| self.stop(unit, cell)).collect();
        self.pictures(unit, walk(&walker, &way))
    }

    /// Every picture of a push that a blow gave. `facing` is where the unit looks.
    pub fn pushed(&self, unit: usize, from: Cell, to: Cell, facing: u8, hurt: bool) -> Vec<Picture> {
        let own = &self.units[unit];
        let mover = own.mover(&self.tables);
        let way = [self.stop(unit, from), self.stop(unit, to)];
        self.pictures(unit, push(way, facing, floats(own, &mover).then_some(&mover), hurt))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{field::Field, rules::Tables};

    #[test]
    fn water_and_other_units_decide_the_picture() {
        let field = r#"{"heights": {"00": "2 2"}, "ground": {"00": "~."}}"#;
        let mut tables = Tables::default();
        tables.jobs.entry(2).or_default().mover.class = "wade".into();
        let mut battle = Battle::new(Field::from_json(field).unwrap(), tables);
        battle.units = vec![Unit { job: 2, cell: (0, 0), ..Unit::default() }, Unit { cell: (1, 0), ..Unit::default() }];
        assert_eq!(battle.stands(0), Spot { at: [16, 16, 16], wet: true, ground: 32 });
        assert!(!battle.spot(0, [16, 40, 16], action::HOPPING).wet);
        // High enough, the shadow falls on the other unit.
        assert_eq!(battle.spot(0, [48, 90, 16], action::HOPPING).ground, 80);
        assert_eq!(battle.spot(0, [48, 80, 16], action::HOPPING).ground, 32);
    }
}
