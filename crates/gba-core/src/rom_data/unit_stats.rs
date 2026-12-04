//! Battle-unit field layout read off the original EUR unit-stat getter.
//!
//! The getter at [`GETTER`] takes `(unit, stat)` and dispatches `stat` 0..=0x44 through a
//! 69-entry jump table at [`TABLE`]. Each case either loads one unit field or returns its
//! address. [`decode`] re-derives [`STAT_FIELDS`] from those instructions, so offsets and
//! widths are EUR facts. [`STAT_NAMES`] are leads from the USA decompilation reference
//! (docs/development/DECOMP_REFERENCE_TODO.md, DREF-10): they are not yet observed in
//! ordinary play. The guest keeps executing the original getter; nothing here replaces it.

pub const GETTER: u32 = 0x0cb7fc;
pub const TABLE: u32 = 0x0cb818;
/// Shared `pop {r1}; bx r1` tail every case branches to.
pub const EPILOGUE: u32 = 0x0cbad0;
pub const STAT_COUNT: usize = 69;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    U8,
    S8,
    U16,
    S16,
    U32,
    /// The case returns `unit + offset` instead of loading it.
    Address,
}

use Access::*;

/// `(byte offset in the unit, access)` for each stat id.
pub const STAT_FIELDS: [(u16, Access); STAT_COUNT] = [
    (0x00, U32),
    (0x04, U8),
    (0x05, U8),
    (0x06, U8),
    (0x07, U8),
    (0x08, U8),
    (0x09, U8),
    (0x0a, U8),
    (0x0b, U8),
    (0x0c, Address),
    (0x0c, U8),
    (0x0d, U8),
    (0x0e, U8),
    (0x0f, U8),
    (0x10, U8),
    (0x11, U8),
    (0x12, U8),
    (0x13, U8),
    (0x14, U8),
    (0x18, U16),
    (0x1a, U16),
    (0x1c, U16),
    (0x1e, U16),
    (0x20, U16),
    (0x22, U16),
    (0x24, U16),
    (0x26, U16),
    (0x28, U16),
    (0x2a, Address),
    (0x2a, U16),
    (0x2c, U16),
    (0x2e, U16),
    (0x30, U16),
    (0x32, U16),
    (0x34, Address),
    (0xd0, S16),
    (0xd2, S16),
    (0xd4, S16),
    (0xd6, U16),
    (0xd8, Address),
    (0xd8, U8),
    (0xd9, U8),
    (0xda, U8),
    (0xdb, U8),
    (0xdc, U8),
    (0xdd, U8),
    (0xde, U8),
    (0xdf, U8),
    (0xe0, U8),
    (0xe1, U8),
    (0xe2, U8),
    (0xe3, U8),
    (0xe4, U8),
    (0xe5, U8),
    (0xe6, U8),
    (0xe7, U8),
    (0xe8, Address),
    (0xf1, U8),
    (0xf2, U8),
    (0xf3, U8),
    (0xf4, U8),
    (0xf5, U8),
    (0xf6, U8),
    (0xf7, U8),
    (0xf8, U8),
    (0xf9, U8),
    (0xfa, U8),
    (0xfb, U8),
    (0xfc, Address),
];

/// Reference meaning of each stat id, aligned with [`STAT_FIELDS`]. Leads only (see module doc).
pub const STAT_NAMES: [&str; STAT_COUNT] = [
    "name_text_pointer",
    "unit_type",
    "base_job",
    "race",
    "active_job",
    "secondary_job",
    "level",
    "experience",
    "innate_element",
    "resistance_array",
    "resistance_neutral",
    "resistance_fire",
    "resistance_wind",
    "resistance_earth",
    "resistance_water",
    "resistance_ice",
    "resistance_lightning",
    "resistance_holy",
    "resistance_dark",
    "current_hp",
    "max_hp",
    "current_mp",
    "max_mp",
    "attack",
    "defense",
    "magic_power",
    "resistance",
    "persistent_status_flags",
    "equipment_array",
    "equipped_item_0",
    "equipped_item_1",
    "equipped_item_2",
    "equipped_item_3",
    "equipped_item_4",
    "ability_state_array",
    "charge_time",
    "speed",
    "charge_carry",
    "judge_points",
    "status_state_array",
    "zombie_countdown",
    "doom_countdown",
    "haste_duration",
    "slow_duration",
    "stop_duration",
    "shell_duration",
    "protect_duration",
    "sleep_duration",
    "silence_duration",
    "confuse_duration",
    "charm_duration",
    "immobilize_duration",
    "disable_duration",
    "addle_duration",
    "status_link_id",
    "recent_targets",
    "live_status_flags",
    "kos_inflicted",
    "kos_suffered",
    "other_removals",
    "parley_removals",
    "oust_removals",
    "tile_x",
    "tile_y",
    "tile_height",
    "saved_tile_x",
    "saved_tile_y",
    "battle_list_index",
    "movement_profile",
];

