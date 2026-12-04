# Changelog

Unreleased development changes since 1.2.1 (2026-11-30). Generated from `docs/changes/*.json`.
Edit the structured records, then run `python3 scripts/project_memory.py render`.
Release notes are in [docs/releases](docs/releases/); the full monthly history is in
[docs/changelog](docs/changelog/).

## 2026-12-04 — Validation acceptance checks hold under optimized Python

Type: fixed. Platforms: Linux workstation.

**Changes**

- stage_validation.py states its acceptance checks with require(), which raises CheckFailed (an AssertionError) and is never skipped; the CLI verify and reuse calls run before their checks instead of inside assert expressions.
- Importing stage_validation.py under python -O or PYTHONOPTIMIZE exits with an explanation, so drivers that import it cannot record PASS with skipped asserts.
- validation_unit.run_unit refuses to start when the runner or a child environment is optimized, which also covers untracked drivers that use assert.
- build_windows_stage.py replaces its asserts with argument errors and an explicit output check.

**Validation**

- python3 -m unittest scripts.tests.test_stage_validation: a synthetic check() whose verify reports the wrong file count raises CheckFailed and writes no receipt; -O and PYTHONOPTIMIZE imports exit non-zero; the runner detects optimized child environments.
- test_validation_unit, test_cold_storage and test_stage_validation: 71 tests pass.

**Limitations**

- Untracked stage drivers keep their own assert statements; they are protected by the import and runner guards, not rewritten.

Documentation: [IMPROVEMENT_TODO.md](docs/development/IMPROVEMENT_TODO.md).

[Change record](docs/changes/2026-12-04-validation-checks-under-optimized-python.json)

## 2026-12-04 — Stage retention runs for every driver and packs superseded build executables

Type: changed. Platforms: Linux workstation.

**Changes**

- validation_unit.run_unit calls stage_validation.retire(apply=True) after a PASS unit that keeps resources under stage/<task>/staging, so drivers that call run_unit directly (E672-E680) retire superseded datasets like stage_validation.drive. A retention error is printed to stderr and never fails the unit that passed.
- Retention no longer needs a Spec: python3 scripts/stage_validation.py retire [--apply] covers every ROM hash, and the spec drivers' retire verb calls the same code.
- A dataset or build that an unfinished unit under stage/ protects (a running receipt, or a held lease such as a timed-out FAIL) is kept. Units rooted in target/ are not read.
- PASS build units under stage/<task>/build keep their executables until their stage keeps no hot dataset; then work/ is packed into stage/<task>/build cold storage with a retired-build.json restore receipt. The shared e614 stage, failed builds, stages that retired no dataset and builds named by the handoff or stage/retention-keep.json stay.
- disk_report.py takes its dataset rules from the same plan and lists stage builds that still hold executables.
- Applied: e388-e390 (E672, E674, E676) went from 536 MiB to 27 MiB each and their build executables from 98 MiB to 35 MiB each; internal free space rose from 17.6 to 19.3 GB.

**Validation**

- python3 -m unittest test_stage_validation (from scripts/tests): 11 tests pass, including unfinished-unit protection, builds following their stage, the spec-free CLI, and a real synthetic run_unit under stage/<task>/staging that packs the superseded dataset and build while a wine root and a retention error leave everything hot.
- test_validation_unit, test_cold_storage and test_local_artifacts: 73 tests pass.
- cold_storage.py verify passes for the six new archives; a second retire dry run lists nothing to retire and keeps e387 (named by the handoff), e391 (newest), the E678 and E680 builds and the FAIL e392 dataset.

**Limitations**

- Units rooted in target/ (external disk) are not scanned for unfinished consumers; cold_storage's process check still refuses a path that a live process uses.
- Four interrupted units with held leases (E665 Wine and build, E616 lifecycle, E669 container build) and the FAIL e392 dataset remain for their owners.

Documentation: [IMPROVEMENT_TODO.md](docs/development/IMPROVEMENT_TODO.md), [LOCAL_ARTIFACTS.md](docs/development/LOCAL_ARTIFACTS.md).

[Change record](docs/changes/2026-12-04-retention-for-every-stage-driver.json)

## 2026-12-04 — Handoff evidence of two suspended tasks moved to the archive

Type: changed. Platforms: Linux workstation.

**Changes**

