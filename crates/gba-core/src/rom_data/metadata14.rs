//! Bounded special-unit records indexed through an original biased address.
use super::{metadata52, SourceRange};
use crate::asset_pack::{Extension, Segment};
use crate::ffta_rom;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[path = "metadata14_paging.rs"]
mod paging;
pub use paging::{PagedCharacter, PagedCharacters};
pub(in crate::rom_data) use paging::{
    build_clan_release, build_recruit_offer_release, RECRUIT_CANDIDATE, SPEAKER_COMMAND,
};
pub(crate) use paging::{
    capture_cartridge_bindings, keep_retry_bindings, restore_cartridge_bindings,
    serve_clan_release, serve_encounter_request, serve_guest_release, serve_recruit_request, serve_speaker_request,
    uses_paged_workspace, workspace_seed,
    ENCOUNTER_CODE_CHANGES, ENCOUNTER_RELEASE, ENCOUNTER_REQUEST, PAGED_BYTES, PAGED_TABLE,
    FIRST_LOGICAL_ID, LAST_LOGICAL_ID,
    CLAN_RELEASE_REQUEST, RECRUIT_REQUEST, SPEAKER_REQUEST,
};
pub const ADDRESS_BIAS: u32 = 0x6e6f50;
pub const SOURCE_OFFSET: u32 = 0x6e6f6c;
pub const END_OFFSET: u32 = 0x6e7482;
pub const NEXT_SOURCE: u32 = 0x6e7484;
pub const FIRST_ID: u8 = 2;
pub const RECORD_COUNT: usize = 93;
pub const RECORD_BYTES: usize = 14;
pub const REFERENCES: &[(u32, u32)] = &[
    (0xcd05c, 0xcd07c),
    (0xcf0a6, 0xcf0e8),
    (0xcf168, 0xcf17c),
    (0xcf1a4, 0xcf1b8),
    (0xcf1e0, 0xcf1ec),
    (0xcf20a, 0xcf218),
    (0xcf250, 0xcf25c),
    (0xcf2b4, 0xcf2c0),
    (0xcf370, 0xcf37c),
    (0xcd438, 0xcd44c),
    (0xd252e, 0xd255c),
];
/// Other EUR readers of the same biased address, verified by the relocation probe.
pub const EXTRA_REFERENCES: &[(u32, u32)] = &[
    (0x073c3a, 0x073c84),
    (0x08aab8, 0x08ab10),
    (0x12983a, 0x129864),
];
/// The portrait selector accepts IDs up to this value. This alone does not
/// establish that all game consumers or saves support every ID in this range.
pub const PORTRAIT_SELECTOR_LAST_ID: u8 = 128;
pub const FIRST_AUTHORED_ID: u8 = FIRST_ID + RECORD_COUNT as u8;
/// The original authored recruit encoding represents IDs through 189.
pub const LAST_DIRECT_AUTHORED_ID: u8 = 189;
/// Last authored ID whose name index fits in the metadata byte.
pub const LAST_BYTE_NAME_ID: u8 = FIRST_AUTHORED_ID + (u8::MAX - super::text_short::ENTRY_COUNT as u8);
/// IDs above LAST_BYTE_NAME_ID use the wide story-name lookup.
pub const LAST_AUTHORED_ID: u8 = 254;
const WIDE_NAME_LOOKUP: u32 = 0x0c_d430;
pub(crate) const WIDE_NAME_CODE_CHANGE: (u32, std::ops::Range<u32>) =
    (WIDE_NAME_LOOKUP, 0x0c_cf9c..0x0c_d4d8);

