//! Editable jobs, abilities and missions: named bit fields of fixed-size records, and
//! compilation of edits into asset-pack segments. Format and rules: docs/asset_pack.md.
use super::item_assets::ELEMENTS;
use super::new_item_assets;
use super::{conditional_records8, event_records12, metadata14, metadata16, metadata28, metadata52, mission_records70, parameter_records27, records4, text_assets};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Flag(bool),
    Number(i64),
    Text(String),
    List(Vec<String>),
}

/// Fields of one record in an edit; absent ones keep their original value.
pub type Edit = BTreeMap<String, Value>;
/// Record number to edit.
pub type RecordEdits = BTreeMap<usize, Edit>;

/// Exported fields, in table order.
#[derive(Debug)]
pub struct Fields(pub Vec<(&'static str, Value)>);
impl Serialize for Fields {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(name, value)| (name, value)))
    }
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    /// Any value that fits; stored divided by the factor.
    Number(u32),
    /// Reference or bounded quantity: larger values have no data behind them.
    UpTo(u32),
    /// A code: only values that some original record uses.
    Code,
    /// Quest item number; stored minus 375, with 0 for none.
    QuestItem,
    /// Signed byte.
    Signed,
    /// Item given as a reward: a number, or one of the eight random lists.
    RewardItem,
    /// Law card given as a reward: 0 for none, or "random".
    RewardCard,
    /// What two clans exchange: an item, a quest item, a law card or gil.
    Goods,
    /// Who speaks: a job, or a story character.
    Speaker,
    Flag,
    /// On or off; on is stored as the row of the record, counted from 1.
    Row,
    Names(&'static [&'static str]),
    /// Names for a few codes that do not follow each other.
    Codes(&'static [(u32, &'static str)]),
    /// The same, with numbers for the other codes of the original records. Numbers stay valid for
    /// the named ones too, because earlier exports wrote them.
    Named(&'static [(u32, &'static str)]),
    /// A quantity up to the first number, and names for a few codes above it.
    Reach(u32, &'static [(u32, &'static str)]),
}
use Kind::*;

/// Read at 0809AF2C, which prepares the cells a unit can reach.
const MOVEMENT_MODES: &[(u32, &str)] = &[(0, "none"), (1, "walk"), (2, "fly"), (3, "teleport")];
const MOVEMENT_CLASSES: &[(u32, &str)] = &[(0, "none"), (1, "dry"), (2, "wade"), (3, "water_walk"), (4, "hover"), (5, "climb")];
const TARGETING_MODES: &[(u32, &str)] =
    &[(0, "none"), (1, "cursor"), (2, "everyone"), (3, "around_user"), (4, "breath"), (5, "pierce"), (6, "line"), (7, "rush")];

/// Routines at 083AD638: whether a unit takes the effect.
const EFFECT_TARGETS: &[(u32, &str)] = &[
    (0, "none"), (2, "blade_holders"), (3, "tossed_side"), (4, "tossed_side_not_undead"), (5, "fallen_not_undead"),
    (6, "user"), (8, "anyone"), (9, "level_digit_of_user_not_undead"), (10, "level_digit_of_user_undead"),
    (11, "level_multiple_of_3"), (12, "level_multiple_of_5_not_undead"), (13, "level_multiple_of_5_undead"),
    (14, "level_digit_of_day"), (15, "enemies"), (16, "enemy_people"), (17, "allies"), (18, "others"),
    (19, "not_undead"), (20, "people"), (21, "not_dragons"), (22, "undead"), (23, "monsters"), (24, "dragons"),
    (25, "coverable_allies"), (26, "soul_monsters"), (27, "not_judges"), (28, "judges"),
];
/// Routines at 083AD7E4: what happens to it.
pub(super) const EFFECT_ACTIONS: &[(u32, &str)] = &[
    (0, "none"), (1, "reset_turn"), (2, "quicken"), (3, "raise_all_stats"), (4, "doom_archer"), (5, "swap_hp_mp"),
    (6, "reduce_hp"), (7, "add_jp"), (8, "damage_mp"), (9, "restore_mp"), (10, "astra"), (11, "cure"), (12, "frog"),
    (13, "cure_frog"), (14, "cover"), (15, "pay_gil"), (16, "draw_weapon"), (17, "advice"), (18, "change_element"),
    (19, "stop"), (20, "speed_down"), (21, "damage"), (22, "disable"), (23, "cure_disable"), (24, "immobilize"),
    (25, "cure_immobilize"), (26, "push"), (27, "berserk"), (28, "hastebreak"), (29, "aim_vitals"), (30, "acid"),
    (31, "regen"), (32, "reflect"), (33, "auto_life"), (34, "reveal"), (35, "blind"), (36, "cure_blind"),
    (37, "mow_down"), (38, "restore_hp"), (39, "revive_fully"), (40, "steal_money"), (41, "confuse"), (42, "doom"),
    (43, "bad_breath"), (44, "remove"), (45, "sleep"), (46, "petrify"), (47, "cure_petrify"), (48, "lower_defenses"),
    (49, "destroy_armor"), (50, "kill"), (51, "slow"), (52, "haste"), (53, "dispel"), (54, "soundwave"),
    (55, "expert_guard"), (56, "silence"), (57, "cure_silence"), (58, "hibernate"), (59, "steal"), (60, "conceal"),
    (61, "poison"), (62, "cure_poison"), (63, "zombie"), (64, "cure_zombie"), (65, "munch"), (66, "destroy_weapon"),
    (67, "drop_weapon"), (68, "revive"), (69, "attack_down"), (70, "boost"), (71, "addle"), (72, "defense_down"),
    (73, "defense_up"), (74, "capture"), (75, "hurl"), (76, "magic_down"), (77, "resistance_down"),
    (78, "resistance_up"), (79, "cure_all"), (80, "charm"), (81, "change_law"), (82, "protect"), (83, "shell"),
    (84, "defend"), (86, "control"), (87, "morph"), (88, "abate"), (89, "bind"), (90, "give_jp"),
    (91, "clear_yellow_card"), (92, "yellow_card"),
];
/// Routines at 083AD6AC. The other codes do the same as 1 (2, 17, 20, 27, 28) or 4 (5, 6).
const EFFECT_CHANCES: &[(u32, &str)] = &[
    (0, "never"), (1, "always"), (3, "hit_near_death"), (4, "if_first_hit"), (7, "if_second_hit"), (8, "remove"),
    (9, "gaze"), (10, "hit"), (11, "hit_doubled"), (12, "hit_halved"), (13, "hit_thrown"), (14, "steal"),
    (15, "steal_ability"), (16, "destroy"), (18, "drop_weapon"), (19, "capture"), (21, "status"),
    (22, "support_not_protected"), (23, "support"), (24, "status_if_first_hit"), (25, "status_if_second_hit"),
    (26, "status_halved"), (29, "status_any"), (30, "morph"), (31, "hit_not_protected"),
];
/// Routines at 083AD72C; 14 does the same as 3. Codes 28 and 29 are not used.
const EFFECT_AMOUNTS: &[(u32, &str)] = &[
    (0, "none"), (1, "jp"), (2, "fixed_30"), (3, "fixed_999"), (4, "half_hp"), (5, "quarter_hp"), (6, "steal_jp"),
    (7, "steal_accessory"), (8, "steal_ability"), (9, "steal_gil"), (10, "damage_x4"), (11, "random_part_of_hp"),
    (12, "damage_random"), (13, "gil_by_max_hp"), (15, "steal_armor"), (16, "steal_helmet"),
    (17, "steal_exp"), (18, "same_as_before"), (19, "quarter_of_before"), (20, "max_hp"), (21, "nine_tenths_of_hp"),
    (22, "max_mp"), (23, "defeated_x10"), (24, "damage_slight"), (25, "hp_of_user"), (26, "lost_hp_of_user"),
    (27, "steal_shield"), (30, "damage"), (31, "damage_x2"), (32, "gil_by_damage"), (33, "damage_to_mp"),
    (34, "fixed_80"), (35, "healing"), (36, "thrown_item"), (37, "steal_weapon"), (38, "hurled_item"), (39, "drain"),
    (40, "full_hp"), (41, "half_of_full_hp"), (42, "recoil"), (43, "damage_x3"), (44, "damage_half"),
];

