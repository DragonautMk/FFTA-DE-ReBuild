use super::*;
use serde_json::json;

/// All regions are towns, and every treasure is item 9.
fn tables() -> Tables {
    let mut banks = vec![0; (OTHERS.0 - BANKS_SOURCE) as usize + OTHERS.1 * 2];
    let mut put = |source: u32, bytes: &[u8]| banks[(source - BANKS_SOURCE) as usize..][..bytes.len()].copy_from_slice(bytes);
    for (source, count) in ALIKE {
        (0..count).for_each(|row| put(source + row as u32 * 4, &[row as u8 + 1, 0, 9, 0]));
    }
    let pairs = (1..=8).flat_map(|first| (first + 1..=8).map(move |second| (first, second)));
    pairs.enumerate().for_each(|(row, (first, second))| put(PAIRS.0 + row as u32 * 4, &[first, second, 9, 0]));
    (0..OTHERS.1).for_each(|at| put(OTHERS.0 + at as u32 * 2, &[9, 0]));
    put(ALIKE[0].0 + 2, &[0]);
    let weights = ByteTables {
        threshold_source_offset: clans::SOURCE,
        weight_source_offset: clans::WEIGHT_SOURCE,
        thresholds: [40, 20, 10, 5],
        weights: [1; clans::WEIGHT_COUNT],
    };
    Tables::new([7, 0, 0, 0].repeat(REGIONS), &banks, &weights).unwrap()
}
fn name(entry: usize) -> Result<String, String> {
    Ok(format!("Name {entry}"))
}
fn build(edit: serde_json::Value) -> Result<Vec<Segment>, String> {
    tables().build(&serde_json::from_value(edit).unwrap(), name, &mut Extension::default()).map_err(|errors| errors.join("\n"))
}

#[test]
fn an_export_changes_nothing() {
    let export = tables().export(name).unwrap();
    assert_eq!((export.regions.len(), export.two_and_two.len(), export.four_alike["plains"]), (30, 28, 0));
    assert_eq!((export.regions["30"].name.as_deref(), export.regions["30"].kind.as_deref()), (Some("Name 747"), Some("town")));
    assert_eq!((export.regions["01"].place, export.regions["03"].place), (None, Some(0)));
    assert_eq!(tables().build(&export, name, &mut Extension::default()).unwrap(), []);
}

#[test]
fn each_part_goes_to_its_table() {
    let edit = json!({
        "regions": {"02": {"kind": "jagd", "clan_weight": 0}},
        "clan_chances": {"3": 100},
        "four_alike": {"plains": 8},
        "two_and_two": {"plains_forest": 502},
        "other_treasures": {"21": 1},
    });
    let segment = |offset, bytes: &[u8]| Segment { offset, bytes: bytes.to_vec() };
    assert_eq!(build(edit).unwrap(), [
        segment(KINDS_SOURCE + 4, &[8]),
        segment(ALIKE[0].0 + 2, &[8]),
        segment(PAIRS.0 + 2, &[0xf6, 1]),
        segment(OTHERS.0 + 40, &[1]),
        segment(clans::SOURCE + 3, &[100]),
        segment(clans::SOURCE + 5, &[0]),
    ]);
}

#[test]
fn regions_with_a_place_go_through_the_routine() {
    let segments = build(json!({"regions": {"03": {"place": 14}, "29": {"place": 1}, "04": {"place": 0}}})).unwrap();
    let [routine, window] = &segments[..] else { panic!("{segments:?}") };
    assert_eq!((routine.offset, window), (0x0100_0000, &Segment { offset: WINDOW_WORD, bytes: 0x0900_0000u32.to_le_bytes().to_vec() }));
    let mut places = [0; REGIONS + 1];
    (places[3], places[29]) = (14, 1);
    assert_eq!(routine.bytes[PLACES..], places);
    let word = |at: usize| u32::from_le_bytes(routine.bytes[at..at + 4].try_into().unwrap());
    assert_eq!((word(WORDS + 8), word(WORDS + 20)), (0x0900_0000 + PLACES as u32, WINDOW + 1));
}

/// The constants above against the original code.
#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn the_original_code_has_this_window() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let word = |at: u32| u32::from_le_bytes(rom[at as usize..at as usize + 4].try_into().unwrap());
    assert_eq!((word(WINDOW_WORD), word(WINDOW - GUEST_ROM)), (WINDOW, 0xf008_2001));
}

#[test]
fn impossible_values_are_reported() {
    for (edit, expected) in [
        (json!({"regions": {"31": {}}}), "from 01 to 30"),
        (json!({"regions": {"01": {"kind": "sea"}}}), "plains, forest"),
        (json!({"regions": {"01": {"name": "Giza"}}}), "only a label"),
        (json!({"regions": {"01": {"clan_weight": 101}}}), "0 to 100"),
        (json!({"regions": {"02": {"place": 3}}}), "by itself"),
        (json!({"regions": {"03": {"place": 28}}}), "place 28 belongs"),
        (json!({"regions": {"03": {"place": 31}}}), "from 0 to 30"),
        (json!({"regions": {"03": {"place": 3}, "04": {"place": 3}}}), "region 03 already has place 3"),
        (json!({"clan_chances": {"4": 1}}), "from 0 to 3"),
        (json!({"clan_chances": {"0": 101}}), "0 to 100"),
        (json!({"four_alike": {"cave": 1}}), "four_alike has no"),
        (json!({"two_and_two": {"forest_plains": 1}}), "has no"),
        (json!({"two_alike": {"town": 503}}), "from 1 to 502"),
        (json!({"two_alike": {"town": 0}}), "from 1 to 502"),
    ] {
        let error = build(edit).unwrap_err();
        assert!(error.contains(expected), "{expected} not in:\n{error}");
    }
}
