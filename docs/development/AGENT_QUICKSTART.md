# Agent quickstart: operate the project without wasting hours

This page covers how to do common tasks quickly and safely on the development workstation.
The process rules are in `AGENTS.md` and the skills; this page doesn't repeat them.
Its facts come from real sessions. Update a line when it stops being true.

## What the project is

- A static recompiler for GBA games. ARM/Thumb is translated to C, compiled
  (with `cc` on Linux and TinyCC on Windows) and run with an interpreter
  fallback ([architecture](../architecture.md)).
- Game-specific work targets FFTA. The ROM-data effort extracts ROM tables
  into a versioned **dataset**, which the runtime reads instead of the original
  ROM ([rom_data.md](../rom_data.md), [rom_data_runtime.md](../rom_data_runtime.md)).
- ROMs are in `rom/` and are never committed:
  - `1194 - Final Fantasy Tactics Advance (E)(Surplus).gba` (EUR, the main target);
  - `Final Fantasy Tactics Advance (U)(Eurasia).gba` (USA).

## Crates to know

| Crate | Role |
|---|---|
| `gba-core` | Machine, PPU/APU, save states; `src/rom_data*` = extraction and runtime overlay of ROM data |
| `recomp` | CLI binary (`play`, `build`, `rom-data …`, debug tools); links `cpal`, so ALSA on Linux |
| `recomp-core`, `armv4t`, `gamedb` | Translator, ISA decoder, function-boundary DB |
| `screen`, `menu`, `input-config` | Presentation, in-game menu, settings |
| `launcher`, `pack`, `ffta-play` | GUI frontend, standalone packer, FFTA player |

`AndroidPort/` is a separate tree.

## Commands that work

Set `ROM="$PWD/rom/1194 - Final Fantasy Tactics Advance (E)(Surplus).gba"`.

- **Light tests, no ALSA needed:**
  `cargo test --locked -p armv4t -p recomp-core -p input-config -p gamedb -p screen -p gba-pack -p menu`
- **gba-core unit tests:** `cargo test --locked -p gba-core --lib`.
  About 12–16 PPU tests fail on `decomp`, and failed before the registry work
  too. Compare against `HEAD` before blaming your change.
- **Type-check `recomp` on Linux without ALSA headers:** use a check-only
  pkg-config stub. Don't install packages, because `sudo` needs a password.
  ```sh
  mkdir -p "$S/pkgconfig" && printf 'Name: alsa\nDescription: check-only stub\nVersion: 1.2.11\nLibs: -lasound\nCflags:\n' > "$S/pkgconfig/alsa.pc"
  PKG_CONFIG_PATH="$S/pkgconfig" cargo check --locked -p recomp --tests
  ```
  This stub only works for `check`. Linking a Linux `recomp` needs the real libasound.
- **Windows executable (the main validation target), built locally.** This is
  faster than Docker. MinGW lives in `target/windows-toolchain`.
  ```sh
  TC=$PWD/target/windows-toolchain/usr/bin
  export PATH=$TC:$PATH CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$TC/x86_64-w64-mingw32-gcc \
    CC_x86_64_pc_windows_gnu=$TC/x86_64-w64-mingw32-gcc AR_x86_64_pc_windows_gnu=$TC/x86_64-w64-mingw32-ar
  cargo build --locked --release --target x86_64-pc-windows-gnu -p recomp
  ```
  The output is `target/x86_64-pc-windows-gnu/release/recomp.exe`.
  - The release profile uses fat LTO. Even a small change costs about 10
    minutes at link time, so run it in the background.
  - To compare two revisions, copy the exe aside, for example to
    `target/registry-check/recomp-old.exe`. A `git worktree` build of an old
    revision costs a second full build.