pub(super) struct Field {
    pub name: &'static str,
    byte: usize,
    shift: u32,
    width: u32,
    kind: Kind,
}
pub(super) const fn bits(name: &'static str, byte: usize, shift: u32, width: u32, kind: Kind) -> Field {
    Field { name, byte, shift, width, kind }
}
pub(super) const fn byte(name: &'static str, at: usize, kind: Kind) -> Field {
    bits(name, at, 0, 8, kind)
}
pub(super) const fn flag(name: &'static str, byte: usize, bit: u32) -> Field {
    bits(name, byte, bit, 1, Flag)
}

impl Field {
    fn get(&self, record: &[u8]) -> u32 {
        let high = record.get(self.byte + 1).copied().unwrap_or(0);
        u32::from(u16::from_le_bytes([record[self.byte], high])) >> self.shift & self.mask()
    }
    pub(super) fn set(&self, record: &mut [u8], value: u32) {
        let mask = self.mask() << self.shift;
        let value = value << self.shift;
        for i in 0..2 {
            let (mask, value) = ((mask >> (8 * i)) as u8, (value >> (8 * i)) as u8);
            if mask != 0 {
                record[self.byte + i] = record[self.byte + i] & !mask | value;
            }
        }
    }
    fn mask(&self) -> u32 {
        (1 << self.width) - 1
    }
    pub(super) fn read(&self, record: &[u8]) -> Result<Value, String> {
        let raw = self.get(record);
        Ok(match self.kind {
            Number(factor) => Value::Number((raw * factor).into()),
            UpTo(_) | Code => Value::Number(raw.into()),
            Named(codes) | Reach(_, codes) => match codes.iter().find(|c| c.0 == raw) {
                Some((_, name)) => Value::Text((*name).into()),
                None => Value::Number(raw.into()),
            },
            QuestItem => Value::Number(if raw == 0 { 0 } else { raw + 375 }.into()),
            Signed => Value::Number((raw as u8 as i8).into()),
            RewardItem if raw == 0xffff => Value::Text("random_mythril".into()),
            RewardItem if raw > 0xfff0 => Value::Text(format!("random_{}", raw - 0xfff0)),
            RewardCard if raw == 0xff => Value::Text("random".into()),
            Goods if raw == GIL => Value::Text("gil".into()),
            Goods if raw & CARD != 0 => Value::Text(format!("law_card_{}", raw & !CARD)),
            Speaker if raw == 0 => Value::Text("none".into()),
            Speaker if raw < FIRST_CHARACTER => Value::Text(format!("job_{raw:04}")),
            Speaker => Value::Text(format!("character_{:04}", raw - FIRST_CHARACTER)),
            RewardItem | RewardCard | Goods => Value::Number(raw.into()),
            Flag | Row => Value::Flag(raw != 0),
            Codes(codes) => Value::Text(
                codes.iter().find(|c| c.0 == raw).ok_or_else(|| format!("{}: unknown code {raw}", self.name))?.1.into(),
            ),
            Names(names) => Value::Text(
                names.get(raw as usize).ok_or_else(|| format!("{}: unknown code {raw}", self.name))?.to_string(),
            ),
        })
    }
    /// Where the value is, and its words with their numbers, for the test of published names.
    #[cfg(test)]
    pub(super) fn published(&self) -> (String, Vec<(u32, &'static str)>) {
        let kind = match self.kind {
            Number(factor) => format!("number x{factor}"),
            UpTo(_) => "number".into(),
            Code => "code".into(),
            QuestItem => "quest item".into(),
            Signed => "signed".into(),
            RewardItem => "reward item".into(),
            RewardCard => "reward card".into(),
            Goods => "goods".into(),
            Speaker => "speaker".into(),
            Flag => "flag".into(),
            Row => "row or off".into(),
            Names(_) | Codes(_) => "word".into(),
            Named(_) | Reach(..) => "number or word".into(),
        };
        let words = match self.kind {
            Names(words) => words.iter().enumerate().map(|(code, word)| (code as u32, *word)).collect(),
            Codes(words) | Named(words) | Reach(_, words) => words.to_vec(),
            _ => Vec::new(),
        };
        (format!("{kind} at {:02x}:{} width {}", self.byte, self.shift, self.width), words)
    }
    /// Raw field value for an edit, or the reason it cannot be stored.
    pub(super) fn parse(&self, value: &Value, original: &dyn Fn() -> BTreeSet<u32>) -> Result<u32, String> {
        let number = |top: u32| match value {
            Value::Number(n) if (0..=i64::from(top)).contains(n) => Ok(*n as u32),
            _ => Err(format!("must be a number from 0 to {top}")),
        };
        match self.kind {
            Number(factor) => {
                let n = number(self.mask() * factor)?;
                if n % factor != 0 {
                    return Err(format!("must be a multiple of {factor}"));
                }
                Ok(n / factor)
            }
            UpTo(top) => number(top),
            Code => {
                let known = original();
                number(u32::MAX).ok().filter(|n| known.contains(n)).ok_or_else(|| {
                    let list: Vec<_> = known.iter().map(u32::to_string).collect();
                    format!("must be one of {}", list.join(", "))
                })
            }
            QuestItem => match number(375 + self.mask())? {
                0 => Ok(0),
                n @ 376.. => Ok(n - 375),
                _ => Err("must be 0 or a quest item from 376".into()),
            },
            Signed => match value {
                Value::Number(n) => i8::try_from(*n).ok(),
                _ => None,
            }
            .map(|n| u32::from(n as u8))
            .ok_or_else(|| "must be a number from -128 to 127".into()),
            RewardItem => match value {
                Value::Text(text) if text == "random_mythril" => Ok(0xffff),
                Value::Text(text) => ["1", "2", "3", "4", "5", "6", "7"]
                    .iter()
                    .position(|n| text.strip_prefix("random_") == Some(n))
                    .map(|i| 0xfff1 + i as u32)
                    .ok_or_else(|| "must be an item, random_1 to random_7 or random_mythril".into()),
                _ => number(LAST_ITEM).or_else(|error| number(u32::MAX).ok().filter(|item| new_item_assets::can_be_given(*item)).ok_or(error)),
            },
            RewardCard => match value {
                Value::Text(text) if text == "random" => Ok(0xff),
                Value::Text(_) => Err("must be a card number or random".into()),
                _ => number(original().into_iter().filter(|n| *n != 0xff).max().unwrap_or(0)),
            },
            Goods => match value {
                Value::Text(text) if text == "gil" => Ok(GIL),
                Value::Text(text) => text
                    .strip_prefix("law_card_")
                    .and_then(|card| card.parse().ok())
                    .filter(|card| (1..=LAST_CARD).contains(card))
                    .map(|card| CARD | card)
                    .ok_or_else(|| format!("must be gil, an item, or law_card_1 to law_card_{LAST_CARD}")),
                _ => number(LAST_ITEM),
            },
            Speaker => {
                let parse = |text: &str| {
                    let after = |prefix, first: u32, range: std::ops::RangeInclusive<u32>| {
                        let digits = text.strip_prefix(prefix)?;
                        let id = digits.parse().ok().filter(|id| range.contains(id) && format!("{id:04}") == digits)?;
                        Some(first + id)
                    };
                    let people = u32::from(metadata14::FIRST_ID)..=metadata14::RECORD_COUNT as u32 + 1;
                    (text == "none").then_some(0).or_else(|| after("job_", 0, 1..=LAST_JOB)).or_else(|| after("character_", FIRST_CHARACTER, people))
                };
                match value {
                    Value::Text(text) => parse(text),
                    _ => None,
                }
                .ok_or_else(|| "must be none, a job like job_0002 or a character like character_0002".into())
            }
            Flag | Row => match value {
                Value::Flag(on) => Ok(u32::from(*on)),
                _ => Err("must be true or false".into()),
            },
            Codes(codes) => match value {
                Value::Text(text) => codes.iter().find(|c| c.1 == text).map(|c| c.0),
                _ => None,
            }
            .ok_or_else(|| {
                format!("must be one of {}", codes.iter().map(|c| c.1).collect::<Vec<_>>().join(", "))
            }),
            Named(codes) | Reach(_, codes) => {
                let named = |n: u32| codes.iter().any(|c| c.0 == n);
                let found = match value {
                    Value::Text(text) => codes.iter().find(|c| c.1 == text).map(|c| c.0),
                    _ => number(u32::MAX).ok().filter(|n| match self.kind {
                        Reach(top, _) => *n <= top || named(*n),
                        _ => named(*n) || original().contains(n),
                    }),
                };
                found.ok_or_else(|| {
                    let mut list: Vec<String> = match self.kind {
                        Reach(top, _) => vec![format!("0 to {top}")],
                        _ => original().into_iter().filter(|n| !named(*n)).map(|n| n.to_string()).collect(),
                    };
                    list.extend(codes.iter().map(|c| c.1.to_string()));
                    format!("must be one of {}", list.join(", "))
                })
            }
            Names(names) => match value {
                Value::Text(text) => names.iter().position(|n| n == text).map(|i| i as u32),
                _ => None,
            }
            .ok_or_else(|| format!("must be one of {}", names.join(", "))),
        }
    }
}

/// The values that a field accepts, for editors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub flag: bool,
    /// Lowest, highest and step.
    pub numbers: Option<(i64, i64, i64)>,
    /// Single numbers without an order.
    pub codes: Vec<i64>,
    pub words: Vec<String>,
    /// Other words have a meaning too, such as `job_0002` or the name of a new effect.
    pub other_words: bool,
}
impl Field {
    fn choice(&self, original: &BTreeSet<u32>) -> Choice {
        let to = |top: u32| Some((0, i64::from(top), 1));
        let words = |codes: &[(u32, &str)]| codes.iter().map(|code| code.1.to_string()).collect();
        let codes = || original.iter().map(|code| i64::from(*code)).collect();
        let plain = Choice::default();
        match self.kind {
            Number(factor) => Choice { numbers: Some((0, i64::from(self.mask() * factor), factor.into())), ..plain },
            UpTo(top) => Choice { numbers: to(top), other_words: self.name.starts_with("effect_"), ..plain },
            Code => Choice { codes: codes(), ..plain },
            QuestItem => Choice { numbers: to(375 + self.mask()), ..plain },
            Signed => Choice { numbers: Some((-128, 127, 1)), ..plain },
            RewardItem => {
                let random = (1..=7).map(|n| format!("random_{n}")).chain(["random_mythril".into()]).collect();
                Choice { numbers: to(*new_item_assets::NUMBERS.end() as u32), words: random, ..plain }
            }
            RewardCard => Choice { numbers: to(LAST_CARD), words: vec!["random".into()], ..plain },
            Goods => Choice { numbers: to(LAST_ITEM), words: vec!["gil".into()], other_words: true, ..plain },
            Speaker => Choice { words: vec!["none".into()], other_words: true, ..plain },
            Flag | Row => Choice { flag: true, ..plain },
            Names(names) => Choice { words: names.iter().map(|name| name.to_string()).collect(), ..plain },
            Codes(named) => Choice { words: words(named), ..plain },
            Named(named) => {
                // Numbers stay valid for the named ones too.
                let all: BTreeSet<i64> = named.iter().map(|code| code.0.into()).chain(codes()).collect();
                Choice { words: words(named), codes: all.into_iter().collect(), ..plain }
            }
            Reach(top, named) => Choice { numbers: to(top), codes: named.iter().map(|code| code.0.into()).collect(), words: words(named), ..plain },
        }
    }
}

