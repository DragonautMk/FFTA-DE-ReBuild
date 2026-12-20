use super::*;
use serde_json::json;

fn build(edit: serde_json::Value) -> Result<Vec<Segment>, Vec<String>> {
    super::build(&serde_json::from_value(edit).unwrap(), &mut Extension::default())
}

#[test]
fn original_numbers_change_nothing() {
    assert_eq!(super::build(&export(), &mut Extension::default()).unwrap(), []);
}

#[test]
fn only_the_places_of_changed_rules_lead_to_the_routine() {
    let segments = build(json!({"experience": 200, "enemy_level": -3})).unwrap();
    let [routine, experience, level] = &segments[..] else { panic!("{segments:?}") };
    assert_eq!((experience.offset, level.offset), (0x13_22d6, 0xc_d38c));
    assert_eq!(experience.bytes, [0x01, 0x4b, 0x18, 0x47, 0xc0, 0x46, 0x35, 0, 0, 9]);
    assert_eq!(level.bytes, [0x00, 0x4b, 0x18, 0x47, 0xab, 0, 0, 9]);
    let word = |at: usize| i32::from_le_bytes(routine.bytes[at..at + 4].try_into().unwrap());
    let rules: Vec<_> = (0..RULES.len()).map(|i| word(ROUTINE.len() * 2 + i * 4)).collect();
    assert_eq!(rules, [100, 100, 200, 100, 10, 0, 0, 0, -3, 100, 100, 5, 5, 100, 100]);
}

#[test]
fn impossible_values_are_reported() {
    for (edit, expected) in [
        (json!({"experience": -1}), "experience must be a number from 0 to 1000"),
        (json!({"hit_bonus": 101}), "hit_bonus must be a number from -100 to 100"),
        (json!({"enemy_level": 50}), "enemy_level must be a number from -49 to 49"),
    ] {
        let errors = build(edit).unwrap_err().join("\n");
        assert!(errors.contains(expected), "{expected} not in:\n{errors}");
    }
}

#[test]
fn the_chance_to_hit_has_two_places() {
    let segments = build(json!({"hit_bonus": 0})).unwrap();
    assert_eq!(segments[1..].iter().map(|s| s.offset).collect::<Vec<_>>(), [0xa_5f74, 0xa_6716]);
}

/// The replaced instructions, which the routine repeats.
#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn the_original_code_has_these_instructions() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let codes = |at: u32, count: usize| -> Vec<u16> {
        rom[at as usize..].chunks(2).take(count).map(|b| u16::from_le_bytes([b[0], b[1]])).collect()
    };
    assert_eq!(codes(PLACES[0].0, 4), [0x0600, 0x0e00, 0x2803, 0xd102]);
    assert_eq!(codes(PLACES[1].0, 5), [0x1a24, 0x0464, 0x20a0, 0x0300, 0x1824]);
    assert_eq!(codes(PLACES[2].0, 4), [0x0600, 0x2800, 0xd107, 0x1c20]);
    assert_eq!(codes(PLACES[3].0, 4), [0x1c05, 0x4649, 0x6808, 0x6800]);
    assert_eq!(codes(PLACES[4].0, 4)[0], 0x1c04);
    assert_eq!(codes(PLACES[5].0, 4), [0x1c04, 0x2c00, 0xdd0a, 0x1c30]);
    assert_eq!(codes(PLACES[6].0, 4)[0], 0x4344);
    assert_eq!(codes(PLACES[7].0, 5), [0x0600, 0x2800, 0xd103, 0x340a, 0x2c64]);
    assert_eq!(codes(PLACES[8].0, 5), [0x1c04, 0x0424, 0x23a0, 0x02db, 0x18e4]);
    assert_eq!(codes(PLACES[9].0, 5), [0x1c30, 0x306e, 0x2178, 0x1989, 0x468a]);
}
