//! Numbers of a battle: chance to hit, damage, speed, experience.
//!
//! The rules are those of the original EUR game, read from its code and written anew; `docs/battle_rules.md` explains
//! them with their addresses. The order of the steps and the rounding after each of them are part of the rules.
//! `tools/compare_rules.py` compares this file with the original functions.

use crate::ability::{Ability, Effects, Style};
use crate::field::{Cell, Mover};
use crate::walk::Effect;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// The random numbers of the game. The same start gives the same battle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Random(pub u32);

impl Random {
    /// 0 to 32767
    pub fn next(&mut self) -> i32 {
        self.0 = self.0.wrapping_mul(0x41C6_4E6D).wrapping_add(0x3039);
        (self.0 >> 16 & 0x7fff) as i32
    }

    /// Whether something with this chance in percent happens. 0 and 100 use no random number.
    pub fn happens(&mut self, chance: i32) -> bool {
        if chance <= 0 {
            return false;
        }
        if chance >= 100 {
            return true;
        }
        let chance = chance * 100 + self.next() % 100;
        chance > self.next() % 10_000
    }
}

macro_rules! statuses {
    ($($name:ident)*) => {
        /// In the order of the original, which is also that of `data/status_rules.json`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[allow(non_camel_case_types)]
        pub enum Status { $($name),* }
        pub const STATUSES: &[(&str, Status)] = &[$((stringify!($name), Status::$name)),*];
    };
}
statuses! {
    knocked_out quicken auto_life regen astra reflect petrify berserk frog poison blind zombie conceal defend boost
    hibernate advice mow_down morph cover doom haste slow stop shell protect sleep silence confuse charm immobilize
    disable addle expert_guard speed_down attack_up attack_down magic_up magic_down defense_up defense_down
    resistance_up resistance_down control
}

/// A set of statuses, one bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Statuses(pub u64);

pub fn status_name(status: Status) -> &'static str {
    STATUSES[status as usize].0
}

impl Statuses {
    pub fn of(status: Status) -> Self {
        Self(1 << status as u32)
    }
    pub fn has(self, status: Status) -> bool {
        self.0 >> status as u32 & 1 != 0
    }
    pub fn any(self, of: Self) -> bool {
        self.0 & of.0 != 0
    }
    pub fn add(&mut self, status: Status) {
        self.0 |= 1 << status as u32;
    }
    pub fn remove(&mut self, status: Status) {
        self.0 &= !(1 << status as u32);
    }
    pub fn names(self) -> Vec<&'static str> {
        STATUSES.iter().filter(|(_, s)| self.has(*s)).map(|(n, _)| *n).collect()
    }
    fn named(names: &Value) -> Self {
        let mut set = Self::default();
        for name in names.as_array().into_iter().flatten().filter_map(Value::as_str) {
            if let Some((_, status)) = STATUSES.iter().find(|(n, _)| *n == name) {
                set.add(*status);
            }
        }
        set
    }
}

macro_rules! worn_abilities {
    ($kind:ident $($id:literal $name:ident $label:literal)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $kind { $($name = $id),* }
        impl $kind {
            /// By its name in `data/ability_lists.json`.
            pub fn named(label: &str) -> Option<Self> {
                match label { $($label => Some(Self::$name),)* _ => None }
            }
            pub fn numbered(id: u8) -> Option<Self> {
                match id { $($id => Some(Self::$name),)* _ => None }
            }
        }
    };
}
worn_abilities! { Reaction
    1 LastQuicken "Last Quicken" 2 LastHaste "Last Haste" 3 LastBerserk "Last Berserk" 4 Catch "Catch"
    5 Reflex "Reflex" 6 BlockArrows "Block Arrows" 7 Strikeback "Strikeback" 8 Counter "Counter"
    9 ReturnFire "Return Fire" 10 Bonecrusher "Bonecrusher" 11 ReturnMagic "Return Magic"
    12 Dragonheart "Dragonheart" 13 DamageToMp "Damage > MP" 14 AutoRegen "Auto-Regen" 15 AbsorbMp "Absorb MP"
}
worn_abilities! { Support
    1 WeaponAttack "Weapon Atk+" 2 WeaponDefense "Weapon Def+" 3 MagicPower "Magic Pwr+" 4 TurboMp "Turbo MP"
    5 Geomancy "Geomancy" 6 MonkeyGrip "Monkey Grip" 7 Doublehand "Doublehand" 8 DoubleSword "Double Sword"
    9 Maintenance "Maintenance" 10 HalfMp "Half MP" 11 Immunity "Immunity" 12 Learning "Learning"
    13 Concentrate "Concentrate" 14 Reveal "Reveal" 15 Shieldbearer "Shieldbearer"
}

const REACTION_RULES: [(&str, Reaction); 15] = [
    ("last_quicken", Reaction::LastQuicken),
    ("last_haste", Reaction::LastHaste),
    ("last_berserk", Reaction::LastBerserk),
    ("catch", Reaction::Catch),
    ("reflex", Reaction::Reflex),
    ("block_arrows", Reaction::BlockArrows),
    ("strikeback", Reaction::Strikeback),
    ("counter", Reaction::Counter),
    ("return_fire", Reaction::ReturnFire),
    ("bonecrusher", Reaction::Bonecrusher),
    ("return_magic", Reaction::ReturnMagic),
    ("dragonheart", Reaction::Dragonheart),
    ("damage_to_mp", Reaction::DamageToMp),
    ("auto_regen", Reaction::AutoRegen),
    ("absorb_mp", Reaction::AbsorbMp),
];