/// One editable record table.
pub struct RecordTable {
    /// File name under `data/` and key of the records inside the file.
    pub id: &'static str,
    pub schema: &'static str,
    pub source: u32,
    pub record_bytes: usize,
    pub count: usize,
    /// Text table that holds the record names; each record starts with its entry number.
    pub names: &'static str,
    fields: &'static [Field],
    /// Bits the game's records use that are not editable, as (byte, bit mask, reason).
    pub omitted: &'static [(usize, u8, &'static str)],
}

/// Highest story event or counter that an original mission names. The game keeps 1536 events
/// and then byte counters, and does not check the number.
const LAST_EVENT: u32 = 0x6ff;
/// Last quest item; the item numbers after it name other things.
const LAST_ITEM: u32 = 502;
const SKILLS: &[&str] =
    &["none", "combat", "magic", "smithing", "craft", "appraise", "gather", "negotiate", "track"];
/// Rows of the unit palettes, see `palette_assets`.
const UNIT_PALETTES: &[&str] = &["blue", "red", "green"];
const CHANGES: &[&str] = &["none", "add", "subtract", "set"];
/// First row of a list of candidates at 086E92DC, drawn by weight after the mission. The last row
/// of a list offers nobody. `from_items` leaves the choice to the mission items used.
pub(super) const RECRUITS: &[(u32, &str)] = &[
    (0, "from_items"),
    (1, "default"),
    (3, "human"),
    (15, "bangaa"),
    (23, "nu_mou"),
    (32, "viera"),
    (41, "moogle"),
    (50, "fighters"),
    (64, "mages"),
    (80, "skirmishers"),
    (94, "basic_jobs"),
    (111, "advanced_jobs"),
    (138, "eldena"),
    (140, "littlevili"),
    (142, "cheney"),
    (144, "pallanza"),
    (146, "quin"),
    (148, "lini"),
    (150, "ezel"),
    (152, "babus"),
    (154, "ritz"),
    (156, "shara"),
    (158, "cid"),
];
/// 0–4 as the damage code reads them.
const AFFINITIES: &[&str] = &["weak", "normal", "nullify", "absorb", "resist"];

