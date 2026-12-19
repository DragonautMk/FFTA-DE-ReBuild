//! What the exported data says about abilities, and the chance and amount of each of their effects.
//!
//! An ability has up to three effects. Each says whom it is for, what it does, how it succeeds and how much it does:
//! `data/abilities.json` and `data/effects.json`. The routines behind these names are those of the original EUR game,
//! read from its code and written anew; `docs/battle_rules.md` gives their addresses. `cast.rs` carries an ability out.

use crate::battle::Battle;
use crate::rules::{self, number, part, Blow, Force, Item, Kind, Random, Reaction, Status, Support, Unit, ELEMENTS, TYPES};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::path::Path;

/// Abilities that the original treats by their number.
pub mod id {
    pub const DRAIN: u16 = 17;
    /// The only one that a frog can do.
    pub const HIBERNATE: u16 = 97;
    pub const MUG: u16 = 81;
    pub const PARLEY: u16 = 91;
    pub const MOG_SHIELD: u16 = 136;
    pub const DOUBLESHOT: u16 = 223;
    pub const MAIDEN_KISS: u16 = 258;
    pub const DRAW_WEAPON: u16 = 265;
    pub const MATRA_MAGIC: u16 = 288;
    pub const ROULETTE: u16 = 301;
    pub const DRAIN_TOUCH: u16 = 304;
    /// The abilities of a Beastmaster from this number on, each for one race.
    pub const BORROWS: (u16, [&str; 13]) = (
        189,
        [
            "goblin", "jelly", "bomb", "drake", "lamia", "antlion", "tonberry", "panther", "malboro", "floateye", "undead",
            "fairy", "toughskin",
        ],
    );
    /// Becomes one of the eight summons that follow the second number.
    pub const FRIEND: (u16, u16) = (233, 68);
    /// Becomes one of the five totemas.
    pub const DESCENT: (u16, u16) = (329, 312);
}

/// The weapon that an ability asks for, and then strikes with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Needs {
    #[default]
    Nothing,
    Weapon,
    Spear,
    Bow,
}

/// How far an ability reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Range {
    /// As far as the weapon.
    Weapon,
    /// One of the four sides.
    Direction,
    Cells(i32),
}

impl Default for Range {
    fn default() -> Self {
        Self::Cells(0)
    }
}

/// What an ability covers once its place is chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aiming {
    #[default]
    Cursor,
    Everyone,
    AroundUser,
    Breath,
    Line,
    /// Ahead and behind.
    Rush,
}

/// Whose power the damage comes from: the ability itself, a thrown item or a hurled weapon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Own,
    Thrown,
    Hurled,
}

/// Cells of an area that goes on to the edge of the map.
pub const WHOLE_LINE: i32 = 16;

#[derive(Clone, Debug, Default)]
pub struct Ability {
    pub name: String,
    /// Index in `ELEMENTS`.
    pub element: Option<usize>,
    pub mp_cost: i32,
    pub needs: Needs,
    pub range: Range,
    /// Largest difference in height to the place. 0 for any.
    pub vertical_range: i32,
    pub aiming: Aiming,
    /// Size of the area: 1 cell, 4 and 5 without and with the middle one step around, 12 and 13 two steps around.
    pub area: i32,
    pub vertical_area: i32,
    pub power: i32,
    /// Numbers in `data/effects.json`. The game never carries out the fourth.
    pub effects: [u16; 3],
    pub self_target: bool,
    pub offensive: bool,
    pub ignore_reaction: bool,
    pub reflectable: bool,
    pub ignore_silence: bool,
    pub ignore_confusion: bool,
    pub blocked_by_cover: bool,
    pub return_magic: bool,
    pub throw: bool,
    pub absorb_mp_trigger: bool,
    pub physical: bool,
    /// When the computer uses it: 1 always, 2 against those with half of their HP or more, 3 when it is in danger
    /// itself, 0 never.
    pub behavior: i32,
    /// Percent with which the computer considers it.
    pub priority: i32,
    /// Mog Shield, the only one that is twice as strong against monsters.
    pub twice_for_monsters: bool,
}

