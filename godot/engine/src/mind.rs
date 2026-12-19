//! What the computer does with a unit: which ability, against whom, and where it goes for it.
//!
//! The order of the steps and of the random numbers is that of the original EUR game (`080C3CF4` and what it calls);
//! `docs/battle_rules.md` describes it and `tools/compare_mind.py` compares it with the original.

use crate::ability::{id, Ability, Aim, Aiming, Effect, Needs, Pool, Range, ARMORS, WHOLE_LINE};
use crate::battle::Battle;
use crate::cast::{ACID, TAKEN_BY_ASTRA, VITALS};
use crate::field::{Cell, Field};
use crate::rules::{self, towards, Blow, Kind, Reaction, Status, Support, Unit, FACINGS, TYPES};
use crate::turns::Done;
use serde::Serialize;
use std::collections::BTreeMap;

/// A Fight command, where the number of an ability is expected.
pub const FIGHT: u16 = 0;
/// The maps have 16 by 16 cells.
const SIZE: i32 = 16;
/// Jobs of the story that only have what they know: they never use the Fight command.
const NEVER_FIGHT: [u16; 2] = [0x3c, 0x3d];
/// Most candidates that are kept for one target. Fight stays after them.
const KEPT: usize = 10;

/// What a unit is going to do. `to` is where it ends its move and `aim` where the ability goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Plan {
    /// `FIGHT` or an ability. None when it only moves or waits.
    pub ability: Option<u16>,
    pub aim: Cell,
    pub to: Cell,
    /// Where it looks at the end of its turn.
    pub facing: u8,
    /// It did not have to move for this: afterwards it thinks again and may still go somewhere.
    pub again: bool,
}

/// One ability against one unit.
#[derive(Clone, Debug)]
struct Choice {
    ability: u16,
    /// Percent with which it is considered at all.
    priority: i32,
    /// Amount and chance together. Negative when it helps.
    score: i32,
    average: i32,
    /// The actions that can succeed.
    actions: Vec<String>,
    /// It is meant to harm and does good.
    bad: bool,
}

#[derive(Clone, Debug)]
struct Other {
    unit: usize,
    choices: Vec<Choice>,
}

/// A cell that the unit can stand on, now or in a later turn.
#[derive(Clone, Copy, Debug)]
struct Spot {
    steps: u32,
    now: bool,
    /// It would stand in water there and could not react.
    wades: bool,
}

/// The shapes of `080B82A4`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Cross,
    BothWays,
    Breath,
    Line,
    Rings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Found {
    Nothing,
    At { to: Cell, aim: Cell },
}

struct Mind<'a> {
    battle: &'a mut Battle,
    unit: usize,
    /// Those on its own side, for whom it looks for help, and the others.
    sides: [Vec<Other>; 2],
    spots: BTreeMap<Cell, Spot>,
    stuck: bool,
    /// Where the others of each side stand, also those whom it can do nothing to.
    present: [Vec<Cell>; 2],
    /// Looks for somebody to help, not to harm.
    help: bool,
    /// The nearest place for the ability of now that it cannot reach in this turn, with the aim.
    later: Option<(Cell, Cell)>,
}

fn distance(a: Cell, b: Cell) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// The original wants the farthest cells first (`080C12C8`), but subtracts where it should add.
fn farthest_first(cells: &mut [Cell], from: Cell) {
    let far = |cell: Cell| (cell.0 - from.0).abs() - (cell.1 - from.1).abs();
    exchange(cells, |&b, &a| far(a) < far(b));
}

/// All cells, row by row.
fn raster() -> impl Iterator<Item = Cell> {
    (0..SIZE).flat_map(|y| (0..SIZE).map(move |x| (x, y)))
}

/// Sorts as the original: it exchanges whatever stands before something that belongs before it. Equals change places.
fn exchange<T>(all: &mut [T], mut before: impl FnMut(&T, &T) -> bool) {
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            if before(&all[j], &all[i]) {
                all.swap(i, j);
            }
        }
    }
}

/// What an effect takes from (`081375E8`): stealing only counts in the routine that carries it out.
fn pool_of(action: &str) -> Pool {
    Effect { action: action.into(), ..Effect::default() }.pool()
}

/// Whether an action helps its target (`08137600`).
fn helps(action: &str) -> bool {
    const HELPS: [&str; 35] = [
        "quicken", "raise_all_stats", "restore_mp", "astra", "cure", "cure_frog", "draw_weapon", "advice", "cure_disable",
        "cure_immobilize", "regen", "reflect", "auto_life", "reveal", "cure_blind", "restore_hp", "revive_fully",
        "cure_petrify", "haste", "cure_silence", "conceal", "cure_poison", "cure_zombie", "revive", "boost", "defense_up",
        "resistance_up", "cure_all", "protect", "shell", "defend", "control", "morph", "give_jp", "clear_yellow_card",
    ];
    HELPS.contains(&action)
}

/// What an offensive ability is good for, as a number of `TARGETS`.
fn purpose(action: &str) -> Option<usize> {
    Some(match action {
        "reset_turn" => 6,
        "swap_hp_mp" => 4,
        "damage_mp" | "berserk" | "silence" | "magic_down" | "resistance_down" => 3,
        "frog" | "change_element" | "stop" | "speed_down" | "disable" | "immobilize" | "aim_vitals" | "acid" | "blind"
        | "mow_down" | "confuse" | "doom" | "bad_breath" | "remove" | "sleep" | "petrify" | "lower_defenses"
        | "destroy_armor" | "kill" | "slow" | "munch" | "drop_weapon" | "attack_down" | "addle" | "defense_down"
        | "charm" => 7,
        "dispel" | "soundwave" => 5,
        _ => return None,
    })
}

/// How the units of a side are put in order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum By {
    Hp,
    Defense,
    Resistance,
    Mp,
    Helped,
    Charge,
    /// Those in danger by their HP, the others by chance.
    Danger,
}

impl Battle {
    /// Whether the computer decides for a unit in its turn (`08095C10`). Whoever is under Control obeys the player.
    pub fn decides_for(&self, unit: usize) -> bool {
        let own = &self.units[unit];
        let master = |u: &Unit| u.has(Status::control) && u.bound_to == own.slot && u.can_act();
        [Status::confuse, Status::charm, Status::berserk].into_iter().any(|status| own.has(status))
            || own.guest
            || (own.enemy || own.neutral) && !self.units.iter().any(master)
    }