const LAST_PORTRAIT: u32 = 102;
const LAST_PORTRAIT_PALETTE: u32 = 164;

pub const JOBS: RecordTable = RecordTable {
    id: "jobs",
    schema: "ffta-jobs-1",
    source: metadata52::SOURCE_OFFSET,
    record_bytes: metadata52::RECORD_BYTES,
    count: metadata52::RECORD_COUNT,
    names: "strings/names",
    fields: &[
        byte("move", 0x28, UpTo(8)),
        byte("jump", 0x29, UpTo(4)),
        byte("evade", 0x2a, UpTo(100)),
        byte("base_hp", 0x17, Number(1)),
        byte("base_mp", 0x18, Number(1)),
        byte("base_speed", 0x19, Number(1)),
        bits("base_attack", 0x1a, 0, 12, Number(1)),
        bits("base_defense", 0x1b, 4, 12, Number(1)),
        bits("base_magic_power", 0x1d, 0, 12, Number(1)),
        bits("base_magic_resistance", 0x1e, 4, 12, Number(1)),
        byte("growth_hp", 0x20, Number(1)),
        byte("growth_mp", 0x21, Number(1)),
        byte("growth_speed", 0x22, Number(1)),
        byte("growth_attack", 0x23, Number(1)),
        byte("growth_defense", 0x24, Number(1)),
        byte("growth_magic_power", 0x25, Number(1)),
        byte("growth_magic_resistance", 0x26, Number(1)),
        byte("status_defense", 0x16, Number(1)),
        byte("innate_element", 0x11, Names(&ELEMENTS)),
        bits("affinity_fire", 0x12, 3, 3, Names(AFFINITIES)),
        bits("affinity_wind", 0x12, 6, 3, Names(AFFINITIES)),
        bits("affinity_earth", 0x13, 1, 3, Names(AFFINITIES)),
        bits("affinity_water", 0x13, 4, 3, Names(AFFINITIES)),
        bits("affinity_ice", 0x13, 7, 3, Names(AFFINITIES)),
        bits("affinity_lightning", 0x14, 2, 3, Names(AFFINITIES)),
        bits("affinity_holy", 0x14, 5, 3, Names(AFFINITIES)),
        bits("affinity_dark", 0x15, 0, 3, Names(AFFINITIES)),
        byte("equipment_set", 0x2d, UpTo(34)),
        byte("job_requirement", 0x30, UpTo(19)),
        byte("unarmed_attack", 0x33, Number(1)),
        byte("ai_priority", 0x32, UpTo(100)),
        flag("throws_snowballs", 0x31, 2),
        flag("never_turns", 0x31, 1),
        bits("movement_mode", 0x2b, 0, 4, Named(MOVEMENT_MODES)),
        bits("movement_class", 0x2b, 4, 4, Named(MOVEMENT_CLASSES)),
        bits("clan_palette", 0x0b, 0, 4, Names(UNIT_PALETTES)),
        bits("enemy_palette", 0x0b, 4, 4, Names(UNIT_PALETTES)),
        bits("sprite", 0x07, 0, 16, Code),
        bits("alternate_sprite", 0x09, 0, 16, Code),
        byte("portrait", 0x0d, UpTo(LAST_PORTRAIT)),
        byte("portrait_palette", 0x0e, UpTo(LAST_PORTRAIT_PALETTE)),
        byte("enemy_portrait_palette", 0x0f, UpTo(LAST_PORTRAIT_PALETTE)),
    ],
    omitted: &[
        (0x00, 0xff, "name entry"),
        (0x02, 0xff, "number that no known code reads"),
        (0x04, 0xff, "race: it decides the jobs, abilities and equipment a unit can use"),
        (0x05, 0xff, "marker of the four rows that stand for another job"),
        (0x06, 0xff, "kind: 1 person, 2 monster"),
        (0x10, 0xff, "action ability set"),
        (0x27, 0xff, "copy of growth_magic_resistance that no known code reads"),
        (0x2c, 0xff, "used by two rows, not settled"),
        (0x2e, 0xff, "first row of the ability list"),
        (0x2f, 0xff, "last row of the ability list"),
        (0x31, 0xf9, "monster families for Morph"),
    ],
};

