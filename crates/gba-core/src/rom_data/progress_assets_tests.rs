use super::*;
use serde_json::json;

fn tables() -> Tables {
    let mut titles = vec![0; 64 * 16];
    // Every title has a condition.
    titles.chunks_mut(16).take(LAST_TITLE).for_each(|title| title[1] = 9);
    Tables { levels: vec![0; 1000], gifts: vec![0; 768], titles, towns: vec![0; 480], foods: vec![0xff; 98], chances: vec![7; 20] }
}
fn title(_: usize) -> Result<String, String> {
    Ok("Loser ".into())
}
fn build(edit: serde_json::Value) -> Result<Vec<Segment>, Vec<String>> {
    tables().build(&serde_json::from_value(edit).unwrap(), title)
}
fn segment(offset: u32, bytes: &[u8]) -> Segment {
    Segment { offset, bytes: bytes.to_vec() }
}

#[test]
fn each_value_goes_to_its_place() {
    let edit = json!({
        "clan_levels": {"02": {"skills": {"track": 4}, "shop_discount": 90}},
        "skill_gifts": {"63": {"item": 300, "count": 2, "skills": {"combat": 5}}},
        "titles": {"51": {"name": "Loser ", "clan_level": 0, "battles": 600, "missions": 2, "skills": {"magic": 3}}},
        "towns": {"sprohm": {"cheaper": ["sword", "consumable"], "more_items": {"30": 375}, "fee_increase": 60, "fee_discounts": {"01": 100}}},
        "monster_foods": {"0363": {"likes": {"goblins": 0, "floateyes": 1}, "up_to": 100}},
        "dispatch_chances": {"worst": 200}
    });
    let town = 0x6e_861c;
    let bits: u64 = 100 << 45 | 1 << 40 | ((1 << 40) - 1) & !31 | 7 << 53;
    assert_eq!(
        build(edit).unwrap(),
        [
            segment(0x6e_79c6 + 16, &[200]),
            segment(0x6e_79da + 20 + 7, &[4, 90]),
            segment(0x6e_7dce + 63 * 12 + 1, &[44, 1, 2, 5]),
            segment(0x6e_80de + 50 * 16 + 1, &[0, 88, 2, 2]),
            segment(0x6e_80de + 50 * 16 + 7, &[3]),
            segment(town, &[1]),
            segment(town + 3, &[0x20]),
            segment(town + 0x3e, &[119, 1, 60]),
            segment(town + 0x42, &[100]),
            segment(0x6e_879c + 7, &bits.to_le_bytes()[..1]),
            segment(0x6e_879c + 12, &bits.to_le_bytes()[5..7]),
        ]
    );
}

#[test]
fn an_export_builds_nothing() {
    let tables = tables();
    let mut all = tables.export(title).unwrap();
    assert_eq!((all.clan_levels.len(), all.titles.len(), all.towns["cyril"].more_items.len(), all.monster_foods["0375"].likes["flans"]), (99, 51, 0, 31));
    // The foods here have more than a file can ask for.
    all.monster_foods.clear();
    assert_eq!(tables.build(&all, title), Ok(vec![]));
}

#[test]
fn values_that_the_game_cannot_use_are_refused() {
    for (edit, expected) in [
        (json!({"clan_levels": {"00": {}}}), "clan_levels 00: there is no such entry; they go from 01 to 99"),
        (json!({"clan_levels": {"10": {"skills": {"cooking": 1}}}}), "skills has \"cooking\"; it can have combat, magic"),
        (json!({"clan_levels": {"10": {"shop_discount": 91}}}), "shop_discount must be a number from 0 to 90"),
        (json!({"skill_gifts": {"01": {"item": 376}}}), "item must be a number from 0 to 375"),
        (json!({"skill_gifts": {"01": {"item": 3}}}), "count must be at least 1"),
        (json!({"titles": {"52": {}}}), "they go from 01 to 51"),
        (json!({"titles": {"02": {"clan_level": 0}}}), "it needs a condition"),
        (json!({"titles": {"02": {"name": "Winner"}}}), "edit entry 0002 of text/<locale>/strings/clan_adjectives.json"),
        (json!({"towns": {"giza": {}}}), "there is no such town"),
        (json!({"towns": {"cyril": {"more_items": {"31": 1}}}}), "more_items has \"31\"; it can have 01 to 30"),
        (json!({"towns": {"cyril": {"cheaper": ["swrod"]}}}), "\"swrod\", which is not a type of item"),
        (json!({"monster_foods": {"0361": {}}}), "they go from 0362 to 0375"),
        (json!({"monster_foods": {"0362": {"likes": {"bombs": 32}}}}), "likes bombs must be a number from 0 to 31"),
        (json!({"dispatch_chances": {"great": 1}}), "can have best, good"),
    ] {
        let errors = build(edit).unwrap_err();
        assert!(errors[0].contains(expected), "{errors:?}");
    }
}
