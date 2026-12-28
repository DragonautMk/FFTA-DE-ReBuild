//! European ability-bank relocation for a single additional race.
use super::{
    conditional_descriptor_bank_zero::BANK_ROOT,
    conditional_descriptor_banks::{Record, BANK_COUNTS, BANK_OFFSETS},
    thumb_asm::{cond, Asm},
};
use crate::{
    asset_pack::{Extension, Segment},
    ffta_rom,
};

const ROM: u32 = 0x0800_0000;
const COUNT: u32 = 0x0cd938;
pub const FIRST_ADDED_RACE: u8 = BANK_OFFSETS.len() as u8 + 1;
const MAX_ROWS: usize = BANK_COUNTS[0];
// Authenticated PC-relative loads of the original ability-bank pointer table.
const BANK_TABLE_LITERALS: [u32; 24] = [
    0x0269f8, 0x029af0, 0x029cd4, 0x02d340, 0x077274, 0x0772ac, 0x077308, 0x07e76c,
    0x07e7d4, 0x07e88c, 0x07eed4, 0x07ef9c, 0x07f08c, 0x0803bc, 0x080438, 0x0804d4,
    0x0d0994, 0x0d0adc, 0x0d0c04, 0x0d0d98, 0x0d0ed0, 0x0d0ee8, 0x0d0f54, 0x0d0f8c,
];

/// Build the additional ability bank and its count for a controlled EUR
/// workspace. Job assignment, race labels, menus and saves have separate
/// readers and need their own integration.
pub fn build_ability_bank(
    rom_sha256: &str,
    rows: &[Record],
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    if rom_sha256 != ffta_rom::EUROPE_SHA256 {
        return Err("The additional race ability bank requires the exact European ROM".into());
    }
    if !(2..=MAX_ROWS).contains(&rows.len()) || rows[0].bytes() != [0; 8] {
        return Err(format!("The race ability bank needs an empty first row and 2 to {MAX_ROWS} rows"));
    }

    let mut segments = Vec::new();
    let added = extension.add(&mut segments, rows.iter().flat_map(Record::bytes).collect())?;
    let pointers = std::iter::once(BANK_ROOT)
        .chain(BANK_OFFSETS)
        .chain(std::iter::once(added))
        .flat_map(|offset| (ROM + offset).to_le_bytes())
        .collect();
    let table = ROM + extension.add(&mut segments, pointers)?;
    for offset in BANK_TABLE_LITERALS {
        segments.push(Segment { offset, bytes: table.to_le_bytes().to_vec() });
    }

    // Keep the original unsigned byte conversion and resume the original
    // count dispatch for every input other than the additional race.
    let mut count = Asm::default();
    let original = count.label();
    count.lsl(0, 0, 24);
    count.lsr(0, 0, 24);
    count.cmp(0, FIRST_ADDED_RACE);
    count.b_if(cond::NE, original);
    count.mov(0, rows.len() as u8);
    count.mov_hi(1, 14);
    count.bx(1);
    count.at(original);
    count.code(0xb500); // push {lr}
    count.sub(0, 1);
    count.jump(1, ROM + COUNT + 8);
    let count = ROM + extension.add(&mut segments, count.finish()?)?;
    let mut jump = Asm::default();
    jump.jump(1, count);
    segments.push(Segment { offset: COUNT, bytes: jump.finish()? });
    Ok(segments)
}

pub(crate) const CODE_CHANGES: [(u32, std::ops::Range<u32>); 1] = [
    (COUNT, COUNT..0x0cd9e8),
];
