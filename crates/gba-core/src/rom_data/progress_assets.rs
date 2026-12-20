//! Editable growth of the player's clan: levels, gifts, titles, what the towns offer, what monsters
//! like to eat, and missions done by one unit. Format and rules: docs/asset_pack.md.
use super::evaluation_parameters::{EvaluationParameters, THRESHOLD_SOURCE};
use super::item_assets::TYPES;
use super::item_effect_parameters::{self as foods, ItemEffectParameters};
use super::new_item_assets;
use super::progression_gates::{self as gates, ProgressionGates};
use super::progression_rewards::{self as rewards, ProgressionRewards};
use super::progression_selection_gates::{self as titles, ProgressionSelectionGates};
use super::record_assets::changed_runs;
use super::text_assets;
use super::trade_parameters::{self as trade, TradeParameters};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-progress-1";
/// Entry 1 is the first title.
pub const TITLES_TABLE: &str = "strings/clan_adjectives";
/// Skills of a clan, in the order of the game.
pub(super) const SKILLS: [&str; 8] = ["combat", "magic", "smithing", "craft", "appraise", "gather", "negotiate", "track"];
/// Regions 2 to 6 of the world map.
pub(super) const TOWNS: [&str; 5] = ["cyril", "sprohm", "muscadet", "cadoan", "baguba_port"];
/// Two or three jobs share each amount, see 080CFE28.
pub(super) const MONSTERS: [&str; 9] = ["goblins", "flans", "bombs", "dragons", "lamias", "antlions", "panthers", "malboros", "floateyes"];
/// How well a unit fits a mission, from best to worst.
pub(super) const FITS: [&str; 5] = ["best", "good", "fair", "poor", "worst"];
/// Places with a title. The next record has no conditions, so the game stops there.
const LAST_TITLE: usize = 51;
const LAST_ITEM: u16 = 375;
const LAST_LEVEL: u8 = 99;
/// A town takes another 10 off some types, and the price must stay above zero.
const MOST_DISCOUNT: u8 = 90;
/// Bits of one amount of food.
const MOST_FOOD: u8 = 31;
const REGIONS: usize = 30;

/// Skill and value. The game reads an absent one as 0.
type Skills = BTreeMap<String, u8>;

/// What the clan gets when it reaches a level.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Level {
    /// Points added to each skill.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub skills: Skills,
    /// Percentage off the price of items with the flag `discount`, as long as the clan has this level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shop_discount: Option<u8>,
}
/// An item that the clan gets once, when all the skills are high enough.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Gift {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u8>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub skills: Skills,
}
/// The clan has the first title whose conditions are all met. One of the skills is enough.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Title {
    /// English title, for reading only: titles are edited in the text tables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clan_level: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battles: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missions: Option<u16>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub skills: Skills,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Town {
    /// Types with another 10% off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cheaper: Option<Vec<String>>,
    /// Item that the shop adds, by the number of free regions.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub more_items: BTreeMap<String, u16>,
    /// Percentage added to the fee of a mission while the region of the town is not free.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_increase: Option<u8>,
    /// Percentage off the fee when it is, by the number of free regions.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fee_discounts: BTreeMap<String, u8>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Food {
    /// How much each kind of monster likes it.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub likes: BTreeMap<String, u8>,
    /// It has no effect past this.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up_to: Option<u8>,
}
/// Content of the file. What is absent keeps its original value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Progress {
    pub clan_levels: BTreeMap<String, Level>,
    pub skill_gifts: BTreeMap<String, Gift>,
    pub titles: BTreeMap<String, Title>,
    pub towns: BTreeMap<String, Town>,
    pub monster_foods: BTreeMap<String, Food>,
    /// Times out of 256 that a unit completes a mission alone, by how well it fits.
    pub dispatch_chances: BTreeMap<String, u8>,
}

/// Original bytes of the tables.
#[derive(Clone, Debug, PartialEq)]
pub struct Tables {
    levels: Vec<u8>,
    gifts: Vec<u8>,
    titles: Vec<u8>,
    towns: Vec<u8>,
    foods: Vec<u8>,
    chances: Vec<u8>,
}
/// First title record; the others follow.
const TITLES: u32 = titles::SOURCE_OFFSET;
const CHANCES: u32 = THRESHOLD_SOURCE;

