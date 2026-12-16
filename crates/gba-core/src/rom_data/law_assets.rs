//! Editable laws: what each one forbids, its cards, and which laws each day has. Format and rules:
//! docs/asset_pack.md.
use super::ability_assets::RACES;
use super::indexed_records16::{RECORD_BYTES, RECORD_COUNT, SOURCE_OFFSET};
use super::item_assets::{ELEMENTS, TYPES};
use super::record_assets::changed_runs;
use super::status_assets::STATUSES;
use super::text_assets;
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-laws-1";
/// Names of the laws in `strings/names`: law 1 has entry 626.
pub const NAMES_TABLE: &str = "strings/names";
const FIRST_NAME: usize = 625;
/// Seven lists of twenty laws, one for each part of the story.
pub const CALENDAR: u32 = 0x6e_8994;
const LISTS: usize = 7;
const DAYS: usize = 20;
/// The rest of the calendar is in another resource of the dataset.
pub const CALENDAR_REST: u32 = CALENDAR + 2 * DAYS as u32;

/// Commands of the battle menu, from 1, in the order of the list at 086E6DBC. A law names them.
pub(super) const COMMANDS: [&str; 73] = [
    "item", "battle_tech", "chivalry", "fighter_tech", "dragon_tech", "sacred_tech", "lunge_tech",
    "spellblade_tech", "white_magic", "black_magic", "blue_magic", "red_magic", "time_magic", "summon_magic",
    "spirit_magic", "ninja_skill", "phantasm_skill", "sagacity_skill", "alchemy_skill", "hunt", "defend",
    "monk_tech", "prayer", "steal", "corner", "sharpshoot", "aim", "gunmanship", "control", "morph", "call",
    "charge", "stunt", "pandora", "punch", "hit", "melt", "chill", "scorch", "blaze", "boom", "icewyrm",
    "dragonblaze", "dragonbolt", "song", "poison_fang", "sandstorm", "adhere", "debilitate", "crush", "grudge",
    "malice", "rake", "scratch", "stench", "reek", "gaze", "glare", "rot", "illude", "trick", "fluoresce",
    "rune", "hermetics", "dark_magic", "flair", "genesis", "wicca", "expulse", "magestorm", "advanced_law",
    "judgement", "blank_card",
];
/// Types that can attack: the others never count.
const WEAPONS: usize = 19;

/// What the seven parameters of a law are.
#[derive(Clone, Copy, PartialEq)]
enum Parameters {
    None,
    /// Up to seven words, stored as their place in the list plus one.
    Words(&'static [&'static str]),
    /// The same, from 0. The first status cannot be named, because the game skips 0.
    Statuses,
    Amount,
}
use Parameters::*;
/// The check that the game makes, by its number (08138040).
const CHECKS: [(u8, &str, Parameters); 19] = [
    (NOTHING, "nothing", None),
    (1, "commands", Words(&COMMANDS)),
    (2, "elements", Words(ELEMENTS.split_at(1).1)),
    // Marks of the abilities that none of them has.
    (UNUSED, "unused", Amount),
    (4, "ganging_up", None),
    (HANGS, "hp_at_least", Amount),
    (6, "copycat", None),
    (7, "fight", None),
    (8, "target_area", None),
    (9, "target_all", None),
    (10, "weapons", Words(TYPES.split_at(WEAPONS).0)),
    (11, "damage_below", Amount),
    (12, "damage_above", Amount),
    (13, "healing_below", Amount),
    (14, "healing_above", Amount),
    (15, "statuses", Statuses),
    (16, "any_status", None),
    (17, "damage_to_races", Words(&RACES)),
    (20, "other_commands", Words(&COMMANDS)),
];
/// Both 18 and 19 find nothing; the original "Law Cards" uses 19.
const NOTHING: u8 = 19;
const UNUSED: u8 = 3;
/// The game never ends the turn with such a law.
const HANGS: u8 = 5;
/// Law 82 looks at monsters instead of its parameters: the game compares the address of the record.
const ANIMALS: usize = 82;
const MONSTERS: &str = "damage_to_monsters";
const RACES_CHECK: u8 = 17;

