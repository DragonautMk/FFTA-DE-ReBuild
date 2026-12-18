//! Whose turn it is, what happens when a turn starts and what it costs.
//!
//! Everything here follows the original EUR game step by step: `docs/battle_rules.md` has the addresses, and
//! `tools/compare_turns.py` compares the clock with the original.

use crate::battle::{Battle, Event, Outcome};
use crate::rules::{self, Status, Statuses};
use serde::{Deserialize, Serialize};

/// Charge that a unit needs before it may act.
const READY: i32 = 1000;
/// The most that the clock goes back after somebody passed `READY`.
const MOST: i32 = 500;

/// Statuses that count down at the start of a turn, in the order in which the original does it. `stop` and `doom` come
/// before them, Haste and Slow after them.
const COUNTED: [Status; 9] = [
    Status::shell,
    Status::protect,
    Status::silence,
    Status::immobilize,
    Status::disable,
    Status::addle,
    Status::sleep,
    Status::confuse,
    Status::charm,
];
/// The order in which the game tells that they ended.
const TOLD: [Status; 12] = [
    Status::addle,
    Status::disable,
    Status::immobilize,
    Status::confuse,
    Status::charm,
    Status::silence,
    Status::sleep,
    Status::protect,
    Status::shell,
    Status::stop,
    Status::haste,
    Status::slow,
];

/// What a unit did in its turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Done {
    pub moved: bool,
    pub acted: bool,
}

/// What changed for a unit while the clock chose who is next. The turn then starts with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub ended: Statuses,
    /// Hibernate is over.
    pub woke: bool,
    pub doomed: bool,
    /// A fallen undead stands up again.
    pub rises: bool,
}

impl Changes {
    fn any(self) -> bool {
        self != Self::default()
    }
}

impl Battle {
    /// Gives the units their numbers: the last cell, by x and then by y, comes first. Of two units with the same charge
    /// the one with the higher number goes first.
    pub fn number_units(&mut self) {
        let mut order: Vec<usize> = (0..self.units.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(self.units[i].cell));
        for (slot, unit) in order.into_iter().enumerate() {
            self.units[unit].slot = slot as u8;
        }
    }

