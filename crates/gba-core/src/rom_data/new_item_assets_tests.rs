use super::*;
use serde_json::json;

fn items() -> Items {
    let mut records = Vec::new();
    for id in 0..RECORD_COUNT {
        let mut row = [0u8; RECORD_BYTES];
        row[..2].copy_from_slice(&(id as u16).to_le_bytes());
        (row[TYPE], row[PLACE], row[0x10]) = (1, 1, id as u8);
        row[FLAG_BITS] = if id < 200 { 0b1001_0000 } else { 0 };
        records.push(Record {
            halfwords_00_06: std::array::from_fn(|i| u16::from_le_bytes([row[2 * i], row[2 * i + 1]])),
            bytes_08_0f: row[8..16].try_into().unwrap(),
            signed_10_17: std::array::from_fn(|i| row[16 + i] as i8),
            bytes_18_1f: row[24..].try_into().unwrap(),
        });
    }
    Items { source_offset: SOURCE_OFFSET, records }
}
fn new_items(json: serde_json::Value) -> NewItems {
    serde_json::from_value(json!({ "items": json })).unwrap()
}
/// The table of items after a build, without the pictures.
fn table(items: &NewItems, done: &[Segment]) -> Result<Vec<u8>, String> {
    items.table(&self::items(), 753, done).map(|(table, _)| table).map_err(|errors| errors.join("\n"))
}

#[test]
fn a_new_item_repeats_its_model_with_the_changes_of_the_mod() {
    let items = new_items(json!({"0601": {"like": "0002", "name": "Fang", "values": {"attack": 60, "flags": ["shop_stage_1", "random_any_stage"]}}}));
    // The model has another price in the same mod.
    let done = [Segment { offset: SOURCE_OFFSET + 2 * 32 + 4, bytes: vec![7] }];
    let table = table(&items, &done).unwrap();
    assert_eq!(table.len(), 602 * 32);
    let row = &table[601 * 32..];
    assert_eq!((&row[..2], &row[2..4]), (&753u16.to_le_bytes()[..], &2000u16.to_le_bytes()[..]));
    assert_eq!((row[4], row[0x10], row[FLAG_BITS]), (7, 60, 0b1001_0000));
    assert_eq!(table[600 * 32..601 * 32], [0; 32]);
}

#[test]
fn names_and_help_come_in_every_language() {
    let items = new_items(json!({
        "0601": {"like": "0002", "name": "Fang", "description": "Sharp", "translations": {"it": {"name": "Zanna"}}},
        "0700": {"like": "0003", "name": "Claw"}
    }));
    let (names, help) = items.lines(|language, entry| Ok(format!("{language}/{entry}"))).unwrap();
    assert_eq!(names.len(), 10);
    assert_eq!(names.iter().filter(|(_, at, _)| *at == 0).map(|(_, _, name)| &name[..]).collect::<Vec<_>>(), ["Fang", "Fang", "Fang", "Zanna", "Fang"]);
    assert!(help.contains(&(3, 0, "Sharp".into())) && help.contains(&(4, 1, "4/2".into())));
}

#[test]
fn mistakes_are_reported() {
    for (json, expected) in [
        (json!({"0600": {"like": "0002", "name": "Fang"}}), "new items go from 0601 to 0999"),
        (json!({"0601": {"like": "0376", "name": "Fang"}}), "must be one of the items 0001 to 0375"),
        (json!({"0601": {"like": "0002", "name": "Fang", "values": {"name": "x"}}}), "beside values"),
        (json!({"0601": {"like": "0002", "name": "Fang", "values": {"type": "consumable"}}}), "only an item like one of 0362 to 0375 can be consumable"),
        (json!({"0601": {"like": "0362", "name": "Fang", "values": {"type": "sword"}}}), "stays consumable"),
        (json!({"0601": {"like": "0002", "name": "Fang", "ability": {"power": 9}}}), "only consumables have an ability"),
    ] {
        let error = table(&new_items(json), &[]).unwrap_err();
        assert!(error.contains(expected), "{expected} not in:\n{error}");
    }
    let error = new_items(json!({"0601": {"like": "0002"}})).lines(|_, _| Ok(String::new())).unwrap_err().remove(0);
    assert!(error.contains("name is missing"), "{error}");
    let error = new_items(json!({"0601": {"like": "0002", "name": "Fang", "translations": {"en": {}}}})).lines(|_, _| Ok(String::new())).unwrap_err().remove(0);
    assert!(error.contains("unknown language"), "{error}");
}

