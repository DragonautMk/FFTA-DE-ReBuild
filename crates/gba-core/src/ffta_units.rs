//! Read-only battle-unit view for debug panels (DREF-10).
//!
//! Decodes the live unit slots through the static getter layout in
//! [`crate::rom_data::unit_stats`] and reads the RNG state word. Nothing here
//! writes guest memory or changes timing; callers pass borrowed RAM.
//! Addresses and field roles are documented in docs/rom_data_gameplay.md
//! ("Runtime observation of the unit layout"); the RNG word is the EUR label
//! `rng_state` (docs/labels.md).
use crate::rom_data::unit_stats::{stat_index, Access, STAT_FIELDS};

/// Clan-side live units, `0x108` bytes apart.
pub const CLAN_UNITS: u32 = 0x0200_0080;
/// Other live units (enemies, guests), `0x108` bytes apart.
pub const OTHER_UNITS: u32 = 0x0200_2fc4;
pub const SLOT_STRIDE: u32 = 0x108;
/// Clan slots scanned. Outside battle the array holds the roster; slots up to 19 were
/// seen in use, and the array's full capacity is not established.
pub const CLAN_SLOTS: u32 = 24;
/// The other array is a fixed array of twelve records (the reference's battle sweep).
/// In EUR states outside battle, slots 13–21 held data whose job race contradicts the
/// unit race, so slots past 11 are not units.
pub const OTHER_SLOTS: u32 = 12;
/// Turn struct; its first word held the battle's unit count in every observed battle.
pub const TURN_STRUCT: u32 = 0x0201_59ec;
/// RNG state word (IWRAM).
pub const RNG_STATE: u32 = 0x0300_34b0;
/// Largest unit count accepted as a battle in progress.
pub const MAX_UNITS: u32 = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Clan,
    Other,
}

/// One live unit. HP, MP, level, charge time and list index were confirmed against the
/// game's own display. `active_job` names a job row of the unit's race, and `speed` is the
/// base of the effective speed the CT tick adds (docs/rom_data_gameplay.md, "Field names
/// in ordinary play").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub side: Side,
    pub slot: u32,
    pub address: u32,
    pub list_index: u32,
    pub active_job: u32,
    pub level: u32,
    pub hp: u32,
    pub max_hp: u32,
    pub mp: u32,
    pub max_mp: u32,
    pub charge_time: u32,
    pub speed: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BattleView {
    /// Turn struct word 0, when it looks like a unit count (1..=[`MAX_UNITS`]).
    pub unit_count: Option<u32>,
    pub rng_state: u32,
    pub units: Vec<Unit>,
}

fn ram<'a>(ewram: &'a [u8], iwram: &'a [u8], address: u32, length: usize) -> Option<&'a [u8]> {
    let (memory, offset) = match address >> 24 {
        0x02 => (ewram, (address & 0x3ffff) as usize),
        0x03 => (iwram, (address & 0x7fff) as usize),
        _ => return None,
    };
    memory.get(offset..offset.checked_add(length)?)
}

