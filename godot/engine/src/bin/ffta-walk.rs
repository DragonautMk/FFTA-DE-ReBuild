//! `ffta-walk ASSETS MAP`: reads a way on each line and writes every picture of the move. Used by
//! `tools/compare_walk.py` against the original game.
//!
//! With `"push": true` the way has two stops and is a push, `"hurt"` says whether the fall hurts.
//! A line is `{"mode", "class", "jump", "facing", "step", "character", "way": [[[x, y], height], ...], "others": [[x, y, blocks], ...]}`.

use ffta_engine::field::{Field, Mover};
use ffta_engine::rules::Tables;
use ffta_engine::walk::{push, walk, walking_action, Stop, Walker};
use serde_json::Value;
use std::io::BufRead;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [assets, map] = &args[..] else { return Err("usage: ffta-walk ASSETS MAP < cases".into()) };
    let maps: Value = serde_json::from_slice(&std::fs::read(format!("{assets}/data/maps.json"))?)?;
    let field = Field::from_json(&maps["maps"][map].to_string())?;
    let tables = Tables::read(assets.as_ref())?;
    for line in std::io::stdin().lock().lines() {
        let case: Value = serde_json::from_str(&line?)?;
        let way: Vec<Stop> = serde_json::from_value(case["way"].clone())?;
        let others: Vec<(i32, i32, bool)> = serde_json::from_value(case["others"].clone())?;
        let text = |name: &str| case[name].as_str().unwrap_or_default().to_string();
        let number = |name: &str| case[name].as_i64().unwrap_or(0) as i32;
        let mover = Mover { moves: 0, jump: number("jump"), mode: text("mode"), class: text("class") };
        if case["push"] == true {
            let floats = (mover.mode == "fly" || mover.class == "hover").then_some(&mover);
            let poses = push([way[0], way[1]], number("facing") as u8, floats, case["hurt"] == true);
            println!("{}", serde_json::to_string(&poses)?);
            continue;
        }
        let walker = Walker {
            field: &field,
            mover: &mover,
            facing: number("facing") as u8,
            step: number("step") as u8,
            walking: walking_action(number("character") as u64),
            blocked: &|cell| others.iter().find(|o| (o.0, o.1) == cell).map(|o| o.2),
            teleport: tables.teleport.as_ref(),
        };
        println!("{}", serde_json::to_string(&walk(&walker, &way))?);
    }
    Ok(())
}
