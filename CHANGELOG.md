# Changelog

Unreleased development changes since 1.2.1 (2026-11-30). Generated from `docs/changes/*.json`.
Edit the structured records, then run `python3 scripts/project_memory.py render`.
Release notes are in [docs/releases](docs/releases/); the full monthly history is in
[docs/changelog](docs/changelog/).

## 2026-12-02 — Trace European indexed pair and membership tables

Type: docs. Platforms: European ROM through Wine.

**Changes**

- Bound five counted membership lists, two weighted tables and the complete byte-indexed pair getter, and join their source ownership against e385.

**Validation**

- Wine source unit e668-eur-table-bank-source-wine-kjjep7_1 passes with 638 attested halfwords, 21 protected inputs and a drained Wine server.

**Limitations**

- Runtime publication, live index domains, ordinary and translated execution, Linux, USA and native Windows remain open.

Documentation: [rom_data_runtime.md](docs/rom_data_runtime.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-02-trace-european-indexed-pair-membership-tables.json)

## 2026-12-02 — Simplify project memory: write each fact once and split the changelog by release and month

Type: changed. Platforms: Project-wide.

**Changes**

- Render CHANGELOG.md with only the records dated after docs/releases/latest.json (1.2.1, 2026-11-30) and the complete history as generated docs/changelog/YYYY-MM.md files; check also rejects stale or orphaned monthly files.
- Move per-unit ROM-data notes verbatim out of PROJECT_STATE.md (399 to 96 KB), completion reports out of ROM_DATA_TODO.md (499 to 26 KB) and closed items out of the recovery checklist (371 to 169 KB) into frozen history files beside them; all 758 open recovery items and the plan, rules and anchors remain.
- Change AGENTS.md, MEMORY_WORKFLOW.md and the ffta-project-memory skill: a unit's result goes only in its feature document and one change record; PROJECT_STATE holds lasting facts; TODOs only receive, tick or move open criteria; a handoff checkpoint is required only before expensive or asynchronous commands or multi-session units.

**Validation**

- The one-off split checked that every nonblank original line is present in the kept or moved text; relative links in the six affected files resolve, except the pre-existing URL-encoded debug%20saves.md link.
- test_project_memory.py (6 tests, including a new release-cutoff and monthly-history test) and test_task_handoff.py pass; project_memory.py check and task_handoff.py check pass.

**Limitations**

- TASK_COMPLETED_ARCHIVE.md, the handoff lock/hash protocol and the large debug/performance TODOs are unchanged.
- The split classifies by text pattern; a moved report may still contain a sentence about open work, which remains readable in the history files and should be tracked as an open checklist item when resumed.

Documentation: [MEMORY_WORKFLOW.md](docs/development/MEMORY_WORKFLOW.md), [latest.json](docs/releases/latest.json).

[Change record](docs/changes/2026-12-02-simplify-project-memory-process.json)

## 2026-12-02 — Move the 16 remaining static packed-source resources to the registry

Type: changed. Platforms: All desktop builds; European ROM data.

**Changes**

- Move screen update, grouped selection, fixed screen maps, localized layout, direct rectangle directory and bank, indexed UI tilemaps, map height digits, queued UI maps, screen palette, indexed tile attributes, screen curve, full screen map, save CRC32, screen effect motion and localized inline UI tables to PackedSourceSpec entries; about 1,200 lines of per-resource fields, branches and budget parameters removed.
- Emit every registry entry with one emit_packed_source call at its historical manifest position, and hash registry files by resource ID so set_file_hashes only receives the other files.
- Add a registry test that spans of different resources are disjoint, which makes the single guest-read fold order-independent; log all registry resources on stderr like the other ROM_DATA lines (the four entries moved earlier used stdout).

**Validation**

- A temporary release-build harness extracted the EUR ROM at the current revision and every revision from 359/358 to 385/384 before and after the change; all 28 manifests are identical.
- gba-core registry tests (3) and rom_data unit tests (55 passed, 27 ignored) pass; cargo check of recomp with and without rom-data-read-audit tests passes with no new warnings, using a check-only ALSA pkg-config stub.

**Limitations**

- recomp was not linked or run on this host (no ALSA development files): dataset writing with ID-based hashes, the CLI create/verify/reuse lifecycle, the ROM-gated original-reader tests, Wine and Windows were not rerun.
- The 13 packed resources with computed spans still use explicit fields.

Documentation: [rom_data_runtime.md](docs/rom_data_runtime.md).

[Change record](docs/changes/2026-12-02-move-static-packed-sources-to-registry.json)

## 2026-12-02 — Initialize the IWRAM helper for indexed OBJ verification

