//! Editable ability lists: what each race can learn, which part of it belongs to each job and
//! what items teach. Format and rules: docs/asset_pack.md.
use super::conditional_descriptor_banks::{DescriptorBanks, BANK_OFFSETS};
use super::item_links::{self, Links};
use super::metadata52;
use super::record_assets::changed_runs;
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-ability-lists-1";
const ROW_BYTES: usize = 8;
const KIND: usize = 6;
const AP: usize = 7;
/// A unit counts its AP in seven bits, in tens.
const MOST_AP: u32 = 127;
/// Convert the displayed AP cost to the seven-bit value stored in a lesson.
pub fn encode_ap_cost(cost: u32) -> Result<u8, String> {
    if cost % 10 != 0 || cost > MOST_AP * 10 {
        return Err(format!("ap_cost must be a multiple of 10 up to {}", MOST_AP * 10));
    }
    Ok((cost / 10) as u8)
}

const FIRST_ROW: usize = 0x2e;
const LAST_ROW: usize = 0x2f;
const MOST_LESSONS: usize = 9;
/// Lists from race 1, named after one of their jobs when the race has no name.
pub(super) const RACES: [&str; 23] = [
    "human", "bangaa", "nu_mou", "viera", "moogle", "goblin", "jelly", "bomb", "drake", "lamia", "antlion",
    "toughskin", "tonberry", "panther", "malboro", "floateye", "undead", "fairy", "biskmatar", "runeseeker",
    "totema", "li_grim", "judge",
];
pub(super) const KINDS: [&str; 6] = ["unused", "action", "reaction", "support", "monster_action", "combo"];
pub const REACTION: u8 = 2;
pub const SUPPORT: u8 = 3;

