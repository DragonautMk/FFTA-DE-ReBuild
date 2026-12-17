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
    tables().build(&serde_json::from_value(edit).unwrap(), name).map_err(|errors| errors.join("\n"))
}

#[test]
fn an_export_changes_nothing() {
    let export = tables().export(name).unwrap();
    assert_eq!((export.regions.len(), export.two_and_two.len(), export.four_alike["plains"]), (30, 28, 0));
    assert_eq!((export.regions["30"].name.as_deref(), export.regions["30"].kind.as_deref()), (Some("Name 747"), Some("town")));
    assert_eq!(tables().build(&export, name).unwrap(), []);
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
fn impossible_values_are_reported() {
    for (edit, expected) in [
        (json!({"regions": {"31": {}}}), "from 01 to 30"),
        (json!({"regions": {"01": {"kind": "sea"}}}), "plains, forest"),
        (json!({"regions": {"01": {"name": "Giza"}}}), "only a label"),
        (json!({"regions": {"01": {"clan_weight": 101}}}), "0 to 100"),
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
