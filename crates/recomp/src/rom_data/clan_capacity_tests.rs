//! Controlled EUR clan workspace proof. Only authenticated ranges are patched.
use super::*;
use gba_core::{
    asset_pack::{self, AssetPack, Extension, Segment},
    ffta_units::{CLAN_SLOTS, CLAN_UNITS, OTHER_UNITS, SLOT_STRIDE},
    rom_data::clan_save_assets::{
        self, CLAN_CAPACITY as CAPACITY, ROSTER_ALIAS as ROSTER, SAVE_BUFFER as TRANSFER,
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
fn european_clan_workspace_and_flash_transport_preserve_twenty_seven_units() {
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let hash = gba_core::ffta_rom::EUROPE_SHA256;
    assert_eq!(gba_core::ffta_rom::digest(&rom), hash);
    let digest: [u8; 32] = hash
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let build = |offset: u32, before: &[u8], after: &[u8]| {
        assert_eq!(
            &rom[offset as usize..offset as usize + before.len()],
            before
        );
        Segment {
            offset,
            bytes: after.to_vec(),
        }
    };
    let literal = |at, old: u32, new: u32| build(at, &old.to_le_bytes(), &new.to_le_bytes());
    let bound = |at, op, old, new| build(at, &[old, op], &[new, op]);
    let mut segments = vec![
        literal(0x374ac, CLAN_UNITS, ROSTER),
        literal(0x6a550, CLAN_UNITS, ROSTER),
        literal(0xcbd70, CLAN_UNITS, ROSTER),
        literal(0xcdb18, CLAN_UNITS, ROSTER),
        literal(0x8c020, GAME, ROSTER - 0x80),
        bound(0x374b4, 0x2a, 23, 26),
        bound(0x6a512, 0x25, 23, 26),
        bound(0xcbd4e, 0x24, 24, 27),
        bound(0xcdae6, 0x23, 23, 26),
        bound(0x8bfcc, 0x25, 22, 25),
        bound(0x8bfe0, 0x2e, 24, 27),
        bound(0x8c036, 0x2d, 23, 26),
    ];
    // Eight ordering paths share an eight-byte sort entry or emit indices directly.
    for offset in [
        0x743a0, 0x74408, 0x74470, 0x744e4, 0x7454c, 0x745ac, 0x7460c, 0x74644,
    ] {
        segments.push(literal(offset, GAME, ROSTER - 0x80));
    }
    for offset in [
        0x74372, 0x743da, 0x74442, 0x744b6, 0x7451e, 0x74582, 0x74604, 0x74632,
    ] {
        segments.push(bound(offset, 0x2b, 23, 26));
    }
    segments.extend([
        bound(0x742e6, 0xb0, 0xb0, 0xb6),
        bound(0x74636, 0xb0, 0x30, 0x36),
        bound(0x742fe, 0x30, 23, 26),
        bound(0x745c4, 0x23, 23, 26),
        literal(0x6355c, CLAN_UNITS, ROSTER),
        bound(0x634a2, 0x21, 0x5c, 27 * 4),
        bound(0x6353e, 0x2d, 23, 26),
    ]);
    segments.extend([
        bound(0x8ab92, 0xb0, 0xb2, 0xb8),
        bound(0x8acea, 0xb0, 0x32, 0x38),
        bound(0x8abac, 0x23, 23, 26),
        bound(0x8ab96, 0x91, 0x30, 0x36),
        bound(0x8aba6, 0x90, 0x31, 0x37),
        bound(0x8abba, 0x9e, 0x30, 0x36),
        bound(0x8ac22, 0x98, 0x30, 0x36),
        bound(0x8ac2a, 0x99, 0x30, 0x36),
        bound(0x8ac40, 0x99, 0x31, 0x37),
        bound(0x8ac62, 0x9e, 0x30, 0x36),
        bound(0x8accc, 0x98, 0x30, 0x36),
        bound(0x8acd4, 0x99, 0x30, 0x36),
    ]);
    segments.extend(clan_save_assets::build(hash, &mut Extension::default()).unwrap());
    let pack = Arc::new(
        AssetPack::decode(&asset_pack::encode(digest, [0; 32], segments).unwrap()).unwrap(),
    );
    let mut machine = Machine::new(rom.clone());
    clan_save_assets::prepare_workspace(&mut machine.bus).unwrap();
    machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
    boot(&mut machine);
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
    for (slot, (id, level)) in [(92, 35), (93, 36), (94, 37)].into_iter().enumerate() {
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
    add_member(&mut machine, 93, 36, 26);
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
    clan_save_assets::prepare_workspace(&mut restored_snapshot.bus).unwrap();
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

    let indices: Vec<_> = (0..CAPACITY as u8).collect();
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

    // The guest calls the usual save path; the wrapper stages the extra rows.
    let old_range = read(&mut machine, ROSTER, CLAN_SLOTS * SLOT_STRIDE);
    let transfer_guard = TRANSFER + 0x4004;
    put(&mut machine, transfer_guard, &guards);
    let mut expectations = Vec::new();
    for kind in 0..=2 {
        for index in 0..CAPACITY - CLAN_SLOTS {
            let at = place(CLAN_SLOTS + index);
            machine.bus.write8(at + 9, (kind * 10 + index + 20) as u8);
        }
        let bytes = machine.bus.save_data().unwrap().to_vec();
        let roster = read(
            &mut machine,
            place(CLAN_SLOTS),
            (CAPACITY - CLAN_SLOTS) * SLOT_STRIDE,
        );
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
    }
    let bytes = machine.bus.save_data().unwrap().to_vec();
    let mut restored = Machine::new(rom.clone());
    clan_save_assets::prepare_workspace(&mut restored.bus).unwrap();
    restored.bus.set_asset_pack(Some(pack.clone())).unwrap();
    restored.bus.load_save_data(&bytes);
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

    // A corrupted overflow record must fail CRC validation and must not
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
    let mut legacy = Machine::new(rom);
    clan_save_assets::prepare_workspace(&mut legacy.bus).unwrap();
    legacy.bus.set_asset_pack(Some(pack)).unwrap();
    legacy.bus.load_save_data(&old_bytes);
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
}
