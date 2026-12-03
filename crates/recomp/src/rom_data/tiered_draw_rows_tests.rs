//! Verify the original European tiered item draw builder against e387.

use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::rom_data::{SourceRange, TIERED_DRAW_ROWS_ID};
use gba_core::{
    Bus, Machine,
    ffta_rom::{EUROPE_SHA256, digest},
};
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const RETURN: u32 = BASE + 0x300;
const BUILDER: u32 = BASE + 0x0cf994;
const ROW_INDEX: u32 = 0x0200_1f6a;
const OUTPUT: u32 = 0x0200_2e64;
const TABLE: u32 = 0x6e87fe;
const ROW_BYTES: u32 = 58;
const ROWS: u32 = 7;
const RUNS_PER_ROW: u32 = 24;
// The neighbouring owners: item-effect parameters and the White Flowers rows.
const PRIOR_OWNERS: [(u32, u32); 2] = [(0x6e879c, 98), (0x6e8994, 40)];

fn expected_ranges(rom: &[u8]) -> Vec<SourceRange> {
    [
        (0x0cfa24, 4, "table-bank-reader-literal"),
        (0x0cfa60, 4, "table-bank-reader-literal"),
        (0x0cfaa0, 4, "table-bank-reader-literal"),
        (0x0cfaf8, 4, "table-bank-reader-literal"),
        (TABLE, ROW_BYTES * ROWS, "tiered-draw-rows"),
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

/// Run the literal loads, then the whole builder for every producer value.
/// Returns the number of drawn entries checked against the original rows.
fn check_original_reader(machine: &mut Machine, rom: &[u8]) -> u32 {
    for (pc, register) in [(0x0cf9ec, 7), (0x0cfa30, 7), (0x0cfa70, 7), (0x0cfaac, 1)] {
        initialize(machine, BASE + pc);
        execute_until(machine, BASE + pc + 2, 2);
        assert_eq!(machine.cpu.regs[register], BASE + TABLE, "literal at {pc:06x}");
    }
    let mut drawn = 0;
    for row in 0..ROWS {
        let start = (TABLE + row * ROW_BYTES) as usize;
        let columns = &rom[start..start + 46];
        assert!(rom[start + 46..start + ROW_BYTES as usize].iter().all(|byte| *byte == 0));
        for _ in 0..RUNS_PER_ROW {
            initialize(machine, BUILDER);
            machine.bus.write8(ROW_INDEX, row as u8);
            execute_until(machine, RETURN, 200_000);
            let mut tail = false;
            for slot in 0..20 {
                let value = machine.bus.read8(OUTPUT + slot);
                if value == 0 {
                    tail = true;
                    continue;
                }
                // A zero ends the drawn prefix; the builder may add 0x55 to a
                // drawn item after checking its 16-byte record.
                assert!(!tail, "row {row} slot {slot} follows the zero tail");
                assert!(
                    columns.contains(&value) || value > 0x55 && columns.contains(&(value - 0x55)),
                    "row {row} slot {slot} value {value:#x}"
                );
                drawn += 1;
            }
        }
    }
    drawn
}

#[test]
#[ignore = "Exact EUR ROM and e386/e387 datasets"]
fn european_tiered_draw_rows_feed_original_builder() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let ranges = expected_ranges(&rom);
    let mut previous = read_dataset(&input("FFTA_TIERED_DRAW_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_TIERED_DRAW_DATASET")).unwrap();
    assert_eq!(
        (previous.manifest.extractor_revision, previous.manifest.decoder_revision),
        (386, 385)
    );
    assert_eq!(
        (dataset.manifest.extractor_revision, dataset.manifest.decoder_revision),
        (387, 386)
    );
    let mut raw = crate::make_machine(rom.clone(), None);
    let mut managed = crate::make_machine(rom.clone(), None);
    attach_dataset(&mut managed, &previous).unwrap();
    assert!(
        managed
            .bus
            .rom_resources()
            .unwrap()
            .packed_source_bus_bytes(TIERED_DRAW_ROWS_ID)
            .is_none()
    );
    attach_dataset(&mut managed, &dataset).unwrap();
    let active = managed.bus.rom_resources().unwrap().clone();
    (previous.manifest.extractor_revision, previous.manifest.decoder_revision) = (387, 386);
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));

    let resource = dataset
        .manifest
        .resources
        .iter_mut()
        .find(|item| item.id == TIERED_DRAW_ROWS_ID)
        .unwrap();
    assert_eq!(resource.sources, ranges);
    let packed = dataset.packed_source_bytes.get_mut(TIERED_DRAW_ROWS_ID).unwrap();
    assert_eq!(packed.len(), 422);
    packed[16] ^= 1;
    resource.sources[4].sha256 = digest(&packed[16..]);
    resource.sha256 = digest(packed);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));

    // Corrupt every new source byte and both neighbours in the managed ROM
    // image: correct results must come from the dataset owners.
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
    // The byte before the first reader literal is unowned code.
    let neighbor = 0x0cfa23;
    flip(&mut managed, neighbor, 1);
    assert_eq!(managed.bus.read8(BASE + neighbor), !raw.bus.read8(BASE + neighbor));
    flip(&mut managed, neighbor, 1);

    let before = active.packed_source_bus_bytes(TIERED_DRAW_ROWS_ID).unwrap();
    let raw_drawn = check_original_reader(&mut raw, &rom);
    let managed_drawn = check_original_reader(&mut managed, &rom);
    let managed_reads = active.packed_source_bus_bytes(TIERED_DRAW_ROWS_ID).unwrap() - before;
    assert_eq!(raw_drawn, managed_drawn);
    assert!(raw_drawn >= ROWS * RUNS_PER_ROW * 10);
    assert!(managed_reads >= u64::from(managed_drawn));
    for span in &ranges {
        flip(&mut managed, span.offset, span.length);
    }
    for (offset, length) in PRIOR_OWNERS {
        flip(&mut managed, offset, length);
    }
    same_state(&raw, &managed, RETURN);
    let result = serde_json::json!({
        "status": "PASS", "source_bytes": 422, "literal_cases": 4,
        "rows": ROWS, "builder_runs": ROWS * RUNS_PER_ROW, "drawn_entries": managed_drawn,
        "managed_reads": managed_reads, "prior_owner_bytes": 138,
        "mixed_mirror_boundary_checks": boundaries, "raw_neighbor_preserved": true,
        "predecessor_attached": true, "invalid_candidates_rejected": 2,
        "full_state_and_clock_equal": true,
    });
    fs::write(input("FFTA_TIERED_DRAW_RESULT"), serde_json::to_vec_pretty(&result).unwrap()).unwrap();
}
