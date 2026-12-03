# ROM data validation recovery — closed items until 2026-12-02

Frozen on 2026-12-02. Moved verbatim from [ROM_DATA_VALIDATION_RECOVERY_TODO.md](ROM_DATA_VALIDATION_RECOVERY_TODO.md) when the process was simplified; these checked items are accepted; only open items remain in the checklist. Do not edit; current state lives in the feature documents (`docs/rom_data*.md`), `docs/changes/*.json` and the open items of the source file.

## Whole-bank extraction priority

- [x] **ROMDATA-01-EUR-LARGEST-REMAINING-BANKS scoped EUR/Wine source
  proof:** E605 `wqdh1ko9` ranks e355 residual ROM ranges and verifies
  the background-effect bank in the largest nonuniform gap. All 25
  descriptors, 25 tile blocks, 25 maps and two root words account for
  177,316 unowned bytes.
  [Evidence](../rom_data_graphics.md#e605-european-background-effect-graphics-bank).
- [x] **ROMDATA-04-EUR-BACKGROUND-EFFECT-GRAPHICS scoped EUR/Wine:**
  E606 publishes the complete 177,316-byte bank in e356. Wine
  `q0itfso_` verifies all 25 original selections and both DMA paths
  with altered backing, VRAM boundaries, full state and guest clock,
  e355 attachment, and CLI preparation, verification and reuse.
  The original lookup prefixes for selectors 25 and 255 also pass.
  [Evidence](../rom_data_graphics.md#e606-european-background-effect-graphics-at-runtime).
- [x] **ROMDATA-01-EUR-LARGE-GAP-4190C0 scoped EUR/Wine source proof:**
  E607 `p7pw699j` verifies the five-language directory, 133 indexed
  sequence and OBJ list pairs, and three associated tile streams.
  The projection contains 113,870 unowned bytes. The source plan accounts
  for the entire 85,128-byte gap as 82,086 data and 3,042 alignment bytes.
  [Evidence](../rom_data_obj.md#e607-european-localized-indexed-obj-animation-banks).
- [x] **ROMDATA-04-EUR-LOCALIZED-OBJ-ANIMATION-BANKS scoped EUR/Wine:**
  E608 `ifo9p3mq` serves all 113,870 residual bytes in e357 and
  keeps the four earlier owners and e356 attachment. The original 130
  table selections, all 4,435 frame selections, eight draws and three
  tile uploads pass with altered backing and exact state and guest clock.
  The CLI creates, verifies and reuses 159 files.
  [Evidence](../rom_data_obj.md#e608-european-localized-obj-animation-bank-extraction).
- [x] **ROMDATA-01-EUR-LARGE-GAP-6CD966 scoped EUR/Wine source proof:**
  E609 `6joa2moh` verifies five background tile blocks and maps through
  their original selector, dimensions and DMA readers. The projection
  contains 72,080 unowned bytes, including 71,978 payload bytes from
  the gap. Two alignment bytes and a 74-byte row outside the original
  map dimensions are separately bounded.
  [Evidence](../rom_data_graphics.md#e609-european-background-screen-banks).
- [x] **ROMDATA-04-EUR-BACKGROUND-SCREEN-BANKS scoped EUR/Wine:**
  E610 publishes all 72,080 projected bytes in e358. Wine `01bkwwt1`
  passes all five original map builders, 18 tile and five map DMA
  transfers with altered backing, full state and guest clock, e357
  attachment and the 160-file CLI lifecycle.
  [Evidence](../rom_data_graphics.md#e610-european-background-screen-banks-at-runtime).
- [x] **ROMDATA-01-EUR-LARGE-GAP-1ECCA5 scoped EUR/Wine source proof:**
  E611 `w4i1asx7` verifies four physical M4A tone arrays, all 499
  record extents, 285 direct PCM waves and eight CGB waves. Two
  PCM waves and seven alignment bytes fill the 30,707-byte gap.
  The projection contains 57,131 bytes without an e358 owner.
  [Evidence](../rom_data_audio.md#e611-european-physical-tone-and-direct-wave-banks).
- [x] **ROMDATA-04-EUR-PHYSICAL-AUDIO-BANKS scoped EUR/Wine:** E612
  publishes all 57,131 residual bytes in e359 and keeps the earlier
  owners. Wine `hts7ytbp` verifies all 499 original program reads,
  eight PCM header and interpolation pairs, eight CGB copies, the
  guest and host views, e358 attachment and the 161-file CLI lifecycle.
  [Evidence](../rom_data_audio.md#e612-european-physical-tone-and-direct-wave-runtime).
- [x] **ROMDATA-01-EUR-PHYSICAL-COMPACT-OBJ-REGION scoped EUR/Wine:**
  E613 `60aydzm5` bounds all 199 physical banks and authenticates
  548 descriptors in the 222 literal and three indexed producer
  paths. The 93,964-byte residual includes 80,054 animation-bank
  bytes and the related sources. Both sequence widths are bounded.
  [Evidence](../rom_data_compact_catalog.md#e613-european-physical-compact-obj-region).
- [x] **ROMDATA-04-EUR-PHYSICAL-COMPACT-OBJ-REGION scoped EUR/Wine:**
  E614 publishes the 93,964-byte E613 projection as e360. Wine
  `ma09qacg` verifies 548 descriptor readers, 560 sequence counts
  and 5,045 frame durations and list pointers with altered backing.
  Complete state and guest clock, e359 attachment and the 162-file
  CLI lifecycle pass.
  [Evidence](../rom_data_compact_catalog.md#e614-european-physical-compact-obj-runtime).
- [x] **ROMDATA-05-E614-EXTERNAL-PREFLIGHT-EXIT:** session `30198`
  terminated with SIGTERM. Unit `s82tkg2c` records exit -15 with retained
  diagnostics. Partial external unit `lh_0zcu6` has no lease or published
  receipt. The internal Wine result `ma09qacg` remains accepted for E614.
- [x] **ROMDATA-01-EUR-PARALLEL-SCREEN-UPDATE-TABLES scoped EUR/Wine:**
  E615 `778c93rn` authenticates four halfword curves, 13 byte curves and a
  twelve-slot directory per copy. The loops reach index 150 and read the
  next curve, directory word or first padding byte at that index.
  The two banks and nine reader literals contribute 6,434 unowned bytes.
  [Evidence](../rom_data_compact_catalog.md#e615-european-screen-update-curve-banks).
- [x] **ROMDATA-04-EUR-PARALLEL-SCREEN-UPDATE-TABLES scoped EUR/Wine:**
  E616 `a5b48qrh` authenticates the e361 publication, both original
  readers against altered backing and the CLI lifecycle. The same
  dataset at `nchh5s_9/work/resources` passes all checks. The partial
  verifier `9t3yyhoy` retains its diagnostics and archived internal
  prefix lease after host exit checks. The final Wine server drained.
  [Evidence](../rom_data_compact_catalog.md#e616-european-screen-update-table-runtime).
- [x] **ROMDATA-01-EUR-COUNTED-EFFECT-TABLES scoped EUR/Wine:** E618
  `l_fm3i3u` authenticates 13 tables and 1,455 two-byte entries at
  `b4b0f4..b4bc84`. It verifies six indexed roots, seven directly
  loaded tables and 14 literal words. The e361 audit leaves 3,016
  bytes available for publication.
  [Evidence](../rom_data_graphics.md#e618-european-counted-effect-tables).
- [x] **ROMDATA-04-EUR-COUNTED-EFFECT-TABLES scoped EUR/Wine:** E619
  `xutdfh0i` verifies all 13 tables against altered ROM backing.
  Original reads use 5,972 managed bytes with matching state and clock.
  e361 attachment, boundary reads and the 164-file CLI lifecycle pass.
  Stage `g3g2y23h` retains the verified e362 generation.
  [Evidence](../rom_data_graphics.md#e619-european-counted-effect-table-runtime).
- [x] **ROMDATA-01-EUR-GROUPED-SELECTION-TABLES scoped EUR/Wine:**
  E620 `rbnnyhbv` bounds 25 pools of 20 halfwords, 160 weighted
  rows and nine literal words. It proves the 21 known weighted
  starts stay within their groups and finds 2,912 unowned bytes.
  The first White Flowers row and its earlier root retain their owners.
  [Evidence](../rom_data_gameplay.md#e620-european-grouped-selection-banks).
- [x] **ROMDATA-04-EUR-GROUPED-SELECTION-TABLES scoped EUR/Wine:** E621
  `xkqkbee5` verifies the e363 projection with altered ROM backing,
  including the 44 bytes retained by earlier owners. All 500 pool
  entries, 160 weighted rows and 42 weighted paths match state, guest
  clock and RNG. e362 attachment, two invalid candidates and e363 CLI
  creation, verification and reuse pass. `gj9_e_65` retains 165 files.
  [Evidence](../rom_data_gameplay.md#e621-european-grouped-selection-runtime).
- [x] **ROMDATA-01-EUR-B8C778-BANK scoped EUR/Wine:** E622 `oi7b1y59`
  bounds all ten direct calls to `081441f8`, nine distinct screen maps
  and ten source literals. The e363 ownership audit finds 5,918 bytes
  in twelve unowned spans, including all 5,436 bytes of `b8c778..b8dcb4`.
  [Evidence](../rom_data_ui_graphics.md#e622-european-fixed-width-screen-maps).
- [x] **ROMDATA-04-EUR-FIXED-SCREEN-MAPS scoped EUR/Wine:** E623
  `h7701ipw` verifies the 5,918-byte e364 projection with altered ROM
  backing across all ten original callers. All 3,539 output cells,
  2,721 destination guards, complete guest state and clock match.
  e363 attachment and CLI creation, verification and reuse pass.
  Stage `kdqkk4qk` retains 166 verified files.
  [Evidence](../rom_data_ui_graphics.md#e623-european-fixed-width-screen-map-runtime).
- [x] **ROMDATA-01-EUR-3980C0-LAYOUT-BANK scoped EUR/Wine:** E624
  `gg6jocgf` bounds 20 localized tables, 267 layout records, three
  OBJ lists and 17 transition records. The e364 audit finds 3,718
  unowned bytes including all 88 reader literals.
  [Evidence](../rom_data_ui_graphics.md#e624-european-localized-layout-bank).
- [x] **ROMDATA-04-EUR-3980C0-LAYOUT-BANK scoped EUR/Wine:** E625
  `_2d3h_eq` verifies all 20 tables and 267 layout rows, three OBJ
  lists, allocation and configuration reads and 17 transitions with
  altered backing. Full state and clock, e364 attachment and CLI
  lifecycle pass. `v6z9rj49` retains the 167-file generation.
  [Evidence](../rom_data_ui_graphics.md#e625-european-localized-layout-runtime).
- [x] **ROMDATA-01-EUR-DIRECT-RECTANGLE-DIRECTORY scoped EUR/Wine:**
  E626 `y2ixxo5i` bounds all five 16 by 15 rectangles, 20 position
  presets and two reader literals. The e365 audit identifies 2,458
  unowned bytes including all five physical copies.
  [Evidence](../rom_data_graphics.md#e626-european-direct-rectangle-directory).
- [x] **ROMDATA-04-EUR-DIRECT-RECTANGLE-DIRECTORY scoped EUR/Wine:**
  E627 `k2luox3z` verifies the five original row-zero calls, shared
  helper copies of the remaining rows and all 20 position presets
  with altered backing. Full state and clock, e365 attachment and
  CLI lifecycle pass. Stage `z3kgd901` retains 168 files.
  [Evidence](../rom_data_graphics.md#e627-european-direct-rectangle-runtime).
- [x] **ROMDATA-01-EUR-DIRECT-RECTANGLE-BANK** passes its scoped source
  proof in E651 `jtmuwp4o`. The census covers 67 direct calls, 50
  physical rectangles, six directories and their selected operands.
  e377 already owns 3,417 bytes. The remaining 860 bytes span 12
  rectangles, four directories, one row-selector array and 60 words.
  [Evidence](../rom_data_graphics.md#e651-european-direct-rectangle-census).
- [x] **ROMDATA-04-EUR-DIRECT-RECTANGLE-BANK** passes its scoped EUR/Wine
  proof in E652 `pabgc3t3`. It covers the 71 literal loads, all 12
  new rectangles, 21 directory slots and eight alternate-source inputs
  with altered backing. Full state, clock, e377 attachment and CLI
  lifecycle pass. Stage `gdwi0fkb` retains 180 verified files.
  [Evidence](../rom_data_graphics.md#e652-european-direct-rectangle-bank-at-runtime).
- [x] **ROMDATA-01-EUR-B543A8-TILEMAP-BANK scoped EUR/Wine:** E628
  `stqxruch` bounds all 31 tilemaps with 855 distinct cells and 40
  directory slots. The e366 audit identifies 1,902 unowned bytes,
  including eight original source literals.
  [Evidence](../rom_data_ui_graphics.md#e628-european-indexed-ui-tilemaps).
- [x] **ROMDATA-04-EUR-B543A8-TILEMAP-BANK scoped EUR/Wine:** E629
  `kuqcbc2p` verifies all 53 original paths and the entire 1,902-byte
  projection with altered backing. All 1,485 output cells, destination
  guards, complete state and guest clock match. e366 attachment and
  CLI lifecycle pass. Stage `9m_lcvkw` retains 169 verified files.
  [Evidence](../rom_data_ui_graphics.md#e629-european-indexed-ui-tilemap-runtime).
- [x] **ROMDATA-01-EUR-MAP-HEIGHT-DIGITS scoped EUR/Wine:** E630
  `jnf3ke4h` bounds all ten glyphs and the original decimal copy
  paths. The e367 audit retains 264 earlier bytes and identifies
  2,308 unowned bytes in three spans.
  [Evidence](../rom_data_runtime.md#e630-european-map-height-digit-bank).
- [x] **ROMDATA-04-EUR-MAP-HEIGHT-DIGITS scoped EUR/Wine:** E631
  `v_1cj6om` verifies the original getter, queues and DMA for all
  100 controlled heights with altered new and earlier backing.
  All 190 glyph transfers, ten fills, destination guards, complete
  state and clock match. e367 attachment and CLI lifecycle pass.
  Stage `nox0vrxd` retains 170 files.
  [Evidence](../rom_data_runtime.md#e631-european-map-height-digit-runtime).
- [x] **ROMDATA-01-EUR-3BA358-QUEUED-MAPS scoped EUR/Wine:** E632
  `zcysqkbo` bounds all five maps, 624 cells and nine reader literals.
  The e368 ownership audit identifies 1,284 unowned bytes.
  [Evidence](../rom_data_ui_graphics.md#e632-european-queued-ui-map-bank).
- [x] **ROMDATA-04-EUR-3BA358-QUEUED-MAPS scoped EUR/Wine:** E633
  `uo7t0zos` verifies all nine source paths, eleven DMA copies and
  the original live-height branches with altered backing. All 1,326
  cells, destination guards, complete state and guest clock match.
  e368 attachment and CLI lifecycle pass. Stage `xh8fmuqm` retains 171 files.
  [Evidence](../rom_data_ui_graphics.md#e633-european-queued-ui-map-runtime).
- [x] **ROMDATA-01-EUR-TILEMAP-3B53FC-BANK** passes the scoped fixed-loop
  source proof in E643 `jbniu5w1`. The reader copies 20 rows of 30
  cells to a 64-byte destination pitch. The e373 ownership audit finds
  1,212 unowned bytes. The two other candidates are a variable-width
  clipped copy and a stack offset.
  [Evidence](../rom_data_ui_graphics.md#e643-european-fixed-30-by-20-screen-map-source).
- [x] **ROMDATA-04-EUR-TILEMAP-3B53FC-BANK** passes its scoped EUR/Wine
  proof in E644 `gd0efuq7`. The original copy reads all 1,212 packed
  bytes with altered backing. All 600 cells, 42 destination guards,
  shadow bit, state and clock match. e373 attaches and the CLI lifecycle
  passes. Stage `lm4fie3o` retains 176 files.
  [Evidence](../rom_data_ui_graphics.md#e644-european-full-screen-map-at-runtime).
- [x] **ROMDATA-01-EUR-SAVE-CRC32-BANK** passes the scoped source proof
  in E645 `d_089fkr`. The original lookup uses all 256 CRC32 table words,
  with two direct save checksum calls. The e374 audit finds 1,032 unowned
  bytes. The separately rooted successor copy stays outside the bank.
  [Evidence](../rom_data_runtime.md#e645-european-save-crc32-table-source).
- [x] **ROMDATA-04-EUR-SAVE-CRC32-BANK** passes its scoped EUR/Wine
  proof in E646 `zsu3v1bs`. The original lookup covers all 256 indices
  with altered backing. Both payload lengths pass the writer, intact
  verification and mismatch branch in scratch RAM. Complete state and
  clock match. e374 attaches and the CLI lifecycle passes. Stage
  `tlf2q8ys` retains 177 files.
  [Evidence](../rom_data_runtime.md#e646-european-save-crc32-table-at-runtime).
- [x] **ROMDATA-01-EUR-SCREEN-EFFECT-MOTION** passes its scoped source
  proof in E647 `cpyj8zyd`. The complete selected physical tables and
  24 literal words contribute 1,089 unowned bytes against e375. The
  pending-release comparison keeps its existing blend halfword.
  [Evidence](../rom_data_graphics.md#e647-european-screen-effect-motion-tables).
- [x] **ROMDATA-04-EUR-SCREEN-EFFECT-MOTION** passes its scoped EUR/Wine
  proof in E648 `3d4iw72q`. The original readers exercise 22 scheduled
  ticks, 86 sprite rows, 12 sprite motion records, 20 offsets, seven
  timed records, 84 scales, two 160-line outputs and five background
  modes with altered backing. The pending-release value, full state
  and clock match. e375 attaches and CLI lifecycle passes. Stage
  `_l4sdrdj` retains 178 verified files.
  [Evidence](../rom_data_graphics.md#e648-european-screen-effect-motion-at-runtime).
- [x] **ROMDATA-01-EUR-INLINE-UI-TEXT** passes the scoped source proof
  in E649 `wyoo0qtv`. The seven five-language directories, 35 localized
  strings, six shared strings, six threshold glyph pairs and their
  reader pointers contribute 886 unowned bytes against e376.
  [Evidence](../rom_data_text.md#e649-european-localized-inline-ui-text).
- [x] **ROMDATA-04-EUR-INLINE-UI-TEXT** passes its scoped EUR/Wine
  proof in E650 `_dnd1r25`. It covers 29 literal loads, 40 language
  selections, five guarded branch cases, 41 expansions and 18 glyph
  cases using altered backing. e376 attachment, complete state and
  clock, boundary checks and CLI lifecycle pass. Stage `sognrooh`
  retains 179 verified files.
  [Evidence](../rom_data_text.md#e650-european-localized-inline-ui-text-at-runtime).
- [x] **ROMDATA-01-EUR-REMAINING-UNROOTED-BANKS scoped to the E634
  three pixel spans:** E635 roots `a33a40..a33fc0`,
  `a2ec60..a2f1a0` and `a0f780..a0fc80` in the physical unit OBJ
  bank. The original index and operation 1 establish each full extent.
- [x] **ROMDATA-01-EUR-PHYSICAL-UNIT-OBJ-BANK scoped EUR/Wine:** E635
  `5us1ggln` verifies the 248 directory entries, 36,072 index cells,
  4,934 counted sequences, 164 OBJ lists and 5,262 pixel blocks.
  The e369 ownership audit finds 154,032 unowned bytes.
  [Evidence](../rom_data_unit_obj.md#e635-european-physical-unit-obj-bank).
- [x] **ROMDATA-04-EUR-PHYSICAL-UNIT-OBJ-BANK scoped EUR/Wine:** E636
  `vwre68z0` verifies the original reset for all 11,596 newly served
  slots and the complete DMA output of 138 pixel blocks, with altered
  backing. Alias, command, boundary, state and clock comparisons pass.
  e369 attachment and the CLI lifecycle pass. Stage `1gbe3unw`
  retains 172 files and all 170 earlier resources.
  [Evidence](../rom_data_unit_obj.md#e636-complete-european-unit-obj-bank-at-runtime).
- [x] **ROMDATA-01-EUR-B8-SCREEN-PALETTE-BANK scoped EUR/Wine:** E637
  `z_zmh871` identifies both 240-color copies and the staged 256-color
  loader. All 736 colors and three literals account for 1,484 unowned
  bytes in the full B8 palette bank.
  [Evidence](../rom_data_ui_palettes.md#e637-european-b8-screen-palette-bank).
- [x] **ROMDATA-04-EUR-B8-SCREEN-PALETTE-BANK scoped EUR/Wine:** E638
  `upvkln7r` verifies both 480-byte copies and the 256-color loop,
  with altered backing across the palette bank. All 1,484 new bytes
  are read. Output, guards, complete state and clock match.
  e370 attachment and CLI lifecycle pass. Stage `dxp4zz3_` retains
  173 files.
  [Evidence](../rom_data_ui_palettes.md#e638-european-b8-screen-palette-runtime).
- [x] **ROMDATA-01-EUR-INDEXED-TILE-ATTRIBUTES scoped EUR/Wine:** E639
  `fmaeky09` identifies eight physical tables and three original
  getters for seven of them. The e371 audit finds 1,187 unowned bytes
  for the proved readers. The `3b58ac` reader remains open under E634.
  [Evidence](../rom_data_indexed_graphics.md#e639-european-indexed-tile-attribute-tables).
- [x] **ROMDATA-04-EUR-INDEXED-TILE-ATTRIBUTES scoped EUR/Wine:** E640
  `vuznktga` verifies 584 direct reads and 15 localized cases across
  all five saved language values, with altered backing. Source,
  state and clock comparisons pass. e371 attachment and the CLI
  lifecycle pass. Stage `9l_31bpd` retains 174 files.
  [Evidence](../rom_data_indexed_graphics.md#e640-european-indexed-tile-attributes-at-runtime).
- [x] **ROMDATA-01-EUR-SCREEN-CURVE-BANK scoped EUR/Wine:** E641
  `g7hdz_cf` verifies 21 linked records, 30 position rows, seven
  curves and the independently rooted terminal copy. The first
  controller reads index 60 before testing completion. The e372
  join leaves 1,450 unowned bytes and preserves the earlier 98-byte
  position projection.
  [Evidence](../rom_data_graphics.md#e641-european-screen-curve-bank).
- [x] **ROMDATA-04-EUR-SCREEN-CURVE-BANK** passes its scoped EUR/Wine
  proof in E642 `tjpptb58` and serves 1,450 bytes in 26 spans. Wine
  verifies 660 first-controller steps, 610 seeded second-controller cases, 30
  position rows, seven index-60 aliases and the original 20-byte copy
  with altered backing. Full state and clock match. e372 attachment
  and CLI lifecycle pass. Stage `2mftykpq` retains 175 files.
  [Evidence](../rom_data_graphics.md#e642-european-screen-curves-at-runtime).
- [x] **ROMDATA-01-EUR-QUEUED-GRID-SHAPES** passes its scoped
  source proof in E655 `2bxsvzw_`. Eight original grid records and
  three reader literals contribute 44 unowned bytes against e379.
  [Evidence](../rom_data_ui_graphics.md#e655-european-queued-grid-shapes).
- [x] **ROMDATA-01-EUR-MENU-SELECTION-BANKS** passes its scoped
  proof in E656 `hwoyyk2k`. The original 32 reads identify 13 table
  sources and 30 pointer words, with 728 unowned bytes in e379.
  [Evidence](../rom_data_ui_graphics.md#e656-european-menu-selection-banks).
- [x] **ROMDATA-04-EUR-MENU-SELECTION-BANKS** passes its scoped
  EUR/Wine proof in E657 `sjms_oc_`. e380 serves all 728 bytes.
  Original readers, 28 pair matches, neighboring words, state and
  clock, e379 attachment and CLI reuse pass with altered backing.
  Stage `vjtb2m5a` retains 182 verified files.
  [Evidence](../rom_data_ui_graphics.md#e657-european-menu-selection-banks-at-runtime).
- [x] **ROMDATA-01-EUR-WORLD-MAP-LABEL-TABLES** passes the scoped
  E658 source proof in Wine `6778uuyd`. Five 30-entry rows in each
  selection table partition all 1,218 already-owned archive programs.
  Eight variant slots select seven complete OBJ lists. The e380 join
  identifies 628 unowned bytes, including six reader words.
  [Evidence](../rom_data_ui_graphics.md#e658-european-world-map-label-tables-and-obj-lists).
- [x] **ROMDATA-04-EUR-WORLD-MAP-LABEL-TABLES** passes its scoped
  EUR/Wine proof in E659 `hawsy1fk`. e381 serves all 628 bytes
  through the existing indexed resource. Both original selectors
  cover 150 cases each. Five original decodes, seven lists with 18
  shadow OAM entries, the raw boundary, state and clock, e380
  attachment and CLI reuse pass. Stage `gi448653` retains 182 files.
  [Evidence](../rom_data_ui_graphics.md#e659-european-world-map-labels-at-runtime).
- [x] **ROMDATA-01-EUR-FLASH-AND-DIVISION-TABLES** passes its scoped
  source proof in E660 `8lnsrbyn`. The four Flash descriptors,
  their three physical timer tables, the 256-entry division table
  and the reader literals contribute 536 unowned bytes against e381.
  [Evidence](../rom_data_runtime.md#e660-european-flash-configurations-and-division-bit-lengths).
- [x] **ROMDATA-04-EUR-FLASH-AND-DIVISION-TABLES** passes its scoped
  EUR/Wine proof in E661 `nf5isxeo`. e382 serves all 536 bytes.
  Flash identification, four controlled selector cases, 12 timer
  tuples, three normalization readers and 12 signed divisions pass
  with altered backing. Backup bytes, neighboring owners, e381
  attachment and CLI reuse pass. Stage `izglzzpx` retains 183 files.
  [Evidence](../rom_data_runtime.md#e661-european-flash-and-division-tables-at-runtime).
- [x] **ROMDATA-01-EUR-LOCALIZED-TEXT-ID-TABLE** passes the scoped
  source proof in E662 `3ntrurud`. Seven original readers identify
  351 halfwords at `6e9d8a`. The e382 join finds 730 unowned bytes
  including the literal words. All 347 nonzero IDs map to selector 23.
  [Evidence](../rom_data_gameplay.md#e662-european-localized-text-id-table).
- [x] **ROMDATA-04-EUR-LOCALIZED-TEXT-ID-TABLE** passes its scoped
  EUR/Wine proof in E663 `vpkxtzkm`. e383 serves all 730 bytes.
  The 2,362 original read cases, 351 resolutions, raw boundary,
  complete state and clock, e382 attachment and CLI reuse pass.
  Stage `fyae8o78` retains 183 verified files.
  [Evidence](../rom_data_gameplay.md#e663-european-localized-text-ids-at-runtime).
- [x] **ROMDATA-01-EUR-COMPACT-OBJ-SETUP-BANK** passes its scoped
  source proof in E664 `q9vmouo1`. Eight setup records and two words
  leave 424 unowned bytes. All 120 lists and 20 sequences in the six
  child banks have owners in e383.
  [Evidence](../rom_data_compact_catalog.md#e664-european-compact-obj-setup-bank).
- [x] **ROMDATA-04-EUR-COMPACT-OBJ-SETUP-BANK** passes its scoped
  EUR/Wine proof in E665 `ele8cbkv`. e384 serves 424 bytes. Original
  count and child readers, linked owners, guest state and clock, e383
  attachment and CLI reuse pass. Stage `lcbjyc24` retains 183 files.
  [Evidence](../rom_data_compact_catalog.md#e665-european-compact-obj-setups-at-runtime).
- [x] **ROMDATA-01-EUR-INDEXED-COMPACT-OBJ-BANK** passes its scoped
  source proof in E666 `07odgpr4`. Six counted lists with 20
  descriptors and their parameter tables contribute 606 unowned
  bytes. All six descendant banks are owned in e384.
  [Evidence](../rom_data_compact_catalog.md#e666-european-indexed-compact-obj-bank).
- [x] **ROMDATA-04-EUR-INDEXED-COMPACT-OBJ-BANK** passes its scoped
  EUR/Wine proof in E667 `e358_6ir`. e385 serves 606 bytes. Original
  selectors, all 20 descriptors, both parameter copies, e384
  attachment, guest state and clock and CLI reuse pass. Stage
  `mp57z9wm` retains all 183 files.
  [Evidence](../rom_data_compact_catalog.md#e667-european-indexed-compact-obj-runtime).
- [x] **ROMDATA-01-EUR-INDEXED-PAIR-MEMBERSHIP-TABLES** passes its
  scoped source proof in E668 `kjjep7_1`. Five counted lists, two
  weighted tables and all 256 byte-sized getter indices identify 488
  unowned bytes while preserving the previous owners.
  [Evidence](../rom_data_runtime.md#e668-european-indexed-pair-and-membership-tables).
- [x] **ROMDATA-04-EUR-INDEXED-PAIR-MEMBERSHIP-TABLES** passes its
  scoped EUR/Wine proof in E669 `2gxkdeaj`. Original readers, all
  256 getter indices, previous owners, predecessor attachment and
  CLI reuse pass on altered backing. Stage `x3b92doh` retains e386.
  [Evidence](../rom_data_runtime.md#e669-european-indexed-pair-and-membership-runtime).
- [x] **ROMDATA-01-EUR-QUEUED-MATRIX-SOURCES** passes its scoped proof
  in E653 `uhq5u4zf`. Wine `tuz9kwhe` attests two seven-row maps,
  a four-row initializer and 13 original source literals. The e378
  join finds 924 unowned bytes across ten spans.
  [Evidence](../rom_data_ui_graphics.md#e653-european-queued-matrix-sources).
- [x] **ROMDATA-04-EUR-QUEUED-MATRIX-SOURCES** passes its scoped
  EUR/Wine proof in E654 `oe5aqd3x`. It verifies 30 original
  language selections, both full-map DMAs, the two tail copies and
  the initializer followed by the original seven-row DMA on altered
  backing. State, clock, e378 attachment and CLI lifecycle pass.
  Stage `w6058qkm` retains 181 files.
  [Evidence](../rom_data_ui_graphics.md#e654-european-queued-matrices-at-runtime).
- [x] **ROMDATA-04-EUR-TWO-WORD-INITIALIZERS scoped EUR/Wine:** E545
  `x24m4_a0` authenticates 16 selected load/store patterns. Wine
  `xtp6kbf3` verifies thirteen original readers, ten distinct pairs and
  thirteen literal roots, altered backing, generated chains, boundary
  reads and `e336-d335` attachment.
  [Evidence](../rom_data_runtime.md#e545-european-two-word-initializer-pairs).
- [x] **ROMDATA-04-EUR-INITIALIZER-COPY-VARIANTS scoped EUR/Wine:** E544
  `m6gmfq5h` authenticates 44 literal-rooted register patterns. Wine
  `hoduqk8r` verifies 13 source gaps and three additional roots, 212 source
  bytes and 60 literal bytes, original interpreter/generated copies,
  boundaries, prior owners and `e335-d334` attachment.
  [Evidence](../rom_data_runtime.md#e544-european-initializer-copy-register-variants).
- [x] **ROMDATA-04-EUR-INITIALIZER-COPY-BANK scoped EUR/Wine:** E543
  `m0qm_8f4` authenticates 17 exact copy patterns and identifies 14
  previously unowned arrays. Wine `sdjtlh9f` verifies their 204 source and
  56 literal bytes, original interpreter/generated copies with altered
  backing, 32-bit boundaries and `e334-d333` attachment.
  [Evidence](../rom_data_runtime.md#e543-european-literal-rooted-initializer-copies).
- [x] **ROMDATA-01-EUR-BIOS-LZ77-ROOTS scoped EUR/Wine source inspection:**
  E509 `do_1rw2s` authenticates 24 direct caller patterns and the three
  VRAM streams left outside e316-d315 among 12 complete absolute-pointer
  and boot-control sources. [Evidence](../rom_data_graphics.md#e509-european-bios-lz77-caller-census).
- [x] **ROMDATA-04-EUR-BIOS-LZ77-VRAM-BANK scoped EUR/Wine:** E510
  `pd_87pq8` publishes all three E509 streams and their source words.
  The original sequence consumes decoded HLE inputs with altered backing.
  Creation, reuse, verification and `e316-d315` attachment pass.
  [Evidence](../rom_data_graphics.md#e510-european-vram-lz77-runtime).
- [x] **ROMDATA-01-EUR-VRAM-PRELOAD-BANKS scoped EUR/Wine source inspection:**
  E512 `he3iuspf` and `gb6poy45` trace all 11 direct calls to the
  original halfword copy loop. Six literal inputs and ten selected
  two-row banks, two tables and 11 literals account for 2,316 unowned
  bytes. [Evidence](../rom_data_graphics.md#e512-european-halfword-copy-source-banks).
- [x] **ROMDATA-04-EUR-VRAM-HALFWORD-COPY-BANKS scoped EUR/Wine:** E513
  `wjeya5bb` publishes all 29 E512 spans and verifies nine literal paths
  and 20 selected rows with altered ROM backing and full state equality.
  Preparation, reuse, verification and `e317-d316` attachment pass.
  [Evidence](../rom_data_graphics.md#e513-european-halfword-copy-runtime).
- [x] **ROMDATA-01-EUR-QUEUED-PRELOAD-SOURCES scoped EUR/Wine source inspection:**
  E514 `d6w2pc05` verifies three original halfword CPUSet copies in
  `b4ccc0..b4d0f8`. These and the E513 banks account for the full
  `b4c980..b4d5dc` interval. [Evidence](../rom_data_graphics.md#e514-european-halfword-preload-source-range).
- [x] **ROMDATA-04-EUR-VRAM-PRELOAD-COPIES scoped EUR/Wine:** E515
  `l46q9dtz` verifies the six new spans in `e319-d318`, all three
  original CPUSet calls with altered backing, full state equality,
  predecessor attachment and adjacent owners. Creation, reuse and
  verification pass. [Evidence](../rom_data_graphics.md#e515-european-halfword-preload-runtime).
- [x] **ROMDATA-01-EUR-CPUSET-DIRECT-SOURCES scoped local EUR/Wine census:**
  E516 `lcil6mnx` attests 765 direct Thumb-call patterns. The 16 resolved
  ROM extents yield nine merged intervals, with 74,324 payload and 76
  literal bytes outside declared e319-d318 ownership.
  [Evidence](../rom_data_graphics.md#e516-european-direct-cpuset-source-census).
- [x] **ROMDATA-01-EUR-CPUFASTSET-DIRECT-BANKS scoped EUR/Wine operand census:**
  E603 `2g9k5cxn` verifies all 91 direct Thumb patterns, 48 stack
  arguments, 82 destination/control words and 65 unowned words with
  67 reader sites in e354.
  [Evidence](../rom_data_graphics.md#e603-european-cpufastset-direct-operands).
- [x] **ROMDATA-04-EUR-CPUFASTSET-DIRECT-LITERALS scoped EUR/Wine:**
  E604 serves all 65 residual words in e355. Wine `k_p61bks`
  verifies 67 original loads, the copy and fill paths through BIOS
  HLE, 780 mixed mirror reads, e354 attachment and standard CLI
  creation, verification and reuse.
  [Evidence](../rom_data_graphics.md#e604-european-cpufastset-literals-at-runtime).
- [x] **ROMDATA-01-EUR-CPUSET-1399-BANKS scoped EUR/Wine:** E517
  `8nt835h5` ties the five raw ROM calls to states 1 and 3 and
  authenticates two payload intervals, both 52-byte overlaps and the
  repeated 8,000-byte source. The transfer counts exclude the 232-byte
  gap. The last 128 bytes belong to the existing UI bank.
  [Evidence](../rom_data_graphics.md#e517-european-vram-loader-cpuset-sources).
- [x] **ROMDATA-04-EUR-CPUSET-1399-BANKS scoped EUR/Wine:** E518
  `2t9frxi_` verifies the 66,784-byte family in `e320-d319`,
  five original copies with altered backing, the existing UI owner,
  full state equality and `e319-d318` attachment. Creation, reuse and
  verification pass. Build `0o7fr_dm` uses hash-verified inputs from
  read-only recovery of the external volume.
  [Evidence](../rom_data_graphics.md#e518-european-vram-loader-runtime).
- [x] **ROMDATA-01-EUR-ROW-PAIR-SOURCE-PROJECTION scoped EUR/Wine:** E519
  `mps06f1y` and `2smdx7sg` verify all four `08139c44` callers,
  the adjoining CPUSet copy and the five `3adc88` reader roots.
  The plan accounts for 10,452 unowned bytes in 14 spans.
  [Evidence](../rom_data_graphics.md#e519-european-row-copy-and-color-mode-sources).
- [x] **ROMDATA-04-EUR-ROW-PAIR-BANKS scoped EUR/Wine:** E520
  `iiv6ks_f` verifies all 14 new spans in `e321-d320`, five fixed
  copies and 15 Color Mode reader cases with altered backing.
  Full saved state equality, both gaps, the mode-3 owner and
  `e320-d319` attachment pass.
  [Evidence](../rom_data_graphics.md#e520-european-row-copy-and-color-mode-runtime).
- [x] **ROMDATA-04-EUR-CPUSET-TITLE-POST-LANGUAGE-TRACE scoped EUR/Wine:**
  E526 `pcntsfjd` follows the retained E154 French title selection and
  known E162 input. The 872-frame window observes dispatcher states 9,
  10 and 255. Both loaders remain unobserved. The stored language ends
  at `1`. [Evidence](../rom_data_graphics.md#e526-european-title-language-continuation).
- [x] **ROMDATA-04-EUR-CPUSET-COLD-STATE3 scoped EUR/Wine:** E527
  `dwcnk1hg` reaches state 3 on clean startup. The three original
  copies use the extracted `e323-d322` bank with altered backing and
  match the raw-ROM result, guest clock, audio and full state.
  [Evidence](../rom_data_graphics.md#e527-european-cold-start-vram-loader).
- [x] **ROMDATA-04-EUR-STARTUP-CALLBACK-TABLE scoped EUR/Wine:** E528
  `qhrwrz0g` verifies all twelve slots and two boot literals with
  altered ROM backing, full state equality and `e323-d322` attachment.
  [Evidence](../rom_data_ui_raw_transfers.md#e528-european-startup-callback-table).
- [x] **ROMDATA-04-EUR-STARTUP-DISPATCHER-ROOTS scoped EUR/Wine:** E530
  `9xc0yybf` publishes the 39 previously unowned words of the dispatcher and
  its request helpers. All 39 original loads and the ordinary slot-5 route
  pass with altered backing. State, clock and audio agree in the ordinary
  pair, and `e324-d323` attachment passes.
  [Evidence](../rom_data_ui_raw_transfers.md#e530-european-startup-dispatcher-literal-pools).
- [x] **ROMDATA-04-EUR-TITLE-CALLBACK-ROOTS scoped EUR/Wine:** E531
  `22985_8p` verifies the 69 words and 71 readers of the two original title
  callbacks, ordinary child registration and state-3 loader entry, full
  state equality and `e325-d324` attachment.
  [Evidence](../rom_data_ui_raw_transfers.md#e531-european-title-callback-literal-pools).
- [x] **ROMDATA-04-EUR-TITLE-FRONTEND-ROOTS scoped EUR/Wine:** E532
  `uor3beuv` verifies all 256 new readers, eleven switch targets and four
  fallback cases. The ordinary opening completes 19 position pairs with
  540 matching requests, equal state and audio, and `e326-d325` attachment.
  [Evidence](../rom_data_ui_raw_transfers.md#e532-european-title-frontend-source-bank).
- [x] **ROMDATA-04-EUR-TITLE-COLOR-MODE-CURSOR scoped EUR/Wine:** E533
  `nalxy6kd` verifies all three cursor positions and mode 0 to 2 confirmation
  from the E129 title menu. The 46 reads match with altered ROM backing,
  equal state, video and audio, and `e327-d326` attachment.
  [Evidence](../rom_data_obj.md#e533-european-title-color-mode-cursor).
- [x] **ROMDATA-04-EUR-CPUSET-INTRO-STATE1 scoped EUR/Wine:** E529
  `r_nl_ca7` confirms English at the first-entry chooser and reaches
  state 1 after both introduction phases. The two original copies match
  19,444 bytes with altered backing. Guest clock, audio and full state agree.
  [Evidence](../rom_data_graphics.md#e529-european-vram-loader-after-the-introduction).
- [x] **ROMDATA-01-EUR-CPUSET-RESOLVED-RESIDUALS scoped EUR/Wine:** E521
  `w84svoqj` reconciles all 16 resolved E516 calls with `e321-d320`.
  The seven remaining calls copy 5,056 unowned bytes of executable
  support and 52 bytes of initializer data.
  [Evidence](../rom_data_graphics.md#e521-european-direct-cpuset-residuals).
- [x] **ROMDATA-01-EUR-CPUSET-DECLARED-INITIALIZERS scoped EUR/Wine:**
  E522 `tpy1pbna`, `zjebrwxi` and `w89397al` authenticate one set
  of constructor defaults, two counted lists and eight indirect
  records. The plan contains 204 unowned bytes in 12 spans.
  [Evidence](../rom_data_graphics.md#e522-european-state-initializer-sources).
- [x] **ROMDATA-04-EUR-CPUSET-INITIALIZER-FAMILIES scoped EUR/Wine:**
  E523 `9p2mkou5` verifies publication, three direct paths, all eight
  indirect records, complete state equality and `e321-d320` attachment.
  The blend owner, two unclassified gap bytes and constructor peers
  retain their prior routing.
  [Evidence](../rom_data_graphics.md#e523-european-state-initializer-runtime).
- [x] **ROMDATA-04-EUR-SIGNED-DELTA-TABLE scoped EUR/Wine:** E555
  `hszbu_3b` verifies all 48 signed entries and the source word,
  with 96 typed requests over 52 altered source bytes. Cases 48 and
  255 bypass the table. Full state, guest clock and `e337-d336`
  attachment agree. Missing-table rejection preserves the active owner.
  [Evidence](../rom_data_graphics.md#e555-european-signed-map-delta-runtime).
- [x] **ROMDATA-02-EUR-SIGNED-DELTA-DATASET-VERIFY-REUSE:** E557
  `z7fmbzql` verifies all 157 files of each retained revision on
  Wine. The materialized e338 manifest matches E555. `prepare`
  reuses the selected e338 generation with all file hashes intact.
  [Evidence](../rom_data_graphics.md#e557-european-signed-delta-cli-verification-and-reuse).
- [x] **ROMDATA-01-EUR-SIGNED-DELTA-CALLER-REGISTRY:** E556
  `785naf3v` authenticates the three direct draw calls, the
  complete five-mode switch and the stage 9 producer of mode 1.
  The 256-entry outer switch already has owners for its table and root.
  [Evidence](../rom_data_graphics.md#e556-european-world-node-drawing-dispatch).
- [x] **ROMDATA-04-EUR-WORLD-NODE-DISPATCH-BANK scoped EUR/Wine:**
  E558 `ua5x_s_7` serves all 52 bytes from the two typed packets.
  Five targets, four bypasses, two draw windows, preserved owners,
  adjacent bytes, full state and `e338-d337` attachment pass.
  [Evidence](../rom_data_graphics.md#e558-european-world-node-dispatch-runtime).
- [x] **ROMDATA-02-EUR-WORLD-NODE-DISPATCH-CLI scoped EUR/Wine:** E559
  `k44ipd3_` verifies 157 retained e339 files against the E558 manifest
  and the exact ROM. `prepare` reuses the generation with every file
  and selector hash intact.
  [Evidence](../rom_data_graphics.md#e559-european-world-node-dispatch-cli-verification-and-reuse).
- [x] **ROMDATA-01-EUR-WORLD-STATE-TASK-LITERALS:** E560 `tedgyw0j`
  identifies all 372 words and 381 literal readers in the bounded
  world task across its 256 switch entries. It classifies the eight
  common tails and selector 68's cycle against original code.
  [Evidence](../rom_data_graphics.md#e560-european-world-state-task-literal-census).
- [x] **ROMDATA-04-EUR-WORLD-STATE-TASK-LITERAL-BANK scoped EUR/Wine:**
  E561 `y1oruut7` serves the complete 357-word bank and enables page `34`.
  All 381 original load sites, the 15 earlier word owners, 24 mixed
  mirror reads, final full state and e339 attachment pass.
  [Evidence](../rom_data_graphics.md#e561-european-world-state-task-literal-runtime).
- [x] **ROMDATA-02-EUR-WORLD-STATE-TASK-LITERALS-CLI scoped EUR/Wine:**
  E562 `yid7rliw` stages e340 against the E561 hashes and retains the
  verified dataset. The standard CLI verifies 157 files and reuses the
  ready generation with all file and selector hashes intact.
  [Evidence](../rom_data_graphics.md#e562-european-world-state-task-cli-verification-and-reuse).
- [x] **ROMDATA-04-EUR-WORLD-STATE-TASK-LITERALS-GIZA-TRAVEL scoped EUR/Wine.**
  E563 `802fd3zx` passes all 33 retained E550 travel frames with
  the original backing of all 357 new words altered. Slot 47 accounts
  for 29 dispatches and 116 typed reads across four new words.
  Per-frame state, clock, images, OAM, dispatch and five audio streams
  match. The 22 input guards pass and Wine drains.
  [Evidence](../rom_data_graphics.md#e563-european-world-state-literals-during-giza-travel).
- [x] **ROMDATA-04-EUR-WORLD-STATE-TASK-LITERALS-GENERATED scoped EUR/Wine.**
  E564 `if47kps4` verifies one generated block per original load.
  All 381 typed reads cover the 372 words, including 15 earlier owners,
  with original backing altered and state and clock equal per load.
  [Evidence](../rom_data_graphics.md#e564-european-world-state-literals-through-generated-code).
- [x] **ROMDATA-01-EUR-WORLD-STATE-TASK-LINKED-TABLES scoped EUR/Wine.**
  E565 `g0_w9rrh` finds all seven immediate ten-byte stack copies among
  181 aligned calls to the authenticated helper. The complete projection
  has 70 unowned source bytes and five unowned literals. Two world-task
  literals already have an e340 owner.
  [Evidence](../rom_data_runtime.md#e565-european-ten-byte-stack-copy-sources).
- [x] **ROMDATA-04-EUR-LITERAL-TEN-BYTE-STACK-COPIES scoped EUR/Wine.**
  E566 `r2a5swsy` adds all seven copies and five residual literals in
  `e341-d340`. The seven original paths make 77 typed requests with
  altered backing. State, clock, 144 mirror boundary reads and both
  raw gaps agree. e340 attaches and a missing current group is rejected.
  [Evidence](../rom_data_runtime.md#e566-european-ten-byte-stack-copies-at-runtime).
- [x] **ROMDATA-02-EUR-LITERAL-TEN-BYTE-STACK-COPIES-CLI-REUSE scoped EUR/Wine.**
  E567 `xcsq9618` verifies all 157 files against the E566 manifest
  using the standard Windows CLI. `prepare` reuses the selected
  generation with matching file and selector hashes.
  [Evidence](../rom_data_runtime.md#e567-european-stack-copy-dataset-verification-and-reuse).
- [x] **ROMDATA-01-EUR-LITERAL-FIXED-BYTE-COPY-CENSUS scoped EUR/Wine.**
  E568 `uqy1fdv4` authenticates all 120 immediate-size, literal-source
  calls in the 181-pattern census. It joins e341 owners and leaves
  91 unowned payload ranges and 97 literal words on 99 affected paths.
  [Evidence](../rom_data_runtime.md#e568-european-fixed-size-literal-byte-copy-census).
- [x] **ROMDATA-04-EUR-LITERAL-FIXED-BYTE-COPY-BANK scoped EUR/Wine.**
  E569 `77d8ytdh` adds 526 payload bytes and 388 literal bytes to
  `e342-d341`. All 99 original paths use the extracted bank with altered
  backing. Exact state and clock, 2,256 mirror boundary reads, both raw
  gaps and e341 attachment pass.
  [Evidence](../rom_data_runtime.md#e569-european-fixed-size-byte-copies-at-runtime).
- [x] **ROMDATA-02-EUR-LITERAL-FIXED-BYTE-COPY-BANK-CLI scoped EUR/Wine.**
  E570 `9c5u5ikm` creates `e342-d341` from an empty root, matches all
  157 file identities against E569, runs `rom-data verify`, and reuses
  the exact generation and selector. The verified data is retained
  on the internal disk in `qc09ozju`.
  [Evidence](../rom_data_runtime.md#e570-european-fixed-size-byte-copy-cli-publication).
- [x] **ROMDATA-01-EUR-BYTE-COPY-REMAINING-DIRECT-SETUPS scoped EUR/Wine.**
  E571 `gr7xv4qr` and `wq5etv7t` cover the other 61 direct patterns,
  including the eight earlier RAM literals. All 13 computed sizes
  resolve to 264 bytes. Four ROM-copy paths share two payloads.
  The e342 join finds 216 unowned bytes across two payloads and 52
  literal words. The 40 dynamic source domains remain open.
  [Evidence](../rom_data_runtime.md#e571-remaining-european-direct-byte-copy-arguments).
- [x] **ROMDATA-04-EUR-BYTE-COPY-DIRECT-ARGUMENT-BANK scoped EUR/Wine.**
  E572 `0z1brzgc` adds the two E571 payloads and 52 argument words
  in `e343-d342`. All 53 literal readers and four original copy paths
  pass with altered backing, exact state and clock and 648 mirror
  boundary checks. The earlier owner at `12969c` and e342 attachment pass.
  [Evidence](../rom_data_runtime.md#e572-european-direct-byte-copy-argument-bank-at-runtime).
- [x] **ROMDATA-02-EUR-BYTE-COPY-DIRECT-ARGUMENT-BANK-CLI scoped EUR/Wine.**
  E573 `e3sb3wpw` creates `e343-d342` from an empty internal resource
  root, verifies all 157 files against E572, and reuses the same
  generation and selector. Internal retention `f4gl9ktu` passes.
  [Evidence](../rom_data_runtime.md#e573-european-direct-byte-copy-cli-publication).
- [x] **ROMDATA-01-EUR-BYTE-COPY-PRODUCER-CENSUS scoped EUR/Wine.**
  E574 `rd18kcew`, `e4k9r2zs` and `w7i6m4kp` classify all 40
  dynamic setups into eight producer families and bound the 264-byte
  EWRAM loop at `08c00a`. The e343 ownership join `d7fx1ud0` finds
  84 unowned literal words across 85 original readers.
  [Evidence](../rom_data_runtime.md#e574-european-dynamic-byte-copy-producer-families).
- [x] **ROMDATA-04-EUR-BYTE-COPY-PRODUCER-LITERALS scoped EUR/Wine.**
  E575 `unsgvy6q` serves all 84 E574 residual words in `e344-d343`.
  The 85 affected original loads pass with altered backing, identical
  state and clock and 1,008 mirror boundary checks. All 40 earlier
  owners remain intact. The e343 predecessor attaches.
  [Evidence](../rom_data_runtime.md#e575-european-byte-copy-producer-literals-at-runtime).
- [x] **ROMDATA-02-EUR-BYTE-COPY-PRODUCER-LITERALS-CLI scoped EUR/Wine.**
  E576 `bdfakqb6` creates `e344-d343` from an empty resource root.
  The manifest and packet match E575 and all 157 hashes match. The
  standard CLI verifies the files and reuses the unchanged generation
  and selector. The current dataset is retained internally in `3i4ioqmk`.
  [Evidence](../rom_data_runtime.md#e576-european-byte-copy-producer-literal-cli-publication).
- [x] **ROMDATA-01-EUR-BYTE-COPY-SHARED-SLOT-PRODUCERS scoped EUR/Wine.**
  E577 `rzp7_338` and `3y34xpii` authenticate the seven direct
  `030027f4` producers and the backing slot definitions. The e344 join
  `ui3_rhik` finds 27 unowned words across 27 reads. The eight-entry
  dispatcher table already has complete ownership.
  [Evidence](../rom_data_runtime.md#e577-european-shared-byte-copy-pointer-producers).
- [x] **ROMDATA-04-EUR-BYTE-COPY-SHARED-SLOT-LITERALS scoped EUR/Wine.**
  E578 `fj32mu8e` serves the 27 E577 residual words in `e345-d344`.
  All 27 original reads pass with altered backing, exact state and
  clock and 324 mirror boundary checks. The e344 predecessor, 24
  earlier literal owners and the dispatcher table are preserved.
  [Evidence](../rom_data_runtime.md#e578-european-shared-slot-literals-at-runtime).
- [x] **ROMDATA-02-EUR-BYTE-COPY-SHARED-SLOT-LITERALS-CLI scoped EUR/Wine.**
  E579 `mm0k4grq` creates `e345-d344` from an empty resource root,
  matches the E578 manifest and packet and verifies all 157 file hashes.
  The same generation and selector are reused. The current dataset is
  retained internally in `7sglfxj4`.
  [Evidence](../rom_data_runtime.md#e579-european-shared-slot-literal-cli-publication).
- [x] **ROMDATA-01-EUR-BYTE-COPY-HELPER-FIELD-PRODUCERS scoped EUR/Wine.**
  E580 `mdd2l_wy` traces six setter calls and three indexed writes to
  `[0200f438] + 0x18`. It bounds the nested constructor's input records
  to EWRAM under a valid selector, joins the existing UI template bank
  and identifies two complete unowned switches and ten literal words.
  [Evidence](../rom_data_runtime.md#e580-european-helper-field-producers-and-dispatch-tables).
- [x] **ROMDATA-04-EUR-BYTE-COPY-HELPER-FIELD-DISPATCH scoped EUR/Wine.**
  E581 `x1m7j60t` serves both E580 switches with their roots and ten
  producer words in `e346-d345`. All 18 dispatch paths, six guards,
  ten producer loads, 168 mirror boundary checks and e345 attachment
  pass. [Evidence](../rom_data_runtime.md#e581-european-helper-field-runtime-integration).
- [x] **ROMDATA-02-EUR-BYTE-COPY-HELPER-FIELD-DISPATCH-CLI scoped EUR/Wine.**
  E582 `5v5__08d` creates `e346-d345` from an empty root, matches
  both E581 packets and all 157 file hashes, and reuses the generation
  and selector without writes. The verified dataset is retained in
  `tjyv_m4d`. [Evidence](../rom_data_runtime.md#e582-european-helper-field-cli-publication).
- [x] **ROMDATA-01-EUR-BYTE-COPY-204-CONTEXT-BANK scoped EUR source plan.**
  E583 `qtufl1m9` traces two allocation paths, four selectors and all
  14 record copy sources. Five- and six-slot ranges and the work record
  fit the matching allocation. The e346 join identifies 46 residual
  literal words. [Evidence](../rom_data_runtime.md#e583-european-204-byte-context-record-bank).
- [x] **ROMDATA-04-EUR-BYTE-COPY-204-CONTEXT-LITERALS scoped EUR/Wine.**
  E584 `rdvwbe4l` serves all 46 E583 words in `e347-d346` and verifies
  all original loads, 552 mirror boundary checks and e346 attachment.
  [Evidence](../rom_data_runtime.md#e584-european-context-record-literals-at-runtime).
- [x] **ROMDATA-02-EUR-BYTE-COPY-204-CONTEXT-LITERALS-CLI scoped EUR/Wine.**
  E585 `4u4irudf` creates `e347-d346` from an empty root, matches the
  E584 packet and all 157 file hashes, and reuses the same generation
  and selector without writes. The dataset is retained in `67w2lo4y`.
  [Evidence](../rom_data_runtime.md#e585-european-context-record-cli-publication).
- [x] **ROMDATA-01-EUR-BYTE-COPY-SCRATCH-RESTORES scoped EUR source plan.**
  E586 `1u8w8ztb` matches all seven restores to their saves of the
  same IWRAM block. It bounds six context spans for matching allocations
  and identifies 22 residual literal words in e347.
  [Evidence](../rom_data_runtime.md#e586-european-80-byte-scratch-restore-bank).
- [x] **ROMDATA-04-EUR-BYTE-COPY-SCRATCH-RESTORE-LITERALS scoped EUR/Wine.**
  E587 `1ai5ud0i` serves all 22 E586 residual words in `e348-d347`.
  The 22 original reads, 264 mixed boundary checks, raw gap and e347
  attachment pass. [Evidence](../rom_data_runtime.md#e587-european-scratch-restore-literals-and-cli).
- [x] **ROMDATA-02-EUR-BYTE-COPY-SCRATCH-RESTORE-LITERALS-CLI scoped EUR/Wine.**
  The same E587 unit creates `e348-d347` from an empty root, matches
  the new packet and all 157 file hashes, and reuses the generation
  and selector without writes. The dataset is retained in `8x8kiufl`.
  [Evidence](../rom_data_runtime.md#e587-european-scratch-restore-literals-and-cli).
- [x] **ROMDATA-01-EUR-BYTE-COPY-COUNTED-MESSAGE-CONTRACT scoped EUR.**
  E588 `wm8ubq4h` verifies the 12- and 16-byte loops, the two u16
  narrowings in their allocation path, and ownership of all five
  identified support words in e348. The mathematical nonwrapping
  ceilings are 5,453 and 4,090 records respectively.
  [Evidence](../rom_data_runtime.md#e588-european-counted-message-copy-contract).
- [x] **ROMDATA-01-EUR-BYTE-COPY-CACHED-OBJECT-PRODUCERS scoped EUR.**
  E589 `m2fn_94l` and `fo895xwa` trace both four-byte copies, the
  cache writer, reset and direct allocation origins. The fixed seed
  and fill vector already have e348 owners. E589 resolves the source
  extent for two switch tables and 33 additional literals.
  [Evidence](../rom_data_runtime.md#e589-european-cached-object-copy-bank).
- [x] **ROMDATA-04-EUR-BYTE-COPY-CACHED-OBJECT-TABLES scoped EUR/Wine.**
  E590 `mdbpggu3` serves 216 bytes in `e349-d348`. All 21
  dispatch targets, three bypasses, 33 literal readers, 420
  boundary checks and e348 attachment pass. The same unit verifies
  standard CLI creation, verification and reuse of all 157 files.
  The generation is retained in `ryyko0b0`.
  [Evidence](../rom_data_runtime.md#e590-european-cached-object-tables-and-literals).
- [x] **ROMDATA-01-EUR-BYTE-COPY-INDEXED-EXCHANGE-SOURCES scoped EUR/Wine.** E591
  source plan `8qonq3tc` traces both sorter callers to a 256-entry
  buffer, bounds the zero-mode path over 130,472 physical input
  pairs and identifies 130 unowned bytes. Wine retry `odifpwrw`
  matches all 1,916 disassembled halfwords and drains. The first
  attempt `_25x267l` timed out at startup and drained.
  [Evidence](../rom_data_runtime.md#e591-european-indexed-exchange-and-direction-lists).
- [x] **ROMDATA-04-EUR-BYTE-COPY-INDEXED-EXCHANGE-TABLES scoped EUR/Wine.**
  E592 `bqipxuqu` serves both direction lists, 18 switch destinations
  and 13 support words in `e350-d349`. The 61 typed checks, five
  bypasses, 204 boundaries and two raw neighbors pass, along with
  e349 attachment and the 157-file CLI lifecycle. The e350
  generation is retained in `mcafhefi` as the E594 predecessor.
  [Evidence](../rom_data_runtime.md#e592-european-indexed-exchange-tables-at-runtime).
- [x] **ROMDATA-01-EUR-BYTE-COPY-FIVE-BYTE-LIST scoped EUR/Wine.**
  E593 plan `1lt3a6fp` traces the registered `0x98a`-byte context,
  its 128 five-byte slots, the full six-row direction bank and
  the five-state switch. Wine unit `18_slpld` emitted all 1,528
  requested halfwords and drained. The plan passes after correcting
  the expected register in the verifier. It identifies 164 unowned
  bytes. [Evidence](../rom_data_runtime.md#e593-european-five-byte-list-and-direction-bank).
- [x] **ROMDATA-04-EUR-BYTE-COPY-FIVE-BYTE-LIST-TABLES scoped EUR/Wine.**
  E594 `tvct974j` serves all six rows, five guarded destinations and
  30 literal words in `e351-d350`. The original forward and reverse
  readers, 69 typed requests, two bypasses, 384 mixed-width mirror
  checks, both neighboring owners, e350 attachment and the 157-file
  CLI lifecycle pass. The verified e351 generation is retained in
  `j6bvjbkq`. [Evidence](../rom_data_runtime.md#e594-european-five-byte-list-tables-at-runtime).
- [x] **ROMDATA-01-EUR-BYTE-COPY-STACK-PRODUCER-BANKS scoped EUR/Wine.**
  E595 `i952tupg` traces all eight scroll-shadow fields and the three
  signed palette component inputs. It authenticates the 230 published
  programs and their 503 component records, both existing switches and
  all three counted lists. The e351 ownership join leaves 15 literal
  words (60 bytes). [Evidence](../rom_data_runtime.md#e595-european-scroll-and-palette-stack-producers).
- [x] **ROMDATA-04-EUR-PALETTE-TASK-LITERALS scoped EUR/Wine.**
  E596 `8894ngti` serves all 15 task and list words in `e352-d351`.
  The original loads, 180 mixed-width mirror reads, e351 attachment
  and the 157-file CLI lifecycle pass. The verified e352 generation
  is retained in `ll6dkegp`.
  [Evidence](../rom_data_runtime.md#e596-european-palette-task-literals-at-runtime).
- [x] **ROMDATA-01-EUR-CPUSET-LATER-STATE-TABLES scoped EUR/Wine:** E524
  `_ar1qo7z` authenticates both eight-word scroll tables and all four
  paired readers. The E522 `tpy1pbna` window establishes the complete
  shadow alias copy. The plan contains 132 unowned bytes in eight spans.
  [Evidence](../rom_data_graphics.md#e524-european-scroll-register-tables).
- [x] **ROMDATA-04-EUR-SCROLL-REGISTER-TABLES scoped EUR/Wine:** E525
  `tasoaf_9` verifies all nine original stack copies, live shadow reads,
  the MMIO argument handoff, neighboring bytes and `e322-d321` attachment.
  [Evidence](../rom_data_graphics.md#e525-european-scroll-register-runtime).
- [x] **ROMDATA-04-EUR-CPUSET-COLOR-MODE-PAIR-BANKS scoped EUR/Wine:**
  E534 `p_2bg22f` verifies all three eight-word tables and both complete
  banks. Twenty controlled cases make 6,324 matching requests with altered
  backing. The shared palette owner, destination bytes, full state, clock
  and `e328-d327` attachment pass.
  [Evidence](../rom_data_graphics.md#e534-european-paired-color-mode-cpuset-banks).
- [x] **ROMDATA-04-EUR-CPUSET-SCANLINE-BLEND-BANK scoped EUR/Wine:**
  E535 `jj5k7xz5` verifies the entire 480-halfword bank, two source
  literals, both original setup paths and 120 original copies with altered
  backing. All destination buffers, guest clock, complete state and
  `e329-d328` attachment agree.
  [Evidence](../rom_data_graphics.md#e535-european-scanline-blend-coefficient-bank).
- [x] **ROMDATA-04-EUR-INDEXED-VRAM-SELECTORS scoped EUR/Wine:** E536
  `n0nowibq` publishes both complete tables and five literals. The
  original paths make 692 matching selector requests and reach 264
  programs across six archives with altered backing. VRAM, full state,
  the raw gap and `e330-d329` attachment pass.
  [Evidence](../rom_data_indexed_graphics.md#e536-european-indexed-vram-selector-tables).
- [x] **ROMDATA-04-EUR-WORLD-MAP-LOOKUPS scoped EUR/Wine:** E537
  `64uc09_7` publishes both complete tables and three literals. The
  two label paths and all 35 calendar cases make 196 matching requests
  with altered backing. The table aliases, scratch, VRAM, guest clock,
  full state and `e331-d330` attachment pass.
  [Evidence](../rom_data_indexed_graphics.md#e537-european-world-map-label-and-calendar-lookups).
- [x] **ROMDATA-04-EUR-WORLD-MAP-LOOKUPS-CALENDAR-TRAVEL:** E550
  `ycsv0f81` passes 33 ordinary Giza travel frames with the 100 E537
  bytes altered. At frame 19147 the original Thumb interpreter reads
  the calendar literal and English month 2 byte through the extracted
  data. Full state, clock, video, OAM, dispatch and audio agree. Wine
  drains.
- [x] **ROMDATA-04-EUR-WORLD-MAP-LOOKUPS-LABELS:** E551 confirms the
  original normal Select renderer for slot 8 and the Area List builder
  for all 29 enabled slots. Both paired Wine runs match all 202 frames
  with all 100 E537 backing bytes altered and 60 typed requests.
  Reconciliation `biljwb2l` verifies the drained Wine unit `72b0p6g0`
  and its protected inputs after the private-input retention guard.
- [x] **ROMDATA-04-EUR-WORLD-MAP-LOOKUPS-STARTUP:** E552 `thd38sqm`
  starts at the original startup selector at frame 900 and chooses
  French before loading File No. 2. At frame 2224 the original
  interpreter reads the French month 3 offset and its literal from
  the extracted dataset. All 1,580 frames match with all 100 E537
  backing bytes altered. The trace and input guards pass, and Wine
  drains.
- [x] **ROMDATA-04-EUR-WORLD-MAP-LOOKUPS-GENERATED-LOADS:** E553
  `_tm3qa43` translates the six original literal and data loads in
  isolated blocks. The 93 generated requests cover all 100 E537
  bytes and both aliases. Complete state and clock match the
  interpreter with the backing spans altered. Wine drains.
- [x] **ROMDATA-04-EUR-TILEMAP-RECTANGLES scoped EUR/Wine:** E538
  `z2k72eer` publishes three complete rectangles and six caller words.
  It verifies 2,116 matching reads with altered backing, both padding
  and clipping behavior, the five localized loader cases, state and
  `e332-d331` attachment.
  [Evidence](../rom_data_ui_raw_transfers.md#e538-european-tilemap-rectangles).
- [x] **ROMDATA-01-EUR-BIOS-LZ77-DB09C-BANK scoped EUR/Wine:** E597
  `t889c308` reconciles 828 structurally matched type-3 VRAM rows
  against e352. It authenticates the three uncovered rows and their
  counted list branches, including the six-row variant at `3a16a0`.
  The type-3 payload and directory delta totals 322 bytes.
  [Evidence](../rom_data_runtime.md#e597-european-tilemap-transfer-list-bounds).
- [x] **ROMDATA-04-EUR-TILEMAP-COUNTED-TYPE3-LISTS scoped EUR/Wine:** E598
  serves the 322 bytes from the two extracted resources. Wine `jf_6_agl`
  verifies six list setups, the zero-count guard, all three original
  decompression paths with BIOS HLE, 132 mixed mirror reads, e352
  attachment and standard CLI creation, verification and reuse.
  [Evidence](../rom_data_runtime.md#e598-european-counted-type-3-transfers-at-runtime).
- [x] **ROMDATA-01-EUR-BIOS-LZ77-VARIANT-CATALOG scoped EUR/Wine source
  inspection:** E511 `9tvij354` and `k4q47vxl` trace the five selected
  relative loads and the writer of state field `0x0c`. The authenticated
  162-record variant field is empty, and the known direct initializer
  supplies flag zero. [Evidence](../rom_data_graphics.md#e511-background-descriptor-variant-lz77-paths).
- [x] **ROMDATA-01-EUR-BIOS-LZ77-208CE-CALLER-CENSUS scoped EUR/Wine:**
  E599 `v7dgs0xl` traces the base at state offset `+4` and its two
  known writers. All 162 catalog variant fields are zero. The complete
  14-slot state table and its two literal words have 64 unowned bytes
  in e353. [Evidence](../rom_data_graphics.md#e599-european-background-relative-lz77-inputs).
- [x] **ROMDATA-04-EUR-BACKGROUND-VARIANT-STATE-DISPATCH scoped EUR/Wine:**
  E600 serves the 14 destinations and two base words in e354. Wine
  `w41te2k6` verifies the original branches, two guard inputs, 44 typed
  reads, mirror boundaries, e353 attachment and CLI creation,
  verification and reuse.
  [Evidence](../rom_data_graphics.md#e600-european-background-variant-state-dispatch).
- [x] **ROMDATA-01-WHOLE-BANK-OWNERSHIP-AUDIT scoped EUR/Wine:** compare
  complete declared bank intervals against retained manifests with
  `rom-data audit-ownership`. Wine `f19ckm1j` checks synthetic alias, overlap
  and gap accounting and compares the same four EUR source projections against
  E300 and E301. E301 declares 102,792 of 105,853 selected bytes owned.
  [Usage](../rom_data.md#inspect-source-ownership-across-banks).
- [x] **ROMDATA-01-EUR-RELATIVE-BANK-CENSUS scoped static:** E426 scans
  bounded direct Thumb-call patterns to the known relative-directory resolver;
  nearby candidates are the two already managed 103-entry directories.
  [Evidence](../rom_data_graphics.md#e426-relative-bank-resolver-census).
- [x] **ROMDATA-01-EUR-GRAPHICS-GROUP-RECONCILIATION scoped static:** E427
  reconciles 20 retained groups against E298: all tables and 95 target starts
  have owners; five `71e6f8` bank starts remain unowned.
  [Evidence](../rom_data_indexed_graphics.md#e427-european-graphics-pointer-group-reconciliation).
- [x] **ROMDATA-01-EUR-GRAPHICS-DECLARED-EXTENTS scoped EUR/Wine metadata**
  E443 `_ifl87zb` verifies E301 ownership of 177,593 declared bytes across
  20 tables and all 100 selected source intervals.
  [Evidence](../rom_data_indexed_graphics.md#e443-declared-extents-of-the-20-retained-european-groups).
- [x] **ROMDATA-01-EUR-INDEXED-ARCHIVE-RESIDUAL scoped EUR/Wine source inspection:**
  E506 `tm40tpfz` reconciles all 78 canonical archives against `e315-d314`.
  Three complete tables and five direct roots identify 31 unowned archives
  with 852 programs and 50 absent source spans including caller words.
  [Evidence](../rom_data_indexed_graphics.md#e506-european-indexed-archive-census).
- [x] **ROMDATA-04-EUR-INDEXED-ARCHIVE-BANKS scoped EUR/Wine:** E507
  `e2wb1r9a` publishes 31 complete archives, three tables and 16 root
  words. Checks pass for creation, reuse, verification, predecessor
  attachment, 70 original selector cases and all 852 programs with altered
  backing. [Evidence](../rom_data_indexed_graphics.md#e507-european-indexed-reader-banks).
- [x] **ROMDATA-01-EUR-INDEXED-ARCHIVE-MODE-CENSUS scoped static:** E508
  `6z8swjot` checks both modes and all widths at every byte offset
  for complete contiguous archives. All 78 match E506 and 77 have
  complete `e316-d315` ownership. `3b8fbc` lacks an exact address word
  in all three ROM mirrors. [Evidence](../rom_data_indexed_graphics.md#e508-indexed-archive-mode-and-width-census).
- [x] **ROMDATA-01-LOCALIZED-RAW-71E6F8-WHOLE-BANK scoped EUR/static:** E428
  bounds five 896-byte physical intervals with independent successor roots and
  finds 1,280 unowned prefix bytes. [Evidence](../rom_data_ui_raw_transfers.md#e428-european-71e6f8-bounded-bank-plan).
- [x] **ROMDATA-04-LOCALIZED-RAW-71E6F8-WHOLE-BANK scoped EUR/Wine:** E429
  integrates all five prefixes preserving prior owners and fallback. Wine reader
  `qa7y9h7g` passes source binding, boundaries and 30 original transfer cases;
  production CLI `4j2h1iqg` passes create, reuse and verify.
- [x] **ROMDATA-01-LOCALIZED-RAW-OTHER-BANKS-CENSUS scoped EUR/static:** E430
  authenticates 30 existing transfer views and records candidate successor gaps
  and current owners in `ynlrsmfq`; adjacency does not prove bank extents.
- [x] **ROMDATA-01-LOCALIZED-RAW-GAP-RESIDUAL-E301 scoped EUR/Wine metadata:**
  E440 `d8smp7pd` reconciles all 25 E430 gaps. Of 3,607 unowned E301 bytes,
  3,037 are the E438 stream payloads and 570 still lack attribution.
  [Evidence](../rom_data_ui_raw_transfers.md#e440-e301-ownership-of-the-remaining-gaps).
- [x] **ROMDATA-01-LOCALIZED-RAW-RESIDUAL-CENSUS scoped EUR/static:** E441
  `xbrt1szy` records 50 zero bytes at minimal 4-byte alignment boundaries and
  520 bytes in repeated intervals. Five pointer-shaped words include two whose
  4-byte cells have no E301 source claim. No reader or padding semantics proved.
  [Evidence](../rom_data_ui_raw_transfers.md#e441-shape-of-the-570-unattributed-bytes).
- [x] **ROMDATA-01-LOCALIZED-RAW-RESIDUAL-POINTER-CONTEXT scoped EUR/static:**
  E442 `engiyyrd` finds no matching peer table, exact address word or bounded
  literal-load pattern for the uncovered E441 cells. Indirect reader proof
  remains part of `ROMDATA-01-LOCALIZED-RAW-OTHER-BANKS-ROOTS`.
- [x] **ROMDATA-01-LOCALIZED-RAW-LARGE-GAP-CENSUS scoped EUR/static:** E434
  `xuhbm61i` identifies four five-language pointer-pattern tables in ten
  larger gaps; their source provenance and readers remain unproved.
- [x] **ROMDATA-01-LOCALIZED-RAW-LARGE-GAP-CANDIDATES scoped EUR/readers:**
  E435 `aigv45cr` identifies three indexed archive groups and one custom
  stream group using original reader code; source extents remain open.
- [x] **ROMDATA-01-EUR-ADDITIONAL-INDEXED-FAMILIES scoped EUR/static:** E436
  `dojboxqe` reconstructs all 1,588 programs in 15 archives and identifies
  92,304 unowned bytes across 29 spans, including tables, caller literals and
  selected embedded prefixes; original execution and later tails remain open.
- [x] **ROMDATA-04-EUR-ADDITIONAL-INDEXED-FAMILIES scoped EUR/Wine:** E437
  Wine reader `8rpdw185` passes all 15 original decoders and generated
  representative paths; production CLI `ba5u5ozl` passes create/reuse/verify.
- [x] **ROMDATA-01-EUR-ADDITIONAL-CUSTOM-FAMILY scoped EUR/static:** E438
  `av4gexqa` reconstructs all five streams and identifies 3,061 currently
  unowned bytes in seven spans, including table and caller literal.
- [x] **ROMDATA-04-EUR-ADDITIONAL-CUSTOM-FAMILY scoped EUR/Wine:** E499
  publishes all five E438 streams and selection data in
  `graphics.ui-custom-banks`. Wine `afav76ye` passes the five original
  decodes and transfers with altered backing and the CLI command handler.
  The `e311-d310` manifest attaches with its original UI resource.
  [Evidence](../rom_data_ui_graphics.md#e499-additional-european-custom-stream-runtime).
- [x] **ROMDATA-01-EUR-CUSTOM-DECODER-ROOTS scoped EUR/static:** E500
  `ao1dmjoc` authenticates 30 literal arguments selecting 24 streams.
  It bounds the six partly or wholly unowned streams and 26 pointer
  words, including the existing OBJ property-word alias.
  [Evidence](../rom_data_ui_graphics.md#e500-literal-selected-european-custom-streams).
- [x] **ROMDATA-04-EUR-CUSTOM-DECODER-LITERALS scoped EUR/Wine:** E501
  publishes all 33 E500 residual spans and preserves the existing
  property word and prior owners. Wine `ms1i9nsv` proves the 26
  original literal loads, six original decodes, mixed mirror reads
  and `e312-d311` attachment with the exact earlier UI file.
  [Evidence](../rom_data_ui_graphics.md#e501-literal-selected-european-graphics-runtime).
- [x] **ROMDATA-01-EUR-CUSTOM-DECODER-COMPUTED-SOURCES scoped EUR/static:**
  E502 `67k4v45y` attributes all 43 remaining E500 sites, verifies
  the complete declared families against `e313-d312` and identifies
  31 unowned source-base words.
  [Evidence](../rom_data_ui_graphics.md#e502-computed-european-decoder-sources).
- [x] **ROMDATA-04-EUR-CUSTOM-DECODER-ROOT-LITERALS scoped EUR/Wine:**
  E503 publishes all 31 E502 residual words. Wine `bc73k4y1` passes
  32 original reader paths, 64 table lookups with altered source bytes,
  normal preparation and `e313-d312` attachment.
  [Evidence](../rom_data_ui_graphics.md#e503-source-base-literals-for-the-european-custom-decoder).
- [x] **ROMDATA-01-EUR-RELATIVE-TEXT-CALLER-ROOTS scoped EUR/static:**
  E504 `1dau_2pf` and `ngz6rt4l` trace the immediate argument
  paths for the 16 retained callers and reconcile all 197 declared
  localized text and keyboard source-root words with `e314-d313`.
  [Evidence](../rom_data_text.md#e504-original-text-caller-sources).
- [x] **ROMDATA-04-EUR-LOCALIZED-TEXT-ROOTS scoped EUR/Wine:** E505
  publishes 192 E504 literals. Wine `wmqakvh1` verifies all 197
  original source-root loads, six fallback cases, normal preparation
  and explicit `e314-d313` attachment.
  [Evidence](../rom_data_text.md#e505-extracted-european-text-selector-roots).
- [x] **ROMDATA-01-LOCALIZED-RAW-GAPS-ALIGNED-CENSUS scoped EUR/static:** E431
  `z5tr1bdh` finds 30 consecutive candidate values targeting the `71e694`
  gaps, six per language at 192-byte steps; their original use is unproved.
- [x] **ROMDATA-01-LOCALIZED-RAW-GAPS-30-READER scoped EUR/static:** E432
  `it7ywjrs` authenticates the original selector, queue-helper inputs and 30
  192-byte projections, plus their two tables and root literals; original guest
  bounds and ordinary invocation remain open.
- [x] **ROMDATA-04-LOCALIZED-RAW-GAPS-30-RUNTIME scoped EUR/Wine:** E433
  extracts all 30 selected resources and their tables, preserving prior owners
  and fallback. Wine reader `z19k6u4o` passes original selector/queue/DMA;
  production CLI `0vd50_u1` passes create, reuse and verify.
## Recovered items

- [x] **ROMDATA-04-LOOP-AUDIT-BUILD-ENOSPC:** complete the audit CLI compilation
  against the retained 845-file snapshot. Cross-build and independent artifact
  verification passed. The original unit's cleanup refused Cargo hard links and
  its output remains retained. [Result](../changes/2026-11-04-recover-rom-data-audit-cli-build.json).
- [x] **ROMDATA-04-E127-OCTONARY-FULL-FILTER:** execute the complete corrected
  octonary runtime filter with e127-d126 expectations. Owned bytes, boundary
  reads, coherent-tamper rejection and four native/interpreter state-clock
  cases passed together. [Result](../changes/2026-11-04-verify-e127-octonary-full-filter.json).
- [x] Preserve the recovered slot-job runtime/CLI and seventh compact OBJ
  model/runtime/CLI outcomes after their earlier storage failures. These have
  subsequent PASS evidence; the old failures do not create another rerun task.
  [Slot-job evidence](../changes/2026-10-26-consume-european-slot-job-lookup.json),
  [seventh model](../changes/2026-11-03-model-european-compact-obj-seventh-root.json),
  [seventh runtime](../changes/2026-11-03-publish-european-compact-obj-seventh-root.json),
  [seventh CLI](../changes/2026-11-03-verify-european-compact-obj-seventh-cli.json).
- [x] **ROMDATA-04-CONTEXT-3710D4-CLI:** the EUR e159 production CLI creates,
  reuses and verifies 104 matching files; its bounded Wine world-map run
  observes four context bytes (`27uqnksb`). Other consumers remain open.
- [x] **ROMDATA-04-SUBSTITUTION-371158-CLI:** the EUR e160 production CLI
  creates, reuses and verifies 104 matching files under Wine (`mgaon9d6`).
  Its bounded world-map scene reads no substitution callback bytes.
- [x] **ROMDATA-04-RANGE-37140C-CLI:** the EUR e161 production CLI creates,
  reuses and verifies 105 matching files under Wine (`emoffrjv`). Its bounded
  world-map scene reads no range-lookup bytes.
- [x] **ROMDATA-04-ADJACENT-371464-CLI:** the EUR e162 production CLI creates,
  reuses and verifies 106 matching files under Wine (`j4r9sopl`). Its bounded
  world-map scene reads no tilemap geometry bytes.
- [x] **ROMDATA-04-SCRIPT39-REGISTRY-CLI:** the EUR e163 production CLI creates,
  reuses and verifies 107 matching files under Wine (`vgo1cewu`). Its bounded
  world-map window reads no opcode-39 pose bytes.
- [x] **ROMDATA-04-SCRIPT39-SPECIAL-CLI:** the EUR e164 production CLI creates,
  reuses and verifies 108 matching files under Wine (`72_aby76`). Its bounded
  world-map window reads no new special-pose bytes.
- [x] **ROMDATA-05-E162-SCENES scoped:** compare four retained checkpoints for
  three frames each (`ig6dmb65`) and an eight-frame production cold boot
  (`dcq3ml1a`) on EUR/Wine. No selected new-source reads occurred in the
  checkpoint windows; the cold boot read no geometry bytes.

## 1. Correct validation reports

- [x] **RVR-01 — Resource counts:** replace stale hard-coded resource/revision
  summaries in the affected private tests with values from the actual tested
  manifest. The earlier full octonary e127 report said 98; its correction is
  recorded below. Audit the other checklist filters for the same discrepancy.
  Close when the changed reports agree with the manifest and their relevant
  reruns pass. Preserve old evidence verbatim.
  [Observed discrepancy](../changes/2026-11-04-verify-e127-octonary-full-filter.json),
  [octonary test](../../crates/recomp/src/rom_data/compact_obj_animations_octonary_runtime_tests.rs).
  - [x] Correct the octonary report's current and prior resource counts and
    rerun its full EUR/Wine filter. Its report and generated e127 manifest
    both say 100, all 97 prior resources match, and the report retains its
    existing fields. [Recovery](../changes/2026-11-04-fix-octonary-validation-report.json).
  - [x] Correct the UI-context report counts and verify its complete e127
    EUR/Wine filter. The corrected report matches the manifests (100 current,
    98 prior). [Recovery](../changes/2026-11-04-prepare-ui-context-validation.json).
  - [x] Correct table-graphics revision/resource/file reporting and compare
    the complete generated file set with its manifest. The Wine test and an
    independent result/input check pass; its original unit is FAIL because
    retention rejected a test-created save state. Diagnostics remain retained.
    [Recovery](../changes/2026-11-04-verify-e127-table-graphics.json).
  - [x] Correct the conditional four-byte lookup report and verify its full
    e127 EUR/Wine filter against the authenticated e95 manifest and payloads.
    The report matches 100 current and 85 prior resources.
    [Recovery](../changes/2026-11-04-verify-e127-conditional-lookup.json).
  - [x] Correct the packed lookup report and verify its e127 EUR/Wine filter
    against authenticated e96 inputs. It reports 100 current/86 prior resources.
    [Recovery](../changes/2026-11-04-verify-e127-packed-lookup.json).
  - [x] Correct descriptor-bank, bank-zero and property-mask report counts and
    verify their complete e127 EUR/Wine filters. Reports match the manifests:
    100 current and 87, 88 and 89 prior resources, respectively.
    [Recovery](../changes/2026-11-04-verify-e127-descriptor-mask-regressions.json).
  - [x] Correct the primary compact OBJ report counts and run its complete
    e127 EUR/Wine filter. Its report matches 100 current and 90 authenticated
    e100 predecessor resources. [Recovery](../changes/2026-11-04-verify-e127-primary-compact-obj.json).
  - [x] Correct and validate the secondary through septenary compact OBJ
    reports. Their complete e127 EUR/Wine filters match the authenticated
    current and predecessor manifests. [Recovery](../changes/2026-11-04-recover-compact-obj-report-counts.json).
  - [x] Correct the original compact-catalog report and its aggregate counts;
    the complete e127 EUR/Wine filter passes under RVR-18.
    [Recovery](../changes/2026-11-04-verify-e127-original-compact-catalog.json).
  - [x] Correct the separate five-loop assertion to the 81 objects present in
    e127 and the accepted e111 report. Its complete current EUR/Wine filter
    passes against the authenticated e110 catalog. [Recovery](../changes/2026-11-04-verify-e127-five-loop-catalog.json).

## 2. Run the older tests whose revision expectations changed

- [x] **RVR-23 — e129 affected regressions:** 38 EUR/Wine filters pass: eight
  compact OBJ, five conditional lookup, seven data/lifecycle, full catalog and
  default selectors, and sixteen historical catalog filters. Predecessor
  projections are authenticated against retained manifests; reports separate
  unchanged resources from the preserved previous OBJ projection. Inputs pass
  and successful scratch is removed. Ordinary marker use and deferred platforms
  remain separate. [Evidence](../changes/2026-11-05-publish-conditional-ram-slot-obj-markers.json).

- [x] **RVR-24 — e130 affected regressions:** 38 EUR/Wine full filters pass: 13 compact/conditional, seven data/lifecycle, two complete catalog/default selector and 16 historical catalog comparisons. Historical projections are authenticated against retained manifests; prior OBJ projections remain preserved. Protected inputs pass and successful scratch is removed. Ordinary use and deferred platforms remain separate. [Evidence](../changes/2026-11-05-verify-e130-historical-regression-matrix.json).

- [x] **RVR-21 — e128 affected regressions:** primary through octonary full
  filters pass with authenticated e100..e107 predecessors; RVR-09..13 pass with
  authenticated e95..e99 predecessors. Dynamic fragments, table graphics,
  clan alias, UI context and RVR-19/20 lifecycle filters also pass. The complete
  catalog and selected new-selector filters pass, and a previous-bank report
  distinguishes 61 identical banks from 62 preserved projections. Inputs were
  guarded and successful runtime scratch removed.
  [Evidence](../changes/2026-11-04-integrate-default-selectors-6c1e78.json).
- [x] **RVR-22 — Updated historical catalog filters:** the changed `6c1e78`
  and five-loop full filters pass on e128 under EUR Wine with e118 and e110
  catalog reconstructions authenticated against their retained manifest hashes.
  The former covers 118 frames and five native cases; the latter verifies the
  previous-bank report and 48 native cases. Guarded inputs passed and successful
  scratch was removed. [Evidence](../changes/2026-11-04-integrate-default-selectors-6c1e78.json).

The [finite-loop change record](../changes/2026-11-03-extend-european-compact-catalog-from-finite-loops.json)
explicitly records updated older test expectations without their reruns.
The following source files now contain e127-d126/100-resource expectations.
The octonary full filter above is already recovered.

For each item, select the exact filter, verify its compiled source identity,
and inspect required predecessor inputs before launching. If a predecessor
dataset was retired, determine the smallest authenticated comparison required
by this test; do not recreate every historical dataset. Closed scene replays
and accepted new-only filters are not implicitly selected by this list.

Close each item only after its complete selected filter passes, preservation
checks pass, and the record names the tested revision and precise scope.

- [x] **RVR-02 — Primary compact OBJ:** the complete
  `european_compact_obj_managed_native_reads` filter passes on e127-d126 under
  EUR Wine with authenticated e100 predecessor files. It checks 2,028 bytes,
  mixed boundaries, coherent-tamper rejection, ten typed selectors and raw gap
  selector 8 with full state/clock equality; 40 typed native bytes. Protected
  inputs passed and successful runtime scratch was removed.
  [Evidence](../changes/2026-11-04-verify-e127-primary-compact-obj.json).
- [x] **RVR-03 — Secondary compact OBJ:** the full e127-d126 EUR/Wine filter
  checks 334 bytes, boundaries, coherent-tamper rejection and five selector
  cases with full state/clock equality and 16 typed native bytes. Its report
  matches 100 current and 91 authenticated e101 predecessor resources; guarded
  inputs passed and runtime scratch was removed.
  [Evidence](../changes/2026-11-04-recover-compact-obj-report-counts.json).
- [x] **RVR-04 — Tertiary compact OBJ:** full e127-d126 EUR/Wine filter passes 108 source bytes, boundaries, tamper rejection and three full state/clock selector comparisons with eight typed native bytes. Report counts match 100 current and 92 authenticated e102 resources; guarded inputs passed and scratch was removed. [Evidence](../changes/2026-11-04-recover-compact-obj-report-counts.json).
- [x] **RVR-05 — Quaternary compact OBJ:** full e127-d126 EUR/Wine filter passes 202 source bytes, boundaries, tamper rejection and five full state/clock selector comparisons with 16 typed native bytes. Report counts match 100 current and 93 authenticated e103 resources; guarded inputs passed and scratch was removed. [Evidence](../changes/2026-11-04-recover-compact-obj-report-counts.json).
- [x] **RVR-06 — Quinary compact OBJ:** full e127-d126 EUR/Wine filter passes 140 source bytes, boundaries, tamper rejection and three full state/clock selector comparisons with eight typed native bytes. Report counts match 100 current and 94 authenticated e104 resources; guarded inputs passed and scratch was removed. [Evidence](../changes/2026-11-04-recover-compact-obj-report-counts.json).
- [x] **RVR-07 — Senary compact OBJ:** full e127-d126 EUR/Wine filter passes 756 source bytes, boundaries, tamper rejection and eight full state/clock selector comparisons with 28 typed native bytes. Report counts match 100 current and 95 authenticated e105 resources; guarded inputs passed and scratch was removed. [Evidence](../changes/2026-11-04-recover-compact-obj-report-counts.json).
- [x] **RVR-08 — Septenary compact OBJ:** full e127-d126 EUR/Wine filter passes 20 source bytes, boundaries, tamper rejection and two full state/clock selector comparisons with four typed native bytes. Report counts match 100 current and 96 authenticated e106 resources; guarded inputs passed and scratch was removed. [Evidence](../changes/2026-11-04-recover-compact-obj-report-counts.json).
- [x] **RVR-09 — Four-byte conditional lookup:** the complete
  `european_conditional_lookup_managed_native_reads` filter passes on e127
  under EUR Wine. It checks all 296 bytes, three native prefixes, six indices,
  state/clock equality and tamper rejection. The e95 predecessor copy was
  authenticated against its retained manifest and removed with test scratch.
  [Evidence](../changes/2026-11-04-verify-e127-conditional-lookup.json).
- [x] **RVR-10 — Packed conditional lookup:** the full
  `european_conditional_packed_managed_native_reads` filter passes on e127
  under EUR Wine. It checks 132 bytes, boundaries, metadata14 alias composition,
  two native prefixes, full state/clock equality and tamper rejection. Its e96
  predecessor copy was authenticated and removed with test scratch.
  [Evidence](../changes/2026-11-04-verify-e127-packed-lookup.json).
- [x] **RVR-11 — Conditional descriptor banks:** the complete e127 EUR/Wine
  filter passes: 5,564 source bytes, five native prefixes and eight cases each,
  full state/clock equality and tamper rejection. The 87-resource e97
  predecessor was authenticated and removed with test scratch.
  [Evidence](../changes/2026-11-04-verify-e127-descriptor-mask-regressions.json).
- [x] **RVR-12 — Descriptor bank zero:** the complete e127 EUR/Wine filter
  passes: 124 source bytes, three native prefixes and five cases each, full
  state/clock equality and tamper rejection. The 88-resource e98 predecessor
  was authenticated and removed with test scratch.
  [Evidence](../changes/2026-11-04-verify-e127-descriptor-mask-regressions.json).
- [x] **RVR-13 — Property masks:** the complete e127 EUR/Wine filter passes:
  140 source bytes, one native prefix and six boundary indices, full state/clock
  equality and tamper rejection. The 89-resource e99 predecessor was
  authenticated and removed with test scratch.
  [Evidence](../changes/2026-11-04-verify-e127-descriptor-mask-regressions.json).
- [x] **RVR-14 — Dynamic raw fragments:** the full
  `european_dynamic_fragments_managed_reads` filter passes in EUR/Wine with
  e127-d126. It checks all 1,304 bytes, seven source spans and boundaries, a
  raw/managed DMA state-clock pair, predecessor preservation and transactional
  tamper rejection. The other filters were not selected by this recovery.
  [Evidence](../changes/2026-11-04-verify-e127-dynamic-fragments.json).
- [x] **RVR-15 — Table-selected graphics:** the complete
  `european_table_graphics_managed_native_and_lifecycle` test passes on e127
  under EUR Wine; independent verification confirms the corrected manifest
  report and protected inputs. The original unit is FAIL because its cleanup
  guard retained a test-created save state. The failed unit and diagnostics are
  preserved. [Evidence](../changes/2026-11-04-verify-e127-table-graphics.json).
- [x] **RVR-16 — Clan table alias:** the full
  `european_clan_alias_managed_reads` filter passes with e127-d126 under EUR
  Wine. It preserves the e94-d93 predecessor resources, checks 20 alias bytes,
  42 selector cases with full state/clock equality and transactional rejection.
  [Evidence](../changes/2026-11-04-verify-e127-clan-alias-regression.json).
- [x] **RVR-17 — UI context templates:** the full
  `european_ui_context_templates_match_source_and_native_readers` filter passes
  in EUR/Wine with e127-d126: all 256 category inputs, eleven copy and eleven
  coordinate prefixes, 308 typed native bytes and full state/clock equality.
  Coherent edits are rejected in memory; 98 prior resource records match. The
  corrected report matches both manifests (100 current, 98 prior).
  [Evidence and limits](../changes/2026-11-04-prepare-ui-context-validation.json).
- [x] **RVR-18 — Original compact-catalog projection:** the complete original
  filter passes with e127-d126 under EUR Wine. Its manifest-derived report
  covers 63 banks, 330 spans and 20,257 bytes; all 205 represented selectors
  and 63 out-of-projection probes pass full state/clock comparisons. The first
  99 e126 resources match, guarded inputs pass, and scratch was removed.
  Earlier extension-specific proofs remain separate.
  [Evidence](../changes/2026-11-04-verify-e127-original-compact-catalog.json).

## 3. Complete targeted lifecycle evidence

- [x] **ROMDATA-05-E170-BASE-SAVE-IDENTITY:** E170 EUR/Wine `_mjaz8sl`
  verifies equal snapshot bytes and bidirectional snapshot/cartridge-save
  interchange with and without the unmodified base dataset. Invalid snapshot
  identity, version, checksum or payload and a wrong-ROM dataset are rejected
  transactionally; invalid restart boot state cannot overwrite a synthetic
  save. Cartridge files remain raw game-format data without a dataset-identity
  header. GUI, game-save semantics, mods and deferred platforms remain open.
  [Evidence](../rom_data_runtime.md#identity-snapshots-and-diagnostics).
- [x] **ROMDATA-05-E170-GUI-LOAD-UNDO:** Wine/Xvfb `o9pxy5_a` exercises actual
  Load, Undo and reload on the Bank route in isolated raw/managed sessions.
  Complete-state hashes and clocks match at all six endpoints, including the
  repeated 120-frame route after reload; the managed range counter totals 46
  bytes versus 23 in the single-pass run. This uses aggregate counters and
  endpoint checks, not per-frame video/audio or native Windows evidence.
  [Evidence](../rom_data_runtime.md#european-bounded-range-lookup).
- [x] **ROMDATA-05-E170-GUI-BACKUP-RESTORE:** Wine/Xvfb `xssda1xe` restores a
  synthetic backup over a different test save using the actual menu, loads the
  Bank slot and repeats its 120-frame input. Raw and managed state hashes and
  clocks match at five endpoints; 46 range bytes are counted across both
  passes. Other scenes, real saves, per-frame audio/video, native Windows,
  mods and the broader lifecycle criteria remain open.
  [Evidence](../rom_data_runtime.md#european-bounded-range-lookup).
- [x] **ROMDATA-05-E170-UNALIGNED-SOURCE-READS:** EUR/Wine `8_1wpiix` checks
  5,459,217 odd halfword and 8,159,411 non-word-aligned word offsets fully
  covered by the E170 source union. Bus and native API match original bytes
  across three mirrors with inverted backing ROM. Mixed covered/uncovered
  accesses beyond sampled boundaries, guest instructions, scenes and other
  platforms remain open. [Evidence](../rom_data_runtime.md).

- [x] **RVR-19 / ROMDATA-03/05 — Failed catalog replacement:** the e127
  EUR/Wine disk reload test rejects both a missing catalog and a structurally
  valid edit with an updated manifest hash. The active owner and complete
  machine state remain unchanged; that owner still serves a catalog byte and
  the untouched committed generation can be reattached and read. Inputs were
  guarded and test scratch removed. This tests disk attachment, not an injected
  interruption during generation writing. [Evidence](../changes/2026-11-04-verify-catalog-disk-replacement-failures.json).
- [x] **RVR-20 / ROMDATA-05 — UI context resource lifecycle:** an e127
  EUR/Wine test makes a selected dataset copy unavailable, verifies failed
  reattachment, exact Load/Undo/Restart states and retained owner, and reads
  all 220 typed bytes after each operation. A fresh owner is reconstructed from
  the restored copy and also reads all 220 bytes. Guarded inputs passed and
  synthetic state files and scratch were removed. [Evidence](../changes/2026-11-04-verify-ui-context-resource-lifecycle.json).

## 4. Fill ordinary-use gaps with source-backed scenes

- [x] **ROMDATA-04-LOCALIZED-TABLE-GRAPHICS-ORDINARY:** White Flowers entry
  reads three aggregated groups and passes a 700-frame EUR Wine raw/managed
  pair. The separate CLI does not identify exact groups; all 40 banks, eight
  tables and consumers are not claimed as ordinary coverage.
  [Evidence](../rom_data_ui_graphics.md#ordinary-table-extension-reachability-remains-partial).
- [x] **ROMDATA-04, compact OBJ e101–e107:** IN-08 Kent's Ball scene observes
  senary bank `6c6928` selector 2 and passes a 600-frame EUR Wine raw/managed
  pair. Other selectors, banks, consumers and full animations remain open.
  [Evidence](../rom_data_obj.md#ordinary-european-senary-selector-2).
- [x] **ROMDATA-04, UI context templates:** extend ordinary coverage beyond the
  prior template 5 copy: IN-08 Action observes template 2 and passes a 64-frame
  EUR Wine raw/managed pair. Other records and consumers remain open.
  [Evidence](../rom_data_ui.md#category-selected-ui-context-templates).
- [x] **ROMDATA-04-COMPACT-CATALOG-ORDINARY:** IN-08 Red Spring observes
  bank `6c1e78` selector 5 and passes a 600-frame EUR Wine raw/managed pair.
  The accepted 480-frame Star Cross proof remains intact; other banks, selectors,
  animations and consumers remain open.
  [Evidence and limits](../rom_data_compact_catalog.md#european-6c1e78-ordinary-route-candidates).
- [x] **ROMDATA-04-LOOP-COMPACT-CATALOG-ORDINARY:** a distinct IN-08 Blue Screw
  scene observes `6c1e78` selector 6 and passes a 600-frame EUR Wine pair,
  extending the previously accepted selector 5 and Soil Evidence, Freezeblink
  and Stardust scenes. Other roots, selectors and complete animations remain
  open; the conditional `6c4c50` Alpha lead still lacks a suitable EUR scene.
  [Evidence and limits](../rom_data_compact_catalog.md#european-soil-evidence-ordinary-route).
- [x] **ROMDATA-04, octonary 6cc124:** observe Roulette selectors 0 and 1 and
  extend the EUR Wine raw/managed comparison to 1,200 frames. Selector 2,
  complete animation and other consumers remain open.
  [Evidence](../rom_data_obj.md#ordinary-roulette-producer-and-eur-validation).

### Additional open ROM-data work through E158

- [x] **ROMDATA-01-CONTEXT-3AE42C-NATIVE-LANGUAGES scoped:** E170 Wine
  `4yp7q7yd` follows ordinary selections 1–4 and return to 0 with generated
  dispatch. Each value changes as expected, both selected title-cursor
  coordinates receive direct generated API reads, and full state, clock,
  video, OAM, dispatch and audio match per frame. Direct native reads of the
  separate `3ae42c` bank were not covered by that check; the global writer/value
  domain remains open.
  [Evidence](../rom_data_obj.md).
- [x] **ROMDATA-01-CONTEXT-3AE42C-DIRECT-NATIVE scoped:** E170 Wine `arfmrs12`
  follows five ordinary startup selections and attributes both bytes of each
  position pair to direct generated API reads. All 2,120 raw/managed frames
  match state, clock, video, OAM, dispatch and audio with source bytes altered.
  Other readers, values, scenes and platforms remain open.
  [Evidence](../rom_data_obj.md).
- [x] **ROMDATA-04-INDEXED-DIRECT-COLD-PREFIX:** the original acquisition helper
  replays the authenticated neutral input from cold to frame 180 under Wine;
  `v89740hr` verifies the retained checkpoint matches after draining only its
  131,072 silent output samples, exactly as the accepted continuation already
  does. The shifted input matches the original events. Other routes and the
  full recorded acquisition remain outside this result.
  [Evidence](../rom_data_indexed_graphics.md).
- [x] **ROMDATA-04-INDEXED-DIRECT-FULL-RECORDED-ROUTE:** E170 Wine `klmjn8sv`
  compares all 8,820 frames from the authenticated frame-180 origin through
  the recorded frame-9,000 endpoint. With both archive spans and caller literals
  inverted during execution, the archives serve 302 and 3,292 bytes; full state,
  clock, video, OAM, dispatch and five nonempty audio streams match each frame.
  The pair itself uses a legacy translation and does not establish historical
  endpoint identity. Other scenes, consumers and platforms remain open.
  [Evidence](../rom_data_indexed_graphics.md).
- [x] **ROMDATA-04-INDEXED-HISTORICAL-ENDPOINT scoped:** the recorded Wine
  continuation using retained guarded translation `qpbgtmmw` matches the
  historical frame-9,000 complete state after normalization of audio output,
  tap enablement and host mixer shadows (`0gj2cglj`). The earlier legacy-object
  attempt `tagk77bt` remains FAIL and retains its guest-state differences.
  This separate replay does not repeat the legacy raw/managed pair with the
  guarded object; other routes and platforms remain open.
- [x] **ROMDATA-04-INDEXED-GUARDED-PAIR scoped:** E170 Wine `u75gcclc` uses
  the guarded translation and matches 11 ordinary raw/managed frames with the
  two archive sources and caller literals altered in the managed ROM copy.
  Both archives have positive typed reads; state, clock, video, OAM, dispatch
  and audio match, with nonempty mixed audio. Other scenes, consumers and
  platforms remain open. [Evidence](../rom_data_indexed_graphics.md).
- [x] **ROMDATA-01-TITLE-INVENTORY-RECONCILE scoped static:** `d83mbwp2`
  joins the retained title-language/main/opening Wine samples to E228. All
  62/8/8 previously unowned sampled bytes have declared sources; earlier Wine
  already exercised the five title-selector choices. This does not prove other
  routes or current per-read dispatch.
  [Evidence](../rom_data_runtime.md#e248-title-and-opening-inventory-reconciliation).
- [x] **ROMDATA-04-TITLE-MAIN-BANK-NATIVE scoped:** E170 Wine `8j504dl0`
  starts from a protected EUR save with `FFTA_PATCH_SPR=0`, follows the retained
  boot input and compares 3,885 raw/managed frames. All five nonempty headers
  are read through the generated API with their sources altered; full state,
  clock, video, OAM, dispatch and audio match. The default hook route remains
  separately interpreter-scoped. [Evidence](../rom_data_obj.md).
- [x] **ROMDATA-04-TITLE-MAIN-BANK-COMPLETE-ANIMATION scoped:** E170 Wine
  `ntggzh1c` verifies all six original sequence phases and their 63 consecutive
  exclusive header frames, then the animator completion flag. A 180-frame
  raw/managed pair matches state, clock, video, OAM, dispatch and nonempty
  audio with altered list sources. Other banks, producers and scenes remain
  open. [Evidence](../rom_data_obj.md).
- [x] **ROMDATA-04-METADATA14-ID1-ALIAS-NATIVE-READS scoped:** attribute all
  five row requests on the recorded EUR battle route to direct generated-code
  memory API calls while preserving the 240-frame raw/managed comparison.
  Wine `1gs1xgeu` and the unwrapped regression `0zpte7lm` pass; this does not
  identify the individual guest PCs or cover other routes.
- [x] **ROMDATA-01-CONTEXT-3710D4-DIRECT-NATIVE scoped:** Wine `ax_5va8t`
  attributes all four context-3 requests and four typed bytes on the recorded
  world-map route to direct generated API calls. The 41-frame raw/managed pair
  matches state, clock, video, OAM, dispatch and audio with altered source bytes.
  Other contexts, callers and the full reader ABI remain open.
  [Evidence](../rom_data_indexed_graphics.md).
- [x] **ROMDATA-01-TEXT-READER-COMPLETE-PREFIX-DOMAIN:** both original reader
  prefixes match raw state and clock over all 256 byte indices and `0x100`
  aliases in interpreter and generated instruction dispatch: 2,048 E170 Wine
  cases, each word served exactly once from typed resources with all table
  backing bytes inverted (`u43_buss`). Prefixes stop before callback invocation;
  ordinary indices, callback semantics and other consumers remain open, and
  generated blocks may fall back to interpretation. [Evidence](../rom_data_text.md).
- [x] **ROMDATA-01-TEXT-READER-FULL-BYTE-DOMAIN:** audit physical ownership
  for the original registry readers' full byte-index address range against
  E169, preserving independently rooted neighboring data and distinguishing
  conditional addresses from ordinary index reachability. Static audit
  `nw66w3v6` finds 158 assigned and 98 unowned words, all in `371158..37140c`;
  93 are zero and five resemble Thumb ROM pointers. Source audit `xf27x8sa`
  authenticates their complement to the 75 earlier words and dispatcher
  literal. E170 controlled Wine test `sjojlovh` publishes these as a separate
  projection and matches 66 original interpreter/generated prefixes. E170
  recheck `thuu27et` assigns all 256 conditional registry-reader words and
  preserves the previous 158 owners. Production Wine CLI `alfjrf8b` passes
  create/reuse/verify; its three-frame scene reads zero new words. Callback
  semantics, ordinary indices and other dispatcher domains remain open. No
  guest bound is imposed. The stated ownership audit is complete; the remaining
  execution and semantic questions belong to the separate registry and
  substitution tasks above. [Evidence](../changes/2026-11-17-audit-european-text-reader-e170-ownership.json).
- [x] **E134-COMPLETE-FIRST-SEQUENCE-CONTROLLED:** for all 38 frames of the
  original first sequence, compare independent original and translated
  updater/draw calls and verify the selected list and duration. E170 Wine
  `b6uugr9g` passes full state/clock with altered managed backing, covering all
  19 lists used by the sequence. Continuous ordinary animation, the other two
  lists, production-cache coverage and other consumers remain open.
  [Evidence](../rom_data_obj.md#conditional-context-updater-obj-bank-e134).
- [x] **E134-ORDINARY-FIRST-SEQUENCE-SELECTIONS:** the retained EUR startup
  route reads all 38 selector/duration pairs, and one original updater context
  follows the modeled index/countdown sequence. E170 Wine `jusromci` matches
  state, clock, video, OAM, dispatch and five audio streams for 420 frames with
  bank backing altered. A separate raw interpreter observation `n455br6k`
  follows the caller into state 4 with 26 ticks still active, explaining why
  this startup instance does not complete its final hold. An ordinary instance
  that completes it, default-hook/default-cache translated drawing and other
  consumers remain open.
  [Evidence](../rom_data_obj.md#conditional-context-updater-obj-bank-e134).
- [x] **E134-ORDINARY-TRANSLATED-DRAW-PATCH-OFF:** on the recorded EUR startup
  continuation, Wine `an9unydr` attributes 133 direct generated-API header
  reads to the draw dispatch for all 19 sequence-selected lists. The 160-frame
  raw/managed pair matches state, clock, video, OAM, dispatch and audio with
  bank backing altered. This disables the sprite patch after checkpoint load
  and supplements nine observed draw entries; default production-cache and
  default-hook attribution, the final hold and other consumers remain open.
  [Evidence](../rom_data_obj.md#conditional-context-updater-obj-bank-e134).
- [x] **ROMDATA-05-E170-ALL-RESOURCE-LIFECYCLE scoped:** synthetic EUR/Wine
  `i73r4f54` verifies all 10,948,338 declared source bytes with inverted ROM
  backing after failed replacement, Load, Undo, backup restore and restart.
  The owner and expected states persist; individual resource attribution, GUI,
  Fast, guest execution and other platforms remain outside this result.
  [Evidence](../rom_data_runtime.md).
## 5. Resolve prerequisites before selecting further proofs

- [x] **ROMDATA-01-SOIL-EVIDENCE-RAW scoped EUR/Wine:** `tfe8gnqy` captures
  E231 selected-reader addresses during 600 matching Soil Evidence frames;
  3,066 sampled bytes are outside declared sources. This does not attribute PCs.
  [Evidence](../rom_data_runtime.md#e260-soil-evidence-rom-read-inventory).
- [x] **ROMDATA-01-SOIL-EVIDENCE-LZ-PLAN scoped static:** `frkft5lf`
  authenticates three complete sampled LZ77 streams: 1,335 encoded bytes and
  1,640 decoded bytes. The plan publishes no owner.
  [Evidence](../rom_data_graphics.md#e261-soil-evidence-lz77-source-plan).
- [x] **ROMDATA-04-SOIL-EVIDENCE-LZ scoped EUR/Wine:** E232 serves the three
  E261 streams. Wine reader `e262-soil-lz-readers-wine-v7ya7ht6`, scene `e262-soil-lz-scene-wine-knhlea70`, CLI `e262-soil-lz-cli-wine-6ld8ewbe` and
  sample join `e262-soil-lz-sample-residual-twyv42n7` pass. [Evidence](../rom_data_graphics.md#e262-soil-evidence-lz77-runtime-sources).
- [x] **ROMDATA-01-SOIL-UPPER-READER-SITES scoped EUR/Wine:** E285 captures
  all 285 E240 residual bytes; 245 are covered by interpreter-scoped groups
  and 40 are outside those scopes. [Evidence](../rom_data_runtime.md#e285-soil-evidence-upper-residual-reader-sites).
- [x] **ROMDATA-01-SOIL-12BYTE-RECORDS scoped EUR/Wine/static:** E286
  authenticates six selected 12-byte-shaped rows and original stride/branches.
  [Evidence](../rom_data_runtime.md#e286-soil-evidence-twelve-byte-record-plan).
- [x] **ROMDATA-01-SOIL-TYPE3-LINKS scoped EUR/Wine/static:** E287 joins four
  rows, four descriptors and four LZ wrappers to already owned streams; one
  wrapper is shared. [Evidence](../rom_data_runtime.md#e287-soil-evidence-type-3-source-links).
- [x] **ROMDATA-04-SOIL-12BYTE-RECORDS scoped EUR/Wine:** E241 serves the four
  E287 type-3 rows and links without duplicate wrapper/stream ownership. Reader
  `e288-soil-transfer-readers-wine-3f10sxyc`, scene `e288-soil-transfer-scene-wine-ixp_q9mt`, CLI `e288-soil-transfer-cli-wine-ztjvp9z5`, sample join `e288-soil-transfer-sample-residual-tn85nxvm` and prior
  copied-halfword regression `e288-soil-copied-regression-wine-5_4m68dh` pass. [Evidence](../rom_data_runtime.md#e288-soil-evidence-type-3-transfer-runtime).
- [x] **ROMDATA-01-SOIL-TYPES24-SCOPED-PLAN EUR/Wine/static:** E289 authenticates
  104 selected source bytes across both original reader paths, including 78
  sampled bytes. [Evidence](../rom_data_runtime.md#e289-soil-evidence-type-2-and-type-4-source-plan).
- [x] **ROMDATA-04-SOIL-TYPES24-OBSERVED scoped EUR/Wine:** E242 serves the
  E289 selected paths without owning the gap or duplicating the adjacent
  tilemap. Reader `e290-soil-types24-readers-wine-oan65r_2`, scene `e290-soil-types24-scene-wine-lrcwewjg`, CLI `e290-soil-types24-cli-wine-okzybzbi` and sample join
  `e290-soil-types24-sample-residual-tmqi3aq8` pass. [Evidence](../rom_data_runtime.md#e290-soil-evidence-type-2-and-type-4-runtime-sources).
- [x] **ROMDATA-01-SOIL-39E1-READERS scoped EUR/Wine/static:** E291 identifies
  five four-byte range records and eleven four-byte sequence records, including
  30 sampled bytes. [Evidence](../rom_data_runtime.md#e291-soil-evidence-indexed-four-byte-record-plan).
- [x] **ROMDATA-04-SOIL-39E1-RECORDS scoped EUR/Wine:** E243 serves all 64
  E291 source bytes with existing literal and adjacent owners preserved. Wine
  reader `e292-soil-scene-records-readers-wine-3ob0bs_v`, scene `e292-soil-scene-records-scene-wine-vg1kiwv5`, CLI `e292-soil-scene-records-cli-wine-xhag7oue` and
  static join `e292-soil-scene-records-sample-residual-xzombbo8` pass. [Evidence](../rom_data_runtime.md#e292-soil-evidence-indexed-scene-record-runtime).
- [x] **ROMDATA-01-SOIL-UPPER-INDIRECT scoped EUR/Wine/static:** E293
  authenticates five eight-byte records, including 35 sampled bytes, and
  compatible original reader/initializer links. [Evidence](../rom_data_runtime.md#e293-soil-evidence-indirect-eight-byte-record-plan).
- [x] **ROMDATA-04-SOIL-UPPER-INDIRECT scoped EUR/Wine:** E244 serves all 40
  E293 source bytes with existing literal and adjacent owners preserved. Wine
  reader `e294-soil-indirect-records-readers-wine-cp1uz_wj`, scene `e294-soil-indirect-records-scene-wine-y9ussbh4`, CLI `e294-soil-indirect-records-cli-wine-ahnerpan` and
  static join `e294-soil-indirect-records-sample-residual-vrbl28sb` pass. [Evidence](../rom_data_runtime.md#e294-soil-evidence-indirect-record-runtime).
- [x] **ROMDATA-04-SOIL-INDEXED-BYTES scoped EUR/Wine:** E245 serves the six
  witnessed bytes after the E244 indirect record. Wine reader `e295-soil-indexed-bytes-readers-wine-eb4g2qel`,
  scene `e295-soil-indexed-bytes-scene-wine-_fgc_4sp`, CLI `e295-soil-indexed-bytes-cli-wine-ttlz5pdo` and static join `e295-soil-indexed-bytes-sample-residual-hgpyj2zs`
  pass. [Evidence](../rom_data_runtime.md#e295-soil-evidence-indexed-byte-runtime).
- [x] **ROMDATA-01-SOIL-COMPACT-RECORD scoped EUR/Wine/static:** E296
  authenticates a 24-byte Soil compact record and one indexed pointer word,
  including 24 sampled bytes. [Evidence](../rom_data_compact_catalog.md#e296-soil-evidence-compact-record-plan).
- [x] **ROMDATA-04-SOIL-COMPACT-RECORD scoped EUR/Wine:** E246 serves the
  E296 record and observed pointer with prior bank/literal owners. Wine reader
  `e297-soil-compact-record-readers-wine-5w49a8bi`, scene `e297-soil-compact-record-scene-wine-1ti7yhlx`, CLI `e297-soil-compact-record-cli-wine-fr1p_15v` and static join
  `e297-soil-compact-record-sample-residual-_hg2aqh0` pass. [Evidence](../rom_data_compact_catalog.md#e297-soil-evidence-compact-record-runtime).
- [x] **ROMDATA-01-SOIL-REMAINING-SCOPED scoped EUR/Wine/static:** E298
  authenticates six individually observed indexed values, 16 sampled bytes,
  and their existing literal roots. [Evidence](../rom_data_runtime.md#e298-soil-evidence-scoped-indexed-values-plan).
- [x] **ROMDATA-04-SOIL-SCOPED-VALUES scoped EUR/Wine:** E247 serves all 16
  E298 bytes with prior literal owners and fallback. Wine reader `e299-soil-scoped-values-readers-wine-4zlbm5q6`,
  scene `e299-soil-scoped-values-scene-wine-qeu3cp12`, CLI `e299-soil-scoped-values-cli-wine-r4c7x_zi` and static join `e299-soil-scoped-values-sample-residual-248p0qae`
  pass. [Evidence](../rom_data_runtime.md#e299-soil-evidence-scoped-indexed-values-runtime).
- [x] **ROMDATA-01-SOIL-REMAINING-RECTANGLES scoped EUR/Wine/static:** E300
  authenticates two rectangles and one alternative literal, including all 22
  E247 residual sample bytes. [Evidence](../rom_data_graphics.md#e300-soil-evidence-remaining-rectangle-plan).
- [x] **ROMDATA-04-SOIL-REMAINING-RECTANGLES scoped EUR/Wine:** E248 serves
  two rectangles and their alternate literal. Wine reader `e301-soil-remaining-rectangles-readers-wine-ibf9tm98`,
  scene `e301-soil-remaining-rectangles-scene-wine-1o7mbmv_`, CLI `e301-soil-remaining-rectangles-cli-wine-vcu4hnwd` and static join `e301-soil-remaining-rectangles-sample-residual-a7umgmlt`
  pass. [Evidence](../rom_data_graphics.md#e301-soil-evidence-remaining-rectangle-runtime).
- [x] **ROMDATA-01-FIRAGA-SCENE-INVENTORY scoped EUR/Wine:** E302 compares
  606 recorded battle frames and inventories selected readers against E248;
  8,283 distinct observed bytes are outside its source spans.
  [Evidence](../rom_data_gameplay.md#e302-european-firaga-scene-rom-read-inventory).
- [x] **ROMDATA-01-FIRAGA-LZ-PLAN scoped static:** E303 authenticates three
  complete streams covering 3,290 E302 sampled bytes and 5,968 decoded bytes.
  [Evidence](../rom_data_graphics.md#e303-firaga-battle-lz77-source-plan).
- [x] **ROMDATA-04-FIRAGA-LZ scoped EUR/Wine:** E249 publishes the three E303
  streams. Wine readers `6taiimnv`, scene `ugltru8s`, CLI `a19gxpua` and
  static join `higcopsd` pass. [Evidence](../rom_data_graphics.md#e304-firaga-battle-lz77-runtime-sources).
- [x] **ROMDATA-01-FIRAGA-SPRITE-PLAN scoped static:** E305 finds 44 fully
  sampled, disjoint count/payload candidates covering 2,170 bytes.
  [Evidence](../rom_data_runtime.md#e305-firaga-spritepeek-list-candidates).
- [x] **ROMDATA-04-FIRAGA-SPRITE-LISTS scoped EUR/Wine:** E250 serves all
  44 E305 lists. Wine reader `zlctezch`, scene `pa5aamwj`, CLI `h5s9hkgs`
  and static join `qgpr0gm3` pass. [Evidence](../rom_data_runtime.md#e306-firaga-typed-sprite-lists).
- [x] **ROMDATA-01-FIRAGA-3B9E80-SOURCE scoped EUR/static:** E307 authenticates
  two adjacent copied matrices and four literal words, covering 472 sampled
  bytes outside E250 sources. [Evidence](../rom_data_graphics.md#e307-firaga-copied-matrix-source-plan).
- [x] **ROMDATA-04-FIRAGA-COPIED-MATRICES scoped EUR/Wine:** E251 publishes
  both matrices and four literal words; reader `43bpfeqh`, scene `_e603cr2`,
  CLI `e308-firaga-matrices-cli-wine-73v6pnom` and join `q5otx2ur` pass.
  [Evidence](../rom_data_graphics.md#e308-firaga-copied-matrix-runtime).
- [x] **ROMDATA-01-FIRAGA-RESIDUAL-SOURCE scoped EUR/static:** E309 authenticates
  626 + 22 sampled bytes of compact cell data and the associated original
  reader paths. [Evidence](../rom_data_graphics.md#e309-firaga-compact-cell-source-plan).
- [x] **ROMDATA-04-FIRAGA-COMPACT-CELLS scoped EUR/Wine:** E252 serves the E309
  frames, sequence, pointer cell and caller literal. Wine reader `5kbmgbk2`,
  scene `e310-firaga-compact-scene-wine-q89549qz`, CLI `e310-firaga-compact-cli-wine-0ha_kvmp` and join `5soh9_aa` pass.
  [Evidence](../rom_data_graphics.md#e310-firaga-compact-cell-runtime).
- [x] **ROMDATA-01-EUR-COMPACT-CELL-ADJACENT-BANK scoped EUR/Wine**
  E489 `tkbc4ljc` links 77 original caller paths to 50 distinct records.
  The plan records 347 frame slots and 412 sequence entries. E310 owns
  zero of their 24,260 record bytes and 308 constructor literal bytes.
  The final record independently bounds the start of the E457 tilemap bank.
  [Evidence](../rom_data_graphics.md#e489-european-adjacent-compact-cell-source-plan).
- [x] **ROMDATA-01-EUR-COMPACT-CELL-GAP-PRODUCERS scoped EUR/Wine**
  E490 resolves the six E489 gaps as 41 records and 20 alignment
  bytes. Wine `qktsor16` authenticates the original indexed and split
  callers. Wine `x8kcm7a0` verifies the 91-record bank and 630 control
  bytes against E310. The proof covers the declared physical slots.
  [Evidence](../rom_data_graphics.md#e490-complete-european-adjacent-compact-cell-bank).
- [x] **ROMDATA-04-EUR-COMPACT-CELL-BANK-PERSISTENT scoped EUR/Wine**
  E491 `a1lyos30` prepares, reuses and serves the E490 bank's 31,004
  record bytes and 630 control bytes. Both header variants, relative
  offsets and the record bytes at `af048c` are preserved. Original
  reads and outputs match with altered backing. The previous EUR
  `e310-d309` dataset attaches.
  [Evidence](../rom_data_graphics.md#e491-european-compact-cell-bank-resource).
- [x] **ROMDATA-04-EUR-COMPACT-CELL-BANK-ORDINARY scoped EUR/Wine** E493
  uses the retained IN-08 action-12 replay. Wine `pmry89cu` identifies two
  record reads and `00378brf` matches 497 frames with the bank's backing
  bytes altered. Original reads, clock and audio and endpoint state, video
  and OAM agree.
  [Evidence](../rom_data_graphics.md#e493-ordinary-european-compact-cell-bank-reads).
- [x] **ROMDATA-01-EUR-COMPACT-CELL-INTERIOR-REFERENCE scoped EUR/Wine**
  E494 `qpfvixus` matches all 119 aligned constructor references and
  accounts for ten payload words. The original indexed decoder copies
  `3cf5d8..3cf5dc` into program 36's output as literal bytes. All ten
  payload words already have resource owners.
  [Evidence](../rom_data_graphics.md#e494-european-compact-cell-bank-reference-audit).
- [x] **ROMDATA-01-EUR-COMPACT-CELL-BYTE-MODE-ROUTES scoped EUR/Wine**
  E495 `ysi2u14e` attributes all five byte-mode constructor sites and
  joins eight actions against 345 authenticated checkpoints.
  [Evidence](../rom_data_graphics.md#e495-european-compact-cell-byte-mode-routes).
- [x] **ROMDATA-04-EUR-COMPACT-CELL-BYTE-MODE-ORDINARY scoped EUR/Wine**
  E496 `073j23ye` verifies Abate, action 338, through task 345 child
  slot 6 and primary task 333. Both byte-mode records match across 407
  frames with altered cartridge backing and the extracted bank attached.
  [Evidence](../rom_data_graphics.md#e496-ordinary-european-compact-cell-byte-mode-reads).
- [x] **ROMDATA-04-EUR-COMPACT-CELL-INDEXED-SLOT1 scoped EUR/Wine**
  E497 `adwf4_b_` confirms Sidewinder, task 184 and indexed slot 1.
  The 448-frame altered-backing replay matches 43 record trace events.
  [Evidence](../rom_data_graphics.md#e497-ordinary-european-compact-cell-selector-1).
- [x] **ROMDATA-04-EUR-COMPACT-CELL-INDEXED-SLOT0 scoped EUR/Wine**
  E498 `_ser15qi` confirms Wyrmkiller, task 127 and indexed slot 0.
  The 425-frame altered-backing replay matches 35 record trace events.
  [Evidence](../rom_data_graphics.md#e498-ordinary-european-compact-cell-selector-0).
- [x] **ROMDATA-01-EUR-COMPACT-CELL-ALTERNATE-DECODER scoped EUR/Wine**
  E492 `vgbeflbq` proves byte runs for all ten value-14 frames and checks
  the halfword decoder across the other 483 frames. The controlled
  original maps match every decoded frame, with the E491 file hash
  reproduced by normal extraction.
  [Evidence](../rom_data_graphics.md#e492-european-compact-cell-frame-decoder).
- [x] **ROMDATA-01-FIRAGA-412050-SOURCE scoped EUR/static:** E311 authenticates
  176 candidate bytes, 172 sampled, and the original indexed OBJ readers.
  [Evidence](../rom_data_obj.md#e311-firaga-indexed-obj-source-plan).
- [x] **ROMDATA-04-FIRAGA-OBJ-BANK scoped EUR/Wine:** E253 serves the E311
  descriptor, sequence and directory, reusing 18 lists and adding the empty
  list to guest/host ownership. Reader `za6f9c7v`, scene `e312-firaga-obj-scene-wine-3d6gbyaw`, CLI `e312-firaga-obj-cli-wine-qe3bcmsl`
  and join `0hdjkda7` pass.
  [Evidence](../rom_data_obj.md#e312-firaga-indexed-obj-runtime).
- [x] **ROMDATA-01-FIRAGA-6B368E-SOURCE scoped EUR/static:** E313 authenticates
  a compact OBJ bank, three empty lists and selected indirect roots covering
  66 sampled bytes. [Evidence](../rom_data_obj.md#e313-firaga-compact-obj-source-plan).
- [x] **ROMDATA-04-FIRAGA-COMPACT-OBJ-BANK scoped EUR/Wine:** E254 serves the
  E313 compact bank and roots, reusing seven lists and adding three empty
  lists to guest/host ownership. Reader `e314-firaga-compact-obj-readers-wine-uag8crl9`, scene `e314-firaga-compact-obj-scene-wine-00m4jnor`, CLI
  `e314-firaga-compact-obj-cli-wine-dlvxuop3` and join `e314-firaga-compact-obj-sample-residual-h1qk2fn_` pass.
  [Evidence](../rom_data_obj.md#e314-firaga-compact-obj-runtime).
- [x] **ROMDATA-04-FIRAGA-ADJACENT-COMPACT-OBJ-SOURCES scoped EUR/static:**
  E315 authenticates 115 source bytes, 107 sampled, two descriptors, a
  17-frame sequence, ten prior lists and one empty list.
  [Evidence](../rom_data_obj.md#e315-firaga-adjacent-compact-obj-source-plan).
- [x] **ROMDATA-04-FIRAGA-ADJACENT-COMPACT-OBJ-BANK scoped EUR/Wine:** E255
  serves the selected descriptors, count, compact sequence and empty list,
  retaining earlier owners. Reader `e316-firaga-adjacent-obj-readers-wine-5zq084xm`, scene `e316-firaga-adjacent-obj-scene-wine-vgv_p24h`, CLI `e316-firaga-adjacent-obj-cli-wine-823mmm5g`
  and join `e316-firaga-adjacent-obj-sample-residual-rk9t89t2` pass.
  [Evidence](../rom_data_obj.md#e316-firaga-adjacent-compact-obj-runtime).
- [x] **ROMDATA-04-FIRAGA-6C12C8-SOURCES scoped EUR/static:** E317
  authenticates 85 source bytes, 81 sampled, a 13-frame sequence, nine
  prior lists and one empty list.
  [Evidence](../rom_data_obj.md#e317-firaga-6c12c8-compact-obj-source-plan).
- [x] **ROMDATA-04-FIRAGA-6C12C8-BANK scoped EUR/Wine:** E256 serves the
  selected count, pointer, descriptor, compact sequence and empty list,
  retaining earlier owners. Reader `e318-firaga-6c12c8-obj-readers-wine-hjwi7j_n`, scene `e318-firaga-6c12c8-obj-scene-wine-vav9bzv2`, CLI `e318-firaga-6c12c8-obj-cli-wine-maq3te3q`
  and join `e318-firaga-6c12c8-obj-sample-residual-loxk_hkh` pass.
  [Evidence](../rom_data_obj.md#e318-firaga-6c12c8-compact-obj-runtime).
- [x] **ROMDATA-04-FIRAGA-EB9C0-LITERALS scoped EUR/Wine:** E257 adds seven
  source-backed original Thumb LDR operands to the existing literal owner.
  Reader `e319-firaga-eb9c0-literals-readers-wine-ej_mhq65`, scene `e319-firaga-eb9c0-literals-scene-wine-g9opsvws`, CLI `e319-firaga-eb9c0-literals-cli-wine-kq1iltos` and join `e319-firaga-eb9c0-literals-sample-residual-r8fvlc_h` pass.
  [Evidence](../rom_data_runtime.md#e319-firaga-observed-thumb-literals).
- [x] **ROMDATA-01-FIRAGA-39CB9C-SOURCES scoped EUR/static:** E320 authenticates
  four transfer records, their roots and wrappers, and three previously owned
  LZ streams. [Evidence](../rom_data_runtime.md#e320-firaga-transfer-program-source-plan).
- [x] **ROMDATA-04-FIRAGA-39CB9C-PROGRAM scoped EUR/Wine:** E258 publishes
  typed controls and reuses the existing LZ streams. Reader `e321-firaga-transfer-program-readers-wine-tfkrk5a_`, scene
  `e321-firaga-transfer-program-scene-wine-sh2x442o`, CLI `e321-firaga-transfer-program-cli-wine-hj1_inpx` and join `e321-firaga-transfer-program-sample-residual-h_gw4p3y` pass.
  [Evidence](../rom_data_runtime.md#e321-firaga-transfer-program-runtime).
- [x] **ROMDATA-01-FIRAGA-39CB9C-PALETTE-ROW-SOURCES scoped EUR/static:** E322
  proves two adjacent eight-byte row prefixes, 14 bytes sampled. [Evidence](../rom_data_graphics.md#e322-firaga-palette-row-source-plan).
- [x] **ROMDATA-04-FIRAGA-39CB9C-PALETTE-ROWS scoped EUR/Wine:** E259 serves
  the selected prefixes. Reader `e323-firaga-palette-rows-readers-wine-rqv2iq3y`, scene `e323-firaga-palette-rows-scene-wine-05hjmqhm`, CLI `e323-firaga-palette-rows-cli-wine-7y0zezfv`
  and join `e323-firaga-palette-rows-sample-residual-uui0fp3b` pass.
  [Evidence](../rom_data_graphics.md#e323-firaga-palette-row-runtime).
- [x] **ROMDATA-01-FIRAGA-14D480-SOURCES scoped EUR/static:** E324 authenticates
  five original literals and 44 bytes copied to the stack; all 64 source bytes
  appear in E302. [Evidence](../rom_data_runtime.md#e324-firaga-stack-initialization-source-plan).
- [x] **ROMDATA-04-FIRAGA-14D480-STACK scoped EUR/Wine:** E260 publishes
  typed stack data and literals. Reader `e325-firaga-stack-initialization-readers-wine-g2cv2hbo`, scene `e325-firaga-stack-initialization-scene-wine-w0ru_ree`,
  CLI `e325-firaga-stack-initialization-cli-wine-_t8_0ngi` and join `e325-firaga-stack-initialization-sample-residual-smedangh` pass.
  [Evidence](../rom_data_runtime.md#e325-firaga-stack-initialization-runtime).
- [x] **ROMDATA-01-FIRAGA-40E844-SOURCES scoped EUR/Wine:** E326 identifies
  one queued halfword-transfer projection and its original producer; 264 source
  bytes are sampled. [Evidence](../rom_data_runtime.md#e326-firaga-queued-halfword-transfer-source-plan).
- [x] **ROMDATA-04-FIRAGA-40E844-TRANSFER scoped EUR/Wine:** E261 publishes
  the selected transfer view. Reader `e327-firaga-queued-transfer-readers-wine-eas1b41j`, scene `e327-firaga-queued-transfer-scene-wine-9nspb3cr`,
  CLI `e327-firaga-queued-transfer-cli-wine-4jv_uinh` and join `e327-firaga-queued-transfer-sample-residual-nrrlw5qt` pass.
  [Evidence](../rom_data_runtime.md#e327-firaga-queued-halfword-transfer-runtime).
- [x] **ROMDATA-01-FIRAGA-2D-2E-LITERALS scoped EUR/static:** E328 authenticates
  41 original Thumb LDR instruction/source pairs, 164 sampled bytes.
  [Evidence](../rom_data_runtime.md#e328-firaga-2d2e-thumb-literal-source-plan).
- [x] **ROMDATA-04-FIRAGA-2D-2E-LITERALS scoped EUR/Wine:** E262 publishes
  the 41 words. Reader `e329-firaga-2d-2e-literals-readers-wine-537ey132`, scene `e329-firaga-2d-2e-literals-scene-wine-ag5y0o6_`, CLI `e329-firaga-2d-2e-literals-cli-wine-stvyq0wt` and
  join `e329-firaga-2d-2e-literals-sample-residual-yfp0eet3` pass.
  [Evidence](../rom_data_runtime.md#e329-firaga-2d2e-thumb-literal-runtime).
- [x] **ROMDATA-01-FIRAGA-EB83-EBC-LITERALS scoped EUR/static:** E330
  authenticates ten original LDR instruction/source pairs, 40 sampled bytes.
  [Evidence](../rom_data_runtime.md#e330-firaga-eb83ebc-thumb-literal-source-plan).
- [x] **ROMDATA-04-FIRAGA-EB83-EBC-LITERALS scoped EUR/Wine:** E263 publishes
  the ten words. Reader `e331-firaga-eb83-ebc-literals-readers-wine-u78tirug`, scene `e331-firaga-eb83-ebc-literals-scene-wine-uzod2dru`, CLI `e331-firaga-eb83-ebc-literals-cli-wine-t7kh3_rm` and
  join `e331-firaga-eb83-ebc-literals-sample-residual-s6x3bxvv` pass.
  [Evidence](../rom_data_runtime.md#e331-firaga-eb83ebc-thumb-literal-runtime).
- [x] **ROMDATA-01-FIRAGA-CODE-LITERALS scoped EUR/static:** E332
  authenticates 14 original LDR instruction/source pairs, 56 sampled bytes.
  [Evidence](../rom_data_runtime.md#e332-firaga-0130190cf-thumb-literal-source-plan).
- [x] **ROMDATA-04-FIRAGA-CODE-LITERALS scoped EUR/Wine:** E264 publishes
  the 14 words. Reader `e333-firaga-code-literals-readers-wine-0j4qqizf`, scene `e333-firaga-code-literals-scene-wine-lcs3hcvx`, CLI `e333-firaga-code-literals-cli-wine-kijs396o` and
  join `e333-firaga-code-literals-sample-residual-we6mxexq` pass.
  [Evidence](../rom_data_runtime.md#e333-firaga-0130190cf-thumb-literal-runtime).
- [x] **ROMDATA-01-FIRAGA-MIXED-LITERALS scoped EUR/static:** E334
  authenticates 57 original LDR instruction/source pairs, 228 sampled bytes.
  [Evidence](../rom_data_runtime.md#e334-firaga-mixed-thumb-literal-source-plan).
- [x] **ROMDATA-04-FIRAGA-MIXED-LITERALS scoped EUR/Wine:** E265 publishes
  the 57 words. Reader `e335-firaga-mixed-literals-readers-wine-8ipblmws`, scene `e335-firaga-mixed-literals-scene-wine-ixvjw955`, CLI `e335-firaga-mixed-literals-cli-wine-7jyq36ot` and
  join `e335-firaga-mixed-literals-sample-residual-77a2186_` pass.
  [Evidence](../rom_data_runtime.md#e335-firaga-mixed-thumb-literal-runtime).
- [x] **ROMDATA-01-FIRAGA-RESIDUAL-LITERALS scoped EUR/static:** E336
  authenticates 52 original LDR instruction/source pairs, 208 sampled bytes.
  [Evidence](../rom_data_runtime.md#e336-firaga-residual-thumb-literal-source-plan).
- [x] **ROMDATA-04-FIRAGA-RESIDUAL-LITERALS scoped EUR/Wine:** E266 publishes
  the 52 words. Reader `e337-firaga-residual-literals-readers-wine-tmmrcebi`, scene `e337-firaga-residual-literals-scene-wine-m1fas74s`, CLI `e337-firaga-residual-literals-cli-wine-qgtz2kbo` and
  join `e337-firaga-residual-literals-sample-residual-29h_ckxv` pass; build evidence `06cq110j` reconciles the original FAIL.
  [Evidence](../rom_data_runtime.md#e337-firaga-residual-thumb-literal-runtime).
- [x] **ROMDATA-VALIDATION-STDOUT-BROKEN-PIPE scoped Wine:** E341 keeps a
  successful receipt and exit when only the final output pipe is closed. Wine
  CLI proof `e341-closed-stdout-wine-proof-v6cjp6xu` passed and drained; its
  inner unit is `e341-closed-stdout-cli-wine-zf76dich`. The earlier proof
  `e341-closed-stdout-wine-proof-qsu55wxi` remains FAIL: its inner receipt
  passed and drained, but Python's final flush returned 120.
- [x] **ROMDATA-01-FIRAGA-VERTICAL-EXTENSION scoped EUR/static:** E338
  authenticates the 22-byte physical projection for indices 10..20; prior
  indices 4..9 remain intact. [Evidence](../rom_data_gameplay.md#e338-firaga-vertical-lookup-source-projection).
- [x] **ROMDATA-04-FIRAGA-VERTICAL-EXTENSION scoped EUR/Wine:** E267 publishes
  indices 10..20 with isolated accounting. Reader `e339-firaga-vertical-extension-readers-wine-tzkb51gc`, scene `e339-firaga-vertical-extension-scene-wine-kf23c29b`,
  CLI `e339-firaga-vertical-extension-cli-wine-huxmebx6` and join `e339-firaga-vertical-extension-sample-residual-o6wga3mh` pass.
  [Evidence](../rom_data_gameplay.md#e339-firaga-vertical-lookup-runtime-projection).
- [x] **ROMDATA-01-FIRAGA-SCOPED-INDEX2 scoped EUR/static:** E340
  authenticates five sampled bytes as physical index-2 projections of two
  existing Soil scoped-reader bases. [Evidence](../rom_data_runtime.md#e340-firaga-scoped-index-2-source-plan).
- [x] **ROMDATA-04-FIRAGA-SCOPED-INDEX2 scoped EUR/Wine:** E342 publishes
  the selected word and byte with previous values and fallback preserved.
  Reader `e342-firaga-scoped-index2-readers-wine-4cdn3xwg`, scene `e342-firaga-scoped-index2-scene-wine-5o3bgt5b`, CLI `e342-firaga-scoped-index2-cli-wine-54wdcjp2` and join `e342-firaga-scoped-index2-sample-residual-81qecn8v` pass.
  [Evidence](../rom_data_runtime.md#e342-firaga-scoped-index-2-runtime).
- [x] **ROMDATA-01-FIRAGA-PALETTE-SWITCH-PLAN scoped EUR/static:** E344
  authenticates 104 bytes in two guarded 12/14-way tables, including 12
  sampled bytes. [Evidence](../rom_data_runtime.md#e344-firaga-palette-switch-source-plan).
- [x] **ROMDATA-04-FIRAGA-PALETTE-SWITCH scoped EUR/Wine:** E345 publishes
  both destination arrays, keeping previous literal roots and guest guards.
  Reader `e345-firaga-palette-switch-readers-wine-n12uhnkp`, scene `e345-firaga-palette-switch-scene-wine-19we6cc1`, CLI `e345-firaga-palette-switch-cli-wine-lkro3br9` and join `e345-firaga-palette-switch-sample-residual-no7zdoby` pass.
  [Evidence](../rom_data_runtime.md#e345-firaga-palette-switch-runtime).
- [x] **ROMDATA-01-FIRAGA-14CF-READERS scoped EUR/static:** E347 identifies
  two compatible signed-halfword readers and six paired sampled indices.
  [Evidence](../rom_data_runtime.md#e347-firaga-signed-halfword-reader-candidates).
- [x] **ROMDATA-01-FIRAGA-14CF-PROJECTION-PLAN scoped EUR/static:** E348
  authenticates both readers and the 640-byte union of their low-byte physical
  domains. [Evidence](../rom_data_runtime.md#e348-firaga-signed-halfword-physical-projection-plan).
- [x] **ROMDATA-04-FIRAGA-14CF-PROJECTION scoped EUR/Wine:** E349 publishes
  the 640-byte physical union, retaining literal roots and guest indexing.
  Reader `e349-firaga-signed-halfwords-readers-wine-lh4xw9gy`, scene `e349-firaga-signed-halfwords-scene-wine-0w4y_z_n`, CLI `e349-firaga-signed-halfwords-cli-wine-q2nr5p9n` and join `e349-firaga-signed-halfwords-sample-residual-io3xsjg4` pass.
  [Evidence](../rom_data_runtime.md#e349-firaga-signed-halfword-physical-projection-runtime).
- [x] **ROMDATA-01-FIRAGA-INDEX2-FIELDS scoped EUR/static:** E350 identifies
  five compatible original readers for nine sampled bytes.
  [Evidence](../rom_data_runtime.md#e350-firaga-indexed-field-candidates).
- [x] **ROMDATA-01-FIRAGA-INDEX2-FIELDS-PLAN scoped EUR/static:** E351
  authenticates the five readers, prior literal roots and nine source bytes.
  [Evidence](../rom_data_runtime.md#e351-firaga-indexed-field-source-plan).
- [x] **ROMDATA-04-FIRAGA-INDEX2-FIELDS scoped EUR/Wine:** E352 publishes
  five physical fields, retaining literal roots and guest fallback. Reader
  `e352-firaga-index2-fields-readers-wine-enxi8h4h`, scene `e352-firaga-index2-fields-scene-wine-jn68cocs`, CLI `e352-firaga-index2-fields-cli-wine-zbyfd8qq` and join `e352-firaga-index2-fields-sample-residual-pxnn7sao` pass.
  [Evidence](../rom_data_runtime.md#e352-firaga-indexed-field-runtime).
- [x] **ROMDATA-01-FIRAGA-INDIRECT-INDEX2-PLAN scoped EUR/static:** E353
  authenticates the eight-byte physical record, including seven sampled bytes.
  [Evidence](../rom_data_runtime.md#e353-firaga-indirect-index-2-source-plan).
- [x] **ROMDATA-04-FIRAGA-INDIRECT-INDEX2 scoped EUR/Wine:** E354 publishes
  the eight-byte record with existing roots and guest fallback. Reader
  `e354-firaga-indirect-index2-readers-wine-b7cio2t3`, scene `e354-firaga-indirect-index2-scene-wine-lx36oq5k`, CLI `e354-firaga-indirect-index2-cli-wine-_s7qf3ro` and join `e354-firaga-indirect-index2-sample-residual-61erx_sh` pass.
  [Evidence](../rom_data_runtime.md#e354-firaga-indirect-index-2-runtime).
- [x] **ROMDATA-01-FIRAGA-LINKED-TRANSFER-CANDIDATE scoped EUR/Wine:** E355
  identifies a conditional index-2 one-row path to a type-3 row and linked
  descriptor. Disassembly `e355-firaga-residual-readers-disassembly-wine-fvczyws1` passes and drains.
  [Evidence](../rom_data_runtime.md#e355-firaga-linked-transfer-candidates).
- [x] **ROMDATA-01-FIRAGA-LINKED-TRANSFER-PLAN scoped EUR/static:** E356
  authenticates the 20-byte row/descriptor, original readers, prior
  wrapper/stream owners and 17-byte sampled intersection.
  [Evidence](../rom_data_runtime.md#e356-firaga-linked-transfer-source-plan).
- [x] **ROMDATA-04-FIRAGA-LINKED-TRANSFER scoped EUR/Wine:** E357 publishes
  the row and descriptor, reusing prior wrapper/stream owners. Reader
  `e357-firaga-linked-transfer-readers-wine-be8l1_ah`, scene `e357-firaga-linked-transfer-scene-wine-izp2e4pq`, CLI `e357-firaga-linked-transfer-cli-wine-6dug_n2c` and join `e357-firaga-linked-transfer-sample-residual-ah1pd9hx` pass.
  [Evidence](../rom_data_runtime.md#e357-firaga-linked-transfer-runtime).
- [x] **ROMDATA-01-FIRAGA-PALETTE-PROJECTION-PLAN scoped EUR/static:** E358
  authenticates a conditional 16-halfword projection and two sampled bytes.
  [Evidence](../rom_data_runtime.md#e358-firaga-caller-bounded-palette-projection-plan).
- [x] **ROMDATA-04-FIRAGA-PALETTE-PROJECTION scoped EUR/Wine:** E359 publishes
  the 32-byte projection with prior root and guest fallback. Reader
  `e359-firaga-palette-projection-readers-wine-4vc70dqr`, scene `e359-firaga-palette-projection-scene-wine-mrf6k1gq`, CLI `e359-firaga-palette-projection-cli-wine-x3vrl3f5` and join `e359-firaga-palette-projection-sample-residual-w9mdf6yf` pass.
  [Evidence](../rom_data_runtime.md#e359-firaga-palette-projection-runtime).
- [x] **ROMDATA-01-FIRAGA-CCEC-INDIRECT-PLAN scoped EUR/static:** E360
  authenticates the eight-byte physical record, existing index-2 pointer,
  original consumer and all seven sampled residual bytes.
  [Evidence](../rom_data_runtime.md#e360-firaga-ccec-indirect-record-source-plan).
- [x] **ROMDATA-04-FIRAGA-CCEC-INDIRECT scoped EUR/Wine:** E361 publishes
  the eight-byte record with prior pointer/root owners and guest fallback.
  Reader `e361-firaga-ccec-indirect-readers-wine-zcuhebx4`, scene `e361-firaga-ccec-indirect-scene-wine-_jvgs94x`, CLI `e361-firaga-ccec-indirect-cli-wine-z4yf7_da` and join `e361-firaga-ccec-indirect-sample-residual-idrflo71` pass.
  [Evidence](../rom_data_runtime.md#e361-firaga-ccec-indirect-record-runtime).
- [x] **ROMDATA-01-STAR-CROSS-RAW scoped EUR/Wine:** E403 inventories selected
  readers during 480 matching frames; 7,359 sampled bytes are outside E291
  declared sources. [Evidence](../rom_data_runtime.md#e403-star-cross-rom-read-inventory).
- [x] **ROMDATA-01-STAR-CROSS-RESIDUAL-GROUPS scoped EUR/static:** E404 groups
  7,359 sampled bytes into 37 intervals, none in the known copied-IWRAM block;
  original readers and extents remain unproved. [Evidence](../rom_data_runtime.md#e404-star-cross-residual-grouping).
- [x] **ROMDATA-01-STAR-CROSS-BANK-PLAN scoped EUR/static:** E405 authenticates
  selectors 0/1, lists 0–22 and 2,116 unowned source bytes, all observed by
  bus; 2,014 list bytes also appear in sprite peeks. [Evidence](../rom_data_compact_catalog.md#e405-star-cross-compact-bank-source-plan).
- [x] **ROMDATA-01-STAR-CROSS-BANK-RUNTIME scoped EUR/Wine:** E406 serves the
  2,116 added compact-bank bytes through guest and typed host paths; original
  readers, altered-source 480-frame scene and CLI pass with Wine drained.
  [Evidence](../rom_data_compact_catalog.md#e406-star-cross-compact-bank-runtime).
- [x] **ROMDATA-01-STAR-CROSS-E292-RESIDUAL scoped EUR/static:** E407 joins
  E403 to E292: 2,116 sampled bytes now owned, 5,243 still unowned in 33
  intervals. [Evidence](../rom_data_runtime.md#e407-star-cross-sample-reconciliation).
- [x] **ROMDATA-01-STAR-CROSS-LZ-PLAN scoped EUR/static:** E408 authenticates
  two observed unowned LZ77 sources totaling 4,960 encoded/9,296 decoded bytes.
  [Evidence](../rom_data_graphics.md#e408-star-cross-lz77-source-plan).
- [x] **ROMDATA-01-STAR-CROSS-LZ-RUNTIME scoped EUR/Wine:** E409 serves both
  streams, preserves earlier owners and passes original SWI/transfer,
  altered-source 480-frame scene and CLI checks with Wine drained.
  [Evidence](../rom_data_graphics.md#e409-star-cross-lz77-runtime).
- [x] **ROMDATA-01-STAR-CROSS-E293-RESIDUAL scoped EUR/static:** E410 joins
  E403 to E293: 4,960 further sampled bytes now owned, leaving 283 in 31
  intervals. [Evidence](../rom_data_runtime.md#e410-star-cross-sample-reconciliation).
- [x] **ROMDATA-01-STAR-CROSS-LITERALS-PLAN scoped EUR/Wine:** E411 authenticates
  19 original Thumb readers and 76 unowned sampled bytes.
  [Evidence](../rom_data_runtime.md#e411-star-cross-literal-source-plan).
- [x] **ROMDATA-04-STAR-CROSS-LITERALS-RUNTIME scoped EUR/Wine:** E412 serves
  19 words; original readers, altered-source 480-frame scene and CLI pass
  with Wine drained. [Evidence](../rom_data_runtime.md#e412-star-cross-literal-runtime).
- [x] **ROMDATA-01-STAR-CROSS-E294-RESIDUAL scoped EUR/static:** E413 joins
  E403 to E294: 76 further sampled bytes now owned, leaving 207 in 22
  intervals. [Evidence](../rom_data_runtime.md#e413-star-cross-sample-reconciliation).
- [x] **ROMDATA-01-STAR-CROSS-COPIED-TABLES-PLAN scoped EUR/static:** E414
  authenticates four copied spans totaling 60 sampled unowned bytes, their
  roots and original copy paths. [Evidence](../rom_data_runtime.md#e414-star-cross-copied-tables-source-plan).
- [x] **ROMDATA-04-STAR-CROSS-COPIED-TABLES-RUNTIME scoped EUR/Wine:** E415
  serves 60 bytes; original copy prefixes, altered-source 480-frame scene and
  CLI pass with Wine drained. [Evidence](../rom_data_runtime.md#e415-star-cross-copied-tables-runtime).
- [x] **ROMDATA-01-STAR-CROSS-E295-RESIDUAL scoped EUR/static:** E416 joins
  E403 to E295: 60 further sampled bytes now owned, leaving 147 in 21
  intervals. [Evidence](../rom_data_runtime.md#e416-star-cross-sample-reconciliation).
- [x] **ROMDATA-01-STAR-CROSS-INDIRECT-RECORDS-PLAN scoped EUR/static:** E417
  authenticates three eight-byte records and their original caller; 21 bytes
  were sampled unowned. [Evidence](../rom_data_runtime.md#e417-star-cross-indirect-records-source-plan).
- [x] **ROMDATA-04-STAR-CROSS-INDIRECT-RECORDS-RUNTIME scoped EUR/Wine:** E418
  serves three records; original readers/fallback, altered-source 480-frame
  scene and CLI pass with Wine drained. [Evidence](../rom_data_runtime.md#e418-star-cross-indirect-records-runtime).
- [x] **ROMDATA-01-STAR-CROSS-E296-RESIDUAL scoped EUR/static:** E419 joins
  E403 to E296: 21 further sampled bytes now owned, leaving 126.
  [Evidence](../rom_data_runtime.md#e419-star-cross-sample-reconciliation).
- [x] **ROMDATA-01-STAR-CROSS-DESCRIPTORS-PLAN scoped EUR/static:** E420
  authenticates two 24-byte descriptors, the existing bank and their original
  caller; 40 bytes were sampled unowned. [Evidence](../rom_data_runtime.md#e420-star-cross-compact-descriptor-source-plan).
- [x] **ROMDATA-04-STAR-CROSS-DESCRIPTORS-RUNTIME scoped EUR/Wine:** E421
  serves both descriptors; original readers, altered-source 480-frame scene
  and CLI pass with Wine drained. [Evidence](../rom_data_compact_catalog.md#e421-star-cross-compact-descriptor-runtime).
- [x] **ROMDATA-01-STAR-CROSS-E297-RESIDUAL scoped EUR/static:** E422 joins
  E403 to E297: 40 further sampled bytes now owned, leaving 86.
  [Evidence](../rom_data_runtime.md#e422-star-cross-sample-reconciliation).
- [x] **ROMDATA-01-STAR-CROSS-ROWS-PLAN scoped EUR/static:** E423 authenticates
  four 12-byte rows and their original count-four caller; 42 bytes were
  sampled unowned. [Evidence](../rom_data_runtime.md#e423-star-cross-row-list-source-plan).
- [x] **ROMDATA-01-STAR-CROSS-LINKED-PLAN scoped EUR/static:** E424 authenticates
  58 linked source bytes, including 44 sampled bytes and existing rectangle/LZ
  targets. [Evidence](../rom_data_runtime.md#e424-star-cross-linked-source-plan).
- [x] **ROMDATA-04-STAR-CROSS-ROWS-RUNTIME scoped EUR/Wine:** E425 implements
  four rows and linked sources; 44 original reader cases, a 480-frame
  altered-source scene and CLI create/reuse/verify pass with Wine drained.
  [Evidence](../rom_data_runtime.md#e425-star-cross-linked-source-runtime).
- [x] **ROMDATA-01-STAR-CROSS-E298-RESIDUAL scoped EUR/Wine metadata**
  E444 `qv1g8xda` confirms that all 243,297 distinct E403 sampled bytes have
  declared owners in E298 and E301. E297 leaves 86 unowned.
  [Evidence](../rom_data_runtime.md#e444-star-cross-sample-reconciliation).
- [x] **ROMDATA-01-EUR-MODE7-STREAM-EXTENTS scoped EUR/Wine**
  E445 authenticates all 34 declared E301 tilemap rows and follows the ten
  type-4 paths. Both mode-7 streams end after one run and all 20 source bytes
  have E301 owners. [Evidence](../rom_data_runtime.md#e445-european-mode-7-source-bounds).
- [x] **ROMDATA-01-EUR-TILEMAP-LIST-DIRECTORIES scoped EUR/Wine**
  E446 `qs06dz3h` resolves 228 local argument setups to 230 base/count pairs
  covering 937 distinct rows. The nine source-bounded mode-7 streams include
  eight outside E445 whose 152 bytes have no E301 owner.
  [Evidence](../rom_data_runtime.md#e446-european-tilemap-transfer-directories).
- [x] **ROMDATA-01-EUR-TYPE4-TILEMAP-EXTENTS scoped EUR/Wine**
  E447 `78zzrsqb` bounds all 61 streams in the combined E445/E446 type-4
  inventory. E301 owns 844 of 7,380 stream bytes and 81 of 856 descriptor
  bytes. [Evidence](../rom_data_runtime.md#e447-european-type-4-tilemap-stream-bounds).
- [x] **ROMDATA-01-EUR-TYPE3-TRANSFER-EXTENTS scoped EUR/Wine**
  E448 `mxjdpoph` bounds 262 LZ77 streams and 13 raw views selected by the
  628 combined E446/E301 type-3 rows. E301 owns 15,820 of 245,116 planned
  bytes. [Evidence](../rom_data_runtime.md#e448-european-type-3-transfer-source-bounds).
- [x] **ROMDATA-01-EUR-TYPE3-CURRENT-OWNERSHIP scoped EUR/Wine**
  E481 `hs7i9i6k` joins the E448 and E452 projections and verifies E305
  ownership for all 825 distinct rows and their linked sources. Of
  349,097 selected bytes, 325,850 remain unowned. The extraction plan
  records the exact residual intervals and the partial descriptor.
  [Evidence](../rom_data_runtime.md#e481-european-type-3-transfer-ownership).
- [x] **ROMDATA-04-EUR-TYPE3-TRANSFER-RESOURCES scoped EUR/Wine**
  E482 `n9qirmvq` extracts and serves the full 325,850-byte E481
  residual and preserves the earlier owners, including the four-byte
  compact primary alias. Direct and ABI reads, 323 SWI inputs, 14
  raw DMA views and the ordinary Shell replay pass. The 18 conditional
  rows retain their E453 source bounds. Ordinary auxiliary use follows
  `ROMDATA-01-EUR-TILEMAP-AUXILIARY-SELECTOR`.
  [Evidence](../rom_data_runtime.md#e482-european-type-3-transfer-resource).
- [x] **ROMDATA-01-EUR-TYPE2-TRANSFER-EXTENTS scoped EUR/Wine**
  E449 verifies 217 distinct row windows across 162 rectangles and 213
  transfer rows. E301 owns 356 of 10,750 selected bytes. Protected recovery
  `bftzb469` validates the retained Wine report from `2hz2xkoy`.
  [Evidence](../rom_data_runtime.md#e449-european-type-2-rectangle-transfer-bounds).
- [x] **ROMDATA-04-EUR-TYPE2-TRANSFER-RESOURCES scoped EUR/Wine**
  E483 `rcph2aol` serves the complete 205-rectangle bank identified by
  E449 and E452. The file owns 14,758 of the 15,120 distinct bytes.
  Creation, reuse, E306 compatibility, split ownership, all three
  mirrors and the original list reader on all 294 rows pass.
  [Evidence](../rom_data_runtime.md#e483-european-type-2-transfer-resource).
- [x] **ROMDATA-01-EUR-TYPE2-PHYSICAL-BANK-CENSUS scoped EUR/Wine:**
  E601 `l3jzyugd` matches all 294 word-aligned physical rows with
  valid nonempty lists and row windows to E483. E354 covers all 205
  rectangles and 15,120 distinct bytes.
  [Evidence](../rom_data_runtime.md#e601-european-physical-type-2-rectangle-bank-census).
- [x] **ROMDATA-01-EUR-TYPE5-TRANSFER-EXTENTS scoped EUR/Wine**
  E450 `uhx_ek2y` bounds seven byte streams from all eight E446 type-5 rows.
  E301 leaves all 1,792 selected bytes unowned. The E447 through E450
  inventories account for all 937 E446 rows by type.
  [Evidence](../rom_data_runtime.md#e450-european-type-5-byte-stream-bounds).
- [x] **ROMDATA-04-EUR-TYPE45-DIRECT-TRANSFERS scoped EUR/Wine**
  E484 `drb46kuz` serves the 2,537 previously unowned control bytes
  for all 145 verified type-4 and type-5 rows. Links cover all
  78 E457 streams, including the alternate E458 row. Standard
  publication, E307 attachment, mirrored mixed-owner reads and all
  original dispatcher calls pass.
  [Evidence](../rom_data_runtime.md#e484-european-direct-tilemap-transfer-controls).
- [x] **ROMDATA-01-EUR-TYPE45-PHYSICAL-BANK-CENSUS scoped EUR/Wine:**
  E602 `4izg3cjr` matches the 145 aligned rows in the verified stream
  format to E484 and all 78 extents to E457. E354 owns all 12,472
  required control and stream bytes. The 210 raw bytes in the stream
  interval are alignment.
  [Evidence](../rom_data_runtime.md#e602-european-physical-type-4-and-type-5-stream-census).
- [x] **ROMDATA-01-EUR-TILEMAP-DIRECT-SETUPS scoped EUR/Wine**
  E451 `qrfmjqvi` classifies the remaining 26 physical direct-call sites
  and adds 105 base/count pairs and 324 rows. Thirty-six rows are conditional
  on the auxiliary selector being in its nine-slot physical projection.
  E301 owns 264 of the 3,888 added row bytes.
  [Evidence](../rom_data_runtime.md#e451-european-tilemap-transfer-call-setup).
- [x] **ROMDATA-01-EUR-TILEMAP-AUXILIARY-REGISTERED-SLOTS scoped EUR/Wine**
  E453 `64e2i50z` traces the initialized IDs 199–207 through registration
  and matches all 18 base/count pairs and 36 E452 rows under the two
  mode predicates. [Evidence](../rom_data_runtime.md#e453-european-tilemap-auxiliary-selector).
- [x] **ROMDATA-01-EUR-TILEMAP-AUXILIARY-ID360-ACTOR scoped EUR/Wine**
  E454 `1t4505gy` traces dispatcher states 113 and 114 and queue state 4
  to primary task 360. The dispatcher context field `+4` supplies the
  handle dereferenced by the selector initializer.
  [Evidence](../rom_data_runtime.md#e454-european-auxiliary-task-360-actor-source).
- [x] **ROMDATA-01-EUR-TILEMAP-AUXILIARY-COMMAND11 scoped EUR/Wine**
  E455 `z5naxdzl` authenticates the state-37 command-11 branch to state
  113. Forty-nine state-37 snapshots have selector zero at the selected
  unit. The full 345-snapshot cohort supplies no matching entry candidate.
  [Evidence](../rom_data_runtime.md#e455-european-auxiliary-task-360-entry-condition).
- [x] **ROMDATA-01-EUR-TILEMAP-AUXILIARY-SECONDARY-CALLERS scoped EUR/Wine**
  E456 `50vko1z1` verifies the three direct Thumb callers. The 75
  declared event rows, 51 effect selector rows and full byte-parameter
  frontdoor domain exclude secondary ID 361.
  [Evidence](../rom_data_runtime.md#e456-european-secondary-task-361-caller-audit).
- [x] **ROMDATA-01-EUR-TILEMAP-ADDITIONAL-SOURCE-EXTENTS scoped EUR/Wine**
  E452 `69eiy13_` follows all 324 E451 rows and verifies 152,473 distinct
  bytes, including 108,295 outside E447–E450. The 36 selector-conditioned
  rows remain in the explicitly conditional projection.
  [Evidence](../rom_data_runtime.md#e452-european-tilemap-linked-source-extents).
- [x] **ROMDATA-01-EUR-TILEMAP-STREAM-BANK scoped EUR/Wine**
  E457 `58n8155h` verifies the 78 streams covering `af1818..af3ea0`,
  including 142 alignment bytes. All 302 aligned references select known
  starts. Mode 3 is absent in this bank. E301 owns 844 of 9,864 bank bytes.
  [Evidence](../rom_data_runtime.md#e457-european-tilemap-stream-bank).
- [x] **ROMDATA-01-EUR-TILEMAP-MODE3-SOURCE-ROUTES scoped EUR/Wine**
  E489 `tkbc4ljc` links the mode-3 dispatcher to its bounded list
  producers. The 136 verified type-4 rows and the 99 preceding aligned
  pointer targets supply no mode-3 root under the verified reader
  bounds. E310 owns all 64 routing bytes.
  [Evidence](../rom_data_runtime.md#e489-european-mode-3-dispatch-and-adjacent-compact-cell-bank).
- [x] **ROMDATA-01-EUR-TILEMAP-LITERAL-CALLERS scoped EUR/Wine**
  E458 `zy0fdg0i` classifies all 302 aligned references, including 153
  literal words, 12 indexed cells and 137 descriptor words. Six original
  readers take the origin byte pairs from 76 roots. Two alternate constructor
  paths supply the additional type-4 row at `39a71c`.
  [Evidence](../rom_data_runtime.md#e458-european-tilemap-bank-consumers).
- [x] **ROMDATA-01-EUR-TILEMAP-GEOMETRY-CALLERS scoped EUR/Wine**
  E459 `4us_dpy7` accounts for all 162 signed direct call sites to the
  six origin readers. The six added sites reuse known literals within the
  E457 bank. Indirect calls and live index bounds remain open.
  [Evidence](../rom_data_runtime.md#e459-european-tilemap-origin-caller-census).
- [x] **ROMDATA-04-EUR-TILEMAP-ORIGIN-POINTERS scoped EUR/Wine**
  E485 `yi8i51yu` persists the 151 residual literal words, giving
  declared ownership to all 302 aligned E457 references. E308
  attaches and the earlier descriptor and indexed owners are
  preserved. All 153 original loads and the mirrored read ABI pass.
  [Evidence](../rom_data_runtime.md#e485-european-tilemap-origin-references).
- [x] **ROMDATA-04-EUR-TILEMAP-RETAINED-READS scoped EUR/Wine**
  E460 `gnjd_0y0` joins six retained address inventories to the bank and
  E301. Four windows read three streams. All 140 sampled source and
  pointer bytes have declared owners. The corrected range merge accepts
  mixed JSON lists and tuples.
  [Evidence](../rom_data_runtime.md#e460-european-tilemap-bank-reads-in-recorded-scenes).
- [x] **ROMDATA-01-EUR-TILEMAP-INDEX-PRODUCERS scoped EUR/Wine**
  E461 `8vqao49y` and `mkryi11b` link all 12 source slots to the original
  primary IDs and corresponding type-4 rows. E301 covers the eight-slot
  group at `3a4d84`. The groups at `39bcbc` and `3a1c58` leave 140
  stream, row, descriptor and pointer bytes unowned.
  [Evidence](../rom_data_runtime.md#e461-european-tilemap-indexed-producers).
- [x] **ROMDATA-01-EUR-TILEMAP-ACTION-ROUTES scoped EUR/Wine**
  E462 `igckgky_` joins all 12 tasks to the 347 action records and 23
  descriptor banks. The default constructor path and its override gates
  match the original instructions. Actions 8, 9, 133 and 136 target the
  four unowned paths.
  [Evidence](../rom_data_runtime.md#e462-european-tilemap-action-routes).
- [x] **ROMDATA-04-EUR-TILEMAP-ACTION-CHECKPOINTS scoped EUR/Wine**
  E463 `8srv4b7k` authenticates all 345 retained checkpoints. IN-08 and
  IN-19 give learned-job candidates for IDs 9 and 10. IN-13 has a
  candidate for ID 130. ID 133 needs a suitable active job.
  [Evidence](../rom_data_runtime.md#e463-european-tilemap-action-checkpoint-candidates).
- [x] **ROMDATA-04-EUR-TILEMAP-PROTECT-MENU scoped EUR/Wine**
  E464 `fi8j7kzm`, `qacqfcxk` and `7yv1vg9p` reach Wanda's White Magic
  menu in IN-08 through normal input. Shell and Protect are visible.
  [Evidence](../rom_data_runtime.md#e464-european-shell-and-protect-menu).
- [x] **ROMDATA-04-EUR-TILEMAP-WHITE-MAGIC-READS scoped EUR/Wine**
  E465 `lxd_65mg` and recovery `g1qq66op` verify that both IN-08 casts
  reach task 345 slot 0 and read the same 253 unowned source bytes.
  The first `u9gno321` window misses the E461 stream and reference groups.
  [Evidence](../rom_data_runtime.md#e465-european-white-magic-auxiliary-transfer).
- [x] **ROMDATA-01-EUR-TILEMAP-ID345-BANK-COVERAGE scoped EUR/Wine**
  E466 `xg51sldn` maps all 23 slots and 15 distinct LZ77 inputs to the
  matching E301 ownership. The plan preserves 155 bytes under five owners
  and identifies 4,203 unowned bytes within the bounded call.
  [Evidence](../rom_data_runtime.md#e466-european-task-345-transfer-bank).
- [x] **ROMDATA-02-EUR-TILEMAP-BANK-PLAN-CLI scoped EUR/Wine**
  E467 reproduces the complete bank plan from the European ROM. Wine
  `xkte2drk` and recovery `kppbgu_4` agree with E466 and pass the focused
  LZ77 checks.
  [Command and results](../rom_data_runtime.md#generate-and-audit-the-task-345-bank-plan).
- [x] **ROMDATA-04-EUR-TILEMAP-ID345-METADATA scoped EUR/Wine**
  E468 `fpyu2e7m` adopts all 461 uncovered control bytes and preserves
  148 E301 resources. The Shell interpreter pair matches on clock, audio,
  final video and complete state with altered metadata backing.
  [Evidence](../rom_data_runtime.md#e468-european-task-345-managed-transfer-metadata).
- [x] **ROMDATA-04-EUR-TILEMAP-ID345-SLOT2-SLOT4-MANAGED scoped EUR/Wine**
  E488 `zmbcb0wa` reuses the E470 Firaga and Soil Evidence replays with
  standard E310 preparation and attachment. Both runs attribute their
  metadata and LZ77 inputs to the extracted resources with the backing
  bytes altered. Clock and audio match across 1,206 frames. Both full
  state, framebuffer and OAM endpoints match.
  [Evidence](../rom_data_runtime.md#e488-european-task-345-slot-2-and-slot-4-replays).
- [x] **ROMDATA-04-EUR-TILEMAP-ID345-SELECTOR-ROUTES scoped EUR/Wine**
  E470 `rxwzcitl` projects all 23 selectors from 347 actions and 341
  primary descriptors. The 345 saved rosters give 17 selector
  candidates. Retained Firaga and Soil Evidence replays verify the
  actual slot-2 and slot-4 pointer/count reads and their complete streams.
  [Evidence](../rom_data_runtime.md#e470-european-task-345-action-and-selector-routes).
- [x] **ROMDATA-04-EUR-TILEMAP-ID345-SLOT1-ORDINARY scoped EUR/Wine**
  E471 `jzl685ht` confirms action 12 from Marisa's IN-08 preview with
  normal input. It observes task 345 selecting slot 1 and reading the
  complete 57-byte LZ77 input outside E302 ownership.
  [Evidence](../rom_data_runtime.md#e471-ordinary-european-task-345-slot-1-input).
- [x] **ROMDATA-04-EUR-TILEMAP-ID345-SLOT1-MANAGED scoped EUR/Wine**
  E472 `sx4zdj9n` matches the original replay with 29 control bytes
  altered. It attributes 24 distinct control bytes to the typed catalog
  and all 57 LZ77 input bytes to the raw SWI path.
  [Evidence](../rom_data_runtime.md#e472-managed-european-task-345-slot-1-controls).
- [x] **ROMDATA-04-EUR-TILEMAP-ID345-LZ77-BINDING scoped EUR/Wine**
  E473 `ulsona5y` verifies the 15 input extents, uses the two existing
  stream owners, and resolves the other 13 inputs in memory from the
  authenticated ROM. The controlled SWI outputs match across all three
  mirrors. The guarded slot-1 replay matches with 57 bytes from the
  bound input and zero raw SWI reads of that stream.
  [Evidence](../rom_data_runtime.md#e473-european-task-345-lz77-input-binding).
- [x] **ROMDATA-04-EUR-TILEMAP-ID345-LZ77-BUS scoped EUR/Wine**
  E474 `c5hp1xyf` verifies direct and ABI reads for the entire bank
  across three mirrors with altered backing. Both DMA widths match
  at a managed/raw boundary, and the E471 replay retains equivalence.
  [Evidence](../rom_data_runtime.md#e474-european-task-345-cartridge-and-dma-reads).
- [x] **ROMDATA-04-EUR-TILEMAP-ID345-LZ77-PERSISTENT scoped EUR/Wine**
  E480 `e5w8vr8k` persists 3,742 bytes in 13 ranges and retains the
  earlier owner for two inputs. Standard publication and reuse, E304
  attachment and rejection of a coherent edit pass. Direct, DMA and
  SWI checks and the 300-frame ordinary slot-1 comparison match E474.
  [Evidence](../rom_data_runtime.md#e480-european-task-345-lz77-resource).
- [x] **ROMDATA-05-EUR-TILEMAP-ID345-METADATA-PUBLISH-REUSE scoped EUR/Wine**
  E469 `azu4reeg` publishes e302-d301 with the 148 verified E301
  files linked, matches the E468 manifest, reuses the active generation
  without a write and passes the CLI verify handler.
  [Evidence](../rom_data_runtime.md#e469-e302-publication-and-reuse).
- [x] **ROMDATA-04-EUR-TILEMAP-DIRECTORY-SOURCES scoped EUR/Wine**
  E486 `fu029eck` closes the 1,494-byte E309 residual from the E446
  and E451 directory arguments. All 1,261 projected rows have earlier
  owners. Standard publication and reuse, E309 attachment and 489
  original literal and table loads pass with altered backing.
  [Evidence](../rom_data_runtime.md#e486-european-transfer-list-directory-sources).
- [x] **ROMDATA-04-EUR-TILEMAP-VERIFIED-SOURCE-COVERAGE scoped EUR/Wine**
  E487 `sgmwvtno` reconciles the verified bank plans with E310. All
  378,999 required bytes have one resource owner. The only 210 unclaimed
  bytes in the audit are the classified E457 stream padding. This
  includes the full 4,358-byte task-345 bank.
  [Evidence](../rom_data_runtime.md#e487-european-tilemap-source-coverage).
- [x] **ROMDATA-04-EUR-TILEMAP-STREAM-BANK-BUS scoped EUR/Wine**
  E475 `7mu7rdhi` binds 8,810 selected bytes in memory across the
  complete E457 bank and preserves the 844 existing owner bytes.
  Direct and ABI reads match for all 78 extents. Both original cell
  readers match for 12,418 controlled calls with altered backing.
  [Evidence](../rom_data_runtime.md#e475-european-halfword-and-byte-tilemap-bank-binding).
- [x] **ROMDATA-04-EUR-TILEMAP-STREAM-BANK-PERSISTENT scoped EUR/Wine**
  E479 `wd9v3o6q` publishes 8,810 stream bytes in 130 ranges with the
  standard preparation writer. Normal activation and altered-backing
  bus and reader checks pass. All 78 streams retain the E475 results.
  E302 and E303 still attach.
  [Evidence](../rom_data_runtime.md#e479-european-tilemap-stream-bank-resource).
- [x] **ROMDATA-01-EUR-TILEMAP-E461-DISPATCH-CONDITIONS scoped EUR/Wine**
  E476 `ak9n6nmu` authenticates the state table and 12 projected action
  routes. Wine `qjyy7piy` and reconciliation `dy80gsv8` establish both
  direct IN-08 continuations after task 345. The two flows read 66 bytes
  outside the E302 manifest.
  [Evidence](../rom_data_runtime.md#e476-european-direct-tilemap-action-continuations).
- [x] **ROMDATA-04-EUR-TILEMAP-39BCBC-MANAGED scoped EUR/Wine**
  E477 `jlv4j9qj` verifies altered-backing reads of all 288 control
  bytes for the 12 E461 slots. Both 425-frame IN-08 replay pairs reach
  dispatcher state 36 and match frame, state, graphics and audio results.
  Each reads 23 new control bytes and ten E475 stream bytes.
  [Evidence](../rom_data_runtime.md#e477-european-indexed-tilemap-controls).
- [x] **ROMDATA-04-EUR-TILEMAP-E461-METADATA-PERSISTENT scoped EUR/Wine**
  E478 `urfx6b8z` publishes the 12-slot resource in e303-d302, binds
  the new 96 bytes from the file and preserves the prior 192 owner
  bytes. Both revisions verify and attach. Altered-backing reads and
  rejection of coherent edits and missing claims pass.
  [Evidence](../rom_data_runtime.md#e478-european-indexed-tilemap-control-resource).
- [x] **ROMDATA-01-STAR-CROSS-RESIDUAL scoped EUR/Wine**
  E423 and E424 identify all 86 sampled residual bytes as rows or linked data.
  E425 verifies the selected original readers and the altered-source scene.
  E444 confirms E301 retains the expected owners. Other callers and extents
  stay open under `ROMDATA-04-STAR-CROSS-ROWS-OTHER`.
- [x] **ROMDATA-01-ROULETTE-NATIVE-RESIDUAL scoped EUR/static:** E402 joins
  the retained 12-frame E108 native inventory to E291; all 732 previously
  unowned bytes now have source owners. [Evidence](../rom_data_runtime.md#e402-roulette-native-sample-reconciliation).
- [x] **ROMDATA-01-WHITE-FLOWERS-RAW scoped EUR/Wine:** E362 inventories
  selected readers during 700 matching frames; 8,039 sampled bytes are outside
  E275 declared sources. [Evidence](../rom_data_runtime.md#e362-white-flowers-rom-read-inventory).
- [x] **ROMDATA-01-WHITE-FLOWERS-RESIDUAL-GROUPS scoped static:** E363 groups
  8,039 addresses; 3,600 lie in previously documented copied-code support and
  4,439 require classification. [Evidence](../rom_data_runtime.md#e363-white-flowers-residual-grouping).
- [x] **ROMDATA-01-WHITE-FLOWERS-SOURCE-CANDIDATES scoped static:** E364
  identifies an indexed archive candidate and separate halfword-root leads.
  [Evidence](../rom_data_runtime.md#e364-white-flowers-indexed-archive-candidate).
- [x] **ROMDATA-01-WHITE-FLOWERS-INDEXED-ARCHIVE-PLAN scoped EUR/static:** E365
  authenticates five archives, original code, roots, owners and sampled
  intersection. [Evidence](../rom_data_runtime.md#e365-white-flowers-localized-indexed-archive-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-INDEXED-ARCHIVES scoped EUR/Wine:** E366
  publishes five archives, group and literals; original readers, altered-source
  scene and CLI pass. [Evidence](../rom_data_runtime.md#e366-white-flowers-localized-indexed-archive-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-3BA0D8-ROOTS scoped EUR/static:** E367
  authenticates the conditional queued transfer, two 20 × 8 halfword sources,
  three literals and prior owners. [Evidence](../rom_data_runtime.md#e367-white-flowers-queued-halfword-rows-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-QUEUED-ROWS scoped EUR/Wine:** E368
  publishes both projections and literals; original selector/queue/DMA,
  altered-source scene and CLI pass. [Evidence](../rom_data_runtime.md#e368-white-flowers-queued-halfword-rows-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-RESIDUAL-E277 scoped static:** E369 groups
  6,437 remaining sampled bytes and identifies a conditional indexed archive
  lead. [Evidence](../rom_data_runtime.md#e369-white-flowers-remaining-source-candidates).
- [x] **ROMDATA-01-WHITE-FLOWERS-3C94BC-PLAN scoped EUR/static:** E370
  authenticates the archive, original caller, source reconstruction, owners
  and sample. [Evidence](../rom_data_runtime.md#e370-white-flowers-directly-rooted-indexed-archive-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-3C94BC scoped EUR/Wine:** E371 publishes
  the archive and literal; original wrapper/decoder, altered-source scene and
  CLI pass. [Evidence](../rom_data_runtime.md#e371-white-flowers-directly-rooted-indexed-archive-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-FOUR-LITERAL-POOLS scoped EUR/static:**
  E372 authenticates 49 original readers and disjoint source words.
  [Evidence](../rom_data_runtime.md#e372-white-flowers-four-literal-pools-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-FOUR-LITERAL-POOLS scoped EUR/Wine:** E373
  publishes 49 words; original readers, altered-source scene and CLI pass.
  [Evidence](../rom_data_runtime.md#e373-white-flowers-four-literal-pools-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-EIGHT-LITERAL-POOLS scoped EUR/static:**
  E374 authenticates 62 original readers and disjoint source words.
  [Evidence](../rom_data_runtime.md#e374-white-flowers-eight-literal-pools-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-EIGHT-LITERAL-POOLS scoped EUR/Wine:** E375
  publishes 62 words; original readers, altered-source scene and CLI pass.
  [Evidence](../rom_data_runtime.md#e375-white-flowers-eight-literal-pools-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-TEN-LITERAL-POOLS scoped EUR/static:**
  E376 authenticates 62 original readers and disjoint source words.
  [Evidence](../rom_data_runtime.md#e376-white-flowers-ten-literal-pools-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-TEN-LITERAL-POOLS scoped EUR/Wine:** E377
  publishes 62 words; original readers, altered-source scene and CLI pass.
  [Evidence](../rom_data_runtime.md#e377-white-flowers-ten-literal-pools-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-THIRTEEN-LITERAL-POOLS scoped EUR/static:**
  E378 authenticates 60 original readers and disjoint source words.
  [Evidence](../rom_data_runtime.md#e378-white-flowers-thirteen-literal-pools-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-THIRTEEN-LITERAL-POOLS scoped EUR/Wine:** E379
  publishes 60 words; original readers, altered-source scene and CLI pass.
  [Evidence](../rom_data_runtime.md#e379-white-flowers-thirteen-literal-pools-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-TWENTY-EIGHT-LITERAL-POOLS scoped EUR/static:**
  E380 authenticates 92 original readers and disjoint source words.
  [Evidence](../rom_data_runtime.md#e380-white-flowers-twenty-eight-literal-pools-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-TWENTY-EIGHT-LITERAL-POOLS scoped EUR/Wine:** E381
  publishes 92 words; original readers, altered-source scene and CLI pass.
  [Evidence](../rom_data_runtime.md#e381-white-flowers-twenty-eight-literal-pools-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-SIXTY-TWO-LITERAL-POOLS scoped EUR/static:**
  E382 authenticates 128 original readers and disjoint source words.
  [Evidence](../rom_data_runtime.md#e382-white-flowers-sixty-two-literal-pools-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-SIXTY-TWO-LITERAL-POOLS scoped EUR/Wine:** E383
  publishes 128 words; original readers, altered-source scene and CLI pass.
  [Evidence](../rom_data_runtime.md#e383-white-flowers-sixty-two-literal-pools-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-REMAINING-LITERAL-POOLS scoped EUR/static:**
  E384 authenticates 182 original readers and disjoint source words.
  [Evidence](../rom_data_runtime.md#e384-white-flowers-remaining-sampled-literal-pools-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-REMAINING-LITERAL-POOLS scoped EUR/Wine:** E385
  publishes 182 words; original readers, altered-source scene and CLI pass.
  [Evidence](../rom_data_runtime.md#e385-white-flowers-remaining-sampled-literal-pools-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-3320C-READER scoped EUR/static:** E386
  identifies original byte-indexed switch dispatch and its 256-word source;
  candidate `032eb8` is jump-table data. Sampled PC/ancestry remains unknown.
  [Evidence](../rom_data_runtime.md#e386-white-flowers-byte-indexed-switch-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-032E-SWITCH scoped EUR/Wine:** E387
  publishes 256 destinations; original dispatch, altered-source scene and CLI
  pass. [Evidence](../rom_data_runtime.md#e387-white-flowers-byte-indexed-switch-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-RESIDUAL-SWITCHES scoped EUR/static:** E388
  authenticates seven switches, 373 destinations and disjoint sources.
  [Evidence](../rom_data_runtime.md#e388-white-flowers-residual-switch-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-RESIDUAL-SWITCHES scoped EUR/Wine:** E389
  publishes seven arrays; original dispatch, altered-source scene and CLI pass.
  [Evidence](../rom_data_runtime.md#e389-white-flowers-residual-switches-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-MIXED-SWITCHES scoped EUR/static:** E390
  authenticates five switches, 89 destinations and five unowned literals.
  [Evidence](../rom_data_runtime.md#e390-white-flowers-mixed-switch-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-MIXED-SWITCHES scoped EUR/Wine:** E391
  publishes five switches and five literals; original readers, altered-source
  scene and CLI pass. [Evidence](../rom_data_runtime.md#e391-white-flowers-mixed-switches-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-FINAL-SAMPLE scoped EUR/static:** E392 maps
  30 sampled bytes and authenticates three switches, 30 destinations and three
  literals covering 24 bytes. [Evidence](../rom_data_runtime.md#e392-white-flowers-final-sampled-switch-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-FINAL-SWITCHES scoped EUR/Wine:** E393 serves
  three arrays and literals; original readers, altered-source scene and CLI pass.
  [Evidence](../rom_data_runtime.md#e393-white-flowers-final-sampled-switches-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-ISOLATED-SITES scoped EUR/Wine:** E394 observes
  all six bytes, with two interpreter scopes covering three bytes; remaining
  three are unscoped. [Evidence](../rom_data_runtime.md#e394-white-flowers-isolated-sampled-reader-scopes).
- [x] **ROMDATA-01-WHITE-FLOWERS-397B1E-CONTEXT scoped EUR/Wine:** E395 records
  three native non-DMA byte reads with shared dispatch context; exact load and
  extent remain unproved. [Evidence](../rom_data_runtime.md#e395-white-flowers-397b1e-native-context).
- [x] **ROMDATA-01-WHITE-FLOWERS-397B1E-SOURCE scoped EUR/static:** E396
  fingerprints the original byte-reader sequence and a non-overlapping 48-byte
  projection; [evidence](../rom_data_runtime.md#e396-white-flowers-397b1e-bounded-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-397B1E-PROJECTION scoped EUR/Wine:** E397
  publishes 48 signed bytes; original reader/helper, fallback, altered-source
  scene and CLI pass. [Evidence](../rom_data_runtime.md#e397-white-flowers-signed-byte-projection-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-ISOLATED-OPERANDS scoped EUR/Wine:** E398
  proves direct byte and halfword operands at the two sampled interpreter
  instructions. [Evidence](../rom_data_runtime.md#e398-white-flowers-isolated-original-operands).
- [x] **ROMDATA-01-WHITE-FLOWERS-ISOLATED-SOURCE-PLAN scoped EUR/static:** E399
  selects 20 halfwords and one byte with prior root ownership and original
  fallback. [Evidence](../rom_data_runtime.md#e399-white-flowers-isolated-source-plan).
- [x] **ROMDATA-04-WHITE-FLOWERS-ISOLATED-VALUES scoped EUR/Wine:** E400
  publishes both projections; original readers, outside fallback, 700-frame
  scene and CLI pass. [Evidence](../rom_data_runtime.md#e400-white-flowers-isolated-values-runtime).
- [x] **ROMDATA-01-WHITE-FLOWERS-SAMPLE-RECONCILIATION scoped EUR/static:**
  E401 confirms the E362 residual matches E246's 3,600 bytes inside the
  copied-IWRAM source block; its 48-byte metadata alias is already owned.
  [Evidence](../rom_data_runtime.md#e401-white-flowers-copied-code-support-reconciliation).
- [x] **ROMDATA-01-SOIL-14D6D8-SITES scoped EUR/Wine:** E282 attributes the
  eight sampled bytes to native read API calls with one outer dispatch context.
  [Evidence](../rom_data_runtime.md#e282-soil-evidence-14d6d8-native-read-contexts).
- [x] **ROMDATA-01-SOIL-14D6D8-READER scoped EUR/Wine/static:** E283
  authenticates an eight-byte copy and subsequent halfword indexing.
  [Evidence](../rom_data_runtime.md#e283-soil-evidence-copied-halfword-source-plan).
- [x] **ROMDATA-04-SOIL-14D6D8-HALFWORDS scoped EUR/Wine:** E240 serves the
  four copied halfwords; reader `e284-soil-copied-halfwords-readers-wine-r9a1m88c`, scene `e284-soil-copied-halfwords-scene-wine-6xd5_pj5`, CLI `e284-soil-copied-halfwords-cli-wine-af_b0kli` and
  sample join `e284-soil-copied-halfwords-sample-residual-z7jjst5p` pass. [Evidence](../rom_data_runtime.md#e284-soil-evidence-copied-halfword-runtime).
- [x] **ROMDATA-01-SOIL-146-LITERAL-SITES scoped EUR/Wine:** E280 attributes all
  13 earlier unscoped words to matching Thumb PC-relative loads under a bounded
  interpreter window. [Evidence](../rom_data_runtime.md#e280-soil-evidence-146xxx-original-literal-sites).
- [x] **ROMDATA-04-SOIL-146-LITERALS scoped EUR/Wine:** E239 serves 13
  observed words; reader `e281-soil-146-literals-readers-wine-h8dj_z7q`, scene `e281-soil-146-literals-scene-wine-fivwh4bx`, CLI `e281-soil-146-literals-cli-wine-f80mzg0p` and sample
  join `e281-soil-146-literals-sample-residual-anz9pb_y` pass. [Evidence](../rom_data_runtime.md#e281-soil-evidence-146xxx-literal-runtime).
- [x] **ROMDATA-01-SOIL-REMAINING-SWITCH-PLAN scoped EUR/Wine/static:** E278
  authenticates nine guarded tables, 120 destinations and ten sampled words.
  [Evidence](../rom_data_runtime.md#e278-soil-evidence-remaining-switch-source-plan).
- [x] **ROMDATA-04-SOIL-REMAINING-SWITCHES scoped EUR/Wine:** E238 serves nine
  destination arrays without duplicating roots; reader `e279-soil-remaining-switches-readers-wine-tvvu9o31`, scene
  `e279-soil-remaining-switches-scene-wine-tgdwq7za`, CLI `e279-soil-remaining-switches-cli-wine-7oaysfzd` and sample join `e279-soil-remaining-switches-sample-residual-vdq2xyeo` pass.
  [Evidence](../rom_data_runtime.md#e279-soil-evidence-remaining-switch-runtime).
- [x] **ROMDATA-01-SOIL-A83C2-WORDS scoped EUR/Wine/static:** E276 authenticates
  a 15-entry switch with existing literal root and three sampled indices.
  [Evidence](../rom_data_runtime.md#e276-soil-evidence-a83c2-switch-source-plan).
- [x] **ROMDATA-04-SOIL-A83C2-SWITCH scoped EUR/Wine:** E237 serves 15
  destinations without duplicating the existing root; reader `e277-soil-a83c2-switch-readers-wine-syjfuorl`,
  scene `e277-soil-a83c2-switch-scene-wine-76pzfrqd`, CLI `e277-soil-a83c2-switch-cli-wine-bx2ywffb` and sample join `e277-soil-a83c2-switch-sample-residual-ab5klphb` pass.
  [Evidence](../rom_data_runtime.md#e277-soil-evidence-a83c2-switch-runtime).
- [x] **ROMDATA-01-SOIL-E3838-PLAN scoped EUR/Wine/static:** E268 authenticates
  the reader sequence, root and 30 sampled words/120 bytes; no complete index
  bound is inferred. [Evidence](../rom_data_runtime.md#e268-soil-evidence-e3838-indexed-source-plan).
- [x] **ROMDATA-04-SOIL-E3838-OBSERVED-WORDS scoped EUR/Wine:** E234 serves
  the 30 E268 words, preserving signed arithmetic and fallback. Wine reader
  `e269-soil-e3838-readers-wine-dpssxyfq`, scene `e269-soil-e3838-scene-wine-t22ztsv4`, CLI `e269-soil-e3838-cli-wine-oon2tik4` and join `e269-soil-e3838-sample-residual-5aymku00` pass.
  [Evidence](../rom_data_runtime.md#e269-soil-evidence-sparse-indexed-words).
- [x] **ROMDATA-01-SOIL-6C173C-BANK scoped EUR/Wine/static:** E274 verifies
  88 metadata bytes, 20 existing list references and one 20-frame selector 0;
  all selected bytes are observed in the Wine source-site capture.
  [Evidence](../rom_data_compact_catalog.md#e274-soil-evidence-compact-metadata-plan).
- [x] **ROMDATA-04-SOIL-6C173C-METADATA scoped EUR/Wine:** E236 serves the
  two metadata spans without duplicating E271 list sources; reader `e275-soil-compact-readers-wine-myffsalx`,
  scene `e275-soil-compact-scene-wine-gmfuh78b`, CLI `e275-soil-compact-cli-wine-jak27la2` and sample join `e275-soil-compact-sample-residual-j6x30g5v` pass.
  [Evidence](../rom_data_compact_catalog.md#e275-soil-evidence-compact-metadata-runtime).
- [x] **ROMDATA-01-SOIL-SPRITE-LISTS scoped EUR/static:** E270 identifies 20
  paired SpritePeek count/payload candidates, 586 sampled unowned bytes, with
  no candidate overlaps. [Evidence](../rom_data_runtime.md#e270-soil-evidence-spritepeek-list-candidates).
- [x] **ROMDATA-04-SOIL-SPRITE-LISTS scoped EUR/Wine:** E235 serves the 20
  E270 lists. Wine reader `e271-soil-sprite-lists-readers-wine-gywh4sti`, scene `e271-soil-sprite-lists-scene-wine-b3g8olpn`, CLI `e271-soil-sprite-lists-cli-wine-duz93oci` and
  sample join `e271-soil-sprite-list-sample-residual-ki3vs5jv` pass.
  [Evidence](../rom_data_runtime.md#e271-soil-evidence-typed-sprite-lists).
- [x] **ROMDATA-01-SOIL-LITERAL-PLAN scoped EUR/static:** E265 authenticates
  135 words/540 bytes from the E264 witnesses against E232, excluding reader
  and source overlaps. [Evidence](../rom_data_runtime.md#e265-soil-evidence-literal-source-plan).
- [x] **ROMDATA-04-SOIL-EVIDENCE-OBSERVED-LITERALS scoped EUR/Wine:** E233
  serves the 135 E265 words. Wine reader `e266-soil-literals-readers-wine-itca7x6l`, scene `e266-soil-literals-scene-wine-8wxjny7m`, CLI
  `e266-soil-literals-cli-wine-ptvqd89o` and join `e266-soil-literal-sample-residual-u2vrc_4i` pass.
  [Evidence](../rom_data_runtime.md#e266-soil-evidence-observed-literal-sources).
- [x] **ROMDATA-01-BLUE-SCREW-RAW scoped EUR/Wine:** `jyhm2s_n` captures
  E230 selected-reader addresses during 600 matching Blue Screw frames; 24
  sampled bytes are outside declared sources. This does not attribute PCs.
  [Evidence](../rom_data_runtime.md#e255-blue-screw-rom-read-inventory).
- [x] **ROMDATA-01-BLUE-SCREW-LITERAL-ANCHORS scoped static:** `0iwncua_`
  finds no bounded, straight-line translated-block-anchored Thumb LDR for the
  six sampled words; other reader forms and paths remain possible.
  [Evidence](../rom_data_runtime.md#e256-blue-screw-literal-anchor-scan).
- [x] **ROMDATA-01-BLUE-SCREW-SITES scoped EUR/Wine:** `m3aveg4f` captures all
  six words: three have matching PC-relative LDR witnesses and three share an
  indirect LDR scope. Nested reads and other callers remain possible.
  [Evidence](../rom_data_runtime.md#e257-blue-screw-residual-read-sites).
- [x] **ROMDATA-01-BLUE-SCREW-SOURCE-PLAN scoped EUR/Wine:** `jkaucm5o`
  authenticates three literals and a 15-entry indirect switch array covering
  all E255 sampled words; the plan itself publishes no owner.
  [Evidence](../rom_data_runtime.md#e258-blue-screw-source-plan).
- [x] **ROMDATA-01-BLUE-SCREW-RESIDUAL scoped EUR/Wine:** E231 serves the
  E258 literals and switch array. Wine readers `t4cf550o`, 600-frame scene
  `dk9h50xm`, CLI `9fermhwm` and sample join `uo47n9gw` pass.
  [Evidence](../rom_data_runtime.md#e259-blue-screw-literal-and-switch-sources).
- [x] **ROMDATA-04-BANK-OBSERVED-LITERALS scoped EUR/Wine:** E229-d228 serves
  77 witnessed words. Reader `biu5a8ky`, 12 altered-source Bank frames
  `fwu8_cee`, CLI `g8lsy8kq` and reconciliation `duj05bki` pass.
  [Evidence](../rom_data_runtime.md#e250-bank-observed-thumb-literals).
- [x] **ROMDATA-01-BANK-OTHER-SAMPLED-ANCHORS scoped static:** `hfew8swv`
  finds no straight-line translated-block-anchored Thumb LDR for these words
  within the scanned bounds; other reader forms and paths are not excluded.
  [Evidence](../rom_data_runtime.md#e251-bank-unscoped-literal-anchor-scan).
- [x] **ROMDATA-01-BANK-OTHER-SAMPLED-SITES scoped static:** `rm1pwc1a`
  authenticates the retained site capture: one 32-bit Bus read per word has
  a Thumb `LDR r0, [r0]` instruction scope. Nested reads remain possible.
  [Evidence](../rom_data_runtime.md#e252-bank-residual-read-sites).
- [x] **ROMDATA-01-BANK-OTHER-SAMPLED-SWITCH-PLAN scoped EUR/Wine:** `in0jqgky`
  authenticates three indexed switch sources with 5, 8 and 256 destination
  words and accounts for the three sampled words. The plan publishes no owner.
  [Evidence](../rom_data_runtime.md#e253-bank-switch-source-plan).
- [x] **ROMDATA-01-BANK-OTHER-SAMPLED-WORDS scoped EUR/Wine:** E230 serves all
  three E253 arrays; Wine reader `akk2y3mv`, 12 Bank frames `hcng484s`, CLI
  `oxj8x5e8` and sample join `re_5dymo` pass.
  [Evidence](../rom_data_runtime.md#e254-bank-switch-destinations).
- [x] **ROMDATA-01-F09-HISTORICAL-RECONCILE scoped static:** `__2ozlaa`
  checks the retained 12-frame F09 inventory against E228. All 1,146 bytes
  previously outside E71 source ranges now have declared owners; no replay or
  current-reader claim is made.
  [Evidence](../rom_data_runtime.md#e249-historical-f09-inventory-reconciliation).
- [x] **ROMDATA-01-POST-INDEXED-FULL-RECONCILE scoped static:** `aqz4qh3s`
  authenticates intersecting E228 source spans for the complete E170 unowned
  sample: 1,080 bytes are declared and 3,600 remain in the copied-code block.
  Individual byte semantics and full-ROM coverage are not established.
- [x] **ROMDATA-01-POST-INDEXED-UNSCOPED-ANCHORS scoped static:** `0uvhmsty`
  identifies original LDRs and straight-line exported-block anchors for all 18
  remaining sampled words. The E242 reads were unscoped; actual executing PCs
  and ownership are not established by the scan.
  [Evidence](../rom_data_runtime.md#e244-post-indexed-unscoped-literal-anchors).
- [x] **ROMDATA-04-POST-INDEXED-ANCHORED-LITERALS scoped EUR/Wine:** E228
  serves 18 anchored words. Reader `nssz0c5s`, 12 altered-source post-indexed
  frames `fc5v9tzl`, CLI `i52g_6ot` and reconciliation `rhmbe_o9` pass.
  [Evidence](../rom_data_runtime.md#e245-post-indexed-anchored-thumb-literals).
- [x] **ROMDATA-01-POST-INDEXED-LOWER-SITES scoped EUR/Wine:** `qpmxbv2e`
  captures all 27 words in the 12-frame E170 continuation. Nine words have
  matching original Thumb LDR site/address witnesses; 19 read records are
  outside instruction scopes. No source is published by the capture.
  [Evidence](../rom_data_runtime.md#e242-post-indexed-lower-reader-sites).
- [x] **ROMDATA-04-POST-INDEXED-OBSERVED-LITERALS scoped EUR/Wine:** E227 serves
  nine witnessed words. Reader `6gxwak7q`, 12 altered-source post-indexed frames
  `fbe_qfgm`, CLI `uydq8tce` and reconciliation `n2okilgf` pass.
  [Evidence](../rom_data_runtime.md#e243-post-indexed-observed-thumb-literals).
- [x] **ROMDATA-01-POST-INDEXED-LOWER-RECONCILE scoped static:** of the 568
  E170 bytes unmatched by earlier witnesses, E226 declares 460: 408 literals,
  20 switch bytes and 32 display-control bytes. The remaining 108 bytes form
  14 ranges; `wxrezwcp` validates intersecting source hashes without replay.
  Prior witness and high copied-IWRAM subsets are outside this reconciliation.
- [x] **ROMDATA-01-E207-HOME-INVENTORY scoped EUR/Wine:** `kkbk45be` inventories
  600 recorded home frames with the E202 dataset and equal state, clock, video,
  OAM, dispatch and audio. Of 8,544 unowned sampled bytes, 6,436 are at or above
  `300000`; the address-only report does not attribute PCs or asset extents.
  [Evidence](../rom_data_runtime.md#e207-home-scene-rom-read-inventory).
- [x] **ROMDATA-01-E207-HOME-UNOWNED scoped EUR/Wine:** E221 owns all 8,544
  bytes previously unowned in this address-only sample (`dnr49xgd`).
- [x] **ROMDATA-04-EUR-HOME-OBSERVED-CODE scoped EUR/Wine:** E221-d220 adds 40
  literal words and two switch arrays. Reader `gwh_mblj`, 600 altered-source
  home frames `18841zsj`, CLI `q0do0j4t` and reconciliation `dnr49xgd` pass.
  [Evidence](../rom_data_runtime.md#e230-home-scene-observed-literals-and-switch-destinations).
- [x] **ROMDATA-04-EUR-HOME-THUMB-LITERALS scoped EUR/Wine:** E220-d219 adds
  25 anchored words. Reader `yc40amn_`, 600 altered-source home frames
  `29mql8p4`, CLI `__imn0tp` and reconciliation `ypnkepk0` pass.
  [Evidence](../rom_data_runtime.md#e229-home-scene-anchored-thumb-literals).
- [x] **ROMDATA-01-E215-LLEDNAR-RAW scoped EUR/Wine:** E206 600-frame Llednar
  continuation matches state, clock, video, OAM, dispatch and audio. The Wine
  child passed but its unit retained generated input as private; independent
  recovery `nocdwh09` verifies the inputs and address inventory without replay.
  [Evidence](../rom_data_runtime.md#e215-llednar-battle-rom-read-inventory).
- [x] **ROMDATA-01-E215-LLEDNAR-UNOWNED scoped EUR/Wine:** E216–E228 own all
  4,281 previously unowned bytes in this address-only sample (`3blfucoi`).
  Other readers, scenes and source extents remain open.
- [x] **ROMDATA-02-E216-BATTLE-OBJ scoped EUR/Wine:** E207-d206 consumes 442
  authenticated bytes in 17 lists and three sequences. Original reader,
  boundaries, host lists and transfers pass `drtfh3ff`; the altered-source
  600-frame battle continuation passes `5op6sk14`, and the production CLI
  create/reuse/verify passes `h524hpqf`.
  [Evidence](../rom_data_obj.md#e216-european-battle-number-obj-bank).
- [x] **ROMDATA-02-E217-BATTLE-OBJ-SUPPORT scoped EUR/Wine:** E208-d207 consumes
  seven callback words and four additional actor lookup entries. Original
  interpreter/generated readers and mixed boundaries pass `_pxxvoql`; the
  altered-source 600-frame battle passes `sk5simea` and production CLI
  create/reuse/verify passes `ayi5qr7q`.
  [Evidence](../rom_data_obj.md#e217-european-battle-obj-support-fields).
- [x] **ROMDATA-02-E218-INDEXED-RECORDS16 scoped EUR/Wine:** E209-d208 serves
  all 86 authenticated records; original byte/halfword readers, adjacent/raw
  boundaries and transfers pass `68wakt20`, and the altered-source 600-frame
  battle continuation passes `z_mmhop1`. Production CLI create/reuse/verify
  passes `r1aazv8q`.
  [Evidence](../rom_data_gameplay.md#e218-european-indexed-16-byte-records).
- [x] **ROMDATA-04-3959A4 scoped EUR/Wine:** E210-d209 serves 30 words;
  source, original readers, transfers and boundaries pass `hdglegnr`, the
  altered-source 600-frame battle passes `des5bafu`, and CLI create/reuse/verify
  passes `snb6pezg`.
  [Evidence](../rom_data_gameplay.md#e219-european-indexed-word-lookup).
- [x] **ROMDATA-04-THUMB-SWITCHES scoped EUR/Wine:** E211-d210 serves 23
  authenticated tables/696 destinations and roots. Source, original readers,
  boundaries and transfers pass `83yciuax`, 600 altered-source battle frames
  pass `01z89owc`, and production CLI create/reuse/verify passes `lr21g7ro`.
  [Evidence](../rom_data_runtime.md#e220-european-thumb-switch-table-resources).
- [x] **ROMDATA-04-THUMB-LITERALS scoped EUR/Wine:** E212-d211 serves 326
  original PC-relative words. Source, original readers, mixed boundaries and
  transfers pass `e3auifw5`; 600 altered-source battle frames pass `qct03qw7`;
  production CLI create/reuse/verify passes `t5x79vsh`.
  [Evidence](../rom_data_runtime.md#e221-european-thumb-pc-relative-literals).
- [x] **ROMDATA-04-THUMB-LITERALS-ANCHORED scoped EUR/Wine:** E213-d212 serves
  117 additional words. Source `gzj3f255`, readers and boundaries `0qe1983j`,
  600 altered-source battle frames `osmbx9xm`, and production CLI `ajwb625v`
  pass. [Evidence](../rom_data_runtime.md#e222-additional-statically-anchored-thumb-literals).
- [x] **ROMDATA-04-LLEDNAR-LITERAL-SITES scoped EUR/Wine:** E214-d213 adds 443
  words. Scope `744c5av7`, readers/boundaries `qeb1_wme`, 600 altered-source
  battle frames `v5vdxrct` and CLI `73o_xfzb` pass.
  [Evidence](../rom_data_runtime.md#e223-battle-observed-thumb-literal-words).
- [x] **ROMDATA-01-E215-LLEDNAR-RESIDUE-READERS scoped EUR/Wine:** E215-d214
  adds four switch arrays/163 destinations. Trace `qyrfym7w`, original windows
  `rit3fxua`, readers `6k14siel`, 600 altered-source battle frames `lzpuxs2a`,
  production CLI `4j66od25` and residual reconciliation `03amsoxp` pass.
  [Evidence](../rom_data_runtime.md#e224-additional-battle-switch-destinations).
- [x] **ROMDATA-04-EUR-OBJ-DERIVED-TABLES scoped EUR/Wine:** E216-d215 adds
  two dimension-derived views. Readers `riylj8n_`, 600 altered-source battle
  frames `o9_mw7ee`, production CLI `e_jxiaof` and reconciliation `53vwjg84`
  pass. [Evidence](../rom_data_runtime.md#e225-derived-obj-dimension-views).
- [x] **ROMDATA-04-EUR-14CF18-MASKS scoped EUR/Wine:** E217-d216 serves two
  copied halfword tables and two roots. Reader `j75qi78l`, 600 altered-source
  battle frames `jv89wjir`, CLI `if6d22yl` and reconciliation `u6ti5mxt` pass.
  [Evidence](../rom_data_runtime.md#e226-copied-halfword-lookup-tables).
- [x] **ROMDATA-04-EUR-39A5C8 scoped EUR/Wine:** E218-d217 serves three
  indexed halfwords. Reader `ebfw8yn_`, 600 altered-source battle frames
  `jv5_43gi`, CLI `w3f33_xp` and reconciliation `l5w20wvc` pass.
  [Evidence](../rom_data_runtime.md#e227-indexed-halfwords-at-39a5c8).
- [x] **ROMDATA-04-EUR-3AD16E-LOOKUP scoped EUR/Wine:** E219-d218 serves the
  bounded physical window and second root. Readers `cu0__ocg`, 600 altered-source
  battle frames `frcsvz7a`, CLI `a2w8hrj6` and reconciliation `3blfucoi` pass.
  [Evidence](../rom_data_runtime.md#e228-script-byte-lookup-window).
- [x] **ROMDATA-02-E214-SIGNED-LOOKUP scoped EUR/Wine:** E206-d205 serves four
  physical signed lookup bytes without limiting the original guest byte index.
  Reader and mixed boundaries `qo5za07r`, altered home scene `aj4omulx` and
  production CLI `yozdoyrs` pass.
  [Evidence](../rom_data_gameplay.md#e214-european-signed-task-lookup-projection).
- [x] **ROMDATA-02-E213-TILEMAP-LOOKUP scoped EUR/Wine:** E205-d204 serves the
  signed eight-row tile lookup and composes with the adjacent task-cycle owner.
  Original readers `y3wk6uev`, altered home scene `7fmxa2bo`, production CLI
  `ga0p99vm` and legacy-counter check `li2pps9d` pass.
  [Evidence](../rom_data_runtime.md#e213-european-eight-row-tile-lookup).
- [x] **ROMDATA-01-E211-HOME-INDEXED-SOURCE scoped EUR:** `mwuqtdap` verifies
  the three source roots, original caller, 495 programs, decoded lengths and
  dictionary prefixes. The third archive overlaps the previously owned four
  bytes at `3d4830..3d4834`; the scene capture remains address-only.
  [Evidence](../rom_data_indexed_graphics.md#e211-european-color-mode-archive-source-contract).
- [x] **ROMDATA-02-E211-HOME-INDEXED scoped EUR/Wine:** E204-d203 extracts
  three color-mode archives and composes with the existing four-byte owner.
  Original readers and mixed boundaries `d88bld36`, altered home scene
  `t6q5y978` and production CLI `vnsgav7l` pass.
  [Evidence](../rom_data_indexed_graphics.md#e212-european-color-mode-archive-publication).
- [x] **ROMDATA-01-E208-HOME-RANGES scoped EUR source lead:** `rwsqv1y7`
  authenticates those three ranges as custom streams selected by entries 69,
  71 and 73 of the kind-4 directory at `3d63d4`, with a pinned original
  resolver and decoder path. The scene's executing PCs remain unproved.
  [Evidence](../rom_data_graphics.md#e208-home-scene-relative-archive-streams).
- [x] **ROMDATA-02-E208-HOME-STREAMS scoped EUR/Wine:** E203-d202 extracts and
  serves the full 103-entry directory. Reader `af7l9c_2`, altered-source home
  scene `deee1ha0` and production CLI `473fvdeq` pass; the scene reads entries
  69, 71 and 73. [Evidence](../rom_data_graphics.md#e210-relative-graphics-archive-publication).
- [x] **ROMDATA-02-04-DISPLAY-CONTROL-TABLES scoped EUR/Wine:** model and publish the two
  four-halfword display-control arrays and four IWRAM pointers at
  `14d2dc..14d2fc`, then serve their bytes through the EUR runtime. Preserve
  live destination structures and raw fallback outside the three exact spans;
  verify affected source, mixed-boundary and original-reader behavior on Wine.
  E171 Wine `8bb1ykny` passes publication, boundaries, original-reader cases
  and a 12-frame ordinary pair. Production Wine CLI create/reuse/verify passes
  (`ikwqgxwg`).
  Other readers and selectors, Linux, USA and native Windows remain pending.
  [Source contract](../rom_data_runtime.md#european-display-control-source-tables-at-14d2dc).
- [x] **ROMDATA-01-E172-REDSPRING-RAW scoped EUR/Wine:** the retained
  600-frame action matches raw/managed state, clock, video, OAM, dispatch and
  audio, with positive compact-root use. `c9uprkbl` failed only while copying
  its oversized evidence; `05iu77v6` verified the original inputs and report
  and retained the complete inventory without a replay.
  [Evidence](../rom_data_compact_catalog.md#e172-red-spring-rom-read-inventory).
- [x] **ROMDATA-01-E172-REDSPRING-6C1E78-RAW scoped EUR/Wine:** E173 extends
  the authenticated compact bank by 634 observed bytes and connects its host
  sprite lists. Source/reader `s73gcfva`, altered-source 600-frame action
  `czzprb8z` and production CLI `u2r2goyn` pass. The first reader attempt
  `k2ma7lbz` used an object lacking the selected block and was corrected.
  [Evidence](../rom_data_compact_catalog.md#e173-red-spring-compact-bank-and-host-sprite-lists).
- [x] **ROMDATA-01-E173-REDSPRING-3A4CA0 scoped EUR/Wine:** E186 owns three
  records selecting the E173 compact bank. Source `ae4wgq4a`, Wine traces
  `2ibf_qi4`/`bldajpbj`, readers `k6d5krm5`, 600-frame scene `1zw44c41` and
  CLI `y0aiuls6` pass.
  [Evidence](../rom_data_compact_catalog.md#e186-red-spring-compact-bank-records).
- [x] **ROMDATA-01-E187-REDSPRING-SOURCE-TABLES scoped EUR/Wine:** two timed
  sound schedules and their literal roots are owned by the audio directory.
  Source `dybrm98g`, trace `t7gxddev`, readers `63mjpshl`, 600-frame scene
  `vrwrh7f0` and CLI `2xep4wwf` pass.
  [Evidence](../rom_data_audio.md#e187-red-spring-timed-sound-schedules).
- [x] **ROMDATA-04-EUR-TIMED-SOUND-BANKS scoped EUR/Wine:** E539
  `zw1q89b2` publishes 6,249 bytes, compares 552 original caller setups
  and selected record reads with altered backing, and verifies full state,
  guest clock and `e333-d332` attachment.
  [Evidence](../rom_data_audio.md#e539-european-timed-sound-census).
- [x] **ROMDATA-01-E188-IWRAM-CONTROL-397F80 scoped EUR/Wine:** five IWRAM
  callback words are owned by the OBJ-list resource. Source `rm56pdw9`, Wine
  traces `sr60q_xk`/`fo65p2xu`, branches `ryj41yi9`, scene `ch94duvy` and CLI
  `3z2jda18` pass.
  [Evidence](../rom_data_runtime.md#e188-observed-iwram-obj-callback-words).
- [x] **ROMDATA-01-E189-DMA-DIRECTORIES-370E68 scoped EUR/Wine:** source
  `_zu8l44g`, trace `vgsu5kue`, readers/four DMA writes `598qsw1v`, 600-frame
  scene `dgpightt` and CLI `98p9_ms6` pass.
  [Evidence](../rom_data_runtime.md#e189-dma-register-directories).
- [x] **ROMDATA-01-E190-IWRAM-MEMORY-HELPERS-370EB0 scoped EUR/Wine:** source
  `2muj949h`, trace `1jrexdnx`, readers/branches `r9rce5o_`, 600-frame scene
  `94ao1rz2` and CLI `h_owgk16` pass.
  [Evidence](../rom_data_runtime.md#e190-iwram-memory-helper-vector).
- [x] **ROMDATA-01-E191-IWRAM-CALLBACKS-397FA4 scoped EUR/Wine:** source
  `m460uxk9`, Wine trace `35oh5q8o`, publication/branches `gj6h0gcr`, 600-frame
  altered-source scene `_vpbz8be` and CLI `fttzwwhr` pass.
  [Evidence](../rom_data_runtime.md#e191-independently-rooted-iwram-obj-callbacks).
- [x] **ROMDATA-01-E192-LINKED-CALLBACK-TABLES-3AD638 scoped EUR/Wine:**
  source `vgus1zn1`, Wine trace `i99518dm`, publication/branches `rg_ejxyn`,
  600-frame altered-source scene `ditx_b0y` and CLI `yzo92bp7` pass. Reader and
  scene logs contain D-Bus assertions before the completed tests.
  [Evidence](../rom_data_gameplay.md#e192-linked-record-callback-tables).
- [x] **ROMDATA-01-E193-ACTION-CALLBACK-RECORDS-3AD7E4 scoped EUR/Wine:**
  source `2po3wuk9`, Wine trace `fqhwgje1`, readers `jcz5bcc5`, 600-frame
  altered-source scene `vys970r2` and CLI `5zlmal_2` pass for 93 records.
  Reader and scene logs contain D-Bus assertions before successful completion.
  [Evidence](../rom_data_gameplay.md#e193-action-callback-records).
- [x] **ROMDATA-05-WINE-DBUS-LOCAL-OVERLAY scoped EUR/Wine:** corrected module
  `s10dafvr` and loader proof `v50bntvr` pass. Blue Screw `hrc9ivgq` passes
  600 frames without the assertion and drains Wine; the unit FAIL from a split
  trace-parser record is reconciled by `qxfzqz9z`. The reusable leased wrapper
  passes Wine loader proof `25z4y70w`. System Wine and prefix settings remain
  unchanged. [Procedure](ROM_DATA_VALIDATION.md#wine-bluetooth-d-bus-diagnostic).
- [x] **ROMDATA-01-E194-ADJACENT-TABLES-3AD460 scoped EUR/Wine:** source
  `r364fmf9`, trace `uxtnxes3`, readers `ug76r3cd`, 600-frame altered-source
  scene `dh8ic7ya` and CLI `7ind1kk9` pass. Four tables were observed in the
  scene; reader and scene logs contain D-Bus assertions before successful completion.
  [Evidence](../rom_data_runtime.md#e194-adjacent-offset-tables).
- [x] **ROMDATA-01-E195-TILEMAP-ALTERNATES-AE6E14 scoped EUR/Wine:** source
  `n6nl69bd`, trace `9x55uknb`, readers/branches `9sclx54d`, 600-frame
  altered-source scene `yxymrems` and CLI `3j_wfn2z` pass. The scene log has a
  D-Bus assertion before successful completion.
  [Evidence](../rom_data_graphics.md#e195-alternate-tilemap-rectangles).
- [x] **ROMDATA-01-E196-OBJ-BYTES-398DE8 scoped EUR/Wine:** source `v9z3u37q`,
  Wine trace `jcuo75ia`, readers `54zxpyzj`, altered-source scene `s0azwl5i` and
  CLI `u7pcy_df` pass. Reader and scene logs contain D-Bus assertions before
  successful completion. [Evidence](../rom_data_obj.md#e196-obj-layout-byte-groups).
- [x] **ROMDATA-01-E172-REDSPRING-E221-RECONCILE scoped static:** protected
  E172 sample, E201/E221 manifests and source hashes reconcile (`wt2lyljd`);
  952 sampled bus bytes remain outside E221 declared source ranges. No replay
  or complete-ROM coverage is claimed.
- [x] **ROMDATA-01-E172-REDSPRING-RESIDUAL-SITES scoped EUR/Wine:** `av1hj_7p`
  observes all 238 residual words; 196 have matching original Thumb LDR
  opcode/address witnesses. Scopes may include nested accesses and do not
  establish every caller. [Evidence](../rom_data_compact_catalog.md#e232-red-spring-residual-reader-scopes).
- [x] **ROMDATA-01-E172-REDSPRING-INDIRECT-SOURCES scoped EUR/Wine/static:**
  ten original guarded switch arrays, 148 destinations and 592 source bytes
  are authenticated (`3ubkkgml`/`rtqw8txm`); 64 overlap unowned E172 sample
  bytes. No destination ownership or complete caller/domain claim is made.
  [Evidence](../rom_data_runtime.md#e234-red-spring-indirect-switch-source-plan).
- [x] **ROMDATA-01-E172-UNSCOPED-LITERAL-ANCHORS scoped static:** `rlq73_nk`
  identifies 22 unowned sampled words with original LDRs and straight-line
  exported-block anchors. The addresses were observed outside an instruction
  scope; executing PCs and ownership are not established.
  [Evidence](../rom_data_runtime.md#e236-red-spring-unscoped-literal-anchors).
- [x] **ROMDATA-01-E172-FINAL-READERS scoped source plan:** Wine `jqg8wh29`/
  `56f3ef_x` and static `b39y_6rn` authenticate two guarded destination arrays
  and one eight-byte original copy source spanning the 16 E224-unowned sampled
  bytes. The address-only sample does not prove the executing PCs or publish
  any source. [Evidence](../rom_data_runtime.md#e238-red-spring-remaining-source-plan).
- [x] **ROMDATA-04-E172-FINAL-SWITCH-ARRAYS scoped EUR/Wine:** E225 serves the
  two arrays; reader `2zdfj3c8`, 600 altered-source Red Spring frames `6vjw7n51`,
  CLI `q_skv5h9` and sample reconciliation `n1l57jp6` pass.
  [Evidence](../rom_data_runtime.md#e239-final-red-spring-switch-arrays).
- [x] **ROMDATA-04-E172-FINAL-COPIED-SOURCE scoped EUR/Wine:** E226 serves the
  eight-byte copy source; reader `e2rslaz3`, 600 altered-source Red Spring frames
  `xwjchks1`, CLI `_jk7dwh3` and sample reconciliation `_z04mity` pass.
  [Evidence](../rom_data_runtime.md#e240-final-red-spring-copy-source).
- [x] **ROMDATA-04-EUR-REDSPRING-ANCHORED-LITERALS scoped EUR/Wine:** E224
  serves 22 words. Reader `d0vf7iwd`, 600 altered-source Red Spring frames
  `ao5jx0xh`, CLI `dl95px1f` and reconciliation `55zvsm8r` pass.
  [Evidence](../rom_data_runtime.md#e237-red-spring-anchored-thumb-literals).
- [x] **ROMDATA-04-EUR-REDSPRING-SWITCH-DESTINATIONS scoped EUR/Wine:** E223
  serves ten arrays/148 destinations. Reader `wd1z4xka`, 600 altered-source
  Red Spring frames `hg3vf9nv`, CLI `fzyln36o` and reconciliation `c_2f3g_b`
  pass. [Evidence](../rom_data_runtime.md#e235-red-spring-switch-destinations).
- [x] **ROMDATA-04-EUR-REDSPRING-OBSERVED-LITERALS scoped EUR/Wine:** E222-d221
  publishes and serves 196 words. Reader `4sf2ed90`, 600 altered-source Red
  Spring frames `8ze5sj_t`, CLI `wdd7lpip` and reconciliation `pz3zxelt` pass.
  [Evidence](../rom_data_runtime.md#e233-red-spring-observed-thumb-literals).
- [x] **ROMDATA-01-E203-REDSPRING-CODE-SUPPORT scoped static join:** `usda5fn4`
  verifies source hashes and earlier executed sites for 93 literal words and
  12 control-table words overlapping the E172 sample. It does not establish
  the E172 execution sites or remove the raw dependency. The temporary source
  script is no longer retained. [Evidence](../rom_data_compact_catalog.md#e203-cross-reference-with-earlier-code-support-observations).
- [x] **ROMDATA-01-E172-REDSPRING-AF271C scoped EUR/Wine:** E177 identifies a 102-byte
  compressed tilemap, including 100 sampled unowned bytes. Source `yiosygyx`,
  Wine trace `r7r9ungh`, original reader/publication `798svo0e` and altered-
  source 600-frame action `mpurdf2y` and production CLI `it5komaw` pass.
  [Evidence](../rom_data_graphics.md#e177-observed-red-spring-tilemap).
- [x] **ROMDATA-01-E197-TILEMAP-3A4D84 scoped EUR/Wine:** source and original
  reader audit `wrir7wj7`, publication/indexed readers `i23_yk35` and CLI
  `q7a_34j2` pass. The reader log contains a D-Bus assertion before successful
  completion. The eight physical words do not bound the original guest index.
  [Evidence](../rom_data_graphics.md#e197-indexed-tilemap-pointers).
- [x] **ROMDATA-01-E198-TILEMAP-PAYLOADS-AF2780 scoped EUR/Wine:** original
  decoder `nuq8mgl_`, source `2llwimo3`, readers `d97f6l58` and CLI `gfc_c1yi`
  pass for seven streams. The reader log contains a D-Bus assertion before
  successful completion. [Evidence](../rom_data_graphics.md#e198-additional-compressed-tilemaps).
- [x] **ROMDATA-01-E199-TILEMAP-DESCRIPTORS-3A4B78 scoped EUR/Wine:** source
  and extracted dependencies `uottnw22`, Wine readers `9ofg9nm8` and CLI
  `0bqdvd05` pass. [Evidence](../rom_data_graphics.md#e199-direct-tilemap-descriptors).
- [x] **ROMDATA-01-E200-TILEMAP-ROWS-3A4C04 scoped EUR/Wine:** source and
  extracted descriptor dependencies `u4ror4sy`, Wine readers `29if0sg2` and
  CLI `irh5mvpj` pass. The reader log contains a D-Bus assertion before
  successful completion. [Evidence](../rom_data_graphics.md#e200-direct-tilemap-rows).
- [x] **ROMDATA-01-E201-INTERLEAVED-LZ scoped EUR/Wine:** source `w13041vc`,
  readers/HLE `0vq42lsj` and CLI `7l8ix18e` pass for seven interleaved chains.
  The reader log contains a D-Bus assertion before successful completion.
  [Evidence](../rom_data_graphics.md#e201-interleaved-lz-chains).
- [x] **ROMDATA-04-E202-INTERLEAVED-ORDINARY scoped EUR/Wine:** source audit `9jydyc_i` traces
  one EUR initializer to the row-list task. Under a zero initial row index and
  no later changes to its pointer, count or index, its nonempty path covers
  indices 0–3; the first E201/E200 rows are indices 6/7. This does not exclude
  other producers, computed pointers, later writers or contexts. The subsequent
  second-stage selector chooses a two-row pair; `_impqiwz` pins its arithmetic
  and the original task-ID parameter store. Retained Blue Screw Wine audit
  `dyl4e4jy` finds the first pair; `9qneu93s` confirms 600-frame equivalence
  with altered backing and positive resource/HLE counters. Both Wine logs
  contain a D-Bus assertion; both servers drained. Callback attribution remains
  unproved. Linux, USA and native Windows remain pending.
  [Evidence](../rom_data_graphics.md#e202-conditional-row-list-dataflow).
- [x] **ROMDATA-01-E204-BLUESCREW-RAW scoped source lead:** `isdh6mnt` and
  `t31eyd12` identify the observed pointer and rectangle and authenticate seven
  adjacent pointer cells with five distinct targets. The capture is address-only.
  [Evidence](../rom_data_graphics.md#e204-blue-screw-rectangle-source-lead).
- [x] **ROMDATA-02-E204-RECTANGLE-RESOURCES scoped EUR/Wine:** E202-d201
  extracts and serves the seven pointer cells and five rectangles. Wine
  `pf3lqjl7` covers original reader prefixes, aliases, boundaries and one DMA;
  `qfr83rk5` verifies the first pointer/rectangle in the recorded 600-frame
  Blue Screw scene with altered backing; production CLI `c3n9eh_b` passes.
  [Evidence](../rom_data_graphics.md#e205-additional-rectangle-pointers-and-targets).
- [x] **ROMDATA-05-E206-RECTANGLE-LIFECYCLE scoped EUR/Wine:** the targeted
  test passes Load/Undo, backup restoration and restart with an unavailable
  private dataset copy, retaining the owner and serving the selected resources.
  Original unit `fivnb6pa` remains FAIL because its private-input cleanup gate
  refused a synthetic `.sav`; recovery `za2m7ukk` verifies the child PASS and
  drained Wine without replay. [Evidence](../rom_data_graphics.md#e206-rectangle-resource-lifecycle).
- [x] **ROMDATA-01-E178-TILEMAP-ROW-3A4BEC scoped EUR/Wine:** E179 publishes the observed
  12-byte row selecting the E178 descriptor. Wine trace `xvj_6rmw`, source
  `cc9b5_to`, original reader/publication `fhgchuk_` and altered-source
  600-frame scene `4y6kd_rg` and production CLI `n7qzldpv` pass.
  [Evidence](../rom_data_graphics.md#e179-observed-tilemap-row).
- [x] **ROMDATA-01-E179-TILEMAP-ROWS-3A4BBC scoped EUR/Wine:** E180 extends the selected row
  resource with four adjacent observed rows. Source `5w43a4ri`, Wine trace
  `atgqm66z`, original reader/publication `jcmdanqw` and 600-frame scene
  `4nxkgjnp` and production CLI `ilg230s3` pass.
  [Evidence](../rom_data_graphics.md#e180-adjacent-observed-tilemap-rows).
- [x] **ROMDATA-01-E180-ROW-TARGETS scoped EUR/Wine:** E181 migrates the four
  descriptor targets and linked LZ wrappers. Source `l3pwspy8`/`e90r8zmw`,
  Wine trace `0_8a03d2`, reader `fd2bih7u`, 600-frame scene `pdfkq9g5` and
  CLI `3tjo6qvr` pass.
  [Evidence](../rom_data_graphics.md#e181-observed-tilemap-descriptors-and-lz-wrappers).
- [x] **ROMDATA-01-E172-REDSPRING-399774 scoped EUR/Wine:** E182 owns three
  transfer rows, descriptors and linked LZ wrappers. Source `g0ce9o5s`, Wine
  trace `qu75rzi6`, reader `fjrrnhsl`, 600-frame scene `fx2_p2kt` and CLI
  `8dilrn0i` pass. The scene log contains a D-Bus assertion; the test completed
  and passed. Earlier wildcard, protected-source and reader-assertion failures
  are retained in the evidence.
  [Evidence](../rom_data_graphics.md#e182-observed-transfer-rows-and-lz-descriptors).
- [x] **ROMDATA-01-E172-REDSPRING-AE789C scoped EUR/Wine:** E183 owns two
  authenticated halfword rectangles. Source `n257xucg`, Wine trace `re5n0s9w`,
  reader `rxrkgl9k`, 600-frame scene `qz9v5fto` and CLI `grtrq8pm` pass. The
  scene log contains a D-Bus assertion; the test completed and passed.
  [Evidence](../rom_data_graphics.md#e183-observed-tilemap-rectangles).
- [x] **ROMDATA-01-E183-RECTANGLE-ROOTS scoped EUR/Wine:** E184 owns the
  selected descriptor/list and second rectangle pointer. Source `46yea8p1`,
  Wine traces `_vvgz2qn`, readers `5kk84qdw`, 600-frame scene `kavnisxk`
  and CLI `vdp3mixx` pass.
  [Evidence](../rom_data_graphics.md#e184-observed-rectangle-roots).
- [x] **ROMDATA-01-E184-RECTANGLE-LIST-ROW scoped EUR/Wine:** E185 owns the
  selected row and validates its E184 list dependency. Source `a9cjlk1d`, Wine
  trace `2iw6p25i`, readers `ho6q2xxd`, 600-frame scene `xrk2v6ks` and CLI
  `e42p10cn` pass.
  [Evidence](../rom_data_graphics.md#e185-observed-rectangle-list-row).
- [x] **ROMDATA-01-E177-TILEMAP-DESCRIPTOR-3A4B70 scoped EUR/Wine:** E178 authenticates the
  8-byte descriptor and publishes it with its tilemap dependency. Wine trace
  `i1a1chh7`, source `vapbrkwo`, reader/publication `ve3ggqgj` and 600-frame
  scene `7tvsftjk` and production CLI `2aiu_s0o` pass.
  [Evidence](../rom_data_graphics.md#e178-observed-tilemap-descriptor).
- [x] **ROMDATA-01-E175-REDSPRING-14D1F0 scoped EUR/Wine:** E176 owns the
  authenticated 64-byte constructor template. Source `n33tj6pd`, poisoned
  native/interpreter copy and publication `nibv6hif`, and the altered-source
  600-frame action `2efs1kas`, and production CLI `0qyhd6ao` pass. Static constructor evidence and the scene
  inventory do not by themselves identify the scene's dynamic caller.
  [Evidence](../rom_data_gameplay.md#e176-european-constructor-template-at-14d1f0).
- [x] **ROMDATA-01-E172-REDSPRING-OTHER-LZ scoped EUR/Wine:** E175 publishes
  six additional LZ77 streams. Source `zi6u7skx`, publication/SWI and input
  guards `_42f690d`, altered-source 600-frame action `6jqo8wyd` and CLI
  `fonccar1` pass. The initial publication `f0e28tia` reached the earlier
  aggregate input bound; the corrected finite bound and per-file guards pass.
  [Evidence](../rom_data_graphics.md#e175-additional-red-spring-lz77-streams).
- [x] **ROMDATA-01-E172-REDSPRING-B0E2B8 scoped EUR/Wine:** E174 publishes
  the observed LZ77 block and serves both guest source reads and decoded SWI11
  output. Publication/SWI `xlo4jdo9`, altered-source 600-frame action
  `c_ce4pye` and production CLI `mlc8meas` pass.
  [Evidence](../rom_data_graphics.md#e174-observed-red-spring-lz77-block).
- [x] **ROMDATA-01-OBJ-6CB278-PRIMARY scoped EUR/Wine:** E172 Wine
  `_5qb5ej3` passes publication, mixed boundaries and ten controlled original
  prefixes for the five conditional primary-alias bytes. Production Wine CLI
  create/reuse/verify passes (`lhle9dmz`).
  [Evidence](../rom_data_compact_catalog.md#conditional-primary-task-alias-for-6cb278).
- [x] **ROMDATA-02-04-6C1E78-DEFAULT-SELECTORS:** reconcile source geometry and
  current-manifest conflicts for caller-derived selectors 4/6, then integrate
  and validate them if supported. Current conditional selectors 3/5 do not
  establish the missing branches. Retained EUR/Wine source evidence confirms
  four-selector geometry (524 bytes) and no e127 non-catalog resource conflict.
  EUR e128-d127 integrates the additional selectors; Wine create/reuse, native
  readers and complete catalog checks, regression filters and 12-frame CLI
  startup pass. Ordinary use, other callers and deferred platforms remain open.
  [Evidence](../changes/2026-11-04-integrate-default-selectors-6c1e78.json).
- [x] **ROMDATA-01-EUR-FIVE-SLOT-COMPACT-OBJ-PUBLICATION** extracts the
  E673 sources and verifies the original Wine readers and prior owners.
- [x] **ROMDATA-01-EUR-SHARED-INDEXED-COMPACT-OBJ-PUBLICATION** extracts
  both E675 source families and verifies original Wine readers and prior owners.
- [x] **ROMDATA-01-EUR-REMAINING-COMPACT-OBJ-PUBLICATION** extracts the
  E677 source families and verifies original Wine readers and prior owners.
- [x] **ROMDATA-01-EUR-M4A-CONDITIONAL-NOTE-VIEW-PUBLICATION:** publish
  the uncovered conditional note-byte sources and verify original Wine
  readers, host access and preservation of prior owners.
