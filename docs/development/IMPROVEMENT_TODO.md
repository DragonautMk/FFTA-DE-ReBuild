# Workflow and disk-space improvement TODO

Open checklist from the 3 December 2026 review. Sizes come from
`du`/`docker system df` on that date; the internal NVMe had **8.8 GiB free
(99 % used)**. `target/` and `out/` were not scanned (external HDD).
Every deletion needs the owner's explicit approval; the owner approved §1's
project-owned items on 3 December 2026.

## 1. Disk space: immediate wins (internal disk)

Docker's data root is `/var/lib/docker` on the internal disk. Free space
went from 8.8 GiB to 19 GiB on 3 December 2026.

- [x] **Superseded toolchain tags untagged**: android `54ee…`, `bf0e…`,
      `ccaf…`, windows `098a…`, linux `31a0…`, plus
      `ffta-rom-coverage:release12-b0a01g7y`. Current tags: windows
      `5e4b3e90ea629092a696`, linux `4d03ce78575926c3227a`, android
      `6fe5d74d46ac4c7566a6`. Nominal ~25 GB, but only ~3 GiB was released:
      the Buildx cache still references most of the layers (see the next item).
- [ ] **Docker builder cache (60 GB, 0 active, shared by every project on the
      host).** `docker buildx prune --filter until=168h` would release the
      old toolchain layers. It also drops other projects' build caches, so it
      needs the owner's go-ahead.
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
      `running` since 28 Nov, with no process. It's a non-final diagnostic,
      so the owner decides between packing it and dropping it.
      `cold_storage.py plan` only accepts FAIL/MIXED.
- [ ] **Small legacy stage units (~0.6 GiB)**: 13 `stage/ffta-*-real-*`
      dirs (20–64 M), `e616`, `e625`, `e661`, `e663`, `registry-computed`
      and `registry-validation`. Check each against
      `TASK_COMPLETED_ARCHIVE.md`, then pack or retire them.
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
- [ ] **Stage retention rule.** When a new EUR revision passes, list the older
      `stage/eNNN-validation` datasets it supersedes (all but the current
      one and its named predecessor) and document the rule in
      `LOCAL_ARTIFACTS.md`.
- [ ] **Canonical Windows Cargo cache.** `stage/e614-validation/cargo-target`
      (1.3 G) is the shared canonical cache: keep it. Other units keep only
      `bin/*.exe`. Enforce this in the build helper from §3.

## 3. Workflow: less copy-paste, fewer manual steps

- [x] **Shared stage-validation library**: `scripts/stage_validation.py`. A
      new unit declares a `Spec` (resource, file, format, spans, test,
      env mapping, expected keys) and calls `main(SPEC, __file__)`. Reference:
      `stage/e670-validation/spec_driver.py`. Its `sources DATASET` mode
      re-checks the kept e387 dataset and reproduces the E670 receipt
      (sha `837d9385…`, 183 unchanged, 185 files). The full Wine path will be
      exercised by the next unit.
- [ ] **One build helper for Windows executables.** Wrap the offline Docker
      build (toolchain image, own `cargo-target`, copy `recomp.exe` and
      `recomp-tests.exe` plus sha256 into `bin/`, delete the cache) in one
      script instead of per-unit `build.py` copies.
- [x] **ALSA stub committed**: `scripts/linux/pkgconfig-stub/alsa.pc`. Use
      `PKG_CONFIG_PATH=$PWD/scripts/linux/pkgconfig-stub`; it must be an
      absolute path because build scripts run in other directories.
- [ ] **Parallel-safe gba-core tests.** The library tests need
      `--test-threads=1` (~7 min). Find the shared global state that forces
      this (the display globals per the quickstart), make it per-machine, and get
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
- [ ] Once the dataset policy in §2 lands, re-measure a new revision unit's peak
      disk use and lower the default `--reserve-gib` guidance accordingly.