/// How a unit takes damage of an element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Affinity {
    Weak,
    #[default]
    Normal,
    Nullify,
    Absorb,
    Halve,
}

impl Affinity {
    fn named(name: &str) -> Self {
        match name {
            "weak" => Self::Weak,
            "nullify" => Self::Nullify,
            "absorb" => Self::Absorb,
            "halve" | "resist" => Self::Halve,
            _ => Self::Normal,
        }
    }
    /// One step towards weak.
    fn worse(self) -> Self {
        match self {
            Self::Absorb => Self::Nullify,
            Self::Nullify => Self::Halve,
            Self::Halve => Self::Normal,
            Self::Normal | Self::Weak => Self::Weak,
        }
    }
}

pub const ELEMENTS: [&str; 8] = ["fire", "wind", "earth", "water", "ice", "lightning", "holy", "dark"];

/// The types of items. A thief takes the first type of this list that the target wears.
pub const TYPES: [&str; 30] = [
    "sword", "blade", "saber", "knightsword", "greatsword", "broadsword", "knife", "rapier", "katana", "staff", "rod",
    "mace", "bow", "greatbow", "spear", "instrument", "knuckles", "soul", "gun", "shield", "helm", "ribbon", "hat",
    "armor", "clothing", "robe", "shoes", "armlets", "accessory", "consumable",
];
/// The races, numbered from 1 as in the record of a unit.
pub const RACES: [&str; 23] = [
    "human", "bangaa", "nu_mou", "viera", "moogle", "goblin", "jelly", "bomb", "drake", "lamia", "antlion", "toughskin",
    "tonberry", "panther", "malboro", "floateye", "undead", "fairy", "biskmatar", "runeseeker", "totema", "li_grim",
    "judge",
];

/// The item types that the rules treat in their own way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    Bow,
    Greatbow,
    Spear,
    Gun,
    Shield,
    #[default]
    Other,
}

#[derive(Clone, Debug, Default)]
pub struct Item {
    pub name: String,
    pub kind: Kind,
    /// One of `TYPES`.
    pub sort: String,
    pub one_hand: bool,
    pub weapon: bool,
    /// Index in `ELEMENTS`.
    pub element: Option<usize>,
    pub range: i32,
    pub attack: i32,
    pub defense: i32,
    pub magic_power: i32,
    pub magic_resistance: i32,
    pub speed: i32,
    pub evade: i32,
    /// What the worn item adds to the way of moving.
    moves: i32,
    jump: i32,
    ability_set: u32,
    effects: Vec<String>,
}