- The PASS details of ROM-DATA-FULL-EUR (27 lines) and DBG2-20 (33 lines), with 185 unit IDs, were appended verbatim to TASK_COMPLETED_ARCHIVE.md under headings 'Handoff evidence moved 2026-12-04: <task>'. The headings do not start with a bare task ID, so the checker counts no task as closed.
- In TASK_HANDOFF.md both tasks keep their state, outcome, Missing and Resume fields, every open thread ID with its open criteria, the retained failures and 'do not repeat' notes, and a link to the archived lines.
- The handoff fell from 20,323 to 15,923 bytes (4,557 bytes of headroom), so later checkpoints fit again. A WORKFLOW-THIRD-REVIEW checkpoint for this review now uses 662 bytes until it closes.

**Validation**

- task_handoff.py prepare, preview and update with both expected hashes; check passes with 2,276 archived outcomes before and after, so nothing was closed.
- A script confirmed that every unit token and thread ID removed from the handoff appears in the appended archive text; RANGE-37140C was restored to the handoff because its consumers are open, and TARGET-REATTACH (a state note) stays only in the archive.

**Limitations**

- The condensed lines summarize accepted results; their exact wording and unit IDs are only in the archive section.

Documentation: [TASK_HANDOFF.md](docs/development/TASK_HANDOFF.md), [TASK_COMPLETED_ARCHIVE.md](docs/development/TASK_COMPLETED_ARCHIVE.md).

[Change record](docs/changes/2026-12-04-handoff-headroom.json)

## 2026-12-04 — Rust CI runs the gba-core tests

Type: changed. Platforms: CI, Linux workstation.

**Changes**

- The Rust CI test step adds -p gba-core to the same cargo test --locked invocation, so it shares the dependency build. Its tests run in parallel since the display-globals test lock (f269f9f5); ROM-gated tests stay ignored.

**Validation**

- Local cargo test --locked -p gba-core with toolchain 1.100.0 and the stage/cargo-host target: 248 passed, 0 failed, 34 ignored, tests 252.8 s, 4 min 54 s with the build.
- The workflow YAML parses and the test command lists the eight crates.

**Limitations**

- GitHub runners have fewer cores than the workstation and no build cache, so the job takes longer; it keeps its 60-minute limit.
- recomp and the experimental/Android crates are still not in Rust CI.

Documentation: [2026-12-02-add-rust-ci-workflow.json](docs/changes/2026-12-02-add-rust-ci-workflow.json).

[Change record](docs/changes/2026-12-04-gba-core-in-rust-ci.json)

## 2026-12-04 — Claude Code lists the project skills through .claude/skills

Type: changed. Platforms: Linux workstation.

**Changes**

- A committed relative link .claude/skills -> ../.cursor/skills exposes the five project skills (ffta-development, ffta-windows-validation, ffta-project-memory, ffta-cleanup, ffta-debugging) to Claude Code without a second copy.
- AGENTS.md and MEMORY_WORKFLOW.md name the link; .cursor/skills stays the only place to edit the skills.

**Validation**

- ls .claude/skills lists the five skill directories, and each SKILL.md has the name and description frontmatter Claude Code reads.
- git check-ignore reports the link as tracked while .claude/settings.local.json stays excluded by .git/info/exclude.

**Limitations**

- A Windows checkout without core.symlinks turns the link into a small text file; the skills then remain readable through the AGENTS.md paths.
- A running Claude Code session lists the skills from its next start.

Documentation: [AGENTS.md](AGENTS.md).

[Change record](docs/changes/2026-12-04-claude-code-skills-link.json)

## 2026-12-04 — Project-memory CI runs every browser-free script test under Python 3.12

Type: fixed. Platforms: CI, Linux workstation.

**Changes**

- The project-memory workflow runs every scripts/tests module that does not drive Chrome (28 modules, 288 tests) instead of 4, selecting them at run time so a new module joins automatically.
- The workflow pins Python 3.12 with the same pinned actions/setup-python as the Linux installer workflow; ubuntu-22.04's default Python 3.10 lacks tomllib, which stage_validation imports.
- test_debug_artifacts: two coverage tests gave rom_coverage.generate no output directory, so they stopped at the docs-root guard that now runs before dataset preparation instead of reaching the lease checks they test.
- test_debug_operations: play.rs now opens one file dialog, the menu's asset-folder chooser. The test requires that it stays the only one, that it refuses debug sessions and recordings before opening, and that ChooseAssetFolder maps to no debug operation.

**Validation**

