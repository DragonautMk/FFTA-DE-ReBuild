//! EUR checks behind the job, ability and mission field names taken from the USA
//! decompilation reference. The ROM-gated test reads the user's EUR ROM through the
//! authenticated catalogs; each assertion is a value distribution or a cross-catalog
//! relation that the name implies.
use super::{metadata28, metadata52, mission_records70};
use std::collections::{BTreeMap, BTreeSet};

fn unique(names: &[&str]) -> bool {
    names.iter().collect::<BTreeSet<_>>().len() == names.len()
}

#[test]
fn name_tables_are_complete_and_unique() {
    assert!(unique(&metadata52::PROPERTY_NAMES));
    assert!(unique(&metadata28::SELECTOR_NAMES));
    assert!(unique(&mission_records70::SELECTOR_NAMES));
    assert_eq!(metadata52::property_index("base_hp"), Some(23));
    assert_eq!(metadata52::PROPERTY_FIELDS[23], (23, 0, 8)); // +0x17
    assert_eq!(metadata52::PROPERTY_FIELDS[37], (46, 0, 8)); // ability_list_start at +0x2e
    assert_eq!(metadata28::SELECTOR_NAMES[11 + 8], "flag_double_cast");
}

fn counts<T: Ord>(values: impl Iterator<Item = T>) -> BTreeMap<T, usize> {
    let mut out = BTreeMap::new();
    for v in values {
        *out.entry(v).or_insert(0) += 1;
    }
    out
}

#[test]
#[ignore = "requires user-owned EUR ROM via FFTA_TEST_ROM"]
fn reference_field_names_agree_with_eur_data() {
    let rom = std::fs::read(std::env::var("FFTA_TEST_ROM").unwrap()).unwrap();
    let jobs = metadata52::Catalog::from_rom(&rom).unwrap().decoded;
    let abilities = metadata28::Catalog::from_rom(&rom).unwrap().decoded;
    let missions = mission_records70::Catalog::from_rom(&rom).unwrap().decoded;
    let job = |row: usize, name: &str| {
        let r = &jobs.records[row];
        r.packed_property(metadata52::property_index(name).unwrap()).unwrap()
    };
    let rows = 0..metadata52::RECORD_COUNT;

    // redirect_marker: 112 direct rows, four caller-redirected rows.
    let ff: Vec<_> = rows.clone().filter(|&i| job(i, "redirect_marker") == 255).collect();
    assert_eq!(ff, [80, 81, 82, 85]);
    assert_eq!(rows.clone().filter(|&i| job(i, "redirect_marker") == 0).count(), 112);
    // unit_kind: placeholder, playable or monster.
    assert_eq!(counts(rows.clone().map(|i| job(i, "unit_kind"))), BTreeMap::from([(0, 7), (1, 63), (2, 46)]));
    // resistance slots hold affinity codes 0..=3; slots 1 and 2 coincide in retail data.
    for i in rows.clone() {
        for slot in 0..8 {
            assert!(job(i, &format!("resistance_slot_{slot}")) <= 3);
        }
        assert_eq!(job(i, "resistance_slot_1"), job(i, "resistance_slot_2"));
    }
    // innate_element uses the ability element codes 0..=8.
    assert!(rows.clone().all(|i| job(i, "innate_element") <= 8));
    // Unexposed +0x27 repeats growth_resistance (+0x26) in every row.
    assert!(jobs.records.iter().all(|r| r.byte(0x27) == r.byte(0x26)));
    // Twenty jobs set the compact morph-family bit.
    assert_eq!(rows.clone().filter(|&i| job(i, "morph_family_flags") & 1 == 1).count(), 20);
    // Each race's ability lists are consecutive, non-empty index ranges starting at 1.
    let mut by_race: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
    for i in rows.clone().filter(|&i| job(i, "ability_list_start") != 0) {
        let range = (job(i, "ability_list_start"), job(i, "ability_list_end"));
        assert!(range.0 <= range.1);
        by_race.entry(job(i, "race")).or_default().push(range);
    }
    for race in 1..=5 {
        let mut lists = by_race[&race].clone();
        lists.sort();
        assert_eq!(lists[0].0, 1);
        assert!(lists.windows(2).all(|w| w[1].0 == w[0].1 + 1), "race {race}");
    }

    let ability = |row: u32, name: &str| {
        let selector = metadata28::SELECTOR_NAMES.iter().position(|&n| n == name).unwrap() as u32;
        abilities.lookup(row, selector).unwrap().value()
    };
    let rows = 0..metadata28::RECORD_COUNT as u32;
    assert!(rows.clone().all(|i| ability(i, "element") <= 8));
    assert!(rows.clone().all(|i| ability(i, "weapon_required") <= 3));
    assert!(rows.clone().all(|i| ability(i, "targeting_mode") <= 7));
    assert_eq!(
        counts(rows.clone().map(|i| ability(i, "horizontal_area"))).into_keys().collect::<Vec<_>>(),
        [0, 1, 2, 4, 5, 13, 64, 128]
    );
    for (bit, set) in [(1, 0), (2, 0), (3, 0), (4, 0), (5, 236), (8, 92), (14, 246), (20, 327)] {
        assert_eq!(rows.clone().filter(|&i| ability(i, metadata28::SELECTOR_NAMES[11 + bit]) == 1).count(), set);
    }
    assert!(abilities.records.iter().all(|r| r.opaque1b == 0)); // padding
    assert_eq!(counts(abilities.records.iter().map(|r| r.field19)), BTreeMap::from([(0, 60), (1, 185), (2, 97), (3, 5)]));
    // The one EUR change from the USA table: ability 289 gains AI condition 13, as 224 and 225 have.
    let condition13: Vec<_> = abilities.records.iter().filter(|r| r.field18 == 13).map(|r| r.index).collect();
    assert_eq!(condition13, [224, 225, 289]);

    let mission = |row: u32, name: &str| {
        let selector = mission_records70::SELECTOR_NAMES.iter().position(|&n| n == name).unwrap() as u32;
        missions.query(row, selector).unwrap()
    };
    let rows = 0..mission_records70::RECORD_COUNT as u32;
    assert!(rows.clone().all(|i| mission(i, "index") == i));
    // Required items are quest items: ids past the 376-row combat item table.
    let required: Vec<_> = rows.clone().flat_map(|i| [mission(i, "required_item_1"), mission(i, "required_item_2")]).collect();
    assert!(required.iter().all(|&id| id == 0 || id >= 376));
    assert_eq!(rows.clone().filter(|&i| mission(i, "required_item_1") + mission(i, "required_item_2") != 0).count(), 92);
    assert!(rows.clone().all(|i| mission(i, "dispatch_excluded_item") == 0));
    assert!(rows.clone().all(|i| mission(i, "required_skill") <= 8));
    assert!(rows.clone().all(|i| mission(i, "clear_condition") <= 4));
    assert!(rows.clone().all(|i| mission(i, "hide_card_reward_2") == 0));
}
