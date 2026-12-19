//! A battle: whose turn it is, what a Fight command does, and who wins.
//!
//! The order of the steps, the rounding and the number of random numbers are those of the original EUR game;
//! `docs/battle_rules.md` describes them with their addresses, and `tools/compare_fight.py` compares whole fights.

use crate::cast::{Affected, Cause};
use crate::field::{Cell, Field};
use crate::flight::{self, Body};
use crate::rules::{self, Blow, ClanBonus, Item, Kind, Random, Reaction, Status, Statuses, Tables, Unit, FACINGS};
use crate::stock::Stock;
use serde::Serialize;

/// Why a unit strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Fight,
    /// An arrow sent back by Return Fire.
    ReturnFire,
    Counter,
    Strikeback,
    Bonecrusher,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Hit,
    Miss,
    /// Strikeback: the target evades and strikes instead.
    Evaded,
    /// Return Fire: the target catches the arrow.
    Caught,
    /// Reflect: the ability goes back.
    Reflected,
    /// Catch: the target catches what was thrown.
    CaughtItem,
}

/// What happened, in order. `unit` and the like are indices of `Battle::units`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Strike {
        unit: usize,
        target: usize,
        /// 0 for an unarmed blow.
        weapon: u16,
        reason: Reason,
        outcome: Outcome,
        /// Negative when it heals.
        damage: i32,
        /// Damage > MP turned the damage into lost MP.
        to_mp: bool,
        critical: bool,
        pushed: Option<Cell>,
        fall: i32,
        /// HP that the attacker takes from the target. Negative when an undead target takes them back.
        drained: i32,
    },
    /// An ability begins.
    Cast { unit: usize, ability: u16, to: Cell, cause: Cause },
    /// What it did to one target.
    Affect(Box<Affected>),
    /// Absorb MP: the target gets the MP that the ability cost.
    AbsorbMp { unit: usize, mp: i32 },
    /// A status that a reaction gives. Without `target` nobody could have it.
    Reaction { unit: usize, status: &'static str, target: Option<usize> },
    KnockedOut { unit: usize },
    Revived { unit: usize, hp: i32 },
    Ended { unit: usize, status: &'static str },
    Regen { unit: usize, hp: i32 },
    Poison { unit: usize, hp: i32 },
    Mp { unit: usize, mp: i32 },
    Experience { unit: usize, points: i32 },
    LevelUp { unit: usize, level: i32 },
    /// Its turn has come.
    Turn { unit: usize },
}

#[derive(Clone, Debug, Default)]
pub struct Battle {
    pub field: Field,
    pub tables: Tables,
    pub bonus: ClanBonus,
    /// In the order that decides who goes first when two are ready: the later wins.
    pub units: Vec<Unit>,
    pub random: Random,
    /// What the clan has.
    pub gil: i32,
    pub stock: Stock,
    /// Day of the month, from 1.
    pub day: u8,
    /// Units that changed their cell during this action, with the cell where their picture still is.
    pub(crate) drawn: Vec<(usize, Cell)>,
}

impl Battle {
    pub fn new(field: Field, tables: Tables) -> Self {
        Self { field, tables, ..Self::default() }
    }
}

/// One blow against one target, as the rules that follow it need it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Struck {
    target: usize,
    outcome: Outcome,
    damage: i32,
    critical: bool,
}

/// What a critical blow of this strike does.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Push {
    /// The first of two weapons does not push.
    No,
    Yes,
    /// The first weapon was critical: this one hits and pushes in any case.
    Sure,
}

/// State of one Fight command while reactions follow each other.
pub(crate) struct Fight {
    pub events: Vec<Event>,
    push: Push,
    /// Whether a covering unit may still step in: only before the first blow.
    pub covers: bool,
    /// Who gave the command: counters only go against this unit.
    starter: usize,
    /// Doubleshot: half the damage, and the target does not evade or catch it.
    halved: bool,
}

impl Fight {
    pub fn new(starter: usize) -> Self {
        Self { events: Vec::new(), push: Push::Yes, covers: true, starter, halved: false }
    }
}

struct Pending {
    unit: usize,
    reaction: Reaction,
    /// Where the attacker stood.
    at: Cell,
}

