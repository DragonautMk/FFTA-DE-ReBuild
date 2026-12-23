//! Execute the original single-element producers and shared callback.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{SourceRange, SINGLE_EFFECT_GROUP_SOURCES_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const TASK: u32 = 0x0202_2000;
const OBJECT: u32 = 0x0202_3000;
const OBJECT_DATA: u32 = 0x0202_4000;
const PROOF_SHA: &str = "78cd2889599381114de95248b58ef03a60ae1172bd6cd8a275a2baf899005695";

#[derive(Deserialize)]
struct Witness { call: u32, load: u32, root: u32 }
#[derive(Deserialize)]
struct Proof { witnesses: Vec<Witness>, new_ranges: Vec<SourceRange> }

fn readers(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    for witness in &proof.witnesses {
        initialize(machine, BASE + witness.load);
        execute_until(machine, BASE + witness.call, 32);
        assert_eq!(machine.cpu.regs[3], BASE + witness.root);
        assert_eq!(machine.cpu.regs[1], 1);

        initialize(machine, BASE + 0x0e2004);
        machine.cpu.regs[0] = OBJECT;
        machine.cpu.regs[1] = 1;
        machine.cpu.regs[2] = OBJECT_DATA;
        machine.cpu.regs[3] = BASE + witness.root;
        execute_until(machine, BASE + 0x0e201a, 32);
        let stack = machine.cpu.regs[13];
        assert_eq!(machine.bus.read8(stack + 0x20), 1);
        assert_eq!(machine.bus.read32(stack + 0x28), BASE + witness.root);
        execute_until(machine, BASE + 0x0e201c, 2);
        assert_eq!(machine.cpu.regs[0], BASE + 0x0e1729);

        machine.bus.write32(TASK + 0xc, BASE + witness.root);
        machine.bus.write32(TASK + 8, OBJECT_DATA);
        machine.bus.write32(TASK, OBJECT);
        initialize(machine, BASE + 0x0e17c2);
        machine.cpu.regs[6] = TASK;
        machine.cpu.regs[8] = 0;
        execute_until(machine, BASE + 0x0e17e6, 64);
        let bytes = &rom[witness.root as usize..witness.root as usize + 4];
        assert_eq!(machine.cpu.regs[5], u32::from(if bytes[0] == 2 { 3 } else { bytes[0] }));
        assert_eq!(machine.cpu.regs[3], bytes[1] as i8 as i32 as u32);
        assert_eq!(machine.bus.read32(machine.cpu.regs[13]), bytes[2] as i8 as i32 as u32);
        assert_eq!(machine.bus.read32(machine.cpu.regs[13] + 4), u32::from(bytes[3]));
    }
}

#[test]
#[ignore = "Exact EUR ROM, E696 proof and e399/e400 datasets"]
fn european_single_effect_groups_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let bytes = fs::read(input("FFTA_SINGLE_GROUP_PROOF")).unwrap();
    assert_eq!(digest(&bytes), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&bytes).unwrap();
    assert_eq!((proof.witnesses.len(), proof.new_ranges.len()), (10, 21));
    let mut previous = read_dataset(&input("FFTA_SINGLE_GROUP_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_SINGLE_GROUP_DATASET")).unwrap();
    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    assert_eq!(managed.bus.rom_resources().unwrap().packed_source_bus_bytes(SINGLE_EFFECT_GROUP_SOURCES_ID), None);
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    previous.manifest.extractor_revision = dataset.manifest.extractor_revision;
    previous.manifest.decoder_revision = dataset.manifest.decoder_revision;
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    let resource = dataset.manifest.resources.last_mut().unwrap();
    assert_eq!(resource.id, SINGLE_EFFECT_GROUP_SOURCES_ID);
    assert_eq!(resource.sources, proof.new_ranges);
    let packed = dataset.packed_source_bytes.get_mut(SINGLE_EFFECT_GROUP_SOURCES_ID).unwrap();
    assert_eq!(packed.len(), 84);
    packed[0] ^= 1;
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    for span in &proof.new_ranges { flip(&mut managed, span.offset, span.length); }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    let before = owner.packed_source_bus_bytes(SINGLE_EFFECT_GROUP_SOURCES_ID).unwrap();
    readers(&mut raw, &rom, &proof);
    readers(&mut managed, &rom, &proof);
    let reads = owner.packed_source_bus_bytes(SINGLE_EFFECT_GROUP_SOURCES_ID).unwrap() - before;
    assert!(reads > 0);
    for span in &proof.new_ranges { flip(&mut managed, span.offset, span.length); }
    same_state(&raw, &managed, BASE + 0x0e17e6);
    fs::write(input("FFTA_SINGLE_GROUP_RESULT"), serde_json::to_vec_pretty(&serde_json::json!({
        "status": "PASS", "source_bytes": 84, "producer_cases": 10,
        "constructor_cases": 10, "callback_cases": 10, "original_read_bytes": reads,
        "mixed_mirror_boundary_checks": boundaries, "predecessor_attached": true,
        "invalid_candidates_rejected": 2, "full_state_and_clock_equal": true,
    })).unwrap()).unwrap();
}
