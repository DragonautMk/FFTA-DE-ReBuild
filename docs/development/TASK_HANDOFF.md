# Task handoff

## Operational status

English-first. [Resume](MEMORY_WORKFLOW.md).


### MOD-ID-INVENTORY

- State: active
- Outcome: partial
- Verified: item/sound/dialogue/sprite/battle/rumor/namespace checks; rumor Linux/Wine PASS (x5r2hdtu, kr3soy43), namespace test/CLI PASS. Runtime and catalog namespace/API checks added; catalog syntax/7 tests PASS.
- Missing: IDs/references, saves, UI, Windows.
- Selection: fixed refs PASS.
- Risks: saves/locales/UI; play.rs other owner.
- Resume: namespace integration/catalog parity, then Windows/Wine.

### ROMDATA-VIEWER-PALETTE

- State: active
- Outcome: partial
- Verified: local e380 menu and audio driver avqahzp3/b4my0s7l PASS.
- Missing: more previews, exact audio, official resource names and Windows.
- Resume: localized world-map label preview from E670/e387 staging (indexed-graphics sha 70c6adc9 = retired e381).

## Running or suspended tasks

### RELEASE-122-ANTIVIRUS

- State: waiting
- Outcome: partial
- Verified: ZIP hash matches GitHub; ClamAV 28204 clean; Bkav review sent 2026-12-07.
- Missing: cause, vendor verdict and binary provenance.
- Resume: await reply; /root/sol_vt_check requested gpt-6.1-sol xhigh (unconfirmed).

### BUILD-LOG-FALLBACK

- State: waiting
- Outcome: partial
- Verified: stage fallback; 22 desktop and 10 coverage tests pass.
- Missing: full Linux/Windows builds.
- Resume: validation_unit with 4 GiB reserve and 5 GiB floor; target offline.

### U31-P0-UPSTREAM-AUDIT

- State: suspended
- Outcome: partial
- Verified: U31-02 7 replay/10 core tests, USA/EUR GUI/Right interruptions; EUR category, Right, pointer-exit match; shop hook. `upstream-audit/U31-approved-decisions.md`.
- Missing: U31-02 other GUI/native cancellation and Windows; menu fix, Party, autosave, audit. Approval is not acceptance.
- Resume: `codex/u31-shop-replay-wip`, `/tmp/u31-shop-replay-wip`; evidence `target/u31-shop-replay-repair-B9AOtX/`. Only on request.

### ENGLISH-FIRST-PROJECT

- State: active
- Outcome: partial
- Verified: previous runtime/report/guide/export units accepted, including shared debug guides. Command/event consoles and operation cards use English/Italian presentation; targeted tests PASS. Audit: 357 reviewed files, 9 Markdown pending; upstream decision plan translated with legacy anchors.
- Missing: remaining documentation (ROM guide e11–e25, e28–e30, e33–e34, e37–e41, e44–e61 and e66–e76 clarified; rest pending), other dynamic report producers/metadata, helper/test modules, tools/build text, source comments and full audit across both trees. Planned-task checklist/reference translated and synchronized. Preserve optional locales, imported content and immutable history. Focus choice diagnostics follow English/Italian; preserve active DBG2 work. DBG2 checklist and TSV matched at last review; reconcile future concurrent changes. The handoff audit hash is volatile; saved ROM coverage JSON/HTML reconciled. Do not repeat the lost character diff.
- Launcher: foundation and play/input/audio/video text reviewed; dynamic values/runtime/platform unverified. `docs/changes/2026-11-03-review-launcher-screens-english.json`.
- Resume: ENGLISH-FIRST-INVENTORY-REVIEW partial: save-manager plan translated; heuristic search found legacy anchors and localization tests that must remain. Continue locating untranslated maintained text and reviewing remaining guides/inventory. `docs/changes/2026-12-12-translate-save-manager-plan.json`.

### ASSET-PIPELINE

