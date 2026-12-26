# Agent quickstart: operate the project without wasting hours

This page covers how to do common tasks quickly and safely on the development
workstation. The process rules are in `AGENTS.md` and the skills; this page
doesn't repeat them. Its facts come from real sessions, including the drivers
that produced the accepted E6xx results. Update a line when it stops being true.

## What the project is

- A static recompiler for GBA games. ARM/Thumb is translated to C, compiled
  (with `cc` on Linux and TinyCC on Windows) and run with an interpreter
  fallback ([architecture](../architecture.md)).
- Game-specific work targets FFTA. The ROM-data effort extracts ROM tables into
  a versioned **dataset**, which the runtime reads instead of the original ROM.
  See [rom_data.md](../rom_data.md) and [rom_data_runtime.md](../rom_data_runtime.md).
  - Managed layout: `<root>/<rom-sha256>/v1/e<extractor>-d<decoder>/`, holding
    `current`, `prepare.lock` and immutable `generation-*` directories.
  - Runtime use is opt-in: `play --rom-data`.
- ROMs are in `rom/` and are never committed. The main target is the EUR ROM
  (`1194 - … (E)(Surplus).gba`); there is also a USA ROM.

| Crate | Role |
|---|---|
| `gba-core` | Machine, PPU/APU, save states. `src/rom_data.rs` (about 6.6k lines) plus 200+ modules handle extraction; `rom_data/runtime*` is the guest-read overlay |
| `recomp` | CLI binary (`play`, `rom-data`, debug tools). `src/rom_data.rs` handles dataset I/O; `src/rom_data/*_tests.rs` are the ROM-gated reader tests run under Wine. Links `cpal`, so it needs ALSA on Linux |
| `recomp-core`, `armv4t`, `gamedb` | Translator, ISA decoder, function-boundary DB |
| `screen`, `menu`, `input-config`, `launcher`, `pack` | Presentation, menu, settings, GUI frontend, packer |

`AndroidPort/` is a separate tree.

## Where things live on this workstation

| Path | Disk | Use |
|---|---|---|
| repo, `rom/`, **`stage/`** | internal NVMe (≈98% full) | Source, ROMs and **all validation work** |
| `target/`, `out/` | ext4 images on an **external USB 5400 rpm HDD, NTFS through the kernel ntfs3 driver** (since 2026-12-03) | Checkout build outputs, MinGW toolchain, historical units, cold storage. **Slow; avoid heavy work there** |
| Docker images and cache | internal | Pinned toolchains `ffta-toolchain-{windows,linux,android}:<hash>` |
| `/tmp` | RAM tmpfs, about 14 GB | Short-lived scratch, such as a private `CARGO_TARGET_DIR` for Linux tests |

The external volume stalls in two ways:
- Heavy writes, such as dataset extraction or a release build. Under the
  former ntfs-3g driver they fell to ~130 KB/s with one core at 100%; with
  ntfs3 a fsynced 512 MiB write into `target/` measured 30 MB/s. udisks picks
  the driver from `/etc/udisks2/mount_options.conf`
  (`ntfs_drivers=ntfs3,ntfs`; it falls back to ntfs-3g if ntfs3 refuses a
  volume marked dirty; the old file is `mount_options.conf.ntfs-3g`).
- Recursive reads: they saturate the disk itself.

Once it stalls, even `ls` or `stat` under `target/` blocks for minutes, and
processes in state `D` can't be killed until their pending I/O completes.

**Host `cargo` never builds into `target/` on this workstation.** An untracked
`.cargo/config.toml` (excluded in `.git/info/exclude`) sets
`build.target-dir = "stage/cargo-host"` on the internal disk. A plain
`cargo check`/`cargo test` then takes seconds to minutes; the same command in
`target/` stalled for over 30 minutes (3 Dec 2026). If the file is missing,
recreate it or pass `CARGO_TARGET_DIR=$PWD/stage/cargo-host`. Docker builds
don't copy `.cargo/`, so they're unaffected. Packaging defaults that read
`target/release` must be given the stage path explicitly.

For multiple filters on the same `recomp` test binary, a second `cargo test`
can rebuild it; its build script watches the crates directory. Build once,
record the executable path emitted by Cargo and run that exact executable with
each remaining filter. Do not select an older binary without checking its build
and source provenance.

- **Never** run `grep -r`, `rg`, `find`, `du` or `ls -R` under `target/` or
  `out/`. `target/validation/units/` has about 4,650 unit folders.
  - Open things by exact path.
  - Current units and datasets are in `stage/` anyway.
- Don't extract datasets or run release builds in the main `target/`; a
  release build there took 10–40 minutes. Do as the E6xx drivers do: keep
  every unit, dataset and `CARGO_TARGET_DIR` under `stage/<task>/`.
