//! Execute original effect record copies and scanline expansion with altered backing.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{SourceRange, EFFECT_TABLE_SOURCES_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const MESSAGE: u32 = 0x0202_0000;
const TASK: u32 = 0x0202_1000;
const PARAMETER: u32 = 0x0202_2000;
const PROOF_SHA: &str = "5572284f7e32794d94887491742e61552862c57a4e56538b012512731a10a04c";

#[derive(Deserialize)]
struct Witness {
    load: u32,
    pool: u32,
    root: u32,
    length: u32,
    variant: u8,
    kind: String,
}

#[derive(Deserialize)]
struct Proof {
    witnesses: Vec<Witness>,
    new_ranges: Vec<SourceRange>,
}

fn literal(machine: &mut Machine, rom: &[u8], pc: u32, pool: u32) {
    initialize(machine, BASE + pc);
    let half = u16::from_le_bytes(rom[pc as usize..pc as usize + 2].try_into().unwrap());
    assert_eq!(half & 0xf800, 0x4800);
    execute_until(machine, BASE + pc + 2, 2);
    let expected = u32::from_le_bytes(rom[pool as usize..pool as usize + 4].try_into().unwrap());
    assert_eq!(machine.cpu.regs[usize::from((half >> 8) & 7)], expected);
}

fn original_readers(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    for witness in &proof.witnesses {
        literal(machine, rom, witness.load, witness.pool);
    }
    literal(machine, rom, 0x0dd2ca, 0x0dd2e0);
    literal(machine, rom, 0x0dd408, 0x0dd420);
    for witness in &proof.witnesses {
        if witness.kind == "records" {
            initialize(machine, BASE + 0x0dc950);
            machine.cpu.regs[5] = TASK;
            machine.bus.write32(machine.cpu.regs[13] + 0x48, MESSAGE);
            machine.bus.write32(MESSAGE + 4, BASE + witness.root);
            machine.bus.write16(MESSAGE + 0x14, u16::from(witness.variant));
            machine.bus.write16(MESSAGE + 0x16, 7);
            machine.bus.write16(MESSAGE + 0x18, 0);
            execute_until(machine, BASE + 0x0dc9a6, 500);
            assert_eq!(witness.length, 4 << witness.variant);
            for byte in 0..witness.length {
                assert_eq!(machine.bus.read8(TASK + 0x18 + byte), rom[(witness.root + byte) as usize]);
            }
        } else {
            assert_eq!(witness.kind, "scanline");
            initialize(machine, BASE + 0x0dceb8);
            machine.cpu.regs[4] = PARAMETER;
            machine.cpu.regs[5] = TASK;
            machine.cpu.regs[7] = MESSAGE;
            machine.bus.write32(PARAMETER + 4, BASE + witness.root);
            machine.bus.write16(MESSAGE + 0x16, 0);
            execute_until(machine, BASE + 0x0dcf06, 10_000);
            assert_eq!(machine.cpu.regs[2], BASE + witness.root + witness.length);
            let mut value = 0xffffu16;
            let mut index = 0;
            for &count in &rom[witness.root as usize..(witness.root + witness.length) as usize] {
                value = value.wrapping_add(1);
                for _ in 0..count {
                    assert_eq!(machine.bus.read16(TASK + 0x0e + 2 * index), value);
                    value = value.wrapping_sub(1);
                    index += 1;
                }
            }
            assert_eq!(index, 160);
        }
    }
}

#[test]
#[ignore = "Exact EUR ROM, E691 proof and e396/e397 datasets"]
fn european_effect_tables_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof = fs::read(input("FFTA_TABLE_PROOF")).unwrap();
    assert_eq!(digest(&proof), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof).unwrap();
    assert_eq!((proof.witnesses.len(), proof.new_ranges.len()), (17, 34));
    let mut previous = read_dataset(&input("FFTA_TABLE_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_TABLE_DATASET")).unwrap();
    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    assert_eq!(managed.bus.rom_resources().unwrap().packed_source_bus_bytes(EFFECT_TABLE_SOURCES_ID), None);
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    previous.manifest.extractor_revision = dataset.manifest.extractor_revision;
    previous.manifest.decoder_revision = dataset.manifest.decoder_revision;
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    let resource = dataset.manifest.resources.last_mut().unwrap();
    assert_eq!(resource.id, EFFECT_TABLE_SOURCES_ID);
    assert_eq!(resource.sources, proof.new_ranges);
    let packed = dataset.packed_source_bytes.get_mut(EFFECT_TABLE_SOURCES_ID).unwrap();
    assert_eq!(packed.len(), 350);
    packed[0] ^= 1;
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));

    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    let before = owner.packed_source_bus_bytes(EFFECT_TABLE_SOURCES_ID).unwrap();
    original_readers(&mut raw, &rom, &proof);
    original_readers(&mut managed, &rom, &proof);
    let reads = owner.packed_source_bus_bytes(EFFECT_TABLE_SOURCES_ID).unwrap() - before;
    assert!(reads > 0);
    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    same_state(&raw, &managed, BASE + 0x0dcf06);
    fs::write(input("FFTA_TABLE_RESULT"), serde_json::to_vec_pretty(&serde_json::json!({
        "status": "PASS", "source_bytes": 350, "record_cases": 11, "records_copied": 18,
        "scanline_cases": 6, "scanlines_expanded": 960, "literal_loads": 19,
        "original_read_bytes": reads, "mixed_mirror_boundary_checks": boundaries,
        "predecessor_attached": true, "invalid_candidates_rejected": 2,
        "full_state_and_clock_equal": true,
    })).unwrap()).unwrap();
}
