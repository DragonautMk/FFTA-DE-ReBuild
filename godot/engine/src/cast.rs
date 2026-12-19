//! Carries out abilities: whom they reach, what they do to each target and the reactions that follow.
//!
//! The order of the steps and of the random numbers is that of the original EUR game (`080AB940` and what it calls);
//! `docs/battle_rules.md` describes it and `tools/compare_ability.py` compares it with the original.

use crate::ability::{id, wanted, Ability, Aim, Aiming, Effect, Needs, Pool, Range, ARMORS};
use crate::battle::{Battle, Event, Fight, Outcome, Reason};
use crate::field::Cell;
use crate::rules::{self, towards, Item, Kind, Random, Reaction, Status, Statuses, Support, FACINGS, TYPES};
use crate::stock;
use serde::Serialize;

/// Most gil that the clan can hold.
const MOST_GIL: i32 = 99_999_999;

/// Why an ability is carried out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Command,
    /// Sent back by Return Magic.
    ReturnMagic,
    /// Sent back by Reflect.
    Reflected,
}

/// What to expect of an ability against one target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CastForecast {
    pub target: usize,
    pub chance: i32,
    pub pool: Pool,
    /// Negative when it gives.
    pub amount: i32,
}

/// What an ability did to one target.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Affected {
    pub unit: usize,
    pub target: usize,
    pub ability: u16,
    pub cause: Cause,
    pub outcome: Outcome,
    /// Lost, or won when negative.
    pub hp: i32,
    pub mp: i32,
    pub jp: i32,
    pub gil: i32,
    pub experience: i32,
    pub pushed: Option<Cell>,
    pub fall: i32,
    /// HP that a weapon takes from the target for the attacker.
    pub drained: i32,
    /// Statuses that the target has now and had not, and the other way round.
    pub given: Vec<&'static str>,
    pub ended: Vec<&'static str>,
    /// Items that the target does not wear any longer, stolen or destroyed.
    pub lost: Vec<u16>,
    /// It left the battle.
    pub left: bool,
}

/// One ability on its way, for the routines that need the same things of it.
struct Run<'a> {
    unit: usize,
    id: u16,
    ability: &'a Ability,
    effects: [Effect; 3],
    item: Option<Item>,
    item_id: u16,
    to: Cell,
    cause: Cause,
    coin: bool,
}

impl Run<'_> {
    fn aim(&self, target: usize) -> Aim<'_> {
        Aim {
            user: self.unit,
            target,
            id: self.id,
            ability: self.ability,
            item: self.item.as_ref(),
            hits: [false; 3],
            struck: false,
            before: 0,
            coin: self.coin,
            plain: false,
        }
    }
}

/// One target, as the reactions need it.
#[derive(Clone, Copy, Debug)]
struct Landed {
    target: usize,
    /// The user, who is not in the area but gets an effect of its own.
    added: bool,
    /// Waits until the ability comes back from somebody with Reflect.
    waits: bool,
    reflected: bool,
    hit: bool,
    /// Hit by the blow that it waited for. Only Absorb MP looks at it.
    late: bool,
    hp: i32,
}

struct Answer {
    unit: usize,
    reaction: Reaction,
    at: Cell,
}

/// The status that an action of the same name gives, and for how many turns.
fn gives(action: &str) -> Option<(Status, u8)> {
    let status = rules::STATUSES.iter().find(|(name, _)| *name == action)?.1;
    let turns = match status {
        Status::stop => 2,
        Status::disable | Status::immobilize | Status::confuse | Status::doom | Status::sleep | Status::silence => 3,
        Status::charm | Status::protect | Status::shell | Status::addle | Status::haste | Status::slow => 3,
        _ => 0,
    };
    Some((status, turns))
}

/// The actions that Astra takes upon itself.
pub(crate) const TAKEN_BY_ASTRA: [&str; 22] = [
    "frog", "stop", "disable", "immobilize", "berserk", "hastebreak", "aim_vitals", "acid", "blind", "confuse", "doom",
    "bad_breath", "sleep", "petrify", "kill", "slow", "silence", "poison", "zombie", "addle", "charm", "bind",
];

/// What Aim: Vitals and Acid pick from, with the weight of each in 100.
pub(crate) const VITALS: [(&str, i32); 4] = [("berserk", 10), ("disable", 25), ("blind", 35), ("immobilize", 25)];
pub(crate) const ACID: [(&str, i32); 4] = [("stop", 15), ("disable", 25), ("slow", 35), ("immobilize", 25)];
const BAD_BREATH: [&str; 7] = ["slow", "blind", "confuse", "silence", "frog", "poison", "sleep"];