- Before a long job, check `cat /proc/pressure/io` (`some avg10` should be low)
  and make sure none of your own background searches are still running.

## How the accepted E6xx validations ran

Each task has `stage/eNNN-validation/` with small Python drivers:
`build.py`/`build-container.py`, `proof.py`, `validate.py`.

- The drivers call `validation_unit.run_unit(Namespace(...), root=<stage dir>)`.
  Units and their Wine prefix then live under `<stage dir>/target/validation/`,
  not in the main `target/`.
- The same root is available from the CLI as `validation_unit.py --root DIR`.
- Drivers reuse helpers from earlier ones via `runpy.run_path`, for example
  `binaries`, `cli`, `wine`, `win` and `inventory` from
  `stage/e633-validation/validate.py`. They pin inputs by SHA-256.
- **Windows build:** for a tracked publish spec, use
  `python3 scripts/stage_specs/e684.py build` with the selected spec filename.
  The runner hashes the toolchain part of `Dockerfile.windows`, looks up
  `ffta-toolchain-windows:<recipe hash>` locally and pins the same image ID
  for the CLI and the audit executable. The build receipt records that ID.
  If the tag is missing, prepare the matching image with the project builder.
  An older receipt can refer to an image retired after a recipe change.
  For a manual build the equivalent offline command is
  ```sh
  docker run --rm --network none --user $(id -u):$(id -g) \
    --mount type=bind,src=$PWD,dst=$PWD \
    --mount type=bind,src=$HOME/.cargo/registry,dst=$D/cargo-home/registry,readonly \
    --workdir $PWD --env CARGO_HOME=$D/cargo-home \
    --env CARGO_TARGET_DIR=$D/cargo-target --env CARGO_BUILD_BUILD_DIR=$D/cargo-target \
    --env CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=/usr/bin/x86_64-w64-mingw32-gcc \
    --env CC_x86_64_pc_windows_gnu=/usr/bin/x86_64-w64-mingw32-gcc \
    --env AR_x86_64_pc_windows_gnu=/usr/bin/x86_64-w64-mingw32-ar \
    ffta-toolchain-windows:<tag> cargo build --offline --locked --release \
    --target x86_64-pc-windows-gnu -p recomp --bin recomp
  ```
  - `$D` is your `stage/<task>` directory; create `$D/cargo-home/registry`
    first. Find the tag with `docker image ls`.
  - Wine reader tests need the test exe:
    `cargo test … --features rom-data-read-audit --no-run`.
  - A full build of `recomp` this way takes about 2 minutes on the internal
    disk. The same build in the external `target/` took 10–40 minutes.
    Run it in the background anyway.
- **Selecting Windows outputs.** Use the executable path and SHA-256 from the
  selected unit's build receipt. E614's shared output directory also holds
  historical binaries. For a new build in an existing task directory, the
  [stage build helper](../../scripts/build_windows_stage.py) records both
  executables in `<stage>/bin/build.json`.
  - A compiled binary alone does not establish a successful build. Check the
    terminal receipt and its `inputs_sha256`. Cargo watches `crates/` and
    `crates/input-config/languages/` as directories. Their files contribute
    to the digest, including new non-ignored files present before the build.
    If a source changes during compilation, resolve the change before rebuilding.
  - Don't overwrite another agent's canonical binary while its work may use it.
  - Use your own `stage/<task>/cargo-target`. Copying another cache didn't
    avoid a full rebuild in practice. Afterwards keep only the executable you
    validated, and delete the cache, because the internal disk is nearly full.
  - Don't assume `target/x86_64-pc-windows-gnu/release/recomp.exe` is current.
    Use an exe whose build receipt or hash you know.
- **Wine:** use the runner with `--wine-host` and a stage `--root`.
  - The current internal Wine root is `stage/e614-validation/wine`. It holds
    the prefix and the units from E614 onward, and is reused through its lease.
  - Pass `--wineserver /usr/lib/x86_64-linux-gnu/wine/wineserver`, because
    it isn't on `PATH`.
  - Use absolute exe paths. A relative path fails with `c0000135`.
  - Set `WINEDLLOVERRIDES='winemenubuilder.exe=d;winebth.sys=d'`, or the D-Bus
    overlay wrapper (see `ROM_DATA_VALIDATION.md`).