- Python 3.14 (workstation): the 28 modules run 288 tests in 8.6 s, all pass, 4 skipped (three need pwsh, one export case).
- Python 3.12 (python:3.12-alpine, repository read-only, no network): 288 tests; the only errors are the image's missing git (26) and bash (3), no syntax or library incompatibility.
- The workflow YAML parses and lists checkout, setup-python, zstd, tests, handoff check and memory check in order.

**Limitations**

- test_powershell_docker_build is skipped on this workstation (no pwsh); GitHub's Ubuntu image has pwsh, so CI runs it for the first time.
- The 33 viewer modules that mix Python tests with Chrome checks need PYTHONPATH=scripts and stay out of CI.
- gba-core is not yet in Rust CI (IMPROVEMENT_TODO §6 item 6).

Documentation: [MEMORY_WORKFLOW.md](docs/development/MEMORY_WORKFLOW.md), [IMPROVEMENT_TODO.md](docs/development/IMPROVEMENT_TODO.md).

[Change record](docs/changes/2026-12-04-ci-runs-every-browser-free-test.json)

## 2026-12-03 — Add the workflow and disk-space improvement TODO

Type: changed. Platforms: Linux workstation.

**Changes**

- Add docs/development/IMPROVEMENT_TODO.md: a measured inventory of reclaimable internal-disk space and an open checklist of workflow and storage fixes (stale toolchain images, superseded stage datasets, dataset dedupe between revisions, a shared stage-validation library, build helper, parallel-safe tests).
- Link it from STORAGE_CHECKLIST.md.

**Validation**

- Sizes from du on stage/, AndroidPort/target and home caches and from docker system df/image ls on 2026-12-03; current toolchain tags recomputed from the Dockerfile recipes; stage references checked with git grep. target/ and out/ not scanned.

**Limitations**

- Nothing was deleted; every reclaim item awaits the owner's approval.

Documentation: [IMPROVEMENT_TODO.md](docs/development/IMPROVEMENT_TODO.md).

[Change record](docs/changes/2026-12-03-workflow-disk-improvement-todo.json)

## 2026-12-03 — Trace European shared indexed compact OBJ families

Type: docs. Platforms: European ROM through Wine.

**Changes**

- Authenticate the shared 23-slot and parallel three-slot descriptor families, their prior aliases and all 15 descendant compact OBJ animation banks.

**Validation**

- Three Wine reader units attest 594 original halfwords; Wine audit 0i605e9h joins 29 descriptors and 15 complete banks to e389, verifies 883 unowned bytes and drains the server.

**Limitations**

- Runtime publication, live producer domains, other indexed constructor families, ordinary and translated paths, Linux, USA and native Windows remain open.

Documentation: [rom_data_compact_catalog.md](docs/rom_data_compact_catalog.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-trace-european-shared-indexed-compact-obj.json)

## 2026-12-03 — Trace European compact OBJ constructor families

Type: docs. Platforms: European ROM through Wine.

**Changes**

- Authenticate nine indexed directories and six direct descriptor groups together with their 29 complete descendant compact OBJ animation banks and existing neighbors.

**Validation**

- Wine reader 1ch9tm3t attests 1084 original halfwords; Wine audit 6tjs2xg3 joins 69 descriptors and 29 banks to e390, verifies 1866 unowned bytes and drains the server.

**Limitations**

- Runtime publication, live producer domains, remaining constructor families, ordinary and translated paths, Linux, USA and native Windows remain open.

Documentation: [rom_data_compact_catalog.md](docs/rom_data_compact_catalog.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-trace-european-remaining-compact-obj-constructors.json)

## 2026-12-03 — Trace European M4A conditional note sources

Type: docs. Platforms: European ROM through Wine.

**Changes**

- Authenticate conditional byte-indexed M4A map and rhythm paths, their complete tone and wave descendants, and prior source ownership.

**Validation**

- Wine reader b5berq0p and source audit cttdyl0d pass, verifying 325 tone records, 220 distinct waves and 449 unowned source bytes; the Wine server drained.

**Limitations**

- Physical keymap bounds, ordinary and translated paths, runtime publication, Linux, USA and native Windows remain open.

Documentation: [rom_data_audio.md](docs/rom_data_audio.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-trace-european-m4a-conditional-note-sources.json)

## 2026-12-03 — Trace European five-slot compact OBJ sources

Type: docs. Platforms: European ROM through Wine.

**Changes**

- Authenticate the complete physical five-slot descriptor and parameter sources and their seven previously owned compact OBJ animation banks.

**Validation**

- Wine reader 5hbpjzqg attests 320 original halfwords; Wine audit 9n324qil verifies 382 unowned bytes, all seven child banks and existing neighbors, with all protected inputs intact and the server drained.

