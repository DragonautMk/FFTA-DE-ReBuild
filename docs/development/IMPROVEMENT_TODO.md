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
      (manifest sha256, file count, bytes). They are deterministic extractor
      outputs, so the revision's `rom-data prepare` recreates them. Kept:
      e670 (current e387) and e669 (e386, the named E670 predecessor).
- [x] **Failed unit `e670-e387-stage-dsqdk66h`**: its dataset (537 M) was
      packed as a verified FAIL diagnostic into
      `stage/e670-validation/staging/target/cold-storage` (39 M). Restore it with
      `cold_storage.py --root stage/e670-validation/staging restore …`.
- [ ] **Interrupted unit `e665-e384-stage-quy46x86` (537 M)**: status
      `running` since 28 Nov, with no process. The owner approved deleting it,
      but the agent's permission classifier blocked the removal, so the owner
      runs it:
      `rm -r stage/e665-validation/staging/target/validation/units/e665-e384-stage-quy46x86`.
- [x] **Small legacy stage units reviewed, no action**: the twelve large
      `stage/ffta-*-real-*` FAIL units (27–64 M) already hold their payload
      as cold-storage `.tar.zst`. The PASS units are about 2 M each.
      `e616`/`e625`/`e661`/`e663` (23–38 M) and `registry-*` (35 M, the
      pinned registry-proof exes) are small evidence.
- [ ] Outside the project (owner decision only): `~/.codex` 6.5 G,
      `~/.cache` 5.7 G, and 113 dangling Docker volumes (15 GB), none of
      them named `ffta`.

## 2. Disk space: structural fixes (stop regrowth)

- [ ] **Datasets are full copies per revision (~540 MB each, 183 of 185
      files unchanged).** Hard links are *not* an option:
      `validation_unit.snapshot(owned=True)` refuses external hard links by
      design, and ext4 has no reflink. Workable options:
      (a) retire the predecessor as soon as the next revision passes, which
      leaves one current dataset plus the predecessor's `manifest.toml`
      (it holds every resource sha256; `stage_validation.check_sources` only
      needs the full files for the byte-equality check);
      (b) a content-addressed read-only blob store in the extractor (a larger
      design change).
- [x] **Toolchain image pruning helper**: `scripts/docker_toolchain_prune.py`
      (dry run by default, `--apply` untags).
- [x] **Stage retention rule** documented in `LOCAL_ARTIFACTS.md` and
      automated: `<spec driver> retire [--apply]` keeps the newest PASS
      dataset and the spec's predecessor, retires other PASS datasets with a
      receipt and only reports FAIL/running units. Its first run also retired
      `e614-e360-stage-ymux22v6` (535 MiB).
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
- [ ] Once the dataset policy in §2 lands, re-measure a new revision unit's peak
      disk use and lower the default `--reserve-gib` guidance accordingly.