impl Item {
    pub(crate) fn effects(&self) -> &[String] {
        &self.effects
    }
    pub(crate) fn has(&self, effect: &str) -> bool {
        self.effects.iter().any(|e| e == effect)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Job {
    pub name: String,
    pub evade: i32,
    /// Index in `RACES`, from 1. 0 when the export does not say it.
    pub race: u8,
    /// Percent that a status has to overcome.
    pub status_defense: i32,
    /// Great enemies, whom the worst statuses never reach.
    pub protected: bool,
    pub unarmed_attack: i32,
    pub throws_snow: bool,
    /// Percent with which the computer considers a Fight.
    pub priority: i32,
    pub affinities: [Affinity; 8],
    /// HP, MP, speed, attack, defense, magic power, magic resistance
    pub base: [i32; 7],
    pub growth: [i32; 7],
    pub mover: Mover,
}

const VALUES: [&str; 7] = ["hp", "mp", "speed", "attack", "defense", "magic_power", "magic_resistance"];

/// `status_defense` of the jobs holds this besides the percentage.
const PROTECTED: i32 = 0x80;

#[derive(Clone, Copy, Debug, Default)]
pub struct StatusRule {
    pub stopped_by: Statuses,
    pub removes: Statuses,
}

impl StatusRule {
    fn read(rule: &Value) -> Self {
        Self { stopped_by: Statuses::named(&rule["stopped_by"]), removes: Statuses::named(&rule["removes"]) }
    }
}

/// What the rules need of the exported data. A mod that changes the data changes the battle too.
#[derive(Clone, Debug, Default)]
pub struct Tables {
    pub items: BTreeMap<u16, Item>,
    pub jobs: BTreeMap<u16, Job>,
    pub abilities: BTreeMap<u16, Ability>,
    pub effects: Effects,
    /// What each action does with statuses, by its name in `data/status_rules.json`.
    actions: BTreeMap<String, StatusRule>,
    reactions: [StatusRule; 16],
    /// Only for the eyes. An older export does not have it.
    pub teleport: Option<Effect>,
}

/// One table of the export, or an error that names the file.
pub(crate) fn part(folder: &Path, file: &str, key: &str) -> Result<serde_json::Map<String, Value>, String> {
    let path = folder.join("data").join(file);
    let error = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let bytes = std::fs::read(&path).map_err(|e| error(&e))?;
    let mut value: Value = serde_json::from_slice(&bytes).map_err(|e| error(&e))?;
    match value.get_mut(key).map(Value::take) {
        Some(Value::Object(map)) => Ok(map),
        _ => Err(error(&format!("no \"{key}\""))),
    }
}

pub(crate) fn number(value: &Value, key: &str) -> i32 {
    value[key].as_i64().unwrap_or(0) as i32
}

impl Tables {
    /// Reads an export of `recomp assets export`.
    pub fn read(folder: &Path) -> Result<Self, String> {
        let mut tables = Self::default();
        for (id, v) in part(folder, "items.json", "items")? {
            let kind = match v["type"].as_str().unwrap_or_default() {
                "bow" => Kind::Bow,
                "greatbow" => Kind::Greatbow,
                "spear" => Kind::Spear,
                "gun" => Kind::Gun,
                "shield" => Kind::Shield,
                _ => Kind::Other,
            };
            let place = v["place"].as_str().unwrap_or_default();
            let item = Item {
                name: v["name"].as_str().unwrap_or_default().into(),
                kind,
                sort: v["type"].as_str().unwrap_or_default().into(),
                one_hand: place == "one_hand",
                weapon: matches!(place, "one_hand" | "two_hands") && kind != Kind::Shield,
                element: v["element"].as_str().and_then(|e| ELEMENTS.iter().position(|n| *n == e)),
                range: number(&v, "range"),
                attack: number(&v, "attack"),
                defense: number(&v, "defense"),
                magic_power: number(&v, "magic_power"),
                magic_resistance: number(&v, "magic_resistance"),
                speed: number(&v, "speed"),
                evade: number(&v, "evade"),
                moves: number(&v, "move"),
                jump: number(&v, "jump"),
                ability_set: number(&v, "ability_set") as u32,
                effects: v["effects"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|e| e.as_str().map(str::to_owned))
                    .collect(),
            };
            tables.items.insert(id.parse().map_err(|_| format!("items.json: {id}"))?, item);
        }
        let races = part(folder, "ability_lists.json", "jobs")?;
        for (id, v) in part(folder, "jobs.json", "jobs")? {
            let race = races.get(&id).and_then(|job| RACES.iter().position(|r| job["race"] == *r));
            let affinity = |e: &str| Affinity::named(v[format!("affinity_{e}")].as_str().unwrap_or_default());
            let job = Job {
                name: v["name"].as_str().unwrap_or_default().into(),
                evade: number(&v, "evade"),
                race: race.map_or(0, |at| at as u8 + 1),
                status_defense: number(&v, "status_defense") & !PROTECTED,
                protected: number(&v, "status_defense") & PROTECTED != 0,
                unarmed_attack: number(&v, "unarmed_attack"),
                throws_snow: v["throws_snowballs"].as_bool().unwrap_or(false),
                priority: number(&v, "ai_priority"),
                affinities: ELEMENTS.map(affinity),
                base: VALUES.map(|n| number(&v, &format!("base_{n}"))),
                growth: VALUES.map(|n| number(&v, &format!("growth_{n}"))),
                mover: Mover {
                    moves: number(&v, "move") as u32,
                    jump: number(&v, "jump"),
                    mode: v["movement_mode"].as_str().unwrap_or_default().into(),
                    class: v["movement_class"].as_str().unwrap_or_default().into(),
                },
            };
            tables.jobs.insert(id.parse().map_err(|_| format!("jobs.json: {id}"))?, job);
        }
        for (name, rule) in part(folder, "status_rules.json", "actions")? {
            tables.actions.insert(name, StatusRule::read(&rule));
        }
        let reactions = part(folder, "status_rules.json", "reactions")?;
        for (name, reaction) in REACTION_RULES {
            let rule = reactions.get(name).ok_or_else(|| format!("status_rules.json: no \"{name}\""))?;
            tables.reactions[reaction as usize] = StatusRule::read(rule);
        }
        tables.abilities = Ability::read(folder)?;
        tables.effects = Effects::read(folder)?;
        if folder.join("data/visual_effects.json").exists() {
            let teleport = part(folder, "visual_effects.json", "effects")?.remove("teleport");
            let read = teleport.map(serde_json::from_value).transpose();
            tables.teleport = read.map_err(|e| format!("visual_effects.json: teleport: {e}"))?;
        }
        Ok(tables)
    }
}

impl Tables {
    pub fn action(&self, name: &str) -> StatusRule {
        self.actions.get(name).copied().unwrap_or_default()
    }
    pub fn reaction(&self, reaction: Reaction) -> StatusRule {
        self.reactions[reaction as usize]
    }
}

/// Percent that the mission items of a dispatched mission add to the player's side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClanBonus {
    pub attack: i32,
    pub defense: i32,
    pub magic_power: i32,
    pub magic_resistance: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    /// Who the unit is, as a job: the same as `job` for ordinary units, a number without values of its own for the
    /// people of the story who can change job, and a job with its own values for the others.
    pub base_job: u16,
    pub job: u16,
    /// Index in `RACES`, from 1.
    #[serde(default)]
    pub race: u8,
    pub level: i32,
    pub experience: i32,
    /// On the side against the player.
    pub enemy: bool,
    /// The judge and who else takes part for nobody.
    pub neutral: bool,
    /// Left the battle, as after a capture.
    pub gone: bool,
    /// An enemy that has to fall for the victory.
    pub goal: bool,
    pub guest: bool,
    pub leader: bool,
    /// Undead by nature.
    pub undead: bool,
    /// No blow hurts it, as Llednar in some battles.
    pub unhurt: bool,
    pub hp: i32,
    pub max_hp: i32,
    pub mp: i32,
    pub max_mp: i32,
    pub speed: i32,
    pub attack: i32,
    pub defense: i32,
    pub magic_power: i32,
    pub magic_resistance: i32,
    pub affinities: [Affinity; 8],
    pub items: [u16; 5],
    pub reaction: Option<Reaction>,
    pub support: Option<Support>,
    pub statuses: Statuses,
    /// Turns that are left of each status of `TIMED`.
    pub turns: [u8; TIMED.len()],
    /// Fell with Auto-Life, so it stands up again after the action.
    pub rises: bool,
    /// Number of the unit in this battle, and that of whom it covers or is controlled by.
    pub slot: u8,
    pub bound_to: u8,
    pub cell: Cell,
    /// 0 down the y axis, then clockwise as `FACINGS`.
    pub facing: u8,
    /// Charge and what the last normalization took from it.
    pub charge: i32,
    pub carry: i32,
    /// Judge points, up to 10.
    #[serde(default)]
    pub jp: i32,
    /// How many fell by this unit in this battle.
    #[serde(default)]
    pub defeated: i32,
    /// The abilities that it can use, of its own job and of its second one.
    #[serde(default)]
    pub abilities: [Vec<u16>; 2],
    /// How often Parley made this unit leave a battle. An enemy's Parley succeeds more often with it.
    #[serde(default)]
    pub parleyed: i32,
    /// The last two units, by their number, whom its blows did not hit. The computer is more careful with them.
    #[serde(default)]
    pub missed: Vec<u8>,
}

/// The statuses that end after a number of turns. That of `zombie` counts until a fallen one rises again.
pub const TIMED: [Status; 14] = [
    Status::zombie,
    Status::doom,
    Status::haste,
    Status::slow,
    Status::stop,
    Status::shell,
    Status::protect,
    Status::sleep,
    Status::silence,
    Status::confuse,
    Status::charm,
    Status::immobilize,
    Status::disable,
    Status::addle,
];

pub const FACINGS: [Cell; 4] = [(0, 1), (-1, 0), (0, -1), (1, 0)];

/// The facing from one cell to another: along x unless y is the longer way.
pub fn towards(from: Cell, to: Cell) -> u8 {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let step = if dx.abs() >= dy.abs() { (dx.signum(), 0) } else { (0, dy.signum()) };
    FACINGS.iter().position(|f| *f == step).unwrap_or(0) as u8
}

/// Multiplies by a fraction of 256, rounding down as the original does.
fn scale(value: i32, factor: i32) -> i32 {
    value * factor >> 8
}

impl Unit {
    /// Reads the 0x108-byte record that the original keeps of a unit in battle. Only for comparisons with it: the
    /// records hold numbers of the original's tables.
    pub fn from_record(r: &[u8]) -> Option<Self> {
        if r.len() < 0x108 {
            return None;
        }
        let half = |at: usize| i32::from(i16::from_le_bytes([r[at], r[at + 1]]));
        let flags = half(0x28);
        let affinity = |at: usize| {
            [Affinity::Weak, Affinity::Normal, Affinity::Nullify, Affinity::Absorb, Affinity::Halve]
                .get(r[at] as usize)
                .copied()
                .unwrap_or_default()
        };
        Some(Self {
            base_job: r[5].into(),
            job: r[7].into(),
            race: r[6],
            level: r[9].into(),
            experience: r[0xa].into(),
            enemy: flags & 0x8000 != 0,
            neutral: flags & 0x1000 != 0,
            gone: r[0xed] & 0x40 != 0,
            goal: true,
            guest: flags & 0x2000 != 0,
            leader: flags & 0x4000 != 0,
            undead: flags & 0x0800 != 0,
            unhurt: false,
            hp: half(0x18),
            max_hp: half(0x1a),
            mp: half(0x1c),
            max_mp: half(0x1e),
            attack: half(0x20),
            defense: half(0x22),
            magic_power: half(0x24),
            magic_resistance: half(0x26),
            speed: half(0xd2),
            affinities: std::array::from_fn(|i| affinity(0xd + i)),
            items: std::array::from_fn(|i| half(0x2a + 2 * i) as u16),
            reaction: None,
            support: None,
            statuses: Statuses(u64::from_le_bytes(r[0xe8..0xf0].try_into().ok()?) & (1 << STATUSES.len()) - 1),
            turns: std::array::from_fn(|i| r[0xd8 + i]),
            rises: false,
            slot: *r.get(0x104)?,
            bound_to: r[0xe6],
            cell: (r[0xf6].into(), r[0xf7].into()),
            facing: r[0xf8],
            charge: half(0xd0),
            carry: half(0xd4),
            jp: half(0xd6),
            defeated: r[0xf1].into(),
            parleyed: r[0xf4].into(),
            missed: [r[0xe7] & 15, r[0xe7] >> 4].into_iter().filter(|slot| *slot != 15).collect(),
            abilities: Default::default(),
        })
    }

