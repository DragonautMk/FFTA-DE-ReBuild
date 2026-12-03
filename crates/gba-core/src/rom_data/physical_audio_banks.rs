//! Physical M4A tone records and direct wave sources beyond the sequence catalog.
use super::{
    script39_registry_poses::{half, word, PriorSources},
    Resource,
};
use std::{collections::BTreeMap, ops::Range};

const ROM_BASE: u32 = 0x0800_0000;
// The four bank arrays are contiguous, including slots outside the sequence-derived projection.
const TONE_RECORDS: Range<u32> = 0x14d9fc..0x14f160;
const CGB_WAVES: Range<u32> = 0x14f47c..0x14f4fc;
pub(super) const PACKED_BYTES: u64 = 57_131;
const CONDITIONAL_NOTE_BYTES: u64 = 449;
pub(super) const MAX_PACKED_BYTES: u64 = PACKED_BYTES + CONDITIONAL_NOTE_BYTES;

// These are conditional byte views of the original reader, not physical map bounds.
const NOTE_MAPS: [(u32, u32); 8] = [
    (0x14dcfc, 0x14f154),
    (0x14dd08, 0x14f1c0),
    (0x14da74, 0x14f22c),
    (0x14dae0, 0x14f298),
    (0x14daec, 0x14f304),
    (0x14dd44, 0x14f358),
    (0x14db64, 0x14f3ac),
    (0x14dc54, 0x14f3f4),
];

/// Project the complete physical arrays from the authenticated EUR ROM,
/// leaving spans already supplied by the typed sequence-derived catalog in place.
pub(super) fn uncovered_ranges(
    rom: &[u8],
    resources: &[Resource],
    include_note_view: bool,
) -> Result<Vec<(Range<u32>, &'static str)>, String> {
    let prior = PriorSources::new(resources)?;
    let mut pcm = BTreeMap::new();
    let mut cgb = 0u8;
    for at in TONE_RECORDS.step_by(12) {
        match rom[at as usize] {
            kind @ (0 | 8) => {
                let source = word(rom, at + 4)?
                    .checked_sub(ROM_BASE)
                    .ok_or("Invalid physical PCM pointer")?;
                let interpolated = pcm.entry(source).or_insert(false);
                *interpolated |= kind == 0;
            }
            3 => {
                let source = word(rom, at + 4)?
                    .checked_sub(ROM_BASE)
                    .ok_or("Invalid physical CGB pointer")?;
                if !CGB_WAVES.contains(&source) || source % 16 != CGB_WAVES.start % 16 {
                    return Err(format!("Unexpected physical CGB wave at {source:#x}"));
                }
                cgb |= 1 << ((source - CGB_WAVES.start) / 16);
            }
            1 | 2 | 0x40 | 0x80 => {}
            _ => return Err(format!("Unexpected physical tone kind at {at:#x}")),
        }
    }
    if pcm.len() != 285 || cgb != u8::MAX {
        return Err("Incomplete physical audio banks".into());
    }

    let mut ranges = Vec::new();
    ranges.extend(
        prior
            .uncovered(TONE_RECORDS)
            .into_iter()
            .map(|r| (r, "physical-tone-records")),
    );
    if include_note_view {
        for (tone, map) in NOTE_MAPS {
            if rom[tone as usize] != 0x40
                || word(rom, tone + 4)? != ROM_BASE + TONE_RECORDS.start
                || word(rom, tone + 8)? != ROM_BASE + map
            {
                return Err(format!("Unexpected conditional note source at {tone:#x}"));
            }
        }
        if rom[0x14da08] != 0x80 || word(rom, 0x14da0c)? != ROM_BASE + 0x14dd38 {
            return Err("Unexpected conditional rhythm source".into());
        }
        // The beginning and end of the views already belong to tone and CGB
        // sources. Preserve all prior owners in the intervening overlap too.
        ranges.extend(
            prior
                .uncovered(0x14f160..0x14f47c)
                .into_iter()
                .map(|r| (r, "conditional-note-byte-view")),
        );
    }
    ranges.extend(
        prior
            .uncovered(CGB_WAVES)
            .into_iter()
            .map(|r| (r, "direct-cgb-waves")),
    );
    let mut previous_end = 0x150944;
    for (source, interpolates) in pcm {
        let flags = half(rom, source + 2)?;
        let frequency = word(rom, source + 4)?;
        let loop_start = word(rom, source + 8)?;
        let length = word(rom, source + 12)?;
        let end = source
            .checked_add(16 + u32::from(interpolates))
            .and_then(|start| start.checked_add(length))
            .filter(|&end| end as usize <= rom.len())
            .ok_or("Invalid physical PCM extent")?;
        if source % 4 != 0
            || source < previous_end
            || half(rom, source)? != 0
            || !matches!(flags, 0 | 0x4000)
            || frequency == 0
            || loop_start >= length
        {
            return Err(format!("Invalid physical PCM header at {source:#x}"));
        }
        ranges.extend(
            prior
                .uncovered(source..end)
                .into_iter()
                .map(|r| (r, "direct-pcm-waves")),
        );
        previous_end = end;
    }
    if ranges
        .iter()
        .map(|(r, _)| u64::from(r.end - r.start))
        .sum::<u64>()
        != PACKED_BYTES
            + if include_note_view {
                CONDITIONAL_NOTE_BYTES
            } else {
                0
            }
    {
        return Err("Unexpected physical audio bank ownership".into());
    }
    Ok(ranges)
}
