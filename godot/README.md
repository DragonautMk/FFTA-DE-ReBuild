# Godot version (optional, early start)

A rebuild of the game in [Godot](https://godotengine.org) 4.8 with rules written in Rust. It is separate from the
normal game: nothing here is built, packaged or needed by it. **It is not a whole game yet.**

## What it does

- Reads the save of the normal game, USA or Europe, and converts it into its own format.
- Shows the clan: portraits, status, equipment, abilities with their AP, and items.
- Places and moves the units as the original does, picture by picture: steps, jumps, flights, pushes and shadows.
- Plays the battle of any mission with units of the save: choose who takes part, then move, Fight, use
  abilities and wait until one side wins. Units, turn order, ranges, chances, damage, reactions, statuses and experience follow the
  [rules of the original](../docs/battle_rules.md), which were compared with it on thousands of random cases.

The computer plays the enemies, the guests and whoever is confused, charmed or berserk, with the
[decisions of the original](../docs/battle_rules.md#what-the-computer-does). The [mistakes of the original](../docs/original_bugs.md) are repeated on purpose.
A battle changes nothing in the save.

During a battle, **Save battle** writes a separate checkpoint after the current
animation finishes. **Load battle** restores it after starting the same mission.
The checkpoint preserves the units, clan bonus, random generator, active unit
and completed actions. It checks a SHA-256 fingerprint of the encounter and
the nine data files used by the battle engine. The previous checkpoint is
kept as a `.bak` file. A checkpoint cannot be taken during an animation.

An isolated headless test restores a synthetic battle in a fresh process after
a movement. Its next turn and random state match an uninterrupted run. Recovery
after interrupted writes, real gameplay and cross-platform compatibility have
not yet been verified.

An ability shows its name and what it did, without its animation. Abilities that throw or draw an item, capture, change a unit into a
monster, steal abilities or touch the laws cannot be chosen yet.

Missing: items and combos, laws and the judge's moves, world map, shops, scenes,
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

If you open the project directly in the Godot editor, close the editor and rebuild the extension after updating or
switching branches, then reopen it:

```sh
bash godot/run.sh --build
```

A running game keeps its previously loaded extension until it is restarted. The game reports an outdated extension
when it detects an incompatible battle interface.

Choose **Import a cartridge save…** and your `.sav`. The file is only read, never changed.

## Keyboard and gamepad

Use the arrow keys or a gamepad's D-pad or left stick to move between menu choices and, after selecting a battle
command, move the map cursor along the isometric grid. Enter or Space and the gamepad's bottom face button (A) confirm;
Escape and the right face button (B) cancel the current choice one step at a time. Hold a direction to repeat it.
After an attack or ability preview, confirming opens **Do it / Cancel**; confirming **Do it** performs the action.
The unit selection screen keeps focus on the chosen unit.

After moving, use Escape, B or right click from the command menu to return the unit immediately to its previous cell
and facing and choose a destination again. An action performed before moving stays in effect. Once the unit performs
an action after moving, the movement is committed. When both movement and action are done, choose a facing; cancelling
that choice undoes the move if it was the last operation. New battle checkpoints preserve an available undo; older
checkpoints still load without it. These transitions follow the
[observed EUR behavior](../docs/battle_rules.md#cancelling-movement-and-actions-eur-observation), with visual and
timing differences remaining.

The mouse still works: drag the map to pan and use the wheel to zoom. Manual camera controls on the keyboard or
gamepad and configurable bindings are not implemented yet. The operating system's file chooser handles its own input.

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

## Developing original behavior

Changes that reproduce FFTA's rules or game flow use the
[original-code-first workflow](../docs/development/ORIGINAL_CODE_WORKFLOW.md): verify the selected original routines,
port them and compare with the original. Existing observational checks remain limited to their recorded scopes.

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

The synthetic battle checkpoint test uses Godot from `stage/godot`, generates
its own data and saves inside a validation unit, and starts two headless
processes:

```sh
mkdir -p stage/godot-validation
python3 scripts/validation_unit.py --root stage/godot-validation \
  --name godot-checkpoint-fresh --protect godot/tools/test_battle_checkpoint.py \
  --result result.json --reserve-gib 1 --evidence driver.py -- \
  python3 "$PWD/godot/tools/test_battle_checkpoint.py" "$PWD"
```

Add `--env FFTA_TEST_CONTROLS=1` before `--` to test keyboard and gamepad events, or
`--env FFTA_TEST_CANCEL=1` to test movement cancellation with the same synthetic battle. These simulated events do not
establish compatibility with a physical controller.

The original movement check needs the EUR ROM and the matching private battle state. It runs both on-screen movement
directions and both action orders through `ffta_call` without changing the inputs. The action checks rearrange one
enemy in the emulator's temporary memory:

```sh
python3 godot/tools/verify_original_cancel.py FFTA_CALL EUR_ROM MATCHING_BATTLE_STATE
```

This checks one identified snapshot only; other battles and regions remain unverified.

The comparisons of units, turns and fights run the original code of a ROM and a saved battle through an example of the
main workspace, then the same cases in `ffta-engine`:

```sh
cargo build --release -p gba-core --example ffta_call
python3 godot/tools/compare_fight.py target/release/examples/ffta_call stage/godot/target/release/ffta-fight \
  EXPORTED-ASSETS ROM STATE 2000
```

`compare_ability.py` does the same with abilities, and `compare_walk.py` with the pictures of moves: places, directions and steps.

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