    /// What the computer would do now with a unit that has its turn (`080C3CF4`). It draws random numbers.
    pub fn think(&mut self, unit: usize, done: Done) -> Plan {
        let spots = self.spots(unit);
        let own = &self.units[unit];
        let stuck = own.has(Status::immobilize) || own.mover(&self.tables).moves == 0 || done.moved;
        let start = own.cell;
        let mut mind = Mind { battle: self, unit, sides: [Vec::new(), Vec::new()], spots, stuck, help: true, later: None, present: Default::default() };
        let purposes = mind.prepare();
        mind.sort_harm(&purposes);
        mind.sort_help();
        let mut plan = Plan { ability: None, aim: start, to: start, facing: 0, again: false };
        let (found, later) = mind.choose();
        if let Some((ability, to, aim)) = found {
            plan = Plan { ability: (!done.acted).then_some(ability), aim, to, facing: mind.face(to), again: false };
            if stuck && to != start {
                // The original found a place to shoot from, cannot go there and gives up.
                return Plan { ability: None, to: start, ..plan };
            }
            if to != start || stuck {
                return plan;
            }
            if !done.acted {
                return Plan { again: true, ..plan };
            }
        }
        // Nothing to do from here: it goes where it could do something in a later turn, or stays with the others.
        if !stuck {
            plan.to = match later {
                Some((cell, _)) => cell,
                None => mind.approach(),
            };
            plan.to = mind.towards(plan.to);
        }
        plan.facing = mind.face(plan.to);
        plan
    }

    /// Whether an ability gets to a cell from where the unit stands (`080A372C`). What goes ahead gets to its whole line
    /// here, while the player only points at one of the four sides.
    fn extends_to(&self, unit: usize, id: u16, to: Cell) -> bool {
        let Some(ability) = self.tables.abilities.get(&id) else { return false };
        let from = self.units[unit].cell;
        let (Some(here), Some(there)) = (self.field.height(from), self.field.height(to)) else { return false };
        if !self.field.open(to) {
            return false;
        }
        let range = match ability.range {
            Range::Weapon => return self.reaches(unit, self.weapons(unit)[0], to),
            Range::Direction => 0,
            Range::Cells(range) => range,
        };
        if to == from && !ability.self_target || ability.vertical_range != 0 && (there - here).abs() > ability.vertical_range {
            return false;
        }
        let straight = match ability.aiming {
            Aiming::Everyone | Aiming::Line | Aiming::Rush => true,
            Aiming::AroundUser => ability.range == Range::Direction,
            Aiming::Cursor | Aiming::Breath => false,
        };
        (!straight || from.0 == to.0 || from.1 == to.1) && (range == 0 || distance(from, to) <= range)
    }

    /// Where a unit could stand, in this turn or with more time.
    fn spots(&self, unit: usize) -> BTreeMap<Cell, Spot> {
        let own = &self.units[unit];
        let mover = own.mover(&self.tables);
        let (reached, taken) = self.ways(unit, u32::MAX);
        let wades = |cell| self.field.wet(cell) && mover.class == "wade";
        let free = reached.iter().filter(|(cell, _)| self.field.can_stop(**cell, own.cell, &mover, &[&taken]));
        free.map(|(&cell, r)| (cell, Spot { steps: r.steps, now: r.steps <= mover.moves, wades: wades(cell) })).collect()
    }

    /// The first actions of an ability, the empty ones left out.
    fn actions_of(&self, ability: &Ability) -> Vec<String> {
        let effects = self.tables.effects.of(ability).into_iter().map(|e| e.action);
        effects.filter(|action| !action.is_empty() && action != "none").collect()
    }

    /// The chance that the computer expects (`08131D44`): that of the first effect that can do something.
    fn expected_chance(&self, user: usize, target: usize, ability: u16) -> i32 {
        let (from, own) = (&self.units[user], &self.units[target]);
        let item = self.item(self.weapons(user)[0]);
        let chance = if ability == FIGHT {
            rules::fight_chance(from, own, &self.tables, item, self.reaction_of(target))
        } else {
            self.tables.abilities.get(&ability).map_or(0, |a| self.ability_chance(&aim_of(user, target, ability, a, item)))
        };
        if chance != 0 && own.has(Status::mow_down) { 100 } else { chance }
    }

