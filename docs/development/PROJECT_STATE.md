# Current development knowledge

This file stores durable facts and entry points. Chronological changes and their
validation belong in [CHANGELOG.md](../../CHANGELOG.md) and `docs/changes/`.
Read current source and manifests before relying on older build instructions.

Task selection starts with the bounded [TASK_HANDOFF.md](TASK_HANDOFF.md) and its
final **Final handover** section, Git state and only task-relevant evidence/sections
of this document. Do not load full PROJECT_STATE/CHANGELOG/TODOs or history at
startup. [TASK_COMPLETED_ARCHIVE.md](TASK_COMPLETED_ARCHIVE.md) preserves the
original history exactly; consult only a named ID/section when needed. Open
parents do not reopen accepted children. The [memory workflow](MEMORY_WORKFLOW.md#resume-and-repeat-decisions)
defines explicit task states, pause/async handling and locked preimage-checked
publication; `scripts/task_handoff.py check` enforces structure and preservation.

ROM-data work and recovery use a [bounded selection](ROM_DATA_TODO.md#progress-rules)
and [risk-based validation](ROM_DATA_VALIDATION.md#risk-based-validation-for-new-work).
Each unit has its own required proof and stopping condition. Family coverage
and normal enablement retain their existing acceptance gates.

## Architecture and current scope

- ROM-data extraction progress is recorded once, in the feature documents
  (`docs/rom_data*.md`, indexed by [rom_data.md](../rom_data.md)) and in
  `docs/changes/*.json`. Per-unit notes kept here until 2026-12-02 are frozen
  in [PROJECT_STATE_ROM_DATA_HISTORY.md](PROJECT_STATE_ROM_DATA_HISTORY.md).

- FFTA DE-ReBuild is the visible name of the independently maintained fork
  formerly called FFTARecomp. Its new emblem is used by the README, desktop
  installer and package icon, and both Android trees. Existing executable and
  archive names and data paths retain FFTARecomp; the upstream project keeps its
  own name. The maintained 1.2 Android preview uses a separate application ID
  so it can coexist with the differently signed 1.1.2 app. Its ROM-selection
  screen imports user-selected cartridge saves and save states, with explicit
  replacement confirmation and recovery copies; Android does not expose the
  older app's private files directly to the picker. Optionally, on Android 11+
  and with all-files access, the core uses saves beside a verified local ROM;
  compiled native objects remain in private storage.

- The [English-first policy](ENGLISH_FIRST.md) applies to maintained documentation,
  comments and default product/tooling text in both source trees. Optional locale
  catalogs retain their languages; English remains the default/fallback. The
  operational handoff now publishes English headings/fields/states, with legacy
  Italian parsing retained for lossless migration. Its immutable historical
  snapshot remains byte-identical. Whole-project translation is in progress;
  the [audit ledger](ENGLISH_FIRST_AUDIT.json) records reviewed files and pending
  scope without treating heuristic searches as proof of completeness.
  Campaign, artifact and coverage report interfaces use English; the retained
  coverage snapshot keeps its original analysis provenance and records its
  later presentation translation separately.

- The readonly [cheat catalog](../cheats.md) has an explicit plaintext or
  caller-supplied seeded inspection for a bounded CodeBreaker subset. A
  source-bound plan can be manually applied once in a paused isolated interpreter
  after a state-bound preview and source/ROM/checksum recheck. Explicit source/master inspection decodes master metadata and
  can compare its checksum against supplied ROM bytes; seven priority EUR
  entries have static source/CRC and mGBA comparison evidence; CH-0334 also has
  a bounded isolated RAM before/after and fresh-seed restoration proof. CH-0324
  reached Item Shop in one controlled EUR interpreter scenario against a
  same-input control. CH-0334 changed displayed funds during one controlled
  EUR shop purchase. A conditional-slide plan for CH-0341 was also armed in a
  bounded EUR interpreter frame: its expected eight writes were observed. The
  user later reported success in final-battle phase two and after “Energiga”;
  no instrumented trace was supplied. The user subsequently supplied private
  cheat-derived snapshots labeled phase two, phase three and the victory scene;
  their files and isolated-case creation passed integrity checks without a
  gameplay replay. See [debug catalog](../debug_catalog.md).
  Other listed effects and device hooks remain unverified. Bounded source-bound
  plans, including validated conditional slides, may be armed for interpreter frame boundaries;
  conflicting footprints are refused and disarm stops future writes without
  restoring memory. A user-supplied catalog beside the runtime is copied and
  pinned in newly created isolated sessions. Catalog-scoped cheat favorites
  persist in local config; the menu offers a favorites shortcut, contextual
  activation/disarm and a guided source/preview flow. The compact cheat catalog
  displays its keyboard shortcuts; held Up/Down repeats menu navigation without
  repeating confirmation or cancellation. It can create an isolated
  interpreter copy and seed it with the selected default catalog's favorites. Desktop snapshots
  with observed cheat ancestry carry a bounded SL3 record with an exact observed
  suffix and separate conservative ancestry; loading disarms and restores the
  suffix for that branch. SL2 remains readable; legacy snapshot ancestry and
  history before the observed suffix are unknown. Snapshot-relative interpreter
  recordings can pin cheat-derived starting ancestry without reapplying it, and
  retain exact source-bound timelines for subsequent applications; a protected-ROM
  synthetic state/clock test passed.
  Live frontend, Windows execution, broader provenance and backends remain
  open; see [save states](../save_states.md) and [cheats](../cheats.md).

- The explicitly requested [private debug-assets export](../private_debug_assets.md)
  builds a separate ignored Windows portable ZIP from the user's selected local
  catalog/saves/snapshots, verified source manifest and automatic workspace
  discovery of later saves, inputs, recordings and diagnostic support files.
  A searchable local index retains all source aliases; bounded root-level
  EUR/USA catalogs expose discovered compatible states without the slot limit.
  Default selection reduces numbered capture sequences to first/last points,
  preserving catalog masters, descriptive checkpoints and reproduction/report
  dependencies. Omissions are recorded; integral export and explicit kept
  intermediates remain available. Raw/preview core aliases share a catalog item.
  Separate standard/extended entry points produce distinctly named private ZIPs;
  extended includes all consecutive states. Both preserve original files on disk.
  The exported original collection also exposes loaded checkpoints and the EUR
  base while preserving the source catalog. Incomplete/experimental material and
  unidentified or damaged saves remain explicitly unvalidated/raw assets.
  ROM/BIOS, extracted datasets, generated/native code, caches, Wine profiles and
  prior exports remain excluded and omissions are inventoried; external roots
  require explicit selection. Ordinary release packages remain private-data-free.

- [Local artifact retention](LOCAL_ARTIFACTS.md#bounded-retention-policy) treats
  old datasets and isolated Wine prefixes as reviewable generated artifacts,
  not permanent inputs. Prefix cleanup must not follow Wine's links into host
  folders and requires host-visible or coordinated evidence that no user is
  active; a sandbox-only process listing is insufficient.
  New local validation uses `scripts/validation_unit.py`: success-only scratch
  retirement after PASS results and input guards, durable evidence, retained
  failure diagnostics and one coordinated Wine prefix. A closed final output
  pipe no longer changes a successful retirement receipt; host regressions remain
  pending. `--wine-host` runs native
  GUI drivers under that same lease across Wine children/restarts and final
  server drain; `--wine` retains direct Windows-command behavior. Keep one current dataset
  per ROM/profile and only explicitly needed comparison baselines; avoid full
  per-build payload snapshots. Legacy cleanup remains a separate reviewed action.
  Selective `--keep-path` retention keeps only named outputs in place; internal
  scratch hard links are accepted only when every inode name is owned. A launch
  check requires 5 GiB free plus declared peak growth (default 1 GiB); smaller
  budgets need a recorded exception. This is not a runtime quota or an automatic
  historical cleanup policy.
  Retained outputs now default to verified Zstandard cold archives; current
  inputs opt out with `--keep-hot REASON`. Declared archived inputs are restored
  at their original paths under a coordinated lease and retired after PASS;
  `scripts/cold_storage.py` also wraps legacy consumers and exposes explicit
  inspection/recovery. Historical packing requires reviewed completion and host
  activity evidence. Verified duplicate compressed payloads can share disk
  blocks locally at publication, during explicit compaction and at the initial
  low-space admission check. The [storage checklist](STORAGE_CHECKLIST.md)
  keeps current toolchains/dependencies available and failed diagnostics local.
  The explicitly configured Linux workstation keeps its root `target` and
  `out` on separate external ext4 images. UUID-scoped systemd activation
  preserves both repository paths and requires the external disk for their
  contents. Output reconnection after reboot remains untested. See the
  [mount and eject procedure](STORAGE_CHECKLIST.md#external-target-on-linux).
  `cold_storage.py batch --apply` discovers remaining eligible
  completed artifacts automatically, records exclusions/progress and skips
  cataloged paths on reruns; it does not rerun validation commands. Current,
  private, failed/suspended and explicitly hot scopes remain available.
  Individually reviewed completed cold archives can be offloaded to a mounted
  Linux volume while their catalog stays local; restore and verification require
  the matching volume. Native Windows and Docker external-volume use are unverified.
  Legacy artifacts without recognized success receipts can use automatic
  idle-history retention after 24 hours without mtime/ctime changes, with fresh
  host checks and preserved outcome metadata. This does not close failed or
  unfinished acceptance; `--completed-only` disables the fallback. Discovery
  reports progress and indexes the archive catalog.
  `scripts/linux/cold_storage_docker.sh` packages the same CLI for local Linux
  Docker Engine, preserving host PID visibility, identity, paths and the shared
  catalog; Docker Desktop, remote and rootless daemons are excluded.
  Native Windows archival remains a separate validation gate.
  The project [`ffta-cleanup`](../../.cursor/skills/ffta-cleanup/SKILL.md) skill
  routes requested maintenance through completed-only batches, current-resource
  exclusions, superseded-hot reviews and exact-inventory cache retirement.

- The desktop [Clan Atlas menu](../menu_clan_atlas.md) uses the existing native
  Canvas/tiny-skia fonts and the FFTA DE-ReBuild emblem with a permanent left sidebar (eight Game/eight Debug
  sections), fixed shell and internal list/detail scrolling. Legacy handlers,
  confirmations, DS/content selectors and 9/99 slots remain in use; the readonly
  operation and 28-task references do not execute CLI strings or future tools.
  DBG2-01..15 retain their completed status within their recorded scopes.
  `ff.percent` adds100..800% in20-point steps while preserving legacy
  `ff.speed`2/4/8. The rational frame batch clock preserves each complete guest
  frame/clock; fast audio uses fractional playback ratios. Menu-only shoulder
  chords preserve preferences and yield to binding capture/text editing.
  Debug UI is hidden by default (av.cfg debug=false). Up Up Down Down Left Left
  Right Right in the open menu reveals it and persists debug=true; direct config
  editing works on restart. Debug-only save options and planned controls are
  hidden too, while stored preferences and separate CLI/session guards remain.
  Capture/editors/dropdowns and pointer navigation cannot complete the sequence.
  Directions navigate; Confirm opens a pending value, Confirm applies and Cancel
  discards (AV, slots, catalog filters, host choices and input-device tabs).
  Left at the content edge reaches the sidebar; Right enters a section.
  The sidebar cursor has opaque brass fill/dark text/marker distinct from the
  active page. Hints and the menu binding follow the last intentional keyboard,
  mouse or controller activity, independently of the persisted gameplay profile;
  connected/unchanged held pads do not steal keyboard hints. Xbox labels follow
  the current shared controller-label policy. Keyboard hints show actual menu
  navigation rather than advertise nonexistent shoulder-key equivalents.
  Video exposes persisted menu.transparency0..1 (default0.1; explicit old values
  retained), affecting background fills while text, borders and previews retain their foreground.
  System persists menu.language by stable code (English default, Italian included).
  One JSON per language in crates/input-config/languages supplies code, native
  name and messages; builds discover/register/embed all files automatically.
  scripts/menu_language.py create/check supports new languages without Rust edits,
  with English fallback for missing keys and build-time metadata/template checks.
  Each menu owns its locale; the generated catalog translates native UI copy before
  layout while config tokens, bindings, imported content and diagnostic payloads
  retain their identity. ROM language is independent; see [menu localization](../menu_localization.md).
  Complete selected values are available through readonly Details/F1/R3;
  capture, editors, dropdowns and busy host owners keep priority. Native font
  scaling follows HD/4K, with readable nested catalog/selector/tool controls.
  Logical Fast Forward ON at100% still applies the selected FF audio mode.
  See the programmatic [migration inventory](MENU_ATLAS_INVENTORY.json).

- The [local report homepage](../report_home.md) is generated as ignored root
  `index.html`, indexing existing coverage/comparison/graphics/other HTML indices
  with search, filters, relative links and file modification dates. Reusable
  generator/template and Windows/Linux launchers are versioned; Docker launchers
  reuse the existing coverage image with readonly checkout/network disabled,
  without extraction or runtime builds. Regenerate after report changes; browser
  reload alone cannot discover new local files. Catalog presence/mtime does not
  establish report validity or new scene acceptance. The coverage shortcut prefers
  detailed local reports and falls back to the public summary. The template,
  generated group labels, search feedback and date presentation use English. Existing report
  titles and paths remain verbatim. All eight tracked runtime debug-report HTML
  templates use English fixed UI, including gameplay, issue, comparison and
  graphics views; source-generated metadata is audited separately.

- The [local cheat reference catalog](../cheats.md) lives in ignored root
  `cheats/`, with a Markdown index and provenance-preserving JSON export for
  future work. Third-party source collections and their derivatives stay local
  while redistribution permissions are unverified. Regions/device formats and
  source-specific master codes remain distinct; static preservation checks do
  not establish runtime compatibility. The readonly `debug-cheats` CLI builds a
  bounded in-memory index with ordered entries, source-specific assumed decoder
  plans and explicit unevaluated/unsupported/unverified compatibility. A separate
  Cheat view reuses the content selector for explicit import, search and details;
  a separate management view requires source selection and reviewed preview for
  guarded actions. Index assessment never applies an entry. Exact known EUR/USA
  ROM hashes now provide source-declared region comparisons without treating
  them as code verification; device version stays unknown. The public portable
  whitelist includes the guide, excludes catalog payloads and ignores imported
  `cheats/` folders. The isolated local channel and command console can select
  a catalog by ID and asynchronously refresh a pinned readonly snapshot, then
  query bounded pages and UTF-8 detail chunks while another job is pending.
  Source verification is at refresh, not continuously. Cheat execution and
  verification remain unfinished.

- The [integrated debug follow-up](DEBUG_TOOLS_V2_TODO.md) is in implementation.
  DBG2-27 is accepted for its selected evidence matrix with the user's waiver
  of native Windows execution; this is not a native Windows test result. Linux
  physical-controller navigation and selector confirm/cancel passed within the
  recorded limits. DBG2-28 is accepted for the documented guide and Linux
  package/compatibility checks, with the same Windows waiver; no release was
  published. DBG2-20 remains suspended.
  DBG2-24 provides [named bounded searches](../debug_probes.md#named-searches--dbg2-24) via the command console and debug-command. Definitions default to disabled; explicit runs support bounded counts/windows, a RAM guard and pause/capture/freeze actions. DBG2-24 is accepted in the recorded interpreter/Wine scope; broader platform and input validation remains DBG2-27.
  DBG2-25 adds [session-local pinned observations](../debug_probes.md#pinned-observations--dbg2-25) for registers, backing memory and authenticated EUR context fields. Samples retain sources and previous values; state restoration invalidates their context. The command console displays filtered changes and stale pins; native Windows and physical-controller coverage remain separate.
  DBG2-26 adds a bounded private [issue timeline](../debug_issues.md#timeline-and-selected-recipe--dbg2-26), bookmarks, selected recipe/checkpoint correlation and links to retained session reports. It records losses and does not infer causation; the copyable command reproduces the pinned replay rather than automatically running the selected recipe.
  DBG2-01 adds the readonly [operation contract](../debug_operations.md):
  `debug-operations list/show [--json]` initially inventories65operations/242
  parameters (67/250 after DBG2-02), current/planned menu routes, prerequisites/effects/results/caps,
  fixed/live menu bindings and remaining gaps. Stable IDs identify menu UI-trace
  actions and local-control pending/results without replacing existing handlers.
  DBG2-02 adds the readonly [content catalog](../debug_content.md), CLI
  debug-content scan/check and reusable bounded Index: declared app/portable or
  explicit roots,16content kinds, stable relative IDs, hashes/duplicate counts,
  availability and declared-only compatibility. 8roots/512entries/8192nodes/
  depth12/64MiBhash/8MiBmetadata, explicit truncation and stale/missing/type checks;
  listing never executes or replaces action preflight. Canonical parent/component
  guards also reject real Unix aliases hidden by Wine attributes. Wine synthetic
  9content+3registry tests/16CLI cases and real alias refusal pass without guest
  data/frames; nativeWindows/Linux runtime/controller checks remain unverified.
  DBG2-03 adds the reusable [internal selector](../debug_selector.md),
  explicit refresh/file/folder actions, stable guarded selection, Unicode search
  and controller keyboard, filters/favorites/recent/details and readonly snapshot
  preview. Wine GUI and simulated XInput pass; native platforms/physical pads
  remain unverified. Native-dialog return events are drained for400ms and two
  neutral polls after an observed synthetic Escape/resume regression; corrected
  GUI keeps full state/frame0/clock0 exact. DBG2-04 removes all3legacy
  frontend picker fallbacks; missing inputs open typed internal lists without
  automatic execution.12host input roles retain hashed/context-bound references
  and action rechecks; selected labels feed code tracing. Actual Wine GUI
  exercises missing/present/changed/incompatible routes and explicit dialog
  cancellation; runtime/library ABI remains worker preflight. Preparation of
  profiles/parameters is implemented by DBG2-05 via12tool drafts over shared
  CLI parsers, bounded scalar presets, readonly verification and unique pinned
  profile preparation with explicit execution. Exact menu/CLI parameter/result
  equivalence and controller punctuation are verified under Wine. Active UI
  preparation reads its own immutable source pins under its existing runtime
  lease; other active sources still refuse. DBG2-06 adds Scripts and tools with
  17typed input roles, declared homepage/campaign-report/artifact-preview adapters,
  explicit Python3.11+ selection, source/dependency hashes and cancellable capped
  process logs. Readonly status/inspect recipes and a separate bounded guest
  catalog link to the gameplay inspector without executing guest data. Typed
  recipes support pause, recent capture/report, issue report and guarded cheat
  operations and replay jobs with explicit same-runtime, worker-enforced frame caps. Typed
  recipe checkpoints can explicitly rebind a completed/unsent prefix to
  a new control run with an atomic guest-boundary guard and stable selected-input
  pins. Selection rechecks run outside the frontend thread; catalog indexes
  require a new refresh. New collectors may be
  started after recovery; recorded waits can continue under their original
  limits with a guarded last observation. Current servers attempt bounded,
  create-once per-step terminal receipts before publishing the shared mailbox;
  older runs can still use the mailbox. An exactly matching retained response
  can resolve a pending step without redispatch, including an attached wait
  when its original terminal completion time is available. An owned open UI
  trace can be snapshotted on normal close and restored at a matching guarded
  boundary; the report marks the session gap and the original time limit includes
  downtime. Missing or changed snapshots, open UI waits, other open collectors
  and unmatched requests remain outside this recovery path. Completed
  UI/audio/code/gameplay start/report pairs preserve their results without
  redispatch; report files remain external local artifacts. Linux
  isolated recipe-watch checks cover one audit-enabled read hit and default
  feature refusal. Explicitly concluded terminal recipe checkpoints require a reason
  to start a matching recipe in the same session; concluded campaign evidence
  remains governed by the separate campaign workflow. Linux
  synthetic checks and isolated Linux/Xvfb normal restarts, including a new UI
  collector/report, an interrupted wait and a retained terminal response with
  or without an attached wait,
  pass; focused Windows GNU/Wine tests cover those paths. Isolated EUR
  Wine/Xvfb normal restarts preserve a completed status step, recorded wait or
  synthetic catalog selection and execute the following frame once, under the
  runner's native-driver prefix lease. Status observations use the remaining original wait budget and remain
  cancellable in flight. CPU presentation followed GPU fallback. Native Windows,
  broader Wine wait/selection/collector coverage and context recovery remain open.
  The shared operation registry has 127 operations/412 parameters. DBG2-07 persists relative internal/explicit external choice pins and scoped
  selector/history state with bounded metadata, async readonly restoration,
  missing/changed explanations and guarded atomic saves. Wine reopens the same
  seed after a Unicode/spaced portable move from unrelated cwd with exact
  state/frame0; restoring favorites/recent never starts a tool. DBG2-08 adds
  the [common event schema](../debug_events.md): shared host order/session/IDs,
  request/job context and one frontend fanout into UI/recent. Collector-local
  aliases stay compatible; supported/partial/missing producers and guest sorted
  aggregates are explicit. DBG2-09 adds bounded semantic menu property diffs,
  stable item/field IDs, actual dropdown/editor/binding/feedback values and
  input/handler causes; queued mouse context and existing handler counts stay
  intact. Unchanged hover emits no changes. Raw Winit button/wheel/IME hooks
  complement mapped input; raw Gilrs/DirectInput remain absent. Broader runtime
  and tool lifecycle hooks now publish bounded correlated DBG2-10 events, with
  actual coverage and missing instrumentation declared; future cheat hooks remain
  reserved. Wine validates current Clan Atlas recording/step integration. DBG2-11
  adds the optional [live event console](../debug_events.md#finestra-eventi-live--dbg2-11):
  bounded independent rolling window, view-only freeze/filter, visible losses,
  explicit copy/export and configurable poll coalescing; supported source and
  guest-frame aggregation limits remain explicit. Wine GUI/input simulation passes;
  DBG2-12 limits producer work to 32 events per frontend tick with explicit drops,
  bounds retained/search data and shares immutable frozen entries; its Wine
  synthetic load and off/on state/clock comparison pass. Restored snapshots with
  channel taps disabled use faithful host audio/pacing without rewriting state;
  short Wine queue observations pass, native/audible coverage remains open.
  DBG2-13 has an accepted typed command parser and shared local-control adapter;
  DBG2-14's command panel is accepted in its Wine scope. Editor, history,
  selection, multiline clipboard, completion, focus and simulated controller
  checks pass. Wine verifies Cangjie composition and cancellation, Italian
  layout, CJK rendering, hide/reopen and missing-capability refusal. Wine also
  verifies CLI and console selection of synthetic replay profiles by ID without
  starting a replay; physical-input and broader platform checks remain open. See
  [the command operations](../debug_operations.md).
  A bounded Wine search also verifies targeted cancellation and a client/server
  deadline; terminal local-control replies no longer list the completed job as
  pending. Same-run explicit CLI and textual-console retries use bounded
  identity tracking; Wine confirms a console retry does not repeat a step.
  Mailbox inputs are atomically claimed before reading, so consuming an older
  request cannot remove a later publication; transient claim failures retry.
  Explicit authenticated content refresh and generation-checked paginated
  listing now allow Wine-tested ID selection without navigating the menu.
  The command panel shows verified session/ROM identity and throttled pending
  job parameters and progress; Wine verifies a search at minimum window size.
  Local parse, compatibility and availability failures now have distinct
  structured outcomes; transport failures do not claim delivery was prevented.
  The selected replay profile can be run in four modes through the shared
  command channel with worker progress, terminal result and request-ID cancel;
  Wine synthetic profiles verify routing and retry, while a deliberately slow
  synthetic child verifies supervisor cancellation and deadline handling. A
  separate Wine panel submission verifies replay and copied terminal JSON.
  DBG2-15's structured results and assistant procedures are accepted in the
  recorded Wine scope; the narrow console wraps recent results and shows sampled
  replay progress, which may lag the worker.
  The broader checklist specifies built-in selection of existing
  inputs/profiles/scripts with external file dialogs only from explicit buttons,
  editable tool parameters, optional live event and textual command consoles,
  shared menu/CLI/local-control operations and an isolated cheat menu grounded in
  the private CH catalog. EUR candidates remain unverified; decoding, mutation
  semantics and replay provenance are prerequisites. DBG01-22 remain closed;
  DBG2 implementation does not reopen unrelated runtime work.

- The desktop debug-tools checklist DBG-01…DBG-22 is complete within its declared
  scope. Start with the [common portable guide](../debug_tools.md): recording,
  reproducible bug context, two selected runtimes, uncovered ROM reads and
  reviewed cleanup. Bundles include an explicit public script/template/doc
  closure and per-payload manifest with empty Data; prefix-rejection checks and
  compiler path remapping prevent builder-home leakage in the selected DBG22
  archive. Runtime/PS/Bash/offline launchers retain logs. Wine integration,
  Linux-host offline tools and public PS7.4 mocks are verified separately;
  native Windows/PS5.1, recent native Linux runtime and physical hardware remain
  unverified. Preserved divergences do not become parity acceptance. Further
  work requires a concrete missing criterion or regression, not reopening the
  completed checklist. See the guide and individual records for exact limits.

- [Shared debugging tools](DEBUG_TOOLS_TODO.md) is the completed checklist with
  stable DBG-01..DBG-22 IDs, separate from DS scene cases. It inventories existing
  tooling before prioritizing shared menu/CLI diagnostics, isolated sessions,
  snapshot/input replay, bounded ROM audits, coverage linkage and first-divergence
  reports. Each item has dependencies and acceptance criteria. DBG-01 is now
  implemented as [session diagnosis](../debug_diagnostics.md): Debug > Copy
  diagnosis and read-only `recomp diagnose` share a versioned JSON collector,
  build/file identities, effective storage paths and actionable preflight errors.
  Report refresh is bounded/atomic; snapshot checks use a disposable machine,
  while the menu observes live bytes/frame/clock without modifying guest state.
  Wine validation covers the CLI and menu/clipboard; native Windows and Linux
  remain unverified. DBG-02 adds [isolated portable sessions](../debug_sessions.md)
  via Debug > Start/Close debug session and `debug-session create/open/inspect`.
  A separate copied runtime owns its ROM/seed/config/save/dataset/cache, relative
  immutable input pins and exclusive lease; inherited project write overrides
  are scrubbed. The normal window stays paused with unchanged progress while
  the copy runs; menu return, load/undo/restart/backups and relocation pass Wine
  checks. Default creation stops at eight retained sessions without deleting them.
  New versioned sessions expose selected debug artifacts while excluding local
  coordination leases from Git; existing sessions keep their original rules.
  DBG-03 adds the [shared save catalog](../debug_catalog.md): Debug > Debug
  catalog and `debug-catalog list/open/import` share region/status/kind/DS
  filters, recorded provenance/scope, file checksums and snapshot previews.
  Open creates a DBG-02 copy with a portable selected-entry catalog; import
  writes an exact checkpoint into a free isolated slot with Undo and explicit
  Load. DS/IN/GEN/variant identifiers stay distinct and recorded DS statuses
  are never promoted by checksum validation. DBG-04 adds
  [snapshot input recordings](../debug_recordings.md): menu Start/Stop and
  `debug-record start` capture exact initial state, explicit held keys at relative
  frame0, ordered input and a complete endpoint in a private session. Load/Undo
  load finish the capture and refuse the first rewind request. Incomplete or
  changed captures cannot pass `debug-record verify`; its bounded interpreter
  replay compares full serialized state/clock without a cartridge writer.
  Legacy RECOMP_RECORD_INPUT stays separate; its focused verifier stays interpreter
  only. DBG-05 adds [portable replay profiles](../debug_replays.md), CLI
  `debug-replay create/run/cancel` and menu Replay case/profile selection/cancel.
  Selected runtime, recording runtime, ROM/BIOS/dataset/input/endpoint identities
  stay distinct. A supervised worker uses no cartridge/slot/backup writer;
  progress/result JSON and exit codes separate pass, divergence, incompatible,
  timeout, interruption and worker failure. Replay never enables performance
  measurement or compiles a native translation. An explicit existing library is
  supported, but the old local EUR library shows a same-clock full-state
  divergence on DS20; its parity is not accepted or silently repaired here.
  DBG-06 adds [bounded ROM read audits](../debug_rom_audit.md), CLI
  `debug-rom-audit create/run/cancel` and menu Audit replay. Optional feature
  hooks retain old Capture/SiteCapture keys; the new thread-bound observer
  caps unique events and records actual typed/raw service plus interpreter
  scope. Presets, physical address filters and relative frame windows feed
  byte unions and identity-matched known-plan comparison, with explicit
  truncation, partial windows and uncovered hooks. Manifest reads share the
  existing 16 MiB project limit. Raw/typed DS20 replay preserves full state/clock;
  the two-frame inventory is12,416B with11,495B actually served typed using e76.
  Plan overlap and outside-plan reads do not establish new resources or DS
  acceptance. DBG-07 links those retained reports to the [ROM atlas](ROM_COVERAGE.md)
  with explicit readonly Docker inputs, per-audit selection, physical unions,
  resource/case/evidence drilldown and dated same-ROM generation comparisons.
  Positive-family extents, actual observed/Typed bytes and collector gaps remain
  distinct; imports never promote new DS acceptance.
  The [public coverage map](https://dragonautmk.github.io/FFTA-DE-ReBuild/development/rom-coverage/)
  publishes the committed `decomp` report through GitHub Pages. Its snapshot is
  regenerated locally; candidate code is not a function-matching metric. A
  searchable treemap presents data families by identified interval size and
  bounded evidence status; overlapping families are not ROM partitions.
  DBG-08 adds [trigger captures](../debug_captures.md), CLI debug-capture
  create/run/cancel and menu Capture on trigger, reusing isolated replay workers.
  Feature-gated first-hit observation covers authenticated resource source
  reads, verified conditional interpreter ROM instruction entry, or completed
  relative-frame events. It stops at the next safe completed-frame boundary,
  with explicit frame/timeout limits and distinct captured/not-reached outcomes.
  Bundles preserve executed origin/input buffers, identities, first-hit versus
  boundary metadata and a variant-only catalog; at most eight per profile,
  without overwriting earlier points or promoting DS status. Capture profiles
  are interpreter-only and separate from simultaneous audit inventories. Machine
  state/save/native ABI remain unchanged. Wine CLI/GUI/reload and raw DS20 checks
  pass; native platforms/controllers/typed dataset capture remain unverified.
  DBG-09 adds [first-difference comparisons](../debug_comparisons.md), CLI
  `debug-compare create/run/cancel` and menu Compare first difference. One worker
  steps two independent Machines from identical snapshot/input: interpreter/raw
  reference and interpreter/native candidate with optional authenticated dataset.
  Every completed frame compares full state, clock, central/wide buffers, OAM
  and exact audio bits/events. Readonly diagnostics name actual serialized CPU/
  Bus fields without changing save/native ABI. The first different boundary
  retains paired snapshots/images/audio and the prior matching point; matching
  or interrupted prefixes retain only metadata. Frames are bounded to 3,600 and
  reports to eight per profile. This is prefix evidence, separate from exact
  endpoint verification and instruction-level cause. The old native cache shows
  clock/r15 differences at frame1, with images/OAM/audio equal; its parity stays
  unaccepted. Wine CLI/GUI and offline browser checks pass without replacing
  normal runtimes; native platforms/controllers remain unverified.
  DBG-10 adds [controlled frame stepping](../debug_control.md) in isolated copies:
  F6 pause/resume, consumed F7/F8 one/ten-frame shortcuts, matching menu actions
  and acknowledged local `debug-control status/pause/step/resume` commands.
  `debug-session open DIR --paused` starts at the seed before any guest frame.
  Steps require pause, use neutral or explicit CLI keys and complete1..600frames
  before stopping; frame/clock/reason/remaining and readonly state hash are visible.
  Paused steps discard frontend audio, transitions invalidate DSP/queues and reset
  host pacing. Starting a separate replay is refused while a frame budget remains.
  Wine GUI/CLI proves exact menu/keyboard/CLI states and 22/80 frame recorded endpoints
  against continuous interpreter execution; native platforms/controllers/native
  stepping and physical listening remain unverified. No normal runtime replaced.
  DBG-11 adds [bounded interpreter probes and readonly inspection](../debug_probes.md):
  debug-control break/watch/inspect and menu Inspect PC / registers. PC/mode stops
  before an eligible interpreter step; read/write/value watch stops after the
  whole step including HLE/DMA/tick, excluding instruction fetches. Watch uses
  the audit feature; native searches are refused rather than claiming block-
  internal instruction granularity. Search is limited to5Msteps/600frames, neutral
  input and paused copies without recording/replay. Immutable buffer windows
  refuse IO/backup protocols and report registers, mirrors/physical ROM offsets,
  exact-buffer authenticated labels and source-plan owners, separate from typed
  consumption. No Machine/save/native ABI change. Local response outbox survives
  transient Windows replacement refusal without repeating the guest command.
  Wine tests/CLI/GUI verify PC and two IRQ accesses, readonly state preservation,
  default feature boundaries and interruption; native platforms/controllers and
  native search remain unverified or unsupported.
  DBG-12 adds the [offline graphics inspector](../debug_graphics.md), menu
  Capture graphics report and `debug-control graphics SESSION [--compare-last]`
  in idle paused isolated copies. At most eight private reports retain raw
  buffers, central/wide images, frontend CPU composition with/without UI and
  frozen BG/OBJ/OAM/palette/tile/window projections, without new snapshots or
  guest writes. Pixel attribution proves declared VRAM/palette backing only;
  final framebuffer winner, scanline history and ROM transfer source stay unknown.
  Previous same-session reports are hash-authenticated before raw byte deltas
  and paired images; different view/settings do not imply pixel alignment.
  DS20 frame22220 demonstrates wide-canvas padding versus actual UI bounds.
  Wine tests/CLI/GUI plus desktop/mobile browser checks preserve complete state,
  original inputs and normal runtimes; native platforms/controllers/native
  capture, other scenes and final GPU effects remain unverified.
  DBG-13 adds [menu/text/input diagnostics](../debug_ui.md), explicit Start/Save
  actions and `debug-control ui-start/ui-report`. Readonly `status.host_menu`
  identifies actual page/row/capture/dropdown geometry and option, avoiding
  assumptions about controller-selected tabs. A30s/1024event/600frame observer
  distinguishes physical keyboard/XInput samples, mapping, host dispatch,
  remapping/shortcut consumption and actual guest-frame latches. Disposable
  host-menu redraw records the existing font's advance/outline/width stop and
  canvas clip with identical observed/unobserved pixels; guest text stays unknown.
  At most8private reports and no guest mutation; a separate private UI trace
  snapshot is limited to guarded recipe recovery after normal close. Report
  presence is not replay/scene acceptance. Wine keyboard/autorepeat/simulated
  XInput and a closed2frame recorded CLI endpoint pass, with browser views and
  exact source-body preservation. Native platforms/physical pads and raw
  Gilrs/DirectInput/mouse stages remain unverified or uncovered. Homepage groups
  these reports separately; failed harness prefixes remain local diagnostics.
  DBG-14 adds [bounded audio diagnostics](../debug_audio.md): isolated Start/Save
  menu actions and debug-control audio-start/audio-report observe selected guest
  mixed/PSG/HLE/FIFO buffers before handoff and actual post-DSP/gain/native-format
  callback buffers. Producer decisions, mute/Fast, queue sizes and bounded reset
  contexts remain separate from physical delivery/listening, which is unknown.
  Preallocated callback storage performs no new IO/clock/allocation/lock; private
  WAV/raw/HTML/JSON output occurs outside its mutex. Limits 30s/180 frames/2 MiB per
  source, 3s/524288 callback values/512 blocks/64 resets/eight reports. Live reports
  identify ROM/BIOS/runtime/build, seed/session pins, effective dataset/input/AV
  and actual keys; no new snapshot. Offline debug-audio states compares exact
  selected buffers in existing same-frame snapshots without guest execution;
  exit0equal/2diverged/3incompatible, local lossy previews and raw exact bits.
  A retained mixed difference at frame8514 is localized without replay; Wine
  menu/CLI and a complete4frame recorded endpoint pass. Native platforms and
  hardware listening remain unverified; no new ROM/DS/native/performance claim.
  DBG-15 adds [bounded code/label/dispatch diagnostics](../debug_code.md),
  menu Start code trace / Save code report and debug-control code-start/code-report.
  Pre-dispatch PC/mode, current readonly ROM/RAM bytes and entry disassembly join
  strict same-ROM declared labels and actual Native/Missing/System/Hook choices;
  interpreter-selected execution remains distinct from native lookup failure.
  No-op specialization preserves normal/cost dispatch and no guest/save/native
  ABI changes. Filters cover address/mode/kind, limits30s/60frames/512events,
  eight private reports/2MiBJSON, no new snapshot or automatic overwrite/pruning.
  Native table keys prove selection only, not block extents or extracted-code
  percentages; file identity read at trace start is not loaded-memory identity.
  A retained native DS20 prefix shows real native-to-missing transitions with
  exact observed/unobserved state/count parity using the same old library,
  separate from interpreter/native correctness. Wine menu/CLI/foreign-label/
  recorded2frame endpoint and offline browser checks pass; native platforms,
  physical controllers and live native GUI capture remain unverified.
  DBG-16 adds [local issue reports](../debug_issues.md), menu Create issue report,
  standalone debug-report create and paused debug-control issue-report. Readonly
  profile/pin/input preflight and retained result/comparison metadata produce
  HTML/JSON, reviewable summary and private attachment links without replay,
  payload copies or sending. Eight folders/2MiBJSON with writer lock and no
  automatic overwrite/pruning; incompatible preflight still publishes a report.
  Summary separates recorded frames, selected window, completion and first
  difference/components. Relative PowerShell/POSIX launchers use the pinned
  runtime/profile after a whole-folder move; browser copies the current command
  and opens local folders. Shareable-candidate metadata still needs review of
  symptom/case; old result freshness/settings and loaded native compatibility
  are not certified by report presence. Wine moved-folder SH replay reaches an
  exact2frame endpoint; GUI report leaves guest state/clock intact and browser
  clipboard/folder/error/comparison checks pass. Native Windows/PowerShell runtime
  and Linux-native execution remain unverified; earlier acceptance stays closed.
  DBG-17 adds [bounded task/script/unit inspection](../debug_gameplay.md), menu
  Start task / script trace / Save gameplay report and gameplay-start/report.
  Exact EUR catalogs authenticate descriptor loadsites, primary/aux cursor/
  dispatch/advance points and narrow unit graphics/sprite fields. Per-field
  register/RAM/ROM backing provenance, signed cursors and sentinel/unknown values
  remain separate from projection links and typed service. Addresses identify
  observations, never persistent unit/allocator identities or global domain caps.
  Shared readonly code/gameplay entry collectors preserve the ordinary step loop;
  native interiors remain unobserved. Limits30s/60frames/512events/1MiB event
  bytes/eight2MiBJSON folders, no new snapshot or automatic pruning/overwrite.
  Same-interpreter observer parity plus Wine menu/CLI coexistence preserves
  complete state;70observed events reconstruct a two-frame task countdown.
  That window has no script events, without implying global non-use. Browser
  sequence/context/resource filtering passes; native platforms/live native
  gameplay and physical controllers remain unverified.
  DBG-18 adds [bounded session/artifact retention](../debug_artifacts.md):
  preview/apply/keep-selection with HTML/JSON byte estimates and per-operation
  receipts. Preserve all session inputs/proofs/errors/pinned runtimes/datasets;
  select only generated native libraries and existing explicit completed ROM
  disposable copies. New session manifest attests directory-v1 coordination;
  atomic directory leases span creation/runtime/cleanup and coverage cache
  generation/read/prune across Python/Wine/container namespaces. Active,
  interrupted, legacy/unattested, failed, linked/shared or unexpected scopes
  remain protected; nested activity protects the entire ROM unit. No automatic
  stale-lease reclamation. Explicit historical cache reads coordinate via
  detected layout or --cache-lease; Docker keeps dataset mounts readonly with
  a separate coordination-root mount. Cache pruning retains current generation
  and receipts, stopping at64receipts. Manager scopes/entries/leaf-file counts/
  JSON and existing capture limits remain bounded. Root/staged Docker Python
  imports are complete; an optional Git-enabled offline-tools image and logged
  Bash/PowerShell launchers are provided without a new Cargo/ROM build.
  Synthetic Python lifecycle/error/interruption/concurrency, affected Wine
  session/replay tests and real paused Windows/Python lease contention pass;
  Docker keep/apply/stale-plan/readonly-reader and browser checks pass.
  Native Windows/PowerShell, Linux-native GUI and physical controllers remain
  unverified. Original runtime/input/proof preservation is independently checked.
  DBG-19 adds [recent-event rolling context](../debug_recent.md): opt-in shared
  menu/CLI Start, Freeze/Save and observed-error autosave. Keep actual input,
  partial readonly UI/signature changes,16selected ROM read keys/frame and actual
  dispatch/error metadata within1.024events/256KiB (8KiB/event). Continue rolling
  past prefix time limits; evictions/drops/lifetime counters and effective window
  remain explicit. No continuous snapshots or guest state/ABI changes. Reads
  unavailable/disabled/collision differ from zero; sorted aggregates are not
  within-frame chronology, native internals remain unknown. Start/Save hash
  full state at explicit boundaries only. Eight private2MiBJSON folders;
  save failure retains frozen context, repeated Save returns published path.
  Wine synthetic million-event/controlled-error, actual menu/CLI after31s,
  two-frame observer full-state parity and default unavailable/browser checks
  pass. Native Windows/Linux GUI and physical controllers remain unverified.
  DBG-20 completes the existing [local file control channel](../debug_control.md)
  with separate status/cancel query lock/mailbox/result, leaving operational
  completion independent. Cancel targets the exact pending request; deadline
  and20..120000msclient timeout distinguish unacknowledged waits from frontend
  budget stop. Check expiry between existing frame/search ticks, never interrupt
  guest execution mid-call. Ready/results identify manifest hash/label/run/request;
  wrong sessions/IDs refuse. Shared Pause boundary handles cancellation, no
  networking service or normal-game channel. Structured outcomes cover local
  errors, cancelled/timeout/closed; closed status can remain unknown/null.
  Legacy requests without optional identity/deadline remain decodable, while
  current CLI requires new capabilities. Wine protocol/frontend and actual
  pending-step query/cancel/deadline/readonly capture pass; native platforms
  remain unverified. Clock changes affect server civil-time deadline; no hard
  interruption guarantee for blocked/synchronous operations.
  DBG-21 adds [targeted campaign selection/reporting](../debug_campaigns.md):
  explicit case/DS/family/transition filters, pinned profile/result/audit metadata,
  positive/negative/incompatible/not-executed and reused evidence. No default
  sweep or payload opening; zero selected-window reads never implies global
  feature non-use. One-case explicit dispatch authenticates runtime/profile,
  records intent and execs existing supervised replay; old declared/undeclared
  result requires reopening reason.32cases/eightoutputs/2MiBreport, strict bounded
  JSON, coordinated attested readers and legacy exclusion unknown. Logged host/
  Docker-report-only entry points, homepage and limits integrate without Rust
  changes/builds.23Python checks, public fake dispatch, actual readonly reuse of
  two retained DS20 proofs, Docker/browser pass; no new guest frames or old
  acceptance replay. Windows/PowerShell/real profile dispatch remain unverified
  in this unit; existing replay supervisor evidence is reused.
  EUR extraction retains priority,
  Godot stays deferred and performance measurement stays separate.

- [Godot frontend assessment](GODOT_FRONTEND_TODO.md) is planning only,
  explicitly deferred until ROM extraction is finished and the user selects
  development. No prototype remains. Machine is reusable as a library, but
  full native dispatch and application lifecycle are still private binary
  modules; a shared runtime boundary is a prerequisite for native frontend
  parity. Do not infer implementation approval from this deferred TODO.
  Editable asset formats, sequenced music, headless game rules and the first
  playable battle have a separate [engine rebuild TODO](ENGINE_REBUILD_TODO.md).

- The Wine 10 Bluetooth D-Bus assertion has an [opt-in local backport](ROM_DATA_VALIDATION.md#wine-bluetooth-d-bus-diagnostic):
  `s10dafvr` builds the corrected module and `25z4y70w` validates its leased
  wrapper and loader. The affected 600-frame scene is quiet; its split-trace
  parser failure is reconciled by `qxfzqz9z`. The installed system module still
  has the defect; physical Bluetooth and asynchronous property updates are
  unverified.

- The root Cargo workspace and `AndroidPort/` are separate trees. A root fix
  does not automatically update AndroidPort.
  Android Docker builds use `scripts/android/build_android_docker.py` (default
  maintained AndroidPort; `--project-dir .` explicitly selects root). The port
  keeps its Dockerfile/driver/exporter self-contained. Filtered public contexts,
  separate Cargo/Gradle/signing caches and APK/hash/test export avoid writing
  build intermediates into either checkout. The distributed preview can use a
  persistent private signing key via BuildKit secrets; see [Android Docker](../android_docker.md).
  The Android startup and pause menus display their APK version and build.
  A one-time [ADB migration helper](../../AndroidPort/scripts/migrate_legacy_saves.py)
  copies legacy preview saves with verified private backups; Android does not
  allow the new app to read the old app's private storage directly.
- `crates/recomp/src/play.rs` connects the desktop event loop, input, menu and
  presentation. `crates/menu` owns UI state and rendering; `crates/input-config`
  owns persisted bindings and combo capture/latching. `crates/screen` presents
  the framebuffer and UI layers.
- `crates/gba-core` implements the emulated machine. `crates/recomp-core` emits
  native code; TinyCC compiles it. Runtime execution can still use interpreter
  fallbacks. Inspect cache revision/ABI requirements when changing emission or
  guest semantics; a host-only overlay does not itself change the guest ABI.
- Desktop packaging covers Windows and Linux. The release profile uses thin
  LTO and 16 codegen units; the Cargo manifest is authoritative.
## Container builds

Native desktop packaging uses `scripts/build_desktop.py` through the Linux
wrapper or Windows `build-all.ps1 -SkipLinux -SkipAndroid`: Cargo JSON artifact
paths select the exact runtime/TinyCC directory, including custom target dirs.
Only Windows/Linux x86_64 executables are accepted. The all-platform Windows
script keeps its Linux/Android routes unless explicitly skipped. The Linux CI
uploads the actual `dist/FFTARecomp-linux-portable.tar.gz` and refuses empty
artifact output. Bundles and Docker contexts include Atlas/extended-save docs.

The Linux, Windows and coverage Dockerfiles use BuildKit's bundled frontend,
avoiding a separate Docker Hub `docker/dockerfile:1` fetch before compilation.
Standard Docker launchers keep the installed toolchains in recipe-tagged engine
images. Linux, extraction and coverage share one. Each desktop target cache
can restore one verified package for the exact sources, recipe and toolchain
image. Android separates Rust/TinyCC from Gradle and retains its signing cache.
Uncached dependencies need network access.
Desktop Docker stages refresh copied crate-file timestamps before using Cargo's
shared target cache, preventing stale reuse across older source snapshots;
coverage refreshes its archived sources. The host checkout is unaffected.

- `Dockerfile.linux` and `scripts/linux/build_linux_docker.sh` build Linux amd64 using
  Rust 1.100.0 / Debian Bookworm with ALSA/udev development dependencies inside
  the container. BuildKit caches Cargo/target separately from the host checkout.
  The scratch export stage writes only the portable tar.gz and BUILD-INFO.txt
  to `dist/docker-linux/`; runtime GUI/system libraries remain host dependencies.
  `.dockerignore` allows desktop build inputs and excludes game/personal data.
  Container export is gated by serial input/config, menu, core, runtime and
  screen suites; optional local-ROM/GPU cases remain separate. The exported
  runtime requires glibc 2.35 and previously passed a native Ubuntu Xvfb
  save/load/relocation check.
  Current optimized-renderer exports also pass an isolated cold-cache Xvfb
  load/Undo/reload/close check. Canonical dist exports include the retained
  renderer changes; validation records identify their checks and limits.
  Older-distro and physical-controller compatibility remain unverified.
  See [Docker workflow](../docker.md). Keep the direct Ubuntu-built archive
  distinct, and establish actual libc requirements for each build environment.

- `Dockerfile.windows` cross-compiles Windows GNU x86_64 with MinGW from the
  pinned Linux Rust base, builds TinyCC with distinct native/target compilers,
  and runs input/config, menu and runtime tests under container Wine.
  `scripts/windows/build_docker.ps1` defaults to Windows and also accepts
  `linux`, `android` and `all`. Android uses the maintained port's Python
  Docker launcher and signing cache. The combined build keeps separate export
  directories under a common root. Docker Desktop must use Linux containers.
  `scripts/linux/build_windows_docker.sh` offers the Windows target from Bash,
  retains output/errors under `target/build-logs/windows-*.log` and waits for
  Enter on interactive failure while preserving noninteractive exit status.
  `scripts/linux/build_android_docker.sh` invokes the maintained AndroidPort
  Docker driver with the same terminal acknowledgement and APK signing cache.
  The container selects C.UTF-8 before Wine starts and uses
  `scripts/windows/test_wine.py` to supply genuine Unix link fixtures to the
  existing negative content-index test; no test assertions are skipped.
  Export is `dist/docker-windows/`; it contains no game or personal data.
  Resource build scripts branch on Cargo's target OS rather than build-host cfg.
  The Windows builder reuses the pinned Rust image and copies its toolchain
  into Debian Trixie for MinGW 14 / Wine 10. Windows/Wine tests gate exports
  on serial core and screen suites as well as input/config, menu and runtime.
  Earlier packaged PE resource/import checks and a simulated-XInput portable
  save/load/move smoke also passed. PowerShell 7.4.6
  Linux mock-CLI validation passed; native Windows/Desktop/PowerShell 5.1 remain
  unverified. The current exported Windows runtime also matches the prior
  Windows and validated Linux replay on framebuffer/OAM, final machine state
  and counts under Wine. This is compatibility evidence, not native timing.

## Desktop behavior

- [Game data menu](../menu_clan_atlas.md): the desktop System menu has an
  asynchronous managed extraction with a phase indicator and logical file-size
  estimate, plus a default-off, next-launch ROM-plus-resources preference. The
  ROM remains required. Linux synthetic menu/size tests pass; a protected EUR
  ROM passes size/publication/reuse and a USA Xvfb run passes menu extraction
  and both startup modes. Native Windows remains unverified.

- [Fullscreen](../fullscreen.md): Video > Fullscreen (F11) persists default-off
  `video.fullscreen`, sharing startup/menu/shortcut requests and asynchronous
  reported-state reconciliation. Winit/WM restore normal placement/maximization;
  missing-monitor fallback keeps a usable window. Existing resize/cursor/presenter
  paths remain; no guest/audio/aspect/zoom/history change. Menu GPU/software
  presentation uses the completed canvas dimensions across concurrent resize,
  avoiding upload overflow and a fallback stride panic. Native28config/35menu/
 81runtime and Wine28/35/82 pass; physical/native Windows coverage stays open.

- [Audio controls](../audio_controls.md): Audio > Mute persists default-off
  `audio.mute` separately from Volume and temporary Fast Silent/fallback mute.
  Startup/live edits share audio configuration; source consumption continues
  while output gain slews to silence, retaining volume and timing. Timeline
  resets preserve user mute. Audio-only edits do not reset video history.
  Native27config/34menu/79runtime and Wine27/34/80 pass; hardware listening and
  native Windows remain unverified.

- Fast audio transitions invalidate callback DSP history as well as queues:
  host epoch resets DAC/sinc/FIFO/DC/crossfade state under the existing mutex,
  retaining filter tables and ramping new output through the volume slew.
  Pause discards pending output while preserving the Fast latch; device loss
  also discards Normal's backlog. Load/Undo retains stream recreation.
  Fast consumption now follows produced PCM pairs against device sample-clock
  progress with a common smoothed clock for faithful/PSG/HLE/FIFO, a60ms reserve
  after each callback and fractional sinc cutoff tables. Normal1x retains its
  DSP; explicit waiting/rebuffer telemetry prevents silence hiding starvation.
  Native74/Wine75runtime tests and72clock cases pass. Actual local4x CPU-limited
  battle gates pass357/359Faithful/Enhanced callbacks with no source holds,
  PSG/HLE empties, waiting/rebuffers or drops; consumption tracks~2.2x production
  and max estimated source queue stays~108ms. Under changing compilation load,
  recovery can still require silence; this is reported, not continuous playback
  proof during arbitrary stalls. Backend-buffered audio cannot be retracted;
  native Windows/hardware/event latency and audible quality remain open.
  Normal delayed1x now uses a preallocated512KiB/2second queue, replacing old
  audio with the latest250ms and a10ms stereo fade on overflow; no temporary
  file or callback I/O. Its menu states the delay, legacy config remains valid,
  and Enhanced configuration still uses faithful PCM for Normal. Native78/
  Wine79runtime and33menu checks pass; real Linux4x Normal callbacks stay
  below 131072 pairs through 10 resyncs per mode with no holds/over-period calls.
  The queue budget excludes backend buffering. See [Fast audio](../fast_forward_audio.md).

- The observed battle laws table and its HELP window use the existing centered
  Notice layer, including the selector/continuation sprites, independently of
  the action-menu split and any remaining HUD. Recognition checks the frame,
  rows and divider inside the existing ROM/terrain/action gate, not translated
  words. The host subtype resets per frame and is skipped in snapshots. Native
  and Windows/Wine suites, 72 private EUR reconstruction cases, 24 synthetic
  GPU/CPU modal cases and inspected frontend checks pass. Other layouts/USA,
  native Windows and exact original tutorial coverage remain open. See
  [laws layout](../ffta_laws_layout.md). Android additionally recognizes the
  user's multirow HELP snapshot; an exact local render and UI export pass, and
  the user confirms corrected phone rendering and direct exit after confirming
  the dialog. The separate Cancel action remains unverified interactively.

- Native UI capture skips per-pixel sorting/blending when no admitted UI BG or
  portrait can reach the texture, retaining a default destination write to clear
  stale pixels. Real UI keeps the full blend/world-target path. No persistent
  cache or state/translation ABI change. Native/Wine174 core checks and full
  replay/zoom6 equivalence pass; five pairs reduce headless work4.20% and complete
  native unpaced GUI work2.67% relative to panel-row classification. Worldmap and
  default GUI load/Undo/reload/close pass. Current local Docker exports include
  that stage:336Windows/Wine and337Linux tests passed (15optional ignored each),
  archive/privacy/DLL/GLIBC2.35 and actual cold-cache Linux portable GUI verified.
  Previous archives are preserved. This is not original rare-stall or native
  Windows performance evidence.

- Release desktop audio/presentation resources in `PlayApp::exiting`, before
  `EventLoop::run_app` consumes/drops the display connection. Release surfaces
  and their contexts before the window, including error exits. Holding them
  until PlayApp's later field destruction caused a reproducible Wayland/Mesa
  EGL SIGSEGV even when Vulkan rendered the game. Native Ubuntu 26.04 GNOME /
  AMD RADV close-event regression checks pass; see [portable notes](../portable.md).

- [Desktop portable editions](../portable.md): `portable.txt` beside the actual
  executable opts into shared `input_config::storage::portable_root()` resolution.
  Settings/labels use `Data/config`, native translations `Data/cache`, cartridge
  progress `Data/saves/ffta.sav`; backups and slots remain beside that save.
  No AppData ROM/settings/save-pointer fallback in this mode. The wrapper copies
  a first-launch selected ROM to `ffta.gba`. Explicit environment path overrides
  still apply. Move the entire folder while closed; paths are resolved afresh.
  `scripts/windows/package_ffta_windows.py` and Windows `build-all.ps1` create a portable
  ZIP by explicit file selection. Native Linux uses
  `scripts/linux/package_ffta_linux.sh` and the shared
  `scripts/package_ffta_portable.py --platform linux` for a tar.gz with executable
  modes preserved and `tcc/libtcc.so`. The current archive targets the Ubuntu
  26.04 x86_64 host; broad older-distro/Steam Deck compatibility is unverified.
  Existing installed behavior needs no marker;
  migration is an explicit copy, never a silent move of personal data.
- Developer `play --benchmark <config.toml>` restores a bounded snapshot/input
  replay with a scene label and warm-up exclusion. It reuses guest/UI/temporal/
  GPU presentation functions while disabling physical input, FPS HUD, audio
  callbacks and pacing, and skips cartridge discovery/backup/autosave/exit
  writes. Verify images/OAM and full state separately from timing. This is an
  unpaced GUI work benchmark; realtime input/audio/compositor performance and
  older-binary default-path overhead need distinct evidence. See the
  [measurement workflow](PERFORMANCE_WORKFLOW.md).
- With `FFTA_PROFILE=1`, normal-play audio callbacks have bounded wall-time
  observation under the existing mutex and phase-separated faithful holds/
  producer drops. No new callback lock, logs or allocation; clock reads stay
  off by default. Capture survives legacy counter resets and reports after
  stream teardown. The unpaced GUI benchmark does not run the callback.
  Optional `FFTA_AUDIO_PROFILE_FRAMES=START:END` now selects one traversal of
  producer-published guest frames. Load/Undo inside capture interrupts it;
  default-off and callback-free benchmarks ignore the window. Native/Wine
  boundary/restore/audio parity and actual archive GUI checks pass. Idle battle
  window measurements show sub-microsecond mutex p99, with no faithful holds or
  drops; lifecycle transitions can still produce holds. Enhanced source demand
  telemetry is now available as raw PSG/HLE/FIFO requests/empty reads plus
  configured-target totals under the same gate. Warm/unrouted consumers are
  separate, with no per-request counters in the default const specialization.
  Output/queue/interpolator parity tests pass, including Windows/Wine. Idle
  battle captures show no empty source reads; lifecycle transitions can still
  produce holds/empty reads. Current Docker exports pass341Wine/342Linux tests
  (15optional ignored each), archive compatibility/privacy and actual Linux
  cold-cache lifecycle/default-off/benchmark checks. Configured target is not
  audibility or live crossfade weight; CPAL0.16.0 ALSA can recover XRUNs without
  app errors. Independent local PipeWire observation now matches PID/client/
  stream/link/sink and verifies stable serials/sample cadence: no ERR increments
  in measured idle/pause/resume intervals, but sink baseline already1 and graph
  errors are not dedicated hardware XRUNs. No audio-policy change is justified
  by these idle-scene results; Windows/hardware/slow-scene attribution remains
  open. See the workflow.
- Successful host presentation intervals are available in normal play under
  `FFTA_PROFILE=1`, optionally scoped by `FFTA_PRESENT_PROFILE_FRAMES=START:END`.
  They reuse the FPS timestamp; no new clock/allocation off or benchmark capture.
  Lifecycle/configuration/backend boundaries create anchors; surface skips stay
  in success-to-success gaps. The pure range helper is shared with audio without
  changing its behavior. Native/Wine tests, local clock/audio/requested-VSync
  matrix, silent fallback and actual portable lifecycle/off/benchmark checks pass.
  Clock is already Linux/Windows default; local means~16.74ms versus audio batch
  cadence~42.67ms. This is host API cadence, not scanout or native Windows/physical
  high-Hz proof. Current Docker exports pass344Wine/345Linux tests (15optional
  ignored each), archive compatibility/privacy and cold-cache Linux GUI gates.
- GPU render-pass profiling is opt-in via `FFTA_PROFILE=1` plus
  `FFTA_GPU_TIMESTAMPS=1`. Request only supported timestamp queries, retry device
  creation without optional features if needed, and use three reusable readbacks
  with nonblocking polling and a 18000-submission cap. Results are asynchronous
  gameplay-pass durations, separate from CPU queue/acquire/present and scanout.
  Paused frames do not submit queries; shutdown reports pending results without
  waiting. Mapping/poll failures stop diagnostics, not normal rendering. See
  [measurement workflow](PERFORMANCE_WORKFLOW.md). Default rendering requests
  no timestamp features or resources.
- Surface acquisition timeouts skip a host presentation while retaining the GPU.
  Lost/Outdated reconfigure and retry once per call; three failed recovery calls
  trigger software fallback. Successful acquisition resets the budget; memory
  exhaustion/unknown errors fall back immediately. Zero-sized surfaces skip
  acquisition, and skipped frames do not increment FPS EXT. Event-loop pacing
  remains responsible for retries; no tight retry loop or per-frame error log.
  Pending Queue writes are tracked across UI updates and flushed once on skips
  with transfer-only submissions. This prevents unsubmitted staging growth while
  retaining revision caches; these submits do not count as EXT or GPU pass samples.
  Zero-sized frontend windows avoid GPU/UI preparation and software surfaces;
  benchmarks still fail on skipped presentations. A no-ROM lifecycle diagnostic
  lives in `crates/recomp/examples/presenter_skip_uploads.rs`. Its actual
  llvmpipe run completed 1200 batches/492 MB logical transfers with stable RSS
  between batches 600 and 1200, then resumed normal rendering. Current exports
  pass 333 Windows/Wine and 334 Linux tests (14 optional ignored each), archive
  compatibility/privacy checks and cold-cache Linux portable GUI load/Undo/
  reload/close. Observed X11 minimize/restore is covered separately below;
  Wayland/native Windows, monitor/device-loss cases remain open.
- `crates/recomp/examples/presenter_window_lifecycle.rs` exercises real WM
  minimize/restore, resize and VSync without ROM data. It uses the event loop,
  bounded phase deadlines and observed minimized state, then releases Presenter
  before window. Native X11 Openbox/llvmpipe passes three cycles, as does the
  unchanged Linux portable in battle. The example also passes under Wine10/
  Vulkan after disabling only Wine's failing D3D12 DLLs in an isolated prefix.
  Native X11 minimized sizes stayed nonzero (27 Presented); Wine exposed zero
  sizes (18 Presented/9 Skipped). Do not equate minimized state with zero size
  or assume every hidden window skips acquire. EXT still counts successful host
  presentations, not visible scanout. Pinned winit cannot observe/restore
  minimized state on Wayland; this diagnostic fails on unsupported state rather
  than treating it as a pass. Native Windows/Wayland minimize, monitor changes
  and runtime device loss are not covered by these results.
  The separate `--monitors` mode now covers two distinct virtual CRTC outputs
  and observed A/B/A/B/A transitions, monitor-relative resize and VSync checks.
  Xorg/dummy 1280x720/1280x960 with Openbox/llvmpipe Vulkan passes20 presentations
  on native Linux and Windows/Wine; independent positions confirm the moves.
  The unchanged Linux portable passes the same moves in battle plus Undo/reload/
  close, inspected captures and canonical hash checks. Xvfb RandR monitor areas
  alone do not establish this: pinned winit enumerates CRTC outputs. The dummy
  keyboard needs explicit evdev US setup for synthetic menu input. Physical
  screens, GPU/DPI/color transitions, hotplug and Wayland remain separate work.
- Presenter owns its Device and retains the first uncaptured GPU error or
  device-loss callback in Arc/OnceLock. A confirmed destruction regression could
  panic when new UI/framebuffer textures were created; callbacks now return the
  failure to the existing software fallback. Further UI/VSync work is rejected
  on that presenter. Local configuration scopes stay recoverable and do not
  poison this latch; normal checks do no allocation, GPU poll/wait or callback
  logging. The private ignored `device_loss_tests.rs` covers actual destroy with
  plain/cached/new UI/resize and software presentation. Native and Wine/Vulkan
  pass, including scope isolation and stable first-error behavior. It does not
  prove all spontaneous/asynchronous hardware-fault cases.
  Updated Docker exports pass333 Windows/Wine and334 Linux tests (15 optional
  ignored each), with this regression also explicitly run on native/Wine Vulkan.
  Archive source/doc/privacy/DLL/GLIBC checks and actual cold-cache Linux portable
  load/Undo/reload/close pass without unexpected fallback. Normal physical Radeon/
  Wayland replay preserves3530frame hashes, state/counts and clean close.
- Surface configuration is guarded separately from acquisition recovery.
  `configure_surface` in `crates/screen/src/present.rs` captures native wgpu
  validation/internal/out-of-memory errors with balanced device error scopes.
  Startup/resize/VSync/recovery failures return to existing software fallback;
  the VSync setter returns a Result and its menu caller discards a failed GPU
  presenter. Scope inspection uses the pinned native backend's ready futures,
  without a new GPU poll/readback wait. Normal unchanged frames skip it.
- A native UI output-comparison cache was rejected after five GUI A/B pairs.
  It cut logical upload bytes about 74% but added preparation work and showed no
  useful whole-cycle gain (+0.131109% median work time). Source/native binary
  were restored exactly, and existing FPS/LUT caching is retained. Do not
  reactivate that double-buffer comparison design for context recovery. A
  follow-up must eliminate packing work or have distinct measured evidence;
  see the [evaluation workflow](PERFORMANCE_WORKFLOW.md#rejected-native-ui-output-comparison-cache).
- Native UI packing now caches complete source/backing inputs and resolved
  mode/length/anchor parameters using safe exact field words. Identical inputs
  skip pure packing and GPU texture transfer; changes conservatively repack.
  Clear/load/Undo invalidates host snapshots/revisions, and FPS/native producers
  share process-unique tokens. World/background pixels, LUT and layout remain
  dynamic. The five-pair native unpaced replay improves median mean host work
  1.41%; this does not establish an AI-turn or native Windows speedup.
- Native UI worlds share a texture/upload only for the same immutable slice
  extent and dimensions within one presentation. Every unique world uploads
  again on the next call; changed source groups split handles before writes.
  Stats/FPS sources remain independent, layout/LUT/UI state stays per layer,
  and dimension changes rebind the world without discarding valid UI/LUT data.
  Five native unpaced pairs show 40.37% lower scheduled UI payload and 0.39%
  lower median mean work; no AI/native Windows speedup is established.
- The row-endpoint panel-bound scan is a test-only experiment. It preserves
  the full scan's results and reduces synthetic panel cost, but production
  integration was withheld after slower 3000-frame introductory A/B replays.
  Keep the current full scan until representative end-to-end benefit is shown;
  see the optional diagnostic in the performance measurement workflow.
- GPU UI layers retain LUT contents and skip identical uploads; FPS pixels use
  process-unique render revisions. Native UI uses complete packing-input keys;
  unversioned UI and world data still update normally. Resource recreation clears caches, and color comparison handles
  in-place changes. FIFO audio taps drain without discarding producer capacity;
  `FFTA_FRAME_PACING` is resolved at startup. See [FPS notes](../fps_overlay.md)
  and the performance TODO for remaining optimization work.
- [FPS overlay](../fps_overlay.md): Video > FPS counter; off/internal/external/
  both. Inline row help explains game/present counts and expected Fast divergence;
  the user confirms the report occurs only with Fast, consistent with the4:1
  live captures at4x and~59.7/59.7 after disabling it. No pacing change.
  INT measures completed guest frames per wall second; EXT measures host
  presentations, not display scanout. Configuration uses `video.fps` in
  `%APPDATA%\FFTARecomp\av.cfg` in installed Windows mode.
- [Menu shortcuts](../menu_shortcuts.md): configurable single controls/chords
  under Input > Keyboard, Mouse & Keyboard, or Gamepad > Open menu. Defaults
  Escape and Start+Back/Select. Escape remains a recovery shortcut; Guide/Mode
  works where exposed. Persistence uses `key.menu` and `pad.menu` in
  `%APPDATA%\FFTARecomp\input.cfg` in installed mode.
- Save resolution lives in `crates/recomp/src/save_path.rs`. `FFTA_SAVE_PATH`
  overrides the selected location. Windows remembers the shared save location
  under `%LOCALAPPDATA%\FFTARecomp\shared-save-path.txt`. Save files are raw
  cartridge `.sav` data (64 KiB for the tested EUR game), not emulator save
  states. Portability requires matching game edition/region and a tool/device
  that accepts that save format; no new conversion feature was implemented.

- Restored paused displays use the authoritative native 240×160 framebuffer
  centered with cleared margins. The wide scratch buffer has no serialized
  stride and cannot be interpreted with the current frontend zoom. Separate
  UI caches stay hidden until the next completed guest frame rebuilds them;
  preview generation does not advance the machine or change its snapshot format.
- [Extended saves](../extended_saves.md): Debug option defaults off and expands
  snapshot slots from 9 to 99 without deleting hidden files. When a configured
  private debug-save worktree is present, slots 10–99, numbered cartridge saves
  and backups use it; the normal save and snapshot slots 1–9 stay in place.
  Legacy files are copied without replacement and retained for review. Debug >
  Game saves selects 99 standard cartridge files: original slot 1,
  `-slot-02.sav` through `-slot-99.sav`. Copy protects confirmed replacements;
  switching validates/prepares boot, backs up target, flushes old source and
  updates active path before frontend reset. Empty targets use erased memory.
  Portable selection persists only a number; explicit FFTA_SAVE_PATH wins.
- [Save states](../save_states.md): pause menu > Save states, nine default controller-
  operated slots with embedded previews and in-menu overwrite/error feedback.
  Storage: `SaveStates/<ROM SHA-256>/slot-1.ffstate` through `slot-9.ffstate`,
  relative to the selected cartridge save directory. A new session starts at
  slot 1; Left/Right wraps between the nine or 99 enabled slots. Legacy raw states can be copied
  into an unused slot and loaded without an image until resaved.
  Files use `.ffstate`, carry ROM/BIOS identity and a versioned machine snapshot,
  and are separate from cartridge `.sav` files. Loading also rewinds cartridge
  memory, which normal autosave/exit later persists. Native translations and host
  resources are not stored; input recording must stop before loading.
  Undo last operation is one RAM-only session entry across all slots: undo save
  restores the previous file/preview (or an empty slot), undo load restores the
  pre-load machine. Failed operations preserve the entry; successful undo
  consumes it without redo. A detected externally changed/missing slot prevents
  undo save. Load and undo load both use the shared frontend restore reset.

- [Restart ROM](../restart_rom.md) in the pause menu flushes current cartridge
  memory and transactionally rebuilds the startup machine in the same window.
  It resets frontend timelines and slot Undo while preserving slot files and
  startup backups. Failed writes and active recording keep the paused session.
  Clean boot retains the current immutable decoded-resource owner without file
  I/O, shared with backup recovery.
  Deployment laws now recognize the distinct WIN0 compact table and WIN1 HELP
  from user slot3, keeping both columns/selector intact and HUD separate.

- [Cartridge save backups](../save_backups.md): the default-on **Automatic save
  backups** setting in Game > Saves controls new startup, numbered-slot selection
  and replacement copies; disabling it preserves existing restore copies and
  still loads the cartridge save. When enabled, two raw startup copies are kept.
  Primary-save backups stay under
  `SaveBackups/<save-filename>/` beside the save; numbered debug-save backups
  use the private debug root when available. If the primary and local backups
  are missing, earlier private copies are copied locally without deletion;
  existing local histories are not merged. The controller-operated Save backups
  menu restores a chosen copy. Sequence/hash
  filenames identify order and integrity. Restore prepares a clean boot from
  the session's startup snapshot before atomic file replacement, resets the
  machine and frontend, and clears save-state undo. It preserves both backup
  copies and the nine state slots. With automatic backups enabled, backup failure
  aborts before gameplay writes.
  Missing remembered/default primary files keep their recovery location when
  recognized backup copies are present, rather than selecting an unrelated save.

## Validation knowledge and remaining uncertainty

- [Debug save cases](debug%20saves.md) uses stable DS-01 through DS-26 IDs and
  distinguishes observed coverage from candidate snapshots and missing scenes.
  The ignored `saves/debug-cases/` collection follows the same slot numbers;
  its local catalog preserves source hashes and flags partial cases explicitly.
  Expanded imported sources and ordinary derived checkpoints live under ignored
  `debug_saves/ready/`, split by USA/EUR. IN source numbers belong to standard
  save selection; DS case numbers belong to snapshot selection. Its local
  catalog distinguishes wrapper region hints, verified runtime region, payload
  duplicates and untested internal game File No.2 entries. Original containers,
  converted SRAM, screenshots and snapshots remain outside Git/packages.
  Additional user snapshots retain their original bytes under descriptive
  ignored names; the local catalog records relocation, ROM/BIOS and proof scope.
  DS20 now has a verified EUR failed-dispatch return at slot20, with a nearer
  precursor at EUR65.
  User-supplied IN-04/EUR is available as standard Game saves slot4; its
  unchanged master/provenance live under ignored `debug_saves/user-supplied/`.
  It shares IN-04/USA bytes. EUR compatibility and the pre-final-battle movement
  trigger are user-reported; integrity/catalog checks pass, DS26 remains partial.
  Derived standards use GEN IDs:30/31 for map progress,33 for an ordinary
  Save Now suspended battle verified through Resume Battle. Retained masters
  live outside the working family in ignored `debug_saves/generated/`.
  NEW-32 is factory-empty memory for naming checkpoints: choose that standard
  slot before loading DS23, since snapshots also restore/flush cartridge memory.
  Snapshot slots51–64 are explicit variants, separate from stable DS IDs.
  Clan-threshold prizes and the originally slow enemy turn still require their
  own evidence; related mission rewards or a normal turn do not close them.
- [Desktop performance TODO](PERFORMANCE_TODO.md) tracks task completion separately
  from partial progress. Its first P0 tranche adds native Linux/Windows/Wine
  comparisons, optional final serialized-state verification, bounded headless
  frame-time capture and opt-in interactive CPU phase profiling, including
  separate CPU-side presenter setup/upload/acquire/encode/submit/present times. See the
  [measurement workflow](PERFORMANCE_WORKFLOW.md). These tools do not establish
  an AI-turn speedup; CPU submit timers alone do not measure GPU execution.
  Optional render-pass queries now provide a separate GPU series. The frontend fails before advancing
  temporal history on an exhausted frame guard; stats display separate native
  block/fallback-step counts rather than their mixed-unit percentage.
  Detailed PPU attribution and an observed enemy-activation replay are complete;
  reuse them through TASK_HANDOFF. Remaining P0 work includes the originally
  reported slow-turn scene, controlled realtime GUI overhead and broader
  hardware/native Windows coverage. Frame-window gating, raw enhanced source
  counters, local PipeWire ERR observation and presentation cadence are already
  implemented. They do not alone establish audible underruns or every hardware
  XRUN. The bounded
  unpaced replay mode now provides controlled work-overhead comparisons. Preserve completed recovery
  and allocation/upload substeps rather than restarting them. GPU LUT/temporal processing is conditional on
  measured cost; preserve per-guest-frame history and the CPU reference path.
  Guest AI/GPU or full-PPU rewrites are not the first-line approach.
- The observed enemy replay has a dispatch census distinct from introductory
  observer validation. Missing entries/guest cycles do not isolate host time.
  A pre-panel-cache native perf sample placed 31.52% of leaf samples in
  capture_dialogue_part and guided panel-membership caching below. Preserve
  direct lookup/interpreter hooks without specific evidence; do not reopen
  completed window caches or rejected selectors from this historical sample.
  Profiling binaries/logs are isolated; see the performance workflow.
- Extra immutable ROM seeds can preserve every image while changing audio state.
  The recorded18-seed coverage trial is rejected: first full-state difference
  at relative38/guest8514 affects mixed audio and HLE verification, with equal
  CPU/clock; the diagnostic reproduces both original final hashes. A ROM-free
  timer fixture also exposes mixed-output dependence on tick batch size. Event
  chronology now has a core correction with single-cycle/DMA/skip regressions:
  scheduled events are serviced before finishing a tick batch, and DMA steals
  extend CPU work without video reentry. Native/Wine179core and66native runtime
  checks pass;3530old frame/OAM/counts and native load/Undo/reload/close pass.
  Corrected extra-seed coverage still diverges in CPU/clock at212 and remains
  rejected. Timing/export gates for the core correction are tracked in the
  handoff; retain strict per-build full-state/audio checks. No schema/ABI change.
  Five pairs measure+0.066607ms (+1.157%) mean-work cost for correctness, not a
  speedup. Current Docker exports pass349Windows/Wine and350Linux tests,15optional
  ignored each; archive/compatibility and actual Linux cold-cache GUI/replay
  gates pass. Prior archives preserved; canonical native builds also updated.
- CPU PPU timing uses scoped thread-local capture outside machine/save state.
  `FFTA_PROFILE=1` includes scanline/zoom/core-remainder rows on desktop;
  `--ppu-profile` enables separate headless diagnostic runs after warm-up.
  Disabled entry points check capture state without reading a clock. Capture
  is bounded, incomplete frames are discarded and parallel zoom measures the
  caller's wall time including worker waits. No guest or translation ABI change.
- Native UI extraction caches window registers/vertical membership, modal flag
  and native origin only within one `capture_dialogue_part` call. WIN0 overrides
  WIN1, then OBJ window and outside; horizontal/vertical wrapping is unchanged.
  Values are reread on each call, so DMA/scanline changes and load/Undo need no
  persistent cache invalidation. No serialized guest state or ABI changes.
- Native panel area/banner rules are snapshotted per capture call and lazily
  evaluated once per eligible pixel across BG candidates. Missing bounds remain
  unevaluated under overriding banners or absent BGs. The uncached test policy
  and full state comparisons preserve clipping/blending/sort semantics. Native/
  Wine173core tests pass;3530frame/state parity includes zoom6. Five pairs show
  2.69% less core work and2.26% less complete unpaced GUI work on native Linux;
  worldmap/default GUI checks pass. No guest/cache ABI or Windows-speed claim.
  Final Docker335Wine/336Linux tests,15optionalignored, archive compatibility/
  privacy and cold-cache actual Linux portable GUI pass. Local dist is updated;
  prior archives preserved. Subsequent world-only pixel work is also retained
  and verified (see Desktop behavior); it is not a next candidate to repeat.
  PERF-03 correctness controls and PERF-08 CPU PPU reductions meet their TODO
  criteria. Remaining host cost or an open parent does not reopen closed trials.
- Native BG2/BG3 UI planes are prepared once per hardware scanline and borrowed
  by primary/extra and normal/backing extraction. Backing text filtering uses
  a private copy; Stats' zero mask uses transparent planes. Scratch lifetime
  ends at the scanline, so no cross-frame/write/restore invalidation is needed.
- Native UI rows with transparent text/backing and no portrait candidates clear
  their destination and bypass world-candidate sorting/blending. Allocation,
  anchor updates and capture-flag cleanup precede the check. Nonempty rows keep
  the full pixel loop; that loop is also the test-only const-generic reference.
  No hardware scanline, CPU step, guest cycle or interrupt is skipped.
- `FFTA_PPU_STAGES=1`, alongside the existing PPU profile, adds optional disjoint
  per-frame BG/OBJ/composition/UI capture/setup/residual totals. The flag is read
  at profiler creation; detailed clocks stay off otherwise. Nested UI preparation
  belongs to capture, and the totals partition scanline time. The comparison
  parser accepts older baselines without these optional rows and validates any
  supplied stage report. See the performance workflow for scope and overhead.
- Headless `runc --state` and the comparison script can resume desktop slots
  or legacy raw snapshots through the menu validator. Snapshots and cartridge
  `--sav` inputs are mutually exclusive. Replay length, input, zoom and warm-up
  use a relative origin while guest frame/clock values remain intact; existing
  no-snapshot replays retain boot origin zero. Comparisons check loaded machine
  identity and exact absolute frame ranges, and keep loading outside timing.
  Inputs and personal snapshots stay local and read-only. See the performance
  workflow for the diagnostic CLI and its remaining AI-scene coverage limits.
  To record from a supplied battle snapshot, use an isolated in-game suspend
  save, then resume during a new recording session; checkpoint saves are allowed
  while host loads remain prohibited. Rebase subsequent events to the checkpoint
  origin and visually verify the enemy action and the replay endpoint.
- `runc` guest-cycle profiling (`RECOMP_COST_FROM`) observes the shared native
  dispatch loop, preserving normal HLE/interpreter gates and strict fallback
  behavior. `COST_DISPATCH` separates native, missing, system and intentional
  hook dispatches. Its per-PC charged cycles are guest time, not host timings;
  keep the census disabled for timing comparisons. See the performance workflow.
- [Windows runtime performance](../windows_runtime_performance.md) documents
  the tested replay and matching framebuffer/OAM results. Timing improvements
  were measured under Wine, with environment lookup costs specific to that
  setup; they do not establish native Windows gains or AI-turn performance.
- Windows GNU tests and interactive FPS/menu checks ran through Wine. Menu
  gamepad smoke checks used a simulated XInput controller. Native Windows and
  physical controller coverage remain to be obtained.
- Check host load and the pinned CPU's SMT sibling before timing. VS Code npm
  discovery can follow ignored build/Wine test trees and saturate the host; the
  root Rust source tree has no npm manifest. See the performance workflow for
  the observed confounder and local workspace-only `npm.autoDetect` workaround.
  `.vscode/` remains ignored; no global editor settings are required.
- Some gba-core tests share display globals. Use serial execution for that
  suite; distinguish a baseline parallel failure from a regression.
- Optional TinyCC observer checks need its ELF relocatable object loader even
  for Windows. Record the backend and checks actually used.
- Keep test saves/config separate. Wine may replace APPDATA supplied by the
  caller; verify the effective location within the isolated prefix.
- Local `target/` and `dist/` files are ignored build artifacts, not portable
  prerequisites. Discover installed toolchains and rebuild when absent. Never
  include ROMs, saves, recordings or test controller DLLs in release archives.
  [Local artifact retention](LOCAL_ARTIFACTS.md) requires closing successful
  managed/native units with `scripts/local_artifacts.py complete`: retire only
  disposable interrupted/moved fixture copies after preservation/results, retain
  current required offline data and proof logs, and review superseded datasets
  and old test binaries under the bounded retention policy.
  Refuse links/private/tracked content. Historical mutable-output maps are not
  perpetual live-input requirements; cleanup receipts describe availability,
  without reopening completed proofs. Coverage Docker launchers keep two owned
  automatic cache generations after successful publication; explicit datasets
  remain untouched and read-only direct generation defaults to no eviction.

## Native UI coordinate policy

Native UI GPU draws now use cached RG32Uint axis maps computed with the existing
CPU pixel-centre/floor/clip/clamp formulas. This avoids backend-dependent float
reassociation selecting adjacent texels at fractional world boundaries. Keys
include exact layout/clip/view bits, world dimensions and the device limit;
resource recreation invalidates maps. Conservative source bounds use the exact
transparent-pixel predicate and integer-map-derived scissors. Invisible layers
still claim shared world sources. No guest timing, snapshot or zoom/FOV change.

Game UI layers also receive the current Grid parameters and share
`crates/screen/src/grid_filter.wgsl` with the world pass. Grid phase and
small-scale fade follow the UI's own layout/Size, not world zoom; the original
coordinate maps still define centre samples and transparent coverage. FPS
overlays explicitly opt out. Software fallback and the pause canvas remain
grid-free. See [dialogue layout](../dialogue_layout.md).

The explicit Radeon tests match CPU for fractional crops and 32 persistent-resource
zoom/resize/DPI states. The original table-only prototype regressed 4.17% and
was rejected; bounded rasterization plus the maps improves the five-pair native
unpaced replay median mean by 5.53%. World-map correctness, native GUI
load/Undo/reload/close and physical Radeon Wayland replay pass. Final exports pass 332 Windows/Wine and 333 Linux tests (14 optional ignored
each), archive privacy/integrity and PE/GLIBC compatibility checks. The actual
Linux archive passes cold-cache GUI load/Undo/reload/resume/close with inspected
captures. Evidence is tracked in the [record](../changes/2026-10-21-align-native-ui-sampling.json).
This is not an AI-turn or native Windows performance claim.

## Maintaining this knowledge

The [debugging model workflow](DEBUGGING_WORKFLOW.md), routed by AGENTS and
`ffta-debugging`, keeps GPT-6.1 Terra as the client-selected primary agent and
consults GPT-6.1 Sol for stalled diagnosis before Terra resumes implementation
and validation. Both require Extra High (`xhigh`) reasoning: Terra is set in
the client/CLI and Sol by an explicit delegation override. Model/effort
overrides require supported tools; the skill does not switch the primary
settings or resume paused work. Consultation evidence
and the return action belong to the selected task's handoff entry.

Platform-specific root-workspace scripts are grouped under `scripts/linux/`,
`scripts/windows/`, `scripts/android/` and `scripts/unix/`; shared tools remain
directly under `scripts/`, with tests under `scripts/tests/`. See the
[script directory guide](../../scripts/README.md). AndroidPort keeps its separate
script tree.

Follow [the memory workflow](MEMORY_WORKFLOW.md) and the local skills routed
from [AGENTS.md](../../AGENTS.md). Update this page when facts or decisions
change, rather than adding a second chronological log here. Unit reports
belong only in their feature document and change record.