const RANK: usize = 0x00;
const RECOMMENDS: usize = 0x01;
const FLAGS: usize = 0x02;
const ANTILAW_CARD: u8 = 1 << 6;
const LAW_CARD: u8 = 1 << 7;
const CHECK: usize = 0x04;
const PARAMETERS: std::ops::Range<usize> = 0x05..0x0c;
const RED_CARD: usize = 0x0c;
const CATEGORY: usize = 0x0e;
/// When the judge shows the red card at once. 2 does the same as 3.
pub(super) const RED_CARDS: [(u8, &str); 3] = [(0, "never"), (1, "knock_out"), (3, "knock_out_or_steal")];
const LAST_RANK: u8 = 7;
const LAST_CATEGORY: u8 = 9;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Law {
    /// English name, for reading only: names are edited in the text tables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forbids: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub what: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub red_card: Option<String>,
    /// Law shown as the recommendation next to this one; 0 for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommends: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub law_card: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub antilaw_card: Option<bool>,
}
/// Content of the file. Absent laws, fields and days keep their original value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Laws {
    pub laws: BTreeMap<String, Law>,
    /// The law of each day, by part of the story and day.
    pub calendar: BTreeMap<String, BTreeMap<String, u16>>,
}

/// Original bytes of the two tables.
pub struct Tables {
    pub laws: Vec<u8>,
    pub calendar: Vec<u8>,
}

fn check(code: u8) -> Result<(u8, &'static str, Parameters), String> {
    // Both do nothing, so they have one word.
    let code = if code == 18 { NOTHING } else { code };
    CHECKS.iter().copied().find(|check| check.0 == code).ok_or_else(|| format!("unknown check {code}"))
}
fn word(parameters: Parameters, code: u8) -> Option<&'static str> {
    match parameters {
        Words(words) => words.get(usize::from(code).checked_sub(1)?).copied(),
        Statuses => STATUSES.get(usize::from(code)).copied(),
        None | Amount => Option::None,
    }
}
/// The words of `forbids` with their numbers, for the test of published names.
#[cfg(test)]
pub(super) fn check_words() -> impl Iterator<Item = (u32, &'static str)> {
    CHECKS.iter().map(|check| (check.0.into(), check.1)).chain([(RACES_CHECK.into(), MONSTERS)])
}
fn known(parameters: Parameters) -> &'static [&'static str] {
    match parameters {
        Words(words) => words,
        Statuses => &STATUSES[1..],
        None | Amount => &[],
    }
}

impl Tables {
    pub fn new(laws: Vec<u8>, calendar: Vec<u8>) -> Result<Self, String> {
        if laws.len() != RECORD_BYTES * RECORD_COUNT || calendar.len() != LISTS * DAYS * 2 {
            return Err("The tables of the laws have a wrong length".into());
        }
        Ok(Self { laws, calendar })
    }

