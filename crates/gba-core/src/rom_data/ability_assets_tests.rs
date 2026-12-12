use super::*;

const JOB: usize = metadata52::RECORD_BYTES;

/// Jobs 1 and 2 share race 1; job 3 is of race 2. The list of race 1 repeats one name, once
/// for each job.
pub fn sample_lists() -> AbilityLists {
    let row = |name: &str, kind, ability| Row { name: name.into(), bytes: [ability, 0, 0, 0, ability, 0, kind, 10] };
    let mut jobs = vec![0; metadata52::RECORD_COUNT * JOB];
    for (job, race, first, last) in [(1, 1, 1, 3), (2, 1, 4, 5), (3, 2, 1, 2)] {
        let record = &mut jobs[job * JOB..][..JOB];
        (record[4], record[FIRST_ROW], record[LAST_ROW]) = (race, first, last);
    }
    let mut links = vec![0; item_links::RECORD_COUNT * item_links::RECORD_BYTES];
    links[item_links::RECORD_BYTES..][..6].copy_from_slice(&[2, 0, 1, 1, 2, 5]);
    links[3 * item_links::RECORD_BYTES..][..4].copy_from_slice(&[1, 0, 255, 1]);
    AbilityLists {
        lists: vec![
            vec![
                row("-", 0, 0),
                row("Bite", 1, 1),
                row("Guard", 3, 1),
                row("Guard", 2, 1),
                row("Roar", 1, 2),
                row("Bite", 1, 3),
            ],
            vec![row("-", 0, 0), row("Cure", 1, 4), row("Dodge", 2, 2)],
        ],
        jobs,
        job_names: ["", "Wolf", "Bear", "Monk"].map(String::from).to_vec(),
        links,
        set_items: ["", "Claw", ""].map(String::from).to_vec(),
    }
}
fn build(json: &str, costs: &[(usize, u8)]) -> Result<(AbilityLists, Vec<Segment>), String> {
    let edits = serde_json::from_str(json).unwrap();
    sample_lists().build(&edits, &costs.iter().copied().collect()).map_err(|errors| errors.join("\n"))
}
fn segments(json: &str) -> Vec<Segment> {
    build(json, &[]).unwrap().1
}

#[test]
fn an_unedited_export_changes_nothing() {
    let lists = sample_lists();
    let edits = lists.export().unwrap();
    assert_eq!(edits.lists["human"]["05"].ability.as_deref(), Some("Bite #5"));
    assert_eq!(edits.jobs["0002"].race.as_deref(), Some("human"));
    let taught = |set: &str| edits.item_sets[set].teaches.as_ref().unwrap().iter().map(|l| l.ability.as_str()).collect::<Vec<_>>();
    assert_eq!(taught("0001"), ["Bite", "Bite"]);
    assert!(!edits.item_sets.contains_key("0003"));
    assert!(lists.build(&edits, &BTreeMap::new()).unwrap().1.is_empty());
}

#[test]
fn a_place_takes_the_ability_of_another_race() {
    let (edited, segments) = build(r#"{"lists": {"human": {"04": {"ability": "Cure"}}}}"#, &[]).unwrap();
    // Name and ability numbers; kind and cost are the same.
    let row = BANK_OFFSETS[0] + 4 * 8;
    assert_eq!(segments, [Segment { offset: row, bytes: vec![4] }, Segment { offset: row + 4, bytes: vec![4] }]);
    let names = Names { original: &sample_lists(), edited: &edited };
    assert_eq!((names.row(1, 2, "Cure", None), names.row(1, 2, "Roar", None)), (Some(4), Some(4)));
    // A lesson can name it at once.
    let json = r#"{"lists": {"human": {"04": {"ability": "Cure"}}},
        "item_sets": {"0002": {"teaches": [{"job": 2, "ability": "Cure"}]}}}"#;
    assert_eq!(self::segments(json)[3].bytes, [2, 4]);
    let error = |json| build(json, &[]).err().unwrap();
    assert!(error(r#"{"lists": {"human": {"04": {"ability": "Dodge"}}}}"#).contains("not the name of an action"));
    assert!(error(r#"{"lists": {"human": {"03": {"ability": "Cure"}}}}"#).contains("not the name of a reaction"));
    assert!(error(r#"{"lists": {"human": {"06": {}}}}"#).contains("rows 01 to 05"));
    assert!(error(r#"{"lists": {"orc": {}}}"#).contains("unknown race"));
}

#[test]
fn a_cost_belongs_to_the_ability_or_to_one_place() {
    let cost = |json, costs: &[(usize, u8)]| {
        let lists = build(json, costs).unwrap().0.lists;
        [lists[0][1].bytes[AP], lists[0][2].bytes[AP], lists[1][1].bytes[AP]]
    };
    // Ability 1 is an action; the support with the same number keeps its cost.
    assert_eq!(cost("{}", &[(1, 30)]), [30, 10, 10]);
    assert_eq!(cost(r#"{"lists": {"human": {"01": {"ap_cost": 50}}}}"#, &[(1, 30), (4, 1)]), [5, 10, 1]);
    assert_eq!(cost(r#"{"lists": {"human": {"01": {"ap_cost": 100}}}}"#, &[(1, 30)]), [30, 10, 10]);
    for bad in ["15", "1280"] {
        let json = format!(r#"{{"lists": {{"human": {{"01": {{"ap_cost": {bad}}}}}}}}}"#);
        assert!(build(&json, &[]).err().unwrap().contains("multiple of 10"));
    }
}

#[test]
fn jobs_take_a_run_of_rows() {
    let change = segments(r#"{"jobs": {"0001": {"last": 5}}}"#);
    let offset = metadata52::SOURCE_OFFSET + (JOB + LAST_ROW) as u32;
    assert_eq!(change, [Segment { offset, bytes: vec![5] }]);
    let error = |json| build(json, &[]).err().unwrap();
    assert!(error(r#"{"jobs": {"0001": {"last": 6}}}"#).contains("from 1 to 5"));
    assert!(error(r#"{"jobs": {"0001": {"first": 4}}}"#).contains("in order"));
    assert!(error(r#"{"jobs": {"0004": {"last": 1}}}"#).contains("no abilities"));
    assert!(error(r#"{"jobs": {"0001": {"name": "Bear"}}}"#).contains("only labels"));
}

#[test]
fn items_teach_by_job_and_name() {
    let json = r#"{"item_sets": {"0001": {"items": "Claw", "teaches": [{"job": 3, "ability": "Dodge"}]}}}"#;
    let offset = item_links::SOURCE_OFFSET + 20;
    assert_eq!(segments(json), [
        Segment { offset, bytes: vec![1] },
        Segment { offset: offset + 2, bytes: vec![3, 2, 0, 0] },
    ]);
    let error = |json| build(json, &[]).err().unwrap();
    assert!(error(r#"{"item_sets": {"0001": {"teaches": [{"job": 3, "ability": "Bite"}]}}}"#).contains("not an ability"));
    assert!(error(r#"{"item_sets": {"0001": {"teaches": [{"job": 4, "ability": "Bite"}]}}}"#).contains("does not learn"));
    assert!(error(r#"{"item_sets": {"0000": {}}}"#).contains("0001 to 0224"));
}
