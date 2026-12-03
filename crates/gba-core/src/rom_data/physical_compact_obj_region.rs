//! Complete physical EUR compact OBJ banks and their bounded descriptors.
use super::{
    script39_registry_poses::{half, word, PriorSources},
    Resource,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

const ROM_BASE: u32 = 0x0800_0000;
const CODE_END: usize = 0x145600;
const CONSTRUCTOR: i32 = 0x0d9ba8;
const BANKS: Range<u32> = 0x6b3428..0x6cd966;
const WIDE_BANK: u32 = 0x6bb838;
const DESCRIPTOR_BYTES: u32 = 24;
const SETUP_START: u32 = 0x39ac9c;
const SETUP_END: u32 = 0x39ae3c;
const SETUP_SOURCES: [(Range<u32>, &str); 3] = [
    (0x0e65dc..0x0e65e0, "compact-obj-setup-literal"),
    (0x0e66e8..0x0e66ec, "compact-obj-setup-literal"),
    (SETUP_START..SETUP_END, "compact-obj-setup-records"),
];
const INDEXED_SOURCES: [(Range<u32>, &str); 7] = [
    (0x0e76d4..0x0e76e4, "indexed-obj-reader-literals"),
    (0x0e7868..0x0e787c, "indexed-obj-reader-literals"),
    (0x0e7880..0x0e7884, "indexed-obj-reader-literals"),
    (0x0e7948..0x0e794c, "indexed-obj-reader-literals"),
    (0x39b5b8..0x39b7b9, "indexed-obj-descriptors-and-selectors"),
    (0x39b7c8..0x39b7ce, "indexed-obj-parameters"),
    (0x39b7d0..0x39b7fb, "indexed-obj-parameters"),
];
const FIVE_SLOT_SOURCES: [(Range<u32>, &str); 10] = [
    (0x102254..0x102258, "compact-obj-reader-literal"),
    (0x102258..0x10225c, "compact-obj-reader-literal"),
    (0x10226c..0x102270, "compact-obj-reader-literal"),
    (0x102270..0x102274, "compact-obj-reader-literal"),
    (0x3a2a7c..0x3a2b54, "compact-obj-descriptors"),
    (0x3a2b54..0x3a2b68, "compact-obj-descriptor-pointers"),
    (0x3a2b68..0x3a2b6d, "compact-obj-descriptor-counts"),
    (0x3a2b70..0x3a2bd4, "compact-obj-parameters"),
    (0x3a2bd4..0x3a2be8, "compact-obj-parameter-pointers"),
    (0x3a2be8..0x3a2bed, "compact-obj-parameter-values"),
];
const SHARED_INDEXED_SOURCES: [(Range<u32>, &str); 24] = [
    (0x0e4ddc..0x0e4de4, "shared-obj-reader-literals"),
    (0x0e50b8..0x0e50c0, "shared-obj-reader-literals"),
    (0x0e54ac..0x0e54b4, "shared-obj-reader-literals"),
    (0x0e5af8..0x0e5b00, "shared-obj-reader-literals"),
    (0x0e5df8..0x0e5e00, "shared-obj-reader-literals"),
    (0x1099e8..0x1099f4, "parallel-obj-reader-literals"),
    (0x1099f8..0x1099fc, "parallel-obj-reader-literals"),
    (0x109a38..0x109a3c, "parallel-obj-reader-literals"),
    (0x39a88c..0x39a8bc, "shared-obj-descriptors"),
    (0x39a8d4..0x39a91c, "shared-obj-descriptors"),
    (0x39a934..0x39aa24, "shared-obj-descriptors"),
    (0x39aa24..0x39aa2c, "shared-obj-descriptor-pointers"),
    (0x39aa30..0x39aa34, "shared-obj-descriptor-pointers"),
    (0x39aa38..0x39aa80, "shared-obj-descriptor-pointers"),
    (0x39aa80..0x39aa82, "shared-obj-descriptor-counts"),
    (0x39aa83..0x39aa84, "shared-obj-descriptor-counts"),
    (0x39aa85..0x39aa97, "shared-obj-descriptor-counts"),
    (0x3a4ea4..0x3a4eec, "parallel-obj-descriptors"),
    (0x3a4eec..0x3a4ef8, "parallel-obj-descriptor-pointers"),
    (0x3a4ef8..0x3a4fd0, "parallel-obj-descriptors"),
    (0x3a4fd0..0x3a4fdc, "parallel-obj-descriptor-pointers"),
    (0x3a4fdc..0x3a4fdf, "parallel-obj-parameter-values"),
    (0x3a4fe0..0x3a5008, "parallel-obj-parameters"),
    (0x3a5008..0x3a500b, "parallel-obj-parameter-values"),
];
const REMAINING_SOURCES: [(Range<u32>, &str); 31] = [
    (0x0e6e30..0x0e6e34, "remaining-obj-reader-literals"),
    (0x0e7030..0x0e7034, "remaining-obj-reader-literals"),
    (0x0e70a0..0x0e70a4, "remaining-obj-reader-literals"),
    (0x0e8028..0x0e8030, "remaining-obj-reader-literals"),
    (0x0e99e8..0x0e99ec, "remaining-obj-reader-literals"),
    (0x0ea3a4..0x0ea3ac, "remaining-obj-reader-literals"),
    (0x0ebdec..0x0ebdf4, "remaining-obj-reader-literals"),
    (0x0ec224..0x0ec22c, "remaining-obj-reader-literals"),
    (0x0fe43c..0x0fe440, "remaining-obj-reader-literals"),
    (0x0fea94..0x0fea9c, "remaining-obj-reader-literals"),
    (0x10266c..0x102670, "remaining-obj-reader-literals"),
    (0x109158..0x10915c, "remaining-obj-reader-literals"),
    (0x109f04..0x109f08, "remaining-obj-reader-literals"),
    (0x10bdf0..0x10bdf4, "remaining-obj-reader-literals"),
    (0x11a8f4..0x11a8f8, "remaining-obj-reader-literals"),
    (0x11aa6c..0x11aa70, "remaining-obj-reader-literals"),
    (0x39aff0..0x39b058, "remaining-obj-descriptors-and-tables"),
    (0x39b098..0x39b0d0, "remaining-obj-descriptors-and-tables"),
    (0x39ba08..0x39ba72, "remaining-obj-descriptors-and-tables"),
    (0x39c188..0x39c1a0, "remaining-obj-descriptors-and-tables"),
    (0x39c410..0x39c4aa, "remaining-obj-descriptors-and-tables"),
    (0x39ce2c..0x39cf13, "remaining-obj-descriptors-and-tables"),
    (0x39d0e4..0x39d183, "remaining-obj-descriptors-and-tables"),
    (0x3a1978..0x3a19b0, "remaining-obj-descriptors-and-tables"),
    (0x3a1a8c..0x3a1b1c, "remaining-obj-descriptors-and-tables"),
    (0x3a2dac..0x3a2dc4, "remaining-obj-descriptors-and-tables"),
    (0x3a49b0..0x3a4a3c, "remaining-obj-descriptors-and-tables"),
    (0x3a52e0..0x3a5340, "remaining-obj-descriptors-and-tables"),
    (0x3a5e30..0x3a5e78, "remaining-obj-descriptors-and-tables"),
    (0x3a9dcc..0x3a9e8c, "remaining-obj-descriptors-and-tables"),
    (0x3a9eec..0x3a9fcc, "remaining-obj-descriptors-and-tables"),
];
const PACKED_BYTES: u64 = 93_964;
const SETUP_BYTES: u64 = (SETUP_END - SETUP_START) as u64 + 8;
const INDEXED_BYTES: u64 = 606;
const FIVE_SLOT_BYTES: u64 = 382;
const SHARED_INDEXED_BYTES: u64 = 883;
const REMAINING_BYTES: u64 = 1_866;
pub(super) const MAX_PACKED_BYTES: u64 = PACKED_BYTES
    + SETUP_BYTES
    + INDEXED_BYTES
    + FIVE_SLOT_BYTES
    + SHARED_INDEXED_BYTES
    + REMAINING_BYTES;

fn zero_bytes(rom: &[u8], range: Range<u32>) -> bool {
    rom.get(range.start as usize..range.end as usize)
        .is_some_and(|bytes| bytes.iter().all(|&byte| byte == 0))
}

/// Check every offset against consecutive counted records. Empty lists
/// retain their two-byte count, and alignment belongs outside the resource.
fn records(
    rom: &[u8],
    root: u32,
    limit: u32,
    width: u32,
    stride: u32,
    ranges: &mut Vec<Range<u32>>,
) -> Result<(u32, Vec<(u32, u32)>), String> {
    let relative = |at| {
        if width == 2 {
            half(rom, at).map(u32::from)
        } else {
            word(rom, at)
        }
    };
    let bytes = relative(root)?;
    if bytes == 0 || bytes > 4096 || bytes % width != 0 || root + bytes >= limit {
        return Err(format!("Invalid compact OBJ directory at {root:#x}"));
    }
    let mut end = root + bytes;
    ranges.push(root..end);
    let mut entries = Vec::new();
    for index in (root..end).step_by(width as usize) {
        let at = (end + width - 1) & !(width - 1);
        if relative(index)? != at - root || !zero_bytes(rom, end..at) {
            return Err(format!("Invalid compact OBJ entry at {index:#x}"));
        }
        let count = u32::from(half(rom, at)?);
        end = at + 2 + stride * count;
        if end > limit {
            return Err(format!("Compact OBJ record exceeds its bank at {at:#x}"));
        }
        ranges.push(at..end);
        entries.push((at, count));
    }
    Ok((end, entries))
}

fn physical_banks(
    rom: &[u8],
    ranges: &mut Vec<Range<u32>>,
) -> Result<BTreeMap<u32, usize>, String> {
    let mut banks = BTreeMap::new();
    let mut root = BANKS.start;
    loop {
        let flags = if root == WIDE_BANK { 4 } else { 12 };
        let sequence_index = root + u32::from(half(rom, root + 2)?);
        if half(rom, root)? != flags || !(root + 5..BANKS.end).contains(&sequence_index) {
            return Err(format!("Invalid physical compact OBJ bank at {root:#x}"));
        }
        ranges.push(root..root + 4);
        let (list_end, lists) = records(rom, root + 4, sequence_index, 2, 6, ranges)?;
        if sequence_index - list_end > 2 || !zero_bytes(rom, list_end..sequence_index) {
            return Err(format!(
                "Invalid compact OBJ list alignment at {list_end:#x}"
            ));
        }
        let width = if flags & 8 == 0 { 4 } else { 2 };
        let (end, sequences) = records(rom, sequence_index, BANKS.end, width, width, ranges)?;
        for &(at, count) in &sequences {
            for frame in (at + 2..at + 2 + width * count).step_by(width as usize) {
                let list = if width == 2 {
                    u16::from(rom[frame as usize])
                } else {
                    half(rom, frame)?
                };
                if usize::from(list) >= lists.len() {
                    return Err(format!("Bad compact OBJ frame list at {frame:#x}"));
                }
            }
        }
        banks.insert(root, sequences.len());
        if end == BANKS.end {
            break;
        }
        root = (end + 3) & !3;
        if root >= BANKS.end || !zero_bytes(rom, end..root) {
            return Err(format!("Invalid compact OBJ bank alignment at {end:#x}"));
        }
    }
    if banks.len() != 199 {
        return Err("Incomplete physical compact OBJ region".into());
    }
    Ok(banks)
}

fn stack_source(code: &[u16], call: usize, slot: u16, load: u16) -> Option<usize> {
    let store = (call.saturating_sub(29)..call)
        .rev()
        .find(|&at| code[at] & 0xf8ff == (0x9000 | slot))?;
    let at = store.checked_sub(1)?;
    (code[at] & 0xf800 == load && (code[at] >> 8) & 7 == (code[store] >> 8) & 7).then_some(at)
}

fn direct_descriptors(
    rom: &[u8],
    descriptors: &mut Vec<Range<u32>>,
    literals: &mut Vec<Range<u32>>,
) -> Result<(), String> {
    let code: Vec<_> = rom[..CODE_END]
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let mut scanned = 0;
    let mut selected = 0;
    for (index, pair) in code.windows(2).enumerate() {
        if pair[0] & 0xf800 != 0xf000 || pair[1] & 0xf800 != 0xf800 {
            continue;
        }
        let displacement = i32::from(pair[0] & 0x07ff) << 12 | i32::from(pair[1] & 0x07ff) << 1;
        let signed = (displacement << 9) >> 9;
        if (index as i32) * 2 + 4 + signed != CONSTRUCTOR {
            continue;
        }
        scanned += 1;
        let (Some(count), Some(root)) = (
            stack_source(&code, index, 0, 0x2000),
            stack_source(&code, index, 2, 0x4800),
        ) else {
            continue;
        };
        let block = &code[count.min(root)..index];
        if block.iter().any(|&op| {
            matches!(op & 0xf800, 0xe000 | 0xf000 | 0xf800)
                || op & 0xf000 == 0xd000
                || matches!(op & 0xff00, 0x4700 | 0xb000 | 0xb500 | 0xbd00)
        }) {
            return Err(format!(
                "Unexpected compact OBJ caller branch at {:#x}",
                index * 2
            ));
        }
        let literal = ((root as u32 * 2 + 4) & !3) + 4 * u32::from(code[root] & 0xff);
        let start = word(rom, literal)?
            .checked_sub(ROM_BASE)
            .ok_or("Invalid compact OBJ descriptor pointer")?;
        let count = u32::from(code[count] & 0xff);
        if !(0x39a700..0x3acc00).contains(&start) || !(1..=8).contains(&count) {
            return Err(format!(
                "Invalid compact OBJ call arguments at {:#x}",
                index * 2
            ));
        }
        descriptors.push(start..start + DESCRIPTOR_BYTES * count);
        literals.push(literal..literal + 4);
        selected += 1;
    }
    if (scanned, selected) != (258, 222) {
        return Err("Incomplete compact OBJ direct caller census".into());
    }
    Ok(())
}

fn merge(mut ranges: Vec<Range<u32>>) -> Vec<Range<u32>> {
    ranges.sort_unstable_by_key(|range| (range.start, range.end));
    let mut merged: Vec<Range<u32>> = Vec::new();
    for range in ranges {
        if let Some(last) = merged.last_mut() {
            if range.start <= last.end {
                last.end = last.end.max(range.end);
                continue;
            }
        }
        merged.push(range);
    }
    merged
}

fn verify_setups(rom: &[u8], banks: &BTreeMap<u32, usize>) -> Result<(), String> {
    if word(rom, 0x0e65dc)? != ROM_BASE + SETUP_START
        || word(rom, 0x0e66e8)? != ROM_BASE + SETUP_START + 4
    {
        return Err("Invalid compact OBJ setup literals".into());
    }
    let setups = rom
        .get(SETUP_START as usize..SETUP_END as usize)
        .ok_or("Missing compact OBJ setup records")?;
    for (row, count) in setups.chunks_exact(52).zip([1, 2, 1, 1, 2, 1, 1, 2]) {
        let end = 4 + 12 * usize::from(count);
        if row[..4] != [count, 0, 0, 0] || row[end..].iter().any(|&byte| byte != 0) {
            return Err("Invalid compact OBJ setup record extent".into());
        }
        for child in row[4..end].chunks_exact(12) {
            let root = u32::from_le_bytes(child[8..12].try_into().unwrap()).wrapping_sub(ROM_BASE);
            if child[1] > 1
                || !banks
                    .get(&root)
                    .is_some_and(|&sequences| usize::from(child[0]) < sequences)
            {
                return Err("Invalid compact OBJ setup bank or sequence".into());
            }
        }
    }
    Ok(())
}

fn verify_indexed_descriptors(rom: &[u8], banks: &BTreeMap<u32, usize>) -> Result<(), String> {
    let literals = [
        (0x0e76d4, 0x39b7b3),
        (0x0e76d8, 0x39b7a4),
        (0x0e76dc, 0x39b7d0),
        (0x0e76e0, 0x39b7f8),
        (0x0e7868, 0x39b7b0),
        (0x0e786c, 0x39b798),
        (0x0e7870, 0x39b7bc),
        (0x0e7874, 0xb47d44),
        (0x0e7878, 0x39b7cb),
        (0x0e7880, 0x39b7c8),
        (0x0e7948, 0x39b7b6),
    ];
    for (at, target) in literals {
        if word(rom, at)? != ROM_BASE + target {
            return Err("Invalid indexed compact OBJ reader literal".into());
        }
    }
    let starts = [
        0x39b5b8, 0x39b5e8, 0x39b660, 0x39b6c0, 0x39b708, 0x39b750, 0x39b798,
    ];
    let counts = [2u8, 5, 4, 3, 3, 3];
    let roots = [0x6b5cf8, 0x6b6448, 0x6b6e4c, 0x6b5358, 0x6b551c, 0x6b5828];
    if rom.get(0x39b7b0..0x39b7b6) != Some(counts.as_slice()) {
        return Err("Invalid indexed compact OBJ descriptor counts".into());
    }
    for (index, ((&start, &count), &root)) in
        starts[..6].iter().zip(&counts).zip(&roots).enumerate()
    {
        if word(rom, 0x39b798 + 4 * index as u32)? != ROM_BASE + start
            || starts[index + 1] - start != DESCRIPTOR_BYTES * u32::from(count)
        {
            return Err("Invalid indexed compact OBJ descriptor directory".into());
        }
        for at in (start..starts[index + 1]).step_by(DESCRIPTOR_BYTES as usize) {
            let sequence = usize::from(half(rom, at + 4)?);
            if word(rom, at)? != ROM_BASE + root || !banks.get(&root).is_some_and(|&n| sequence < n)
            {
                return Err("Invalid indexed compact OBJ descriptor selection".into());
            }
        }
    }
    Ok(())
}

fn verify_five_slot_descriptors(rom: &[u8], banks: &BTreeMap<u32, usize>) -> Result<(), String> {
    for (at, target) in [
        (0x102254, 0x3a2b68),
        (0x102258, 0x3a2b54),
        (0x10226c, 0x3a2bd4),
        (0x102270, 0x3a2be8),
    ] {
        if word(rom, at)? != ROM_BASE + target {
            return Err("Invalid five-slot compact OBJ reader literal".into());
        }
    }
    let starts = [0x3a2a7c, 0x3a2adc, 0x3a2af4, 0x3a2b0c, 0x3a2b24, 0x3a2b54];
    let counts = [4u8, 1, 1, 1, 2];
    let roots = [
        0x6c0840, 0x6bfd78, 0x6bfd78, 0x6bfd78, 0x6c08b0, 0x6c0920, 0x6c0a54, 0x6c0c60, 0x6beb78,
    ];
    let selectors = [0usize, 1, 2, 3, 0, 0, 0, 0, 0];
    if rom.get(0x3a2b68..0x3a2b6d) != Some(counts.as_slice())
        || rom.get(0x3a2be8..0x3a2bed) != Some(&[60, 30, 70, 60, 30])
    {
        return Err("Invalid five-slot compact OBJ selector tables".into());
    }
    let mut row = 0;
    for (index, (&start, &count)) in starts[..5].iter().zip(&counts).enumerate() {
        if word(rom, 0x3a2b54 + 4 * index as u32)? != ROM_BASE + start
            || word(rom, 0x3a2bd4 + 4 * index as u32)? != ROM_BASE + 0x3a2b70 + 20 * index as u32
            || starts[index + 1] - start != DESCRIPTOR_BYTES * u32::from(count)
        {
            return Err("Invalid five-slot compact OBJ directory".into());
        }
        for at in (start..starts[index + 1]).step_by(DESCRIPTOR_BYTES as usize) {
            let root = roots[row];
            let sequence = usize::from(half(rom, at + 4)?);
            if word(rom, at)? != ROM_BASE + root
                || sequence != selectors[row]
                || !banks.get(&root).is_some_and(|&n| sequence < n)
            {
                return Err("Invalid five-slot compact OBJ descriptor selection".into());
            }
            row += 1;
        }
    }
    Ok(())
}

fn verify_shared_indexed_descriptors(
    rom: &[u8],
    banks: &BTreeMap<u32, usize>,
) -> Result<(), String> {
    for (at, target) in [
        (0x0e4b7c, 0x39aa80),
        (0x0e4b80, 0x39aa24),
        (0x0e4ddc, 0x39aa80),
        (0x0e4de0, 0x39aa24),
        (0x0e50b8, 0x39aa80),
        (0x0e50bc, 0x39aa24),
        (0x0e54ac, 0x39aa80),
        (0x0e54b0, 0x39aa24),
        (0x0e5af8, 0x39aa80),
        (0x0e5afc, 0x39aa24),
        (0x0e5df8, 0x39aa80),
        (0x0e5dfc, 0x39aa24),
        (0x1099e8, 0x3a4eec),
        (0x1099ec, 0x3a4fe0),
        (0x1099f0, 0x3a5008),
        (0x1099f8, 0x3a4fdc),
        (0x109a38, 0x3a4fd0),
    ] {
        if word(rom, at)? != ROM_BASE + target {
            return Err("Invalid shared indexed compact OBJ reader literal".into());
        }
    }
    let counts = [
        1u8, 1, 1, 3, 1, 1, 1, 0, 2, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 2, 2,
    ];
    let pointers = [
        0x39a88c, 0x39a8a4, 0x39a8bc, 0x39a8d4, 0x39a91c, 0x39a91c, 0x39a934, 0, 0x39a94c,
        0x39a97c, 0x39a8bc, 0x39a994, 0x39a9ac, 0x39a9ac, 0x39a9ac, 0x39a9ac, 0, 0, 0x39a8bc, 0, 0,
        0x39a9c4, 0x39a9f4,
    ];
    if rom.get(0x39aa80..0x39aa97) != Some(counts.as_slice()) {
        return Err("Invalid shared indexed compact OBJ counts".into());
    }
    for (index, &target) in pointers.iter().enumerate() {
        let expected = if target == 0 { 0 } else { ROM_BASE + target };
        if word(rom, 0x39aa24 + 4 * index as u32)? != expected {
            return Err("Invalid shared indexed compact OBJ pointer".into());
        }
    }
    for (table, starts) in [
        (0x3a4eec, [0x3a4ea4, 0x3a4ebc, 0x3a4ed4]),
        (0x3a4fd0, [0x3a4ef8, 0x3a4f40, 0x3a4f88]),
    ] {
        for (index, target) in starts.into_iter().enumerate() {
            if word(rom, table + 4 * index as u32)? != ROM_BASE + target {
                return Err("Invalid parallel indexed compact OBJ pointer".into());
            }
        }
    }
    if rom.get(0x3a4fdc..0x3a4fdf) != Some(&[20, 30, 40])
        || rom.get(0x3a5008..0x3a500b) != Some(&[45, 68, 100])
    {
        return Err("Invalid parallel indexed compact OBJ values".into());
    }
    let rows = [
        (0x6c1ab4, 0),
        (0x6c14f4, 0),
        (0x6c12c8, 0),
        (0x6c19e0, 0),
        (0x6c19e0, 1),
        (0x6c19e0, 2),
        (0x6c173c, 0),
        (0x6c1568, 0),
        (0x6c1400, 0),
        (0x6c1400, 1),
        (0x6c5b84, 0),
        (0x6b5358, 1),
        (0x6c6c20, 0),
        (0x6c75c8, 1),
        (0x6cc1d4, 0),
        (0x6c75c8, 1),
        (0x6cc1d4, 1),
        (0x6b7f8c, 0),
        (0x6b7f8c, 1),
        (0x6b7f8c, 2),
        (0x6b5358, 1),
        (0x6b5358, 2),
        (0x6b5358, 0),
        (0x6b551c, 1),
        (0x6b551c, 2),
        (0x6b551c, 0),
        (0x6b5828, 0),
        (0x6b5828, 1),
        (0x6b5828, 2),
    ];
    let offsets = (0x39a88c..0x39aa24)
        .step_by(DESCRIPTOR_BYTES as usize)
        .chain((0x3a4ea4..0x3a4eec).step_by(DESCRIPTOR_BYTES as usize))
        .chain((0x3a4ef8..0x3a4fd0).step_by(DESCRIPTOR_BYTES as usize));
    for (at, (root, sequence)) in offsets.zip(rows) {
        if word(rom, at)? != ROM_BASE + root
            || usize::from(half(rom, at + 4)?) != sequence
            || !banks.get(&root).is_some_and(|&n| sequence < n)
        {
            return Err("Invalid shared indexed compact OBJ descriptor".into());
        }
    }
    Ok(())
}

fn verify_remaining_descriptors(rom: &[u8], banks: &BTreeMap<u32, usize>) -> Result<(), String> {
    for (at, target) in [
        (0x0e6e30, 0x39b050),
        (0x0e7030, 0x39b0c8),
        (0x0e70a0, 0x39b0c8),
        (0x0e8028, 0x39ba70),
        (0x0e802c, 0x39ba68),
        (0x0e99e8, 0x39c188),
        (0x0ea3a4, 0x39c4a8),
        (0x0ea3a8, 0x39c4a0),
        (0x0ebdec, 0x39cf10),
        (0x0ebdf0, 0x39cf04),
        (0x0ec224, 0x39d180),
        (0x0ec228, 0x39d174),
        (0x0fe43c, 0x3a19a8),
        (0x0fea94, 0x3a1a8c),
        (0x0fea98, 0x3a1ad4),
        (0x10266c, 0x3a2dac),
        (0x109158, 0x3a4a28),
        (0x109f04, 0x3a52e0),
        (0x10bdf0, 0x3a5e30),
        (0x11a8f4, 0x3a9fac),
        (0x11aa6c, 0x3a9fbc),
    ] {
        if word(rom, at)? != ROM_BASE + target {
            return Err("Invalid remaining compact OBJ reader literal".into());
        }
    }
    let tables: [(u32, &[(u32, u8)], Option<u32>); 9] = [
        (0x39b050, &[(0x39aff0, 2), (0x39b020, 2)], None),
        (0x39b0c8, &[(0x39b098, 1), (0x39b0b0, 1)], None),
        (0x39ba68, &[(0x39ba08, 2), (0x39ba38, 2)], Some(0x39ba70)),
        (0x39c4a0, &[(0x39c410, 3), (0x39c458, 3)], Some(0x39c4a8)),
        (
            0x39cf04,
            &[(0x39ce2c, 3), (0x39ce74, 3), (0x39cebc, 3)],
            Some(0x39cf10),
        ),
        (
            0x39d174,
            &[(0x39d0e4, 2), (0x39d114, 2), (0x39d144, 2)],
            Some(0x39d180),
        ),
        (0x3a19a8, &[(0x3a1978, 1), (0x3a1990, 1)], None),
        (
            0x3a4a28,
            &[
                (0x3a49b0, 1),
                (0x3a49c8, 1),
                (0x3a49e0, 1),
                (0x3a49f8, 1),
                (0x3a4a10, 1),
            ],
            None,
        ),
        (
            0x3a9fac,
            &[
                (0x3a9f4c, 4),
                (0x3a9eec, 4),
                (0x3a9eec, 4),
                (0x3a9f4c, 4),
                (0x3a9e2c, 4),
                (0x3a9dcc, 4),
                (0x3a9dcc, 4),
                (0x3a9e2c, 4),
            ],
            None,
        ),
    ];
    let mut rows = BTreeSet::new();
    for (table, entries, count_table) in tables {
        for (index, &(start, count)) in entries.iter().enumerate() {
            if word(rom, table + 4 * index as u32)? != ROM_BASE + start
                || count_table
                    .is_some_and(|offset| rom.get((offset as usize) + index) != Some(&count))
            {
                return Err("Invalid remaining compact OBJ directory".into());
            }
            rows.extend(
                (start..start + DESCRIPTOR_BYTES * u32::from(count))
                    .step_by(DESCRIPTOR_BYTES as usize),
            );
        }
    }
    for (start, count) in [
        (0x39c188, 1),
        (0x3a1a8c, 3),
        (0x3a1ad4, 3),
        (0x3a2dac, 1),
        (0x3a52e0, 4),
        (0x3a5e30, 3),
    ] {
        rows.extend((start..start + DESCRIPTOR_BYTES * count).step_by(DESCRIPTOR_BYTES as usize));
    }
    if rows.len() != 69 {
        return Err("Incomplete remaining compact OBJ descriptors".into());
    }
    let mut roots = BTreeSet::new();
    for at in rows {
        let root = word(rom, at)?.wrapping_sub(ROM_BASE);
        let sequence = usize::from(half(rom, at + 4)?);
        if !banks.get(&root).is_some_and(|&n| sequence < n) {
            return Err("Invalid remaining compact OBJ descriptor selection".into());
        }
        roots.insert(root);
    }
    if roots.len() != 29 {
        return Err("Incomplete remaining compact OBJ child banks".into());
    }
    Ok(())
}

/// Preserve earlier owners while publishing the physical banks and setup data.
pub(super) fn uncovered_ranges(
    rom: &[u8],
    resources: &[Resource],
    include_setups: bool,
    include_indexed: bool,
    include_five_slot: bool,
    include_shared_indexed: bool,
    include_remaining: bool,
) -> Result<Vec<(Range<u32>, &'static str)>, String> {
    let mut bank_ranges = Vec::new();
    let banks = physical_banks(rom, &mut bank_ranges)?;
    let mut descriptors = Vec::new();
    let mut literals = vec![
        0x0eb9b8..0x0eb9c0,
        0x0edae4..0x0edae8,
        0x0edc5c..0x0edc60,
        0x123f8c..0x123f90,
    ];
    direct_descriptors(rom, &mut descriptors, &mut literals)?;
    if rom.get(0x39cc78..0x39cc7b) != Some(&[2, 2, 2]) {
        return Err("Unexpected Firaga descriptor count table".into());
    }
    for (table, count) in [(0x39cc6c, 2), (0x39d7cc, 2), (0x39d7d8, 1)] {
        for slot in 0..3 {
            let root = word(rom, table + slot * 4)?
                .checked_sub(ROM_BASE)
                .ok_or("Invalid compact OBJ table pointer")?;
            descriptors.push(root..root + DESCRIPTOR_BYTES * count);
        }
    }
    let descriptors = merge(descriptors);
    let mut rows = 0;
    for range in &descriptors {
        if (range.end - range.start) % DESCRIPTOR_BYTES != 0 {
            return Err("Unaligned compact OBJ descriptor range".into());
        }
        for at in range.clone().step_by(DESCRIPTOR_BYTES as usize) {
            let bank = word(rom, at)?.wrapping_sub(ROM_BASE);
            let selector = usize::from(half(rom, at + 4)?);
            if !banks.get(&bank).is_some_and(|&count| selector < count) {
                return Err(format!("Invalid descriptor selection at {at:#x}"));
            }
            rows += 1;
        }
    }
    if rows != 548 {
        return Err("Incomplete compact OBJ descriptors".into());
    }
    let prior = PriorSources::new(resources)?;
    let mut ranges = Vec::new();
    for (group, role) in [
        (merge(bank_ranges), "banks"),
        (descriptors, "descriptors"),
        (
            vec![0x39cc6c..0x39cc7b, 0x39d7cc..0x39d7e4],
            "selector_tables",
        ),
        (merge(literals), "reader_literals"),
    ] {
        for range in group {
            ranges.extend(
                prior
                    .uncovered(range)
                    .into_iter()
                    .map(|missing| (missing, role)),
            );
        }
    }
    let mut packed_bytes = PACKED_BYTES;
    if include_setups {
        verify_setups(rom, &banks)?;
        for (range, role) in SETUP_SOURCES {
            if prior.uncovered(range.clone()) != [range.clone()] {
                return Err("Unexpected compact OBJ setup source owner".into());
            }
            ranges.push((range, role));
        }
        packed_bytes += SETUP_BYTES;
    }
    if include_indexed {
        verify_indexed_descriptors(rom, &banks)?;
        for (range, role) in INDEXED_SOURCES {
            if prior.uncovered(range.clone()) != [range.clone()] {
                return Err("Unexpected indexed compact OBJ source owner".into());
            }
            ranges.push((range, role));
        }
        packed_bytes += INDEXED_BYTES;
    }
    if include_five_slot {
        verify_five_slot_descriptors(rom, &banks)?;
        for (range, role) in FIVE_SLOT_SOURCES {
            if prior.uncovered(range.clone()) != [range.clone()] {
                return Err("Unexpected five-slot compact OBJ source owner".into());
            }
            ranges.push((range, role));
        }
        packed_bytes += FIVE_SLOT_BYTES;
    }
    if include_shared_indexed {
        verify_shared_indexed_descriptors(rom, &banks)?;
        for range in [
            0x0e4b7c..0x0e4b84,
            0x39a8bc..0x39a8d4,
            0x39a91c..0x39a934,
            0x39aa2c..0x39aa30,
            0x39aa34..0x39aa38,
            0x39aa82..0x39aa83,
            0x39aa84..0x39aa85,
        ] {
            if !prior.uncovered(range).is_empty() {
                return Err("Missing shared indexed compact OBJ prior owner".into());
            }
        }
        for (range, role) in SHARED_INDEXED_SOURCES {
            if prior.uncovered(range.clone()) != [range.clone()] {
                return Err("Unexpected shared indexed compact OBJ source owner".into());
            }
            ranges.push((range, role));
        }
        packed_bytes += SHARED_INDEXED_BYTES;
    }
    if include_remaining {
        verify_remaining_descriptors(rom, &banks)?;
        if !ranges
            .iter()
            .any(|(range, _)| range.start <= 0x3a9e8c && range.end >= 0x3a9eec)
        {
            return Err("Missing existing compact OBJ descriptor owner".into());
        }
        for (range, role) in REMAINING_SOURCES {
            if prior.uncovered(range.clone()) != [range.clone()] {
                return Err("Unexpected remaining compact OBJ source owner".into());
            }
            ranges.push((range, role));
        }
        packed_bytes += REMAINING_BYTES;
    }
    ranges.sort_unstable_by_key(|(range, _)| range.start);
    if ranges
        .windows(2)
        .any(|pair| pair[0].0.end > pair[1].0.start)
        || ranges
            .iter()
            .map(|(range, _)| u64::from(range.end - range.start))
            .sum::<u64>()
            != packed_bytes
    {
        return Err("Unexpected physical compact OBJ source ownership".into());
    }
    Ok(ranges)
}