fn build_wide_name_lookup(extension: &mut Extension, segments: &mut Vec<Segment>, paged: bool) -> Result<(), String> {
    use super::{clan_save_assets::call, thumb_asm::{Asm, cond}};
    let mut code = Asm::default();
    let ordinary = code.label();
    let branch = code.label();
    code.ldrb(1, 3, 0); // descriptor character ID
    if paged {
        code.lsl(0, 1, 1);
        code.ldr_word(2, paging::PAGED_NAMES);
        code.add3(0, 0, 2);
        code.ldrh(0, 0, 0);
        code.cmp(0, 0);
        code.b_if(cond::EQ, ordinary);
        code.sub(0, 1);
    } else {
        code.cmp(1, LAST_BYTE_NAME_ID);
        code.b_if(cond::LS, ordinary);
        code.cmp(1, LAST_AUTHORED_ID);
        code.b_if(cond::HI, ordinary);
        code.copy(0, 1);
        code.add(0, super::text_short::ENTRY_COUNT as u8 - FIRST_AUTHORED_ID);
    }
    // The usual name setter narrows its index to a byte. Use the same
    // story table and name-kind field, then rejoin before a template override.
    call(&mut code, branch, 0x0801_6649);
    code.str(0, 7, 0);
    code.mov(1, 131);
    code.lsl(1, 1, 1);
    code.add3(1, 7, 1);
    code.mov(0, 1); // Story name kind.
    code.strb(0, 1, 0);
    code.jump(1, 0x080c_d456);
    code.at(ordinary);
    code.lsl(0, 1, 3);
    code.sub3(0, 0, 1);
    code.lsl(0, 0, 1);
    code.jump(1, 0x080c_d438);
    code.at(branch);
    code.bx(3);
    let entry = extension.add(segments, code.finish()?)?;
    let mut redirect = Asm::default();
    redirect.jump(1, 0x0800_0000 + entry);
    segments.push(Segment { offset: WIDE_NAME_LOOKUP, bytes: redirect.finish()? });
    Ok(())
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: u8,
    pub source_offset: u32,
    pub byte00: u8,
    pub selectors01_02: [u8; 2],
    pub byte03: u8,
    pub halfwords04_06: [u16; 2],
    pub packed08_0a: [u8; 3],
    pub byte0b: u8,
    pub bytes0c_0d: [u8; 2],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaletteSelection {
    pub bank: u8,
    pub source_index: Option<u8>,
}
impl Record {
    pub fn byte(&self, offset: usize) -> Option<u8> {
        Some(match offset {
            0 => self.byte00,
            1..=2 => self.selectors01_02[offset - 1],
            3 => self.byte03,
            4..=7 => (self.halfwords04_06[(offset - 4) / 2] >> (offset % 2 * 8)) as u8,
            8..=10 => self.packed08_0a[offset - 8],
            11 => self.byte0b,
            12..=13 => self.bytes0c_0d[offset - 12],
            _ => return None,
        })
    }
    pub fn source_bytes(&self) -> [u8; RECORD_BYTES] {
        std::array::from_fn(|i| self.byte(i).unwrap())
    }
    /// Diagnostic selection only; live book lookup and original copy still execute.
    pub fn palette(&self, argument: u32) -> PaletteSelection {
        let [a, b, c] = self.packed08_0a;
        let (bank, selector) = if argument as u8 == 1 {
            (a & 15, (a >> 4) | ((b & 15) << 4))
        } else {
            (b >> 4, c)
        };
        PaletteSelection {
            bank,
            source_index: selector.checked_sub(1),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata14 {
    pub address_bias: u32,
    pub source_offset: u32,
    pub first_id: u8,
    pub records: Vec<Record>,
}
impl Metadata14 {
    pub fn validate(&self) -> Result<(), String> {
        if self.address_bias != ADDRESS_BIAS
            || self.source_offset != SOURCE_OFFSET
            || self.first_id != FIRST_ID
            || self.records.len() != RECORD_COUNT
        {
            return Err("Invalid fixed EUR metadata14 extent/bias/count".into());
        }
        for (i, r) in self.records.iter().enumerate() {
            if r.id != FIRST_ID + i as u8
                || r.source_offset != SOURCE_OFFSET + (i * RECORD_BYTES) as u32
            {
                return Err("Invalid metadata14 ID/order/source offset".into());
            }
        }
        Ok(())
    }
    pub fn validate_metadata52(&self, owner: &metadata52::Metadata52) -> Result<(), String> {
        self.validate()?;
        owner.validate()?;
        // Byte02 becomes the live job when the descriptor does not override it.
        // Byte01 has no proven semantic owner and is deliberately not constrained here.
        if self
            .records
            .iter()
            .any(|r| usize::from(r.selectors01_02[1]) >= owner.records.len())
        {
            return Err("Metadata14 byte02 has no parsed metadata52 job owner".into());
        }
        Ok(())
    }
    /// None denotes outside the owned source, never an emulated bounds fallback.
    pub fn record(&self, id: u32) -> Option<&Record> {
        self.records
            .get(usize::from((id as u8).checked_sub(FIRST_ID)?))
    }
    pub fn source_bytes(&self) -> Vec<u8> {
        self.records.iter().flat_map(Record::source_bytes).collect()
    }

    /// Build a relocated EUR table with explicitly supplied rows.
    ///
    /// `self` must be the authenticated dataset for `rom_sha256`. Changes to
    /// existing rows must be included here, because readers are redirected to
    /// the new table rather than to edits at the original address. Unassigned
    /// added rows are zero-filled, not valid character definitions. This is a
    /// low-level compiler primitive: it does not establish a mod API, validate
    /// references or protect identities in cartridge saves.
    pub fn build_relocated(
        &self,
        rom_sha256: &str,
        changes: &BTreeMap<u8, [u8; RECORD_BYTES]>,
        extension: &mut Extension,
    ) -> Result<Vec<Segment>, String> {
        if rom_sha256 != ffta_rom::EUROPE_SHA256 {
            return Err("Character table relocation requires the exact European ROM".into());
        }
        self.validate()?;
        let last_original = usize::from(FIRST_ID) + RECORD_COUNT - 1;
        if changes.keys().any(|id| !(FIRST_ID..=LAST_AUTHORED_ID).contains(id)) {
            return Err("Character row is outside the supported character range".into());
        }
        let Some(last) = changes.keys().copied().max().filter(|id| usize::from(*id) > last_original) else {
            return Err("Character table relocation needs at least one additional row".into());
        };
        let mut table = vec![0; usize::from(FIRST_ID) * RECORD_BYTES];
        table.extend(self.source_bytes());
        table.resize((usize::from(last) + 1) * RECORD_BYTES, 0);
        for (&id, bytes) in changes {
            let start = usize::from(id) * RECORD_BYTES;
            table[start..start + RECORD_BYTES].copy_from_slice(bytes);
        }
        let mut segments = Vec::new();
        let offset = extension.add(&mut segments, table)?;
        let address = (0x0800_0000 + offset).to_le_bytes();
        segments.extend(REFERENCES.iter().chain(EXTRA_REFERENCES).map(|&(_, literal)| Segment {
            offset: literal,
            bytes: address.to_vec(),
        }));
        if last > LAST_BYTE_NAME_ID {
            build_wide_name_lookup(extension, &mut segments, false)?;
        }
        Ok(segments)
    }
    pub fn verify_source(&self, rom: &[u8]) -> Result<(), String> {
        self.validate()?;
        if self != &Catalog::from_rom(rom)?.decoded {
            return Err("Metadata14 differs from authenticated EUR source".into());
        }
        Ok(())
    }
}
fn half(r: &[u8], a: u32) -> u16 {
    u16::from_le_bytes(r[a as usize..a as usize + 2].try_into().unwrap())
}
fn word(r: &[u8], a: u32) -> u32 {
    u32::from_le_bytes(r[a as usize..a as usize + 4].try_into().unwrap())
}
fn literal(r: &[u8], pc: u32, at: u32, target: u32) -> Result<(), String> {
    let v = half(r, pc);
    if v & 0xf800 != 0x4800
        || ((pc + 4) & !3) + u32::from(v & 255) * 4 != at
        || word(r, at) != 0x08000000 + target
    {
        return Err("Metadata14 original biased/next literal mismatch".into());
    }
    Ok(())
}
pub struct Catalog {
    pub decoded: Metadata14,
    pub sources: Vec<SourceRange>,
}
impl Catalog {
    pub fn from_rom(rom: &[u8]) -> Result<Self, String> {
        if ffta_rom::digest(rom) != ffta_rom::EUROPE_SHA256 {
            return Err("Metadata14 requires exact EUR ROM; USA pending".into());
        }
        for &(pc, at) in REFERENCES {
            literal(rom, pc, at, ADDRESS_BIAS)?;
        }
        literal(rom, 0x13762e, 0x137640, NEXT_SOURCE)?;
        for (pc, v) in [
            (0xcbadc, 0x7900),
            (0xcbade, 0x2801),
            (0xcbae0, 0xd900),
            (0xcd056, 0x00c8),
            (0xcd058, 0x1a40),
            (0xcd05a, 0x0040),
            (0xcf162, 0x00c8),
            (0xcf164, 0x1a40),
            (0xcf166, 0x0040),
            (0xcf16c, 0x7901),
            (0xcf16e, 0x7940),
            (0xcf1a8, 0x7981),
            (0xcf1aa, 0x79c0),
            (0xcf1e4, 0x7ac0),
            (0xcf212, 0x7b00),
            (0xcf21c, 0x7b40),
            (0x137628, 0x0058),
            (0x13762a, 0x18c0),
            (0x13762c, 0x0080),
            (0xcf0ae, 0x7a34),
            (0xcf0b2, 0x7a71),
            (0xcf0f4, 0x7ab1),
            (0xcf11c, 0x7a70),
        ] {
            if half(rom, pc) != v {
                return Err(
                    "Metadata14 original stride/predicate/field/palette reader mismatch".into(),
                );
            }
        }
        if rom[END_OFFSET as usize..NEXT_SOURCE as usize] != [0, 0] {
            return Err("Metadata14 trailing gap mismatch".into());
        }
        let raw = &rom[SOURCE_OFFSET as usize..END_OFFSET as usize];
        let records = raw
            .chunks_exact(RECORD_BYTES)
            .enumerate()
            .map(|(i, r)| Record {
                id: FIRST_ID + i as u8,
                source_offset: SOURCE_OFFSET + (i * RECORD_BYTES) as u32,
                byte00: r[0],
                selectors01_02: r[1..3].try_into().unwrap(),
                byte03: r[3],
                halfwords04_06: std::array::from_fn(|i| {
                    u16::from_le_bytes(r[4 + i * 2..6 + i * 2].try_into().unwrap())
                }),
                packed08_0a: r[8..11].try_into().unwrap(),
                byte0b: r[11],
                bytes0c_0d: r[12..14].try_into().unwrap(),
            })
            .collect();
        let decoded = Metadata14 {
            address_bias: ADDRESS_BIAS,
            source_offset: SOURCE_OFFSET,
            first_id: FIRST_ID,
            records,
        };
        decoded.validate_metadata52(&metadata52::Catalog::from_rom(rom)?.decoded)?;
        Ok(Self {
            decoded,
            sources: vec![SourceRange {
                offset: SOURCE_OFFSET,
                length: raw.len() as u32,
                sha256: ffta_rom::digest(raw),
                role: "metadata14/eur-records".into(),
            }],
        })
    }
}

#[cfg(test)]
mod relocation_tests {
    use super::*;

    fn synthetic() -> Metadata14 {
        Metadata14 {
            address_bias: ADDRESS_BIAS,
            source_offset: SOURCE_OFFSET,
            first_id: FIRST_ID,
            records: (0..RECORD_COUNT).map(|i| Record {
                id: FIRST_ID + i as u8,
                source_offset: SOURCE_OFFSET + (i * RECORD_BYTES) as u32,
                byte00: i as u8,
                selectors01_02: [1, 2],
                byte03: 3,
                halfwords04_06: [4, 5],
                packed08_0a: [6, 7, 8],
                byte0b: 9,
                bytes0c_0d: [10, 11],
            }).collect(),
        }
    }

    #[test]
    fn relocated_table_preserves_originals_edits_sparse_rows_and_all_pointers() {
        let source = synthetic();
        let changes = BTreeMap::from([(2, [0x12; RECORD_BYTES]), (95, [0x95; RECORD_BYTES]), (97, [0x97; RECORD_BYTES])]);
        let mut extension = Extension::default();
        extension.add(&mut Vec::new(), vec![0; 12]).unwrap();
        let offset = extension.next();
        let parts = source.build_relocated(ffta_rom::EUROPE_SHA256, &changes, &mut extension).unwrap();
        let table = &parts[0];
        assert_eq!(table.offset, offset);
        assert_eq!(table.bytes.len(), 98 * RECORD_BYTES);
        assert!(table.bytes[..2 * RECORD_BYTES].iter().all(|byte| *byte == 0));
        assert_eq!(&table.bytes[2 * RECORD_BYTES..3 * RECORD_BYTES], &[0x12; RECORD_BYTES]);
        assert_eq!(&table.bytes[94 * RECORD_BYTES..95 * RECORD_BYTES], &source.records[92].source_bytes());
        assert_eq!(&table.bytes[95 * RECORD_BYTES..96 * RECORD_BYTES], &[0x95; RECORD_BYTES]);
        assert_eq!(&table.bytes[96 * RECORD_BYTES..97 * RECORD_BYTES], &[0; RECORD_BYTES]);
        assert_eq!(&table.bytes[97 * RECORD_BYTES..98 * RECORD_BYTES], &[0x97; RECORD_BYTES]);
        let expected = (0x0800_0000 + offset).to_le_bytes();
        assert_eq!(parts.len(), 1 + REFERENCES.len() + EXTRA_REFERENCES.len());
        for (part, &(_, literal)) in parts[1..].iter().zip(REFERENCES.iter().chain(EXTRA_REFERENCES)) {
            assert_eq!(part.offset, literal);
            assert_eq!(part.bytes, expected);
        }
    }

    #[test]
    fn rejects_wrong_region_reserved_rows_and_invalid_source_without_allocating() {
        let source = synthetic();
        let mut extension = Extension::default();
        let before = extension.next();
        for (rom, rows) in [
            ("other", BTreeMap::from([(95, [1; RECORD_BYTES])])),
            (ffta_rom::EUROPE_SHA256, BTreeMap::new()),
            (ffta_rom::EUROPE_SHA256, BTreeMap::from([(94, [1; RECORD_BYTES])])),
            (ffta_rom::EUROPE_SHA256, BTreeMap::from([(1, [1; RECORD_BYTES]), (95, [2; RECORD_BYTES])])),
            (ffta_rom::EUROPE_SHA256, BTreeMap::from([(129, [1; RECORD_BYTES])])),
        ] {
            assert!(source.build_relocated(rom, &rows, &mut extension).is_err());
            assert_eq!(extension.next(), before);
        }
        let mut broken = source;
        broken.records[0].source_offset += 1;
        assert!(broken.build_relocated(ffta_rom::EUROPE_SHA256, &BTreeMap::from([(95, [1; RECORD_BYTES])]), &mut extension).is_err());
        assert_eq!(extension.next(), before);
    }
}
