# Workflow and disk-space improvement TODO

Open checklist from the 3 December 2026 review. Sizes come from
`du`/`docker system df` on that date; the internal NVMe had **8.8 GiB free
(99 % used)**. `target/` and `out/` were not scanned (external HDD).
Every deletion needs the owner's explicit approval; the owner approved §1's
project-owned items on 3 December 2026.

## 1. Disk space: immediate wins (internal disk)

Docker's data root is `/var/lib/docker` on the internal disk. Free space
went from 8.8 GiB to 22 GiB on 3 December 2026.

- [x] **Superseded toolchain tags untagged**: android `54ee…`, `bf0e…`,
      `ccaf…`, windows `098a…`, linux `31a0…`, plus
      `ffta-rom-coverage:release12-b0a01g7y`. Current tags: windows
      `5e4b3e90ea629092a696`, linux `4d03ce78575926c3227a`, android
      `6fe5d74d46ac4c7566a6`. Nominal ~25 GB, but only ~3 GiB was released:
      the Buildx cache still references most of the layers (see the next item).
- [x] **Docker builder cache older than 7 days pruned** (owner approved):
      `docker buildx prune --filter until=168h` released 3.4 GB. The
      remaining 57 GB (22 GB reclaimable) is newer cache, much of it from
      other projects. Images are still 95 GB, 60 GB of it unused by
      containers; most belong to other projects.
- [ ] **Ghost container** `b295b120bdd8` (`ffta-cold-storage:local`, exited):
      `docker ps -a` lists it, but `docker rm` reports "No such container".
      A Docker daemon restart is expected to clear it (0 B).
- [x] **`AndroidPort/target/debug` removed (3.2 GiB)**: an ordinary Cargo
      cache that a build recreates; nothing referenced it.
- [x] **Superseded EUR datasets retired (~2.1 GiB)**: `work/resources` of the
      PASS units `e657-e380-stage-vjtb2m5a`, `e659-e381-stage-gi448653`,
      `e665-e384-stage-lcbjyc24` and `e667-e385-stage-mp57z9wm`. Each unit
      keeps its result, evidence, drivers and a `retired-dataset.json`
      (manifest sha256, file count, bytes). Correction: the current CLI only
      prepares the current revision and those revisions' executables were not
      kept, so these four cannot be recreated byte for byte; their evidence
      manifests remain. Retirement now packs instead (§5). The e381 dataset
      was still named by ROMDATA-VIEWER-PALETTE's resume line; that line now
      names E670/e387, whose `indexed-graphics.json` (sha `70c6adc9…`) is
      identical, and retirement keeps handoff-cited datasets (§5). Kept: e670
      (current e387) and e669 (e386, the named E670 predecessor).
- [x] **Failed unit `e670-e387-stage-dsqdk66h`**: its dataset (537 M) was
      packed as a verified FAIL diagnostic into
      `stage/e670-validation/staging/target/cold-storage` (39 M). Restore it with
      `cold_storage.py --root stage/e670-validation/staging restore …`.
- [x] **Interrupted unit `e665-e384-stage-quy46x86` (537 M) removed** with
      the owner's approval. The local `.claude/settings.local.json` (untracked)
      now allows `rm -r stage/...` for these retirements.
- [x] **Small legacy stage units reviewed, no action**: the twelve large
      `stage/ffta-*-real-*` FAIL units (27–64 M) already hold their payload
      as cold-storage `.tar.zst`. The PASS units are about 2 M each.
      `e616`/`e625`/`e661`/`e663` (23–38 M) and `registry-*` (35 M, the
      pinned registry-proof exes) are small evidence.
- [ ] Outside the project (owner decision only): `~/.codex` 6.5 G,
      `~/.cache` 5.7 G, and 113 dangling Docker volumes (15 GB), none of
      them named `ffta`.

## 2. Disk space: structural fixes (stop regrowth)

- [x] **Datasets per revision bounded instead of deduplicated.** Hard links
      are not an option: `validation_unit.snapshot(owned=True)` refuses
      external hard links by design, and ext4 has no reflink. Instead only the
      newest PASS dataset stays hot (option a), plus datasets named with a
      consumer in `stage/retention-keep.json`. A `stage_validation.py` drive
      retires older PASS datasets itself after its unit passes. Steady state:
      one ~0.55 GiB EUR dataset, two while a unit runs. e386 stays named for
      ROMDATA-05-EUR-TIERED-DRAW-ROWS-LINUX. A content-addressed blob store
      (option b) is not planned: a packed EUR dataset takes ~27 MiB (§5).
