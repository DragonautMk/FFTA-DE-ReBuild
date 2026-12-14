//! Compare existing `ffta_unit_probe --dump-candidates` output with the
//! standalone priority model. This tool reads logs; it does not run the game.

mod ffta_priority_trial;

use ffta_priority_trial::{assign_priority_100, Candidate};
use std::collections::BTreeMap;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process::ExitCode;

const RECORD_LEN: usize = 0x14;
const PRIORITY_OFFSET: usize = 0x10;
const MAX_CAPTURED_ENTRIES: usize = 40;
const MAX_CAPTURED_GROUPS: u32 = 16;

type Key = (u64, u32);

#[derive(Debug, PartialEq, Eq)]
enum Phase {
    Before,
    After,
}

#[derive(Debug)]
struct CapturedGroup {
    phase: Phase,
    frame: u64,
    group: u32,
    word0: u32,
    records: Vec<[u8; RECORD_LEN]>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Stats {
    groups: usize,
    candidates: usize,
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn parse_record(token: &str) -> Result<[u8; RECORD_LEN], String> {
    let mut fields = token.split('/');
    let ability = fields
        .next()
        .ok_or("missing ability")?
        .parse::<u16>()
        .map_err(|_| "invalid ability")?;
    let value = fields
        .next()
        .ok_or("missing value")?
        .parse::<i16>()
        .map_err(|_| "invalid signed value")?;
    let priority = fields
        .next()
        .ok_or("missing priority")?
        .parse::<u8>()
        .map_err(|_| "invalid priority")?;
    let raw = fields.next().ok_or("missing raw record")?.as_bytes();
    if fields.next().is_some() || raw.len() != RECORD_LEN * 2 {
        return Err("invalid record length or field count".into());
    }
    let mut bytes = [0; RECORD_LEN];
    for (index, pair) in raw.chunks_exact(2).enumerate() {
        let hi = hex_nibble(pair[0]).ok_or("invalid raw hex")?;
        let lo = hex_nibble(pair[1]).ok_or("invalid raw hex")?;
        bytes[index] = (hi << 4) | lo;
    }
    if u16::from_le_bytes([bytes[0], bytes[1]]) != ability
        || i16::from_le_bytes([bytes[0x0c], bytes[0x0d]]) != value
        || bytes[PRIORITY_OFFSET] != priority
    {
        return Err("record text does not match raw bytes".into());
    }
    Ok(bytes)
}

fn parse_group(body: &str) -> Result<CapturedGroup, String> {
    let parts: Vec<_> = body.split_whitespace().collect();
    if parts.len() < 10
        || parts[1] != "frame"
        || parts[3] != "group"
        || parts[5] != "word0"
        || parts[7] != "entries"
        || parts[9] != "[ability/value/prio/raw]"
    {
        return Err("invalid candidate group header".into());
    }
    let phase = match parts[0] {
        "before" => Phase::Before,
        "after" => Phase::After,
        _ => return Err("invalid candidate group phase".into()),
    };
    let frame = parts[2].parse::<u64>().map_err(|_| "invalid frame")?;
    let group = parts[4].parse::<u32>().map_err(|_| "invalid group")?;
    if group >= MAX_CAPTURED_GROUPS {
        return Err("group exceeds probe capture limit".into());
    }
    if parts[6].len() != 8 {
        return Err("invalid word0".into());
    }
    let word0 = u32::from_str_radix(parts[6], 16).map_err(|_| "invalid word0")?;
    let count = parts[8]
        .parse::<usize>()
        .map_err(|_| "invalid entry count")?;
    if count > MAX_CAPTURED_ENTRIES || parts.len() != 10 + count {
        return Err("entry count does not match captured records".into());
    }
    let records = parts[10..]
        .iter()
        .map(|token| parse_record(token))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CapturedGroup {
        phase,
        frame,
        group,
        word0,
        records,
    })
}

fn compare_pair(before: &CapturedGroup, after: &CapturedGroup) -> Result<usize, String> {
    let location = format!("frame {} group {}", before.frame, before.group);
    if before.word0 != after.word0 {
        return Err(format!("{location}: group pointer changed"));
    }
    if before.records.len() != after.records.len() {
        return Err(format!("{location}: candidate count changed"));
    }
    let mut modeled: Vec<Candidate> = before
        .records
        .iter()
        .map(|record| Candidate {
            value: i16::from_le_bytes([record[0x0c], record[0x0d]]),
            priority: record[PRIORITY_OFFSET],
        })
        .collect();
    assign_priority_100(&mut modeled);
    for (index, ((original, observed), candidate)) in before
        .records
        .iter()
        .zip(&after.records)
        .zip(&modeled)
        .enumerate()
    {
        for byte in 0..RECORD_LEN {
            let expected = if byte == PRIORITY_OFFSET {
                candidate.priority
            } else {
                original[byte]
            };
            if expected != observed[byte] {
                return Err(format!(
                    "{location} candidate {index} byte 0x{byte:02x}: expected 0x{expected:02x}, observed 0x{:02x}",
                    observed[byte]
                ));
            }
        }
    }
    Ok(before.records.len())
}

fn compare<R: BufRead>(reader: R) -> Result<Stats, String> {
    let mut pending = BTreeMap::<Key, CapturedGroup>::new();
    let mut stats = Stats::default();
    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|error| format!("line {}: {error}", index + 1))?;
        let trimmed = line.trim_start();
        if trimmed.starts_with("STATE ") && !pending.is_empty() {
            return Err(format!(
                "line {}: state boundary with unmatched before group",
                index + 1
            ));
        }
        let Some(body) = trimmed.strip_prefix("CANDIDATES") else {
            continue;
        };
        let captured = parse_group(body).map_err(|error| format!("line {}: {error}", index + 1))?;
        let key = (captured.frame, captured.group);
        match captured.phase {
            Phase::Before => {
                if pending.contains_key(&key) {
                    return Err(format!(
                        "line {}: duplicate unmatched before group",
                        index + 1
                    ));
                }
                pending.insert(key, captured);
            }
            Phase::After => {
                let before = pending.remove(&key).ok_or_else(|| {
                    format!(
                        "line {}: after group has no same-frame before group",
                        index + 1
                    )
                })?;
                stats.candidates += compare_pair(&before, &captured)?;
                stats.groups += 1;
            }
        }
    }
    if !pending.is_empty() {
        return Err("end of input with unmatched before group".into());
    }
    if stats.groups == 0 {
        return Err("no paired candidate groups found".into());
    }
    if stats.candidates == 0 {
        return Err("no candidate records in paired groups".into());
    }
    Ok(stats)
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let input = args
        .next()
        .ok_or("usage: ffta-priority-compare <probe-log|->")?;
    if args.next().is_some() {
        return Err("usage: ffta-priority-compare <probe-log|->".into());
    }
    let stats = if input == "-" {
        compare(io::stdin().lock())?
    } else {
        let file = File::open(&input).map_err(|error| format!("cannot read log: {error}"))?;
        compare(BufReader::new(file))?
    };
    println!(
        "PASS: {} paired groups, {} candidate records",
        stats.groups, stats.candidates
    );
    println!("Only captured records are compared; probe output can be capped or incomplete.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("priority comparison failed: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{compare, Stats, RECORD_LEN};
    use std::io::Cursor;

    fn record(ability: u16, value: i16, priority: u8, fill: u8) -> [u8; RECORD_LEN] {
        let mut bytes = [fill; RECORD_LEN];
        bytes[0..2].copy_from_slice(&ability.to_le_bytes());
        bytes[0x0c..0x0e].copy_from_slice(&value.to_le_bytes());
        bytes[0x10] = priority;
        bytes
    }

    fn line(
        phase: &str,
        frame: u64,
        group: u32,
        word0: u32,
        records: &[[u8; RECORD_LEN]],
    ) -> String {
        let entries = records
            .iter()
            .map(|bytes| {
                let ability = u16::from_le_bytes([bytes[0], bytes[1]]);
                let value = i16::from_le_bytes([bytes[0x0c], bytes[0x0d]]);
                let raw = bytes
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>();
                format!("{ability}/{value}/{}/{raw}", bytes[0x10])
            })
            .collect::<Vec<_>>()
            .join(" ");
        format!("  CANDIDATES {phase} frame {frame} group {group} word0 {word0:08x} entries {} [ability/value/prio/raw] {entries}\n", records.len())
    }

    fn valid_pair() -> (String, String) {
        let before = [
            record(1, 4, 10, 7),
            record(2, 0, 11, 8),
            record(3, 5, 12, 9),
            record(4, -1, 13, 10),
        ];
        let mut after = before;
        after[2][0x10] = 100;
        after[3][0x10] = 100;
        (
            line("before", 6, 0, 0x2000000, &before),
            line("after", 6, 0, 0x2000000, &after),
        )
    }

    #[test]
    fn matching_records_and_repeated_pairs_pass() {
        let (before, after) = valid_pair();
        let log = format!("STATE synthetic: frames 0..6\n{before}{after}{before}{after}");
        assert_eq!(
            compare(Cursor::new(log)).unwrap(),
            Stats {
                groups: 2,
                candidates: 8
            }
        );
    }

    #[test]
    fn first_priority_difference_is_reported() {
        let before = [record(1, 1, 10, 2), record(2, -1, 11, 3)];
        let after = before;
        let log = line("before", 1, 0, 0, &before) + &line("after", 1, 0, 0, &after);
        let error = compare(Cursor::new(log)).unwrap_err();
        assert!(
            error.contains("candidate 0 byte 0x10: expected 0x64, observed 0x0a"),
            "{error}"
        );
    }

    #[test]
    fn non_priority_record_change_is_reported() {
        let before = [record(1, 0, 10, 2)];
        let mut after = before;
        after[0][0x10] = 100;
        after[0][7] ^= 1;
        let log = line("before", 2, 0, 0, &before) + &line("after", 2, 0, 0, &after);
        assert!(compare(Cursor::new(log))
            .unwrap_err()
            .contains("candidate 0 byte 0x07"));
    }

    #[test]
    fn malformed_or_contradictory_record_is_rejected() {
        let (before, after) = valid_pair();
        let altered = before.replacen("1/4/10/", "2/4/10/", 1) + &after;
        assert!(compare(Cursor::new(altered))
            .unwrap_err()
            .contains("text does not match raw"));
        let bad_hex = before.replacen("1/4/10/0100", "1/4/10/zz00", 1) + &after;
        assert!(compare(Cursor::new(bad_hex))
            .unwrap_err()
            .contains("invalid raw hex"));
        let truncated =
            "CANDIDATES before frame 0 group 0 word0 00000000 entries 1 [ability/value/prio/raw]\n";
        assert!(compare(Cursor::new(truncated))
            .unwrap_err()
            .contains("entry count"));
    }

    #[test]
    fn incomplete_or_ambiguous_pairs_are_rejected() {
        let (before, after) = valid_pair();
        assert!(compare(Cursor::new(before.clone()))
            .unwrap_err()
            .contains("unmatched before"));
        assert!(compare(Cursor::new(after))
            .unwrap_err()
            .contains("no same-frame before"));
        assert!(compare(Cursor::new(before.clone() + &before))
            .unwrap_err()
            .contains("duplicate unmatched"));
        assert!(compare(Cursor::new(before + "STATE next: frames 0..1\n"))
            .unwrap_err()
            .contains("state boundary"));
        assert!(compare(Cursor::new("no candidate output\n"))
            .unwrap_err()
            .contains("no paired"));
    }

    #[test]
    fn empty_group_and_count_or_pointer_mismatch() {
        let empty_before = line("before", 7, 0, 123, &[]);
        let empty_after = line("after", 7, 0, 123, &[]);
        assert!(compare(Cursor::new(empty_before.clone() + &empty_after))
            .unwrap_err()
            .contains("no candidate records"));
        let (before, after) = valid_pair();
        assert_eq!(
            compare(Cursor::new(
                empty_before.clone() + &empty_after + &before + &after
            ))
            .unwrap(),
            Stats {
                groups: 2,
                candidates: 4
            }
        );
        let mismatch_pointer = line("after", 7, 0, 124, &[]);
        assert!(
            compare(Cursor::new(empty_before.clone() + &mismatch_pointer))
                .unwrap_err()
                .contains("pointer changed")
        );
        let mismatch_count = line("after", 7, 0, 123, &[record(1, 0, 100, 0)]);
        assert!(compare(Cursor::new(empty_before + &mismatch_count))
            .unwrap_err()
            .contains("count changed"));
    }
}
