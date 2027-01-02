use gba_core::{
    asset_pack::{self, AssetPack, Extension, ModAssetOwner, Segment},
    ffta_rom,
    rom_data::{
        conditional_descriptor_banks::Catalog,
        metadata52::{self, RECORD_BYTES, SOURCE_OFFSET},
        race_assets::{
            build_ability_bank, build_job_list_probe, build_job_menu_probe, build_job_table_probe,
            build_owned_race_probe, prepare_job_discovery_probe, take_job_unlocks, RaceOwners, FIRST_ADDED_RACE,
            JOB_DISCOVERY_KEY_BASE,
        },
    },
    Bus, Machine,
};
use std::sync::Arc;

const STACK: u32 = 0x03007d00;
const RETURN: u32 = 0x08000300;
const UNIT: u32 = 0x02030000;
const BANK_COUNT: u32 = 0x080cd938;
const DESCRIPTOR: u32 = 0x080d0ed4;

fn run_thumb(machine: &mut Machine, entry: u32, stop: u32, r0: u32, r1: u32) -> u32 {
    run_thumb_args(machine, entry, stop, [r0, r1, 0])
}

fn run_thumb_args(machine: &mut Machine, entry: u32, stop: u32, args: [u32; 3]) -> u32 {
    machine.cpu.regs = [0; 16];
    machine.cpu.regs[..3].copy_from_slice(&args);
    machine.cpu.regs[13] = STACK;
    machine.cpu.regs[14] = RETURN | 1;
    machine.cpu.regs[15] = entry;
    machine.cpu.cpsr = 0xbf;

    finish_guest_call(machine, stop, 8192)
}

fn finish_guest_call(machine: &mut Machine, stop: u32, budget: usize) -> u32 {
    let entry = machine.cpu.regs[15];
    let args: [u32; 3] = machine.cpu.regs[..3].try_into().unwrap();
    for _ in 0..budget {
        if machine.cpu.regs[15] == stop {
            return machine.cpu.regs[0];
        }
        machine.step();
    }
    panic!(
        "Guest routine {entry:08x} with {args:?} did not reach {stop:08x} (PC {:08x})",
        machine.cpu.regs[15]
    );
}

fn unit_count(machine: &mut Machine, race: u8) -> u8 {
    machine.bus.write8(UNIT + 6, race);
    machine.bus.write8(UNIT + 0x34, 0xff);
    // Stop immediately after the original store to the live unit's ability count.
    run_thumb(machine, 0x080cd9e8, 0x080cda10, UNIT, 0);
    machine.bus.read8(UNIT + 0x34)
}