impl Battle {
    pub(crate) fn item(&self, id: u16) -> Option<&Item> {
        self.tables.items.get(&id)
    }

    pub(crate) fn weapons(&self, unit: usize) -> Vec<u16> {
        let weapons = self.units[unit].weapons(&self.tables);
        if weapons.is_empty() {
            return vec![0];
        }
        weapons
    }

    /// Who stands there, fallen ones too.
    pub fn unit_at(&self, cell: Cell) -> Option<usize> {
        self.units.iter().position(|u| u.cell == cell && !u.gone)
    }

    /// Whether the weapon of a unit reaches a cell from where it stands.
    pub fn reaches(&self, unit: usize, weapon: u16, to: Cell) -> bool {
        let unit = &self.units[unit];
        let height = |cell| self.field.height(cell);
        let (Some(from), Some(there)) = (height(unit.cell), height(to)) else { return false };
        let middle = ((unit.cell.0 + to.0) / 2, (unit.cell.1 + to.1) / 2);
        rules::reaches(unit, &self.tables, self.item(weapon), to, there - from, height(middle).map(|h| h - from))
    }

    /// Whether a unit strikes from afar: with a bow, a gun or snowballs.
    pub(crate) fn shoots(&self, unit: usize, weapon: u16) -> bool {
        let kind = self.item(weapon).map(|w| w.kind);
        self.units[unit].throws_snow(&self.tables) || matches!(kind, Some(Kind::Bow | Kind::Greatbow | Kind::Gun))
    }

    /// How many cells away a blow may arrive.
    pub(crate) fn weapon_range(&self, unit: usize, weapon: u16) -> i32 {
        if self.units[unit].throws_snow(&self.tables) { 4 } else { self.item(weapon).map_or(1, |w| w.range) }
    }

    /// Remembers against whom a blow of a unit went wrong (`08137DE8`).
    pub(crate) fn remember(&mut self, unit: usize, target: usize) {
        if unit == target {
            return;
        }
        let slot = self.units[target].slot;
        let missed = &mut self.units[unit].missed;
        missed.retain(|known| *known != slot);
        missed.insert(0, slot);
        missed.truncate(2);
    }

    /// Who a blow at a cell strikes: a spear may find two, a shot whoever is in its way.
    fn targets(&mut self, unit: usize, weapon: u16, to: Cell, always: Option<usize>) -> Vec<usize> {
        let from = self.units[unit].cell;
        let there = |cell| {
            let target = self.units.iter().position(|u| u.cell == cell && !u.neutral && !u.gone)?;
            (always == Some(target) || !self.units[target].fallen()).then_some(target)
        };
        let kind = self.item(weapon).map(|w| w.kind);
        if matches!(kind, Some(Kind::Bow | Kind::Greatbow)) || self.units[unit].throws_snow(&self.tables) {
            let hit = self.arrow_hits(unit, weapon, to, false);
            return always.or(hit).into_iter().collect();
        }
        if kind == Some(Kind::Gun) {
            return self.bullet_hits(unit, to).into_iter().collect();
        }
        // Other weapons strike whoever stands in this direction.
        let way = if from == to { self.units[unit].facing } else { rules::towards(from, to) };
        let (x, y) = FACINGS[way as usize & 3];
        let far = self.item(weapon).map_or(1, |w| w.range.max(1));
        let cells = (1..=far).map(|far| (from.0 + far * x, from.1 + far * y));
        cells.filter(|&cell| self.reaches(unit, weapon, cell)).filter_map(there).collect()
    }

    /// How high a unit would stand in a cell.
    pub(crate) fn foot(&self, unit: usize, cell: Cell) -> i32 {
        let standing = self.field.standing(cell, &self.units[unit].mover(&self.tables));
        standing.or(self.field.height(cell)).unwrap_or(0)
    }

    /// Who can be in the way of a shot of `unit` in a cell, and how high they stand.
    fn in_the_way(&self, unit: usize, cell: Cell) -> Option<Body> {
        let other = self.unit_at(cell).filter(|&other| other != unit)?;
        (!self.units[other].fallen() && !self.units[other].neutral).then(|| {
            let drawn = self.drawn.iter().find(|d| d.0 == other).map_or(cell, |d| d.1);
            Body { unit: other, foot: self.foot(other, cell), drawn }
        })
    }