fn pick(of: &[(&'static str, i32)], random: &mut Random) -> Option<&'static str> {
    let mut left = random.next() % 101;
    for &(action, weight) in of {
        left -= weight;
        if left <= 0 {
            return Some(action);
        }
    }
    None
}

impl Battle {
    /// MP that an ability takes from a unit.
    pub fn cost(&self, unit: usize, id: u16) -> i32 {
        let cost = self.tables.abilities.get(&id).map_or(0, |a| a.mp_cost);
        match self.units[unit].support {
            Some(Support::TurboMp) => cost * 2,
            Some(Support::HalfMp) => (cost + 1) / 2,
            _ => cost,
        }
    }

    /// Whether a unit can do an ability now (`08137A90`): its MP, its statuses, its weapon and what the clan owns let it.
    pub fn can_cast(&self, unit: usize, id: u16) -> bool {
        use Status::*;
        let own = &self.units[unit];
        let Some(ability) = self.tables.abilities.get(&id).filter(|_| own.mp >= self.cost(unit, id)) else { return false };
        let weapon = || self.item(self.weapons(unit)[0]).map(|i| i.kind);
        !own.fallen()
            && ![disable, addle, berserk].into_iter().any(|status| own.has(status))
            && (!own.has(frog) || id == id::HIBERNATE || id == id::MAIDEN_KISS)
            && (!own.has(silence) || ability.ignore_silence)
            && (!own.has(confuse) || ability.ignore_confusion)
            && match ability.needs {
                Needs::Spear => weapon() == Some(Kind::Spear),
                Needs::Bow => matches!(weapon(), Some(Kind::Bow | Kind::Greatbow)),
                Needs::Weapon | Needs::Nothing => true,
            }
            // Only the clan's own units use up its items: the others always have them.
            && (!own.in_clan() || stock::used_by(id).is_none_or(|item| self.stock.free(item) > 0))
            && (!ability.throw || own.in_clan() && !self.missiles().is_empty())
            // What somebody may draw is not in the exported data.
            && id != id::DRAW_WEAPON
            && self.tables.effects.of(ability).iter().all(Effect::known)
    }

    /// The weapons of the clan that a unit can throw now, those that are worn by nobody (`08028918`).
    pub fn missiles(&self) -> Vec<u16> {
        let free = self.stock.0.keys().copied().filter(|&item| self.stock.free(item) > 0);
        free.filter(|&item| self.item(item).is_some_and(|i| i.weapon)).collect()
    }

    /// The cells that a unit can aim an ability at.
    pub fn cast_cells(&self, unit: usize, id: u16) -> Vec<Cell> {
        self.field.cells().filter(|&cell| self.casts_at(unit, id, cell)).collect()
    }

    /// Whom an ability aimed at a cell reaches, with the chance of its first effect for each and what it does on
    /// average. A toss that is not made yet counts for both sides. `item` is what it throws.
    pub fn cast_forecast(&self, unit: usize, id: u16, item: u16, to: Cell) -> Vec<CastForecast> {
        let Some(ability) = self.tables.abilities.get(&id) else { return Vec::new() };
        let mut all: Vec<CastForecast> = Vec::new();
        let item = if ability.throw { item } else { self.weapons(unit)[0] };
        for coin in [false, true] {
            let run = self.run(unit, id, ability, item, to, Cause::Command, coin);
            let targets =
                if id == id::ROULETTE { self.standing() } else { self.chosen(&run, &mut self.random.clone()) };
            for (target, _) in targets {
                let aim = run.aim(target);
                let Some(effect) = run.effects.iter().find(|e| self.fits(e, &aim)) else { continue };
                if all.iter().any(|known| known.target == target) {
                    continue;
                }
                let (pool, amount) = self.average(&mut run.aim(target), &mut self.random.clone());
                all.push(CastForecast { target, chance: self.chance(effect, &aim), pool, amount });
            }
        }
        all
    }

    fn standing(&self) -> Vec<(usize, bool)> {
        self.sides().into_iter().filter(|&i| !self.units[i].gone && !self.units[i].fallen()).map(|i| (i, false)).collect()
    }

    /// Whether an ability reaches a cell from where the unit stands (`080A372C`).
    pub fn casts_at(&self, unit: usize, id: u16, to: Cell) -> bool {
        let Some(ability) = self.tables.abilities.get(&id) else { return false };
        let from = self.units[unit].cell;
        let (Some(here), Some(there)) = (self.field.height(from), self.field.height(to)) else { return false };
        if matches!(ability.aiming, Aiming::Everyone | Aiming::AroundUser) {
            return to == from;
        }
        let (dx, dy) = ((to.0 - from.0).abs(), (to.1 - from.1).abs());
        if to == from {
            return ability.self_target;
        }
        if !self.field.open(to) {
            return false;
        }
        if ability.range == Range::Weapon {
            return self.reaches(unit, self.weapons(unit)[0], to);
        }
        if ability.vertical_range != 0 && (there - here).abs() > ability.vertical_range {
            return false;
        }
        match (ability.aiming, ability.range) {
            (Aiming::Breath | Aiming::Line | Aiming::Rush, _) | (_, Range::Direction) => dx + dy == 1,
            (_, Range::Cells(0)) => true,
            (_, Range::Cells(range)) => dx + dy <= range,
            (_, Range::Weapon) => false,
        }
    }

    /// The cells that an ability covers when it is aimed at one (`080A7118`).
    pub fn area(&self, unit: usize, id: u16, to: Cell) -> Vec<Cell> {
        let Some(ability) = self.tables.abilities.get(&id) else { return Vec::new() };
        let from = self.units[unit].cell;
        let way = if from == to { self.units[unit].facing } else { towards(from, to) };
        let (x, y) = FACINGS[way as usize & 3];
        let ahead = |far: i32, way: i32| (from.0 + far * way * x, from.1 + far * way * y);
        let (middle, cells) = match ability.aiming {
            Aiming::Everyone => return Vec::new(),
            Aiming::Cursor | Aiming::AroundUser => {
                let single = ability.throw || ability.range == Range::Weapon || self.units[unit].throws_snow(&self.tables);
                let steps = match ability.area {
                    _ if single => return vec![to],
                    4 | 5 => 1,
                    12 | 13 => 2,
                    _ => return vec![to],
                };
                // An even number of cells leaves the middle out.
                (to, self.rings(to, steps).skip(usize::from(ability.area % 2 == 0)).collect())
            }
            Aiming::Breath => {
                let rows = (0..2).flat_map(|row| {
                    let start = ahead(row + 1, 1);
                    (-row..=row).map(move |i| (start.0 + i * y, start.1 + i * x))
                });
                (from, rows.collect())
            }
            Aiming::Line => (from, (1..=ability.area).map(|far| ahead(far, 1)).collect()),
            Aiming::Rush => {
                let cells = (1..=ability.area).map(|far| ahead(far, 1)).chain((1..=ability.area).map(|far| ahead(far, -1)));
                (from, cells.collect::<Vec<_>>())
            }
        };
        let height = self.field.height(middle).unwrap_or(0);
        let level = |h: i32| ability.vertical_area == 0 || (h - height).abs() <= ability.vertical_area;
        cells.into_iter().filter(|&c| self.field.open(c) && self.field.height(c).is_some_and(level)).collect()
    }

    /// Whom an ability reaches, each with whether only its user was added to them.
    fn chosen(&self, run: &Run, random: &mut Random) -> Vec<(usize, bool)> {
        let mut found: Vec<usize>;
        let mut filter = run.cause != Cause::Reflected;
        if run.ability.aiming == Aiming::Everyone {
            found = self.sides().into_iter().filter(|&i| !self.units[i].gone).collect();
            if run.id == id::ROULETTE {
                found.retain(|&i| !self.units[i].fallen());
                let one = random.next() as usize % found.len().max(1);
                return found.get(one).map(|&i| (i, false)).into_iter().collect();
            }
        } else {
            let cells = self.area(run.unit, run.id, run.to);
            filter &= cells.len() != 1;
            let there = |cell: Cell| self.units.iter().position(|u| u.cell == cell && !u.neutral && !u.gone);
            found = cells.into_iter().filter_map(there).collect();
        }
        let mut all: Vec<(usize, bool)> = found.into_iter().map(|i| (i, false)).collect();
        if all.iter().all(|t| t.0 != run.unit) {
            for (place, effect) in run.effects.iter().enumerate() {
                if effect.target == "user" && (place == 0 || !all.is_empty()) {
                    all.push((run.unit, true));
                    break;
                }
            }
        }
        if filter {
            all.extend(self.units.iter().position(|u| u.neutral && !u.gone).map(|judge| (judge, false)));
            all.retain(|&(target, _)| run.effects.iter().any(|effect| self.fits(effect, &run.aim(target))));
        }
        if run.cause != Cause::Command && ![id::DRAIN, id::DRAIN_TOUCH].contains(&run.id) {
            all.truncate(1);
        }
        all
    }

    /// Carries out an ability, at a cell that `casts_at` allows. `item` is what it throws or draws. Nothing happens
    /// without enough MP.
    pub fn cast(&mut self, unit: usize, id: u16, item: u16, to: Cell) -> Vec<Event> {
        if id == id::DOUBLESHOT {
            return self.doubleshot(unit, to);
        }
        self.drawn.clear();
        let given = id;
        let id = match id {
            _ if id == id::FRIEND.0 => id::FRIEND.1 + (self.random.next() % 8) as u16,
            _ if id == id::DESCENT.0 => id::DESCENT.1 + (self.random.next() % 5) as u16,
            id => id,
        };
        let coin = self.random.next() % 101 > 49;
        let mut fight = Fight::new(unit);
        fight.covers = false;
        let cost = self.cost(unit, given);
        let Some(ability) = self.tables.abilities.get(&id).cloned().filter(|_| self.units[unit].mp >= cost) else {
            return fight.events;
        };
        self.units[unit].mp -= cost;
        if self.units[unit].in_clan() {
            if let Some(used) = stock::used_by(id).or(ability.throw.then_some(item)) {
                self.stock.lose(used);
            }
        }
        let item = if ability.throw || id == id::DRAW_WEAPON { item } else { self.weapons(unit)[0] };
        let run = self.run(unit, id, &ability, item, to, Cause::Command, coin);
        fight.events.push(Event::Cast { unit, ability: id, to, cause: Cause::Command });
        let mut random = self.random;
        let mut targets = self.chosen(&run, &mut random);
        self.random = random;
        if ability.blocked_by_cover {
            let reached: Vec<_> = targets.iter().filter(|t| !t.1).map(|t| t.0).collect();
            if self.cover(&reached) {
                targets = self.chosen(&run, &mut random);
            }
        }
        let mut boosted = false;
        let mut landed = self.blow(&mut fight, &run, &targets, true, &mut boosted);
        let mut queue = Vec::new();
        let mut at = 0;
        while at < landed.len() {
            let waiting = landed[at..].iter().take_while(|l| l.waits).count();
            if waiting > 0 {
                let again: Vec<_> = landed[at..at + waiting].iter().map(|l| (l.target, l.added)).collect();
                let again = self.blow(&mut fight, &run, &again, true, &mut boosted);
                for (one, late) in landed[at..].iter_mut().zip(again) {
                    one.late = late.hit;
                }
            }
            while at < landed.len() {
                let one = landed[at];
                landed[at].waits = false;
                at += 1;
                if let Some(reaction) = self.answer_to(&run, &one) {
                    queue.push(Answer { unit: one.target, reaction, at: self.units[unit].cell });
                } else if one.reflected && !self.units[one.target].fallen() {
                    let cell = self.units[unit].cell;
                    let back = Run { to: cell, cause: Cause::Reflected, effects: run.effects.clone(), item: run.item.clone(), ..run };
                    fight.events.push(Event::Cast { unit: one.target, ability: id, to: cell, cause: Cause::Reflected });
                    let targets = self.chosen(&back, &mut random);
                    self.blow(&mut fight, &back, &targets, false, &mut boosted);
                    break;
                }
            }
        }
        for answer in queue {
            self.answer(&mut fight, &run, given, answer, &mut boosted);
        }
        if !boosted {
            self.end_status(&mut fight.events, unit, Status::boost);
        }
        fight.events
    }

    fn run<'a>(&self, unit: usize, id: u16, ability: &'a Ability, item_id: u16, to: Cell, cause: Cause, coin: bool) -> Run<'a> {
        let effects = self.tables.effects.of(ability);
        Run { unit, id, ability, effects, item: self.item(item_id).cloned(), item_id, to, cause, coin }
    }

    /// The reaction to the blows of Doubleshot, which are those of a Fight but count as an ability.
    pub(crate) fn answer_to_doubleshot(&mut self, unit: usize, target: usize, hit: bool, hp: i32) -> Option<Reaction> {
        let ability = self.tables.abilities.get(&id::DOUBLESHOT)?.clone();
        let to = self.units[target].cell;
        let run = self.run(unit, id::DOUBLESHOT, &ability, self.weapons(unit)[0], to, Cause::Command, false);
        self.answer_to(&run, &Landed { target, added: false, waits: false, reflected: false, hit, late: false, hp })
    }

    /// The reaction of a target once the ability is over (`08132368`).
    fn answer_to(&mut self, run: &Run, landed: &Landed) -> Option<Reaction> {
        use Reaction::*;
        let target = landed.target;
        let reaction = self.reaction_of(target)?;
        let ignores = run.ability.ignore_reaction;
        if target == run.unit || run.id == id::DRAW_WEAPON || landed.added || ignores && reaction != AutoRegen {
            return None;
        }
        let lacks = |battle: &Self, status| !battle.units[target].has(status);
        let hurts = |battle: &mut Self| {
            let mut random = battle.random;
            let answer = battle.hurts(&mut run.aim(target), &mut random);
            battle.random = random;
            answer
        };
        // Even an average may draw a number: that of Mug does.
        let average = |battle: &mut Self| {
            let mut random = battle.random;
            let answer = battle.average(&mut run.aim(target), &mut random).1 > 0;
            battle.random = random;
            answer
        };
        let last = |battle: &mut Self, status| {
            lacks(battle, status)
                && hurts(battle)
                && (run.id == id::MATRA_MAGIC || average(battle))
                && battle.units[target].condition() == 2
        };
        let reaches = |battle: &Self| {
            run.ability.physical && battle.reaches(target, battle.weapons(target)[0], battle.units[run.unit].cell)
        };
        let works = match reaction {
            LastQuicken => last(self, Status::quicken),
            LastHaste => last(self, Status::haste),
            LastBerserk => last(self, Status::berserk),
            Counter => reaches(self),
            Bonecrusher => reaches(self) && landed.hit,
            ReturnMagic => {
                let back = Aim { user: target, target: run.unit, ..run.aim(target) };
                run.ability.return_magic && !landed.reflected && run.effects.iter().any(|e| self.fits(e, &back))
            }
            Dragonheart => {
                run.ability.physical && hurts(self) && average(self) && landed.hp > 0 && lacks(self, Status::auto_life)
            }
            DamageToMp => {
                if self.units[target].mp != 0 && average(self) {
                    hurts(self);
                }
                false
            }
            // The original draws the numbers for this one before it looks whether anybody may react.
            AutoRegen => {
                lacks(self, Status::regen) && hurts(self) && average(self) && landed.hp > 0 && !ignores
            }
            AbsorbMp => run.ability.absorb_mp_trigger && (landed.hit || landed.late),
            _ => false,
        };
        works.then_some(reaction)
    }

    fn answer(&mut self, fight: &mut Fight, run: &Run, given: u16, answer: Answer, boosted: &mut bool) {
        let Answer { unit, reaction, at } = answer;
        if reaction == Reaction::AbsorbMp {
            let mp = self.cost(run.unit, given);
            self.stir(unit, reaction);
            let own = &mut self.units[unit];
            own.mp = (own.mp + mp).min(own.max_mp);
            fight.events.push(Event::AbsorbMp { unit, mp });
            return;
        }
        if self.units[unit].helpless() {
            return;
        }
        let reason = match reaction {
            Reaction::Counter => Reason::Counter,
            Reaction::Bonecrusher => Reason::Bonecrusher,
            Reaction::ReturnMagic => {
                if self.units[run.unit].fallen() {
                    return;
                }
                // Even without enough MP for it.
                self.stir(unit, reaction);
                let cost = self.cost(unit, run.id);
                if self.units[unit].mp < cost {
                    return;
                }
                self.units[unit].mp -= cost;
                let cell = self.units[run.unit].cell;
                let back = self.run(unit, run.id, run.ability, self.weapons(unit)[0], cell, Cause::ReturnMagic, run.coin);
                fight.events.push(Event::Cast { unit, ability: run.id, to: cell, cause: Cause::ReturnMagic });
                let targets = self.chosen(&back, &mut self.random.clone());
                self.blow(fight, &back, &targets, false, boosted);
                return;
            }
            _ => return self.react(fight, unit, reaction),
        };
        if !self.units[run.unit].fallen() {
            self.stir(unit, reaction);
            let weapons = self.weapons(unit);
            self.strikes(fight, unit, at, &weapons, reason);
        }
    }

    /// The effects on every target in turn (`080A5AD0`). `open` when they may react and reflect.
    fn blow(&mut self, fight: &mut Fight, run: &Run, targets: &[(usize, bool)], open: bool, boosted: &mut bool) -> Vec<Landed> {
        let mut all: Vec<Landed> = Vec::new();
        let unit = run.unit;
        if !targets.is_empty() && self.units[unit].cell != run.to {
            self.units[unit].facing = towards(self.units[unit].cell, run.to);
        }
        let (mut applied, mut before, mut drained) = ([false; 3], [0; 3], 0);
        let mut back = false;
        for &(target, added) in targets {
            let mut landed = Landed { target, added, waits: false, reflected: false, hit: false, late: false, hp: 0 };
            let other = &self.units[target];
            let mut event = Affected {
                unit,
                target,
                ability: run.id,
                cause: run.cause,
                outcome: Outcome::Miss,
                hp: 0,
                mp: 0,
                jp: 0,
                gil: 0,
                experience: 0,
                pushed: None,
                fall: 0,
                drained: 0,
                given: Vec::new(),
                ended: Vec::new(),
                lost: Vec::new(),
                left: false,
            };
            if run.ability.reflectable && open {
                landed.reflected = !other.fallen() && other.has(Status::reflect);
                back |= landed.reflected;
                landed.waits = back && !landed.reflected;
                if back {
                    all.push(landed);
                    if landed.reflected {
                        self.remember(unit, target);
                        event.outcome = Outcome::Reflected;
                        fight.events.push(Event::Affect(Box::new(event)));
                    }
                    continue;
                }
            }
            let had = (other.statuses, other.items);
            let mut reaction = if open && target != unit { self.reaction_of(target) } else { None };
            let (mut hits, mut failed, mut acted) = ([false; 3], false, false);
            let mut after = Vec::new();
            for (place, effect) in run.effects.iter().enumerate() {
                let own = effect.target == "user";
                if own && target != unit {
                    continue;
                }
                // Whoever was only added gets nothing but what is for the user.
                if added && !own {
                    hits[place] = applied[place];
                    continue;
                }
                let aim = Aim { hits, struck: acted, before: before[0], ..run.aim(target) };
                if !self.fits(effect, &aim) {
                    continue;
                }
                if run.ability.throw {
                    if self.units[target].enemy == self.units[unit].enemy {
                        reaction = None;
                    } else if reaction == Some(Reaction::Catch) {
                        event.outcome = Outcome::CaughtItem;
                        if self.units[target].in_clan() {
                            self.stock.gain(run.item_id);
                        }
                        break;
                    }
                }
                let mut chance = self.chance(effect, &aim);
                if chance > 0 && !self.units[unit].enemy {
                    chance = (chance + 10).min(100);
                }
                if !self.random.happens(chance) {
                    continue;
                }
                (applied[place], acted) = (true, true);
                let mut random = self.random;
                let amount = self.amount(effect, &aim, &mut random);
                self.random = random;
                before[place] = amount;
                let mut pool = effect.pool();
                if pool == Pool::Hp && run.ability.with_weapon() && rules::drains(run.item.as_ref()) {
                    drained += amount;
                    event.drained += amount;
                }
                let other = &self.units[target];
                let to_mp = reaction == Some(Reaction::DamageToMp) && !added && !run.ability.ignore_reaction;
                if pool == Pool::Hp && to_mp && other.mp != 0 && amount >= 0 {
                    pool = Pool::Mp;
                }
                let stood = !other.fallen();
                let count = self.units[unit].defeated;
                match pool {
                    Pool::None | Pool::Experience => {}
                    Pool::Hp => {
                        event.hp += amount;
                        self.take_hp(unit, target, amount, &mut after);
                    }
                    Pool::Mp => {
                        event.mp += amount;
                        self.take_mp(target, amount);
                    }
                    Pool::Both if amount == 0 => {}
                    Pool::Both => {
                        let amount = if amount <= 1 { 2 } else { amount };
                        let hp = (self.random.next() % amount).max(1);
                        event.hp += hp;
                        event.mp += amount - hp;
                        self.take_hp(unit, target, hp, &mut after);
                        self.take_mp(target, amount - hp);
                    }
                    Pool::Jp => {
                        event.jp += amount;
                        let other = &mut self.units[target];
                        other.jp = (other.jp - amount).clamp(0, 10);
                    }
                    Pool::Gil if amount == 0 => continue,
                    Pool::Gil => event.gil += amount,
                    Pool::Swap => {
                        let other = &mut self.units[target];
                        let (hp, mp) = (other.hp, other.mp);
                        other.hp = mp.min(other.max_hp);
                        other.mp = hp.min(other.max_mp);
                        (event.hp, event.mp) = (hp - other.hp, mp - other.mp);
                        self.take_hp(unit, target, 0, &mut after);
                    }
                }
                if added {
                    self.units[unit].defeated = count;
                }
                let blow = Deed { run, target, amount, stood, boosted: &mut *boosted };
                failed |= !self.act(blow, &effect.action, &effect.amount, &mut event, &mut after);
                if failed {
                    continue;
                }
                hits[place] = true;
                landed.hit = true;
                // The original looks for the amount of the third effect in the wrong place and always finds something.
                let nothing = match pool {
                    _ if place == 2 => false,
                    Pool::Hp | Pool::Mp => amount <= 0 && !effect.gives(),
                    _ => false,
                };
                let removes = self.tables.action(&effect.action).removes;
                let other = &mut self.units[target];
                if !nothing && !other.fallen() {
                    let gives = gives(&effect.action).map_or(Statuses::default(), |g| Statuses::of(g.0));
                    other.end(Statuses(removes.0 & !gives.0));
                }
                if run.ability.with_weapon() && rules::ends_doom(run.item.as_ref()) {
                    other.end(Statuses::of(Status::doom));
                }
                other.forget_turns();
            }
            if landed.hit {
                event.outcome = Outcome::Hit;
            } else {
                self.remember(unit, target);
            }
            landed.hp = event.hp;
            let other = &self.units[target];
            let names = |new: Statuses, old: Statuses| Statuses(new.0 & !old.0).names();
            (event.given, event.ended) = (names(other.statuses, had.0), names(had.0, other.statuses));
            event.lost = had.1.into_iter().zip(other.items).filter(|(a, b)| a != b && *a != 0).map(|p| p.0).collect();
            event.left = other.gone;
            fight.events.push(Event::Affect(Box::new(event)));
            fight.events.append(&mut after);
            all.push(landed);
        }
        if drained != 0 && !self.units[unit].fallen() {
            self.lose(&mut fight.events, unit, -drained);
        }
        all
    }

    /// Takes HP and counts whom the attacker defeated, itself too.
    pub(crate) fn take_hp(&mut self, unit: usize, target: usize, amount: i32, events: &mut Vec<Event>) {
        let stood = !self.units[target].fallen();
        self.lose(events, target, amount);
        if stood && self.units[target].fallen() {
            self.units[unit].defeated += 1;
        }
    }

    fn take_mp(&mut self, target: usize, amount: i32) {
        let other = &mut self.units[target];
        other.mp = (other.mp - amount).clamp(0, other.max_mp);
    }

    fn give(&mut self, target: usize, status: Status, turns: u8) {
        let other = &mut self.units[target];
        other.statuses.add(status);
        let more = matches!(status, Status::haste | Status::slow);
        if status == Status::slow {
            other.carry = 0;
        }
        if let Some(left) = other.turns_of(status).filter(|left| **left & 0x80 == 0) {
            *left = if more { (*left + turns).min(6) } else { turns };
        }
    }

    /// Whether a status that an action picks by itself reaches the target, in 1000.
    fn picked(&mut self, unit: usize, target: usize, action: &str) -> bool {
        let chance = self.status_chance(unit, target, action) * 10;
        chance >= self.random.next() % 1001
    }

    /// What an action does besides taking something (`08137504`). False when it failed.
    fn act(&mut self, deed: Deed, action: &str, amount: &str, event: &mut Affected, events: &mut Vec<Event>) -> bool {
        let Deed { run, target, .. } = deed;
        let unit = run.unit;
        // Whoever just fell by this very effect can still be pushed or robbed.
        if deed.stood && !self.units[target].fallen() && !self.takes(target, action) {
            return true;
        }
        if self.units[target].has(Status::astra) && TAKEN_BY_ASTRA.contains(&action) {
            self.units[target].statuses.remove(Status::astra);
            return false;
        }
        match action {
            "raise_all_stats" => {
                for status in [Status::attack_up, Status::magic_up, Status::defense_up, Status::resistance_up] {
                    self.give(target, status, 0);
                }
            }
            "lower_defenses" => {
                self.give(target, Status::defense_down, 0);
                self.give(target, Status::resistance_down, 0);
            }
            "hastebreak" => {
                let (status, turns) =
                    if self.units[target].has(Status::haste) { (Status::stop, 2) } else { (Status::slow, 0) };
                self.give(target, status, turns);
            }
            "bind" => {
                self.give(target, Status::immobilize, 3);
                self.give(target, Status::disable, 3);
            }
            "abate" => self.give(target, Status::stop, 1),
            "reset_turn" => self.units[target].charge = 0,
            "cover" | "control" => {
                self.give(unit, if action == "cover" { Status::cover } else { Status::control }, 0);
                self.units[unit].bound_to = self.units[target].slot;
            }
            "boost" => {
                self.give(target, Status::boost, 0);
                *deed.boosted = true;
            }
            "kill" => {
                let hp = self.units[target].hp;
                event.hp += hp;
                self.take_hp(unit, target, hp, events);
            }
            "remove" => {
                if run.id == id::PARLEY {
                    self.units[target].parleyed += 1;
                }
                self.units[target].gone = true;
                self.release(target);
            }
            "push" => {
                if let Some(cell) = self.pushed_to(unit, target) {
                    let height = |cell| self.field.height(cell).unwrap_or(0);
                    let other = &self.units[target];
                    let drop = height(other.cell) - height(cell);
                    event.fall = rules::fall_amount(other, &other.mover(&self.tables), drop);
                    event.pushed = Some(cell);
                    self.put(target, cell);
                    self.take_hp(unit, target, event.fall, events);
                }
            }
            "aim_vitals" => {
                let picked = pick(&VITALS, &mut self.random);
                let Some(action) = picked else {
                    // A blow that leaves a single HP.
                    let chance = rules::fight_chance(&self.units[unit], &self.units[target], &self.tables, None, None);
                    if chance * 10 < self.random.next() % 1001 {
                        return false;
                    }
                    event.hp += self.units[target].hp - 1;
                    self.units[target].hp = 1;
                    return true;
                };
                return self.picked(unit, target, action) && self.act(deed, action, amount, event, events);
            }
            "acid" => {
                let Some(action) = pick(&ACID, &mut self.random) else { return false };
                return self.picked(unit, target, action) && self.act(deed, action, amount, event, events);
            }
            "bad_breath" => {
                let mut any = false;
                for action in BAD_BREATH {
                    if self.picked(unit, target, action) {
                        any = true;
                        if let Some((status, _)) = gives(action) {
                            self.units[target].statuses.add(status);
                        }
                    }
                }
                return any;
            }
            "change_element" => {
                use rules::Affinity::*;
                let mut left = vec![Weak, Weak, Weak, Normal, Halve, Halve, Nullify, Absorb];
                for element in 0..left.len() {
                    let at = self.random.next() as usize % left.len();
                    self.units[target].affinities[element] = left.remove(at);
                }
            }
            "add_jp" => self.units[unit].jp = (self.units[unit].jp + deed.amount).min(10),
            "give_jp" => self.units[unit].jp = (self.units[unit].jp + deed.amount).max(0),
            "pay_gil" => {
                if self.units[unit].in_clan() {
                    self.gil = (self.gil - deed.amount.abs()).max(0);
                }
            }
            "steal_money" => self.steal_gil(unit, target, deed.amount),
            "draw_weapon" => {
                if let Some(empty) = self.units[target].items.iter_mut().find(|i| **i == 0) {
                    *empty = run.item_id;
                    if self.units[target].in_clan() {
                        self.stock.wear(run.item_id);
                    }
                }
            }
            "destroy_armor" => {
                self.take_off(target, &TYPES[ARMORS], false, None);
            }
            "munch" | "destroy_weapon" => {
                self.take_off(target, &wanted(action), true, None);
            }
            "drop_weapon" => {
                // The clan keeps what its units drop.
                let worn = self.units[target].items;
                let drops = worn.map(|id| self.item(id).is_some_and(|i| i.weapon));
                for (place, _) in drops.into_iter().enumerate().filter(|drop| drop.1) {
                    self.units[target].items[place] = 0;
                    if self.units[target].in_clan() {
                        self.stock.take_off(worn[place]);
                    }
                }
            }
            "steal" => match amount {
                "steal_gil" => self.steal_gil(unit, target, deed.amount),
                "steal_jp" => self.units[unit].jp = (self.units[unit].jp + deed.amount).min(10),
                "steal_exp" => {
                    event.experience = deed.amount;
                    let other = &mut self.units[target];
                    other.experience = (other.experience - deed.amount).max(0);
                    let own = &mut self.units[unit];
                    own.experience = (own.experience + deed.amount).min(if own.level >= 50 { 99 } else { 100 });
                }
                _ => {
                    // The first type that the target wears decides.
                    let kind = wanted(amount).into_iter().find(|kind| self.wears(&self.units[target], &[*kind]));
                    let Some(kind) = kind else { return false };
                    self.take_off(target, &[kind], true, Some(unit));
                }
            },
            _ => {
                if let Some((status, turns)) = gives(action) {
                    self.give(target, status, turns);
                }
            }
        }
        true
    }

    /// Takes one worn item of some types away: the first, or any of them. It is lost unless there is a thief of the clan.
    fn take_off(&mut self, target: usize, types: &[&str], any: bool, thief: Option<usize>) {
        let worn = self.units[target].items;
        let fits = |id: u16| self.item(id).is_some_and(|i| types.contains(&i.sort.as_str()));
        let places: Vec<usize> = (0..worn.len()).filter(|&i| fits(worn[i])).collect();
        if places.is_empty() {
            return;
        }
        let one = if any { self.random.next() as usize % places.len() } else { 0 };
        self.units[target].items[places[one]] = 0;
        let item = worn[places[one]];
        if self.units[target].in_clan() {
            self.stock.take_off(item);
            self.stock.lose(item);
        }
        if thief.is_some_and(|thief| self.units[thief].in_clan()) {
            self.stock.gain(item);
        }
    }

    /// Only the clan has gil to count: others take it from the clan or lose it to the clan.
    fn steal_gil(&mut self, unit: usize, target: usize, amount: i32) {
        let (thief, robbed) = (self.units[unit].in_clan(), self.units[target].in_clan());
        if thief != robbed {
            self.gil = (self.gil + if thief { amount } else { -amount }).clamp(0, MOST_GIL);
        }
    }
}

/// One effect that succeeded.
struct Deed<'a, 'b> {
    run: &'a Run<'b>,
    target: usize,
    amount: i32,
    /// Whether the target stood before this effect.
    stood: bool,
    boosted: &'a mut bool,
}
