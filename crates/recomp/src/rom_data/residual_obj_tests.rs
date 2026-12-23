//! Execute the six original compact OBJ producer suffixes and descriptors.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    physical_compact_obj_region_tests::descriptor_reader,
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{SourceRange, RESIDUAL_OBJ_SOURCES_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const CONTEXT: u32 = 0x0202_0000;
const TASK: u32 = 0x0202_1000;
const PROOF_SHA: &str = "2a0057b726a152115c24de739795ac2a6b9e1ff34af0e13c721c15dbe7fc54fb";

#[derive(Deserialize)]
struct Row { offset: u32 }
#[derive(Deserialize)]
struct Child { root: u32 }
#[derive(Deserialize)]
struct Proof { rows: Vec<Row>, children: Vec<Child>, new_ranges: Vec<SourceRange> }

fn readers(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    for (start, stop, count_reg, task_reg, context_reg, count, object, source) in [
        (0x0e2616, 0x0e262a, 0, 7, 6, 3, 0x10, CONTEXT + 0x20),
        (0x0e3082, 0x0e3098, 0, 9, 6, 2, 0x0c, CONTEXT + 0x34),
        (0x0f3948, 0x0f3960, 4, 9, 7, 1, 0x38, BASE + 0x39ebdc),
        (0x1118b2, 0x1118c6, 7, 9, 6, 3, 0x24, BASE + 0x3a7850),
    ] {
        initialize(machine, BASE + start);
        machine.cpu.regs[context_reg] = CONTEXT;
        machine.cpu.regs[task_reg] = TASK;
        if count_reg != 0 { machine.cpu.regs[count_reg] = count; }
        execute_until(machine, BASE + stop, 40);
        let stack = machine.cpu.regs[13];
        assert_eq!([machine.bus.read32(stack), machine.bus.read32(stack + 4),
                    machine.bus.read32(stack + 8), machine.bus.read32(stack + 12)],
                   [count, CONTEXT + object, source, TASK]);
    }
    for (setup, setup_stop, start, stop, slots) in [
        (0x103384, 0x10338e, 0x1033e4, 0x103400, 2),
        (0x10ea14, 0x10ea20, 0x10ea48, 0x10ea64, 4),
    ] {
        for index in 0..slots {
            initialize(machine, BASE + setup);
            machine.cpu.regs[4] = CONTEXT;
            execute_until(machine, BASE + setup_stop, 20);
            machine.cpu.regs[15] = BASE + start;
            machine.cpu.regs[4] = CONTEXT;
            if slots == 2 {
                machine.cpu.regs[7] = index;
                machine.cpu.regs[8] = TASK;
            } else {
                machine.bus.write8(CONTEXT + 6, index as u8);
                machine.cpu.regs[7] = TASK;
            }
            execute_until(machine, BASE + stop, 40);
            let stack = machine.cpu.regs[13];
            let table = if slots == 2 { 0x14d7c8 } else { 0x14d8fc };
            let at = (table + 4 * index) as usize;
            let source = u32::from_le_bytes(rom[at..at + 4].try_into().unwrap());
            assert_eq!(machine.bus.read32(stack), 1);
            assert_eq!(machine.bus.read32(stack + 8), source);
            assert_eq!(machine.bus.read32(stack + 12), TASK);
        }
    }
    for row in &proof.rows { descriptor_reader(machine, rom, row.offset); }
}

#[test]
#[ignore = "Exact EUR ROM, E681 proof and e398/e399 datasets"]
fn european_residual_obj_sources_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let bytes = fs::read(input("FFTA_RESIDUAL_OBJ_PROOF")).unwrap();
    assert_eq!(digest(&bytes), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&bytes).unwrap();
    assert_eq!((proof.rows.len(), proof.children.len(), proof.new_ranges.len()), (8, 4, 7));
    let mut previous = read_dataset(&input("FFTA_RESIDUAL_OBJ_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_RESIDUAL_OBJ_DATASET")).unwrap();
    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    assert_eq!(managed.bus.rom_resources().unwrap().packed_source_bus_bytes(RESIDUAL_OBJ_SOURCES_ID), None);
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    previous.manifest.extractor_revision = dataset.manifest.extractor_revision;
    previous.manifest.decoder_revision = dataset.manifest.decoder_revision;
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    let resource = dataset.manifest.resources.last_mut().unwrap();
    assert_eq!(resource.id, RESIDUAL_OBJ_SOURCES_ID);
    assert_eq!(resource.sources, proof.new_ranges);
    let packed = dataset.packed_source_bytes.get_mut(RESIDUAL_OBJ_SOURCES_ID).unwrap();
    assert_eq!(packed.len(), 204);
    packed[0] ^= 1;
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    for span in &proof.new_ranges { flip(&mut managed, span.offset, span.length); }
    for child in &proof.children { flip(&mut managed, child.root, 4); }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    let before = owner.packed_source_bus_bytes(RESIDUAL_OBJ_SOURCES_ID).unwrap();
    readers(&mut raw, &rom, &proof);
    readers(&mut managed, &rom, &proof);
    let reads = owner.packed_source_bus_bytes(RESIDUAL_OBJ_SOURCES_ID).unwrap() - before;
    assert!(reads > 0);
    for span in &proof.new_ranges { flip(&mut managed, span.offset, span.length); }
    for child in &proof.children { flip(&mut managed, child.root, 4); }
    same_state(&raw, &managed, BASE + 0x0d8a14);
    fs::write(input("FFTA_RESIDUAL_OBJ_RESULT"), serde_json::to_vec_pretty(&serde_json::json!({
        "status": "PASS", "source_bytes": 204, "producer_cases": 10,
        "descriptor_cases": 8, "original_read_bytes": reads,
        "mixed_mirror_boundary_checks": boundaries, "predecessor_attached": true,
        "invalid_candidates_rejected": 2, "full_state_and_clock_equal": true,
    })).unwrap()).unwrap();
}