const LEVEL_DISCOUNT: usize = 8;
const GIFT_SKILLS: usize = 4;
const TITLE_SKILLS: usize = 6;
const TITLE_EVENT: usize = 14;
const TOWN_ITEMS: usize = 4;
const TOWN_INCREASE: usize = 0x40;
/// One byte for each number of free regions, from 1.
const TOWN_DISCOUNTS: usize = 0x42;
const FOOD_LIMIT: u32 = 45;

fn nonzero<T: Copy + PartialEq + Default>(names: &[&str], values: impl Iterator<Item = T>) -> BTreeMap<String, T> {
    names.iter().zip(values).filter(|(_, value)| *value != T::default()).map(|(name, value)| (name.to_string(), value)).collect()
}
fn regions() -> Vec<String> {
    (1..=REGIONS).map(|count| format!("{count:02}")).collect()
}
fn half(bytes: &[u8]) -> u16 {
    u16::from_le_bytes([bytes[0], bytes[1]])
}
fn bits(record: &[u8]) -> u64 {
    record.iter().rev().fold(0, |bits, byte| bits << 8 | u64::from(*byte))
}

/// Collects what is wrong, with its place.
struct Check {
    place: String,
    errors: Vec<String>,
}
impl Check {
    fn wrong(&mut self, text: String) {
        self.errors.push(format!("data/progress.json {}: {text}", self.place));
    }
    /// Store a value that has a limit.
    fn set<T: Copy + Into<u32>>(&mut self, name: &str, value: Option<T>, last: u32, store: impl FnOnce(T)) {
        match value {
            Some(value) if value.into() > last => self.wrong(format!("{name} must be a number from 0 to {last}")),
            Some(value) => store(value),
            None => {}
        }
    }
    /// The same for values with names from a list; `store` gets their place in it.
    fn all<T: Copy + Into<u32>>(&mut self, name: &str, values: &BTreeMap<String, T>, names: &[impl AsRef<str>], last: u32, mut store: impl FnMut(usize, T)) {
        for (key, value) in values {
            match names.iter().position(|name| name.as_ref() == key) {
                Some(at) => self.set(&format!("{name} {key}"), Some(*value), last, |value| store(at, value)),
                None => {
                    let (first, last) = (names[0].as_ref(), names[names.len() - 1].as_ref());
                    let known = if names.len() == REGIONS { format!("{first} to {last}") } else { names.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(", ") };
                    self.wrong(format!("{name} has {key:?}; it can have {known}"));
                }
            }
        }
    }
    /// The number of an entry.
    fn number(&mut self, key: &str, digits: usize, range: std::ops::RangeInclusive<usize>) -> Option<usize> {
        let found = key.parse().ok().filter(|n| range.contains(n) && format!("{n:0digits$}") == key);
        if found.is_none() {
            self.wrong(format!("there is no such entry; they go from {:0digits$} to {:0digits$}", range.start(), range.end()));
        }
        found
    }
}

impl Tables {
    pub fn new(
        levels: &ProgressionRewards,
        gifts: &ProgressionGates,
        titles: &ProgressionSelectionGates,
        towns: &TradeParameters,
        foods: &ItemEffectParameters,
        chances: &EvaluationParameters,
    ) -> Result<Self, String> {
        levels.validate()?;
        gifts.validate()?;
        titles.validate()?;
        towns.validate()?;
        foods.validate()?;
        chances.validate()?;
        Ok(Self {
            levels: levels.source_bytes(),
            gifts: gifts.source_bytes(),
            titles: titles.source_bytes(),
            towns: towns.source_bytes(),
            foods: foods.source_bytes(),
            chances: chances.threshold_bytes().to_vec(),
        })
    }