- **Reference dataset.** Follow the last verified revision in the
  [handoff](TASK_HANDOFF.md) to its feature document and passing receipt.
  For a stage receipt, resolve its `dataset` path under that unit's `work/`.
  A successful reader retry can reference a dataset retained by an earlier
  unit. Follow the path recorded by that retry. In both cases check the
  manifest SHA-256 against the passing receipt before reuse.
  [E684](../../scripts/stage_specs/e684.py) appends a resource using a
  pinned proof. [E680](../../scripts/stage_specs/e680.py) extends an existing
  resource. Pass the successful build unit directory to the spec to run
  the CLI lifecycle, predecessor comparison and selected reader under Wine.
  Only the current dataset, named keeps and datasets the handoff cites stay
  hot; older ones are packed into the stage's cold storage, and
  `retired-dataset.json` gives the restore command.
- **Disk inventory:** `python3 scripts/disk_report.py [--home] [--docker]`
  (read-only, ~3 s, skips `target/`, `out/` and the `dist/` links).
- **Packaging defaults:** `package_ffta_portable.py` and
  `export_debug_assets.py` take executables from Cargo's target dir
  (`stage/cargo-host` here), not `target/`.
- **CLI lifecycle check:** `scripts/rom_data_cli_wine_check.py --exe EXE --rom ROM --reference DIR`.
  It runs extract → verify → prepare (create) → no-write reuse, then compares
  bytes with the reference. It takes about 1 minute on the internal root, while
  on the external `target/` the same run stalled for 48 minutes.

## Other commands that work

- **Light tests:**
  `cargo test --locked -p armv4t -p recomp-core -p input-config -p gamedb -p screen -p gba-pack -p menu`
- **gba-core tests:** `cargo test --locked -p gba-core --lib` (parallel). This
  takes 4–5 minutes; 248 pass. A test-only lock (`mem::hold_display_globals`)
  serializes the tests that touch the shared display settings.
  `--test-threads=1` is no longer needed.
- **Type-check `recomp` without ALSA headers:** `sudo` needs a password, so use
  the committed check-only pkg-config stub (absolute path; it cannot link).
  ```sh
  PKG_CONFIG_PATH=$PWD/scripts/linux/pkgconfig-stub cargo check --locked -p recomp --tests
  ```
- **Refactor equivalence without Wine:**
  1. Write a temporary test in `crates/gba-core/tests/` that dumps the `Debug`
     text of the manifests for each selectable revision.
  2. Run it at the base commit and with your change.
  3. `cmp` the dumps. This is fast and needs no Wine. Don't commit the test.
- **Project memory:** `python3 scripts/project_memory.py render` / `check`,
  `python3 scripts/task_handoff.py check`. The handoff limit is 20 KiB; keep
  updates terse.

## Leases after a failure

1. Open the failed unit's `unit-result.json` and `command.log`. For nested
   drivers, follow the Wine unit path in the outer log. Keep the failed
   unit's `work/`, which can contain a verified dataset as well as diagnostics.
2. If the Wine receipt records `wine_server_drained: true` and
   `leases_retained: false`, the runner released that attempt's lease.
   Diagnose the failed phase. A later owner can already be using the prefix.
   If only the reader test needs a correction and `work/cli-result.json`
   confirms creation, verification and reuse, use `SPEC build --test-only`
   then `SPEC retry WINE_UNIT TEST_BUILD_UNIT`. Supply the nested Wine unit.
   The runner checks the retained dataset against the proof and predecessor
   before acquiring a new lease. A change to extraction requires a new CLI run.
   When a CLI lifecycle passed but an additional reader proof is needed,
   [E690's confirmation driver](../../scripts/stage_specs/e690_confirm.py)
   shows how to reuse the dataset with a test-only build. It checks both build
   receipts and requires that only the named test inputs changed.
3. If the receipt reports a retained lease, compare its `wine_lease` with
   `<wine_prefix>/.debug-artifacts-lease/owner.json`. Manual recovery of your
   own lease requires a matching owner and host-visible confirmation that the
   runner and Wine processes for that prefix have finished. If ownership or
   process visibility is unclear, leave the lease in place. A sandbox preflight
   failure can also occur before Wine acquires a lease.

The [validation lifecycle](LOCAL_ARTIFACTS.md#default-lifecycle-for-new-validation)
describes the preflight, server drain and retention rules. See the
[E680 reader retry](../rom_data_audio.md#e680-european-conditional-note-runtime)
for an example of reusing the dataset after a failed test.

## Reading the documentation cheaply

These docs are too large to read whole:

| Doc | Size |
|---|---|
| `docs/rom_data_runtime.md` | about 10k lines |
| `TASK_COMPLETED_ARCHIVE.md` | 3 MB |
| `ROM_DATA_INVENTORY.md` | 350 KB |
| `ROM_DATA_TODO_COMPLETED.md` | 470 KB |
| `PROJECT_STATE_ROM_DATA_HISTORY.md` | 300 KB |

Locate a section with `grep -n '^## ' FILE` and read only that range. Start from
`TASK_HANDOFF.md`, whose final handover is at the end.
