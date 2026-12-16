//! Editable recruits: who can ask to join after a mission. Format and rules: docs/asset_pack.md.
use super::ability_assets::{AbilityLists, Names};
use super::record_assets::{RECRUITS, changed_runs};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-recruits-1";
/// Candidates drawn by 080D5F3C. The last row of a list has kind 0: nobody.
pub const SOURCE: u32 = 0x6e_92dc;
const RECORD_BYTES: usize = 12;
const RECORD_COUNT: usize = 160;
const CHANCE: usize = 0;
const LEVEL: usize = 1;
const KIND: usize = 2;
const JOB: usize = 3;
const ABILITIES: std::ops::Range<usize> = 4..8;
/// The game takes it from the level.
const LEVEL_BIAS: i16 = 3;
const LEVELS: std::ops::RangeInclusive<i16> = -3..=99;
const ORDINARY: u8 = 1;
/// The code gives everything of the characters from here on.
const FIRST_OF_STORY: u8 = 150;
/// Jobs of the five races.
const JOBS: std::ops::RangeInclusive<u8> = 2..=43;
/// Abilities that fit in the unit the game prepares.
const MOST_ROWS: usize = 160;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Candidate {
    /// Name of the original job, for reading only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Percentage. What is left of 100 is for nobody.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chance: Option<u8>,
    /// `none`, or somebody who can only join once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<u8>,
    /// Difference from the average level of the clan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i16>,
    /// What they already know, at most two.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abilities: Option<Vec<String>>,
}
/// Content of the file: the candidates of each list by number, from `01`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Recruits {
    pub lists: BTreeMap<String, BTreeMap<String, Candidate>>,
}

/// A list and its first row. The others of `recruit` in a mission have no candidates of their own.
fn lists() -> impl Iterator<Item = (usize, &'static str)> {
    RECRUITS.iter().filter(|list| list.0 > 1).map(|list| (list.0 as usize, list.1))
}
/// The characters have the number of their own list.
fn characters() -> impl Iterator<Item = (u8, &'static str)> {
    lists().filter(|list| list.0 >= 138).map(|(row, name)| (row as u8, name))
}

/// Original rows.
pub struct Table(Vec<u8>);

impl Table {
    pub fn new(rows: &[u8]) -> Result<Self, String> {
        let table = Self(rows.to_vec());
        if rows.len() != RECORD_COUNT * RECORD_BYTES || lists().any(|(start, _)| table.places(start) == 0) {
            return Err("The dataset has another table of recruits; extract the European ROM again".into());
        }
        Ok(table)
    }
    fn row(&self, at: usize) -> &[u8] {
        &self.0[at * RECORD_BYTES..][..RECORD_BYTES]
    }
    /// Candidates of the list that starts here.
    fn places(&self, start: usize) -> usize {
        (start..RECORD_COUNT).take_while(|at| self.row(*at)[KIND] != 0).count()
    }

    pub fn export(&self, abilities: &AbilityLists) -> Result<Recruits, String> {
        let candidate = |record: &[u8]| {
            let character = characters().find(|character| character.0 == record[KIND]);
            let mut candidate = Candidate {
                chance: Some(record[CHANCE]),
                level: Some(i16::from(record[LEVEL]) - LEVEL_BIAS),
                character: Some(character.map_or("none", |character| character.1).into()),
                ..Default::default()
            };
            if record[KIND] < FIRST_OF_STORY {
                candidate.name = abilities.job_names.get(usize::from(record[JOB])).cloned();
                candidate.job = Some(record[JOB]);
                candidate.abilities = Some(known(abilities, record)?);
            }
            Ok::<_, String>(candidate)
        };
        let list = |(start, name): (usize, &str)| {
            let candidates = (0..self.places(start)).map(|at| Ok((format!("{:02}", at + 1), candidate(self.row(start + at))?)));
            Ok((name.to_string(), candidates.collect::<Result<_, String>>()?))
        };
        Ok(Recruits { lists: lists().map(list).collect::<Result<_, String>>()? })
    }