- **Run under Wine (this is "Windows validation").** Always go through the
  runner so the shared prefix is leased:
  ```sh
  python3 scripts/validation_unit.py --name NAME --wine-host \
    --wineserver /usr/lib/x86_64-linux-gnu/wine/wineserver \
    --result result.json --protect "$ROM" --protect /ABS/recomp.exe --reserve-gib 2 --timeout 3600 \
    -- python3 $PWD/scripts/<driver>.py --exe /ABS/recomp.exe --rom "$ROM"
  ```
  - `wineserver` is not on `PATH`, so `--wineserver` is required.
  - Pass **absolute paths** for executables. A relative exe path fails with
    `c0000135`.
  - The driver writes `$FFTA_VALIDATION_WORK/result.json` with `"status": "PASS"`.
  - `scripts/rom_data_cli_wine_check.py` is a ready driver for the
    extract → verify → compare with a reference exe → prepare twice lifecycle.
- **Dataset CLI:**
  - `recomp rom-data extract|verify ROM DIR`
  - `recomp rom-data prepare ROM [DIR]`: managed dataset; the second run must say `reused`.
- **Project memory:**
  - `python3 scripts/project_memory.py render` / `check`
  - `python3 scripts/task_handoff.py check`

## Proving a refactor didn't change the output

To show a refactor of `rom_data` leaves the dataset unchanged:

1. Dump the `Debug` text of the extracted manifests from a temporary test in
   `crates/gba-core/tests/`. Point it at the ROM through an env var and run it
   with `CARGO_TARGET_DIR` set to a private directory.
2. Do this at the base commit and with your change.
3. `cmp` the two dumps.

This takes seconds to minutes and needs no Wine. Run the Wine CLI check once at
the end. Don't commit the temporary test.

## Workstation storage: the biggest time sink

- The internal disk is almost full (≈98%). `target/` and `out/` are ext4 images
  mounted through loop devices.
- Those images sit on an **external USB 5400 rpm HDD whose partition is NTFS
  (ntfs-3g FUSE)**.
- Sequential work on it is fine: Cargo, a Wine run, one dataset extraction.
- Random or recursive reads over it are catastrophic.
  - `target/validation/units/` alone has about 4,650 unit folders.
  - One `grep -r` over that folder read about 60 GB in 2.5 hours. It held I/O
    pressure at 90% and made a Wine extraction time out.
- Rules:
  - Never run `grep -r`, `rg`, `find`, `du` or `ls -R` across `target/`
    (or `out/`). Address units by exact name, read the report JSON, or use
    `python3 scripts/cold_storage.py list`.
  - Before a long job, check `cat /proc/pressure/io`. If `some avg10` is above
    about 50, find the reader first:
    ```sh
    for p in /proc/[0-9]*; do awk '/^read_bytes/{print $2}' $p/io; done
    ```
    Also check for background tasks you left running.
  - A job in state `D` with near-zero CPU time is waiting on the disk. It isn't
    computing, so a longer timeout won't help.
- `/tmp` is a RAM-backed tmpfs of about 14 GB. It's good for small, short-lived
  scratch work such as test dumps or a private `CARGO_TARGET_DIR` for gba-core.
  It isn't for anything that must survive a reboot.

## Wine leases after a failure

- A failed or timed-out unit keeps its lease on purpose:
  `target/validation/wine-prefix/.debug-artifacts-lease/owner.json`, with a token
  and a PID. The next run waits on it.
- If the token matches **your own** unit's `unit-result.json`, the PID is dead
  and no Wine process is left, remove that lease directory and the unit's partial `work/`.
- Never remove a lease you don't own. Never run `wineserver -k` or
  `pkill -f` on the shared prefix without asking. `pkill -f PATTERN` can also
  kill your own shell.

## Reading the documentation cheaply

Several docs are far too large to read whole:

| Doc | Size |
|---|---|
| `docs/rom_data_runtime.md` | about 10k lines |
| `TASK_COMPLETED_ARCHIVE.md` | 3 MB |
| `ROM_DATA_INVENTORY.md` | 350 KB |
| `ROM_DATA_TODO_COMPLETED.md` | 470 KB |
| `PROJECT_STATE_ROM_DATA_HISTORY.md` | 300 KB |

Locate a section with `grep -n '^## ' FILE` and read that range only. Start
from `TASK_HANDOFF.md`, whose final handover is at the end.