    pub fn has(&self, status: Status) -> bool {
        self.statuses.has(status)
    }
    pub fn fallen(&self) -> bool {
        self.hp == 0
    }
    pub fn zombie(&self) -> bool {
        self.undead || self.has(Status::zombie)
    }
    /// The statuses as the rules see them: whoever is undead by nature counts as a zombie.
    pub fn statuses_for_rules(&self) -> Statuses {
        let mut statuses = self.statuses;
        if self.undead {
            statuses.add(Status::zombie);
        }
        if self.fallen() {
            statuses.add(Status::knocked_out);
        }
        statuses
    }
    /// One of the player's own units, who share their gil.
    pub fn in_clan(&self) -> bool {
        !self.enemy && !self.guest && !self.neutral
    }
    pub fn monster(&self) -> bool {
        self.race().is_some_and(|race| RACES.iter().position(|r| *r == race).is_some_and(|at| (5..18).contains(&at)))
    }
    pub fn race(&self) -> Option<&'static str> {
        RACES.get(usize::from(self.race).wrapping_sub(1)).copied()
    }
    /// Fallen, petrified, stopped or asleep.
    pub fn helpless(&self) -> bool {
        self.fallen() || self.has(Status::petrify) || self.has(Status::stop) || self.has(Status::sleep)
    }
    /// Whether the unit can do anything in its turn.
    pub fn can_act(&self) -> bool {
        !self.helpless() && !self.gone && !self.has(Status::hibernate)
    }
    /// 1 fallen, 2 in danger, 3 well
    pub fn condition(&self) -> u8 {
        match () {
            () if self.fallen() => 1,
            () if self.has(Status::petrify) => 3,
            () if self.hp <= self.max_hp >> 2 => 2,
            () => 3,
        }
    }
    /// The job whose values count: the base job when it has values, otherwise the one of now.
    pub fn values<'a>(&self, tables: &'a Tables) -> Option<&'a Job> {
        tables.jobs.get(&self.base_job).or_else(|| tables.jobs.get(&self.job))
    }
    /// How the unit moves: its job and what it wears.
    pub fn mover(&self, tables: &Tables) -> Mover {
        let mut mover = self.values(tables).map(|j| j.mover.clone()).unwrap_or_default();
        // Before the shoes: a frog in Fairy Shoes still teleports.
        if self.has(Status::frog) {
            mover.mode = "walk".into();
        }
        for item in self.worn(tables) {
            mover.wear(item.moves, item.jump, item.ability_set);
        }
        mover
    }
    /// What falling does to the statuses: only Frog and Zombie stay. An undead rises again after three turns.
    pub fn fall(&mut self) {
        self.rises |= self.has(Status::auto_life);
        self.statuses.0 &= Statuses::of(Status::knocked_out).0 | Statuses::of(Status::frog).0 | Statuses::of(Status::zombie).0;
        self.turns = [0; TIMED.len()];
        self.bound_to = 0;
        if self.zombie() {
            self.turns[0] = 3;
        }
    }
    /// The unit throws snowballs instead of striking.
    pub fn throws_snow(&self, tables: &Tables) -> bool {
        self.values(tables).is_some_and(|j| j.throws_snow)
    }
    pub fn turns_of(&mut self, status: Status) -> Option<&mut u8> {
        TIMED.iter().position(|s| *s == status).map(|at| &mut self.turns[at])
    }
    /// Ends statuses and what they counted.
    pub fn end(&mut self, statuses: Statuses) {
        self.statuses.0 &= !statuses.0;
        self.forget_turns();
    }
    pub fn forget_turns(&mut self) {
        for (turns, status) in self.turns.iter_mut().zip(TIMED) {
            let counts = if status == Status::zombie { self.hp == 0 } else { self.statuses.has(status) };
            if !counts {
                *turns = 0;
            }
        }
    }
    pub(crate) fn worn<'a>(&'a self, tables: &'a Tables) -> impl Iterator<Item = &'a Item> {
        self.items.iter().filter_map(|id| tables.items.get(id))
    }
    fn worn_sum(&self, tables: &Tables, value: fn(&Item) -> i32) -> i32 {
        self.worn(tables).map(value).sum()
    }

    /// The weapons that strike, the stronger first. Nothing for an unarmed blow, and for a frog.
    pub fn weapons(&self, tables: &Tables) -> Vec<u16> {
        if self.has(Status::frog) {
            return Vec::new();
        }
        let mut all: Vec<u16> =
            self.items.iter().copied().filter(|id| tables.items.get(id).is_some_and(|i| i.weapon)).collect();
        let attack = |id: &u16| tables.items[id].attack;
        if all.len() > 1 && attack(&all[0]) < attack(&all[1]) {
            all.swap(0, 1);
        }
        all
    }

    /// Speed with worn items and statuses: what one tick of the clock adds to the charge.
    pub fn effective_speed(&self, tables: &Tables) -> i32 {
        let mut speed = (self.speed + self.worn_sum(tables, |i| i.speed)).max(0);
        if self.has(Status::speed_down) || self.has(Status::mow_down) {
            speed >>= 1;
        }
        if self.has(Status::haste) {
            speed <<= 1;
        }
        if self.has(Status::slow) {
            speed >>= 1;
        }
        speed
    }

    /// The reaction, when the statuses let it work.
    pub fn ready_reaction(&self, tables: &Tables) -> Option<Reaction> {
        let reaction = self.reaction.filter(|_| !self.fallen())?;
        (!self.statuses.any(tables.reaction(reaction).stopped_by)).then_some(reaction)
    }

    fn evade(&self, tables: &Tables) -> i32 {
        let items = if self.has(Status::frog) { 0 } else { self.worn_sum(tables, |i| i.evade) };
        (self.values(tables).map_or(0, |j| j.evade) + items).clamp(0, 100)
    }

    /// Adds one level. Growth is in tenths: what is left over is the chance of one point more.
    pub fn level_up(&mut self, tables: &Tables, random: &mut Random) -> bool {
        if self.neutral {
            self.level += 1;
            self.experience = 0;
            return true;
        }
        if self.level >= 50 {
            self.experience = 99;
            return false;
        }
        self.level += 1;
        self.experience = 0;
        let growth = self.values(tables).map_or([0; 7], |j| j.growth);
        let values = [
            &mut self.max_hp,
            &mut self.max_mp,
            &mut self.speed,
            &mut self.attack,
            &mut self.defense,
            &mut self.magic_power,
            &mut self.magic_resistance,
        ];
        for (value, growth) in values.into_iter().zip(growth).filter(|(v, _)| **v != 0) {
            *value += growth / 10;
            let rest = growth % 10;
            if rest != 0 && random.next() % 10 < rest {
                *value += 1;
            }
            *value = (*value).min(999);
        }
        true
    }
}