    /// `08131820`
    fn ability_chance(&self, aim: &Aim) -> i32 {
        let own = &self.units[aim.target];
        let bow = aim.item.is_some_and(|i| matches!(i.kind, Kind::Bow | Kind::Greatbow));
        let shoots = aim.ability.needs == Needs::Bow || aim.ability.needs == Needs::Weapon && bow;
        if shoots && !aim.ability.ignore_reaction && self.reaction_of(aim.target) == Some(Reaction::BlockArrows) {
            return 0;
        }
        let quarter = |actions: &[(&'static str, i32)]| {
            actions.iter().map(|a| self.status_chance(aim.user, aim.target, a.0)).sum::<i32>() >> 2
        };
        for effect in self.tables.effects.of(aim.ability) {
            let action = effect.action.as_str();
            let status = || self.status_chance(aim.user, aim.target, action);
            let harmless = match pool_of(action) {
                Pool::None | Pool::Gil | Pool::Experience | Pool::Swap => true,
                _ => ["revive", "revive_fully", "hurl"].contains(&action),
            };
            if !self.fits(&effect, aim) || own.unhurt && harmless {
                continue;
            }
            if !self.takes(aim.target, action)
                || action == "add_jp" && own.jp == 0
                || own.has(Status::astra) && TAKEN_BY_ASTRA.contains(&action)
            {
                return 0;
            }
            return match effect.chance.as_str() {
                "never" | "if_first_hit" | "if_second_hit" | "status_if_first_hit" | "status_if_second_hit" | "" => continue,
                "always" if action == "aim_vitals" => quarter(&VITALS),
                "always" if action == "acid" => quarter(&ACID),
                "status" | "status_any" => status(),
                "status_halved" if status() <= 99 => status() >> 1,
                _ => self.chance(&effect, aim),
            };
        }
        0
    }

    /// What an ability does on average, for a weapon (`08133E88`).
    fn expected_amount(&mut self, user: usize, target: usize, ability: u16, weapon: u16) -> i32 {
        let mut random = self.random;
        let (from, own, item) = (&self.units[user], &self.units[target], self.item(weapon));
        let amount = if ability == FIGHT {
            rules::fight_damage(from, own, &self.tables, item, &self.bonus, false, Blow::Average, &mut random)
        } else if let Some(a) = self.tables.abilities.get(&ability) {
            self.average(&mut aim_of(user, target, ability, a, item), &mut random).1
        } else {
            0
        };
        self.random = random;
        amount
    }

    /// Whether an ability can do anything to a target (`080C813C`).
    fn works_on(&self, user: usize, target: usize, ability: u16) -> bool {
        if ability == FIGHT {
            return user != target && !self.units[target].fallen();
        }
        let Some(a) = self.tables.abilities.get(&ability) else { return false };
        let aim = Aim { plain: true, ..aim_of(user, target, ability, a, self.item(self.weapons(user)[0])) };
        let works = |e: &Effect| self.fits(e, &aim) && self.chance(e, &aim) != 0;
        (user != target || a.self_target) && self.tables.effects.of(a).iter().any(works)
    }

    /// How good an ability is against a target, as if they looked the same way (`080C5BAC`).
    fn choice(&mut self, user: usize, target: usize, ability: u16) -> Option<Choice> {
        let seen = self.units[target].facing;
        let facing = std::mem::replace(&mut self.units[user].facing, seen);
        let found = self.weigh(user, target, ability);
        self.units[user].facing = facing;
        found
    }

    fn weigh(&mut self, user: usize, target: usize, ability: u16) -> Option<Choice> {
        let whole = self.expected_chance(user, target, ability);
        let weapon = self.weapons(user)[0];
        let average = self.expected_amount(user, target, ability, weapon);
        let own = &self.units[target];
        let mut choice = Choice { ability, priority: 0, score: 0, average: 0, actions: Vec::new(), bad: false };
        if ability == FIGHT {
            if user == target || own.fallen() {
                return None;
            }
            choice.priority = self.units[user].values(&self.tables).map_or(0, |job| job.priority);
            let chance = if whole == 0 { 1 } else { whole };
            let left = own.hp - average;
            // Healing more than is missing counts as harm in the original.
            let amount = if left < 0 { own.hp } else if left > own.max_hp { own.max_hp - own.hp } else { average };
            if amount == 0 {
                return None;
            }
            let (action, chance) = if amount > 0 { ("damage", chance) } else { ("restore_hp", -chance) };
            choice.actions.push(action.into());
            (choice.score, choice.average) = (amount + chance, average + chance);
            return Some(choice);
        }
        let a = self.tables.abilities.get(&ability)?.clone();
        if user == target && !a.self_target && ability != id::DRAW_WEAPON {
            return None;
        }
        choice.priority = a.priority;
        let mut harmful = false;
        let item = self.item(weapon).cloned();
        let mut aim = Aim { plain: true, ..aim_of(user, target, ability, &a, item.as_ref()) };
        for (place, effect) in self.tables.effects.of(&a).iter().enumerate() {
            if !self.fits(effect, &aim) {
                continue;
            }
            let mut chance = self.chance(effect, &aim);
            if chance <= 3 {
                chance = 1;
            }
            let mut random = self.random;
            let amount = self.amount(effect, &aim, &mut random);
            self.random = random;
            choice.average += amount;
            // The routines that choose what to steal answer their own numbers here.
            choice.average += match effect.amount.as_str() {
                "steal_armor" => 16,
                "steal_helmet" => 17,
                "steal_shield" => 28,
                "steal_weapon" => 38,
                _ => 0,
            };
            aim.hits[place] = true;
            let helps = helps(&effect.action);
            let (sign, action) = match (effect.pool(), amount.signum()) {
                (Pool::None | Pool::Experience | Pool::Swap, _) => {
                    harmful |= !helps;
                    (if helps { -1 } else { 1 }, effect.action.as_str())
                }
                (_, 0) => (if helps { -1 } else { 1 }, effect.action.as_str()),
                (Pool::Hp, sign) => (sign, if sign < 0 { "restore_hp" } else { "damage" }),
                (Pool::Mp, sign) => (sign, if sign < 0 { "restore_mp" } else { "damage_mp" }),
                (_, sign) => (sign, effect.action.as_str()),
            };
            let counted = if matches!(effect.pool(), Pool::None | Pool::Experience | Pool::Swap) { 0 } else { amount };
            choice.score += counted + sign * chance;
            choice.average += sign * chance;
            choice.actions.push(action.to_owned());
        }
        choice.bad = harmful && choice.score < 0;
        (!choice.actions.is_empty() && (whole != 0 || choice.score > 0)).then_some(choice)
    }
}

fn aim_of<'a>(user: usize, target: usize, id: u16, ability: &'a Ability, item: Option<&'a rules::Item>) -> Aim<'a> {
    Aim { user, target, id, ability, item, hits: [false; 3], struck: false, before: 0, coin: false, plain: false }
}

impl Mind<'_> {
    fn own(&self) -> &rules::Unit {
        &self.battle.units[self.unit]
    }

    fn cell_of(&self, unit: usize) -> Cell {
        self.battle.units[unit].cell
    }

    /// 0 to 100
    fn percent(&mut self) -> i32 {
        self.battle.random.next() % 101
    }

    fn ability(&self, id: u16) -> Option<&Ability> {
        self.battle.tables.abilities.get(&id)
    }

    /// Gathers who is there and what it could do to each (`080C574C`). Answers what its abilities are good for, the
    /// most common first.
    fn prepare(&mut self) -> Vec<usize> {
        let own = self.own();
        let (side, reveals) = (own.enemy, own.support == Some(Support::Reveal));
        let (confused, charmed) = (own.has(Status::confuse), own.has(Status::charm));
        let mut friends = side;
        if confused {
            friends = self.battle.random.next() % 2 != 0;
        }
        friends ^= charmed;
        let mut sides = [Vec::new(), Vec::new()];
        for other in self.battle.sides() {
            let unit = &self.battle.units[other];
            if other == self.unit || unit.gone || unit.enemy != side && unit.has(Status::conceal) && !reveals {
                continue;
            }
            sides[usize::from(unit.enemy != friends)].push(Other { unit: other, choices: Vec::new() });
        }
        self.present = sides.each_ref().map(|side| side.iter().map(|other: &Other| self.battle.units[other.unit].cell).collect());
        sides[0].push(Other { unit: self.unit, choices: Vec::new() });
        let abilities = self.abilities();
        let mut counts = [0; 8];
        for &ability in &abilities {
            let purpose = if ability == FIGHT {
                Some(1)
            } else {
                self.ability(ability).filter(|a| a.offensive).map(|a| {
                    let actions = self.battle.actions_of(a);
                    actions.iter().find_map(|action| purpose(action)).unwrap_or(if a.physical { 1 } else { 2 })
                })
            };
            if let Some(purpose) = purpose {
                counts[purpose] += 1;
            }
        }
        let mut order: Vec<usize> = (0..counts.len()).collect();
        exchange(&mut order, |&b, &a| counts[a] < counts[b]);
        for ability in abilities {
            for side in [1, 0] {
                for other in &mut sides[side] {
                    other.choices.extend(self.battle.choice(self.unit, other.unit, ability));
                }
            }
        }
        self.sides = sides;
        order.into_iter().take_while(|&purpose| counts[purpose] != 0).collect()
    }