    pub(crate) fn bullet_hits(&self, unit: usize, to: Cell) -> Option<usize> {
        let from = self.units[unit].cell;
        let height = |cell| self.field.height(cell).unwrap_or(0);
        let ground = flight::Ground { height: &height, unit: &|cell| self.in_the_way(unit, cell) };
        flight::bullet((from, self.foot(unit, from)), (to, height(to)), &ground)
    }

    /// Who each of the one or two ways of an arrow at a cell strikes, the lower one first.
    pub(crate) fn arrow_ways(&self, unit: usize, weapon: u16, to: Cell, back: bool) -> Vec<Option<usize>> {
        let Some(target) = self.unit_at(to) else { return Vec::new() };
        let from = self.units[unit].cell;
        let range = self.weapon_range(unit, weapon);
        let end = flight::farthest(from, to, range);
        let arcs = flight::arcs((from, self.foot(unit, from)), (end, self.foot(target, end)), range, 0x400, back);
        let height = |cell| self.field.height(cell).unwrap_or(0);
        let ground = flight::Ground { height: &height, unit: &|cell| self.in_the_way(unit, cell) };
        arcs.iter().map(|arc| arc.fly(&ground).0).collect()
    }

    /// Who an arrow at a cell strikes. Of the two ways that an arrow may take, the original looks for one that strikes
    /// the target, then for one that strikes the side of the target, and then leaves it to chance.
    pub(crate) fn arrow_hits(&mut self, unit: usize, weapon: u16, to: Cell, back: bool) -> Option<usize> {
        let target = self.unit_at(to)?;
        let hits = self.arrow_ways(unit, weapon, to, back);
        let side = |other: usize| self.units[other].enemy == self.units[target].enemy;
        let second = match hits[..] {
            [Some(a), Some(b)] if a != b && a != target => {
                b == target || !side(a) && (side(b) || self.random.next() % 2 != 0)
            }
            [Some(a), None] => !side(a),
            [None, Some(b)] => side(b),
            _ => false,
        };
        hits[usize::from(second)]
    }

    pub(crate) fn put(&mut self, unit: usize, cell: Cell) {
        if self.drawn.iter().all(|d| d.0 != unit) {
            self.drawn.push((unit, self.units[unit].cell));
        }
        self.units[unit].cell = cell;
    }

    /// Whoever covers a unit takes its place, and the blow.
    pub(crate) fn cover(&mut self, targets: &[usize]) -> bool {
        let mut done: Vec<usize> = Vec::new();
        for &target in targets {
            let slot = self.units[target].slot;
            let covers = |u: &Unit| u.has(Status::cover) && u.bound_to == slot && u.can_act();
            // Of several the one whose turn comes first.
            let shields = (0..self.units.len()).filter(|&i| covers(&self.units[i]));
            let Some(shield) = shields.max_by_key(|&i| self.rank(i))
                .filter(|_| !done.contains(&target)) else { continue };
            done.extend([shield, target]);
            let (cell, other) = (self.units[target].cell, self.units[shield].cell);
            self.put(shield, cell);
            self.put(target, other);
        }
        !done.is_empty()
    }

    /// The cells within some steps of one, the nearest first.
    pub(crate) fn rings(&self, cell: Cell, steps: i32) -> impl Iterator<Item = Cell> + use<> {
        let quarter = [((-1, 0), (1, -1)), ((0, -1), (1, 1)), ((1, 0), (-1, 1)), ((0, 1), (-1, -1))];
        let rings = (1..=steps).flat_map(move |far| {
            quarter.into_iter().flat_map(move |((x, y), (dx, dy))| (0..far).map(move |i| (x * far + dx * i, y * far + dy * i)))
        });
        std::iter::once((0, 0)).chain(rings).map(move |(x, y)| (cell.0 + x, cell.1 + y))
    }

