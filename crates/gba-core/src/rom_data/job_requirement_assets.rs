//! What a unit must have mastered before it can take a job. Format: docs/asset_pack.md.
use super::metadata4::Metadata4;
use super::record_assets::JOBS;
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-job-requirements-1";
/// Jobs that the units of the clan can change to.
const JOB_RANGE: std::ops::RangeInclusive<usize> = 2..=43;
/// Places in the record of a job.
const RACE: usize = 0x04;
const ROW: usize = 0x30;
/// Two jobs with a number of abilities; job 0 is nothing.
const ROW_BYTES: usize = 4;
const MOST_ROWS: usize = 256;
const MOST: usize = 2;
/// The words with the address of the table: 080CC37C lists the jobs of a unit, 08064300 finds new ones.
const WORDS: [u32; 2] = [0x6_434c, 0xc_c470];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Job {
    /// English name, for reading only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// How many action abilities of each job the unit must have mastered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires: Option<BTreeMap<String, u8>>,
}
/// Content of the file. What is absent keeps its original value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Requirements {
    pub jobs: BTreeMap<String, Job>,
}

type Row = BTreeMap<usize, u8>;

fn append_rows(bytes: &mut Vec<u8>, rows: &[Row]) {
    for row in rows {
        let pairs = row.iter().map(|(job, count)| [*job as u8, *count]).chain(std::iter::repeat([0; 2])).take(MOST);
        bytes.extend(pairs.flatten());
    }
}

fn relocate(bytes: Vec<u8>, segments: &mut Vec<Segment>, out: &mut Extension) -> Result<(), String> {
    let at = out.add(segments, bytes)?;
    segments.extend(WORDS.map(|offset| Segment { offset, bytes: (0x0800_0000 + at).to_le_bytes().to_vec() }));
    Ok(())
}

/// Append requirements for direct jobs in the isolated race profile.
pub fn append_race_requirements(
    rom: &[u8],
    required: &[BTreeMap<u8, u8>],
    jobs: &mut [super::metadata52::Record],
    out: &mut Extension,
) -> Result<Vec<Segment>, String> {
    let mut segments = Vec::new();
    merge_race_requirements(rom, required, jobs, &mut segments, out)?;
    Ok(segments)
}

/// Extend the same table used by stock edits, keeping all assigned row indices.
pub fn merge_race_requirements(
    rom: &[u8],
    required: &[BTreeMap<u8, u8>],
    jobs: &mut [super::metadata52::Record],
    segments: &mut Vec<Segment>,
    out: &mut Extension,
) -> Result<(), String> {
    if jobs.len() != required.len()
        || required.iter().any(|row| row.len() > MOST || row.iter().any(|(&id, &count)| id == 0 || count == 0))
    {
        return Err("Each added job needs at most two nonzero mastery requirements".into());
    }
    let table = super::metadata4::Catalog::from_rom(rom)?.decoded;
    let stock = table.source_bytes();
    let existing = compiled_table(segments, &stock)?;
    let bytes = existing.map_or(stock.as_slice(), |table| table.bytes.as_slice());
    let mut rows: Vec<_> = bytes.chunks_exact(ROW_BYTES).map(read_row).collect();
    let original = rows.len();
    for (job, row) in jobs.iter_mut().zip(required) {
        let row: Row = row.iter().map(|(&id, &count)| (usize::from(id), count)).collect();
        let at = rows.iter().position(|known| *known == row).unwrap_or_else(|| {
            rows.push(row);
            rows.len() - 1
        });
        job.bytes_20_33[0x10] = u8::try_from(at).map_err(|_| "The class requirement table is full")?;
    }
    if rows.len() > original {
        let previous = existing.map(|table| table.offset);
        let mut bytes = bytes.to_vec();
        append_rows(&mut bytes, &rows[original..]);
        let mut replacement = Vec::new();
        relocate(bytes, &mut replacement, out)?;
        if let Some(previous) = previous {
            segments.retain(|segment| segment.offset != previous && !WORDS.contains(&segment.offset));
        }
        segments.extend(replacement);
    }
    Ok(())
}

