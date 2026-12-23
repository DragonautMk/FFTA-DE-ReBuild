//! Verify branch-selected palette programs against their original readers.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    palette_program_runtime_tests::{original, Probe},
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{palette_programs::{Parameter, ProducerData}, SourceRange, PALETTE_PROGRAMS_ID},
    Machine,
};
use serde::Deserialize;
use std::{collections::BTreeSet, fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const PROOF_SHA: &str = "04eea89214c471233c778dfa8cd9015cea22e666596e0da226daf3124ae63acd";

#[derive(Deserialize)]
struct Witness {
    root: u32,
    pc: u32,
    pool: u32,
    call: u32,
}

#[derive(Deserialize)]
struct Proof {
    roots: Vec<u32>,
    witnesses: Vec<Witness>,
    new_ranges: Vec<SourceRange>,
}

fn branch_paths(machine: &mut Machine, witnesses: &[Witness]) {
    for witness in witnesses {
        initialize(machine, BASE + witness.pc);
        execute_until(machine, BASE + witness.call, 16);
        assert_eq!(machine.cpu.regs[0], BASE + witness.root);
    }
}

fn compare_with_restored_rom(raw: &Machine, managed: &mut Machine, spans: &[SourceRange], pc: u32) {
    // Snapshot identity hashes the cartridge. Restore it only for comparison,
    // then poison the backing again before the next original reader executes.
    for span in spans {
        flip(managed, span.offset, span.length);
    }
    same_state(raw, managed, pc);
    for span in spans {
        flip(managed, span.offset, span.length);
    }
}

#[test]
#[ignore = "Exact EUR ROM, E689 proof and e395/e396 datasets"]
fn european_branch_palettes_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof = fs::read(input("FFTA_BRANCH_PALETTE_PROOF")).unwrap();
    assert_eq!(digest(&proof), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof).unwrap();
    assert_eq!((proof.roots.len(), proof.witnesses.len(), proof.new_ranges.len()), (13, 14, 27));
    let mut previous = read_dataset(&input("FFTA_BRANCH_PALETTE_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_BRANCH_PALETTE_DATASET")).unwrap();
    let old = previous.palette_programs.as_ref().unwrap();
    let data = dataset.palette_programs.as_ref().unwrap().clone();
    assert_eq!((old.programs.len(), old.producers.len()), (230, 25));
    assert_eq!((data.programs.len(), data.producers.len()), (243, 39));
    assert_eq!(&data.programs[..230], &old.programs);
    assert_eq!(&data.producers[..25], &old.producers);
    assert_eq!(data.programs[230..].iter().map(|p| p.source_offset).collect::<Vec<_>>(), proof.roots);
    for (producer, witness) in data.producers[25..].iter().zip(&proof.witnesses) {
        assert_eq!(producer.source_offset, witness.pool);
        let ProducerData::Pointers { programs } = &producer.data else { panic!("branch literal is not a pointer") };
        assert_eq!(programs.len(), 1);
        assert_eq!(data.programs[usize::from(programs[0].unwrap())].source_offset, witness.root);
    }

    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    previous.manifest.extractor_revision = dataset.manifest.extractor_revision;
    previous.manifest.decoder_revision = dataset.manifest.decoder_revision;
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    dataset.palette_programs.as_mut().unwrap().programs[230].header.initial_delay ^= 1;
    let bytes = serde_json::to_vec_pretty(dataset.palette_programs.as_ref().unwrap()).unwrap();
    let resource = dataset.manifest.resources.iter_mut().find(|r| r.id == PALETTE_PROGRAMS_ID).unwrap();
    resource.sha256 = digest(&bytes);
    dataset.palette_programs_bytes = Some(bytes);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));

    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    let before = owner.palette_programs_stats().unwrap().source_bytes;
    branch_paths(&mut raw, &proof.witnesses);
    branch_paths(&mut managed, &proof.witnesses);
    compare_with_restored_rom(&raw, &mut managed, &proof.new_ranges, BASE + proof.witnesses.last().unwrap().call);
    let mut pcs = BTreeSet::new();
    let mut commands = 0;
    let mut color_cases = 0;
    let mut queued_colors = 0;
    for id in 230..243 {
        for probe in [Probe::Header(id), Probe::Count(id)] {
            original(&mut raw, &probe, &data, &mut pcs);
            original(&mut managed, &probe, &data, &mut pcs);
            compare_with_restored_rom(&raw, &mut managed, &proof.new_ranges, 0x080d80d8);
        }
        for (index, command) in data.programs[usize::from(id)].commands.iter().enumerate() {
            let probe = Probe::Command(id, index as u8);
            original(&mut raw, &probe, &data, &mut pcs);
            original(&mut managed, &probe, &data, &mut pcs);
            compare_with_restored_rom(&raw, &mut managed, &proof.new_ranges, 0x080d7d24);
            commands += 1;
            if command.opcode == 0 && command.mode != 0 {
                let probe = Probe::QueuedColor(id, index as u8);
                original(&mut raw, &probe, &data, &mut pcs);
                original(&mut managed, &probe, &data, &mut pcs);
                let Parameter::ColorWords { colors } = &command.parameter else { panic!("missing queued colors") };
                for (n, color) in colors.iter().enumerate() {
                    let at = 0x3e68 + 12 * (usize::from(data.programs[usize::from(id)].header.first_color()) + n);
                    assert_eq!(u16::from_le_bytes(raw.bus.iwram[at..at + 2].try_into().unwrap()), *color);
                }
                compare_with_restored_rom(&raw, &mut managed, &proof.new_ranges, 0x0814b744);
                queued_colors += 1;
            }
            if let Parameter::ColorCycle { colors, .. } = &command.parameter {
                for n in 0..colors.len() {
                    let probe = Probe::Color(id, index as u8, (2 * n) as u16);
                    original(&mut raw, &probe, &data, &mut pcs);
                    original(&mut managed, &probe, &data, &mut pcs);
                    compare_with_restored_rom(&raw, &mut managed, &proof.new_ranges, 0x0814a584);
                    color_cases += 1;
                }
            }
        }
    }
    let stats = owner.palette_programs_stats().unwrap();
    let read = stats.source_bytes - before;
    assert!(read > 0 && stats.programs_used >= 13 && stats.producer_tables_used >= 14);
    assert_eq!((commands, queued_colors), (67, 7));
    for span in &proof.new_ranges {
        flip(&mut managed, span.offset, span.length);
    }
    same_state(&raw, &managed, 0x0814a584);
    fs::write(input("FFTA_BRANCH_PALETTE_RESULT"), serde_json::to_vec_pretty(&serde_json::json!({
        "status": "PASS", "added_bytes": 1136, "programs": proof.roots.len(), "commands": commands,
        "branch_paths": proof.witnesses.len(), "color_cases": color_cases, "queued_colors": queued_colors,
        "source_read_bytes": read,
        "mixed_mirror_boundary_checks": boundaries, "predecessor_attached": true,
        "invalid_candidates_rejected": 2, "full_state_and_clock_equal": true,
    })).unwrap()).unwrap();
}
