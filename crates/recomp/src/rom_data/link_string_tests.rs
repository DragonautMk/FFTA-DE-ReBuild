//! Execute the original link string helpers with altered ROM backing.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{SourceRange, LINK_STRING_SOURCES_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const LINK_STATUS: u32 = 0x0300_29c4;
const SEND_LENGTH: u32 = 0x0300_2b50;
const SEND_BYTES: u32 = 0x0300_2b52;
const RECEIVE_BYTES: u32 = 0x0300_2892;
const PROOF_SHA: &str = "47f86eb8e4f3fd8763e855c1faa1a25623cd981580db69350db3e2be88c3ae61";

#[derive(Deserialize)]
struct Witness {
    load: u32,
    register: usize,
    pool: u32,
    root: u32,
    string_bytes: u32,
}

#[derive(Deserialize)]
struct Proof {
    witnesses: Vec<Witness>,
    new_ranges: Vec<SourceRange>,
}

fn original_readers(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    for witness in &proof.witnesses {
        initialize(machine, BASE + witness.load);
        execute_until(machine, BASE + witness.load + 2, 2);
        let expected = u32::from_le_bytes(
            rom[witness.pool as usize..witness.pool as usize + 4].try_into().unwrap(),
        );
        assert_eq!(machine.cpu.regs[witness.register], expected);

        initialize(machine, BASE + 0x147e7c);
        machine.cpu.regs[0] = BASE + witness.root;
        execute_until(machine, BASE + 0x147ebc, 1_000);
        assert_eq!(machine.cpu.regs[0], witness.string_bytes - 1);

        initialize(machine, BASE + 0x003eec);
        machine.cpu.regs[0] = BASE + witness.root;
        machine.bus.write8(LINK_STATUS, 1);
        execute_until(machine, BASE + 0x003f6c, 20_000);
        let length = (witness.string_bytes - 1).min(12);
        assert_eq!(machine.cpu.regs[0], 1);
        assert_eq!(u32::from(machine.bus.read16(SEND_LENGTH)), length);
        for index in 0..length {
            assert_eq!(machine.bus.read8(SEND_BYTES + index), rom[(witness.root + index) as usize]);
        }

        for matches in [true, false] {
            for index in 0..witness.string_bytes {
                let mut byte = rom[(witness.root + index) as usize];
                if !matches && index == 0 {
                    byte ^= 1;
                }
                machine.bus.write8(RECEIVE_BYTES + index, byte);
            }
            initialize(machine, BASE + 0x005058);
            machine.cpu.regs[0] = BASE + witness.root;
            execute_until(machine, BASE + 0x005086, 3_000);
            assert_eq!(machine.cpu.regs[0], u32::from(matches));
        }
    }
}

#[test]
#[ignore = "Exact EUR ROM, E693 proof and e397/e398 datasets"]
fn european_link_strings_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof = fs::read(input("FFTA_LINK_PROOF")).unwrap();
    assert_eq!(digest(&proof), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof).unwrap();
    assert_eq!((proof.witnesses.len(), proof.new_ranges.len()), (20, 12));
    let mut previous = read_dataset(&input("FFTA_LINK_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_LINK_DATASET")).unwrap();
    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    assert_eq!(managed.bus.rom_resources().unwrap().packed_source_bus_bytes(LINK_STRING_SOURCES_ID), None);
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    previous.manifest.extractor_revision = dataset.manifest.extractor_revision;
    previous.manifest.decoder_revision = dataset.manifest.decoder_revision;
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    let resource = dataset.manifest.resources.last_mut().unwrap();
    assert_eq!(resource.id, LINK_STRING_SOURCES_ID);
    assert_eq!(resource.sources, proof.new_ranges);
    let packed = dataset.packed_source_bytes.get_mut(LINK_STRING_SOURCES_ID).unwrap();
    assert_eq!(packed.len(), 308);
    packed[0] ^= 1;
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));

    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    let before = owner.packed_source_bus_bytes(LINK_STRING_SOURCES_ID).unwrap();
    original_readers(&mut raw, &rom, &proof);
    original_readers(&mut managed, &rom, &proof);
    let reads = owner.packed_source_bus_bytes(LINK_STRING_SOURCES_ID).unwrap() - before;
    assert!(reads > 0);
    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    same_state(&raw, &managed, BASE + 0x005086);
    fs::write(input("FFTA_LINK_RESULT"), serde_json::to_vec_pretty(&serde_json::json!({
        "status": "PASS", "source_bytes": 308, "literal_loads": 20,
        "length_cases": 20, "send_cases": 20, "compare_cases": 40,
        "original_read_bytes": reads, "mixed_mirror_boundary_checks": boundaries,
        "predecessor_attached": true, "invalid_candidates_rejected": 2,
        "full_state_and_clock_equal": true,
    })).unwrap()).unwrap();
}