    fn by_slot(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.units.len()).collect();
        order.sort_by_key(|&i| self.units[i].slot);
        order
    }

    /// Whether the clock runs for a unit.
    fn counts(&self, unit: usize) -> bool {
        let own = &self.units[unit];
        !own.has(Status::petrify) && !own.gone && own.effective_speed(&self.tables) != 0
    }

    /// One step of the clock.
    fn tick(&mut self) {
        for i in 0..self.units.len() {
            let speed = if self.counts(i) { self.units[i].effective_speed(&self.tables) } else { 0 };
            let own = &mut self.units[i];
            own.charge = if speed != 0 { own.charge + speed + own.carry } else { 0 };
            own.carry = 0;
        }
        let most = self.units.iter().map(|u| u.charge).max().unwrap_or(0);
        if most > READY {
            let back = (most - READY).min(MOST);
            for own in &mut self.units {
                own.carry = back.min(own.charge);
                own.charge -= own.carry;
            }
        }
    }

    /// Who goes next by the clock, without what it starts with.
    fn choose(&mut self) -> Option<usize> {
        let order = self.by_slot();
        let quick = |&i: &usize| self.units[i].has(Status::quicken) && self.units[i].effective_speed(&self.tables) != 0;
        if let Some(unit) = order.iter().copied().find(quick) {
            self.units[unit].carry = 0x1000;
            return Some(unit);
        }
        if !order.iter().any(|&i| self.counts(i)) {
            return None;
        }
        while !order.iter().any(|&i| self.counts(i) && self.units[i].charge >= READY) {
            self.tick();
        }
        order.into_iter().max_by_key(|&i| self.rank(i))
    }

    /// The higher, the sooner is the turn of a unit.
    pub(crate) fn rank(&self, unit: usize) -> i32 {
        let own = &self.units[unit];
        let charge = if self.counts(unit) { own.charge + own.carry } else { -100 };
        charge << 8 | i32::from(own.slot)
    }

    /// Goes on to the next unit that has a turn and starts it. Nobody is left when all are fallen or petrified. The
    /// turn of somebody who cannot act, as one who sleeps, ends at once and is not answered.
    pub fn next_turn(&mut self) -> (Option<usize>, Vec<Event>) {
        let mut events = Vec::new();
        // More than enough for every status to end: only a battle where nobody can ever act again runs out.
        for _ in 0..10_000 {
            let Some((unit, changes)) = self.advance() else { break };
            events.push(Event::Turn { unit });
            self.start_turn(unit, changes, &mut events);
            if self.units[unit].can_act() {
                return (Some(unit), events);
            }
            self.end_turn(unit, Done::default());
            if self.winner().is_some() {
                break;
            }
        }
        (None, events)
    }

    /// Runs the clock until somebody has a turn. `next_turn` also starts it.
    pub fn advance(&mut self) -> Option<(usize, Changes)> {
        for _ in 0..100_000 {
            let unit = self.choose()?;
            let changes = self.count_down(unit);
            let own = &self.units[unit];
            let rests = own.has(Status::stop) || own.has(Status::sleep) && !own.has(Status::regen) && !own.has(Status::poison);
            if if own.fallen() { changes.rises } else { !rests || changes.any() } {
                return Some((unit, changes));
            }
            let own = &mut self.units[unit];
            (own.charge, own.carry) = (0, 0);
        }
        None
    }

    /// What ends for a unit because its turn has come.
    fn count_down(&mut self, unit: usize) -> Changes {
        let mut changes = Changes::default();
        // The original uses the rules of Petrify here, which end nearly everything.
        let hibernate = self.tables.action("petrify").removes;
        let own = &mut self.units[unit];
        own.statuses.remove(Status::control);
        // Counts one status down. True when it just ended.
        let expires = |own: &mut rules::Unit, status: Status| {
            let Some(left) = own.turns_of(status) else { return false };
            let before = std::mem::replace(left, left.saturating_sub(1));
            before == 1
        };
        if own.has(Status::stop) && expires(own, Status::stop) {
            own.statuses.remove(Status::stop);
            changes.ended.add(Status::stop);
        }
        if !own.has(Status::stop) {
            if own.has(Status::hibernate) {
                own.statuses.remove(Status::frog);
                own.statuses.0 &= !hibernate.0;
                own.statuses.remove(Status::hibernate);
                changes.woke = true;
            }
            if own.has(Status::doom) && expires(own, Status::doom) {
                changes.doomed = true;
                let stands_up = own.has(Status::auto_life);
                own.fall();
                if stands_up {
                    own.statuses.add(Status::auto_life);
                }
            }
        }
        own.statuses.remove(Status::quicken);
        if !own.has(Status::stop) {
            for status in [Status::defend, Status::expert_guard, Status::mow_down, Status::cover] {
                own.statuses.remove(status);
            }
            if own.fallen() {
                own.statuses.remove(Status::regen);
                own.statuses.remove(Status::poison);
            }
            for status in COUNTED {
                if own.has(status) && expires(own, status) {
                    own.statuses.remove(status);
                    changes.ended.add(status);
                }
            }
            let pace = [Status::haste, Status::slow].into_iter().find(|&s| own.has(s));
            if let Some(status) = pace {
                let ended = expires(own, status);
                // These two also end without a word when they had no turns at all.
                if own.turns_of(status).is_some_and(|left| *left == 0) {
                    own.statuses.remove(status);
                }
                if ended {
                    changes.ended.add(status);
                }
            }
        }
        // An undead that fell rises again after some turns.
        if own.zombie() && own.fallen() && expires(own, Status::zombie) {
            changes.rises = true;
        }
        changes
    }

    fn start_turn(&mut self, unit: usize, changes: Changes, events: &mut Vec<Event>) {
        let own = &mut self.units[unit];
        own.mp = (own.mp + 5).min(own.max_mp);
        events.push(Event::Mp { unit, mp: own.mp });
        if changes.woke {
            events.push(Event::Ended { unit, status: rules::status_name(Status::hibernate) });
        }
        if changes.rises {
            own.hp = own.max_hp >> 1;
            events.push(Event::Revived { unit, hp: own.hp });
        }
        for status in TOLD.into_iter().filter(|&s| changes.ended.has(s)) {
            events.push(Event::Ended { unit, status: rules::status_name(status) });
        }
        if changes.doomed {
            own.hp = 0;
            events.push(Event::KnockedOut { unit });
            self.release(unit);
            self.stand_up(unit, events);
        }
        if self.units[unit].has(Status::regen) {
            let hp = rules::regen_amount(&self.units[unit], &self.bonus, &mut self.random);
            events.push(Event::Regen { unit, hp });
            self.lose(events, unit, -hp);
        }
        if self.units[unit].has(Status::poison) {
            let hp = rules::poison_amount(&self.units[unit], &mut self.random);
            events.push(Event::Poison { unit, hp });
            self.lose(events, unit, hp);
        }
        self.stand_up(unit, events);
    }

    /// What follows an action once it is over: who learned from it, and whoever fell with Auto-Life stands up again.
    pub fn settle(&mut self, events: &[Event]) -> Vec<Event> {
        let mut after = Vec::new();
        // Each unit learns from the target that teaches it most.
        let mut learned: Vec<(usize, i32)> = Vec::new();
        for event in events {
            let (unit, target) = match event {
                &Event::Strike { unit, target, outcome: Outcome::Hit, .. } => (unit, target),
                Event::Affect(one) if one.outcome == Outcome::Hit => (one.unit, one.target),
                _ => continue,
            };
            let gain = rules::experience(&self.units[unit], &self.units[target]);
            if unit == target || gain <= 0 || self.units[unit].fallen() {
                continue;
            }
            match learned.iter_mut().find(|l| l.0 == unit) {
                Some(known) => known.1 = known.1.max(gain),
                None => learned.push((unit, gain)),
            }
        }
        for (unit, points) in learned {
            after.push(Event::Experience { unit, points });
            let own = &mut self.units[unit];
            own.experience += points;
            if own.experience >= 100 {
                own.experience = 0;
                if own.level_up(&self.tables, &mut self.random) {
                    after.push(Event::LevelUp { unit, level: own.level });
                }
            }
        }
        for unit in 0..self.units.len() {
            self.stand_up(unit, &mut after);
        }
        after
    }

    /// Auto-Life: up again with half of the HP.
    fn stand_up(&mut self, unit: usize, events: &mut Vec<Event>) {
        let own = &mut self.units[unit];
        if std::mem::take(&mut own.rises) && own.fallen() {
            own.statuses.remove(Status::auto_life);
            own.hp = (own.max_hp / 2).max(1);
            own.forget_turns();
            events.push(Event::Revived { unit, hp: own.hp });
        }
    }

    /// Who won, when the battle is over: true for the player. The player loses when nobody of the clan stands, guests
    /// do not help.
    pub fn winner(&self) -> Option<bool> {
        let stands = |u: &&rules::Unit| {
            !u.neutral && !u.gone && !u.has(Status::petrify) && (!u.fallen() || u.has(Status::auto_life) || u.rises)
        };
        let mut standing = self.units.iter().filter(stands);
        if !standing.clone().any(|u| !u.enemy && !u.guest) {
            return Some(false);
        }
        (!standing.any(|u| u.enemy && u.goal)).then_some(true)
    }

    /// Takes the charge that a turn costs.
    pub fn end_turn(&mut self, unit: usize, done: Done) {
        let own = &mut self.units[unit];
        let cost = 500 + if done.moved { 200 } else { 0 } + if done.acted { 300 } else { 0 };
        own.charge = (own.charge - cost).max(0);
        own.carry = 0;
    }
}
