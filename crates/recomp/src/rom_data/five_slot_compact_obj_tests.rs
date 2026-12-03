//! Verify the original EUR five-slot compact OBJ and parameter readers.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    map_height_digits_tests::install_transfer_queue_code,
    physical_compact_obj_region_tests::descriptor_reader,
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{SourceRange, PHYSICAL_COMPACT_OBJ_REGION_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const CONTEXT: u32 = 0x0202_0000;
const ARGUMENT: u32 = 0x0202_1000;
const TASK: u32 = 0x0202_2000;
const PROOF_SHA: &str = "692e8650b73531fc20b466401f68a34851e735d961ffb213b7af405f1c7fd6f0";

#[derive(Deserialize)]
struct Child {
    root: u32,
}
#[derive(Deserialize)]
struct Row {
    offset: u32,
}
#[derive(Deserialize)]
struct Proof {
    children: Vec<Child>,
    rows: Vec<Row>,
    new_ranges: Vec<SourceRange>,
}

fn word(rom: &[u8], at: u32) -> u32 {
    u32::from_le_bytes(rom[at as usize..at as usize + 4].try_into().unwrap())
}

fn read_original_bank(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    install_transfer_queue_code(machine, rom);
    // The original guest does not clamp these physical five-slot tables.
    for index in [0u8, 1, 2, 3, 4, 5, 6, 8, 255] {
        let slot = u32::from(index);
        machine.bus.write8(CONTEXT + 6, index);
        initialize(machine, BASE + 0x10218c);
        machine.cpu.regs[5] = CONTEXT;
        machine.cpu.regs[8] = TASK;
        execute_until(machine, BASE + 0x1021b0, 40);
        let stack = machine.cpu.regs[13];
        assert_eq!(
            machine.bus.read32(stack),
            u32::from(rom[(0x3a2b68 + slot) as usize])
        );
        assert_eq!(machine.bus.read32(stack + 4), CONTEXT + 0x10);
        assert_eq!(
            machine.bus.read32(stack + 8),
            word(rom, 0x3a2b54 + 4 * slot)
        );
        assert_eq!(machine.bus.read32(stack + 12), TASK);
        assert_eq!(machine.cpu.regs[2..4], [0, 1]);

        initialize(machine, BASE + 0x102206);
        machine.cpu.regs[5] = CONTEXT;
        machine.cpu.regs[8] = TASK;
        machine.cpu.regs[9] = ARGUMENT;
        execute_until(machine, BASE + 0x102232, 40);
        let stack = machine.cpu.regs[13];
        let value = u32::from(rom[(0x3a2be8 + slot) as usize]);
        assert_eq!(
            machine.cpu.regs[..4],
            [ARGUMENT, word(rom, 0x3a2bd4 + 4 * slot), 12, value]
        );
        assert_eq!(machine.bus.read32(stack), if index == 1 { 2 } else { 10 });
        assert_eq!(machine.bus.read32(stack + 4), TASK);
        assert_eq!(machine.bus.read32(stack + 8), value);
    }
    for row in &proof.rows {
        descriptor_reader(machine, rom, row.offset);
    }
    for index in 0..5 {
        let source = 0x3a2b70 + 20 * index;
        machine.bus.write32(ARGUMENT + 8, BASE + source);
        initialize(machine, BASE + 0x0e00b2);
        machine.cpu.regs[1] = ARGUMENT;
        machine.cpu.regs[5] = TASK;
        execute_until(machine, BASE + 0x0e00c2, 1000);
        for byte in 0..20 {
            assert_eq!(
                machine.bus.read8(TASK + 0x10 + byte),
                rom[(source + byte) as usize]
            );
        }
    }
}

#[test]
#[ignore = "Exact EUR ROM, E673 source proof and e388/e389 datasets"]
fn european_five_slot_compact_obj_feeds_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof_bytes = fs::read(input("FFTA_FIVE_SLOT_OBJ_PROOF")).unwrap();
    assert_eq!(digest(&proof_bytes), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof_bytes).unwrap();
    assert_eq!(
        (
            proof.children.len(),
            proof.rows.len(),
            proof.new_ranges.len()
        ),
        (7, 9, 10)
    );
    assert_eq!(
        proof.new_ranges.iter().map(|span| span.length).sum::<u32>(),
        382
    );
    let mut previous = read_dataset(&input("FFTA_FIVE_SLOT_OBJ_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_FIVE_SLOT_OBJ_DATASET")).unwrap();
    assert_eq!(
        (
            previous.manifest.extractor_revision,
            previous.manifest.decoder_revision
        ),
        (388, 387)
    );
    assert_eq!(
        (
            dataset.manifest.extractor_revision,
            dataset.manifest.decoder_revision
        ),
        (389, 388)
    );
    let mut raw = crate::make_machine(rom.clone(), None);
    let mut managed = crate::make_machine(rom.clone(), None);
    attach_dataset(&mut managed, &previous).unwrap();
    attach_dataset(&mut managed, &dataset).unwrap();
    let active = managed.bus.rom_resources().unwrap().clone();
    (
        previous.manifest.extractor_revision,
        previous.manifest.decoder_revision,
    ) = (389, 388);
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));

    let resource = dataset
        .manifest
        .resources
        .iter_mut()
        .find(|item| item.id == PHYSICAL_COMPACT_OBJ_REGION_ID)
        .unwrap();
    let additions: Vec<_> = resource
        .sources
        .iter()
        .filter(|item| proof.new_ranges.contains(item))
        .collect();
    assert!(additions.into_iter().eq(proof.new_ranges.iter()));
    let first = resource
        .sources
        .iter()
        .position(|item| item == &proof.new_ranges[0])
        .unwrap();
    let offset = resource.sources[..first]
        .iter()
        .map(|span| span.length as usize)
        .sum::<usize>();
    let encoded = dataset
        .packed_source_bytes
        .get_mut(PHYSICAL_COMPACT_OBJ_REGION_ID)
        .unwrap();
    encoded[offset] ^= 1;
    let span = &mut resource.sources[first];
    span.sha256 = digest(&encoded[offset..offset + span.length as usize]);
    resource.sha256 = digest(encoded);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));

    let owned = proof
        .new_ranges
        .iter()
        .map(|span| (span.offset, span.length))
        .chain(proof.children.iter().map(|child| (child.root, 4)))
        .chain([(0x3a2bf0, 20), (0x3a2c04, 20), (0x3a2c18, 10)])
        .collect::<Vec<_>>();
    for &(offset, len) in &owned {
        flip(&mut managed, offset, len);
    }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    for neighbor in [0x3a2b6d, 0x3a2bed] {
        flip(&mut managed, neighbor, 1);
        assert_eq!(
            managed.bus.read8(BASE + neighbor),
            !raw.bus.read8(BASE + neighbor)
        );
        flip(&mut managed, neighbor, 1);
    }
    let before = active
        .packed_source_bus_bytes(PHYSICAL_COMPACT_OBJ_REGION_ID)
        .unwrap();
    read_original_bank(&mut raw, &rom, &proof);
    read_original_bank(&mut managed, &rom, &proof);
    let reads = active
        .packed_source_bus_bytes(PHYSICAL_COMPACT_OBJ_REGION_ID)
        .unwrap()
        - before;
    assert!(reads > 0);
    for (offset, len) in owned {
        flip(&mut managed, offset, len);
    }
    same_state(&raw, &managed, BASE + 0x0e00c2);
    let result = serde_json::json!({
        "status": "PASS", "source_bytes": 382, "selector_cases": 5,
        "out_of_table_cases": 4, "descriptor_cases": proof.rows.len(),
        "parameter_copies": 5, "physical_owner_bytes_read": reads,
        "mixed_mirror_boundary_checks": boundaries, "raw_neighbor_preserved": true,
        "predecessor_attached": true, "invalid_candidates_rejected": 2,
        "full_state_and_clock_equal": true,
    });
    fs::write(
        input("FFTA_FIVE_SLOT_OBJ_RESULT"),
        serde_json::to_vec_pretty(&result).unwrap(),
    )
    .unwrap();
}