    /// What it can do now, in a random order.
    fn abilities(&mut self) -> Vec<u16> {
        let own = self.own();
        let weak = own.max_hp > 0 && 100 * own.hp / own.max_hp <= 25;
        let mut all: Vec<u16> = Vec::new();
        for behavior in if weak { 1..=3 } else { 1..=2 }.rev() {
            for &id in own.abilities.iter().flatten() {
                let fits = self.ability(id).is_some_and(|a| a.behavior == behavior);
                let known = fits && !all.contains(&id) && self.ability(id).is_some_and(|a| !a.throw);
                // The menu lets a frog have its Maiden Kiss, the computer does not think of it.
                if known && self.battle.can_cast(self.unit, id) && !(own.has(Status::frog) && id == id::MAIDEN_KISS) {
                    all.push(id);
                }
            }
        }
        let mut kept = Vec::new();
        for id in all {
            let Some(a) = self.ability(id) else { continue };
            let priority = a.priority;
            // What only changes statuses is already left out here by its priority.
            let plain = self.battle.actions_of(a).iter().all(|action| pool_of(action) == Pool::None);
            if !plain || self.battle.random.happens(priority) {
                kept.push(id);
            }
        }
        let count = kept.len() as i32;
        for _ in 0..count {
            let (a, b) = (self.battle.random.next() % count, self.battle.random.next() % count);
            kept.swap(a as usize, b as usize);
        }
        let own = self.own();
        if !own.has(Status::disable) && !NEVER_FIGHT.contains(&own.base_job) {
            kept.push(FIGHT);
            let last = kept.len() - 1;
            let place = self.battle.random.next() as usize % kept.len();
            kept.swap(place, last);
        }
        kept
    }

    /// Whom to harm first: by something that the abilities are good for (`080C61D8`).
    fn sort_harm(&mut self, purposes: &[usize]) {
        let mut by = None;
        for (i, purpose) in purposes.iter().enumerate() {
            if i + 1 < purposes.len() && self.percent() <= 50 {
                continue;
            }
            by = Some(match purpose {
                1 if self.percent() > 50 => (By::Defense, true),
                2 if self.percent() > 50 => (By::Resistance, true),
                0..=2 => (By::Hp, true),
                3 => (By::Mp, false),
                4 => (By::Mp, true),
                5 => (By::Helped, false),
                6 => (By::Charge, false),
                _ => (By::Hp, false),
            });
            break;
        }
        let mut side = std::mem::take(&mut self.sides[1]);
        side.retain(|other| !other.choices.is_empty());
        let mut keys = Vec::new();
        for other in &mut side {
            let key = by.map(|by| self.key(other.unit, by.0));
            self.sort_harming(&mut other.choices);
            keys.extend(key.map(|key| (key, other.clone())));
            // The original goes on to the next case of its switch, and has everybody twice.
            if matches!(by, Some((By::Mp, _))) {
                keys.push((self.key(other.unit, By::Defense), other.clone()));
            }
        }
        self.sides[1] = in_order(keys, by.is_some_and(|by| by.1));
        self.settle(1);
    }

    /// Whom to help first: those in danger, and itself before them when it is one of them.
    fn sort_help(&mut self) {
        let mut side = std::mem::take(&mut self.sides[0]);
        side.retain(|other| !other.choices.is_empty());
        let mut keys = Vec::new();
        for other in &mut side {
            let key = self.key(other.unit, By::Danger);
            self.sort_helping(&mut other.choices);
            keys.push((key, other.clone()));
        }
        let mut side = in_order(keys, true);
        let own = self.own();
        if own.hp <= own.max_hp / 3 {
            if let Some(at) = side.iter().position(|other| other.unit == self.unit) {
                side.swap(0, at);
            }
        }
        self.sides[0] = side;
        self.settle(0);
    }

    fn key(&mut self, unit: usize, by: By) -> i32 {
        const HELPED: [Status; 9] = [
            Status::astra,
            Status::conceal,
            Status::defend,
            Status::boost,
            Status::hibernate,
            Status::cover,
            Status::haste,
            Status::expert_guard,
            Status::control,
        ];
        let own = &self.battle.units[unit];
        match by {
            By::Hp => own.hp,
            By::Defense => own.defense,
            By::Resistance => own.magic_resistance,
            By::Mp => own.mp,
            By::Helped => HELPED.into_iter().filter(|status| own.has(*status)).count() as i32,
            By::Charge => own.charge,
            By::Danger if own.hp <= own.max_hp / 3 => own.hp,
            By::Danger => self.battle.random.next() % 0x201 + 0x10000,
        }
    }

    fn sort_harming(&mut self, choices: &mut Vec<Choice>) {
        let last = |battle: &Battle, id: u16| battle.tables.abilities.get(&id).is_some_and(|a| a.behavior == 3);
        for i in 0..choices.len() {
            for j in i + 1..choices.len() {
                let (a, b) = (&choices[i], &choices[j]);
                if last(self.battle, a.ability) && b.ability != FIGHT && !last(self.battle, b.ability) {
                    break;
                }
                let keep = b.score < 0
                    || a.score > 0
                        && (a.priority < b.priority || a.priority == b.priority && self.battle.random.next() % 101 > 49);
                if !keep {
                    choices.swap(i, j);
                }
            }
        }
        if choices.len() > KEPT {
            let fight = choices.iter().position(|c| c.ability == FIGHT).filter(|&at| at >= KEPT);
            let fight = fight.map(|at| choices[at].clone());
            choices.truncate(KEPT);
            choices.extend(fight);
        }
    }

    fn sort_helping(&mut self, choices: &mut [Choice]) {
        let heals = |c: &Choice| c.score < 0 && c.actions.iter().any(|action| pool_of(action) == Pool::Hp);
        let revives = |c: &Choice| c.score < 0 && c.actions.iter().any(|a| a == "revive" || a == "revive_fully");
        for i in 0..choices.len() {
            for j in i + 1..choices.len() {
                let (a, b) = (&choices[i], &choices[j]);
                if b.score > 0 {
                    continue;
                }
                let keep = a.score < 0
                    && match (heals(a), heals(b)) {
                        (true, false) => true,
                        (false, false) => self.battle.random.next() % 101 > 49,
                        _ => false,
                    };
                if !keep && (revives(a) || heals(b)) {
                    choices.swap(i, j);
                }
            }
        }
    }

    /// The last choices are always considered: something has to happen.
    fn settle(&mut self, side: usize) {
        for other in &mut self.sides[side] {
            if other.choices[0].score > 0 {
                let turn = other.choices.iter().position(|c| c.score < 0);
                let before = turn.and_then(|turn| other.choices[..turn].iter().rposition(|c| c.score > 0));
                if let Some(at) = before {
                    other.choices[at].priority = 100;
                }
            }
            if let Some(last) = other.choices.last_mut() {
                last.priority = 100;
            }
        }
    }