pub const ABILITIES: RecordTable = RecordTable {
    id: "abilities",
    schema: "ffta-abilities-1",
    source: metadata28::SOURCE,
    record_bytes: metadata28::RECORD_BYTES,
    count: metadata28::RECORD_COUNT,
    names: "strings/menu_labels",
    fields: &[
        byte("mp_cost", 0x04, Number(1)),
        // The game reads the copy in the race lists, which `ability_assets` writes; seven bits there.
        bits("ap_cost", 0x03, 0, 7, Number(10)),
        byte("power", 0x0b, Number(1)),
        byte("element", 0x02, Names(&ELEMENTS)),
        byte("weapon_required", 0x05, Names(&["none", "any", "spear", "bow"])),
        byte("horizontal_range", 0x06, Reach(15, &[(64, "direction"), (128, "weapon")])),
        byte("vertical_range", 0x07, Reach(63, &[(128, "weapon")])),
        byte("targeting_mode", 0x08, Named(TARGETING_MODES)),
        byte("horizontal_area", 0x09, Named(&[(64, "all"), (128, "line")])),
        byte("vertical_area", 0x0a, UpTo(63)),
        byte("effect_1", 0x0c, UpTo(LAST_EFFECT)),
        byte("effect_2", 0x0d, UpTo(LAST_EFFECT)),
        byte("effect_3", 0x0e, UpTo(LAST_EFFECT)),
        byte("effect_4", 0x0f, UpTo(LAST_EFFECT)),
        flag("self_target", 0x10, 0),
        flag("offensive", 0x10, 5),
        flag("ignore_reaction", 0x10, 6),
        flag("reflectable", 0x10, 7),
        flag("double_cast", 0x11, 0),
        flag("ignore_silence", 0x11, 1),
        flag("beastmaster", 0x11, 2),
        flag("learnable_by_hit", 0x11, 3),
        flag("blocked_by_cover", 0x11, 4),
        flag("ignore_confusion", 0x11, 5),
        flag("stealable", 0x11, 6),
        flag("return_magic", 0x11, 7),
        flag("throw", 0x12, 0),
        flag("absorb_mp_trigger", 0x12, 1),
        flag("physical", 0x12, 2),
        flag("morpher", 0x12, 3),
        flag("allowed_in_link_battle", 0x12, 4),
        byte("announcement", 0x18, Code),
        byte("ai_behavior", 0x19, Code),
        byte("ai_priority", 0x1a, UpTo(100)),
    ],
    omitted: &[
        (0x00, 0xff, "name entry"),
        (0x01, 0xff, "name entry"),
        (0x14, 0xff, "animation"),
        (0x15, 0xff, "animation"),
        (0x16, 0xff, "description entry"),
        (0x17, 0xff, "description entry"),
    ],
};

pub const MISSIONS: RecordTable = RecordTable {
    id: "missions",
    schema: "ffta-missions-1",
    source: mission_records70::SOURCE,
    record_bytes: mission_records70::RECORD_BYTES,
    count: mission_records70::RECORD_COUNT,
    names: "strings/mission_names",
    fields: &[
        bits("rank", 0x03, 4, 3, Number(1)),
        bits("behavior", 0x02, 0, 3, Code),
        bits("icon", 0x02, 3, 3, Names(&["dispatch", "battle", "free_area", "special"])),
        byte("information_fee", 0x3e, Number(200)),
        byte("reward_gil", 0x33, Number(200)),
        byte("reward_ap", 0x34, Number(10)),
        byte("reward_clan_points", 0x2a, Number(1)),
        byte("reward_combat_points", 0x2b, Number(1)),
        byte("reward_magic_points", 0x2c, Number(1)),
        byte("reward_smithing_points", 0x2d, Number(1)),
        byte("reward_craft_points", 0x2e, Number(1)),
        byte("reward_appraise_points", 0x2f, Number(1)),
        byte("reward_gather_points", 0x30, Number(1)),
        byte("reward_negotiate_points", 0x31, Number(1)),
        byte("reward_track_points", 0x32, Number(1)),
        bits("reward_item_1", 0x22, 0, 16, RewardItem),
        bits("reward_item_2", 0x24, 0, 16, RewardItem),
        byte("reward_card_1", 0x26, RewardCard),
        byte("reward_card_2", 0x28, RewardCard),
        byte("recruit", 0x35, Codes(RECRUITS)),
        bits("month", 0x0e, 0, 3, Code),
        bits("listing_days", 0x0e, 3, 8, Number(1)),
        bits("condition_1", 0x05, 0, 16, UpTo(LAST_EVENT)),
        byte("condition_1_value", 0x07, Number(1)),
        bits("condition_2", 0x08, 0, 16, UpTo(LAST_EVENT)),
        byte("condition_2_value", 0x0a, Number(1)),
        bits("condition_3", 0x0b, 0, 16, UpTo(LAST_EVENT)),
        byte("condition_3_value", 0x0d, Number(1)),
        bits("on_success_1", 0x12, 0, 16, UpTo(LAST_EVENT)),
        byte("on_success_1_change", 0x14, Names(CHANGES)),
        byte("on_success_1_value", 0x15, Signed),
        bits("on_success_2", 0x16, 0, 16, UpTo(LAST_EVENT)),
        byte("on_success_2_change", 0x18, Names(CHANGES)),
        byte("on_success_2_value", 0x19, Signed),
        bits("on_failure_1", 0x1a, 0, 16, UpTo(LAST_EVENT)),
        byte("on_failure_1_change", 0x1c, Names(CHANGES)),
        byte("on_failure_1_value", 0x1d, Signed),
        bits("on_failure_2", 0x1e, 0, 16, UpTo(LAST_EVENT)),
        byte("on_failure_2_change", 0x20, Names(CHANGES)),
        byte("on_failure_2_value", 0x21, Signed),
        flag("repeatable", 0x41, 3),
        byte("repeat_delay_days", 0x3f, Number(1)),
        byte("retry_delay_days", 0x40, Number(1)),
        flag("priority", 0x41, 0),
        flag("hidden_in_clan_list", 0x42, 2),
        flag("withdrawn_by_mission_383", 0x42, 4),
        byte("scene", 0x45, UpTo(event_records12::RECORD_COUNT as u32 - 1)),
        bits("territory", 0x02, 6, 6, UpTo(30)),
        bits("availability_days", 0x0f, 3, 8, UpTo(40)),
        bits("clear_condition", 0x10, 3, 3, Names(&["battle", "days", "battles", "enemies", "none"])),
        bits("clear_count", 0x10, 6, 8, UpTo(99)),
        byte("required_item_1", 0x36, QuestItem),
        byte("required_item_2", 0x37, QuestItem),
        flag("consume_item_1", 0x41, 4),
        flag("consume_item_2", 0x41, 5),
        bits("required_skill", 0x38, 0, 4, Names(SKILLS)),
        bits("required_skill_level", 0x38, 4, 7, UpTo(50)),
        bits("dispatch_required_job", 0x39, 3, 6, UpTo(34)),
        bits("dispatch_skill", 0x3a, 1, 4, Names(SKILLS)),
        bits("dispatch_skill_level", 0x3a, 5, 7, UpTo(99)),
        bits("dispatch_favored_job", 0x3b, 4, 6, UpTo(34)),
        bits("dispatch_blocked_job", 0x3c, 2, 6, UpTo(34)),
        byte("dispatch_excluded_item", 0x3d, QuestItem),
        bits("dispatch_threshold", 0x43, 0, 16, Number(1)),
        flag("cancellable", 0x41, 2),
        flag("hide_item_reward_1", 0x41, 6),
        flag("hide_item_reward_2", 0x41, 7),
        flag("hide_card_reward_1", 0x42, 0),
        flag("hide_card_reward_2", 0x42, 1),
    ],
    omitted: &[
        (0x00, 0xff, "mission number"),
        (0x01, 0xff, "mission number"),
        (0x03, 0x80, "three-bit number on 21 missions; no known code uses it"),
        (0x04, 0x03, "three-bit number on 21 missions; no known code uses it"),
        (0x41, 0x02, "set on regular missions, not on encounters, defences and messages; no known code reads it"),
        (0x42, 0x08, "story message: skips the usual arrival on the world map"),
    ],
};

