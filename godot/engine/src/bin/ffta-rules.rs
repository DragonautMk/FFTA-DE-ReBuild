//! `ffta-rules ASSETS < CASES`: one JSON array a line for each case. Used by `tools/compare_rules.py` against the
//! original game. A case is `{"attacker": HEX, "target": HEX, "reactions": [A, T], "supports": [A, T], "weapon": N,
//! "seed": N}` with the records of two units.

use ffta_engine::rules::{self, Blow, ClanBonus, Random, Reaction, Support, Tables, Unit};
use serde_json::{json, Value};

fn unit(case: &Value, who: usize) -> Option<Unit> {
    let text = case[["attacker", "target"][who]].as_str()?;
    let bytes: Option<Vec<u8>> =
        (0..text.len() / 2).map(|i| u8::from_str_radix(text.get(2 * i..2 * i + 2)?, 16).ok()).collect();
    let mut unit = Unit::from_record(&bytes?)?;
    unit.reaction = Reaction::numbered(case["reactions"][who].as_u64()? as u8);
    unit.support = Support::numbered(case["supports"][who].as_u64()? as u8);
    Some(unit)
}

fn answer(case: &Value, tables: &Tables) -> Option<Value> {
    let (attacker, target) = (unit(case, 0)?, unit(case, 1)?);
    let weapon = tables.items.get(&(case["weapon"].as_u64()? as u16));
    let seed = case["seed"].as_u64()? as u32;
    let bonus = ClanBonus::default();
    let damage = |half_more, blow| {
        let mut random = Random(seed);
        let damage = rules::fight_damage(&attacker, &target, tables, weapon, &bonus, half_more, blow, &mut random);
        json!([damage, random.0])
    };
    let amount = |rule: &dyn Fn(&mut Random) -> i32| {
        let mut random = Random(seed);
        json!([rule(&mut random), random.0])
    };
    let mut weapons = attacker.weapons(tables);
    weapons.resize(2, 0);
    Some(json!([
        damage(false, Blow::Normal),
        damage(false, Blow::Critical),
        damage(false, Blow::Average),
        damage(true, Blow::Normal),
        rules::fight_chance(&attacker, &target, tables, weapon, target.ready_reaction(tables)),
        rules::fight_chance(&attacker, &target, tables, weapon, None),
        rules::critical_chance(&attacker, tables),
        attacker.effective_speed(tables),
        weapons,
        target.ready_reaction(tables).map_or(0, |r| r as u8),
        rules::experience(&attacker, &target),
        amount(&|r| rules::regen_amount(&attacker, &bonus, r)),
        amount(&|r| rules::poison_amount(&attacker, r)),
        attacker.helpless(),
        amount(&|r| r.happens((seed % 101) as i32).into()),
    ]))
}

fn run() -> Result<(), String> {
    let folder = std::env::args().nth(1).ok_or("usage: ffta-rules ASSETS < CASES")?;
    let tables = Tables::read(folder.as_ref())?;
    for line in std::io::stdin().lines() {
        let case = serde_json::from_str(&line.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        println!("{}", answer(&case, &tables).ok_or("not a case")?);
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(2);
    }
}
