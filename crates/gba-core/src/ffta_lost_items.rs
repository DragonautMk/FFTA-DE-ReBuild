//! New items in a save whose mod is gone. The game would read other data as theirs and stop, so
//! they leave the bag, the units and the rewards as soon as the save is in memory.
use crate::bus::Bus;
use crate::ffta_units::{CLAN_SLOTS, SLOT_STRIDE as UNIT_BYTES};
use crate::machine::Machine;
use crate::rom_data::{
    clan_fifty_save,
    clan_save_assets::{self, CLAN_CAPACITY, FIFTY_LOADED, OVERFLOW},
};
use crate::rom_data::items::{RECORD_BYTES, SOURCE_OFFSET};
use crate::rom_data::new_item_assets::{NUMBERS, SHOP_KINDS_LAST, TABLE_WORDS};

/// 0813F58C calls 0813F6A0, which reads the record of a save, and goes on here. r0 says whether it
/// was good, r7 where it is and r9 which one it is: File 1, File 2 or a battle.
const LOADED: u32 = 0x0813_f5b4;
const BATTLE: u32 = 2;

const UNITS: u32 = 0x80;
const SAVE_BASE: u32 = 0x0200_0000;
const WORN: u32 = 0x2a;
const BAG: u32 = 0x1940;
const BAG_ENTRIES: u32 = 361;
const OFFERS: u32 = 0x21c8;
const OFFER_COUNT: u32 = 64;
const REWARDS: u32 = 0x08;
const BATTLE_UNITS: u32 = 0x2fc4;
const BATTLE_UNIT_COUNT: u32 = (0x3ca8 - BATTLE_UNITS) / UNIT_BYTES;

/// Inspect each loadable EUR cartridge slot before admitting a stock save
/// into a character mod profile. Read the logical image with the game's
/// sector and checksum reader, before the normal loader can discard items.
pub fn verify_stock_save_import(rom: &[u8], bytes: &[u8]) -> Result<(), String> {
    verify_legacy_save_import(rom, bytes, CLAN_SLOTS)
}

pub fn verify_legacy_save_import(rom: &[u8], bytes: &[u8], capacity: u32) -> Result<(), String> {
    use crate::{asset_pack::{self, AssetPack, Extension}, ffta_rom, rom_data::metadata14::FIRST_AUTHORED_ID};
    use clan_fifty_save::FLASH_BYTES;
    use sha2::{Digest, Sha256};

    if ffta_rom::version(rom) != Some(ffta_rom::Version::Europe) || bytes.len() != FLASH_BYTES
        || !matches!(capacity, CLAN_SLOTS | CLAN_CAPACITY)
    {
        return Err("Legacy import requires the exact European ROM and a supported 64 KiB cartridge save".into());
    }
    clan_save_assets::validate_cartridge_layout(bytes, capacity)?;
    let mut machine = Machine::new(rom.to_vec());
    let expanded = capacity == CLAN_CAPACITY;
    if expanded {
        let segments = crate::rom_data::clan_roster_assets::build(ffta_rom::EUROPE_SHA256, &mut Extension::default())?;
        let pack = asset_pack::encode_with_clan_capacity(
            Sha256::digest(rom).into(), [0; 32], segments, &Default::default(), &Default::default(), capacity,
        )?;
        machine.bus.set_asset_pack(Some(std::sync::Arc::new(AssetPack::decode(&pack)?)))?;
    }
    // The cartridge startup code builds the physical sector directory.
    machine.bus.load_cartridge_save(bytes)?;
    for _ in 0..120 {
        machine.run_frame(1_000_000);
    }
    machine.bus.write16(0x0400_0208, 0);

    let mut found = false;
    for slot in 0..=BATTLE {
        let expanded_slot = expanded && read_import_slot(&mut machine, slot, Some(clan_save_assets::EXPANDED_BYTES))?;
        let standard_length = if slot == BATTLE { clan_save_assets::SUSPEND } else { clan_save_assets::NORMAL };
        if !expanded_slot && !read_import_slot(&mut machine, slot, expanded.then_some(standard_length))? {
            continue;
        }
        let extra = if expanded_slot {
            let marker = SAVE_BASE + clan_save_assets::MARKER_OFFSET;
            if !clan_save_assets::MARKER.iter().enumerate().all(|(index, &byte)| machine.bus.read8(marker + index as u32) == byte) {
                return Err("The source save has an invalid 27-member roster marker".into());
            }
            CLAN_CAPACITY - CLAN_SLOTS
        } else {
            0
        };
        let extra_units = || (0..extra).map(|row| SAVE_BASE + clan_save_assets::SUSPEND + row * UNIT_BYTES);
        found = true;
        for unit in saved_units(SAVE_BASE, slot).chain(extra_units()) {
            if machine.bus.read8(unit + 4) >= FIRST_AUTHORED_ID {
                return Err("The source save contains an added character. Import it with its ownership file.".into());
            }
            if machine.bus.read8(unit + 4) != 0 && machine.bus.read8(unit + 0x106) == 1
                && machine.bus.read32(unit) >= crate::rom_data::text_short::ENTRY_COUNT as u32
            {
                return Err("The source save contains an added character name. Import it with its ownership file.".into());
            }
        }
        if saved_item_places(SAVE_BASE, slot).chain(extra_units().flat_map(equipment))
            .any(|place| NUMBERS.contains(&usize::from(machine.bus.read16(place)))) {
            return Err("The source save contains an added item. Import it with its ownership file.".into());
        }
    }
    if !found {
        return Err("The source has no readable European cartridge save slots".into());
    }
    Ok(())
}

