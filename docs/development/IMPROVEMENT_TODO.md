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