    /// Everything that is not zero, with the English titles.
    pub fn export(&self, title: impl Fn(usize) -> Result<String, String>) -> Result<Progress, String> {
        let level = |(id, record): (usize, &[u8])| {
            let level = Level { skills: nonzero(&SKILLS, record.iter().copied()), shop_discount: Some(record[LEVEL_DISCOUNT]) };
            (format!("{id:02}"), level)
        };
        let gift = |(id, record): (usize, &[u8])| {
            let gift = Gift { item: Some(half(&record[1..])), count: Some(record[3]), skills: nonzero(&SKILLS, record[GIFT_SKILLS..].iter().copied()) };
            (format!("{id:02}"), gift)
        };
        let title = |(at, record): (usize, &[u8])| {
            let title = Title {
                name: Some(title(at + 1)?),
                clan_level: Some(record[1]),
                battles: Some(half(&record[2..])),
                missions: Some(half(&record[4..])),
                skills: nonzero(&SKILLS, record[TITLE_SKILLS..TITLE_EVENT].iter().copied()),
            };
            Ok((format!("{:02}", at + 1), title))
        };
        let town = |(name, record): (&&str, &[u8])| {
            let (types, regions) = (bits(&record[..TOWN_ITEMS]), regions());
            let regions: Vec<_> = regions.iter().map(String::as_str).collect();
            let town = Town {
                cheaper: Some(TYPES.iter().enumerate().filter(|(at, _)| types >> at & 1 != 0).map(|(_, name)| name.to_string()).collect()),
                more_items: nonzero(&regions, record[TOWN_ITEMS..TOWN_INCREASE].chunks(2).map(half)),
                fee_increase: Some(record[TOWN_INCREASE]),
                fee_discounts: nonzero(&regions, record[TOWN_DISCOUNTS..].iter().copied()),
            };
            (name.to_string(), town)
        };
        let food = |(at, record): (usize, &[u8])| {
            let bits = bits(record);
            let likes = (0..MONSTERS.len()).map(|kind| (bits >> (5 * kind)) as u8 & MOST_FOOD);
            (format!("{:04}", foods::FIRST_ITEM_ID as usize + at), Food { likes: nonzero(&MONSTERS, likes), up_to: Some((bits >> FOOD_LIMIT) as u8) })
        };
        Ok(Progress {
            clan_levels: self.levels.chunks(rewards::RECORD_BYTES).enumerate().skip(1).map(level).collect(),
            skill_gifts: self.gifts.chunks(gates::RECORD_BYTES).enumerate().map(gift).collect(),
            titles: self.titles.chunks(titles::RECORD_BYTES).take(LAST_TITLE).enumerate().map(title).collect::<Result<_, String>>()?,
            towns: TOWNS.iter().zip(self.towns.chunks(trade::RECORD_BYTES)).map(town).collect(),
            monster_foods: self.foods.chunks(foods::RECORD_BYTES).enumerate().map(food).collect(),
            dispatch_chances: FITS.iter().zip(self.chances.chunks(4)).map(|(name, record)| (name.to_string(), record[0])).collect(),
        })
    }

