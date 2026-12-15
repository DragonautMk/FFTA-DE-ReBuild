//! Physical commands skipped by the EUR M4A track loops. Keep them out of
//! the reachable instruction graph and its instrument/key projections.
use super::{
    Resource,
    audio_directory::AudioDirectory,
    audio_sequences::{AudioSequences, Code},
    script39_registry_poses::PriorSources,
};
use std::{collections::BTreeMap, ops::Range};

const BASE: u32 = 0x0800_0000;
const JUMPS: usize = 401;
pub(super) const PACKED_BYTES: u64 = 46_942;

/// The physical track ends at the next track or its own aligned header.
/// Decode one optional note with explicit key and velocity, then waits and
/// the first FINE. The following opcode delimits the optional note operands.
fn tail(bytes: &[u8], last: bool) -> Result<(usize, &'static str), String> {
    let note = matches!(bytes, [0xcf..=0xff, 0..=127, 0..=127, 0x80..=0xff, ..]);
    let mut at = if note { 3 } else { 0 };
    while matches!(bytes.get(at), Some(0x80..=0xb0)) {
        at += 1;
    }
    if bytes.get(at) != Some(&0xb1) {
        return Err("Missing M4A track tail terminator".into());
    }
    let end = at + 1;
    let rest = &bytes[end..];
    if last {
        // One final track has a second FINE before its zero alignment.
        // It has no reader in this projection and stays outside the file.
        let padding = rest.strip_prefix(&[0xb1]).unwrap_or(rest);
        if padding.len() > 3 || padding.iter().any(|&b| b != 0) {
            return Err("Invalid M4A track header alignment".into());
        }
    } else if !rest.is_empty() {
        return Err("Unexpected bytes before the next M4A track".into());
    }
    let role = if note {
        "post-jump-note"
    } else if at == 0 {
        "post-jump-end"
    } else {
        "post-jump-waits"
    };
    Ok((end, role))
}

pub(super) fn source_ranges(
    rom: &[u8],
    directory: &AudioDirectory,
    sequences: &AudioSequences,
    resources: &[Resource],
) -> Result<Vec<(Range<u32>, &'static str)>, String> {
    let mut tracks = BTreeMap::new();
    for header in &directory.headers {
        let mut limit = header.source_offset;
        for &address in header.track_addresses.iter().rev() {
            let root = address.checked_sub(BASE).ok_or("Non-ROM M4A track")?;
            let last = limit == header.source_offset;
            if root >= limit || tracks.insert(root, (limit, last)).is_some() {
                return Err("Invalid physical M4A track order".into());
            }
            limit = root;
        }
    }

    let prior = PriorSources::new(resources)?;
    let mut ranges = Vec::with_capacity(JUMPS);
    let mut total = 0;
    for instruction in &sequences.instructions {
        let Code::Jump { target } = instruction.code else {
            continue;
        };
        let pc = instruction.source_offset;
        let (&root, &(limit, last)) = tracks
            .range(..=pc)
            .next_back()
            .ok_or("Missing M4A loop track")?;
        let destination = sequences
            .instruction(target)
            .ok_or("Invalid M4A loop target")?;
        if !instruction.explicit || !(root..pc).contains(&destination.source_offset) {
            return Err("Expected a backward jump within the M4A track".into());
        }
        let start = pc + instruction.source_len() as u32;
        let bytes = rom
            .get(start as usize..limit as usize)
            .ok_or("Invalid M4A track extent")?;
        let (length, role) = tail(bytes, last)?;
        let range = start..start + length as u32;
        if prior.uncovered(range.clone()) != [range.clone()] {
            return Err("M4A track tail overlaps an earlier resource".into());
        }
        total += length as u64;
        ranges.push((range, role));
    }
    if ranges.len() != JUMPS || total != PACKED_BYTES {
        return Err("Incomplete EUR M4A track tail bank".into());
    }
    Ok(ranges)
}