/// Stat id for a [`STAT_NAMES`] entry.
pub fn stat_index(name: &str) -> Option<u8> {
    STAT_NAMES.iter().position(|&n| n == name).map(|i| i as u8)
}

/// Getter prologue: `push {lr}; r2 = unit; r0 = stat & 0xff; if r0 > 0x44 goto default;
/// pc = TABLE[r0]` (the `b default` halfword at +0x0c is checked separately).
const PROLOGUE: [u16; 12] = [
    0xb500, 0x1c02, 0x0609, 0x0e08, 0x2844, 0xd900, 0xe161, 0x0080, 0x4901, 0x1840, 0x6800,
    0x4687,
];

fn half(rom: &[u8], at: u32) -> Result<u16, String> {
    rom.get(at as usize..at as usize + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .ok_or_else(|| format!("unit stat getter: {at:#x} outside ROM"))
}

fn word(rom: &[u8], at: u32) -> Result<u32, String> {
    Ok(u32::from(half(rom, at)?) | u32::from(half(rom, at + 2)?) << 16)
}

fn branch_target(pc: u32, insn: u16) -> u32 {
    let offset = i32::from(((insn & 0x7ff) << 5) as i16 >> 5) * 2;
    (pc as i32 + 4 + offset) as u32
}

/// One case: `ldr/ldrb/ldrh r0, [r2, #k]`, or `mov r0, r2; add r0, #k...` followed by an
/// optional `ldrb/ldrh/ldr r0, [r0, #k]` or `mov r1, #0; ldrsb/ldrsh r0, [r0, r1]`, then
/// `b EPILOGUE`. No load means the case returns the address.
fn decode_case(rom: &[u8], mut pc: u32) -> Result<(u16, Access), String> {
    let (mut moved, mut offset, mut r1_zero, mut access) = (false, 0u32, false, None);
    for _ in 0..8 {
        let insn = half(rom, pc)?;
        let (imm5, rn, rd) = (u32::from(insn >> 6) & 31, (insn >> 3) & 7, insn & 7);
        match insn {
            0x1c10 if !moved && access.is_none() => moved = true,
            0x2100 => r1_zero = true,
            _ if insn & 0xff00 == 0x3000 && moved && access.is_none() => offset += u32::from(insn & 0xff),
            _ if matches!(insn & 0xf800, 0x6800 | 0x7800 | 0x8800)
                && rd == 0
                && access.is_none()
                && rn == if moved { 0 } else { 2 } =>
            {
                let (a, scale) = match insn & 0xf800 {
                    0x6800 => (U32, 4),
                    0x7800 => (U8, 1),
                    _ => (U16, 2),
                };
                offset += imm5 * scale;
                access = Some(a);
            }
            0x5640 | 0x5e40 if moved && r1_zero && access.is_none() => {
                access = Some(if insn == 0x5e40 { S16 } else { S8 });
            }
            _ if insn & 0xf800 == 0xe000 => {
                if branch_target(pc, insn) != EPILOGUE {
                    return Err(format!("unit stat case at {pc:#x} leaves the getter"));
                }
                let access = match access {
                    Some(a) => a,
                    None if moved => Address,
                    None => return Err(format!("unit stat case at {pc:#x} has no result")),
                };
                return u16::try_from(offset)
                    .map(|o| (o, access))
                    .map_err(|_| "unit stat offset overflows".into());
            }
            _ => return Err(format!("unit stat case: unexpected {insn:#06x} at {pc:#x}")),
        }
        pc += 2;
    }
    Err(format!("unit stat case at {pc:#x} is longer than expected"))
}

/// Re-derive [`STAT_FIELDS`] from the original getter's instructions.
pub fn decode(rom: &[u8]) -> Result<[(u16, Access); STAT_COUNT], String> {
    for (i, &expected) in PROLOGUE.iter().enumerate() {
        if half(rom, GETTER + 2 * i as u32)? != expected {
            return Err("unit stat getter prologue mismatch".into());
        }
    }
    if word(rom, GETTER + 0x18)? != 0x0800_0000 + TABLE
        || half(rom, EPILOGUE)? != 0xbc02
        || half(rom, EPILOGUE + 2)? != 0x4708
        || half(rom, branch_target(GETTER + 0x0c, PROLOGUE[6]))? != 0x2000
    {
        return Err("unit stat getter table, default or epilogue mismatch".into());
    }
    let mut out = [(0, U8); STAT_COUNT];
    for (i, field) in out.iter_mut().enumerate() {
        let target = word(rom, TABLE + 4 * i as u32)?;
        if target >> 24 != 0x08 || target & 1 != 0 {
            return Err(format!("unit stat {i:#x}: bad case pointer {target:#x}"));
        }
        *field = decode_case(rom, target & 0x01ff_ffff)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn tables_are_consistent() {
        assert_eq!(STAT_NAMES.iter().collect::<BTreeSet<_>>().len(), STAT_COUNT);
        let addresses: Vec<usize> =
            (0..STAT_COUNT).filter(|&i| STAT_FIELDS[i].1 == Address).collect();
        assert_eq!(addresses, [0x09, 0x1c, 0x22, 0x27, 0x38, 0x44]);
        assert_eq!(stat_index("charge_time"), Some(0x23));
        assert_eq!(STAT_FIELDS[0x23], (0xd0, S16));
        assert!(decode(&[0; 0x100]).is_err());
    }

    #[test]
    fn case_decoder_accepts_each_shape() {
        let mut rom = vec![0u8; 0x1000];
        let put = |rom: &mut Vec<u8>, at: usize, insns: &[u16]| {
            for (i, h) in insns.iter().enumerate() {
                rom[at + 2 * i..at + 2 * i + 2].copy_from_slice(&h.to_le_bytes());
            }
        };
        // Each case at 0x100*k ends with `b` to 0x800, standing in for the epilogue.
        let b = |pc: u32| 0xe000 | (((0x800 - (pc + 4)) / 2) as u16 & 0x7ff);
        let cases: [(&[u16], (u16, Access)); 4] = [
            (&[0x8b50], (0x1a, U16)),         // ldrh r0, [r2, #0x1a]
            (&[0x1c10, 0x30d2, 0x2100, 0x5e40], (0xd2, S16)),
            (&[0x1c10, 0x30e8], (0xe8, Address)),
            (&[0x1c10, 0x30d9, 0x7800], (0xd9, U8)),
        ];
        for (k, (insns, want)) in cases.iter().enumerate() {
            let at = 0x100 * (k + 1);
            put(&mut rom, at, insns);
            let pc = (at + 2 * insns.len()) as u32;
            put(&mut rom, pc as usize, &[b(pc)]);
            assert_eq!(decode_case_to(&rom, at as u32, 0x800), Ok(*want));
        }
        put(&mut rom, 0x600, &[0x4687]); // anything else is refused
        assert!(decode_case_to(&rom, 0x600, 0x800).is_err());
    }

    /// `decode_case` with a test epilogue address.
    fn decode_case_to(rom: &[u8], pc: u32, epilogue: u32) -> Result<(u16, Access), String> {
        let mut rom = rom.to_vec();
        // Relocate by placing the synthetic image so that `epilogue` lands on EPILOGUE.
        let shift = (EPILOGUE - epilogue) as usize;
        let mut shifted = vec![0u8; shift];
        shifted.append(&mut rom);
        decode_case(&shifted, pc + shift as u32)
    }

    #[test]
    #[ignore = "requires user-owned EUR ROM via FFTA_TEST_ROM"]
    fn eur_getter_decodes_to_stat_fields() {
        let rom = std::fs::read(std::env::var("FFTA_TEST_ROM").unwrap()).unwrap();
        assert_eq!(crate::ffta_rom::digest(&rom), crate::ffta_rom::EUROPE_SHA256);
        assert_eq!(decode(&rom), Ok(STAT_FIELDS));
    }
}