fn read_import_slot(machine: &mut Machine, slot: u32, length: Option<u32>) -> Result<bool, String> {
    if let Some(length) = length {
        machine.bus.write32(clan_save_assets::SAVE_BUFFER + clan_save_assets::SECTORS_BYTES, length);
    }
    machine.cpu.regs[..3].copy_from_slice(&[slot, SAVE_BASE, 0]);
    machine.cpu.regs[13] = 0x0300_7c00;
    machine.cpu.regs[14] = 0x0800_0301;
    machine.cpu.regs[15] = 0x0813_f6a0;
    machine.cpu.cpsr = 0xbf;
    for _ in 0..16_000_000 {
        machine.bus.frame_ready = false;
        machine.step();
        if machine.cpu.regs[15] == 0x0800_0300 && machine.cpu.regs[13] == 0x0300_7c00 {
            return Ok(machine.cpu.regs[0] == 1);
        }
    }
    Err("The EUR Flash reader did not finish during legacy save import".into())
}

impl Machine {
    /// Call it wherever the game is about to run the code at `key`.
    #[inline]
    pub fn ffta_forget_lost_items(&mut self, key: u32) {
        if key == LOADED | 1 {
            let lost = self.forget_lost_items();
            // The list of saves loads each of them too.
            static SAID: std::sync::Once = std::sync::Once::new();
            if lost != 0 {
                SAID.call_once(|| {
                    eprintln!("This save had items of mods that are not active: {lost} place(s) emptied. The file changes only when you save.");
                });
            }
        }
    }

    #[cold]
    fn forget_lost_items(&mut self) -> usize {
        let [good, base, kind] = [0, 7, 9].map(|register| self.cpu.regs[register]);
        let table = self.bus.read32(0x0800_0000 + TABLE_WORDS[0]);
        let rom = 0x0800_0000 + SOURCE_OFFSET;
        // Another version of the game has other code there.
        if good != 1 || base >> 24 != 2 || !(table == rom || table >> 24 == 9) {
            return 0;
        }
        let last = self.bus.read32(0x0800_0000 + SHOP_KINDS_LAST);
        let bag = base + BAG..base + BAG + BAG_ENTRIES * 4;
        let mut places: Vec<_> = saved_item_places(base, kind).collect();
        // The extended loader fills its staging buffer on every successful
        // read. It also publishes the same records to the live clan when the
        // destination is the live game. A preview must not change that clan.
        let extra = clan_save_assets::workspace_capacity(&self.bus) - CLAN_SLOTS;
        if clan_fifty_save::is_prepared(&self.bus) {
            let staged = (0..extra)
                .map(|index| FIFTY_LOADED + index * UNIT_BYTES);
            places.extend(staged.flat_map(equipment));
        }
        if base == SAVE_BASE && self.bus.clan_workspace_at(OVERFLOW) {
            let extras = (0..extra)
                .map(|index| OVERFLOW + index * UNIT_BYTES);
            places.extend(extras.flat_map(equipment));
        }
        let mut lost = 0;
        for place in places {
            let item = u32::from(self.bus.read16(place));
            // The first field of an item is its name, which a missing one does not have.
            let known = item <= last && self.bus.read16(table + item * RECORD_BYTES as u32) != 0;
            if NUMBERS.contains(&(item as usize)) && !known {
                self.bus.write16(place, 0);
                if bag.contains(&place) {
                    self.bus.write16(place + 2, 0);
                }
                lost += 1;
            }
        }
        lost
    }
}

fn saved_units(base: u32, kind: u32) -> impl Iterator<Item = u32> {
    let clan = (0..CLAN_SLOTS).map(move |at| base + UNITS + at * UNIT_BYTES);
    let fighting = (0..if kind == BATTLE { BATTLE_UNIT_COUNT } else { 0 })
        .map(move |at| base + BATTLE_UNITS + at * UNIT_BYTES);
    clan.chain(fighting)
}

