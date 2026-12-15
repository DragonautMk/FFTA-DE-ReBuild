//! Verify conditional EUR M4A byte views through the original note reader and MP2K.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    read_dataset,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    mp2k::MemView,
    rom_data::{SourceRange, PHYSICAL_AUDIO_BANKS_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const PLAYER: u32 = 0x0201_0000;
const TRACK: u32 = 0x0201_0100;
const OPERAND: u32 = 0x0202_3000;
const TONE_ROOT: u32 = 0x14d9fc;
const TONE_END: u32 = 0x14e938;
const VIEW_ROOT: u32 = 0x14f154;
const VIEW_END: u32 = 0x14f4f4;
const PROOF_SHA: &str = "6bf62e52c8128545968d62604e0db6729a01b6c51a80585f60d23977118ee395";

#[derive(Deserialize)]
struct Map {
    tone: u32,
    map_offset: u32,
}

#[derive(Deserialize)]
struct Rhythm {
    tone: u32,
    root: u32,
}

#[derive(Deserialize)]
struct Proof {
    maps: Vec<Map>,
    rhythm: Rhythm,
    tones: Vec<serde_json::Value>,
    waves: Vec<serde_json::Value>,
    cgb: Vec<u32>,
    new_ranges: Vec<SourceRange>,
}

pub(super) fn host_view(machine: &Machine) -> MemView<'_> {
    MemView {
        pack: None,
        rom: &machine.bus.rom,
        ewram: &machine.bus.ewram,
        iwram: &machine.bus.iwram,
        resources: machine.bus.rom_resources().map(Arc::as_ref),
    }
}

fn views(raw: &mut Machine, managed: &mut Machine, spans: &[SourceRange]) -> u32 {
    for offset in VIEW_ROOT..VIEW_END {
        let address = BASE + offset;
        let expected = raw.bus.read8(address);
        assert_eq!(
            managed.bus.read8(address),
            expected,
            "guest byte {offset:#x}"
        );
        assert_eq!(
            host_view(managed).u8(address),
            Some(expected),
            "host byte {offset:#x}"
        );
    }
    check_audio_boundaries(raw, managed, spans)
}

pub(super) fn check_audio_boundaries(
    raw: &mut Machine,
    managed: &mut Machine,
    spans: &[SourceRange],
) -> u32 {
    let mut mixed = 0;
    for span in spans {
        for boundary in [span.offset, span.offset + span.length] {
            for offset in boundary - 3..=boundary + 3 {
                for base in [BASE, 0x0a00_0000, 0x0c00_0000] {
                    let address = base + offset;
                    assert_eq!(managed.bus.read16(address), raw.bus.read16(address));
                    assert_eq!(managed.bus.read32(address), raw.bus.read32(address));
                    assert_eq!(
                        host_view(managed).bytes::<4>(address),
                        host_view(raw).bytes::<4>(address)
                    );
                    mixed += 3;
                }
            }
        }
    }
    mixed
}

fn note(machine: &mut Machine, rom: &[u8], parent: u32, key: u8, target: u32, rhythm: bool) {
    initialize(machine, 0x0814_87cc);
    machine.cpu.regs[0] = 0;
    machine.cpu.regs[1] = PLAYER;
    machine.cpu.regs[2] = TRACK;
    for i in 0..12 {
        machine
            .bus
            .write8(TRACK + 0x24 + i, rom[(parent + i) as usize]);
    }
    machine.bus.write8(TRACK + 5, key);
    machine.bus.write32(TRACK + 0x40, OPERAND);
    execute_until(machine, 0x0814_8840, 100);
    assert_eq!(
        machine.cpu.regs[9],
        BASE + target,
        "parent {parent:#x}, key {key}"
    );
    assert_eq!(machine.cpu.regs[3], u32::from(key));
    if rom[target as usize] & 0xc0 != 0 {
        execute_until(machine, 0x0814_89b2, 8);
    } else {
        execute_until(machine, 0x0814_8868, 32);
        let expected = if rhythm {
            rom[target as usize + 1]
        } else {
            key
        };
        assert_eq!(machine.cpu.regs[3], u32::from(expected));
    }
}

