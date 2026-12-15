use super::*;
use serde_json::{json, Value};

/// Laws 1 "commands", 2 "elements", 5 "hp at least" and 82 "animals"; the others forbid nothing.
fn tables() -> Tables {
    let mut laws = vec![0; RECORD_BYTES * RECORD_COUNT];
    for (id, record) in laws.chunks_exact_mut(RECORD_BYTES).enumerate().skip(1) {
        let (check, first) = match id { 1 => (1, 1), 2 => (2, 8), 5 => (HANGS, 50), ANIMALS => (RACES_CHECK, 0), _ => (NOTHING, 0) };
        (record[CHECK], record[PARAMETERS.start]) = (check, first);
    }
    Tables::new(laws, [1, 0].repeat(LISTS * DAYS)).unwrap()
}
fn build(edits: Value) -> Result<Vec<Segment>, Vec<String>> {
    tables().build(&serde_json::from_value(edits).unwrap(), |entry| Ok(format!("Law {entry}")))
}
fn law(id: &str, law: Value) -> Result<Vec<Segment>, Vec<String>> {
    build(json!({ "laws": { id: law } }))
}
fn at(id: usize, field: usize, bytes: &[u8]) -> Segment {
    Segment { offset: SOURCE_OFFSET + (id * RECORD_BYTES + field) as u32, bytes: bytes.to_vec() }
}

#[test]
fn laws_are_stored_where_the_game_reads_them() {
    assert_eq!(law("0001", json!({"forbids": "nothing"})), Ok(vec![at(1, CHECK, &[19])]));
    assert_eq!(law("0001", json!({"what": ["item", "steal"]})), Ok(vec![at(1, 6, &[24])]));
    assert_eq!(law("0001", json!({"forbids": "weapons", "what": ["gun", "sword"]})), Ok(vec![at(1, CHECK, &[10, 19, 1])]));
    assert_eq!(law("0003", json!({"forbids": "statuses", "what": ["frog"]})), Ok(vec![at(3, CHECK, &[15, 8])]));
    assert_eq!(law("0003", json!({"forbids": "damage_above", "amount": 99})), Ok(vec![at(3, CHECK, &[12, 99])]));
    assert_eq!(law("0002", json!({"forbids": "fight", "red_card": "knock_out"})), Ok(vec![at(2, CHECK, &[7, 0]), at(2, RED_CARD, &[1])]));
    assert_eq!(law("0003", json!({"law_card": true, "antilaw_card": true, "rank": 7})), Ok(vec![at(3, RANK, &[7]), at(3, FLAGS, &[0xc0])]));
    let day = build(json!({"calendar": {"7": {"20": 2}}}));
    assert_eq!(day, Ok(vec![Segment { offset: CALENDAR + 278, bytes: vec![2] }]));
    // One mod takes the law away, another one still says what it was about.
    assert_eq!(law("0001", json!({"forbids": "nothing", "what": ["steal"]})), Ok(vec![at(1, CHECK, &[19])]));
}

#[test]
fn wrong_laws_are_reported() {
    for (id, edit, expected) in [
        ("0001", json!({"forbids": "joy"}), "forbids must be one of nothing, commands"),
        ("0001", json!({"forbids": "hp_at_least", "amount": 1}), "forbids must be one of"),
        ("0001", json!({"forbids": "weapons"}), "weapons needs what"),
        ("0003", json!({"forbids": "damage_above"}), "damage_above needs amount"),
        ("0001", json!({"what": ["dance"]}), "what has \"dance\"; with commands it can have item, battle_tech"),
        ("0001", json!({"what": ["item", "item", "item", "item", "item", "item", "item", "item"]}), "up to 7 words"),
        ("0001", json!({"amount": 3}), "commands has what, not an amount"),
        ("0001", json!({"forbids": "fight", "what": ["item"]}), "fight has neither"),
        ("0082", json!({"forbids": "damage_to_races", "what": ["human"]}), "damage_to_monsters"),
        ("0001", json!({"red_card": "always"}), "red_card must be one of never"),
        ("0001", json!({"rank": 8}), "rank must be a number from 0 to 7"),
        ("0001", json!({"name": "Peace"}), "edit entry 0626 of text/<locale>/strings/names.json"),
        ("0086", json!({}), "from 0001 to 0085"),
        ("1", json!({}), "from 0001 to 0085"),
    ] {
        let errors = law(id, edit).unwrap_err().join("\n");
        assert!(errors.contains(expected), "{expected} not in {errors}");
    }
    let calendar = |law: u16| build(json!({"calendar": {"1": {"01": law}}})).unwrap_err().join("\n");
    assert!(calendar(0).contains("from 1 to 85") && calendar(86).contains("from 1 to 85"));
    assert!(calendar(5).contains("stops forever"));
    let repaired = json!({"laws": {"0005": {"forbids": "nothing"}}, "calendar": {"1": {"01": 5}}});
    assert_eq!(build(repaired).unwrap().len(), 2);
    assert!(build(json!({"calendar": {"8": {"01": 1}}})).unwrap_err()[0].contains("from 1 to 7"));
}

#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn original_laws_round_trip() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let part = |start: u32, length: usize| rom[start as usize..][..length].to_vec();
    let tables = Tables::new(part(SOURCE_OFFSET, RECORD_BYTES * RECORD_COUNT), part(CALENDAR, LISTS * DAYS * 2)).unwrap();
    let name = |entry: usize| Ok(format!("Law {entry}"));
    let laws = tables.export(name).unwrap();
    assert_eq!((laws.laws.len(), laws.calendar.len(), laws.calendar["1"]["01"]), (85, 7, 20));
    assert_eq!(tables.build(&laws, name), Ok(vec![]));
    let what = |id: &str| (laws.laws[id].forbids.as_deref().unwrap(), laws.laws[id].what.as_deref().unwrap_or_default().join(" "));
    assert_eq!(what("0020"), ("commands", "item".into()));
    assert_eq!(what("0014"), ("commands", "steal".into()));
    assert_eq!(what("0021"), ("elements", "fire".into()));
    assert_eq!(what("0069"), ("statuses", "immobilize disable".into()));
    assert_eq!(what("0077"), ("damage_to_races", "human judge".into()));
    assert_eq!(what("0082"), (MONSTERS, String::new()));
    assert_eq!(what("0083"), ("nothing", String::new()));
    assert_eq!(what("0084"), ("other_commands", "white_magic black_magic blue_magic red_magic".into()));
    // Every bit the game's table uses is a field, or is known not to be one.
    let mut used = [0u8; RECORD_BYTES];
    tables.laws.iter().enumerate().for_each(|(i, byte)| used[i % RECORD_BYTES] |= byte);
    assert_eq!((used[FLAGS] & 0x3f, used[0x03], used[0x0f]), (0x3e, 0, 0));
}
