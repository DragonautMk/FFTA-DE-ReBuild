//! Execute the original effect copy and literal readers with altered backing.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    map_height_digits_tests::install_transfer_queue_code,
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{SourceRange, EFFECT_PARAMETER_SOURCES_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const ARGUMENT: u32 = 0x0202_1000;
const TASK: u32 = 0x0202_2000;
const PROOF_SHA: &str = "df53ae11bfd40303105ed5db9a540a31c19c82ede2082ecb6d190898839e29ad";

#[derive(Deserialize)]
struct Literal {
    pc: u32,
    offset: u32,
}

#[derive(Deserialize)]
struct Proof {
    records: Vec<u32>,
    literals: Vec<Literal>,
    new_ranges: Vec<SourceRange>,
}

fn original_readers(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    install_transfer_queue_code(machine, rom);
    for literal in &proof.literals {
        initialize(machine, BASE + literal.pc);
        let half = u16::from_le_bytes(
            rom[literal.pc as usize..literal.pc as usize + 2].try_into().unwrap(),
        );
        assert_eq!(half & 0xf800, 0x4800);
        let register = usize::from((half >> 8) & 7);
        execute_until(machine, BASE + literal.pc + 2, 2);
        assert_eq!(
            machine.cpu.regs[register],
            u32::from_le_bytes(rom[literal.offset as usize..literal.offset as usize + 4].try_into().unwrap())
        );
    }
    for &source in &proof.records {
        machine.bus.write32(ARGUMENT + 8, BASE + source);
        initialize(machine, BASE + 0x0e00b2);
        machine.cpu.regs[1] = ARGUMENT;
        machine.cpu.regs[5] = TASK;
        execute_until(machine, BASE + 0x0e00c2, 1000);
        for byte in 0..20 {
            assert_eq!(machine.bus.read8(TASK + 0x10 + byte), rom[(source + byte) as usize]);
        }
    }
}

#[test]
#[ignore = "Exact EUR ROM, E685 proof and e393/e394 datasets"]
fn european_effect_parameters_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof = fs::read(input("FFTA_EFFECT_PROOF")).unwrap();
    assert_eq!(digest(&proof), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof).unwrap();
    assert_eq!((proof.records.len(), proof.literals.len(), proof.new_ranges.len()), (232, 184, 401));
    let mut previous = read_dataset(&input("FFTA_EFFECT_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_EFFECT_DATASET")).unwrap();
    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    assert_eq!(managed.bus.rom_resources().unwrap().packed_source_bus_bytes(EFFECT_PARAMETER_SOURCES_ID), None);
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    previous.manifest.extractor_revision = dataset.manifest.extractor_revision;
    previous.manifest.decoder_revision = dataset.manifest.decoder_revision;
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    let resource = dataset.manifest.resources.last_mut().unwrap();
    assert_eq!(resource.id, EFFECT_PARAMETER_SOURCES_ID);
    assert_eq!(resource.sources, proof.new_ranges);
    let packed = dataset.packed_source_bytes.get_mut(EFFECT_PARAMETER_SOURCES_ID).unwrap();
    assert_eq!(packed.len(), 5156);
    packed[0] ^= 1;
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));

    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    let before = owner.packed_source_bus_bytes(EFFECT_PARAMETER_SOURCES_ID).unwrap();
    original_readers(&mut raw, &rom, &proof);
    original_readers(&mut managed, &rom, &proof);
    let reads = owner.packed_source_bus_bytes(EFFECT_PARAMETER_SOURCES_ID).unwrap() - before;
    assert!(reads > 0);
    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    same_state(&raw, &managed, BASE + 0x0e00c2);
    fs::write(input("FFTA_EFFECT_RESULT"), serde_json::to_vec_pretty(&serde_json::json!({
        "status": "PASS", "source_bytes": 5156, "parameter_copies": proof.records.len(),
        "literal_loads": proof.literals.len(), "original_read_bytes": reads,
        "mixed_mirror_boundary_checks": boundaries, "predecessor_attached": true,
        "invalid_candidates_rejected": 2, "full_state_and_clock_equal": true,
    })).unwrap()).unwrap();
}