    /// Every law with its English name, and the calendar.
    pub fn export(&self, name: impl Fn(usize) -> Result<String, String>) -> Result<Laws, String> {
        let mut laws = BTreeMap::new();
        for (id, record) in self.laws.chunks_exact(RECORD_BYTES).enumerate().skip(1) {
            let (code, forbids, parameters) = check(record[CHECK])?;
            let what = match parameters {
                Words(_) | Statuses if id != ANIMALS => {
                    let used = record[PARAMETERS].iter().filter(|code| **code != 0);
                    let words = used.map(|code| word(parameters, *code).map(String::from).ok_or_else(|| format!("law {id}: unknown parameter {code}")));
                    Some(words.collect::<Result<_, _>>()?)
                }
                _ => Option::None,
            };
            let red_card = RED_CARDS.iter().find(|card| card.0 == record[RED_CARD]).ok_or("unknown red card")?.1;
            let law = Law {
                name: Some(name(FIRST_NAME + id)?),
                forbids: Some(if id == ANIMALS && code == RACES_CHECK { MONSTERS } else { forbids }.into()),
                what,
                amount: (parameters == Amount).then(|| record[PARAMETERS.start]),
                red_card: Some(red_card.into()),
                recommends: Some(record[RECOMMENDS]),
                rank: Some(record[RANK]),
                category: Some(record[CATEGORY]),
                law_card: Some(record[FLAGS] & LAW_CARD != 0),
                antilaw_card: Some(record[FLAGS] & ANTILAW_CARD != 0),
            };
            laws.insert(format!("{id:04}"), law);
        }
        let day = |(day, law): (usize, &[u8])| (format!("{:02}", day + 1), u16::from_le_bytes([law[0], law[1]]));
        let lists = self.calendar.chunks_exact(DAYS * 2).enumerate();
        let calendar = lists.map(|(list, days)| ((list + 1).to_string(), days.chunks_exact(2).enumerate().map(day).collect())).collect();
        Ok(Laws { laws, calendar })
    }