Type: fixed. Platforms: European ROM through Wine.

**Changes**

- Initialize the original ROM-backed IWRAM copy routine in the indexed compact OBJ reader test using the existing shared test setup.

**Validation**

- Offline Windows build o7njr4ey and Wine e358_6ir pass both original selectors, 20 descriptors, both parameter copies, 672 boundary accesses, e384 attachment, complete state and clock and two rejected invalid candidates.
- The CLI creates, verifies and reuses 183 files with 181 other resources unchanged. Stage mp57z9wm retains the e385 dataset, all 17 Wine input guards pass and the server drains.
- Wine t2eipnf4 exposed the missing copied helper after passing CLI lifecycle. The system Wine Bluetooth assertion in b387den6 and the temporary target mount absence are recorded. The passing run uses the verified Wine Bluetooth overlay.

**Limitations**

- Live selector domains, complete ordinary scheduling and rendering, translated execution, Linux, USA and native Windows remain open.

Documentation: [rom_data_compact_catalog.md](docs/rom_data_compact_catalog.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-02-initialize-indexed-obj-iwram-helper.json)

## 2026-12-02 — Implement European indexed pair and membership tables

Type: changed. Platforms: European ROM through Wine.

**Changes**

- Add revisioned extraction, a dependency on the existing linked-records4 owner, runtime routing and a targeted original-reader test for the E668 source spans.

**Validation**

- E668 Wine source proof kjjep7_1 and Windows build z4vq05_9 pass. Wine unit 2gxkdeaj verifies 12 literal loads, 33 membership cases, 202 weighted selections, all 256 getter indices, prior owners, 1248 mirror boundaries, predecessor attachment, invalid candidates, CLI lifecycle and equal guest state; the server drains.

**Limitations**

- Live index domains, field meaning, ordinary and translated paths, Linux, USA and native Windows remain pending.

Documentation: [rom_data_runtime.md](docs/rom_data_runtime.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-02-implement-indexed-pair-membership-tables.json)

## 2026-12-02 — Run ROM-free Rust tests in CI on every push and pull request

Type: added. Platforms: Linux CI.

**Changes**

- Add the Rust tests workflow, which runs cargo test for armv4t, recomp-core, input-config, gamedb, screen, gba-pack and menu on Ubuntu 22.04 with the pinned 1.100.0 toolchain.
- Document the workflow scope in BUILDING.md.

**Validation**

- Ran the same cargo test command locally on Linux with the canonical target directory and no ROM: 294 tests passed, 0 failed and 13 ignored. The cold compile took 31m 54s.

**Limitations**

- The workflow has not yet run on GitHub; the first run will confirm runtime and system dependencies.
- gba-core, recomp, launcher, installer and the experimental/Android crates are not covered by this job yet. There is no build cache, so each run compiles from scratch.

Documentation: [BUILDING.md](BUILDING.md).

[Change record](docs/changes/2026-12-02-add-rust-ci-workflow.json)

## 2026-12-02 — Declare raw packed-source ROM resources in one registry

Type: changed. Platforms: All desktop builds; European ROM data.

**Changes**

- Add PackedSourceSpec and PACKED_SOURCE_RESOURCES: one declarative entry per raw packed-source resource drives extraction, verification, dataset I/O, budgets, runtime attachment, guest reads, overlap checks and logging.
- Move queued matrix sources, menu selection banks, Flash and division tables and indexed pair/membership tables to the registry, removing about 260 lines of per-resource fields and branches; no revision or dataset format change.
- Replace the four per-resource bus-byte accessors with RuntimeResources::packed_source_bus_bytes(ID) and the dataset fields with Dataset::packed_source_bytes; update the four original-reader tests.

**Validation**

- A temporary harness extracted the EUR ROM at revisions 386/385 and the six earlier selectable revisions before and after the change; the full manifests and the four packed files are identical (Linux, debug build).
- gba-core registry unit tests pass (order, uniqueness, guard equals span total, non-overlap, file ordering). cargo check of recomp with and without its rom-data-read-audit tests passes without new warnings, using a check-only ALSA pkg-config stub because the host lacks the ALSA development files.

**Limitations**

- recomp was not linked or run; the ROM-gated original-reader tests, Wine, Windows and the CLI dataset lifecycle were not rerun for this refactor.
- Twelve to sixteen gba-core PPU dialogue/zoom tests fail on Linux both before and after this change (also at commit 0001254b); they are unrelated and not investigated here.
- The other 28 pack_encoded_sources resources still use explicit fields.

Documentation: [rom_data_runtime.md](docs/rom_data_runtime.md).

[Change record](docs/changes/2026-12-02-add-packed-source-registry.json)
