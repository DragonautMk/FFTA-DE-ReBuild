//! `ffta-roster ASSETS < CASES`: creates one unit of a battle for each case and prints its values. Used by
//! `tools/compare_roster.py` against the original game. A case is `{"battle": "0058", "unit": "01", "average": N,
//! "seed": N}`.

use ffta_engine::{roster::Cast, rules::*};
use serde_json::{json, Value};

fn run() -> Result<(), String> {
    let folder = std::env::args().nth(1).ok_or("usage: ffta-roster ASSETS < CASES")?;
    let (cast, tables) = (Cast::read(folder.as_ref())?, Tables::read(folder.as_ref())?);
    for line in std::io::stdin().lines() {
        let case: Value = serde_json::from_str(&line.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let entry = case["battle"].as_str().and_then(|b| cast.battle(b)).ok_or("no such battle")?;
        let entry = entry["units"].get(case["unit"].as_str().unwrap_or_default()).ok_or("no such unit")?;
        let mut random = Random(case["seed"].as_u64().unwrap_or(0) as u32);
        let u = cast.unit(entry, case["average"].as_i64().unwrap_or(1) as i32, &tables, &mut random);
        let values = [u.hp, u.max_hp, u.mp, u.max_mp, u.attack, u.defense, u.magic_power, u.magic_resistance, u.speed];
        let flags = [u.enemy, u.leader, u.guest, u.neutral, u.undead];
        println!(
            "{}",
            json!({ "jobs": [u.base_job, u.job], "level": u.level, "values": values, "flags": flags, "items": u.items,
                "cell": u.cell, "facing": u.facing, "affinities": u.affinities.map(|a| a as u8),
                "reaction": u.reaction.map_or(0, |r| r as u8), "support": u.support.map_or(0, |s| s as u8) })
        );
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(2);
    }
}
