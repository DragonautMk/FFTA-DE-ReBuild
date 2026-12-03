//! Verify the original EUR remaining compact OBJ constructor sources.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    physical_compact_obj_region_tests::descriptor_reader,
    read_dataset,
    screen_update_table_tests::check_boundaries,
};
use gba_core::{
    ffta_rom::{digest, EUROPE_SHA256},
    rom_data::{SourceRange, PHYSICAL_COMPACT_OBJ_REGION_ID},
    Bus, Machine,
};
use serde::Deserialize;
use std::{fs, sync::Arc};

const BASE: u32 = 0x0800_0000;
const CONTEXT: u32 = 0x0202_0000;
const TASK: u32 = 0x0202_2000;
const PROOF_SHA: &str = "beb14b7863c1c1d2077f8ed1c5676e712fda451772c66dfaa65e7b438c9f997c";

#[derive(Deserialize)]
struct Child {
    root: u32,
}
#[derive(Deserialize)]
struct Row {
    offset: u32,
}
#[derive(Deserialize)]
struct Proof {
    children: Vec<Child>,
    rows: Vec<Row>,
    new_ranges: Vec<SourceRange>,
}

fn word(rom: &[u8], at: u32) -> u32 {
    u32::from_le_bytes(rom[at as usize..at as usize + 4].try_into().unwrap())
}

struct Reader {
    start: u32,
    stop: u32,
    context_register: usize,
    index_offset: u32,
    object_offset: u32,
    task_register: Option<usize>,
    stack_task_offset: u32,
    table: u32,
    slots: u8,
    constant_count: u32,
    count_table: Option<u32>,
}

const READERS: [Reader; 11] = [
    Reader {
        start: 0x0e6de2,
        stop: 0x0e6dfe,
        context_register: 6,
        index_offset: 2,
        object_offset: 0x10,
        task_register: Some(5),
        stack_task_offset: 0,
        table: 0x39b050,
        slots: 2,
        constant_count: 2,
        count_table: None,
    },
    Reader {
        start: 0x0e6fea,
        stop: 0x0e7004,
        context_register: 5,
        index_offset: 2,
        object_offset: 0x10,
        task_register: Some(7),
        stack_task_offset: 0,
        table: 0x39b0c8,
        slots: 2,
        constant_count: 1,
        count_table: None,
    },
    Reader {
        start: 0x0e7074,
        stop: 0x0e7090,
        context_register: 5,
        index_offset: 2,
        object_offset: 0x10,
        task_register: Some(7),
        stack_task_offset: 0,
        table: 0x39b0c8,
        slots: 2,
        constant_count: 1,
        count_table: None,
    },
    Reader {
        start: 0x0e7f76,
        stop: 0x0e7f9a,
        context_register: 7,
        index_offset: 1,
        object_offset: 0x1c,
        task_register: None,
        stack_task_offset: 0x18,
        table: 0x39ba68,
        slots: 2,
        constant_count: 0,
        count_table: Some(0x39ba70),
    },
    Reader {
        start: 0x0ea2e2,
        stop: 0x0ea304,
        context_register: 4,
        index_offset: 1,
        object_offset: 0x14,
        task_register: Some(5),
        stack_task_offset: 0,
        table: 0x39c4a0,
        slots: 2,
        constant_count: 0,
        count_table: Some(0x39c4a8),
    },
    Reader {
        start: 0x0ebd24,
        stop: 0x0ebd48,
        context_register: 5,
        index_offset: 0,
        object_offset: 0x14,
        task_register: Some(8),
        stack_task_offset: 0,
        table: 0x39cf04,
        slots: 3,
        constant_count: 0,
        count_table: Some(0x39cf10),
    },
    Reader {
        start: 0x0ec152,
        stop: 0x0ec176,
        context_register: 5,
        index_offset: 0,
        object_offset: 0x14,
        task_register: Some(8),
        stack_task_offset: 0,
        table: 0x39d174,
        slots: 3,
        constant_count: 0,
        count_table: Some(0x39d180),
    },
    Reader {
        start: 0x0fe3ec,
        stop: 0x0fe408,
        context_register: 6,
        index_offset: 0,
        object_offset: 0x24,
        task_register: Some(7),
        stack_task_offset: 0,
        table: 0x3a19a8,
        slots: 2,
        constant_count: 1,
        count_table: None,
    },
    Reader {
        start: 0x1090f2,
        stop: 0x109110,
        context_register: 6,
        index_offset: 2,
        object_offset: 0x18,
        task_register: Some(9),
        stack_task_offset: 0,
        table: 0x3a4a28,
        slots: 5,
        constant_count: 1,
        count_table: None,
    },
    Reader {
        start: 0x11a8ac,
        stop: 0x11a8c8,
        context_register: 4,
        index_offset: 1,
        object_offset: 0x1c,
        task_register: Some(6),
        stack_task_offset: 0,
        table: 0x3a9fac,
        slots: 4,
        constant_count: 4,
        count_table: None,
    },
    Reader {
        start: 0x11aa22,
        stop: 0x11aa3e,
        context_register: 4,
        index_offset: 1,
        object_offset: 0x1c,
        task_register: Some(6),
        stack_task_offset: 0,
        table: 0x3a9fbc,
        slots: 4,
        constant_count: 4,
        count_table: None,
    },
];

