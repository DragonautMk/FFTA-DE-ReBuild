# Godot version (optional, early start)

A rebuild of the game in [Godot](https://godotengine.org) 4.8 with rules written in Rust. It is separate from the
normal game: nothing here is built, packaged or needed by it. **It is not a whole game yet.**

## What it does

- Reads the save of the normal game, USA or Europe, and converts it into its own format.
- Shows the clan: portraits, status, equipment, abilities with their AP, and items.
- Places and moves the units as the original does, picture by picture: steps, jumps, flights, pushes and shadows.
- Plays the battle of any mission with units of the save: choose who takes part, then move, Fight and wait until one
  side wins. Units, turn order, ranges, chances, damage, reactions, statuses and experience follow the
  [rules of the original](../docs/battle_rules.md), which were compared with it on thousands of random cases.

**The computer does not play yet: you also move the enemies.** A battle changes nothing in the save.

Missing: abilities, items and combos, the computer's decisions, laws and the judge's moves, world map, shops, scenes,
music and sound.

The shadows, the ring and the gem of the active unit need assets exported since 2026-12-18. The light of a
teleport needs `data/visual_effects.json`; without it the unit just appears there.

## Start it

You need Linux x86-64, Rust, `curl` and `unzip`, and the assets exported from your ROM
([how to export them](../docs/asset_pack.md)).

```sh
bash godot/run.sh --assets /path/to/exported/assets
```

The first start downloads Godot (checked against a fixed SHA-256) and builds the extension. Everything goes under
`stage/godot`. You can also choose the folder of the assets in the window; it is remembered.

Choose **Import a cartridge save…** and your `.sav`. The file is only read, never changed.

## Its saves

The converted save is a JSON file that you can read and edit: names next to the numbers, a list of units with their
equipment and abilities, items, missions and calendar. `schema` is `ffta-godot-save-1`. `original` holds the whole
content of the cartridge save, so what is not understood yet is not lost. Writing a save keeps the previous one as
`.bak`. It cannot be converted back to a `.sav` yet.

Without the window:

```sh
cargo run --manifest-path godot/Cargo.toml -p ffta-engine --bin ffta-save -- FILE.sav [EXPORTED-ASSETS [OUTPUT-FOLDER]]
```

The [cartridge format](../docs/cartridge_save.md) is documented apart.

## Where things are

| Folder | Content |
|---|---|
| `engine` | Saves and rules in Rust. It does not know Godot and can be tested without it |
| `bridge` | What Godot calls: `FftaSaves` and `FftaBattle` |
| `project` | Screens, drawing and input, in GDScript |
| `tools` | Comparisons with the original game. Each `compare_*.py` says what it needs |

Tests:

```sh
cargo test --manifest-path godot/Cargo.toml -p ffta-engine
```

The comparisons of units, turns and fights run the original code of a ROM and a saved battle through an example of the
main workspace, then the same cases in `ffta-engine`:

```sh
cargo build --release -p gba-core --example ffta_call
python3 godot/tools/compare_fight.py target/release/examples/ffta_call stage/godot/target/release/ffta-fight \
  EXPORTED-ASSETS ROM STATE 2000
```

`compare_walk.py` does the same with the pictures of moves: places, directions and steps.

```sh
python3 godot/tools/compare_walk.py stage/cargo-host/release/examples/ffta_call stage/godot/target/release/ffta-walk \
  ASSETS ROM STATE 300
```

`project/tests/walk_through.gd` goes through all the screens. It also plays a battle to its end. It needs exported assets in `FFTA_ASSETS` and a save in
`FFTA_TEST_SAVE`:

```sh
bash godot/run.sh -- --headless -s res://tests/walk_through.gd
```

Only Linux is tested. The extension is not built for Windows yet. No data of the game is in this folder.
