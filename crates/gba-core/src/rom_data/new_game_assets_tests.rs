use super::*;
use serde_json::json;

fn build(edit: serde_json::Value) -> Result<Vec<Segment>, Vec<String>> {
    super::build(&serde_json::from_value(edit).unwrap(), &BTreeSet::from([601]), &mut Extension::default())
}

#[test]
fn money_changes_one_constant() {
    assert_eq!(build(json!({"gil": 5000, "items": {"0362": 10}})).unwrap(), []);
    assert_eq!(build(json!({"gil": 0})).unwrap(), [Segment { offset: GIL_WORD, bytes: vec![0, 0] }]);
}

#[test]
fn the_list_holds_every_item_of_the_start() {
    assert!(build(json!({"items": {"0601": 1}})).is_ok());
    assert!(build(json!({"items": {"0602": 1}})).is_err());
    let segments = build(json!({"items": {"0001": 2, "0362": 0}})).unwrap();
    let [routine, pointer] = &segments[..] else { panic!("{segments:?}") };
    assert_eq!((routine.offset, pointer.offset), (0x0100_0000, CLEAR_WORD));
    assert_eq!(routine.bytes[LIST as usize..], [1, 0, 2, 0, 111, 1, 4, 0, 117, 1, 4, 0, 119, 1, 2, 0, 0, 0, 0, 0]);
    let word = |at: u32| u32::from_le_bytes(routine.bytes[at as usize..at as usize + 4].try_into().unwrap());
    assert_eq!(u32::from_le_bytes(pointer.bytes[..].try_into().unwrap()), 0x0900_0000 + ENTRY);
    assert_eq!((word(ENTRY), word(WORDS as u32)), (0x0900_0001, 0x0900_0001 + FINISH));
}

#[test]
fn impossible_values_are_reported() {
    for (edit, expected) in [
        (json!({"gil": 100_000_000}), "0 to 99999999"),
        (json!({"items": {"0376": 1}}), "items go from 0001 to 0375"),
        (json!({"items": {"0602": 1}}), "new items 0601 to 0999 defined by the mod or a required mod"),
        (json!({"items": {"1": 1}}), "items go from"),
        (json!({"items": {"0001": 100}}), "0 to 99"),
    ] {
        let errors = build(edit).unwrap_err().join("\n");
        assert!(errors.contains(expected), "{expected} not in:\n{errors}");
    }
}

/// The constants above against the original code.
#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn the_original_code_has_these_numbers() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let word = |at: u32| u32::from_le_bytes(rom[at as usize..at as usize + 4].try_into().unwrap());
    assert_eq!((word(GIL_WORD), word(CLEAR_WORD)), (GIL, CLEAR));
    assert_eq!([0x98fc, 0x9900, 0x9904].map(word), [ITEMS[1].0, ITEMS[2].0, ITEMS[3].0].map(u32::from));
}