- [x] **Toolchain image pruning helper**: `scripts/docker_toolchain_prune.py`
      (dry run by default, `--apply` untags).
- [x] **Stage retention rule** documented in `LOCAL_ARTIFACTS.md` and
      automated: `<spec driver> retire [--apply]` keeps the newest PASS
      dataset and the spec's predecessor, retires other PASS datasets with a
      receipt and only reports FAIL/running units. Its first run also retired
      `e614-e360-stage-ymux22v6` (535 MiB), which cannot be recreated either.
- [x] **Canonical Windows Cargo cache.** `stage/e614-validation/cargo-target`
      (1.3 G) is the shared canonical cache. `build_windows_stage.py` refuses
      e614 and deletes its own unit's cache after copying the two
      executables.

## 3. Workflow: less copy-paste, fewer manual steps

- [x] **Shared stage-validation library**: `scripts/stage_validation.py`. A
      new unit declares a `Spec` (resource, file, format, spans, test,
      env mapping, expected keys) and calls `main(SPEC, __file__)`. Reference:
      `stage/e670-validation/spec_driver.py`. Its `sources DATASET` mode
      re-checks the kept e387 dataset and reproduces the E670 receipt
      (sha `837d9385…`, 183 unchanged, 185 files). The full Wine path will be
      exercised by the next unit.
- [x] **One build helper for Windows executables**:
      `scripts/build_windows_stage.py stage/eNNN-validation`. It produces
      `bin/recomp.exe`, `bin/recomp-tests.exe` and a `bin/build.json` receipt
      (toolchain, HEAD, diff hash), and fails if tracked sources change
      mid-build. Checked end to end at `39ee4fc6`.
- [x] **ALSA stub committed**: `scripts/linux/pkgconfig-stub/alsa.pc`. Use
      `PKG_CONFIG_PATH=$PWD/scripts/linux/pkgconfig-stub`; it must be an
      absolute path because build scripts run in other directories.
- [x] **Parallel-safe gba-core tests.** `mem::hold_display_globals()`
      (test builds only) serializes the tests that touch the process-wide
      display settings; the others run in parallel. 248 passed in parallel
      in 301 s, against 390–446 s serially. A per-machine display layout
      would remove the lock (larger refactor, not planned).
- [x] **New-resource checklist**: the ordered list "To add a fixed table" in
      `docs/rom_data_runtime.md` (packed-source registry). A generator script
      is not worth it yet.
- [x] **Handoff helpers**: `task_handoff.py prepare DIR` copies both files
      and prints the exact `preview`/`update` commands with hashes;
      `preview` runs every update validation without writing and reports
      headroom.

### Validation and recovery follow-ups, in priority order

- [x] **Keep required checks active under optimized Python.** In
      [stage_validation.py](../../scripts/stage_validation.py), both the CLI
      verify and reuse commands are invoked inside `assert` expressions.
      Optimized Python skips the calls and can still write
      `cli_created_verified_reused=True`. Move the calls and acceptance checks
      into ordinary control flow, or refuse optimized execution at the entry
      point before starting a unit. Acceptance requires a failing verify to
      prevent a PASS receipt with either interpreter setting.
      Done 4 December 2026: the library checks with `require()` (raises
      `CheckFailed`, an `AssertionError`), runs the CLI calls outside the
      checks and refuses to import under `-O` or `PYTHONOPTIMIZE`;
      `validation_unit.run_unit` refuses optimized runners and children, which
      also protects untracked drivers that use `assert`.