    /// Who stands within some steps of a cell, the nearest first, not more than `rise` higher or lower.
    fn around(&self, cell: Cell, steps: i32, rise: i32) -> Vec<usize> {
        let Some(height) = self.field.height(cell) else { return Vec::new() };
        self.rings(cell, steps)
            .filter(|&c| self.field.open(c) && self.field.height(c).is_some_and(|h| (h - height).abs() <= rise))
            .filter_map(|c| self.units.iter().position(|u| u.cell == c && !u.neutral && !u.gone && !u.fallen()))
            .collect()
    }

    /// A Fight command against whoever stands on `to`.
    pub fn fight(&mut self, unit: usize, to: Cell) -> Vec<Event> {
        self.drawn.clear();
        // The original draws a number here for the look of the blow.
        self.random.next();
        let weapons = self.weapons(unit);
        self.fight_with(Fight::new(unit), unit, to, weapons)
    }

    /// Doubleshot: every weapon twice, with half the damage.
    pub(crate) fn doubleshot(&mut self, unit: usize, to: Cell) -> Vec<Event> {
        self.drawn.clear();
        self.random.next();
        let weapons = self.weapons(unit).repeat(2);
        self.fight_with(Fight { halved: true, ..Fight::new(unit) }, unit, to, weapons)
    }

    fn fight_with(&mut self, mut fight: Fight, unit: usize, to: Cell, weapons: Vec<u16>) -> Vec<Event> {
        let (last, hits, mut count) = self.strikes(&mut fight, unit, to, &weapons, Reason::Fight);
        let mut pending = Vec::new();
        // Who struck last: the next immediate answer goes there.
        let mut striker = unit;
        for struck in &last {
            let target = struck.target;
            let hit = if count > 1 { hits > 0 } else { struck.hit() };
            let reaction = if fight.halved {
                self.answer_to_doubleshot(unit, target, hit, struck.damage)
            } else {
                self.reaction_after(unit, struck, hit)
            };
            if let Some(reaction) = reaction {
                pending.push(Pending { unit: target, reaction, at: self.units[unit].cell });
            }
            let at = self.units[striker].cell;
            match struck.outcome {
                Outcome::Caught => {
                    self.stir(target, Reaction::ReturnFire);
                    let weapons = self.weapons(unit);
                    self.strikes(&mut fight, target, at, &weapons[..count.min(weapons.len())], Reason::ReturnFire);
                    striker = target;
                }
                Outcome::Evaded if !self.units[target].helpless() => {
                    self.stir(target, Reaction::Strikeback);
                    let weapons = self.weapons(target);
                    count = self.strikes(&mut fight, target, at, &weapons, Reason::Strikeback).2;
                    striker = target;
                }
                _ => {}
            }
        }
        for Pending { unit: own, reaction, at } in pending {
            if self.units[own].helpless() {
                continue;
            }
            let reason = match reaction {
                Reaction::Counter => Reason::Counter,
                Reaction::Bonecrusher => Reason::Bonecrusher,
                _ => {
                    self.react(&mut fight, own, reaction);
                    continue;
                }
            };
            if !self.units[unit].fallen() {
                self.stir(own, reaction);
                let weapons = self.weapons(own);
                self.strikes(&mut fight, own, at, &weapons, reason);
            }
        }
        self.end_status(&mut fight.events, unit, Status::boost);
        fight.events
    }

    /// The reaction of a target that comes after the blows, when its conditions hold.
    fn reaction_after(&self, attacker: usize, struck: &Struck, hit: bool) -> Option<Reaction> {
        use Reaction::*;
        let (own, from) = (&self.units[struck.target], &self.units[attacker]);
        if attacker == struck.target {
            return None;
        }
        let reaction = self.reaction_of(struck.target)?;
        let reaches = || self.reaches(struck.target, self.weapons(struck.target)[0], from.cell);
        let hurts = || {
            let weapon = self.item(self.weapons(attacker)[0]);
            let mut random = self.random;
            rules::fight_damage(from, own, &self.tables, weapon, &self.bonus, false, Blow::Average, &mut random) > 0
        };
        let lacks = |status| !own.has(status);
        let works = match reaction {
            LastQuicken => own.condition() == 2 && lacks(Status::quicken) && hurts(),
            LastHaste => own.condition() == 2 && lacks(Status::haste) && hurts(),
            LastBerserk => own.condition() == 2 && lacks(Status::berserk) && hurts(),
            Counter => reaches(),
            Bonecrusher => hit && reaches(),
            Dragonheart => lacks(Status::auto_life) && struck.damage > 0 && hurts(),
            AutoRegen => lacks(Status::regen) && struck.damage > 0 && hurts(),
            _ => false,
        };
        works.then_some(reaction)
    }

