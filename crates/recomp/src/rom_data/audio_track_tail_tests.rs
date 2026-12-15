//! Controlled EUR M4A readers. A normal GOTO skips the post-jump commands.
use super::{
    attach_dataset,
    conditional_audio_note_tests::{check_audio_boundaries, host_view},
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    read_dataset,
};
use gba_core::{
    Bus, Machine,
    ffta_rom::{EUROPE_SHA256, digest},
    rom_data::{AUDIO_TRACK_TAILS_ID, SourceRange, audio_sequences::CLOCK_OFFSET},
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const PLAYER: u32 = 0x0201_0000;
const TRACK: u32 = 0x0201_0100;
const CURSOR: u32 = TRACK + 0x40;
const RETURN: u32 = BASE + 0x300;
const PROOF_SHA: &str = "5bce8db700659597012b0cbb9c6034adb4584db18787c2d84e2fc3f54ccb742c";

#[derive(Deserialize)]
struct Proof {
    new_ranges: Vec<SourceRange>,
    excluded_end: u32,
}

fn jumps(machine: &mut Machine, rom: &[u8], spans: &[SourceRange]) {
    for span in spans {
        let end = span.offset as usize;
        let target = u32::from_le_bytes(rom[end - 4..end].try_into().unwrap());
        initialize(machine, 0x0814_8330);
        machine.cpu.regs[1] = TRACK;
        machine.bus.write32(CURSOR, BASE + span.offset - 4);
        execute_until(machine, RETURN, 48);
        assert_eq!(machine.bus.read32(CURSOR), target);
    }
}

fn commands(machine: &mut Machine, rom: &[u8], spans: &[SourceRange]) {
    let mut counts = [0; 3];
    for span in spans {
        let mut offset = span.offset;
        let end = offset + span.length;
        // Enter the original dispatch prefix with a controlled track cursor.
        machine.bus.write32(CURSOR, BASE + offset);
        machine.bus.write8(TRACK, 0x80);
        machine.bus.write32(TRACK + 0x20, 0);
        while offset < end {
            initialize(machine, 0x0814_85ac);
            machine.cpu.regs[5] = TRACK;
            execute_until(machine, 0x0814_85c2, 12);
            let command = rom[offset as usize];
            assert_eq!(machine.cpu.regs[1], u32::from(command));
            offset += 1;
            match command {
                0x80..=0xb0 => {
                    execute_until(machine, 0x0814_8604, 16);
                    let clock = rom[CLOCK_OFFSET as usize + usize::from(command - 0x80)];
                    assert_eq!(machine.bus.read8(TRACK + 1), clock);
                    counts[0] += 1;
                }
                0xcf..=0xff => {
                    initialize(machine, 0x0814_87cc);
                    machine.cpu.regs[0] = u32::from(command - 0xcf);
                    machine.cpu.regs[1] = PLAYER;
                    machine.cpu.regs[2] = TRACK;
                    execute_until(machine, 0x0814_8812, 48);
                    let clock = rom[CLOCK_OFFSET as usize + usize::from(command - 0xcf)];
                    assert_eq!(machine.bus.read8(TRACK + 4), clock);
                    assert_eq!(machine.bus.read8(TRACK + 5), rom[offset as usize]);
                    assert_eq!(machine.bus.read8(TRACK + 6), rom[offset as usize + 1]);
                    offset += 2;
                    counts[1] += 1;
                }
                0xb1 => {
                    assert_eq!(offset, end);
                    initialize(machine, 0x0814_82c0);
                    machine.cpu.regs[1] = TRACK;
                    execute_until(machine, RETURN, 24);
                    assert_eq!(machine.bus.read8(TRACK), 0);
                    counts[2] += 1;
                }
                _ => panic!("Unexpected tail command {command:#x}"),
            }
            assert_eq!(machine.bus.read32(CURSOR), BASE + offset);
        }
    }
    assert_eq!(counts, [46_523, 6, 401]);
}

#[test]
#[ignore = "Exact EUR ROM, E683 proof and e392/e393 datasets"]
fn european_m4a_track_tails_feed_original_and_host_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof = fs::read(input("FFTA_TAIL_PROOF")).unwrap();
    assert_eq!(digest(&proof), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof).unwrap();
    let spans = &proof.new_ranges;
    assert_eq!(spans.len(), 401);
    let mut previous = read_dataset(&input("FFTA_TAIL_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_TAIL_DATASET")).unwrap();
    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    assert_eq!(
        managed
            .bus
            .rom_resources()
            .unwrap()
            .packed_source_bus_bytes(AUDIO_TRACK_TAILS_ID),
        None
    );
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    previous.manifest.extractor_revision = dataset.manifest.extractor_revision;
    previous.manifest.decoder_revision = dataset.manifest.decoder_revision;
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    let resource = dataset.manifest.resources.last_mut().unwrap();
    assert_eq!(resource.id, AUDIO_TRACK_TAILS_ID);
    assert_eq!(&resource.sources, spans);
    let packed = dataset
        .packed_source_bytes
        .get_mut(AUDIO_TRACK_TAILS_ID)
        .unwrap();
    let source_bytes = packed.len();
    assert_eq!(source_bytes, 46_942);
    packed[0] ^= 1;
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));

    for s in spans {
        flip(&mut managed, s.offset, s.length);
    }
    let usage = || {
        owner
            .packed_source_usage()
            .into_iter()
            .find(|r| r.0 == AUDIO_TRACK_TAILS_ID)
            .unwrap()
    };
    let before = usage().1;
    jumps(&mut raw, &rom, spans);
    jumps(&mut managed, &rom, spans);
    assert_eq!(usage().1, before, "GOTO must skip the suffix");
    commands(&mut raw, &rom, spans);
    commands(&mut managed, &rom, spans);
    let read = usage().1 - before;
    // The six note readers also peek at the next wait to check for an extension.
    assert_eq!(read, 46_942 + 6);
    let before_host = usage().2;
    for s in spans {
        for offset in s.offset..s.offset + s.length {
            assert_eq!(
                host_view(&managed).u8(BASE + offset),
                Some(rom[offset as usize])
            );
        }
    }
    let host = usage().2 - before_host;
    assert_eq!(host, 46_942);
    let mixed = check_audio_boundaries(&mut raw, &mut managed, spans);
    assert_eq!(mixed, 401 * 2 * 7 * 3 * 3);
    // The extra FINE after the first terminator must still come from raw ROM.
    flip(&mut managed, proof.excluded_end, 1);
    let changed = !rom[proof.excluded_end as usize];
    assert_eq!(managed.bus.read8(BASE + proof.excluded_end), changed);
    assert_eq!(
        host_view(&managed).u8(BASE + proof.excluded_end),
        Some(changed)
    );
    flip(&mut managed, proof.excluded_end, 1);
    for s in spans {
        flip(&mut managed, s.offset, s.length);
    }
    same_state(&raw, &managed, RETURN);
    fs::write(
        input("FFTA_TAIL_RESULT"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "status": "PASS", "jumps": spans.len(), "source_bytes": source_bytes,
            "original_read_bytes": read, "host_bytes": host, "mixed_mirror_checks": mixed,
            "predecessor_attached": true, "invalid_candidates_rejected": 2,
            "full_state_and_clock_equal": true,
        }))
        .unwrap(),
    )
    .unwrap();
}
