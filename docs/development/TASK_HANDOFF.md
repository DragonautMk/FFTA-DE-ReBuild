# Task handoff

## Operational status

English-first. [Resume](MEMORY_WORKFLOW.md).


### ROMDATA-VIEWER-PALETTE

- State: active
- Outcome: partial
- Verified: local e380 menu and audio driver avqahzp3/b4my0s7l PASS.
- Missing: more previews, exact audio, official resource names and Windows.
- Resume: localized world-map label preview from E670/e387 staging (indexed-graphics sha 70c6adc9 = retired e381).

## Running or suspended tasks

### BUILD-LOG-FALLBACK

- State: waiting
- Outcome: partial
- Verified: stage log fallback implemented; 22 desktop and 10 coverage tests pass.
- Missing: full Linux Docker build and real Windows build.
- Blocker: about 7.3 GiB free, below 5 GiB floor plus 4 GiB build reserve; target offline.
- Resume: recover space, then rerun the Linux build with validation_unit and reserve 4 GiB.

### DREF-10

- State: suspended
- Outcome: partial
- Authorization: user allowed Wine and needed resources (2026-12-04).
- Verified: every DREF-10 substep is ticked with its evidence in DECOMP_REFERENCE_TODO.md and
  rom_data_gameplay.md (unit layout and getter 59,616/59,616, live arrays, turn struct 020159EC,
  AI evaluator/priority/flag, byte 0x18 = post-action banner queue, status gates); probe is
  crates/gba-core/examples/ffta_unit_probe.rs.
