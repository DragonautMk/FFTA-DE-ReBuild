//! Verify the original European configuration and callback readers.

use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    map_height_digits_tests::install_transfer_queue_code,
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    Bus, Machine,
    ffta_rom::{EUROPE_SHA256, digest},
    rom_data::{CONFIGURATION_CALLBACK_SOURCES_ID, SourceRange},
};
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const CONTEXT: u32 = 0x0202_0000;
const CONFIG: u32 = 0x3976e8;
const SELECTORS: u32 = 0x397768;
const CALLBACKS: u32 = 0x397770;
const PRIOR_OWNERS: [(u32, u32); 2] = [(0x3976e8, 14), (0x397884, 14)];

fn expected_ranges(rom: &[u8]) -> Vec<SourceRange> {
    [
        (0x05fb64, 4, "configuration-reader-literal"),
        (0x061e38, 4, "configuration-reader-literal"),
        (0x061eb4, 4, "configuration-reader-literal"),
        (0x061ee0, 4, "configuration-reader-literal"),
        (0x061f94, 4, "configuration-reader-literal"),
        (0x063ab0, 4, "configuration-reader-literal"),
        (0x063ea4, 4, "configuration-reader-literal"),
        (0x3976f6, 114, "configuration-record-bytes"),
        (SELECTORS, 8, "configuration-selector-bytes"),
        (CALLBACKS, 276, "configuration-callback-table"),
    ]
    .into_iter()
    .map(|(offset, length, role): (u32, u32, &str)| SourceRange {
        offset,
        length,
        sha256: digest(&rom[offset as usize..(offset + length) as usize]),
        role: role.into(),
    })
    .collect()
}

fn word(rom: &[u8], offset: u32) -> u32 {
    let at = offset as usize;
    u32::from_le_bytes(rom[at..at + 4].try_into().unwrap())
}

fn original_readers(machine: &mut Machine, rom: &[u8]) {
    install_transfer_queue_code(machine, rom);
    for (pc, register, target) in [
        (0x05fb40, 0, CONFIG),
        (0x061e10, 0, CONFIG),
        (0x061ea4, 0, SELECTORS),
        (0x061ed0, 0, SELECTORS),
        (0x061f1a, 0, SELECTORS),
        (0x063a7c, 1, CALLBACKS),
        (0x063e74, 0, CALLBACKS),
    ] {
        initialize(machine, BASE + pc);
        execute_until(machine, BASE + pc + 2, 2);
        assert_eq!(
            machine.cpu.regs[register],
            BASE + target,
            "literal at {pc:06x}"
        );
    }

    // Execute the original copy through its relocated IWRAM helper. The
    // extra inputs exercise reads outside the eight physical slots and across
    // both prior owners, without placing a bound on the guest byte.
    for index in (0u32..=9).chain([25, 26, 255]) {
        machine.bus.write8(CONTEXT, index as u8);
        for byte in 0..16 {
            machine.bus.write8(CONTEXT + 0x84 + byte, 0xa5);
        }
        initialize(machine, BASE + 0x061e06);
        machine.cpu.regs[7] = CONTEXT;
        execute_until(machine, BASE + 0x061e1e, 1000);
        for byte in 0..16 {
            assert_eq!(
                machine.bus.read8(CONTEXT + 0x84 + byte),
                rom[(CONFIG + index * 16 + byte) as usize],
                "configuration index {index} byte {byte}"
            );
        }
    }

    for index in 0..=6 {
        machine.bus.write16(CONTEXT + 4, index);
        initialize(machine, BASE + 0x061ea4);
        machine.cpu.regs[5] = CONTEXT;
        execute_until(machine, BASE + 0x061f28, 12);
        assert_eq!(
            machine.cpu.regs[0],
            u32::from(rom[(SELECTORS + u32::from(index)) as usize])
        );

        initialize(machine, BASE + 0x061f1a);
        machine.cpu.regs[5] = CONTEXT;
        execute_until(machine, BASE + 0x061f28, 12);
        assert_eq!(
            machine.cpu.regs[0],
            u32::from(rom[(SELECTORS + 1 + u32::from(index)) as usize]) * 2 + 4
        );
    }
    for index in 0..=8 {
        machine.bus.write16(CONTEXT + 4, index);
        initialize(machine, BASE + 0x061ed0);
        machine.cpu.regs[5] = CONTEXT;
        execute_until(machine, BASE + 0x061f28, 12);
        assert_eq!(
            machine.cpu.regs[0],
            u32::from(rom[(SELECTORS - 1 + u32::from(index)) as usize])
        );
    }

    // Reach each actual callback through both original indirect dispatches,
    // stopping at the callback entry before changing unrelated game state.
    for index in 0..69 {
        let target = word(rom, CALLBACKS + index * 4);
        assert_eq!(target & 1, 1);
        initialize(machine, BASE + 0x063a7c);
        machine.cpu.regs[0] = index;
        execute_until(machine, target & !1, 16);
        assert_eq!(machine.cpu.regs[0], target);

        initialize(machine, BASE + 0x063e74);
        machine.cpu.regs[3] = index;
        execute_until(machine, target & !1, 16);
        assert_eq!(machine.cpu.regs[0], target);
    }
    // The guest can address the next existing OBJ owner and later raw data.
    // Stop before dispatch, because these words are not validated callbacks.
    for index in [69, 70, 71, 255] {
        let expected = word(rom, CALLBACKS + index * 4);
        initialize(machine, BASE + 0x063a7c);
        machine.cpu.regs[0] = index;
        execute_until(machine, BASE + 0x063a84, 8);
        assert_eq!(machine.cpu.regs[0], expected);
        initialize(machine, BASE + 0x063e74);
        machine.cpu.regs[3] = index;
        execute_until(machine, BASE + 0x063e7c, 8);
        assert_eq!(machine.cpu.regs[0], expected);
    }

    // The separate original OBJ path passes the shared first slot to the
    // existing draw wrapper. Its list bytes remain under their earlier owner.
    initialize(machine, BASE + 0x05fb3c);
    execute_until(machine, BASE + 0x05fb58, 24);
    assert_eq!(machine.cpu.regs[..4], [BASE + CONFIG, 40, 7, 0]);
    assert_eq!(machine.bus.read16(BASE + CONFIG), 2);
}