- [x] **Retry only the reader after successful CLI verification.** The
      [E680 retry](../rom_data_audio.md#e680-european-conditional-note-runtime)
      reused a retained dataset through a private driver. Add this path to
      the shared runner. Require the CLI phase receipt, matching manifest
      and resource hashes, and a fresh Wine lease. Record both attempts.
      A changed dataset must fail before the reader starts. Include a way
      to rebuild only the affected Windows test executable for that unit.
      Done 4 December 2026: `SPEC build --test-only` and
      `SPEC retry WINE_UNIT BUILD_UNIT` (see §6 item 2).
- [x] **Validate additions to an existing resource.** The shared
      `check_sources` expects one new resource at the end of the manifest.
      Support extending a named bank as well. Check each predecessor span
      against its original bytes, each addition against its proved ROM
      range, and every other resource against the predecessor manifest.
      E680's 29 added spans and 184 unchanged resources give a reference case.
      Done 4 December 2026: `mode="extend"` in `stage_validation.Spec`; the
      E680 spec reproduces its CLI receipt (see §6 item 2).
- [x] **Tie the Windows build receipt to compiler inputs.** The
      [build helper](../../scripts/build_windows_stage.py) hashes the tracked
      Git diff. A new Rust module can be compiled while still untracked,
      and an unrelated documentation edit can invalidate a build. Fingerprint
      the relevant source files, manifests, build scripts and toolchain inputs
      before and after the build. Changing a new module must change the
      fingerprint. Editing only the task handoff must preserve it.
      Done 4 December 2026: [build_inputs.py](../../scripts/build_inputs.py)
      fingerprints the manifests, every non-ignored file under `crates/`
      (tracked or not) and the repository files that Cargo's dep-info names;
      `stage_validation` build units and `build_windows_stage.py` record
      `inputs_sha256` and `inputs.json` and fail when an input changes during
      the build. The E680 Linux test rebuild `2ri1wcnp` read 1,208 inputs,
      ten of them outside `crates/` (assets and embedded scripts such as
      `scripts/debug_artifacts.html`).
- [x] **Index completed units consistently.** The [handoff checker](../../scripts/task_handoff.py)
      recognizes archive headings containing only an ID. The E679 and E680
      entries also contain descriptive titles. Recognize historical titled
      unit entries with a terminal outcome, and check the heading format of
      new entries. Both IDs should appear in the closed set while the
      original archive bytes and the suspended parent task are preserved.
      Done 4 December 2026: `archived_ids` also closes titled entries whose
      single State or Outcome, or heading status, is terminal: 2,280 to
      2,414 archived outcomes (E649, E650–E663, E673–E680 and earlier
      `ID — closed DATE` entries). A timeout, two scoped passes and a lease
      recovery stay open; the archive bytes are unchanged and no open task
      collides. Appended headings that start with a task ID followed by a
      title are refused.

## 4. Project

- [ ] Close the E670 follow-ups already tracked in
      `ROM_DATA_VALIDATION_RECOVERY_TODO.md` (ordinary gameplay, Linux, USA).
      They are listed there and not repeated here.
- [x] Peak disk use of a new revision unit: one new dataset (~0.55 GiB EUR)
      plus logs. `stage_validation.py` drive now declares `reserve_gib=1`
      (previously 0). Executables come from `build_windows_stage.py`
      (~0.1 GiB, the cache is deleted).

## 5. Second review (3 December 2026, afternoon)

`python3 scripts/disk_report.py [--home] [--docker]` now prints this
inventory read-only in ~3 s, without touching `target/`, `out/` or the `dist/`
links. Internal free space: 22.4 GiB.

- [x] **Retirement is reversible.** `retire --apply` (and `drive` after a
      PASS) packs a superseded dataset into the stage's verified cold storage
      (zstd, ~27 MiB for 0.52 GiB EUR) instead of deleting it. The
      `retired-dataset.json` receipt names the exact `cold_storage.py restore`
      command. A packing failure keeps the dataset and writes no receipt.
- [x] **Handoff guard.** Retirement also keeps a dataset that
      `TASK_HANDOFF.md` names by stage task, revision, unit or generation.
- [x] **One evidence copy of a dataset manifest.** The Wine unit no longer
      copies the 11 MiB `manifest.toml`; the stage unit keeps it and the
      receipt keeps its hash. Earlier units hold 2–3 identical copies
      (~0.65 GiB in total); they stay as immutable evidence.
- [x] **Packaging defaults follow Cargo.** `package_ffta_portable.py` and
      `export_debug_assets.py` resolve their default executables from
      `cargo metadata` (`stage/cargo-host` here) instead of `target/`, which
      only holds stale builds on this workstation. The stale
      `test_portable_resources.py` fixture now uses the packager's lists.
- [x] **Git storage compacted**: `git gc --cruft` without pruning objects,
      reflogs or worktrees: 551 MiB to 143 MiB. Unreachable objects (102 MiB)
      sit in the cruft pack.
- [x] **Session scratch**: 4.7 GiB of obsolete agent dumps removed from
      `/tmp` (RAM).
- [x] **Owner decisions, applied the same day** (internal free space 22.4 → 26.2 GiB):
  - e386 packed into `stage/e669-validation/staging` cold storage (562 MB
    to 28 MB, verified); ROMDATA-05-EUR-TIERED-DRAW-ROWS-LINUX restores it
    first (command in the recovery checklist and `retired-dataset.json`).
  - `stage/e614-validation/cargo-target`: 1.3 GiB to 100 MiB; only
    `release/recomp.exe` and the newest test exe remain, with hashes in
    `retired-cache.json`.
  - Docker build cache: a systemd user timer
    (`~/.config/systemd/user/docker-build-cache-gc.{service,timer}`, weekly,
    persistent) runs `docker buildx prune --force --filter until=336h`, then
    `--max-used-space 30gb` (least recently used first). Its first run freed
    nothing: all 22 GB of reclaimable cache was used within 14 days.
    Disable with `systemctl --user disable --now docker-build-cache-gc.timer`.
  - Docker volumes: 29 anonymous unused volumes older than 30 days removed;
    named volumes (databases, dependency caches) and other projects'
    images and stopped containers untouched.
  - rustup `stable` stays (it is the system default for other projects);
    its offline `rust-docs` were removed (1.4 to 0.7 GiB;
    `rustup component add rust-docs` restores them).
  - `git gc --prune=2.weeks.ago` (git's default expiry): 143 to 110 MiB.
  - `dist/release-1.2.1-draft`: its five files identical to
    `release-1.2.0-refresh-20261130` are now read-only hard links (105 MiB).
- [x] **External disk on the kernel `ntfs3` driver** (owner, with sudo):
      udisks `ntfs_drivers=ntfs3,ntfs`; the volume mounted rw, the ext4
      images and `ffta-recomp-target-verify.service` came back, and a
      fsynced 512 MiB write into `target/` ran at 30 MB/s (ntfs-3g stalled at
      ~130 KB/s). A dedicated ext4 partition would still be faster.
- [ ] **Still open**: the ghost container `b295b120bdd8` (Docker daemon
      restart, needs sudo).
- [ ] **Product follow-ups** (need Windows builds and Wine validation):
  - A `rom-data restore <rom> <manifest.toml> <dir>` command built on
    `Extraction::from_rom_for_manifest` would recreate any earlier revision
    whose manifest survives, so evidence alone would suffice.
  - The runtime never removes superseded dataset revisions from a player's
    `Data/resources`, although it already sweeps superseded translation
    caches (`Data/cache/t<rev>`); a bounded cleanup after a successful
    prepare would cap their disk use.
- [x] **Considered and dropped**: reusing executables between stage units
      (each exe embeds the git HEAD and dirty flag, so only a rerun of the
      same unit could reuse them); hard links between datasets or evidence
      (`validation_unit` and `cold_storage` refuse shared inodes by design).

## 6. Third review (4 December 2026)

Found after E671–E681. Work order: the optimized-Python item in §3 first,
then this list in order; the other §3 items join items 2 and 3.

- [x] **1. Retention for every stage driver.** Only `stage_validation.drive`
      retires superseded datasets; the E672–E680 drivers call `run_unit`
      directly, so e388–e390 stayed hot (1.5 GiB; free space fell from 26.2
      to 21.6 GiB in a day). Acceptance: a PASS stage unit that keeps
      `resources` triggers the same packing through `validation_unit`; a
      dataset protected by an unfinished unit is never packed;
      `stage_validation.py retire [--apply]` runs without a spec; e388–e390
      are packed.
      Done 4 December 2026: `validation_unit.run_unit` calls
      `stage_validation.retire(apply=True)` after a PASS unit that keeps
      `resources` under `stage/<task>/staging`; units under `stage/` with a
      `running` receipt or a held lease protect their inputs; e388–e390 are
      packed (536 MiB to 27 MiB each, `verify` PASS).
- [x] **2. The shared runner covers real publish units.** E672–E680 import
      a few helpers and copy 150–420 lines of drive/check/Wine code each,
      because the `Spec` lacks the trace-proof receipt, build-unit receipts,
      multi-span sources, bank extensions and reader-only retries (§3).
      Acceptance: an E678- or E680-style unit is a declarative spec.
      Done 4 December 2026: `scripts/stage_specs/e680.py` (a 31-line
      spec). `sources` on the e392 dataset reproduces the E680 CLI
      receipt (resource `5e293744…`, 184 unchanged, 186 files), and the retry
      inputs resolve to the dataset and test executable of the PASS retry
      `7m5bxhu9`. The library gained extend mode, pinned proofs, build-unit
      executables, `positive` keys, `build [--test-only]` and `retry`.
- [x] **3. Versioned specs, no cross-stage script loading.** Drivers load
      untracked scripts of older units (E681 runs E668's and E677's
      `proof.py` through `run_path`), so deleting an old stage directory
      breaks newer units and no driver has history or review. The proof
      helpers `inputs`, `digest`, `decode` and `trace` exist in 6–12 copies.
      Acceptance: publish and proof specs live in the repository, shared
      helpers in `scripts/`, and no driver loads another stage directory.
      Done 4 December 2026 for new units: specs live in
      `scripts/stage_specs/`, proof helpers in `scripts/stage_proof.py`
      (`current_dataset`, `disassemble`, `reader_operations`,
      `require_signatures`, declarative `Readers`), checked against E679's
      reader evidence (194 halfwords). Historical stage drivers stay as
      evidence and are not run again; resource-specific decoders stay in
      their spec. AGENT_QUICKSTART still names the E670 driver until the
      uncommitted edits to that passage land.
- [ ] **4. Batch Linux validation.** The recovery checklist has 775 open
      items: 213 Linux, 190 USA and 63 ordinary-gameplay follow-ups, three
      more per publish unit. The Linux items repeat the same source,
      publication and reader checks natively. Acceptance: one unit builds
      the Linux CLI and tests once, prepares the current EUR dataset
      natively, matches the Windows-published dataset byte for byte and runs
      every registered ROM-gated reader test; the covered items are ticked
      with that evidence. Generating the follow-up list from structured
      records would stop the manual per-unit additions.
      Partly done 4 December 2026: `SPEC build --linux` (pinned
      `ffta-toolchain-linux` image, offline) and `SPEC linux LINUX_BUILD_UNIT`
      validate a spec-based unit natively. E680: Linux build `gy30u0m6`
      (5 min 40 s, 102 MiB kept) and Linux unit `nhj43ayt` (65 s) pass; the
      native dataset equals the Windows-published e392 one in all 186 files
      and the reader test returns the values of the Wine retry. Remaining:
      the 716 ROM-gated reader tests take their own inputs (1,365
      environment names) that only tracked specs declare, so each historical
      Linux item needs its unit's inputs recovered into a spec; proof audits
      such as E679 `cttdyl0d` have no native mode yet. No recovery item is
      ticked: E680's Linux item also needs the E679 source audit.
- [x] **5. Handoff headroom.** 20,323 of 20,480 bytes: ROM-DATA-FULL-EUR
      holds 7 KB and DBG2-20 5 KB of unit IDs. Acceptance: through
      `task_handoff.py update`, evidence IDs move to the archive or feature
      documents with pointers, every ID and missing criterion stays
      reachable, and at least 4 KiB of headroom remains.
      Done 4 December 2026: the PASS details of both suspended tasks (185
      unit IDs, TARGET-REATTACH) moved verbatim to archive sections titled
      "Handoff evidence moved 2026-12-04: <task>", which close nothing; the
      handoff keeps every open thread ID, missing criterion and "do not
      repeat" note with a link. 15,923 bytes, 4,557 bytes of headroom; the
      WORKFLOW-THIRD-REVIEW checkpoint uses 662 of them until it closes.
- [x] **6. CI runs every ROM-free test.** Project-memory CI runs 4 of the 30
      browser-free Python test modules, which take ~9 s together; three of
      the others fail unnoticed (`test_debug_artifacts` twice,
      `test_debug_operations` once). Rust CI skips `gba-core`, parallel-safe
      since `f269f9f5`. Acceptance: the three pass and CI runs all 30 modules
      and `gba-core`.
      Python part done 4 December 2026: the three pass (stale fixtures: the
      coverage arguments lacked `output`; the asset-folder chooser in
      `play.rs` is a guarded, unmapped dialog), and CI runs all 28
      browser-free modules (288 tests, ~9 s) under Python 3.12. Rust CI
      runs `gba-core` too: locally 248 passed, 34 ROM-gated ignored, in
      253 s (4 min 54 s with the build).
- [x] **7. Project skills for Claude Code.** The skills live in
      `.cursor/skills`, which Claude Code does not list. Acceptance: a
      committed `.claude/skills` link exposes the same files.
      Done 4 December 2026: `.claude/skills -> ../.cursor/skills`; the
      local `.claude/settings.local.json` stays excluded.
- [x] **8. Superseded unit executables.** Each publish unit keeps ~100 MiB of
      executables in `build/` (0.5 GiB for E672–E680). Acceptance: they are
      packed with the unit's superseded dataset, keeping their receipts.
      Done 4 December 2026 with item 1: a PASS build unit's `work` is packed
      once its stage keeps no hot dataset (`retired-build.json`); E672–E676
      went from 98 MiB to 35 MiB each, `verify` PASS.
- [x] **9. One generated changelog copy.** `CHANGELOG.md` repeats most of
      `docs/changelog/2026-12.md`, so every record appears twice in diffs and
      merge conflicts. Acceptance: one full copy, the other a short index,
      with the release workflow unchanged.
      Done 4 December 2026: `CHANGELOG.md` lists one line per unreleased
      record (title, record and monthly-history links; 47 KB to 7 KB); the
      monthly files keep the full text; `latest.json` and `render` still
      start it over at each release.