fn read_original_banks(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    for reader in &READERS {
        // Enter at each original reader suffix; live index producers remain unproved.
        for index in (0..reader.slots).chain([reader.slots, 255]) {
            machine.bus.write8(CONTEXT + reader.index_offset, index);
            initialize(machine, BASE + reader.start);
            machine.cpu.regs[reader.context_register] = CONTEXT;
            machine.cpu.regs[2] = reader.constant_count;
            if let Some(reg) = reader.task_register {
                machine.cpu.regs[reg] = TASK;
            } else {
                machine
                    .bus
                    .write32(machine.cpu.regs[13] + reader.stack_task_offset, TASK);
            }
            execute_until(machine, BASE + reader.stop, 40);
            let stack = machine.cpu.regs[13];
            let slot = u32::from(index);
            let count = reader.count_table.map_or(reader.constant_count, |at| {
                u32::from(rom[(at + slot) as usize])
            });
            assert_eq!(machine.bus.read32(stack), count);
            assert_eq!(
                machine.bus.read32(stack + 4),
                CONTEXT + reader.object_offset
            );
            assert_eq!(
                machine.bus.read32(stack + 8),
                word(rom, reader.table + 4 * slot)
            );
            assert_eq!(machine.bus.read32(stack + 12), TASK);
            assert_eq!(machine.cpu.regs[2..4], [0, 1]);
        }
    }
    initialize(machine, BASE + 0x0e99b6);
    machine.cpu.regs[2] = 1;
    machine.cpu.regs[6] = CONTEXT;
    machine.bus.write32(machine.cpu.regs[13] + 0x24, TASK);
    execute_until(machine, BASE + 0x0e99ca, 24);
    let stack = machine.cpu.regs[13];
    assert_eq!(
        [
            machine.bus.read32(stack),
            machine.bus.read32(stack + 4),
            machine.bus.read32(stack + 8),
            machine.bus.read32(stack + 12)
        ],
        [1, CONTEXT + 0x54, BASE + 0x39c188, TASK]
    );
    assert_eq!(machine.cpu.regs[2..4], [0, 0]);

    for index in [0u8, 1, 2, 3, 255] {
        machine.bus.write8(CONTEXT + 6, index);
        initialize(machine, BASE + 0x0fe9da);
        machine.cpu.regs[4] = CONTEXT;
        machine.cpu.regs[9] = TASK;
        execute_until(machine, BASE + 0x0fea06, 40);
        let expected = if index == 1 || index == 2 {
            0x3a1ad4
        } else {
            0x3a1a8c
        };
        let stack = machine.cpu.regs[13];
        assert_eq!(
            [
                machine.bus.read32(stack),
                machine.bus.read32(stack + 4),
                machine.bus.read32(stack + 8),
                machine.bus.read32(stack + 12)
            ],
            [3, CONTEXT + 0x28, BASE + expected, TASK]
        );
        assert_eq!(machine.cpu.regs[2..4], [0, 1]);
    }
    for (start, stop, context_register, count_register, count, task_register, object, source) in [
        (0x102608, 0x10261a, 4, Some(5), 1, 7, 0x1c, 0x3a2dac),
        (0x109e82, 0x109e98, 4, None, 4, 6, 0x0c, 0x3a52e0),
        (0x10bd6e, 0x10bd80, 5, Some(4), 3, 6, 0x18, 0x3a5e30),
    ] {
        initialize(machine, BASE + start);
        machine.cpu.regs[context_register] = CONTEXT;
        if let Some(reg) = count_register {
            machine.cpu.regs[reg] = count;
        }
        machine.cpu.regs[task_register] = TASK;
        execute_until(machine, BASE + stop, 24);
        let stack = machine.cpu.regs[13];
        assert_eq!(
            [
                machine.bus.read32(stack),
                machine.bus.read32(stack + 4),
                machine.bus.read32(stack + 8),
                machine.bus.read32(stack + 12)
            ],
            [count, CONTEXT + object, BASE + source, TASK]
        );
        assert_eq!(machine.cpu.regs[2..4], [0, 1]);
    }
    for row in &proof.rows {
        descriptor_reader(machine, rom, row.offset);
    }
}

