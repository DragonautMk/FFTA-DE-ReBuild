//! What a unit can do in its turn, for the screen that asks: where it can go and whom it can fight.

use crate::battle::Battle;
use crate::field::{Cell, Field, Mover, Reached};
use crate::rules::{self, towards, Blow, Status};
use serde::Serialize;
use std::collections::BTreeMap;

/// What the original shows before a blow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Forecast {
    pub target: usize,
    pub chance: i32,
    /// Negative when it heals.
    pub damage: i32,
}

impl Battle {
    /// Cells where a unit can end its move, each with the way to it. None with Immobilize (`08029118`).
    pub fn moves(&self, unit: usize) -> Vec<(Cell, Vec<Cell>)> {
        let own = &self.units[unit];
        if own.has(Status::immobilize) {
            return Vec::new();
        }
        let mover = own.mover(&self.tables);
        let (reached, taken) = self.ways(unit, mover.moves);
        let free = reached.keys().copied().filter(|&c| self.field.can_stop(c, own.cell, &mover, &[&taken]));
        free.map(|cell| (cell, Field::way(&reached, cell))).collect()
    }

    /// The cells that a unit can pass with so many steps, and those where somebody else is.
    pub(crate) fn ways(&self, unit: usize, steps: u32) -> (BTreeMap<Cell, Reached>, Vec<Cell>) {
        let own = &self.units[unit];
        let mover = Mover { moves: steps, ..own.mover(&self.tables) };
        let others = || self.units.iter().enumerate().filter(|(i, u)| *i != unit && !u.gone).map(|(_, u)| u);
        // A judge lets nobody of the other side through either: it counts as one of the player's side.
        let stops = |u: &&rules::Unit| {
            !u.fallen() && (u.mover(&self.tables).moves == 0 || !own.neutral && u.enemy != own.enemy)
        };
        let walls: Vec<Cell> = others().filter(stops).map(|u| u.cell).collect();
        let taken: Vec<Cell> = others().map(|u| u.cell).collect();
        (self.field.reachable(own.cell, &mover, &walls), taken)
    }

    /// Walks to one of `moves` and looks where the last step went, except for who teleports. Answers the way, empty when it cannot.
    pub fn go(&mut self, unit: usize, to: Cell) -> Vec<Cell> {
        let found = self.moves(unit).into_iter().find(|m| m.0 == to);
        let way = found.map(|m| m.1).unwrap_or_default();
        let from = if way.len() > 1 { way[way.len() - 2] } else { self.units[unit].cell };
        if let Some(&last) = way.last() {
            // `0809EF30`: who teleports goes on looking where it looked.
            if self.units[unit].mover(&self.tables).mode != "teleport" {
                self.units[unit].facing = towards(from, last);
            }
            self.units[unit].cell = last;
        }
        way
    }

    /// Cells with somebody whom the weapon of a unit reaches. None with Disable, which takes the whole Action command
    /// away (`0802913A`).
    pub fn aims(&self, unit: usize) -> Vec<Cell> {
        if self.units[unit].has(Status::disable) {
            return Vec::new();
        }
        let weapon = self.units[unit].weapons(&self.tables).first().copied().unwrap_or(0);
        let others = self.units.iter().enumerate().filter(|(i, u)| *i != unit && !u.neutral && !u.gone && !u.fallen());
        others.map(|(_, u)| u.cell).filter(|&cell| self.reaches(unit, weapon, cell)).collect()
    }

    /// Chance and damage of a Fight against whoever stands on a cell. Like the original, it does not say that somebody
    /// in between may be struck instead, nor that the player's units hit 10 in 100 more often.
    pub fn forecast(&self, unit: usize, to: Cell) -> Option<Forecast> {
        let target = self.unit_at(to)?;
        let weapon = self.units[unit].weapons(&self.tables).first().and_then(|id| self.tables.items.get(id));
        let mut own = self.units[unit].clone();
        own.facing = towards(own.cell, to);
        let other = &self.units[target];
        let chance = rules::fight_chance(&own, other, &self.tables, weapon, self.reaction_of(target));
        let mut random = self.random;
        let damage =
            rules::fight_damage(&own, other, &self.tables, weapon, &self.bonus, false, Blow::Average, &mut random);
        Some(Forecast { target, chance, damage })
    }
}