fn compiled_table<'a>(segments: &'a [Segment], stock: &[u8]) -> Result<Option<&'a Segment>, String> {
    let pointers = WORDS.map(|offset| segments.iter().find(|segment| segment.offset == offset));
    let invalid = "The compiled stock prerequisites must share one valid relocated table";
    let (first, second) = match pointers {
        [None, None] => return Ok(None),
        [Some(first), Some(second)] => (first, second),
        _ => return Err(invalid.into()),
    };
    if first.bytes != second.bytes {
        return Err(invalid.into());
    }
    let pointer = u32::from_le_bytes(first.bytes.as_slice().try_into().map_err(|_| invalid)?);
    let offset = pointer.checked_sub(0x0800_0000).filter(|&offset| offset >= crate::asset_pack::EXTENSION_START)
        .ok_or(invalid)?;
    segments.iter().find(|segment| segment.offset == offset
        && segment.bytes.starts_with(stock)
        && segment.bytes.len() % ROW_BYTES == 0
        && segment.bytes.len() <= MOST_ROWS * ROW_BYTES
    ).map(Some).ok_or_else(|| invalid.into())
}

fn number(key: &str) -> Option<usize> {
    key.parse().ok().filter(|id| JOB_RANGE.contains(id) && format!("{id:04}") == key)
}
fn rows(table: &Metadata4) -> Vec<Row> {
    table.records.iter().map(|record| read_row(&record.source_bytes())).collect()
}

fn read_row(bytes: &[u8]) -> Row {
    bytes.chunks_exact(2).filter(|pair| pair[0] != 0).map(|pair| (usize::from(pair[0]), pair[1])).collect()
}
/// `jobs` are the original records.
fn row_of(jobs: &[u8], id: usize) -> usize {
    usize::from(jobs[id * JOBS.record_bytes + ROW])
}
fn race(jobs: &[u8], id: usize) -> u8 {
    jobs[id * JOBS.record_bytes + RACE]
}

pub fn export(table: &Metadata4, jobs: &[u8], name: impl Fn(usize) -> Result<String, String>) -> Result<Requirements, String> {
    table.validate()?;
    let rows = rows(table);
    let job = |id: usize| {
        let row = rows.get(row_of(jobs, id)).ok_or("a job without its requirements")?;
        let requires = row.iter().map(|(job, count)| (format!("{job:04}"), *count)).collect();
        Ok::<_, String>((format!("{id:04}"), Job { name: Some(name(id)?), requires: Some(requires) }))
    };
    Ok(Requirements { jobs: JOB_RANGE.map(job).collect::<Result<_, _>>()? })
}