/// Where the attacker stands, seen from the target: 0 in front, 1 and 2 at the sides, 3 behind.
pub fn side(attacker: Cell, target: Cell, facing: u8) -> usize {
    let (dx, dy) = (attacker.0 - target.0, attacker.1 - target.1);
    [0, 3, 1, 2]
        .into_iter()
        .position(|turn| {
            let (x, y) = FACINGS[(facing as usize + turn) % 4];
            let (along, across) = if x == 0 { (dy, dx) } else { (dx, dy) };
            along * (x + y) >= 0 && across.abs() <= along.abs()
        })
        .unwrap_or(0)
}

/// Chance that a Fight blow hits, before what `battle` adds for the player's side. `reaction` is that of the target
/// when it may react now.
pub fn fight_chance(attacker: &Unit, target: &Unit, tables: &Tables, weapon: Option<&Item>, reaction: Option<Reaction>) -> i32 {
    use Status::*;
    if target.fallen() || [petrify, hibernate, stop, sleep, expert_guard].into_iter().any(|s| target.has(s)) {
        return 100;
    }
    let arrow = weapon.is_some_and(|w| matches!(w.kind, Kind::Bow | Kind::Greatbow));
    match reaction {
        // These come before everything else, Mow Down too.
        Some(Reaction::Strikeback | Reaction::Reflex) => return 0,
        Some(Reaction::BlockArrows) if arrow => return 0,
        _ => {}
    }
    if target.has(mow_down) {
        return 100;
    }
    let mut evade = target.evade(tables) / [1, 2, 2, 4][side(attacker.cell, target.cell, target.facing)];
    if target.has(blind) {
        evade -= 20;
    }
    if target.has(confuse) {
        evade -= 10;
    }
    if attacker.has(blind) {
        evade += 50;
    }
    if attacker.support == Some(Support::Concentrate) {
        evade -= 50;
    }
    100 - evade.clamp(5, 95)
}