fn attach_eur_pack(machine: &mut Machine, segments: Vec<Segment>) {
    let digest = ffta_rom::EUROPE_SHA256;
    let hash = std::array::from_fn(|i| u8::from_str_radix(&digest[i * 2..i * 2 + 2], 16).unwrap());
    let bytes = asset_pack::encode(hash, [0; 32], segments).unwrap();
    machine
        .bus
        .set_asset_pack(Some(Arc::new(AssetPack::decode(&bytes).unwrap())))
        .unwrap();
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn european_unit_builder_reads_an_independent_race_bank() {
    let path = std::env::var_os("FFTA_STATE_TEST_ROM").expect("Set FFTA_STATE_TEST_ROM");
    let rom = std::fs::read(path).unwrap();
    let catalog = Catalog::from_rom(&rom).unwrap();
    let rows = &catalog.decoded.banks[0].records;
    let digest = ffta_rom::EUROPE_SHA256;
    assert!(build_ability_bank("", rows, &mut Extension::default()).is_err());
    assert!(build_ability_bank(digest, &rows[..1], &mut Extension::default()).is_err());

    let segments = build_ability_bank(digest, rows, &mut Extension::default()).unwrap();
    let mut stock = Machine::new(rom.clone());
    let mut expanded = Machine::new(rom);
    attach_eur_pack(&mut expanded, segments);
    assert!(expanded.bus.code_changed(BANK_COUNT));
    assert!(expanded.bus.code_changed(BANK_COUNT + 8));

    for input in 0..512 {
        let expected = if input as u8 == FIRST_ADDED_RACE {
            rows.len() as u32
        } else {
            run_thumb(&mut stock, BANK_COUNT, RETURN, input, 0)
        };
        assert_eq!(
            run_thumb(&mut expanded, BANK_COUNT, RETURN, input, 0),
            expected,
            "Bank count for input {input}"
        );
    }

    for bank in &catalog.decoded.banks {
        for row in 0..bank.records.len() as u32 {
            let race = u32::from(bank.index);
            let original = run_thumb(&mut stock, DESCRIPTOR, RETURN, race, row);
            assert_eq!(
                run_thumb(&mut expanded, DESCRIPTOR, RETURN, race, row),
                original
            );
            for offset in [0, 4] {
                assert_eq!(
                    stock.bus.read32(original + offset),
                    expanded.bus.read32(original + offset)
                );
            }
        }
    }
    assert_eq!(
        run_thumb(&mut expanded, DESCRIPTOR, RETURN, 0, 1),
        run_thumb(&mut stock, DESCRIPTOR, RETURN, 0, 1)
    );
    for (row, record) in rows.iter().enumerate() {
        let address = run_thumb(
            &mut expanded,
            DESCRIPTOR,
            RETURN,
            u32::from(FIRST_ADDED_RACE),
            row as u32,
        );
        let actual: [u8; 8] =
            std::array::from_fn(|offset| expanded.bus.read8(address + offset as u32));
        assert_eq!(actual, record.bytes());
    }
    assert_eq!(unit_count(&mut stock, 1), rows.len() as u8);
    assert_eq!(unit_count(&mut stock, FIRST_ADDED_RACE), 0);
    assert_eq!(unit_count(&mut expanded, 1), rows.len() as u8);
    assert_eq!(
        unit_count(&mut expanded, FIRST_ADDED_RACE),
        rows.len() as u8
    );
}

const JOB_OUTPUT: u32 = UNIT + 0x200;
const JOB_OUTPUT_LEN: usize = 12;
const FLAGS: u32 = 0x02001f70;
const FLAG_READER: u32 = 0x080cce98;
const FLAG_WRITER: u32 = 0x080ccecc;
const JOB_LIST_ENTRY: u32 = 0x080cc37c;

fn guest_job_list(machine: &mut Machine, race: u8, ap_row: usize, ap: u8) -> Vec<u8> {
    machine.bus.write8(UNIT + 6, race);
    machine.bus.write8(UNIT + 0x40 + ap_row as u32, ap);
    for offset in 0..JOB_OUTPUT_LEN as u32 {
        machine.bus.write8(JOB_OUTPUT + offset, 0);
    }
    machine.bus.write8(JOB_OUTPUT + JOB_OUTPUT_LEN as u32, 0xcd);
    for offset in (0..0x28).step_by(4) {
        machine.bus.write32(STACK + offset, 0);
    }
    // Start at the scan after output clearing and the current-job precheck.
    machine.cpu.regs = [0; 16];
    machine.cpu.regs[9] = JOB_OUTPUT;
    machine.cpu.regs[10] = UNIT;
    machine.cpu.regs[13] = STACK;
    machine.cpu.regs[15] = 0x080cc3cc;
    machine.cpu.cpsr = 0xbf;

    let mut previous_candidate = None;
    for _ in 0..200_000 {
        if machine.cpu.regs[15] == 0x080cc3f8 {
            let job = machine.cpu.regs[5];
            if let Some(previous) = previous_candidate {
                assert!(job < previous, "Candidate scan for race {race}");
            }
            previous_candidate = Some(job);
        }
        if machine.cpu.regs[15] == 0x080cc56a {
            assert_eq!(machine.bus.read8(JOB_OUTPUT + JOB_OUTPUT_LEN as u32), 0xcd);
            let count = machine.cpu.regs[0];
            assert!(count <= JOB_OUTPUT_LEN as u32);
            return (0..count)
                .map(|offset| machine.bus.read8(JOB_OUTPUT + offset))
                .collect();
        }
        machine.step();
    }
    panic!(
        "Job scanner for race {race} did not reach its return after job {previous_candidate:?} (PC {:08x})",
        machine.cpu.regs[15]
    );
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn european_job_list_probe_preserves_stock_and_bounds_added_race() {
    let path = std::env::var_os("FFTA_STATE_TEST_ROM").expect("Set FFTA_STATE_TEST_ROM");
    let rom = std::fs::read(path).unwrap();
    let catalog = Catalog::from_rom(&rom).unwrap();
    let rows = &catalog.decoded.banks[0].records;
    let (ap_row, record) = rows
        .iter()
        .enumerate()
        .find(|(_, record)| record.kind == 1 && record.byte7 > 1)
        .unwrap();
    let ap_cost = record.byte7;
    let digest = ffta_rom::EUROPE_SHA256;
    let too_many = (100..=112).collect::<Vec<_>>();
    for invalid in [&[][..], &[43], &[128], &[112, 112], &too_many] {
        assert!(build_job_list_probe(digest, invalid, &mut Extension::default()).is_err());
    }

    let mut extension = Extension::default();
    let mut segments = build_ability_bank(digest, rows, &mut extension).unwrap();

    // Use existing high-ID slots only in the scratch pack. Give job 113 a
    // prerequisite of one action mastered in job 82.
    let requirements = vec![0, 0, 0, 0, 82, 1, 0, 0];
    let requirements_pointer = 0x08000000 + extension.add(&mut segments, requirements).unwrap();
    segments.push(Segment {
        offset: 0x0cc470,
        bytes: requirements_pointer.to_le_bytes().to_vec(),
    });
    let job_offset = |job| SOURCE_OFFSET + job * RECORD_BYTES as u32;
    let target_job = |job: u32, row: u8| {
        let start = job_offset(2) as usize;
        let mut bytes = rom[start..start + RECORD_BYTES].to_vec();
        bytes[4] = FIRST_ADDED_RACE;
        bytes[5] = 0;
        bytes[0x2e] = ap_row as u8;
        bytes[0x2f] = ap_row as u8;
        bytes[0x30] = row;
        Segment {
            offset: job_offset(job),
            bytes,
        }
    };

    let mut stock = Machine::new(rom.clone());
    let mut expanded = Machine::new(rom.clone());
    // Compare the unmodified stock requirement table in both control runs.
    let mut stock_segments = segments.clone();
    stock_segments.extend(build_job_list_probe(digest, &[82, 113], &mut extension).unwrap());
    stock_segments.retain(|segment| segment.offset != 0x0cc470);
    prepare_job_discovery_probe(&mut expanded.bus).unwrap();
    attach_eur_pack(&mut expanded, stock_segments);
    assert!(expanded.bus.code_changed(JOB_LIST_ENTRY));

    for race in 1..=5 {
        for offset in 0..0x20 {
            stock.bus.write8(FLAGS + offset, 0);
            expanded.bus.write8(FLAGS + offset, 0);
        }
        let expected = guest_job_list(&mut stock, race, 0, 0);
        assert!(!expected.is_empty());
        assert_eq!(
            guest_job_list(&mut expanded, race, 0, 0),
            expected,
            "Race {race}"
        );
        for offset in 0..0x20 {
            assert_eq!(
                expanded.bus.read8(FLAGS + offset),
                stock.bus.read8(FLAGS + offset)
            );
        }
    }

    segments.extend([target_job(82, 0), target_job(113, 1)]);
    expanded = Machine::new(rom.clone());
    let mut two_jobs = segments.clone();
    two_jobs.extend(build_job_list_probe(digest, &[113, 82], &mut extension).unwrap());
    prepare_job_discovery_probe(&mut expanded.bus).unwrap();
    attach_eur_pack(&mut expanded, two_jobs.clone());
    let stock_key = 116;
    let race_key = u32::from(JOB_DISCOVERY_KEY_BASE) + 113;
    run_thumb(&mut expanded, FLAG_WRITER, RETURN, stock_key, 1);
    assert_eq!(
        guest_job_list(&mut expanded, FIRST_ADDED_RACE, ap_row, ap_cost - 1),
        [82 | 0x80]
    );
    assert_eq!(
        run_thumb(&mut expanded, FLAG_READER, RETURN, race_key, 0),
        0
    );
    assert_eq!(
        guest_job_list(&mut expanded, FIRST_ADDED_RACE, ap_row, ap_cost),
        [113 | 0x80, 82 | 0x80]
    );
    assert_eq!(
        run_thumb(&mut expanded, FLAG_READER, RETURN, race_key, 0),
        1
    );
    assert_eq!(
        run_thumb(&mut expanded, FLAG_READER, RETURN, stock_key, 0),
        1
    );
    run_thumb(&mut expanded, FLAG_WRITER, RETURN, stock_key, 0);
    let saved = expanded.save_state().unwrap();
    run_thumb(&mut expanded, FLAG_WRITER, RETURN, race_key, 0);
    assert_eq!(
        run_thumb(&mut expanded, FLAG_READER, RETURN, race_key, 0),
        0
    );

    let mut resumed = Machine::new(rom.clone());
    prepare_job_discovery_probe(&mut resumed.bus).unwrap();
    attach_eur_pack(&mut resumed, two_jobs);
    assert_eq!(run_thumb(&mut resumed, FLAG_READER, RETURN, race_key, 0), 0);
    resumed.load_state(&saved).unwrap();
    assert_eq!(run_thumb(&mut resumed, FLAG_READER, RETURN, race_key, 0), 1);
    assert_eq!(
        run_thumb(&mut resumed, FLAG_READER, RETURN, stock_key, 0),
        0
    );
    assert_eq!(
        guest_job_list(&mut resumed, FIRST_ADDED_RACE, ap_row, 0),
        [113, 82 | 0x80]
    );

    segments.extend((100..=112).map(|job| target_job(job, 0)));
    let max_jobs = (102..=113).collect::<Vec<_>>();
    segments.extend(build_job_list_probe(digest, &max_jobs, &mut extension).unwrap());
    expanded = Machine::new(rom);
    prepare_job_discovery_probe(&mut expanded.bus).unwrap();
    attach_eur_pack(&mut expanded, segments);
    let list = guest_job_list(&mut expanded, FIRST_ADDED_RACE, ap_row, ap_cost);
    assert_eq!(
        list,
        (102..=113).rev().map(|job| job | 0x80).collect::<Vec<_>>()
    );
    let omitted_key = u32::from(JOB_DISCOVERY_KEY_BASE) + 101;
    assert_eq!(
        run_thumb(&mut expanded, FLAG_READER, RETURN, omitted_key, 0),
        0
    );
}

const JOB_PROPERTY: u32 = 0x080cbec8;
const JOB_FOR_ABILITY: u32 = 0x080cce28;
const TAIL_32: u32 = 0x08137db4;
const TAIL_33: u32 = 0x081344b4;

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn european_additional_job_records_preserve_stock_and_feed_guest_readers() {
    let path = std::env::var_os("FFTA_STATE_TEST_ROM").expect("Set FFTA_STATE_TEST_ROM");
    let rom = std::fs::read(path).unwrap();
    let catalog = Catalog::from_rom(&rom).unwrap();
    let jobs = metadata52::Catalog::from_rom(&rom).unwrap().decoded;
    let mut added = Vec::new();
    for row in 1..=12 {
        let mut job = jobs.records[2].clone();
        job.bytes_00_04[4] = FIRST_ADDED_RACE;
        job.routing = 0;
        job.bytes_20_33[0] = 0x40 + row;
        job.bytes_20_33[0x13] = 0x60 + row;
        job.bytes_20_33[0x0e..0x11].copy_from_slice(&[row, row, 0]);
        added.push(job);
    }
    assert!(build_job_table_probe(&rom, &[], &mut Extension::default()).is_err());
    assert!(build_job_table_probe(&rom, &jobs.records[..1], &mut Extension::default()).is_err());
    let mut overflowing = added.clone();
    overflowing.push(added[0].clone());
    assert!(build_job_table_probe(&rom, &overflowing, &mut Extension::default()).is_err());

    let mut extension = Extension::default();
    let mut segments = build_job_table_probe(&rom, &added, &mut extension).unwrap();
    let job_table = 0x08000000 + segments[0].offset;
    let digest = ffta_rom::EUROPE_SHA256;
    segments.extend(
        build_ability_bank(digest, &catalog.decoded.banks[0].records, &mut extension).unwrap(),
    );
    segments.extend(build_job_list_probe(digest, &[116, 127], &mut extension).unwrap());

    let mut expanded = Machine::new(rom.clone());
    let mut stock = Machine::new(rom);
    prepare_job_discovery_probe(&mut expanded.bus).unwrap();
    attach_eur_pack(&mut expanded, segments);
    assert!(expanded.bus.code_changed(JOB_FOR_ABILITY));
    for &(_, offset) in metadata52::REFERENCES {
        assert_eq!(expanded.bus.read32(0x08000000 + offset), job_table);
    }

    for (id, job) in jobs.records.iter().enumerate() {
        let addr = job_table + (id * RECORD_BYTES) as u32;
        for (byte, expected) in job.source_bytes().into_iter().enumerate() {
            assert_eq!(expanded.bus.read8(addr + byte as u32), expected);
        }
        for property in 0..metadata52::PROPERTY_FIELDS.len() as u32 {
            // The alternate is a direct stock record, including for the FF routes.
            let args = [id as u32, 2, property];
            assert_eq!(
                run_thumb_args(&mut expanded, JOB_PROPERTY, RETURN, args),
                run_thumb_args(&mut stock, JOB_PROPERTY, RETURN, args),
                "Stock job {id}, property {property}",
            );
        }
    }

    for (index, job) in added.iter().enumerate() {
        let id = (metadata52::RECORD_COUNT + index) as u32;
        for property in 0..metadata52::PROPERTY_FIELDS.len() as u8 {
            assert_eq!(
                run_thumb_args(
                    &mut expanded,
                    JOB_PROPERTY,
                    RETURN,
                    [id, id, u32::from(property)]
                ),
                job.packed_property(property).unwrap(),
                "Added job {id}, property {property}",
            );
        }
        expanded.bus.write8(UNIT + 5, id as u8);
        for (entry, offset) in [(TAIL_32, 0x32), (TAIL_33, 0x33)] {
            assert_eq!(
                run_thumb(&mut expanded, entry, RETURN, UNIT, 0),
                u32::from(job.byte(offset).unwrap())
            );
        }
        let row = index as u32 + 1;
        assert_eq!(
            run_thumb(
                &mut expanded,
                JOB_FOR_ABILITY,
                RETURN,
                u32::from(FIRST_ADDED_RACE),
                row
            ),
            id
        );
    }
    for row in [0, 1, 13] {
        assert_eq!(
            run_thumb(&mut expanded, JOB_FOR_ABILITY, RETURN, 1, row),
            run_thumb(&mut stock, JOB_FOR_ABILITY, RETURN, 1, row),
        );
    }
    assert_eq!(
        run_thumb(
            &mut expanded,
            JOB_FOR_ABILITY,
            RETURN,
            u32::from(FIRST_ADDED_RACE),
            13
        ),
        0
    );
    assert_eq!(
        guest_job_list(&mut expanded, FIRST_ADDED_RACE, 0, 0),
        [127 | 0x80, 116 | 0x80]
    );
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn european_change_jobs_accepts_only_stock_races_and_race_24_at_all_three_gates() {
    let path = std::env::var_os("FFTA_STATE_TEST_ROM").expect("Set FFTA_STATE_TEST_ROM");
    let rom = std::fs::read(path).unwrap();
    let mut machine = Machine::new(rom);
    let segments =
        build_job_menu_probe(ffta_rom::EUROPE_SHA256, &mut Extension::default()).unwrap();
    attach_eur_pack(&mut machine, segments);
    for reader in [0x08077748, 0x08077818, 0x08078dd0] {
        assert!(machine.bus.code_changed(reader));
    }
    for race in 0..=u8::MAX {
        let allowed = race <= 5 || race == FIRST_ADDED_RACE;
        let row_stop = if allowed { 0x08077760 } else { 0x080777b8 };
        run_thumb(&mut machine, 0x08077758, row_stop, u32::from(race), 0);
        if allowed {
            assert_eq!(machine.cpu.regs[..2], [4, 1]);
        }
        machine.bus.write8(UNIT + 6, race);
        run_thumb(&mut machine, 0x0807792c, 0x08077934, 0, UNIT);
        assert_eq!(machine.cpu.regs[7], u32::from(allowed));
        let confirm_stop = if allowed { 0x080792d0 } else { 0x0807935c };
        run_thumb(&mut machine, 0x080792c8, confirm_stop, UNIT, 0);
        if allowed {
            assert_eq!(machine.cpu.regs[1], machine.bus.read32(0x080792d8));
        }
    }
}

fn press_party_button(machine: &mut Machine, key: u16, wait: usize) {
    for (keys, frames) in [(0x3ff ^ key, 3), (0x3ff, wait)] {
        machine.bus.keys = keys;
        for _ in 0..frames {
            machine.run_frame(1_000_000);
            assert!(machine.bus.frame_ready);
        }
    }
}

#[test]
#[ignore = "requires an authenticated EUR ROM and source21 checkpoint via FFTA_RACE_MENU_STATE"]
fn european_party_changes_to_an_appended_job_through_the_wheel() {
    let path = std::env::var_os("FFTA_STATE_TEST_ROM").expect("Set FFTA_STATE_TEST_ROM");
    let rom = std::fs::read(path).unwrap();
    let path = std::env::var_os("FFTA_RACE_MENU_STATE").expect("Set FFTA_RACE_MENU_STATE");
    let state = std::fs::read(path).unwrap();
    let catalog = Catalog::from_rom(&rom).unwrap();
    let job_table = metadata52::Catalog::from_rom(&rom).unwrap().decoded;
    let rows = &catalog.decoded.banks[0].records;
    let mut jobs = Vec::new();
    for index in 0..12u8 {
        let donor = if index == 11 { 4 } else { 2 };
        let mut job = job_table.records[donor].clone();
        job.bytes_00_04[2] = index + 1;
        job.bytes_00_04[4] = FIRST_ADDED_RACE;
        job.routing = 0;
        job.bytes_20_33[0x10] = 0;
        jobs.push(job);
    }

    let digest = ffta_rom::EUROPE_SHA256;
    let mut extension = Extension::default();
    let mut segments = build_ability_bank(digest, rows, &mut extension).unwrap();
    segments.extend(build_job_table_probe(&rom, &jobs, &mut extension).unwrap());
    segments.extend(build_job_list_probe(digest, &[116, 127], &mut extension).unwrap());
    segments.extend(build_job_menu_probe(digest, &mut extension).unwrap());

    let mut machine = Machine::new(rom);
    machine.load_state(&state).unwrap();
    let unit = gba_core::ffta_units::CLAN_UNITS;
    assert_eq!(machine.bus.frames, 18969);
    assert_eq!(machine.bus.read8(unit + 7), 5);
    prepare_job_discovery_probe(&mut machine.bus).unwrap();
    attach_eur_pack(&mut machine, segments);
    machine.bus.write8(unit + 6, FIRST_ADDED_RACE);
    machine.bus.write8(unit + 7, 116);
    machine.bus.write8(unit + 0x34, rows.len() as u8);

    for (key, wait) in [
        (0, 27),
        (8, 90),
        (1, 150),
        (1, 80),
        (0x80, 40),
        (0x80, 40),
        (1, 100),
    ] {
        press_party_button(&mut machine, key, wait);
    }

    let menu = machine.bus.read32(0x03002818);
    assert!((0x02000000..0x02040000).contains(&menu));
    assert_eq!(
        machine.bus.read32(menu + 0x1274),
        2,
        "The original wheel must receive both appended jobs"
    );
    let mut ids = [
        machine.bus.read8(menu + 0x128b),
        machine.bus.read8(menu + 0x12a7),
    ];
    ids.sort_unstable();
    assert_eq!(ids, [116, 127]);

    press_party_button(&mut machine, 0x20, 45);
    press_party_button(&mut machine, 1, 90);
    assert_eq!(
        machine.bus.read8(unit + 7),
        127,
        "Change Jobs must commit the selected appended job"
    );
    assert_eq!(machine.bus.read8(unit + 6), FIRST_ADDED_RACE);
}

fn run_reward_ap(machine: &mut Machine, row: usize, ap_before: u8) -> (u8, u8, bool) {
    const RESULTS: u32 = 0x02031000;
    let ability = UNIT + 0x40 + row as u32;
    machine.bus.write8(ability, ap_before);
    machine.bus.write8(RESULTS + 0x696, 0xff);
    let reward_context = machine.bus.read32(0x0804b020);
    machine.bus.write32(reward_context, RESULTS);
    let ap_award = machine.bus.read32(0x0804b01c);
    machine.bus.write8(ap_award, 1);
    for offset in (0..0x6c).step_by(4) {
        machine.bus.write32(STACK + offset, 0);
    }
    machine.bus.write32(STACK + 0x58, 1); // One lesson in the current item.
    machine.bus.write32(STACK + 0x60, row as u32);
    machine.bus.write32(STACK + 0x68, 5); // Last equipped-item iteration.

    // Start just before the original AP computation for the selected lesson.
    machine.cpu.regs = [0; 16];
    machine.cpu.regs[4] = u32::from(ap_before);
    machine.cpu.regs[6] = row as u32;
    machine.cpu.regs[7] = ability;
    machine.cpu.regs[8] = UNIT;
    machine.cpu.regs[13] = STACK;
    machine.cpu.regs[15] = 0x0804af26;
    machine.cpu.cpsr = 0xbf;

    let mut assessed_jobs = false;
    for _ in 0..16_384 {
        let pc = machine.cpu.regs[15];
        if pc == JOB_LIST_ENTRY {
            assessed_jobs = true;
        }
        if pc == 0x0804afb2 {
            return (
                machine.bus.read8(ability),
                machine.bus.read8(RESULTS + 0x696),
                assessed_jobs,
            );
        }
        machine.step();
    }
    panic!(
        "AP handler did not finish its award (PC {:08x})",
        machine.cpu.regs[15]
    );
}

#[test]
#[ignore = "requires an authenticated EUR ROM and source21 checkpoint via FFTA_RACE_MENU_STATE"]
fn european_ap_mastery_discovers_added_jobs_without_opening_the_menu() {
    let path = std::env::var_os("FFTA_STATE_TEST_ROM").expect("Set FFTA_STATE_TEST_ROM");
    let rom = std::fs::read(path).unwrap();
    let path = std::env::var_os("FFTA_RACE_MENU_STATE").expect("Set FFTA_RACE_MENU_STATE");
    let state = std::fs::read(path).unwrap();
    let catalog = Catalog::from_rom(&rom).unwrap();
    let job_table = metadata52::Catalog::from_rom(&rom).unwrap().decoded;
    let rows = &catalog.decoded.banks[0].records;
    let (ap_row, record) = rows
        .iter()
        .enumerate()
        .find(|(_, record)| record.kind == 1 && record.byte7 > 1)
        .unwrap();
    let cost = record.byte7;
    let mut first = job_table.records[2].clone();
    first.bytes_00_04[4] = FIRST_ADDED_RACE;
    first.routing = 0;
    first.bytes_20_33[0x0e..0x11].copy_from_slice(&[ap_row as u8, ap_row as u8, 0]);
    let next = first.clone();

    let mut extension = Extension::default();
    let owner = |key: &str| ModAssetOwner { mod_id: "fixture".into(), key: key.into() };
    let owners = RaceOwners::new(owner("race"), [(116, owner("base")), (117, owner("advanced"))].into()).unwrap();
    let mut jobs = [first, next];
    let mut segments = gba_core::rom_data::job_requirement_assets::append_race_requirements(
        &rom,
        &[Default::default(), [(116, 1)].into()],
        &mut jobs,
        &mut extension,
    )
    .unwrap();
    segments.extend(build_owned_race_probe(&rom, rows, &jobs, &owners, &mut extension).unwrap());

    let mut machine = Machine::new(rom);
    machine.load_state(&state).unwrap();
    prepare_job_discovery_probe(&mut machine.bus).unwrap();
    attach_eur_pack(&mut machine, segments);
    assert!(machine.bus.code_changed(0x08048904));
    machine.bus.write8(UNIT + 4, 2);
    machine.bus.write8(UNIT + 6, FIRST_ADDED_RACE);
    machine.bus.write8(UNIT + 7, 116);
    let race_key = u32::from(JOB_DISCOVERY_KEY_BASE) + 117;

    assert_eq!(
        run_reward_ap(&mut machine, ap_row, cost - 2),
        (cost - 1, 0xff, false)
    );
    assert_eq!(take_job_unlocks(&mut machine.bus).next(), None);
    assert_eq!(run_thumb(&mut machine, FLAG_READER, RETURN, race_key, 0), 0);
    assert_eq!(
        run_reward_ap(&mut machine, ap_row, cost - 1),
        (cost | 0x80, ap_row as u8, true)
    );
    assert_eq!(run_thumb(&mut machine, FLAG_READER, RETURN, race_key, 0), 1);
    assert_eq!(take_job_unlocks(&mut machine.bus).collect::<Vec<_>>(), [117]);
    assert_eq!(take_job_unlocks(&mut machine.bus).next(), None);
    assert_eq!(run_thumb(&mut machine, FLAG_READER, RETURN, 120, 0), 0);
    assert_eq!(
        run_reward_ap(&mut machine, ap_row, cost | 0x80),
        (cost | 0x80, 0xff, false)
    );
    // Mastering another copy of the lesson must not announce an already
    // discovered job, even when the AP hook reevaluates the complete list.
    assert_eq!(
        run_reward_ap(&mut machine, ap_row, cost - 1),
        (cost | 0x80, ap_row as u8, true)
    );
    assert_eq!(take_job_unlocks(&mut machine.bus).next(), None);

    run_thumb(&mut machine, FLAG_WRITER, RETURN, race_key, 0);
    machine.bus.write8(UNIT + 6, 1);
    assert_eq!(
        run_reward_ap(&mut machine, ap_row, cost - 1),
        (cost | 0x80, ap_row as u8, false)
    );
    assert_eq!(run_thumb(&mut machine, FLAG_READER, RETURN, race_key, 0), 0);
    assert_eq!(take_job_unlocks(&mut machine.bus).next(), None);
}

const WRITE_SAVE: u32 = 0x0813f1d0;
const LOAD_SAVE: u32 = 0x0813f588;
const GAME: u32 = 0x02000000;

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn european_production_race_save_migrates_probe_and_stock_slots() {
    use gba_core::rom_data::{race_assets::build_owned_race_rules, race_save_probe};

    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let banks = Catalog::from_rom(&rom).unwrap().decoded;
    let rows = banks.banks[0].records.as_slice();
    let mut job = metadata52::Catalog::from_rom(&rom).unwrap().decoded.records[2].clone();
    job.bytes_00_04[4] = FIRST_ADDED_RACE;
    job.bytes_20_33[0x0e..0x11].copy_from_slice(&[1, 1, 0]);
    let jobs = [job];
    let owner = |key: &str| ModAssetOwner { mod_id: "save-test".into(), key: key.into() };
    let owners = |key| RaceOwners::new(owner(key), [(116, owner("scout"))].into()).unwrap();
    let digest = std::array::from_fn(|i| u8::from_str_radix(&ffta_rom::EUROPE_SHA256[i * 2..i * 2 + 2], 16).unwrap());
    let build = |owners: &RaceOwners, production| {
        let mut extension = Extension::default();
        let bytes = if production {
            let mut segments = build_owned_race_rules(
                &rom, &[(FIRST_ADDED_RACE, rows)].into(), &jobs, owners, &[], &mut extension,
            ).unwrap();
            segments.extend(race_save_probe::build_production(ffta_rom::EUROPE_SHA256, owners, &mut extension).unwrap());
            asset_pack::encode_stock_race(digest, segments, owners).unwrap()
        } else {
            let segments = build_owned_race_probe(&rom, rows, &jobs, owners, &mut extension).unwrap();
            asset_pack::encode_race_probe(digest, segments, owners).unwrap()
        };
        Arc::new(AssetPack::decode(&bytes).unwrap())
    };
    let boot = |pack, saved: Option<&[u8]>| {
        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(pack).unwrap();
        if let Some(saved) = saved {
            machine.bus.load_cartridge_save(saved).unwrap();
        }
        boot_flash(&mut machine);
        machine
    };
    let key = u32::from(JOB_DISCOVERY_KEY_BASE) + 116;
    let discovered = |machine: &mut Machine| run_thumb(machine, FLAG_READER, RETURN, key, 0);
    let probe = build(&owners("race"), false);
    let production = build(&owners("race"), true);
    let fingerprint = *production.race_binding().unwrap();
    let mut stock = boot(None, None);
    stock.bus.write8(0x02001f6e, 0);
    call_flash(&mut stock, 0x080097f0, 0, 0);
    assert_eq!(call_flash(&mut stock, WRITE_SAVE, 1, GAME), 1);
    let mut old = boot(Some(probe.clone()), stock.bus.save_data());
    assert_eq!(call_flash(&mut old, LOAD_SAVE, 1, GAME), 1);
    run_thumb(&mut old, FLAG_WRITER, RETURN, key, 1);
    assert_eq!(call_flash(&mut old, WRITE_SAVE, 0, GAME), 1);

    let mut active = boot(Some(production.clone()), old.bus.save_data());
    assert_eq!(call_flash(&mut active, LOAD_SAVE, 0, GAME), 1);
    assert_eq!(discovered(&mut active), 1);
    for slot in [0, 2] {
        assert_eq!(call_flash(&mut active, WRITE_SAVE, slot, GAME), 1);
    }
    let saved = active.bus.save_data().unwrap().to_vec();
    let sector = saved.chunks_exact(0x1000).position(|s| s[0xfc0..0xfc8] == *b"FFRACE02").unwrap();
    assert_eq!(saved[sector * 0x1000 + 0xfc8..sector * 0x1000 + 0xfe8], fingerprint);
    assert!(old.bus.load_cartridge_save(&saved).unwrap_err().contains("production race"));
    assert!(stock.bus.load_cartridge_save(&saved).is_err());
    let mut foreign = boot(Some(build(&owners("other"), true)), None);
    assert!(foreign.bus.load_cartridge_save(&saved).unwrap_err().contains("different race profile"));
    let mut unbound = saved.clone();
    unbound[sector * 0x1000 + 0xfc7] = b'1';
    assert!(active.bus.load_cartridge_save(&unbound).is_err());

    let mut reopened = boot(Some(production), Some(&saved));
    for (slot, expected) in [(0, 1), (1, 0), (2, 1)] {
        assert_eq!(call_flash(&mut reopened, LOAD_SAVE, slot, GAME), 1);
        assert_eq!(discovered(&mut reopened), expected);
    }
}

fn call_flash(machine: &mut Machine, routine: u32, slot: u32, image: u32) -> u32 {
    call_flash_to(machine, routine, slot, image, RETURN)
}

fn call_flash_to(
    machine: &mut Machine,
    routine: u32,
    slot: u32,
    image: u32,
    return_address: u32,
) -> u32 {
    machine.cpu.regs[..3].copy_from_slice(&[slot, image, 0]);
    machine.cpu.regs[13] = STACK;
    machine.cpu.regs[14] = return_address | 1;
    machine.cpu.regs[15] = routine;
    machine.cpu.cpsr = 0xbf;
    finish_guest_call(machine, return_address, 16_000_000)
}

fn boot_flash(machine: &mut Machine) {
    for _ in 0..120 {
        machine.run_frame(1_000_000);
        assert!(machine.bus.frame_ready);
    }
    assert_ne!(machine.bus.read32(0x0200f370), 0);
    machine.bus.write16(0x04000208, 0);
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn european_campaign_save_round_trips_race_job_discovery_by_slot() {
    let path = std::env::var_os("FFTA_STATE_TEST_ROM").expect("Set FFTA_STATE_TEST_ROM");
    let rom = std::fs::read(path).unwrap();
    let catalog = Catalog::from_rom(&rom).unwrap();
    let rows = &catalog.decoded.banks[0].records;
    let stock_jobs = metadata52::Catalog::from_rom(&rom).unwrap().decoded;
    let jobs = [2, 4].map(|index| {
        let mut job = stock_jobs.records[index].clone();
        job.bytes_00_04[4] = FIRST_ADDED_RACE;
        job.routing = 0;
        job.bytes_20_33[0x0e..0x11].copy_from_slice(&[1, 1, 0]);
        job
    });
    let owner = |mod_id: &str, key: &str| ModAssetOwner {
        mod_id: mod_id.into(),
        key: key.into(),
    };
    let race = owner("race-library", "tern");
    let scout = owner("race-library", "scout");
    let healer = owner("extension", "healer");
    assert!(RaceOwners::new(race.clone(), [(117, scout.clone())].into()).is_err());
    assert!(RaceOwners::new(
        race.clone(),
        [(116, scout.clone()), (117, scout.clone())].into()
    )
    .is_err());
    let owners = RaceOwners::new(
        race.clone(),
        [(116, scout.clone()), (117, healer.clone())].into(),
    )
    .unwrap();
    let build = |jobs: &[metadata52::Record], owners: &RaceOwners| {
        build_owned_race_probe(&rom, rows, jobs, owners, &mut Extension::default())
    };
    assert!(build(&jobs[..1], &owners).is_err());
    let segments = build(&jobs, &owners).unwrap();

    let mut stock = Machine::new(rom.clone());
    boot_flash(&mut stock);
    stock.bus.write8(0x02001f6e, 0);
    call_flash(&mut stock, 0x080097f0, 0, 0);
    assert_eq!(call_flash(&mut stock, WRITE_SAVE, 1, GAME), 1);
    let legacy_flash = stock.bus.save_data().unwrap().to_vec();

    let mut expanded = Machine::new(rom.clone());
    prepare_job_discovery_probe(&mut expanded.bus).unwrap();
    attach_eur_pack(&mut expanded, segments.clone());
    expanded.bus.load_cartridge_save(&legacy_flash).unwrap();
    boot_flash(&mut expanded);
    assert_eq!(call_flash(&mut expanded, LOAD_SAVE, 1, GAME), 1);
    let first = u32::from(JOB_DISCOVERY_KEY_BASE) + 116;
    let last = u32::from(JOB_DISCOVERY_KEY_BASE) + 117;
    let pair = |machine: &mut Machine| {
        [first, last].map(|key| run_thumb(machine, FLAG_READER, RETURN, key, 0))
    };

    run_thumb(&mut expanded, FLAG_WRITER, RETURN, first, 1);
    assert_eq!(call_flash(&mut expanded, WRITE_SAVE, 0, GAME), 1);
    run_thumb(&mut expanded, FLAG_WRITER, RETURN, first, 0);
    run_thumb(&mut expanded, FLAG_WRITER, RETURN, last, 1);
    assert_eq!(call_flash(&mut expanded, WRITE_SAVE, 2, GAME), 1);

    let raw = expanded.bus.save_data().unwrap().to_vec();
    assert_eq!(raw.len(), 0x10000);
    assert!(stock.bus.load_cartridge_save(&raw).is_err());
    assert_eq!(stock.bus.save_data().unwrap(), legacy_flash);

    let changed_race = RaceOwners::new(
        owner("another-library", "tern"),
        [(116, scout.clone()), (117, healer.clone())].into(),
    )
    .unwrap();
    let moved_jobs = RaceOwners::new(race, [(117, scout), (116, healer)].into()).unwrap();
    for changed in [changed_race, moved_jobs] {
        let mut incompatible = Machine::new(rom.clone());
        prepare_job_discovery_probe(&mut incompatible.bus).unwrap();
        attach_eur_pack(&mut incompatible, build(&jobs, &changed).unwrap());
        incompatible.bus.load_cartridge_save(&raw).unwrap();
        boot_flash(&mut incompatible);
        assert_eq!(call_flash(&mut incompatible, LOAD_SAVE, 0, GAME), 0);
        assert_eq!(pair(&mut incompatible), [0, 0]);
        assert_eq!(call_flash(&mut incompatible, LOAD_SAVE, 1, GAME), 1);
        assert_eq!(call_flash(&mut incompatible, LOAD_SAVE, 2, GAME), 0);
    }

    // Balancing a class can change its record without changing its identity.
    let mut updated_jobs = jobs.clone();
    updated_jobs[0].bytes_06_1f[0x17 - 6] ^= 1;
    let mut reloaded = Machine::new(rom.clone());
    prepare_job_discovery_probe(&mut reloaded.bus).unwrap();
    attach_eur_pack(&mut reloaded, build(&updated_jobs, &owners).unwrap());
    reloaded.bus.load_cartridge_save(&raw).unwrap();
    boot_flash(&mut reloaded);
    assert_eq!(call_flash(&mut reloaded, LOAD_SAVE, 0, GAME), 1);
    assert_eq!(pair(&mut reloaded), [1, 0]);
    assert_eq!(call_flash(&mut reloaded, LOAD_SAVE, 1, GAME), 1);
    assert_eq!(pair(&mut reloaded), [0, 0]);
    assert_eq!(call_flash(&mut reloaded, LOAD_SAVE, 2, GAME), 1);
    assert_eq!(pair(&mut reloaded), [0, 1]);

    // A verified load into staging leaves the live game untouched until the
    // original activation path copies that particular campaign into play.
    let staging = 0x02010000;
    assert_eq!(call_flash(&mut reloaded, LOAD_SAVE, 0, staging), 1);
    assert_eq!(pair(&mut reloaded), [0, 1]);
    // The title-menu writer uses the discovery bits of the loaded image.
    assert_eq!(
        call_flash_to(&mut reloaded, WRITE_SAVE, 1, staging, 0x08130078),
        1
    );
    assert_eq!(pair(&mut reloaded), [0, 1]);
    reloaded.cpu.regs[4] = GAME;
    reloaded.cpu.regs[6] = staging;
    reloaded.cpu.regs[13] = STACK;
    reloaded.cpu.regs[15] = 0x0813eb48;
    reloaded.cpu.cpsr = 0xbf;
    finish_guest_call(&mut reloaded, 0x0813eb52, 200_000);
    assert_eq!(pair(&mut reloaded), [1, 0]);
    assert_eq!(call_flash(&mut reloaded, LOAD_SAVE, 1, GAME), 1);
    assert_eq!(pair(&mut reloaded), [1, 0]);

    let retry = staging + 0x4000;
    reloaded.cpu.regs[0] = reloaded.bus.read32(0x08067188);
    reloaded.cpu.regs[5] = retry;
    reloaded.cpu.regs[15] = 0x08067138;
    finish_guest_call(&mut reloaded, 0x08067144, 200_000);
    run_thumb(&mut reloaded, FLAG_WRITER, RETURN, first, 0);
    run_thumb(&mut reloaded, FLAG_WRITER, RETURN, last, 1);
    // The mid-mission writer stores the pre-mission discovery flags.
    assert_eq!(
        call_flash_to(&mut reloaded, WRITE_SAVE, 0, retry, 0x08066d36),
        1
    );
    assert_eq!(pair(&mut reloaded), [0, 1]);
    reloaded.cpu.regs[..3].copy_from_slice(&[GAME + 0x80, retry + 0x80, 0x18c0]);
    reloaded.cpu.regs[5] = reloaded.bus.read32(0x08066d98);
    reloaded.cpu.regs[15] = 0x08066d4c;
    finish_guest_call(&mut reloaded, 0x08066d54, 200_000);
    assert_eq!(pair(&mut reloaded), [1, 0]);
    assert_eq!(call_flash(&mut reloaded, LOAD_SAVE, 0, GAME), 1);
    assert_eq!(pair(&mut reloaded), [1, 0]);
    call_flash(&mut reloaded, 0x080097f0, 0, 0);
    assert_eq!(pair(&mut reloaded), [0, 0]);

    let mut damaged = raw;
    let mut trailer_count = 0;
    for sector in damaged.chunks_exact_mut(0x1000) {
        if &sector[0xca8..0xcb0] == b"FFRACE02" {
            sector[0xcd0] ^= 1;
            trailer_count += 1;
        }
    }
    assert_eq!(trailer_count, 2);
    let mut recovery = Machine::new(rom);
    prepare_job_discovery_probe(&mut recovery.bus).unwrap();
    attach_eur_pack(&mut recovery, segments);
    recovery.bus.load_cartridge_save(&damaged).unwrap();
    boot_flash(&mut recovery);
    run_thumb(&mut recovery, FLAG_WRITER, RETURN, first, 1);
    assert_eq!(call_flash(&mut recovery, LOAD_SAVE, 0, GAME), 0);
    assert_eq!(pair(&mut recovery), [1, 0]);
    assert_eq!(call_flash(&mut recovery, LOAD_SAVE, 1, GAME), 1);
    assert_eq!(pair(&mut recovery), [0, 0]);
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn both_result_dialogue_selectors_use_the_added_races_own_templates() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let templates = [(24, 1), (25, 4)].into();
    let mut extension = Extension::default();
    let segments =
        gba_core::rom_data::race_assets::build_result_dialogue(&rom, &templates, &mut extension)
            .unwrap();
    let mut stock = Machine::new(rom.clone());
    let mut patched = Machine::new(rom);
    attach_eur_pack(&mut patched, segments);

    for (entry, resume) in [(0x0804_9884, 0x0804_9890), (0x0804_a068, 0x0804_a078)] {
        assert!(patched.bus.code_changed(entry));
        let select = |machine: &mut Machine, race: u8, generic: bool| {
            machine.bus.write8(UNIT + 6, race);
            machine.cpu.regs = [0; 16];
            machine.cpu.regs[6] = UNIT;
            machine.cpu.regs[15] = entry;
            // Each original entry takes EQ only for the generic dialogue.
            machine.cpu.cpsr = if generic { 0x4000_00bf } else { 0xbf };
            finish_guest_call(machine, resume, 100);
            assert_eq!(machine.bus.read8(UNIT + 6), race);
            machine.cpu.regs[4]
        };
        for generic in [true, false] {
            for race in 1..=23 {
                assert_eq!(
                    select(&mut patched, race, generic),
                    select(&mut stock, race, generic),
                );
            }
            for (&race, &template) in &templates {
                assert_eq!(
                    select(&mut patched, race, generic),
                    select(&mut stock, template, generic),
                );
            }
        }
    }
}
