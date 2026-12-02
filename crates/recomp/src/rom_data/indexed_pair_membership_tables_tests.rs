//! Verify the original European membership, weighted and pair readers.

use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::rom_data::INDEXED_PAIR_MEMBERSHIP_TABLES_ID;
use gba_core::{
    Bus, Machine,
    ffta_rom::{EUROPE_SHA256, digest},
    rom_data::SourceRange,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const DEST: u32 = 0x0202_0000;
const RETURN: u32 = BASE + 0x300;
const PROOF_SHA: &str = "06a06e9946cb88285c710f1b536bd2b4b3bdb7252f62a84c9def57039ec9837a";

#[derive(Deserialize)]
struct List {
    offset: u32,
    count: u32,
}

#[derive(Deserialize)]
struct Table {
    offset: u32,
    rows: u32,
    total: u32,
}

#[derive(Deserialize)]
struct Proof {
    lists: Vec<List>,
    weight_tables: Vec<Table>,
    getter_slots: u32,
    new_ranges: Vec<SourceRange>,
}

fn half(rom: &[u8], offset: u32) -> u16 {
    let at = offset as usize;
    u16::from_le_bytes(rom[at..at + 2].try_into().unwrap())
}

fn execute_to_either(machine: &mut Machine, a: u32, b: u32, limit: usize) -> u32 {
    for _ in 0..limit {
        let pc = machine.cpu.regs[15];
        if pc == a || pc == b {
            return pc;
        }
        machine.bus.frame_ready = false;
        machine.step();
    }
    panic!("Reader escaped at {:08x}", machine.cpu.regs[15]);
}

fn check_original_readers(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    // Execute each attested PC-relative load, including the two different
    // instructions which point at the same indexed-pair table.
    let literals = [
        (0x13118a, 1, 0x3ad4a6),
        (0x131196, 1, 0x3ad4b6),
        (0x1311a2, 1, 0x3ad4b0),
        (0x1311ae, 1, 0x3ad480),
        (0x1311ba, 1, 0x3ad4ac),
        (0x1313f4, 1, 0x3ad4b8),
        (0x13141e, 0, 0x3ad4b8),
        (0x131598, 0, 0x3ad4c8),
        (0x131692, 1, 0x3ad4a6),
        (0x1316ac, 1, 0x3ad480),
        (0x132bd8, 0, 0x3ad4d8),
        (0x132e1e, 3, 0x3ad4d8),
    ];
    for (pc, register, target) in literals {
        initialize(machine, BASE + pc);
        execute_until(machine, BASE + pc + 2, 2);
        assert_eq!(
            machine.cpu.regs[register],
            BASE + target,
            "literal at {pc:06x}"
        );
    }

    for list in &proof.lists {
        let values = (0..list.count)
            .map(|index| half(rom, list.offset + index * 2))
            .collect::<Vec<_>>();
        let absent = (0..=u16::MAX)
            .find(|value| !values.contains(value))
            .unwrap();
        for (value, present) in values
            .iter()
            .copied()
            .map(|value| (value, true))
            .chain(std::iter::once((absent, false)))
        {
            initialize(machine, BASE + 0x1310c2);
            machine.cpu.regs[0] = u32::from(value);
            machine.cpu.regs[5] = list.count;
            machine.cpu.regs[6] = BASE + list.offset;
            let stop = execute_to_either(machine, BASE + 0x1310d0, BASE + 0x1310dc, 256);
            assert_eq!(stop == BASE + 0x1310d0, present);
        }
    }

    for (which, table) in proof.weight_tables.iter().enumerate() {
        assert_eq!(table.rows, 4);
        for seed in 0..=100 {
            initialize(machine, BASE + if which == 0 { 0x1313f4 } else { 0x131594 });
            machine.cpu.regs[4] = DEST;
            if which == 0 {
                machine.cpu.regs[2] = seed;
            } else {
                machine.cpu.regs[3] = seed;
            }
            machine.bus.write16(DEST, 0xbeef);
            let mut remainder = seed as i32;
            let selected = (0..table.rows).find(|index| {
                remainder -= i32::from(half(rom, table.offset + index * 4));
                remainder <= 0
            });
            let stop = if which == 0 {
                execute_until(machine, BASE + 0x131430, 100);
                BASE + 0x131430
            } else {
                execute_to_either(machine, BASE + 0x1315aa, BASE + 0x1315f0, 100)
            };
            if let Some(index) = selected {
                assert_eq!(stop, BASE + if which == 0 { 0x131430 } else { 0x1315aa });
                assert_eq!(
                    machine.bus.read16(DEST),
                    half(rom, table.offset + index * 4 + 2)
                );
            } else {
                assert_eq!(which, 1);
                assert!(seed > table.total);
                assert_eq!(stop, BASE + 0x1315f0);
                assert_eq!(machine.bus.read16(DEST), 0xbeef);
            }
        }
    }

    for index in 0..proof.getter_slots {
        initialize(machine, BASE + 0x132e1c);
        machine.cpu.regs[0] = 0x1234_0000 | index;
        machine.cpu.regs[1] = DEST;
        machine.cpu.regs[2] = DEST + 2;
        execute_until(machine, RETURN, 16);
        let offset = 0x3ad4d8 + index * 4;
        assert_eq!(machine.bus.read16(DEST), half(rom, offset));
        assert_eq!(machine.bus.read16(DEST + 2), half(rom, offset + 2));
    }
}

#[test]
#[ignore = "Exact EUR ROM, E668 source proof and e385/e386 datasets"]
fn european_indexed_pair_membership_tables_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof_bytes = fs::read(input("FFTA_INDEXED_PAIR_PROOF")).unwrap();
    assert_eq!(digest(&proof_bytes), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof_bytes).unwrap();
    assert_eq!(
        (
            proof.lists.len(),
            proof.weight_tables.len(),
            proof.getter_slots
        ),
        (5, 2, 256)
    );
    assert_eq!(
        (
            proof.new_ranges.len(),
            proof
                .new_ranges
                .iter()
                .map(|range| range.length)
                .sum::<u32>()
        ),
        (13, 488)
    );

    let mut previous = read_dataset(&input("FFTA_INDEXED_PAIR_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_INDEXED_PAIR_DATASET")).unwrap();
    assert_eq!(
        (
            previous.manifest.extractor_revision,
            previous.manifest.decoder_revision
        ),
        (385, 384)
    );
    assert_eq!(
        (
            dataset.manifest.extractor_revision,
            dataset.manifest.decoder_revision
        ),
        (386, 385)
    );
    let mut raw = crate::make_machine(rom.clone(), None);
    let mut managed = crate::make_machine(rom.clone(), None);
    attach_dataset(&mut managed, &previous).unwrap();
    assert!(
        managed
            .bus
            .rom_resources()
            .unwrap()
            .packed_source_bus_bytes(INDEXED_PAIR_MEMBERSHIP_TABLES_ID)
            .is_none()
    );
    attach_dataset(&mut managed, &dataset).unwrap();
    let active = managed.bus.rom_resources().unwrap().clone();
    (
        previous.manifest.extractor_revision,
        previous.manifest.decoder_revision,
    ) = (386, 385);
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));

    let resource = dataset
        .manifest
        .resources
        .iter_mut()
        .find(|item| item.id == INDEXED_PAIR_MEMBERSHIP_TABLES_ID)
        .unwrap();
    assert_eq!(resource.sources, proof.new_ranges);
    let packed = dataset
        .packed_source_bytes.get_mut(INDEXED_PAIR_MEMBERSHIP_TABLES_ID)
        .unwrap();
    assert_eq!(packed.len(), 488);
    packed[0] ^= 1;
    resource.sources[0].sha256 = digest(&packed[..4]);
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));

    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    // Both earlier owners must continue to serve their own bytes.
    flip(&mut managed, 0x3ad460, 32);
    flip(&mut managed, 0x3ad638, 672);
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    for offset in 0x3ad460..0x3ad480 {
        assert_eq!(
            managed.bus.read8(BASE + offset),
            raw.bus.read8(BASE + offset)
        );
    }
    let neighbor = 0x3ad45f;
    flip(&mut managed, neighbor, 1);
    assert_eq!(
        managed.bus.read8(BASE + neighbor),
        !raw.bus.read8(BASE + neighbor)
    );
    flip(&mut managed, neighbor, 1);
    let before = active.packed_source_bus_bytes(INDEXED_PAIR_MEMBERSHIP_TABLES_ID).unwrap();
    let prior_before = active.records4_stats().unwrap();
    check_original_readers(&mut raw, &rom, &proof);
    check_original_readers(&mut managed, &rom, &proof);
    let managed_reads = active.packed_source_bus_bytes(INDEXED_PAIR_MEMBERSHIP_TABLES_ID).unwrap() - before;
    let prior_after = active.records4_stats().unwrap();
    let callback_bytes = prior_after.callback_bytes.iter().sum::<u64>()
        - prior_before.callback_bytes.iter().sum::<u64>();
    let action_bytes = prior_after.action_field_bytes.iter().sum::<u64>()
        - prior_before.action_field_bytes.iter().sum::<u64>();
    assert!(managed_reads > 0);
    assert!(callback_bytes >= 428 && action_bytes >= 244);
    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    flip(&mut managed, 0x3ad460, 32);
    flip(&mut managed, 0x3ad638, 672);
    same_state(&raw, &managed, RETURN);
    let result = serde_json::json!({
        "status": "PASS", "source_bytes": 488, "literal_cases": 12,
        "membership_cases": proof.lists.iter().map(|list| list.count + 1).sum::<u32>(),
        "weighted_cases": 202, "getter_cases": proof.getter_slots,
        "prior_owner_bytes": 704, "managed_reads": managed_reads,
        "prior_callback_bytes": callback_bytes, "prior_action_bytes": action_bytes,
        "mixed_mirror_boundary_checks": boundaries, "raw_neighbor_preserved": true,
        "predecessor_attached": true, "invalid_candidates_rejected": 2,
        "full_state_and_clock_equal": true,
    });
    fs::write(
        input("FFTA_INDEXED_PAIR_RESULT"),
        serde_json::to_vec_pretty(&result).unwrap(),
    )
    .unwrap();
}