/// `taken` tells the jobs whose `job_requirement` a mod sets in `data/jobs.json`.
pub fn build(table: &Metadata4, jobs: &[u8], edits: &Requirements, taken: impl Fn(usize) -> bool, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
    table.validate().map_err(|error| vec![error])?;
    let mut rows = rows(table);
    let original = rows.len();
    let (mut segments, mut errors) = (Vec::new(), Vec::new());
    for (key, edit) in &edits.jobs {
        let place = format!("data/job_requirements.json {key}");
        let Some(id) = number(key) else {
            errors.push(format!("{place}: only the jobs from {:04} to {:04} have requirements", JOB_RANGE.start(), JOB_RANGE.end()));
            continue;
        };
        let Some(requires) = &edit.requires else { continue };
        let mut row = Row::new();
        for (other, &count) in requires {
            match number(other) {
                None => errors.push(format!("{place}: there is no job {other:?}; they go from {:04} to {:04}", JOB_RANGE.start(), JOB_RANGE.end())),
                Some(other) if other == id => errors.push(format!("{place}: a job cannot require itself")),
                Some(job) if race(jobs, job) != race(jobs, id) => errors.push(format!("{place}: job {other} is of another race")),
                Some(_) if count == 0 => errors.push(format!("{place}: the number of abilities must be from 1 to 255; leave job {other} out for none")),
                Some(job) => {
                    row.insert(job, count);
                }
            }
        }
        if requires.len() > MOST {
            errors.push(format!("{place}: {} jobs, but the game looks at {MOST}", requires.len()));
        }
        if rows.get(row_of(jobs, id)) == Some(&row) {
            continue;
        }
        if taken(id) {
            errors.push(format!("{place}: data/jobs.json already sets job_requirement of this job; use one of the two"));
        }
        let at = rows.iter().position(|known| *known == row).unwrap_or_else(|| {
            rows.push(row);
            rows.len() - 1
        });
        segments.push(Segment { offset: JOBS.source + (id * JOBS.record_bytes + ROW) as u32, bytes: vec![at as u8] });
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    debug_assert!(rows.len() <= MOST_ROWS);
    if rows.len() > original {
        let mut bytes = table.source_bytes();
        append_rows(&mut bytes, &rows[original..]);
        relocate(bytes, &mut segments, out).map_err(|error| vec![format!("data/job_requirements.json: {error}")])?;
    }
    Ok(segments)
}

#[cfg(test)]
mod tests {
    use super::super::metadata4::{Pair, Record};
    use super::*;
    use serde_json::json;

    /// Jobs 2 to 12 are of one race, the others of another. Job 3 needs two abilities of job 2.
    fn sample() -> (Metadata4, Vec<u8>) {
        let none = Pair { selector: 0, value: 0 };
        let mut records = vec![Record { slots: [none.clone(), none.clone()] }; 20];
        records[3].slots[0] = Pair { selector: 2, value: 2 };
        let mut jobs = vec![0; JOBS.record_bytes * 116];
        for id in 2..=43 {
            jobs[id * JOBS.record_bytes + RACE] = if id < 13 { 1 } else { 2 };
        }
        jobs[3 * JOBS.record_bytes + ROW] = 3;
        (Metadata4 { source_offset: 0x6e_6bf4, records }, jobs)
    }
    fn try_build(edits: serde_json::Value, taken: bool) -> Result<Vec<Segment>, String> {
        let (table, jobs) = sample();
        let edits = serde_json::from_value(json!({ "jobs": edits })).unwrap();
        build(&table, &jobs, &edits, |_| taken, &mut Extension::default()).map_err(|errors| errors.join("\n"))
    }
    fn byte_of(id: usize) -> u32 {
        JOBS.source + (id * JOBS.record_bytes + ROW) as u32
    }

    #[test]
    fn an_export_changes_nothing() {
        let (table, jobs) = sample();
        let file = export(&table, &jobs, |id| Ok(format!("job {id}"))).unwrap();
        assert_eq!((file.jobs.len(), file.jobs["0003"].name.as_deref()), (42, Some("job 3")));
        assert_eq!((file.jobs["0003"].requires.clone().unwrap(), file.jobs["0002"].requires.clone().unwrap().len()), (BTreeMap::from([("0002".into(), 2)]), 0));
        assert_eq!(build(&table, &jobs, &file, |_| true, &mut Extension::default()).unwrap(), []);
    }
    #[test]
    fn known_rows_are_shared_and_new_ones_follow() {
        assert_eq!(try_build(json!({"0004": {"requires": {"0002": 2}}, "0003": {"requires": {}}}), false).unwrap(), [
            Segment { offset: byte_of(3), bytes: vec![0] },
            Segment { offset: byte_of(4), bytes: vec![3] },
        ]);
        let segments = try_build(json!({"0005": {"requires": {"0002": 1, "0004": 9}}, "0006": {"requires": {"0002": 1, "0004": 9}}}), false).unwrap();
        let table = &segments[2];
        assert_eq!((&segments[0], &segments[1].bytes[..]), (&Segment { offset: byte_of(5), bytes: vec![20] }, &[20][..]));
        assert_eq!((table.bytes.len(), &table.bytes[12..16], &table.bytes[80..]), (84, &[2, 2, 0, 0][..], &[2, 1, 4, 9][..]));
        let words: Vec<_> = segments[3..].iter().map(|s| (s.offset, u32::from_le_bytes(s.bytes[..].try_into().unwrap()))).collect();
        assert_eq!(words, WORDS.map(|word| (word, 0x0800_0000 + table.offset)));
    }
    #[test]
    fn impossible_requirements_are_reported() {
        for (edits, expected) in [
            (json!({"0044": {}}), "only the jobs from 0002 to 0043"),
            (json!({"0003": {"requires": {"2": 1}}}), "there is no job \"2\""),
            (json!({"0003": {"requires": {"0003": 1}}}), "cannot require itself"),
            (json!({"0003": {"requires": {"0013": 1}}}), "job 0013 is of another race"),
            (json!({"0003": {"requires": {"0002": 0}}}), "from 1 to 255"),
            (json!({"0003": {"requires": {"0002": 1, "0004": 1, "0005": 1}}}), "3 jobs, but the game looks at 2"),
        ] {
            let error = try_build(edits, false).unwrap_err();
            assert!(error.contains(expected), "{expected} not in:\n{error}");
        }
        assert!(try_build(json!({"0003": {"requires": {}}}), true).unwrap_err().contains("use one of the two"));
    }
}
