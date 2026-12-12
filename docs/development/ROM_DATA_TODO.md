<a id="todo--estrazione-rom-dati-decodificati-e-mod"></a>

# TODO — ROM extraction, decoded data and mods

Request updated October 22, 2026. **FEAT-04-ROM-DATA** is in progress;
inventory and initial contract are defined. Runtime migrations remain open.
Scope: desktop workspace, Windows as the primary validation platform; Linux as
an additional check. `AndroidPort/` requires separate work.

Completion reports recorded here until 2026-12-02 are frozen in
[ROM_DATA_TODO_COMPLETED.md](ROM_DATA_TODO_COMPLETED.md). This
file keeps the plan, open criteria and rules; record a finished unit in its
feature document and `docs/changes/` instead of adding a report here.

The [validation recovery checklist](ROM_DATA_VALIDATION_RECOVERY_TODO.md) tracks
skipped current-revision reruns, unproved scene/lifecycle criteria, recovered
storage failures and explicitly deferred platform checks. Use it to select a
bounded recovery under the [progress rules](#progress-rules).

The [Godot frontend](GODOT_FRONTEND_TODO.md) is only an assessment with its TODO
deferred until agreed extraction is complete. It is not a new execution step
of this TODO and must not be developed during data migration.

The future game rebuild uses the verified dataset as the source for editable
files, listenable music and a playable tactical encounter. [Engine rebuild TODO](ENGINE_REBUILD_TODO.md)

The [decompilation reference TODO](DECOMP_REFERENCE_TODO.md) maps a public USA
decompilation onto the EUR ROM as leads for naming and validating extracted data.

The [debug tools TODO](DEBUG_TOOLS_TODO.md) collects improvements for user and
assistant: case replay, read audits, divergence comparison and ROM coverage
links. It is a checklist selected as needed, not a new parallel campaign
mandatory for extraction.

<a id="obiettivo-e-ordine-di-lavoro"></a>

## Objective and work order

The main objective is to unpack the selected ROM into resource files, decode
them into usable formats and have the runtime read that data. The dataset is
prepared on first startup; later startups reuse the valid version. Mod support
and broader modifications follow.

Updated user priority: for now **do not measure performance regressions**;
optimization comes later. Do not start benchmarks, profiles or startup/RSS
campaigns, or compress or alter formats to satisfy old space budgets. Existing
measurements remain historical; they do not block functional work.
Updated regional priority: **focus on the European version**; new USA checks
remain open. Keep completed USA evidence as historical without repeating it
during this EUR phase.
Updated platform priority: **reduce tests and run them only on Wine**; mark new
Linux checks as pending. Completed Linux checks remain historical without
repeating them for new integrations. Equivalence evidence remains necessary,
including guest clock, actual file use and native/save/Load compatibility.
Updated extraction priority: **investigate complete resource banks and types**
through their original directories, readers and validated boundaries. Prefer
the largest source-backed banks still missing from the current dataset. Rank
them by distinct unowned payload bytes. Treat physical gaps as leads until
original readers establish the asset type and bounds, and account separately
for executable code and long homogeneous spans. Preserve aliases and existing
owners. Track unverified indirect callers and related banks in the recovery
checklist.

Order: **inventory → extraction and decoding → startup preparation → direct
consumption → verification → mods → extended changes**. Creating files the game
does not use does not satisfy the objective. Reconstructing a ROM from extracted
files alone may help comparison, but does not complete reading decoded data.

Files can be loaded at startup or before use, with an in-memory cache: “reading
from files” does not require disk access per pixel, audio sample or instruction.
Speed improvements remain to be measured.

### Optional investigation backlog

Record optional leads here with the affected task ID, supporting evidence and
the risk or prerequisite that would make them worth selecting. This backlog
confers no execution authority. Required but unproved criteria stay with their
original tasks and recovery entries.

<a id="punto-di-partenza-verificato-e-vincoli"></a>

## Verified starting point and constraints

- [play.rs](../../crates/recomp/src/play.rs) already reads the entire ROM with
  `std::fs::read` and passes it to the machine. In
  [mem.rs](../../crates/gba-core/src/mem.rs), `MemMap.rom` is a `Vec<u8>`;
  normal guest reads access that buffer in RAM.
- A ROM contains code, tables, pointers and resources that can be compressed or
  shared. It is not an archive with a filesystem to extract generically: formats
  and boundaries must be identified for each resource family.
- [ffta_rom.rs](../../crates/gba-core/src/ffta_rom.rs) recognizes EUR/USA
  profiles by exact hashes. [ensure_native](../../crates/recomp/src/main.rs) ties
  the translation cache to the image and other compilation parameters. Changing
  a declared hash alone does not make new data compatible.
- [Machine states](../../crates/gba-core/src/save_state.rs) and
  [desktop slots](../../crates/recomp/src/save_state.rs) use ROM identity. The
  new dataset must remain consistent with saves, load and Undo.
- Guest executable code and structures not yet migrated may require the original
  image. Completely removing the `.gba` dependency is a separate criterion to
  assess after inventorying those dependencies; it is not an automatic result of
  resource extraction.

<a id="romdata-01--inventario-e-contratto-dei-dati"></a>

## ROMDATA-01 — Data inventory and contract

**Dependencies:** none. **Priority:** mandatory first phase.

- [x] Inventory graphics, palettes, tiles/maps, sprites/animations, text, game
  tables and audio. For each family record format, compression, boundaries,
  pointers, cross-references, read routines and verification level. Distinguish
  static ROM data from dynamic RAM state.
- [ ] Verify EUR/USA and languages separately. Reuse existing readers as partial
  evidence; do not infer offsets by analogy alone.
- [x] Define stable resource IDs, versioned schema and manifest with source ROM
  hash, extractor/decoder version, files and content hashes, dependencies and
  coverage. Retain provenance from original intervals.
- [x] Choose a first family verifiable from extraction through the game, based
  on identified routines. Separate decoded content and necessary metadata: for
  example, one image does not preserve indexed palettes, priority, transparency
  and animations; PCM does not preserve audio sequencing.
- [x] Publish the migration matrix: for each family identify extractor, decoder,
  runtime reader, checks and remaining ROM dependencies.

**Closure:** contract and first family defined with evidence; still-unknown
families explicitly listed. Inventory is not complete migration.

<a id="romdata-02--estrattori-e-decoder"></a>

## ROMDATA-02 — Extractors and decoders

**Dependencies:** ROMDATA-01. Proceed by family without declaring the rest of
the catalog finished when the first prototype works.

- [x] Implement parsers with checks on lengths, offsets, pointers, decoded sizes
  and references; reject truncated or inconsistent input.
- [x] Extract and decode the first family in the agreed format, retaining
  information needed to reproduce original behavior. Unknown blocks may remain
  raw, marked as undecoded.
- [x] Make output deterministic and inspectable: same inputs and version produce
  equivalent manifest and data without absolute paths.
- [x] Verify with synthetic fixtures and local comparisons with the original
  decoder or data observed in game. Where the format permits, also verify
  roundtrip without requiring byte-identical compression when multiple encodings
  represent the same data.
- [ ] Extend extractors and decoders to other matrix families, recording
  supported content and limits for each.

**Closure per family:** correct decoded files, sufficient metadata and invalid
inputs handled. Exporting binary blocks alone is insufficient.

<a id="romdata-03--preparazione-automatica-e-riuso-allavvio"></a>

## ROMDATA-03 — Automatic preparation and reuse at startup

**Dependencies:** ROMDATA-02 for the first family.

- [x] Integrate preparation after ROM selection/verification and before game
  startup: extract when the dataset is missing or version changes; reuse when
  identity and contents are valid.
- [x] Define paths through existing installed/portable storage. Proposal to
  confirm: `Data/resources/<rom-hash>/<schema>/` in portable mode; follow
  [relocation rules](../portable.md). Keep regenerable base data, future user
  mods, native caches and saves separate.
- [x] Write to a temporary directory, validate and publish only a complete
  dataset; handle cancellation, insufficient space, concurrent startup and
  crash without replacing the last valid version with a partial result.
- [x] Show understandable progress and errors; support regeneration of missing/
  corrupted data from the source ROM without overwriting mods or saves.
- [x] Verify first startup, restart without re-extraction, ROM/region change,
  decoder update and portable-folder relocation. Define how to detect a changed
  source before reusing its dataset.

**Closure:** first startup prepares resources; subsequent starts reuse a valid
dataset. Extraction remains local and does not modify the source ROM.

<a id="romdata-04--uso-diretto-dei-dati-estratti-nel-runtime"></a>

## ROMDATA-04 — Direct runtime use of extracted data

**Dependencies:** ROMDATA-01/02/03. **Core of the main objective.**

- [x] Introduce resource access through IDs and typed structures, with loading/
  preloading from decoded files. Define memory budget, data lifetime and
  invalidation; avoid I/O in audio callbacks and per-pixel or per-instruction paths.
- [ ] For each family follow all consumers: translated native code, interpreter,
  CPU/DMA reads and host paths such as rendering and audio. Identify where the
  game requires raw bytes, decompresses, copies or interprets resources.
- [x] Connect the first family to the loader and replace consumption of the
  corresponding ROM resource with extracted data. If data must be transferred to
  guest RAM/VRAM, preserve it with correct layout, registers and observable
  effects; do not apply generic lookups to every bus read.
- [ ] When replacing guest routines, preserve cycles, IRQ, DMA, RNG and event
  order. Demonstrate how guest time is retained if decompression is moved earlier
  to extraction: skipping it without accounting for its effects is not equivalent.
- [x] Distinguish base ROM, dataset and compiled code identity. Review embedded
  constants, hooks and native caches: no library may reuse data or assumptions
  incompatible with the dataset actually loaded.
- [x] Add provenance diagnostics and use/fallback counters per family. In tests
  of migrated resources make access to the old path detectable; also verify
  missing files are not silently ignored in favor of the ROM.
- [ ] Progressively migrate all inventoried families. Record code, still-raw
  data and remaining ROM reads separately; temporary fallback preserves
  compatibility but leaves the corresponding migration open.

**Closure per family:** the game uses the decoded file and provenance is
verified. **Overall closure:** all data families planned in the matrix are
migrated and verified; justified exclusions are declared. One working example
is a partial delivery, not completion.

<a id="romdata-05--equivalenza-salvataggi-e-prestazioni"></a>

## ROMDATA-05 — Equivalence, saves and performance

**Dependencies:** each ROMDATA-04 integration, before normal enablement.

- [ ] Compare original and unmodified extracted dataset with the same input:
  guest state at end of frame, RNG, clock, RAM/VRAM/OAM, images and deterministic
  audio. Cover relevant intro, map, battle, menu and transitions; reuse valid
  existing evidence without confusing coverage with completeness.
- [ ] Verify native and interpreter paths, Fast, pause, load/Undo and backup
  restoration. Rebuild host resources and caches after loading without serializing
  pointers or duplicating all extracted files in machine states.
- [ ] Define identity and compatibility of `.ffstate` and `.sav`: the equivalent
  base dataset should preserve existing states where possible. If layout or
  semantics change, version and reject incompatible combinations before changing
  the machine or writing the save.
- [ ] **Deferred by the user:** separately measure initial extraction, startup with
  a ready dataset, disk space, RAM and frame/loading/audio times against the current
  in-memory path. Set regression limits before comparison. Also record a neutral
  or worse result: extraction does not prove a speedup.
- [ ] Verify native Windows; treat Windows/Wine and Linux as separate evidence.
  Update launcher/documentation/packager without including ROMs, extracted
  resources, personal saves or generated code in repositories and distributed packages.

**Main deliverable:** automatic extraction, startup reuse and direct consumption
verified for the stated matrix, equivalence without mods and remaining dependencies
documented. Cost measurements are deferred and do not block functional work. The
following mod phases do not block this deliverable.

**ROMDATA-05-BG-SCENES-COSTS partial:** full Linux/Wine parity on map 240,
battle/menu 3530 and transition 8476 frames; 53 BG reads in the transition. Five
Linux pairs pass the frame limits (+1.3600%/-0.6017% median mean), as do startup/
reuse and disk space. Peak RSS exceeds the 2MiB limit: +2864KiB median/+2944KiB
maximum. Result retained, no normal enablement. Attribution identifies TOML
preparation/parsing; alternate and inline TOML prototypes rejected. The JSON
prototype identified direct parsing with 22528B of heap; the subsequent revision
adopts readable standard JSON, verified in the runtime, following the updated user
preference below.
[Protocol and results](ROM_DATA_VALIDATION.md#bg-metadata-e3-results-and-rss-failure).
Completed scene/timing checks must not be repeated to reconstruct context; RSS,
BG GUI/archives and native Windows remain open.

<a id="romdata-06--mod-tramite-sostituzione-delle-risorse"></a>

## ROMDATA-06 — Mods through resource replacement

**Dependencies:** complete main ROMDATA-01…05 delivery.

User decision, December 12, 2026: modern asset formats come first. The
[asset pipeline checklist](ASSET_PIPELINE_TODO.md) orders that work and the mod steps (AP-7).

- [ ] Define a `mods/` directory in application storage and a versioned manifest
  with ID, version, compatible profiles/datasets, dependencies and replaced
  resources. Resolve relative paths within the package, with size and format
  limits; preserve user files during base regeneration.
- [ ] Define deterministic order and conflict handling. Validate overrides
  against the same base-resource contracts before game startup; show dependency/
  version errors instead of loading a partial combination.
- [ ] Add persistent enable/disable and indication of active mods. For the first
  version apply changes on session restart; hot reload is not required to
  complete initial support.
- [ ] Tie content hashes and mod order to caches and saves; isolate incompatible
  slots and protect original `.sav` files when a mod changes game data. Disabling
  mods must restore base resources.
- [ ] Test original/minimal mods for supported families, visible in-game change,
  conflicts, missing files and restoration. Distribute only original examples or
  descriptions/patches, not assets extracted from the user's ROM.

**Closure:** mods actually loaded through the resource path, reproducible
selection, recoverable base, compatibility and errors verified.

<a id="romdata-07--modifiche-estese-a-contenuti-e-logica"></a>

## ROMDATA-07 — Extended content and logic changes

**Dependencies:** ROMDATA-06 and verification of affected structures.

- [ ] Extend formats for longer text, new resources, maps, animations and gameplay
  tables, addressing ID, size, pointer and interface limits. Distinguish
  replacement of existing content from addition of new content.
- [ ] Design scripts, code patches and game rules separately: determine need for
  recompilation, ABI revision, cache invalidation and disabling incompatible
  hooks. A graphics override does not automatically enable logic changes.
- [ ] Define author tools and documentation, schema migrations and package
  validation; add original examples and relevant regressions.

**Closure:** every new capability has a contract, examples and verified
compatibility; unsupported changes are declared.

<a id="regole-di-avanzamento"></a>

## Progress rules

- Within the authorized scope and dependency order, prefer a unit that removes
  a concrete original-ROM data dependency, connects an extracted resource to
  actual runtime consumption, or unblocks a representative gameplay sequence.
  Prioritize inventory and source tracing when they unlock one of those results
  or address a concrete correctness risk.
- Select one exact deliverable in [TASK_HANDOFF.md](TASK_HANDOFF.md) before
  expensive work. Record its evidence, risks, stopping condition and the family
  or parent criteria still outside its scope. The [validation protocol](ROM_DATA_VALIDATION.md#risk-based-validation-for-new-work)
  guides the choice of checks and reuse of accepted evidence.
- Stop when the selected proof passes. Expand to further consumers, scenes,
  selectors or edge cases only to address a concrete correctness risk for the
  selected deliverable. If essential evidence is unavailable, record the missing
  proof and the prerequisite for obtaining it. Put optional leads in the
  [optional investigation backlog](#optional-investigation-backlog).
- Record the precise passes, partial scope, blockers and deferred work once:
  in the feature document and the change record, not in this file. Close
  only the verified criterion. Preserve original task IDs, source provenance,
  historical evidence and the parent criteria. Follow the
  [memory workflow](MEMORY_WORKFLOW.md#resume-and-repeat-decisions) for reopening
  rules and keep ROMs, extracted resources and personal evidence out of Git.

**ROMDATA-01-PALETTE-EFFECT-PROGRAM-PRODUCERS partial (2026-10-24):**
Initial path main 080d7d24→0814b9f8→callback 4 closed. Real palette task
080d7fac/public 080d8214-080d8234 distinguished from nearby task 080d79ac/79d0
(248 candidates, not palette). 308 direct BL; 285 exact argument expressions/
179 ROM programs. 3 lists with counts 3/3/2 and 8 rows 8B add 5 programs; 2 LDM/STM
copies of 3 words add 1. Retained R4 bridge reuses an already known root. Total
185 programs/1000 commands/16135 candidate B in 124 ranges + 64 list/24 stack =
16223B disjoint from 39 e45 owners. Header 6B (count u8), commands 6B/relative
u16 offset, direct versus queued color copy and minimum 1 sequence documented;
parameter lengths still need comparison with original Wine readers.
20 indexed producers now resolved as bounded projections from task ID/message
copies/constant stores/counted loops: 97 cells/388B, 45 programs added. Total
230 programs/1135 commands/18221 program B + 476 producer B = 18697B/165 ranges,
disjoint from 39 owners. Previous 185 records identical; 39bcc4 only 2 pointers,
null/scalar tail excluded. No new RAM cap/global domain/full physical extent. No
model/runtime/e46/guest/build/test; e45/USA e8-d7 unchanged. Closed proofs not repeated.

**ROMDATA-05-CONSTRUCTOR-ANIMATION-ORDINARY-POSITIVE partial EUR (2026-10-27).**
Passive Wine-only observer implemented and optional positive guard in validator
(seven lines; previous loop exact without guard). First warning-free Windows build;
four normal observations exit 0 but NEGATIVE: two movements 160/200 frames from
copied EUR 12006 checkpoint, delayed selection 160, confirmation 200 from new selection
state. Table 0/phases 0/lists unused, no full pair or positive fixture claimed.
84 guards/code/originals exact; previous normal provenance retained without 3530-frame
replay. No manual RAM/task/phase/ROM mutation. Flag setter 9D054/call 6 verified as
lead, normal action/semantics still to prove; no further blind route or forced flag.
Unit open, fixture/diagnostics retained; independent 371064 phase 0 source separate.
Linux/USA/native Windows/new 32:9 pending, no measurement.
[Evidence still open](../rom_data_obj.md#ordinary-constructor-animation-discovery-remains-partial).

E250 served 77 of the 80 sampled words; E254 subsequently serves the three
remaining words in switch arrays. See the [bounded Bank result](../rom_data_runtime.md#e254-bank-switch-destinations)
and its recovery checklist for readers, scene and platform gaps.

**ROMDATA-04-PARAMETER-RECORDS27-ORDINARY partial (2026-10-30), positive still to
obtain.** Passive observer 15 stats + module/optional 5-line guard; 589-source 8f0c02b7
warning-free/core-runtime 588 CLI unchanged/inverse preimages exact. Two normal Wine
captures on copies: R 12 GizaInfo 15050→15230/180f page 1/3 unchanged; A 12 at 1/161
WhiteFlowers dialogue 21889→22129/240f. All 15 counts 0: NEGATIVE bounds closed, no
positive suffix/positive CLI/full pair executed. 9 static windows/7 readonly snapshot
gates; accepted script directory/archive/events join identifies opcode 80 mode 2 in
programs 53/65/74/93/95, keys 56/68/77/96/98, events 216..220/params 116..120.
WhiteFlowers 58 param 0/program 163; stop further blind attempts in page or intro,
indirect calls/mode 0 override 0 not excluded. 130 guards 589 + 588 hashes/3 current
84 managed/originals retained, diagnostics kept/no full cleanup. Reuse SAME observer
and bd99 CLI/e89 dataset when relevant scene known; positive/full equivalence/global
extent/Linux-USA-native Windows/new 32:9/full TODO open/no metrics. Update to same unit:
eleven total normal captures, all 15 stats 0, no rebuild. New contexts SprohmInfo 180/
B 32/Nubswood cursor/travel 360 and CyrilPub 240+120; no mission selection inferred
from name or RNG resampling. Six authenticated snapshot gates do not prove liveness.
One neutral 1 Wine inspection/already compiled CLI/layout off exit 0 does not save/adopt
state; readonly framebuffer/UI 76800-pixel projections show only Gil, no readable choice.
233 guards 589 + 588 hashes/3 current 84 managed exact, first receipts retained. Blind
navigation stopped; positive ordinary still open, independent source contracts may
continue without repeating these captures.
[Status and evidence](../rom_data_gameplay.md#ordinary-sparse-parameter-record-reachability-remains-partial).

**ROMDATA-01-LOCALIZED-RAW-DYNAMIC-DOMAIN partial (2026-10-31).** Original callers
explicitly supply selectors 7, 8 and 9; two others read a live byte without a proven
limit. Six rows and five candidate prefixes cover 1.304 bytes without overlap with
e93 resources. No global limit, ordinary use or new runtime consumption is inferred
from static analysis alone. Subsequent model and integration are described below;
remaining domain and Linux/USA remain open.
[Details](../rom_data_ui_raw_transfers.md#bounded-dynamic-view-producer-discovery).

**ROMDATA-05-DYNAMIC-RAW-ORDINARY-REACHABILITY partial (2026-10-31).** Source
identifies guest gate `0200203d` and two callbacks that activate and deactivate it.
Fourteen EUR checkpoints show no ready selectors; an existing worldmap→Party→Unit
320-frame recording has no bus reads of the seven ranges or observed caller entries.
Native sampling may miss changes within blocks. No global absence is inferred:
positive ordinary use, state/clock comparison, global domain and Linux/USA/native
Windows remain open. No performance measurement.
[Evidence](../rom_data_ui_raw_transfers.md#ordinary-dynamic-reachability-investigation).

**ROMDATA-01-DYNAMIC-RAW-DISPATCH-LIFECYCLE partial EUR/Wine (2026-10-31).** The
dispatcher goes through callback `063878`, conditionally registered by flag `40h`
(bit 0 of `02001f78`); selection 2 can set it. One Wine observation of the existing
Area List/240-frame path reaches the comparison once, but shows neither an active bit
at sampled points nor bus reads of dynamic ranges. This is a bounded negative:
positive ordinary use, full comparison, global domain and Linux/USA checks remain
open; no performance measurement.
[Evidence and limits](../rom_data_ui_raw_transfers.md#dispatcher-lifecycle-and-area-list-observation).

**EUR e101-d100 progress (2026-10-31).** The attested compact OBJ projection is
published and checked with targeted Wine tests for sources, boundaries, transactional
loading and one original native/interpreter prefix. Production CLI, ordinary use,
unattested sequence 8, Linux and USA remain to verify. No performance measurement.
[Contract](../rom_data_obj.md#conditional-compact-obj-animation-source-at-6b9b80).

The e101-d100 production CLI passed creation, reuse and one Wine startup; ordinary
use of the new compact OBJ resource remains to be demonstrated.

**EUR e102-d101 progress (2026-10-31).** A second sparse compact OBJ bank is published
and checked on Wine for sources, boundaries, transactional loading and one native/
interpreter prefix. Production CLI, ordinary use, unattested entries, Linux and USA
remain to verify. No performance measurement.
[Contract](../rom_data_obj.md#conditional-compact-obj-animation-source-at-6c6460).

The e102-d101 production CLI passed creation, reuse and one Wine startup; ordinary
use of the second compact OBJ bank remains to be demonstrated.

**EUR e103-d102 progress (2026-10-31).** A third sparse compact OBJ bank, including
an empty list, is published and checked on Wine for sources, boundaries, transactional
loading and one native/interpreter prefix. CLI, ordinary use, unattested entries, Linux
and USA remain to verify. No performance measurement.
[Contract](../rom_data_obj.md#conditional-compact-obj-animation-source-at-6bf490).

The e103-d102 production CLI passed creation, reuse and one Wine startup; ordinary
use of the third compact OBJ bank remains to be demonstrated.
