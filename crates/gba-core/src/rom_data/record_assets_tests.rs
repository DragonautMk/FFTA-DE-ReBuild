use super::*;

/// Three records whose bytes all differ from zero, except the last one.
fn source(table: &RecordTable) -> Vec<u8> {
    let mut bytes = vec![0; table.record_bytes];
    bytes.extend((0..table.record_bytes).map(|i| if i % 3 == 0 { 0x21 } else { 0x12 }));
    bytes.resize(table.record_bytes * 3, 0);
    bytes
}
fn name(id: usize) -> Result<String, String> {
    Ok(if id == 2 { "-" } else { "Sample" }.into())
}
fn edit(table: &RecordTable, id: usize, key: &str, value: Value) -> Result<Vec<Segment>, Vec<String>> {
    let edits = RecordEdits::from([(id, Edit::from([(key.into(), value)]))]);
    table.build(&source(table), &edits, name)
}

#[test]
fn fields_do_not_overlap_and_stay_inside_the_record() {
    for table in TABLES {
        let mut used = vec![false; table.record_bytes * 8];
        for field in table.fields {
            let start = field.byte * 8 + field.shift as usize;
            for bit in &mut used[start..start + field.width as usize] {
                assert!(!*bit && field.name != table.label(), "{}/{}", table.id, field.name);
                *bit = true;
            }
        }
    }
}

#[test]
fn each_field_changes_only_its_own_bits() {
    for table in TABLES {
        for field in table.fields {
            let original = source(table)[table.record_bytes..table.record_bytes * 2].to_vec();
            let mut record = original.clone();
            let flipped = field.get(&record) ^ field.mask();
            field.set(&mut record, flipped);
            assert_eq!(field.get(&record), flipped);
            let changed: u32 = original.iter().zip(&record).map(|(a, b)| (a ^ b).count_ones()).sum();
            assert_eq!(changed, field.width, "{}/{}", table.id, field.name);
        }
    }
}

