//! `ffta-fight ASSETS MAP < CASES`: carries out one Fight command or ability for each case and prints what happened. Used by
//! `tools/compare_fight.py` and `tools/compare_ability.py` against the original game. A case is `{"units": [HEX, ...], "reactions": [N, ...],
//! "supports": [N, ...], "unit": N, "to": [X, Y], "seed": N}` with the record of each unit on the map, and `"ability": N, "item": N` for an ability. Without `unit` it
//! looks for the unit that has the next turn instead, for `tools/compare_turns.py`. With `"abilities": [[N, ...], ...]`, those
//! that each unit can use, it answers what the computer would do, for `tools/compare_mind.py`.

use ffta_engine::{battle::Battle, field::Field, rules::*, stock::{Count, Stock}, turns::Done};
use serde_json::{json, Value};

fn units(case: &Value) -> Option<Vec<Unit>> {
    let number = |list: &str, i: usize| Some(case[list][i].as_u64()? as u8);
    let hex = |text: &str| -> Option<Vec<u8>> {
        (0..text.len() / 2).map(|i| u8::from_str_radix(text.get(2 * i..2 * i + 2)?, 16).ok()).collect()
    };
    let units = case["units"].as_array()?.iter().enumerate().map(|(i, record)| {
        let mut unit = Unit::from_record(&hex(record.as_str()?)?)?;
        unit.reaction = Reaction::numbered(number("reactions", i)?);
        unit.support = Support::numbered(number("supports", i)?);
        unit.unhurt = case["unhurt"].as_u64() == Some(i as u64);
        Some(unit)
    });
    units.collect()
}

fn answer(case: &Value, battle: &mut Battle) -> Option<Value> {
    battle.units = units(case)?;
    battle.random = Random(case["seed"].as_u64()? as u32);
    if case["unit"].is_null() {
        let next = battle.advance().map(|(unit, changes)| {
            json!([unit, changes.ended.names(), changes.woke, changes.doomed, changes.rises])
        });
        let state = |u: &Unit| json!([u.charge, u.carry, u.statuses.0, u.turns]);
        return Some(json!({ "next": next, "units": battle.units.iter().map(state).collect::<Vec<_>>() }));
    }
    if case["abilities"].is_array() {
        let unit = case["unit"].as_u64()? as usize;
        let known = |i: usize| -> Option<Vec<u16>> { case["abilities"][i].as_array()?.iter().map(|id| Some(id.as_u64()? as u16)).collect() };
        for i in 0..battle.units.len() {
            battle.units[i].abilities = [known(i)?, Vec::new()];
        }
        battle.day = case["day"].as_u64().unwrap_or(1) as u8;
        battle.gil = case["gil"].as_i64().unwrap_or(0) as i32;
        let done = Done { moved: false, acted: case["acted"].as_bool().unwrap_or(false) };
        let plan = battle.think(unit, done);
        return Some(json!({ "plan": plan, "seed": battle.random.0 }));
    }
    let owned = case["stock"].as_object().into_iter().flatten();
    battle.stock = Stock(owned.filter_map(|(id, n)| {
        Some((id.parse().ok()?, Count { owned: n[0].as_u64()? as u8, worn: n[1].as_u64()? as u8 }))
    }).collect());
    let cell = (case["to"][0].as_i64()? as i32, case["to"][1].as_i64()? as i32);
    let unit = case["unit"].as_u64()? as usize;
    battle.gil = case["gil"].as_i64().unwrap_or(0) as i32;
    battle.day = case["day"].as_u64().unwrap_or(1) as u8;
    let events = match case["ability"].as_u64() {
        Some(ability) => battle.cast(unit, ability as u16, case["item"].as_u64()? as u16, cell),
        None => battle.fight(unit, cell),
    };
    let units: Vec<_> =
        battle.units.iter().map(|u| json!([u.hp, u.mp, u.cell.0, u.cell.1, u.facing, u.statuses.0, u.turns, u.jp, u.experience, u.defeated, u.parleyed, u.items, u.affinities.map(|a| a as u8), u.gone, u.charge, u.carry, u.bound_to, u.missed])).collect();
    Some(json!({ "events": events, "units": units, "gil": battle.gil, "stock": battle.stock, "seed": battle.random.0 }))
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let (Some(folder), Some(map)) = (args.next(), args.next()) else {
        return Err("usage: ffta-fight ASSETS MAP < CASES".into());
    };
    let maps = std::fs::read(format!("{folder}/data/maps.json")).map_err(|e| e.to_string())?;
    let maps: Value = serde_json::from_slice(&maps).map_err(|e| e.to_string())?;
    let field = Field::from_json(&maps["maps"][&map].to_string())?;
    let mut battle = Battle::new(field, Tables::read(folder.as_ref())?);
    for line in std::io::stdin().lines() {
        let case = serde_json::from_str(&line.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        println!("{}", answer(&case, &mut battle).ok_or("not a case")?);
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(2);
    }
}