fn saved_item_places(base: u32, kind: u32) -> impl Iterator<Item = u32> {
    (base + BAG..base + BAG + BAG_ENTRIES * 4).step_by(4)
        .chain(saved_units(base, kind).flat_map(equipment))
        .chain((0..OFFER_COUNT).flat_map(move |at| [0, 2].map(|reward| base + OFFERS + at * 16 + REWARDS + reward)))
}

fn equipment(unit: u32) -> impl Iterator<Item = u32> {
    (0..5).map(move |at| unit + WORN + at * 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rom_data::clan_save_assets::NEXT_CLAN_CAPACITY;

    fn loaded(table: u32, kind: u32) -> (Machine, usize) {
        let mut rom = vec![0; 0x70_0000];
        rom[TABLE_WORDS[0] as usize..][..4].copy_from_slice(&table.to_le_bytes());
        rom[SHOP_KINDS_LAST as usize..][..4].copy_from_slice(&361u32.to_le_bytes());
        let mut machine = Machine::new(rom);
        for place in [UNITS + WORN, BAG + 4, OFFERS + REWARDS + 2, BATTLE_UNITS + WORN] {
            machine.bus.write16(0x0200_0000 + place, 601);
        }
        // An original item, a mission item among the rewards, and how many there are of 601.
        machine.bus.write16(0x0200_0000 + BAG, 20);
        machine.bus.write16(0x0200_0000 + OFFERS + REWARDS, 499);
        machine.bus.write16(0x0200_0000 + BAG + 6, 3);
        (machine.cpu.regs[0], machine.cpu.regs[7], machine.cpu.regs[9]) = (1, 0x0200_0000, kind);
        let lost = machine.forget_lost_items();
        (machine, lost)
    }

    #[test]
    fn items_without_their_mod_leave_the_save() {
        let (mut machine, lost) = loaded(0x0800_0000 + SOURCE_OFFSET, BATTLE);
        assert_eq!(lost, 4);
        let left = [UNITS + WORN, BAG, BAG + 4, BAG + 6, OFFERS + REWARDS, OFFERS + REWARDS + 2].map(|place| machine.bus.read16(0x0200_0000 + place));
        assert_eq!(left, [0, 20, 0, 0, 499, 0]);
        // Files 1 and 2 have no fighting units, and another version of the game has no such table.
        assert_eq!(loaded(0x0800_0000 + SOURCE_OFFSET, 0).1, 3);
        assert_eq!(loaded(0x1234_5678, 0).1, 0);
    }

    #[test]
    #[ignore = "requires the private exact European ROM"]
    fn fifty_member_load_cleans_the_last_units_equipment() {
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let mut machine = Machine::new(rom);
        clan_fifty_save::prepare_cartridge(&mut machine.bus).unwrap();
        let offset = (NEXT_CLAN_CAPACITY - CLAN_SLOTS - 1) * UNIT_BYTES + WORN;
        let live = OVERFLOW + offset;
        let staged = FIFTY_LOADED + offset;
        let bag = SAVE_BASE + BAG;
        for address in [live, staged] {
            machine.bus.write16(address, 601);
        }
        machine.bus.write16(bag, 20);
        (machine.cpu.regs[0], machine.cpu.regs[7], machine.cpu.regs[9]) = (1, 0x0200_3cb0, 0);
        assert_eq!(machine.forget_lost_items(), 1);
        assert_eq!(machine.bus.read16(staged), 0);
        assert_eq!(machine.bus.read16(live), 601);

        machine.bus.write16(staged, 601);
        machine.cpu.regs[7] = SAVE_BASE;
        assert_eq!(machine.forget_lost_items(), 2);
        assert_eq!(machine.bus.read16(staged), 0);
        assert_eq!(machine.bus.read16(live), 0);
        assert_eq!(machine.bus.read16(bag), 20);
    }

    #[test]
    #[ignore = "requires the private exact European ROM"]
    fn paged_twenty_seven_member_cleanup_stops_at_the_roster_end() {
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let mut machine = Machine::new(rom);
        clan_fifty_save::prepare_paged_cartridge(&mut machine.bus, CLAN_CAPACITY).unwrap();
        let last = (CLAN_CAPACITY - CLAN_SLOTS - 1) * UNIT_BYTES + WORN;
        let live = OVERFLOW + last;
        let staged = FIFTY_LOADED + last;
        for address in [live, staged, live + UNIT_BYTES, staged + UNIT_BYTES] {
            machine.bus.write16(address, 601);
        }
        (machine.cpu.regs[0], machine.cpu.regs[7], machine.cpu.regs[9]) = (1, SAVE_BASE, 0);
        assert_eq!(machine.forget_lost_items(), 2);
        assert_eq!(machine.bus.read16(staged), 0);
        assert_eq!(machine.bus.read16(live), 0);
        assert_eq!(machine.bus.read16(staged + UNIT_BYTES), 601);
        assert_eq!(machine.bus.read16(live + UNIT_BYTES), 601);
    }
}
