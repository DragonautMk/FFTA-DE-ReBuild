use super::super::ability_assets::sample_lists;
use super::*;
use crate::asset_pack::Segment;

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
    Battles {
        records,
        places: vec![(0, 2), (2, 1)],
        people,
        missions: ["", "Den, Cave", ""].map(String::from).to_vec(),
    }
}
fn build(edits: &BattleEdits) -> Result<Vec<Segment>, Vec<String>> {
    let lists = sample_lists();
    sample().build(&Names { original: &lists, edited: &lists }, edits)
}
fn edit(unit: &str, fields: &[(&str, Value)]) -> Result<Vec<Segment>, String> {
    let unit = (unit.to_string(), fields.iter().map(|(k, v)| (k.to_string(), v.clone())).collect());
    let battle = Battle { missions: None, units: BTreeMap::from([unit]) };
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
    assert!(error("03", "level", Value::Number(5)).contains("units 01 to 02"));
    assert!(error("1", "level", Value::Number(5)).contains("units 01 to 02"));
    assert!(error("01", "level", Value::Number(100)).contains("0 to 99"));
    assert!(error("01", "character", Value::Number(0)).contains("1 for an ordinary unit"));
    assert!(error("01", "name", text("Bear")).contains("only a label"));
    assert!(error("01", "speed", Value::Number(1)).contains("unknown field"));
    assert!(error("01", "item_1", Value::Number(376)).contains("0 to 375"));
    assert!(edit("01", &[("name", text("Wolf")), ("level", Value::Number(0))]).unwrap().is_empty());
    let battle = |missions: &str| Battle { missions: Some(missions.into()), units: BTreeMap::new() };
    assert!(build(&BTreeMap::from([(1, battle("Den, Cave"))])).unwrap().is_empty());
    assert!(build(&BTreeMap::from([(1, battle("Den"))])).unwrap_err()[0].contains("only a label"));
    assert!(build(&BTreeMap::from([(3, battle(""))])).unwrap_err()[0].contains("no such battle"));
}