/// Chance that a blow is a hard one, which also pushes the target away.
pub fn critical_chance(attacker: &Unit, tables: &Tables) -> i32 {
    let evade = attacker.values(tables).map_or(0, |j| j.evade);
    (evade / 10 + if attacker.has(Status::advice) { 30 } else { 0 }).clamp(0, 100)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    Normal,
    Critical,
    /// Without chance, for previews and for reactions that ask whether a blow hurts.
    Average,
}

/// The story people who can change job have an empty record, without a name, that the export leaves out: 80, 81, 82 and
/// 85. This is the only value in all four.
const STORY_UNARMED: i32 = 10;

fn weapon_attack(unit: &Unit, tables: &Tables, weapon: Option<&Item>) -> i32 {
    weapon.map_or_else(|| tables.jobs.get(&unit.base_job).map_or(STORY_UNARMED, |j| j.unarmed_attack), |w| w.attack)
}

/// Magic power of everything worn.
fn magic_of_items(unit: &Unit, tables: &Tables) -> i32 {
    if unit.has(Status::frog) { 0 } else { unit.worn_sum(tables, |i| i.magic_power) }
}

/// The weapon that strikes and whatever else is worn, but not a second weapon.
fn attack_of_items(unit: &Unit, tables: &Tables, weapon: Option<&Item>) -> i32 {
    if unit.has(Status::frog) {
        return 0;
    }
    weapon_attack(unit, tables, weapon) + unit.worn(tables).filter(|i| !i.weapon).map(|i| i.attack).sum::<i32>()
}

