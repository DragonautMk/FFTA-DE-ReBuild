# TODO — USA decompilation as an EUR reference

Request of 2026-12-04: use the public
[ffta-decomp](https://github.com/charlie-troy/ffta-decomp) project to save
analysis time on the **EUR** ROM, which this project targets.

The [second reference plan](FFTADECOMP_EUR_PLAN.md) covers shubshub/fftadecomp
separately. The results below belong to charlie-troy/ffta-decomp.

## Rules

- The reference repository has **no license**. Keep it as a local clone outside
  this repository (for example `~/Work/reference/ffta-decomp`). Do not copy its
  code, assembly, documentation or data files into the repository.
- Its claims are USA rev 0 addresses (SHA-1 `4ac05441…`). Use them as leads:
  each fact enters our code or documentation only after our own tool or test
  re-derives it on the EUR ROM.
- `scripts/decomp_reference_map.py` reads the clone, the USA ROM and the EUR ROM
  and writes only addresses, sizes, methods and counts. Keep its report under
  `stage/decomp-reference/`. It needs no build, Wine or dataset and runs in about 1 s.
  `--analyzer stage/cargo-host/release/examples/rom_code_ranges` (built with
  `cargo build --release --locked -p recomp-core --example rom_code_ranges`, about 40 s)
  adds the seed measurement. `--labels stage/decomp-reference/debug-labels.toml` writes
  gba-labels v2 for the debug tools: copy it to `Data/config/debug-labels.toml` (or select
  it in the debug GUI) and Inspect and code traces name the 207 mapped Thumb functions;
  Inspect also names the 9 literal-confirmed RAM symbols (`[[data]]`, start byte only).
  Names keep the USA identity (`usa_sub_XXXXXXXX`); reference functions carry their
  byte-matched end, probed asm addresses none. Do not install it as `<rom>.labels.toml`
  unless the translation should also take these entries as seeds (DREF-12).

```bash
python3 scripts/decomp_reference_map.py --decomp ~/Work/reference/ffta-decomp \
  --usa 'rom/Final Fantasy Tactics Advance (U)(Eurasia).gba' \
  --eur 'rom/1194 - Final Fantasy Tactics Advance (E)(Surplus).gba' \
  --output stage/decomp-reference/eur-map.json [--dataset DIR] [--table NAME=ADDR:STRIDE:COUNT]
```

## Verified mapping (reference commit f072a1f, 2026-12-04)

Functions are matched by exact bytes, then with BL pairs and literal-pool words
ignored, then through their callers (DREF-03). Tables are matched with pointer words ignored, and their pointers must
move by a single delta.

| Reference item | EUR result | Our owner |
|---|---|---|
| 173 byte-matched C functions | all unique: 166 exact, 2 masked, 5 through callers | — |
| Code shift USA→EUR | +14932 for 93 functions; also +14680, +100, +236, +15120, +4464 | — |
| 45 named ROM addresses (asm and driver) | all unique: 21 exact, 19 masked, 5 through callers | — |
| MPlay table, 3 × 12 B | `0814F51C`, exact | `audio_directory::PLAYER_OFFSET` |
| Song table, 640 × 8 B | `0814F540`, all pointers +14840 | `audio_directory::DIRECTORY_OFFSET` |
| Ability table, 347 × 28 B | `08710E04`, 346 identical records (289 differs) | `metadata28::SOURCE` |
| Job table, 116 × 52 B | `086E5464`, exact | `metadata52::SOURCE_OFFSET` |
| Item table, 376 × 32 B | `086E0BD0`, exact | `items::SOURCE_OFFSET` |
| Mission table, 512 × 70 B | `08713B3C`, exact | `mission_records70::SOURCE` |
| Map table, 162 × 88 B | `087662A8`, exact | `bg_descriptors`, `runtime::background` |
| Eight USA text pointer tables | paired by content with EUR selectors; one shared index space, language 0 is English | `text_roots` ([table](../rom_data_text.md#usa-reference-text-tables-and-eur-selectors)) |
| RAM symbols, including the RNG state `030034B0` | same addresses in EUR (literal slots, no conflicts) | — |

All seven data tables found are already extracted at the same EUR offsets.
The decompilation therefore confirms those owners independently. What it adds
is meaning: field names for catalogs we only describe structurally, and code
and RAM addresses. Of the 198 mapped Thumb function entries, 163 are not in the committed
`code-seeds.json` (DREF-08).

## Checklist

- [x] DREF-01 Read-only USA→EUR mapper with exact, masked, pointer-relocated
  and literal-slot methods, synthetic tests and no copied reference content.
- [x] DREF-02 Map the documented ability, job, item, mission and map tables and
  the audio tables to EUR and find their current owners.
- [x] DREF-03 Map the remaining 5 functions and 5 named addresses. Each USA BL to an
  unmapped entry gives a ±24-byte caller window (BL pairs and literals masked). A
  window that occurs once in EUR names the target through its own BL, and only
  unanimous votes are accepted. All 10 resolve, with 1–25 agreeing callers each and no
  conflicts. Tiny stubs that occur several times now resolve to one copy, and their bytes
  are identical. `sub_080C32C0` (5,352 B, one caller) matches 3,512 of 3,712 compared
  bytes: an edited EUR version. After this, 207 Thumb entries map; 170 are not seeds
  and add 7,952 analyzer code bytes (DREF-08 measured 163 and 6,844 before it).
- [x] DREF-04 Run with `--dataset` against the current verified dataset: EUR
  e392-d391, manifest `0de4fedad3c3…` (186 files, the E680 PASS dataset), hot in
  `stage/e680-validation/staging/.../e680-e392-stage-n4xhmas8/work/resources`.
  Each mapped table is covered completely by a single resource: ability
  `gameplay.linked-metadata28`, job `gameplay.linked-metadata52`, item `gameplay.item-records`,
  mission `gameplay.mission-records70`, map `graphics.bg-descriptors`, MPlay and song
  tables `audio.m4a-directory`. 17 of 205 mapped code entries overlap a resource. In
  each case it is only `engine.thumb-pc-literals`, the 4–12 literal-pool bytes inside
  the function. No data resource claims bytes the reference identifies as code.
- [x] DREF-05 Name the opaque catalogs from the reference field layouts:
  `metadata52` (jobs), `metadata28` (abilities), `mission_records70` (missions).
  Name tables and EUR checks: [field names](../rom_data_gameplay.md#job-ability-and-mission-field-names).
  Ordinary-use observation of the semantic names stays open with DREF-10.
- [x] DREF-06 Find the one ability record that differs between USA and EUR:
  ability 289's AI condition is 13 in EUR (0 in USA), a regional data change.
- [x] DREF-07 Map the USA text tables to EUR text resources by content:
  all eight, plus the 92-entry EUR selector at USA 08557E98, share their
  index space with every EUR language.
- [x] DREF-08 Measure the mapped function entries against the code seeds.
  The committed seeds stay as they are: they are translation-derived block symbols
  authenticated by `evidence.json` and read by ByteMatch. `--analyzer` instead writes
  `reference-seeds.txt` next to the report and runs `rom_code_ranges` with and
  without it. Of 198 mapped Thumb entries, 163 are not seeds. All 163 are direct BL
  targets, not pointer-only code. They add 792 blocks and 6,844 code bytes to the
  260,472 the seeds give, about 2.6%.
- [x] DREF-12 Decide whether the coverage report takes reference entries as a
  separate, labeled seed source. Decision: yes, opt-in. `rom_coverage.py
  --reference-seeds` (and both Docker launchers) adds `reference_code_candidates`
  without touching `code_candidates`, the committed seeds or the public overview.
  The list stays local (unlicensed reference). With dataset e392-d391 the primary
  layers equal the published report and the reference adds 7,952 bytes, 7,792 of
  them unclassified. A current EUR translation (v1.2.2 `recomp`, same translator as
  HEAD) holds none of the 170 non-seed entries, and many of them run as interpreter
  fallback in play ([reference-derived code](ROM_COVERAGE.md#reference-derived-code-opt-in-layer)).
- [x] DREF-09 Use the reference names in the debug tools and replay traces. Functions:
  `--labels` writes 207 entries, 173 with extents. RAM: gba-labels v2 gained
  `[[data]]` records (name, address, size; diagnostics only, outside seeds and digest)
  and Inspect lists the overlapping ones. The mapper writes the 9 RAM symbols whose
  EUR literal slots agree without conflicts (`gRngState` `030034B0`, `usa_gUnk_*`); the
  region base `gEwram` is left out. Their extents are unknown, so each marks its start
  byte (`size = 1`). The recomp-core loader parses the EUR file with none skipped.
  Typed fields such as the RNG state in a gameplay panel stay with DREF-10.
- [x] DREF-13 Import the remaining reference findings that our documentation lacks,
  re-derived on EUR (read-only reference; no copied text, code or data).
  - [x] Unit status flags: all 93 live-bit accessors, 26 duration accessors and 9
    persistent `+0x28` getters were checked on EUR by disassembly
    ([status flags](../rom_data_gameplay.md#status-flags-and-their-accessors-eur)).
  - [x] AI effect ids → status bits (`ai-effect-status-map`): all 92 internal cases
    were joined on EUR to abilities (descriptor table `087133F8`) and to the status
    bits each case body tests ([effect cases](../rom_data_gameplay.md#effect-cases-and-status-bits)).
    Zombify's helper `08134CC4` wraps the Zombie test `08134588`
    (persistent `0x0800`, otherwise live `E9.3`).
  - [x] Map data (`map-data`): descriptor field names, the redirect wrapper and the
    terrain run format were checked on EUR. The decoded terrain equals the live grid
    in two battles ([map fields](../rom_data_maps.md#descriptor-fields-and-terrain-cells-in-play)).
    Flag bits 0–3 are tied to their code readers, bits 0, 1 and 3 also to unit
    positions in 22 battle situations. Bit 2 (value 4) is lava: a battle forced onto
    map 130 showed it outside the Move range, crossable and stoppable only with
    movement style 4 (Bomb, Grenade, Vampire, Sprite, Titania). The metatile bits are
    the hardware text-BG fields once the paired-program marker (bit 15) is removed: the
    122 programs write 168,272 halfwords with palettes 0–7 and no flip bit.
  - [x] Mission data (`mission-data`): the dispatch rating `080D2D44` was read on EUR,
    including the base score (weights `086E79A2`, +10 for advanced jobs), and six
    selectors were named (48–52, 59;
    [dispatch rating](../rom_data_gameplay.md#mission-dispatch-rating-eur)).
    The acceptance predicate `080D2900` was read too. Its item scan cannot match
    (no −375), but the pub UI uses `0805FF70`, which subtracts 375. The predicate only
    gates missions while the 64-node pool is full (`080D3704`). Eight month
    rollovers on IN-08 called `080D3704` at every day change, but the board stayed
    at 52–53 nodes and the predicate was never reached. Cancellation, clear codes
    and gil were confirmed on the pub screen for six missions
    ([pub screen](../rom_data_gameplay.md#mission-fields-on-the-pub-screen-eur)).
    A board filled to 64 by RAM edits (`scripts/mission_board.py`) then showed the
    full-board path in a rollover: the predicate skipped item-gated candidates and
    picked unavailable entries for eviction. Inserted missions also showed non-zero
    required items and skills on the pub screen. Cleared missions (flag
    `0x2FF + mission`, the "★CLEARED" badge) can be posted and taken again
    ([pub mission board](../rom_data_gameplay.md#pub-mission-board-eur)). Three callers
    of the setter `080CCECC` set it; `080D5990` was seen setting mission 58's flag when a Giza
    mission battle was won with the CH-0341 cheat replayed per frame.
- [x] DREF-10 Map the reference's unit-structure, turn-order and AI documentation
  onto runtime reads that our replays can observe.
  - [x] Static unit layout: `rom_data::unit_stats` decodes the 69 cases of the EUR
    unit-stat getter `080CB7FC` into offsets and widths (63 loads, 6 addresses),
    identical to the reference layout; names are leads
    ([layout](../rom_data_gameplay.md#battle-unit-field-layout)).
  - [x] Where units live in RAM and runtime reads: `ffta_unit_probe` on private EUR
    states in the interpreter (no Wine needed). All 8,396 observed getter results equal
    the direct reads. Live units are at `02000080`/`02002FC4` + 0x108·k. HP, MP, level,
    CT and list index match slot previews and turn behavior
    ([observation](../rom_data_gameplay.md#runtime-observation-of-the-unit-layout)).
  - [x] Turn order: EUR CT tick `080A1694`, manager `080A1774` and driver `080A18F8` run
    on a 12-slot, 0x108-stride struct (`020159EC` in the replay) that copies the live units.
  - [x] AI evaluator: EUR `080C6B58` (tables `080C6D14` ×8, `080C6EBC` ×92). In a replay
    only acting enemy units (CT ≥ 1000) call it, against every live unit; the effect
    index is `*(u16 *)(argument + 4) - 1` and matched the table on all 84 jumps
    ([AI evaluator](../rom_data_gameplay.md#ai-ability-evaluator-at-runtime)).
  - [x] Edited re-runs (`--ai-variants`, deterministic on all 168 calls in three states):
    the half-HP rule for AI class 2 holds at its boundary on both positive cases. Zero MP
    changes no evaluator result with flag 0, so the reference's MP check is not in this path
    ([rule checks](../rom_data_gameplay.md#rule-checks-by-edited-re-runs)).
  - [x] AI priority: the EUR predicate `08132E64` gates the evaluator. Its argument is
    action byte `0x10`, filled from ability byte `0x1A` or, for ability-0 actions, job
    byte `0x32`, or 100 (shown by ROM edits). 0 always rejects, 100 always keeps
    ([AI priority](../rom_data_gameplay.md#ai-priority)).
  - [x] AI byte readers (`--watch-ability-ai`): priority fetch `08137DB4` (job byte `0x32`
    for ability 0, else ability `0x1A`). Class `0x19` is read in the evaluator and at two
    other sites. Condition `0x18` is read only at `080AAFC0`, and editing it changed nothing
    observable ([readers](../rom_data_gameplay.md#who-reads-the-ai-bytes)).
  - [x] Regional AI-condition dispatch: EUR `080AAFC0` switches over 53 conditions, USA
    `080A78A0` over 19. In EUR, conditions 51–53 (abilities 341, 342, 344) get handlers;
    in USA they act as 0 (ROM test `eur_ai_condition_switch_extends_usa`).
    A scan of 302 private battle states (1,500 frames each, `--auto-wait
    --watch-ability-ai`) saw no condition-byte read for those three abilities, so
    ordinary-play use still needs a state where a unit uses one of them. They belong to the
    judge (race 23); active laws are at `02003C33`/`02003C34` (records `086E8AAC`), and no
    law id 1–120 was broken by the enemies in 2,000 auto-wait frames. A player Potion under
    an Items ban drew the judge's yellow card through `08138688` (persistent `0x0040`,
    count `+0x103`), not through ability 344's condition 53; a second offence gave the red
    card (`+0x102`, `0x0068`, removed from the field). Law record fields are decoded.
    Abilities 338–345 are race 23's list; in IN-08 the clan Judgemaster Cid has 338–342
    learned and keeps 341 (JP Gift) at `+0x38`. In a clan engagement Cid used JP Gift
    (condition 51, "Safra received JP!") and Yellow Clip (condition 52, "Yellow card
    canceled!"). 343–345 are listed only by jobs 112–114 (job table `+46..+47`); injected,
    they work: Yellow Card sets the card without condition 53, Judge Sword steals 2 JP,
    Palaistra stalls after its damage only when Cid's sprite performs it (Wild Swing
    stalls the same way on Cid; Palaistra completes on a Bangaa). Jobs 112–114 (command
    Judgement) and 77 "Official" (command Blank Card) are enemies of missions 382–396
    (encounter headers 429–442), not player content; see
    [rom_data_cut_content.md](../rom_data_cut_content.md).
    Law cards are traded at Cadoan's Card Keeper (Rate `080CFC78`, Rank `+0x00`).
  - [x] Condition function at runtime (`--trace-always 80aaf2c`): EUR `080AAF2C` gets an
    output entry, the turn struct and a target record. Mode 0 dispatches on the resolved
    ability's byte `0x18`; an accepted case appends a 12-byte entry to the list at
    `0200F8C0`. The byte is read during action resolution, not by the evaluator. Forced
    conditions 3, 4, 15, 16, 19 and 52 were accepted; 1, 2, 5, 7, 11, 13 and 51 were
    rejected ([condition function](../rom_data_gameplay.md#the-condition-function-at-runtime)).
  - [x] The list is the post-action banner queue: screenshots and `--watch-reads` show an
    accepted condition raising a one-line banner (for example 4 "fled", 16 "laws have
    changed", 52 "yellow card cancelled"). Byte `0x18` selects a post-action announcement,
    not an AI condition ([banner queue](../rom_data_gameplay.md#the-list-is-the-post-action-banner-queue)).
  - [x] Priority 100 (`--watch-writes`, `--dump-candidates`): `080C61D8` (USA `080C2940`)
    stores 100 in the last candidate of each target group, and in the last positive
    candidate before a sign change; 110 of 110 dumped groups match, and 834 of 834 in a
    302-state scan where 28 groups took the sign-change branch
    ([priority 100](../rom_data_gameplay.md#where-priority-100-comes-from)).
  - [x] Evaluator flag: bit 3 of AI-context byte `0x54AF` (`020156A7`), which no code sets
    (ROM site list and `--watch-writes` in three replays), so EUR always passes flag 0
    ([flag](../rom_data_gameplay.md#the-evaluator-flag-is-always-0)).
  - [x] Strategy-profile levers on EUR: ability/job priority bytes, priority 100, and the
    status gates (42 × threshold 10, 43 × threshold 49 on `Rand() % 101`, same as USA).
    The reference's profile tool is a USA ROM patcher and stays out of scope
    ([gates](../rom_data_gameplay.md#status-effect-gates)).
  - [x] Announcement case rules: each case's test of the target record (flags `+0x0C`,
    amounts `+0x22`/`+0x24`/`+0x26`, id `+0x2A`); 112 of 112 traced calls match, with the
    flag/amount/id-dependent accepts read from code only
    ([rules](../rom_data_gameplay.md#announcement-case-rules)).
  - [x] All 69 unit stats through the original getter (`--call-getter`): 59,616 of 59,616
    direct calls equal the static layout in 18 states. Candidate-record fields profiled over
    245 records ([candidate fields](../rom_data_gameplay.md#other-candidate-record-fields)).
  - [x] Gameplay panel (from DREF-09): **Debug > Traces and inspectors > Unit panel** shows
    the live units' typed fields and the RNG state word, read-only
    ([unit panel](../rom_data_gameplay.md#unit-panel-in-play)).
  - [x] Field names in ordinary play (`--track-fields`, `--job-race`): the CT tick adds the
    effective speed from `08131FF0` (328 and 218 exact steps in two replays); 203 of 203
    units' job rows have the unit's race; the other array holds 12 records. Position, HP
    and experience change as named ([ordinary play](../rom_data_gameplay.md#field-names-in-ordinary-play)).
  - [x] Resistances, equipment and knockouts (`--equipment-names`, `--dump-unit`): the eight
    element resistances equal the job's resistance slots in 98 of 98 records; equipped items
    name job-appropriate gear (monsters carry none); a KO raised the victim's `kos_suffered`
    and the attacker's `kos_inflicted` in the same frame
    ([ordinary play](../rom_data_gameplay.md#field-names-in-ordinary-play)).
  - [x] Status durations in play (`--summary` over 3,204 unique states, then 13 advanced-battle
    replays): Silenshot, Charmshot, Earth Veil and Haste set silence, charm, slow and haste to
    3, which falls by one at each of the target's turns; damage ends charm
    ([status durations](../rom_data_gameplay.md#status-durations-in-play)).
  - [x] Jobs that inflict each status (`--abilities` over the race tables) and 93 auto-wait
    replays: sleep, confuse, doom and addle also set to 3 and counted down at the target's
    turns; sleep ends on damage ([which jobs](../rom_data_gameplay.md#which-jobs-inflict-each-status)).
  - [x] Ability state `+0x34`: bit 7 learned, bits 0–6 AP in tens against the race entry's
    cost (1,930 + 49 bytes agree); 116 seeded replays observed stop (set to 2) and protect
    ([ordinary play](../rom_data_gameplay.md#field-names-in-ordinary-play)).
  - [x] Blind, poison and toad are bits 2, 1 and 0 of `live_status_flags + 1` (`+0xE9`);
    timed statuses also set bits in `+0xEA..+0xEC`; Archer Aim: Legs/Arm set immobilize and
    disable to 3 (`--track-raw`,
    [status jobs](../rom_data_gameplay.md#which-jobs-inflict-each-status)).
  - [x] AP gain: a 50-AP dispatch reward adds 5 to the ability byte, caps it at the cost and
    sets bit 7 ("mastered" on screen), from `0804AF88`
    ([ordinary play](../rom_data_gameplay.md#field-names-in-ordinary-play)).
  - [x] Zombie is `+0xE9` bit 3, set by a RAM-made Vampire's Zombify; dismissal, flight and a
    red card leave the removal counters at 0
    ([status jobs](../rom_data_gameplay.md#which-jobs-inflict-each-status)).
  - [x] A successful Parley, Oust or Wyrmtamer raises the removed target's `parley_removals`
    (`+0xF4`), `oust_removals` (`+0xF5`) or `other_removals` (`+0xF3`), not the user's; a
    failed Parley changes nothing; Oust needs a monster, Wyrmtamer a dragon
    ([ordinary play](../rom_data_gameplay.md#field-names-in-ordinary-play)).
  - [x] A knocked-out zombie sets `zombie_countdown` to 3, loses one per own turn and
    revives with half HP at 0, still a zombie
    ([status jobs](../rom_data_gameplay.md#which-jobs-inflict-each-status)).
  - [x] `0xE4` is a constant written by the unit builder `080CD9E8` for each race entry set
    in its source bitmask; no game code writes `0xEE` to ability bytes. The turn copies
    are the slots of the battle struct at `0x020159EC`, ticked by `080A16A0`
    (`charge_carry` = the common normalisation delta) and copied back by `080A2F70`;
    `+0x101` counts turns taken ([ordinary play](../rom_data_gameplay.md#field-names-in-ordinary-play)).
  - [x] The repeated ticks are the 20-turn forecast `080A2EA4` behind the panel's "TO n/7"
    (rank at battle object `+0x5C`); enemy `0xE4` bytes come from ROM templates at
    `0x086FAED8` (bitmask `+0x14`); Marche's +5 speed is item 84
    ([ordinary play](../rom_data_gameplay.md#field-names-in-ordinary-play)).
  - [x] `0xEE` is written by the "All Jobs & All Abilities" CodeBreaker slides (CH-0060 to
    CH-0079) and stored in the IN-04 cartridge save the late-game states descend from
    ([ordinary play](../rom_data_gameplay.md#field-names-in-ordinary-play)).
  - [x] Enemy template layout (unit type, job, level variance, tiles, items, ability bitmask,
    flags, name) from the builder `080CCF9C`; `+0x28`/`+0x29` are the reaction and support
    (race-list indices → unit `+0x3A`/`+0x3B`, read by `080CD9E8`)
    ([ordinary play](../rom_data_gameplay.md#field-names-in-ordinary-play)).
- [x] DREF-11 Glyph-to-Unicode mapping for readable names: digits, A–Z, a–z, 29
  accented letters and 11 punctuation marks (`text_short::glyph_char`), each checked
  on the font and on its use in the five languages ([readable glyph
  names](../rom_data_text.md#readable-glyph-names)); 99.7–99.9% of pointer-catalog
  glyphs read. Rare symbols and the capital accented I glyphs `0A`/`0B` stay `{gNNN}`.