/// Sprite palettes: the three shared ones, then two places for a palette of one's own.
const CHARACTER_PALETTES: &[&str] = &["blue", "red", "green", "own_1", "own_2"];
/// The palette loaded into a place of one's own.
const OWN_PALETTES: &[&str] = &[
    "none",
    "placeholder_1",
    "placeholder_2",
    "mateus",
    "adrammelech",
    "ultima",
    "exodus",
    "famfrit",
    "remedi",
    "totema_alternate",
];
pub(super) const LAST_JOB: u32 = metadata52::RECORD_COUNT as u32 - 1;

/// People of the story. The table's base address counts two rows that do not exist.
pub const CHARACTERS: RecordTable = RecordTable {
    id: "characters",
    schema: "ffta-characters-1",
    source: metadata14::ADDRESS_BIAS,
    record_bytes: metadata14::RECORD_BYTES,
    count: metadata14::RECORD_COUNT + metadata14::FIRST_ID as usize,
    names: "strings/story_names",
    fields: &[
        byte("name_entry", 0x00, UpTo(106)),
        byte("base_job", 0x01, UpTo(LAST_JOB)),
        byte("job", 0x02, UpTo(LAST_JOB)),
        byte("second_job", 0x03, UpTo(LAST_JOB)),
        bits("sprite", 0x04, 0, 16, Code),
        bits("alternate_sprite", 0x06, 0, 16, Code),
        bits("clan_palette", 0x08, 0, 4, Names(CHARACTER_PALETTES)),
        bits("clan_own_palette", 0x08, 4, 8, Names(OWN_PALETTES)),
        bits("enemy_palette", 0x09, 4, 4, Names(CHARACTER_PALETTES)),
        byte("enemy_own_palette", 0x0a, Names(OWN_PALETTES)),
        byte("portrait", 0x0b, UpTo(LAST_PORTRAIT)),
        byte("portrait_palette", 0x0c, UpTo(LAST_PORTRAIT_PALETTE)),
        byte("enemy_portrait_palette", 0x0d, UpTo(LAST_PORTRAIT_PALETTE)),
    ],
    omitted: &[],
};

/// Where a mission takes place and what happens there. These records have no names.
pub const SCENES: RecordTable = RecordTable {
    id: "scenes",
    schema: "ffta-scenes-1",
    source: event_records12::SOURCE,
    record_bytes: event_records12::RECORD_BYTES,
    count: event_records12::RECORD_COUNT,
    names: "",
    fields: &[
        byte("place", 0x00, UpTo(30)),
        byte("first_event", 0x01, UpTo(super::script_archive::KEY_COUNT as u32 - 1)),
        bits("battle", 0x02, 0, 16, UpTo(LAST_BATTLE)),
        bits("clan_battle", 0x04, 0, 16, UpTo(LAST_BATTLE)),
        byte("clan", 0x06, Code),
        flag("leaders_talk", 0x08, 0),
        flag("silent_enemies", 0x08, 1),
        flag("clan_fight", 0x08, 3),
    ],
    omitted: &[(0x07, 0x01, "unknown switch of story scenes"), (0x08, 0x04, "unknown switch of story scenes")],
};

