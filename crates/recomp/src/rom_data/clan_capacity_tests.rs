//! Controlled EUR clan workspace proof. Only authenticated ranges are patched.
use super::*;
use gba_core::{
    asset_pack::{self, AssetPack, Extension},
    ffta_units::{CLAN_SLOTS, CLAN_UNITS, OTHER_UNITS, SLOT_STRIDE},
    rom_data::{
        clan_roster_assets,
        clan_save_assets::{
            self, CLAN_CAPACITY as CAPACITY, DISPATCH_POINTERS, MENU_LIST,
            ROSTER_ALIAS as ROSTER, SAVE_BUFFER as TRANSFER,
        },
    },
    Bus, Machine,
};
use std::sync::Arc;
const GAME: u32 = 0x0200_0000;
const BAG: u32 = 0x0200_1940;
const DESC: u32 = 0x0202_7000;
const LIST: u32 = 0x0202_7100;
const POINTERS: u32 = 0x0202_7200;
const ORDERED_ROSTER: u32 = 0x0807_42e0;
const DISPATCH_LIST: u32 = 0x0806_3488;
const FIND_EMPTY: u32 = 0x0803_7498;
const COUNT: u32 = 0x0806_a50c;
const COMPACT: u32 = 0x0808_bfbc;
const LOOKUP: u32 = 0x080c_bd24;
const AVERAGE_LEVEL: u32 = 0x080c_dad8;
const INITIALIZE: u32 = 0x080c_cf9c;
const WRITE_SAVE: u32 = 0x0813_f1d0;
const LOAD_SAVE: u32 = 0x0813_f588;
const LOCALE: u32 = 0x0200_1f6e;

