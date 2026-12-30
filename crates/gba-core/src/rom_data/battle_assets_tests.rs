use super::super::ability_assets::sample_lists;
use super::super::map_assets::sample_ground;
use super::*;

const UNIT: usize = RECORD_BYTES;

/// Two battles with two and one units, on the lists of the ability tests. Character 2 is of race 2.
fn sample() -> Battles {
    let mut people = vec![0; 3 * metadata14::RECORD_BYTES];
    people[2 * metadata14::RECORD_BYTES + 1] = 3;
    let mut records = vec![0; 3 * UNIT];
    for unit in records.chunks_exact_mut(UNIT) {
        (unit[0], unit[1]) = (1, 1);
    }
    records[LEARNED.start] = 0b0001_0001;
    records[REACTION] = 3;
    let scene = || {
        let mut header = [0; HEADER_BYTES];
        (header[MAP], header[0x20], header[0x0c]) = (3, 2, 3);
        Scene { header, player_places: vec![(1, 2), (3, 4), (15, 0)], clan_places: vec![], judge_place: vec![] }
    };
    Battles {
        records,
        scenes: vec![scene(), scene()],
        places: vec![(0, 2), (2, 1)],
        people,
        missions: ["", "Den, Cave", ""].map(String::from).to_vec(),
    }
}
fn build(edits: &BattleEdits) -> Result<Vec<Segment>, Vec<String>> {
    let lists = sample_lists();
    sample().build(&Names { original: &lists, edited: &lists }, &sample_ground(162), edits, &BTreeMap::new(), &mut Extension::default())
}
fn edit(unit: &str, fields: &[(&str, Value)]) -> Result<Vec<Segment>, String> {
    let unit = (unit.to_string(), fields.iter().map(|(k, v)| (k.to_string(), v.clone())).collect());
    let battle = Battle { units: BTreeMap::from([unit]), ..Default::default() };
    build(&BTreeMap::from([(1, battle)])).map_err(|errors| errors.join("\n"))
}
fn text(value: &str) -> Value {
    Value::Text(value.into())
}
fn list(names: &[&str]) -> Value {
    Value::List(names.iter().map(|n| n.to_string()).collect())
}

#[test]
fn names_stand_for_the_rows_of_the_unit() {
    let battles = sample();
    let (first, lists) = (battles.record(0), &sample_lists());
    // Row 5 is the other job's Bite, so it carries its number.
    assert_eq!(battles.learned(lists, first).unwrap(), ["Bite", "Bite #5"]);
    assert_eq!(battles.chosen(lists, first, REACTION, REACTION_KIND).unwrap(), "Guard");
    assert_eq!(battles.chosen(lists, first, SUPPORT, SUPPORT_KIND).unwrap(), "none");
    let learned = SOURCE + LEARNED.start as u32;
    assert_eq!(edit("01", &[("abilities", list(&["Roar"]))]).unwrap(), [Segment { offset: learned, bytes: vec![8] }]);
    // With the other job, the same name is its own row.
    let changes = edit("01", &[("job", Value::Number(2)), ("abilities", list(&["Bite"]))]).unwrap();
    assert_eq!(changes[1], Segment { offset: learned, bytes: vec![16] });
    assert_eq!(edit("01", &[("reaction", text("Guard")), ("support", text("Guard"))]).unwrap()[0].bytes, [2]);
    assert!(edit("01", &[("reaction", text("Guard")), ("abilities", list(&["Bite", "Bite #5"]))]).unwrap().is_empty());
    assert!(edit("01", &[("reaction", text("Roar"))]).unwrap_err().contains("not a reaction ability"));
    assert!(edit("01", &[("abilities", list(&["Bite #4"]))]).unwrap_err().contains("not an ability"));
}

#[test]
fn another_race_needs_its_own_abilities() {
    let errors = edit("01", &[("job", Value::Number(3))]).unwrap_err();
    assert!(errors.contains("choose its reaction") && errors.contains("give its abilities"), "{errors}");
    for (key, value) in [("job", 3), ("character", 2)] {
        let fields = [(key, Value::Number(value)), ("reaction", text("Dodge")), ("abilities", list(&["Cure"]))];
        let changes = edit("01", &fields).unwrap();
        assert_eq!(changes.last().unwrap(), &Segment { offset: SOURCE + REACTION as u32, bytes: vec![2] });
    }
    // The second unit knows nothing, so nothing has to be chosen again.
    assert_eq!(edit("02", &[("job", Value::Number(3))]).unwrap().len(), 1);
}