**Limitations**

- Runtime publication, live producers and index domains, ordinary and translated paths, Linux, USA and native Windows remain open.

Documentation: [rom_data_compact_catalog.md](docs/rom_data_compact_catalog.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-trace-european-five-slot-compact-obj.json)

## 2026-12-03 — Trace European configuration and callback sources

Type: docs. Platforms: European ROM through Wine.

**Changes**

- Authenticate the physical configuration slots, selector bytes, 69-entry callback run and seven original reader literals while preserving neighboring OBJ source owners.

**Validation**

- Wine unit ym9aqezj passes the e387 ownership join, 1032 attested original halfwords, reader fingerprints and four bounded direct-call censuses; its protected inputs pass and the Wine server drains.

**Limitations**

- Runtime publication, live producers and index domains, ordinary and translated paths, Linux, USA and native Windows remain open.

Documentation: [rom_data_gameplay.md](docs/rom_data_gameplay.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-trace-european-configuration-callback-sources.json)

## 2026-12-03 — Shared stage-validation library, toolchain prune helper and internal-disk reclaim

Type: changed. Platforms: Linux workstation, European ROM through Wine.

**Changes**

- Add scripts/stage_validation.py: the CLI prepare/verify/reuse, predecessor comparison, Wine reader test and two-level run_unit flow shared by the EUR packed-source stage drivers; a driver now declares a Spec and calls main().
- Add scripts/docker_toolchain_prune.py: list (default) or untag ffta-toolchain-* images whose tag matches no current recipe digest.
- Commit the check-only ALSA pkg-config stub under scripts/linux/pkgconfig-stub and point the quickstart at it.
- Reclaim internal disk from 8.8 to 19 GiB free: untag 5 superseded toolchain images and the release12 coverage tag, remove AndroidPort/target/debug, retire the work datasets of 4 superseded PASS stage units (receipts in retired-dataset.json), pack the failed E670 dataset as a FAIL diagnostic (537 M to 39 M).

**Validation**

- stage_validation sources mode on the kept e387 dataset reproduces the E670 receipt: resource sha 837d9385..., 183 unchanged resources, 185 files.
- docker_toolchain_prune dry run keeps exactly the three current tags.
- PKG_CONFIG_PATH=$PWD/scripts/linux/pkgconfig-stub cargo check --locked -p recomp --tests finishes.

**Limitations**

- The library's Wine path was not re-run; the next EUR unit exercises it.
- Untagged toolchain layers stay in the shared Buildx cache until the owner approves a builder-cache prune.
- Hard-link dataset dedupe is incompatible with validation_unit's external-hard-link guard; see IMPROVEMENT_TODO.md.

Documentation: [IMPROVEMENT_TODO.md](docs/development/IMPROVEMENT_TODO.md).

[Change record](docs/changes/2026-12-03-stage-validation-library-and-disk-reclaim.json)

## 2026-12-03 — Keep only the newest stage dataset; named keeps; drive retires after PASS

Type: changed. Platforms: Linux workstation.

**Changes**

