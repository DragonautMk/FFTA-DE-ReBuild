# Workflow and disk-space improvement TODO

Open checklist from the 3 December 2026 review. Sizes come from
`du`/`docker system df` on that date; the internal NVMe had **8.8 GiB free
(99 % used)**. `target/` and `out/` were not scanned (external HDD).
Every deletion below needs the owner's explicit approval first: tick an item
only after the space is released and recorded in
[STORAGE_CHECKLIST.md](STORAGE_CHECKLIST.md).

## 1. Disk space: immediate, low-risk wins (internal disk)

Docker's data root is `/var/lib/docker` on the internal disk, so stale images
free internal space directly.

- [ ] **Stale FFTA toolchain images (~25 GiB nominal, layers partly shared).**
      Current recipe digests: windows `5e4b3e90ea629092a696`,
      linux `4d03ce78575926c3227a`, android `6fe5d74d46ac4c7566a6`. Remove the
      superseded tags (none are referenced by scripts or docs):
      - `ffta-toolchain-android:54ee8442433540f9276d` (6.32 GB)
      - `ffta-toolchain-android:bf0e46ce85513d788d6c` (6.17 GB)
      - `ffta-toolchain-android:ccafa792ba345e71fea9` (5.95 GB)
      - `ffta-toolchain-windows:098a273b60f5afd7903c` (3.75 GB)
      - `ffta-toolchain-linux:31a0fe31cc8f7f57fab9` (1.49 GB)
- [ ] **`ffta-rom-coverage:release12-b0a01g7y` (1.62 GB)**: one-off release 1.2
      tag; `ffta-rom-coverage:local` is the documented one. Remove after
      confirming no release work is pending.
- [ ] **Exited `ffta-cold-storage:local` container** (exit 255, 11 days old).
- [ ] **Dangling Docker images**: 1 dangling image. FFTA-only Docker builder
      cache: prune with a filter, never a global `docker system prune`. The
      113 dangling volumes (15 GB) are anonymous or named after other
      projects: none is named `ffta`, so they are not this project's call.
- [ ] **`AndroidPort/target/debug` (3.2 GiB)**: an ordinary rebuildable Cargo
      cache. Remove it when no Android work is active.
- [ ] **Superseded stage datasets (~2.8 GiB)**. Per the "one current dataset
      per ROM/profile" rule, keep `stage/e670-validation` (current e387) and
      `stage/e669-validation` (e386, the named E670 predecessor). These units
      hold only older EUR datasets and drivers:
      `e657` (548 M), `e659` (548 M), `e665` (1.1 G), `e667` (625 M).
      First copy each `validate.py`/`build*.py` and `result.json` into a small
      evidence folder (or confirm the receipt is in the change record), and
      update the `e667` reference in `AGENT_QUICKSTART.md`.
- [ ] **Failed unit `e670-e387-stage-dsqdk66h` (537 M)**: closed failure (wrong
      neighbour byte). Diagnostics must stay restorable: pack it with
      `scripts/cold_storage.py` instead of deleting it. The failed Wine unit
      `e670-tiered-draw-rows-wine-d9f2i5ge` stays as is (small).
- [ ] **Small legacy stage units (~0.6 GiB)**: 13 `stage/ffta-*-real-*`
      dirs (20–64 M), `e616`, `e625`, `e661`, `e663`, `registry-computed`
      and `registry-validation`. Check each against
      `TASK_COMPLETED_ARCHIVE.md`, then pack or retire them.
- [ ] Outside the project (owner decision only): `~/.codex` 6.5 G,
      `~/.cache` 5.7 G, other projects' Docker volumes (~15 G).

## 2. Disk space: structural fixes (stop regrowth)

- [ ] **Dedupe datasets between revisions.** Each new revision republishes
      the full ~540 MB EUR dataset, though 183 of 185 files equal the
      predecessor byte for byte. Hard-link or reflink unchanged resource
      files from the predecessor generation in `prepare` (or in the stage
      driver), verifying hashes before linking. Expected cost per unit then
      drops from ~540 MB to the size of the new resource.
- [ ] **Toolchain image pruning helper.** Add `scripts/docker_toolchain_prune`:
      compute the current digest of each recipe (same awk/sha256 logic as
      `scripts/linux/docker_toolchain.sh` and
      `AndroidPort/scripts/build_android_docker.py`) and list or remove other
      `ffta-toolchain-*` tags. Dry-run by default.
- [ ] **Stage retention rule.** When a new EUR revision passes, the driver
      prints which older `stage/eNNN-validation` datasets are now superseded
      (all except the current one and its named predecessor). Document the
      rule in `LOCAL_ARTIFACTS.md`.
- [ ] **Canonical Windows Cargo cache.** `stage/e614-validation/cargo-target`
      (1.3 G) is the shared canonical cache: keep it. The other units keep
      only `bin/*.exe` and drop `cargo-target` after the build. Assert this
      in the build driver template, not by hand.

## 3. Workflow: less copy-paste, fewer manual steps

- [ ] **Shared stage-validation library.** Each `stage/eNNN-validation/validate.py`
      repeats about 200 lines: ROM hash, `win()` paths, the Wine runner, CLI
      prepare/verify/reuse, predecessor diff, two `run_unit` levels and
      receipts. Move these into `scripts/stage_validation.py` so that a new
      unit only declares its resource ID, file, format, source spans, test
      name, env vars and expected result keys. Keep `stage/` drivers thin and
      uncommitted.
- [ ] **One build helper for Windows executables.** Wrap the offline Docker
      build (toolchain image, own `cargo-target`, copy `recomp.exe` and
      `recomp-tests.exe` plus sha256 into `bin/`, delete the cache) in one
      script instead of per-unit `build.py` copies.
- [ ] **ALSA pkg-config stub for `cargo check -p recomp`.** Commit a tiny stub
      `.pc` under `scripts/linux/` and document `PKG_CONFIG_PATH`, so a host
      `cargo check` works without recreating the stub.
- [ ] **Parallel-safe gba-core tests.** The library tests need
      `--test-threads=1` (~7 min). Find the shared global state that forces
      this (the guest-read counters or similar), make it per-machine, and get
      the suite to a parallel run.
- [ ] **New-resource scaffold.** Adding a fixed packed source still touches
      about 7 places: a spec module, a registry entry, an ID constant, the
      revision bump plus the selectable list, the extractor description and
      test registration. Add a generator script, or a single-file
      checklist in `docs/rom_data_runtime.md`, that names them in order.
- [ ] **Handoff updates.** `task_handoff.py update` needs both preimage hashes
      and a ≤20 KiB result. Add a `--print-hashes` helper and a size preview
      so that an update doesn't need several attempts.

## 4. Project

- [ ] Close the E670 follow-ups already tracked in
      `ROM_DATA_VALIDATION_RECOVERY_TODO.md` (ordinary gameplay, Linux, USA).
      They are listed there and not repeated here.
- [ ] Once the dedupe in §2 lands, re-measure a new revision unit's peak
      disk use and lower the default `--reserve-gib` guidance accordingly.