#[test]
#[ignore = "Exact EUR ROM and e387/e388 datasets"]
fn european_configuration_callback_sources_feed_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let ranges = expected_ranges(&rom);
    let mut previous = read_dataset(&input("FFTA_CONFIG_CALLBACK_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_CONFIG_CALLBACK_DATASET")).unwrap();
    assert_eq!(
        (
            previous.manifest.extractor_revision,
            previous.manifest.decoder_revision
        ),
        (387, 386)
    );
    assert_eq!(
        (
            dataset.manifest.extractor_revision,
            dataset.manifest.decoder_revision
        ),
        (388, 387)
    );

    let mut raw = crate::make_machine(rom.clone(), None);
    let mut managed = crate::make_machine(rom.clone(), None);
    attach_dataset(&mut managed, &previous).unwrap();
    assert!(
        managed
            .bus
            .rom_resources()
            .unwrap()
            .packed_source_bus_bytes(CONFIGURATION_CALLBACK_SOURCES_ID)
            .is_none()
    );
    attach_dataset(&mut managed, &dataset).unwrap();
    let active = managed.bus.rom_resources().unwrap().clone();
    (
        previous.manifest.extractor_revision,
        previous.manifest.decoder_revision,
    ) = (388, 387);
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));

    let resource = dataset
        .manifest
        .resources
        .iter_mut()
        .find(|item| item.id == CONFIGURATION_CALLBACK_SOURCES_ID)
        .unwrap();
    assert_eq!(resource.sources, ranges);
    let packed = dataset
        .packed_source_bytes
        .get_mut(CONFIGURATION_CALLBACK_SOURCES_ID)
        .unwrap();
    assert_eq!(packed.len(), 426);
    packed[28] ^= 1;
    resource.sources[7].sha256 = digest(&packed[28..28 + 114]);
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));

    for span in &ranges {
        flip(&mut managed, span.offset, span.length);
    }
    for (offset, length) in PRIOR_OWNERS {
        flip(&mut managed, offset, length);
    }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &ranges);
    for (offset, length) in PRIOR_OWNERS {
        for at in offset..offset + length {
            assert_eq!(managed.bus.read8(BASE + at), raw.bus.read8(BASE + at));
        }
    }
    let neighbor = 0x05fb63;
    flip(&mut managed, neighbor, 1);
    assert_eq!(
        managed.bus.read8(BASE + neighbor),
        !raw.bus.read8(BASE + neighbor)
    );
    flip(&mut managed, neighbor, 1);

    let before = active
        .packed_source_bus_bytes(CONFIGURATION_CALLBACK_SOURCES_ID)
        .unwrap();
    original_readers(&mut raw, &rom);
    original_readers(&mut managed, &rom);
    let managed_reads = active
        .packed_source_bus_bytes(CONFIGURATION_CALLBACK_SOURCES_ID)
        .unwrap()
        - before;
    assert!(managed_reads > 0);
    for span in &ranges {
        flip(&mut managed, span.offset, span.length);
    }
    for (offset, length) in PRIOR_OWNERS {
        flip(&mut managed, offset, length);
    }
    same_state(&raw, &managed, BASE + 0x05fb58);
    let result = serde_json::json!({
        "status": "PASS", "source_bytes": 426, "literal_cases": 7,
        "configuration_cases": 13, "selector_cases": 23,
        "callback_dispatches": 138, "out_of_table_cases": 8,
        "prior_owner_bytes": 28, "managed_reads": managed_reads,
        "mixed_mirror_boundary_checks": boundaries, "raw_neighbor_preserved": true,
        "predecessor_attached": true, "invalid_candidates_rejected": 2,
        "full_state_and_clock_equal": true,
    });
    fs::write(
        input("FFTA_CONFIG_CALLBACK_RESULT"),
        serde_json::to_vec_pretty(&result).unwrap(),
    )
    .unwrap();
}