impl Ability {
    /// Whether it strikes with the weapon.
    pub fn with_weapon(&self) -> bool {
        self.needs != Needs::Nothing
    }

    pub fn read(folder: &Path) -> Result<BTreeMap<u16, Self>, String> {
        let mut all = BTreeMap::new();
        for (key, v) in part(folder, "abilities.json", "abilities")? {
            let id: u16 = key.parse().map_err(|_| format!("abilities.json: {key}"))?;
            let text = |field: &str| v[field].as_str().unwrap_or_default();
            let flag = |field: &str| v[field].as_bool().unwrap_or(false);
            let ability = Self {
                name: text("name").into(),
                element: ELEMENTS.iter().position(|e| *e == text("element")),
                mp_cost: number(&v, "mp_cost"),
                needs: match text("weapon_required") {
                    "any" => Needs::Weapon,
                    "spear" => Needs::Spear,
                    "bow" => Needs::Bow,
                    _ => Needs::Nothing,
                },
                range: match text("horizontal_range") {
                    "weapon" => Range::Weapon,
                    "direction" => Range::Direction,
                    _ => Range::Cells(number(&v, "horizontal_range")),
                },
                vertical_range: number(&v, "vertical_range"),
                aiming: match text("targeting_mode") {
                    "everyone" => Aiming::Everyone,
                    "around_user" => Aiming::AroundUser,
                    "breath" => Aiming::Breath,
                    "line" | "pierce" => Aiming::Line,
                    "rush" => Aiming::Rush,
                    _ => Aiming::Cursor,
                },
                area: if text("horizontal_area") == "line" { WHOLE_LINE } else { number(&v, "horizontal_area") },
                vertical_area: number(&v, "vertical_area"),
                power: number(&v, "power"),
                effects: [1, 2, 3].map(|n| number(&v, &format!("effect_{n}")) as u16),
                self_target: flag("self_target"),
                offensive: flag("offensive"),
                ignore_reaction: flag("ignore_reaction"),
                reflectable: flag("reflectable"),
                ignore_silence: flag("ignore_silence"),
                ignore_confusion: flag("ignore_confusion"),
                blocked_by_cover: flag("blocked_by_cover"),
                return_magic: flag("return_magic"),
                throw: flag("throw"),
                absorb_mp_trigger: flag("absorb_mp_trigger"),
                physical: flag("physical"),
                behavior: number(&v, "ai_behavior"),
                priority: number(&v, "ai_priority"),
                twice_for_monsters: id == self::id::MOG_SHIELD,
            };
            all.insert(id, ability);
        }
        Ok(all)
    }
}

/// The number of an ability by the name that the ability lists write. `"Goblin #72"` is the second one of that name: the
/// number is its row in the list.
pub fn named(all: &BTreeMap<u16, Ability>, label: &str) -> Option<u16> {
    let (name, second) = label.rsplit_once(" #").map_or((label, false), |(name, _)| (name, true));
    let mut found = all.iter().filter(|(_, a)| a.name == name).map(|(id, _)| *id);
    if second { found.next_back() } else { found.next() }
}

/// What an amount is taken from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pool {
    #[default]
    None,
    Hp,
    Mp,
    /// Doom Archer: some HP and the rest MP.
    Both,
    Jp,
    Gil,
    Experience,
    /// HP and MP change places.
    Swap,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Effect {
    pub target: String,
    pub action: String,
    pub chance: String,
    pub amount: String,
}

/// What the game does outside a battle of these rules: the bodies of monsters, new laws, the ability list of a thief.
const MISSING: [&str; 6] = ["capture", "morph", "change_law", "clear_yellow_card", "yellow_card", "steal_ability"];

