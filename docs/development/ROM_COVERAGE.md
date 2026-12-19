<a id="mappa-della-copertura-rom"></a>

# ROM coverage map

The [public overview](rom-coverage/index.html) presents aggregate EUR coverage
figures. The full navigable map and JSON report normally appear under
`target/rom-coverage-local/`. That map includes address intervals, resource
references and optional audit details, and opens offline.

The family treemap sizes each rectangle by the union of that family's identified ROM intervals. Families can overlap, so their areas are not a partition or a percentage of the ROM. Green denotes bounded ordinary-use evidence, yellow denotes runtime availability without ordinary-use validation, and gray denotes source-only data. Search or filter by evidence, select a rectangle for its notes and links, then inspect its first interval on the offset map. These are data families, not decompiled functions or function-matching percentages.

The [public overview](https://dragonautmk.github.io/FFTA-DE-ReBuild/development/rom-coverage/) is published by GitHub Pages from the `/docs` folder on the `decomp` branch. Generate the detailed report locally, then run `python3 scripts/rom_coverage_public.py target/rom-coverage-local/coverage.json` to update the aggregate overview. Review the resulting public files before committing. Pages publishes the committed snapshot. Candidate code is not a percentage of functions decompiled or matched.

## Reference-derived code (opt-in layer)

`--reference-seeds FILE` (`-ReferenceSeedsPath` on Windows) adds Thumb entries
mapped from a reference project as a separate, labeled layer. The analyzer
runs again with the native seeds plus these entries. The extra code goes in
`reference_code_candidates` (and `reference_code_unclassified`, its part outside
every other layer). `code_candidates`, `unclassified` and the public overview stay
derived from native seeds only, and the report keeps only the list's digest and
counts. The list itself stays local: it comes from the read-only ffta-decomp map
(`scripts/decomp_reference_map.py --analyzer`, written to
`stage/decomp-reference/reference-seeds.txt`), which has no license.

Measured on 2026-12-08 with dataset e392-d391 (DREF-12):

| seed source | ROM entries | code bytes |
|---|---:|---:|
| retained native seeds (`code-seeds.json`, translation `ab7aa180…`) | 28,455 | 260,472 |
| current native translation (`e6e4a88f…`, see below) | 28,792 | 264,748 |
| retained seeds + reference | 28,625 | 268,424 |
| current translation + reference | 28,962 | 272,540 |

- **The current translation** was built with the v1.2.2 Linux `recomp` (`build --ram
  --gamedb gamedb.sqlite`, `RECOMP_EXHAUSTIVE=1`, as `play` builds its cache). Since
  v1.2.2 the translator crates have changed only in label data records, which stay
  outside seeds and the digest, and `gamedb.sqlite` is identical. Its 29,196 block
  symbols include every retained seed plus 337 more ROM entries.
- **None of the 170 reference entries** absent from the retained seeds is in the
  current translation either. The gap is not an artifact of the older seeds.
- **The committed seeds stay unchanged.** They also drive the public ByteMatch
  sample, so moving them to the current translation is a separate decision.
- **Many of these functions run.** In 120 random saved states (600 frames each),
  81 of the 170 were called. In one battle state, `recomp runc --record-labels`
  on the current translation recorded 27 of them among 650 interpreter-fallback
  ROM entries; they include the unit status-flag accessors (`080D1320`–`080D1740`,
  about 20,000 calls per 600 frames). So the reference entries are real, mostly
  untranslated code. Those 27 are now native translation hints for the EUR image
  (PERF-07-REFERENCE-ENTRIES); the committed seeds still exclude them.

## ByteMatch EUR pilot

The ByteMatch pilot compares one four-byte Thumb routine. The original code at
`0x08072338` loads the unsigned byte addressed by its argument and returns. Two
direct Thumb calls at `0x0806C6B4` and `0x0806CADC` confirm the entry point.
[The pilot source](../../matching/eur_pilot.c) is compiled separately for the
ARM7TDMI. This pilot's denominator is one routine and four code bytes.

Use the exact supported EU ROM and local `arm-none-eabi-gcc` and `objdiff-cli`
executables. The pilot has been checked with GCC 14.2.1 and objdiff 3.8.3.

```bash
python3 scripts/bytematch_report.py \
  --rom 'rom/1194 - Final Fantasy Tactics Advance (E)(Surplus).gba' \
  --output stage/bytematch/EUR-pilot/report.json
```

`--compiler` and `--objdiff` select explicit tool paths when needed. The script
checks the ROM hash and builds the reference object in a temporary directory.
Only the objdiff report JSON is written to the output path. The unit
`pilot/eur/load_byte` links to `matching/eur_pilot.c` in the report's source commit.

Publish only the JSON after the exact source used in the report is on GitHub.
Use the `EUR-pilot` version so the ByteMatch entry is scoped to the pilot.
Generate the report from that commit with the private ROM on the local machine.
Create an upload token in the project's ByteMatch Manage page and provide it
through `BYTEMATCH_TOKEN`. From the checkout of that published commit, run:

```bash
commit=$(git rev-parse HEAD)
report=stage/bytematch/EUR-pilot/report.json
printf 'Authorization: Bearer %s\n' "$BYTEMATCH_TOKEN" | curl --fail-with-body \
  --header @- --header 'Content-Type: application/json' --data-binary "@$report" \
  "https://bytematch.dev/api/v1/projects/DragonautMk/FFTA-DE-ReBuild/reports?version=EUR-pilot&commit=$commit"
```

The [ByteMatch upload guide](https://bytematch.dev/docs/getting-started#upload-api)
describes the private-build route. Keep the token, ROM and comparison objects
local. The [public JSON endpoint](https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild.json?version=EUR-pilot)
can confirm that the service received the report for the expected commit.

## ByteMatch EUR Thumb leaf sample

[EUR-Thumb-leaves](https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild/EUR-Thumb-leaves)
reports code matches for a subset of the original European ROM. Its denominator
covers single-block Thumb leaf routines with at least two direct Thumb calls and
a conventional return. This is a static sample of the European edition. The game
also has longer, branching and ARM routines outside this sample.

The generator authenticates the ROM and uses the committed
[code seeds](rom-coverage/code-seeds.json) to locate call blocks and their
fallthroughs. It checks the Thumb BL pair, the straight-line body and the return,
limits inspected blocks to 256 bytes, and excludes ambiguous instruction modes,
interior entries and overlapping literal pools. The pilot has separate documented
call sites. In objdiff every selected routine contributes its original code size.
The [pilot C source](../../matching/eur_pilot.c) is the comparison for its routine.
The other units contain original reference symbols with no comparison object.

Generate and inspect the JSON locally:

```bash
python3 scripts/bytematch_report.py --thumb-leaves \
  --rom 'rom/1194 - Final Fantasy Tactics Advance (E)(Surplus).gba' \
  --output stage/bytematch/EUR-Thumb-leaves/report.json
```

Compiler and objdiff paths can be supplied as for the pilot. Only report
metadata leaves the PC. The
[public JSON](https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild.json?version=EUR-Thumb-leaves)
exposes the report's revision, byte totals and function counts. Changes to the
committed seeds can change the sample size. The original one-function history
remains under `EUR-pilot`.

## ByteMatch EUR Thumb sample

`EUR-Thumb-sample` combines that leaf sample with six independently reconstructed
EUR routines listed in `scripts/match_eur_cancel_setter.py`. These routines have
their own matching C sources and are not restricted to leaf functions. The
selection is deliberately curated and is neither a complete inventory nor a
representative estimate of all game code. The older `EUR-Thumb-leaves` version
keeps its original scope and history.

For each added routine the generator preprocesses the published source with ARM
GCC, compiles it with agbcc and links it at its original address. It checks the
ROM hash, declared call and literal addresses, linked symbols, relocations,
literal values and nonoverlapping code boundaries. Objdiff receives temporary
relocatable Thumb objects made from the actual linked candidate instruction
bytes and the corresponding ROM bytes. Its matched counts must agree with an
independent exact byte comparison. A changed function can report a mismatch;
unsupported boundaries or changed literal pools fail the whole report instead
of publishing a false match. These local temporary objects and the ROM are not
part of the report.

To generate this sample locally, use the same ARM tools as above and a built
agbcc executable (the compiler and flags used for the six matches are described
in [battle rules](../battle_rules.md#matched-eur-figure-coordinate-setter)):

```bash
python3 scripts/bytematch_report.py --thumb-sample \
  --rom 'rom/1194 - Final Fantasy Tactics Advance (E)(Surplus).gba' \
  --compiler /path/to/arm-none-eabi-gcc --objdiff /path/to/objdiff-cli \
  --agbcc /path/to/agbcc --output stage/bytematch/EUR-Thumb-sample/report.json
```

The report links each candidate to its C source. The publisher retrieves the
pilot, all six candidate sources and the seed data from the same public commit
before it builds the report. It must not publish the report before that commit
is public. Adding another matching routine requires a reviewed routine entry,
source and corresponding validation; placing a C file in `matching/` alone
does not add it to the report.

After the first successful upload, select `EUR-Thumb-sample` as the project's
default version in ByteMatch's Manage page if the unversioned project page should
show it. Until then that page continues to show its previously selected version.

### Automatic publication on the local PC

The systemd user timer checks public `decomp` every 15 minutes while the user
service manager is running. It takes the C sources and seeds from that exact
commit and generates the `EUR-Thumb-sample` report with the local ROM and tools.
The timer records a commit for this version after ByteMatch accepts it and
retries a failed upload on the next check. After a period offline it uses the
latest published commit.

Install the [service](../../scripts/systemd/ffta-bytematch.service) and
[timer](../../scripts/systemd/ffta-bytematch.timer) in the systemd user unit
directory. A previously installed snapshot of the leaf publisher must also be
replaced with the current `bytematch_publish.py`, `bytematch_report.py`,
`bytematch_eur_leaves.py` and `match_eur_cancel_setter.py` together. Set the
following variables in
`~/.config/ffta-bytematch/settings` to the absolute paths on that PC. Quote
paths containing spaces.

```ini
FFTA_BYTEMATCH_SCRIPT=/path/to/scripts/bytematch_publish.py
FFTA_BYTEMATCH_ROM="/path/to/European ROM.gba"
FFTA_BYTEMATCH_COMPILER=/path/to/arm-none-eabi-gcc
FFTA_BYTEMATCH_OBJDIFF=/path/to/objdiff-cli
FFTA_BYTEMATCH_AGBCC=/path/to/agbcc
```

With `BYTEMATCH_TOKEN` set in the current terminal, create the encrypted
credential once and enable the timer.

```bash
install -d -m 700 ~/.config/ffta-bytematch
(umask 077 && printf '%s' "$BYTEMATCH_TOKEN" | systemd-creds encrypt --user \
  --name=bytematch.token - ~/.config/ffta-bytematch/token.cred)
systemctl --user daemon-reload
systemctl --user enable --now ffta-bytematch.timer
systemctl --user start ffta-bytematch.service
```

Use `journalctl --user -u ffta-bytematch.service -n 20` to check the latest
upload and `systemctl --user list-timers ffta-bytematch.timer` to check the
schedule.

## Current coverage snapshot

The **December 7, 2026 refresh** (COVERAGE-REFRESH-20261207) rebuilt the EUR dataset at extractor generation **e392-d391** from commit `b7cc9512` and published the minimal public summary in `docs/development/rom-coverage/`. ROM SHA-256 `8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632`, manifest `0de4fedad3c306f8ed0a484820101e2f2d921c59b060e4e39d47ad5bd40b7161`. All 185 resources and their ROM ranges were verified before the analysis; no audits were imported.

| Category | Bytes | Share | October 28 (e76-d75) |
|---|---:|---:|---:|
| Candidate code | 260,472 | **1.55%** | 1.55% |
| Identified data available to the runtime | 12,771,811 | **76.13%** | 61.54% |
| Ordinary resource extents | 12,769,898 | **76.11%** (44.90% on December 7) | — |
| Data shared by reference | 1,359,934 | 8.11% | 8.11% |
| Unclassified | 3,845,375 | **22.92%** | 37.27% |

- **Candidate code** still comes from the same 28,455 retained ROM entry points (404 RAM entries excluded). It is a static-analysis estimate, not executed code or completed decompilation, so new reverse-engineering notes do not move it.
- **Identified data** now spans **185 families** (68 in October), each hash-verified. On December 7 positive ordinary consumption was inherited only from the reviewed e61-d60 evidence (44 of 185 families).
- **December 10 review (ROMDATA-REVIEW-E392).** Linux `recomp runc --rom-data` runs of five ordinary save-state scenes on the same e392 dataset (IN-08 world map idle and menus, a battle start, the IN-19 shop and pub) showed positive decoded-resource reads for 37 more families, 3,257,435 source bytes; their evidence is now bound to the e392 hashes. **81 of 185 families** are ordinary-positive. Seven of them (`text.catalogs`, the OBJ/UI custom banks, OBJ animation banks and static lists, UI raw palettes and the M4A directory) had e61 evidence that no longer applied because their content grew. Limits: Linux only, scenes entered from save states, no Windows full-state pair ([record](../changes/2026-12-10-review-e392-ordinary-use.json)). A second pass (2500–3000 frames: IN-08 travel into a random battle, header-431 and DS-20 battles, the Royal Valley final slots, IN-07 and IN-13 after load) added 19 families, 224,723 source bytes, including encounter unit templates, script special poses, the compact OBJ catalogue and world roads: **100 of 185 families**. Still without reads: the alternate-battle unit OBJ bank (rare terrain condition), the generic/registry pose scripts and layered OBJ animations. The packed-source families (graphics banks, tilemap transfers, tone banks, small engine tables) had internal counters that the runtime never printed; `recomp --rom-data` now reports them at exit as `ROM_DATA_USE resource=<id> bus_reads=<guest bytes> host_reads=<host bytes>`, plus `graphics.tilemap-type3-transfers`. Rerunning the same 14 scenes bound 13 more families (638,737 B, including type-3 tilemap transfers and the physical unit/compact OBJ banks): **113 of 185 families** ([record](../changes/2026-12-10-report-packed-source-reads.json)). `text.short-strings` is verified-only at runtime and cannot show reads. Six later battle turns (judge actions, law violations) added five families (114,344 B, mainly `graphics.localized-obj-animation-banks`): **118 of 185**. The background-effect graphics (177 KB) are drawn only by event-script opcode 98 (`3acebc` record 98, handler `08127550` → `08130108` → task `0812f970`); none of 160 save states reaches it within 900 frames, nor the background screen bank tasks (`0812346c`, `08123fb8`). A linear walk of the relative script archive (`B946EC`) finds opcode 98 only in event scripts 105 (bank 34 slot 3, at `BA7354`) and 147 (bank 53 slot 1, at `BAC25C`); no mission event row (`71C760`, key at +1) names either, Event 105 runs in the main-story ending: from the user's final-battle snapshot, with phases 2 and 3 ended by zeroing enemy HP in the probe, the unmodified ending calls opcode 98 twelve times and `recomp runc --rom-data` reads `graphics.background-effect-graphics` and four pose families (390,564 B): **123 of 185 families** ([record](../changes/2026-12-10-final-battle-ending-reads.json)). Event 147 was not reached. On December 11 the half-submerged unit sprites (`graphics.unit-obj-alternate-battle`, 410,086 B) were read on water maps 143, 116 and 114, forced at battle load through the map setter `0801B270`; every injected battle had used map 40, which has no water: **124 of 185 families** ([record](../changes/2026-12-11-water-map-alternate-sprites.json)). Carbuncle (animation 71) spawns but never runs the background-screen-bank handler `08124234` (see below: it is an event task). Booting the IN-04 cartridge save through the title screen (Color Mode, Language, Load) bound five more families (30,170 B): **129 of 185**. The 56 families still without reads total about 204 KB, led by the background screen banks (72 KB) and the physical tone banks (58 KB). Audio is not the blocker: the guest mixer runs in `runc` (a cartridge-save boot read 6,999,335 bytes of `audio.m4a-tones`), but none of the 70 tone records that no sequence references was played in any scene. The Cadoan Card Keeper and Trade screens read `text.localized-inline-ui` (readers `0805A554`, `08055820`, `08055BD0`, `08055D24`) and `graphics.word-task-obj-animations`, and a fresh boot through New Game reaches the name-entry screen and reads `text.name-keyboard` (2,661 B in all): **132 of 185 families** ([record](../changes/2026-12-11-card-keeper-and-name-entry-reads.json)). `text.short-strings` adds no bytes: all 15,993 of its bytes are also owned by `text.catalogs`, which the runtime attaches whenever the catalogs are present. A function scan then mapped every code-area ROM word that points into a still-unread family to the functions that load it (235 functions), counted their calls over 160 saved states with the probe and ran the states with calls in `runc`: eight more families (17,529 B, including the localized layout tables and dynamic raw fragments at a battle start): **140 of 185 families** ([record](../changes/2026-12-11-function-scan-ordinary-reads.json)). Function calls overstate use (a per-frame task can hold the loading branch), so a probe read watch over the whole cartridge, filtered to the remaining source ranges, was run on the same states; the runtime confirmed seven more families (13,958 B), including the tilemap stream bank and the tilemap-transfer LZ77 inputs in the unmodified final-battle snapshot. These two report through `bank=tilemap-streams bound_source_bytes` and the `bound_lz77_*` fields of the transfer directory: **147 of 185 families** ([record](../changes/2026-12-11-read-watch-ordinary-reads.json)). Matching the remaining reader functions to the task callbacks of the primary task table (`3997b0`) and, through the animation ID at ability +0x14, to abilities, then casting those abilities from the final-battle snapshot with the caster's job and learned list set in RAM, bound four effect-animation families (3,020 B): **151 of 185 families** ([record](../changes/2026-12-11-cast-ability-animation-reads.json)). The background screen banks belong to event task 413 (handler `08124234`, descriptor `39a488`), which only event-script opcode 90 with parameter 51 creates, in events 1 and 2 (the new-game opening); Carbuncle never involved them. Redirecting one ordinary opcode-90 call of the final-battle ending to task 413 let `runc` read them with the direct rectangle directory and the screen-effect motion (75,627 B): **154 of 185 families** ([record](../changes/2026-12-11-background-screen-banks-task.json)). A fresh new game reached the snowball tutorial but blind inputs did not get through it to the opcode. The physical tone banks hold 70 instrument records that no sequence selects and eight samples only they use ([unused content](../rom_data_cut_content.md#unused-instruments-and-samples)); forcing the first music's VOICE byte at `081483ee` plays them and `runc` reads the samples from the extracted file: **155 of 185 families** ([record](../changes/2026-12-11-unused-instruments.json)). `text.short-strings` lies entirely inside `text.catalogs`, which serves its bytes; the runtime now keeps it as a byte-for-byte cross-check of the catalogs and the complete font, and ordinary menu, world-map and final-battle states read its tables, strings and glyphs with zero mismatching reads: **156 of 185 families**, no byte gain ([record](../changes/2026-12-11-short-strings-cross-check.json)). Seven more graphics families belong to boss and summon animations: tracing their source ranges through the animation task table at `3997b0` to ability animation IDs, then casting Azoth, Amber Gleam, Roulette and Fireshot from the final-battle snapshot, or forcing animations 218 and 307–309 (Doom Archer, Adrammelech, Mateus, Ultima) through the animation-ID getter at `080d08a6`, let `runc` read the screen-update tables, the screen-curve bank, three conditional compact OBJ animation sets and both Firaga banks: **163 of 185 families** ([record](../changes/2026-12-11-boss-animation-reads.json)). Three small tables have readers that already run in saved scenes but test a game state no save has; setting that one value in RAM (a constructor slot flag, a world-entry bit, the story byte `02002190`) let `runc` read the constructor animation, the world records and the selection weights: **166 of 185 families**. The sound driver's extended-command slots 0–7, 10 and 11 are never selected by any track ([unused content](../rom_data_cut_content.md#unused-sound-driver-extended-commands); [record](../changes/2026-12-11-forced-state-table-reads.json)). The same method read the shop's Trade Items parameters (five trade slots filled), law-set row 0 (story row byte set to 0) and the halfwords at `39a5c8` (unit flag `+0xED` bit 0x20): **169 of 185 families** ([record](../changes/2026-12-11-more-state-gated-tables.json)). Two more need no RAM change at all: the world-map Laws panel (L) reads the indexed UI tilemaps and the Card Keeper's Select help reads the bounded range lookup: **171 of 185 families** ([record](../changes/2026-12-11-laws-panel-and-card-help-reads.json)). Game mode 8 is the Clan menu (Start, Clan on the world map); opening it reads the full-screen map and a unit OBJ field table: **173 of 185 families** ([record](../changes/2026-12-11-clan-menu-reads.json)). The twenty-slot job lookup holds the monster jobs of the town Monster Bank (building 3 of script opcode 72); forcing that building when entering a Pub reads it from the bank's List: **174 of 185 families** ([record](../changes/2026-12-11-monster-bank-slot-job-reads.json)). On December 12 the judge status panel, Combo, Soil Evidence, Firaga and an enemy AI turn added six more: **180 of 185 families** ([record](../changes/2026-12-12-judge-combo-soil-steal-reads.json), which also lists why the last five have no ordinary read).
- **What the unclassified bytes are** (December 10 classification of the 24,289 unclassified intervals): 2.58 MB are 0xFF/0x00 padding, almost all in the two blocks from `0x08D9772C` to the end of the ROM; about 1.17 MB lie in the code area below `0x08150000` (untranslated code and in-function pools); only about 160 KB of non-padding bytes remain in the data area, in fragments of at most 4.5 KB. No large unidentified table is left; the remaining gain is in reviewing ordinary use of identified families.
- **Unclassified** is what remains after data, header and candidate code; it is not free space.

The categories **must not be added**: 24,120 B have multiple owner families and 100,630 B (0.60%) overlap code and data, up from 61,996 B as more data families were mapped. The 188 B technical header `0x4..0xc0` stays separate.

The October 28 DBG-07 snapshot (e76-d75, 68 families, 61.54% identified, 37.27% unclassified, three DS-20-EUR audits) is kept only as the comparison column above.

<a id="interpretazione-delle-prove"></a>

## Interpreting evidence

[evidence.json](rom-coverage/evidence.json) associates each family with versioned records and retains the limits on actually observed fields. Evidence may belong to earlier generations whose files were retained: a single session with every family active is not invented. New or changed files enter the map as authenticated, with ordinary evidence awaiting review; they do not block HTML updates. The registry retains hashes for both decoded files and source maps of the 56 reviewed e61 resources. For example, the 48 B template records 96 source B in one scene: these are rereads, not coverage of 96 distinct bytes. Decompressed outputs and encoded bytes also have different units and are not ROM coverage addends.

The map's blue layer represents **intervals of families with positive use**, not individual bytes read. Even when a family is positive, other records, fields or languages may remain open. Selection gates separately retain their targeted oracle (831 distinct field B on real source), subsequent runtime integration and new ordinary dispatch evidence of 1,000 frames (277 source B, first 26 physical records). The latter does not prove reads of all 1,024 B or all 64 records.

The sharing inventory is a minimum. Ownership overlaps among fonts, glyphs or OBJ banks are calculated separately; they do not by themselves establish how many consumers read them. Not all textual, dynamic and indirect references have been enumerated. The newer audio inventory remains limited to song/header and tone/wave links: it does not exhaust sequences, banks or other graphs. Blocks copied to RAM are not colored entirely as ROM code merely because their mixed container is known.

<a id="scene-letture-e-confronto-dbg-07"></a>

## Scenes, reads and comparison (DBG-07)

[DBG-06](../debug_rom_audit.md) `rom-audit.json` reports are imported explicitly; the private collection is not scanned and the game need not be rerun. Page checkboxes select audits to display, including individually to distinguish raw/typed or a truncated window. Clicking the map or jumping to an offset shows families, cell intervals, DS cases, historical evidence and links to audit identity/limits. The family column counts only bytes observed in the current selection.

Layers remain separate:

- `runtime_available`: authenticated intervals of resources available to the runtime;
- `ordinary_resource_extents`: whole families with historical positive evidence;
- `scene_observed`: physical union of reads retained in the selected audits;
- `scene_typed`, `scene_raw`, `scene_unclassified`: service declared by collectors;
- `scene_shared`: bytes observed by at least two **distinct DS cases**, not two runs of one case; `shared_references` continues to inventory static references;
- `scene_outside_identified`: reads outside identified data, including any overlap with candidate code, without inventing owners.

Unions deduplicate rereads, widths and mirrors. Bus/host, Typed/Raw, resources and scenes can overlap: do not add their counters. A filter intersecting a read retains the full width of the actual read. `ordinary_distinct_read_bytes` remains N/A: selected audits do not replace the missing inventory of old ordinary evidence.

The generator recomputes unions from events and verifies the ROM, schema, intervals, mirrors, collectors, filters, frames and request/drop arithmetic. It attributes reads to the **map manifest** intervals; a different known plan remains provenance only. If it matches, the generator also verifies declared intersections. The report hash identifies imported content; outcome and run are declared by the collector without retroactively authenticating a new scene acceptance. It embeds no events, game bytes or host paths in the result.

Limits: at most 32 reports, 32 MiB per file and 128 MiB total; audit schema 1, six known readers and at most 50,000 events per audit. **TRUNCATED** and **PARTIAL** remain visible even after successful replay. A complete window covers only the declared thread, collectors and filters: other host/HLE accesses, other threads, native constants, authentication reads and other paths listed in the report are missing. Interpreter fetches are excluded; PC context may be inherited from HLE/DMA. Absences, drops and missing hooks do not prove bytes were never read.

Each generation compares the previous `coverage.json` in the output. `--compare` / `-ComparePath` selects a different snapshot of the same ROM. The page shows dates, generations, commits, manifest and previous report hash, plus bytes added/removed per layer, even when the total is unchanged. A different audit selection is flagged: an observed delta is not extraction progress. An explicitly incompatible comparison fails and preserves the output; an uncomparable old output is flagged and replaced with a valid new snapshot. JSON uses **schema 3**.

Example (replace paths with your own reports):

```powershell
.\scripts\windows\rom_coverage_docker.ps1 `
  -AuditPath 'target/case-a/Data/config/replay/rom-audit.json','target/case-b/Data/config/replay/rom-audit.json' `
  -ComparePath 'target/previous-snapshot/coverage.json' -OpenReport
```

```bash
bash scripts/linux/rom_coverage_docker.sh \
  --audit target/case-a/Data/config/replay/rom-audit.json \
  --audit target/case-b/Data/config/replay/rom-audit.json \
  --compare target/previous-snapshot/coverage.json
```

Audits and comparison are mounted read-only at runtime and remain outside the Docker context. Host Python is unnecessary. Without these arguments the map is generated **without audits**: the old selection is not silently reused. To repeat a selection, pass the same reports again.

<a id="rigenerazione"></a>

## Regeneration

Docker avoids installing Python, Rust/Cargo or `nm` on the host. On Windows, start Docker Desktop with **Linux containers**, then in PowerShell:

```powershell
.\scripts\windows\rom_coverage_docker.ps1
```

On Linux, with Docker and Buildx:

```bash
bash scripts/linux/rom_coverage_docker.sh
```

If the Linux launcher's `target/` or its log directory is unavailable for
writing, the same command uses `out/rom-coverage/` inside the checkout. Open
`out/rom-coverage/report/index.html` for the map or `report/coverage.json`
under that same directory for the data. The log, temporary build context and
dataset cache also use the selected directory. The launcher prints the path
before starting Docker. Explicit `--output` and `--dataset` paths take
precedence. Once `target/` is writable, subsequent runs use it again.

Both use **`Dockerfile.coverage`**, with Git and Docker on the host. They prepare a temporary context with runtime sources from a **HEAD commit fixed at startup**, archived by Git, and current public tools/evidence. Uncommitted extraction changes are excluded from the build. The normal executable, host Cargo cache and extraction jobs are not modified. Archived sources receive new extraction timestamps to prevent a warm Cargo cache from reusing binaries built from different sources.

The archive also includes `scripts/` from the same commit: `recomp` embeds public tools and HTML templates using `include_bytes!`, so these files must be present **before** compilation. Current coverage tools are copied afterward, keeping runtime-embedded assets distinct from map generators. A runtime fix that is only local does not enter the build until committed.

The Dockerfile uses BuildKit's included frontend: it does not separately download `docker/dockerfile:1` from Docker Hub. This avoids the preliminary `failed to fetch anonymous token` frontend failure when Docker DNS cannot resolve. The build still requires networking/DNS for uncached Rust images, Debian packages and crates; report generation continues to use `--network none`. See [Docker troubleshooting](../docker.md#rom-coverage-atlas).

The default path needs only the **EUR ROM**: the container builds the CLI and analyzer, reads the revision from those same compiled sources, prepares the dataset and retains it under `target/rom-data/coverage/<SHA-ROM>/e<extractor>-d<decoder>/`. Subsequent runs authenticate and reuse it without rewriting it. A newly committed revision selects a new cache. Launchers pass `--cache-keep 2`: after successful publication they retain the current dataset and the most recent other generation for that ROM, removing superseded automatic caches. Explicit datasets remain intact. Direct Python leaves cleanup disabled (`--cache-keep 0`); a positive count can enable it. Failed cleanup does not invalidate an already published report. See [artifact retention](LOCAL_ARTIFACTS.md). No GUI, native translation or game is run. Python and Rust are unnecessary on the host. The old direct `Dockerfile.linux --target coverage` target remains a developer path using working-tree sources, without the two launchers' Git isolation.

The 28,455 entry points are versioned metadata, hash-bound to the ROM, retained list and cache from which they were extracted. **The old local `.dll` is no longer needed**. ROM and evidence are mounted read-only; only local cache and output folder are writable. Extracted assets stay outside the image and Git. Generation uses disabled networking; the first build may download dependencies. On Linux files belong to the calling user.

The normal output files are **`target/rom-coverage-local/index.html`** and **`coverage.json`**. The report and terminal show the regeneration time, commit, dataset generation and evidence date. The log compares counts with the previous report in the selected output directory, including small byte increments that percentage rounding can hide.

The checked-in snapshot was subsequently presented in English by translating only saved resource notes and limits. Its original `generated_at` and `evidence_sha256` continue to identify the source analysis; `presentation_translation` separately records the translation and translated evidence hash. Fifteen coverage-layer comparisons showed no changes. This presentation update did not read a ROM or dataset, execute the guest, or generate new analysis or acceptance. Since the translated evidence file has a different byte hash, a future regenerated report may report a metadata difference even with zero coverage-layer deltas.

Each launch normally retains its log in `build-logs/` under the selected
workspace. If log creation fails, the Bash launcher attempts a temporary log.
A validation error does not replace the existing report. On PowerShell,
`-OpenReport` opens the result in a browser with a versioned URL to request the
new copy:

```powershell
.\scripts\windows\rom_coverage_docker.ps1 -OpenReport
```

To use an existing dataset or separate output:

```powershell
.\scripts\windows\rom_coverage_docker.ps1 -DatasetDir 'D:\FFTA dati\e65' -OutputDir 'target/coverage-preview'
```

```bash
bash scripts/linux/rom_coverage_docker.sh --dataset '/dati/FFTA e65' --output target/coverage-preview
```

An explicit dataset remains read-only. A version different from the extractor is accepted as a **historical snapshot**, with a visible HTML and terminal warning. Omit `--dataset` / `-DatasetDir` to follow the current version. The ROM, decoded files and sources must still authenticate. `-RomPath`, `-EvidencePath` and `-OutputDir` correspond to `--rom`, `--evidence`, `--output`. `-TranslationPath` / `--translation` remains an optional check on the retained original ELF cache; it is not required for the normal path. All relative paths start at the project root. Spaces are supported; commas, double quotes and newlines are unsupported in mounts. Docker must be able to access host paths.

Developer alternative with Python 3.11+ and Rust/Cargo:

```sh
cargo build --release --locked --offline -p recomp-core --example rom_code_ranges
python3 scripts/rom_coverage.py \
  --rom 'rom/1194 - Final Fantasy Tactics Advance (E)(Surplus).gba' \
  --dataset 'target/rom-data/coverage/8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632/e65-d64' \
  --analyzer target/release/examples/rom_code_ranges \
  --output target/rom-coverage-local
python3 -m unittest discover -s scripts -p test_rom_coverage.py -v
```

A newly committed generation updates data automatically. Promoting ordinary-use evidence instead requires reviewing individual acceptances and explicitly updating `evidence.json`. The generator rejects ROMs, source hashes, decoded files or caches with a revision different from the extractor that must produce them. Retain the previous snapshot when comparing progress. Intervals use file offsets and exclusive ends `[start, end)`; add `0x08000000` for the first CPU mirror. Mirrors do not multiply ROM bytes.

Output contains metadata only. ROMs, saves, inputs, game images, decoded assets and generated code remain outside versioned files. No new benchmark, recording or accepted runtime test was repeated for the map. Report validation includes counts against an independent byte-set model, authenticated real generation and browser checks.

On 25 November 2026 the Linux fallback generated the EUR e333-d332 report in
`out/rom-coverage/report/` from commit `d5d54955`. It verified 156 resource
families. The HTML payload, JSON and manifest hash agree. The report uses the
e61-d60 review baseline, with 108 families awaiting review and no scene audits.
Ten mocked Docker launcher tests passed, followed by two focused checks after
the final path change.

The Docker path was verified with real e65 EUR extraction, comparison with the 61 already accepted files, reuse without writes and HTML/JSON regeneration. Tests cover new/historical generations, resources awaiting review, source-only migration, Git isolation, timestamps, preserving reports on error and independent counts. The PowerShell launcher was verified with mocked Docker on Linux; native Windows/PowerShell 5.1/Docker Desktop remain untested directly.

DBG-07 was verified with 26 generator/import tests, eight Bash tests and 12 PowerShell 7.4 checks in a container (mocked Docker), real Docker import of retained audits, rejection of incorrect identities and 1400/620 px browser checks. The e76 dataset and audits remain read-only; no scenes were rerun. Native Windows/PowerShell 5.1/Docker Desktop remain to be tested.