#[test]
fn bad_places_and_values_are_reported() {
    let error = |unit, key, value| edit(unit, &[(key, value)]).unwrap_err();
    assert!(error("13", "level", Value::Number(5)).contains("units 01 to 02"));
    assert!(error("1", "level", Value::Number(5)).contains("units 01 to 02"));
    assert!(error("01", "level", Value::Number(100)).contains("0 to 99"));
    assert!(error("01", "character", Value::Number(0)).contains("1 for an ordinary unit"));
    assert!(error("01", "name", text("Bear")).contains("only a label"));
    assert!(error("01", "speed", Value::Number(1)).contains("unknown field"));
    assert!(error("01", "item_1", Value::Number(1000)).contains("0 to 999"));
    assert!(edit("01", &[("name", text("Wolf")), ("level", Value::Number(0))]).unwrap().is_empty());
    let battle = |missions: &str| Battle { missions: Some(missions.into()), ..Default::default() };
    assert!(build(&BTreeMap::from([(1, battle("Den, Cave"))])).unwrap().is_empty());
    assert!(build(&BTreeMap::from([(1, battle("Den"))])).unwrap_err()[0].contains("only a label"));
    assert!(build(&BTreeMap::from([(3, battle(""))])).unwrap_err()[0].contains("no such battle"));
}

#[test]
fn a_scene_moves_its_places() {
    let start = encounter_headers::SOURCE + HEADER_BYTES as u32;
    let scene = |battle: Battle<Edit>| build(&BTreeMap::from([(2, battle)])).map_err(|e| e.join("\n"));
    let same = Battle { map: Some(2), player_places: Some("1,2 3,4 15,0".into()), music: Some(0), ..Default::default() };
    assert_eq!(scene(same), Ok(vec![]));
    let battle = Battle {
        player_places: Some("5,6  7,8".into()),
        judge: Some("judgemaster".into()),
        judge_place: Some("9,9".into()),
        player_facing: Some("up_right".into()),
        music: Some(33),
        objective: Some("survive".into()),
        ..Default::default()
    };
    let segments = scene(battle).unwrap();
    assert_eq!((&segments[0].bytes, &segments[1].bytes), (&vec![5, 6, 7, 8], &vec![9, 9]));
    let mut header = [0; HEADER_BYTES];
    for segment in &segments[2..] {
        let at = (segment.offset - start) as usize;
        header[at..at + segment.bytes.len()].copy_from_slice(&segment.bytes);
    }
    assert_eq!((header[8], header[0x0c], header[0x21], header[0x22], header[0x26]), (2, 2, 3, 2, 33));
    let link = |at: usize| u32::from_le_bytes(header[at..at + 4].try_into().unwrap()) - 0x0800_0000;
    assert_eq!((link(0x10), link(0x1c)), (segments[0].offset, segments[1].offset));

    let places = |text: &str| Battle { player_places: Some(text.into()), ..Default::default() };
    for (battle, expected) in [
        (places("5,6"), "a place for each of the 2 units"),
        (places("5,6 5,6"), "twice"),
        (places("5,6 15,6"), "map 0002 has no free ground at x 15, y 6"),
        (places("5;6"), "player_places must be 1 to 16"),
        (Battle { clan_places: Some("1,1 2,1".into()), ..Default::default() }, "clan_places must be 10 to 16"),
        (Battle { map: Some(162), ..Default::default() }, "map must be from 0 to 161"),
        // The third place was already outside, which counts only on another map.
        (Battle { map: Some(4), ..Default::default() }, "map 0004 has no free ground at x 15, y 0"),
        (Battle { judge: Some("judge_1".into()), ..Default::default() }, "give judge_place too"),
        (Battle { judge: Some("cid".into()), ..Default::default() }, "judge must be"),
        (Battle { objective: Some("escape".into()), ..Default::default() }, "objective must be one of defeat_leader, defeat_all"),
        (Battle { player_units: Some(9), ..Default::default() }, "player_units must be"),
    ] {
        let error = scene(battle).unwrap_err();
        assert!(error.contains(expected), "{expected} not in {error}");
    }
    assert!(edit("01", &[("x", Value::Number(15))]).unwrap_err().contains("unit 01: map 0002 has no free ground"));
    assert_eq!(edit("01", &[("x", Value::Number(14))]).unwrap()[0].offset, SOURCE + 5);
}