impl Effect {
    pub fn pool(&self) -> Pool {
        match self.action.as_str() {
            "doom_archer" => Pool::Both,
            "swap_hp_mp" => Pool::Swap,
            "reduce_hp" | "damage" | "restore_hp" | "revive_fully" | "revive" | "hurl" => Pool::Hp,
            "damage_mp" | "restore_mp" => Pool::Mp,
            "add_jp" | "give_jp" => Pool::Jp,
            "pay_gil" | "steal_money" => Pool::Gil,
            "steal" => match self.amount.as_str() {
                "steal_gil" => Pool::Gil,
                "steal_exp" => Pool::Experience,
                "steal_jp" => Pool::Jp,
                _ => Pool::None,
            },
            _ => Pool::None,
        }
    }

    /// Whether the action gives instead of taking.
    pub fn gives(&self) -> bool {
        matches!(self.action.as_str(), "restore_hp" | "restore_mp" | "revive" | "revive_fully" | "give_jp")
    }

    /// Whether `cast` carries it out.
    pub fn known(&self) -> bool {
        !MISSING.contains(&self.action.as_str()) && !MISSING.contains(&self.amount.as_str())
    }
}

#[derive(Clone, Debug, Default)]
pub struct Effects(BTreeMap<u16, Effect>);

impl Effects {
    pub fn read(folder: &Path) -> Result<Self, String> {
        let mut all = BTreeMap::new();
        for (key, v) in part(folder, "effects.json", "effects")? {
            // The codes without a name of their own do the same as others.
            let code = |field: &str| match &v[field] {
                Value::String(name) => name.clone(),
                other => other.to_string(),
            };
            let chance = match code("chance").as_str() {
                "2" | "17" | "20" | "27" | "28" => "always".into(),
                "5" | "6" => "if_first_hit".into(),
                name => name.to_owned(),
            };
            let amount = match code("amount").as_str() {
                "14" => "fixed_999".into(),
                "28" | "29" => "none".into(),
                name => name.to_owned(),
            };
            let effect = Effect { target: code("target"), action: code("action"), chance, amount };
            all.insert(key.parse().map_err(|_| format!("effects.json: {key}"))?, effect);
        }
        Ok(Self(all))
    }

    /// The effects of an ability, the empty ones too: their place counts.
    pub fn of(&self, ability: &Ability) -> [Effect; 3] {
        ability.effects.map(|id| self.0.get(&id).cloned().unwrap_or_default())
    }
}

/// One effect of an ability on its way to one target.
pub(crate) struct Aim<'a> {
    pub user: usize,
    pub target: usize,
    pub id: u16,
    pub ability: &'a Ability,
    /// The weapon that strikes, or the item that is thrown.
    pub item: Option<&'a Item>,
    /// Which of the effects already did something to this target.
    pub hits: [bool; 3],
    /// Whether an earlier effect got so far that the target counts as struck.
    pub struck: bool,
    /// Amount of the first effect.
    pub before: i32,
    /// The toss that an ability such as Roulette decides with.
    pub coin: bool,
    /// Averages instead of chance.
    pub plain: bool,
}

/// Percent less that a status has to overcome, seen from in front, from the sides and from behind.
const SIDE: [i32; 4] = [0, -10, -10, -20];
const WEAPONS: RangeInclusive<usize> = 0..=18;
pub(crate) const HELMETS: RangeInclusive<usize> = 20..=22;
pub(crate) const ARMORS: RangeInclusive<usize> = 23..=25;
/// The item types that count as blades: from swords to katanas.
const BLADES: RangeInclusive<usize> = 0..=8;

/// Types that the action or the amount of an effect is about, in the order in which a thief looks for them.
pub(crate) fn wanted(what: &str) -> Vec<&'static str> {
    match what {
        "steal_weapon" | "destroy_weapon" | "munch" => TYPES[WEAPONS].to_vec(),
        "steal_helmet" => TYPES[HELMETS].to_vec(),
        "steal_armor" | "destroy_armor" => TYPES[ARMORS].to_vec(),
        "steal_shield" => vec!["shield"],
        "steal_accessory" => vec!["accessory", "armlets"],
        _ => Vec::new(),
    }
}