fn affinity(attacker: &Unit, target: &Unit, tables: &Tables, element: usize) -> Affinity {
    let mut affinity = target.affinities[element];
    // The best of what the target wears decides in place of its own.
    let best = [("absorb", Affinity::Absorb), ("nullify", Affinity::Nullify), ("halve", Affinity::Halve), ("weak", Affinity::Weak)]
        .into_iter()
        .find(|(effect, _)| {
            let effect = format!("{effect}_{}", ELEMENTS[element]);
            target.worn(tables).any(|i| i.has(&effect))
        });
    if let Some((_, worn)) = best {
        affinity = worn;
    }
    // The original remembers which boosts it counted only for the first three elements; others add up.
    let boost = format!("boost_{}", ELEMENTS[element]);
    let mut boosts = attacker.worn(tables).filter(|i| i.has(&boost)).count();
    if element < 3 {
        boosts = boosts.min(1);
    }
    if attacker.support == Some(Support::Geomancy) {
        boosts += 1;
    }
    (0..boosts).fold(affinity, |a, _| a.worse())
}

/// What does the damage.
#[derive(Clone, Copy, Debug, Default)]
pub struct Force<'a> {
    pub weapon: Option<&'a Item>,
    /// Nothing for a Fight blow.
    pub ability: Option<&'a Ability>,
    pub style: Style,
    /// Bonecrusher strikes harder.
    pub half_more: bool,
}

/// Attack or magic power of a unit for an ability, without what it wears.
pub(crate) fn power_of(unit: &Unit, force: Force, bonus: &ClanBonus) -> i32 {
    use Status::*;
    let physical = force.ability.is_none_or(|a| a.physical);
    let mut power = if physical { unit.attack } else { unit.magic_power };
    if !unit.enemy {
        power += power * if physical { bonus.attack } else { bonus.magic_power } / 100;
    }
    match unit.support {
        Some(Support::WeaponAttack) if physical => power = scale(power, 0x133),
        Some(Support::MagicPower) if !physical => power = scale(power, 0x133),
        Some(Support::TurboMp) if force.ability.is_some_and(|a| a.mp_cost != 0) => power = scale(power, 0x14c),
        Some(Support::Doublehand) if force.ability.is_none() && force.weapon.is_some_and(|w| w.one_hand) => {
            power = scale(power, 0x133)
        }
        _ => {}
    }
    let of_attack = [(berserk, 0x133), (frog, 25), (boost, 0x180), (attack_up, 0x119), (attack_down, 0xe6)];
    let of_magic = [(frog, 25), (magic_up, 0x119), (magic_down, 0xe6)];
    for &(status, factor) in if physical { &of_attack[..] } else { &of_magic[..] } {
        if unit.has(status) {
            power = scale(power, factor);
        }
    }
    power
}

/// Magic resistance of a unit, without what it wears and without its statuses.
pub(crate) fn resistance_of(unit: &Unit, bonus: &ClanBonus) -> i32 {
    unit.magic_resistance + if unit.enemy { 0 } else { unit.magic_resistance * bonus.magic_resistance / 100 }
}

/// Damage of a Fight blow. Negative when it heals.
pub fn fight_damage(
    attacker: &Unit,
    target: &Unit,
    tables: &Tables,
    weapon: Option<&Item>,
    bonus: &ClanBonus,
    half_more: bool,
    blow: Blow,
    random: &mut Random,
) -> i32 {
    damage(attacker, target, tables, Force { weapon, half_more, ..Force::default() }, bonus, blow, random)
}