    pub fn build(&self, edits: &Laws, name: impl Fn(usize) -> Result<String, String>) -> Result<Vec<Segment>, Vec<String>> {
        let mut errors = Vec::new();
        let mut laws = self.laws.clone();
        for (key, law) in &edits.laws {
            let Some(id) = number(key, 4, RECORD_COUNT - 1) else {
                errors.push(format!("data/laws.json laws: {key:?} must be a law from 0001 to {:04}", RECORD_COUNT - 1));
                continue;
            };
            let place = format!("data/laws.json law {key}");
            match name(FIRST_NAME + id) {
                Ok(original) if law.name.as_ref().is_some_and(|name| !text_assets::same_text(name, &original)) => errors.push(format!(
                    "{place}: name is only a label here; edit entry {:04} of text/<locale>/{NAMES_TABLE}.json",
                    FIRST_NAME + id
                )),
                Ok(_) => {}
                Err(error) => errors.push(format!("{place}: {error}")),
            }
            let record = &mut laws[id * RECORD_BYTES..][..RECORD_BYTES];
            errors.extend(law.store(id, record).into_iter().map(|error| format!("{place}: {error}")));
        }
        let mut calendar = self.calendar.clone();
        for (list, days) in &edits.calendar {
            for (day, law) in days {
                let place = format!("data/laws.json calendar {list}/{day}");
                let (Some(list), Some(day)) = (number(list, 1, LISTS), number(day, 2, DAYS)) else {
                    errors.push(format!("{place}: the lists go from 1 to {LISTS}, the days from 01 to {DAYS}"));
                    continue;
                };
                let id = usize::from(*law);
                if id == 0 || id >= RECORD_COUNT {
                    errors.push(format!("{place} must be a law from 1 to {}", RECORD_COUNT - 1));
                } else if laws[id * RECORD_BYTES + CHECK] == HANGS {
                    errors.push(format!("{place}: the game stops forever in a battle with law {law}; let it forbid something else"));
                } else {
                    let at = ((list - 1) * DAYS + day - 1) * 2;
                    calendar[at..at + 2].copy_from_slice(&law.to_le_bytes());
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        let mut segments = changed_runs(CALENDAR, &self.calendar, &calendar);
        segments.extend(changed_runs(SOURCE_OFFSET, &self.laws, &laws));
        Ok(segments)
    }
}

/// A key with exactly these digits, from 1.
fn number(key: &str, digits: usize, last: usize) -> Option<usize> {
    key.parse().ok().filter(|n| (1..=last).contains(n) && format!("{n:0digits$}") == key)
}

impl Law {
    /// Change the fields that the edit has; returns what is wrong.
    fn store(&self, id: usize, record: &mut [u8]) -> Vec<String> {
        let mut errors = Vec::new();
        for (field, value, at, last) in [
            ("recommends", self.recommends, RECOMMENDS, RECORD_COUNT as u8 - 1),
            ("rank", self.rank, RANK, LAST_RANK),
            ("category", self.category, CATEGORY, LAST_CATEGORY),
        ] {
            let Some(value) = value else { continue };
            if value > last {
                errors.push(format!("{field} must be a number from 0 to {last}"));
            }
            record[at] = value;
        }
        for (card, flag) in [(self.law_card, LAW_CARD), (self.antilaw_card, ANTILAW_CARD)] {
            if let Some(on) = card {
                record[FLAGS] = record[FLAGS] & !flag | if on { flag } else { 0 };
            }
        }
        if let Some(when) = &self.red_card {
            match RED_CARDS.iter().find(|card| card.1 == when) {
                Some(card) => record[RED_CARD] = card.0,
                Option::None => errors.push(format!("red_card must be one of {}", RED_CARDS.map(|card| card.1).join(", "))),
            }
        }
        if let Err(error) = self.store_check(id, record) {
            errors.push(error);
        }
        errors
    }

    fn store_check(&self, id: usize, record: &mut [u8]) -> Result<(), String> {
        let (original, ..) = check(record[CHECK])?;
        // The words that this law can have.
        let allowed = |code: u8| !matches!(code, UNUSED | HANGS) || code == original;
        let word_of = |code: u8, word: &'static str| if id == ANIMALS && code == RACES_CHECK { MONSTERS } else { word };
        let chosen = match &self.forbids {
            Some(forbids) => CHECKS.iter().copied().find(|(code, word, _)| allowed(*code) && word_of(*code, word) == forbids),
            Option::None => Some(check(record[CHECK])?),
        };
        let Some((code, forbids, parameters)) = chosen else {
            let words: Vec<_> = CHECKS.iter().filter(|check| allowed(check.0)).map(|check| word_of(check.0, check.1)).collect();
            return Err(format!("forbids must be one of {}", words.join(", ")));
        };
        if code != original {
            record[CHECK] = code;
        }
        if code == NOTHING {
            // Another mod can still say what the law was about; it does not matter now.
            return Ok(());
        }
        let changed = code != original;
        let parameters = if id == ANIMALS && code == RACES_CHECK { None } else { parameters };
        let mut stored = [0; PARAMETERS.end - PARAMETERS.start];
        match (parameters, &self.what, self.amount) {
            (Words(_) | Statuses, Some(words), Option::None) => {
                if words.len() > stored.len() {
                    return Err(format!("what can have up to {} words", stored.len()));
                }
                for (place, text) in stored.iter_mut().zip(words) {
                    let found = (1..=u8::MAX).find(|code| word(parameters, *code) == Some(text));
                    *place = found.ok_or_else(|| format!("what has {text:?}; with {forbids} it can have {}", known(parameters).join(", ")))?;
                }
            }
            (Words(_) | Statuses, Option::None, Option::None) if changed => return Err(format!("{forbids} needs what, a list of words")),
            (Amount, Option::None, Some(amount)) => stored[0] = amount,
            (Amount, Option::None, Option::None) if changed => return Err(format!("{forbids} needs amount, a number")),
            (_, Option::None, Option::None) if !changed => return Ok(()),
            (None, words, Option::None) if words.as_ref().is_none_or(Vec::is_empty) => {}
            (None, ..) => return Err(format!("{forbids} has neither what nor amount")),
            (Amount, ..) => return Err(format!("{forbids} has an amount, not what")),
            _ => return Err(format!("{forbids} has what, not an amount")),
        }
        record[PARAMETERS].copy_from_slice(&stored);
        Ok(())
    }
}

#[cfg(test)]
#[path = "law_assets_tests.rs"]
mod tests;