[Previous handover with tools and next actions](TASK_COMPLETED_ARCHIVE.md#handoff-evidence-moved-2026-12-15-asset-pipeline).

- State: active
- Outcome: partial
- Selected: 2026-12-12, user wants modern formats before mods, then execution of the checklist.
- Verified: AP-1..AP-4 and the data files of AP-6, each with an edit seen in game on Linux; `--rom-data` speed and quick start after a change of mods. [Details](TASK_COMPLETED_ARCHIVE.md#handoff-evidence-moved-2026-12-17-asset-pipeline), records `docs/changes/2026-12-12-*.json`.
- Also verified: pack cache; sprites, icons, job labels, menu units, font, maps (ground, pictures, colors) and battles as files; samples and replacement recordings as WAV; frame, letter and square merging; mod folder, System > Mods page and separate save; mod API level, links with paced updates, profiles, protected saves, exact versions of needed mods, names for new content, new instruments with one number (c638c709), editor schemas, update preview, options and chosen winners (Linux window; Wine `n8ecd13b` PASS); laws; mod API 2 (`data/{progress,rumors,recruits,new_game,world_map,mission_items,random_items}.json`). Names are permanent since release 1.3.0: a test guards them, new ones need a higher `MOD_API`. Mod index and mods: `DragonautMk/ffta-*`, clones beside this repository. Records `docs/changes/2026-12-1{2,4,6,7}-*.json`.
- Missing: Windows run, about 1.2 GB peak memory with ROM + DATA (AP-5), effect palettes, remaining interface art (AP-6), comparison profiles with mods and schema converters (AP-7). [Mod ID ownership](MOD_ID_CHECKLIST.md) also remains open.
- AP-HD (HD texture packs) first unit done 2026-12-21: 4x portrait seen in a Linux window ([record](../changes/2026-12-21-mod-hd-pictures.json)). Open items in ASSET_PIPELINE_TODO AP-8.
- Resume: [checklist](ASSET_PIPELINE_TODO.md), [contract](../asset_pack.md). Linux build `stage/recomp-linux.sh build|test`; export FFTA_RESOURCES_DIR before `--rom-data`. Scratch `stage/assets`.

### ENGINE-GODOT

- State: active
- Outcome: partial
- Selection: GODOT-CANCEL-ORIGINAL partial; eleven EUR matches (q4txsgvj/qbzgwog1/ylwax6l6/xzeq3yci), four real helpers (aw2ybd_8).
- Verified: saves, clan, movement, abilities, AI, checkpoint (as1nvw9o), integration, bridge, input/undo.
- Missing: other cancel cases/regions/timing, physical input, camera/remapping, RB-05/06, items, laws, judge, checkpoint recovery, real play and Windows.
- Resume: match facing dispatcher and compare port; 29/30 mapped. Teleport, paths and battles remain open. [Workflow](ORIGINAL_CODE_WORKFLOW.md).

### ROM-DATA-FULL-EUR

- State: active
- Outcome: partial
- Verified: EUR e401-d400, 193 families. E700 Wine 36jhsg6t PASS, stage mvk4jrxs. Earlier e392 evidence covers 180 in play (ROM_COVERAGE.md), accepted 2026-12-12. [Track tails](../rom_data_audio.md#e684-european-m4a-track-tail-runtime) have controlled reads only.
- Missing: USA, native Windows and the open children; their IDs, limits, failures and leases moved verbatim to the [archive](TASK_COMPLETED_ARCHIVE.md#handoff-evidence-moved-2026-12-12-rom-data-full-eur). They stay open but are not a queue.
- Resume: user resumed whole-bank extraction, EUR Wine only. E681 OBJ readers m0g5z0l_/jdqje499 passed, proof pending. Keep the E170 lease and retained failures; do not repeat locator `l4i2lrcu`.
- E681 partial: Wine `56x2ujno` proves six calls, 204 unowned bytes and four owned child banks. E613 historical census receipt unavailable with target offline; completeness remains open.
- E698 partial: seven Wine readers PASS; `056cec` reads a byte and a setter may turn zero into 255. Input, alias and writer bounds remain open for the 212-byte table. `docs/rom_data_gameplay.md#e698-adjacent-halfword-selector-paths`.

### ROMDATA-05-WINE-DBUS-PENDING-CALL

- State: waiting
- Outcome: partial
- Verified: installed Wine 10 guard matches MR7302 (`ijsvoxgk`); local backport and leased wrapper `s10dafvr`/`25z4y70w` PASS. Blue Screw 600 frames quiet (`hrc9ivgq`, parser FAIL reconciled `qxfzqz9z`); server drained. Sol `/root/sol_wine_overlay_build` xhigh requested/unconfirmed.
- Missing: compatible corrected system runtime and authorization for shared update; exact event, physical Bluetooth and asynchronous property updates. Parent and deferred platforms remain open.
- Resume: use opt-in wrapper for affected Wine units; when system correction is available, confirm guard and rerun affected Wine path without assertion, with server drain. `ROM_DATA_VALIDATION.md`.

## Incomplete tasks and open criteria

### DREF2

- State: active
- Outcome: partial
- Verified: EUR reference mapping and field traces; [accepted evidence](TASK_COMPLETED_ARCHIVE.md#handoff-evidence-moved-2026-12-19-dref2).
- Missing: wider reference map, EUR extents and three new unknown meanings; remaining saved-pair use, targeting search-state provenance and other movement writers, real reachability and effects of the equipment-list stack write, memory contents and other callers, reaction selection and remaining effect formulas, the earlier 080CDC74 write provenance, mission +0x41 bit 1 consumer, scene +08 bit 2 full effects/actor continuity, indirect mode writes, actual stack and restart timing, live scheduling of slot 26, row 218 caller and other ability writers, other job/mission bits, missing-record read, complete callback behavior, observed target outcomes and area/range interactions; priority shadow execution, integration, gameplay, Windows and devices. Two USA reader mappings have only one caller vote. Real tests remain deferred by the user.
- Risks: regional differences and unlicensed reference; derive EUR claims independently. Claude owns ASSET-PIPELINE. Old ability-key compatibility and the conditional stack risk remain untested. [Field review](FFTADECOMP_FIELD_REVIEW.md).
- DREF2-04-MISSION-BIT1 partial: only the getter isolates bit 1 in 12 windows and two further searches (3i1rem53/6usi5frg). Need a consumer and pointer provenance. Revisit only with a new lead. [Bounds](../rom_data_gameplay.md#mission-bit-1-reader-search-eur).
- DREF2-04-PAIR partial: _df4ox7c/f6h1c6xd; aliasing and consumer open. [Trace](../rom_data_targeting.md#where-both-fallback-coordinate-pairs-come-from).
- DREF2-04-NULL partial: _qtkhz1v models BIOS lanes; actual latch and occurrence unknown. [Trace](../rom_data_targeting.md#missing-ability-record-and-bios-protected-reads).
- DREF2-04-GRID partial: 7ds7aajt/y6po3i_d setup and scheduling. Callback timing open. [Trace](../rom_data_targeting.md#origin-and-preparation-of-the-movement-search).
- Selection: DREF2-04-ROW218 partial; conditional selector route PASS (ku4ygwk9).
- Resume: trace live record origin and navigation; real reachability remains open.

### MATCH-EUR-CANCEL-FACING

- State: active
- Outcome: partial
- Request: continue EUR matching decomp; serialize and limit RAM.
- Verified: dispatcher 0809BA84..0809C0C4 exact, 14,660 stub/four-real-helper cases, 19 tests (aw2ybd_8); animation and four sprite leaves exact (xzeq3yci).
- Missing: other helpers/context, port, gameplay, regions, devices and other cancel states.
- Risks: private ROM; compiler constraints; Sol xhigh unconfirmed; cpptools previously ~19 GiB RSS.
- Unit: MATCH-EUR-EFFECT-ENABLE-42; i2tu5lyv exact under -fno-prologue-bugfix; integration pending.
- Resume: guarded matcher proof; Sol /root/sol_effect42 xhigh unconfirmed; RAM >=8 GiB, swap >=1 GiB.

### ANDROID-KEYBOARD-REMAP

- State: waiting
- Outcome: partial
- Verified: Input > Keyboard binding capture, persisted mapping, swap/reset and separate held sources implemented; Docker Android assemble and Kotlin unit tests pass (five keyboard cases, `android-keyboard-build-9a2g8odp`).
- Missing: real keyboard capture/dispatch, persistence across app restart and device lifecycle checks; deferred by user. Instrumentation persistence test is unrun. ADB listener was blocked by the sandbox; device availability is unknown.
- Resume: when a physical keyboard and suitable device access are available, verify bindings, capture cancellation, held-key releases, controller/touch coexistence and persistence. Test APK was removed with successful scratch; no APK installed. `docs/changes/2026-12-12-android-physical-keyboard-remapping.json`.

### SAVE-MANAGER-SM03

- State: waiting
- Outcome: partial
- Verified: SM-02 title sidecar API and three Linux synthetic tests pass; save files and backups stay untouched. `docs/changes/2026-12-12-game-save-title-metadata.json`.
- Missing: menu and runtime integration to display and rename titles, including the active save without Debug; native Windows validation. Claude is modifying `crates/recomp/src/play.rs`.
- Resume: integrate after coordinating with the active asset-pipeline owner and recheck current sources; follow `docs/To_DO/FFTA_SAVE_MANAGER_IMPLEMENTATION_PLAN.md` SM-03. Unit `save-titles-backend-r306r8_k`: 3/3 tests PASS, lifecycle FAIL on a checkout symlink; scratch partly archived locally, restore via its cold-storage catalog.

### ANDROID-AUTO-MIGRATION

- State: waiting
- Outcome: partial
- Verified: user confirmed build 31 startup menu and all three migrated states; the approved legacy cartridge save was imported with recoverable preimages. The startup-import and draft-refresh children are completed.
- Missing: silent app-only import from 1.1.2 is blocked by Android's private storage and the unavailable old signer/provider. Windows ADB and full gameplay remain unverified.
- Resume: revisit silent access only if a supported transfer channel or compatible signer becomes available. Existing file import and ADB transfers are not synchronization.

### ANDROID-MENU-PARITY

- State: active
- Outcome: partial
- Verified: brightness, profiles, FPS, transparency; slots/undo and PC/Android snapshot transfer including SL2/SL3 ancestry; synthetic bridge/replay, builds and moto g34 install PASS. `docs/changes/2026-11-18-android-desktop-snapshot-compatibility.json`.
- Missing: real-game phone load/undo; previews, response, video parity and debug. Cross-core timer state differed after synthetic replay despite matching CPU/RAM/video/audio.
- Resume: user phase-two state copied to phone slot 2, Android core load PASS (sh56ht9u); await real-phone load/undo. Preserve backup target/android-save-transfer-backups/before-phase-two-4za76g9g/.


### CHEAT-DISTRIBUTION

- State: active
- Outcome: partial
- Verified: Favorites and interpreter-copy menu implemented and installed in Linux app; interpreter-source GUI and Wine tests pass. CH-0341 originated at GH; no independent replacement or grant established.
- Missing: user-requested distributable win operation, native-source copy GUI proof and public release.
- Resume: investigate game-state victory independently, preserving source provenance. `docs/cheats.md`; `docs/development/CHEAT_DISTRIBUTION_PROVENANCE.md`.

### DBG2-20

- State: suspended
- Outcome: partial
- Selection: paused by user; resume only on request. `/tmp/dbg20-single-unequip.py` prepared but not run.
- Evidence: unit names behind the results below were moved verbatim to the [archive](TASK_COMPLETED_ARCHIVE.md#handoff-evidence-moved-2026-12-04-dbg2-20).
- Verified: [accepted DBG2 evidence](TASK_COMPLETED_ARCHIVE.md#handoff-evidence-moved-2026-12-19-dbg2-20).
- Missing: full job/race/appearance domains and CH-0236, actual ability effects, physical-device behavior and native Windows.
- Unproved: XP domains (absent from sources); DS-16 fields; field87 Soldier-to-Thief effective settings; titles03..0C mechanics; nine other job/ability pairs (source-listed only); learning (first142 candidate bytes unchanged, five Black Magic rows match at different frames); Hunter transitions (unequip notice, nine extra bytes); race/job tuple state equivalence; offset85 XP label conflict; USA job gameplay (41/43 names, source 01/02 Soldier/dash vs ROM dash/Soldier, 42/43 race metadata); third-appearance compatibility (129 choices; 03/0D/CA/F0 differ, CA green/F0 blue face); CH-0236 intent, field effects and device (first halfword = second candidate+BC..BD; first-record span is candidate progress, `53ly10yn`).
- `DBG2-20-JOB-TRANSITION` partial: static item-consumer audit PASS; one-slot ordinary unequip and full transitions open.
- Quarantine: unknown region rejects preparation; reference lists (5 races/43 jobs/226 appearances) stay quarantined; older runtimes reject the schema. Never activate historical `dbg2-20-usa-character-examples-ucw5y1gi`.
- Sol: `/root/sol_debug_diagnosis` advised; quarantine advised for character examples; field87 and JOB-TRANSITION xhigh advice unconfirmed. The old First Aid Wine run was interrupted.
- Resume: `docs/changes/2026-11-10-inspect-third-character-record.json`.

### PERFORMANCE-TODO

- State: suspended
- Outcome: partial
- Verified: infrastructure/replay/baselines and accepted PERF-03/05/06/08 optimizations; timer/audio, hardened frame boundaries, event allowance and selected timing checks have terminal results. Compact-ID/18-ROM-seeds/post-wait/row-bounds experiments remain rejected.
- Missing: rare original lag, real attribution/realtime overhead, hardware/native Windows/Wayland, physical lifecycle and PERF-01/02/04/07/09/10 criteria; PERF-11/12/13 conditional. `PERF-07-EXACT-ROM-HINTS` retains the old integration ID: metadata/cache, default/explicit equivalence, replay/GUI/export were not closed at that checkpoint. None of its execution selected now.
- Resume: only upon a performance request; [PERFORMANCE_TODO](PERFORMANCE_TODO.md#stato-dellesecuzione) for summary, archive legacy lines 4998..5049 and record 2026-10-21-preserve-native-event-boundaries for integration. Do not repeat accepted hardened/allowance/timing checks.

### DEBUG-SAVES-EXPANSION

- State: suspended
- Outcome: partial
- Verified: accepted imports/copies/boot/scenes remain accepted; old inventory of 6 valid/9 partial/11 uncovered is not the current global state. Later increments and user DS-20 closed; a GUI interruption does not prove normal-close.
- Missing: only scene subcases still uncovered/partial in the current catalog; IN05 File2, IN19 EUR wrapper and IN18 conversion remain unaccepted leads to reconcile before acting.
- User archive: EUR slots 2/3/4 privately retained as reported phase two, phase three and victory scenes; all load and create isolated cases without execution. `docs/changes/2026-11-06-archive-user-final-battle-snapshots.json`.
- Resume: select remaining subcases only on request; do not explore scenes.

### LOCAL-ARTIFACT-HYGIENE

- State: waiting
- Outcome: partial
- Selection: release refresh move deferred after external disk errors.
- Verified: Dec 5 USB UUID is mounted at Volume1; Volume is occupied by a different NTFS partition. target/out workspace binds are absent. Read-only target superblock records one EFSBADCRC on Dec 3; out reports clean. Inspection mounts closed.
- Missing: offline target filesystem assessment, disk health and stable mount path; Oct 26 remains separate.
- Resume: protect data, assess target without writes and restore the correct mounts before relying on the external images.

### QUIVER-CATALOG-INTEGRATION

- State: waiting
- Outcome: partial
- Verified: public v1.2.1 metadata names the Windows launcher but omitted `launcher.setupFiles` and `launcher.saves`. Bundled setup, update preservation and portable settings passed with Quiver 4.1 code; proposed save paths passed synthetic backup/restore.
- Missing: apply save metadata to the existing catalog entry; verify first Play, settings, local restore, desktop update, and Steam Deck shortcut in Quiver. User deferred package publication.
- Resume: requires authenticated catalog access and the Quiver client. See `docs/portable.md#quiver-launcher-desktop-integration`.

## Blockers, dependencies and shared resources

- DEPS APK unverified after NDK r30 timeouts.

- DBG2 IME touched `~/.local/share/ibus-table/tables/cangjie3-user.db`; user informed, preserve it. de2hg3tl lost Xvfb handle; host status unknown, do not signal.

- Nov 3 read-only coverage HTML diff: handle lost, outcome/host status unknown. Do not restart.

- Viewer unit `9ax5_huz` was interrupted on external target; its lease is retained. Do not restart or clear it.

- Preserve unit owners and locks.
- Retain RELEASE-140 Windows leases `release140-windows-414o9_zm` and `release140-final-windows-ws1outyc`.
- [History](TASK_COMPLETED_ARCHIVE.md#legacy-handoff-snapshot), TASK_HANDOFF_MIGRATION.json.
- AndroidPort is separate. Keep ROM/BIOS, catalogs, saves and recordings private.

## Final handover

- Task: MOD-ID-INVENTORY.
- Last verified result: rumor PASS; namespace test/CLI; runtime/catalog contract checks PASS.
- Remaining work: category namespace integration, IDs/references, saves, UI, Windows.
- Errors or blockers: play.rs owner; legacy save ownership unknown.
- Next action: reconcile namespace/category checks/catalog, then MOD-FIXED-REF.
- References: docs/development/MOD_ID_CHECKLIST.md; MOD_ID_SAVE_AUDIT.md.