- stage_validation.py retire keeps only the newest PASS dataset per ROM, plus datasets named with a consumer in stage/retention-keep.json (--keep-predecessor keeps the spec's predecessor too).
- A stage_validation.py drive retires older PASS datasets itself once its own unit passes, and declares reserve_gib=1 for its peak growth.
- The e386 dataset stays named for ROMDATA-05-EUR-TIERED-DRAW-ROWS-LINUX; LOCAL_ARTIFACTS.md and IMPROVEMENT_TODO.md describe the policy.

**Validation**

- retire dry runs: with no keep list it proposes e386 and keeps e387; with the keep list it keeps both and names the consumer; --keep-predecessor keeps both.

**Limitations**

- The auto-retire after drive runs on the next real unit; no unit has run it yet.

Documentation: [IMPROVEMENT_TODO.md](docs/development/IMPROVEMENT_TODO.md).

[Change record](docs/changes/2026-12-03-stage-dataset-newest-only-retention.json)

## 2026-12-03 — Serve the European tiered draw rows (E670)

Type: changed. Platforms: European ROM through Wine.

**Changes**

- Add gameplay.tiered-draw-rows at e387-d386: a fixed registry entry for seven 58-byte rows at 6e87fe..6e8994 and the four reader literals of the item-list builder 0cf994 (422 bytes), between the item effect parameters and the White Flowers rows.
- Add the ROM-gated original-builder test tiered_draw_rows_tests and the file description for the extraction script.

**Validation**

- Static source: the only producers of the row byte 02001f6a are the story-flag cascade at 0372ec (0..6) and a constant 6 at 12fdb4; 2ecd6 and 3af52 only read it.
- Wine unit e670-tiered-draw-rows-wine-zh72dwl3 (stage e670-e387-stage-7_c0l0ee): CLI prepare created, verify 185 files, reuse; 183 earlier resources equal e386; 168 builder runs and 2494 draws equal with corrupted ROM sources, 12486 managed bytes, 480 boundary checks, predecessor attachment, 2 invalid candidates rejected, equal state and clock.
- gba-core lib tests with --test-threads=1: 248 passed, 34 ignored; registry tests pass with 31 entries.

**Limitations**

- Row meaning, ordinary gameplay, translated execution, save-restored row values, Linux, USA and native Windows remain pending.

Documentation: [rom_data_gameplay.md](docs/rom_data_gameplay.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-serve-european-tiered-draw-rows.json)

## 2026-12-03 — Pack retired stage datasets, keep handoff-cited ones, read-only disk report

Type: changed. Platforms: Linux workstation.

**Changes**

- stage_validation.py retire packs a superseded PASS dataset into the stage's verified cold storage (zstd, ~27 MiB for EUR) instead of deleting it; retired-dataset.json records the archive and the exact cold_storage.py restore command, and a packing failure keeps the dataset without a receipt.
- Retirement also keeps datasets that TASK_HANDOFF.md names by stage task, revision, unit or generation. ROMDATA-VIEWER-PALETTE's resume line, which still named the retired E659/e381 dataset, now names E670/e387, whose indexed-graphics.json (sha 70c6adc9) is identical.
- The stage Wine unit no longer copies the 11 MiB dataset manifest into its evidence; the stage unit keeps it and the receipt keeps its hash.
- scripts/disk_report.py prints free space, the largest project and stage directories, each stage dataset with the rule that keeps it, cold storage, git storage and optionally home caches and docker system df, without reading target/, out/ or the dist/ links.
- package_ffta_portable.py and export_debug_assets.py resolve default executables from cargo metadata's target directory instead of target/.
- test_portable_resources.py builds its fixture from the packager's own license, document and tool lists.
- IMPROVEMENT_TODO.md corrects the claim that the four retired datasets can be recreated (their executables were not kept) and lists the open owner decisions and product follow-ups.

**Validation**

- python3 -m unittest scripts.tests.test_stage_validation: 4 tests pass (handoff tokens, keep rules, pack receipt, packing failure, disk report rules).
- A synthetic PASS unit under stage/ was packed by pack_dataset and restored with cold_storage.py restore byte for byte; the check directory was then removed.
- Packaging tests (test_package_ffta_portable, test_export_debug_assets, test_portable_resources, test_build_desktop): 36 run, 35 pass, 1 skipped. test_portable_resources failed the same way at HEAD before the fixture fix.
- retire dry run on the real stage keeps e386 (named) and e387 (newest); disk_report.py runs in about 3 s.
- git gc --cruft with object, reflog and worktree pruning disabled: 551 MiB to 143 MiB; git fsck --connectivity-only reports nothing.

**Limitations**

- The packing path inside drive runs for real on the next stage unit.
- The five datasets deleted earlier today (e360, e380, e381, e384, e385) cannot be recreated byte for byte; their evidence manifests remain.
- Earlier units keep 2-3 identical copies of each dataset manifest (~0.65 GiB) as immutable evidence.

Documentation: [IMPROVEMENT_TODO.md](docs/development/IMPROVEMENT_TODO.md).

[Change record](docs/changes/2026-12-03-reversible-retirement-disk-report.json)

## 2026-12-03 — Publish European shared indexed compact OBJ families

Type: added. Platforms: European ROM through Wine.

**Changes**

- Extend the revisioned physical compact OBJ resource with both E675 descriptor, pointer, parameter and reader-literal families while retaining existing aliases and original guest indexing.

**Validation**

- Windows build bkdxp_4f and Wine r2kbh1t2 pass six shared and two parallel original readers, 29 descriptors, two parameter copies, out-of-table and boundary cases, predecessor attachment, invalid candidates, CLI lifecycle and equal guest state; the Wine server drains.

**Limitations**

- Live producer domains, other indexed constructor families, ordinary and translated execution, Linux, USA and native Windows remain pending; no performance measurement was performed.

Documentation: [rom_data_compact_catalog.md](docs/rom_data_compact_catalog.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-publish-european-shared-indexed-compact-obj.json)

## 2026-12-03 — Publish European compact OBJ constructor families

Type: added. Platforms: European ROM through Wine.

**Changes**

- Extend the revisioned physical compact OBJ resource with the nine indexed directories, six direct groups and original reader literals authenticated by E677, preserving existing owners and guest indexing.

**Validation**

- Windows build qh0ygfo2 and Wine c55k53wn pass 31 directory selections, 22 out-of-table cases, nine direct reader cases, 69 descriptors, boundary checks, predecessor attachment, invalid candidates, CLI lifecycle and equal guest state; the Wine server drains.

**Limitations**

- Live producer domains, other constructor families, ordinary and translated execution, Linux, USA and native Windows remain pending; no performance measurement was performed.

Documentation: [rom_data_compact_catalog.md](docs/rom_data_compact_catalog.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-publish-european-remaining-compact-obj-constructors.json)

## 2026-12-03 — Publish European M4A conditional note sources

Type: added. Platforms: European ROM through Wine.

**Changes**

- Extend the physical M4A tone resource with all uncovered conditional note-byte views while preserving prior owners and dataset compatibility.

**Validation**

- Wine CLI myt4_09e creates, verifies and reuses e392 with 184 unchanged resources; Wine retry 7m5bxhu9 validates 2304 original note cases, host and mirrored reads, poisoned backing, predecessor attachment and invalid candidate rejection with equal state and clock. Both servers drained.

**Limitations**

- The first reader attempt used an incorrect boundary-check count; the corrected test reused its verified dataset. Physical keymap bounds, ordinary and translated playback, Linux, USA and native Windows remain open.

Documentation: [rom_data_audio.md](docs/rom_data_audio.md).

[Change record](docs/changes/2026-12-03-publish-european-m4a-conditional-note-sources.json)

## 2026-12-03 — Publish European five-slot compact OBJ sources

Type: added. Platforms: European ROM through Wine.

**Changes**

- Extend the revisioned physical compact OBJ resource with all E673 descriptor, selector, parameter and reader-literal spans while preserving the original bank and neighbor ownership.

**Validation**

- Windows build m7wwj_wb and Wine p0__vs3c pass original readers, all nine descriptors, five parameter copies, four out-of-table indices, boundary and mirror checks, predecessor attachment, invalid candidates, CLI lifecycle and equal guest state; the Wine server drains.

**Limitations**

- Live producer domains, ordinary and translated execution, Linux, USA and native Windows remain pending; no performance measurement was performed.

Documentation: [rom_data_compact_catalog.md](docs/rom_data_compact_catalog.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-publish-european-five-slot-compact-obj.json)

## 2026-12-03 — Publish European configuration and callback sources

Type: added. Platforms: European ROM through Wine.

**Changes**

- Publish the E671 configuration, selector, callback and reader-literal spans as a revisioned packed resource with the existing OBJ static-list dependency.

**Validation**

- Windows build yo_da1mg and Wine unit 7uokr8om pass original reader, relocated copy helper, 138 callback-entry dispatches, outside-table and boundary checks, predecessor attachment, invalid candidates, CLI lifecycle and equal guest state; the Wine server drains.

**Limitations**

- Live producer domains, ordinary and translated execution, Linux, USA and native Windows remain pending.

Documentation: [rom_data_gameplay.md](docs/rom_data_gameplay.md), [ROM_DATA_VALIDATION_RECOVERY_TODO.md](docs/development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

[Change record](docs/changes/2026-12-03-publish-european-configuration-callback-sources.json)

## 2026-12-03 — Parallel gba-core tests, Windows stage build helper, handoff prepare/preview, stage dataset retirement

Type: changed. Platforms: Linux workstation, Windows GNU build in Docker.

**Changes**

- gba-core test builds serialize the process-wide display settings (extra, extra_y, parallel zoom) through mem::hold_display_globals(), so the library suite runs in parallel; production builds compile it to nothing.
- Add scripts/build_windows_stage.py: offline pinned-toolchain build of recomp.exe and the rom-data-read-audit test exe into <stage>/bin with a build.json receipt; deletes the unit's Cargo cache and fails if tracked sources change mid-build.
- task_handoff.py gains prepare (copy both files, print hashes and commands) and preview (all update validations, no writes, headroom).
- stage_validation.py gains retire [--apply]: keep the newest PASS dataset and the spec's predecessor, retire other PASS datasets with a receipt, report FAIL/running units.
- Document the ordered add-a-fixed-table checklist in rom_data_runtime.md and the stage retention rule in LOCAL_ARTIFACTS.md.
- Disk: buildx cache older than 7 days pruned (3.4 GB) and the e614 e360 stage dataset retired (535 MiB); internal free space now 22 GiB.
- Host cargo no longer builds into the external target/: an untracked local .cargo/config.toml points build.target-dir at stage/cargo-host on the internal disk (documented in AGENT_QUICKSTART.md).

**Validation**

- cargo test --locked -p gba-core --lib in parallel twice: 248 passed, 34 ignored (301 s and 255 s; serial runs took 390-446 s).
- build_windows_stage.py on a scratch stage at 39ee4fc6 produced both executables and the receipt and removed the cache.
- scripts/tests/test_task_handoff.py: 12 tests pass, including the new prepare/preview test.
- retire dry run listed exactly e614-e360 for retirement, kept e386/e387 and reported the interrupted e665 unit.
- cargo check --locked -p gba-core (non-test cfg) passes in stage/cargo-host in 20 s; the same check in target/ stalled for over 30 minutes with rustc in D state behind a saturated ntfs-3g.

**Limitations**

- The display lock serializes rendering tests instead of making the layout per-machine.
- build_windows_stage.py was checked before its source-change guard was added; that guard is exercised on the next build.

Documentation: [IMPROVEMENT_TODO.md](docs/development/IMPROVEMENT_TODO.md).

[Change record](docs/changes/2026-12-03-parallel-tests-build-helper-handoff-tools.json)

## 2026-12-03 — Move the 10 computed packed-source resources to the registry

Type: changed. Platforms: All desktop builds; European ROM data.

**Changes**

- Add PackedSpans::Fixed/Computed to PackedSourceSpec and register type-2 and direct tilemap transfers, compact cells, background effect graphics and screen banks, localized OBJ animation banks, physical tone banks, physical compact OBJ region, counted effect tables and physical unit OBJ bank; their per-resource Extraction, BaseFiles, verification, runtime, dataset I/O and budget code (about 900 lines) is gone.
- Computed entries keep their range functions at the same manifest position and are emitted with emit_computed_packed_source; presence comes from the spec, and direct tilemap transfers pass an older prefix of their dependencies for older revisions.
- Registry verification now applies each entry's input guard; host audio reads reach the tone banks through their registry entry; the unit OBJ bank runtime log line moves from stdout to stderr like the other ROM_DATA lines.
- Tilemap stream bank, transfer LZ77 and type-3 transfers keep explicit fields because their runtime models do more than serve packed bytes.

**Validation**

- A temporary release harness extracted the EUR ROM at all 85 selectable revisions before (43f9235e) and after the change: manifests identical; spans of the moved resources overlap no other resource at any revision.
- gba-core lib tests with --test-threads=1: 248 passed, 34 ignored; cargo check of recomp (with and without rom-data-read-audit tests) passes using the check-only ALSA stub.
- Docker Windows GNU build (recomp.exe sha256 10ae660c4a0c...) under Wine, unit packed-computed-cli-wine-5no8liai: extract, verify, prepare created then reused, 184 files identical to the E669 e386-d385 dataset.

**Limitations**

- The ROM-gated recomp reader tests and gameplay were not rerun; the bytes served are proven equal through the manifest and dataset identity only.

Documentation: [rom_data_runtime.md](docs/rom_data_runtime.md).

[Change record](docs/changes/2026-12-03-move-computed-packed-sources-to-registry.json)

## 2026-12-03 — External NTFS volume moved from ntfs-3g to the kernel ntfs3 driver

Type: changed. Platforms: Linux workstation.

**Changes**

- The owner set /etc/udisks2/mount_options.conf to ntfs_drivers=ntfs3,ntfs (previous file kept as mount_options.conf.ntfs-3g) and remounted /dev/sda3; the project's target/ and out/ ext4 images are unchanged.
- AGENT_QUICKSTART.md and IMPROVEMENT_TODO.md describe the new driver, the fallback and the rollback.

**Validation**

- findmnt: /run/media/misa/Volume is ntfs3 rw; loop60 and loop3 remount target/ and out/ as ext4 rw; ffta-recomp-target-verify.service Result=success.
- A fsynced 512 MiB write into target/ ran at 30 MB/s (removed afterwards); no ntfs3 or ext4 errors in the kernel log.

**Limitations**

- The driver change does not address the USB disconnects of 2 December (LOCAL-ARTIFACT-HYGIENE stays waiting on disk health).

Documentation: [AGENT_QUICKSTART.md](docs/development/AGENT_QUICKSTART.md).

[Change record](docs/changes/2026-12-03-external-disk-ntfs3.json)

## 2026-12-03 — Owner-approved conservative cleanup and automatic Docker build-cache pruning

Type: changed. Platforms: Linux workstation.

**Changes**

- The e386 dataset was packed into stage/e669-validation/staging cold storage (562 MB to 28 MB); ROMDATA-05-EUR-TIERED-DRAW-ROWS-LINUX now starts by restoring it.
- stage/e614-validation/cargo-target keeps only the canonical recomp.exe and the newest test exe, with hashes in retired-cache.json (1.3 GiB to 100 MiB).
- A weekly persistent systemd user timer (docker-build-cache-gc) prunes Docker build cache unused for 14 days, then caps reclaimable cache at 30 GB, least recently used first.
- 29 anonymous unused Docker volumes older than 30 days were removed; named volumes, images and containers of other projects were left alone.
- rustup stable stays as the system default; its rust-docs component was removed. git gc pruned unreachable objects older than two weeks. Five identical dist release files became read-only hard links.
- STORAGE_CHECKLIST.md, AGENT_QUICKSTART.md, IMPROVEMENT_TODO.md and the recovery checklist describe the new state.

**Validation**

- cold_storage.py verify passes for the e386 archive; its receipt records manifest sha 8bdba7e3 and the restore command.
- The timer is enabled (next run 2026-12-07); its first manual run pruned 0 B because all reclaimable cache was used within 14 days.
- Internal free space went from 22.4 to 26.2 GiB; git fsck --connectivity-only reports nothing.

**Limitations**

- The timer and its unit files live in ~/.config/systemd/user, outside the repository.
- The ghost container b295b120bdd8 and the external NTFS driver still need sudo.

Documentation: [IMPROVEMENT_TODO.md](docs/development/IMPROVEMENT_TODO.md).

[Change record](docs/changes/2026-12-03-approved-conservative-cleanup.json)

## 2026-12-02 — Validate the packed-source registry under Wine and run validation units on a chosen root

Type: changed. Platforms: Windows GNU build through Wine; European ROM data, Development workflow on the Linux host.

**Changes**

- Add --root DIR to scripts/validation_unit.py so a unit and its leased Wine prefix can live under a stage directory on a faster disk, as the run_unit API already allowed.
- Add scripts/rom_data_cli_wine_check.py, a --wine-host driver that runs rom-data extract, verify and prepare twice with a Windows recomp, requires the created then reused actions, checks that the managed generation equals the offline extraction and compares every file with a reference dataset or reference executable.
- Add docs/development/AGENT_QUICKSTART.md, linked from AGENTS.md: workstation disk layout, the stage-directory workflow of the E6xx drivers, working build, test and Wine commands, and known pitfalls.

**Validation**

- A Docker Windows GNU release build of commit 5b8eea81, which contains the two registry commits, passed Wine unit packed-registry-cli-wine-c61o_udm under stage/e614-validation/wine: extract, verify, prepare created and prepare reused succeed, and all 184 files equal the E669 e386-d385 dataset; the Wine server drained and scratch was removed.
- gba-core library tests run with --test-threads=1 pass (248 passed, 34 ignored); the 12-16 PPU failures reported earlier the same day came from a parallel run.
- scripts/tests/test_validation_unit.py passes (30 tests, including the new --root test).

**Limitations**

- The ROM-gated original-reader Wine tests of the migrated resources were not rerun; registry guest reads rest on the unit tests and the cross-resource disjoint-span test.
- Native Windows, the Linux runtime and the USA ROM were not checked.

Documentation: [AGENT_QUICKSTART.md](docs/development/AGENT_QUICKSTART.md), [LOCAL_ARTIFACTS.md](docs/development/LOCAL_ARTIFACTS.md), [rom_data_runtime.md](docs/rom_data_runtime.md).

[Change record](docs/changes/2026-12-02-validate-packed-source-registry-on-wine.json)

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
- Correction: the 12-16 gba-core PPU test failures first reported here came from running the suite in parallel; run with --test-threads=1 as the project requires, all pass (see validate-packed-source-registry-on-wine).
- The other 28 pack_encoded_sources resources still use explicit fields.

Documentation: [rom_data_runtime.md](docs/rom_data_runtime.md).

[Change record](docs/changes/2026-12-02-add-packed-source-registry.json)