    /// The first choice that it wants and for which there is a place, and a place for a later turn.
    #[allow(clippy::type_complexity)]
    fn choose(&mut self) -> (Option<(u16, Cell, Cell)>, Option<(Cell, Cell)>) {
        let mut later = None;
        for help in [true, false] {
            self.help = help;
            for i in 0..self.sides[usize::from(!help)].len() {
                let other = self.sides[usize::from(!help)][i].clone();
                for choice in &other.choices {
                    let wants = self.wants(other.unit, choice);
                    if !wants || if help { choice.score >= 0 } else { choice.score <= 0 } {
                        continue;
                    }
                    self.later = None;
                    if let Found::At { to, aim } = self.place(other.unit, choice.ability) {
                        return (Some((choice.ability, to, aim)), later);
                    }
                    later = later.or(self.later);
                }
            }
        }
        (None, later)
    }

    /// Whether it wants to use an ability on a target (`080C6B58`).
    fn wants(&mut self, target: usize, choice: &Choice) -> bool {
        let battle = &*self.battle;
        let (from, own) = (&battle.units[self.unit], &battle.units[target]);
        let ability = battle.tables.abilities.get(&choice.ability).filter(|_| choice.ability != FIGHT);
        let heal = choice.score < 0;
        let itself = target == self.unit;
        let reflects = ability.is_some_and(|a| a.reflectable) && own.has(Status::reflect) && !own.fallen();
        if choice.bad
            || ability.is_some_and(|a| a.behavior == 2) && own.hp < own.max_hp >> 1
            || itself && (own.has(Status::confuse) || own.has(Status::charm))
            || from.has(Status::confuse) && heal
            || reflects && heal
        {
            return false;
        }
        let mut priority = choice.priority;
        // It remembers against whom its blows went wrong, and then minds their reactions.
        if heal || !itself && from.missed.contains(&own.slot) {
            if !heal && choice.average <= 29 {
                return false;
            }
            let weapon = battle.weapons(self.unit)[0];
            let arrow = battle.shoots(self.unit, weapon) && !battle.units[self.unit].throws_snow(&battle.tables)
                && battle.item(weapon).is_some_and(|i| i.kind != Kind::Gun);
            let range = battle.weapon_range(self.unit, weapon);
            let reaction = battle.reaction_of(target).filter(|_| !ability.is_some_and(|a| a.ignore_reaction));
            let mut minds_reflect = true;
            match (reaction, ability) {
                (Some(Reaction::Catch), Some(a)) if a.throw => return false,
                (Some(Reaction::Reflex), None) => return false,
                (Some(Reaction::BlockArrows), None) if arrow => return false,
                (Some(Reaction::BlockArrows), Some(a)) if a.with_weapon() && arrow => return false,
                (Some(reaction @ (Reaction::Strikeback | Reaction::Counter | Reaction::Bonecrusher)), None) => {
                    if reaction == Reaction::Strikeback && range <= 1 || heal {
                        return false;
                    }
                    if range <= 2 {
                        priority >>= 1;
                    }
                }
                (Some(Reaction::ReturnFire), None) if arrow => return false,
                (Some(Reaction::ReturnMagic), Some(a)) if a.return_magic => {
                    if battle.cost(target, choice.ability) <= own.mp {
                        priority >>= 1;
                    }
                }
                (_, None) => minds_reflect = false,
                _ => {}
            }
            if minds_reflect && reflects {
                return false;
            }
        }
        if !self.battle.random.happens(priority) {
            return false;
        }
        for action in &choice.actions {
            match self.useful(target, action, choice) {
                Some(true) => return true,
                Some(false) => {}
                None => return false,
            }
        }
        false
    }

    /// Whether an action is worth it now. None when the whole ability is not.
    fn useful(&mut self, target: usize, action: &str, choice: &Choice) -> Option<bool> {
        use Status::*;
        let rule = self.battle.tables.action(action);
        let mut statuses = self.battle.units[target].statuses_for_rules();
        // It does not look whether somebody has fallen: raising them counts as giving HP.
        statuses.remove(knocked_out);
        statuses.remove(astra);
        if statuses.any(rule.stopped_by) {
            return Some(false);
        }
        const CHANCY: [&str; 47] = [
            "raise_all_stats", "pay_gil", "kill", "steal", "frog", "astra", "advice", "stop", "speed_down", "disable",
            "immobilize", "berserk", "regen", "reflect", "auto_life", "blind", "mow_down", "doom", "sleep", "petrify",
            "slow", "haste", "silence", "conceal", "poison", "attack_down", "boost", "addle", "defense_down",
            "defense_up", "magic_down", "resistance_down", "resistance_up", "protect", "shell", "cure_poison",
            "hastebreak", "confuse", "charm", "bad_breath", "lower_defenses", "expert_guard", "zombie",
            "munch", "destroy_weapon", "drop_weapon", "yellow_card",
        ];
        let most = if target == self.unit { 10 } else { 49 };
        if CHANCY.contains(&action) && self.percent() > most {
            return Some(false);
        }
        let battle = &*self.battle;
        let own = &battle.units[target];
        let lacks = |statuses: &[Status]| statuses.iter().any(|status| !own.has(*status));
        let named = |name: &str| rules::STATUSES.iter().find(|s| s.0 == name).map(|s| s.1);
        Some(match action {
            "reset_turn" => own.effective_speed(&battle.tables) != 0 && own.charge > 0x1f3,
            "quicken" => own.effective_speed(&battle.tables) != 0 && own.charge <= 0x2bb,
            "raise_all_stats" => lacks(&[attack_up, magic_up, defense_up, resistance_up]),
            "doom_archer" | "reduce_hp" | "damage" => choice.score > 0,
            "swap_hp_mp" | "change_element" | "push" | "revive_fully" | "steal_money" | "remove" | "revive" | "change_law" => true,
            "pay_gil" | "kill" | "steal" => true,
            "add_jp" => own.jp > 1,
            "damage_mp" => {
                let costs = |id: &u16| {
                    let ability = battle.tables.abilities.get(id);
                    ability.is_some_and(|a| (1..=3).contains(&a.behavior) && a.mp_cost != 0) && battle.can_cast(target, *id)
                };
                own.mp != 0 && own.abilities.iter().flatten().any(costs)
            }
            "restore_mp" => own.max_mp / 3 != 0 && own.mp <= own.max_mp / 3,
            "cure" | "dispel" | "soundwave" | "hibernate" | "cure_all" => own.statuses.any(rule.removes),
            "hastebreak" => if own.has(haste) { !own.has(stop) } else { !own.has(slow) },
            "aim_vitals" => lacks(&[disable, immobilize, blind, berserk]) || own.hp != 1,
            "acid" => lacks(&[disable, immobilize, slow, stop]),
            "restore_hp" => {
                if choice.score >= 0 || own.hp > own.max_hp / 3 {
                    return None;
                }
                true
            }
            "confuse" | "charm" => lacks(&[confuse, charm]),
            "bad_breath" => lacks(&[slow, blind, confuse, silence, frog, poison, sleep]),
            "lower_defenses" => lacks(&[defense_down, resistance_down]),
            "destroy_armor" => battle.wears(own, &TYPES[ARMORS]),
            "expert_guard" => !own.has(expert_guard) && own.hp <= own.max_hp / 3,
            "zombie" => !own.zombie(),
            "cure_zombie" => own.zombie(),
            "munch" | "destroy_weapon" | "drop_weapon" => !own.weapons(&battle.tables).is_empty(),
            "hurl" => own.hp > 1,
            "cover" | "reveal" | "capture" | "defend" | "control" => false,
            _ => match action.strip_prefix("cure_") {
                Some(cured) => named(cured).is_some_and(|status| own.has(status)),
                None => named(action).is_some_and(|status| !own.has(status)),
            },
        })
    }