/// Clans that the player meets. Most of them only fight; the others first ask for something.
pub const CLANS: RecordTable = RecordTable {
    id: "clans",
    schema: "ffta-clans-1",
    source: parameter_records27::SOURCE,
    record_bytes: parameter_records27::RECORD_BYTES,
    count: parameter_records27::OBSERVED_RUNS[1].1 as usize + 1,
    names: "strings/clan_names",
    fields: &[
        byte("name_entry", 0x00, UpTo(127)),
        bits("place", 0x01, 5, 7, UpTo(30)),
        flag("fixed_place", 0x02, 4),
        flag("meeting", 0x01, 0),
        bits("request_speaker", 0x04, 4, 8, Speaker),
        bits("request", 0x05, 4, 8, UpTo(LAST_MEETING)),
        bits("answers", 0x03, 5, 7, UpTo(LAST_MEETING)),
        bits("asks_for", 0x07, 0, 16, Goods),
        byte("asks_count", 0x09, Number(1)),
        bits("gives", 0x0a, 0, 16, Goods),
        byte("gives_count", 0x0c, Signed),
        byte("accepted_speaker", 0x0e, Speaker),
        byte("accepted", 0x0f, UpTo(LAST_MEETING)),
        bits("after_accepted", 0x0d, 4, 2, Names(OUTCOMES)),
        byte("missing_speaker", 0x10, Speaker),
        byte("missing", 0x11, UpTo(LAST_MEETING)),
        bits("after_missing", 0x0d, 6, 2, Names(OUTCOMES)),
        flag("peace_fails_mission", 0x01, 1),
        bits("on_peace", 0x12, 0, 16, UpTo(LAST_EVENT)),
        byte("on_peace_value", 0x15, Signed),
    ],
    omitted: &[
        (0x01, 0x1c, "how the clan walks on the map, not settled"),
        (0x0d, 0x0f, "two codes, not settled"),
        (0x14, 0xff, "kind of change that no known code reads; the value is always set"),
        (0x1a, 0xff, "its own number, that no known code reads"),
    ],
};
/// Documented unused rumor bodies; their title slots are shared with other text.
pub const FREE_RUMOR_NUMBERS: &[usize] = &[10, 14, 15, 21, 23, 50, 69, 73, 75, 77, 79, 81, 83, 87, 89];

/// What people say in the pubs, as 080D56A0 chooses it. The text has the number of the record.
pub const RUMORS: RecordTable = RecordTable {
    id: "rumors",
    schema: "ffta-rumors-1",
    source: conditional_records8::SOURCE,
    record_bytes: conditional_records8::RECORD_BYTES,
    // The rows after these have no text.
    count: 91,
    names: "strings/misc_labels",
    fields: &[
        byte("told", 0x00, Row),
        byte("town", 0x01, Codes(RUMOR_TOWNS)),
        bits("told_from", 0x02, 0, 16, UpTo(LAST_EVENT)),
        byte("told_from_value", 0x04, Number(1)),
        bits("told_until", 0x05, 0, 16, UpTo(LAST_EVENT)),
        byte("told_until_value", 0x07, Number(1)),
    ],
    omitted: &[],
};
/// Regions of the towns.
const RUMOR_TOWNS: &[(u32, &str)] = &[(0, "any"), (2, "cyril"), (3, "sprohm"), (4, "muscadet"), (5, "cadoan"), (6, "baguba_port")];
/// Events come before the counters and are only on or off.
const FIRST_COUNTER: u16 = 0x600;
/// Why the game would never tell a rumor, or never stop.
fn rumor_problem(record: &[u8]) -> Option<&'static str> {
    let condition = |at: usize| (u16::from_le_bytes([record[at], record[at + 1]]), record[at + 2]);
    match (condition(2), condition(5)) {
        ((0, 1..), _) => Some("told_from_value must be 0 when told_from is 0"),
        ((1..FIRST_COUNTER, 2..), _) => Some("told_from_value must be 0 or 1, because told_from is an event"),
        (_, (1..FIRST_COUNTER, 2..)) => Some("told_until_value must be 0 or 1, because told_until is an event"),
        _ => None,
    }
}
/// What the items that a mission takes along do meanwhile. Entry 1 is item 376. 080D6704 adds the two
/// items of the mission, and 080D67D4 makes the target one step weaker to an element of the clan.
pub const MISSION_ITEMS: RecordTable = RecordTable {
    id: "mission_items",
    schema: "ffta-mission-items-1",
    source: metadata16::SOURCE_OFFSET,
    record_bytes: metadata16::RECORD_BYTES,
    count: metadata16::RECORD_COUNT,
    names: "strings/names",
    fields: &[
        byte("attack", 0x09, UpTo(100)),
        byte("defense", 0x0a, UpTo(100)),
        byte("magic_power", 0x0b, UpTo(100)),
        byte("magic_resistance", 0x0c, UpTo(100)),
        flag("boosts_fire", 0x07, 0),
        flag("boosts_wind", 0x07, 1),
        flag("boosts_earth", 0x07, 2),
        flag("boosts_water", 0x07, 3),
        flag("boosts_ice", 0x07, 4),
        flag("boosts_lightning", 0x07, 5),
        flag("boosts_holy", 0x07, 6),
        flag("boosts_dark", 0x07, 7),
        byte("recruit", 0x0e, Codes(&ITEM_RECRUITS)),
        byte("recruit_chance", 0x0d, UpTo(100)),
    ],
    omitted: &[
        (0x00, 0xff, "item number"),
        (0x01, 0xff, "item number"),
        (0x02, 0xff, "name entry"),
        (0x08, 0xff, "set on three items; no known code reads it"),
        (0x0f, 0xff, "set on two items; no known code reads it"),
    ],
};
/// Entry of the name before the first mission item.
const MISSION_ITEM_NAMES: usize = 498;
/// The lists of a mission, without the two that look at the items.
const ITEM_RECRUITS: [(u32, &str); RECRUITS.len() - 1] = {
    let mut lists = [(0, "nobody"); RECRUITS.len() - 1];
    let mut at = 2;
    while at < RECRUITS.len() {
        lists[at - 1] = RECRUITS[at];
        at += 1;
    }
    lists
};
/// What the effects of abilities are made of. Several abilities share one.
pub const EFFECTS: RecordTable = RecordTable {
    id: "effects",
    schema: "ffta-effects-1",
    source: records4::SOURCE,
    record_bytes: records4::RECORD_BYTES,
    count: records4::RECORD_COUNT,
    names: "",
    fields: &[
        byte("target", 0x00, Named(EFFECT_TARGETS)),
        byte("action", 0x01, Named(EFFECT_ACTIONS)),
        byte("chance", 0x02, Named(EFFECT_CHANCES)),
        byte("amount", 0x03, Named(EFFECT_AMOUNTS)),
    ],
    omitted: &[],
};
/// The last two rows are empty, and no ability uses them.
const LAST_EFFECT: u32 = records4::RECORD_COUNT as u32 - 1;
/// Last row of the four text tables of meetings, `archives/archive_02` to `archive_05`.
const LAST_MEETING: u32 = 50;
/// 0 goes on like `settled`.
const OUTCOMES: &[&str] = &["none", "settled", "leave", "fight"];
const GIL: u32 = 0x8000;
const CARD: u32 = 0x4000;
/// Highest card that the game gives.
const LAST_CARD: u32 = 177;
const FIRST_CHARACTER: u32 = 128;
const LAST_BATTLE: u32 = super::encounter_headers::HEADER_COUNT as u32;