/// The actions that great enemies never suffer.
const KEPT_FROM: [&str; 18] = [
    "doom_archer", "swap_hp_mp", "reduce_hp", "frog", "change_element", "stop", "disable", "immobilize", "berserk",
    "confuse", "doom", "remove", "petrify", "kill", "silence", "poison", "addle", "charm",
];

/// Whether a worn item with this effect keeps an action away.
fn keeps_away(effect: &str, action: &str, haste: bool) -> bool {
    // Hastebreak stops whoever has Haste and slows the others.
    let hastebreak = action == "hastebreak";
    match effect {
        "immune_stop" => action == "stop" || hastebreak && haste,
        "immune_slow" => action == "slow" || hastebreak && !haste,
        "immune_ko" => action == "kill",
        "immune_all" => {
            hastebreak
                || [
                    "frog", "stop", "disable", "immobilize", "berserk", "acid", "blind", "confuse", "doom", "bad_breath",
                    "sleep", "petrify", "kill", "slow", "silence", "poison", "zombie", "addle", "charm",
                ]
                .contains(&action)
        }
        "immune_group_1" => ["stop", "berserk", "confuse", "sleep", "petrify", "kill", "charm"].contains(&action),
        "immune_group_2" => {
            hastebreak && !haste
                || ["frog", "disable", "immobilize", "blind", "doom", "slow", "silence", "poison", "zombie"].contains(&action)
        }
        "immune_group_3" => ["frog", "blind", "confuse", "petrify", "silence", "poison"].contains(&action),
        _ => effect.strip_prefix("immune_") == Some(action),
    }
}

/// `|value|` at most 999.
fn capped(value: i32) -> i32 {
    value.clamp(-999, 999)
}