    /// A place from which an ability reaches a target, and where to aim it (`080C3A68`).
    fn place(&mut self, target: usize, ability: u16) -> Found {
        let weapon = self.battle.weapons(self.unit)[0];
        let known = self.ability(ability).filter(|_| ability != FIGHT);
        let straight = known.is_some_and(|a| {
            matches!(a.aiming, Aiming::Breath | Aiming::Line | Aiming::Rush) || a.range == Range::Direction
        });
        if known.is_none_or(|a| a.range == Range::Weapon) {
            if self.battle.shoots(self.unit, weapon) { self.shot(target, ability, weapon) } else { self.side(target, ability) }
        } else if straight {
            self.side(target, ability)
        } else if target == self.unit {
            self.around(ability)
        } else {
            self.area(target, ability)
        }
    }

    fn choice_for(&self, unit: usize, ability: u16) -> Option<&Choice> {
        let other = self.sides.iter().flatten().find(|other| other.unit == unit)?;
        other.choices.iter().find(|c| c.ability == ability)
    }

    /// Whether the ability does to the target what is wanted (`080C1834`).
    fn suits(&self, target: usize, ability: u16) -> bool {
        let itself = target == self.unit && !self.ability(ability).is_some_and(|a| a.self_target);
        let sign = |c: &Choice| if self.help { c.score <= 0 } else { c.score >= 0 };
        !itself && self.choice_for(target, ability).is_some_and(sign)
    }

    /// Whether it can stand in a cell for an ability in this turn (`080C190C`). Remembers the nearest of the others.
    fn stands(&mut self, cell: Cell, aim: Cell) -> bool {
        let Some(&spot) = self.spots.get(&cell) else { return self.stuck && cell == self.cell_of(self.unit) };
        if spot.wades {
            return false;
        }
        if self.stuck {
            return cell == self.cell_of(self.unit);
        }
        if !spot.now {
            let nearer = |later: (Cell, Cell)| self.spots.get(&later.0).is_none_or(|s| spot.steps < s.steps);
            if self.later.is_none_or(nearer) {
                self.later = Some((cell, aim));
            }
        }
        spot.now
    }

    /// How good a cell is to stand on: near its friends to help, near the others to harm (`080C1C50`).
    fn company(&self, cell: Cell) -> i32 {
        let near = |side: usize| -> i32 {
            let others = self.sides[side].iter().filter(|other| other.unit != self.unit);
            others.map(|other| 32 - distance(self.cell_of(other.unit), cell)).sum()
        };
        near(0) - near(1)
    }

    /// Amount and chance of an ability with every weapon (`080C1764`).
    fn worth(&mut self, target: usize, ability: u16) -> i32 {
        if !self.battle.works_on(self.unit, target, ability) {
            return 0;
        }
        let chance = self.battle.expected_chance(self.unit, target, ability);
        let mut weapons = self.battle.weapons(self.unit);
        if ability == FIGHT {
            weapons.truncate(1);
        }
        let amount: i32 = weapons.into_iter().map(|w| self.battle.expected_amount(self.unit, target, ability, w)).sum();
        if amount < 0 { amount - chance } else { amount + chance }
    }

    /// How many of the units in these cells are the right ones for an ability (`080C1D2C`, `080C1E8C`). None when it
    /// would harm friends or help the others.
    fn count(&mut self, ability: u16, cells: &[Cell], forgives: bool) -> Option<i32> {
        let mut count = 0;
        for (place, side) in [usize::from(!self.help), usize::from(self.help)].into_iter().enumerate() {
            for &cell in cells {
                let there = self.sides[side].iter().find(|other| self.cell_of(other.unit) == cell);
                let Some(there) = there.filter(|other| other.unit != self.unit) else { continue };
                let (other, choice) = (there.unit, there.choices.iter().find(|c| c.ability == ability));
                let (score, bad) = choice.map_or((-1, false), |c| (c.score, c.bad));
                if score == 0 {
                    continue;
                }
                let mut value = self.worth(other, ability).abs();
                if score < 0 {
                    value *= -100;
                }
                if bad && forgives {
                    continue;
                }
                if self.help != (place == 1) {
                    value = -value;
                }
                if value < 0 {
                    return None;
                }
                count += 1;
            }
        }
        Some(count)
    }

    /// Runs something as if the unit stood somewhere else.
    fn from<T>(&mut self, cell: Cell, run: impl FnOnce(&mut Battle, usize) -> T) -> T {
        let own = std::mem::replace(&mut self.battle.units[self.unit].cell, cell);
        let found = run(self.battle, self.unit);
        self.battle.units[self.unit].cell = own;
        found
    }

    /// The cells of a shape (`080B82A4`).
    fn cells(&self, shape: Shape, from: Cell, size: i32, facing: u8) -> Vec<Cell> {
        let line = |turn: u8| {
            let (x, y) = FACINGS[usize::from(facing + turn) % 4];
            (1..=size).map(move |far| (from.0 + far * x, from.1 + far * y))
        };
        match shape {
            Shape::Rings => self.battle.rings(from, size).collect(),
            Shape::Line => line(0).collect(),
            Shape::BothWays => [0, 2].into_iter().flat_map(line).collect(),
            Shape::Cross => [0, 1, 3, 2].into_iter().flat_map(line).collect(),
            Shape::Breath => {
                let (x, y) = FACINGS[usize::from(facing) % 4];
                let rows = if size == 4 { 2 } else { size };
                let row = |row: i32| {
                    (-row..=row).map(move |i| (from.0 + (row + 1) * x + i * y, from.1 + (row + 1) * y + i * x))
                };
                (0..rows).flat_map(row).collect()
            }
        }
    }

