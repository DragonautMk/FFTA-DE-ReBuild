# Godot version (optional, early start)

A rebuild of the game in [Godot](https://godotengine.org) 4.8 with rules written in Rust. It is separate from the
normal game: nothing here is built, packaged or needed by it. **It is not playable yet.**

## What it does

- Reads the save of the normal game, USA or Europe, and converts it into its own format.
- Shows the clan: portraits, status, equipment, abilities with their AP, and items.
- Opens the battle maps of the missions with their units and, at the starting places, yours. Units can walk, with the
  range of the original game: height, water, items, leaps and units in the way.

Missing: turns, attacks, the computer's moves, laws, world map, shops, scenes, music and sound.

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
| `bridge` | What Godot calls: `FftaSaves` and `FftaField` |
| `project` | Screens, drawing and input, in GDScript |
| `tools` | `compare_range.py` compares a move range with the one in the memory of the original game |

Tests:

```sh
cargo test --manifest-path godot/Cargo.toml -p ffta-engine
```

`project/tests/walk_through.gd` goes through all the screens. It needs exported assets in `FFTA_ASSETS` and a save in
`FFTA_TEST_SAVE`:

```sh
bash godot/run.sh -- --headless -s res://tests/walk_through.gd
```

Only Linux is tested. The extension is not built for Windows yet. No data of the game is in this folder.
