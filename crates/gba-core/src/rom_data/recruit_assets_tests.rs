use super::super::ability_assets::sample_lists;
use super::*;
use serde_json::json;

/// Every list has its candidates, with chances of 2 and the job 1; nobody has the rest.
fn table() -> Table {
    let mut rows = vec![0; RECORD_COUNT * RECORD_BYTES];
    let starts: Vec<_> = lists().map(|list| list.0).chain([RECORD_COUNT]).collect();
    for (start, next) in starts.iter().zip(&starts[1..]) {
        for row in rows.chunks_mut(RECORD_BYTES).take(next - 1).skip(*start) {
            row[..4].copy_from_slice(&[2, 3, if *start < 138 { 1 } else { *start as u8 }, 2]);
        }
        rows[(next - 1) * RECORD_BYTES] = 100 - 2 * (next - 1 - start) as u8;
    }
    Table::new(&rows).unwrap()
}
fn build(edit: serde_json::Value) -> Result<Vec<Segment>, String> {
    let lists = sample_lists();
    let names = Names { original: &lists, edited: &lists };
    table().build(&names, &serde_json::from_value(json!({ "lists": edit })).unwrap()).map_err(|errors| errors.join("\n"))
}
fn segment(row: u32, field: usize, bytes: &[u8]) -> Segment {
    Segment { offset: SOURCE + row * RECORD_BYTES as u32 + field as u32, bytes: bytes.to_vec() }
}

#[test]
fn an_export_changes_nothing() {
    let export = table().export(&sample_lists()).unwrap();
    assert_eq!((export.lists.len(), export.lists["human"].len(), export.lists["ezel"]["01"].job), (21, 11, None));
    assert_eq!(build(serde_json::to_value(export.lists).unwrap()).unwrap(), []);
}

#[test]
fn nobody_has_what_is_left_of_the_chances() {
    // Abilities are rows of the race of the job. Human 01 is row 3, and row 14 ends the list.
    let edit = json!({"human": {"01": {"chance": 30, "level": -3, "abilities": ["Roar", "Bite"]}}});
    assert_eq!(build(edit).unwrap(), [segment(3, CHANCE, &[30, 0]), segment(3, 4, &[4]), segment(3, 6, &[5]), segment(14, CHANCE, &[50])]);
    let edit = json!({"lini": {"01": {"character": "cid"}}, "cid": {"01": {"character": "none", "job": 3, "abilities": []}}});
    assert_eq!(build(edit).unwrap(), [segment(148, KIND, &[158]), segment(158, KIND, &[1, 3])]);
}

#[test]
fn impossible_candidates_are_reported() {
    for (edit, expected) in [
        (json!({"human": {"01": {"chance": 81}}}), "the chances make 101"),
        (json!({"human": {"12": {"chance": 1}}}), "candidates 01 to 11"),
        (json!({"default": {}}), "there is no list"),
        (json!({"human": {"01": {"job": 44}}}), "from 2 to 43"),
        (json!({"human": {"01": {"level": -4}}}), "from -3 to 99"),
        (json!({"human": {"01": {"character": "marche"}}}), "one of none, eldena"),
        (json!({"human": {"01": {"abilities": ["Cure"]}}}), "not an ability of the race"),
        (json!({"cid": {"01": {"job": 3}}}), "leave out both"),
        (json!({"human": {"01": {"name": "Wolf"}}}), "only a label"),
    ] {
        let error = build(edit).unwrap_err();
        assert!(error.contains(expected), "{expected} not in:\n{error}");
    }
}