    /// The cells that an ability can be aimed at from a cell.
    fn aimable(&mut self, ability: u16, from: Cell, facing: u8) -> Vec<Cell> {
        let weapon = self.battle.weapons(self.unit)[0];
        let (shoots, range) = (self.battle.shoots(self.unit, weapon), self.battle.weapon_range(self.unit, weapon));
        let known = self.ability(ability).filter(|_| ability != FIGHT);
        let by_weapon = known.is_none_or(|a| a.range == Range::Weapon);
        let shape = match known {
            _ if self.own().throws_snow(&self.battle.tables) => Shape::Rings,
            _ if by_weapon => if shoots { Shape::Rings } else { Shape::Cross },
            Some(a) => match a.aiming {
                Aiming::Everyone => Shape::Cross,
                Aiming::AroundUser if a.range == Range::Direction => Shape::Cross,
                Aiming::AroundUser | Aiming::Cursor => Shape::Rings,
                Aiming::Breath => Shape::Breath,
                Aiming::Line => Shape::Line,
                Aiming::Rush => Shape::BothWays,
            },
            None => Shape::Cross,
        };
        let size = match known {
            _ if self.own().throws_snow(&self.battle.tables) || by_weapon => range,
            Some(a) => match a.range {
                Range::Direction => a.area,
                Range::Cells(0) => match a.area {
                    4 | 5 => 1,
                    12 | 13 => 2,
                    WHOLE_LINE => WHOLE_LINE,
                    _ => 0,
                },
                Range::Cells(range) => range,
                Range::Weapon => range,
            },
            None => range,
        };
        if shape == Shape::Breath {
            return self.covered(ability, from, from, facing);
        }
        let cells = self.cells(shape, from, size, facing);
        self.from(from, |battle, unit| {
            let reaches = |&cell: &Cell| {
                if ability == FIGHT {
                    cell != from && battle.field.open(cell) && battle.reaches(unit, weapon, cell)
                } else {
                    battle.extends_to(unit, ability, cell)
                }
            };
            cells.into_iter().filter(reaches).collect()
        })
    }

    /// The cells that an ability covers from a cell when it is aimed at another.
    fn covered(&mut self, ability: u16, from: Cell, aim: Cell, facing: u8) -> Vec<Cell> {
        let weapon = self.battle.weapons(self.unit)[0];
        let shoots = self.battle.shoots(self.unit, weapon);
        let known = self.ability(ability).filter(|_| ability != FIGHT);
        let (shape, size, rise) = match known {
            _ if self.own().throws_snow(&self.battle.tables) => return vec![aim],
            None if shoots => return vec![aim],
            None => (Shape::Line, self.battle.weapon_range(self.unit, weapon), None),
            Some(a) if a.range == Range::Weapon => return vec![aim],
            Some(a) => {
                let shape = match a.aiming {
                    Aiming::Everyone => Shape::Cross,
                    Aiming::AroundUser | Aiming::Cursor => Shape::Rings,
                    Aiming::Breath => Shape::Breath,
                    Aiming::Line => Shape::Line,
                    Aiming::Rush => Shape::BothWays,
                };
                (shape, a.area, Some(a.vertical_area))
            }
        };
        let mut origin = from;
        let cells = if shape == Shape::Rings {
            origin = aim;
            let steps = match size {
                4 | 5 => 1,
                12 | 13 => 2,
                _ => return vec![aim],
            };
            // An even number of cells leaves the middle out.
            self.cells(shape, aim, steps, facing).split_off(usize::from(size % 2 == 0))
        } else {
            self.cells(shape, from, size, facing)
        };
        self.from(origin, |battle, unit| {
            let Some(height) = battle.field.height(origin) else { return Vec::new() };
            let there = |&cell: &Cell| {
                let level = |h: i32| rise.is_none_or(|rise| rise == 0 || (h - height).abs() <= rise);
                battle.field.open(cell)
                    && battle.field.height(cell).is_some_and(level)
                    && (rise.is_some() || battle.reaches(unit, weapon, cell))
            };
            cells.into_iter().filter(there).collect()
        })
    }

    /// An ability that reaches an area around the cell it is aimed at (`080C27C0`).
    fn area(&mut self, target: usize, ability: u16) -> Found {
        let there = self.cell_of(target);
        let around = self.covered(ability, there, there, 0);
        if around.is_empty() {
            return self.anywhere();
        }
        let mut spots: Vec<(Cell, i32)> = Vec::new();
        for &cell in &around {
            let cells = self.covered(ability, cell, cell, 0);
            spots.extend(self.count(ability, &cells, false).filter(|&count| count > 0).map(|count| (cell, count)));
        }
        exchange(&mut spots, |b, a| a.1 < b.1);
        if !around.contains(&there) {
            let found = spots.into_iter().find(|&(cell, _)| self.stands(cell, cell));
            return found.map_or(Found::Nothing, |(cell, _)| Found::At { to: cell, aim: cell });
        }
        let friendly = self.ability(ability).is_some_and(|a| a.self_target)
            && self.choice_for(self.unit, ability).is_none_or(|c| !c.bad && c.score <= 0);
        for (spot, _) in spots {
            let mut from = self.aimable(ability, spot, 0);
            farthest_first(&mut from, spot);
            let covered = self.covered(ability, spot, spot, 0);
            let (mut best, mut farthest, mut found) = (i32::MIN, 0, Found::Nothing);
            for cell in from {
                let (company, far) = (self.company(cell), distance(cell, spot));
                if !self.help && far <= farthest
                    || company <= best
                    || !self.spots.contains_key(&cell)
                    || covered.contains(&cell) && !friendly
                    || !self.stands(cell, spot)
                {
                    continue;
                }
                (best, farthest, found) = (company, far, Found::At { to: cell, aim: spot });
            }
            if found != Found::Nothing {
                return found;
            }
        }
        Found::Nothing
    }

    /// An ability that does not need a place: it looks for the best company.
    fn anywhere(&mut self) -> Found {
        let (mut best, mut found) = (i32::MIN, Found::Nothing);
        for cell in raster() {
            if self.stands(cell, cell) && self.company(cell) > best {
                (best, found) = (self.company(cell), Found::At { to: cell, aim: cell });
            }
        }
        found
    }

    /// Cells where it can stand at the end of this move and react, row by row.
    fn standing(&self) -> Vec<Cell> {
        let own = self.cell_of(self.unit);
        let fits = |cell: &Cell| {
            self.spots.get(cell).is_some_and(|s| s.now && !s.wades) && (!self.stuck || *cell == own)
        };
        raster().filter(fits).collect()
    }

    /// An ability for itself, which may reach others too (`080C2360`).
    fn around(&mut self, ability: u16) -> Found {
        if !self.suits(self.unit, ability) {
            return Found::Nothing;
        }
        let standing = self.standing();
        let (mut best, mut most, mut found) = (i32::MIN, -1, Found::Nothing);
        for &cell in &standing {
            let company = self.company(cell);
            if company <= best {
                continue;
            }
            if let Some((count, aim)) = self.most(ability, cell).filter(|m| m.0 > most) {
                (best, most, found) = (company, count, Found::At { to: cell, aim });
            }
        }
        if found != Found::Nothing {
            return found;
        }
        for cell in standing {
            let company = self.company(cell);
            let covered = self.covered(ability, cell, cell, 0);
            if self.count(ability, &covered, false).is_some() && company > best {
                (best, found) = (company, Found::At { to: cell, aim: cell });
            }
        }
        found
    }