impl Battle {
    /// Units in the order of the original's two lists: those of the player's side, then the others.
    pub(crate) fn sides(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.units.len()).filter(|&i| !self.units[i].neutral).collect();
        order.sort_by_key(|&i| (self.units[i].enemy, self.units[i].slot));
        order
    }

    /// Whether a unit has a reaction that works now. Who wades does not react in water (`08132D6C`).
    pub(crate) fn reaction_of(&self, unit: usize) -> Option<Reaction> {
        let reaction = self.units[unit].ready_reaction(&self.tables)?;
        self.can_react(unit).then_some(reaction)
    }

    pub(crate) fn can_react(&self, unit: usize) -> bool {
        let own = &self.units[unit];
        !(self.field.wet(own.cell) && own.mover(&self.tables).class == "wade")
    }

    /// Whether an effect is for this target (`083AD638`).
    pub(crate) fn fits(&self, effect: &Effect, aim: &Aim) -> bool {
        let (user, own) = (&self.units[aim.user], &self.units[aim.target]);
        if own.gone || own.neutral != (effect.target == "judges") {
            return false;
        }
        // Friend does not ask whether its target stands.
        if matches!(effect.target.as_str(), "judges" | "not_judges") {
            return true;
        }
        if effect.target == "fallen_not_undead" {
            return own.fallen() && !own.zombie();
        }
        if own.fallen() {
            return false;
        }
        let same = own.enemy == user.enemy;
        let digit = |level: i32| level % 10;
        let tossed = own.enemy != aim.coin;
        match effect.target.as_str() {
            "1" => aim.struck,
            "blade_holders" => own.worn(&self.tables).any(|i| TYPES[BLADES].contains(&i.sort.as_str())),
            "tossed_side" => tossed,
            "tossed_side_not_undead" => tossed && !own.zombie(),
            "user" => aim.user == aim.target,
            "anyone" => true,
            "level_digit_of_user_not_undead" => digit(own.level) == digit(user.level) && !own.zombie(),
            "level_digit_of_user_undead" => digit(own.level) == digit(user.level) && own.zombie(),
            "level_multiple_of_3" => own.level % 3 == 0,
            "level_multiple_of_5_not_undead" => own.level % 5 == 0 && !own.zombie(),
            "level_multiple_of_5_undead" => own.level % 5 == 0 && own.zombie(),
            "level_digit_of_day" => digit(own.level) == digit(self.day.into()),
            "enemies" => !same,
            "enemy_people" => !same && !own.monster(),
            "allies" => same,
            "others" => aim.user != aim.target,
            "not_undead" => !own.zombie(),
            "people" => !own.monster(),
            "not_dragons" => own.race() != Some("drake"),
            "undead" => own.zombie(),
            "monsters" => own.monster(),
            "dragons" => own.race() == Some("drake"),
            // The monsters whose skills the ability borrows, a race each.
            "soul_monsters" => {
                let place = aim.id.checked_sub(id::BORROWS.0).map(usize::from);
                own.monster() && !own.has(Status::frog) && own.race().is_some() && place.and_then(|at| id::BORROWS.1.get(at).copied()) == own.race()
            }
            "coverable_allies" => same && !own.has(Status::cover),
            _ => false,
        }
    }

    /// Whether a worn item of the target keeps an action away.
    fn kept_away(&self, target: &Unit, action: &str) -> bool {
        let haste = target.has(Status::haste);
        target.worn(&self.tables).any(|i| i.effects().iter().any(|e| keeps_away(e, action, haste)))
    }

    /// Whether the statuses of the target let an action work at all.
    pub(crate) fn takes(&self, target: usize, action: &str) -> bool {
        !self.units[target].statuses_for_rules().any(self.tables.action(action).stopped_by)
    }

    fn protected(&self, target: &Unit) -> bool {
        target.values(&self.tables).is_some_and(|job| job.protected)
    }

    /// Chance that a status reaches the target (`08130E54`).
    pub(crate) fn status_chance(&self, user: usize, target: usize, action: &str) -> i32 {
        let (from, own) = (&self.units[user], &self.units[target]);
        if own.leader && ["remove", "petrify", "kill"].contains(&action)
            || self.protected(own) && KEPT_FROM.contains(&action)
            || !self.takes(target, action)
            || self.kept_away(own, action)
            || own.support == Some(Support::Immunity)
                && ["frog", "blind", "confuse", "sleep", "petrify", "silence", "poison"].contains(&action)
        {
            return 0;
        }
        if own.helpless() || own.has(Status::hibernate) || own.has(Status::expert_guard) {
            return 100;
        }
        let mut defense = own.values(&self.tables).map_or(0, |job| job.status_defense);
        defense += match from.support {
            Some(Support::Concentrate) => -20,
            Some(Support::TurboMp) if action != "morph" => -10,
            _ => 0,
        };
        100 - (defense + SIDE[rules::side(from.cell, own.cell, own.facing)]).clamp(0, 100)
    }

    /// Chance of an unarmed Fight blow, as many abilities use it (`08130524`).
    fn blow_chance(&self, aim: &Aim) -> i32 {
        rules::fight_chance(&self.units[aim.user], &self.units[aim.target], &self.tables, None, None)
    }

    fn halved(chance: i32) -> i32 {
        if chance > 99 { chance } else { chance >> 1 }
    }

    /// Whether the target has what a thief wants (`081310EC`).
    fn has_wanted(&self, target: &Unit, amount: &str) -> bool {
        match amount {
            "steal_jp" => target.jp != 0,
            "steal_exp" => target.experience != 0,
            "steal_gil" => !target.in_clan() || self.gil != 0,
            _ => self.wears(target, &wanted(amount)),
        }
    }

    pub(crate) fn wears(&self, target: &Unit, types: &[&str]) -> bool {
        target.worn(&self.tables).any(|i| types.contains(&i.sort.as_str()))
    }

    /// Chance of an effect in percent, before what the player's side gets on top (`0813500C`).
    pub(crate) fn chance(&self, effect: &Effect, aim: &Aim) -> i32 {
        let (from, own) = (&self.units[aim.user], &self.units[aim.target]);
        let action = effect.action.as_str();
        if !self.takes(aim.target, action) {
            return 0;
        }
        let arrow = aim.item.is_some_and(|i| matches!(i.kind, Kind::Bow | Kind::Greatbow));
        let shoots = aim.ability.needs == Needs::Bow || aim.ability.needs == Needs::Weapon && arrow;
        let blocks = || self.reaction_of(aim.target) == Some(Reaction::BlockArrows);
        if shoots && !aim.ability.ignore_reaction && blocks() || action == "add_jp" && own.jp == 0 {
            return 0;
        }
        let status = || {
            let chance = self.status_chance(aim.user, aim.target, action);
            // Astra takes the status in the place of the target. Whoever only thinks about it expects nothing.
            match (own.has(Status::astra), aim.plain) {
                (true, true) => 0,
                (true, false) if chance != 0 => 100,
                _ => chance,
            }
        };
        let sure = |yes: bool| if yes { 100 } else { 0 };
        let maintained = own.support == Some(Support::Maintenance);
        let chance = match effect.chance.as_str() {
            "always" => 100,
            "if_first_hit" => sure(aim.hits[0]),
            "if_second_hit" => sure(aim.hits[1]),
            "hit" | "hit_thrown" => self.blow_chance(aim),
            "hit_near_death" if from.hp < from.max_hp / 10 && from.hp <= 9 => self.blow_chance(aim),
            "hit_doubled" => (self.blow_chance(aim) * 2).min(100),
            "hit_halved" => Self::halved(self.blow_chance(aim)),
            "hit_not_protected" if !self.protected(own) => self.blow_chance(aim),
            "gaze" => {
                let faces = (i32::from(from.facing) - i32::from(own.facing)).abs() == 2;
                sure(faces && !self.protected(own) && !self.kept_away(own, action))
            }
            "remove" => self.leave_chance(aim),
            "steal" | "steal_ability" => {
                let able = own.mover(&self.tables).moves != 0 && !maintained && self.has_wanted(own, &effect.amount);
                let mut chance = if able { self.blow_chance(aim) } else { 0 };
                if able && chance <= 99 {
                    if effect.chance == "steal_ability" {
                        chance >>= 2;
                    }
                    if from.worn(&self.tables).any(|i| i.has("better_steal")) {
                        chance += 20;
                    }
                }
                chance
            }
            "destroy" => {
                let types = wanted(action);
                let able = (types.is_empty() || self.wears(own, &types))
                    && !maintained
                    && self.status_chance(aim.user, aim.target, action) != 0;
                if able { Self::halved(self.blow_chance(aim)) } else { 0 }
            }
            "drop_weapon" if !own.weapons(&self.tables).is_empty() => Self::halved(self.blow_chance(aim)),
            "status" => status(),
            "morph" if self.can_react(aim.target) => status(),
            "status_if_first_hit" if aim.hits[0] => status(),
            "status_if_second_hit" if aim.hits[1] => status(),
            "status_halved" => Self::halved(status()),
            "status_any" | "support" => sure(self.status_chance(aim.user, aim.target, action) != 0),
            "support_not_protected" => {
                sure(!self.protected(own) && self.status_chance(aim.user, aim.target, action) != 0)
            }
            _ => 0,
        };
        if chance != 0 && own.has(Status::mow_down) { 100 } else { chance }
    }

    /// Chance that a unit leaves the battle (`08131010`): the weaker it is and the more the user did, the higher.
    fn leave_chance(&self, aim: &Aim) -> i32 {
        let (from, own) = (&self.units[aim.user], &self.units[aim.target]);
        // Whoever is alone cannot be persuaded. The count is of the side against the user.
        let stands = |u: &&Unit| !u.neutral && !u.gone && !u.has(Status::petrify) && (!u.fallen() || u.has(Status::auto_life));
        let left = self.units.iter().filter(stands).filter(|u| u.enemy != from.enemy).count();
        if self.protected(own) || own.leader || own.guest || left <= 1 {
            return 0;
        }
        let depth = (from.parleyed * 10 + 50 - from.defeated).max(1);
        let limit = own.max_hp * depth / 100;
        if limit == 0 {
            return 0;
        }
        100 - (100 - (limit - own.hp) * 100 / limit).clamp(0, 100)
    }

    fn damage_of(&self, aim: &Aim, style: Style, random: &mut Random) -> i32 {
        let (from, own) = (&self.units[aim.user], &self.units[aim.target]);
        let force = Force { weapon: aim.item, ability: Some(aim.ability), style, half_more: false };
        let blow = if aim.plain { Blow::Average } else { Blow::Normal };
        rules::damage(from, own, &self.tables, force, &self.bonus, blow, random)
    }

    /// How much an effect does (`08135798`). Negative when it gives.
    pub(crate) fn amount(&self, effect: &Effect, aim: &Aim, random: &mut Random) -> i32 {
        let pool = effect.pool();
        let value = self.worth(effect, aim, random) * if effect.gives() { -1 } else { 1 };
        let nothing = self.units[aim.target].unhurt && !matches!(pool, Pool::None | Pool::Gil | Pool::Experience | Pool::Swap);
        match pool {
            _ if nothing => 0,
            Pool::Both => value.max(2),
            _ => value,
        }
    }

    /// The routines of `083AD72C`.
    fn worth(&self, effect: &Effect, aim: &Aim, random: &mut Random) -> i32 {
        let (from, own) = (&self.units[aim.user], &self.units[aim.target]);
        let guarded = own.has(Status::expert_guard);
        let keeps = guarded && ["damage", "damage_mp", "pay_gil"].contains(&effect.action.as_str());
        let unless_guarded = |value: i32| if guarded { 0 } else { value };
        // Half as much to one and a half times as much.
        let about = |value: i32, random: &mut Random| value * (0x80 + random.next() % 0x101) >> 8;
        match effect.amount.as_str() {
            "jp" if effect.action == "give_jp" => (from.jp + 1) / 2,
            "jp" => own.jp.min(2),
            "fixed_30" => if keeps { 0 } else { 30 },
            "fixed_80" => 80,
            "fixed_999" => unless_guarded(999),
            "half_hp" => unless_guarded((own.hp - own.hp / 2).max(1)),
            "quarter_hp" => unless_guarded((own.hp / 4).max(1)),
            "random_part_of_hp" if guarded => 0,
            "random_part_of_hp" => {
                let quarter = own.hp / 4;
                quarter + if aim.plain { quarter } else { random.next() % (2 * quarter + 1) }
            }
            "nine_tenths_of_hp" if guarded => 0,
            "nine_tenths_of_hp" => if own.hp <= 1 { 1 } else { own.hp - (own.hp / 10).max(1) },
            "max_hp" => unless_guarded(own.max_hp),
            "max_mp" => own.max_mp,
            "full_hp" => own.max_hp,
            "half_of_full_hp" => (own.max_hp / 2).max(1),
            "steal_jp" => i32::from(own.jp != 0),
            "steal_gil" | "gil_by_max_hp" if aim.plain => from.max_hp,
            "steal_gil" => about(from.max_hp, random),
            "gil_by_max_hp" => capped(about(from.max_hp, random)),
            "steal_exp" if aim.plain || own.experience == 0 => own.experience,
            "steal_exp" => random.next() % own.experience + 1,
            "damage" => self.damage_of(aim, Style::Own, random),
            "damage_x2" => capped(self.damage_of(aim, Style::Own, random) * 2),
            "damage_x3" => capped(self.damage_of(aim, Style::Own, random) * 3),
            "damage_x4" => capped(self.damage_of(aim, Style::Own, random) * 4),
            "damage_half" => {
                let damage = self.damage_of(aim, Style::Own, random);
                if damage.abs() > 1 { damage >> 1 } else { damage }
            }
            "damage_random" => {
                let damage = self.damage_of(aim, Style::Own, random);
                if aim.plain {
                    return damage;
                }
                match about(damage, random) {
                    0 => damage,
                    value => capped(value),
                }
            }
            "damage_slight" => self.slight(aim, random),
            "damage_to_mp" => self.damage_of(aim, Style::Own, random).min(own.mp),
            "gil_by_damage" => (self.damage_of(aim, Style::Own, random) / 10 + random.next() % 11).max(1),
            "thrown_item" => self.damage_of(aim, Style::Thrown, random),
            "hurled_item" => self.damage_of(aim, Style::Hurled, random),
            "drain" => {
                let taken = self.damage_of(aim, Style::Own, random).clamp(0, own.hp);
                if own.zombie() { -taken } else { taken }
            }
            "healing" => self.healing(aim, random),
            "hp_of_user" => if keeps { 0 } else { from.hp },
            "lost_hp_of_user" if guarded || from.max_hp - from.hp <= 1 => 0,
            "lost_hp_of_user" => from.max_hp - from.hp,
            "defeated_x10" => unless_guarded((own.defeated * 10).min(999)),
            "same_as_before" => aim.before,
            // The original takes it as a number without sign.
            "quarter_of_before" => (aim.before & 0xffff) >> 2,
            "recoil" => (aim.before.abs() / 4).max(1),
            _ => 0,
        }
    }

    /// A little more than a tenth of the level, but not more than a Fight blow (`081341D4`).
    fn slight(&self, aim: &Aim, random: &mut Random) -> i32 {
        let (from, own) = (&self.units[aim.user], &self.units[aim.target]);
        if own.has(Status::expert_guard) {
            return 0;
        }
        let mut unused = *random;
        let force = Force { weapon: aim.item, ..Force::default() };
        let most = rules::damage(from, own, &self.tables, force, &self.bonus, Blow::Average, &mut unused);
        let more = if aim.plain || most == 0 { 0 } else { random.next() % 11 };
        (most.signum() * ((from.level / 10).max(1) + more)).clamp(-most.abs(), most.abs())
    }

    /// `08133DD8`: from the magic power, less half of the target's resistance.
    fn healing(&self, aim: &Aim, random: &mut Random) -> i32 {
        let (from, own) = (&self.units[aim.user], &self.units[aim.target]);
        if let Some((_, hp)) = [(251, 25), (252, 50), (253, 150)].into_iter().find(|potion| potion.0 == aim.id) {
            return hp;
        }
        let force = Force { ability: Some(aim.ability), ..Force::default() };
        let mut power = rules::power_of(from, force, &self.bonus) - (rules::resistance_of(own, &self.bonus) >> 1);
        if !aim.plain {
            let tenth = (power / 10).abs();
            power += random.next() % (2 * tenth + 1) - tenth;
        }
        (power * aim.ability.power / 100).clamp(1, 999)
    }

    /// What an ability does to a target on average, before it is known which of its effects succeed (`08133E88`).
    pub(crate) fn average(&self, aim: &mut Aim, random: &mut Random) -> (Pool, i32) {
        let mut value = (Pool::None, 0);
        aim.plain = true;
        for (place, effect) in self.tables.effects.of(aim.ability).iter().enumerate() {
            if !self.fits(effect, aim) {
                continue;
            }
            aim.hits[place] = true;
            match effect.pool() {
                pool @ (Pool::Hp | Pool::Mp | Pool::Both) => return (pool, self.amount(effect, aim, random)),
                pool @ (Pool::Jp | Pool::Gil | Pool::Experience) => value = (pool, self.amount(effect, aim, random)),
                _ => {}
            }
        }
        value
    }

    /// Whether an ability counts as an attack for the reactions (`08134368`). Asking draws random numbers.
    pub(crate) fn hurts(&self, aim: &mut Aim, random: &mut Random) -> bool {
        aim.plain = false;
        aim.hits = [false, true, false];
        // The original does not look at the toss here.
        aim.coin = false;
        for (place, effect) in self.tables.effects.of(aim.ability).iter().enumerate() {
            if !self.fits(effect, aim) {
                continue;
            }
            aim.hits[place] = true;
            match effect.pool() {
                Pool::None => {}
                Pool::Hp => return self.amount(effect, aim, random) > 0,
                Pool::Gil => return aim.id == id::MUG,
                Pool::Swap => return true,
                Pool::Mp | Pool::Both | Pool::Jp | Pool::Experience => return false,
            }
        }
        false
    }
}