#[test]
fn values_are_checked() {
    let number = |n| Value::Number(n);
    let ok = |table, key, value| edit(table, 1, key, value).unwrap();
    let error = |table, id, key, value| edit(table, id, key, value).unwrap_err().remove(0);
    assert_eq!(ok(&JOBS, "base_hp", number(99)), [Segment { offset: JOBS.source + 52 + 0x17, bytes: vec![99] }]);
    assert_eq!(ok(&MISSIONS, "reward_gil", number(51_000)).len(), 1);
    assert_eq!(ok(&MISSIONS, "required_item_1", number(376))[0].bytes, [1]);
    assert!(error(&MISSIONS, 1, "required_item_1", number(5)).contains("quest item from 376"));
    assert!(error(&MISSIONS, 1, "reward_gil", number(250)).contains("multiple of 200"));
    assert!(error(&MISSIONS, 1, "reward_gil", number(51_200)).contains("0 to 51000"));
    assert!(error(&JOBS, 1, "move", number(9)).contains("0 to 8"));
    assert!(error(&JOBS, 1, "move", number(-1)).contains("0 to 8"));
    assert!(error(&JOBS, 1, "affinity_ice", Value::Text("immune".into())).contains("nullify"));
    assert!(error(&JOBS, 1, "hp", number(1)).contains("unknown field \"hp\""));
    assert!(error(&JOBS, 1, "name", Value::Text("Knight".into())).contains("strings/names.json"));
    assert!(error(&JOBS, 2, "base_hp", number(1)).contains("no such entry"));
    assert!(error(&JOBS, 0, "base_hp", number(1)).contains("no such entry"));
    let text = |t: &str| Value::Text(t.into());
    assert_eq!(ok(&MISSIONS, "reward_item_1", text("random_3"))[0].bytes, [0xf3, 0xff]);
    assert_eq!(ok(&MISSIONS, "reward_item_1", number(376))[0].bytes, [0x78, 0x01]);
    assert!(error(&MISSIONS, 1, "reward_item_1", number(503)).contains("0 to 502"));
    assert!(error(&MISSIONS, 1, "reward_item_1", text("random_8")).contains("random_1 to random_7"));
    assert_eq!(ok(&MISSIONS, "reward_card_1", text("random"))[0].bytes, [0xff]);
    assert_eq!(ok(&MISSIONS, "on_success_1_value", number(-2))[0].bytes, [0xfe]);
    assert!(error(&MISSIONS, 1, "on_success_1_value", number(200)).contains("-128 to 127"));
    assert_eq!(ok(&MISSIONS, "recruit", text("viera"))[0].bytes, [32]);
    assert!(error(&MISSIONS, 1, "recruit", number(32)).contains("must be one of from_items"));
    let wrong = error(&SCENES, 1, "missions", text("Other"));
    assert!(wrong.contains("only a label"), "{wrong}");
    assert_eq!(ok(&SCENES, "battle", number(442))[0].offset, SCENES.source + 12 + 2);
    // What clans exchange, and who speaks.
    for (key, value, expected) in [
        ("asks_for", text("gil"), vec![0, 0x80]),
        ("gives", text("law_card_174"), vec![0xae, 0x40]),
        ("gives", number(496), vec![0xf0, 0x01]),
        ("accepted_speaker", text("job_0016"), vec![16]),
        ("accepted_speaker", text("character_0002"), vec![130]),
    ] {
        assert_eq!(ok(&CLANS, key, value)[0].bytes, expected, "{key}");
    }
    assert!(error(&CLANS, 1, "gives", text("law_card_0")).contains("law_card_1 to law_card_177"));
    assert!(error(&CLANS, 1, "gives", number(503)).contains("0 to 502"));
    for wrong in ["job_2", "job_0117x", "character_0001", "character_0095"] {
        assert!(error(&CLANS, 1, "missing_speaker", text(wrong)).contains("must be none, a job"), "{wrong}");
    }
    // Codes: the sample table uses only 0 and one other value.
    assert!(error(&ABILITIES, 1, "ai_behavior", number(7)).contains("must be one of 0, "));
    // Words, and the numbers that earlier exports had in their place.
    assert_eq!(ok(&ABILITIES, "targeting_mode", text("rush"))[0].bytes, [7]);
    assert_eq!(ok(&ABILITIES, "targeting_mode", number(7))[0].bytes, [7]);
    assert!(error(&ABILITIES, 1, "targeting_mode", number(8)).contains("none, cursor, everyone"));
    assert_eq!(ok(&JOBS, "movement_class", text("hover"))[0].bytes[0] >> 4, 4);
    assert_eq!(ok(&ABILITIES, "horizontal_range", number(6))[0].bytes, [6]);
    assert_eq!(ok(&ABILITIES, "horizontal_range", number(128))[0].bytes, ok(&ABILITIES, "horizontal_range", text("weapon"))[0].bytes);
    assert!(error(&ABILITIES, 1, "horizontal_range", number(16)).contains("must be one of 0 to 15, direction, weapon"));
    let effect = RecordEdits::from([(2, Edit::from([("amount".into(), text("healing")), ("target".into(), text("allies"))]))]);
    let built = EFFECTS.build(&source(&EFFECTS), &effect, |_| Ok("Cure".into())).unwrap();
    assert_eq!(built, [Segment { offset: EFFECTS.source + 8, bytes: vec![17] }, Segment { offset: EFFECTS.source + 11, bytes: vec![35] }]);
    assert!(error(&EFFECTS, 1, "amount", number(0)).contains("no such entry"));
    let wrong = EFFECTS.build(&source(&EFFECTS), &[(2, Edit::from([("abilities".into(), text("Fire"))]))].into(), |_| Ok("Cure".into()));
    assert!(wrong.unwrap_err()[0].contains("`effect_1` to `effect_4`"));
    assert!(error(&ABILITIES, 1, "physical", number(1)).contains("true or false"));
}