    pub fn build(&self, names: &Names, edits: &Recruits) -> Result<Vec<Segment>, Vec<String>> {
        let mut new = self.0.clone();
        let mut errors = Vec::new();
        for (list, candidates) in &edits.lists {
            let Some((start, _)) = lists().find(|known| known.1 == list) else {
                let known: Vec<_> = lists().map(|list| list.1).collect();
                errors.push(format!("data/recruits.json: there is no list {list:?}; choose from {}", known.join(", ")));
                continue;
            };
            let places = self.places(start);
            for (key, edit) in candidates {
                let place = format!("data/recruits.json {list} {key}");
                let Some(at) = key.parse().ok().filter(|n| (1..=places).contains(n) && format!("{n:02}") == *key) else {
                    errors.push(format!("{place}: this list has candidates 01 to {places:02}"));
                    continue;
                };
                let row = start + at - 1;
                match change(names, self.row(row), edit) {
                    Ok(record) => new[row * RECORD_BYTES..][..RECORD_BYTES].copy_from_slice(&record),
                    Err(problems) => errors.extend(problems.into_iter().map(|e| format!("{place}: {e}"))),
                }
            }
            let chances: u32 = (start..start + places).map(|row| u32::from(new[row * RECORD_BYTES])).sum();
            match u8::try_from(100 - chances as i32) {
                Ok(left) => new[(start + places) * RECORD_BYTES] = left,
                Err(_) => errors.push(format!("data/recruits.json {list}: the chances make {chances}; they can make 100 at most")),
            }
        }
        if errors.is_empty() { Ok(changed_runs(SOURCE, &self.0, &new)) } else { Err(errors) }
    }
}

/// Rows of the abilities in the list of the race.
fn rows(record: &[u8]) -> Vec<usize> {
    record[ABILITIES].chunks(2).map(|row| u16::from_le_bytes([row[0], row[1]]).into()).filter(|row| *row != 0).collect()
}
fn known(abilities: &AbilityLists, record: &[u8]) -> Result<Vec<String>, String> {
    rows(record).into_iter().map(|row| abilities.label(abilities.race(record[JOB]), record[JOB], row, None)).collect()
}

fn change(names: &Names, original: &[u8], edit: &Candidate) -> Result<Vec<u8>, Vec<String>> {
    let lists = names.original;
    let mut errors = Vec::new();
    let mut record = original.to_vec();
    let label = lists.job_names.get(usize::from(original[JOB]));
    if edit.name.as_ref().is_some_and(|name| Some(name) != label) {
        errors.push("name is only a label; use job or character".into());
    }
    match edit.chance {
        Some(chance) if chance > 100 => errors.push("chance must be a number from 0 to 100".into()),
        Some(chance) => record[CHANCE] = chance,
        None => {}
    }
    match edit.level {
        Some(level) if !LEVELS.contains(&level) => errors.push(format!("level must be a number from {} to {}", LEVELS.start(), LEVELS.end())),
        Some(level) => record[LEVEL] = (level + LEVEL_BIAS) as u8,
        None => {}
    }
    match edit.character.as_deref() {
        // The original keeps some other number for an ordinary unit.
        Some("none") if characters().all(|character| character.0 != original[KIND]) => {}
        Some("none") => record[KIND] = ORDINARY,
        Some(name) => match characters().find(|character| character.1 == name) {
            Some((kind, _)) => record[KIND] = kind,
            None => errors.push(format!("character must be one of none, {}", characters().map(|c| c.1).collect::<Vec<_>>().join(", "))),
        },
        None => {}
    }
    if record[KIND] >= FIRST_OF_STORY {
        if edit.job.is_some() || edit.abilities.is_some() {
            errors.push("this character has a job and abilities of their own; leave out both".into());
        }
        return if errors.is_empty() { Ok(record) } else { Err(errors) };
    }
    match edit.job {
        Some(job) if !JOBS.contains(&job) => errors.push(format!("job must be a number from {} to {}", JOBS.start(), JOBS.end())),
        Some(job) => record[JOB] = job,
        None if !JOBS.contains(&record[JOB]) => errors.push("it needs a job".into()),
        None => {}
    }
    let job = record[JOB];
    let race = lists.race(job);
    let moved = original[KIND] >= FIRST_OF_STORY || race != lists.race(original[JOB]);
    match &edit.abilities {
        Some(list) if !moved && known(lists, original).is_ok_and(|old| old == *list) => {}
        Some(list) if list.len() > 2 => errors.push("abilities can be two at most".into()),
        Some(list) => {
            record[ABILITIES].fill(0);
            for (name, place) in list.iter().zip(record[ABILITIES].chunks_mut(2)) {
                match names.row(race, job, name, None).filter(|row| *row <= MOST_ROWS) {
                    Some(row) => place.copy_from_slice(&(row as u16).to_le_bytes()),
                    None => errors.push(format!("{name:?} is not an ability of the race of this job")),
                }
            }
        }
        None if moved && !rows(original).is_empty() => errors.push("the new job belongs to another race; give its abilities too".into()),
        None => {}
    }
    if errors.is_empty() { Ok(record) } else { Err(errors) }
}

#[cfg(test)]
#[path = "recruit_assets_tests.rs"]
mod tests;