#[test]
fn consumables_have_names_of_abilities() {
    let items = new_items(json!({
        "0601": {"like": "0002", "name": "Fang"},
        "0602": {"like": "0362", "name": "Big Potion", "translations": {"it": {"name": "Pozione grande"}}}
    }));
    assert_eq!(items.consumable_count(), 1);
    let labels = items.labels();
    assert_eq!(labels.iter().map(|(_, at, name)| (*at, &name[..])).collect::<Vec<_>>(), [(0, "Big Potion"), (0, "Big Potion"), (0, "Big Potion"), (0, "Pozione grande"), (0, "Big Potion")]);
}

#[test]
fn the_number_tells_new_items_from_mission_items() {
    let routine = CHOICES[2].routine();
    let code = |at: usize| u16::from_le_bytes([routine[at], routine[at + 1]]);
    let loads = [0, 6, 12, 16].map(|at| ((at + 4) & !3) + usize::from(code(at) & 0xff) * 4);
    let words = loads.map(|at| u32::from_le_bytes(routine[at..at + 4].try_into().unwrap()));
    assert_eq!(words, [600, 375, 0x0803_b861, 0x0803_b8cd]);
    assert_eq!([4, 10].map(|at| at + 4 + usize::from(code(at) & 0xff) * 2), [12, 16]);
}

/// The words and the free row that a build changes.
#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn the_original_rom_has_these_words() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let word = |at: u32| u32::from_le_bytes(rom[at as usize..][..4].try_into().unwrap());
    let found: Vec<u32> = (0..0x15_0000).step_by(4).filter(|at| word(*at) == GUEST_ROM + SOURCE_OFFSET && *at != SHOP_CONSUMABLES).collect();
    assert_eq!(found, TABLE_WORDS);
    assert_eq!(word(SHOP_CONSUMABLES), GUEST_ROM + SOURCE_OFFSET);
    assert_eq!([SHOP_KINDS_LAST, SHOP_LIST_LAST].map(word), [FIRST_CONSUMABLE as u32 - 1; 2]);
    assert_eq!((word(HELP_ROW - 40) & 0xffff, word(HELP_ROW), word(HELP_ROW + 4)), (HELP_KIND.into(), 0, 0));
    let codes = |at: u32, count: usize| rom[at as usize..][..count * 2].to_vec();
    assert_eq!(codes(IS_A_WEAPON, 7), [0xb500u16, 0x0400, 0x2100, 0x4a04, 0x1880, 0x0c00, 0x28fb].map(u16::to_le_bytes).concat());
    assert_eq!(word(WAYS_TO_WEAR), 0x080c_e6fc);
    for choice in &CHOICES {
        let [load, compare, branch] = std::array::from_fn(|i| u16::from_le_bytes(rom[choice.at as usize - 2 + i * 2..][..2].try_into().unwrap()));
        assert_eq!(load >> 8, 0x48);
        assert_eq!((choice.at + 2 & !3) + u32::from(load & 0xff) * 4, choice.word);
        assert_eq!((word(choice.word), compare), (RECORD_COUNT as u32 - 1, choice.compare()));
        let target = choice.at + 6 + u32::from(branch & 0xff) * 2;
        match branch >> 8 {
            0xd8 => assert_eq!((choice.item, choice.mission_item), (choice.at + 4, target)),
            0xd9 => assert_eq!((choice.item, choice.mission_item), (target, choice.at + 4)),
            other => panic!("{other:x}"),
        }
    }
    assert_eq!(std::array::from_fn::<_, 7, _>(|i| word(0xc_e6fc + i as u32 * 4)), WAYS);
}