fn all_notes(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    machine.bus.write32(0x0300_7ff0, 0x0200_84e0);
    machine.bus.write8(OPERAND, 0x80);
    for map in &proof.maps {
        for key in 0..=u8::MAX {
            let selector = u32::from(rom[(map.map_offset + u32::from(key)) as usize]);
            note(
                machine,
                rom,
                map.tone,
                key,
                TONE_ROOT + 12 * selector,
                false,
            );
        }
    }
    for key in 0..=u8::MAX {
        note(
            machine,
            rom,
            proof.rhythm.tone,
            key,
            proof.rhythm.root + 12 * u32::from(key),
            true,
        );
    }
}

#[test]
#[ignore = "Exact EUR ROM, E679 source proof and managed e391/e392 datasets"]
fn european_conditional_m4a_note_sources_feed_original_and_host_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof = fs::read(input("FFTA_CONDITIONAL_AUDIO_PROOF")).unwrap();
    assert_eq!(digest(&proof), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof).unwrap();
    assert_eq!(
        (
            proof.maps.len(),
            proof.tones.len(),
            proof.waves.len(),
            proof.cgb.len()
        ),
        (8, 325, 212, 8)
    );
    assert_eq!(proof.new_ranges.len(), 29);
    assert_eq!(proof.new_ranges.iter().map(|s| s.length).sum::<u32>(), 449);
    let mut previous = read_dataset(&input("FFTA_CONDITIONAL_AUDIO_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_CONDITIONAL_AUDIO_DATASET")).unwrap();
    assert_eq!(
        (
            previous.manifest.extractor_revision,
            previous.manifest.decoder_revision
        ),
        (391, 390)
    );
    assert_eq!(
        (
            dataset.manifest.extractor_revision,
            dataset.manifest.decoder_revision
        ),
        (392, 391)
    );
    let mut raw = Machine::new(rom.clone());
    let mut managed = Machine::new(rom.clone());
    attach_dataset(&mut managed, &previous).unwrap();
    attach_dataset(&mut managed, &dataset).unwrap();
    let owner = managed.bus.rom_resources().unwrap().clone();
    (
        previous.manifest.extractor_revision,
        previous.manifest.decoder_revision,
    ) = (392, 391);
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));
    let resource = dataset
        .manifest
        .resources
        .iter_mut()
        .find(|r| r.id == PHYSICAL_AUDIO_BANKS_ID)
        .unwrap();
    let additions: Vec<_> = resource
        .sources
        .iter()
        .filter(|s| s.role == "conditional-note-byte-view")
        .cloned()
        .collect();
    assert_eq!(additions, proof.new_ranges);
    let packed = dataset
        .packed_source_bytes
        .get_mut(PHYSICAL_AUDIO_BANKS_ID)
        .unwrap();
    packed[0] ^= 1;
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &owner));

    // Poison both new bytes and the existing tone/CGB aliases in the complete
    // conditional view; the extracted owners must serve all accesses.
    flip(&mut managed, TONE_ROOT, TONE_END - TONE_ROOT);
    flip(&mut managed, VIEW_ROOT, VIEW_END - VIEW_ROOT);
    let mixed = views(&mut raw, &mut managed, &proof.new_ranges);
    assert_eq!(mixed, 3_654);
    let before = owner
        .packed_source_bus_bytes(PHYSICAL_AUDIO_BANKS_ID)
        .unwrap();
    all_notes(&mut raw, &rom, &proof);
    all_notes(&mut managed, &rom, &proof);
    let original_read_bytes = owner
        .packed_source_bus_bytes(PHYSICAL_AUDIO_BANKS_ID)
        .unwrap()
        - before;
    assert!(original_read_bytes > 0);
    flip(&mut managed, TONE_ROOT, TONE_END - TONE_ROOT);
    flip(&mut managed, VIEW_ROOT, VIEW_END - VIEW_ROOT);
    same_state(&raw, &managed, 0x0814_8868);
    fs::write(
        input("FFTA_CONDITIONAL_AUDIO_RESULT"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "status": "PASS", "source_bytes": 449, "view_bytes": VIEW_END - VIEW_ROOT,
            "map_cases": 8 * 256, "rhythm_cases": 256, "tone_records": proof.tones.len(),
            "mixed_mirror_checks": mixed, "original_read_bytes": original_read_bytes,
            "predecessor_attached": true, "invalid_candidates_rejected": 2,
            "full_state_and_clock_equal": true,
        }))
        .unwrap(),
    )
    .unwrap();
}