fn word(ewram: &[u8], iwram: &[u8], address: u32) -> Option<u32> {
    ram(ewram, iwram, address, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The value the original getter returns for `name` (signed fields sign-extended).
fn stat(ewram: &[u8], iwram: &[u8], unit: u32, name: &str) -> Option<u32> {
    let (offset, access) = STAT_FIELDS[usize::from(stat_index(name)?)];
    let at = unit + u32::from(offset);
    let bytes = |n| ram(ewram, iwram, at, n);
    Some(match access {
        Access::U8 => u32::from(bytes(1)?[0]),
        Access::S8 => bytes(1)?[0] as i8 as i32 as u32,
        Access::U16 => u32::from(u16::from_le_bytes([bytes(2)?[0], bytes(2)?[1]])),
        Access::S16 => i16::from_le_bytes([bytes(2)?[0], bytes(2)?[1]]) as i32 as u32,
        Access::U32 => word(ewram, iwram, at)?,
        Access::Address => at,
    })
}

fn unit(ewram: &[u8], iwram: &[u8], side: Side, slot: u32) -> Option<Unit> {
    let base = match side {
        Side::Clan => CLAN_UNITS,
        Side::Other => OTHER_UNITS,
    };
    let address = base + slot * SLOT_STRIDE;
    let get = |name| stat(ewram, iwram, address, name);
    let (max_hp, level) = (get("max_hp")?, get("level")?);
    // Empty or cleared slots: no maximum HP, or a level outside the game's range.
    if max_hp == 0 || !(1..=99).contains(&level) {
        return None;
    }
    Some(Unit {
        side,
        slot,
        address,
        list_index: get("battle_list_index")?,
        active_job: get("active_job")?,
        level,
        hp: get("current_hp")?,
        max_hp,
        mp: get("current_mp")?,
        max_mp: get("max_mp")?,
        charge_time: get("charge_time")?,
        speed: get("speed")?,
    })
}

/// Snapshot of the live units and the RNG word. Outside a battle the unit list is
/// whatever the slots hold; `unit_count` is `None` when the turn struct does not look
/// like a battle in progress.
pub fn battle_view(ewram: &[u8], iwram: &[u8]) -> BattleView {
    let count = word(ewram, iwram, TURN_STRUCT).filter(|n| (1..=MAX_UNITS).contains(n));
    let mut units: Vec<Unit> = [Side::Clan, Side::Other]
        .into_iter()
        .flat_map(|side| {
            let slots = if side == Side::Clan { CLAN_SLOTS } else { OTHER_SLOTS };
            (0..slots).filter_map(move |slot| unit(ewram, iwram, side, slot))
        })
        .collect();
    units.sort_by_key(|u| (u.list_index, u.side == Side::Other, u.slot));
    BattleView {
        unit_count: count,
        rng_state: word(ewram, iwram, RNG_STATE).unwrap_or(0),
        units,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(ewram: &mut [u8], unit: u32, name: &str, value: u32) {
        let (offset, access) = STAT_FIELDS[usize::from(stat_index(name).unwrap())];
        let at = ((unit & 0x3ffff) + u32::from(offset)) as usize;
        let width = match access {
            Access::U8 | Access::S8 => 1,
            Access::U16 | Access::S16 => 2,
            Access::U32 => 4,
            Access::Address => panic!("{name} is an address"),
        };
        ewram[at..at + width].copy_from_slice(&value.to_le_bytes()[..width]);
    }

    #[test]
    fn view_lists_live_slots_in_battle_order_and_reads_rng() {
        let (mut ewram, mut iwram) = (vec![0u8; 0x40000], vec![0u8; 0x8000]);
        let a = CLAN_UNITS + 2 * SLOT_STRIDE;
        let b = OTHER_UNITS;
        for (unit, list, hp, max, level) in [(a, 1, 37, 37, 3), (b, 0, 300, 576, 40)] {
            put(&mut ewram, unit, "battle_list_index", list);
            put(&mut ewram, unit, "current_hp", hp);
            put(&mut ewram, unit, "max_hp", max);
            put(&mut ewram, unit, "level", level);
            put(&mut ewram, unit, "charge_time", 1000);
        }
        // A slot with HP but an impossible level stays hidden.
        put(&mut ewram, OTHER_UNITS + SLOT_STRIDE, "max_hp", 50);
        put(&mut ewram, OTHER_UNITS + SLOT_STRIDE, "level", 0);
        // Past the other array's twelve records nothing is a unit.
        put(&mut ewram, OTHER_UNITS + OTHER_SLOTS * SLOT_STRIDE, "max_hp", 50);
        put(&mut ewram, OTHER_UNITS + OTHER_SLOTS * SLOT_STRIDE, "level", 5);
        ewram[(TURN_STRUCT & 0x3ffff) as usize] = 2;
        iwram[(RNG_STATE & 0x7fff) as usize..][..4].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        let view = battle_view(&ewram, &iwram);
        assert_eq!(view.unit_count, Some(2));
        assert_eq!(view.rng_state, 0x1234_5678);
        let order: Vec<_> = view.units.iter().map(|u| (u.side, u.slot, u.hp, u.max_hp, u.level)).collect();
        assert_eq!(order, [(Side::Other, 0, 300, 576, 40), (Side::Clan, 2, 37, 37, 3)]);
        assert_eq!(view.units[1].address, a);
    }

    #[test]
    fn no_battle_count_outside_plausible_range() {
        let (mut ewram, iwram) = (vec![0u8; 0x40000], vec![0u8; 0x8000]);
        assert_eq!(battle_view(&ewram, &iwram).unit_count, None);
        ewram[(TURN_STRUCT & 0x3ffff) as usize..][..4].copy_from_slice(&1000u32.to_le_bytes());
        let view = battle_view(&ewram, &iwram);
        assert_eq!(view.unit_count, None);
        assert!(view.units.is_empty());
    }
}