    /// Reacting ends some statuses, as Conceal and Boost.
    pub(crate) fn stir(&mut self, unit: usize, reaction: Reaction) {
        let own = &mut self.units[unit];
        own.statuses.0 &= !self.tables.reaction(reaction).removes.0;
    }

    /// A reaction that gives a status.
    pub(crate) fn react(&mut self, fight: &mut Fight, unit: usize, reaction: Reaction) {
        let (action, status, turns) = match reaction {
            Reaction::LastQuicken => ("quicken", Status::quicken, 0),
            Reaction::LastHaste => ("haste", Status::haste, 3),
            Reaction::LastBerserk => ("berserk", Status::berserk, 0),
            Reaction::Dragonheart => ("auto_life", Status::auto_life, 0),
            Reaction::AutoRegen => ("regen", Status::regen, 0),
            _ => return,
        };
        if self.units[unit].fallen() {
            return;
        }
        self.stir(unit, reaction);
        let rule = self.tables.action(action);
        let takes = |unit: &Unit| !unit.statuses_for_rules().any(rule.stopped_by);
        // Regen comes from the ability that gives it to a whole area, and the original takes the nearest unit that is not
        // undead, friend or enemy: an undead with Auto-Regen gives it to somebody else, or to nobody when that one is
        // petrified.
        let nearest = if reaction == Reaction::AutoRegen {
            self.around(self.units[unit].cell, 2, 2).into_iter().find(|&i| !self.units[i].zombie())
        } else {
            Some(unit)
        };
        let target = nearest.filter(|&i| takes(&self.units[i]));
        if let Some(target) = target {
            let own = &mut self.units[target];
            own.end(rule.removes);
            own.statuses.add(status);
            if let Some(left) = own.turns_of(status) {
                *left = turns;
            }
        }
        fight.events.push(Event::Reaction { unit, status: rules::status_name(status), target });
    }

    /// The blows of all weapons of a unit at one cell. Answers with the last of them, how many hit and how many
    /// were due at the end.
    pub(crate) fn strikes(&mut self, fight: &mut Fight, unit: usize, to: Cell, weapons: &[u16], mut reason: Reason) -> (Vec<Struck>, usize, usize) {
        let mut count = weapons.len();
        let (mut last, mut hits, mut critical, mut always) = (Vec::new(), 0, false, None);
        let reactions = reason == Reason::Fight;
        fight.push = Push::Yes;
        let mut i = 0;
        while i < count {
            let more = i + 1 < count;
            if more {
                fight.push = Push::No;
            }
            let Some(targets) = self.struck_by(fight, unit, weapons[i], to, reason, always) else { break };
            last = self.strike(fight, unit, to, &targets, weapons[i], reason, reactions);
            let first = last.first().copied();
            if i == 0 && (self.units[unit].fallen() || first.is_some_and(|f| f.outcome == Outcome::Evaded)) {
                count = 1;
            }
            hits += usize::from(first.is_some_and(|f| f.hit()));
            if i + 1 < count {
                always = first.map(|f| f.target);
                critical |= first.is_some_and(|f| f.critical);
                fight.push = if critical { Push::Sure } else { Push::Yes };
            }
            i += 1;
            // The original forgets why the unit strikes after the first weapon: the second blow of Bonecrusher is an
            // ordinary one.
            reason = Reason::Fight;
        }
        (last, hits, count)
    }