- Unit panel (user choice 2026-12-05): Debug > Traces and inspectors > Unit panel, read-only
  window with live units and RNG word (ffta_units, menu::unit_panel, debug_unit_panel); tests
  pass, full recomp suite has the base commit's same 25 container failures; Windows release
  build OK (stage/dref10-panel/bin/recomp.exe sha 4e3785d8); offline renders of private states match the game
  (rom_data_gameplay.md#unit-panel-in-play, docs/changes/2026-12-05-live-unit-panel.json).
- Field names in play (--track-fields, --job-race, 2026-12-05): CT tick adds effective speed
  from 08131FF0; job rows match unit race 203/203; other array = 12 records (panel limited);
  rom_data_gameplay.md#field-names-in-ordinary-play, docs/changes/2026-12-05-unit-fields-in-play.json.
- Gear/resistances/KOs (--equipment-names, --dump-unit): resistances = job slots 98/98;
  equipped items job-appropriate; one KO updated kos_suffered/kos_inflicted
  (docs/changes/2026-12-05-unit-gear-resistances-kos.json).
- User opened the unit panel live (2026-12-05): works.
- Status durations (--summary over 3,204 unique states; 13 advanced-battle replays): Silenshot,
  Charmshot, Earth Veil, Haste set silence/charm/slow/haste to 3; -1 at each target turn (CT
  1000); damage ends charm (rom_data_gameplay.md#status-durations-in-play).
- Status jobs (--abilities, --auto-wait over 93 level-40+ battle states, 2026-12-05): sleep 97,
  confuse 93, doom 170/171, addle 132 also set to 3, -1 at target turns; sleep ends on damage
  (rom_data_gameplay.md#which-jobs-inflict-each-status, docs/changes/2026-12-05-status-classes.json).
- Ability state +0x34: bit 7 learned, bits 0-6 AP/10 vs race entry byte 7 (1,930+49 bytes);
  --rng-seed: 116 replays saw Stop (set to 2) and protect; 102 Archer/Totema replays saw
  immobilize and disable (3; disable ends only on KO)
  (docs/changes/2026-12-05-ability-state-and-stop.json).
- Blind/poison/toad = +0xE9 bits 2/1/0 (live_status_flags; --track-raw), --allow-usa for
  RAM dumps (docs/changes/2026-12-05-live-status-flags.json).
- AP gain (2026-12-06): EUR slot 1 -> Sprohm (Right 22f, Up 8f, A) -> day 19, Sigmund 50 AP:
  Throw byte +5, capped at cost with bit 7 (0804AF88; --ram-poke; changes/2026-12-06-ap-gain).
- Zombie = +0xE9 bit 3 (enemy poked into Vampire job 69/race 17; 2026-12-07); dismissal, flight
  (EUR slot 20) and red card (USA slot 6) leave removal counters 0. Work files:
  stage/dref10-work (scratchpad gets wiped).
- Missing: removal-counter trigger (user idea: <6 clan units then lose a battle), zombie_countdown,
  0xE4/0xEE bytes, turn copies' shared charge_carry.
- Resume: advanced battles in debug_saves/historical/target/validation/units/e130-*/e128-*
  (picks: scratch list lost; rerun --summary); drive the clan's own status abilities.

### U31-P0-UPSTREAM-AUDIT

- State: suspended
- Outcome: partial
- Verified: U31-02 7 replay/10 core tests, USA/EUR GUI/Right interruptions; EUR category, Right, pointer-exit match; shop hook. `upstream-audit/U31-approved-decisions.md`.
- Missing: U31-02 other GUI/native cancellation and Windows; menu fix, Party, autosave, audit. Approval is not acceptance.
- Resume: `codex/u31-shop-replay-wip`, `/tmp/u31-shop-replay-wip`; evidence `target/u31-shop-replay-repair-B9AOtX/`. Only on request.

### ENGLISH-FIRST-PROJECT

- State: active
- Outcome: partial
- Verified: previous runtime/report/guide/export units accepted, including shared debug guides. Command/event consoles and operation cards use English/Italian presentation; targeted tests PASS. Audit: 356 reviewed files, 9 Markdown pending; upstream decision plan translated with legacy anchors.
- Missing: remaining documentation (ROM guide e11–e25, e28–e30, e33–e34, e37–e41, e44–e61 and e66–e76 clarified; rest pending), other dynamic report producers/metadata, helper/test modules, tools/build text, source comments and full audit across both trees. Planned-task checklist/reference translated and synchronized. Preserve optional locales, imported content and immutable history. Focus choice diagnostics follow English/Italian; preserve active DBG2 work. DBG2 checklist and TSV matched at last review; reconcile future concurrent changes. The handoff audit hash is volatile; saved ROM coverage JSON/HTML reconciled. Do not repeat the lost character diff.
- Launcher: foundation and play/input/audio/video text reviewed; dynamic values/runtime/platform unverified. `docs/changes/2026-11-03-review-launcher-screens-english.json`.
- Resume: ENGLISH-FIRST-INVENTORY-REVIEW partial: map guide reviewed; ROM guide e26/e27/e31/e32, packet intro and extracted-files/validation clarified. Earlier inventory and remaining ROM guide sections need review. `docs/changes/2026-11-03-clarify-rom-guide-metadata-and-packets.json`.

### ROM-DATA-FULL-EUR

- State: suspended
- Outcome: partial
- Evidence: unit IDs and details of the results below were moved verbatim to the [archive](TASK_COMPLETED_ARCHIVE.md#handoff-evidence-moved-2026-12-04-rom-data-full-eur).
- Ownership: E260 owns E248; E401 ties E291 White Flowers 3,600 code bytes to E246; E170 owns 1,068 lower bytes; E168 owns 261/261 CONTEXT-3AE42C pairs. Code/full coverage, ROMDATA-01-SOIL-UPPER-NATIVE-CONTEXTS, the 3,600 copied-code bytes and ID362 open.
- E170-GUI-FAILED-DATASET-CLEANUP: lease retains 114 duplicates; Wine drained, three PIDs unreadable (`2myj8gap/cleanup-observation.json`).
- Verified: E158 reader/CLI; E170 scene, lifecycle, unaligned, identity and GUI; E171–E173, E181–E207, E203–240 and E425–510 Wine; E172/E207/E215/e275 zero residual PASS.
- Missing: EUR inventory/consumers/ordinary/ABI/extent/indirect calls, 06/07; Linux/USA/native Windows/new32:9 deferred. Protect originals/saves.
- Failures `kitubxih`/`wamu6k3z` retained; do not repeat locator `l4i2lrcu`.
- Open threads (their PASS parts are archived): ROMDATA-04-METADATA14-ID1-ALIAS event22/key161 ordinary path, later writes/IWRAM/other producers; title bank other scenes/producers and FIRSTBANK-ZERO; BATTLE-40D300-OTHER other lists; CONTEXT-3AE42C other readers/writers/domain; E134 ordinary hold/default draw; CONTEXT-3710D4 other callers/contexts/ABI and the consumers of e160 SUBSTITUTION-371158 and e161 RANGE-37140C; ADJACENT-371464 other readers/domains; SUBSTITUTION-371158 ordinary/other paths; SUBSTITUTION-ORDINARY other scenes; TEXT-READER-REGISTRY-371068 callbacks, ordinary indices/scenes/platforms; SUBSTITUTION-REMAINING ordinary indices/callbacks; SCRIPT39-REGISTRY-POSES ordinary/domains; SCRIPT39-SPECIAL-POSES full animation/other paths; INDEXED-DIRECT-3AE484/3AE5A4 and INDEXED-DIRECT-ORDINARY other scenes/consumers; CONTEXT-CALLBACK-3AE47C other paths; LANGUAGE-GAP ordinary 30/35 and meaning; Linux/USA (and native Windows for 3AE47C) for each.
- INDEXED-DS20 waiting: slot65 ancestry unknown; lower priority, rebuild run-ds20-wine.py if needed. Sol xhigh consultations /root/sol_context_callback and /root/sol_indexed_ordinary unconfirmed.
- Resume: [recovery checklist](ROM_DATA_VALIDATION_RECOVERY_TODO.md), [TODO](ROM_DATA_TODO.md), [inventory](ROM_DATA_INVENTORY.md). Children retain IDs and limits:
  - `ROMDATA-01-PARAMETER-RECORDS27-DYNAMIC-SOURCES`: 59 writer rows js3rbve5, lists negative/inconclusive m1p_8lhy; live domain, saves, aliases open. `docs/rom_data_gameplay.md`.
  - `ROMDATA-04-GAMEPLAY-6E84E0-BYTE00`: text screen 78suaoix no token; generated/indirect sources open; no blind Select. `docs/rom_data_gameplay.md`.
  - `ROMDATA-04-PARAMETER-RECORDS27-ORDINARY`: source/model/runtime/CLI/full pair PASS, unknown ancestry; cheat-free proof open. Ambervale; movement/post-save A negative inl3r0yl/l_97lwxn. `docs/rom_data_gameplay.md`.
  - Localized table graphics: ordinary trigger/pair PASS, aggregate groups unidentified; all-bank/group/consumer coverage open. `docs/rom_data_ui_graphics.md` ordinary table extension.
  - `ROMDATA-05-DYNAMIC-RAW-ORDINARY-REACHABILITY` / `ROMDATA-01-LOCALIZED-RAW-DYNAMIC-DOMAIN`: conditional fragments/paths PASS; global domain/ordinary invocation open. Unit320 negative, state2/4/selector diagnosis closed without scene. Archive 59..75, 789..866; no blind navigation.
  - `ROMDATA-01-OBJ-REMAINING-DRAW-ROOTS`, `ROMDATA-01-OBJ-REMAINING-CONSTRUCTOR-SOURCES`, `ROMDATA-01-OBJ-GRAPHICS-PAYLOADS`: increments PASS; global inventory/consumers open. No repeat 61-truncation; archive 2853..2874, selected family record.
  - `ROMDATA-05-OBJ-VALIDATION`: equivalence/costs, GUI, archive and USA initializer PASS; native Windows, other catalogs/scenes and normal enablement open. Archive 3945..4087; earlier RSS/space/`ROMDATA-05-BG-SCENES-COSTS` limits superseded by EUR/no-metrics.
  - Compact OBJ e101..e108: prefixes/model/runtime/CLI, e106/6c6928 selector2 600-frame pair PASS. Other e101..e107 ordinary use, record222/candidate-table/selector33 open. e108/6cc124 IN-19 Roulette selectors0/1 native, 2 interpreter and 1200-frame pair PASS; full animation/selector domain open. Archive 11..65 and ordinary-use record; no repeat.
  - UI context e109: selector/copy catalog, templates 5/2 pairs PASS; full extent/consumers/all 11 records open. docs/rom_data_ui.md; no repeat.
  - ROMDATA-04-COMPACT-CATALOG-ORDINARY: Star Cross and IN-08 Red Spring selector5 PASS. Full 29 roots/selectors/animation/consumers open; aggregate counters; leads303/310/312 excluded. docs/rom_data_compact_catalog.md.
  - `ROMDATA-04-LOOP-COMPACT-CATALOG-ORDINARY`: five-loop source/model/native/CLI PASS; Soil Evidence 6bac28/6c0614, Freezeblink 6babc4, Stardust 6bb574, Blue Screw 6c1e78 selector6 Wine pairs PASS. Other banks, full animation/domain open. docs/rom_data_compact_catalog.md.
  - `ROMDATA-01-EUR-BIOS-LZ77-208CE-TABLE`: waiting for a nonzero original variant or generic base. E599 `v7dgs0xl` proves known writers; 162 variant words zero.

### ROMDATA-05-WINE-DBUS-PENDING-CALL

- State: waiting
- Outcome: partial
- Verified: installed Wine 10 guard matches MR7302 (`ijsvoxgk`); local backport and leased wrapper `s10dafvr`/`25z4y70w` PASS. Blue Screw 600 frames quiet (`hrc9ivgq`, parser FAIL reconciled `qxfzqz9z`); server drained. Sol `/root/sol_wine_overlay_build` xhigh requested/unconfirmed.
- Missing: compatible corrected system runtime and authorization for shared update; exact event, physical Bluetooth and asynchronous property updates. Parent and deferred platforms remain open.
- Resume: use opt-in wrapper for affected Wine units; when system correction is available, confirm guard and rerun affected Wine path without assertion, with server drain. `ROM_DATA_VALIDATION.md`.

## Incomplete tasks and open criteria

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
- Verified: source/preview/arm/disarm, filters, presets, CHEAT-INTERFACE/CHEAT-COMPACT-NAV on Linux/X11 and Wine; category/source search, parameters/guards, one-shot feedback (zero and positive counts), live values/presets, dependent lists/guards, badge, value labels, values filter (discovery only), decimal/hex parameter chooser, source reasons/third roster; First Aid 02/09 65→106/442; item-consumer audit (`45iaunf6`); master USA/EUR preflight (D-Bus assertion); eight USA abilities guarded, XP unchanged; Black Mage/Black Magic one-screen pair; conditional USA job05 entry (one write on match, zero on mismatch); USA third-appearance value02 one-shot, CH-0236 unchanged.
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
- [History](TASK_COMPLETED_ARCHIVE.md#legacy-handoff-snapshot), TASK_HANDOFF_MIGRATION.json.
- Godot assessment closed, implementation deferred. AndroidPort is separate. Keep ROM/BIOS, catalogs, saves and recordings private.

## Final handover

- Task: BUILD-LOG-FALLBACK waiting; README badge request completed.
- Last verified result: desktop log fallback and 32 focused tests pass; badges and JSON return HTTP 200.
- Remaining work: full Linux and Windows build verification.
- Errors or blockers: insufficient disk headroom; external target filesystem remains offline.
- Next action: recover space and run the Linux build with a 4 GiB reserve.
- References: docs/docker.md; docs/changes/2026-12-05-fallback-desktop-build-logs.json.
