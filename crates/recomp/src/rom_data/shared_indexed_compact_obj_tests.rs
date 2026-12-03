//! Verify two original European indexed compact OBJ source families.
use super::{
    attach_dataset,
    direct_byte_copy_tests::{flip, input, same_state},
    indexed_reader_bank_tests::{execute_until, initialize},
    map_height_digits_tests::install_transfer_queue_code,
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
const ARGUMENT: u32 = 0x0202_1000;
const TASK: u32 = 0x0202_2000;
const PROOF_SHA: &str = "eeb533e10938131ca160c47ec2cfdbb00511d331759427084e6f029a61c6d147";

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
    mode: u32,
}

const READERS: [Reader; 6] = [
    Reader {
        start: 0x0e4ae4,
        stop: 0x0e4b06,
        context_register: 5,
        index_offset: 2,
        object_offset: 0x1c,
        task_register: Some(6),
        mode: 0,
    },
    Reader {
        start: 0x0e4d76,
        stop: 0x0e4d98,
        context_register: 5,
        index_offset: 2,
        object_offset: 0x0c,
        task_register: Some(6),
        mode: 0,
    },
    Reader {
        start: 0x0e5082,
        stop: 0x0e50a6,
        context_register: 7,
        index_offset: 2,
        object_offset: 0x0c,
        task_register: None,
        mode: 0,
    },
    Reader {
        start: 0x0e5458,
        stop: 0x0e547c,
        context_register: 5,
        index_offset: 6,
        object_offset: 0x18,
        task_register: Some(8),
        mode: 0,
    },
    Reader {
        start: 0x0e5ab4,
        stop: 0x0e5ad6,
        context_register: 6,
        index_offset: 2,
        object_offset: 0x1c,
        task_register: Some(5),
        mode: 1,
    },
    Reader {
        start: 0x0e5da6,
        stop: 0x0e5dc8,
        context_register: 5,
        index_offset: 2,
        object_offset: 0x10,
        task_register: Some(6),
        mode: 1,
    },
];

fn read_original_banks(machine: &mut Machine, rom: &[u8], proof: &Proof) {
    install_transfer_queue_code(machine, rom);
    // These are original byte-indexed readers, including four physical outliers.
    for reader in &READERS {
        for index in (0u8..23).chain([23, 24, 128, 255]) {
            machine.bus.write8(CONTEXT + reader.index_offset, index);
            initialize(machine, BASE + reader.start);
            machine.cpu.regs[reader.context_register] = CONTEXT;
            if let Some(reg) = reader.task_register {
                machine.cpu.regs[reg] = TASK;
            } else {
                machine.bus.write32(machine.cpu.regs[13] + 0x5c, TASK);
            }
            execute_until(machine, BASE + reader.stop, 40);
            let stack = machine.cpu.regs[13];
            let slot = u32::from(index);
            assert_eq!(
                machine.bus.read32(stack),
                u32::from(rom[(0x39aa80 + slot) as usize])
            );
            assert_eq!(
                machine.bus.read32(stack + 4),
                CONTEXT + reader.object_offset
            );
            assert_eq!(
                machine.bus.read32(stack + 8),
                word(rom, 0x39aa24 + 4 * slot)
            );
            assert_eq!(machine.bus.read32(stack + 12), TASK);
            assert_eq!(machine.cpu.regs[2..4], [0, reader.mode]);
        }
    }
    for index in [0u8, 1, 2, 3, 4, 8, 255] {
        let slot = u32::from(index);
        machine.bus.write8(CONTEXT, index);
        for (start, stop, count, object, table) in [
            (0x10995c, 0x109978, 1, 0x10, 0x3a4eec),
            (0x109a10, 0x109a2c, 3, 0x18, 0x3a4fd0),
        ] {
            initialize(machine, BASE + start);
            machine.cpu.regs[4] = CONTEXT;
            machine.cpu.regs[7] = TASK;
            execute_until(machine, BASE + stop, 40);
            let stack = machine.cpu.regs[13];
            assert_eq!(machine.bus.read32(stack), count);
            assert_eq!(machine.bus.read32(stack + 4), CONTEXT + object);
            assert_eq!(machine.bus.read32(stack + 8), word(rom, table + 4 * slot));
            assert_eq!(machine.bus.read32(stack + 12), TASK);
            assert_eq!(machine.cpu.regs[2..4], [0, 1]);
        }
        if index < 3 {
            for variant in 0..2 {
                initialize(machine, BASE + 0x109994);
                machine.cpu.regs[2] = variant;
                machine.cpu.regs[4] = CONTEXT;
                machine.cpu.regs[6] = ARGUMENT;
                machine.cpu.regs[7] = TASK;
                execute_until(machine, BASE + 0x1099b8, 40);
                let stack = machine.cpu.regs[13];
                let value = u32::from(rom[(0x3a5008 + slot) as usize]);
                assert_eq!(
                    machine.cpu.regs[..4],
                    [ARGUMENT, BASE + 0x3a4fe0 + 20 * variant, 12, value]
                );
                assert_eq!(machine.bus.read32(stack), 4);
                assert_eq!(machine.bus.read32(stack + 4), TASK);
                assert_eq!(machine.bus.read32(stack + 8), value);
            }
            initialize(machine, BASE + 0x1099d6);
            machine.cpu.regs[4] = CONTEXT;
            execute_until(machine, BASE + 0x1099e0, 8);
            assert_eq!(
                machine.bus.read16(CONTEXT + 4),
                u16::from(rom[(0x3a4fdc + slot) as usize])
            );
        }
    }
    for row in &proof.rows {
        descriptor_reader(machine, rom, row.offset);
    }
    for source in [0x3a4fe0, 0x3a4ff4] {
        machine.bus.write32(ARGUMENT + 8, BASE + source);
        initialize(machine, BASE + 0x0e00b2);
        machine.cpu.regs[1] = ARGUMENT;
        machine.cpu.regs[5] = TASK;
        execute_until(machine, BASE + 0x0e00c2, 1000);
        for byte in 0..20 {
            assert_eq!(
                machine.bus.read8(TASK + 0x10 + byte),
                rom[(source + byte) as usize]
            );
        }
    }
}