pub const TABLES: [&RecordTable; 9] = [&JOBS, &ABILITIES, &MISSIONS, &CHARACTERS, &SCENES, &CLANS, &EFFECTS, &RUMORS, &MISSION_ITEMS];

impl RecordTable {
    #[cfg(test)]
    pub(super) fn fields(&self) -> &'static [Field] {
        self.fields
    }
    fn record<'a>(&self, source: &'a [u8], id: usize) -> Option<&'a [u8]> {
        source.chunks_exact(self.record_bytes).nth(id)
    }
    /// The field that only helps to find a record.
    fn label(&self) -> &'static str {
        match self.id {
            "scenes" => "missions",
            "effects" => "abilities",
            _ => "name",
        }
    }
    /// Entry of the record's name in the `names` table; 0 where there is no such table.
    pub fn name_entry(&self, source: &[u8], id: usize) -> Option<usize> {
        // The titles come after one that is empty.
        if self.id == RUMORS.id {
            return (id < self.count).then_some(id + 1);
        }
        if self.id == MISSION_ITEMS.id {
            return (1..self.count).contains(&id).then_some(MISSION_ITEM_NAMES + id);
        }
        let first = match self.id {
            "characters" => usize::from(metadata14::FIRST_ID),
            // The places that an ability does not use hold effect 1, which does nothing.
            "effects" => 2,
            _ => 1,
        };
        let record = self.record(source, id).filter(|_| id >= first)?;
        if self.names.is_empty() {
            return Some(0);
        }
        // The numbers between the two groups of clans have no name.
        if self.id == CLANS.id && record[0] == 0 {
            return None;
        }
        let high = if self.id == CHARACTERS.id || self.id == CLANS.id { 0 } else { record[1] };
        Some(usize::from(u16::from_le_bytes([record[0], high])))
    }
    /// Every field of an entry with the values it accepts, its label included.
    pub fn choices(&self, source: &[u8]) -> Vec<(&'static str, Choice)> {
        let label = (self.label(), Choice { other_words: true, ..Default::default() });
        let field = |field: &Field| (field.name, field.choice(&source.chunks_exact(self.record_bytes).map(|r| field.get(r)).collect()));
        [label].into_iter().chain(self.fields.iter().map(field)).collect()
    }
    /// Whether a valid number differs from the original one.
    pub fn changes(&self, source: &[u8], id: usize, key: &str, value: i64) -> bool {
        let field = self.fields.iter().find(|field| field.name == key);
        field.zip(self.record(source, id)).is_some_and(|(field, record)| {
            let value = Value::Number(value);
            field.parse(&value, &BTreeSet::new).is_ok() && field.read(record).is_ok_and(|old| old != value)
        })
    }
    /// Readable form of one record, or `None` for the nameless rows the game keeps unused.
    pub fn export(&self, source: &[u8], id: usize, name: &str) -> Result<Option<Fields>, String> {
        let record = self.record(source, id).ok_or("no such record")?;
        if name == "-" || self.name_entry(source, id).is_none() {
            return Ok(None);
        }
        let mut fields = vec![(self.label(), Value::Text(name.into()))];
        for field in self.fields {
            fields.push((field.name, field.read(record)?));
        }
        Ok(Some(Fields(fields)))
    }
    /// Writes one field of an edit into the bytes of record `id`; `source` gives the values in use.
    pub fn set(&self, source: &[u8], id: usize, record: &mut [u8], key: &str, value: &Value) -> Result<(), String> {
        let field = self.fields.iter().find(|f| f.name == key).ok_or_else(|| format!("unknown field {key:?}"))?;
        let used = || source.chunks_exact(self.record_bytes).map(|r| field.get(r)).collect();
        match field.parse(value, &used) {
            Ok(1) if matches!(field.kind, Row) => field.set(record, id as u32 + 1),
            Ok(raw) => field.set(record, raw),
            Err(error) => return Err(format!("{key} {error}")),
        }
        Ok(())
    }
    /// Compile edits against the original table bytes. `name` gives a record's English name.
    pub fn build(
        &self,
        source: &[u8],
        edits: &RecordEdits,
        name: impl Fn(usize) -> Result<String, String>,
    ) -> Result<Vec<Segment>, Vec<String>> {
        let mut segments = Vec::new();
        let mut errors = Vec::new();
        for (&id, edit) in edits {
            let place = format!("data/{}.json entry {id:04}", self.id);
            let label = match self.name_entry(source, id).map(|_| name(id)) {
                Some(Ok(label)) if label != "-" => label,
                Some(Err(error)) => {
                    errors.push(format!("{place}: {error}"));
                    continue;
                }
                _ => {
                    errors.push(format!("{place}: the game has no such entry"));
                    continue;
                }
            };
            let original = self.record(source, id).unwrap();
            let mut record = original.to_vec();
            for (key, value) in edit {
                if key == self.label() {
                    let same = matches!(value, Value::Text(text) if text_assets::same_text(text, &label));
                    if !same && self.names.is_empty() {
                        let chosen = if self.id == EFFECTS.id {
                            "`effect_1` to `effect_4` in data/abilities.json choose the effects"
                        } else {
                            "`scene` in data/missions.json chooses the scene"
                        };
                        errors.push(format!("{place}: {key} is only a label; {chosen}"));
                    } else if !same {
                        errors.push(format!(
                            "{place}: name is only a label here; edit entry {:04} of text/<locale>/{}.json",
                            self.name_entry(source, id).unwrap(),
                            self.names
                        ));
                    }
                    continue;
                }
                if let Err(error) = self.set(source, id, &mut record, key, value) {
                    errors.push(format!("{place}: {error}"));
                }
            }
            if let Some(problem) = (self.id == RUMORS.id).then(|| rumor_problem(&record)).flatten() {
                errors.push(format!("{place}: {problem}"));
            }
            segments.extend(changed_runs(self.source + (id * self.record_bytes) as u32, original, &record));
        }
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }
}

/// Segments for the bytes that differ, so an edit never repeats original data.
pub(super) fn changed_runs(start: u32, original: &[u8], edited: &[u8]) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut at = 0;
    while at < original.len() {
        let run = (at..original.len()).take_while(|&i| edited[i] != original[i]).count();
        if run != 0 {
            segments.push(Segment { offset: start + at as u32, bytes: edited[at..at + run].to_vec() });
        }
        at += run + 1;
    }
    segments
}

#[cfg(test)]
#[path = "record_assets_tests.rs"]
mod tests;
