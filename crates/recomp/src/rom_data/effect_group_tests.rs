//! Execute the original effect group readers with altered ROM backing.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{SourceRange, EFFECT_GROUP_SOURCES_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const CONTEXT: u32 = 0x0202_0000;
const TASK: u32 = 0x0202_2000;
const OBJECT: u32 = 0x0202_3000;
const OBJECT_DATA: u32 = 0x0202_4000;
const PROOF_SHA: &str = "fa315c0827e244fd6d8f5cacfd934b8328128305d6551677b76f0e666640622f";

#[derive(Deserialize)]
struct Literal {
    pc: u32,
    offset: u32,
}

#[derive(Deserialize)]
struct Proof {
    items: Vec<u32>,
    literals: Vec<Literal>,
    new_ranges: Vec<SourceRange>,
}

fn word(rom: &[u8], at: u32) -> u32 {
    u32::from_le_bytes(rom[at as usize..at as usize + 4].try_into().unwrap())
}

fn original_readers(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    for literal in &proof.literals {
        initialize(machine, BASE + literal.pc);
        let half = u16::from_le_bytes(
            rom[literal.pc as usize..literal.pc as usize + 2].try_into().unwrap(),
        );
        assert_eq!(half & 0xf800, 0x4800);
        execute_until(machine, BASE + literal.pc + 2, 2);
        assert_eq!(machine.cpu.regs[usize::from((half >> 8) & 7)], word(rom, literal.offset));
    }

    for &(start, stop, table, reg, index_at) in &[
        (0x10b3e8, 0x10b400, 0x3a5cc0, 5, 9),
        (0x10bcb8, 0x10bcd0, 0x3a5e84, 5, 9),
        (0x10c960, 0x10c978, 0x3a61dc, 5, 9),
        (0x10e436, 0x10e450, 0x3a6c70, 6, 5),
    ] {
        for index in 0..2 {
            machine.bus.write8(CONTEXT + index_at, index);
            initialize(machine, BASE + start);
            machine.cpu.regs[reg] = CONTEXT;
            execute_until(machine, BASE + stop, 32);
            assert_eq!(machine.cpu.regs[3], u32::from(rom[(table + 8 + u32::from(index)) as usize]));
            assert_eq!(machine.bus.read32(machine.cpu.regs[13] + 4), word(rom, table + 4 * u32::from(index)));
        }
    }

    for index in 0..2 {
        machine.bus.write8(CONTEXT + 1, index);
        initialize(machine, BASE + 0x111622);
        machine.cpu.regs[6] = CONTEXT;
        execute_until(machine, BASE + 0x111634, 32);
        assert_eq!(machine.cpu.regs[5], word(rom, if index == 0 { 0x11165c } else { 0x111660 }));
        assert_eq!(machine.cpu.regs[3], u32::from(index) + 1);

        machine.bus.write8(CONTEXT + 7, index);
        machine.bus.write32(OBJECT, OBJECT_DATA);
        machine.bus.write8(OBJECT_DATA + 7, 0x44);
        initialize(machine, BASE + 0x111a04);
        machine.cpu.regs[0] = OBJECT;
        machine.cpu.regs[4] = CONTEXT;
        execute_until(machine, BASE + 0x111a2a, 128);
        assert_eq!(machine.cpu.regs[9], word(rom, if index == 0 { 0x111a50 } else { 0x111a54 }));
        assert_eq!(machine.cpu.regs[10], u32::from(index) + 1);
    }

    for &source in &proof.items {
        machine.bus.write32(TASK + 0xc, BASE + source);
        machine.bus.write32(TASK + 8, OBJECT_DATA);
        machine.bus.write32(TASK, OBJECT);
        initialize(machine, BASE + 0x0e17c2);
        machine.cpu.regs[6] = TASK;
        machine.cpu.regs[8] = 0;
        execute_until(machine, BASE + 0x0e17e6, 64);
        let bytes = &rom[source as usize..source as usize + 4];
        assert_eq!(machine.cpu.regs[5], u32::from(if bytes[0] == 2 { 3 } else { bytes[0] }));
        assert_eq!(machine.cpu.regs[3], bytes[1] as i8 as i32 as u32);
        assert_eq!(machine.bus.read32(machine.cpu.regs[13]), bytes[2] as i8 as i32 as u32);
        assert_eq!(machine.bus.read32(machine.cpu.regs[13] + 4), u32::from(bytes[3]));
    }
}

#[test]
#[ignore = "Exact EUR ROM, E687 proof and e394/e395 datasets"]
fn european_effect_groups_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof = fs::read(input("FFTA_GROUP_PROOF")).unwrap();
    assert_eq!(digest(&proof), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof).unwrap();
    assert_eq!((proof.items.len(), proof.literals.len(), proof.new_ranges.len()), (126, 92, 226));
    let mut previous = read_dataset(&input("FFTA_GROUP_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_GROUP_DATASET")).unwrap();
    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    assert_eq!(managed.bus.rom_resources().unwrap().packed_source_bus_bytes(EFFECT_GROUP_SOURCES_ID), None);
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    previous.manifest.extractor_revision = dataset.manifest.extractor_revision;
    previous.manifest.decoder_revision = dataset.manifest.decoder_revision;
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    let resource = dataset.manifest.resources.last_mut().unwrap();
    assert_eq!(resource.id, EFFECT_GROUP_SOURCES_ID);
    assert_eq!(resource.sources, proof.new_ranges);
    let packed = dataset.packed_source_bytes.get_mut(EFFECT_GROUP_SOURCES_ID).unwrap();
    assert_eq!(packed.len(), 912);
    packed[0] ^= 1;
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));

    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    let before = owner.packed_source_bus_bytes(EFFECT_GROUP_SOURCES_ID).unwrap();
    original_readers(&mut raw, &rom, &proof);
    original_readers(&mut managed, &rom, &proof);
    let reads = owner.packed_source_bus_bytes(EFFECT_GROUP_SOURCES_ID).unwrap() - before;
    assert!(reads > 0);
    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    same_state(&raw, &managed, BASE + 0x0e17e6);
    fs::write(input("FFTA_GROUP_RESULT"), serde_json::to_vec_pretty(&serde_json::json!({
        "status": "PASS", "source_bytes": 912, "elements": proof.items.len(),
        "literal_loads": proof.literals.len(), "selector_cases": 8, "conditional_cases": 4,
        "original_read_bytes": reads, "mixed_mirror_boundary_checks": boundaries,
        "predecessor_attached": true, "invalid_candidates_rejected": 2,
        "full_state_and_clock_equal": true,
    })).unwrap()).unwrap();
}