fn call(machine: &mut Machine, entry: u32, args: [u32; 3], steps: usize) -> u32 {
    machine.cpu.regs[..3].copy_from_slice(&args);
    machine.cpu.regs[13] = 0x0300_7c00;
    machine.cpu.regs[14] = 0x0800_0301;
    machine.cpu.regs[15] = entry;
    machine.cpu.cpsr = 0xbf;
    for _ in 0..steps {
        machine.bus.frame_ready = false;
        machine.step();
        if machine.cpu.regs[15] == 0x0800_0300 {
            assert_eq!(machine.cpu.regs[13], 0x0300_7c00);
            return machine.cpu.regs[0];
        }
    }
    panic!("call {entry:08x} stopped at {:08x}", machine.cpu.regs[15]);
}
fn boot(machine: &mut Machine) {
    for _ in 0..120 {
        machine.run_frame(1_000_000);
    }
    assert_ne!(machine.bus.read16(0x0300_5ee8), 0);
    assert_ne!(machine.bus.read32(0x0200_f370), 0);
    machine.bus.write16(0x0400_0208, 0);
}
fn put(machine: &mut Machine, addr: u32, bytes: &[u8]) {
    for (offset, &byte) in bytes.iter().enumerate() {
        machine.bus.write8(addr + offset as u32, byte);
    }
}
fn read(machine: &mut Machine, addr: u32, bytes: u32) -> Vec<u8> {
    (addr..addr + bytes).map(|p| machine.bus.read8(p)).collect()
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_character_profile_imports_verified_stock_cartridge() {
    use crate::{mods, save_backups::Backups, save_mod_owners::{Active, Locked}};
    use std::collections::BTreeMap;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let mut machine = Machine::new(rom.clone());
    boot(&mut machine);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    machine.bus.write16(0x0400_0208, 1);
    assert_eq!(call(&mut machine, WRITE_SAVE, [0, GAME, 0], 20_000_000), 1);
    let vanilla = machine.bus.save_data().unwrap().to_vec();
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("story.sav");
    let destination = mods::character_save_path(&source, "test");
    fs::create_dir_all(destination.parent().unwrap()).unwrap();
    fs::write(&source, &vanilla).unwrap();
    let owners = BTreeMap::from([(95, asset_pack::CharacterOwner { mod_id: "mod".into(), key: "first".into() })]);
    let items = BTreeMap::new();
    let active = Active { items: Some(&items), characters: Some(&owners), clan_capacity: CLAN_SLOTS, paged_characters: false, race_binding: None, stock_race_transport: false };
    let backups = Backups::new(&destination);
    backups.import_character_save(&source, active, &rom).unwrap();
    let (imported, session) = backups.start_game(false, Some(vanilla.len()), active).unwrap();
    assert!(session.is_some());
    assert_eq!(imported.as_deref(), Some(vanilla.as_slice()));
    assert!(backups.import_character_save(&source, active, &rom).unwrap_err().contains("already contains"));
    assert_eq!(fs::read(&source).unwrap(), vanilla);
    assert!(!crate::save_mod_owners::has_record(&source).unwrap());

    let second = mods::character_save_path(&source, "second");
    Backups::new(&second).import_character_save(&destination, active, &rom).unwrap();
    assert_eq!(fs::read(&second).unwrap(), vanilla);
    let foreign = BTreeMap::new();
    let active_without_owner = Active { characters: Some(&foreign), ..active };
    assert!(crate::save_mod_owners::compatible(
        &Locked::open(&second).unwrap().inspect().unwrap().1.unwrap(), active_without_owner, false
    ).is_err());

    // Leave File 1 intact. File 2 is independently checked for mod-only IDs.
    machine.bus.write8(CLAN_UNITS + 4, 95);
    assert_eq!(call(&mut machine, WRITE_SAVE, [1, GAME, 0], 20_000_000), 1);
    let bad = temp.path().join("other.sav");
    fs::write(&bad, machine.bus.save_data().unwrap()).unwrap();
    let empty = mods::character_save_path(&source, "empty");
    assert!(Backups::new(&empty).import_character_save(&bad, active, &rom).unwrap_err().contains("added character"));
    assert!(!empty.exists());
}

fn run_prefix(machine: &mut Machine, entry: u32, stop: u32, regs: &[(usize, u32)]) {
    run_prefix_for(machine, entry, stop, regs, 350_000);
}

fn run_prefix_for(machine: &mut Machine, entry: u32, stop: u32, regs: &[(usize, u32)], steps: usize) {
    machine.cpu.cpsr = 0xbf;
    machine.cpu.regs[13] = 0x0300_7c00;
    machine.cpu.regs[15] = entry;
    for &(reg, value) in regs {
        machine.cpu.regs[reg] = value;
    }
    for _ in 0..steps {
        machine.bus.frame_ready = false;
        machine.step();
        if machine.cpu.regs[15] == stop {
            return;
        }
    }
    panic!(
        "call {entry:08x} did not reach {stop:08x}: {:08x}",
        machine.cpu.regs[15]
    );
}

fn check_dispatch_context(machine: &mut Machine, last: u32, capacity: u32) {
    const CONTEXT_PTR: u32 = 0x0200_f448;
    const CONTEXT: u32 = 0x0202_c000;
    machine.bus.write32(CONTEXT_PTR, CONTEXT);
    let dispatch_indices = clan_save_assets::dispatch_indices(capacity);
    let guards = [
        (CONTEXT + 0x1248, 0xf135_7bd9),
        (CONTEXT + 0x14b4, 0x7d8f_b361),
        (DISPATCH_POINTERS + capacity * 4, 0x12d4_56ab),
        (dispatch_indices + capacity.next_multiple_of(4), 0x59ef_6ef3),
    ];
    for (address, value) in guards {
        machine.bus.write32(address, value);
    }
    let tail = DISPATCH_POINTERS + (capacity - 1) * 4;
    machine.bus.write32(tail, 0x1726_abc5);
    run_prefix(
        machine,
        0x0805_f490,
        0x0805_f49e,
        &[(5, 0x0837_0eb0), (6, CONTEXT_PTR)],
    );
    assert_eq!(machine.bus.read32(tail), 0);

    for (entry, stop, registers) in [
        (
            0x0806_0240,
            0x0806_025e,
            &[(2, CONTEXT), (5, CONTEXT_PTR), (10, 0)][..],
        ),
        (0x0806_050a, 0x0806_0522, &[(9, 0)][..]),
    ] {
        run_prefix(machine, entry, stop, registers);
        assert_eq!(u32::from(machine.bus.read8(CONTEXT + 0x11a8)), capacity - 1);
        assert_eq!(machine.bus.read32(tail - 4), last);
        for (address, value) in guards {
            assert_eq!(machine.bus.read32(address), value);
        }
    }
    run_prefix(
        machine,
        0x0806_0ae4,
        0x0806_0af8,
        &[(0, capacity - 2), (4, CONTEXT_PTR)],
    );
    assert_eq!(machine.bus.read32(CONTEXT + 0x1454), last);
    run_prefix(machine, 0x0806_0ee8, 0x0806_0ef4, &[(4, CONTEXT_PTR)]);
    assert_eq!(machine.cpu.regs[..2], [DISPATCH_POINTERS, capacity - 1]);
    println!(
        "Both mission dispatch callers selected the last clan member without changing adjacent fields"
    );
}

fn check_ordering_callers(machine: &mut Machine) {
    // The title-screen fixture has no menu heaps. Initialize owned regions
    // with the guest allocator, then run each caller up to its UI setup.
    let heap = 0x0202_4000;
    let ui_owner = 0x0202_3c00;
    machine.bus.write16(0x0400_0208, 0);
    assert_eq!(
        call(machine, 0x0800_712c, [heap, 0x10000, 0], 350_000),
        heap
    );
    machine.bus.write32(0x0200_f434, heap);
    machine.bus.write32(0x0200_8ff0, ui_owner);
    machine.bus.write32(ui_owner, heap);
    let context = call(machine, 0x0802_39b0, [0x3400, 0, 0], 350_000);
    assert!((heap..heap + 0x10000 - 0x3400).contains(&context));
    machine.bus.write32(0x0200_f428, context);
    machine.bus.write8(0x0200_20e4, 0);
    for slot in 0..CAPACITY {
        let unit = ROSTER + slot * SLOT_STRIDE;
        machine.bus.write16(unit + 0x28, 0);
        machine.bus.write8(unit + 0xf0, 1);
        machine.bus.write8(unit + 0x102, 1);
    }

    let list = context + 0x2fa0;
    let after_list = list + CAPACITY.next_multiple_of(4);
    machine.bus.write16(context + 0x2d52, 0x8df1);
    machine.bus.write32(after_list, 0xaedc_2156);
    for (entry, skip) in [(0x0805_65e8, 1), (0x0805_6668, 0)] {
        assert_eq!(call(machine, entry, [0; 3], 350_000), CAPACITY - skip);
        let mut order = read(machine, list, CAPACITY - skip);
        order.sort_unstable();
        assert_eq!(order, (skip as u8..CAPACITY as u8).collect::<Vec<_>>());
        assert_eq!(machine.bus.read16(context + 0x2d52), 0x8df1);
        assert_eq!(machine.bus.read32(after_list), 0xaedc_2156);
    }
    let last = ROSTER + (CAPACITY - 1) * SLOT_STRIDE;
    machine.bus.write8(context + 0x2d55, CAPACITY as u8 - 1);
    machine.bus.write8(list + CAPACITY - 1, CAPACITY as u8 - 1);
    machine.bus.write16(last + 0x28, 0x10);
    run_prefix(machine, 0x0805_7fce, 0x0805_7ff2, &[]);
    assert_eq!(machine.cpu.regs[0], 0x10);
    machine.bus.write16(last + 0x28, 0);
    println!("Both filtered menu callers and a selection reader reached the expanded slots");

    let equipment = context + 0x3200;
    let pointers = context + 0x424;
    let pointer_guard = pointers + 376 * 4;
    machine.bus.write32(pointer_guard, 0x1515_6161);
    machine.bus.write32(equipment, context);
    machine.bus.write8(equipment + 8, 7);
    run_prefix(machine, 0x0806_8470, 0x0806_874e, &[(0, equipment)]);
    // The equipment picker excludes the protagonist and the unit with ID 94.
    let candidates_count = CAPACITY - 2;
    assert_eq!(
        u32::from(machine.bus.read16(context + 0xe)),
        candidates_count
    );
    let row_flags = machine.bus.read32(equipment + 0x98);
    assert_eq!(
        call(machine, 0x0800_71e0, [heap, row_flags, 0], 1_000),
        CAPACITY.next_multiple_of(4)
    );
    let mut candidates: Vec<_> = (0..candidates_count)
        .map(|pos| machine.bus.read32(pointers + pos * 4))
        .collect();
    candidates.sort_unstable();
    assert_eq!(
        candidates,
        (1..CAPACITY)
            .filter(|&i| i != CAPACITY - 2)
            .map(|i| ROSTER + i * SLOT_STRIDE)
            .collect::<Vec<_>>()
    );
    assert_eq!(machine.bus.read32(pointer_guard), 0x1515_6161);
    println!("The equipment menu allocated enough row flags and reached member 27");

    let battle = context + 0x2200;
    machine.bus.write32(battle, 0);
    run_prefix(machine, 0x0809_6608, 0x080b_bc62, &[(8, battle)]);
    let picker = machine.cpu.regs[7];
    assert!((heap..heap + 0x10000).contains(&picker));
    assert_eq!(u32::from(machine.bus.read8(picker + 0x260)), CAPACITY);
    call(machine, ORDERED_ROSTER, [0, LIST, 0], 350_000);
    for pos in 0..CAPACITY {
        let index = u32::from(machine.bus.read8(LIST + pos));
        assert_eq!(
            machine.bus.read32(picker + 12 + pos * 4),
            ROSTER + index * SLOT_STRIDE
        );
    }
    println!("The battle script picker allocated and ordered 27 roster pointers");
}

fn check_party_rows(machine: &mut Machine, capacity: u32, rows: u32, flags: u32) {
    const HEAP: u32 = 0x0202_4000;
    const CONTEXT_PTR: u32 = 0x0300_2818;
    let context_bytes = flags + capacity.next_multiple_of(4);
    const ORDER: u32 = 0x7266;
    call(machine, 0x0800_712c, [HEAP, 0x10000, 0], 350_000);
    for (entry, stop) in [(0x0807_35ca, 0x0807_35e0), (0x0807_3648, 0x0807_3662)] {
        run_prefix(machine, entry, stop, &[(0, HEAP), (6, 0)]);
        let context = machine.bus.read32(CONTEXT_PTR);
        assert!((HEAP..HEAP + 0x10000 - context_bytes).contains(&context));
        assert_eq!(
            call(machine, 0x0800_71e0, [HEAP, context, 0], 1_000),
            context_bytes
        );
        assert_eq!(machine.bus.read32(context + flags + capacity.next_multiple_of(4) - 4), 0);
        call(machine, 0x0800_71d4, [HEAP, context, 0], 8_000);
    }
    let context = call(machine, 0x0800_719c, [HEAP, context_bytes, 0], 8_000);
    assert!((HEAP..HEAP + 0x10000 - context_bytes).contains(&context));
    machine.bus.write32(CONTEXT_PTR, context);
    let list = context + ORDER;
    let next_field = context + 0x0be8;
    let end_of_list = list + capacity.next_multiple_of(4);
    machine.bus.write32(next_field, 0xfde5_9a1d);
    machine.bus.write32(end_of_list, 0x3579_c45d);
    run_prefix(machine, 0x0807_3822, 0x0807_3862, &[(6, ROSTER - 0x80)]);
    assert_eq!(u32::from(machine.bus.read8(context + 0x095c)), capacity);
    assert_eq!(u32::from(machine.bus.read8(context + 0x098a)), capacity.div_ceil(4));
    call(machine, 0x0807_5090, [1, 0, 0], 350_000);
    let last = capacity - 1;
    let row = last * 20;
    let y = (8 + (last / 4) * 40) as u16;
    let scroll = y - 88;
    assert_eq!(machine.bus.read8(list + last), 0xff);
    assert_eq!(machine.bus.read16(context + rows + row + 0x10), y);
    for mode in [
        0, 1, 2, 3, 4, 5, 6, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86,
    ] {
        machine.bus.write8(0x0200_20e4, mode);
        run_prefix(machine, 0x0807_5160, 0x0807_5170, &[(8, CONTEXT_PTR)]);
        let mut order = read(machine, list, capacity);
        order.sort_unstable();
        assert_eq!(
            order,
            (0..capacity as u8).collect::<Vec<_>>(),
            "mode {mode:02x}"
        );
        assert_eq!(machine.bus.read32(next_field), 0xfde5_9a1d);
        assert_eq!(machine.bus.read32(end_of_list), 0x3579_c45d);
    }

    machine.bus.write8(list + last, last as u8);
    machine.bus.write8(context + flags + last, 0x48);
    machine.bus.write16(context + 0x0998, scroll);
    machine.bus.write32(0x0300_7c1c, last);
    machine.bus.write32(0x0300_7c20, row);
    run_prefix(machine, 0x0807_38be, 0x0807_3910, &[]);
    assert_eq!(machine.cpu.regs[8], ROSTER + last * SLOT_STRIDE);
    assert_eq!(machine.cpu.regs[10], 0x48);
    assert_eq!(machine.cpu.regs[7], 132);
    for (entry, stop) in [(0x0807_6018, 0x0807_6028), (0x0807_62ea, 0x0807_62fa)] {
        run_prefix(machine, entry, stop, &[(0, context + row), (4, context)]);
        assert_eq!(machine.cpu.regs[5], u32::from(y));
        assert_eq!(machine.cpu.regs[1], u32::from(scroll));
    }
    machine.bus.write16(context + rows + row + 8, last as u16);
    run_prefix(machine, 0x0807_549c, 0x0807_54a4, &[(2, context), (0, row)]);
    assert_eq!(machine.cpu.regs[0], last);
}

fn clan_pack(rom: &[u8]) -> Arc<AssetPack> {
    build_clan_pack(rom, false)
}

fn build_clan_pack(rom: &[u8], expanded: bool) -> Arc<AssetPack> {
    let hash = gba_core::ffta_rom::EUROPE_SHA256;
    assert_eq!(gba_core::ffta_rom::digest(rom), hash);
    let digest: [u8; 32] = hash
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let segments = clan_roster_assets::build(hash, &mut Extension::default()).unwrap();
    let bytes = if expanded {
        asset_pack::encode_with_roster_layout(digest, [0; 32], segments, &Default::default(), &Default::default(), true)
    } else {
        asset_pack::encode(digest, [0; 32], segments)
    }.unwrap();
    Arc::new(AssetPack::decode(&bytes).unwrap())
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_logical_save_images_bind_fifty_member_extension() {
    use gba_core::rom_data::clan_fifty_save::{FiftySave, ROSTER_BYTES};

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let mut machine = Machine::new(rom.clone());
    machine.bus.set_asset_pack(Some(build_clan_pack(&rom, true))).unwrap();
    boot(&mut machine);
    machine.bus.write8(LOCALE, 0);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    machine.bus.write16(0x0400_0208, 1);

    let mut extension = FiftySave::default();
    for kind in 0..=2 {
        assert_eq!(call(&mut machine, WRITE_SAVE, [kind, GAME, 0], 16_000_000), 1);
        let written = read(&mut machine, TRANSFER, 0x3fc8);
        let roster = vec![(kind + 1) as u8; ROSTER_BYTES];
        extension.put(kind as usize, &written, &roster).unwrap();
        put(&mut machine, TRANSFER, &vec![0xa5; 0x3fc8]);
        assert_eq!(call(&mut machine, LOAD_SAVE, [kind, GAME, 0], 16_000_000), 1);
        let loaded = read(&mut machine, TRANSFER, 0x3fc8);
        let unexpected = loaded.iter().zip(&written).enumerate()
            .filter_map(|(offset, (a, b))| (a != b && !(0x12..0x17).contains(&offset)).then_some(offset))
            .collect::<Vec<_>>();
        assert!(unexpected.is_empty(), "unexpected changed offsets for save slot {kind}: {unexpected:x?}");
        assert_eq!(extension.get(kind as usize, &loaded).unwrap().unwrap(), roster);
    }
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_fifty_member_admission_and_compaction_preserve_inventory() {
    use gba_core::rom_data::clan_fifty_save::prepare_cartridge;
    use gba_core::rom_data::clan_save_assets::NEXT_CLAN_CAPACITY;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let hash = gba_core::ffta_rom::EUROPE_SHA256;
    assert_eq!(gba_core::ffta_rom::digest(&rom), hash);
    let digest: [u8; 32] = hash.as_bytes().chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect::<Vec<_>>().try_into().unwrap();
    let segments = clan_roster_assets::build_fifty_admission(hash).unwrap();
    let pack = Arc::new(AssetPack::decode(&asset_pack::encode(digest, [0; 32], segments).unwrap()).unwrap());
    let mut machine = Machine::new(rom);
    prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    boot(&mut machine);
    machine.bus.write8(LOCALE, 0);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    let starter = read(&mut machine, CLAN_UNITS, SLOT_STRIDE);
    let bag = read(&mut machine, BAG, 0x624);
    let guard = ROSTER + NEXT_CLAN_CAPACITY * SLOT_STRIDE;
    let guard_bytes = vec![0x6d; 64];
    put(&mut machine, guard, &guard_bytes);
    for slot in 0..NEXT_CLAN_CAPACITY {
        let address = ROSTER + slot * SLOT_STRIDE;
        put(&mut machine, address, &starter);
        machine.bus.write8(address + 4, if slot == 0 { 2 } else { 1 });
        machine.bus.write8(address + 9, 10);
    }
    let last = ROSTER + (NEXT_CLAN_CAPACITY - 1) * SLOT_STRIDE;
    assert_eq!(call(&mut machine, COUNT, [0; 3], 8000), NEXT_CLAN_CAPACITY - 1);
    assert_eq!(call(&mut machine, FIND_EMPTY, [0; 3], 4000), 0);
    assert_eq!(call(&mut machine, AVERAGE_LEVEL, [0; 3], 8000), 10);
    machine.bus.write8(last + 4, 0);
    assert_eq!(call(&mut machine, FIND_EMPTY, [0; 3], 4000), last);
    machine.bus.write8(last + 4, 94);
    assert_eq!(call(&mut machine, LOOKUP, [94, 0, 0], 4000), last);
    let moved = read(&mut machine, last, SLOT_STRIDE);
    machine.bus.write8(last - SLOT_STRIDE + 4, 0);
    call(&mut machine, COMPACT, [0; 3], 350_000);
    assert_eq!(read(&mut machine, last - SLOT_STRIDE, SLOT_STRIDE), moved);
    assert_eq!(machine.bus.read8(last + 4), 0);
    assert_eq!(read(&mut machine, BAG, 0x624), bag);
    assert_eq!(read(&mut machine, guard, 64), guard_bytes);
}

fn fifty_pack(rom: &[u8], build: impl FnOnce(&str, &mut Extension) -> Result<Vec<asset_pack::Segment>, String>) -> Arc<AssetPack> {
    let hash = gba_core::ffta_rom::EUROPE_SHA256;
    assert_eq!(gba_core::ffta_rom::digest(rom), hash);
    let digest: [u8; 32] = std::array::from_fn(|i| u8::from_str_radix(&hash[i * 2..i * 2 + 2], 16).unwrap());
    let segments = build(hash, &mut Extension::default()).unwrap();
    Arc::new(AssetPack::decode(&asset_pack::encode(digest, [0; 32], segments).unwrap()).unwrap())
}

fn fifty_release_pack(rom: &[u8]) -> Arc<AssetPack> {
    let candidate = fifty_pack(rom, clan_roster_assets::build_fifty_party);
    let patches = candidate.segments().map(|(offset, bytes)| asset_pack::Segment { offset, bytes: bytes.to_vec() }).collect();
    let compiled = asset_pack::encode_with_clan_capacity(*candidate.rom_sha256(), [0; 32], patches, &Default::default(), &Default::default(), 50).unwrap();
    Arc::new(AssetPack::decode(&compiled).unwrap())
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_duplicate_unit_search_checks_member_fifty_before_guests() {
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_pack(&rom, clan_roster_assets::build_fifty_party);
    let mut machine = Machine::new(rom);
    gba_core::rom_data::clan_fifty_save::prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    let candidate = 0x1234_5678;
    let last = ROSTER + 49 * SLOT_STRIDE;
    let guest = OTHER_UNITS + 11 * SLOT_STRIDE;
    let registers = [(3, candidate), (8, GAME), (10, OTHER_UNITS)];

    machine.bus.write32(last, candidate);
    machine.bus.write32(guest, candidate);
    run_prefix_for(&mut machine, 0x080c_d7b8, 0x080c_d778, &registers, 600);
    assert_eq!(machine.cpu.regs[2], 49);

    machine.bus.write32(last, 0);
    run_prefix_for(&mut machine, 0x080c_d7b8, 0x080c_d778, &registers, 600);
    assert_eq!(machine.cpu.regs[2], 11);

    machine.bus.write32(guest, 0);
    run_prefix_for(&mut machine, 0x080c_d7b8, 0x080c_d800, &registers, 600);
    assert_eq!(machine.cpu.regs[2], 12);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_dispatch_result_mission_lookup_and_published_pointer_cover_slot_fifty() {
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_pack(&rom, clan_roster_assets::build_fifty_party);
    let mut machine = Machine::new(rom);
    gba_core::rom_data::clan_fifty_save::prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    const INDEX: u32 = 0x0201_f4fc;
    const MISSION_ID: u32 = 0x0201_f4fa;
    machine.bus.write16(MISSION_ID, 0x123);
    for slot in [0, 23, 24, 49] {
        let member = ROSTER + slot * SLOT_STRIDE;
        machine.bus.write16(member + 0x16, 0x123);
        run_prefix_for(&mut machine, 0x0804_9118, 0x0804_9146, &[(2, INDEX), (4, MISSION_ID)], 700);
        assert_eq!(machine.bus.read16(INDEX), slot as u16);
        for (start, stop) in [(0x0804_97f0, 0x0804_9804), (0x0804_9a50, 0x0804_9a64)] {
            run_prefix_for(&mut machine, start, stop, &[], 30);
            assert_eq!(machine.bus.read32(0x0200_20d4), member);
        }
        machine.bus.write16(member + 0x16, 0);
    }
    machine.bus.write32(0x0300_2810, DESC);
    machine.bus.write16(INDEX, 0);
    run_prefix_for(&mut machine, 0x0804_9118, 0x0804_917c, &[(2, INDEX), (4, MISSION_ID)], 700);
    assert_eq!(machine.cpu.regs[4], DESC);
    assert_eq!(machine.bus.read16(INDEX), 0);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_pub_recruit_copies_into_slot_fifty_and_rejects_full_clan() {
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_pack(&rom, clan_roster_assets::build_fifty_party);
    let mut machine = Machine::new(rom);
    gba_core::rom_data::clan_fifty_save::prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    for slot in 0..49 {
        machine.bus.write8(ROSTER + slot * SLOT_STRIDE + 4, 1);
    }
    let last = ROSTER + 49 * SLOT_STRIDE;
    // The scenario writer stores the address returned by the free-slot helper.
    let destination = call(&mut machine, FIND_EMPTY, [0; 3], 700);
    assert_eq!(destination, last);
    machine.bus.write32(0x0200_2c78, destination);
    machine.bus.write32(0x0300_2818, DESC);
    machine.bus.write32(DESC + 0x1d10, POINTERS);
    let recruit = vec![1; SLOT_STRIDE as usize];
    put(&mut machine, POINTERS, &recruit);
    run_prefix_for(&mut machine, 0x0808_3232, 0x0808_326e, &[], 10_000);
    assert_eq!(read(&mut machine, last, SLOT_STRIDE), recruit);

    run_prefix_for(&mut machine, 0x0808_3232, 0x0808_3310, &[], 700);
    assert_eq!(machine.cpu.regs[3], 50);
    assert_eq!(read(&mut machine, last, SLOT_STRIDE), recruit);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_story_recruit_guards_check_the_fiftieth_member() {
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_release_pack(&rom);
    let mut machine = Machine::new(rom);
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    let last = ROSTER + 49 * SLOT_STRIDE + 4;
    for (start, accept, id) in [
        (0x080d_6036, 0x080d_6052, 10),
        (0x080d_60ba, 0x080d_60d8, 9),
        (0x080d_6150, 0x080d_616e, 4),
        (0x080d_61d8, 0x080d_61f6, 12),
        (0x080d_6274, 0x080d_6292, 94),
    ] {
        machine.bus.write8(last, id);
        run_prefix_for(&mut machine, start, 0x080d_5f8e, &[], 700);
        assert_eq!(machine.cpu.regs[1], 49);
        machine.bus.write8(last, 0);
        run_prefix_for(&mut machine, start, accept, &[], 700);
        assert_eq!(machine.cpu.regs[1], 50);
    }
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_recruit_constructor_accepts_relocated_character_ids() {
    use gba_core::rom_data::{metadata14, recruit_assets};
    const RECRUIT_CALL: u32 = 0x080d_6422;
    const RECRUIT_RETURN: u32 = 0x080d_6426;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let source = recruit_assets::SOURCE as usize;
    let kinds = rom[source..source + 160 * 12].chunks_exact(12).map(|row| row[2]);
    assert!(kinds.clone().all(|kind| !(160..=193).contains(&kind)));
    assert!(kinds.clone().any(|kind| kind == 158));

    let catalog = metadata14::Catalog::from_rom(&rom).unwrap();
    let first = catalog.decoded.records[0].source_bytes();
    let last = catalog.decoded.records[1].source_bytes();
    let rows = [(95, first), (128, last)].into_iter().collect();
    let pack = fifty_pack(&rom, |hash, extension| catalog.decoded.build_relocated(hash, &rows, extension));
    let mut machine = Machine::new(rom);
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    boot(&mut machine);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);

    for (id, row) in [(95, first), (128, last)] {
        let mut descriptor = [0; 48];
        descriptor[0] = id;
        put(&mut machine, DESC, &descriptor);
        run_prefix_for(&mut machine, RECRUIT_CALL, RECRUIT_RETURN, &[(0, POINTERS), (1, DESC), (2, 17)], 750_000);
        assert_eq!(machine.bus.read8(POINTERS + 4), id);
        assert_eq!(machine.bus.read8(POINTERS + 5), row[1]);
        assert_eq!(machine.bus.read8(POINTERS + 7), row[2]);
        assert_eq!(machine.bus.read8(POINTERS + 9), 17);
    }
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_weighted_recruit_selection_routes_authored_ids() {
    use gba_core::rom_data::{metadata14, recruit_assets};
    const START: u32 = 0x080d_64c6;
    const NO_OFFER: u32 = 0x080d_5f8e;
    const STACK: u32 = 0x0300_7c00;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let catalog = metadata14::Catalog::from_rom(&rom).unwrap();
    let first = catalog.decoded.records[0].source_bytes();
    let last = catalog.decoded.records[1].source_bytes();
    let rows = [(95, first), (128, last), (129, first), (189, last), (243, last)].into_iter().collect();
    let pack = fifty_pack(&rom, |hash, extension| {
        let mut segments = catalog.decoded.build_relocated(hash, &rows, extension)?;
        segments.extend(recruit_assets::build_authored_dispatch(hash, &[95, 128, 129, 189, 243], 50, extension)?);
        Ok(segments)
    });
    let mut machine = Machine::new(rom);
    gba_core::rom_data::clan_fifty_save::prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    assert!(machine.bus.code_changed(0x080d_5f3c));
    boot(&mut machine);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    let overflow_id = ROSTER + 49 * SLOT_STRIDE + 4;

    for (kind, id, row) in [(160, 95, first), (193, 128, last), (194, 129, first), (254, 189, last), (159, 243, last)] {
        let job = if kind == 159 { id } else { 0 };
        put(&mut machine, DESC, &[100, 3, kind, job]);
        machine.bus.write32(STACK + 0x30, POINTERS);
        run_prefix_for(&mut machine, START, 0x080d_6426, &[(8, DESC)], 750_000);
        assert_eq!(machine.bus.read8(POINTERS + 4), id);
        assert_eq!(machine.bus.read8(POINTERS + 7), row[2]);

        machine.bus.write8(overflow_id, id);
        run_prefix_for(&mut machine, START, NO_OFFER, &[(8, DESC)], 10_000);
        machine.bus.write8(overflow_id, 0);
    }
    for (kind, list, original_path) in [
        (161, 1, NO_OFFER),
        (150, 150, 0x080d_6010),
        (1, 1, 0x080d_62d4),
        (195, 1, NO_OFFER),
        (255, 1, 0x080d_62d4),
    ] {
        put(&mut machine, DESC, &[100, 3, kind, 0]);
        run_prefix_for(&mut machine, START, original_path, &[(6, list), (8, DESC)], 10_000);
    }
    for id in [94, 189, 190, 244, 255] {
        put(&mut machine, DESC, &[100, 3, 159, id]);
        run_prefix_for(&mut machine, START, NO_OFFER, &[(8, DESC)], 10_000);
    }
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_event_speaker_distinguishes_actor_and_portrait_selectors() {
    use gba_core::rom_data::metadata14;
    const ACTOR_LOOKUP: u32 = 0x0812_909c;
    const PORTRAIT_START: u32 = 0x0812_9806;
    const PORTRAIT_CALL: u32 = 0x0812_985c;
    const EVENT_REGISTRY: u32 = 0x0201_59d4;
    const ACTOR_128: u32 = DESC + 0x4d8 + 128 * 8 + 4;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let catalog = metadata14::Catalog::from_rom(&rom).unwrap();
    let mut row = catalog.decoded.records[0].source_bytes();
    row[11..13].copy_from_slice(&[42, 3]);
    let rows = [(95, row), (127, row), (128, row)].into_iter().collect();
    let pack = fifty_pack(&rom, |hash, extension| catalog.decoded.build_relocated(hash, &rows, extension));
    let mut machine = Machine::new(rom);
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    for (slot, id) in [95, 127, 128].into_iter().enumerate() {
        let address = CLAN_UNITS + slot as u32 * SLOT_STRIDE;
        machine.bus.write8(address + 4, id);
        if id < 128 {
            assert_eq!(call(&mut machine, ACTOR_LOOKUP, [u32::from(id), 0, 0], 700), address);
        }

        machine.bus.write8(0x0300_7c18, 0);
        run_prefix_for(&mut machine, PORTRAIT_START, PORTRAIT_CALL, &[(5, u32::from(id))], 150);
        assert_eq!(&machine.cpu.regs[..2], &[42, 3]);
    }
    machine.bus.write32(EVENT_REGISTRY, DESC);
    machine.bus.write32(ACTOR_128, POINTERS);
    assert_eq!(call(&mut machine, ACTOR_LOOKUP, [128, 0, 0], 700), POINTERS);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_event_speaker_routes_only_registered_commands_by_id() {
    use gba_core::rom_data::event_assets;
    const ROM: u32 = 0x0800_0000;
    const AUTHORED: u32 = ROM + asset_pack::EXTENSION_START;
    const NUMERIC: u32 = AUTHORED + 4;
    const LOOKUP_SITE: u32 = 0x0812_96f8;
    const AFTER_LOOKUP: u32 = 0x0812_9700;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_pack(&rom, |hash, extension| {
        let mut segments = Vec::new();
        let command = [15, 1, 189, 0x80];
        assert_eq!(ROM + extension.add(&mut segments, command.repeat(2))?, AUTHORED);
        segments.extend(event_assets::build_authored_speaker_route(hash, &[AUTHORED].into(), 254, extension)?);
        Ok(segments)
    });
    let mut machine = Machine::new(rom);
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    assert!(machine.bus.code_changed(0x0812_9580));
    machine.bus.write8(CLAN_UNITS + 4, 189);
    machine.bus.write32(0x0201_59d4, DESC);
    machine.bus.write32(DESC + 0x4d8 + 189 * 8 + 4, POINTERS);

    for (command, actor) in [(AUTHORED, CLAN_UNITS), (NUMERIC, POINTERS), (0x0800_1000, POINTERS)] {
        machine.bus.write32(LIST + 4, command);
        run_prefix_for(&mut machine, LOOKUP_SITE, AFTER_LOOKUP, &[(5, 189), (8, LIST)], 1000);
        assert_eq!(machine.cpu.regs[6], actor);
        assert_eq!(machine.cpu.regs[5], 189);
    }
    machine.bus.write8(CLAN_UNITS + 4, 0);
    machine.bus.write32(LIST + 4, AUTHORED);
    run_prefix_for(&mut machine, LOOKUP_SITE, AFTER_LOOKUP, &[(5, 189), (8, LIST)], 1000);
    assert_eq!(machine.cpu.regs[6], 0);
    for (command, id, stop) in [
        (NUMERIC, 1, 0x0812_9810),
        (NUMERIC, 128, 0x0812_9834),
        (NUMERIC, 189, 0x0812_9810),
        (AUTHORED, 189, 0x0812_9834),
        (NUMERIC, 254, 0x0812_9810),
        (AUTHORED, 254, 0x0812_9834),
        (AUTHORED, 255, 0x0812_9810),
    ] {
        machine.bus.write32(LIST + 4, command);
        run_prefix_for(&mut machine, 0x0812_9806, stop, &[(5, id), (8, LIST)], 1000);
    }
}

#[test]
#[ignore = "requires the private European ROM and extracted asset dataset"]
fn european_one_profile_resolves_all_9999_authored_characters() {
    use crate::{assets::Dataset, mods, new_characters};
    use gba_core::rom_data::{event_assets, metadata14};
    use serde_json::{json, Map, Value};
    use std::collections::BTreeSet;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset_path = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
    let dataset = Dataset::open(Path::new(&dataset_path)).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path();
    fs::create_dir_all(folder.join("data/events")).unwrap();
    fs::write(folder.join("mod.toml"), r#"id = "test"
api = 19
name = "Full character profile"
version = "1"
description = "Campaign character range validation"
"#).unwrap();
    let identities = new_characters::FIRST..=new_characters::LAST;
    let definitions: Map<String, Value> = identities.clone().map(|id| {
        (format!("{id:04}"), json!({"key": format!("unit-{id}"), "template": 2, "name": format!("Unit {id}")}))
    }).collect();
    fs::write(folder.join("data/new_characters.json"), json!({
        "schema": new_characters::SCHEMA, "characters": definitions
    }).to_string()).unwrap();
    let split = new_characters::FIRST + 5000;
    let ranges = [new_characters::FIRST..split, split..new_characters::LAST + 1];
    for (event, range) in ranges.iter().enumerate() {
        let commands: Vec<_> = range.clone().map(|id| {
            json!({"do": "say", "text": 0, "unit": format!("test:unit-{id}"), "place": "top_left"})
        }).chain([json!({"do": "end"})]).collect();
        fs::write(folder.join(event_assets::file_name(event + 1)), json!({
            "schema": event_assets::SCHEMA, "event": {"commands": commands}
        }).to_string()).unwrap();
    }

    let compiled = mods::compile(&dataset, mods::resolve(&[folder.to_owned()]).unwrap()).unwrap();
    let pack = Arc::new(AssetPack::decode(&compiled.pack).unwrap());
    assert!(pack.uses_paged_characters());
    let fixed = pack.character_owners().unwrap().len();
    assert_eq!(fixed, 95);
    assert_eq!(compiled.report().lines().filter(|line| line.ends_with("(temporary encounter slot)")).count(), 9999 - fixed);
    let commands: Vec<_> = ranges.iter().flat_map(|range| {
        let size = range.len() * 4;
        let (offset, script) = pack.segments().find(|(_, bytes)| {
            bytes.len() == size + 1
                && bytes[..size].chunks_exact(4).all(|command| command[0] == 15)
                && bytes[size] == 2
        }).expect("relocated authored speaker program");
        script.chunks_exact(4).enumerate().map(move |(index, command)| {
            (0x0800_0000 + offset + index as u32 * 4, u32::from(command[2]))
        })
    }).collect();
    assert_eq!(commands.len(), 9999);
    let mut machine = Machine::new(rom);
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    boot(&mut machine);
    machine.bus.write8(LOCALE, 0);

    let mut names = BTreeSet::new();
    let mut reused = BTreeSet::new();
    for (index, (id, (command, selector))) in identities.zip(commands).enumerate() {
        machine.bus.write32(LIST + 4, command);
        run_prefix_for(&mut machine, 0x0812_96f8, 0x0812_9700, &[(5, selector), (8, LIST)], 6000);
        let slot = machine.cpu.regs[5] as u8;
        let name_index = if id <= new_characters::LAST_DIRECT {
            assert_eq!(usize::from(slot), id);
            new_characters::name_entry(id)
        } else {
            assert!((metadata14::LAST_DIRECT_AUTHORED_ID + 1..=metadata14::LAST_AUTHORED_ID).contains(&slot));
            reused.insert(slot);
            new_characters::name_entry(usize::from(metadata14::LAST_AUTHORED_ID)) + index - fixed + 1
        };
        machine.bus.write8(DESC, slot);
        call(&mut machine, INITIALIZE, [POINTERS, DESC, 1], 350_000);
        let expected = call(&mut machine, 0x0801_6648, [name_index as u32, 0, 0], 350_000);
        assert_eq!(machine.bus.read32(POINTERS), expected, "Logical character {id}");
        assert!(expected != 0 && names.insert(expected), "Distinct name for logical character {id}");
    }
    assert_eq!(names.len(), 9999);
    assert_eq!(reused.len(), 1);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_authored_say_reaches_actor_window_and_portrait_fallback() {
    use gba_core::rom_data::{event_assets, indexed_graphics, metadata14, obj_graphics};
    const COMMAND: u32 = 0x0800_0000 + asset_pack::EXTENSION_START;
    const STATE: u32 = 0x0202_7000;
    const STACK: u32 = 0x0300_7c00;
    const PORTRAIT_INDEX: usize = 42;
    const PALETTE_INDEX: usize = 3;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let catalog = metadata14::Catalog::from_rom(&rom).unwrap();
    let mut row = catalog.decoded.records[0].source_bytes();
    row[11..13].copy_from_slice(&[PORTRAIT_INDEX as u8, PALETTE_INDEX as u8]);
    let tile_directory = obj_graphics::RELATIVE_ARCHIVE_OFFSET as usize + 4;
    let tile_entry = tile_directory + PORTRAIT_INDEX * 4;
    let tile_source = tile_directory
        + u32::from_le_bytes(rom[tile_entry..tile_entry + 4].try_into().unwrap()) as usize;
    let expected_tiles = obj_graphics::Graphic::decode(&rom[tile_source..], tile_source as u32)
        .unwrap()
        .decoded_bytes();
    let palette_root = indexed_graphics::COLOR_ARCHIVE_ROOTS[0];
    let expected_palette =
        indexed_graphics::Archive::from_source(&rom[palette_root as usize..], palette_root)
            .unwrap()
            .programs[PALETTE_INDEX]
            .decoded_bytes();
    let memcpy = rom[0xd968a8..0xd968e8].to_vec();
    let pack = fifty_pack(&rom, |hash, extension| {
        let mut segments = Vec::new();
        assert_eq!(0x0800_0000 + extension.add(&mut segments, vec![15, 7, 128, 0x80])?, COMMAND);
        segments.extend(catalog.decoded.build_relocated(hash, &[(128, row)].into(), extension)?);
        segments.extend(event_assets::build_authored_speaker_route(hash, &[COMMAND].into(), 0, extension)?);
        Ok(segments)
    });
    let mut machine = Machine::new(rom);
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    machine.bus.write32(STATE + 4, COMMAND);
    machine.bus.write32(STATE + 8, DESC);
    // Seed the state immediately after the text-table call. The original
    // handler still chooses the actor window and packs its arguments.
    let registers = [(4, STACK + 0x19), (5, 128), (7, 7), (8, STATE)];
    machine.bus.write8(CLAN_UNITS + 4, 128);
    run_prefix_for(&mut machine, 0x0812_96f8, 0x0812_97a0, &registers, 1000);
    assert_eq!(machine.cpu.regs[6], CLAN_UNITS);
    assert_eq!(machine.cpu.regs[0], DESC);
    assert_eq!(machine.cpu.regs[1], 3);
    assert_eq!(machine.bus.read32(STACK + 12), 0);

    machine.bus.write8(CLAN_UNITS + 4, 0);
    run_prefix_for(&mut machine, 0x0812_96f8, 0x0812_9802, &registers, 1000);
    assert_eq!(machine.cpu.regs[6], 0);
    assert_eq!(machine.cpu.regs[0], DESC);
    assert_eq!(machine.cpu.regs[2], 7);
    // Continue at the real return address of the text-window call.
    run_prefix_for(&mut machine, 0x0812_9806, 0x0812_985c, &[], 150);
    assert_eq!(&machine.cpu.regs[..2], &[42, 3]);

    // Run the real portrait loader and inspect its window-owned request.
    const WINDOW: u32 = 0x0202_9000;
    const PORTRAIT_ARCHIVE: u32 = 0x0840_d300;
    machine.bus.write32(0x0200_918c, WINDOW);
    run_prefix_for(&mut machine, 0x0812_985c, 0x0812_9860, &[], 10_000);
    let graphics = machine.bus.read32(WINDOW + 0x754);
    let directory = PORTRAIT_ARCHIVE + 4;
    let offset = if machine.bus.read8(PORTRAIT_ARCHIVE) == 2 {
        u32::from(machine.bus.read16(directory + PORTRAIT_INDEX as u32 * 2))
    } else {
        machine.bus.read32(directory + PORTRAIT_INDEX as u32 * 4)
    };
    assert_ne!(offset, 0);
    assert_eq!(graphics, directory + offset);
    assert_eq!(machine.bus.read32(WINDOW + 0x2c), 0x2a03);
    assert_eq!(machine.bus.read32(WINDOW + 0x30), 0x4800);

    // Install the original startup-relocated copy callback for this isolated window.
    machine.bus.iwram[0x5ee8..0x5f28].copy_from_slice(&memcpy);
    const OBJ_VRAM: u32 = 0x0601_4800;
    const PALETTE_STAGING: u32 = 0x0300_3b20;
    const DMA_QUEUE: u32 = 0x0300_2bcc;
    let tile_bytes = expected_tiles.len() as u32;
    assert_ne!(read(&mut machine, OBJ_VRAM, tile_bytes), expected_tiles);
    call(&mut machine, 0x0801_216c, [0; 3], 500_000);
    assert_eq!(machine.bus.read32(DMA_QUEUE), WINDOW + 0x758);
    assert_eq!(machine.bus.read32(WINDOW + 0x770), WINDOW + 0x774);
    assert_eq!(read(&mut machine, PALETTE_STAGING, 96), expected_palette);
    call(&mut machine, 0x0800_0800, [0; 3], 10_000);
    assert_eq!(machine.bus.read32(DMA_QUEUE), 0);
    assert_eq!(read(&mut machine, OBJ_VRAM, tile_bytes), expected_tiles);

    // Advance the window to its draw-ready state and submit the sprite.
    machine.bus.write8(WINDOW + 8, 2);
    let flags = machine.bus.read16(WINDOW + 0x3a);
    machine.bus.write16(WINDOW + 0x3a, flags | 0x100);
    machine.bus.write16(WINDOW + 0x3c, 64);
    machine.bus.write16(WINDOW + 0x3e, 64);
    call(&mut machine, 0x0801_1d4c, [0; 3], 10_000);
    const OAM_COUNT: u32 = 0x0300_0020;
    const OAM_STAGING: u32 = 0x0300_0030;
    assert_eq!(machine.bus.read32(OAM_COUNT), 1);
    let tile_index = u32::from(machine.bus.read16(OAM_STAGING + 4) & 0x03ff);
    assert_eq!(0x0601_0000 + tile_index * 32, OBJ_VRAM);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_authored_speaker_portraits_render_in_the_opening_event() {
    use gba_core::{
        ffta_units::OTHER_SLOTS,
        rom_data::{event_assets, metadata14, portrait_assets, script_archive, script_text},
    };

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let script = script_archive::Catalog::from_rom(&rom).unwrap();
    let texts = script_text::Catalog::from_rom(&rom).unwrap();
    let catalog = metadata14::Catalog::from_rom(&rom).unwrap();
    let events = event_assets::EventSources::new(&script.decoded, &texts.decoded, Default::default()).unwrap();
    let mut opening = events.export(1).unwrap();
    let first_speaker = opening.commands.as_mut().unwrap().iter_mut()
        .find(|cmd| cmd.get("do").and_then(|value| value.as_str()) == Some("say")).unwrap();
    assert_eq!(first_speaker["text"].as_u64(), Some(0));
    first_speaker.insert("unit".into(), "fixture:aster".into());
    let edits: event_assets::Events = [(1, opening)].into();
    let speakers = [("fixture:aster".into(), 254)].into();
    let dataset_path = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
    let dataset = crate::assets::Dataset::open(Path::new(&dataset_path)).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let library = temp.path().join("art");
    let character = temp.path().join("fixture");
    let png = library.join("graphics/new_portraits/art/carmine.png");
    fs::create_dir_all(png.parent().unwrap()).unwrap();
    fs::create_dir_all(character.join("data/events")).unwrap();
    let manifest = |id: &str| format!("id = {id:?}\napi = 17\nname = {id:?}\nversion = \"1\"\ndescription = \"Portrait test\"\n");
    fs::write(library.join("mod.toml"), manifest("art")).unwrap();
    fs::write(character.join("mod.toml"), manifest("fixture") + "requires = [\"art\"]\n").unwrap();
    let mut image = portrait_assets::Image {
        width: portrait_assets::WIDTH,
        height: portrait_assets::HEIGHT,
        colors: vec![[0, 0, 0], [248, 40, 32]],
        pixels: vec![0; portrait_assets::WIDTH * portrait_assets::HEIGHT],
    };
    for row in image.pixels.chunks_exact_mut(image.width).skip(30).take(16) {
        row[24..40].fill(1);
    }
    fs::write(&png, crate::asset_images::encode(&image).unwrap()).unwrap();
    fs::write(character.join("data/new_characters.json"), r#"{"schema":"ffta-new-characters-1","characters":{"0254":{"key":"aster","template":2,"name":"Aster","fields":{"portrait":"art:carmine"}}}}"#).unwrap();
    let event = serde_json::json!({"schema": event_assets::SCHEMA, "event": edits[&1]});
    fs::write(character.join(event_assets::file_name(1)), event.to_string()).unwrap();
    let compile = || crate::mods::compile(&dataset, crate::mods::resolve(&[character.clone(), library.clone()]).unwrap());
    let compiled = compile().unwrap();
    let added = Arc::new(AssetPack::decode(&compiled.pack).unwrap());
    assert_eq!(added.character_owners().unwrap()[&189].key, "aster");
    let mut paged_event = event.clone();
    let commands = paged_event["event"]["commands"].as_array_mut().unwrap();
    let first = commands.iter().position(|cmd| cmd["do"] == "say").unwrap();
    let line = commands[first].clone();
    let mut definitions: serde_json::Map<String, serde_json::Value> = (95..190).chain(300..365)
        .map(|id| (format!("{id:04}"), serde_json::json!({"key": format!("unit-{id}"), "template": 2, "name": format!("Unit {id}")})))
        .collect();
    definitions.insert("10093".into(), serde_json::json!({
        "key": "aster", "template": 2, "name": "Aster", "fields": {"portrait": "art:carmine"}
    }));
    commands.splice(first + 1..first + 1, (300..365).map(|id| {
        let mut line = line.clone();
        line["unit"] = format!("fixture:unit-{id}").into();
        line
    }));
    fs::write(character.join("data/new_characters.json"), serde_json::json!({
        "schema": crate::new_characters::SCHEMA, "characters": definitions
    }).to_string()).unwrap();
    fs::write(character.join(event_assets::file_name(1)), paged_event.to_string()).unwrap();
    let paged = Arc::new(AssetPack::decode(&compile().unwrap().pack).unwrap());
    assert!(paged.uses_paged_characters());
    assert!(!paged.character_owners().unwrap().values().any(|owner| owner.key == "aster"));
    fs::write(character.join("mod.toml"), manifest("fixture")).unwrap();
    assert!(compile().unwrap_err().contains("needs a selected definition"));
    fs::write(library.join("mod.toml"), manifest("art").replace("api = 17", "api = 16")).unwrap();
    assert!(crate::mods::check_new(&library).err().unwrap().contains("needs mod API 17"));
    fs::write(library.join("mod.toml"), manifest("wrong-owner")).unwrap();
    assert!(crate::mods::check_new(&library).err().unwrap().contains("owning mod"));

    for actor_present in [false, true] {
        let mut rendered = Vec::new();
        let cases = [(42, 3, 254), (103, 165, 189), (103, 165, 190)];
        for (portrait, palette, id) in cases.into_iter().take(if actor_present { 2 } else { 3 }) {
            let mut row = catalog.decoded.records[0].source_bytes();
            row[11..13].copy_from_slice(&[portrait, 3]);
            let pack = if id == 190 { paged.clone() } else if id == 189 { added.clone() } else { fifty_pack(&rom, |hash, extension| {
                let mut segments = catalog.decoded.build_relocated(hash, &[(254, row)].into(), extension)?;
                segments.extend(events.build_with_speakers(&edits, |_| 0, extension, hash, &speakers)
                    .map_err(|errors| errors.join("\n"))?);
                Ok(segments)
            }) };
            let mut machine = Machine::new(rom.clone());
            machine.bus.set_asset_pack(Some(pack)).unwrap();
            let mut actor = None;
            let mut window_ready = false;
            let mut rendered_at = None;
            for frame in 0..3500 {
                if actor_present && frame == 3300 {
                    // Add an authored copy of the live opening actor before its first line.
                    let source = (0..OTHER_SLOTS).map(|i| OTHER_UNITS + i * SLOT_STRIDE)
                        .find(|&unit| machine.bus.read8(unit + 4) == 24).unwrap();
                    let slot = (0..CLAN_SLOTS).rev().map(|i| CLAN_UNITS + i * SLOT_STRIDE)
                        .find(|&unit| machine.bus.read8(unit + 4) == 0).unwrap();
                    let bytes = read(&mut machine, source, SLOT_STRIDE);
                    put(&mut machine, slot, &bytes);
                    machine.bus.write8(slot + 4, id);
                    actor = Some(slot);
                }

                // Open New Game from cold boot and leave the first dialogue on screen.
                let key = match frame {
                    900..=902 | 1600..=1604 | 1910..=1914 | 2200..=2204 => 8,
                    1710..=1714 | 2020..=2024 | 2300..=2304 | 2500..=2504 | 2700..=2704 => 1,
                    _ => 0,
                };
                machine.bus.keys = 0x3ff ^ key;
                machine.bus.frame_ready = false;
                for _ in 0..1_000_000 {
                    match machine.cpu.regs[15] {
                        0x0812_97be => {
                            assert_eq!(Some(machine.cpu.regs[0]), actor);
                            window_ready = true;
                        }
                        0x0812_985c => {
                            assert!(!actor_present);
                            assert_eq!(&machine.cpu.regs[..2], &[u32::from(portrait), palette]);
                            window_ready = true;
                        }
                        0x0801_1d9c if window_ready && rendered_at.is_none() => {
                            let window = machine.bus.read32(0x0200_918c);
                            assert_eq!(
                                machine.bus.read32(window + 0x2c),
                                actor.unwrap_or(u32::from(portrait) << 8 | palette),
                            );
                            rendered_at = Some(frame + 10);
                        }
                        _ => {}
                    }
                    machine.step();
                    if machine.bus.frame_ready {
                        break;
                    }
                }
                assert!(machine.bus.frame_ready);
                if rendered_at == Some(frame) {
                    rendered.push((frame, machine.bus.framebuffer));
                    break;
                }
            }
            assert!(rendered_at.is_some(), "portrait {portrait}, actor present {actor_present}");
        }

        assert_eq!(rendered[0].0, rendered[1].0);
        if !actor_present {
            assert_eq!(rendered[1], rendered[2], "Paged and fixed speakers render identically");
        }
        let carmine = gba_core::rom_data::palette_assets::nearest(image.colors[1]);
        assert!(rendered[1].1.iter().enumerate().any(|(index, pixel)| {
            index % 240 >= 176 && pixel & 0x7fff == carmine
        }), "the new portrait's color must appear in the rendered window");
        let mut changed = 0;
        for (index, (a, b)) in rendered[0].1.iter().zip(&rendered[1].1).enumerate() {
            if a != b {
                assert!(index % 240 >= 176, "pixel changed outside the portrait at {index}");
                changed += 1;
            }
        }
        assert!(changed > 0);
        println!("actor present {actor_present}: {changed} portrait pixels changed at frame {}", rendered[0].0);
    }
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_party_layout_reaches_fifty_members() {
    use gba_core::rom_data::{clan_fifty_save::prepare_cartridge, clan_save_assets::NEXT_CLAN_CAPACITY};

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_pack(&rom, clan_roster_assets::build_fifty_party);
    let mut machine = Machine::new(rom);
    prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    boot(&mut machine);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    let template = read(&mut machine, CLAN_UNITS, SLOT_STRIDE);
    let inventory = read(&mut machine, BAG, 0x624);
    for slot in 0..NEXT_CLAN_CAPACITY {
        let address = ROSTER + slot * SLOT_STRIDE;
        put(&mut machine, address, &template);
        machine.bus.write8(address + 4, 1);
        machine.bus.write8(address + 9, (slot + 1) as u8);
        machine.bus.write16(address + 0x28, 0x80);
    }
    check_party_rows(&mut machine, NEXT_CLAN_CAPACITY, 0x72a0, 0x7700);
    assert_eq!(read(&mut machine, BAG, 0x624), inventory);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_fifty_member_readers_reach_the_last_slot() {
    use gba_core::rom_data::{clan_fifty_save::prepare_cartridge, clan_save_assets::NEXT_CLAN_CAPACITY};

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_pack(&rom, clan_roster_assets::build_fifty_save);
    let mut machine = Machine::new(rom);
    prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    boot(&mut machine);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    let capacity = NEXT_CLAN_CAPACITY;
    let last = ROSTER + (capacity - 1) * SLOT_STRIDE;
    let starter = read(&mut machine, ROSTER, SLOT_STRIDE);
    let inventory = read(&mut machine, BAG, 0x624);
    for slot in 0..capacity {
        let address = ROSTER + slot * SLOT_STRIDE;
        put(&mut machine, address, &starter);
        machine.bus.write8(address + 4, if slot == 0 { 2 } else { 1 });
        machine.bus.write16(address + 0x28, 0);
    }

    const MEMBERSHIP: u32 = 0x0813_5830;
    for address in [CLAN_UNITS, CLAN_UNITS + 23 * SLOT_STRIDE, ROSTER, last] {
        assert_eq!(call(&mut machine, MEMBERSHIP, [address, 0, 0], 4_000), 1);
    }
    for address in [BAG, OTHER_UNITS, last + SLOT_STRIDE, last + 4] {
        assert_eq!(call(&mut machine, MEMBERSHIP, [address, 0, 0], 4_000), 0);
    }
    const FLAGS_READER: u32 = 0x080d_0670;
    assert_eq!(call(&mut machine, FLAGS_READER, [0; 3], 4_000), 0);
    machine.bus.write8(last + 0xf0, 0);
    machine.bus.write16(last + 0x28, 8);
    assert_eq!(call(&mut machine, FLAGS_READER, [0; 3], 4_000), 1);
    machine.bus.write16(last + 0x28, 0);

    const DISMISS_CONTEXT: u32 = 0x0202_c000;
    machine.bus.write32(0x0200_f450, DISMISS_CONTEXT);
    for (chosen, expected) in [(last, last), (CLAN_UNITS, ROSTER)] {
        machine.bus.write32(DISMISS_CONTEXT + 0x60, chosen);
        for (mode, stop) in [(0, 0x0806_4246), (1, 0x0806_427a)] {
            run_prefix(&mut machine, 0x0806_4204, stop, &[(0, mode)]);
            assert_eq!(machine.cpu.regs[7], expected);
        }
    }

    machine.bus.write16(last + 0xd0, 0x1234);
    machine.bus.write16(last + 0xd4, 0x5678);
    call(&mut machine, 0x0809_e068, [CLAN_UNITS, CLAN_SLOTS, 0], 1_000_000);
    assert_eq!(machine.bus.read16(last + 0xd0), 0);
    assert_eq!(machine.bus.read16(last + 0xd4), 0);

    let expected: Vec<_> = (0..capacity as u8).collect();
    put(&mut machine, LIST + capacity, &[0x71; 16]);
    for mode in [0, 1, 2, 3, 4, 5, 6, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86] {
        call(&mut machine, ORDERED_ROSTER, [mode, LIST, 0], 350_000);
        let mut order = read(&mut machine, LIST, capacity);
        order.sort_unstable();
        assert_eq!(order, expected, "sort mode {mode}");
        assert_eq!(read(&mut machine, LIST + capacity, 16), [0x71; 16]);
    }
    machine.bus.write8(0x0200_20e4, 0x80);
    check_dispatch_context(&mut machine, last, capacity);

    for (entry, stop) in [
        (0x0807_91f4, 0x0807_9212),
        (0x0807_a56a, 0x0807_a588),
        (0x0807_aa86, 0x0807_aaa4),
        (0x0807_b41e, 0x0807_b43c),
    ] {
        run_prefix(&mut machine, entry, stop, &[]);
        assert_eq!(machine.cpu.regs[3], capacity, "occupancy loop {entry:08x}");
    }

    machine.bus.write32(0x0200_20d0, 0);
    machine.bus.write16(0x0200_20dc, 182);
    machine.bus.write16(last + 0x16, 182);
    run_prefix(&mut machine, 0x0801_9fbc, 0x0801_a01c, &[(0, 0)]);
    assert_eq!(machine.cpu.regs[3], last);
    assert_eq!(machine.cpu.regs[4], capacity - 1);
    assert_eq!(machine.cpu.regs[5], 0x0200_20d0);

    for address in [last, OTHER_UNITS, OTHER_UNITS + 12 * SLOT_STRIDE] {
        machine.bus.write8(address + 0x104, 0x71);
    }
    run_prefix(&mut machine, 0x0802_ee96, 0x0802_eed6, &[]);
    assert_eq!(machine.bus.read8(last + 0x104), 0xff);
    assert_eq!(machine.bus.read8(OTHER_UNITS + 0x104), 0xff);
    assert_eq!(machine.bus.read8(OTHER_UNITS + 12 * SLOT_STRIDE + 0x104), 0x71);
    machine.bus.write8(last + 0x104, 5);
    machine.bus.write16(last + 0x28, 0x80);
    machine.bus.write8(DESC, 5);
    run_prefix(&mut machine, 0x0802_f15e, 0x0802_f1b6, &[(5, DESC)]);
    assert_eq!(machine.cpu.regs[2], last);
    machine.bus.write8(0x0200_3c3c, 0x55);
    machine.bus.write8(0x0200_3c3d, 0);
    run_prefix(&mut machine, 0x0803_1324, 0x0803_136a, &[(0, 0)]);
    assert_eq!(machine.cpu.regs[4], last);
    assert_eq!(machine.bus.read16(0x0803_13d0), 0x2817);
    assert_eq!(read(&mut machine, BAG, 0x624), inventory);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_battle_roster_scans_reach_fifty_members() {
    use clan_save_assets::{NEXT_CLAN_CAPACITY, OVERFLOW};
    use gba_core::rom_data::clan_fifty_save::prepare_cartridge;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_pack(&rom, clan_roster_assets::build_fifty_save);
    let mut machine = Machine::new(rom);
    prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    let last = ROSTER + (NEXT_CLAN_CAPACITY - 1) * SLOT_STRIDE;
    let last_guest = OTHER_UNITS + 11 * SLOT_STRIDE;
    let inventory = vec![0x6d; 0x624];
    put(&mut machine, BAG, &inventory);
    for address in [CLAN_UNITS, OVERFLOW, last, OTHER_UNITS, last_guest, last_guest + SLOT_STRIDE] {
        machine.bus.write16(address + 0x28, 0x841);
    }
    run_prefix(&mut machine, 0x0809_a356, 0x0809_a38e, &[]);
    for address in [CLAN_UNITS, OVERFLOW, last, OTHER_UNITS, last_guest] {
        assert_eq!(machine.bus.read16(address + 0x28), 0x840);
    }
    assert_eq!(machine.bus.read16(last_guest + SLOT_STRIDE + 0x28), 0x841);
    assert_eq!(read(&mut machine, BAG, 0x624), inventory);

    // Observe the arguments at the original battle-object callback. No
    // scripted battle is required to exercise the selection and restoration.
    let scan = |machine: &mut Machine, base| {
        const CONTEXT: u32 = 0x0202_4000;
        const RETURN: u32 = 0x0800_0300;
        let mut selected = Vec::new();
        machine.cpu.cpsr = 0xbf;
        machine.cpu.regs[0] = CONTEXT;
        machine.cpu.regs[1] = base;
        machine.cpu.regs[13] = 0x0300_7c00;
        machine.cpu.regs[14] = RETURN | 1;
        machine.cpu.regs[15] = 0x0809_c9f8;
        for _ in 0..10_000 {
            match machine.cpu.regs[15] {
                pc @ (0x0809_ca62 | 0x0809_cad4) => {
                    assert_eq!(machine.cpu.regs[0], CONTEXT);
                    selected.push(machine.cpu.regs[1]);
                    machine.cpu.regs[15] = pc + 4; // Skip the battle-object call.
                }
                RETURN => {
                    assert_eq!(machine.cpu.regs[13], 0x0300_7c00);
                    return selected;
                }
                _ => { machine.step(); }
            }
        }
        panic!("battle roster traversal did not return");
    };

    // ID 82 exercises the special-unit byte at +0xf8 before the callback.
    for address in [CLAN_UNITS, last, OTHER_UNITS, last_guest] {
        machine.bus.write8(address + 4, 82);
        machine.bus.write16(address + 0x28, 1);
        machine.bus.write8(address + 0xf8, 2);
    }
    machine.bus.write8(OVERFLOW + 4, 82);
    machine.bus.write16(OVERFLOW + 0x28, 0x21);
    assert_eq!(scan(&mut machine, GAME), [CLAN_UNITS, last, OTHER_UNITS, last_guest]);
    for address in [CLAN_UNITS, last, OTHER_UNITS, last_guest] {
        assert_eq!(machine.bus.read8(address + 0xf8), 0);
    }
    const OTHER_BUFFER: u32 = 0x0201_2000;
    for address in [OTHER_BUFFER + CLAN_UNITS - GAME, OTHER_BUFFER + OTHER_UNITS - GAME] {
        machine.bus.write8(address + 4, 1);
        machine.bus.write16(address + 0x28, 1);
    }
    assert_eq!(scan(&mut machine, OTHER_BUFFER), [
        OTHER_BUFFER + CLAN_UNITS - GAME, OTHER_BUFFER + OTHER_UNITS - GAME,
    ]);

    // The battle script flags a chosen unit, then consumes the first flagged
    // record in roster order. Guest pointers cannot become clan selections.
    for (chosen, target) in [
        (CLAN_UNITS, CLAN_UNITS), (last, last), (OTHER_UNITS, last_guest),
    ] {
        machine.bus.write16(target + 0x28, 1);
        run_prefix(&mut machine, 0x0812_61c0, 0x0812_626c, &[(8, chosen)]);
        let expected = if chosen == OTHER_UNITS { 1 } else { 0x401 };
        assert_eq!(machine.bus.read16(target + 0x28), expected);
    }
    for (chosen, target) in [(0, CLAN_UNITS), (NEXT_CLAN_CAPACITY - 1, last)] {
        run_prefix(&mut machine, 0x0812_7eb4, 0x0812_7f00, &[]);
        assert_eq!(machine.cpu.regs[3], chosen);
        assert_eq!(machine.cpu.regs[4], target);
        machine.bus.write16(target + 0x28, 1);
    }
    run_prefix(&mut machine, 0x0812_7eb4, 0x0812_7f04, &[]);
    assert_eq!(machine.cpu.regs[3], NEXT_CLAN_CAPACITY);

    machine.bus.write16(last + 0x28, 0x481);
    machine.bus.write16(OTHER_UNITS + 0x28, 0x481);
    run_prefix(&mut machine, 0x0812_7a84, 0x0812_7ac2, &[]);
    assert_eq!(machine.bus.read16(last + 0x28), 1);
    assert_eq!(machine.bus.read16(OTHER_UNITS + 0x28), 0x481);
    assert_eq!(read(&mut machine, BAG, 0x624), inventory);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_deployment_selector_builds_fifty_entries() {
    use clan_save_assets::NEXT_CLAN_CAPACITY;
    use gba_core::rom_data::clan_fifty_save::prepare_cartridge;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_pack(&rom, clan_roster_assets::build_fifty_save);
    let mut machine = Machine::new(rom);
    prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    boot(&mut machine);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    let template = read(&mut machine, CLAN_UNITS, SLOT_STRIDE);
    let inventory = read(&mut machine, BAG, 0x624);
    for slot in 0..NEXT_CLAN_CAPACITY {
        let address = ROSTER + slot * SLOT_STRIDE;
        put(&mut machine, address, &template);
        machine.bus.write8(address + 4, 1);
        machine.bus.write16(address + 0x28, 0);
    }

    const HEAP: u32 = 0x0202_4000;
    call(&mut machine, 0x0800_712c, [HEAP, 0x10000, 0], 350_000);
    machine.bus.write32(0x0200_f434, HEAP);
    for mode in [0, 0x80] {
        machine.bus.write8(0x0200_20e4, mode);
        // Stop before opening the battle widgets, which require a live scene.
        run_prefix(
            &mut machine, 0x080b_b988, 0x080b_bc62,
            &[(0, 0), (1, ROSTER), (2, NEXT_CLAN_CAPACITY)],
        );
        let context = machine.cpu.regs[7];
        assert!((HEAP..HEAP + 0x10000 - 0x3a4).contains(&context));
        let size = call(&mut machine, 0x0800_71e0, [HEAP, context, 0], 8_000);
        assert_eq!(size, 0x3a4);
        let list = machine.bus.read32(context + 12);
        assert_eq!(list, context + 0x2ac);
        assert_eq!(machine.bus.read8(context + 0x260), NEXT_CLAN_CAPACITY as u8);
        assert_eq!(machine.bus.read32(context + 0x9c), 0);
        let mut order: Vec<_> = (0..NEXT_CLAN_CAPACITY)
            .map(|index| machine.bus.read32(list + index * 4))
            .collect();
        order.sort_unstable();
        let stock = (0..CLAN_SLOTS).map(|slot| CLAN_UNITS + slot * SLOT_STRIDE);
        let overflow = (CLAN_SLOTS..NEXT_CLAN_CAPACITY).map(|slot| ROSTER + slot * SLOT_STRIDE);
        assert_eq!(order, stock.chain(overflow).collect::<Vec<_>>());
        assert_eq!(machine.bus.read32(list + NEXT_CLAN_CAPACITY * 4), 0);
        call(&mut machine, 0x0802_39c4, [context, 0, 0], 8_000);
    }
    assert_eq!(read(&mut machine, BAG, 0x624), inventory);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_battle_exit_checks_the_fiftieth_member() {
    use clan_save_assets::NEXT_CLAN_CAPACITY;
    use gba_core::rom_data::clan_fifty_save::prepare_cartridge;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_pack(&rom, clan_roster_assets::build_fifty_save);
    let mut machine = Machine::new(rom);
    prepare_cartridge(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    boot(&mut machine);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    const REMOVE: u32 = 0x0812_93f0;
    const SURVIVORS: u32 = 0x0802_f020;
    const RESULTS: u32 = 0x0200_3c3c;
    const RESULT_FLAGS: u32 = 0x0200_3c24;
    let last = ROSTER + (NEXT_CLAN_CAPACITY - 1) * SLOT_STRIDE;
    let inventory = read(&mut machine, BAG, 0x624);
    let mut unit = read(&mut machine, CLAN_UNITS, SLOT_STRIDE);
    unit[4] = 1;
    unit[0x28..0x34].fill(0);
    unit[0x28] = 0x40;
    unit[0x104] = 10;
    put(&mut machine, last, &unit);
    // Both the last entry and the guard after it match slot 50. Only the
    // last entry belongs to the result list.
    let mut results = vec![0x1b, 0, 0, 0].repeat(25);
    results[23 * 4] = 0x1a;
    results[24 * 4] = 0x1a;
    put(&mut machine, RESULTS, &results);
    assert_eq!(call(&mut machine, SURVIVORS, [0; 3], 350_000), 1);
    machine.bus.write16(last + 0x28, 0x140);
    assert_eq!(call(&mut machine, SURVIVORS, [0; 3], 350_000), 0);

    put(&mut machine, last - SLOT_STRIDE, &unit);
    put(&mut machine, OTHER_UNITS, &unit);
    machine.bus.write16(OTHER_UNITS + 0x28, 0x140);
    let guest = read(&mut machine, OTHER_UNITS, SLOT_STRIDE);
    machine.bus.write32(RESULT_FLAGS, 0x80);
    call(&mut machine, REMOVE, [0; 3], 350_000);
    assert_eq!(read(&mut machine, last, SLOT_STRIDE), vec![0; SLOT_STRIDE as usize]);
    assert_eq!(read(&mut machine, last - SLOT_STRIDE, SLOT_STRIDE), unit);
    assert_eq!(read(&mut machine, OTHER_UNITS, SLOT_STRIDE), guest);
    assert_eq!(machine.bus.read32(RESULT_FLAGS), 0x88);
    assert_eq!(read(&mut machine, RESULTS, results.len() as u32), results);
    assert_eq!(read(&mut machine, BAG, 0x624), inventory);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_fifty_member_save_restores_paged_bindings() {
    use gba_core::rom_data::metadata14::{Catalog, PagedCharacter, PagedCharacters};

    const FIXED_SLOT: u8 = 95;
    const TEMPORARY_SLOT: u8 = 96;
    const REMAPPED_SLOT: u8 = 97;
    const STAGING: u32 = 0x0200_3cb0;
    const PAGED_WORKSPACE: u32 = 0x0241_8000;
    const PAGED_WORKSPACE_BYTES: u32 = 0x3494;
    const LOGICAL_ID: u16 = 10093;
    const OTHER_ID: u16 = 500;
    const UNBOUND_SLOT: u8 = 98;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let mut paging = None;
    let mut make_pack = |fixed| {
        fifty_pack(&rom, |hash, extension| {
            let source = &Catalog::from_rom(&rom)?.decoded.records[0];
            let mut segments = clan_roster_assets::build_fifty_party(hash, extension)?;
            let definitions = [u16::from(FIXED_SLOT), LOGICAL_ID, OTHER_ID].into_iter()
                .chain(1000..=1158)
                .map(|id| (id, PagedCharacter { row: source.source_bytes(), story_name: u16::from(source.byte00) }))
                .collect();
            let pinned = [(fixed, u16::from(FIXED_SLOT))].into_iter().collect();
            let table = PagedCharacters::build(hash, &definitions, &pinned, extension, &mut segments)?;
            let pointer = add_giza_followup(&rom, TEMPORARY_SLOT, extension, &mut segments)?;
            table.build_encounter_dispatch(&[(pointer, LOGICAL_ID)].into_iter().collect(), extension, &mut segments)?;
            paging = Some(table);
            Ok(segments)
        })
    };
    let incompatible = make_pack(FIXED_SLOT + 2);
    let pack = make_pack(FIXED_SLOT);
    let start = |pack: Arc<AssetPack>, save: Option<&[u8]>| {
        let mut machine = Machine::new(rom.clone());
        gba_core::rom_data::clan_fifty_save::prepare_cartridge(&mut machine.bus).unwrap();
        machine.bus.set_asset_pack(Some(pack)).unwrap();
        if let Some(save) = save {
            machine.bus.load_cartridge_save(save).unwrap();
        }
        boot(&mut machine);
        call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
        machine.bus.write16(0x0400_0208, 1);
        machine
    };
    let mut machine = start(pack.clone(), None);
    let paging = paging.unwrap();
    paging.bind_released(&mut machine.bus, TEMPORARY_SLOT, LOGICAL_ID).unwrap();
    let starter = read(&mut machine, CLAN_UNITS, SLOT_STRIDE);
    for (unit, kind) in [(CLAN_UNITS, 0), (clan_save_assets::OVERFLOW, 1), (OTHER_UNITS, 2)] {
        let before = read(&mut machine, unit, SLOT_STRIDE);
        put(&mut machine, unit, &starter);
        machine.bus.write8(unit + 4, UNBOUND_SLOT);
        let committed = machine.bus.save_data().unwrap().to_vec();
        assert_eq!(call(&mut machine, WRITE_SAVE, [kind, GAME, 0], 20_000_000), 0);
        assert_eq!(machine.bus.save_data().unwrap(), committed);
        put(&mut machine, unit, &before);
    }

    let extra = clan_save_assets::OVERFLOW;
    put(&mut machine, extra, &starter);
    machine.bus.write8(extra + 4, FIXED_SLOT);
    // A normal save omits guests, so this temporary unit does not block it.
    put(&mut machine, OTHER_UNITS, &starter);
    machine.bus.write8(OTHER_UNITS + 4, TEMPORARY_SLOT);
    assert_eq!(call(&mut machine, WRITE_SAVE, [0, GAME, 0], 20_000_000), 1);
    let mut restored = start(pack.clone(), machine.bus.save_data());
    assert_eq!(call(&mut restored, LOAD_SAVE, [0, GAME, 0], 20_000_000), 1);
    assert_eq!(restored.bus.read8(extra + 4), FIXED_SLOT);

    let mut missing = start(incompatible.clone(), machine.bus.save_data());
    assert_eq!(call(&mut missing, LOAD_SAVE, [0, GAME, 0], 20_000_000), 0);
    assert_eq!(missing.bus.read8(extra + 4), 0);

    // Both the overflow roster and suspend guest contain the temporary ID.
    let clan_unit = CLAN_UNITS + 2 * SLOT_STRIDE;
    put(&mut machine, clan_unit, &starter);
    machine.bus.write8(clan_unit + 4, TEMPORARY_SLOT);
    machine.bus.write8(extra + 4, TEMPORARY_SLOT);
    assert_eq!(call(&mut machine, WRITE_SAVE, [2, GAME, 0], 20_000_000), 1);
    let saved = machine.bus.save_data().unwrap().to_vec();
    let mut fresh = start(pack.clone(), Some(&saved));
    assert_eq!(paging.binding(&mut fresh.bus, TEMPORARY_SLOT), None);
    assert_eq!(call(&mut fresh, LOAD_SAVE, [2, GAME, 0], 20_000_000), 1);
    assert_eq!(paging.binding(&mut fresh.bus, TEMPORARY_SLOT), Some(LOGICAL_ID));
    assert_eq!(fresh.bus.read8(extra + 4), TEMPORARY_SLOT);
    assert_eq!(fresh.bus.read8(OTHER_UNITS + 4), TEMPORARY_SLOT);

    let mut wrong_profile = start(incompatible, Some(&saved));
    assert_eq!(call(&mut wrong_profile, LOAD_SAVE, [2, GAME, 0], 20_000_000), 0);
    assert_eq!(paging.binding(&mut wrong_profile.bus, TEMPORARY_SLOT), None);

    let mut conflicting = start(pack.clone(), Some(&saved));
    paging.bind_released(&mut conflicting.bus, TEMPORARY_SLOT, OTHER_ID).unwrap();
    put(&mut conflicting, clan_unit, &starter);
    conflicting.bus.write8(clan_unit + 4, TEMPORARY_SLOT);
    let live_unit = read(&mut conflicting, clan_unit, SLOT_STRIDE);
    // Stage the suspended save while the old identity remains in the live clan.
    assert_eq!(call(&mut conflicting, LOAD_SAVE, [2, STAGING, 0], 20_000_000), 1);
    let loaded = clan_save_assets::FIFTY_LOADED;
    assert_eq!(conflicting.bus.read8(STAGING + clan_unit - GAME + 4), REMAPPED_SLOT);
    assert_eq!(conflicting.bus.read8(STAGING + OTHER_UNITS - GAME + 4), REMAPPED_SLOT);
    assert_eq!(conflicting.bus.read8(loaded + 4), REMAPPED_SLOT);
    assert_eq!(read(&mut conflicting, clan_unit, SLOT_STRIDE), live_unit);
    assert_eq!(paging.binding(&mut conflicting.bus, TEMPORARY_SLOT), Some(OTHER_ID));
    assert_eq!(paging.binding(&mut conflicting.bus, REMAPPED_SLOT), Some(LOGICAL_ID));
    assert_eq!(conflicting.bus.save_data().unwrap(), saved);

    assert_eq!(call(&mut conflicting, LOAD_SAVE, [2, GAME, 0], 20_000_000), 1);
    for unit in [clan_unit, extra, OTHER_UNITS] {
        assert_eq!(conflicting.bus.read8(unit + 4), REMAPPED_SLOT);
        assert_eq!(conflicting.bus.read32(unit), fresh.bus.read32(unit));
    }
    assert_eq!(conflicting.bus.save_data().unwrap(), saved);
    assert_eq!(call(&mut conflicting, WRITE_SAVE, [0, GAME, 0], 20_000_000), 1);
    let mut resaved = start(pack.clone(), conflicting.bus.save_data());
    assert_eq!(call(&mut resaved, LOAD_SAVE, [0, GAME, 0], 20_000_000), 1);
    assert_eq!(resaved.bus.read8(clan_unit + 4), REMAPPED_SLOT);
    assert_eq!(resaved.bus.read8(extra + 4), REMAPPED_SLOT);
    assert_eq!(paging.binding(&mut resaved.bus, REMAPPED_SLOT), Some(LOGICAL_ID));

    // Two identities require remapping, but a full table leaves just one
    // usable slot. A failure after the first assignment must roll it back.
    let second = clan_unit + SLOT_STRIDE;
    paging.bind_released(&mut machine.bus, UNBOUND_SLOT, OTHER_ID).unwrap();
    put(&mut machine, second, &starter);
    machine.bus.write8(second + 4, UNBOUND_SLOT);
    assert_eq!(call(&mut machine, WRITE_SAVE, [2, GAME, 0], 20_000_000), 1);
    let crowded_save = machine.bus.save_data().unwrap().to_vec();
    let mut crowded = start(pack.clone(), Some(&crowded_save));
    let blocked = (FIXED_SLOT + 1..=gba_core::rom_data::metadata14::LAST_AUTHORED_ID)
        .filter(|&slot| slot != REMAPPED_SLOT);
    for (slot, id) in blocked.zip(1000..) {
        paging.bind_released(&mut crowded.bus, slot, id).unwrap();
    }
    let workspace = read(&mut crowded, PAGED_WORKSPACE, PAGED_WORKSPACE_BYTES);
    assert_eq!(call(&mut crowded, LOAD_SAVE, [2, STAGING, 0], 20_000_000), 0);
    assert_eq!(read(&mut crowded, PAGED_WORKSPACE, PAGED_WORKSPACE_BYTES), workspace);
    assert_eq!(crowded.bus.save_data().unwrap(), crowded_save);

    // The pre-mission copy still holds the identity after the live records are gone.
    const RETRY_CONTEXT: u32 = 0x0202_8000;
    let mut retry = start(pack, None);
    paging.bind_released(&mut retry.bus, TEMPORARY_SLOT, LOGICAL_ID).unwrap();
    for unit in [extra, OTHER_UNITS] {
        put(&mut retry, unit, &starter);
        retry.bus.write8(unit + 4, TEMPORARY_SLOT);
    }
    retry.bus.write32(0x0200_f450, RETRY_CONTEXT);
    run_prefix(&mut retry, 0x0806_712c, 0x0806_7144, &[]);
    put(&mut retry, extra, &[0; SLOT_STRIDE as usize]);
    clear_paged_guest(&mut retry, OTHER_UNITS);
    assert!(paging.bind_released(&mut retry.bus, TEMPORARY_SLOT, OTHER_ID)
        .unwrap_err().contains("live record"));
    run_prefix_for(&mut retry, 0x0806_6d32, 0x0806_6d36, &[(0, 1), (1, RETRY_CONTEXT + 0x88c)], 20_000_000);
    assert_eq!(retry.cpu.regs[0], 1);
    run_prefix(&mut retry, 0x0806_6d3e, 0x0806_6d54, &[(4, GAME), (6, RETRY_CONTEXT)]);
    assert_eq!(retry.bus.read8(extra + 4), TEMPORARY_SLOT);
    assert_eq!(paging.binding(&mut retry.bus, TEMPORARY_SLOT), Some(LOGICAL_ID));

    // Replacing that copy with an empty roster retires its last reference.
    put(&mut retry, extra, &[0; SLOT_STRIDE as usize]);
    run_prefix(&mut retry, 0x0806_712c, 0x0806_7144, &[]);
    paging.bind_released(&mut retry.bus, TEMPORARY_SLOT, OTHER_ID).unwrap();
    assert_eq!(paging.binding(&mut retry.bus, TEMPORARY_SLOT), Some(OTHER_ID));
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_fifty_member_saves_keep_every_copy_of_the_clan() {
    use gba_core::rom_data::clan_fifty_save::{CARTRIDGE_BYTES, ROSTER_BYTES};
    use gba_core::rom_data::clan_save_assets::{FIFTY_LOADED, FIFTY_RETRY, NEXT_CLAN_CAPACITY, OVERFLOW};
    const STAGING: u32 = 0x0200_3cb0;
    const RETRY_CONTEXT: u32 = 0x0202_8000;
    const EXTRA: u32 = ROSTER_BYTES as u32;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = fifty_release_pack(&rom);
    let start = |save: Option<&[u8]>| {
        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
        if let Some(save) = save {
            machine.bus.load_cartridge_save(save).unwrap();
        }
        boot(&mut machine);
        machine.bus.write8(LOCALE, 0);
        call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
        machine.bus.write16(0x0400_0208, 1);
        machine
    };
    let mut machine = start(None);
    for entry in [0x0806_712c, 0x0806_6d10, 0x0813_dd74, WRITE_SAVE, LOAD_SAVE] {
        assert!(machine.bus.code_changed(entry), "{entry:08x}");
    }
    let starter = read(&mut machine, CLAN_UNITS, SLOT_STRIDE);
    let guard = OVERFLOW + EXTRA;
    put(&mut machine, guard, &[0x6d; 64]);
    let fill = |machine: &mut Machine, level: u8| {
        for slot in CLAN_SLOTS..NEXT_CLAN_CAPACITY {
            let unit = ROSTER + slot * SLOT_STRIDE;
            put(machine, unit, &starter);
            machine.bus.write8(unit + 4, 1);
            machine.bus.write8(unit + 9, level + (slot - CLAN_SLOTS) as u8);
            machine.bus.write16(unit + 0x40, slot as u16 * 7);
        }
        // An empty place among the additional ones stays empty.
        put(machine, ROSTER + 30 * SLOT_STRIDE, &[0; SLOT_STRIDE as usize]);
    };
    let levels = |machine: &mut Machine, at: u32| -> Vec<u8> {
        (0..NEXT_CLAN_CAPACITY - CLAN_SLOTS).map(|i| machine.bus.read8(at + i * SLOT_STRIDE + 9)).collect()
    };
    let expected = |level: u8| -> Vec<u8> {
        (0..26).map(|i| if i == 6 { 0 } else { level + i }).collect()
    };

    let mut rosters = Vec::new();
    for kind in 0..3 {
        fill(&mut machine, 10 + kind as u8 * 10);
        assert_eq!(call(&mut machine, WRITE_SAVE, [kind, GAME, 0], 20_000_000), 1, "save {kind}");
        rosters.push(read(&mut machine, OVERFLOW, EXTRA));
        assert_eq!(read(&mut machine, guard, 64), [0x6d; 64]);
    }
    let saved = machine.bus.save_data().unwrap().to_vec();
    assert_eq!(saved.len(), CARTRIDGE_BYTES);
    assert!(clan_save_assets::validate_flash_layout(&saved[..0x10000], true).is_err());

    // A fresh session, and a load to the staging buffer leaves the live clan alone.
    let saved = if let Some(directory) = std::env::var_os("FFTA_VALIDATION_WORK") {
        let path = std::path::PathBuf::from(directory).join("clan-fifty-roundtrip.sav");
        fs::write(&path, &saved).unwrap();
        drop(machine);
        let reopened = fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(reopened, saved);
        println!("Reopened a {}-byte cartridge save from disk", reopened.len());
        reopened
    } else {
        saved
    };
    let mut restored = start(Some(&saved));
    for kind in 0..3 {
        assert_eq!(call(&mut restored, LOAD_SAVE, [kind, GAME, 0], 20_000_000), 1, "load {kind}");
        assert_eq!(read(&mut restored, OVERFLOW, EXTRA), rosters[kind as usize], "load {kind}");
    }
    assert_eq!(call(&mut restored, LOAD_SAVE, [0, STAGING, 0], 20_000_000), 1);
    assert_eq!(levels(&mut restored, OVERFLOW), expected(30));
    assert_eq!(levels(&mut restored, FIFTY_LOADED), expected(10));

    // The menu then makes the staged copy live, with either register layout.
    for (site, stop, registers) in [
        (0x0813_eb48, 0x0813_eb52, &[(6, STAGING), (4, GAME)][..]),
        (0x0813_ebe8, 0x0813_ebf2, &[(8, STAGING), (4, GAME)][..]),
    ] {
        put(&mut restored, OVERFLOW, &vec![0; ROSTER_BYTES]);
        run_prefix(&mut restored, site, stop, registers);
        assert_eq!(read(&mut restored, OVERFLOW, EXTRA), rosters[0]);
        assert_eq!(read(&mut restored, GAME + 0x80, 0x1000), read(&mut restored, STAGING + 0x80, 0x1000));
    }

    // Before a mission the game keeps a copy, and trying again saves that one.
    restored.bus.write32(0x0200_f450, RETRY_CONTEXT);
    restored.cpu.regs[14] = 0x0800_0301;
    run_prefix(&mut restored, 0x0806_712c, 0x0806_7144, &[]);
    assert_eq!(read(&mut restored, FIFTY_RETRY, EXTRA), rosters[0]);
    fill(&mut restored, 60);
    let copy = RETRY_CONTEXT + 0x88c;
    run_prefix_for(&mut restored, 0x0806_6d32, 0x0806_6d36, &[(0, 1), (1, copy)], 20_000_000);
    assert_eq!(restored.cpu.regs[0], 1);
    assert_eq!(levels(&mut restored, OVERFLOW), expected(60));
    run_prefix(&mut restored, 0x0806_6d3e, 0x0806_6d54, &[(4, GAME), (6, RETRY_CONTEXT)]);
    assert_eq!(restored.cpu.regs[1], 0xca);
    assert_eq!(levels(&mut restored, OVERFLOW), expected(10));
    assert_eq!(call(&mut restored, LOAD_SAVE, [1, GAME, 0], 20_000_000), 1);
    assert_eq!(levels(&mut restored, OVERFLOW), expected(10));

    // The other tool loads a file, changes it and writes it back while the live clan differs.
    fill(&mut restored, 60);
    assert_eq!(call(&mut restored, LOAD_SAVE, [2, STAGING, 0], 20_000_000), 1);
    run_prefix_for(&mut restored, 0x0813_0074, 0x0813_0078, &[(0, 2), (1, STAGING)], 20_000_000);
    assert_eq!(restored.cpu.regs[0], 1);
    assert_eq!(levels(&mut restored, OVERFLOW), expected(60));
    assert_eq!(call(&mut restored, LOAD_SAVE, [2, GAME, 0], 20_000_000), 1);
    assert_eq!(levels(&mut restored, OVERFLOW), expected(30));

    // Changing only an additional member is a new save too.
    let unit = ROSTER + 49 * SLOT_STRIDE;
    restored.bus.write8(unit + 9, 77);
    assert_eq!(call(&mut restored, WRITE_SAVE, [2, GAME, 0], 20_000_000), 1);
    assert_eq!(call(&mut restored, LOAD_SAVE, [2, GAME, 0], 20_000_000), 1);
    assert_eq!(restored.bus.read8(unit + 9), 77);

    // Refuse a save whose normal part belongs to other additional records.
    let mut mixed = saved.clone();
    let newer = restored.bus.save_data().unwrap()[0x10000..].to_vec();
    mixed[0x10000..].copy_from_slice(&newer);
    // Slot 2 was written twice since `saved`, so its records are gone from both copies.
    let mut wrong = start(Some(&mixed));
    fill(&mut wrong, 60);
    assert_eq!(call(&mut wrong, LOAD_SAVE, [2, GAME, 0], 20_000_000), 0);
    assert_eq!(levels(&mut wrong, OVERFLOW), expected(60));
    assert_eq!(call(&mut wrong, LOAD_SAVE, [0, GAME, 0], 20_000_000), 1);
    assert_eq!(levels(&mut wrong, OVERFLOW), expected(10));

    // A failing Flash chip leaves the last complete save.
    let before = restored.bus.save_data().unwrap().to_vec();
    fill(&mut restored, 40);
    machine_write_fails(&mut restored);
    assert_eq!(restored.bus.save_data().unwrap(), before);
    println!("50-member saves kept live, staged and pre-mission clans apart in all three slots");
}

#[test]
#[ignore = "requires the private exact EUR ROM and matching extracted dataset"]
fn european_owned_fifty_member_save_lifecycle() {
    use crate::{
        game_saves::GameSaves,
        mods,
        save_mod_owners::Active,
        save_state::{Slots, PREVIEW_H, PREVIEW_W},
    };
    use gba_core::rom_data::clan_fifty_save::CARTRIDGE_BYTES;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset_path = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
    let dataset = crate::assets::Dataset::open(Path::new(&dataset_path)).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let manifest = |id, api| {
        format!("id = {id:?}\nname = {id:?}\nversion = \"1\"\ndescription = \"Save test\"\napi = {api}\n")
    };
    let fixed: serde_json::Map<String, serde_json::Value> = (95..=189).map(|id| {
        let (key, name) = if id == 95 { ("aster".into(), "Aster".into()) } else { (format!("fixed-{id}"), format!("Fixed {id}")) };
        (format!("{id:04}"), serde_json::json!({"key": key, "template": 2, "name": name}))
    }).collect();
    let fixed_file = serde_json::json!({"schema": "ffta-new-characters-1", "characters": fixed}).to_string();
    let logical: serde_json::Map<String, serde_json::Value> = (190..=254).map(|id| {
        let (key, name) = if id == 244 { ("briar".into(), "Briar".into()) } else { (format!("linked-{id}"), format!("Linked {id}")) };
        (format!("{id:04}"), serde_json::json!({"key": key, "template": 3, "name": name}))
    }).collect();
    let logical_file = serde_json::json!({"schema": "ffta-new-characters-1", "characters": logical}).to_string();
    for (folder, description, characters) in [
        ("clan", manifest("clan", 8) + "clan_capacity = 50\n", None),
        ("aster", manifest("aster", 11), Some(fixed_file.as_str())),
        ("briar", manifest("briar", 15), Some(logical_file.as_str())),
    ] {
        let path = temp.path().join(folder);
        fs::create_dir_all(path.join("data")).unwrap();
        fs::write(path.join("mod.toml"), description).unwrap();
        if let Some(characters) = characters {
            fs::write(path.join("data/new_characters.json"), characters).unwrap();
        }
    }
    let compile = |order: &[&str]| {
        let paths: Vec<_> = order.iter().map(|name| temp.path().join(name)).collect();
        let compiled = mods::compile(&dataset, mods::resolve(&paths).unwrap()).unwrap();
        Arc::new(AssetPack::decode(&compiled.pack).unwrap())
    };
    let refer_to_briar = |owner: &str| {
        use gba_core::rom_data::event_assets;
        let recruits = serde_json::json!({
            "schema": "ffta-recruits-1",
            "lists": {"quin": {"01": {"character": format!("{owner}:briar"), "chance": 100}}}
        });
        fs::write(temp.path().join("briar/data/recruits.json"), recruits.to_string()).unwrap();
        let mut commands: Vec<_> = (190..=254).filter(|&id| id != 244).map(|id| serde_json::json!({
            "do": "say", "text": 0, "unit": format!("{owner}:linked-{id}"), "place": "top_left"
        })).collect();
        commands.push(serde_json::json!({"do": "end"}));
        let event = serde_json::json!({
            "schema": event_assets::SCHEMA,
            "event": {"commands": commands}
        });
        let path = temp.path().join("briar").join(event_assets::file_name(1));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, event.to_string()).unwrap();
    };
    refer_to_briar("briar");
    let pack = compile(&["clan", "aster", "briar"]);
    let reordered = compile(&["briar", "aster", "clan"]);
    let missing = compile(&["clan", "aster"]);
    assert_eq!(pack.character_owners(), reordered.character_owners());
    let owners = pack.character_owners().unwrap();
    assert!(owners.keys().copied().eq(95..=254));
    assert_eq!(owners[&254].key, "briar");
    fs::write(temp.path().join("briar/mod.toml"), manifest("wrong-owner", 15)).unwrap();
    refer_to_briar("wrong-owner");
    let wrong = compile(&["aster", "briar", "clan"]);

    let new_machine = |pack: &Arc<AssetPack>| {
        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
        machine
    };
    let mut machine = new_machine(&pack);
    let original = temp.path().join("story.sav");
    let path = mods::routed_save_path(&original, "", 50, true, false);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut saves = GameSaves::new(&path);
    let backups = saves.prepare_backups(&path).unwrap();
    let (bytes, session) = backups.start_game(true, Some(CARTRIDGE_BYTES), Active::from_pack(Some(&pack))).unwrap();
    assert!(bytes.is_none());
    let mut session = session.unwrap();
    boot(&mut machine);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    // Install controlled recruits using the original constructor and an ordinary
    // clan record layout. The second recruit occupies the last expanded slot.
    let first = CLAN_UNITS + 6 * SLOT_STRIDE;
    let last = ROSTER + 49 * SLOT_STRIDE;
    for (id, unit, entry) in [(95, first, 107), (254, last, 266)] {
        let mut descriptor = [0; 48];
        descriptor[0] = id;
        put(&mut machine, DESC, &descriptor);
        run_prefix_for(&mut machine, 0x080d_6422, 0x080d_6426, &[(0, unit), (1, DESC), (2, 17)], 750_000);
        assert_eq!(machine.bus.read8(unit + 4), id);
        let name = call(&mut machine, 0x0801_6648, [entry, 0, 0], 750_000);
        assert_eq!(machine.bus.read32(unit), name, "constructed name for slot {id}");
        assert_eq!(call(&mut machine, 0x080c_db54, [unit, 0, 0], 750_000), entry);
        assert_eq!(call(&mut machine, 0x080c_dba4, [unit, 0, 0], 750_000), entry | 0x8000);
    }
    let last_name = machine.bus.read32(last);
    for locale in [1, 0] {
        call(&mut machine, 0x080c_d820, [locale, 0, 0], 1_000_000);
        machine.bus.write8(LOCALE, locale as u8);
        assert_eq!(machine.bus.read32(last), last_name);
    }
    let check_clan = |machine: &mut Machine| {
        assert_eq!(call(machine, LOAD_SAVE, [0, GAME, 0], 20_000_000), 1);
        machine.bus.write8(LOCALE, 0);
        for (unit, id, entry) in [(first, 95, 107), (last, 254, 266)] {
            let name = call(machine, 0x0801_6648, [entry, 0, 0], 750_000);
            assert!(name >= 0x0900_0000);
            assert_eq!(machine.bus.read8(unit + 4), id);
            assert_eq!(machine.bus.read32(unit), name);
        }
    };
    machine.bus.write16(0x0400_0208, 1);
    assert_eq!(call(&mut machine, WRITE_SAVE, [0, GAME, 0], 20_000_000), 1);
    let saved = machine.bus.save_data().unwrap().to_vec();
    session.write(&saved).unwrap();
    let mut states = Slots::new(&path, &rom);
    states.save(&machine, 1, &vec![[0; 4]; PREVIEW_W * PREVIEW_H], false).unwrap();
    drop(session);

    for (blocked, error) in [(&missing, "is missing"), (&wrong, "active pack assigns")] {
        let active = Active::from_pack(Some(blocked));
        let failure = backups.start_game(true, Some(CARTRIDGE_BYTES), active).err().unwrap();
        assert!(failure.contains(error), "{failure}");
        assert_eq!(fs::read(&path).unwrap(), saved);
        assert!(states.load(&mut new_machine(blocked), 1).is_err());
    }
    let active = Active::from_pack(Some(&reordered));
    let (bytes, session) = backups.start_game(true, Some(CARTRIDGE_BYTES), active).unwrap();
    let mut session = session.unwrap();
    let mut reopened = new_machine(&reordered);
    states.load(&mut reopened, 1).unwrap();
    assert_eq!(reopened.bus.read8(last + 4), 254);
    let mut reopened = new_machine(&reordered);
    let clean_boot = reopened.save_state().unwrap();
    reopened.bus.load_cartridge_save(&bytes.unwrap()).unwrap();
    boot(&mut reopened);
    check_clan(&mut reopened);

    saves.copy_current_owned(&reopened, 2, false, &session).unwrap();
    saves.switch_owned(&mut reopened, &clean_boot, 2, &mut session).unwrap();
    boot(&mut reopened);
    check_clan(&mut reopened);
    saves.switch_owned(&mut reopened, &clean_boot, 1, &mut session).unwrap();
    boot(&mut reopened);
    check_clan(&mut reopened);
    session.restart(&mut reopened, &clean_boot).unwrap();
    boot(&mut reopened);
    check_clan(&mut reopened);

    let generation = backups.choices(CARTRIDGE_BYTES)[0].generation.unwrap();
    let previous_level = reopened.bus.read8(last + 9);
    reopened.bus.write8(last + 9, previous_level + 1);
    reopened.bus.write16(0x0400_0208, 1);
    assert_eq!(call(&mut reopened, WRITE_SAVE, [0, GAME, 0], 20_000_000), 1);
    let changed = reopened.bus.save_data().unwrap();
    assert_ne!(changed, saved);
    session.write(changed).unwrap();
    assert_eq!(fs::read(&path).unwrap(), changed);
    assert_eq!(fs::read(saves.path(2).unwrap()).unwrap(), saved);

    session.restore(&backups, generation, &mut reopened, &clean_boot).unwrap();
    boot(&mut reopened);
    check_clan(&mut reopened);
    assert_eq!(reopened.bus.read8(last + 9), previous_level);
    assert_eq!(fs::read(&path).unwrap(), saved);
    assert!(!original.exists());
}

/// Writes slot 0 with the Flash writer replaced by a failed one after it touched the chip.
fn machine_write_fails(machine: &mut Machine) {
    machine.cpu.regs[..3].copy_from_slice(&[0, GAME, 0]);
    machine.cpu.regs[13] = 0x0300_7c00;
    machine.cpu.regs[14] = 0x0800_0301;
    machine.cpu.regs[15] = WRITE_SAVE;
    machine.cpu.cpsr = 0xbf;
    let mut failed = false;
    for _ in 0..20_000_000 {
        machine.bus.frame_ready = false;
        machine.step();
        if machine.cpu.regs[15] == 0x0813_f3b0 {
            machine.bus.flash.as_mut().unwrap().data[..0x4000].fill(0);
            machine.cpu.regs[0] = 0;
            machine.cpu.regs[15] = machine.cpu.regs[14] & !1;
            failed = true;
        }
        if machine.cpu.regs[15] == 0x0800_0300 {
            assert!(failed);
            assert_eq!(machine.cpu.regs[0], 0);
            return;
        }
    }
    panic!("the failed save stopped at {:08x}", machine.cpu.regs[15]);
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_fifty_member_game_reads_original_and_twenty_seven_member_saves() {
    use gba_core::rom_data::clan_fifty_save::{CARTRIDGE_BYTES, ROSTER_BYTES};
    use gba_core::rom_data::clan_save_assets::OVERFLOW;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let fifty = fifty_release_pack(&rom);
    let begin = |machine: &mut Machine| {
        boot(machine);
        machine.bus.write8(LOCALE, 0);
        call(machine, 0x0800_97f0, [0; 3], 750_000);
        machine.bus.write16(0x0400_0208, 1);
    };
    for extra in [0u32, 3] {
        let mut old = Machine::new(rom.clone());
        if extra > 0 {
            old.bus.set_asset_pack(Some(build_clan_pack(&rom, true))).unwrap();
        }
        begin(&mut old);
        let starter = read(&mut old, CLAN_UNITS, SLOT_STRIDE);
        for i in 0..extra {
            put(&mut old, OVERFLOW + i * SLOT_STRIDE, &starter);
            old.bus.write8(OVERFLOW + i * SLOT_STRIDE + 9, 41 + i as u8);
        }
        for kind in 0..3 {
            assert_eq!(call(&mut old, WRITE_SAVE, [kind, GAME, 0], 20_000_000), 1);
        }
        let wanted = read(&mut old, OVERFLOW, extra * SLOT_STRIDE);
        let legacy = old.bus.save_data().unwrap().to_vec();
        assert_eq!(legacy.len(), 0x10000);

        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(Some(fifty.clone())).unwrap();
        machine.bus.load_cartridge_save(&legacy).unwrap();
        begin(&mut machine);
        for kind in 0..3 {
            put(&mut machine, OVERFLOW, &vec![0x55; ROSTER_BYTES]);
            assert_eq!(call(&mut machine, LOAD_SAVE, [kind, GAME, 0], 20_000_000), 1, "{extra} extra, slot {kind}");
            assert_eq!(read(&mut machine, CLAN_UNITS, SLOT_STRIDE), starter);
            let now = read(&mut machine, OVERFLOW, ROSTER_BYTES as u32);
            assert_eq!(now[..wanted.len()], wanted);
            assert!(now[wanted.len()..].iter().all(|&b| b == 0));
        }
        // Reading imports nothing by itself. The next save stores the new layout.
        assert_eq!(machine.bus.save_data().unwrap()[..0x10000], legacy);
        assert_eq!(call(&mut machine, WRITE_SAVE, [0, GAME, 0], 20_000_000), 1);
        let migrated = machine.bus.save_data().unwrap().to_vec();
        assert_eq!(migrated.len(), CARTRIDGE_BYTES);
        for kind in 0..2 {
            assert_eq!(call(&mut machine, LOAD_SAVE, [kind, GAME, 0], 20_000_000), 1);
            assert_eq!(read(&mut machine, OVERFLOW, wanted.len() as u32), wanted);
        }
    }
    println!("Original and 27-member saves load in all three slots and move to the new layout on saving");
}

fn run_input(machine: &mut Machine, key: u16, frames: usize) {
    machine.bus.keys = 0x3ff ^ key;
    for _ in 0..frames {
        machine.run_frame(1_000_000);
        assert!(machine.bus.frame_ready);
    }
}

fn party_input(machine: &mut Machine, key: u16, frames_after: usize) {
    run_input(machine, key, 3);
    run_input(machine, 0, frames_after);
}

fn enter_party(machine: &mut Machine) -> u32 {
    party_input(machine, 0, 27);
    party_input(machine, 8, 90);
    party_input(machine, 1, 150);
    let context = machine.bus.read32(0x0300_2818);
    assert!((0x0200_0000..0x0204_0000).contains(&context));
    context
}

fn party_probe(machine: &Machine, name: &str) {
    let Some(directory) = std::env::var_os("FFTA_PARTY_PROBE_DIR") else { return };
    let directory = Path::new(&directory);
    let mut image = b"P6\n240 160\n255\n".to_vec();
    for &pixel in &machine.bus.framebuffer {
        image.extend([0, 5, 10].map(|shift| (((pixel >> shift) & 31) * 255 / 31) as u8));
    }
    fs::write(directory.join(format!("{name}.ppm")), image).unwrap();
}

fn party_counter_pixels(machine: &Machine) -> Option<(usize, Vec<u16>)> {
    [0, 152].into_iter().find_map(|top| {
        let pixels: Vec<_> = machine.bus.framebuffer.chunks_exact(240).skip(top + 1).take(5)
            .flat_map(|line| line[160..179].iter().copied()).collect();
        let background = pixels.iter().find(|&&pixel| pixel != 0x1ce4).copied()?;
        (pixels.contains(&0x1ce4) && pixels.iter().all(|&pixel| pixel == 0x1ce4 || pixel == background))
            .then_some((top, pixels))
    })
}

fn visible_party_counter(machine: &Machine, top: usize) -> Vec<u16> {
    let (observed, pixels) = party_counter_pixels(machine)
        .expect("the member counter must be visible in the rendered Party grid");
    assert_eq!(observed, top);
    pixels
}

fn check_party_position(machine: &Machine, top: usize, expected: &[u16]) {
    let glyphs: Vec<_> = (0..expected.len()).map(|index| {
        let left = 65 + index * 4;
        (top + 1..=top + 5).flat_map(|y| (left..left + 3).map(move |x| (x, y)))
            .fold(0, |bits, (x, y)| (bits << 1) | u16::from(machine.bus.framebuffer[y * 240 + x] == 0x1ce4))
    }).collect();
    assert_eq!(glyphs, expected);
}

#[test]
#[ignore = "requires the private exact European ROM and extracted asset dataset"]
fn european_named_sprite_reaches_guest_readers() {
    let _ = probe_european_named_sprite_readers(true);
}

fn probe_european_named_sprite_readers(check_encounter_jobs: bool) -> (Arc<AssetPack>, u16) {
    use crate::{assets::Dataset, mods};
    use gba_core::rom_data::{metadata14, portrait_assets::Image, sprite_assets, unit_obj_initial_pose::{OBJECT_BASE, PIXEL_BASE}};
    use serde_json::json;

    const ANIMATION: u32 = 0x0802_2174;
    const ROOM: u32 = 0x0802_21c4;
    const PRIMARY_SPRITE: u32 = 0x0802_33a8;
    const ALTERNATE_SPRITE: u32 = 0x0802_33d8;
    const ROM: u32 = 0x0800_0000;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let art = temp.path().join("art");
    let character = temp.path().join("character");
    let sheet = art.join("graphics/new_sprites/art/aster");
    fs::create_dir_all(sheet.parent().unwrap()).unwrap();
    fs::create_dir_all(character.join("data")).unwrap();
    let manifest = |id: &str, api| format!("id = {id:?}\napi = {api}\nname = {id:?}\nversion = \"1\"\ndescription = \"Named sprite test\"\n");
    fs::write(art.join("mod.toml"), manifest("art", 19)).unwrap();
    let definition = character.join("data/new_characters.json");
    fs::write(&definition, r#"{"schema":"ffta-new-characters-1","characters":{"0095":{"key":"first","template":2,"name":"First","fields":{"sprite":"art:aster","alternate_sprite":"art:birch"}}}}"#).unwrap();
    let image = Image { width: 8, height: 8, colors: vec![[0, 0, 0], [255, 0, 0]], pixels: vec![1; 64] };
    fs::write(sheet.with_extension("png"), crate::asset_images::encode(&image).unwrap()).unwrap();
    let alternate = sheet.with_file_name("birch");
    let mut alternate_image = image.clone();
    alternate_image.colors.push([0, 0, 255]);
    alternate_image.pixels.fill(2);
    fs::write(alternate.with_extension("png"), crate::asset_images::encode(&alternate_image).unwrap()).unwrap();
    let step = json!([{"frame": 0, "time": 8}]);
    let mut actions = serde_json::Map::new();
    actions.insert("00".into(), json!({"front": step, "back": step}));
    for action in ["01", "03", "05", "17", "18"] {
        actions.insert(action.into(), json!({"same_as": "00"}));
    }
    let animated = |signals: &[u8]| {
        let steps: Vec<_> = std::iter::once(json!({"frame": 0, "time": 8}))
            .chain(signals.iter().map(|signal| json!({"signal": signal, "time": 1}))).collect();
        json!({"front": steps, "back": steps})
    };
    actions.insert("02".into(), animated(&[2]));
    actions.insert("12".into(), animated(&[2, 1, 0, 3]));
    for action in ["13", "14"] {
        actions.insert(action.into(), json!({"same_as": "12"}));
    }
    let write = |actions: &serde_json::Map<String, serde_json::Value>| {
        let json = json!({"frame_size": [8, 8], "origin": [0, 0], "actions": actions}).to_string();
        for path in [&sheet, &alternate] {
            fs::write(path.with_extension("json"), &json).unwrap();
        }
    };
    write(&actions);
    fs::write(character.join("mod.toml"), manifest("character", 18)).unwrap();
    assert!(mods::check_new(&character).err().unwrap().contains("needs mod API 19"));
    fs::write(character.join("mod.toml"), manifest("character", 19)).unwrap();
    let compile = || mods::compile(&dataset, mods::resolve(&[character.clone(), art.clone()]).unwrap());
    assert!(compile().unwrap_err().contains("needs a selected definition"));
    fs::write(character.join("mod.toml"), manifest("character", 19) + "requires = [\"art\"]\n").unwrap();
    assert!(compile().unwrap_err().contains("missing action"));
    for action in 20..=31 {
        actions.insert(format!("{action:02}"), json!({"same_as": "12"}));
    }
    actions.insert("26".into(), animated(&[2, 0, 3]));
    for action in ["27", "28"] {
        actions.insert(action.into(), json!({"same_as": "26"}));
    }
    actions.insert("20".into(), json!({"same_as": "00"}));
    write(&actions);
    assert!(compile().unwrap_err().contains("needs signals"));
    actions.insert("20".into(), json!({"same_as": "12"}));
    write(&actions);
    if check_encounter_jobs {
        // Unit 05 retains job 7 in the original encounter. Its staff uses
        // action 29, which character 0095's initial jobs do not require.
        assert_eq!(dataset.battles.unit_job(62, 5), Some(7));
        let staff_action = actions.remove("29").unwrap();
        write(&actions);
        let path = character.join("data/battles.json");
        let mut unit = json!({
            "character": "character:first", "abilities": [], "reaction": "none", "support": "none"
        });
        let write_battle = |unit: &serde_json::Value| {
            fs::write(&path, json!({
                "schema": gba_core::rom_data::battle_assets::SCHEMA,
                "battles": { "0062": { "units": { "05": unit } } }
            }).to_string()).unwrap();
        };
        write_battle(&unit);
        let error = compile().unwrap_err();
        assert!(error.contains("job 0007: missing action \"29\""), "{error}");
        unit["job"] = json!(7);
        write_battle(&unit);
        let error = compile().unwrap_err();
        assert!(error.contains("job 0007: missing action \"29\""), "{error}");
        unit["job"] = json!(0);
        write_battle(&unit);
        compile().unwrap();
        fs::remove_file(path).unwrap();
        actions.insert("29".into(), staff_action);
        write(&actions);
    }
    // Earlier names occupy IDs 248–255, forcing this character's fields
    // and both table readers to use a value that does not fit in a byte.
    for index in 0..8 {
        let earlier = sheet.with_file_name(format!("art-{index}"));
        for suffix in ["png", "json"] {
            fs::copy(sheet.with_extension(suffix), earlier.with_extension(suffix)).unwrap();
        }
    }
    let pack = Arc::new(AssetPack::decode(&compile().unwrap().pack).unwrap());
    let mut machine = Machine::new(rom);
    let original_list = call(&mut machine, ANIMATION, [0, 0, 0], 100);
    let original_room = call(&mut machine, ROOM, [0, 0, 0], 100);
    machine.bus.set_asset_pack(Some(Arc::clone(&pack))).unwrap();
    assert_eq!(call(&mut machine, ANIMATION, [0, 0, 0], 100), original_list);
    assert_eq!(call(&mut machine, ROOM, [0, 0, 0], 100), original_room);
    let sprite = sprite_assets::COUNT as u32 + 8;
    let rows = machine.bus.read32(ROM + metadata14::REFERENCES[0].1);
    let row = rows + 95 * metadata14::RECORD_BYTES as u32;
    assert_eq!(u32::from(machine.bus.read16(row + 4)), sprite);
    assert_eq!(u32::from(machine.bus.read16(row + 6)), sprite + 1);
    machine.bus.write8(CLAN_UNITS + 4, 95);
    for (getter, expected, tile) in [(PRIMARY_SPRITE, sprite, 0x11), (ALTERNATE_SPRITE, sprite + 1, 0x22)] {
        for job in [2, 3] {
            machine.bus.write8(CLAN_UNITS + 5, job);
            assert_eq!(call(&mut machine, getter, [CLAN_UNITS, DESC, 0], 1_000), expected);
        }
        assert_eq!(call(&mut machine, ROOM, [expected, 0, 0], 100), 16);
        for (number, signals) in [(0, &[][..]), (12, &[2, 1, 0, 3][..]), (26, &[2, 0, 3][..])] {
            for facing in 0..4 {
                let action = call(&mut machine, ANIMATION, [expected, number * 4 + facing, 0], 100);
                let sequence = machine.bus.read32(action);
                assert_ne!(sequence, 0);
                assert_eq!(usize::from(machine.bus.read16(sequence)), 1 + signals.len());
                let pixels = ROM + PIXEL_BASE + machine.bus.read32(sequence + 4);
                let objects = ROM + OBJECT_BASE + machine.bus.read32(sequence + 8);
                assert_eq!(read(&mut machine, pixels, 32), vec![tile; 32]);
                assert_eq!(machine.bus.read16(objects), 1);
                for (i, &signal) in signals.iter().enumerate() {
                    let step = sequence + 4 + 20 * (i as u32 + 1);
                    assert_eq!(machine.bus.read8(step + 9), 8);
                    assert_eq!(machine.bus.read8(step + 10), signal);
                }
            }
        }
    }
    (pack, sprite as u16)
}

#[test]
#[ignore = "requires the private EUR ROM, dataset and source21 world-map snapshot"]
fn european_party_refreshes_the_named_sprite_unit_after_a_job_change() {
    const REFRESH_PARTY_IMAGES: u32 = 0x0808_a920;
    const PARTY_TILES: u32 = 0x0601_1000;
    const DECODE_STANDING_IMAGE: u32 = 0x0800_537c;
    const STANDING_IMAGE_BANK: u32 = 0x083b_5acc;
    const PROGRAM_TABLE: u32 = 0x0839_7e70;

    let (pack, sprite) = probe_european_named_sprite_readers(false);
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let state = fs::read(std::env::var_os("FFTA_SPRITE_JOB_STATE").unwrap()).unwrap();
    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &state).unwrap();
    assert_eq!(machine.bus.frames, 18969);
    assert_eq!(machine.bus.read8(CLAN_UNITS + 4), 2);
    assert_eq!(machine.bus.read8(CLAN_UNITS + 5), 80);
    assert_eq!(machine.bus.read8(CLAN_UNITS + 7), 5);
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    assert!(machine.bus.code_changed(REFRESH_PARTY_IMAGES));
    machine.bus.write8(CLAN_UNITS + 4, 95);
    enter_party(&mut machine);
    let thief = read(&mut machine, PARTY_TILES, 640);

    for (key, release) in [(1, 80), (0x80, 40), (0x80, 40), (1, 100), (0x20, 45), (1, 90)] {
        party_input(&mut machine, key, release);
    }
    assert_eq!(machine.bus.read8(CLAN_UNITS + 7), 4, "Change Jobs must commit the selected job");
    assert_eq!(machine.bus.read8(CLAN_UNITS + 4), 95);
    call(&mut machine, REFRESH_PARTY_IMAGES, [0, 0, 0], 500_000);
    let refreshed = read(&mut machine, PARTY_TILES, 640);
    assert_ne!(thief, refreshed);
    for (stock_sprite, shown) in [(3, thief), (2, refreshed)] {
        let program = machine.bus.read8(PROGRAM_TABLE + 2 * stock_sprite);
        machine.cpu.regs[3] = 1;
        call(&mut machine, DECODE_STANDING_IMAGE, [STANDING_IMAGE_BANK, DESC, u32::from(program)], 500_000);
        assert_eq!(shown, read(&mut machine, DESC, 640));
    }
    assert_eq!(call(&mut machine, 0x0802_33a8, [CLAN_UNITS, LIST, 0], 1_000), u32::from(sprite));
    println!("Party refreshed the current job preview while keeping battle sprite {sprite}");
}

#[test]
#[ignore = "requires the private EUR ROM, dataset and Giza Plains mission entry snapshot"]
fn european_deployment_constructs_the_named_sprite() {
    const UNIT: u32 = CLAN_UNITS + 5 * SLOT_STRIDE;
    const CONFIRM_UNIT: u32 = 0x080b_d0c4;
    const SELECT_PRIMARY: u32 = 0x0809_b824;
    const LOOKUP_ANIMATION: u32 = 0x0802_2174;

    let (pack, sprite) = probe_european_named_sprite_readers(false);
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let state = fs::read(std::env::var_os("FFTA_CLAN_DEPLOYMENT_STATE").unwrap()).unwrap();
    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &state).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    assert_eq!(machine.bus.read8(UNIT + 4), 1);
    assert_eq!(machine.bus.read8(UNIT + 5), 27);
    // Give the existing deployable roster row the authored identity before
    // the mission creates an actor for it.
    machine.bus.write8(UNIT + 4, 95);
    machine.bus.write8(0x0200_20e4, 0x80);
    let inputs = [
        // Open the mission and clear its messages.
        (1, 200), (1, 180), (1, 130), (1, 130), (2, 100), (4, 120), (2, 80),
        // Wrap left to the last member and deploy.
        (0x20, 55), (1, 55), (1, 65),
    ];
    let mut confirmed = false;
    let mut actor = None;
    let mut requested_animation = false;
    'deployment: for (key, release_frames) in inputs {
        for (held, frames) in [(key, 3), (0, release_frames)] {
            let end = machine.bus.frames + frames;
            machine.bus.keys = 0x3ff ^ held;
            for _ in 0..frames * 1_000_000 {
                if machine.bus.frames >= end {
                    break;
                }
                let registers = &machine.cpu.regs;
                match registers[15] {
                    CONFIRM_UNIT if registers[1] == UNIT => confirmed = true,
                    SELECT_PRIMARY if confirmed && machine.bus.read32(registers[5]) == UNIT => {
                        assert_eq!(registers[0], u32::from(sprite));
                        actor = Some(registers[5]);
                    }
                    LOOKUP_ANIMATION if actor.is_some() && registers[0] == u32::from(sprite) => {
                        requested_animation = true;
                        break 'deployment;
                    }
                    _ => {}
                }
                machine.step();
            }
            assert!(machine.bus.frames >= end);
        }
    }
    assert!(confirmed, "the deployment menu must confirm the authored unit");
    let actor = actor.expect("the original selector must construct the authored actor");
    assert_eq!(machine.bus.read16(actor + 0x34), sprite);
    assert!(requested_animation, "the constructed actor must request the named sheet");
    println!("Giza deployment selected sprite {sprite} for the authored unit");
}

#[test]
#[ignore = "requires the private EUR ROM, dataset and Giza Plains pre-move snapshot"]
fn european_named_sprite_follows_the_water_transition() {
    const ACTOR: u32 = 0x0202_2684;
    const UNIT: u32 = CLAN_UNITS;
    const SELECT_ALTERNATE: u32 = 0x0809_b80c;
    const SELECT_PRIMARY: u32 = 0x0809_b824;

    let (pack, primary) = probe_european_named_sprite_readers(false);
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let state = fs::read(std::env::var_os("FFTA_SPRITE_WATER_STATE").unwrap()).unwrap();
    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &state).unwrap();
    assert_eq!(machine.bus.frames, 22389);
    assert_eq!(machine.bus.read32(ACTOR), UNIT);
    assert_eq!(machine.bus.read16(ACTOR + 0x34), 43);
    assert_eq!(machine.bus.read8(UNIT + 4), 2);
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    machine.bus.write8(UNIT + 4, 95);

    let mut water = false;
    let mut returned = false;
    let inputs = [
        // Move left and twice down into the stream, then undo the move.
        (1, 60), (0x20, 16), (0x80, 16), (0x80, 16), (1, 25), (1, 150), (2, 120),
    ];
    for (key, release_frames) in inputs {
        for (held, frames) in [(key, 4), (0, release_frames)] {
            let end = machine.bus.frames + frames;
            machine.bus.keys = 0x3ff ^ held;
            for _ in 0..frames * 1_000_000 {
                if machine.bus.frames >= end {
                    break;
                }
                let registers = &machine.cpu.regs;
                if registers[5] == ACTOR {
                    match registers[15] {
                        SELECT_ALTERNATE => {
                            assert_eq!(registers[0], u32::from(primary + 1));
                            water = true;
                        }
                        SELECT_PRIMARY if water => {
                            assert_eq!(registers[0], u32::from(primary));
                            returned = true;
                        }
                        _ => {}
                    }
                }
                machine.step();
            }
            assert!(machine.bus.frames >= end);
        }
        if key == 1 && release_frames == 150 {
            assert!(water, "moving into water must select the alternate sheet");
            assert_eq!(machine.bus.read16(ACTOR + 0x34), primary + 1);
        }
    }
    assert!(returned, "undoing the move must select the primary sheet again");
    assert_eq!(machine.bus.read16(ACTOR + 0x34), primary);
    println!("Giza movement switched to sprite {} in water and restored {primary} on land", primary + 1);
}

#[test]
#[ignore = "requires the private EUR ROM, dataset and F09 Fight forecast snapshot"]
fn european_named_sprites_execute_fight_animation() {
    const ACTOR: u32 = 0x0202_25f4;
    const POLLY: u32 = 0x0200_04a0;
    const BODY: u32 = 0x0202_04dc;
    const LOOKUP_ANIMATION: u32 = 0x0802_2174;
    const EMIT_SIGNAL: u32 = 0x0802_23f8;
    const FIGHT_ACTION: u32 = 21;

    let (pack, primary) = probe_european_named_sprite_readers(false);
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let state = fs::read(std::env::var_os("FFTA_SPRITE_FIGHT_STATE").unwrap()).unwrap();

    for (sprite, tile) in [(primary, 0x11), (primary + 1, 0x22)] {
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &state).unwrap();
        let first = machine.bus.frames;
        assert_eq!(first, 8668);
        assert_eq!(machine.bus.read32(ACTOR), POLLY);
        assert_eq!(machine.bus.read32(ACTOR + 0x44), BODY);
        assert_eq!(machine.bus.read16(ACTOR + 0x34), 32);
        machine.bus.set_asset_pack(Some(Arc::clone(&pack))).unwrap();

        // The borrowed forecast already has a live actor. Install each
        // verified sprite ID at the field read by the original action task.
        machine.bus.write16(ACTOR + 0x34, sprite);
        let mut started = false;
        let mut signals = Vec::new();
        let mut uploaded = false;
        for frame in 0..180 {
            machine.bus.frame_ready = false;
            machine.bus.keys = if frame < 4 || (48..52).contains(&frame) { 0x3fe } else { 0x3ff };
            for _ in 0..1_000_000 {
                let registers = &machine.cpu.regs;
                match registers[15] {
                    LOOKUP_ANIMATION if registers[4] == BODY && registers[1] / 4 == FIGHT_ACTION => {
                        assert_eq!(registers[0], u32::from(sprite));
                        started = true;
                    }
                    EMIT_SIGNAL if started && registers[5] == BODY => {
                        signals.push((registers[0] & 0x7f) as u8);
                    }
                    _ => {}
                }
                machine.step();
                if machine.bus.frame_ready {
                    break;
                }
            }
            assert!(machine.bus.frame_ready);
            if started {
                uploaded |= machine.bus.vram[0x10000..0x18000]
                    .chunks_exact(32)
                    .any(|data| data == [tile; 32]);
            }
            if signals == [2, 1, 0, 3] && uploaded {
                break;
            }
        }
        assert!(started, "Fight must request the body animation for sprite {sprite}");
        assert_eq!(signals, [2, 1, 0, 3], "Fight signals for sprite {sprite}");
        assert!(uploaded, "Fight must upload the custom tile for sprite {sprite}");
        println!("Fight used sprite {sprite}, uploaded tile {tile:02x} and ran {signals:?}");
    }
}

#[test]
#[ignore = "requires the private European ROM, asset dataset and IN-08 world-map fixture"]
fn european_authored_party_image_upload_and_refresh() {
    use gba_core::rom_data::portrait_assets::Image;
    use crate::{assets::Dataset, mods};

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let snapshot = fs::read(std::env::var_os("FFTA_CLAN_PARTY_STATE").unwrap()).unwrap();
    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let art = temp.path().join("art");
    let png = art.join("graphics/party_images/art/square.png");
    fs::create_dir_all(png.parent().unwrap()).unwrap();
    let character = temp.path().join("character");
    fs::create_dir_all(character.join("data")).unwrap();
    let manifest = |id: &str, api| format!("id = {id:?}\napi = {api}\nname = {id:?}\nversion = \"1\"\ndescription = \"Party image test\"\n");
    fs::write(art.join("mod.toml"), manifest("art", 18)).unwrap();
    fs::write(character.join("data/new_characters.json"), r#"{"schema":"ffta-new-characters-1","characters":{"0095":{"key":"first","template":2,"name":"First","fields":{"party_image":"art:square"}}}}"#).unwrap();
    let mut image = Image { width: 32, height: 40, colors: vec![[0, 0, 0]; 4], pixels: vec![2; 32 * 40] };
    image.pixels[32 * 32..].fill(3);
    fs::write(png, crate::asset_images::encode(&image).unwrap()).unwrap();
    fs::write(character.join("mod.toml"), manifest("character", 17)).unwrap();
    assert!(mods::check_new(&character).err().unwrap().contains("needs mod API 18"));
    fs::write(character.join("mod.toml"), manifest("character", 18)).unwrap();
    let compile = || mods::compile(&dataset, mods::resolve(&[character.clone(), art.clone()]).unwrap());
    assert!(compile().unwrap_err().contains("needs a selected definition"));

    for capacity in [24, 27, 50] {
        let mut metadata = manifest("character", 18) + "requires = [\"art\"]\n";
        if capacity != CLAN_SLOTS {
            metadata.push_str(&format!("clan_capacity = {capacity}\n"));
        }
        fs::write(character.join("mod.toml"), metadata).unwrap();
        let pack = Arc::new(AssetPack::decode(&compile().unwrap().pack).unwrap());
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &snapshot).unwrap();
        // Attach the experimental workspaces to the borrowed map fixture
        // without changing its execution counters or production startup rules.
        let (frames, clock) = (machine.bus.frames, machine.bus.clock);
        machine.bus.frames = 0;
        machine.bus.clock = 0;
        machine.bus.set_asset_pack(Some(pack)).unwrap();
        machine.bus.frames = frames;
        machine.bus.clock = clock;
        let unit = if capacity == CLAN_SLOTS { CLAN_UNITS } else { ROSTER };
        assert_ne!(machine.bus.read8(unit + 4), 0);
        machine.bus.write8(unit + 4, 95);
        machine.bus.write8(0x0200_20e4, 0x80);
        enter_party(&mut machine);
        if capacity != CLAN_SLOTS {
            visible_party_counter(&machine, 0);
        }
        let address = if capacity == 50 { clan_save_assets::FIFTY_PARTY_ICONS } else { 0x0601_1000 };
        let mut expected = vec![0x22; 16 * 32];
        expected.extend([0x33; 4 * 32]);
        assert_eq!(read(&mut machine, address, 640), expected, "initial upload for capacity {capacity}");
        assert_eq!(read(&mut machine, 0x0601_1000, 640), expected, "visible icon for capacity {capacity}");
        put(&mut machine, address, &[0; 640]);
        call(&mut machine, 0x0808_a920, [0; 3], 500_000);
        assert_eq!(read(&mut machine, address, 640), expected, "single icon refresh for capacity {capacity}");
    }
}

#[test]
#[ignore = "requires the private European ROM and Giza Plains mission entry fixture"]
fn european_deployment_and_return_keep_the_fiftieth_member() {
    european_giza_return(GizaIdentity::None);
}

#[test]
#[ignore = "requires the private European ROM and Giza Plains mission entry fixture"]
fn european_character_slot_lifetime_at_battle_return() {
    european_giza_return(GizaIdentity::SeparatePacks);
}

#[test]
#[ignore = "requires the private European ROM, Giza Plains mission entry fixture and asset dataset"]
fn european_character_slot_reuse_within_one_pack() {
    european_giza_return(GizaIdentity::Paged);
}

#[test]
#[ignore = "requires the private European ROM, Giza Plains mission entry fixture and asset dataset"]
fn european_campaign_reuses_guest_slot_between_missions() {
    european_giza_return(GizaIdentity::Campaign);
}

#[test]
#[ignore = "requires the private European ROM, Giza Plains mission entry fixture and asset dataset"]
fn european_campaign_resumes_suspended_battle() {
    european_giza_return(GizaIdentity::CampaignSuspend);
}

#[test]
#[ignore = "requires the private European ROM and extracted asset dataset"]
fn european_compiled_profile_pages_more_than_160_battle_characters() {
    use crate::{assets::{self, Dataset}, mods, new_characters, save_backups::Backups, save_mod_owners::Active};
    use gba_core::rom_data::clan_fifty_save::PAGED_CARTRIDGE_BYTES;
    use gba_core::rom_data::{encounter_headers, metadata14};
    use serde_json::{json, Map, Value};

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset_path = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
    let dataset = Dataset::open(Path::new(&dataset_path)).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let characters = temp.path().join("characters");
    fs::create_dir(&characters).unwrap();
    let folder = characters.as_path();
    fs::create_dir(folder.join("data")).unwrap();
    fs::write(folder.join("mod.toml"), r#"id = "test"
api = 19
name = "Paged battle profile"
version = "1"
description = "Logical slot test"
"#).unwrap();
    let definitions: Map<String, Value> = (new_characters::FIRST..=new_characters::LAST)
        .map(|id| (format!("{id:04}"), json!({"key": format!("unit-{id}"), "template": 2, "name": format!("Unit {id}")})))
        .collect();
    fs::write(folder.join("data/new_characters.json"), json!({
        "schema": new_characters::SCHEMA, "characters": definitions
    }).to_string()).unwrap();
    let encounters: Vec<_> = (1..=encounter_headers::HEADER_COUNT)
        .filter(|&id| id != 28 && id != GIZA_FOLLOWUP as usize && dataset.battles.unit_count(id).is_some_and(|count| count > 0))
        .take(160)
        .zip(300..460)
        .chain([(GIZA_FOLLOWUP as usize, new_characters::LAST)])
        .collect();
    let battles: Map<String, Value> = encounters.iter().copied()
        .map(|(battle, id)| (format!("{battle:04}"), json!({"units": {"01": {
            "character": format!("test:unit-{id}"), "abilities": [], "reaction": "none", "support": "none"
        }}})))
        .collect();
    assert_eq!(battles.len(), 161);
    fs::write(folder.join("data/battles.json"), json!({
        "schema": gba_core::rom_data::battle_assets::SCHEMA, "battles": battles
    }).to_string()).unwrap();
    fs::write(folder.join("data/recruits.json"), json!({
        "schema": gba_core::rom_data::recruit_assets::SCHEMA,
        "lists": {"quin": {"01": {
            "character": format!("test:unit-{}", new_characters::LAST), "chance": 100,
            "equipment": [1, 0, 0, 0, 0], "abilities": ["First Aid"]
        }}}
    }).to_string()).unwrap();
    let clan = temp.path().join("clan");
    fs::create_dir(&clan).unwrap();
    fs::write(clan.join("mod.toml"), r#"id = "test-clan"
api = 8
name = "Expanded clan"
version = "1"
description = "Logical slot storage"
clan_capacity = 27
"#).unwrap();
    let expanded_mods = [folder.to_owned(), clan];
    let mut machine = Machine::new(rom.clone());
    let mods = [folder.to_owned()];
    let report = assets::attach(&mut machine, &mods, Some(Path::new(&dataset_path)), false).unwrap();
    assert_eq!(report.lines().filter(|line| line.ends_with("(temporary encounter slot)")).count(), 161);
    let pack = machine.bus.asset_pack().unwrap();
    assert!(pack.uses_paged_characters());
    let owners = pack.character_owners().unwrap();
    assert_eq!(owners.len(), new_characters::LAST_DIRECT - new_characters::FIRST + 1);
    assert_eq!(owners[&95].key, "unit-95");
    let active = Active::from_pack(Some(pack.as_ref()));
    assert!(Active { characters: None, ..active }.has_characters());
    assert_eq!(machine.bus.clan_capacity(), CLAN_SLOTS);
    let path = mods::routed_save_path(&temp.path().join("campaign.sav"), "paged", active.clan_capacity, active.has_characters(), false);
    assert_eq!(mods::save_clan_capacity(&path), None);
    assert_eq!(path.parent().unwrap().file_name().unwrap(), mods::CHARACTER_SAVE_DIRECTORY);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let backups = Backups::new(&path);
    let (save, session) = backups.start_game(false, Some(PAGED_CARTRIDGE_BYTES), active).unwrap();
    assert!(save.is_none());
    let mut session = session.unwrap();
    let bytes = machine.bus.save_data().unwrap();
    assert_eq!(bytes.len(), PAGED_CARTRIDGE_BYTES);
    session.write(bytes).unwrap();
    let (saved, _) = backups.start_game(false, Some(PAGED_CARTRIDGE_BYTES), active).unwrap();
    assert_eq!(saved.as_deref(), Some(bytes));
    let header = encounter_headers::INDEX_ORIGIN + GIZA_FOLLOWUP * encounter_headers::HEADER_BYTES as u32;
    let stock_descriptor = u32::from_le_bytes(rom[header as usize + 4..header as usize + 8].try_into().unwrap());
    let mut stock = Machine::new(rom.clone());
    boot(&mut stock);
    boot(&mut machine);
    assert_eq!(machine.bus.read8(OTHER_UNITS + 4), 0);
    run_prefix(&mut machine, 0x0812_91f8, 0x0812_9240, &[(0, GIZA_FOLLOWUP)]);
    let slot = machine.bus.read8(OTHER_UNITS + 4);
    assert!((metadata14::LAST_DIRECT_AUTHORED_ID + 1..=metadata14::LAST_AUTHORED_ID).contains(&slot));
    let story_name = new_characters::name_entry(usize::from(metadata14::LAST_AUTHORED_ID)) + 161;
    let expected = call(&mut machine, 0x0801_6648, [story_name as u32, 0, 0], 350_000);
    assert_ne!(expected, 0);
    assert_eq!(machine.bus.read32(OTHER_UNITS), expected);

    machine.bus.write16(0x0400_0208, 1);
    assert_eq!(call(&mut machine, WRITE_SAVE, [2, GAME, 0], 20_000_000), 1);
    let saved = machine.bus.save_data().unwrap().to_vec();
    let mut restarted = Machine::new(machine.bus.rom.to_vec());
    assets::attach(&mut restarted, &mods, Some(Path::new(&dataset_path)), false).unwrap();
    restarted.bus.load_cartridge_save(&saved).unwrap();
    boot(&mut restarted);
    restarted.bus.write16(0x0400_0208, 1);
    assert_eq!(call(&mut restarted, LOAD_SAVE, [2, GAME, 0], 20_000_000), 1);
    assert_eq!(restarted.bus.read8(OTHER_UNITS + 4), slot);
    assert_eq!(restarted.bus.read32(OTHER_UNITS), expected);
    assert_eq!(restarted.bus.clan_capacity(), CLAN_SLOTS);
    machine.bus.write16(0x0400_0208, 0);

    // The alternate guest loader passes the original descriptor pointer.
    let descriptor = machine.bus.read32(0x0800_0000 + header + 4);
    let alternate = OTHER_UNITS + SLOT_STRIDE;
    run_prefix(&mut machine, 0x0812_8740, 0x0812_8748, &[(5, alternate), (1, descriptor)]);
    assert_eq!(machine.bus.read8(alternate + 4), slot);
    assert_eq!(machine.bus.read32(alternate), expected);

    // Unlisted descriptors preserve the original constructor and level.
    let unlisted = alternate + SLOT_STRIDE;
    for runtime in [&mut stock, &mut machine] {
        runtime.bus.write32(0x0300_34b0, 0x1234_5678);
        call(runtime, INITIALIZE, [unlisted, stock_descriptor, 9], 350_000);
    }
    assert_ne!(machine.bus.read8(unlisted + 4), 0);
    // The compiled story table can relocate the pointer in the first word.
    assert_eq!(read(&mut machine, unlisted + 4, SLOT_STRIDE - 4), read(&mut stock, unlisted + 4, SLOT_STRIDE - 4));

    // Reconstruct the same guest after cleanup while its other copy stays live.
    clear_paged_guest(&mut machine, OTHER_UNITS);
    run_prefix(&mut machine, 0x0812_91f8, 0x0812_9240, &[(0, GIZA_FOLLOWUP)]);
    assert_eq!(machine.bus.read8(OTHER_UNITS + 4), slot);
    assert_eq!(machine.bus.read32(OTHER_UNITS), expected);
    clear_paged_guest(&mut machine, OTHER_UNITS);

    let mut reused = std::collections::BTreeSet::new();
    for (index, (battle, id)) in encounters.into_iter().enumerate() {
        run_prefix(&mut machine, 0x0812_91f8, 0x0812_9240, &[(0, battle as u32)]);
        let physical = machine.bus.read8(OTHER_UNITS + 4);
        assert!((metadata14::LAST_DIRECT_AUTHORED_ID + 1..=metadata14::LAST_AUTHORED_ID).contains(&physical));
        if index == 0 {
            assert_ne!(physical, slot, "The alternate guest still holds its slot");
            assert_eq!(machine.bus.read32(alternate), expected);
            clear_paged_guest(&mut machine, alternate);
        }
        let name_index = new_characters::name_entry(usize::from(metadata14::LAST_AUTHORED_ID)) + index + 1;
        let name = call(&mut machine, 0x0801_6648, [name_index as u32, 0, 0], 350_000);
        assert_ne!(name, 0);
        assert_eq!(machine.bus.read32(OTHER_UNITS), name, "Logical character {id}");
        reused.insert(physical);
        clear_paged_guest(&mut machine, OTHER_UNITS);
    }
    assert!(reused.len() < 161);

    // Load the old 27-member cartridge, then save an encounter with a temporary guest.
    let mut legacy = Machine::new(rom.clone());
    legacy.bus.set_asset_pack(Some(build_clan_pack(&rom, true))).unwrap();
    boot(&mut legacy);
    call(&mut legacy, 0x0800_97f0, [0; 3], 750_000);
    let starter = read(&mut legacy, CLAN_UNITS, SLOT_STRIDE);
    for member in 0..3 {
        let unit = clan_save_assets::OVERFLOW + member * SLOT_STRIDE;
        put(&mut legacy, unit, &starter);
        legacy.bus.write8(unit + 9, 41 + member as u8);
    }
    legacy.bus.write16(0x0400_0208, 1);
    assert_eq!(call(&mut legacy, WRITE_SAVE, [0, GAME, 0], 20_000_000), 1);
    let overflow = read(&mut legacy, clan_save_assets::OVERFLOW, 3 * SLOT_STRIDE);
    let legacy_bytes = legacy.bus.save_data().unwrap();
    assert_eq!(legacy_bytes.len(), 0x10000);
    let start_expanded = |bytes: Option<&[u8]>| {
        let mut machine = Machine::new(rom.clone());
        assets::attach(&mut machine, &expanded_mods, Some(Path::new(&dataset_path)), false).unwrap();
        if let Some(bytes) = bytes {
            machine.bus.load_cartridge_save(bytes).unwrap();
        }
        boot(&mut machine);
        machine.bus.write16(0x0400_0208, 1);
        assert_eq!(machine.bus.clan_capacity(), 27);
        machine
    };
    let mut expanded = start_expanded(Some(legacy_bytes));
    let active = Active::from_pack(expanded.bus.asset_pack().map(|pack| pack.as_ref()));
    let legacy_path = temp.path().join("legacy-27.sav");
    let imported = Backups::new(&temp.path().join("imported-27.sav"));
    fs::write(&legacy_path, legacy_bytes).unwrap();
    imported.import_character_save(&legacy_path, active, &rom).unwrap();
    assert_eq!(fs::read(imported.source()).unwrap(), legacy_bytes);
    assert_eq!(fs::read(legacy_path).unwrap(), legacy_bytes);
    assert_eq!(call(&mut expanded, LOAD_SAVE, [0, GAME, 0], 20_000_000), 1);
    assert_eq!(read(&mut expanded, clan_save_assets::OVERFLOW, 3 * SLOT_STRIDE), overflow);
    assert_eq!(&expanded.bus.save_data().unwrap()[..0x10000], legacy_bytes);
    run_prefix(&mut expanded, 0x0812_91f8, 0x0812_9240, &[(0, GIZA_FOLLOWUP)]);
    let guest = expanded.bus.read8(OTHER_UNITS + 4);
    let name = call(&mut expanded, 0x0801_6648, [story_name as u32, 0, 0], 350_000);
    assert!((metadata14::LAST_DIRECT_AUTHORED_ID + 1..=metadata14::LAST_AUTHORED_ID).contains(&guest));
    assert_eq!(expanded.bus.read32(OTHER_UNITS), name);
    assert_eq!(call(&mut expanded, WRITE_SAVE, [2, GAME, 0], 20_000_000), 1);
    let expanded_bytes = expanded.bus.save_data().unwrap();
    assert_eq!(expanded_bytes.len(), PAGED_CARTRIDGE_BYTES);
    assert!(restarted.bus.load_cartridge_save(expanded_bytes).is_err());
    let mut expanded_restart = start_expanded(Some(expanded_bytes));
    assert_eq!(call(&mut expanded_restart, LOAD_SAVE, [2, GAME, 0], 20_000_000), 1);
    assert_eq!(read(&mut expanded_restart, clan_save_assets::OVERFLOW, 3 * SLOT_STRIDE), overflow);
    assert_eq!(expanded_restart.bus.read8(OTHER_UNITS + 4), guest);
    assert_eq!(expanded_restart.bus.read32(OTHER_UNITS), name);

    // The chosen recruit row has the wide identity, equipment and mastery.
    let mut recruited = start_expanded(None);
    let candidate = 0x0800_0000 + gba_core::rom_data::recruit_assets::SOURCE + 146 * 12;
    assert_eq!(recruited.bus.read8(candidate + 2), 255);
    let member = clan_save_assets::OVERFLOW + 2 * SLOT_STRIDE;
    recruited.bus.write32(0x0300_7c30, member);
    run_prefix_for(&mut recruited, 0x080d_64c6, 0x080d_6426, &[(8, candidate)], 750_000);
    let recruited_slot = recruited.bus.read8(member + 4);
    assert!((metadata14::LAST_DIRECT_AUTHORED_ID + 1..=metadata14::LAST_AUTHORED_ID).contains(&recruited_slot));
    assert_eq!(recruited.bus.read32(member), name);
    assert!((0..5).any(|at| recruited.bus.read16(member + 0x2a + 2 * at) == 1));
    let row = &dataset.records[3][2 * 14..3 * 14];
    let ability = dataset.ability_lists.row(dataset.ability_lists.race(row[1]), row[2], "First Aid", None).unwrap();
    assert_ne!(recruited.bus.read8(member + 0x40 + ability as u32) & 0x80, 0);
    run_prefix(&mut recruited, 0x080d_64c6, 0x080d_5f8e, &[(8, candidate)]);
    assert_eq!(call(&mut recruited, WRITE_SAVE, [0, GAME, 0], 20_000_000), 1);
    let mut resumed = start_expanded(recruited.bus.save_data());
    assert_eq!(call(&mut resumed, LOAD_SAVE, [0, GAME, 0], 20_000_000), 1);
    assert_eq!(resumed.bus.read8(member + 4), recruited_slot);
    assert_eq!(resumed.bus.read32(member), name);

    // Unknown ownership in the last overflow row must block legacy import.
    legacy.bus.write8(clan_save_assets::OVERFLOW + 2 * SLOT_STRIDE + 4, metadata14::FIRST_AUTHORED_ID);
    assert_eq!(call(&mut legacy, WRITE_SAVE, [0, GAME, 0], 20_000_000), 1);
    let error = gba_core::verify_legacy_save_import(&rom, legacy.bus.save_data().unwrap(), 27).unwrap_err();
    assert!(error.contains("contains an added character"), "{error}");
}

fn clear_paged_guest(machine: &mut Machine, unit: u32) {
    let fill = machine.bus.read32(0x0812_8230);
    run_prefix(machine, 0x0812_8210, 0x0812_821c, &[(0, fill), (4, unit)]);
    assert_eq!(machine.bus.read8(unit + 4), 0);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GizaIdentity {
    None,
    SeparatePacks,
    Paged,
    Campaign,
    CampaignSuspend,
}

const GIZA_RETURN_INPUTS: [(u16, u64); 27] = [
    // Open the mission and dismiss its deployment and law notices.
    (1, 200), (1, 180), (1, 130), (1, 130), (2, 100), (4, 120), (2, 80),
    // Wrap left to the last clan member, deploy, confirm facing, and start.
    (0x20, 55), (1, 55), (1, 65), (8, 75), (1, 160), (8, 50), (1, 250),
    // Finish the intro and confirm the original battle results.
    (1, 160), (1, 160), (1, 600), (8, 150), (1, 220), (1, 220),
    (1, 220), (1, 220), (1, 220), (1, 220), (1, 220), (1, 220), (1, 220),
];

#[test]
#[ignore = "requires the private European ROM and Giza Plains mission entry fixture"]
fn european_added_race_deploys_and_returns_to_party() {
    use gba_core::ffta_units::{OTHER_SLOTS, TURN_STRUCT};

    const MEMBER: u32 = CLAN_UNITS + 6 * SLOT_STRIDE;
    const JOB: u8 = 116;
    const RACE: u8 = 24;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let stock = gba_core::rom_data::metadata52::Catalog::from_rom(&rom).unwrap();
    let template = stock.decoded.records[2].source_bytes();
    let expected_sheet = u16::from_le_bytes([template[7], template[8]]);
    let state = fs::read(std::env::var_os("FFTA_CLAN_DEPLOYMENT_STATE").unwrap()).unwrap();
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    fs::create_dir(path.join("data")).unwrap();
    fs::write(path.join("mod.toml"), r#"id = "test-race"
api = 19
name = "Draft race battle fixture"
version = "1"
description = "Giza deployment and return"
"#).unwrap();
    fs::write(path.join("data/new_races.json"), r#"{
        "schema": "ffta-new-races-probe-1",
        "races": { "0024": { "key": "tern", "data": { "template": 1 } } },
        "jobs": { "0116": { "key": "scout", "data": { "race": "test-race:tern", "template": 2 } } },
        "starter": { "job": "test-race:scout", "level": 4 }
    }"#).unwrap();
    let pack = Arc::new(AssetPack::decode(
        &crate::mods::build_race_probe(&[path.into()], &rom, None).unwrap()
    ).unwrap());

    let mut origin = Machine::new(rom.clone());
    origin.bus.set_asset_pack(Some(Arc::clone(&pack))).unwrap();
    boot(&mut origin);
    origin.bus.write8(LOCALE, 0);
    call(&mut origin, 0x0800_97f0, [0; 3], 2_000_000);
    let member = read(&mut origin, MEMBER, SLOT_STRIDE);
    assert_eq!(&member[4..10], &[1, JOB, RACE, JOB, 0, 4]);

    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &state).unwrap();
    let (frames, clock) = (machine.bus.frames, machine.bus.clock);
    // Attach to this borrowed checkpoint only in the test. The actual pack
    // loader still requires a fresh machine.
    machine.bus.frames = 0;
    machine.bus.clock = 0;
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    machine.bus.frames = frames;
    machine.bus.clock = clock;
    assert_eq!(machine.bus.read8(MEMBER + 4), 0);
    put(&mut machine, MEMBER, &member);
    machine.bus.write8(0x0200_20e4, 0x80);

    let gil = machine.bus.read32(GAME + 0x1f64);
    let mut selection = None;
    let mut actor = None;
    let mut entered = false;
    let mut sprite_selected = false;
    let mut resolved = false;
    let mut defeated = 0;
    for (key, release_frames) in GIZA_RETURN_INPUTS {
        for (held, frames) in [(key, 3), (0, release_frames)] {
            let end = machine.bus.frames + frames;
            machine.bus.keys = 0x3ff ^ held;
            for _ in 0..frames * 1_000_000 {
                if machine.bus.frames == end {
                    break;
                }
                let [r0, r1, ..] = machine.cpu.regs;
                match machine.cpu.regs[15] {
                    0x080b_d0c4 => selection = Some(r1),
                    0x080b_d0c8 if selection == Some(MEMBER) => actor = Some(r0),
                    0x0809_6644 if actor.is_some() => {
                        let object = actor.unwrap();
                        assert_eq!(machine.bus.read32(object), MEMBER);
                        entered = true;
                    }
                    0x0809_b824 if actor == Some(machine.cpu.regs[5]) => {
                        assert_eq!(r0, u32::from(expected_sheet));
                        sprite_selected = true;
                    }
                    0x080a_1694 if entered && defeated == 0 => {
                        assert_eq!(r0, TURN_STRUCT);
                        let count = machine.bus.read32(TURN_STRUCT);
                        assert_eq!(count, 7);
                        let copy = |machine: &mut Machine, unit| {
                            let index = machine.bus.read8(unit + 0xfb);
                            let copies: Vec<_> = (0..count)
                                .map(|at| TURN_STRUCT + 4 + at * SLOT_STRIDE)
                                .filter(|&at| machine.bus.read8(at + 0xfb) == index)
                                .collect();
                            assert_eq!(copies.len(), 1);
                            copies[0]
                        };
                        let clan_copy = copy(&mut machine, MEMBER);
                        assert_eq!(read(&mut machine, clan_copy + 4, 6), &member[4..10]);
                        // Set enemy HP in the live and turn records so that
                        // the normal outcome, rewards and cleanup execute.
                        for slot in 0..OTHER_SLOTS {
                            let unit = OTHER_UNITS + slot * SLOT_STRIDE;
                            if machine.bus.read16(unit + 0x18) == 0
                                || machine.bus.read16(unit + 0x28) & 0x8001 != 0x8001
                            {
                                continue;
                            }
                            let turn = copy(&mut machine, unit);
                            machine.bus.write16(unit + 0x18, 0);
                            machine.bus.write16(turn + 0x18, 0);
                            defeated += 1;
                        }
                        assert_eq!(defeated, 5);
                    }
                    0x0812_93f0 if entered => {
                        assert_eq!(read(&mut machine, MEMBER, 10), member[..10]);
                        assert_eq!(read(&mut machine, MEMBER + 0x2a, 10), member[0x2a..0x34]);
                        resolved = true;
                    }
                    _ => {}
                }
                machine.bus.frame_ready = false;
                machine.step();
            }
            assert_eq!(machine.bus.frames, end);
        }
    }
    assert!(entered, "the deployment must start with the added-race member, last confirmation {selection:x?}, actor {actor:x?}");
    assert!(sprite_selected, "the deployed actor must select its template sprite");
    assert!(resolved, "the original result handler must run");
    let context = enter_party(&mut machine);
    let members = machine.bus.read8(context + 0x095c);
    assert!((7..=8).contains(&members));
    assert!(read(&mut machine, context + 0x09be, u32::from(members)).contains(&6));
    assert_eq!(read(&mut machine, MEMBER, 10), member[..10]);
    assert_eq!(read(&mut machine, MEMBER + 0x2a, 10), member[0x2a..0x34]);
    assert_eq!(machine.bus.read32(GAME + 0x1f64), gil + 1600);
    println!("Giza deployed race {RACE}, job {JOB}, and returned the member to Party");
}

fn european_giza_return(identity: GizaIdentity) {
    use clan_save_assets::NEXT_CLAN_CAPACITY;
    use gba_core::ffta_units::{OTHER_SLOTS, TURN_STRUCT};
    use gba_core::rom_data::{clan_fifty_save::prepare_cartridge, metadata14};

    const CLAN_ID: u8 = 95;
    const CLAN_LOGICAL_ID: u16 = 250;
    const GUEST_ID: u8 = 96;
    const NEXT_GUEST: u16 = 10093;
    const NEXT_NAME: u16 = 10105;
    let campaign = matches!(identity, GizaIdentity::Campaign | GizaIdentity::CampaignSuspend);
    let trace_identity = matches!(identity, GizaIdentity::SeparatePacks | GizaIdentity::Paged);
    let mut paging = None;

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let state = fs::read(std::env::var_os("FFTA_CLAN_DEPLOYMENT_STATE").unwrap()).unwrap();
    let mut machine = Machine::new(rom.clone());
    crate::save_state::load_bytes(&mut machine, &state).unwrap();
    let stock_flash = machine.bus.save_data().unwrap().to_vec();
    if campaign {
        // Prepare the fixture as a fresh profile would, retaining its world-map clock.
        let (frames, clock) = (machine.bus.frames, machine.bus.clock);
        machine.bus.frames = 0;
        machine.bus.clock = 0;
        machine.bus.set_asset_pack(Some(compile_campaign_guests(&rom))).unwrap();
        machine.bus.load_cartridge_save(&stock_flash).unwrap();
        machine.bus.frames = frames;
        machine.bus.clock = clock;
    } else {
        let mut fresh = Machine::new(rom.clone());
        prepare_cartridge(&mut fresh.bus).unwrap();
        fresh.bus.load_cartridge_save(&stock_flash).unwrap();
        clan_save_assets::prepare_workspace_for_capacity(&mut machine.bus, NEXT_CLAN_CAPACITY).unwrap();
        machine.bus.flash = fresh.bus.flash.take();
        let pack = fifty_pack(&rom, |hash, extension| {
            let mut segments = clan_roster_assets::build_fifty_party(hash, extension)?;
            if identity == GizaIdentity::Paged {
                let catalog = metadata14::Catalog::from_rom(&rom)?;
                let first = &catalog.decoded.records[0];
                let next = &catalog.decoded.records[1];
                let mut wide_row = next.source_bytes();
                wide_row[0] = 0; // A lookup through the original byte cannot yield the wide name.
                let rows = [(CLAN_LOGICAL_ID, first, u16::from(first.byte00)),
                    (u16::from(GUEST_ID), first, u16::from(first.byte00))]
                    .into_iter().map(|(id, row, story_name)| {
                        (id, metadata14::PagedCharacter { row: row.source_bytes(), story_name })
                    })
                    .chain([(NEXT_GUEST, metadata14::PagedCharacter { row: wide_row, story_name: NEXT_NAME })])
                    .collect();
                let pinned = [(CLAN_ID, CLAN_LOGICAL_ID)].into_iter().collect();
                let table = metadata14::PagedCharacters::build(hash, &rows, &pinned, extension, &mut segments)?;
                let battles = compile_giza_followup(next, NEXT_GUEST, extension)?;
                assert_eq!(battles.descriptors.values().copied().collect::<Vec<_>>(), [NEXT_GUEST]);
                segments.extend(battles.segments);
                table.build_encounter_dispatch(&battles.descriptors, extension, &mut segments)?;
                paging = Some(table);
                add_test_story_name(&rom, NEXT_NAME, usize::from(next.byte00), extension, &mut segments)?;
            } else if trace_identity {
                let catalog = metadata14::Catalog::from_rom(&rom)?;
                let row = catalog.decoded.records[0].source_bytes();
                let rows = [(CLAN_ID, row), (GUEST_ID, row)].into_iter().collect();
                segments.extend(catalog.decoded.build_relocated(hash, &rows, extension)?);
            }
            Ok(segments)
        });
        machine.bus.set_asset_pack(Some(pack)).unwrap();
    }
    if let Some(paging) = &paging {
        machine.bus.write8(LOCALE, 0);
        assert_eq!(paging.binding(&mut machine.bus, CLAN_ID), Some(CLAN_LOGICAL_ID));
        assert!(paging.bind_released(&mut machine.bus, CLAN_ID, NEXT_GUEST).unwrap_err().contains("fixed binding"));
        paging.bind_released(&mut machine.bus, GUEST_ID, u16::from(GUEST_ID)).unwrap();
    }
    machine.bus.write8(0x0200_20e4, 0x80);
    let template = read(&mut machine, CLAN_UNITS + SLOT_STRIDE, SLOT_STRIDE);
    let last = ROSTER + (NEXT_CLAN_CAPACITY - 1) * SLOT_STRIDE;
    for slot in 1..NEXT_CLAN_CAPACITY {
        let address = ROSTER + slot * SLOT_STRIDE;
        if slot >= CLAN_SLOTS || machine.bus.read8(address + 4) == 0 {
            put(&mut machine, address, &template);
            machine.bus.write8(address + 4, 1);
            machine.bus.write16(address + 0x28, 0);
        }
    }
    const GIL: u32 = GAME + 0x1f64;
    const ABILITY: u32 = 0x40 + 9;
    let gil = machine.bus.read32(GIL);
    let ability = machine.bus.read8(last + ABILITY);
    let equipment = read(&mut machine, last + 0x2a, 10);
    let inventory = read(&mut machine, BAG, 0x624);

    let mut selected = false;
    let mut object = None;
    let mut confirming = false;
    let mut started = false;
    let mut resolved = false;
    let mut defeated_opponents = 0;
    let mut guest = None;
    let mut guest_snapshot = None;
    let campaign_names = campaign.then(|| campaign_guest_names(&machine));
    let mut campaign_guest = None;
    let mut previous_holders = None;
    let mut result_holders = None;
    let mut guest_clear = None;
    let mut copy_back_after_results = 0;
    let read_holders = |machine: &mut Machine, guest: (u32, u32)| {
        let live = machine.bus.read8(guest.0 + 4);
        let copy = machine.bus.read8(guest.1 + 4);
        let turn_header = machine.bus.read32(TURN_STRUCT);
        (live, copy, turn_header)
    };
    for (key, release_frames) in GIZA_RETURN_INPUTS {
        for (held, frames) in [(key, 3), (0, release_frames)] {
            let end = machine.bus.frames + frames;
            machine.bus.keys = 0x3ff ^ held;
            for _ in 0..frames * 1_000_000 {
                if machine.bus.frames >= end {
                    break;
                }
                let pc = machine.cpu.regs[15];
                match pc {
                    0x0809_6614 => {
                        let context = machine.cpu.regs[0];
                        let list = machine.bus.read32(context + 12);
                        assert_eq!(machine.bus.read8(context + 0x260), NEXT_CLAN_CAPACITY as u8);
                        assert_eq!(machine.bus.read32(list + 4 * (NEXT_CLAN_CAPACITY - 1)), last);
                    }
                    0x080b_c5be => {
                        selected |= machine.bus.read32(machine.cpu.regs[0]) == last;
                    }
                    0x080b_d0c4 => confirming = machine.cpu.regs[1] == last,
                    0x080b_d0c8 if confirming => object = Some(machine.cpu.regs[0]),
                    0x0809_6644 if object.is_some() => {
                        assert_eq!(machine.bus.read32(object.unwrap()), last);
                        assert_ne!(machine.bus.read16(last + 0x28) & 1, 0);
                        started = true;
                    }
                    0x080a_1694 if started && defeated_opponents == 0 => {
                        // Prepare the outcome in scratch at the first CT tick.
                        // Set enemy HP in the live records and their verified
                        // turn copies. The normal win and reward scripts run.
                        assert_eq!(machine.cpu.regs[0], TURN_STRUCT);
                        assert_ne!(machine.bus.read16(last + 0x28) & 0x80, 0);
                        let count = machine.bus.read32(TURN_STRUCT);
                        assert_eq!(count, 7);
                        for slot in 0..OTHER_SLOTS {
                            let unit = OTHER_UNITS + slot * SLOT_STRIDE;
                            let flags = machine.bus.read16(unit + 0x28);
                            let hp = machine.bus.read16(unit + 0x18);
                            if hp == 0 || flags & 0x8001 != 0x8001 {
                                continue;
                            }
                            let index = machine.bus.read8(unit + 0xfb);
                            let copies: Vec<_> = (0..count)
                                .map(|i| TURN_STRUCT + 4 + i * SLOT_STRIDE)
                                .filter(|&copy| {
                                    machine.bus.read8(copy + 0xfb) == index
                                        && machine.bus.read16(copy + 0x18) == hp
                                        && machine.bus.read16(copy + 0x28) == flags
                                })
                                .collect();
                            assert_eq!(copies.len(), 1);
                            if campaign_names.is_some_and(|names| machine.bus.read32(unit) == names[0]) {
                                let slot = machine.bus.read8(unit + 4);
                                assert_eq!(machine.bus.read8(copies[0] + 4), slot);
                                assert!(slot > gba_core::rom_data::metadata14::LAST_DIRECT_AUTHORED_ID);
                                assert!(campaign_guest.replace((unit, copies[0], slot)).is_none());
                                guest_snapshot = Some(machine.save_state().unwrap());
                            }
                            if trace_identity && guest.is_none() {
                                // Tag one live enemy and the deployed clan member
                                // after the game made its own turn copies.
                                let clan_copies: Vec<_> = (0..count)
                                    .map(|i| TURN_STRUCT + 4 + i * SLOT_STRIDE)
                                    .filter(|&copy| machine.bus.read8(copy + 0xfb) == machine.bus.read8(last + 0xfb))
                                    .collect();
                                assert_eq!(clan_copies.len(), 1);
                                machine.bus.write8(last + 4, CLAN_ID);
                                machine.bus.write8(clan_copies[0] + 4, CLAN_ID);
                                machine.bus.write8(unit + 4, GUEST_ID);
                                machine.bus.write8(copies[0] + 4, GUEST_ID);
                                guest = Some((unit, copies[0]));
                                assert_eq!(read_holders(&mut machine, guest.unwrap()), (GUEST_ID, GUEST_ID, count));
                                if let Some(paging) = &paging {
                                    assert!(paging.bind_released(&mut machine.bus, GUEST_ID, NEXT_GUEST)
                                        .unwrap_err().contains("live record"));
                                    machine.bus.write8(unit + 4, 0);
                                    assert!(paging.bind_released(&mut machine.bus, GUEST_ID, NEXT_GUEST)
                                        .unwrap_err().contains("guest cleanup"));
                                    machine.bus.write8(unit + 4, GUEST_ID);
                                }
                                guest_snapshot = Some(machine.save_state().unwrap());
                            }
                            machine.bus.write16(unit + 0x18, 0);
                            machine.bus.write16(copies[0] + 0x18, 0);
                            defeated_opponents += 1;
                        }
                        assert_eq!(defeated_opponents, 5);
                    }
                    0x0812_93f0 if started => {
                        if let Some(guest) = guest {
                            result_holders = Some(read_holders(&mut machine, guest));
                        }
                        resolved = true;
                    }
                    0x080a_2f70 if trace_identity && resolved => copy_back_after_results += 1,
                    _ => {}
                }
                machine.bus.frame_ready = false;
                let link = machine.cpu.regs[14];
                machine.step();
                if resolved && guest_clear.is_none() {
                    if let Some((unit, _)) = guest {
                        if machine.bus.read8(unit + 4) == 0 {
                            guest_clear = Some((pc, link, machine.bus.frames));
                        }
                    }
                }
            }
            assert_eq!(machine.bus.frames, end);
            if let Some(guest) = guest {
                let holders = read_holders(&mut machine, guest);
                if previous_holders != Some(holders) {
                    println!("Identity holders at input boundary frame {end}: {holders:?}");
                    previous_holders = Some(holders);
                }
            }
        }
    }
    assert!(selected && started && resolved);
    assert_eq!(defeated_opponents, 5);
    let context = enter_party(&mut machine);
    assert_eq!(machine.bus.read8(context + 0x095c), NEXT_CLAN_CAPACITY as u8);
    assert!(read(&mut machine, context + 0x7266, NEXT_CLAN_CAPACITY)
        .contains(&((NEXT_CLAN_CAPACITY - 1) as u8)));
    assert_eq!(machine.bus.read8(last + 4), if trace_identity { CLAN_ID } else { 1 });
    if let Some(guest) = guest {
        let results = result_holders.expect("results checkpoint");
        assert_eq!(results.0, GUEST_ID);
        let party = read_holders(&mut machine, guest);
        assert_eq!(party, (0, 0, 0));
        assert_eq!(copy_back_after_results, 0);
        let (writer, link, frame) = guest_clear.expect("guest cleared during the result sequence");
        println!("Identity holders at results entry: {results:?}");
        println!("Identity holders in Party: {party:?}");
        println!("Guest ID cleared at frame {frame}, guest PC {writer:08x}, LR {link:08x}");
        println!("Turn copy-back calls between results and world-map input completion: {copy_back_after_results}");
    }
    assert_eq!(machine.bus.read16(last + 0x28), 1);
    assert_eq!(machine.bus.read8(last + ABILITY), ability + 4);
    assert_eq!(machine.bus.read32(GIL), gil + 1600);
    assert_eq!(read(&mut machine, last + 0x2a, 10), equipment);
    // Giza adds one item 0x156 and ten items 0x16b to the fixture's bag.
    // Compare every other byte as well to detect changes outside the rewards.
    let mut rewarded_inventory = inventory;
    rewarded_inventory[0x4a] += 1;
    rewarded_inventory[0x5c8..0x5cc].copy_from_slice(&[0x6b, 0x01, 10, 0]);
    assert!(
        read(&mut machine, BAG, 0x624) == rewarded_inventory,
        "unexpected inventory change after the Giza Plains rewards"
    );
    if let Some(names) = campaign_names {
        let (live, turn, slot) = campaign_guest.expect("White Flowers constructed the first authored guest");
        assert_eq!(read_holders(&mut machine, (live, turn)), (0, 0, 0));
        let member = read(&mut machine, last, SLOT_STRIDE);
        let pack = machine.bus.asset_pack().unwrap().clone();
        enter_desert_peril(&mut machine);
        let next = (0..OTHER_SLOTS)
            .map(|index| OTHER_UNITS + index * SLOT_STRIDE)
            .find(|&unit| machine.bus.read32(unit) == names[1])
            .expect("Desert Peril constructed the second authored guest");
        assert_eq!(machine.bus.read8(next + 4), slot);
        let current_member = read(&mut machine, last, SLOT_STRIDE);
        // The second encounter initializes its own battle flags and actor index.
        assert_eq!(current_member[..0x28], member[..0x28]);
        assert_eq!(current_member[0x2a..0xf0], member[0x2a..0xf0]);
        let second = machine.save_state().unwrap();
        machine.load_state(&guest_snapshot.take().unwrap()).unwrap();
        assert_eq!(machine.bus.read32(live), names[0]);
        assert_eq!(machine.bus.read32(turn), names[0]);
        assert_eq!(machine.bus.read8(live + 4), slot);
        assert_eq!(machine.bus.read8(turn + 4), slot);
        machine.load_state(&second).unwrap();
        assert_eq!(machine.bus.read32(next), names[1]);
        assert_eq!(machine.bus.read8(next + 4), slot);
        assert!(Arc::ptr_eq(machine.bus.asset_pack().unwrap(), &pack));
        println!("White Flowers and Desert Peril reused guest slot {slot} in the same 9,999-character profile");
        if identity == GizaIdentity::CampaignSuspend {
            resume_desert_peril(&mut machine, next, names[1], slot);
        }
    }
    if let Some((guest, _)) = guest {
        let suspended = guest_snapshot.unwrap();
        if let Some(paging) = &paging {
            let story_name = metadata14::Catalog::from_rom(&rom).unwrap().decoded.records[1].byte00;
            let pinned = read(&mut machine, last, SLOT_STRIDE);
            assert_eq!(paging.binding(&mut machine.bus, GUEST_ID), Some(u16::from(GUEST_ID)));
            let name = check_followup_guest(&mut machine, last, guest, GUEST_ID, NEXT_NAME, &pinned);
            assert_eq!(paging.binding(&mut machine.bus, GUEST_ID), Some(NEXT_GUEST));
            assert_eq!(name, call(&mut machine, 0x0801_6648, [u32::from(story_name), 0, 0], 350_000));
            let next_state = machine.save_state().unwrap();
            assert!(machine.bus.set_asset_pack(None).is_err());
            machine.load_state(&suspended).unwrap();
            assert_eq!(paging.binding(&mut machine.bus, GUEST_ID), Some(u16::from(GUEST_ID)));
            assert_eq!(paging.binding(&mut machine.bus, CLAN_ID), Some(CLAN_LOGICAL_ID));
            assert_eq!(machine.bus.read8(guest + 4), GUEST_ID);
            assert_eq!(machine.bus.read8(last + 4), CLAN_ID);
            machine.load_state(&next_state).unwrap();
            assert_eq!(paging.binding(&mut machine.bus, GUEST_ID), Some(NEXT_GUEST));
            assert_eq!(machine.bus.read32(guest), name);
            println!("Encounter construction assigned logical ID {NEXT_GUEST} and name {NEXT_NAME} to released slot {GUEST_ID}");
        } else {
            check_giza_guest_reuse(&mut machine, &rom, last, guest, CLAN_ID, GUEST_ID, &suspended);
        }
    }
    println!("Member 50 returned to Party with 4 AP, and the clan received 1600 gil");
}

const WHITE_FLOWERS: u32 = 315;
const DESERT_PERIL: u32 = 35;
// With the direct byte IDs occupied, 66 referenced guests require paging.
const BACKGROUND_CAMPAIGN_GUESTS: usize = 64;

fn compile_campaign_guests(rom: &[u8]) -> Arc<AssetPack> {
    use crate::{assets, new_characters};
    use gba_core::rom_data::encounter_headers;
    use serde_json::{json, Map, Value};

    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    fs::create_dir(path.join("data")).unwrap();
    fs::write(path.join("mod.toml"), r#"id = "campaign"
api = 19
name = "Campaign guest reuse"
version = "1"
description = "White Flowers and Desert Peril"
clan_capacity = 50
"#).unwrap();
    let characters: Map<String, Value> = (new_characters::FIRST..=new_characters::LAST)
        .map(|id| (format!("{id:04}"), json!({ "key": format!("guest-{id}"), "template": 2, "name": format!("Guest {id}") })))
        .collect();
    fs::write(path.join("data/new_characters.json"), json!({
        "schema": new_characters::SCHEMA, "characters": characters
    }).to_string()).unwrap();
    let dataset = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
    let dataset_path = Path::new(&dataset);
    let dataset = assets::Dataset::open(dataset_path).unwrap();
    let background = (1..=encounter_headers::HEADER_COUNT)
        .filter(|&id| ![28, WHITE_FLOWERS as usize, DESERT_PERIL as usize].contains(&id)
            && dataset.battles.unit_count(id).is_some_and(|count| count > 0))
        .take(BACKGROUND_CAMPAIGN_GUESTS)
        .zip(300..)
        .map(|(battle, id)| (battle as u32, id));
    let battles: Map<String, Value> = [
        (WHITE_FLOWERS, new_characters::LAST - 1),
        (DESERT_PERIL, new_characters::LAST),
    ].into_iter().chain(background).map(|(battle, id)| (format!("{battle:04}"), json!({
        "units": { "01": {
            "character": format!("campaign:guest-{id}"),
            "abilities": [],
            "reaction": "none",
            "support": "none"
        }}
    }))).collect();
    fs::write(path.join("data/battles.json"), json!({
        "schema": gba_core::rom_data::battle_assets::SCHEMA, "battles": battles
    }).to_string()).unwrap();
    assert_eq!(battles.len(), BACKGROUND_CAMPAIGN_GUESTS + 2);
    let mut machine = Machine::new(rom.to_vec());
    let report = assets::attach(&mut machine, &[path.to_owned()], Some(dataset_path), false).unwrap();
    assert_eq!(
        report.lines().filter(|line| line.ends_with("(temporary encounter slot)")).count(),
        BACKGROUND_CAMPAIGN_GUESTS + 2,
    );
    machine.bus.asset_pack().unwrap().clone()
}

fn campaign_guest_names(machine: &Machine) -> [u32; 2] {
    use gba_core::rom_data::metadata14::LAST_AUTHORED_ID;

    let mut lookup = Machine::new(machine.bus.rom.to_vec());
    lookup.bus.set_asset_pack(machine.bus.asset_pack().cloned()).unwrap();
    lookup.bus.write8(LOCALE, 0);
    let first = crate::new_characters::name_entry(usize::from(LAST_AUTHORED_ID)) as u32
        + BACKGROUND_CAMPAIGN_GUESTS as u32 + 1;
    let names = [first, first + 1].map(|entry| call(&mut lookup, 0x0801_6648, [entry, 0, 0], 350_000));
    assert_ne!(names[0], 0);
    assert_ne!(names[1], 0);
    assert_ne!(names[0], names[1]);
    names
}

fn enter_desert_peril(machine: &mut Machine) {
    // Close Party, select Cyril, then open its ordinary pub mission board.
    party_input(machine, 2, 130);
    run_input(machine, 0x40, 51);
    run_input(machine, 0, 30);
    party_input(machine, 1, 453);
    party_input(machine, 1, 90);
    party_input(machine, 0x80, 40);
    party_input(machine, 1, 80);
    party_input(machine, 1, 90);
    // Inspect Desert Peril, accept it and leave the pub.
    for _ in 0..5 {
        party_input(machine, 1, 80);
    }
    party_input(machine, 1, 110);
    party_input(machine, 1, 80);
    for frames in [120, 100, 70] {
        party_input(machine, 2, frames);
    }
    party_input(machine, 1, 80);
    party_input(machine, 2, 80);
    // Move the cursor to Eluut Sands and enter the mission.
    for (keys, frames) in [(0x60, 31), (0, 4), (0x40, 51), (0, 28), (0x40, 7), (0, 27)] {
        run_input(machine, keys, frames);
    }
    party_input(machine, 1, 650);
    party_input(machine, 1, 150);
    party_input(machine, 1, 160);
}

fn resume_desert_peril(machine: &mut Machine, guest: u32, name: u32, slot: u8) {
    // Dismiss the opening banner, dialogue and deployment notices.
    for (key, frames) in [(1, 80), (1, 80), (1, 80), (2, 100), (4, 120), (2, 80)] {
        party_input(machine, key, frames);
    }
    for _ in 0..7 {
        party_input(machine, 1, 80);
    }
    // Select Montblanc beside the already deployed Marsh and confirm placement.
    for (key, frames) in [(0x10, 50), (1, 80), (1, 80), (1, 80), (8, 80), (1, 1950)] {
        party_input(machine, key, frames);
    }
    let before = machine.bus.save_data().unwrap().to_vec();
    party_probe(machine, "desert-player-turn");
    // Close the unit menu and select System → Save Now.
    for (key, frames) in [(2, 80), (8, 80), (0x40, 40), (1, 80), (1, 160), (1, 200)] {
        party_input(machine, key, frames);
    }
    party_probe(machine, "desert-save-result");
    assert!(machine.bus.save_data().unwrap() != before, "Save Now did not publish a suspend save");
    party_input(machine, 1, 1100);
    assert_ne!(machine.bus.read32(guest), name, "Save Now did not leave the live battle");
    party_probe(machine, "desert-title");
    // Skip the introduction, then open the title menu on Saved Game.
    party_input(machine, 8, 250);
    party_input(machine, 8, 80);
    party_probe(machine, "desert-title-menu");
    // Choose Resume Battle and confirm consumption of the suspend save.
    for (key, frames) in [(1, 100), (1, 160), (1, 120), (1, 80), (0x20, 30), (1, 700)] {
        party_input(machine, key, frames);
    }
    party_probe(machine, "desert-resumed-battle");
    assert_eq!(machine.bus.read32(guest), name);
    assert_eq!(machine.bus.read8(guest + 4), slot);
    println!("Resumed Desert Peril with the second authored guest at slot {slot}");
}

const GIZA_FOLLOWUP: u32 = 69;

fn compile_giza_followup(
    person: &gba_core::rom_data::metadata14::Record, logical_id: u16, extension: &mut Extension,
) -> Result<gba_core::rom_data::battle_assets::CompiledBattles, String> {
    use gba_core::rom_data::{
        ability_assets::Names, battle_assets::{Battle, PagedOpponent}, record_assets::Value,
    };
    let path = std::env::var_os("FFTA_CHARACTER_DATASET").ok_or("Missing European asset dataset")?;
    let dataset = crate::assets::Dataset::open(Path::new(&path))?;
    let ground = dataset.maps()?.edit(&Default::default()).map_err(|errors| errors.join("\n"))?;
    let names = Names { original: &dataset.ability_lists, edited: &dataset.ability_lists };
    let reference = "giza:second-guest";
    let unit = [
        ("character", Value::Text(reference.into())),
        ("abilities", Value::List(Vec::new())),
        ("reaction", Value::Text("none".into())),
        ("support", Value::Text("none".into())),
    ].into_iter().map(|(key, value)| (key.to_owned(), value)).collect();
    let battle = Battle { units: [("01".into(), unit)].into_iter().collect(), ..Default::default() };
    let [base_job, job] = person.selectors01_02;
    let paged = [(reference.into(), PagedOpponent { logical_id, base_job, job })].into_iter().collect();
    dataset.battles.build_with_paged_characters(
        &names, &ground, &[(GIZA_FOLLOWUP as usize, battle)].into_iter().collect(), &Default::default(), &paged, extension,
    ).map_err(|errors| errors.join("\n"))
}

fn add_giza_followup(
    rom: &[u8], guest_id: u8, extension: &mut Extension, segments: &mut Vec<asset_pack::Segment>,
) -> Result<u32, String> {
    use gba_core::rom_data::{encounter_headers, encounter_unit_templates};
    const ROM: u32 = 0x0800_0000;
    let header = encounter_headers::INDEX_ORIGIN + GIZA_FOLLOWUP * encounter_headers::HEADER_BYTES as u32;
    let stock_pointer = u32::from_le_bytes(rom[header as usize + 4..header as usize + 8].try_into().unwrap());
    let stock_offset = (stock_pointer - ROM) as usize;
    let mut descriptor = rom[stock_offset..stock_offset + encounter_unit_templates::RECORD_BYTES].to_vec();
    descriptor[0] = guest_id;
    let pointer = ROM + extension.add(segments, descriptor)?;
    segments.extend([
        asset_pack::Segment { offset: header, bytes: 1u16.to_le_bytes().into() },
        asset_pack::Segment { offset: header + 4, bytes: pointer.to_le_bytes().into() },
    ]);
    Ok(pointer)
}

fn check_followup_guest(
    machine: &mut Machine, clan: u32, guest: u32, guest_id: u8, story_name: u16, clan_before: &[u8],
) -> u32 {
    const BUILD_ENCOUNTER_UNITS: u32 = 0x0812_91f8;
    const AFTER_CONSTRUCTOR: u32 = 0x0812_9240;
    const STORY_NAME: u32 = 0x0801_6648;
    machine.bus.write16(0x0400_0208, 0);
    // The following scene setup expects a fresh battle context. This probe
    // starts from the returned Party state and ends at unit construction.
    run_prefix(machine, BUILD_ENCOUNTER_UNITS, AFTER_CONSTRUCTOR, &[(0, GIZA_FOLLOWUP)]);
    assert_eq!(call(machine, LOOKUP, [u32::from(guest_id), 0, 0], 350_000), guest);
    let name = call(machine, STORY_NAME, [u32::from(story_name), 0, 0], 350_000);
    assert_eq!(machine.bus.read32(guest), name);
    assert_eq!(read(machine, clan, SLOT_STRIDE), clan_before);
    name
}

fn add_test_story_name(
    rom: &[u8], entry: u16, stock_name: usize, extension: &mut Extension, segments: &mut Vec<asset_pack::Segment>,
) -> Result<(), String> {
    use gba_core::rom_data::text_short::{ENTRY_COUNT, TABLES};
    let start = TABLES[0] as usize;
    let mut pointers = rom[start..start + ENTRY_COUNT * 4].to_vec();
    let fallback: [u8; 4] = pointers[8..12].try_into().unwrap();
    let expected: [u8; 4] = pointers[stock_name * 4..stock_name * 4 + 4].try_into().unwrap();
    for _ in ENTRY_COUNT..usize::from(entry) {
        pointers.extend(fallback);
    }
    pointers.extend(expected);
    let root = 0x0800_0000 + extension.add(segments, pointers)?;
    for offset in [0x166a4, 0xcd8d0] {
        segments.push(asset_pack::Segment { offset, bytes: root.to_le_bytes().into() });
    }
    Ok(())
}

fn check_giza_guest_reuse(
    machine: &mut Machine, rom: &[u8], clan: u32, guest: u32, clan_id: u8, guest_id: u8, suspended: &[u8],
) {
    use gba_core::rom_data::metadata14;
    const ROM: u32 = 0x0800_0000;
    let rows = metadata14::Catalog::from_rom(rom).unwrap().decoded;
    let clan_row = rows.records[0].source_bytes();
    let guest_row = rows.records[1].source_bytes();
    assert_ne!(clan_row[0], guest_row[0]);
    let table_literal = ROM + metadata14::REFERENCES[0].1;
    let table = machine.bus.read32(table_literal);
    let guest_row_address = table + u32::from(guest_id) * metadata14::RECORD_BYTES as u32;
    assert_eq!(machine.bus.read8(guest_row_address), clan_row[0]);
    assert_eq!(machine.bus.read8(guest + 4), 0);
    let clan_before = read(machine, clan, SLOT_STRIDE);
    let first = machine.bus.asset_pack().unwrap().clone();

    let second = fifty_pack(rom, |hash, extension| {
        let mut segments = clan_roster_assets::build_fifty_party(hash, extension)?;
        let changes = [(clan_id, clan_row), (guest_id, guest_row)].into_iter().collect();
        segments.extend(rows.build_relocated(hash, &changes, extension)?);
        add_giza_followup(rom, guest_id, extension, &mut segments)?;
        Ok(segments)
    });
    // Both overlays keep their persistent rows and extension addresses.
    // Switching them here models the lifetime boundary observed above.
    machine.bus.set_asset_pack(Some(second)).unwrap();
    assert_eq!(machine.bus.read32(table_literal), table);
    assert_eq!(machine.bus.read8(guest_row_address), guest_row[0]);
    let name = check_followup_guest(machine, clan, guest, guest_id, u16::from(guest_row[0]), &clan_before);
    println!("Encounter {GIZA_FOLLOWUP} constructed a second identity at guest ID {guest_id}, with clan ID {clan_id} pinned");

    // Both records can use the same byte, so an old snapshot must only
    // recover under the overlay that supplied its guest definition.
    assert!(machine.load_state(suspended).unwrap_err().contains("other modified assets"));
    assert_eq!(machine.bus.read32(guest), name);
    machine.bus.set_asset_pack(Some(first)).unwrap();
    machine.load_state(suspended).unwrap();
    assert_eq!(machine.bus.read8(guest_row_address), clan_row[0]);
    assert_eq!(machine.bus.read8(guest + 4), guest_id);
    assert_eq!(machine.bus.read8(clan + 4), clan_id);
    println!("The suspended first encounter refused the second overlay and loaded with its original slot binding");
}

#[test]
#[ignore = "requires the private European ROM and IN-08 world-map fixture"]
fn european_party_icons_and_dismissal_use_the_twenty_seventh_member() {
    const EXTRA_TILES: std::ops::Range<usize> = 0x10080..0x10800;
    const LABELS: std::ops::Range<usize> = 0x17b00..0x18000;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let snapshot = fs::read(std::env::var_os("FFTA_CLAN_PARTY_STATE").unwrap()).unwrap();
    let pack = fifty_pack(&rom, |hash, extension| {
        let mut segments = clan_roster_assets::build(hash, extension)?;
        segments.extend(clan_roster_assets::build_party_counter(hash, CAPACITY, extension)?);
        Ok(segments)
    });
    let load = |expanded| {
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &snapshot).unwrap();
        if expanded {
            clan_save_assets::prepare_workspace(&mut machine.bus).unwrap();
            machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
        }
        machine.bus.write8(0x0200_20e4, 0x80);
        machine
    };
    let mut stock = load(false);
    let context = enter_party(&mut stock);
    assert_eq!(u32::from(stock.bus.read8(context + 0x095c)), CLAN_SLOTS);
    party_probe(&stock, "stock");
    let stock_graphics = stock.bus.vram[0x10000..0x18000].to_vec();
    let stock_labels = stock.bus.vram[LABELS].to_vec();
    party_input(&mut stock, 2, 130);
    let map_tiles = stock.bus.vram[EXTRA_TILES].to_vec();

    let mut unchanged_size = load(true);
    assert!(unchanged_size.bus.code_changed(0x0808_a920));
    assert!(unchanged_size.bus.code_changed(0x0807_5194));
    let context = enter_party(&mut unchanged_size);
    party_probe(&unchanged_size, "24-of-27");
    let partial = visible_party_counter(&unchanged_size, 0);
    assert_eq!(
        u32::from(unchanged_size.bus.read8(context + 0x095c)),
        CLAN_SLOTS
    );
    for range in [0x10000..0x13f00, 0x15300..0x18000] {
        assert_eq!(
            unchanged_size.bus.vram[range.clone()],
            stock_graphics[range.start - 0x10000..range.end - 0x10000]
        );
    }

    let mut expanded = load(true);
    let inventory = read(&mut expanded, BAG, 0x624);
    for slot in CLAN_SLOTS..CAPACITY {
        let source = ROSTER + (slot - CLAN_SLOTS + 1) * SLOT_STRIDE;
        let target = ROSTER + slot * SLOT_STRIDE;
        let mut unit = read(&mut expanded, source, SLOT_STRIDE);
        assert_ne!(unit[4], 0);
        unit[4] = 1;
        unit[9] = (slot + 23) as u8;
        unit[0x28..0x34].fill(0);
        put(&mut expanded, target, &unit);
    }
    let context = enter_party(&mut expanded);
    assert_eq!(u32::from(expanded.bus.read8(context + 0x095c)), CAPACITY);
    party_probe(&expanded, "27-of-27");
    let full = visible_party_counter(&expanded, 0);
    check_party_position(&expanded, 0, &[0o57575, 0o26227]); // #1
    assert_ne!(full, partial);
    assert_eq!(expanded.bus.vram[LABELS], stock_labels);
    let extra_icons = expanded.bus.vram[EXTRA_TILES].to_vec();
    for icon in extra_icons.chunks_exact(640) {
        assert!(icon.iter().any(|&byte| byte != 0));
    }
    for _ in 0..6 {
        party_input(&mut expanded, 0x80, 40);
    }
    for _ in 0..2 {
        party_input(&mut expanded, 0x10, 30);
    }
    let last = (CAPACITY - 1) as u8;
    let last_unit = ROSTER + u32::from(last) * SLOT_STRIDE;
    assert_eq!(expanded.bus.read8(context + 0x986), last);
    assert_eq!(expanded.bus.read8(context + 0x987), last);
    assert_eq!(expanded.bus.read32(context + 0x1d10), last_unit);
    check_party_position(&expanded, 152, &[0o57575, 0o71747, 0o71222]); // #27
    party_probe(&expanded, "member-27");
    assert_eq!(expanded.bus.vram[EXTRA_TILES], extra_icons);
    assert_eq!(expanded.bus.vram[LABELS], stock_labels);
    assert!(expanded.bus.oam.chunks_exact(8).any(|entry| {
        let attr0 = u16::from_le_bytes([entry[0], entry[1]]);
        let attr2 = u16::from_le_bytes([entry[4], entry[5]]);
        attr0 & 0x0300 != 0x0200 && attr0 & 0xff < 160 && (0x2c..0x40).contains(&(attr2 & 0x03ff))
    }));

    party_input(&mut expanded, 1, 100);
    assert_eq!(expanded.bus.read32(context + 0x1d10), last_unit);
    for _ in 0..3 {
        party_input(&mut expanded, 0x80, 20);
    }
    party_input(&mut expanded, 1, 50);
    party_input(&mut expanded, 0x20, 30);
    party_input(&mut expanded, 1, 200);
    party_input(&mut expanded, 1, 160);
    assert_eq!(expanded.bus.read8(context + 0x095c), last);
    assert_eq!(expanded.bus.read8(last_unit + 4), 0);
    party_probe(&expanded, "26-of-27");
    assert_ne!(visible_party_counter(&expanded, 152), full);
    assert_eq!(read(&mut expanded, BAG, 0x624), inventory);
    party_input(&mut expanded, 2, 130);
    assert!(party_counter_pixels(&expanded).is_none());
    assert_eq!(expanded.bus.vram[EXTRA_TILES], map_tiles);
    println!("Party rendered and dismissed the 27th member and restored the world-map tiles");
}

#[test]
#[ignore = "requires the private European ROM and IN-08 world-map fixture"]
fn european_party_icons_and_dismissal_use_the_fiftieth_member() {
    use clan_save_assets::{FIFTY_PARTY_ICONS, NEXT_CLAN_CAPACITY, PARTY_ICON_BYTES};
    use gba_core::rom_data::clan_fifty_save::prepare_cartridge;

    const LABELS: std::ops::Range<usize> = 0x17b00..0x18000;
    const MAP_TILES: std::ops::Range<usize> = 0x10080..0x10800;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let snapshot = fs::read(std::env::var_os("FFTA_CLAN_PARTY_STATE").unwrap()).unwrap();
    let load = || {
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &snapshot).unwrap();
        machine.bus.write8(0x0200_20e4, 0x80);
        machine
    };
    let mut stock = load();
    enter_party(&mut stock);
    let labels = stock.bus.vram[LABELS].to_vec();
    party_input(&mut stock, 2, 130);
    let map_tiles = stock.bus.vram[MAP_TILES].to_vec();
    let mut machine = load();
    let original_flash = machine.bus.save_data().unwrap().to_vec();
    let mut fresh = Machine::new(rom.clone());
    prepare_cartridge(&mut fresh.bus).unwrap();
    fresh.bus.load_cartridge_save(&original_flash).unwrap();
    clan_save_assets::prepare_workspace_for_capacity(&mut machine.bus, NEXT_CLAN_CAPACITY).unwrap();
    machine.bus.flash = fresh.bus.flash.take();
    let pack = fifty_pack(&rom, |hash, extension| {
        let mut segments = clan_roster_assets::build_fifty_party(hash, extension)?;
        segments.extend(clan_roster_assets::build_party_counter(hash, NEXT_CLAN_CAPACITY, extension)?);
        Ok(segments)
    });
    machine.bus.set_asset_pack(Some(pack)).unwrap();

    let last = NEXT_CLAN_CAPACITY - 1;
    let last_unit = ROSTER + last * SLOT_STRIDE;
    let inventory = read(&mut machine, BAG, 0x624);
    for slot in CLAN_SLOTS..NEXT_CLAN_CAPACITY {
        let source = ROSTER + (1 + (slot - CLAN_SLOTS) % 23) * SLOT_STRIDE;
        let mut unit = read(&mut machine, source, SLOT_STRIDE);
        assert_ne!(unit[4], 0);
        unit[4] = 1;
        unit[9] = (slot + 23) as u8;
        unit[0x28..0x34].fill(0);
        put(&mut machine, ROSTER + slot * SLOT_STRIDE, &unit);
    }

    let context = enter_party(&mut machine);
    assert_eq!(u32::from(machine.bus.read8(context + 0x095c)), NEXT_CLAN_CAPACITY);
    party_probe(&machine, "50-of-50");
    let full = visible_party_counter(&machine, 0);
    check_party_position(&machine, 0, &[0o57575, 0o26227]); // #1
    assert_eq!(machine.bus.vram[LABELS], labels);
    let icon = read(&mut machine, FIFTY_PARTY_ICONS + last * PARTY_ICON_BYTES, PARTY_ICON_BYTES);
    assert!(icon.iter().any(|&byte| byte != 0));
    for _ in 0..12 {
        party_input(&mut machine, 0x80, 40);
    }
    party_input(&mut machine, 0x10, 30);
    assert_eq!(u32::from(machine.bus.read8(context + 0x986)), last);
    assert_eq!(u32::from(machine.bus.read8(context + 0x987)), last);
    assert_eq!(machine.bus.read32(context + 0x1d10), last_unit);
    check_party_position(&machine, 152, &[0o57575, 0o74717, 0o75557]); // #50
    party_probe(&machine, "member-50");
    let sprite_base = machine.bus.read32(0x0300_0e34);
    let last_sprite = sprite_base + (last + 3) * 28;
    assert_ne!(machine.bus.read8(last_sprite + 13), 0);
    let tile = machine.bus.read16(last_sprite + 22);
    assert_eq!(tile, 0x94);
    let offset = 0x10000 + usize::from(tile) * 32;
    assert_eq!(machine.bus.vram[offset..offset + icon.len()], icon);
    assert_eq!(machine.bus.vram[LABELS], labels);

    party_input(&mut machine, 1, 100);
    assert_eq!(machine.bus.read32(context + 0x1d10), last_unit);
    for _ in 0..3 {
        party_input(&mut machine, 0x80, 20);
    }
    party_input(&mut machine, 1, 50);
    party_input(&mut machine, 0x20, 30);
    party_input(&mut machine, 1, 200);
    party_input(&mut machine, 1, 160);
    assert_eq!(u32::from(machine.bus.read8(context + 0x095c)), last);
    assert_eq!(machine.bus.read8(last_unit + 4), 0);
    party_probe(&machine, "49-of-50");
    assert_ne!(visible_party_counter(&machine, 152), full);
    assert_eq!(read(&mut machine, BAG, 0x624), inventory);
    party_input(&mut machine, 2, 130);
    assert!(party_counter_pixels(&machine).is_none());
    assert_eq!(machine.bus.vram[MAP_TILES], map_tiles);
    println!("Party rendered and dismissed member 50, preserving inventory and restoring map tiles");
}

#[test]
#[ignore = "requires the private European ROM and DS-01 dispatch fixture"]
fn european_mission_return_awards_ap_to_member_twenty_seven() {
    const ORIGINAL_UNIT: u32 = CLAN_UNITS + 2 * SLOT_STRIDE;
    const EXTRA_UNIT: u32 = ROSTER + (CAPACITY - 1) * SLOT_STRIDE;
    const MISSION: u32 = 0x16;
    const FLAGS: u32 = 0x28;
    const AWAY: u16 = 4;
    const THROW_AP: u32 = 0x40 + 47;
    const BAG_BYTES: u32 = 0x624;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let snapshot = fs::read(std::env::var_os("FFTA_CLAN_DISPATCH_STATE").unwrap()).unwrap();
    let pack = clan_pack(&rom);
    let load = |expanded| {
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &snapshot).unwrap();
        assert_eq!(machine.bus.read16(ORIGINAL_UNIT + MISSION), 182);
        assert_eq!(machine.bus.read16(ORIGINAL_UNIT + FLAGS) & AWAY, AWAY);
        if expanded {
            let returning = read(&mut machine, ORIGINAL_UNIT, SLOT_STRIDE);
            let mut available = read(&mut machine, CLAN_UNITS, SLOT_STRIDE);
            available[4] = 1;
            available[0x16..0x18].fill(0);
            available[0x28..0x2a].fill(0);
            clan_save_assets::prepare_workspace(&mut machine.bus).unwrap();
            machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
            assert!(machine.bus.code_changed(0x0804_8904));
            assert!(machine.bus.code_changed(0x080d_2b4c));
            for slot in 0..CAPACITY - 1 {
                let address = ROSTER + slot * SLOT_STRIDE;
                if address == ROSTER + 2 * SLOT_STRIDE || machine.bus.read8(address + 4) == 0 {
                    put(&mut machine, address, &available);
                }
            }
            put(&mut machine, EXTRA_UNIT, &returning);
        }
        machine
    };

    let return_from_mission = |machine: &mut Machine, unit: u32| {
        let name = machine.bus.read32(unit);
        // A 50 AP reward masters Throw when it starts at 60 AP.
        machine.bus.write8(unit + THROW_AP, 6);
        for (key, frames) in [(0, 30), (0x10, 22), (0, 3), (0x40, 8), (0, 5)] {
            run_input(machine, key, frames);
        }
        party_input(machine, 1, 130);
        for _ in 0..11 {
            party_input(machine, 1, 230);
            if machine.bus.read16(unit + MISSION) == 0 {
                break;
            }
        }
        assert_eq!(machine.bus.read8(unit + THROW_AP), 0x8a);
        assert_eq!(machine.bus.read16(unit + MISSION), 0);
        assert_eq!(machine.bus.read16(unit + FLAGS) & AWAY, 0);
        assert_eq!(machine.bus.read32(unit), name);
    };

    let mut stock = load(false);
    let original_bag = read(&mut stock, BAG, BAG_BYTES);
    return_from_mission(&mut stock, ORIGINAL_UNIT);
    let rewarded_bag = read(&mut stock, BAG, BAG_BYTES);
    assert_ne!(rewarded_bag, original_bag);

    let mut expanded = load(true);
    let neighbors = ROSTER + CLAN_SLOTS * SLOT_STRIDE;
    let before = read(&mut expanded, neighbors, 2 * SLOT_STRIDE);
    assert_eq!(read(&mut expanded, BAG, BAG_BYTES), original_bag);
    return_from_mission(&mut expanded, EXTRA_UNIT);
    assert_eq!(read(&mut expanded, neighbors, 2 * SLOT_STRIDE), before);
    assert_eq!(read(&mut expanded, BAG, BAG_BYTES), rewarded_bag);
    for slot in 0..CAPACITY {
        assert_ne!(expanded.bus.read8(ROSTER + slot * SLOT_STRIDE + 4), 0);
    }
    println!("Member 27 received the original EUR mission reward and cleared the away status");
}

#[test]
#[ignore = "requires the private European ROM and DS-01 and DS-19 fixtures"]
fn european_pub_and_recruit_reach_member_twenty_seven() {
    const LAST: u32 = ROSTER + (CAPACITY - 1) * SLOT_STRIDE;
    const GIL: u32 = GAME + 0x1f64;
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = clan_pack(&rom);
    let load = |fixture: &str, occupied: u32, template: u32| {
        let snapshot = fs::read(std::env::var_os(fixture).unwrap()).unwrap();
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &snapshot).unwrap();
        let mut unit = read(&mut machine, CLAN_UNITS + template * SLOT_STRIDE, SLOT_STRIDE);
        assert_ne!(unit[4], 0);
        unit[4] = 1;
        unit[0x16..0x18].fill(0);
        unit[0x28..0x2a].fill(0);
        clan_save_assets::prepare_workspace(&mut machine.bus).unwrap();
        machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
        for slot in 0..occupied {
            let address = ROSTER + slot * SLOT_STRIDE;
            if machine.bus.read8(address + 4) == 0 {
                unit[9] = (20 + slot) as u8;
                put(&mut machine, address, &unit);
            }
        }
        machine
    };

    let mut recruit = load("FFTA_CLAN_DISPATCH_STATE", CAPACITY - 1, 0);
    assert_eq!(recruit.bus.read8(LAST + 4), 0);
    recruit.bus.write8(CLAN_UNITS + 2 * SLOT_STRIDE + 0x40 + 47, 6);
    for (key, frames) in [(0, 30), (0x10, 22), (0, 3), (0x40, 8), (0, 5)] {
        run_input(&mut recruit, key, frames);
    }
    // The post-mission recruit offer depends on the fixture's timing.
    // Replay the ordinary menu to the accepted recruit, keeping slot 27 open.
    party_input(&mut recruit, 1, 1300);
    for _ in 0..10 {
        party_input(&mut recruit, 1, 230);
        if recruit.bus.read8(LAST + 4) != 0 {
            break;
        }
    }
    assert_eq!(recruit.bus.read8(LAST + 4), 1);
    for slot in 0..CAPACITY {
        assert_ne!(recruit.bus.read8(ROSTER + slot * SLOT_STRIDE + 4), 0);
    }

    let mut pub_menu = load("FFTA_CLAN_PUB_STATE", CAPACITY, 2);
    let gil = pub_menu.bus.read32(GIL);
    let bag = read(&mut pub_menu, BAG, 0x624);
    run_input(&mut pub_menu, 0, 40);
    for (key, pause) in [(1, 65), (1, 85), (0x80, 20), (1, 100), (1, 85)] {
        party_input(&mut pub_menu, key, pause);
    }
    for _ in 0..5 {
        party_input(&mut pub_menu, 0x80, 25);
    }
    for pause in [85, 85, 100, 85] {
        party_input(&mut pub_menu, 1, pause);
    }
    let context = pub_menu.bus.read32(0x0200_f448);
    let choices = u32::from(pub_menu.bus.read8(context + 0x11a8));
    assert_eq!(choices, CAPACITY - 2);
    assert_eq!(pub_menu.bus.read32(DISPATCH_POINTERS + (choices - 1) * 4), LAST);
    for _ in 1..choices {
        party_input(&mut pub_menu, 0x80, 18);
    }
    party_input(&mut pub_menu, 1, 100);
    assert_eq!(pub_menu.bus.read32(context + 0x1454), LAST);
    for (key, pause) in [(0x20, 30), (1, 160), (1, 130), (1, 200), (1, 190)] {
        party_input(&mut pub_menu, key, pause);
    }
    assert_eq!(pub_menu.bus.read16(LAST + 0x16), 182);
    assert_eq!(pub_menu.bus.read16(LAST + 0x28) & 4, 4);
    assert_eq!(pub_menu.bus.read32(GIL), gil - 600);
    assert_eq!(read(&mut pub_menu, BAG, 0x624), bag);
    println!("Actual recruitment filled slot 27, and the pub dispatched member 27 for 600 gil");
}

#[test]
#[ignore = "requires the private exact European ROM"]
fn european_clan_workspace_and_flash_transport_preserve_twenty_seven_units() {
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let pack = build_clan_pack(&rom, true);
    let mut machine = Machine::new(rom.clone());
    machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
    assert!(machine.bus.expanded_clan());
    assert!(machine.bus.code_changed(0x0804_7ac4));
    assert!(machine.bus.code_changed(0x0806_01f8));
    assert!(machine.bus.code_changed(0x080c_d820));
    assert!(machine.bus.code_changed(0x0805_65e8));
    assert!(machine.bus.code_changed(0x0806_a3f8));
    assert!(machine.bus.code_changed(0x0807_4648));
    assert!(machine.bus.code_changed(0x0809_5ea0));
    boot(&mut machine);
    machine.bus.write8(LOCALE, 0);
    call(&mut machine, 0x0800_97f0, [0; 3], 750_000);
    let starter = read(&mut machine, CLAN_UNITS, SLOT_STRIDE);
    let guards: Vec<_> = (0..64).map(|v| ((v * 53) % 211) as u8).collect();
    put(&mut machine, ROSTER + CAPACITY * SLOT_STRIDE, &guards);
    let pristine_bag = read(&mut machine, BAG, 0x624);
    for slot in 0..CAPACITY {
        put(
            &mut machine,
            ROSTER + slot * SLOT_STRIDE,
            &vec![0; SLOT_STRIDE as usize],
        );
    }
    let place = |slot| ROSTER + slot * SLOT_STRIDE;
    for slot in 0..CLAN_SLOTS {
        put(&mut machine, place(slot), &starter);
        machine
            .bus
            .write8(place(slot) + 4, if slot == 0 { 2 } else { 1 });
        machine.bus.write8(place(slot) + 9, 10);
    }

    assert_eq!(call(&mut machine, COUNT, [0; 3], 8000), 23);
    let add_member = |machine: &mut Machine, id, level, slot| {
        assert_eq!(call(machine, FIND_EMPTY, [0; 3], 4000), place(slot));
        let mut descriptor = [0; 48];
        descriptor[0] = id;
        descriptor[3] = level;
        put(machine, DESC, &descriptor);
        call(machine, INITIALIZE, [place(slot), DESC, 0], 350_000);
        assert_eq!(machine.bus.read8(place(slot) + 4), id);
        assert_eq!(machine.bus.read8(place(slot) + 9), level);
    };
    for (slot, (id, level)) in [(92, 35), (89, 36), (94, 37)].into_iter().enumerate() {
        add_member(&mut machine, id, level, 24 + slot as u32);
    }
    assert_eq!(call(&mut machine, FIND_EMPTY, [0; 3], 4000), 0);
    assert_eq!(call(&mut machine, COUNT, [0; 3], 8000), 26);
    assert_eq!(call(&mut machine, AVERAGE_LEVEL, [0; 3], 8000), 12);
    assert_eq!(call(&mut machine, LOOKUP, [94, 0, 0], 4000), place(26));
    machine.bus.write8(OTHER_UNITS + 4, 94);
    assert_eq!(call(&mut machine, LOOKUP, [94, 0, 0], 4000), OTHER_UNITS);
    machine.bus.write8(OTHER_UNITS + 4, 0);

    let last = read(&mut machine, place(26), SLOT_STRIDE);
    machine.bus.write8(place(25) + 4, 0);
    call(&mut machine, COMPACT, [0; 3], 180_000);
    assert_eq!(read(&mut machine, place(25), SLOT_STRIDE), last);
    assert_eq!(machine.bus.read8(place(26) + 4), 0);
    add_member(&mut machine, 89, 36, 26);
    assert_eq!(read(&mut machine, BAG, 0x624), pristine_bag);
    assert_eq!(
        read(&mut machine, ROSTER + CAPACITY * SLOT_STRIDE, 64),
        guards
    );
    println!(
        "27-member admission, count, lookup, average level, compaction and bag/array bounds passed"
    );

    let snapshot = machine.save_state().unwrap();
    let mut restored_snapshot = Machine::new(rom.clone());
    restored_snapshot
        .bus
        .set_asset_pack(Some(pack.clone()))
        .unwrap();
    restored_snapshot.load_state(&snapshot).unwrap();
    assert_eq!(
        read(&mut restored_snapshot, place(CLAN_SLOTS), 3 * SLOT_STRIDE),
        read(&mut machine, place(CLAN_SLOTS), 3 * SLOT_STRIDE)
    );
    assert_ne!(
        restored_snapshot.bus.read32(BAG),
        restored_snapshot.bus.read32(place(CLAN_SLOTS))
    );
    assert!(Machine::new(rom.clone()).load_state(&snapshot).is_err());

    // These are the game's two menu-index builders. Give them a separate
    // output so slot 25 never overlaps the adjacent progression pointer.
    const STOCK_LIST: u32 = 0x0201_f518;
    const PROGRESS: u32 = STOCK_LIST + CLAN_SLOTS;
    let stock_list = read(&mut machine, STOCK_LIST, CLAN_SLOTS);
    let progress_pointer = machine.bus.read32(PROGRESS);
    let indices: Vec<_> = (0..CAPACITY as u8).collect();
    put(&mut machine, MENU_LIST - 1, &guards[..1]);
    put(&mut machine, MENU_LIST + CAPACITY, &guards[..1]);
    for (entry, args) in [
        (0x0804_7ac4, [MENU_LIST, POINTERS, POINTERS + 4]),
        (0x0804_7b5c, [MENU_LIST, POINTERS + 4, 0]),
    ] {
        for slot in 0..CAPACITY {
            machine.bus.write16(place(slot) + 0x28, 0x80);
        }
        assert_eq!(call(&mut machine, entry, args, 8_000), CAPACITY);
        assert_eq!(read(&mut machine, MENU_LIST, CAPACITY), indices);
        assert_eq!(read(&mut machine, STOCK_LIST, CLAN_SLOTS), stock_list);
        assert_eq!(machine.bus.read32(PROGRESS), progress_pointer);
        assert_eq!(machine.bus.read8(MENU_LIST - 1), guards[0]);
        assert_eq!(machine.bus.read8(MENU_LIST + CAPACITY), guards[0]);
    }
    println!("Both menu index builders reached 27 without changing the progress pointer");

    let names: Vec<_> = (CLAN_SLOTS..CAPACITY)
        .map(|slot| {
            let unit = place(slot);
            let before = machine.bus.read32(unit);
            let index = call(&mut machine, 0x080c_db54, [unit, 0, 0], 180_000);
            assert_ne!(index, 0);
            (unit, before, index)
        })
        .collect();
    call(&mut machine, 0x080c_d820, [1, 0, 0], 1_000_000);
    machine.bus.write8(LOCALE, 1);
    for &(unit, before, index) in &names {
        let translated = call(&mut machine, 0x0801_6648, [index, 0, 0], 8_000);
        assert_ne!(translated, before);
        assert_eq!(machine.bus.read32(unit), translated);
    }
    call(&mut machine, 0x080c_d820, [0, 0, 0], 1_000_000);
    machine.bus.write8(LOCALE, 0);
    for &(unit, before, _) in &names {
        assert_eq!(machine.bus.read32(unit), before);
    }
    println!("Changing languages rebinds the names of all three additional clan members");

    put(&mut machine, LIST - 16, &guards[..16]);
    put(&mut machine, LIST + CAPACITY, &guards[..16]);
    for mode in [
        0u32, 1, 2, 3, 4, 5, 6, 0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86,
    ] {
        call(&mut machine, ORDERED_ROSTER, [mode, LIST, 0], 350_000);
        let mut order = read(&mut machine, LIST, CAPACITY);
        order.sort_unstable();
        assert_eq!(order, indices, "sort mode {mode}");
        assert_eq!(read(&mut machine, LIST - 16, 16), guards[..16]);
        assert_eq!(read(&mut machine, LIST + CAPACITY, 16), guards[..16]);
    }
    put(&mut machine, POINTERS - 16, &guards[..16]);
    put(&mut machine, POINTERS + CAPACITY * 4, &guards[..16]);
    for i in 0..CAPACITY {
        machine.bus.write16(place(i) + 0x28, 0);
    }
    machine.bus.write8(0x0200_20e4, 0x80);
    let count = call(&mut machine, DISPATCH_LIST, [0, POINTERS, LIST], 350_000);
    assert_eq!(count, CAPACITY - 1);
    let selected: Vec<_> = (0..count)
        .map(|i| machine.bus.read32(POINTERS + i * 4))
        .collect();
    assert!(
        selected.contains(&place(24))
            && selected.contains(&place(25))
            && selected.contains(&place(26))
    );
    assert_eq!(read(&mut machine, POINTERS - 16, 16), guards[..16]);
    assert_eq!(
        read(&mut machine, POINTERS + CAPACITY * 4, 16),
        guards[..16]
    );
    println!("All 14 ordering choices and the dispatch candidate list reached the extra slots");
    check_dispatch_context(&mut machine, place(CAPACITY - 1), CAPACITY);

    // The guest calls the usual save path; the wrapper stages the extra rows.
    let old_range = read(&mut machine, ROSTER, CLAN_SLOTS * SLOT_STRIDE);
    let transfer_guard = TRANSFER + 0x4004;
    put(&mut machine, transfer_guard, &guards);
    const WORN: u32 = 0x2a;
    const REMOVED_ITEM: u16 = 601;
    let mut expectations = Vec::new();
    for kind in 0..=2 {
        for index in 0..CAPACITY - CLAN_SLOTS {
            let at = place(CLAN_SLOTS + index);
            machine.bus.write8(at + 9, (kind * 10 + index + 20) as u8);
        }
        let bytes = machine.bus.save_data().unwrap().to_vec();
        if kind == 0 {
            machine.bus.write16(place(CLAN_SLOTS) + WORN, REMOVED_ITEM);
        }
        let mut roster = read(
            &mut machine,
            place(CLAN_SLOTS),
            (CAPACITY - CLAN_SLOTS) * SLOT_STRIDE,
        );
        if kind == 0 {
            roster[WORN as usize..WORN as usize + 2].fill(0);
        }
        machine.bus.write16(0x0400_0208, 1);
        assert_eq!(
            call(&mut machine, WRITE_SAVE, [kind, GAME, 0], 16_000_000),
            1
        );
        let current = machine.bus.save_data().unwrap();
        assert_eq!(current.len(), 65536);
        let changed = bytes
            .chunks_exact(4096)
            .zip(current.chunks_exact(4096))
            .filter(|(l, r)| l != r)
            .count();
        assert_eq!(
            changed, 4,
            "slot {kind} should use the existing four sectors"
        );
        assert_eq!(read(&mut machine, transfer_guard, 64), guards);
        expectations.push(roster);
        machine.bus.write16(place(CLAN_SLOTS) + WORN, 0);
    }
    let bytes = machine.bus.save_data().unwrap().to_vec();
    let mut restored = Machine::new(rom.clone());
    restored.bus.set_asset_pack(Some(pack.clone())).unwrap();
    restored.bus.load_cartridge_save(&bytes).unwrap();
    boot(&mut restored);
    put(&mut restored, transfer_guard, &guards);
    for (kind, extra) in expectations.iter().enumerate() {
        assert_eq!(
            call(&mut restored, LOAD_SAVE, [kind as u32, GAME, 0], 16_000_000),
            1
        );
        let restored_roster = read(&mut restored, CLAN_UNITS, CLAN_SLOTS * SLOT_STRIDE);
        for (before, after) in old_range
            .chunks_exact(SLOT_STRIDE as usize)
            .zip(restored_roster.chunks_exact(SLOT_STRIDE as usize))
        {
            assert_eq!(
                &after[4..14],
                &before[4..14],
                "original roster identity, jobs and level"
            );
        }
        assert_eq!(read(&mut restored, BAG, 0x624), pristine_bag);
        assert_eq!(
            read(&mut restored, place(CLAN_SLOTS), extra.len() as u32),
            *extra
        );
        assert_eq!(read(&mut restored, transfer_guard, 64), guards);
        println!("Guest normal save entry restored slot {kind} and the extra roster");
    }
    // A separate preview destination must leave the active roster intact.
    assert_eq!(
        call(&mut restored, LOAD_SAVE, [0, 0x02030000, 0], 16_000_000),
        1
    );
    assert_eq!(
        read(
            &mut restored,
            place(CLAN_SLOTS),
            expectations[2].len() as u32
        ),
        expectations[2]
    );
    println!("Preview reading another slot leaves the active overflow roster intact");

    // A corrupted overflow record must fail checksum validation and must not
    // replace an already loaded roster with any bytes from the failed read.
    let mut damaged = bytes.clone();
    let sector = damaged
        .chunks_exact(4096)
        .position(|sector| {
            (0..CAPACITY - CLAN_SLOTS).all(|index| {
                let at = (index * SLOT_STRIDE) as usize;
                let stored = 0xca8 + at;
                sector[stored + 4..stored + 14] == expectations[0][at + 4..at + 14]
            })
        })
        .expect("slot zero wrote its overflow to one original Flash sector");
    damaged[sector * 4096 + 0xca8 + 9] ^= 0x40;
    let live_roster = read(&mut restored, CLAN_UNITS, CLAN_SLOTS * SLOT_STRIDE);
    restored.bus.load_save_data(&damaged);
    assert_eq!(call(&mut restored, LOAD_SAVE, [0, GAME, 0], 16_000_000), 0);
    assert_eq!(
        read(&mut restored, CLAN_UNITS, CLAN_SLOTS * SLOT_STRIDE),
        live_roster
    );
    assert_eq!(
        read(
            &mut restored,
            place(CLAN_SLOTS),
            expectations[2].len() as u32
        ),
        expectations[2]
    );
    assert_eq!(read(&mut restored, BAG, 0x624), pristine_bag);
    println!(
        "A damaged expanded slot is refused and both live roster areas and inventory stay intact"
    );

    // Standard game media can be opened and migrated in its own copy.
    let mut original = Machine::new(rom.clone());
    boot(&mut original);
    call(&mut original, 0x0800_97f0, [0; 3], 750_000);
    original.bus.write16(0x0400_0208, 1);
    assert_eq!(call(&mut original, WRITE_SAVE, [1, GAME, 0], 16_000_000), 1);
    let old_bytes = original.bus.save_data().unwrap().to_vec();
    let mut legacy = Machine::new(rom.clone());
    legacy.bus.set_asset_pack(Some(pack.clone())).unwrap();
    legacy.bus.load_cartridge_save(&old_bytes).unwrap();
    boot(&mut legacy);
    put(&mut legacy, place(CLAN_SLOTS), &expectations[2]);
    assert_eq!(call(&mut legacy, LOAD_SAVE, [1, GAME, 0], 16_000_000), 1);
    assert_eq!(
        read(&mut legacy, place(CLAN_SLOTS), expectations[2].len() as u32),
        vec![0; expectations[2].len()]
    );
    assert_eq!(legacy.bus.save_data().unwrap(), old_bytes);
    println!("Legacy slot opens with an empty overflow roster and unchanged Flash bytes");
    let before = legacy.bus.save_data().unwrap().to_vec();
    put(&mut legacy, place(CLAN_SLOTS), &expectations[2]);
    call(&mut legacy, 0x0800_97f0, [0; 3], 750_000);
    assert_eq!(
        read(&mut legacy, place(CLAN_SLOTS), 3 * SLOT_STRIDE),
        vec![0; (3 * SLOT_STRIDE) as usize]
    );
    assert_eq!(legacy.bus.save_data().unwrap(), before);
    println!("Starting a fresh game clears overflow without changing existing Flash");

    put(&mut legacy, place(CLAN_SLOTS), &expectations[2]);
    legacy.bus.write16(0x0400_0208, 1);
    assert_eq!(call(&mut legacy, WRITE_SAVE, [0, GAME, 0], 16_000_000), 1);
    let mixed = legacy.bus.save_data().unwrap().to_vec();
    assert!(original.bus.load_cartridge_save(&mixed).unwrap_err().contains("27-member"));
    assert_eq!(original.bus.save_data().unwrap(), old_bytes);

    let mut reopened = Machine::new(rom);
    reopened.bus.set_asset_pack(Some(pack)).unwrap();
    reopened.bus.load_cartridge_save(&mixed).unwrap();
    boot(&mut reopened);
    assert_eq!(call(&mut reopened, LOAD_SAVE, [0, GAME, 0], 16_000_000), 1);
    assert_eq!(
        read(&mut reopened, place(CLAN_SLOTS), expectations[2].len() as u32),
        expectations[2],
    );
    assert_eq!(call(&mut reopened, LOAD_SAVE, [1, GAME, 0], 16_000_000), 1);
    assert_eq!(
        read(&mut reopened, place(CLAN_SLOTS), expectations[2].len() as u32),
        vec![0; expectations[2].len()],
    );
    assert_eq!(reopened.bus.save_data().unwrap(), mixed);
    println!("A fresh expanded session reads mixed cartridge slots; stock rejects the file");
    check_ordering_callers(&mut machine);
    check_party_rows(&mut machine, CAPACITY, 0x7294, 0x7500);
}