    pub fn build(&self, edits: &Progress, title: impl Fn(usize) -> Result<String, String>) -> Result<Vec<Segment>, Vec<String>> {
        let mut new = self.clone();
        let mut check = Check { place: String::new(), errors: Vec::new() };
        for (key, level) in &edits.clan_levels {
            check.place = format!("clan_levels {key}");
            let Some(id) = check.number(key, 2, 1..=rewards::RECORD_COUNT - 1) else { continue };
            let record = &mut new.levels[id * rewards::RECORD_BYTES..][..rewards::RECORD_BYTES];
            check.all("skills", &level.skills, &SKILLS, LAST_LEVEL.into(), |at, points| record[at] = points);
            check.set("shop_discount", level.shop_discount, MOST_DISCOUNT.into(), |discount| record[LEVEL_DISCOUNT] = discount);
        }
        for (key, gift) in &edits.skill_gifts {
            check.place = format!("skill_gifts {key}");
            let Some(id) = check.number(key, 2, 0..=gates::RECORD_COUNT - 1) else { continue };
            let record = &mut new.gifts[id * gates::RECORD_BYTES..][..gates::RECORD_BYTES];
            let last = if gift.item.is_some_and(|item| new_item_assets::NUMBERS.contains(&item.into())) { u16::MAX } else { LAST_ITEM };
            check.set("item", gift.item, last.into(), |item| record[1..3].copy_from_slice(&item.to_le_bytes()));
            check.set("count", gift.count, LAST_LEVEL.into(), |count| record[3] = count);
            check.all("skills", &gift.skills, &SKILLS, LAST_LEVEL.into(), |at, points| record[GIFT_SKILLS + at] = points);
            if half(&record[1..]) != 0 && record[3] == 0 {
                check.wrong("count must be at least 1 with an item".into());
            }
        }
        for (key, edit) in &edits.titles {
            check.place = format!("titles {key}");
            let Some(id) = check.number(key, 2, 1..=LAST_TITLE) else { continue };
            match title(id) {
                Ok(original) if edit.name.as_ref().is_some_and(|name| !text_assets::same_text(name, &original)) => {
                    check.wrong(format!("name is only a label here; edit entry {id:04} of text/<locale>/{TITLES_TABLE}.json"));
                }
                Ok(_) => {}
                Err(error) => check.wrong(error),
            }
            let record = &mut new.titles[(id - 1) * titles::RECORD_BYTES..][..titles::RECORD_BYTES];
            // One more than the last level, for a title that never comes.
            check.set("clan_level", edit.clan_level, u32::from(LAST_LEVEL) + 1, |level| record[1] = level);
            check.set("battles", edit.battles, u16::MAX.into(), |battles| record[2..4].copy_from_slice(&battles.to_le_bytes()));
            check.set("missions", edit.missions, u16::MAX.into(), |missions| record[4..6].copy_from_slice(&missions.to_le_bytes()));
            check.all("skills", &edit.skills, &SKILLS, LAST_LEVEL.into(), |at, points| record[TITLE_SKILLS + at] = points);
            if record[1..].iter().all(|byte| *byte == 0) {
                check.wrong("it needs a condition, or the game does not look at the titles after it; with clan_level 100 it never comes".into());
            }
        }
        for (key, town) in &edits.towns {
            check.place = format!("towns {key}");
            let Some(at) = TOWNS.iter().position(|name| name == key) else {
                check.wrong(format!("there is no such town; choose from {}", TOWNS.join(", ")));
                continue;
            };
            let record = &mut new.towns[at * trade::RECORD_BYTES..][..trade::RECORD_BYTES];
            if let Some(types) = &town.cheaper {
                let mut mask = 0u32;
                for name in types {
                    match TYPES.iter().position(|known| known == name) {
                        Some(at) => mask |= 1 << at,
                        None => check.wrong(format!("cheaper has {name:?}, which is not a type of item; use {}", TYPES.join(", "))),
                    }
                }
                record[..TOWN_ITEMS].copy_from_slice(&mask.to_le_bytes());
            }
            let regions = regions();
            check.all("more_items", &town.more_items, &regions, LAST_ITEM.into(), |at, item| record[TOWN_ITEMS + 2 * at..][..2].copy_from_slice(&item.to_le_bytes()));
            check.set("fee_increase", town.fee_increase, u8::MAX.into(), |increase| record[TOWN_INCREASE] = increase);
            check.all("fee_discounts", &town.fee_discounts, &regions, 100, |at, discount| record[TOWN_DISCOUNTS + at] = discount);
        }
        for (key, food) in &edits.monster_foods {
            check.place = format!("monster_foods {key}");
            let first = foods::FIRST_ITEM_ID as usize;
            let Some(id) = check.number(key, 4, first..=first + foods::RECORD_COUNT - 1) else { continue };
            let record = &mut new.foods[(id - first) * foods::RECORD_BYTES..][..foods::RECORD_BYTES];
            let mut value = bits(record);
            let mut put = |at: u32, mask: u64, new: u8| value = value & !(mask << at) | u64::from(new) << at;
            check.all("likes", &food.likes, &MONSTERS, MOST_FOOD.into(), |kind, amount| put(5 * kind as u32, MOST_FOOD.into(), amount));
            check.set("up_to", food.up_to, 100, |limit| put(FOOD_LIMIT, 0xff, limit));
            record.copy_from_slice(&value.to_le_bytes()[..foods::RECORD_BYTES]);
        }
        check.place = "dispatch_chances".into();
        check.all("it", &edits.dispatch_chances, &FITS, u8::MAX.into(), |at, chance| new.chances[4 * at] = chance);
        if !check.errors.is_empty() {
            return Err(check.errors);
        }
        let tables = [
            (CHANCES, &self.chances, &new.chances),
            (rewards::SOURCE_OFFSET, &self.levels, &new.levels),
            (gates::SOURCE_OFFSET, &self.gifts, &new.gifts),
            (TITLES, &self.titles, &new.titles),
            (trade::SOURCE_OFFSET, &self.towns, &new.towns),
            (foods::SOURCE_OFFSET, &self.foods, &new.foods),
        ];
        Ok(tables.into_iter().flat_map(|(start, old, new)| changed_runs(start, old, new)).collect())
    }
}

#[cfg(test)]
#[path = "progress_assets_tests.rs"]
mod tests;
