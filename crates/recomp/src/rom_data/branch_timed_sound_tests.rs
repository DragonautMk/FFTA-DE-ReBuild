//! Execute original branch-selected timed-sound sources with altered backing.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{SourceRange, BRANCH_TIMED_SOUND_SOURCES_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const CONTEXT: u32 = 0x0202_0000;
const TASK: u32 = 0x0202_1000;
const PROOF_SHA: &str = "511b16d4f4c357b01b20f9b4fb74f6f2987b387cad0591bca76c93ea09853b52";

#[derive(Deserialize)]
struct Proof { new_ranges: Vec<SourceRange> }

fn readers(machine: &mut Machine, rom: &[u8]) {
    // The indexed path exercises 0, 1 and 2; other indices remain unclamped.
    for (entry, stop, reg, field, value, status, root, count) in [
        (0x0e2630, 0x0e264a, 6, 0x0c, 0xa0, 0, 0x39a5e0, 1),
        (0x0e2630, 0x0e264a, 6, 0x0c, 0x00, 0, 0x39a5e8, 1),
        (0x0edab6, 0x0edad4, 4, 0, 0, 1, 0x39d888, 1),
        (0x0edab6, 0x0edad4, 4, 0, 1, 1, 0x39d890, 1),
        (0x0edab6, 0x0edad4, 4, 0, 0, 0, 0x39d898, 1),
        (0x0f68cc, 0x0f68ee, 4, 4, 9, 0, 0x39f8b8, 1),
        (0x0f68cc, 0x0f68ee, 4, 4, 0, 0, 0x39f8b0, 1),
        (0x0f8b6a, 0x0f8ba0, 6, 4, 0, 0, 0x3a0228, 1),
        (0x0f8b6a, 0x0f8ba0, 6, 4, 1, 0, 0x3a0230, 2),
        (0x0f8b6a, 0x0f8ba0, 6, 4, 2, 0, 0x3a0240, 2),
        (0x0fe084, 0x0fe0a6, 4, 4, 0, 0, 0x3a17b0, 1),
        (0x0fe084, 0x0fe0a6, 4, 4, 1, 0, 0x3a17b8, 2),
        (0x10fde8, 0x10fe02, 4, 6, 1, 0, 0x3a7390, 1),
        (0x10fde8, 0x10fe02, 4, 6, 0, 0, 0x3a7388, 1),
        (0x110078, 0x110092, 4, 6, 1, 0, 0x3a74ac, 1),
        (0x110078, 0x110092, 4, 6, 0, 0, 0x3a74a4, 1),
    ] {
        initialize(machine, BASE + entry);
        machine.cpu.regs[reg] = CONTEXT;
        machine.cpu.regs[5] = TASK;
        machine.cpu.regs[7] = TASK;
        machine.cpu.regs[10] = TASK;
        machine.cpu.regs[0] = status;
        machine.bus.write16(CONTEXT + field, value);
        execute_until(machine, BASE + stop, 64);
        assert_eq!((machine.cpu.regs[0], machine.cpu.regs[1]), (BASE + root, count));
        for index in 0..count {
            let offset = root + 8 * index;
            for (pc, result_reg, expected) in [
                (0x0e3688, 0, u32::from(u16::from_le_bytes(rom[offset as usize..offset as usize + 2].try_into().unwrap()))),
                (0x0e36aa, 2, u32::from(u16::from_le_bytes(rom[offset as usize + 4..offset as usize + 6].try_into().unwrap()))),
                (0x0e36b2, 0, u32::from(rom[offset as usize + 2])),
            ] {
                initialize(machine, BASE + pc);
                machine.cpu.regs[0] = BASE + offset;
                machine.cpu.regs[1] = BASE + offset;
                machine.bus.frame_ready = false;
                machine.step();
                assert_eq!(machine.cpu.regs[result_reg], expected);
            }
        }
    }
}

#[test]
#[ignore = "Exact EUR ROM, E699 proof and e400/e401 datasets"]
fn european_branch_timed_sounds_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let bytes = fs::read(input("FFTA_BRANCH_SOUND_PROOF")).unwrap();
    assert_eq!(digest(&bytes), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(proof.new_ranges.len(), 14);
    let mut previous = read_dataset(&input("FFTA_BRANCH_SOUND_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_BRANCH_SOUND_DATASET")).unwrap();
    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    assert_eq!(managed.bus.rom_resources().unwrap().packed_source_bus_bytes(BRANCH_TIMED_SOUND_SOURCES_ID), None);
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    previous.manifest.extractor_revision = dataset.manifest.extractor_revision;
    previous.manifest.decoder_revision = dataset.manifest.decoder_revision;
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    let resource = dataset.manifest.resources.last_mut().unwrap();
    assert_eq!(resource.id, BRANCH_TIMED_SOUND_SOURCES_ID);
    assert_eq!(resource.sources, proof.new_ranges);
    let packed = dataset.packed_source_bytes.get_mut(BRANCH_TIMED_SOUND_SOURCES_ID).unwrap();
    assert_eq!(packed.len(), 108);
    packed[0] ^= 1;
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    for span in &proof.new_ranges { flip(&mut managed, span.offset, span.length); }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    let before = owner.packed_source_bus_bytes(BRANCH_TIMED_SOUND_SOURCES_ID).unwrap();
    readers(&mut raw, &rom);
    readers(&mut managed, &rom);
    let reads = owner.packed_source_bus_bytes(BRANCH_TIMED_SOUND_SOURCES_ID).unwrap() - before;
    assert!(reads > 0);
    for span in &proof.new_ranges { flip(&mut managed, span.offset, span.length); }
    same_state(&raw, &managed, BASE + 0x0e36b4);
    fs::write(input("FFTA_BRANCH_SOUND_RESULT"), serde_json::to_vec_pretty(&serde_json::json!({
        "status": "PASS", "source_bytes": 108, "producer_cases": 16, "record_cases": 19,
        "original_read_bytes": reads, "mixed_mirror_boundary_checks": boundaries,
        "predecessor_attached": true, "invalid_candidates_rejected": 2,
        "full_state_and_clock_equal": true,
    })).unwrap()).unwrap();
}