/// The real tables: every record exports, an unedited export changes nothing, and the fixed
/// limits are the highest original values.
#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn original_tables_round_trip() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    assert_eq!(crate::ffta_rom::digest(&rom), crate::ffta_rom::EUROPE_SHA256);
    for table in TABLES {
        let start = table.source as usize;
        let source = &rom[start..start + table.record_bytes * table.count];
        let mut edits = RecordEdits::new();
        for id in 1..table.count {
            let fields = table.export(source, id, "Sample").unwrap_or_else(|e| panic!("{} {id}: {e}", table.id));
            // The characters start at 2, and the clans have two groups of numbers.
            let Some(fields) = fields else {
                assert!(table.id == CHARACTERS.id && id == 1 || table.id == CLANS.id && (51..115).contains(&id) || table.id == EFFECTS.id && id == 1, "{} {id}", table.id);
                continue;
            };
            let edit = fields.0.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
            edits.insert(id, edit);
        }
        assert_eq!(table.build(source, &edits, |_| Ok("Sample".into())), Ok(vec![]), "{}", table.id);
        // Every bit the game uses is a field or is listed as omitted, never forgotten.
        let mut covered = vec![0u8; table.record_bytes];
        for field in table.fields {
            field.set(&mut covered, field.mask());
        }
        for &(at, mask, reason) in table.omitted {
            assert_eq!(covered[at] & mask, 0, "{}: {reason} is a field", table.id);
            covered[at] |= mask;
        }
        for (at, covered) in covered.iter().enumerate() {
            let used = source.chunks_exact(table.record_bytes).fold(0, |bits, r| bits | r[at]);
            assert_eq!(used & !covered, 0, "{}: undocumented bits in byte {at:02x}", table.id);
        }
        for field in table.fields {
            // The two rows before the characters belong to other data.
            let first = if table.id == CHARACTERS.id { metadata14::FIRST_ID.into() } else { 0 };
            let highest = source.chunks_exact(table.record_bytes).skip(first).map(|r| field.get(r)).max().unwrap();
            if let UpTo(top) = field.kind {
                println!("{}/{}: limit {top}, highest {highest}", table.id, field.name);
                assert!(highest <= top);
            }
        }
    }
}

#[test]
fn rumors_are_told_with_conditions_that_can_be_true() {
    let source = vec![0; RUMORS.count * RUMORS.record_bytes];
    let build = |id, fields: &[(&str, Value)]| {
        let edit = fields.iter().map(|(key, value)| (key.to_string(), value.clone())).collect();
        RUMORS.build(&source, &RecordEdits::from([(id, edit)]), name)
    };
    let (on, number) = (Value::Flag(true), Value::Number);
    // On is the number of the row, so it differs for each one.
    let segments = build(10, &[("told", on.clone()), ("town", Value::Text("baguba_port".into()))]).unwrap();
    assert_eq!(segments, [Segment { offset: RUMORS.source + 80, bytes: vec![11, 6] }]);
    assert_eq!(RUMORS.name_entry(&source, 90), Some(91));
    assert_eq!(RUMORS.name_entry(&source, 91), None);
    for (fields, expected) in [
        (vec![("told_from_value", number(1))], "told_from_value must be 0 when"),
        (vec![("told_from", number(769)), ("told_from_value", number(2))], "told_from_value must be 0 or 1"),
        (vec![("told_until", number(769)), ("told_until_value", number(2))], "told_until_value must be 0 or 1"),
        (vec![("told", number(5))], "true or false"),
        (vec![("town", Value::Text("giza".into()))], "any, cyril"),
    ] {
        let errors = build(10, &fields).unwrap_err().join("\n");
        assert!(errors.contains(expected), "{expected} not in:\n{errors}");
    }
    assert!(build(10, &[("told", on), ("told_until", number(1536)), ("told_until_value", number(5))]).is_ok());
}
