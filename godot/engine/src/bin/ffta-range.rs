//! `ffta-range MOVE JUMP MODE CLASS X,Y [ENEMY-X,Y ...] < map.json`: prints `x y steps` for each cell that the unit
//! can pass. Used by `tools/compare_range.py` against the original game.

use ffta_engine::field::{Cell, Field, Mover};

fn cell(text: &str) -> Option<Cell> {
    let (x, y) = text.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn run() -> Option<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let field = Field::from_json(&std::io::read_to_string(std::io::stdin()).ok()?).ok()?;
    let mover = Mover {
        moves: args.first()?.parse().ok()?,
        jump: args.get(1)?.parse().ok()?,
        mode: args.get(2)?.clone(),
        class: args.get(3)?.clone(),
    };
    let enemies = args.get(5..)?.iter().map(|a| cell(a)).collect::<Option<Vec<_>>>()?;
    let reached = field.reachable(cell(args.get(4)?)?, &mover, &enemies);
    for ((x, y), cell) in reached {
        println!("{x} {y} {}", cell.steps);
    }
    Some(())
}

fn main() {
    if run().is_none() {
        eprintln!("usage: ffta-range MOVE JUMP MODE CLASS X,Y [ENEMY-X,Y ...] < map.json");
        std::process::exit(2);
    }
}