    /// Who this blow strikes. A counter only happens when it strikes the first attacker.
    fn struck_by(
        &mut self,
        fight: &mut Fight,
        unit: usize,
        weapon: u16,
        to: Cell,
        reason: Reason,
        always: Option<usize>,
    ) -> Option<Vec<usize>> {
        let mut targets = match reason {
            Reason::ReturnFire => self.arrow_hits(unit, weapon, to, true).into_iter().collect(),
            _ => self.targets(unit, weapon, to, always),
        };
        if std::mem::take(&mut fight.covers) && self.cover(&targets) {
            targets = self.targets(unit, weapon, to, always);
        }
        let counter = matches!(reason, Reason::Counter | Reason::Bonecrusher);
        (!counter || targets.contains(&fight.starter)).then_some(targets)
    }

    /// One blow of one weapon.
    fn strike(
        &mut self,
        fight: &mut Fight,
        unit: usize,
        to: Cell,
        targets: &[usize],
        weapon: u16,
        reason: Reason,
        reactions: bool,
    ) -> Vec<Struck> {
        let item = self.item(weapon).cloned();
        let item = item.as_ref();
        let mut push = fight.push;
        let mut critical = push == Push::Sure;
        let mut drained = 0;
        let mut all = Vec::new();
        if !targets.is_empty() && self.units[unit].cell != to {
            self.units[unit].facing = rules::towards(self.units[unit].cell, to);
        }
        for &target in targets {
            let mut struck = Struck { target, outcome: Outcome::Hit, damage: 0, critical: false };
            let mut event = Struck::event(unit, target, weapon, reason);
            let (own, other) = (&self.units[unit], &self.units[target]);
            let mut reaction =
                if reactions && unit != target { self.reaction_of(target) } else { None };
            if fight.halved {
                reaction = reaction.filter(|r| !matches!(r, Reaction::Strikeback | Reaction::Reflex | Reaction::ReturnFire));
            }
            let mut chance = rules::fight_chance(own, other, &self.tables, item, reaction);
            if reason == Reason::ReturnFire {
                chance = 100;
            }
            if reaction == Some(Reaction::Strikeback) {
                let answer = self.weapons(target)[0];
                let at = own.cell;
                if self.targets(target, answer, at, None).contains(&unit) {
                    struck.outcome = Outcome::Evaded;
                } else {
                    let (own, other) = (&self.units[unit], &self.units[target]);
                    chance = rules::fight_chance(own, other, &self.tables, item, None);
                    reaction = None;
                }
            }
            let arrow = item.is_some_and(|w| matches!(w.kind, Kind::Bow | Kind::Greatbow));
            if reaction == Some(Reaction::ReturnFire) && arrow {
                struck.outcome = Outcome::Caught;
            }
            if struck.outcome != Outcome::Hit {
                self.remember(unit, target);
                fight.events.push(event.finish(&struck));
                all.push(struck);
                continue;
            }
            let (own, other) = (&self.units[unit], &self.units[target]);
            if other.fallen() {
                chance = 100;
            }
            if chance > 0 && !own.enemy {
                chance = (chance + 10).min(100);
            }
            if !self.random.happens(chance) && push != Push::Sure {
                struck.outcome = Outcome::Miss;
                self.remember(unit, target);
                fight.events.push(event.finish(&struck));
                all.push(struck);
                continue;
            }
            let harder = reason == Reason::Bonecrusher;
            let sure = rules::critical_chance(own, &self.tables);
            let blow = |random: &mut Random, blow| {
                let (own, other) = (&self.units[unit], &self.units[target]);
                rules::fight_damage(own, other, &self.tables, item, &self.bonus, harder, blow, random)
            };
            let mut random = self.random;
            let mut damage = blow(&mut random, Blow::Normal);
            if random.happens(sure) && damage > 0 {
                damage = blow(&mut random, Blow::Critical);
                critical = true;
                if push == Push::Sure {
                    push = Push::Yes;
                }
            }
            self.random = random;
            if critical {
                struck.critical = push != Push::Sure;
                if let Some(cell) = self.pushed_to(unit, target).filter(|_| push != Push::No) {
                    let height = |cell| self.field.height(cell).unwrap_or(0);
                    let other = &self.units[target];
                    let mover = other.mover(&self.tables);
                    event.fall = rules::fall_amount(other, &mover, height(other.cell) - height(cell));
                    event.pushed = Some(cell);
                    self.put(target, cell);
                }
            }
            if fight.halved && reason == Reason::Fight && reactions && damage.abs() > 1 {
                damage >>= 1;
            }
            if damage < 0 && self.units[target].fallen() {
                damage = 0;
            }
            if rules::drains(item) {
                event.drained = damage;
                drained += damage;
            }
            let other = &mut self.units[target];
            if reaction == Some(Reaction::DamageToMp) && other.mp != 0 && damage >= 0 {
                other.mp = (other.mp - damage).clamp(0, other.max_mp);
                event.to_mp = true;
            } else {
                struck.damage = damage;
            }
            event.damage = damage;
            fight.events.push(event.finish(&struck));
            self.take_hp(unit, target, struck.damage, &mut fight.events);
            self.take_hp(unit, target, event.fall, &mut fight.events);
            if struck.damage != 0 {
                let ended = self.tables.action("damage").removes;
                self.units[target].end(ended);
                if rules::ends_doom(item) {
                    self.units[target].end(Statuses::of(Status::doom));
                }
            }
            self.units[target].forget_turns();
            all.push(struck);
        }
        // Whoever falls by an undead target gets nothing more.
        if !self.units[unit].fallen() {
            self.lose(&mut fight.events, unit, -drained);
        }
        all
    }