#[test]
fn new_units_follow_the_others() {
    let unit = |fields: &[(&str, i64)]| fields.iter().map(|(k, v)| (k.to_string(), Value::Number(*v))).collect::<Edit>();
    let with = |units: &[(&str, &[(&str, i64)])]| {
        let units = units.iter().map(|(key, fields)| (key.to_string(), unit(fields))).collect();
        build(&BTreeMap::from([(1, Battle { units, ..Default::default() })])).map_err(|e| e.join("\n"))
    };
    let new: &[(&str, i64)] = &[("job", 3), ("x", 4), ("y", 5)];
    let segments = with(&[("01", &[("level", 7)]), ("03", new)]).unwrap();
    let list = &segments[1];
    assert_eq!((segments[0].offset, segments[0].bytes.as_slice()), (SOURCE + 3, [7].as_slice()));
    assert_eq!((list.bytes.len(), list.bytes[3], list.bytes[UNIT + 3]), (3 * UNIT, 7, 0));
    assert_eq!(list.bytes[2 * UNIT..][..7], [1, 3, 0, 0, 0, 4, 5]);
    assert_eq!(list.bytes[2 * UNIT + 0x2b], 0x80);
    let start = encounter_headers::SOURCE;
    assert!(segments[2..].iter().any(|s| s.offset == start && s.bytes[0] == 3));
    assert!(segments[2..].iter().any(|s| (start..start + 8).contains(&s.offset) && s.offset + s.bytes.len() as u32 == start + 8));
    assert!(with(&[("04", new)]).unwrap_err().contains("without gaps, from 03"));
    assert!(with(&[("03", &new[..2])]).unwrap_err().contains("a new unit needs y"));
}

#[test]
fn paged_descriptors_are_private_to_each_encounter() {
    let mut battles = sample();
    battles.places[1] = battles.places[0];
    let lists = sample_lists();
    let names = Names { original: &lists, edited: &lists };
    let ground = sample_ground(162);
    let characters = BTreeMap::from([("mod:fixed".into(), AddedCharacter { id: 95, base_job: 1, job: 1 })]);
    let paged = BTreeMap::from([
        ("mod:first".into(), PagedOpponent { logical_id: 256, base_job: 1, job: 1 }),
        ("mod:last".into(), PagedOpponent { logical_id: 10093, base_job: 1, job: 1 }),
    ]);
    let edit = |character: &str, level| BTreeMap::from([
        ("character".into(), text(character)),
        ("level".into(), Value::Number(level)),
    ]);
    let battle = |character, level| Battle {
        units: BTreeMap::from([
            ("01".into(), edit("mod:fixed", level)),
            ("02".into(), edit(character, level + 1)),
        ]),
        ..Default::default()
    };
    let edits = BTreeMap::from([(1, battle("mod:first", 7)), (2, battle("mod:last", 20))]);
    let built = battles.build_with_paged_characters(
        &names, &ground, &edits, &characters, &paged, &mut Extension::default(),
    ).unwrap();
    assert_eq!(built.descriptors.len(), 2);
    for ((pointer, logical), (expected_id, level)) in built.descriptors.into_iter().zip([(256, 7), (10093, 20)]) {
        assert_eq!(logical, expected_id);
        let start = pointer - GUEST_ROM - UNIT as u32;
        let list = &built.segments.iter().find(|segment| segment.offset == start).unwrap().bytes;
        assert_eq!((list[0], list[3], list[UNIT], list[UNIT + 3]), (95, level, 1, level + 1));
    }
    assert!(built.segments.iter().all(|segment| segment.offset >= encounter_headers::SOURCE));
}