/// Damage of a blow or of an ability (`08133AC0`). Negative when it heals.
pub fn damage(
    attacker: &Unit,
    target: &Unit,
    tables: &Tables,
    force: Force,
    bonus: &ClanBonus,
    blow: Blow,
    random: &mut Random,
) -> i32 {
    use Status::*;
    let Force { weapon, ability, .. } = force;
    let physical = ability.is_none_or(|a| a.physical);
    let with_weapon = ability.is_none_or(Ability::with_weapon);
    let mut attack = power_of(attacker, force, bonus);
    if ability.is_some_and(|a| a.twice_for_monsters) && target.monster() {
        attack *= 2;
    }
    attack += if physical { attack_of_items(attacker, tables, weapon) } else { magic_of_items(attacker, tables) };
    attack = attack.min(999);

    let mut defense = if physical {
        target.defense + if target.enemy { 0 } else { target.defense * bonus.defense / 100 }
    } else {
        resistance_of(target, bonus)
    };
    if physical && target.support == Some(Support::WeaponDefense) {
        defense = scale(defense, 0x166);
    }
    let shield = if physical {
        [(protect, 0x166), (defense_up, 0x166), (defense_down, 0xb3)]
    } else {
        [(shell, 0x166), (resistance_up, 0x166), (resistance_down, 0xb3)]
    };
    for (status, factor) in [shield[0], (petrify, 0x1cc), (frog, 25), (defend, 0x166), shield[1], shield[2]] {
        if target.has(status) {
            defense = scale(defense, factor);
        }
    }
    if !target.has(frog) {
        defense += target.worn_sum(tables, if physical { |i| i.defense } else { |i| i.magic_resistance });
    }
    defense = defense.min(999);

    let mut damage = (attack - (defense >> 1)).max(1);
    damage *= match (force.style, ability) {
        (Style::Thrown, _) => scale(weapon_attack(attacker, tables, weapon), 0x180),
        (Style::Hurled, _) => {
            let attack = weapon_attack(attacker, tables, weapon);
            if blow == Blow::Average { attack } else { scale(attack, 0x100 + random.next() % 0x101) }
        }
        (_, Some(ability)) if !with_weapon => ability.power,
        _ => attack_of_items(attacker, tables, weapon),
    };
    damage = (damage / 100).max(1);
    let element = match ability {
        Some(ability) => ability.element.or(weapon.filter(|_| with_weapon).and_then(|w| w.element)),
        None => weapon.and_then(|w| w.element),
    };
    if let Some(element) = element {
        damage = match affinity(attacker, target, tables, element) {
            Affinity::Weak => scale(damage, 0x180),
            Affinity::Normal => damage,
            Affinity::Nullify => 0,
            Affinity::Absorb => -damage,
            Affinity::Halve => damage >> 1,
        };
    }
    if blow == Blow::Critical {
        damage = scale(damage, 0x180);
    }
    if target.has(expert_guard) {
        damage = 0;
    }
    if blow != Blow::Average {
        let tenth = damage / 10;
        damage += random.next() % (2 * tenth + 1) - tenth;
    }
    if force.half_more {
        damage = scale(damage, 0x180);
    }
    if with_weapon && drains(weapon) && target.zombie() {
        damage = -damage;
    }
    if with_weapon && weapon.is_some_and(|w| w.has("heal_target")) {
        damage = -damage;
    }
    if ability.is_none() && target.unhurt {
        damage = damage.min(0);
    }
    damage.clamp(-999, 999)
}

pub fn drains(weapon: Option<&Item>) -> bool {
    weapon.is_some_and(|w| w.has("drain_hp"))
}

pub fn ends_doom(weapon: Option<&Item>) -> bool {
    weapon.is_some_and(|w| w.has("remove_doom"))
}

/// Whether a weapon strikes from one cell to another. `rise` is the height of the target above the attacker and
/// `middle` that of the cell between them, for a spear two cells away.
pub fn reaches(unit: &Unit, tables: &Tables, weapon: Option<&Item>, to: Cell, rise: i32, middle: Option<i32>) -> bool {
    let (dx, dy) = ((to.0 - unit.cell.0).abs(), (to.1 - unit.cell.1).abs());
    let distance = dx + dy;
    if unit.throws_snow(tables) {
        return distance <= 4;
    }
    match weapon.map_or(Kind::Other, |w| w.kind) {
        Kind::Bow | Kind::Greatbow | Kind::Gun => distance <= weapon.map_or(1, |w| w.range),
        Kind::Spear if distance <= 1 => (-4..=3).contains(&rise),
        Kind::Spear if distance == 2 && (dx == 0 || dy == 0) => match middle {
            Some(..=-1) => (-3..=2).contains(&rise),
            Some(0) => (-2..=2).contains(&rise),
            Some(1) => (-1..=2).contains(&rise),
            Some(2) => (1..=2).contains(&rise),
            Some(3) => rise == 2,
            _ => false,
        },
        Kind::Spear => false,
        _ => distance <= 1 && (-3..=2).contains(&rise),
    }
}

/// HP that Regen gives at the start of a turn.
pub fn regen_amount(unit: &Unit, bonus: &ClanBonus, random: &mut Random) -> i32 {
    let mut resistance = unit.magic_resistance;
    if !unit.enemy {
        resistance += resistance * bonus.magic_resistance / 100;
    }
    ((unit.max_mp + resistance) / 16 - 5 + random.next() % 11).max(1)
}

/// HP that Poison takes at the start of a turn.
pub fn poison_amount(unit: &Unit, random: &mut Random) -> i32 {
    (unit.max_hp / 8 - 5 + random.next() % 11).max(1)
}

/// HP that a fall takes. `drop` is how much lower the unit lands.
pub fn fall_amount(unit: &Unit, mover: &Mover, drop: i32) -> i32 {
    let descent = mover.jump + 1;
    let light = mover.mode == "fly" || matches!(mover.class.as_str(), "hover" | "climb");
    if light || unit.has(Status::expert_guard) || descent >= drop {
        return 0;
    }
    (drop - descent) * unit.max_hp >> 3
}

/// Experience of one action against one target.
pub fn experience(attacker: &Unit, target: &Unit) -> i32 {
    // The great enemies and the people of some scenes do not learn.
    if attacker.job > 82 {
        return 0;
    }
    let gain = ((target.level - attacker.level) * 2 + 10).clamp(1, 100);
    if attacker.level >= 50 && attacker.experience + gain >= 100 {
        return 99 - attacker.experience;
    }
    gain
}