#[derive(Clone)]
struct Row {
    name: String,
    /// Name, description and ability numbers, kind, AP.
    bytes: [u8; ROW_BYTES],
}
impl Row {
    fn kind(&self) -> u8 {
        self.bytes[KIND]
    }
    /// Actions, reactions, supports and combos have separate numbers and menus.
    fn group(&self) -> u8 {
        match self.kind() {
            0 | 1 | 4 => 1,
            kind => kind,
        }
    }
    fn ability(&self) -> usize {
        u16::from_le_bytes([self.bytes[4], self.bytes[5]]).into()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowEdit {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability: Option<String>,
    /// Label: where the ability is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ap_cost: Option<u32>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobEdit {
    /// Labels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub race: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<usize>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub job: usize,
    pub ability: String,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetEdit {
    /// Label: the items that use the set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teaches: Option<Vec<Lesson>>,
}
/// Content of the file. Keys are numbers: two digits or more for rows, four for jobs and sets.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ListEdits {
    pub lists: BTreeMap<String, BTreeMap<String, RowEdit>>,
    pub jobs: BTreeMap<String, JobEdit>,
    pub item_sets: BTreeMap<String, SetEdit>,
}

#[derive(Clone)]
pub struct AbilityLists {
    /// By race, from 1. Row 0 is empty in all of them.
    lists: Vec<Vec<Row>>,
    jobs: Vec<u8>,
    pub job_names: Vec<String>,
    links: Vec<u8>,
    /// Names of the items of each set.
    set_items: Vec<String>,
}

impl AbilityLists {
    pub fn new(
        banks: &DescriptorBanks,
        jobs: Vec<u8>,
        job_names: Vec<String>,
        links: &Links,
        set_items: Vec<String>,
        ability_name: impl Fn(usize) -> Result<String, String>,
    ) -> Result<Self, String> {
        let list = |bank: &super::conditional_descriptor_banks::Bank| {
            bank.records.iter().map(|r| Ok(Row { name: ability_name(r.field0.into())?, bytes: r.bytes() })).collect()
        };
        Ok(Self {
            lists: banks.banks.iter().map(list).collect::<Result<_, String>>()?,
            jobs,
            job_names,
            links: links.records.iter().flat_map(|r| r.source_bytes()).collect(),
            set_items,
        })
    }

    fn job(&self, job: usize) -> Option<&[u8]> {
        self.jobs.chunks_exact(metadata52::RECORD_BYTES).nth(job)
    }
    pub fn race(&self, job: u8) -> u8 {
        self.job(job.into()).map_or(0, |record| record[4])
    }
    fn list(&self, race: u8) -> &[Row] {
        usize::from(race).checked_sub(1).and_then(|i| self.lists.get(i)).map_or(&[], Vec::as_slice)
    }
    /// The row of the race's list that a name means: the one of the job when the list repeats it.
    pub fn row(&self, race: u8, job: u8, name: &str, kind: Option<u8>) -> Option<usize> {
        let list = self.list(race);
        if let Some((name, row)) = name.rsplit_once(" #") {
            let row: usize = row.parse().ok().filter(|row| *row != 0)?;
            let found = list.get(row)?;
            return (found.name == name && kind.is_none_or(|k| k == found.kind())).then_some(row);
        }
        let own = self.job(job.into()).map_or(0..=0, |r| usize::from(r[FIRST_ROW])..=usize::from(r[LAST_ROW]));
        let found = || {
            let rows = list.iter().enumerate().skip(1);
            rows.filter(|(_, r)| r.name == name && kind.is_none_or(|k| k == r.kind())).map(|(i, _)| i)
        };
        found().find(|row| own.contains(row)).or_else(|| found().next())
    }
    /// Name of a row, with its number when the name alone means another one.
    pub fn label(&self, race: u8, job: u8, row: usize, kind: Option<u8>) -> Result<String, String> {
        let name = &self.list(race).get(row).ok_or_else(|| format!("no ability {row} in the list"))?.name;
        Ok(if self.row(race, job, name, kind) == Some(row) { name.clone() } else { format!("{name} #{row}") })
    }

    fn set(&self, set: usize) -> Option<&[u8]> {
        self.links.chunks_exact(item_links::RECORD_BYTES).nth(set).filter(|_| set != 0)
    }
    fn lessons(&self, record: &[u8]) -> Result<Vec<Lesson>, String> {
        let pairs = record[2..].chunks_exact(2).take(record[0].into());
        pairs
            .map(|pair| {
                let ability = self.label(self.race(pair[0]), pair[0], pair[1].into(), None)?;
                Ok(Lesson { job: pair[0].into(), ability })
            })
            .collect()
    }
    /// Abilities with a name like this one; some share it.
    fn catalog(&self, name: &str, group: u8) -> Option<&Row> {
        self.lists.iter().flatten().find(|row| row.name == name && row.group() == group)
    }

    pub fn export(&self) -> Result<ListEdits, String> {
        let mut result = ListEdits::default();
        for (i, (race, list)) in RACES.iter().zip(&self.lists).enumerate() {
            let rows = (1..list.len()).map(|row| {
                let edit = RowEdit {
                    ability: Some(self.row_name(i as u8 + 1, row)),
                    kind: Some(KINDS.get(usize::from(list[row].kind())).ok_or("unknown ability kind")?.to_string()),
                    ap_cost: Some(u32::from(list[row].bytes[AP]) * 10),
                };
                Ok((format!("{row:02}"), edit))
            });
            result.lists.insert(race.to_string(), rows.collect::<Result<_, String>>()?);
        }
        for (id, record) in self.jobs.chunks_exact(metadata52::RECORD_BYTES).enumerate() {
            if !(1..=RACES.len()).contains(&usize::from(record[4])) || record[LAST_ROW] == 0 {
                continue;
            }
            let edit = JobEdit {
                name: self.job_names.get(id).cloned(),
                race: Some(RACES[usize::from(record[4]) - 1].into()),
                first: Some(record[FIRST_ROW].into()),
                last: Some(record[LAST_ROW].into()),
            };
            result.jobs.insert(format!("{id:04}"), edit);
        }
        for set in 1..item_links::RECORD_COUNT {
            let record = self.set(set).ok_or("missing item set")?;
            // Eight sets name job 255, which no unit has, so they teach nothing.
            if record[0] != 0 && self.job(record[2].into()).is_none() {
                continue;
            }
            let teaches = Some(self.lessons(record).map_err(|e| format!("item set {set:04}: {e}"))?);
            let items = self.set_items.get(set).cloned().filter(|items| !items.is_empty());
            result.item_sets.insert(format!("{set:04}"), SetEdit { items, teaches });
        }
        Ok(result)
    }
    /// A row as an edit names it: alone, or with its number when the list repeats the name.
    fn row_name(&self, race: u8, row: usize) -> String {
        let list = self.list(race);
        let name = &list[row].name;
        let alone = self.catalog(name, list[row].group()).is_some_and(|r| r.bytes[..6] == list[row].bytes[..6]);
        if alone { name.clone() } else { format!("{name} #{row}") }
    }

    /// The edited lists, for what refers to them, and the segments. `costs` gives the AP of
    /// whole abilities; a row with a cost of its own keeps it.
    pub fn build(&self, edits: &ListEdits, costs: &BTreeMap<usize, u8>) -> Result<(Self, Vec<Segment>), Vec<String>> {
        let mut errors = Vec::new();
        let mut edited = self.clone();
        for row in edited.lists.iter_mut().flatten().filter(|row| row.group() == 1) {
            if let Some(cost) = costs.get(&row.ability()) {
                row.bytes[AP] = *cost;
            }
        }
        for (race, rows) in &edits.lists {
            let Some(at) = RACES.iter().position(|name| name == race) else {
                errors.push(format!("lists: unknown race {race:?}; use one of {}", RACES.join(", ")));
                continue;
            };
            for (key, edit) in rows {
                let top = self.lists[at].len() - 1;
                match number(key, 2, top) {
                    Some(row) => {
                        let result = self.edit_row(at as u8 + 1, row, edit, &mut edited.lists[at][row]);
                        errors.extend(result.err().map(|e| format!("lists {race} {key}: {e}")));
                    }
                    None => errors.push(format!("lists {race} {key}: this list has rows 01 to {top:02}")),
                }
            }
        }
        for (key, edit) in &edits.jobs {
            let result = number(key, 4, metadata52::RECORD_COUNT - 1)
                .ok_or_else(|| "the game has no such job".into())
                .and_then(|job| self.edit_job(job, edit, &mut edited.jobs));
            errors.extend(result.err().map(|e| format!("jobs {key}: {e}")));
        }
        // Lessons may name the new abilities, so they come last.
        let mut links = self.links.clone();
        for (key, edit) in &edits.item_sets {
            let result = number(key, 4, item_links::RECORD_COUNT - 1)
                .ok_or_else(|| format!("item sets go from 0001 to {:04}", item_links::RECORD_COUNT - 1))
                .and_then(|set| {
                    if edit.items.as_ref().is_some_and(|items| Some(items) != self.set_items.get(set)) {
                        return Err("items is only a label; an item chooses its set with ability_set".into());
                    }
                    let record = self.set(set).unwrap();
                    match &edit.teaches {
                        Some(teaches) if !self.lessons(record).is_ok_and(|old| old == *teaches) => {
                            let start = set * item_links::RECORD_BYTES;
                            let target = &mut links[start..start + item_links::RECORD_BYTES];
                            Names { original: self, edited: &edited }.teach(teaches, target)
                        }
                        _ => Ok(()),
                    }
                });
            errors.extend(result.err().map(|e| format!("item_sets {key}: {e}")));
        }
        edited.links = links;
        if !errors.is_empty() {
            return Err(errors.into_iter().map(|e| format!("data/ability_lists.json {e}")).collect());
        }
        let bytes = |list: &[Row]| list.iter().flat_map(|row| row.bytes).collect::<Vec<_>>();
        let mut segments = Vec::new();
        for (i, (old, new)) in self.lists.iter().zip(&edited.lists).enumerate() {
            segments.extend(changed_runs(BANK_OFFSETS[i], &bytes(old), &bytes(new)));
        }
        segments.extend(changed_runs(metadata52::SOURCE_OFFSET, &self.jobs, &edited.jobs));
        segments.extend(changed_runs(item_links::SOURCE_OFFSET, &self.links, &edited.links));
        Ok((edited, segments))
    }

    fn edit_row(&self, race: u8, row: usize, edit: &RowEdit, target: &mut Row) -> Result<(), String> {
        let original = &self.list(race)[row];
        if let Some(name) = edit.ability.as_ref().filter(|name| **name != self.row_name(race, row)) {
            // With a number, a row of this same list; otherwise the ability from any race.
            let found = match self.row(race, 0, name, None).filter(|_| name.contains(" #")) {
                Some(row) => self.list(race).get(row).filter(|row| row.group() == original.group()),
                None => self.catalog(name, original.group()),
            };
            let found = found.ok_or_else(|| match original.group() {
                1 => format!("{name:?} is not the name of an action"),
                kind => format!("{name:?} is not the name of a {}; this place holds one", KINDS[usize::from(kind)]),
            })?;
            let cost = target.bytes[AP];
            *target = found.clone();
            target.bytes[AP] = cost;
        }
        if edit.kind.as_ref().is_some_and(|kind| KINDS[usize::from(original.kind())] != kind) {
            return Err("kind is only a label; it comes with the ability".into());
        }
        if let Some(cost) = edit.ap_cost {
            let ap = encode_ap_cost(cost)?;
            if ap != original.bytes[AP] {
                target.bytes[AP] = ap;
            }
        }
        Ok(())
    }

    fn edit_job(&self, job: usize, edit: &JobEdit, jobs: &mut [u8]) -> Result<(), String> {
        let original = self.job(job).unwrap();
        let top = self.list(original[4]).len().saturating_sub(1);
        if top == 0 {
            return Err("this job has no abilities to learn".into());
        }
        if edit.name.as_ref().is_some_and(|name| Some(name) != self.job_names.get(job))
            || edit.race.as_ref().is_some_and(|race| *race != RACES[usize::from(original[4]) - 1])
        {
            return Err("name and race are only labels".into());
        }
        let first = edit.first.unwrap_or(original[FIRST_ROW].into());
        let last = edit.last.unwrap_or(original[LAST_ROW].into());
        if first == 0 || first > last || last > top {
            return Err(format!("first and last must be rows from 1 to {top}, in order"));
        }
        let start = job * metadata52::RECORD_BYTES;
        (jobs[start + FIRST_ROW], jobs[start + LAST_ROW]) = (first as u8, last as u8);
        Ok(())
    }
}

/// Finds abilities by name after an edit: first in the edited lists, then by the name that the
/// row had in the original ones.
pub struct Names<'a> {
    pub original: &'a AbilityLists,
    pub edited: &'a AbilityLists,
}
impl Names<'_> {
    pub fn row(&self, race: u8, job: u8, name: &str, kind: Option<u8>) -> Option<usize> {
        self.edited.row(race, job, name, kind).or_else(|| self.original.row(race, job, name, kind))
    }
    fn teach(&self, teaches: &[Lesson], target: &mut [u8]) -> Result<(), String> {
        if teaches.len() > MOST_LESSONS {
            return Err(format!("at most {MOST_LESSONS} abilities"));
        }
        target.fill(0);
        target[0] = teaches.len() as u8;
        for (lesson, pair) in teaches.iter().zip(target[2..].chunks_exact_mut(2)) {
            let job = u8::try_from(lesson.job).ok().filter(|job| !self.original.list(self.original.race(*job)).is_empty());
            let job = job.ok_or_else(|| format!("job {} does not learn abilities", lesson.job))?;
            let row = self.row(self.original.race(job), job, &lesson.ability, None);
            let row = row.ok_or_else(|| format!("{:?} is not an ability of the race of job {job}", lesson.ability))?;
            pair.copy_from_slice(&[job, row as u8]);
        }
        Ok(())
    }
}

/// A key written with at least this many digits, from 1 to `top`.
fn number(key: &str, digits: usize, top: usize) -> Option<usize> {
    key.parse().ok().filter(|n| format!("{n:0digits$}") == key && (1..=top).contains(n))
}

#[cfg(test)]
#[path = "ability_assets_tests.rs"]
mod tests;
#[cfg(test)]
pub(super) use tests::sample_lists;