#[test]
#[ignore = "Exact EUR ROM, E675 source proof and e389/e390 datasets"]
fn european_shared_indexed_compact_obj_feeds_original_readers() {
    let rom = fs::read(input("FFTA_STATE_TEST_ROM")).unwrap();
    assert_eq!(digest(&rom), EUROPE_SHA256);
    let proof_bytes = fs::read(input("FFTA_SHARED_OBJ_PROOF")).unwrap();
    assert_eq!(digest(&proof_bytes), PROOF_SHA);
    let proof: Proof = serde_json::from_slice(&proof_bytes).unwrap();
    assert_eq!(
        (
            proof.children.len(),
            proof.rows.len(),
            proof.new_ranges.len()
        ),
        (15, 29, 24)
    );
    assert_eq!(
        proof.new_ranges.iter().map(|span| span.length).sum::<u32>(),
        883
    );
    let mut previous = read_dataset(&input("FFTA_SHARED_OBJ_PREVIOUS")).unwrap();
    let mut dataset = read_dataset(&input("FFTA_SHARED_OBJ_DATASET")).unwrap();
    assert_eq!(
        (
            previous.manifest.extractor_revision,
            previous.manifest.decoder_revision
        ),
        (389, 388)
    );
    assert_eq!(
        (
            dataset.manifest.extractor_revision,
            dataset.manifest.decoder_revision
        ),
        (390, 389)
    );
    let mut raw = crate::make_machine(rom.clone(), None);
    let mut managed = crate::make_machine(rom.clone(), None);
    attach_dataset(&mut managed, &previous).unwrap();
    attach_dataset(&mut managed, &dataset).unwrap();
    let active = managed.bus.rom_resources().unwrap().clone();
    (
        previous.manifest.extractor_revision,
        previous.manifest.decoder_revision,
    ) = (390, 389);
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
            (0x0e4b7c, 8),
            (0x39a8bc, 24),
            (0x39a91c, 24),
            (0x39aa2c, 4),
            (0x39aa34, 4),
            (0x39aa82, 1),
            (0x39aa84, 1),
            (0x3a4e94, 15),
            (0x3a500c, 60),
            (0x1099f4, 4),
        ])
        .collect::<Vec<_>>();
    for &(offset, len) in &owned {
        flip(&mut managed, offset, len);
    }
    let boundaries = check_boundaries(&mut raw.bus, &mut managed.bus, &proof.new_ranges);
    for neighbor in [0x3a4fdf, 0x3a500b] {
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
    same_state(&raw, &managed, BASE + 0x0e00c2);
    let result = serde_json::json!({
        "status": "PASS", "source_bytes": 883, "shared_selector_cases": 138,
        "parallel_selector_cases": 6, "out_of_table_cases": 32, "descriptor_cases": proof.rows.len(),
        "parameter_cases": 6, "parameter_copies": 2, "physical_owner_bytes_read": reads,
        "mixed_mirror_boundary_checks": boundaries, "raw_neighbor_preserved": true,
        "predecessor_attached": true, "invalid_candidates_rejected": 2,
        "full_state_and_clock_equal": true,
    });
    fs::write(
        input("FFTA_SHARED_OBJ_RESULT"),
        serde_json::to_vec_pretty(&result).unwrap(),
    )
    .unwrap();
}