    /// Takes HP, or gives them when negative. Whoever falls loses statuses.
    pub(crate) fn lose(&mut self, events: &mut Vec<Event>, unit: usize, amount: i32) {
        let own = &mut self.units[unit];
        let stood = !own.fallen();
        own.hp = (own.hp - amount).clamp(0, own.max_hp);
        if own.fallen() {
            own.fall();
            if stood {
                events.push(Event::KnockedOut { unit });
            }
            self.release(unit);
        }
    }

    /// Ends Cover and Control of those who were bound to a unit.
    pub(crate) fn release(&mut self, unit: usize) {
        let slot = self.units[unit].slot;
        for other in self.units.iter_mut().filter(|u| u.bound_to == slot && u.can_act()) {
            other.statuses.remove(Status::cover);
            other.statuses.remove(Status::control);
        }
    }

    /// The cell where a hard blow pushes the target, when it can.
    pub(crate) fn pushed_to(&self, attacker: usize, target: usize) -> Option<Cell> {
        let (from, unit) = (&self.units[attacker], &self.units[target]);
        let (x, y) = FACINGS[rules::towards(from.cell, unit.cell) as usize];
        let cell = (unit.cell.0 + x, unit.cell.1 + y);
        let mover = unit.mover(&self.tables);
        if unit.has(Status::cover) || mover.moves == 0 || self.unit_at(cell).is_some() {
            return None;
        }
        let height = self.field.standing(cell, &mover)?;
        (height <= self.field.standing(unit.cell, &mover)?).then_some(cell)
    }

    pub(crate) fn end_status(&mut self, events: &mut Vec<Event>, unit: usize, status: Status) {
        if self.units[unit].has(status) {
            self.units[unit].end(Statuses::of(status));
            events.push(Event::Ended { unit, status: rules::status_name(status) });
        }
    }
}

impl Struck {
    fn hit(&self) -> bool {
        self.outcome == Outcome::Hit
    }
    fn event(unit: usize, target: usize, weapon: u16, reason: Reason) -> StrikeEvent {
        StrikeEvent { unit, target, weapon, reason, damage: 0, to_mp: false, pushed: None, fall: 0, drained: 0 }
    }
}

/// A strike while its results are worked out.
#[derive(Clone, Copy)]
struct StrikeEvent {
    unit: usize,
    target: usize,
    weapon: u16,
    reason: Reason,
    damage: i32,
    to_mp: bool,
    pushed: Option<Cell>,
    fall: i32,
    drained: i32,
}

impl StrikeEvent {
    fn finish(self, struck: &Struck) -> Event {
        let Self { unit, target, weapon, reason, damage, to_mp, pushed, fall, drained } = self;
        let (outcome, critical) = (struck.outcome, struck.critical);
        Event::Strike { unit, target, weapon, reason, outcome, damage, to_mp, critical, pushed, fall, drained }
    }
}