    /// The aim that reaches most of the right units and the unit itself, from a cell (`080C2178`).
    fn most(&mut self, ability: u16, from: Cell) -> Option<(i32, Cell)> {
        let covered = self.covered(ability, from, from, 0);
        self.count(ability, &covered, false)?;
        let aimable = self.aimable(ability, from, 0);
        let (mut most, mut aim) = (0, from);
        for _ in 0..2 {
            for &cell in &covered {
                let cells = self.covered(ability, cell, cell, 0);
                let count = self.count(ability, &cells, false).unwrap_or(-1);
                if count > 0 && count >= most && aimable.contains(&cell) {
                    (most, aim) = (count, cell);
                }
            }
        }
        Some((most, aim))
    }

    /// A bow, a gun or a snowball, from as far away as possible (`080C305C`).
    fn shot(&mut self, target: usize, ability: u16, weapon: u16) -> Found {
        if !self.suits(target, ability) {
            return Found::Nothing;
        }
        let (own, there) = (self.cell_of(self.unit), self.cell_of(target));
        let mut cells = self.aimable(ability, there, 0);
        farthest_first(&mut cells, there);
        let (mut farthest, mut found) = (0, Found::Nothing);
        let straight = self.own().throws_snow(&self.battle.tables) || self.battle.item(weapon).is_some_and(|i| i.kind == Kind::Gun);
        for cell in cells {
            // The original is content with the same row or column when the unit cannot walk.
            if self.stuck && cell.0 != own.0 && cell.1 != own.1 {
                continue;
            }
            let Some(&spot) = self.spots.get(&cell).filter(|s| !s.wades) else { continue };
            let far = distance(cell, there);
            if self.later.map_or(0, |later| distance(later.0, there)) < far {
                self.later = Some((cell, there));
            }
            if !spot.now || far <= farthest {
                continue;
            }
            let hit = self.from(cell, |battle, unit| {
                if straight {
                    battle.bullet_hits(unit, there)
                } else {
                    // The original stops as soon as the lower way is known, and never looks at the higher one.
                    battle.arrow_ways(unit, weapon, there, false).first().copied().flatten()
                }
            });
            if hit == Some(target) {
                (farthest, found) = (far, Found::At { to: cell, aim: there });
            }
        }
        found
    }

    /// A blow or a ray to one of the four sides, from behind if possible (`080C3648`).
    fn side(&mut self, target: usize, ability: u16) -> Found {
        if !self.suits(target, ability) || !self.battle.works_on(self.unit, target, ability) {
            return Found::Nothing;
        }
        let (own, there, looks) = (self.cell_of(self.unit), self.cell_of(target), self.battle.units[target].facing);
        let by_weapon = ability == FIGHT || self.ability(ability).is_some_and(|a| a.range == Range::Weapon);
        let (mut known, mut place) = ((-1, i32::MIN), (-1, i32::MIN));
        let mut found = Found::Nothing;
        for turn in [0, 3, 1, 2] {
            let facing = (looks + turn) % 4;
            for cell in self.covered(if by_weapon { FIGHT } else { ability }, there, there, (facing + 2) % 4) {
                let covered = self.covered(ability, cell, there, facing);
                if !covered.contains(&there)
                    || self.spots.get(&cell).is_some_and(|s| s.wades)
                    || self.stuck && cell != own
                {
                    continue;
                }
                let Some(count) = self.count(ability, &covered, true).filter(|&count| count > 0) else { continue };
                if !self.aimable(ability, cell, facing).contains(&there) {
                    continue;
                }
                let value = (count, self.company(cell));
                if count >= known.0 {
                    if value > known {
                        let before = self.later.take();
                        if !self.stands(cell, there) {
                            if self.later.is_some() {
                                known = value;
                            } else {
                                self.later = before;
                            }
                            continue;
                        }
                        // The original forgets the older place here.
                    }
                    known = value;
                }
                if self.spots.get(&cell).is_some_and(|s| s.now) && value >= place {
                    (place, found) = (value, Found::At { to: cell, aim: there });
                }
            }
            if by_weapon && found != Found::Nothing {
                break;
            }
        }
        found
    }

    /// Where a unit looks at the end: to the nearest of the others (`080C2288`).
    fn face(&mut self, from: Cell) -> u8 {
        let mut facing = (self.battle.random.next() % 4) as u8;
        let mut nearest = i32::MAX;
        for other in &self.sides[1] {
            let own = &self.battle.units[other.unit];
            let far = distance(own.cell, from);
            if other.unit != self.unit && !own.fallen() && !own.has(Status::petrify) && far < nearest {
                (nearest, facing) = (far, towards(from, own.cell));
            }
        }
        facing
    }

    /// Where it goes when there is nobody to reach: to its friends, behind them seen from the others (`080C8984`).
    fn approach(&mut self) -> Cell {
        let own = self.cell_of(self.unit);
        let middle = |cells: &[Cell]| {
            let count = cells.len() as i32;
            let sum = cells.iter().fold((0, 0), |sum, cell| (sum.0 + cell.0, sum.1 + cell.1));
            (count > 0).then(|| (sum.0 / count, sum.1 / count))
        };
        let Some(others) = middle(&self.present[1]) else { return own };
        // The original reads memory that nobody wrote when it is alone.
        let friends = middle(&self.present[0]).unwrap_or(own);
        let mut best = (0x800, 0);
        let mut cells = Vec::new();
        for cell in raster().filter(|cell| self.spots.get(cell).is_some_and(|s| s.now)) {
            let (near, far) = (distance(cell, friends), distance(cell, others));
            if near > best.0 || near == best.0 && far < best.1 {
                continue;
            }
            if near < best.0 {
                cells.clear();
            }
            best = (near, far);
            cells.push(cell);
        }
        if cells.is_empty() {
            return own;
        }
        cells[self.battle.random.next() as usize % cells.len()]
    }

    /// The last cell on the way to a place where it can end this move.
    fn towards(&self, to: Cell) -> Cell {
        let (reached, _) = self.battle.ways(self.unit, u32::MAX);
        let ends = |cell: &Cell| self.spots.get(cell).is_some_and(|s| s.now);
        Field::way(&reached, to).into_iter().rfind(ends).unwrap_or(self.cell_of(self.unit))
    }
}

/// The units by their keys. Equal ones stay as they are when the keys rise, and turn around otherwise.
fn in_order(mut all: Vec<(i32, Other)>, rising: bool) -> Vec<Other> {
    all.sort_by_key(|one| one.0);
    if !rising {
        all.reverse();
    }
    all.into_iter().map(|one| one.1).collect()
}