#[test]
#[ignore = "Exact EUR ROM, E677 source proof and e390/e391 datasets"]
fn european_remaining_compact_obj_feeds_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof_bytes = fs::read(input("FFTA_REMAINING_OBJ_PROOF")).unwrap();
    assert_eq!(digest(&proof_bytes), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof_bytes).unwrap();
    assert_eq!(
        (
            proof.children.len(),
            proof.rows.len(),
            proof.new_ranges.len()
        ),
        (29, 69, 31)
    );
    assert_eq!(
        proof.new_ranges.iter().map(|span| span.length).sum::<u32>(),
        1866
    );
    let mut previous = read_dataset(&input("FFTA_REMAINING_OBJ_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_REMAINING_OBJ_DATASET")).unwrap();
    assert_eq!(
        (
            previous.manifest.extractor_revision,
            previous.manifest.decoder_revision
        ),
        (390, 389)
    );
    assert_eq!(
        (
            dataset.manifest.extractor_revision,
            dataset.manifest.decoder_revision
        ),
        (391, 390)
    );
    let mut raw = crate::make_machine(rom.clone(), None);
    let mut managed = crate::make_machine(rom.clone(), None);
    attach_dataset(&mut managed, &previous).unwrap();
    attach_dataset(&mut managed, &dataset).unwrap();
    let active = managed.bus.rom_resources().unwrap().clone();
    (
        previous.manifest.extractor_revision,
        previous.manifest.decoder_revision,
    ) = (391, 390);
    assert!(attach_dataset(&mut managed, &previous).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));
    let resource = dataset
        .manifest
        .resources
        .iter_mut()
        .find(|item| item.id == PHYSICAL_COMPACT_OBJ_REGION_ID)
        .unwrap();
    let additions: Vec<_> = resource
        .sources
        .iter()
        .filter(|item| proof.new_ranges.contains(item))
        .collect();
    assert!(additions.into_iter().eq(proof.new_ranges.iter()));
    let first = resource
        .sources
        .iter()
        .position(|item| item == &proof.new_ranges[0])
        .unwrap();
    let offset = resource.sources[..first]
        .iter()
        .map(|span| span.length as usize)
        .sum::<usize>();
    let encoded = dataset
        .packed_source_bytes
        .get_mut(PHYSICAL_COMPACT_OBJ_REGION_ID)
        .unwrap();
    encoded[offset] ^= 1;
    let span = &mut resource.sources[first];
    span.sha256 = digest(&encoded[offset..offset + span.length as usize]);
    resource.sha256 = digest(encoded);
    assert!(attach_dataset(&mut managed, &dataset).is_err());
    assert!(Arc::ptr_eq(managed.bus.rom_resources().unwrap(), &active));
    let owned = proof
        .new_ranges
        .iter()
        .map(|span| (span.offset, span.length))
        .chain(proof.children.iter().map(|child| (child.root, 4)))
        .chain([
            (0x0e99e4, 4),
            (0x39b058, 8),
            (0x39b0d0, 20),
            (0x39c170, 24),
            (0x39cf14, 12),
            (0x3a9e8c, 96),
        ])
        .collect::<Vec<_>>();
    for &(offset, len) in &owned {
        flip(&mut managed, offset, len);
    }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    for neighbor in [0x39ba72, 0x39c4aa] {
        flip(&mut managed, neighbor, 1);
        assert_eq!(
            managed.bus.read8(BASE + neighbor),
            !raw.bus.read8(BASE + neighbor)
        );
        flip(&mut managed, neighbor, 1);
    }
    let before = active
        .packed_source_bus_bytes(PHYSICAL_COMPACT_OBJ_REGION_ID)
        .unwrap();
    read_original_banks(&mut raw, &rom, &proof);
    read_original_banks(&mut managed, &rom, &proof);
    let reads = active
        .packed_source_bus_bytes(PHYSICAL_COMPACT_OBJ_REGION_ID)
        .unwrap()
        - before;
    assert!(reads > 0);
    for (offset, len) in owned {
        flip(&mut managed, offset, len);
    }
    same_state(&raw, &managed, 0x080d_8a14);
    let result = serde_json::json!({
        "status": "PASS", "source_bytes": 1866, "indexed_reader_cases": 31,
        "out_of_table_cases": 22, "direct_reader_cases": 9, "descriptor_cases": proof.rows.len(),
        "physical_owner_bytes_read": reads, "mixed_mirror_boundary_checks": boundaries,
        "raw_neighbor_preserved": true, "predecessor_attached": true,
        "invalid_candidates_rejected": 2, "full_state_and_clock_equal": true,
    });
    fs::write(
        input("FFTA_REMAINING_OBJ_RESULT"),
        serde_json::to_vec_pretty(&result).unwrap(),
    )
    .unwrap();
}
