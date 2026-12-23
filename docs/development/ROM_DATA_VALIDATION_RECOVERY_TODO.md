# ROM data validation recovery checklist

Reviewed on November 4, 2026. This checklist tracks skipped validation reruns
and known gaps from recent ROM-data work. It supplements
[ROM_DATA_TODO](ROM_DATA_TODO.md); the original task IDs and accepted evidence
remain authoritative. It is not an exhaustive inventory of every unmigrated
ROM resource.

Only open items stay here. Tick an item and move it, verbatim, to
[ROM_DATA_VALIDATION_RECOVERY_CLOSED.md](ROM_DATA_VALIDATION_RECOVERY_CLOSED.md)
when it closes; items closed until 2026-12-02 are already there.

Current execution scope: **EUR, Windows executables under Wine, functional
checks**. Native Windows, Linux, USA and performance measurements have separate
deferred items below. A build PASS establishes compilation; a runtime PASS
requires executing the selected test and checking its result.

An unchecked regression item means the updated revision expectations have not
been verified by a recorded rerun. Earlier accepted versions remain accepted.
The evidence does not attribute every unchecked item to lack of disk space.

## Selecting a recovery

Use the [ROM-data progress rules](ROM_DATA_TODO.md#progress-rules) to choose
one authorized criterion. Before a build, replay or other expensive step,
record the deliverable, exact required evidence, risks and stopping condition.
Name the tested revision, path or filter and any missing prerequisite.

Check linked terminal results and protected inputs first. Reuse accepted proof
where the implementation, dependencies, inputs and assumptions still support
the selected claim. If a change invalidates that proof, run the smallest
sufficient affected regression set under the
[validation protocol](ROM_DATA_VALIDATION.md#risk-based-validation-for-new-work).
Keep the stated filter, ordinary-use, equivalence and lifecycle gates for each
selected item. Preserve known mismatches and resolve them before accepting the
affected criterion, regardless of the planned budget.

Stop when the selected criterion passes. Follow up on a concrete correctness
risk to that criterion or record an unavailable proof and its prerequisite.
Keep unproved broader coverage open and record optional leads in the
[optional investigation backlog](ROM_DATA_TODO.md#optional-investigation-backlog).
Honor existing pauses and ownership. Obtain authorization before resuming a
paused task, restarting interrupted work, changing shared Wine resources or
changing another agent's selected goal.

## Whole-bank extraction priority

- [ ] **ROMDATA-02-EUR-BRANCH-TIMED-SOUND-DECODED:** expose the added
  eight-byte records as editable fields with a verified lossless roundtrip.
- [ ] **ROMDATA-04-EUR-BRANCH-TIMED-SOUND-ORDINARY:** establish live selector
  bounds and other callers, then verify ordinary and translated playback.
- [ ] **ROMDATA-05-EUR-BRANCH-TIMED-SOUND-LINUX:** repeat the E699 source
  audit and affected publication and original reader checks on Linux.
- [ ] **ROMDATA-05-BRANCH-TIMED-SOUND-USA:** authenticate regional callers,
  record bounds and owners before USA validation.
- [ ] **ROMDATA-01-EUR-ADJACENT-HALFWORD-SELECTORS:** trace the upstream
  byte at `0541d0` and all writers and aliases of the UI selector. E698
  shows that zero can narrow to 255 after subtraction, and `056cec` reads
  a byte where related paths read halfwords. Establish live bounds before
  claiming the 212-byte candidate rooted at `6e9cb6`.
- [ ] **ROMDATA-05-EUR-ADJACENT-HALFWORD-LINUX:** repeat the E698 original
  instruction checks and any resulting runtime validation on Linux.
- [ ] **ROMDATA-05-ADJACENT-HALFWORD-USA:** authenticate regional selectors
  and table bounds before USA validation.
- [ ] **ROMDATA-02-EUR-SINGLE-EFFECT-GROUPS-DECODED:** expose the ten
  four-byte elements as editable fields with a verified lossless roundtrip.
- [ ] **ROMDATA-04-EUR-SINGLE-EFFECT-GROUPS-ORDINARY:** establish indirect
  caller and live scene domains, then verify ordinary and translated paths.
- [ ] **ROMDATA-05-EUR-SINGLE-EFFECT-GROUPS-LINUX:** repeat the E696 source
  audit and affected publication and original reader checks on Linux.
- [ ] **ROMDATA-05-SINGLE-EFFECT-GROUPS-USA:** authenticate regional callers,
  source bounds and owners before USA validation.
- [ ] **ROMDATA-01-EUR-SIX-OBJ-CENSUS:** recover the E613 source receipt
  when the target filesystem is available and reconcile all remaining producer
  calls with E681's independently verified six-call subset.
- [ ] **ROMDATA-02-EUR-SIX-OBJ-DECODED:** expose the eight descriptor rows
  as editable fields with a verified lossless roundtrip.
- [ ] **ROMDATA-04-EUR-SIX-OBJ-ORDINARY:** establish live selector domains,
  RAM descriptor provenance and ordinary and translated paths.
- [ ] **ROMDATA-05-EUR-SIX-OBJ-LINUX:** repeat the E681 source audit and the
  affected publication and original reader checks on Linux.
- [ ] **ROMDATA-05-SIX-OBJ-USA:** authenticate regional producer paths,
  descriptor bounds and child-bank ownership before USA validation.
- [ ] **ROMDATA-02-EUR-LINK-STRINGS-DECODED:** expose the protocol strings
  as editable values with their aligned source bytes preserved losslessly.
- [ ] **ROMDATA-04-EUR-LINK-STRINGS-ORDINARY:** establish live link-session
  and indirect caller domains, then verify ordinary and translated paths.
- [ ] **ROMDATA-05-EUR-LINK-STRINGS-LINUX:** repeat the E693 source audit and
  the affected publication and original reader checks on Linux.
- [ ] **ROMDATA-05-LINK-STRINGS-USA:** authenticate regional callers, source
  bounds and owners before USA validation.
- [ ] **ROMDATA-02-EUR-EFFECT-TABLE-DECODED:** expose the four-byte records
  and scanline runs as editable fields with a verified lossless roundtrip.
- [ ] **ROMDATA-04-EUR-EFFECT-TABLE-SOURCES-ORDINARY:** establish live scene
  and indirect caller domains, then verify ordinary and translated paths.
- [ ] **ROMDATA-05-EUR-EFFECT-TABLE-SOURCES-LINUX:** repeat the E691 source
  audit and E692 publication and original reader checks.
- [ ] **ROMDATA-05-EFFECT-TABLE-SOURCES-USA:** authenticate regional callers,
  source bounds and owners before USA validation.
- [ ] **ROMDATA-04-EUR-BRANCH-PALETTES-ORDINARY:** establish live scene and
  branch producers for the E689 programs and verify translated execution.
- [ ] **ROMDATA-05-EUR-BRANCH-PALETTES-LINUX:** repeat the E689 source audit
  and E690 typed publication and original reader checks.
- [ ] **ROMDATA-05-BRANCH-PALETTES-USA:** authenticate regional producer
  branches, program shapes and ownership before USA validation.
- [ ] **ROMDATA-04-EUR-EFFECT-GROUP-SOURCES-ORDINARY:** establish live selector
  domains and exercise the group callback in ordinary and translated scenes.
  Keep indices outside the two physical selector slots on their original path.
- [ ] **ROMDATA-05-EUR-EFFECT-GROUP-SOURCES-LINUX:** repeat the E687 ownership
  audit and E688 publication and original reader checks.
- [ ] **ROMDATA-05-EFFECT-GROUP-SOURCES-USA:** authenticate the regional
  readers, source bounds and owners before USA validation.
- [ ] **ROMDATA-04-EUR-EFFECT-PARAMETER-SOURCES-ORDINARY:** establish live
  producer domains, exercise the bit-7 path in ordinary and translated
  execution, and investigate the other branches of `080e0af4`.
- [ ] **ROMDATA-05-EUR-EFFECT-PARAMETER-SOURCES-LINUX:** repeat the E685
  ownership audit and E686 publication and original reader checks.
- [ ] **ROMDATA-05-EFFECT-PARAMETER-SOURCES-USA:** authenticate the regional
  readers, source bounds and owners before USA validation.
- [ ] **ROMDATA-04-EUR-BACKGROUND-EFFECT-GRAPHICS-ORDINARY:** identify
  the live message producer, establish the selector domain, and
  verify ordinary and generated execution for the two transfer paths.
- [ ] **ROMDATA-05-EUR-BACKGROUND-EFFECT-GRAPHICS-LINUX:** repeat the E605
  reader and ownership check on the native Linux CLI. Repeat the E606
  original queue transfers, predecessor and CLI lifecycle.
- [ ] **ROMDATA-05-BACKGROUND-EFFECT-GRAPHICS-USA:** authenticate
  corresponding descriptors, data extents and original consumers before
  repeating the runtime proof for USA. Native Windows remains separate.
- [ ] **ROMDATA-04-EUR-LOCALIZED-OBJ-ANIMATION-ORDINARY:** trace the live
  mode and selector producers and verify ordinary and generated execution,
  including the associated per-language graphics archive and layout.
- [ ] **ROMDATA-05-EUR-LOCALIZED-OBJ-ANIMATION-BANKS-LINUX:** repeat the
  E607 source audit and the affected publication and original reader
  checks on native Linux.
- [ ] **ROMDATA-05-LOCALIZED-OBJ-ANIMATION-BANKS-USA:** authenticate
  the regional directories, graphics inputs and reader paths before
  verifying runtime behavior on USA. Native Windows remains separate.
- [ ] **ROMDATA-04-EUR-BACKGROUND-SCREEN-BANKS-ORDINARY:** trace the
  parent selector's live producer and exercise the ordinary scene and
  translated execution. Identify any separate consumer for the 74-byte
  physical row, and verify the source of the two flagged tile 1023 cells.
- [ ] **ROMDATA-05-EUR-BACKGROUND-SCREEN-BANKS-LINUX:** repeat the E609
  source audit and the affected publication and original reader checks.
- [ ] **ROMDATA-05-BACKGROUND-SCREEN-BANKS-USA:** authenticate regional
  pointers, sizes and readers before verifying USA behavior. Native
  Windows remains separate.

- [ ] **ROMDATA-04-EUR-M4A-TRACK-TAILS-ORDINARY:** the normal backward jumps
  bypass the suffixes. Require an independent live cursor producer before
  attempting ordinary playback or a translated read. Keep the extra FINE at
  `36fd2c` outside ownership without a separate consumer.
- [ ] **ROMDATA-05-EUR-M4A-TRACK-TAILS-LINUX:** repeat the E683 reader and
  ownership proof and E684 lifecycle and interpreter/MP2K checks on Linux.
- [ ] **ROMDATA-05-STAGE-INPUTS-LINUX:** run the host regression in
  `scripts/tests/test_build_inputs.py` for Cargo directory watches, newly
  discovered files and directories outside the protected crate tree.
  Include the RGB backdrop assertion in the next native test build.
- [ ] **ROMDATA-05-M4A-TRACK-TAILS-USA:** establish the regional track roots,
  jump targets, command grammar, extents and ownership before testing USA.
  Native Windows remains separate.
- [ ] **ROMDATA-01-EUR-M4A-KEYMAP-RHYTHM-REMAINDER:** establish physical
  key bounds from the biased table pointers and the original note
  reader. Resolve the rhythm tone's key layout and check for wave
  references outside the four physical arrays.
- [ ] **ROMDATA-04-EUR-M4A-CONDITIONAL-NOTE-VIEW-ORDINARY:** establish live
  note and keymap producers and verify ordinary playback and translated paths.
- [ ] **ROMDATA-05-EUR-M4A-CONDITIONAL-NOTE-VIEW-LINUX:** verify the source
  audit, affected publication and original and host readers on Linux.
  E680 Linux unit `nhj43ayt` (4 December 2026) passes the publication and
  the original and host readers; the E679 source audit `cttdyl0d` remains.
- [ ] **ROMDATA-05-M4A-CONDITIONAL-NOTE-VIEW-USA:** authenticate the
  regional sources and readers before verifying USA behavior.
- [ ] **ROMDATA-04-EUR-PHYSICAL-AUDIO-BANKS-ORDINARY:** reach the newly
  owned programs through original sequence or live producers and
  verify ordinary playback and translated execution.
- [ ] **ROMDATA-05-EUR-PHYSICAL-AUDIO-BANKS-LINUX:** repeat E611 and the
  affected managed publication, original reader and host checks.
- [ ] **ROMDATA-05-PHYSICAL-AUDIO-BANKS-USA:** authenticate regional
  bank and wave extents before runtime verification. Native Windows
  remains separate.

- [ ] **ROMDATA-01-EUR-PHYSICAL-COMPACT-OBJ-REMAINING-PRODUCERS:** resolve
  pointer/index/count ancestry for the 33 additional calls to
  `080d9ba8`, including the shared tables at `39aa24` and `39aa80`.
  Check other consumers and descriptor aliases against the E613
  complete physical bank ranges.
- [ ] **ROMDATA-04-EUR-PHYSICAL-COMPACT-OBJ-ORDINARY:** identify live
  selectors and compare ordinary scenes and translated execution for
  both sequence widths. Keep dynamic selectors at their original
  bounds and preserve overlapping host-renderer owners.
- [ ] **ROMDATA-05-EUR-PHYSICAL-COMPACT-OBJ-LINUX:** repeat E613 and
  the affected publication and original reader checks.
- [ ] **ROMDATA-05-PHYSICAL-COMPACT-OBJ-USA:** authenticate regional
  pointers and both sequence forms before runtime verification.
  Native Windows remains separate.
- [ ] **ROMDATA-04-EUR-PARALLEL-SCREEN-UPDATE-ORDINARY:** locate an
  ordinary trigger for each callback and verify the affected scene and
  translated execution. Clarify reachability of slot 8 outside the
  24 original grid rows.
- [ ] **ROMDATA-05-EUR-PARALLEL-SCREEN-UPDATE-LINUX:** repeat the
  affected original-reader, attachment and publication checks on Linux.
- [ ] **ROMDATA-05-PARALLEL-SCREEN-UPDATE-USA:** authenticate regional
  readers, both banks and terminal aliases before testing USA.
  Native Windows remains separate.
- [ ] **ROMDATA-01-EUR-POST-TRANSFER-TILE-REGION:** identify the producer
  and bounds of `897ad4..898a40`, between BG transfer tile block 33 and
  the first unit OBJ pose. E617 traced the two original unit-pixel
  readers and resolved all 27,257 frames in the physical sequence
  directory to addresses at or above `898a40`. The mirrored word at
  `0d20fc` is a Thumb load and shift. The relative word in BG
  descriptor 19 contains selectors. Resume with a real read into the
  interval and its original load PC, or a DMA source, count and writer.
  [Evidence](../rom_data_graphics.md#e617-european-post-transfer-source-investigation).
- [ ] **ROMDATA-04-EUR-COUNTED-EFFECT-TABLES-ORDINARY:** establish
  ordinary triggers, selector producers, clipped variants and
  translated execution in the relevant scenes.
- [ ] **ROMDATA-05-EUR-COUNTED-EFFECT-TABLES-LINUX:** repeat the
  publication, attachment and affected reader checks on Linux.
- [ ] **ROMDATA-05-COUNTED-EFFECT-TABLES-USA:** authenticate the
  regional roots, count domains and bounds before USA verification.
  Native Windows remains separate.
- [ ] **ROMDATA-04-EUR-GROUPED-SELECTION-TABLES-ORDINARY:** establish
  live mission tokens, equipment and pool producers in the original
  gameplay and translated paths. Check other index domains.
- [ ] **ROMDATA-05-EUR-GROUPED-SELECTION-TABLES-LINUX:** repeat the
  selected publication, attachment and reader checks on Linux.
- [ ] **ROMDATA-05-GROUPED-SELECTION-TABLES-USA:** authenticate the
  regional tables and callers before USA validation. Native Windows
  remains separate.
- [ ] **ROMDATA-04-EUR-FIXED-SCREEN-MAPS-ORDINARY:** identify ordinary
  scene triggers and verify the associated live language cases and
  translated readers. Establish a separate consumer for the eight bytes
  after `6df496` before adding any ownership there.
- [ ] **ROMDATA-05-EUR-FIXED-SCREEN-MAPS-LINUX:** repeat the selected
  publication, attachment and map reader checks on Linux.
- [ ] **ROMDATA-05-FIXED-SCREEN-MAPS-USA:** authenticate the regional
  maps, counts and callers before USA validation. Native Windows remains
  separate.
- [ ] **ROMDATA-04-EUR-3980C0-LAYOUT-BANK-ORDINARY:** select each
  language at startup and verify the relevant scenes. Establish producer
  domains, translated readers and the remaining indirect callers.
- [ ] **ROMDATA-05-EUR-3980C0-LAYOUT-BANK-LINUX:** repeat the selected
  publication, attachment and layout reader checks on Linux.
- [ ] **ROMDATA-05-3980C0-LAYOUT-BANK-USA:** authenticate the regional
  layouts and caller limits before USA validation. Native Windows remains
  separate.
- [ ] **ROMDATA-04-EUR-DIRECT-RECTANGLE-DIRECTORY-ORDINARY:** trace
  the live task selector, triggers, higher-row consumers and translated
  execution.
- [ ] **ROMDATA-05-EUR-DIRECT-RECTANGLE-DIRECTORY-LINUX:** repeat the
  selected publication, attachment and rectangle reader checks on Linux.
- [ ] **ROMDATA-05-DIRECT-RECTANGLE-DIRECTORY-USA:** authenticate the
  regional directory, extents and callers before USA validation. Native
  Windows remains separate.
- [ ] **ROMDATA-04-EUR-DIRECT-RECTANGLE-BANK-ORDINARY** requires a
  confirmed ordinary path to the new reads, wider producer and selector
  domains, and translated execution. The E601 counted producer retains
  its existing ordinary and RAM-built input criteria.
- [ ] **ROMDATA-05-EUR-DIRECT-RECTANGLE-BANK-LINUX** repeats the
  selected publication, attachment and original row copy checks on Linux.
- [ ] **ROMDATA-05-DIRECT-RECTANGLE-BANK-USA** authenticates the
  regional source extents and callers before verification. Native Windows
  remains open.
- [ ] **ROMDATA-04-EUR-B543A8-TILEMAP-BANK-ORDINARY:** trace the live
  index producer at task offset `620` and confirm ordinary triggers,
  the stored-language branch and translated readers.
- [ ] **ROMDATA-05-EUR-B543A8-TILEMAP-BANK-LINUX:** repeat the selected
  publication, attachment and original copier checks on Linux.
- [ ] **ROMDATA-05-B543A8-TILEMAP-BANK-USA:** authenticate the regional
  tables, extents and caller domains before USA validation. Native
  Windows remains separate.
- [ ] **ROMDATA-04-EUR-MAP-HEIGHT-DIGITS-ORDINARY:** establish the
  live height domain and triggers for the remaining glyphs. Verify
  ordinary scenes and translated execution.
- [ ] **ROMDATA-05-EUR-MAP-HEIGHT-DIGITS-LINUX:** repeat the selected
  publication, attachment and reader checks on Linux.
- [ ] **ROMDATA-05-MAP-HEIGHT-DIGITS-USA:** authenticate the regional
  glyph allocation and callers before USA validation. Native Windows
  remains separate.
- [ ] **ROMDATA-04-EUR-3BA358-QUEUED-MAPS-ORDINARY:** establish the live
  row domain at task offset 16, original scenes and translated readers.
- [ ] **ROMDATA-05-EUR-3BA358-QUEUED-MAPS-LINUX:** repeat the selected
  publication, attachment and queue checks on Linux.
- [ ] **ROMDATA-05-3BA358-QUEUED-MAPS-USA:** authenticate the regional
  maps and callers before USA validation. Native Windows remains separate.
- [ ] **ROMDATA-01-EUR-TILEMAP-3B53FC-BANK** still requires the wider
  inventory of derived and indirect source operands. E639 identifies
  `3b58ac..3b5acc` as the attribute table paired with the 1,080 tiles
  of the following indexed archive. Identify its original consumer.
- [ ] **ROMDATA-04-EUR-TILEMAP-3B53FC-BANK-ORDINARY** requires the
  ordinary screen trigger, original transfer path and translated use.
- [ ] **ROMDATA-05-EUR-TILEMAP-3B53FC-BANK-LINUX** repeats the selected
  publication, attachment and original copy on native Linux.
- [ ] **ROMDATA-05-TILEMAP-3B53FC-BANK-USA** requires authenticating the
  regional source and consumer before validation. Native Windows remains open.
- [ ] **ROMDATA-01-EUR-493C05-PRE-FONT-REGION** requires an original
  source root and extent. The e373 audit ranks `493c05..4954dc` as a
  6,359-byte nonuniform gap adjoining the font base. Repeated `bb` and
  `cc` values account for 6,350 bytes. Classification requires a reader.
- [ ] **ROMDATA-04-EUR-SAVE-CRC32-BANK-ORDINARY** requires an ordinary
  save and load round trip on a protected scratch copy and translated
  execution where applicable.
- [ ] **ROMDATA-05-EUR-SAVE-CRC32-BANK-LINUX** repeats the selected
  checks on native Linux.
- [ ] **ROMDATA-05-SAVE-CRC32-BANK-USA** requires authenticating the
  regional lookup and callers before testing USA. Native Windows remains open.
- [ ] **ROMDATA-01-EUR-PRE-EFFECT-TILE-REGION** requires an original
  source and extent for `d6abc6..d6b4c8`. E645 records 2,270 occurrences
  of byte `88` in the 2,306-byte interval adjoining the E605 bank.
- [ ] **ROMDATA-04-EUR-SCREEN-EFFECT-MOTION-ORDINARY** requires the
  ordinary triggers and task timing, including the second sprite
  selector domain, and translated consumer checks.
- [ ] **ROMDATA-05-EUR-SCREEN-EFFECT-MOTION-LINUX** repeats the selected
  publication, attachment and original reader checks on native Linux.
- [ ] **ROMDATA-05-SCREEN-EFFECT-MOTION-USA** requires authenticating
  the regional source arrays and readers. Native Windows remains open.
- [ ] **ROMDATA-04-EUR-INLINE-UI-TEXT-ORDINARY** connects the first-entry
  or title Language publisher to representative rendered screens in
  this bank, with translated reads where applicable. Reuse the
  [verified language publication](../rom_data_obj.md#bounded-eur-language-byte-writer-inventory).
- [ ] **ROMDATA-05-EUR-INLINE-UI-TEXT-LINUX** repeats the selected
  publication, attachment and original reader checks on native Linux.
- [ ] **ROMDATA-05-INLINE-UI-TEXT-USA** requires authenticating the
  regional resources and readers. Native Windows remains open.
- [ ] **ROMDATA-04-EUR-PHYSICAL-UNIT-OBJ-BANK-ORDINARY:** establish
  naturally produced sprite, action and part selections. Verify
  affected ordinary and translated execution.
- [ ] **ROMDATA-05-EUR-PHYSICAL-UNIT-OBJ-BANK-LINUX:** run the selected
  publication, attachment and original-reader checks on native Linux.
- [ ] **ROMDATA-05-PHYSICAL-UNIT-OBJ-BANK-USA:** authenticate the
  regional directory, allocations and consumers before USA validation.
  Native Windows remains separate.
- [ ] **ROMDATA-04-EUR-B8-SCREEN-PALETTE-BANK-ORDINARY:** establish the
  ordinary screen triggers, scheduled color updates and translated readers.
- [ ] **ROMDATA-05-EUR-B8-SCREEN-PALETTE-BANK-LINUX:** repeat the selected
  publication, attachment and palette copies on native Linux.
- [ ] **ROMDATA-05-B8-SCREEN-PALETTE-BANK-USA:** authenticate the regional
  banks and consumers before USA validation. Native Windows is pending.
- [ ] **ROMDATA-04-EUR-INDEXED-TILE-ATTRIBUTES-ORDINARY:** establish
  ordinary consumer paths, including the startup language choice,
  and verify translated execution.
- [ ] **ROMDATA-05-EUR-INDEXED-TILE-ATTRIBUTES-LINUX:** repeat the
  selected publication, attachment and getters on native Linux.
- [ ] **ROMDATA-05-INDEXED-TILE-ATTRIBUTES-USA:** authenticate regional
  tables and consumers before USA validation. Native Windows is pending.
- [ ] **ROMDATA-04-EUR-SCREEN-CURVE-BANK-ORDINARY:** prove the
  screen triggers, second controller's scheduler order with palette
  task `b48ef4`, and translated execution. Find any reader of the
  adjacent `3a808c..3a80c8` interval before assigning it an owner.
- [ ] **ROMDATA-05-EUR-SCREEN-CURVE-BANK-LINUX:** repeat the selected
  publication, attachment and curve checks on native Linux.
- [ ] **ROMDATA-05-SCREEN-CURVE-BANK-USA:** authenticate the regional
  banks and readers before USA validation. Native Windows is pending.
- [ ] **ROMDATA-01-EUR-QUEUED-MAP-PRODUCERS:** the aligned branch
  census identifies 39 direct calls to `08000be4`. E653 bounds three
  source matrices, identifies eight task-buffer paths and traces
  `12fb0a` to a map pointer in the existing background-effect descriptor.
  E655 traces the 32-row `006622` transfer to allocated staging RAM.
  The 15 other ancestry leads are `02e1e2`, `02e258`, `02e2a2`,
  `02e2c8`, `051e12`, `052202`, `052302`, `12bf56`, `12d490`,
  `12d4c4`, `12d540`, `12d570`, `12d5d2`, `12d604` and `12d638`.
  Trace their source values and row domains to original writers.
- [ ] **ROMDATA-04-EUR-QUEUED-GRID-SHAPES** publishes the complete
  table and its three literals. Verify the original allocation,
  render dimensions and both queue paths with altered backing.
- [ ] **ROMDATA-01-EUR-QUEUED-GRID-DESCRIPTORS** identifies the live
  source at the E588 event-zero callback and the flags and immutable
  inputs feeding the staging buffer. Verify ordinary and translated
  paths after establishing the producer and bounds.
- [ ] **ROMDATA-05-EUR-QUEUED-GRID-SHAPES-LINUX** repeats the source
  and ownership checks. Repeat the affected runtime checks when ready.
- [ ] **ROMDATA-05-QUEUED-GRID-SHAPES-USA** authenticates the regional
  table and readers before testing. Native Windows remains open.
- [ ] **ROMDATA-04-EUR-MENU-SELECTION-BANKS-ORDINARY** establishes
  the live producers and index domains for the matching, entry,
  special-label and numeric paths. Verify ordinary and translated
  execution from the actual menus.
- [ ] **ROMDATA-05-EUR-MENU-SELECTION-BANKS-LINUX** repeats the
  source check and affected original-reader and CLI tests.
- [ ] **ROMDATA-05-MENU-SELECTION-BANKS-USA** authenticates the
  regional bank and original readers before testing. Native Windows
  remains open.
- [ ] **ROMDATA-04-EUR-WORLD-MAP-LABEL-TABLES-ORDINARY** traces
  live context identity and the writer of the first reader's view
  byte at `0x8c`. Exercise ordinary and translated paths through
  label decoding, placement and drawing.
- [ ] **ROMDATA-05-EUR-WORLD-MAP-LABEL-TABLES-LINUX** repeats the
  source proof and affected runtime checks on Linux.
- [ ] **ROMDATA-05-WORLD-MAP-LABEL-TABLES-USA** authenticates the
  regional tables and readers before testing. Native Windows stays open.
- [ ] **ROMDATA-04-EUR-FLASH-AND-DIVISION-ORDINARY** verifies the
  actual startup device path, physical save compatibility, timer
  phase writers, Load/Undo and translated division callers.
- [ ] **ROMDATA-05-EUR-FLASH-AND-DIVISION-LINUX** repeats the source
  check and affected attachment, Flash and arithmetic checks.
- [ ] **ROMDATA-05-FLASH-AND-DIVISION-USA** authenticates the regional
  descriptors, helper and tables. Native Windows stays open.
- [ ] **ROMDATA-04-EUR-LOCALIZED-TEXT-ID-TABLE-ORDINARY** verifies
  the actual selected contexts, live index domains, rendering and
  translated dispatch. Obtain producer evidence for the neighboring
  `6e9cb6` candidate before extending the source.
- [ ] **ROMDATA-05-EUR-LOCALIZED-TEXT-ID-TABLE-LINUX** repeats
  affected source, catalog and publication checks.
- [ ] **ROMDATA-05-LOCALIZED-TEXT-ID-TABLE-USA** authenticates the
  regional bank and original readers before testing. Native Windows
  stays open.
- [ ] **ROMDATA-04-EUR-COMPACT-OBJ-SETUP-BANK-ORDINARY** verifies
  both original callers' live selector domains, complete scheduling,
  rendering and translated execution.
- [ ] **ROMDATA-05-EUR-COMPACT-OBJ-SETUP-BANK-LINUX** repeats the
  source, publication and affected reader checks on native Linux.
- [ ] **ROMDATA-05-COMPACT-OBJ-SETUP-BANK-USA** authenticates the
  regional setups and linked banks before testing. Native Windows
  remains open.
- [ ] **ROMDATA-04-EUR-INDEXED-COMPACT-OBJ-BANK-ORDINARY** establishes
  live selector domains, complete scheduling, rendering and translated
  execution for both original callers.
- [ ] **ROMDATA-05-EUR-INDEXED-COMPACT-OBJ-BANK-LINUX** repeats the
  source, publication and affected reader checks on native Linux.
- [ ] **ROMDATA-05-INDEXED-COMPACT-OBJ-BANK-USA** authenticates the
  regional descriptor tables, banks and readers. Native Windows is
  also pending.
- [ ] **ROMDATA-04-EUR-FIVE-SLOT-COMPACT-OBJ-ORDINARY** establishes live
  producers, index domains, ordinary use and translated execution.
- [ ] **ROMDATA-05-EUR-FIVE-SLOT-COMPACT-OBJ-LINUX** verifies the source,
  publication and affected readers on native Linux.
- [ ] **ROMDATA-05-FIVE-SLOT-COMPACT-OBJ-USA** authenticates regional
  sources and readers. Native Windows also remains open.
- [ ] **ROMDATA-04-EUR-SHARED-INDEXED-COMPACT-OBJ-ORDINARY** establishes
  live producers, index domains, ordinary use and translated execution.
- [ ] **ROMDATA-05-EUR-SHARED-INDEXED-COMPACT-OBJ-LINUX** verifies the
  source, publication and affected readers on native Linux.
- [ ] **ROMDATA-05-SHARED-INDEXED-COMPACT-OBJ-USA** authenticates regional
  sources and readers. Native Windows also remains open.
- [ ] **ROMDATA-04-EUR-REMAINING-COMPACT-OBJ-ORDINARY** establishes live
  producers, index domains, ordinary use and translated execution.
- [ ] **ROMDATA-05-EUR-REMAINING-COMPACT-OBJ-LINUX** verifies source,
  publication and affected readers on native Linux.
- [ ] **ROMDATA-05-REMAINING-COMPACT-OBJ-USA** authenticates regional
  sources and readers. Native Windows also remains open.
- [ ] **ROMDATA-04-EUR-INDEXED-PAIR-MEMBERSHIP-TABLES-ORDINARY**
  establishes live index domains, field meaning and ordinary and
  translated execution.
- [ ] **ROMDATA-05-EUR-INDEXED-PAIR-MEMBERSHIP-TABLES-LINUX** repeats
  the source, publication and affected reader checks on native Linux.
- [ ] **ROMDATA-05-INDEXED-PAIR-MEMBERSHIP-TABLES-USA** authenticates
  regional sources and readers. Native Windows also remains open.
- [x] **ROMDATA-04-EUR-CONFIGURATION-CALLBACK-SOURCES** publishes and
  verifies the E671 sources and existing OBJ aliases on Wine.
  [Evidence](../rom_data_gameplay.md#e672-european-configuration-and-callback-runtime).
- [ ] **ROMDATA-04-EUR-CONFIGURATION-CALLBACK-ORDINARY** establishes
  live producers and index domains, ordinary use and translated execution.
- [ ] **ROMDATA-05-EUR-CONFIGURATION-CALLBACK-LINUX** verifies source
  publication, reader behavior and previous owners on native Linux.
- [ ] **ROMDATA-05-CONFIGURATION-CALLBACK-USA** authenticates the regional
  sources and readers. Native Windows also remains open.
- [x] **ROMDATA-01-EUR-6E87FE-BANK** E670 bounds seven 58-byte rows,
  the builder `0cf994` and the producers of `02001f6a` (0..6) and
  serves them in `e387-d386` ([evidence](../rom_data_gameplay.md#e670-european-tiered-draw-rows)).
- [ ] **ROMDATA-04-EUR-TIERED-DRAW-ROWS-ORDINARY** reaches the builder
  through the story-flag producer in ordinary gameplay and translated
  execution, and checks save-restored values of `02001f6a`.
- [ ] **ROMDATA-05-EUR-TIERED-DRAW-ROWS-LINUX** repeats the source,
  publication and builder checks on native Linux. Restore the e386
  predecessor dataset first: `python3 scripts/cold_storage.py --root
  stage/e669-validation/staging restore
  target/validation/units/e669-e386-stage-x3b92doh/work/resources`.
- [ ] **ROMDATA-05-TIERED-DRAW-ROWS-USA** authenticates the regional
  rows, literals and producers. Native Windows also remains open.
- [ ] **ROMDATA-04-EUR-QUEUED-MATRIX-SOURCES-ORDINARY** requires
  reachable language, task and copy paths in gameplay and translated
  execution, including the staging before the seven-row DMA.
- [ ] **ROMDATA-05-EUR-QUEUED-MATRIX-SOURCES-LINUX** repeats publication,
  predecessor attachment and the original copy checks on Linux.
- [ ] **ROMDATA-05-QUEUED-MATRIX-SOURCES-USA** first authenticates the
  regional sources and reader domains. Native Windows remains open.
- [ ] **ROMDATA-01-EUR-CARTRIDGE-TAIL-SOURCES:** establish an original
  consumer for `fe0000..fe4000` and classify the vector and other code
  before assigning any resource ownership. The apparent entry pointers
  at `169273` and `2de54c` lie within PCM samples. Resolve the pointer
  area at `fff000` independently before adding a resource. E653 finds
  aligned address-shaped values for the high-tail leads in existing
  PCM, packet and transfer payloads. Original pointer fields remain
  unverified.

- [ ] **ROMDATA-04-EUR-TWO-WORD-INITIALIZERS-ORDINARY:** establish ordinary
  entry and downstream meaning; classify other load/store patterns and
  indirect consumers before extending the family. The E546 bounded
  consecutive word-load/stack-store census `o5m6ysfv` finds only the same
  16 owned E545 patterns. E547 `nowdl2c0` finds no reads of the E543–E545
  new spans in six retained selected-reader scene windows.
- [ ] **ROMDATA-05-EUR-TWO-WORD-INITIALIZERS-LINUX:** repeat E545
  publication, predecessor attachment, original readers and boundary
  checks on Linux.
- [ ] **ROMDATA-05-TWO-WORD-INITIALIZERS-USA:** authenticate regional
  pairs and readers before USA validation; native Windows remains pending.
- [ ] **ROMDATA-04-EUR-INITIALIZER-COPY-VARIANTS-REVISION-FIXTURE:** update
  the E544 test's pinned current and predecessor revisions after e337 before
  rerunning it. Its accepted e336 result remains valid.

- [ ] **ROMDATA-04-EUR-INITIALIZER-COPY-VARIANTS-ORDINARY:** establish
  ordinary entry and downstream semantics; investigate other base/register
  patterns and indirect copies before extending the census.
- [ ] **ROMDATA-05-EUR-INITIALIZER-COPY-VARIANTS-LINUX:** repeat E544
  publication, predecessor attachment, copy and boundary checks on Linux.
- [ ] **ROMDATA-05-INITIALIZER-COPY-VARIANTS-USA:** authenticate regional
  source arrays and readers before USA validation; native Windows is pending.
- [ ] **ROMDATA-04-EUR-INITIALIZER-COPY-BANK-REVISION-FIXTURE:** update the
  E543 test's pinned current and predecessor revisions after e337 before
  rerunning it. Its accepted e335 result remains valid.

- [ ] **ROMDATA-04-EUR-INITIALIZER-COPY-BANK-ORDINARY:** establish ordinary
  entry and downstream interpretation for the copied arrays. Classify other
  register patterns and indirect consumers before extending the census.
- [ ] **ROMDATA-05-EUR-INITIALIZER-COPY-BANK-LINUX:** repeat E543 publication,
  predecessor attachment, original copies and boundary checks on Linux.
- [ ] **ROMDATA-05-INITIALIZER-COPY-BANK-USA:** authenticate regional source
  arrays and original readers before USA checks; native Windows remains open.
- [ ] **ROMDATA-04-EUR-TIMED-SOUND-BANKS-REVISION-FIXTURE:** update the E539
  test's pinned current revision and predecessor after the e337 change before
  rerunning it. Its accepted e334 result remains valid.

- [ ] **ROMDATA-04-EUR-BIOS-LZ77-VRAM-ORDINARY:** identify the ordinary scene
  that reaches `08039d4e`. Verify its live destination structure,
  translated dispatch, real-BIOS source reads and ordinary invocation of
  the neighboring E513 halfword bank.
- [ ] **ROMDATA-05-EUR-BIOS-LZ77-VRAM-BANK-LINUX:** run the E510 preparation,
  predecessor attachment and original VRAM transfer check on native Linux.
- [ ] **ROMDATA-05-BIOS-LZ77-VRAM-BANK-USA:** authenticate the original USA
  bank streams and callers before validation. Native Windows remains a
  separate check.
- [ ] **ROMDATA-04-EUR-VRAM-HALFWORD-COPY-ORDINARY:** trace ordinary scene
  invocation, the stored language after startup, and the translated
  copy and selector paths. Verify other producers before extending the
  declared domain.
- [ ] **ROMDATA-05-EUR-VRAM-HALFWORD-COPY-LINUX:** run the E513 preparation,
  predecessor attachment and original copy check on native Linux.
- [ ] **ROMDATA-05-VRAM-HALFWORD-COPY-USA:** authenticate the equivalent USA
  source tables and callers before validation. Native Windows remains
  a separate deferred check.
- [ ] **ROMDATA-04-EUR-VRAM-PRELOAD-ORDINARY:** reach all three callers
  through normal startup and scene input. Verify live destinations,
  translated dispatch and original-BIOS reads.
- [ ] **ROMDATA-05-EUR-VRAM-PRELOAD-COPIES-LINUX:** repeat the E515
  preparation, predecessor attachment and CPUSet check on native Linux.
- [ ] **ROMDATA-05-VRAM-PRELOAD-COPIES-USA:** authenticate the equivalent
  USA payloads and callers before validation. Native Windows remains a
  separate deferred check.
- [ ] **ROMDATA-04-EUR-CPUFASTSET-DIRECT-LIVE:** establish ordinary
  and generated reads of the E604 control and destination words.
  Verify the affected original BIOS paths and other live operands.
- [ ] **ROMDATA-05-EUR-CPUFASTSET-DIRECT-LITERALS-LINUX:** repeat
  the E604 load, original call, boundary, attachment and CLI checks
  on native Linux.
- [ ] **ROMDATA-05-CPUFASTSET-DIRECT-LITERALS-USA:** authenticate the
  USA callers, literal words and copy and fill paths before runtime
  validation. Native Windows remains open.
- [ ] **ROMDATA-01-EUR-CPUFASTSET-REGISTER-SOURCES:** trace the 43
  register-fed source arguments and unresolved control domains through
  their original callers. Verify any new raw bank extents and
  distinguish stack fills and decoded scratch inputs.
  Indirect callers and inline SWIs remain open.
- [ ] **TARGET-REATTACH:** recover the external validation bind after the
  volume is writable and the prior target has no active consumers. The
  internal recovery workspace supports current Wine validation.
- [ ] **ROMDATA-01-EUR-CPUSET-1399-SURROUNDING-SOURCES:** the four
  row callers, adjoining CPUSet and declared six Color Mode banks
  have the E519 source proof. Investigate other selector writers,
  reachability of mode 3, indirect consumers and other uses of the
  76-byte and 232-byte gaps.
- [ ] **ROMDATA-04-EUR-ROW-PAIR-BANKS-ORDINARY:** verify ordinary
  entry for the row copies and all five paired-bank readers. Cover
  translated dispatch and original BIOS reads when those paths are
  selected.
- [ ] **ROMDATA-05-EUR-ROW-PAIR-BANKS-LINUX:** repeat the selected
  E520 publication and consumer checks on native Linux.
- [ ] **ROMDATA-05-ROW-PAIR-BANKS-USA:** authenticate the equivalent
  USA families and callers before validation. Native Windows remains
  a separate deferred check.
- [ ] **ROMDATA-04-EUR-TITLE-COLOR-MODE-COLD-ENTRY:** observe the clean-start
  transition from the E532 opening into the title input state. The fixed
  Start pulse in `cn6mxjpj` missed the main menu. Reuse E533 for the
  submenu proof and verify translated dispatch and original BIOS separately.
- [ ] **ROMDATA-05-EUR-TITLE-COLOR-MODE-CURSOR-LINUX:** repeat E533
  preparation, predecessor attachment and the ordinary cursor comparison on
  native Linux.
- [ ] **ROMDATA-05-TITLE-COLOR-MODE-CURSOR-USA:** authenticate the USA
  title table and readers before validation. Native Windows remains deferred.
- [ ] **ROMDATA-04-EUR-STARTUP-CALLBACK-DISPATCH:** extend E530 beyond
  ordinary slot 5 to the remaining selector and request branches. Verify
  affected translated and real-BIOS paths. Keep the cold installer evidence.
- [ ] **ROMDATA-04-EUR-TITLE-CALLBACK-ORDINARY:** verify E531 callbacks
  along ordinary state 1 and remaining title menu actions. Retain the
  E529 transfer and E532 opening proofs. Translated execution and original
  BIOS remain open.
- [ ] **ROMDATA-05-EUR-STARTUP-CALLBACK-TABLE-LINUX:** repeat the E528
  publication, predecessor attachment and cold installer comparison on
  native Linux, along with the E530 dispatcher, E531 callbacks and E532
  frontend opening and switch checks.
- [ ] **ROMDATA-05-STARTUP-CALLBACK-TABLE-USA:** authenticate the original
  USA installer, dispatcher and title frontend before validating their pools.
  Native Windows is deferred.
- [ ] **ROMDATA-04-EUR-CPUSET-1399-ORDINARY:** E527 and E529 prove both
  ordinary loader states in the EUR interpreter with BIOS HLE. Verify
  translated execution and original BIOS for both. Retain the E154 title
  language confirmation and the E526 post-confirmation observation. Trace
  other stored-choice writers when required.
- [ ] **ROMDATA-05-EUR-CPUSET-1399-BANKS-LINUX:** repeat the publication,
  predecessor and original transfer checks on native Linux.
- [ ] **ROMDATA-05-CPUSET-1399-BANKS-USA:** authenticate the USA loader
  routines and full source family before validation. Native Windows
  remains a separate deferred check.
- [ ] **ROMDATA-04-EUR-CPUSET-INITIALIZERS-ORDINARY:** reach the
  constructor and both state handlers through ordinary input. Confirm
  translated dispatch and original BIOS reads on the affected paths.
- [ ] **ROMDATA-01-EUR-CPUSET-INITIALIZER-FAMILIES:** identify readers
  for the three 28-byte peers of `3954f0` and resolve their roles
  before publication. E554 `kk_mzy8p` bounds all four records. The
  three peers remain unowned and seven retained Wine windows have
  zero overlapping reads. The interior address-shaped PCM word
  has zero bounded literal-load matches. Require a producer or
  independent original provenance.
  [Evidence](../rom_data_graphics.md#e554-european-constructor-peers-and-adjacent-signed-table).
- [ ] **ROMDATA-02-EUR-SIGNED-DELTA-DATASET-PUBLICATION:** verify
  the fresh CLI creation path on Wine with an empty resources root.
  Compare its manifest to the E555 candidate. E557 closed the
  retained-revision verification and ready-generation reuse checks.
- [ ] **ROMDATA-02-EUR-WORLD-NODE-DISPATCH-FRESH-PUBLICATION:** verify
  first creation from an empty resources root on Wine and compare the
  published e339 manifest with E558. E559 covers the ready path.
- [ ] **ROMDATA-02-EUR-WORLD-STATE-TASK-LITERALS-FRESH-PUBLICATION:**
  verify first creation from an empty resources root on Wine and compare
  the resulting manifest with E561. E562 covers the retained generation.
- [ ] **ROMDATA-04-EUR-WORLD-STATE-TASK-LITERALS-LIVE:** obtain an
  ordinary placement route and attribute the world-state task loads.
  Verify ordinary generated dispatch and original BIOS where applicable.
- [ ] **ROMDATA-05-EUR-WORLD-STATE-TASK-LITERALS-LINUX:** repeat the
  whole-bank runtime, attachment and boundary checks, and the E564
  generated load comparison on native Linux.
- [ ] **ROMDATA-05-WORLD-STATE-TASK-LITERALS-USA:** authenticate the
  USA task extent, switch and literal readers before regional validation.
- [ ] **ROMDATA-02-EUR-LITERAL-TEN-BYTE-STACK-COPIES-CLI.** Verify first
  e341 creation from an empty resource root on Wine and compare its
  manifest with E566. E567 covers verification and ready-generation reuse.
- [ ] **ROMDATA-04-EUR-LITERAL-TEN-BYTE-STACK-COPIES-OTHER.** Establish
  generated copies, ordinary routes, real BIOS and downstream
  semantics for the other callers. Trace other lengths, computed
  counts and indirect copy paths.
- [ ] **ROMDATA-05-EUR-LITERAL-TEN-BYTE-STACK-COPIES-LINUX.** Verify
  publication, predecessor attachment, original copies and boundaries
  on native Linux.
- [ ] **ROMDATA-05-LITERAL-TEN-BYTE-STACK-COPIES-USA.** Authenticate
  regional helper and source families before USA validation.
- [ ] **ROMDATA-01-EUR-BYTE-COPY-204-CONTEXT-LIVE.** Obtain a normal EUR
  recording spanning `0735b0` and a record selection in each mode. Trace
  the live arena and context slot, the writes to the selected index and
  the record data, including the alternate index at `0xc22`. Establish
  which paths prevent a copy with no active record. The seven retained
  Giza checkpoints have empty arena and context slots.
- [ ] **ROMDATA-01-EUR-BYTE-COPY-SCRATCH-RESTORES-LIVE.** Obtain normal
  recordings reaching the save and matching restore for each of the
  seven paths. Trace the live allocation and intervening slot writers.
  Prove that the preview paths use a fitting allocation and that the
  `067732`/`067830` caller slot still points to the matching context.
- [ ] **ROMDATA-01-EUR-BYTE-COPY-COUNTED-MESSAGE-PRODUCERS.** Obtain
  a normal positive-count event-zero invocation for each shape.
  Observe `08005a6c` with `r3` equal to `08005f5d` or `08006271`.
  Capture the source and count at message offsets `0x4` and `0x14`,
  the original predecessor and the last writer or producer. Establish
  the live count and source extent before selecting an extraction.
- [ ] **ROMDATA-01-EUR-BYTE-COPY-CACHED-OBJECT-LIVE.** Capture the
  normal `024718` and `033de0` paths, the pointer and extent at
  each initializer, and the cache and tail last writers before both
  copies. For `033e58`, trace the constructor and the last write
  to `[03002810] + 0xc08` before the `0x1bd0` clear. The
  `03264e` origin allocates only `0x0f68` bytes. Establish
  whether that object can reach the clear on a normal route.
- [ ] **ROMDATA-01-EUR-BYTE-COPY-INDEXED-EXCHANGE-LIVE.** Before
  `0c29d6` and `0c313e`, identify the live writer of context
  offset `0x204`, the metadata and item IDs, and the count and
  active allocation. Confirm both original zero-mode paths with
  intact bounds, including the three-copy exchange and its effects
  on all four bytes. Treat IDs outside the two catalog extents
  as a separate domain to observe.
- [ ] **ROMDATA-01-EUR-BYTE-COPY-FIVE-BYTE-LIST-LIVE.** At the
  original seed and projection, trace the live owner `+0x1c` and
  actor `+0x3c` alias, allocation identity, initial coordinates, both
  cursors and the last writes to the observed records. Capture the
  forward and reverse original paths in a representative scene,
  including generated dispatch and original BIOS when applicable.
- [ ] **ROMDATA-01-EUR-BYTE-COPY-STACK-PRODUCERS-LIVE.** Observe
  the last IWRAM writers, selected offset and signed result at the
  three scroll getter sites. Identify the palette program and command
  when the original `0d7f38` branch runs. Observe both values of task
  flag bit 1, the three stack pointers, copied buffer and palette stores.
  Capture original ordinary and generated paths and original BIOS when
  applicable. Trace other live or dynamically built programs separately.
- [ ] **ROMDATA-01-EUR-BYTE-COPY-DYNAMIC-POINTER-DOMAINS.** Trace the
  39 live source domains left by E574. Use the E583 plan and live
  checklist for the 14 copies of 204-byte records and the E586 plan
  and live checklist for the seven scratch restores.
  For 11 indirect 264-byte copies, resolve live writes and aliases of
  the context field and its shared slot at `030027f4`. Reuse E577 for
  the seven direct origins. Establish which preview allocation reaches
  the copy and the pointer list at `[0200f44c] + 0x20`. Reuse E580
  for the origins at `[0200f438] + 0x18`. Observe the live mode-2
  list entries, selected handles, aliases and last writer before the
  relay. Use the E588, E589 and E591 live prerequisites for the
  counted lists, cached-object copies and indexed exchanges.
  Use the E593 bank plan for the five-byte projection and its live
  checklist for the remaining aliases and last writers. Reuse E591 for
  the exchange stack copy and E595 for the scroll and palette producers.
- [ ] **ROMDATA-04-EUR-LITERAL-FIXED-BYTE-COPY-BANK-OTHER.** Trace
  indirect calls and ordinary consumers after the direct argument census.
  Verify generated dispatch and original BIOS when applicable.
- [ ] **ROMDATA-05-EUR-LITERAL-FIXED-BYTE-COPY-BANK-LINUX.** Verify
  publication, predecessor attachment, all 99 original copies, mirror
  boundaries and raw gaps on native Linux. Include all 53 E572 literal
  readers, its four copy paths and e342 predecessor attachment. Include
  the 85 E575 producer literal reads, mixed boundaries and e343 attachment.
  Include the 27 E578 shared-slot reads, boundaries and e344 attachment.
  Include both E581 switch tables, their guards, all ten producer
  loads, mixed boundaries, e345 attachment and e346 CLI publication.
  Include the 46 E584 context record loads, raw gap, mixed boundaries,
  e346 attachment and e347 CLI publication.
  Include the 22 E587 scratch restore support loads, raw gap, mixed
  boundaries, e347 attachment and e348 CLI publication.
  Verify the seven E586 scratch save/restore routes once the live
  allocation fixtures are available.
  Verify the two E588 counted message routes when the original
  upstream producers and fixtures are available.
  Include both E590 switch tables, the original guards, all
  33 literal readers, mixed boundaries, e348 attachment and
  e349 CLI publication. Verify the E589 routes once the live
  pointer and writer evidence is available.
  Include both E592 direction lists, both switch tables and their
  original guards, all 13 support loads, mixed boundaries, e349
  attachment and e350 CLI publication. Run both exchange routes
  when their live metadata inputs and buffer writers have been verified.
  Include the six E594 direction rows and both original readers,
  five switch destinations, both bypasses, 30 literal words, adjoining
  owners, e350 attachment and e351 CLI publication. Run the original
  list projection and reverse walk when the live route is available.
  Include all 15 E596 task and list literals, mixed mirror boundaries,
  e351 attachment and e352 CLI publication. Exercise the three scroll
  selectors and both original palette modes when the live fixtures are
  available.
- [ ] **ROMDATA-05-LITERAL-FIXED-BYTE-COPY-BANK-USA.** Authenticate
  the equivalent helper, original caller and producer patterns and
  their byte ranges first. Include the five-byte list producer,
  direction bank bounds, state dispatch, scroll and palette stack
  producers and palette list roots in the regional check.
- [ ] **ROMDATA-04-EUR-SIGNED-DELTA-TABLE-ORDINARY:** obtain a normal
  placement recording starting before world task stage 9 and retain
  the enabled region and the selected index. E556 found no mode 1 or
  stages 8–10 in 45 inspected snapshots. Verify actual reads at
  `080386ec` and the E558 inner table on a positive path. Check generated
  dispatch and original BIOS.
- [ ] **ROMDATA-05-EUR-SIGNED-DELTA-TABLE-LINUX:** repeat the dataset
  lifecycle, predecessor attachment and bounded original-reader proof
  on native Linux when selected.
- [ ] **ROMDATA-05-SIGNED-DELTA-TABLE-USA:** authenticate the regional
  reader, guard and full source table before validation. Native Windows
  remains a separate deferred check.
- [ ] **ROMDATA-05-EUR-WORLD-NODE-DISPATCH-LINUX:** repeat current and
  predecessor attachment, five targets, bypasses and draw-window reads
  on native Linux when selected.
- [ ] **ROMDATA-05-WORLD-NODE-DISPATCH-USA:** authenticate the corresponding
  five-mode dispatcher and literal pool before USA runtime validation.
  Native Windows remains deferred.
- [ ] **ROMDATA-REGRESSION-E338-INITIALIZER-PAIRS-WINE:** adapt the
  E545 test's pinned dataset expectations before rerunning it with
  `e338-d337`. Its accepted `e337-d336` results remain valid.
- [ ] **ROMDATA-04-EUR-SCROLL-REGISTER-ORDINARY:** reach the five original
  paths through ordinary input. Identify live selector producers and
  verify translated dispatch and subsequent hardware stores.
- [ ] **ROMDATA-05-EUR-SCROLL-REGISTER-TABLES-LINUX:** repeat the source
  and E525 runtime checks on native Linux when selected.
- [ ] **ROMDATA-05-SCROLL-REGISTER-TABLES-USA:** authenticate equivalent
  regional tables and readers before USA validation. Native Windows is deferred.
- [ ] **ROMDATA-05-EUR-CPUSET-INITIALIZERS-LINUX:** repeat the source
  checks and the E523 preparation, predecessor and original consumer
  checks on native Linux.
- [ ] **ROMDATA-05-CPUSET-INITIALIZERS-USA:** authenticate the analogous
  tables and consumers before USA validation. Native Windows is deferred.
- [ ] **ROMDATA-01-EUR-CPUSET-REMAINING-SOURCES:** trace unresolved
  direct arguments, indirect and ARM callers and inline SWI sites for
  additional complete families. Preserve the E521 classification and
  the resolved E534 and E535 calls. Reuse E536 for the five original
  scratch-buffer transfers linked to indexed VRAM selectors, E537 for
  the map calendar transfer at `080371c8`, and E538 for the five
  localized loader calls from `0812ee0a` to `0812ee76`.
- [ ] **ROMDATA-04-EUR-CPUSET-COLOR-MODE-PAIR-ORDINARY:** find ordinary
  calls to the five E534 consumers, using their original call leads.
  Verify live destinations, translated dispatch and original BIOS reads.
  Establish reachability of selector value 3 separately from its verified alias.
- [ ] **ROMDATA-05-EUR-CPUSET-COLOR-MODE-PAIR-LINUX:** repeat the E534
  preparation, predecessor attachment and 20-case consumer comparison
  on native Linux.
- [ ] **ROMDATA-05-CPUSET-COLOR-MODE-PAIR-USA:** authenticate the original
  USA selector and palette banks before validation. Native Windows remains
  deferred.
- [ ] **ROMDATA-04-EUR-CPUSET-SCANLINE-BLEND-ORDINARY:** reach original
  task 272 and both copy states through gameplay. Verify the live buffer
  and its transfer to `04000052`, translated dispatch and original BIOS.
- [ ] **ROMDATA-05-EUR-CPUSET-SCANLINE-BLEND-LINUX:** repeat E535 preparation,
  predecessor attachment and both original copy phases on native Linux.
- [ ] **ROMDATA-05-CPUSET-SCANLINE-BLEND-USA:** authenticate the equivalent
  USA table, initializers and consumers before validation. Native Windows
  remains deferred.
- [ ] **ROMDATA-04-EUR-INDEXED-VRAM-SELECTORS-ORDINARY:** reach both
  42-block preload loops and the three slot readers through gameplay.
  Confirm the live slot producers, language selection, translated
  dispatch and original BIOS transfers.
- [ ] **ROMDATA-05-EUR-INDEXED-VRAM-SELECTORS-LINUX:** repeat E536
  preparation, predecessor attachment and original VRAM comparisons
  on native Linux.
- [ ] **ROMDATA-05-INDEXED-VRAM-SELECTORS-USA:** authenticate the
  regional selector tables, archives and consumers before validation.
  Native Windows remains deferred.
- [ ] **ROMDATA-04-EUR-WORLD-MAP-LOOKUPS-ORDINARY:** E550 covers the
  date-advance calendar call with language 0 and month 2, E551 covers
  both ordinary label readers, and E552 follows the startup choice
  into the French month 3 lookup. Confirm the dispatch context at
  `08033448`, other live language and month values, remaining live
  label slots and the record-list boundary alias. E549 `lg61xqgl`
  reaches four typed context reads and zero lookup-bank requests
  when opening the map menu. E553 proves generated reads for the
  isolated instructions. Confirm generated dispatch in ordinary play
  and original BIOS copies separately.
  [Evidence](../rom_data_indexed_graphics.md#e537-european-world-map-label-and-calendar-lookups).
- [ ] **ROMDATA-05-EUR-WORLD-MAP-LOOKUPS-LINUX:** repeat E537
  preparation, predecessor attachment and original label and calendar
  comparisons, and the E549 map menu, E550 Giza travel, E551 labels
  and E552 startup-to-calendar traces on native Linux. Repeat the E553
  generated-load comparison.
- [ ] **ROMDATA-05-WORLD-MAP-LOOKUPS-USA:** authenticate the equivalent
  regional tables, archives and consumers before validation. Native
  Windows remains deferred.
- [ ] **ROMDATA-04-EUR-TILEMAP-RECTANGLES-ORDINARY:** reach the direct
  draw, template construction and localized loader through ordinary
  play. Follow the language selected at startup. Establish other
  live producers, indirect calls, translated dispatch and original BIOS.
- [ ] **ROMDATA-05-EUR-TILEMAP-RECTANGLES-LINUX:** repeat E538
  preparation, predecessor attachment, and the direct, staged and
  localized draws on native Linux.
- [ ] **ROMDATA-05-TILEMAP-RECTANGLES-USA:** authenticate regional
  template boundaries, staging layouts and original loaders before
  validation. Native Windows remains deferred.
- [ ] **ROMDATA-05-EUR-CPUSET-CENSUS-LINUX:** repeat the E516 instruction
  census and E521 manifest ownership checks on native Linux. Authenticate
  the corresponding USA wrapper and callers before any USA validation.
- [ ] **ROMDATA-01-EUR-BIOS-LZ77-COMPUTED-ROOTS:** authenticate complete
  relative and register-fed source banks at other E509 call sites,
  including indirect paths. Reuse prior background and tilemap proofs
  where they cover the effective arguments. Reuse E597 for the
  `080db09c` type-3 directories. The type-1 branch at `080db0be`
  still needs an original producer.
- [ ] **ROMDATA-04-EUR-TILEMAP-COUNTED-TYPE3-LIVE:** identify the
  ordinary producers for `080e6168` and `080fdf14`, including the
  live message selecting the six-row variant. Verify queued writes,
  translated dispatch and original BIOS in an attributable scene.
- [ ] **ROMDATA-05-EUR-TILEMAP-COUNTED-TYPE3-LISTS-LINUX:** repeat the
  E598 CLI lifecycle, predecessor and rejection checks, list setups,
  direct and staged decompression and mirror reads on native Linux.
- [ ] **ROMDATA-05-TILEMAP-COUNTED-TYPE3-LISTS-USA:** authenticate the
  regional counted lists, loader branches and stream extents before
  repeating the packet and runtime checks for USA. Native Windows
  validation remains deferred.
- [ ] **ROMDATA-01-EUR-BIOS-LZ77-RELATIVE-TABLES:** find a live producer for
  a nonzero generic table argument to `08021640`, `080216a8` or
  `08021738`, or an original route with a populated variant structure.
  Authenticate the table boundary, selected indices and all stream
  extents before publication. The E511 catalog and the scoped direct
  flag path are verified.
- [ ] **ROMDATA-01-EUR-BIOS-LZ77-208CE-TABLE:** authenticate an original
  nonzero variant or a generic caller's effective base and selector.
  Derive its complete directory and LZ77 extents before extraction.
- [ ] **ROMDATA-04-EUR-BACKGROUND-VARIANT-STATE-LIVE:** establish an
  ordinary variant invocation and verify generated dispatch. The SWI
  input and original BIOS require the E599 producer and extent proof.
- [ ] **ROMDATA-05-EUR-BACKGROUND-VARIANT-STATE-LINUX:** repeat the E600
  original dispatch, guard, mirror, predecessor and CLI lifecycle
  checks on native Linux.
- [ ] **ROMDATA-05-BACKGROUND-VARIANT-STATE-USA:** authenticate the
  regional dispatcher, state guard, literals and table extents before
  repeating the runtime and CLI checks. Native Windows remains open.

- [ ] **ROMDATA-05-WHOLE-BANK-OWNERSHIP-AUDIT-LINUX:** run the same synthetic
  ownership and rejection cases and the E443 declared-range audit on the native
  Linux CLI when Linux validation is selected. Review USA plans against separately
  authenticated USA evidence.
- [ ] **ROMDATA-01-EUR-INDEXED-GRAPHICS-OTHER-GROUPS** Establish source-backed
  extents beyond the E443 projections, including additional groups and view
  tails, and authenticate their original readers.
- [ ] **ROMDATA-01-EUR-INDEXED-ARCHIVE-3B8FBC:** identify an original reader or
  independently establish its provenance. E506 decodes the 20 programs in
  the 1,139-byte archive. E548 `l1_gc3as` confirms it remains unowned in e337;
  neighboring readers, interior address-shaped payloads and seven selected-reader
  scene windows do not establish a path. Require an original producer supplying
  `0800537c`, the corresponding program/dictionary addresses at `08005228`, or
  independent original metadata naming the archive. Continue wider grammar and
  mode inventory under ROMDATA-01-EUR-INDEXED-GRAPHICS-OTHER-GROUPS.
- [ ] **ROMDATA-04-EUR-INDEXED-ARCHIVE-ORDINARY:** follow the language
  choice at startup into representative scenes. Observe the live language
  and angle values, ordinary invocation and translated reads of the E507
  banks.
- [ ] **ROMDATA-05-EUR-INDEXED-ARCHIVE-BANKS-LINUX:** verify Linux
  preparation, predecessor attachment and decoder and selector reads.
- [ ] **ROMDATA-05-INDEXED-ARCHIVE-BANKS-USA:** authenticate equivalent
  USA table and decoder sources before validation. Native Windows is a
  separate deferred check.
- [ ] **ROMDATA-04-LOCALIZED-RAW-71E6F8-OTHER:** establish ordinary prefix use, other
  guest domains, scenes, real BIOS, Linux, USA and native Windows.
- [ ] **ROMDATA-01-LOCALIZED-RAW-OTHER-BANKS-ROOTS:** identify original readers
  or independent padding boundaries for the 570 unattributed bytes in the
  E440 reconciliation. Earlier source plans account for the other bytes in
  the selected E430 gaps. Adjacency alone does not establish ownership.
- [ ] **ROMDATA-04-EUR-ADDITIONAL-INDEXED-OTHER:** establish ordinary use,
  other callers, live index domains and later dictionary tails.
- [ ] **ROMDATA-REGRESSION-E301-WINE:** adapt and rerun affected older
  revision-pinned indexed and dynamic fixtures against E301 when broader
  regression testing is selected; the focused E437 Wine checks passed.
- [ ] **ROMDATA-04-EUR-ADDITIONAL-CUSTOM-FAMILY-OTHER:** identify an ordinary
  invocation of the E499 caller and validate the affected translated reads.
- [ ] **ROMDATA-05-EUR-ADDITIONAL-CUSTOM-FAMILY-LINUX:** repeat E499
  preparation, predecessor attachment and original selector, decoder and
  transfer comparisons on native Linux.
- [ ] **ROMDATA-05-ADDITIONAL-CUSTOM-FAMILY-USA:** authenticate the
  corresponding USA group ahead of runtime validation. Native Windows
  remains a separate check.
- [ ] **ROMDATA-04-EUR-CUSTOM-DECODER-LITERAL-CONSUMERS:** follow
  ordinary invocations, downstream transfers and translated reads
  for the E501 streams. Reuse the controlled original reader proof.
- [ ] **ROMDATA-05-EUR-CUSTOM-DECODER-LITERALS-LINUX:** validate native
  Linux preparation, predecessor attachment and original reader parity
  for the literal-selected source projection and the property alias.
- [ ] **ROMDATA-05-CUSTOM-DECODER-LITERALS-USA:** authenticate the
  equivalent USA reader paths and source extents before validation.
  Native Windows remains a separate deferred check.
- [ ] **ROMDATA-04-EUR-CUSTOM-DECODER-ROOT-OTHER:** verify ordinary
  invocation and translated reads of these root words.
- [ ] **ROMDATA-05-EUR-CUSTOM-DECODER-ROOTS-LINUX:** verify Linux
  preparation, predecessor attachment and source reads for E503.
- [ ] **ROMDATA-05-CUSTOM-DECODER-ROOTS-USA:** authenticate the USA
  original table readers and root words before runtime validation.
  Native Windows remains a separate deferred check.
- [ ] **ROMDATA-01-EUR-CUSTOM-DECODER-COMPUTED-DOMAINS:** identify
  additional roots reaching the shared text reader and decoder, and
  verify live selectors outside the bounded E502 projections.
- [ ] **ROMDATA-04-EUR-LOCALIZED-TEXT-ROOT-CONSUMERS:** verify ordinary
  startup and scene reads and translated dispatch for these roots.
- [ ] **ROMDATA-05-EUR-LOCALIZED-TEXT-ROOTS-LINUX:** validate Linux
  preparation, predecessor attachment and original selector reads.
- [ ] **ROMDATA-05-LOCALIZED-TEXT-ROOTS-USA:** establish the equivalent
  USA selector source contract before runtime validation.
  Native Windows remains a separate deferred check.
- [ ] **ROMDATA-01-EUR-RELATIVE-TEXT-STORED-ROOT-USE:** identify a
  live `08019836` branch for the RAM-fed `080249d6` or `0805079e`
  initializer and trace the effective argument and source extent.
- [ ] **ROMDATA-VALIDATION-E493-PINNED-WINE-HARNESS:** if an earlier
  replay needs repeating, locate its exact binary or adapt the
  revision-pinned harness to use the E491 manifest and retain it at a
  dedicated path. E499's canonical build replaced the prior binary at
  the shared output path. E493 through E498 retain their original results.
- [ ] **ROMDATA-04-LOCALIZED-RAW-GAPS-30-OTHER:** establish ordinary use, other
  readers and live index domains, and identify the 16 following bytes per bank.
- [ ] **ROMDATA-REGRESSION-E300-WINE:** adapt and rerun affected older
  revision-pinned dynamic fragment and E429 fixtures against E300 when broader
  regression testing is selected; the focused E433 Wine checks passed.
- [ ] **ROMDATA-04-LOCALIZED-RAW-OTHER-BANKS-RUNTIME:** extract and integrate
  additional source-backed ranges once their readers and boundaries are proven,
  preserving existing owners and the raw fallback; validate on Wine.
- [ ] **ROMDATA-REGRESSION-E299-WINE:** adapt and rerun affected older
  revision-pinned dynamic fragment fixtures against E299 when regression testing
  is selected; the focused E429 reader and CLI checks passed.
- [ ] **ROMDATA-02-EUR-WHOLE-RESOURCE-FAMILIES:** discover and extract other
  complete source-backed resource banks, preserve aliases and integrate
  runtime consumption; record unknown bounds and unproved consumers.
- [ ] **ROMDATA-05-EUR-WHOLE-RESOURCE-FAMILIES-LINUX-USA:** validate selected
  new families on Linux, USA and native Windows when those platforms are in scope.

## Recovered items

## 1. Correct validation reports

## 2. Run the older tests whose revision expectations changed

The e128-d127 integration of selectors 4/6 changes the current extraction
revision and catalog projection. The accepted e127 results below remain valid
for e127. The later conditional marker integration changes the current
revision and static OBJ catalog again; the accepted e128 results remain valid
for e128.

## 3. Complete targeted lifecycle evidence

These are unproved integration criteria, rather than known space failures.
Reuse older lifecycle evidence where its implementation and inputs still apply.

## 4. Fill ordinary-use gaps with source-backed scenes

Each item requires a justified EUR trigger, positive reads of the selected
resource/root, and a raw/managed pair with equal complete state, guest clock,
images/OAM/dispatch and deterministic audio for the selected frame window.
Aggregate catalog counters alone do not identify a particular new root.
Document the observed subset; one scene does not prove every selector or a
complete animation. Rejected leads and closed negative locators remain closed.

- [ ] **ROMDATA-04-PARAMETER-RECORDS27-ORDINARY:** establish cheat-free ordinary
  provenance for the positive full-state pair already observed from a save of
  unknown ancestry. Preserve the 59 observed records and closed negative
  captures; the live domain, other scenes and complete consumer set remain
  unproved. Do not repeat accepted pairs to reconstruct context.
  [Gap](../rom_data_gameplay.md#ordinary-sparse-parameter-record-reachability-remains-partial).
- [ ] **ROMDATA-05-DYNAMIC-RAW-ORDINARY-REACHABILITY:** identify a source-backed
  ordinary invocation before attempting a new scene. IN-08 Link selections
  activate the gate, but two 240-frame observations have zero fragment reads;
  a positive read and paired scene remain open. Keep conditional acceptance and
  global-domain uncertainty separate; do not repeat closed negative routes.
  [Current operational scope](TASK_HANDOFF.md#rom-data-full-eur).
### Additional open ROM-data work through E158

These unchecked entries preserve incomplete work; they do not reopen any
accepted child result. Select a source-backed criterion and inspect its
current evidence before running another check.

- [ ] **ROMDATA-01 / ROMDATA-02 / ROMDATA-03 / ROMDATA-04:** complete the EUR
  source and consumer inventory, extract/decode remaining families, connect
  them to preparation and managed runtime, and account for raw bytes, host
  and translated consumers, DMA, indirect calls, ABI compatibility and guest
  timing. E158 is a partial increment;
  the unchecked parent criteria in [ROM_DATA_TODO](ROM_DATA_TODO.md) remain
  authoritative.
- [ ] **ROMDATA-01-CONTEXT-3AE42C:** establish remaining language-byte writers,
  index extent and other ordinary publication paths. Title IDs 1–4 have
  ordinary publication witnesses; confirming already-active ID 0 takes the
  unchanged branch (`9k_mye2m`). Returning from French and publishing ID 0
  now passes an ordinary EUR/Wine interpreter pair (`1riwnrce`). Other writers,
  native attribution beyond the observed choices, the global value domain,
  Linux, USA and native Windows remain open. The E164 conditional full-byte
  index audit (`s7fuvptv`) found
  39 already-owned and 222 unbound physical pairs. E166 recheck (`a1j2lsxv`)
  found 256 owned and five unowned pairs after the two archives were added.
  E167 recheck `60xqqy83` finds 260 owned; the final two-byte gap at
  `3ae472..3ae474` remains unclassified. Bounded audit `s82earyr` identifies
  conditional reader inputs 35 and 30 and neighboring independent list roots;
  its alignment and zero bytes do not prove padding. E168-d167 adds a separate
  opaque projection; publication and controlled original-reader Wine checks
  pass (`mncnsstk`). E168 assigns all 261 conditional physical pairs (`4ami2zcc`)
  without establishing their live input domain. Production Wine CLI creation,
  reuse and verification pass (`wklf6sch`); ordinary reachability of inputs
  30/35, Linux, USA and native Windows remain pending.
- [ ] **ROMDATA-01-CONTEXT-CALLBACK-3AE47C:** validate the drafted E167
  independently rooted callback descriptor. The controlled original
  dispatcher state-4 Wine retry `md0zxb9k` and production CLI `555lr8qm`
  pass; static join `1rjf486k` links an ordinary retained trace and checkpoint
  to the descriptor. Wine continuation `wklf6sch` reads 14 managed descriptor
  bytes and matches three framebuffer/OAM frames and the final serialized
  state. E170 Wine `hf5czvkg` additionally compares three frames of full state,
  clock, video, OAM and nonempty audio with the 12 source bytes altered; 14
  typed descriptor bytes are read. Initial `yxtwldmj` failed an intermediate
  call-PC observation hidden by compiled chaining. The final descriptor byte is opaque; other scenes, Linux, USA and
  native Windows remain open.
- [ ] **ROMDATA-01-INDEXED-DIRECT-3AE484:** extend coverage of the EUR
  four-program archive identified by `08023c98`; source audit (`j80q8jx4`),
  controlled reader (`qk3xqc4z`), production CLI (`e87ug9pq`) and one bounded
  ordinary-input continuation (`abz4lk0q`) pass on Wine. Other scenes and
  consumers, Linux, USA and native Windows remain open.
- [ ] **ROMDATA-01-INDEXED-DIRECT-3AE5A4:** finish validation of the adjacent
  EUR archive. Static source audit `zy8p2uxf` and E166 controlled Wine test
  `puxz2kz7` pass for 41 programs; production CLI Wine `ozq4vcii` passes.
  Its bounded world-map window reads no archive bytes; a separate continuation
  (`abz4lk0q`) reads both archives and passes an 11-frame pair. Other scenes
  and consumers, Linux, USA and native Windows remain pending.
- [ ] **ROMDATA-04-INDEXED-DIRECT-ORDINARY:** extend ordinary coverage of both
  independently rooted archives. Wine `abz4lk0q` reads both in a cold-origin
  continuation and compares 11 frames of state, clock, video, OAM and nonempty
  audio with managed ROM sources altered. The original cold input prefix now
  joins the checkpoint after the test's existing audio-output drain
  (`v89740hr`); raw snapshots differ in that silent output queue. The full
  8,820-frame recorded continuation now passes on E170 (`klmjn8sv`). A separate
  replay using the guarded translation matches the normalized historical
  endpoint (`0gj2cglj`). A separate bounded guarded E170 raw/managed pair
  reads both archives and matches 11 frames (`u75gcclc`). Other scenes and
  consumers remain open.
  The source-guided program-1 checkpoint
  (`p0qt7o6q`) yields zero archive reads in 6,000 recorded Wine frames
  (`dh34xwul`); no scene pair ran. Determine whether the command or flag gate
  was reached before selecting another route; do not repeat this negative
  window. The proposed program-2 command requests 13, but the direct loader
  branch requires 12; the previous program-2 lead is rejected. Static audit
  `eduynil3` finds four request-12 script instructions (event keys 154, 156,
  158 and 170). DS-20 slot 65 is a possible program-160 precursor but an
  intervening conditional and unknown legacy ancestry limit its evidence.
  A separate source audit `0ivxkuzk` associates the loader with mode slot 2 and
  an existing cold-input checkpoint, without proving the call occurred there.
  Offline audit `acjbv2hh` authenticates the frame-180 preselection and retains
  shifted input; `v89740hr` verifies the cold prefix join after draining the
  differing output queue. Use the DS-20
  diagnostic only for a distinct missing route, since its legacy ancestry is
  unknown. Linux and USA remain deferred.
- [ ] **ROMDATA-04-TITLE-MAIN-BANK-OTHER / FIRSTBANK-ZERO:** investigate other
  scenes, producers and native-dispatch attribution. All five nonempty lists
  in the E158 title main-bank sequence have one ordinary Wine interpreter
  witness. E170 Wine `vbye2pnv` passes a 180-frame mixed-dispatch state/video/
  audio pair and records all five headers at interpreter site `0800153c`, with
  no direct native API header reads. First-bank sequence zero, other scenes and
  configurations, and the global producer domain remain open.
- [ ] **ROMDATA-04-BATTLE-40D300-OTHER:** establish source-backed ordinary use
  of the remaining directory-selected battle lists; index 56 has a scoped
  Wine witness, not full-directory ordinary coverage.
- [ ] **ROMDATA-04-METADATA14-ID1-ALIAS:** verify the full importer, other
  scenes/consumers and native dispatch on the ordinary route. The controlled
  Wine interpreter/native prefix (`56wpztn8`) and one ordinary interpreter
  frame (`gpir8qjh`) read the row through the packed owner and match raw state.
  E170 Wine `3s1xbvpx` passes a 240-frame raw/managed generated-dispatch pair
  with the row altered, five typed reads and matching state/video/OAM/audio;
  Wine `_hfk7lti` now compares one complete ordinary `080ccf9c` converter
  invocation through return, with the actual alias read typed and the row
  altered; state, clock, video, OAM and mixed audio match. The batch wrapper
  `080ce18c` now passes five controlled E170 Wine cases (`g2cugem4`) through
  return, including bounds and an occupied destination slot, using an
  authenticated two-unit header. Wine `049hqes5` observes all five ordinary
  row requests during generated
  dispatches without interpreter instruction scope. Wine `1gs1xgeu` confirms
  all five requests directly invoke the generated-code memory API and none is
  nested in `interp_one`. Static join `7xxd2a4i` connects script key 161,
  program 151 and opcode 74 to the batch wrapper. E170 event audit `dlkjby8u`
  finds no direct key-161 row; event row 22 is the sole special key-74 row and
  mission record 22 references it. The selected RAM table value is not 161 in
  279 valid retained states (`3xgls5b2`); this does not establish the value
  during event execution. The event-index byte is also not 22 in the same
  retained states (`_13erapb`); that byte can be stale and is not a complete
  mission-entry indicator. Source audit `6d1p8x1c` pins two operand-based
  selector-table writers and finds no 161 operand among their 46 main and
  145 auxiliary declared script instances; other writers, aliases and
  dynamic streams remain open. Conditional source audit `o9iv4u54` finds the
  queue initializer clears four slots, sets selector 1 and writes slot 0;
  without intervening writes the special event reads zero from slot 1. The
  copied IWRAM body and absence of later mutations are assumptions, not live
  observations. Ordinary batch reachability, other headers, exact
  guest PCs, other calls and scenes remain open.
- [ ] **ROMDATA-01-CONTEXT-3710D4:** verify additional ordinary contexts,
  remaining consumers and full reader ABI. EUR e159 Wine publication, original
  reader cases and one ordinary context-3 window pass (`8dbsgppp`); production
  CLI passes (`27uqnksb`). E170 generated-dispatch Wine pair `5eyv63je` matches
  41 world-map frames with altered sources and four typed context-3 reads;
  controlled Wine `9l5p79sq` additionally compares all 256 getter byte values
  and their 0x100 aliases plus three field loads across all 33 records, using
  interpreter and generated instruction dispatch. Other callers, ordinary
  reachability, native attribution beyond the observed context and broader
  private-ROM regressions remain pending. Current Wine `cpyhx1cy` passes all
  31 non-ignored synthetic ROM-data tests; 451 ignored tests were not run.
- [ ] **ROMDATA-01-SUBSTITUTION-371158:** establish remaining callback behavior,
  other parser-to-callback paths, ordinary text use and unselected consumers. EUR e160
  typed candidate slots and dispatcher prefixes pass under Wine (`2bltt60c`);
  callbacks 0/3 and their truncated aliases now execute fully with controlled
  RAM inputs (`rdulyaqw`). One real EUR program reaches callback 0 and returns
  through the original handler in a controlled task context (`h9c0peco`).
  Production CLI passes (`mgaon9d6`). A cold-origin source join (`gk6kl05w`)
  identifies a conditional message-119 callback-0 candidate in the recorded
  home continuation. Wine locator `zonc4h0q` reads seven text programs but
  zero callback bytes over 1,800 frames; no scene pair ran. This negative is
  limited to that window. Other ordinary use/callbacks, broader Wine
  regressions, Linux, USA and native Windows remain open.
- [ ] **ROMDATA-01-TEXT-READER-REGISTRY-371068:** audit the separately rooted
  text-reader callback registry immediately before `3710d4` against the current
  E168 manifest, establish its conditional entry extent and consumers, and
  integrate it if the source contract is supported. Static audit `mj5buj5x`
  authenticates 27 callback words and two literals without E168 overlap;
  original indexed reads precede later switch guards, so no guest bound is
  implied. E169 publication and 12 controlled interpreter prefixes pass Wine
  (`j15jcf44`), preserving all 111 earlier resources and checking mixed-owner
  boundaries. Production Wine CLI `mr5vn2od` passes creation/reuse/verify and
  a recorded 1,800-frame home continuation with 28 managed callback bytes,
  matching framebuffer/OAM hashes and final state. E170 Wine `8672kdim` compares
  all 1,800 frames of full state, clock, video, OAM and nonempty audio with 116
  source bytes altered. Seven typed table reads address only null slot 3; no
  callback invocation is established. Kind 11 conditionally selects `08016c00`,
  but its ordinary use remains unproved. Other scenes, direct native attribution,
  Linux, USA and native Windows remain open.
- [ ] **ROMDATA-01-RANGE-37140C:** establish ordinary use and remaining reader
  contexts. EUR e161 publication, typed bytes and original scan pass under Wine
  (`t2mh2ei8`); production CLI passes (`emoffrjv`). E170 caller census finds
  two Thumb wrapper calls and 41 candidate upstream calls (`yeizv0zb`,
  `bpuinw0u`, `tq88gscc`); no direct ARM BL candidate (`odbnk6j8`) and no
  matching candidate pointer in the scoped checkpoint scan (`50n30lt7`).
  Code execution, indirect calls and other entries remain unproved. Three
  distinct E170 Wine locators read zero source bytes: Giza battle entry
  (`dpeuvczs`), Royal Valley Mission (`hn5vy0hm`), Bank entry (`bfqintcy`).
  Do not repeat these windows. A source-guided Bank Select scene reads 23 bytes
  across five records (`5n6dsl9_`); the 120-frame full state/clock/video/OAM/
  audio pair with altered sources passes (`acebndyu`); interpreter attribution
  confirms `05be8a → 01abfc → 01abc0` (`hbu4s4d0`). Mixed native/interpreter
  frame clocks differ by 10 cycles with a legacy cache (`6s36aeat`,
  `je_s2es2`, `7tgvy6tq`); the retained guarded translation matches interpreter
  state/clock for that frame (`u_28pjng`) and passes the 120-frame managed pair
  (`jyionxk1`). Both direct wrapper prefixes pass 92 controlled cases across
  all range bounds and an unmatched input (`xfsk4jgx`). Literal census
  `_s7xtdr9` finds only the reader's aligned source pointer; full-ROM exact
  byte-offset census `l4aomd4j` finds no unaligned pointer into the range on
  mirrors 08/0a/0c. Computed or differently encoded pointers remain open.
  E170 mixed-owner
  boundary regression `pbj0c8fy` passes 852 typed reads over three mirrors.
  E170 lifecycle `p55pua3g` verifies failed replacement, slot Load/Undo and
  all 88 range bytes through a retained or freshly attached owner. Direct
  backup restoration and restart with an unavailable copy also pass for this
  owner (`tg0_or33`); these synthetic checks do not cover GUI or Fast.
  Both text-registry prefixes pass all 22 conditional range indices, neighbors
  and high-byte aliases in 192 controlled cases (`44qwhqj_`); the substitution
  dispatcher passes the corresponding 96 cases (`knxnixuk`). The indexed
  context getter passes its 96 range-overlap and neighbor cases (`3lrpx1l2`).
  An isolated portable call to the production cache selector cold-builds and
  reuses the same guarded object, and its 120-frame Bank pair matches. Wine
  unit `kitubxih` remains FAIL because a private ROM copy was retained; its
  zero-exit results and unchanged inputs are verified by read-only audit
  `s_g0xk37`. Actual GUI startup cold-builds and loads the same object under
  Wine/Xvfb (`wamu6k3z`, audit `p7tuq7iz`), but its replay fails before any
  verified frame because no GPU presenter is available. A later normal GUI
  interpreter pair `t6rwu_qk` executes the Bank input for 120 frames and
  matches state/clock at four endpoints, with 23 managed range bytes and
  normal close. The native-dispatch GUI pair `g3fnb1x5` matches the same
  endpoints and reads with the guarded cache. Neither compares video/audio
  per frame; native dispatch may fall back to interpretation. A traced GUI
  Fast continuation `a6u0qv7x` matches the raw reference after 12 neutral
  frames, eight after the toggle; aggregate range reads cannot be attributed
  specifically to Fast. A later GUI run `hr3m809u` enables Fast before any
  guest frame and observes 23 range bytes during 48 traced frames; an exact
  input-matched raw reference has equal initial/final state and clock. It
  does not compare video/audio per frame or alter ROM bytes.
  Nearby aligned-pointer
  census `wdb_l7ok` and disassembly `7zra4rc1`/`rm4e5mhp` bound the shown
  additional byte-index and geometry reads before the range in their normal
  paths. The four words without scoped PC-relative candidates lie in one
  E170 PCM wave and three BG graphics sources, with no exact ROM pointer to
  their bytes in the scoped mirror audit (`eqni5tiq`); other address
  constructions remain unexamined. Other computed
  consumers, ordinary indices, legacy IRQ equivalence and broader regressions
  remain open.
- [ ] **ROMDATA-01-ADJACENT-371464:** establish remaining readers, selector
  domains and broader Wine regression coverage. EUR e162 publishes
  six conditional geometry groups; the original-reader comparison passes
  (`5zpi8vam`) and its CLI scene has no positive ordinary read (`j4r9sopl`). A
  later E169 Wine home continuation reads 56 managed bytes across two aggregate
  groups and matches 1,800 framebuffer/OAM frames and final state (`mr5vn2od`,
  evidence audit `db6l43_0`). E170 Wine `lby31j3d` identifies state-width and
  state-height groups and compares full state, clock, video, OAM and nonempty
  audio per frame with geometry and special-pose index sources altered.
- [ ] **E134 ordinary updater:** establish production-cache entry availability,
  other ordinary paths and translated drawing. Current explicitly labeled
  translation has one-frame interpreter/native parity (`9ymu0twl`) and
  three-frame raw/managed updater-dispatch evidence (`yw62he9p`); captured
  dispatch may include nested work. An isolated no-extra-label build has none
  of the 43 observed updater symbol names (`qpbgtmmw`); its ordinary paired
  Wine frames pass without an observed native updater dispatch (`botzl4b6`),
  A later isolated portable test of the production selector chooses the same
  object (`kitubxih`, evidence audit `s_g0xk37`); the original Wine unit is
  FAIL due to a retained private ROM copy. The GUI also loads that object
  (`wamu6k3z`, audit `p7tuq7iz`), but its replay fails without a GPU
  presenter. The old artifact's failed
  comparison (`ve41xbr3`) is not explained; its later IRQ comparison crossed
  the reference frame boundary (`jui0l9oq`).
- [ ] **ROMDATA-01-PARAMETER-RECORDS27-DYNAMIC-SOURCES:** resolve the live
  source domain, save-load behavior and aliases beyond the observed 59 rows.
- [ ] **ROMDATA-01-SCRIPT39-REGISTRY-POSES:** authenticate and model the
  original opcode-39 task producers and their conditional registry/actor/job
  joins, then connect any new disjoint sources to the EUR resource path and
  verify them under Wine. E162 contains 71 distinct high-registry selector/group
  pairs. The typed source model and controlled task join pass under Wine
  (`z2eftm1l`); e163 publication, typed reads and 12 controlled reader
  comparisons also pass (`ga87pps5`), as does the production CLI (`vgo1cewu`).
  Ordinary use and other producer domains remain open. Source witness `B97ACB` can conditionally select
  four null sprite-0 cells through normal job 2; this is not a guest index bound.
  See [the inventory](../rom_data_unit_obj.md#opcode-39-registry-pose-inventory).
- [ ] **ROMDATA-01-SCRIPT39-SPECIAL-POSES:** finish EUR low-selector
  special-unit ordinary/remaining reader coverage. The conditional
  E163 source plan (`stme4uml`) identifies 964 new index cells, 109 sequences,
  seven OBJ lists and 87 pixel blocks. The typed model and a controlled original
  unit-to-actor join pass under Wine (`aysnyiei`); e164 publication and six
  controlled reader comparisons pass (`jrp5fb0y`), as does the production CLI
  (`72_aby76`) without a positive ordinary read in that window. The later E169
  Wine home continuation reads 48 index bytes, zero sequence/OBJ/pixel bytes,
  and matches 1,800 framebuffer/OAM frames and final state (`mr5vn2od`, audit
  `db6l43_0`). E170 Wine `lby31j3d` identifies 12 null index cells and passes
  the full 1,800-frame state/clock/video/OAM/audio pair with index sources
  altered. Static join `pot_cegy` finds one modeled opcode-39 query per cell,
  grouped as selectors/groups 15/22, 16/4, 16/16, 17/6, 17/16 and 78/5.
  Wine `bxmz57hb` locates a read at relative frame 345; interpreter replay reads
  two cells in Thumb `080227a8` scope and matches native frame state, image and
  OAM. Follow-up `b56w86ji` observes caller `0809ae70`, sprite 48, animation
  65 and parts 1/2 in the interpreter. Wine `_uuybpg0` observes the upstream
  `0812a8c4` task → `0809d9c4` → `0809ae1c` chain, with animation base 64.
  Wine `v6ydjwg7` observes task selector 17, group 16, state 0 and flag 0.
  Wine `7hy1jqxu` observes opcode39 `b95917`, its matching creator and task
  entry in that frame. Wine `s4quofvj` and static join `1zjiaoiz` connect the
  allocator return and synchronous callback to the same task. Wine `lwnzoodb`
  observes typed reads of the matching body index, one-frame sequence, OBJ and
  pixels and passes a 1,800-frame state/clock/video/OAM/audio pair with those
  sources altered. Complete animation lifecycle and per-request task attribution
  remain unproved. Two
  excluded group-9 instructions (`B96A1E`, `BA0841`) call `0809BA84` with argument 13; their
  conditional index and downstream sources are already owned (`wnmiows2`,
  `4p7yr_3v`). The original task prefix selects the expected callees in three
  controlled Wine comparisons (`uto86fc6`). Two separately seeded callee
  continuations return with matching raw/managed state and guest clocks on Wine
  (`_mvdi9t3`). The uninterrupted allocator path, alternate-sprite behavior,
  actor overrides, action-13 ordinary reachability and other ordinary paths,
  broader consumers, Linux, USA and native Windows remain open.
- [ ] **ROMDATA-04-GAMEPLAY-6E84E0-BYTE00:** find a source-backed ordinary
  trigger for the unresolved byte, including generated/indirect sources.
  The bounded direct-dispatcher scan finds only two text-sourced candidates
  (`1quaoj7v`); RAM substitution includes callback table `371158` with live
  index/output unproved (`8bksdmpz`). Declared text yields 75 opcode-25
  candidate operands, four with zero table words (`t03ndh68`); execution is
  unproved. Callback 0 copies a RAM buffer with conditional short-string and
  live context+312 producers (`1o2klth5`, `ds4kthpq`). Valid keyboard-only
  sequences exclude the target bytes (`hlejcxyw`). State `0100` initializes
  the field through either `08016648(2)` or the distinct localized selector
  `08016828(0)` (`tdombygl`, `y865vpe4`). All five generated strings omit
  the target through the terminator (`dgzrlx3q`); on the exact unmodified
  field-to-callback path the aligned zero blocks trailing bytes (`m0m6rtgn`).
  Candidate callback 28 selects `08016768` or `08016828` (`nxd4bals`,
  `6zw8vl88`): its event-derived branch is within the catalog for all 256
  ordinals (`k7p3b_ey`). Two active-halfword stores are bounded to 0..511
  (`tcle99g9`); mode-2 input to another store is a byte conditional on
  intervening state (`_emiu3kp`, `kqba3yet`). Ten-bit values 512..1023
  select words outside primary ROM (`fnub_9js`); eight satisfy two necessary
  helper conditions (`76wmjx5f`, `7vncx8y0`), with execution/mapping
  unproved. One insertion constructs IDs 1..511 (`4ajfe58a`, `aizksk7l`);
  another has IDs 0..358 for its 31 authenticated rows (`m8am6hhs`). Its two
  direct candidates pass a byte index (`a4_woxfy`); outside catalog, 75
  values exceed 511 but none matches the eight helper candidates (`sli5ztgr`).
  Bounded immediate-store windows trace view+1d from view+1b and restrict
  specific source stores to 0..127 (`hrbvrx_w`, `t_vqnwj1`, `l4_ach_9`);
  26 indices 31..127 still yield IDs above 511. Two view+8c writers read
  live variable 80 (`acxbx3u4`); a dynamic setter candidate instead targets
  1b..32 (`7ic5mznx`). Two script setter opcodes have no instructions in the
  authenticated projections (`svjlcy7s`). Mission key writers have 27 owned
  matches, mode 3 values 1..30 (`jnkbjfyx`); examined direct helper paths
  exclude variable 80 (`pdzm4ife`, `q0h2f10_`, `dce65adz`, `st534xw1`).
  One dynamic-base store cannot overlap variable 80 under a successful,
  intact in-pool allocation, including EWRAM mirrors (`q9cpd9yg`); actual
  allocation state, outside rows, other writers and restoration remain open.
- [ ] **ROMDATA-05:** complete required equivalence, saves, audio and rendering
  checks for each remaining migrated family and preserve guest timing and
  side effects; the four short E162 scene windows and cold boot do not establish
  full-scene, all-input, all-consumer or global equivalence. E170 Wine
  `yeg0bdt_` checks byte/halfword/word composition at all 74,225 distinct
  manifest source boundaries with inverted backing ROM and three mirrors;
  E170 Wine `ffhtpvms` additionally scans all 10,948,338 distinct declared
  source bytes through three mirrors and the native API and compares aligned,
  fully covered words with byte composition against inverted backing ROM.
  E170 Wine `8_1wpiix` additionally checks all fully covered unaligned
  halfword/word offsets through bus and native API. These are read regressions,
  not guest execution or full equivalence. The separate E170 Wine `9b1qo9ie` test matches all
  8,476 frames of one retained EUR suspend-to-battle route, including complete
  state, clock, video, OAM, dispatch and five audio streams; 42 script-command
  bytes from seven commands are read. ROM sources were not altered, and this
  one route does not close all-family or all-consumer equivalence.

## 5. Resolve prerequisites before selecting further proofs

- [ ] **ROMDATA-01-SOIL-EVIDENCE-RESIDUAL:** attribute and integrate the
  E260 sampled bytes (zero outside E248 owners after E301); attribution, other scenes and full coverage remain open. E272 classifies
  112 lower and 373 upper bytes, all sampled on the Bus. E263 classifies address/width
  groups and finds 151 possible lower Thumb literal words. E264 observes
  matching instruction-scoped PC-relative loads for 135 distinct words, now
  served by E266. E267 groups 58 remaining lower words; E269 serves 30, leaving 28 at that
  stage. E284 leaves no sampled bytes below `300000`; other upper sources remain open. [Evidence](../rom_data_runtime.md#e267-soil-evidence-remaining-lower-reader-groups).
- [ ] **ROMDATA-01-SOIL-OTHER-TRANSFER-TYPES:** establish remaining type-2 and
  type-4 consumers, complete guest domains and classify `af2716..af2718`.
  E445 places this gap beyond the proved Soil mode-7 read extent.
- [ ] **ROMDATA-04-SOIL-TYPES24-LINUX:** validate selected readers, scene and
  CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-TYPES24-USA:** identify and validate corresponding USA
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E242-WINE:** rerun other updated revision-sensitive
  Wine fixtures when selected; their earlier evidence remains valid.
- [ ] **ROMDATA-04-SOIL-TRANSFER-OTHER:** validate other callers/scenes, real
  BIOS and UI save/Load; guest index domains remain unbounded.
- [ ] **ROMDATA-04-SOIL-TRANSFER-LINUX:** validate E241 readers, selected
  scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-TRANSFER-USA:** identify and validate corresponding
  USA sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E241-WINE:** rerun other updated revision-sensitive
  Wine fixtures when selected; only the prior copied-halfword fixture was rerun.
- [ ] **ROMDATA-04-SOIL-39E1-OTHER:** establish other callers, initial state,
  guest domains and scenes; validate real BIOS and UI save/Load.
- [ ] **ROMDATA-04-SOIL-39E1-LINUX:** validate selected readers, scene and CLI
  on Linux when selected.
- [ ] **ROMDATA-04-SOIL-39E1-USA:** identify and validate corresponding USA
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E243-WINE:** rerun the 35 updated older revision-
  sensitive fixtures when selected; their earlier evidence remains valid.
- [ ] **ROMDATA-04-SOIL-INDIRECT-OTHER:** establish sampled caller ancestry,
  other callers, guest domains and scenes; validate real BIOS and UI save/Load.
- [ ] **ROMDATA-04-SOIL-INDIRECT-LINUX:** validate selected readers, scene and
  CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-INDIRECT-USA:** identify and validate corresponding USA
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E244-WINE:** rerun the 36 updated older revision-
  sensitive fixtures when selected; their earlier evidence remains valid.
- [ ] **ROMDATA-04-SOIL-INDEXED-BYTES-OTHER:** establish full table and index
  domain, other callers/scenes and real BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-SOIL-INDEXED-BYTES-LINUX:** validate selected reader, scene
  and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-INDEXED-BYTES-USA:** identify and validate corresponding
  USA sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E245-WINE:** rerun the 37 updated older revision-
  sensitive fixtures, including the relocated fallback probe, when selected.
- [ ] **ROMDATA-04-SOIL-COMPACT-RECORD-OTHER:** establish sampled caller
  ancestry, complete pointer table, other callers/scenes and real BIOS and
  UI save/Load behavior.
- [ ] **ROMDATA-04-SOIL-COMPACT-RECORD-LINUX:** validate readers, scene and
  CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-COMPACT-RECORD-USA:** identify and validate the USA
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E246-WINE:** rerun the 38 updated older revision-
  sensitive fixtures when selected; earlier evidence remains valid.
- [ ] **ROMDATA-04-SOIL-SCOPED-VALUES-OTHER:** establish complete tables, guest
  domains, actual callback invocation and ancestry, other callers/scenes,
  real BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-SOIL-SCOPED-VALUES-LINUX:** validate selected readers,
  scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-SCOPED-VALUES-USA:** identify and validate corresponding
  USA sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E247-WINE:** rerun the 39 updated older revision-
  sensitive fixtures when selected; earlier evidence remains valid.
- [ ] **ROMDATA-01-SOIL-UPPER-STRUCTURES:** establish original reader/source
  formats for the scoped `39a` and `39e` page clusters and integrate only
  authenticated, nonoverlapping extents.
- [ ] **ROMDATA-04-SOIL-REMAINING-RECTANGLES-OTHER:** establish sampled pointer
  ancestry, other callers/scenes and real BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-SOIL-REMAINING-RECTANGLES-LINUX:** validate readers, scene
  and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-REMAINING-RECTANGLES-USA:** identify and validate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E248-WINE:** rerun the 40 updated older revision-
  sensitive fixtures when selected; earlier evidence remains valid.
- [ ] **ROMDATA-04-FIRAGA-LZ-OTHER:** establish game-level asset identities,
  other callers/scenes and real-BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-FIRAGA-LZ-LINUX:** validate publication, readers, transfers,
  affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-FIRAGA-LZ-USA:** identify and validate corresponding USA
  sources when selected; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E249-WINE:** rerun the 41 revision-sensitive older
  fixtures updated for E249 and check their reports when selected. The older
  E174/E175 observed-LZ fixtures also need current-revision adaptation before
  a rerun; earlier accepted results remain valid.
- [ ] **ROMDATA-04-FIRAGA-SPRITE-LISTS-OTHER:** establish pointer producers,
  other callers/scenes and real-BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-FIRAGA-SPRITE-LISTS-LINUX:** validate publication, guest and
  host reads, transfers, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-FIRAGA-SPRITE-LISTS-USA:** identify and validate corresponding
  USA sources when selected; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E250-WINE:** rerun the 42 revision-sensitive older
  fixtures updated for E250 and check their reports when selected; older
  revision-pinned fixtures still need adaptation before rerunning.
- [ ] **ROMDATA-04-FIRAGA-COPIED-MATRICES-OTHER:** establish the dynamic producer,
  semantics, other readers/scenes, real BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-FIRAGA-COPIED-MATRICES-LINUX:** validate publication,
  original readers, transfers, the affected scene and CLI on Linux.
- [ ] **ROMDATA-04-FIRAGA-COPIED-MATRICES-USA:** identify and validate
  corresponding USA sources; native Windows also remains unverified.
- [ ] **ROMDATA-REGRESSION-E251-WINE:** rerun the 43 updated older
  revision-sensitive fixtures when selected; older pinned fixtures need
  adaptation before rerunning. Earlier accepted evidence remains valid.
- [ ] **ROMDATA-REGRESSION-E252-WINE:** rerun the 44 updated older revision-
  sensitive fixtures when selected; older pinned fixtures need adaptation.
- [ ] **ROMDATA-04-FIRAGA-COMPACT-CELLS-OTHER:** establish other selectors,
  field meanings, scenes, real BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-FIRAGA-COMPACT-CELLS-LINUX:** validate publication, readers,
  affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-FIRAGA-COMPACT-CELLS-USA:** identify and validate corresponding
  USA sources when selected; native Windows also remains unverified.
- [ ] **ROMDATA-04-EUR-COMPACT-CELL-BANK-ADDITIONAL-SCENES** Verify live
  byte-mode routes outside the E496 through E498 continuations.
  - [ ] The alternate child for action 73 and secondary task 384. Find
    a learned action with a matching current job for the first and an
    ordinary input with byte argument 22 at the secondary frontdoor.
  - [ ] Verify attributable translated guest reads for the selected paths.
- [ ] **ROMDATA-05-EUR-COMPACT-CELL-ADJACENT-BANK-LINUX** Repeat the
  E489/E490 source and ownership audit and E494 aligned reference and
  original literal-reader check on native Linux.
- [ ] **ROMDATA-05-EUR-COMPACT-CELL-BANK-PERSISTENT-LINUX** Verify E491
  preparation, E310 attachment, mixed-width ABI reads and original
  guest readers on native Linux.
- [ ] **ROMDATA-05-EUR-COMPACT-CELL-DECODER-LINUX** Verify E492 frame
  extents, packed file identity and original byte and halfword draw
  output on native Linux.
- [ ] **ROMDATA-05-EUR-COMPACT-CELL-ORDINARY-LINUX** Verify the E493
  IN-08 continuation and extracted source attribution on native Linux.
- [ ] **ROMDATA-05-EUR-COMPACT-CELL-BYTE-ROUTES-LINUX** Confirm the E495
  source routes and E496 Abate, E497 Sidewinder and E498 Wyrmkiller replays
  on native Linux.
- [ ] **ROMDATA-04-COMPACT-CELL-BANK-USA** Authenticate the corresponding
  USA constructors, selector tables and record bounds independently
  before testing regional attachment.
- [ ] **ROMDATA-REGRESSION-E253-WINE:** rerun the 45 updated older revision-
  sensitive fixtures when selected; older pinned fixtures need adaptation.
- [ ] **ROMDATA-04-FIRAGA-OBJ-BANK-OTHER:** establish producer ancestry, other
  selectors/scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-OBJ-BANK-LINUX:** validate publication, guest/host
  readers, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-FIRAGA-OBJ-BANK-USA:** identify and validate corresponding
  USA sources when selected; native Windows also remains unverified.
- [ ] **ROMDATA-REGRESSION-E254-WINE:** rerun the 46 updated older revision-
  sensitive fixtures when selected; older pinned fixtures need adaptation.
- [ ] **ROMDATA-04-FIRAGA-COMPACT-OBJ-BANK-OTHER:** establish descriptor and
  producer ancestry, other selectors/scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-COMPACT-OBJ-BANK-LINUX:** validate publication,
  guest/host readers, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-FIRAGA-COMPACT-OBJ-BANK-USA:** identify and validate
  corresponding USA sources; native Windows also remains unverified.
- [ ] **ROMDATA-REGRESSION-E255-WINE:** rerun the 47 updated older revision-
  sensitive fixtures when selected; older pinned fixtures need adaptation.
- [ ] **ROMDATA-04-FIRAGA-ADJACENT-COMPACT-OBJ-OTHER:** establish remaining
  selectors/sequences, producer ancestry, other scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-ADJACENT-COMPACT-OBJ-LINUX:** validate publication,
  readers, selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-ADJACENT-COMPACT-OBJ-USA:** identify and validate
  corresponding sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E256-WINE:** rerun the 48 updated older revision-
  sensitive fixtures when selected; older pinned fixtures need adaptation.
- [ ] **ROMDATA-04-FIRAGA-6C12C8-OTHER:** establish other selectors, pointers,
  producers and scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-6C12C8-LINUX:** validate publication, readers,
  selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-6C12C8-USA:** identify and validate corresponding
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E257-WINE:** adapt and rerun affected older
  revision-sensitive fixtures, including unchanged-literal assumptions, when
  selected; 49 updated fixtures have not been rerun.
- [ ] **ROMDATA-04-FIRAGA-EB9C0-OTHER:** establish other readers, tables,
  scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-EB9C0-LINUX:** validate readers, selected scene and
  CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-EB9C0-USA:** identify and validate corresponding
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E258-WINE:** adapt and rerun affected older
  revision-sensitive fixtures for E258, including E257 literal assumptions,
  when selected.
- [ ] **ROMDATA-REGRESSION-E259-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-01-FIRAGA-39CB9C-PALETTES:** establish other consumers and
  selected or full use of the additional rows declared at `ae6db8`; the E322
  source plan covers only the first row of each selected palette.
- [ ] **ROMDATA-04-FIRAGA-39CB9C-OTHER:** establish other selectors, producers,
  consumers, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-39CB9C-LINUX:** validate publication, readers,
  selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-39CB9C-USA:** identify and validate corresponding
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E260-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-14D480-OTHER:** establish live selector meaning and
  domain, other callers and scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-14D480-LINUX:** validate publication, readers,
  selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-14D480-USA:** identify and validate corresponding
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E261-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-40E844-OTHER:** establish other indices, source
  allocation/format, consumers and scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-40E844-LINUX:** validate publication, original
  transfer, selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-40E844-USA:** identify and validate corresponding
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E262-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-2D-2E-OTHER:** establish other readers, values,
  scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-2D-2E-LINUX:** validate publication, readers,
  selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-2D-2E-USA:** identify and validate corresponding
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E263-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-EB83-EBC-OTHER:** establish other readers, values,
  scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-EB83-EBC-LINUX:** validate publication, readers,
  selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-EB83-EBC-USA:** identify and validate corresponding
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E264-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-CODE-LITERALS-OTHER:** establish other readers,
  values, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-CODE-LITERALS-LINUX:** validate publication, readers,
  selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-CODE-LITERALS-USA:** identify and validate
  corresponding sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E265-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-MIXED-LITERALS-OTHER:** establish other readers,
  values, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-MIXED-LITERALS-LINUX:** validate publication, readers,
  selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-MIXED-LITERALS-USA:** identify and validate
  corresponding sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E266-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-VALIDATION-STDOUT-BROKEN-PIPE-LINUX:** run dedicated host-side
  runner regressions, including true retirement and output failure cases, when
  Linux testing is selected.
- [ ] **ROMDATA-04-FIRAGA-RESIDUAL-LITERALS-OTHER:** establish other readers,
  values, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-RESIDUAL-LITERALS-LINUX:** validate publication, readers,
  selected scene and CLI when that platform is selected.
- [ ] **ROMDATA-04-FIRAGA-RESIDUAL-LITERALS-USA:** identify and validate
  corresponding sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E267-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-VERTICAL-OTHER:** establish other indices, callers,
  scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-FIRAGA-VERTICAL-LINUX:** validate publication and the
  selected readers, scene and CLI when Linux is selected.
- [ ] **ROMDATA-04-FIRAGA-VERTICAL-USA:** identify and validate corresponding
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E268-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-SCOPED-INDEX2-OTHER:** establish other indices,
  callers and scenes, real BIOS and UI save/Load; the sample lacks PCs.
- [ ] **ROMDATA-04-FIRAGA-SCOPED-INDEX2-LINUX-USA:** validate the changed
  projection on Linux and identify/validate USA; native Windows is unverified.
- [ ] **ROMDATA-REGRESSION-E269-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-PALETTE-SWITCH-OTHER:** establish other readers,
  scenes, real BIOS and UI save/Load; sample executing PCs remain unknown.
- [ ] **ROMDATA-04-FIRAGA-PALETTE-SWITCH-LINUX-USA:** validate the changed
  sources on Linux and identify/validate USA; native Windows is unverified.
- [ ] **ROMDATA-01-FIRAGA-RESIDUAL-CONTEXT-606:** select a targeted longer
  Wine capture or obtain independent source contracts before attributing the
  remaining E302 addresses. E346's 12-frame native-API observer intersects
  none of the E269 residual; its blind spots and stale-PC limits remain.
  [Evidence](../rom_data_runtime.md#e346-firaga-short-native-residual-context).
- [ ] **ROMDATA-REGRESSION-E270-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-14CF-PROJECTION-OTHER:** establish input reachability,
  other readers, scenes, real BIOS and UI save/Load; sample PCs remain unknown.
- [ ] **ROMDATA-04-FIRAGA-14CF-PROJECTION-LINUX-USA:** validate the changed
  sources on Linux and identify/validate USA; native Windows is unverified.
- [ ] **ROMDATA-REGRESSION-E271-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-INDEX2-FIELDS-OTHER:** establish other indices,
  readers/scenes, real BIOS and UI save/Load; sample PCs remain unknown.
- [ ] **ROMDATA-04-FIRAGA-INDEX2-FIELDS-LINUX-USA:** validate the changed
  sources on Linux and identify/validate USA; native Windows is unverified.
- [ ] **ROMDATA-REGRESSION-E272-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-INDIRECT-INDEX2-OTHER:** establish other indices,
  callers and scenes, real BIOS and UI save/Load; sample PCs remain unknown.
- [ ] **ROMDATA-04-FIRAGA-INDIRECT-INDEX2-LINUX-USA:** validate the changed
  source on Linux and identify/validate USA; native Windows is unverified.
- [ ] **ROMDATA-REGRESSION-E273-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-LINKED-TRANSFER-OTHER:** establish other indices,
  callers and scenes, real BIOS and UI save/Load; sample PCs remain unknown.
- [ ] **ROMDATA-04-FIRAGA-LINKED-TRANSFER-LINUX-USA:** validate the changed
  source on Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E274-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-PALETTE-PROJECTION-OTHER:** establish other callers
  and scenes, real BIOS and UI save/Load; sample PCs remain unknown.
- [ ] **ROMDATA-04-FIRAGA-PALETTE-PROJECTION-LINUX-USA:** validate on Linux
  and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E275-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-FIRAGA-CCEC-INDIRECT-OTHER:** establish other indices,
  callers and scenes, real BIOS and UI save/Load; sample PCs remain unknown.
- [ ] **ROMDATA-04-FIRAGA-CCEC-INDIRECT-LINUX-USA:** validate on Linux and
  identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-01-STAR-CROSS-BANK-OTHER:** establish other callers, selectors
  outside the projection, scenes and full animation without imposing guest bounds.
- [ ] **ROMDATA-01-STAR-CROSS-LZ-OTHER:** identify asset/callers and verify
  other scenes, real BIOS, Linux, USA and native Windows.
- [ ] **ROMDATA-04-STAR-CROSS-LITERALS-OTHER:** establish other readers, scenes,
  real BIOS, Linux, USA and native Windows.
- [ ] **ROMDATA-REGRESSION-E292-WINE:** adapt and rerun affected older
  revision-sensitive compact-bank fixtures when selected.
- [ ] **ROMDATA-REGRESSION-E293-WINE:** adapt and rerun affected older
  revision-sensitive observed-LZ fixtures when selected.
- [ ] **ROMDATA-REGRESSION-E294-WINE:** adapt and rerun affected older
  revision-sensitive literal fixtures when selected.
- [ ] **ROMDATA-04-STAR-CROSS-COPIED-TABLES-OTHER:** establish other readers,
  guest domains, scenes, DMA/real BIOS, Linux, USA and native Windows.
- [ ] **ROMDATA-REGRESSION-E295-WINE:** adapt and rerun affected older
  revision-sensitive copied-table fixtures when selected.
- [ ] **ROMDATA-04-STAR-CROSS-INDIRECT-RECORDS-OTHER:** establish other readers,
  pointer/count domains, scenes, real BIOS, Linux, USA and native Windows.
- [ ] **ROMDATA-REGRESSION-E296-WINE:** adapt and rerun affected older
  revision-sensitive indirect-record fixtures when selected.
- [ ] **ROMDATA-04-STAR-CROSS-DESCRIPTORS-OTHER:** establish other readers,
  guest domains, scenes, real BIOS, Linux, USA and native Windows.
- [ ] **ROMDATA-REGRESSION-E297-WINE:** adapt and rerun affected older
  revision-sensitive compact-catalog fixtures when selected.
- [ ] **ROMDATA-04-STAR-CROSS-ROWS-OTHER:** verify other callers, guest domains,
  scenes, real BIOS, Linux, USA and native Windows.
- [ ] **ROMDATA-05-EUR-TYPE2-PHYSICAL-BANK-CENSUS-LINUX:** compare the
  E601 reconstructed ranges and resource owners through native Linux
  `rom-data audit-ownership`. Authenticate the USA layout separately.
- [ ] **ROMDATA-04-EUR-TYPE2-TRANSFER-ORDINARY** Find an original scene
  that reaches a type-2 row newly served by E483. The six retained E460
  captures have no reads in the new file's intervals. Use a verified
  trigger or a retained checkpoint with a matching read, then compare
  the original and file-backed paths in Wine with altered ROM backing.
  Reuse the controlled reader evidence for the bank. Keep the
  conditional selector criterion under
  `ROMDATA-01-EUR-TILEMAP-AUXILIARY-SELECTOR`.
  [Bank](../rom_data_runtime.md#e483-european-type-2-transfer-resource).
- [ ] **ROMDATA-05-EUR-TYPE45-PHYSICAL-BANK-CENSUS-LINUX:** compare the
  E602 physical range and alignment joins through native Linux
  `rom-data audit-ownership`. Authenticate USA source formats separately.
- [ ] **ROMDATA-04-EUR-TYPE45-DIRECT-TRANSFERS-ORDINARY** Find original
  scenes that read newly persisted E484 controls for types 4 and 5.
  The six E460 address inventories have no reads in those intervals.
  Once a trigger or retained checkpoint has a positive read, compare
  the original and file-backed paths in Wine with altered ROM backing.
  [Bank](../rom_data_runtime.md#e484-european-direct-tilemap-transfer-controls).
- [ ] **ROMDATA-01-EUR-TILEMAP-AUXILIARY-SELECTOR:** for the separate
  primary ID 360 path, identify which writers update the object selected
  by dispatcher field `+4` before queue state 4. Prove the live
  `+0xe6` domain, including the E453 source object `+0x104` copies,
  the context byte plus `0x36` writer and indirect writers. For an
  ordinary trace, obtain a source-backed state-37 command-11 input or a
  verified later checkpoint. Establish ordinary use of both modes and
  resolve secondary ID 361 for indirect entries or live event indices
  outside the declared directory.
- [ ] **ROMDATA-01-EUR-MODE7-OTHER-ROOTS** Extend the combined E446/E451
  inventory when an additional original producer or indirect caller is
  proved. Trace live changes to forwarded or retained arguments, including
  selector values outside the bounded task descriptor catalogs.
- [ ] **ROMDATA-01-EUR-TILEMAP-MODE3-LIVE-SOURCE** Obtain a source-backed
  input that supplies mode 3 at original load `080da560`, or prove an
  additional producer from a live or indirect path. Record the exact
  pointer, full encoded extent and reader before adding it to extraction.
- [ ] **ROMDATA-04-EUR-TILEMAP-ORIGIN-POINTERS-ORDINARY** Verify an
  original scene that reaches one of the newly published E485 literals.
  E460 samples only earlier owners. Once a checkpoint or action has
  a positive read, compare the original and file-backed runs in Wine
  with altered backing. Keep the indexed and indirect callers under
  their existing criteria.
  [E485](../rom_data_runtime.md#e485-european-tilemap-origin-references).
- [ ] **ROMDATA-04-EUR-TILEMAP-ID345-TRANSFER-BANK** E480 persists the
  3,742 LZ77 bytes outside the E302 manifest and verifies standard
  preparation, attachment and the slot-1 replay. E487 confirms coverage
  of all 4,358 planned bytes in E310. E470 verifies original reads for
  slots 2 and 4, and E488 verifies their managed replays. Further ordinary
  selectors and translated guest execution remain open.
- [ ] **ROMDATA-05-EUR-TILEMAP-ID345-METADATA-CLI** Verify fresh
  e302-d301 creation with the default CLI writer under Wine. E469
  verifies the preparation transaction, reuse and the CLI verify handler
  with an injected writer for the E301 files.
- [ ] **ROMDATA-04-EUR-TILEMAP-LIST-DIRECTORIES-RUNTIME** Establish live use
  of the additional E446/E451 directories and the E458 alternate type-4
  row. E479 loads the complete E457 stream bank from verified resources
  and preserves the origin byte pairs. E477 verifies the first two
  ordinary E461 routes. E478 loads all 96 newly owned E461 control
  bytes from its file. E484 verifies the original dispatcher for all
  145 known type-4 and type-5 rows, including the alternate row. E486
  verifies the extracted controls for all 335 bounded directory pairs. The other
  constructor and geometry calls still need verified live table indices
  and attributable reads.
  Preserve selected row windows, shared targets, original bounds and
  existing owners at `3aba8b` and `3abd78..3abd7c`.
  Reuse E460 as a baseline for the three already-owned streams. For each
  remaining ordinary route, use a source-backed input and compare the
  end result with the selected ranges altered in the managed backing.
  E489 bounds the preceding compact-cell record and the start of the
  tilemap bank at `af1818`. Any distinct mode-3 bank needs a verified
  additional producer under ROMDATA-01-EUR-TILEMAP-MODE3-LIVE-SOURCE.
- [ ] **ROMDATA-04-EUR-TILEMAP-3A1C58-ORDINARY** Establish ordinary reads
  at `080fef36` and compare both managed selectors with altered backing.
  The E463 IN-13 candidate for task 130 needs a battle input. Task 133
  needs a checkpoint with a suitable active job or a source-backed job
  change.
- [ ] **ROMDATA-05-EUR-MODE7-STREAM-EXTENTS-LINUX** Repeat the selected source
  extent and ownership audits for E445 through E447 on the native Linux CLI
  when selected. Authenticate the USA dispatch and bounds separately when
  USA is in scope.
- [ ] **ROMDATA-05-EUR-TYPE3-TRANSFER-EXTENTS-LINUX** Repeat the E448 source
  extent and ownership audit on the native Linux CLI when selected.
  Authenticate USA row, descriptor, wrapper and payload bounds separately.
- [ ] **ROMDATA-05-EUR-TYPE3-CURRENT-OWNERSHIP-LINUX** Repeat the E481
  combined E448/E452 ownership and residual audit on native Linux.
  Authenticate the corresponding USA projections separately.
- [ ] **ROMDATA-05-EUR-TYPE3-TRANSFER-RESOURCES-LINUX** Repeat E482
  preparation, reuse, split-descriptor, bus, SWI, DMA and Shell replay
  checks on native Linux. Authenticate and verify the USA bank and
  ordinary input separately.
- [ ] **ROMDATA-05-EUR-TYPE2-TRANSFER-EXTENTS-LINUX** Repeat the E449 list and
  rectangle-window audit on the native Linux CLI when selected. Authenticate
  the USA reader and list and rectangle bounds separately.
- [ ] **ROMDATA-05-EUR-TYPE2-TRANSFER-RESOURCES-LINUX** Verify preparation,
  reuse, split ownership, mirrored bus and ABI reads, and the original
  rectangle-list reader on native Linux. Authenticate and verify the
  corresponding USA bank separately.
  [E483](../rom_data_runtime.md#e483-european-type-2-transfer-resource).
- [ ] **ROMDATA-05-EUR-TYPE5-TRANSFER-EXTENTS-LINUX** Repeat the E450 byte-stream
  ownership audit on the native Linux CLI when selected. Authenticate the USA
  initializer, byte reader and sources separately.
- [ ] **ROMDATA-05-EUR-TYPE45-DIRECT-TRANSFERS-LINUX** Repeat E484
  publication, reuse, split ownership, mirrored ABI reads and the
  original dispatcher for both types on native Linux. Authenticate the
  corresponding USA controls and stream bounds separately.
  [E484](../rom_data_runtime.md#e484-european-direct-tilemap-transfer-controls).
- [ ] **ROMDATA-05-EUR-TILEMAP-DIRECT-SETUPS-LINUX** Repeat the E451 ownership
  audit on the native Linux CLI when selected. Authenticate the USA task
  catalog, argument setup and linked lists separately when USA is in scope.
- [ ] **ROMDATA-05-EUR-TILEMAP-ADDITIONAL-SOURCE-EXTENTS-LINUX** Repeat the
  E452 linked source audit on the native Linux CLI when selected. Verify the
  USA source formats and bank bounds separately when USA is in scope.
- [ ] **ROMDATA-05-EUR-TILEMAP-DIRECTORY-SOURCES-LINUX** Verify the
  E310 directory control file, E309 attachment and original literal,
  pointer and count loads on native Linux. Authenticate the USA
  directories and selector bounds independently.
  [E486](../rom_data_runtime.md#e486-european-transfer-list-directory-sources).
- [ ] **ROMDATA-05-EUR-TILEMAP-VERIFIED-SOURCE-COVERAGE-LINUX** Repeat
  the E487 ownership audit with the native Linux CLI. Independently
  authenticate the corresponding USA bank boundaries and selector
  projections before auditing USA ownership.
  [E487](../rom_data_runtime.md#e487-european-tilemap-source-coverage).
- [ ] **ROMDATA-05-EUR-TILEMAP-STREAM-BANK-LINUX** Verify the E457 combined
  bank and reference ownership through the native Linux CLI. Authenticate
  the USA bank separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-MODE3-SOURCE-ROUTES-LINUX** Repeat the
  E489 routing ownership audit on native Linux. Verify the corresponding
  USA dispatcher and its producer bounds separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-STREAM-BANK-BUS-LINUX** Repeat the E475
  altered-backing bus and original reader comparison on native Linux.
  Verify the USA dispatch and stream bounds separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-STREAM-BANK-PERSISTENT-LINUX** Repeat
  E479 publication, reuse, attachment and altered-backing readers on
  native Linux. Authenticate and verify the corresponding USA family
  separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-ID345-LZ77-PERSISTENT-LINUX** Repeat
  E480 publication, reuse and altered-backing bus, DMA, SWI and slot-1
  replay checks on native Linux. Authenticate the USA directory,
  stream extents and ordinary input separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-ID345-SLOT2-SLOT4-MANAGED-LINUX** Repeat
  the E488 altered-backing Firaga and Soil Evidence pairs on native
  Linux. Authenticate the corresponding USA selectors, owners and inputs
  independently before replaying them.
  [E488](../rom_data_runtime.md#e488-european-task-345-slot-2-and-slot-4-replays).
- [ ] **ROMDATA-05-EUR-TILEMAP-E461-DISPATCH-LINUX** Verify the E476
  dispatcher and both direct IN-08 continuations on native Linux.
  Authenticate the USA state table and source callers separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-E461-MANAGED-LINUX** Repeat the E477
  altered-backing reads of the 12 indexed slots and both ordinary
  IN-08 pairs on native Linux. Authenticate the USA group boundaries,
  readers and continuation inputs separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-E461-PERSISTENT-LINUX** Repeat E478
  publication, reuse, normal activation and altered-backing reads on
  native Linux. Verify the authenticated USA model separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-LITERAL-CALLERS-LINUX** Verify the E458
  literal and table references, alternate list and origin-byte ownership
  through the native Linux CLI. Authenticate the USA readers and tables
  separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-GEOMETRY-CALLERS-LINUX** Verify the E459
  branch census and six reuse paths through the native Linux CLI.
  Authenticate the USA call sites and source arguments separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-ORIGIN-POINTERS-LINUX** Verify E309
  publication, E308 attachment, mirrored ABI reads and the 153
  original literal loads on native Linux. Authenticate the USA
  reference bank separately.
  [E485](../rom_data_runtime.md#e485-european-tilemap-origin-references).
- [ ] **ROMDATA-05-EUR-TILEMAP-RETAINED-READS-LINUX** Verify the E460
  mixed interval merge and retained sample ownership with the native
  Linux CLI. Collect and authenticate USA windows separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-INDEX-PRODUCERS-LINUX** Verify the
  E461 selectors, linked rows and ownership through the native Linux CLI.
  Authenticate the USA constructor, state and table paths separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-ACTION-ROUTES-LINUX** Verify the E462
  dispatcher and complete action/descriptor join through the native Linux
  CLI. Authenticate the USA source mappings separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-ACTION-CHECKPOINTS-LINUX** Verify the
  E463 learned-bit reader and retained candidate state load on Linux.
  Authenticate the USA roster and job layouts separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-PROTECT-MENU-LINUX** Verify the E464
  selected IN-08 deployment and White Magic input on native Linux.
  Select a source-backed USA case separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-WHITE-MAGIC-READS-LINUX** Recheck the
  E465 task-345 slot-zero interpreter trace on Linux. Authenticate the
  corresponding USA dispatch and transfer sources separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-ID345-BANK-COVERAGE-LINUX** Verify the
  E466 whole-bank plan and owner splits on the native Linux CLI.
  Authenticate the USA directory and linked source extents separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-BANK-PLAN-CLI-LINUX** Run E467's planner
  and audit on the native Linux CLI against the same E466 reference and
  run the focused LZ77 tests. The USA layout and native Windows remain
  separate checks.
- [ ] **ROMDATA-05-EUR-TILEMAP-ID345-METADATA-LINUX** Verify the E468
  ownership, mixed cartridge reads and guarded Shell replay on native
  Linux. Repeat the E469 publication and reuse check on native Linux.
  Native Windows and the USA layout remain separate checks.
- [ ] **ROMDATA-05-EUR-TILEMAP-ID345-SELECTOR-ROUTES-LINUX** Verify the
  E470 candidate projection and retained slot-2 and slot-4 traces on
  native Linux. Authenticate the USA catalogs and routes separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-ID345-SLOT1-ORDINARY-LINUX** Replay
  the E471 saved target and verify the action, slot-1 table reads and
  all 57 input bytes on native Linux. Authenticate the USA route separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-ID345-SLOT1-MANAGED-LINUX** Repeat the
  E474 complete-bank bus, ABI, DMA and SWI checks and guarded slot-1
  replay on native Linux. Compare E472 control attribution, input
  binding, audio, video, clock and state. Verify the USA route and
  bank layout separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-AUXILIARY-REGISTERED-SLOTS-LINUX** Verify the
  E453 registration message and selector projections on the native Linux
  CLI. Authenticate the corresponding USA route separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-AUXILIARY-ID360-ACTOR-LINUX** Verify the E454
  dispatcher, queue and selector call links on the native Linux CLI.
  Authenticate the USA actor source separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-AUXILIARY-COMMAND11-LINUX** Verify the E455
  command-reader and queue-entry instructions on the native Linux CLI.
  Authenticate the USA command route separately.
- [ ] **ROMDATA-05-EUR-TILEMAP-AUXILIARY-SECONDARY-CALLERS-LINUX** Verify
  the E456 caller and directory join on the native Linux CLI. Authenticate
  the USA constructor and source bounds separately.
- [ ] **ROMDATA-REGRESSION-E298-WINE:** adapt and rerun affected older
  revision-sensitive tilemap/descriptor/row fixtures when selected.
- [ ] **ROMDATA-01-STAR-CROSS-LINUX-USA:** verify selected coverage on Linux,
  identify and validate USA and check native Windows separately.
- [ ] **ROMDATA-01-ROULETTE-OTHER-READERS:** investigate interpreter, host,
  other scenes and full-ROM coverage separately; native PCs remain hints.
- [ ] **ROMDATA-04-WHITE-FLOWERS-INDEXED-ARCHIVES-OTHER:** establish other
  ordinary language scenes, callers, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E276-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-INDEXED-ARCHIVES-LINUX-USA:** validate on
  Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-04-WHITE-FLOWERS-QUEUED-ROWS-OTHER:** establish the other
  ordinary selector path, callers and scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E277-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-QUEUED-ROWS-LINUX-USA:** validate on Linux
  and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-04-WHITE-FLOWERS-3C94BC-OTHER:** establish other ordinary
  programs, callers and scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E278-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-3C94BC-LINUX-USA:** validate on Linux and
  identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-04-WHITE-FLOWERS-FOUR-LITERAL-POOLS-OTHER:** establish other
  readers, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E279-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-FOUR-LITERAL-POOLS-LINUX-USA:** validate on
  Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-04-WHITE-FLOWERS-EIGHT-LITERAL-POOLS-OTHER:** establish other
  readers, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E280-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-EIGHT-LITERAL-POOLS-LINUX-USA:** validate on
  Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-04-WHITE-FLOWERS-TEN-LITERAL-POOLS-OTHER:** establish other
  readers, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E281-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-TEN-LITERAL-POOLS-LINUX-USA:** validate on
  Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-04-WHITE-FLOWERS-THIRTEEN-LITERAL-POOLS-OTHER:** establish other
  readers, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E282-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-THIRTEEN-LITERAL-POOLS-LINUX-USA:** validate on
  Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-04-WHITE-FLOWERS-TWENTY-EIGHT-LITERAL-POOLS-OTHER:** establish
  other readers, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E283-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-TWENTY-EIGHT-LITERAL-POOLS-LINUX-USA:**
  validate on Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-04-WHITE-FLOWERS-SIXTY-TWO-LITERAL-POOLS-OTHER:** establish
  other readers, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E284-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-SIXTY-TWO-LITERAL-POOLS-LINUX-USA:**
  validate on Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-04-WHITE-FLOWERS-REMAINING-LITERAL-POOLS-OTHER:** establish
  other readers, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E285-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-REMAINING-LITERAL-POOLS-LINUX-USA:**
  validate on Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E286-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-032E-SWITCH-OTHER:** verify other readers,
  selector ancestry, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-WHITE-FLOWERS-032E-SWITCH-LINUX-USA:** validate on Linux
  and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E287-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-RESIDUAL-SWITCHES-OTHER:** verify other readers,
  selector ancestry, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-WHITE-FLOWERS-RESIDUAL-SWITCHES-LINUX-USA:** validate on
  Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E288-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-MIXED-HELPER-RETURN:** investigate the
  original `0bbffc` out-of-domain helper return and any resulting later reads.
- [ ] **ROMDATA-04-WHITE-FLOWERS-MIXED-SWITCHES-OTHER:** verify other readers,
  selector ancestry, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-04-WHITE-FLOWERS-MIXED-SWITCHES-LINUX-USA:** validate on Linux
  and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E289-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-FINAL-SWITCHES-OTHER:** verify other readers,
  selector ancestry, scenes, real BIOS and UI save/Load.
- [ ] **ROMDATA-REGRESSION-E290-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-397B1E-LINUX-USA:** validate on Linux and
  identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-01-WHITE-FLOWERS-397B1E-DOMAIN:** identify producer ancestry,
  true asset extent, other readers and all possible initial cursor values.
- [ ] **ROMDATA-REGRESSION-E291-WINE:** adapt and rerun affected older
  revision-sensitive fixtures when selected.
- [ ] **ROMDATA-04-WHITE-FLOWERS-ISOLATED-VALUES-LINUX-USA:** validate on Linux
  and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-01-WHITE-FLOWERS-ISOLATED-SAMPLE:** determine full source
  extents, ancestry and other readers for the E397/E400 bounded projections.
- [ ] **ROMDATA-04-WHITE-FLOWERS-FINAL-SWITCHES-LINUX-USA:** validate on Linux
  and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-01-WHITE-FLOWERS-LOW-LITERAL-CANDIDATES:** authenticate the
  remaining lower-ROM candidate instruction contexts and source ownership.
- [ ] **ROMDATA-01-WHITE-FLOWERS-RESIDUAL:** investigate other data readers and
  scenes; the selected address-only sample has no unclassified bytes outside
  the copied-code support block and does not prove full-ROM coverage.
- [ ] **ROMDATA-01-COPIED-IWRAM-CODE-DEPENDENCY:** the inventory excludes
  executable code from decoded assets and retains this block in ROM. A separate
  code-migration design and validation are required for ROM-free startup; do
  not publish the block as a decoded data asset.
- [ ] **ROMDATA-01-WHITE-FLOWERS-LINUX-USA:** repeat selected validation on
  Linux and identify/validate USA; native Windows remains unverified.
- [ ] **ROMDATA-01-FIRAGA-SCENE-RESIDUAL:** attribute the E302 sampled
  addresses to original readers and source contracts; zero remain outside E275
  source ownership in the selected E302 sample, but individual executing PCs
  and conditional ancestry remain open. Preserve code or other justified
  exclusions separately.
  Other scenes, consumers and full-ROM coverage remain open.
- [ ] **ROMDATA-01-FIRAGA-SCENE-LINUX:** reproduce the selected inventory and
  equivalent scene on Linux when that platform is selected.
- [ ] **ROMDATA-01-FIRAGA-SCENE-USA:** identify a corresponding USA scene and
  validate it when that region is selected; native Windows also remains open.
- [ ] **ROMDATA-01-SOIL-UPPER-NATIVE-CONTEXTS:** determine reader and caller
  ancestry for the 40 E285 outside-scope bytes near `ae71be..ae787c`; E248
  source ownership does not establish attribution or other scenes.
- [ ] **ROMDATA-01-SOIL-14D6D8-OTHER:** establish other callers/scenes, real
  BIOS and UI save/Load behavior; no complete guest index domain is inferred.
- [ ] **ROMDATA-04-SOIL-14D6D8-LINUX:** validate readers, transfers, scene and
  CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-14D6D8-USA:** identify corresponding USA sources;
  native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E240-WINE:** rerun affected older revision-sensitive
  tests when selected; earlier acceptance is preserved but E240 expectations
  were not rerun.
- [ ] **ROMDATA-01-SOIL-146-LITERALS-OTHER:** establish other callers/scenes,
  real BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-SOIL-146-LITERALS-LINUX:** validate readers, transfers,
  scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-146-LITERALS-USA:** identify corresponding USA
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E239-WINE:** rerun affected older revision-sensitive
  tests when selected; earlier acceptance is preserved but E239 expectations
  were not rerun.
- [ ] **ROMDATA-01-SOIL-REMAINING-SWITCHES-OTHER:** establish selector writers,
  other callers/scenes, real BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-SOIL-REMAINING-SWITCHES-LINUX:** validate readers, transfers,
  scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-REMAINING-SWITCHES-USA:** identify corresponding USA
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E238-WINE:** rerun affected older revision-sensitive
  tests when selected; earlier acceptance is preserved but E238 expectations
  were not rerun.
- [ ] **ROMDATA-01-SOIL-A83C2-OTHER:** establish selector writers, other
  callers/scenes, real BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-SOIL-A83C2-LINUX:** validate readers, transfers, scene and
  CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-A83C2-USA:** identify corresponding USA sources;
  native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E237-WINE:** rerun affected older revision-sensitive
  tests when selected; earlier acceptance is preserved but E237 expectations
  were not rerun.
- [ ] **ROMDATA-04-SOIL-E3838-OTHER:** establish other consumers and scenes,
  real BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-SOIL-E3838-LINUX:** validate readers, fallback, transfers,
  scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-E3838-USA:** identify corresponding USA sources;
  native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E234-WINE:** rerun affected older revision-sensitive
  tests when selected; prior acceptance remains valid but E234 expectations
  were not rerun.
- [ ] **ROMDATA-01-SOIL-E235-UPPER-READS:** identify source formats and readers
  for the remaining 285 upper sampled bytes. E273 finds 20 list-offset matches;
  E274/E275 identify and integrate the two 44-byte metadata intervals.
  Other formats, readers and ownership remain open. [Evidence](../rom_data_runtime.md#e273-soil-evidence-list-adjacent-layout).
- [ ] **ROMDATA-01-SOIL-6C173C-OTHER:** establish other selectors, producers,
  readers and scenes; real BIOS and UI save/Load remain open.
- [ ] **ROMDATA-04-SOIL-6C173C-LINUX:** validate metadata readers, transfers,
  scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-6C173C-USA:** identify corresponding USA metadata and
  validate its use; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E236-WINE:** rerun affected older revision-sensitive
  tests when selected; earlier acceptance is preserved but E236 expectations
  were not rerun.
- [ ] **ROMDATA-01-SOIL-SPRITE-LISTS-PRODUCER:** establish pointer producers,
  complete asset domain and other guest/host consumers; other scenes, real BIOS
  and UI save/Load remain open.
- [ ] **ROMDATA-04-SOIL-SPRITE-LISTS-LINUX:** validate guest and host readers,
  transfers, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-SPRITE-LISTS-USA:** identify corresponding USA sources;
  native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E235-WINE:** rerun affected older revision-sensitive
  tests when selected; prior acceptance remains valid but E235 expectations
  were not rerun.
- [ ] **ROMDATA-01-SOIL-E3838-DOMAIN:** establish index writers, complete domain,
  other readers and source extent without treating observed indices as a guard.
- [ ] **ROMDATA-04-SOIL-EVIDENCE-LITERALS-OTHER:** establish other callers,
  source domains and scenes, real-BIOS behavior and UI save/Load.
- [ ] **ROMDATA-04-SOIL-EVIDENCE-LITERALS-LINUX:** validate affected readers,
  boundaries, transfers, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-EVIDENCE-LITERALS-USA:** identify and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E233-WINE:** rerun affected older revision-sensitive
  tests when selected; their previous acceptance remains valid but updated
  E233 expectations are unverified.
- [ ] **ROMDATA-04-SOIL-EVIDENCE-LZ-OTHER:** establish asset identity, other
  scenes and consumers, real-BIOS behavior and UI save/Load.
- [ ] **ROMDATA-01-SOIL-EVIDENCE-LINUX:** validate affected readers, transfers,
  scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-SOIL-EVIDENCE-LZ-USA:** identify and authenticate USA
  sources; native Windows remains unverified.
- [ ] **ROMDATA-REGRESSION-E232-WINE:** rerun affected older revision-sensitive
  reader tests when selected, including the interleaved LZ test; their earlier
  accepted evidence remains valid; E232 and later expectations were not rerun.
- [ ] **ROMDATA-04-BLUE-SCREW-SOURCES-OTHER:** establish other readers, source
  domains and scenes, real-BIOS and UI save/Load; scopes may nest.
- [ ] **ROMDATA-04-BLUE-SCREW-SOURCES-LINUX:** validate affected readers,
  boundaries, transfers, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-BLUE-SCREW-SOURCES-USA:** identify and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-01-BLUE-SCREW-LINUX:** validate affected readers and scene on
  Linux when selected; USA and native Windows remain unverified.
- [ ] **ROMDATA-04-BANK-SWITCH-DESTINATIONS-OTHER:** establish other readers,
  selector domains and scenes, real-BIOS and UI save/Load; scopes may nest.
- [ ] **ROMDATA-04-BANK-SWITCH-DESTINATIONS-LINUX:** validate affected readers,
  boundaries, transfers, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-BANK-SWITCH-DESTINATIONS-USA:** identify and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-BANK-OBSERVED-LITERALS-OTHER:** establish other readers,
  source extents, scenes, real-BIOS and UI save/Load; scopes may nest.
- [ ] **ROMDATA-04-BANK-OBSERVED-LITERALS-LINUX:** validate affected readers,
  boundaries, transfers, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-BANK-OBSERVED-LITERALS-USA:** identify and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-01-F09-HISTORICAL-OTHER:** establish other readers, source
  domains and scenes; validate affected paths on Linux and USA when selected.
- [ ] **ROMDATA-01-POST-INDEXED-LOWER-READERS:** establish other readers,
  executing PCs, source domains and scenes. All 1,068 lower bytes in the E170
  sample now have declared sources (`aqz4qh3s`); 3,600 high bytes lie in the
  copied IWRAM code-support block retained in ROM by the existing contract.
  Linux, USA and native Windows remain open.
  [Evidence](../rom_data_runtime.md#e246-full-post-indexed-inventory-reconciliation).
- [ ] **ROMDATA-04-POST-INDEXED-ANCHORED-LITERALS-OTHER:** establish executing
  PCs, other callers, source extents, scenes, real-BIOS and UI save/Load.
- [ ] **ROMDATA-04-POST-INDEXED-ANCHORED-LITERALS-LINUX:** validate affected
  readers, boundaries, transfers, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-POST-INDEXED-ANCHORED-LITERALS-USA:** identify and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-POST-INDEXED-OBSERVED-LITERALS-OTHER:** establish other
  callers, source extents, scenes, real-BIOS and UI save/Load; scopes may nest.
- [ ] **ROMDATA-04-POST-INDEXED-OBSERVED-LITERALS-LINUX:** validate affected
  readers, boundaries, transfers, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-POST-INDEXED-OBSERVED-LITERALS-USA:** identify and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-01-E207-HOME-OTHER:** establish other readers, source domains,
  scenes, real-BIOS and UI save/Load; this sample does not prove full coverage.
- [ ] **ROMDATA-01-E207-HOME-LINUX:** validate affected readers, transfers,
  home scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E207-HOME-USA:** identify and authenticate corresponding USA
  sources; native Windows remains unverified.
- [ ] **ROMDATA-04-EUR-HOME-OBSERVED-CODE-OTHER:** establish other callers,
  selectors, scenes, real-BIOS and UI save/Load; scopes may include nested reads.
- [ ] **ROMDATA-04-EUR-HOME-OBSERVED-CODE-LINUX:** validate publication, readers,
  boundaries, transfers, home scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-EUR-HOME-OBSERVED-CODE-USA:** identify and authenticate the
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-EUR-HOME-THUMB-LITERALS-OTHER:** establish other readers,
  scenes, literal pools, real-BIOS and UI save/Load; anchors are static.
- [ ] **ROMDATA-04-EUR-HOME-THUMB-LITERALS-LINUX:** validate publication, readers,
  boundaries, transfers, home scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-EUR-HOME-THUMB-LITERALS-USA:** identify and authenticate the
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-01-E215-LLEDNAR-LINUX:** validate the selected battle path and
  any migrated consumers on Linux when selected; USA remains unverified.
- [ ] **ROMDATA-02-E216-BATTLE-OBJ-OTHER:** establish remaining readers,
  sequence/index domains, scenes, real-BIOS and UI save/Load behavior.
- [ ] **ROMDATA-02-E216-BATTLE-OBJ-LINUX:** validate publication, readers,
  boundaries, host/transfer paths, scene use and CLI on Linux when selected.
- [ ] **ROMDATA-02-E216-BATTLE-OBJ-USA:** identify and authenticate any
  corresponding USA source; native Windows remains unverified.
- [ ] **ROMDATA-02-E217-BATTLE-OBJ-SUPPORT-OTHER:** identify the `397fb4` word,
  other callback/lookup consumers, index domains, scenes, real-BIOS and UI save/Load.
- [ ] **ROMDATA-02-E217-BATTLE-OBJ-SUPPORT-LINUX:** validate publication,
  reader/branch ABI, boundaries, scene use and CLI on Linux when selected.
- [ ] **ROMDATA-02-E217-BATTLE-OBJ-SUPPORT-USA:** identify and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-02-E218-INDEXED-RECORDS16-OTHER:** establish remaining field
  meanings, readers, index domains, scenes, real-BIOS and UI save/Load behavior.
- [ ] **ROMDATA-02-E218-INDEXED-RECORDS16-LINUX:** validate publication,
  readers, boundaries, transfers, scene use and CLI on Linux when selected.
- [ ] **ROMDATA-02-E218-INDEXED-RECORDS16-USA:** identify and authenticate
  corresponding USA records; native Windows remains unverified.
- [ ] **ROMDATA-04-3959A4-OTHER:** establish value meanings, remaining guest
  indices/readers and scenes, real-BIOS and UI save/Load behavior.
- [ ] **ROMDATA-04-3959A4-LINUX:** validate publication, original readers,
  boundaries, transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-3959A4-USA:** identify and authenticate any corresponding
  USA source; native Windows remains unverified.
- [ ] **ROMDATA-04-THUMB-SWITCHES-OTHER:** attribute other control tables and
  literals, additional indices/consumers/scenes, real-BIOS and UI save/Load.
- [ ] **ROMDATA-04-THUMB-SWITCHES-LINUX:** validate publication, readers,
  boundaries, transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-THUMB-SWITCHES-USA:** identify and authenticate corresponding
  USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-THUMB-LITERALS-OTHER:** attribute other literal words,
  consumers, scenes, real-BIOS and UI save/Load; do not infer pointed-to assets.
- [ ] **ROMDATA-04-THUMB-LITERALS-LINUX:** validate publication, readers,
  mixed boundaries, transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-THUMB-LITERALS-USA:** identify and authenticate corresponding
  USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-THUMB-LITERALS-ANCHORED-OTHER:** attribute other literal
  words, consumers, scenes, real-BIOS and UI save/Load; static anchors do not
  prove executing PCs in E215 or identify pointed-to assets.
- [ ] **ROMDATA-04-THUMB-LITERALS-ANCHORED-LINUX:** validate publication,
  readers, boundaries, transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-THUMB-LITERALS-ANCHORED-USA:** identify and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-LLEDNAR-LITERAL-SITES-OTHER:** attribute remaining words,
  readers, scenes, real-BIOS and UI save/Load; scoped observations can include
  nested accesses and do not establish complete pools or pointed-to assets.
- [ ] **ROMDATA-04-LLEDNAR-LITERAL-SITES-LINUX:** validate publication, readers,
  boundaries, transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-LLEDNAR-LITERAL-SITES-USA:** identify and authenticate the
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-01-E215-LLEDNAR-RESIDUE-OTHER:** establish remaining source
  domains and other callers, scenes, real-BIOS and UI save/Load. The completed
  address-only sample does not prove full coverage. Do not impose a guest cap.
- [ ] **ROMDATA-01-E215-LLEDNAR-RESIDUE-LINUX:** validate publication, readers,
  boundaries, transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E215-LLEDNAR-RESIDUE-USA:** identify and authenticate the
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-EUR-OBJ-DERIVED-TABLES-OTHER:** verify other readers, scenes,
  real-BIOS and UI save/Load; preserve reserved-shape physical reads.
- [ ] **ROMDATA-04-EUR-OBJ-DERIVED-TABLES-LINUX:** validate publication, readers,
  boundaries, transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-EUR-OBJ-DERIVED-TABLES-USA:** identify and authenticate the
  corresponding USA views; native Windows remains unverified.
- [ ] **ROMDATA-04-EUR-14CF18-MASKS-OTHER:** verify other callers, index domains,
  scenes, real-BIOS and UI save/Load; preserve original outside-index behavior.
- [ ] **ROMDATA-04-EUR-14CF18-MASKS-LINUX:** validate publication, readers,
  boundaries, transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-EUR-14CF18-MASKS-USA:** identify and authenticate the
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-EUR-39A5C8-OTHER:** verify other callers, selector paths,
  scenes, real-BIOS and UI save/Load; preserve original outside-range behavior.
- [ ] **ROMDATA-04-EUR-39A5C8-LINUX:** validate publication, readers, boundaries,
  transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-EUR-39A5C8-USA:** identify and authenticate the corresponding
  USA source; native Windows remains unverified.
- [ ] **ROMDATA-04-EUR-3AD16E-LOOKUP-OTHER:** establish semantic domain and other
  callers, scenes, real-BIOS and UI save/Load; retain outside-window behavior.
- [ ] **ROMDATA-04-EUR-3AD16E-LOOKUP-LINUX:** validate publication, readers,
  boundaries, transfers, battle scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-EUR-3AD16E-LOOKUP-USA:** identify and authenticate the
  corresponding USA source; native Windows remains unverified.
- [ ] **ROMDATA-02-E214-SIGNED-LOOKUP-OTHER:** establish remaining indices,
  consumers, ordinary reader PCs, scenes, real-BIOS and UI save/Load behavior.
- [ ] **ROMDATA-02-E214-SIGNED-LOOKUP-LINUX:** validate publication, readers,
  boundaries, scene use and CLI on Linux when selected.
- [ ] **ROMDATA-02-E214-SIGNED-LOOKUP-USA:** identify and authenticate any
  corresponding USA source; native Windows remains unverified.
- [ ] **ROMDATA-02-E213-TILEMAP-LOOKUP-OTHER:** establish other consumers,
  alternate entries, scenes, real-BIOS and UI save/Load behavior.
- [ ] **ROMDATA-02-E213-TILEMAP-LOOKUP-LINUX:** validate publication, original
  drawing, boundaries, scene use and CLI on Linux when selected.
- [ ] **ROMDATA-02-E213-TILEMAP-LOOKUP-USA:** identify and authenticate any
  corresponding USA source; native Windows remains unverified.
- [ ] **ROMDATA-02-E211-HOME-INDEXED-OTHER:** establish additional ordinary
  consumers, modes and scenes, real-BIOS and UI save/Load behavior.
- [ ] **ROMDATA-02-E211-HOME-INDEXED-LINUX:** validate publication, original
  readers, mixed boundaries, scene use and CLI on Linux when selected.
- [ ] **ROMDATA-02-E211-HOME-INDEXED-USA:** identify and authenticate any
  corresponding USA archives; native Windows remains unverified.
- [ ] **ROMDATA-02-E210-RELATIVE-GRAPHICS-OTHER:** establish ordinary use of
  other indices and scenes, remaining callers, real-BIOS paths and UI save/Load.
- [ ] **ROMDATA-02-E210-RELATIVE-GRAPHICS-LINUX:** validate publication, readers,
  boundaries, ordinary use and CLI on Linux when selected.
- [ ] **ROMDATA-02-E210-RELATIVE-GRAPHICS-USA:** identify and authenticate any
  corresponding USA directory and streams when regional work resumes; native
  Windows remains pending.
- [ ] **ROMDATA-01-E186-COMPACT-RECORDS-LINUX:** repeat publication, original
  readers, boundaries, affected scene and CLI on Linux.
- [ ] **ROMDATA-01-E186-COMPACT-RECORDS-USA:** locate and authenticate equivalent
  USA records and validate their consumers; native Windows remains pending too.
- [ ] **ROMDATA-01-E187-SOUND-SCHEDULES-LINUX:** run publication, original
  readers, mixed boundaries, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E187-SOUND-SCHEDULES-USA:** locate and authenticate the
  corresponding USA tables and consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E187-SOUND-SCHEDULES-OTHER:** classify the separately rooted
  adjacent rows, the E186 record root `109628`, other schedules and consumers.
- [ ] **ROMDATA-04-EUR-TIMED-SOUND-BANKS-ORDINARY:** reach representative
  callers through ordinary gameplay and verify the complete scheduler,
  indirect producers, translated dispatch and original BIOS paths. The 600-frame
  Red Spring Wine observation `_sl6hnxe` had zero new E539 typed reads despite
  matching state, clock, video, OAM, dispatch and audio with altered backing;
  protected address join `w7moq4q8` also found zero new-span reads in six
  other retained scene windows for their selected readers. Choose a scene with
  evidence of a new-bank caller.
- [ ] **ROMDATA-05-EUR-TIMED-SOUND-BANKS-LINUX:** repeat the selected source
  binding, attachment and original caller checks on native Linux after the
  EUR/Wine implementation passes.
- [ ] **ROMDATA-05-TIMED-SOUND-BANKS-USA:** authenticate the equivalent
  regional scheduler and source banks before USA validation. Native Windows
  remains deferred.
- [ ] **ROMDATA-01-E187-AUDIO-DIRECTORY-FIXTURES:** adapt revision-pinned older
  audio directory oracle/publication fixtures to E187 before rerunning them;
  keep Linux runs pending until Linux validation is selected.
- [ ] **ROMDATA-01-E188-IWRAM-CONTROL-LINUX:** run publication, reader/branch,
  mixed boundaries, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E188-IWRAM-CONTROL-USA:** locate and authenticate equivalent
  USA callback words and consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E188-IWRAM-CONTROL-OTHER:** classify other callbacks, callers
  and live IWRAM code paths. E191 separately owns `397fa4` and `397fb8`.
- [ ] **ROMDATA-01-E188-OBJ-LIST-FIXTURES:** adapt older revision-pinned OBJ
  list fixtures to E188 before rerunning them; leave Linux runs pending.
- [ ] **ROMDATA-01-E189-DMA-DIRECTORIES-LINUX:** validate publication, readers,
  DMA effects, boundaries, scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E189-DMA-DIRECTORIES-USA:** locate and authenticate equivalent
  USA directories and callers; native Windows remains pending.
- [ ] **ROMDATA-01-E189-DMA-DIRECTORIES-OTHER:** cover other DMA callers without
  restricting guest indices. E190 separately owns the `370eb0` helper vector.
- [ ] **ROMDATA-01-E190-IWRAM-HELPERS-LINUX:** validate publication, reader/branch,
  mixed boundaries, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E190-IWRAM-HELPERS-USA:** locate and authenticate equivalent
  USA helpers and consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E190-IWRAM-HELPERS-OTHER:** cover other callers and live
  IWRAM execution without imposing guest index or code immutability assumptions.
- [ ] **ROMDATA-01-E191-IWRAM-CALLBACKS-LINUX:** validate publication,
  reader/branch, mixed boundaries, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E191-IWRAM-CALLBACKS-USA:** locate and authenticate equivalent
  USA callbacks and consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E191-IWRAM-CALLBACKS-OTHER:** investigate other callbacks,
  callers and mutable IWRAM paths without adding guest index restrictions.
- [ ] **ROMDATA-01-E192-LINKED-CALLBACKS-LINUX:** validate publication, readers,
  branches, mixed boundaries, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E192-LINKED-CALLBACKS-USA:** identify and authenticate the
  corresponding USA tables and consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E192-LINKED-CALLBACKS-OTHER:** investigate other consumers and
  paths without treating physical table extents as guest index bounds.
- [ ] **ROMDATA-01-E192-RECORDS4-FIXTURES:** adapt older revision-pinned records4
  fixtures for the new callback fields; leave Linux runs pending.
- [ ] **ROMDATA-01-E193-ACTION-CALLBACKS-LINUX:** validate publication, readers,
  mixed boundaries, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E193-ACTION-CALLBACKS-USA:** locate and authenticate equivalent
  USA records and consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E193-ACTION-CALLBACKS-OTHER:** investigate other consumers and
  preserve opaque words and unbounded guest indices; update old records4 fixtures.
- [ ] **ROMDATA-05-WINE-DBUS-PENDING-CALL:** the assertions in passing Wine
  reader/scene logs include `rg_ejxyn`/`ditx_b0y`, `jcz5bcc5`/`vys970r2`,
  `ug76r3cd`/`dh8ic7ya`, `yxymrems`, `54zxpyzj`/`s0azwl5i`, `i23_yk35` and
  `d97f6l58`, `29if0sg2` and `0vq42lsj`. Process trace
  `qxwtl8he` reproduces the assertion in `winedevice.exe`; static audit
  `ijsvoxgk` confirms the installed Wine 10.0 Bluetooth module has the NULL-call
  defect addressed by [Wine MR7302](https://list.winehq.org/hyperkitty/list/wine-gitlab@list.winehq.org/thread/ZEBOUKFLYJZWNZYMRFPFXAXU33I5OBWB/).
  This strongly implicates that defect, although the exact triggering stack and
  Bluetooth impact were not captured. A minimal Wine smoke `zkjnk_35` did not
  reproduce it. A local matching backport and opt-in leased wrapper are now
  available; see the completed local subtask below. System Wine still contains
  the defect. When a compatible corrected system runtime is available and a
  shared-resource change is authorized, validate the affected Wine path with
  no assertion and a drained server. Physical Bluetooth and asynchronous
  property updates remain unverified. Do not hide the warning or disable the
  service as a substitute for a fix.
- [ ] **ROMDATA-01-E194-ADJACENT-TABLES-LINUX:** validate publication, readers,
  mixed boundaries, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E194-ADJACENT-TABLES-USA:** locate and authenticate equivalent
  USA tables and consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E194-ADJACENT-TABLES-OTHER:** establish ordinary use of the
  fifth table and investigate other consumers without imposing guest bounds.
- [ ] **ROMDATA-01-E195-TILEMAP-ALTERNATES-LINUX:** validate publication, readers,
  branches, mixed boundaries, affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E195-TILEMAP-ALTERNATES-USA:** locate and authenticate the
  corresponding USA sources and consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E195-TILEMAP-ALTERNATES-OTHER:** prove ordinary alternate-branch
  copy and other consumers without imposing guest index bounds.
- [ ] **ROMDATA-01-E196-OBJ-BYTES-LINUX:** validate publication, readers, mixed
  boundaries, the affected scene and CLI on Linux when selected.
- [ ] **ROMDATA-01-E196-OBJ-BYTES-USA:** locate and authenticate corresponding
  USA sources and consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E196-OBJ-BYTES-OTHER:** establish ordinary use of the other
  byte groups and investigate other callers without imposing guest bounds.
- [ ] **ROMDATA-01-E172-REDSPRING-OTHER-RAW:** establish other callers, source
  extents and scenes beyond the reconciled E172 sample. The original 8,789
  bytes outside the E173 bank increment were addressed in later increments:
  E174 migrates 2,578
  and E175 another 2,291. E176 owns another 64, E177 another 100, E178
  another 7, E179 another 12, E180 another 48, E181 another 28, E182
  another 58, E183 another 86, E184 another 17, E185 another 6 and E186
  another 60, E187 another 57, E188 another 20, E189 another 24, E190 another
  12, E191 another eight, E192 another 16, E193 another six, E194 another five
  E195 another eight and E196 another two. E203 joined 420 of the 3,276
  remaining at E201 to code-support sites from another scene; E212 owns all
  420. Static E221 reconciliation `wt2lyljd` attributes 2,324 of the E201
  residual to declared source ranges, leaving 952 sampled bytes at E221.
  E222 adds 784, leaving 168 sampled bytes (`pz3zxelt`); E223 adds 64,
  leaving 104 (`c_2f3g_b`); E224 adds 88, leaving 16 (`55zvsm8r`); E225
  adds eight (`n1l57jp6`); E226 adds the last eight, leaving zero unowned bytes
  in the retained E172 sample (`_z04mity`). Executing PCs and alternate uses
  remain open; so do other scenes, consumers, Linux, USA and native Windows.
  [Evidence](../rom_data_runtime.md#e240-final-red-spring-copy-source).
- [ ] **ROMDATA-04-E172-FINAL-SWITCH-ARRAYS-OTHER:** establish other callers,
  selectors, scenes, real-BIOS and UI save/Load; the sampled executing PCs and
  complete source families remain open.
- [ ] **ROMDATA-04-E172-FINAL-COPIED-SOURCE-OTHER:** establish other callers,
  scenes, real-BIOS and UI save/Load; the sampled executing PCs and complete
  source families remain open.
- [ ] **ROMDATA-04-E172-FINAL-SOURCES-LINUX:** validate affected sources,
  original readers, boundaries, transfers, scene and CLI on Linux.
- [ ] **ROMDATA-04-E172-FINAL-SOURCES-USA:** identify and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-EUR-REDSPRING-ANCHORED-LITERALS-OTHER:** establish other
  callers, literal pools, scenes, real-BIOS and UI save/Load; static anchors do
  not prove E172 executing PCs. E239/E240 serve the four other sampled words;
  broader families remain open.
- [ ] **ROMDATA-04-EUR-REDSPRING-ANCHORED-LITERALS-LINUX:** validate affected
  readers, boundaries, transfers, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-EUR-REDSPRING-ANCHORED-LITERALS-USA:** locate and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-EUR-REDSPRING-SWITCH-DESTINATIONS-OTHER:** establish other
  callers, selectors, scenes, real-BIOS and UI save/Load; original guards do not
  establish global selector bounds. Other families and source extents remain open.
- [ ] **ROMDATA-04-EUR-REDSPRING-SWITCH-DESTINATIONS-LINUX:** validate affected
  readers, boundaries, transfers, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-EUR-REDSPRING-SWITCH-DESTINATIONS-USA:** locate and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-04-EUR-REDSPRING-OBSERVED-LITERALS-OTHER:** establish other
  callers, source extents, scenes, real-BIOS and UI save/Load; scopes may nest.
  E223–E226 serve the other 42 sampled words; broader families remain open.
- [ ] **ROMDATA-04-EUR-REDSPRING-OBSERVED-LITERALS-LINUX:** validate affected
  extraction, readers, boundaries, scene and CLI on Linux when selected.
- [ ] **ROMDATA-04-EUR-REDSPRING-OBSERVED-LITERALS-USA:** locate and authenticate
  corresponding USA sources; native Windows remains unverified.
- [ ] **ROMDATA-01-E203-REDSPRING-OTHER:** classify the remaining sampled reads
  and establish their actual consumers and any alternative uses as needed;
  Linux, USA and native Windows remain deferred.
- [ ] **ROMDATA-01-E177-TILEMAP-OTHER-CONSUMERS:** identify other assets,
  modes and readers without assuming guest bounds or a complete tilemap family;
  E197 owns eight words at `3a4d84`; other indices and descriptor rows remain open.
- [ ] **ROMDATA-01-E197-TILEMAP-LINUX:** validate publication, indexed readers,
  mixed boundaries and CLI on Linux when selected.
- [ ] **ROMDATA-01-E197-TILEMAP-USA:** locate and authenticate the corresponding
  USA table and readers; native Windows remains pending.
- [ ] **ROMDATA-01-E197-TILEMAP-OTHER:** establish ordinary use and other
  consumers without imposing guest bounds. E198 owns the seven pointed-to
  streams; ordinary use through this indexed-pointer path is still open.
- [ ] **ROMDATA-01-E198-TILEMAP-LINUX:** validate publication, compressed
  readers, mixed boundaries and CLI on Linux when selected.
- [ ] **ROMDATA-01-E198-TILEMAP-USA:** locate and authenticate the corresponding
  USA streams and readers; native Windows remains pending.
- [ ] **ROMDATA-01-E198-TILEMAP-OTHER:** establish ordinary use of the other six
  streams and investigate other readers and tilemaps without assuming a complete
  catalog; update older
  revision-pinned tilemap fixtures when their checks are selected.
- [ ] **ROMDATA-01-E199-TILEMAP-DESCRIPTORS-LINUX:** validate publication,
  dependencies, readers, mixed boundaries and CLI on Linux when selected.
- [ ] **ROMDATA-01-E199-TILEMAP-DESCRIPTORS-USA:** locate and authenticate the
  corresponding USA descriptors; native Windows remains pending.
- [ ] **ROMDATA-01-E199-TILEMAP-DESCRIPTORS-OTHER:** establish ordinary use of
  the other six descriptors and investigate other rows and consumers without
  imposing guest bounds. E200
  publishes seven rows selecting the E199 descriptors.
- [ ] **ROMDATA-01-E200-TILEMAP-ROWS-LINUX:** validate publication, descriptor
  dependencies, readers, mixed boundaries and CLI on Linux when selected.
- [ ] **ROMDATA-01-E200-TILEMAP-ROWS-USA:** locate and authenticate equivalent
  USA rows and readers; native Windows remains pending.
- [ ] **ROMDATA-01-E200-TILEMAP-ROWS-OTHER:** establish ordinary use of the other
  six rows and investigate other consumers without imposing guest bounds. E201 publishes the seven
  adjacent interleaved LZ rows.
- [ ] **ROMDATA-01-E201-INTERLEAVED-LZ-LINUX:** validate publication,
  dependencies, readers, LZ HLE, mixed boundaries and CLI on Linux.
- [ ] **ROMDATA-01-E201-INTERLEAVED-LZ-USA:** locate and authenticate the
  corresponding USA chain; native Windows remains pending.
- [ ] **ROMDATA-01-E201-INTERLEAVED-LZ-OTHER:** establish ordinary use of the other
  six chains and investigate other consumers and real-BIOS/DMA paths; update
  revision-pinned LZ fixtures.
- [ ] **ROMDATA-04-E202-INTERLEAVED-OTHER:** verify other row pairs and scenes,
  callback attribution and remaining consumers without inventing inputs or
  imposing guest bounds; real-BIOS/DMA paths remain open.
- [ ] **ROMDATA-04-E202-INTERLEAVED-LINUX:** repeat the selected ordinary
  altered-backing proof on Linux when selected.
- [ ] **ROMDATA-04-E202-INTERLEAVED-USA:** authenticate and verify corresponding
  USA data and ordinary use; native Windows remains pending.
- [ ] **ROMDATA-02-E205-RECTANGLE-OTHER:** establish ordinary use of the other
  rectangles, other readers and selectors, real-BIOS and other lifecycle behavior;
  update revision-pinned fixtures when their checks are selected.
- [ ] **ROMDATA-05-E206-RETAINED-SCRATCH:** separately review the retained
  failed unit's test-owned scratch if cleanup is later selected; preserve the
  safety gate and do not rerun gameplay merely to retire it.
- [ ] **ROMDATA-02-E204-RECTANGLE-LINUX:** validate extraction, readers,
  boundaries, ordinary use and CLI on Linux when selected.
- [ ] **ROMDATA-02-E204-RECTANGLE-USA:** authenticate corresponding USA data;
  native Windows remains pending.
- [ ] **ROMDATA-01-E179-ROW-OTHER-CONSUMERS:** identify other rows, selectors
  and readers without assuming a global guest bound.
- [ ] **ROMDATA-01-E180-ROW-TARGETS:** identify other consumers, scenes and
  descriptors outside the selected EUR/Wine evidence; aggregate scene counters
  do not attribute ordinary use to every migrated descriptor.
- [ ] **ROMDATA-01-E172-REDSPRING-399774:** identify other consumers and
  transfer records outside the selected EUR/Wine evidence.
- [ ] **ROMDATA-01-E172-REDSPRING-AE789C:** identify other roots, rectangles,
  selectors and consumers outside the selected EUR/Wine evidence.
- [ ] **ROMDATA-01-E185-LIST-ROW-LINUX:** repeat publication, original readers,
  adjacent boundary, affected scene and CLI on Linux.
- [ ] **ROMDATA-01-E185-LIST-ROW-USA:** locate and authenticate an equivalent
  USA row and validate its consumers; native Windows remains pending too.
- [ ] **ROMDATA-01-E184-RECTANGLE-ROOTS-LINUX:** repeat publication, original
  readers, mixed boundaries, affected scene and CLI on Linux.
- [ ] **ROMDATA-01-E184-RECTANGLE-ROOTS-USA:** locate and authenticate equivalent
  USA roots and validate their consumers; native Windows remains pending too.
- [ ] **ROMDATA-01-E183-RECTANGLES-LINUX:** repeat publication, original reader,
  boundaries, affected scene and CLI on Linux.
- [ ] **ROMDATA-01-E183-RECTANGLES-USA:** locate and authenticate equivalent USA
  rectangles and validate their consumers; native Windows remains pending too.
- [ ] **ROMDATA-01-E182-TRANSFER-LINUX:** after EUR/Wine acceptance, repeat
  publication, original readers, mixed boundaries, affected scene and CLI on Linux.
- [ ] **ROMDATA-01-E182-TRANSFER-USA:** locate and authenticate equivalent USA
  sources and validate their consumers; native Windows remains pending too.
- [ ] **ROMDATA-01-E181-DESCRIPTORS-LINUX:** repeat publication, original
  readers, mixed wrapper/LZ boundaries, affected scene and CLI on Linux.
- [ ] **ROMDATA-01-E181-DESCRIPTORS-USA:** locate and authenticate equivalent
  USA descriptors and wrappers and validate their consumers; native Windows
  remains pending too.
- [ ] **ROMDATA-01-E180-ROWS-LINUX:** repeat row publication, readers, scene
  and CLI checks when Linux coverage resumes.
- [ ] **ROMDATA-01-E180-ROWS-USA:** authenticate any equivalent USA sources
  and validate their consumers; native Windows remains pending too.
- [ ] **ROMDATA-01-E179-ROW-LINUX:** repeat row publication, reader, scene and
  CLI checks when Linux coverage resumes.
- [ ] **ROMDATA-01-E179-ROW-USA:** authenticate any equivalent USA source and
  validate its consumers; native Windows remains pending too.
- [ ] **ROMDATA-01-E178-DESCRIPTOR-LINUX:** repeat descriptor publication,
  original reader, affected scene and CLI checks when Linux coverage resumes.
- [ ] **ROMDATA-01-E178-DESCRIPTOR-USA:** locate and authenticate an equivalent
  USA descriptor and validate its consumers; native Windows remains pending.
- [ ] **ROMDATA-01-E177-TILEMAP-LINUX:** repeat publication, original reader,
  affected scene and CLI checks on Linux when platform coverage resumes.
- [ ] **ROMDATA-01-E177-TILEMAP-USA:** locate and authenticate any equivalent
  USA source and validate its consumers; native Windows remains pending too.
- [ ] **ROMDATA-01-E176-CONSTRUCTOR64-OTHER-CALLERS:** identify live-record
  field meanings and additional callers/scenes; the original guest retains
  allocation and writes. Do not infer a caller from the address alone.
- [ ] **ROMDATA-01-E176-CONSTRUCTOR64-LINUX:** repeat publication, copy and
  affected scene/CLI checks on Linux when platform coverage is resumed.
- [ ] **ROMDATA-01-E176-CONSTRUCTOR64-USA:** locate and authenticate any
  equivalent USA resource and validate its consumers; no USA equivalence is
  assumed. Native Windows validation remains separately pending.
- [ ] **ROMDATA-01-E172-REDSPRING-OTHER-LZ-CONSUMERS:** identify the six
  assets and other callers; verify direct DMA and real-BIOS consumption, plus
  Linux, USA and native Windows, before claiming wider coverage.
- [ ] **ROMDATA-01-E172-REDSPRING-B0E2B8-OTHER-CONSUMERS:** identify the asset
  and other callers; verify direct DMA and real-BIOS consumption, plus Linux,
  USA and native Windows, before claiming wider coverage of this block.
- [ ] **ROMDATA-04-OBJ-6CB278-PRIMARY-ORDINARY:** establish an ordinary primary
  ID-362 invocation and its complete callback/consumers before claiming normal
  use. Other selectors, Linux, USA and native Windows remain open.
- [ ] **ROMDATA-E172-DEFERRED-REGRESSIONS:** update or explicitly preserve
  E171-pinned Wine fixtures before rerunning them with E172, then run affected
  Linux checks when Linux validation is selected. USA and native Windows remain
  separate pending platforms.
- [ ] **ROMDATA-E171-DEFERRED-REGRESSIONS:** update or explicitly preserve the
  revision-pinned historical E170 Wine fixtures before rerunning them against
  E171; run the corresponding affected Linux checks when Linux validation is
  selected. USA and native Windows remain separate pending platforms.
- [ ] **ROMDATA-01-LOCALIZED-RAW-DYNAMIC-DOMAIN:** establish further source-backed
  dynamic domains and consumers before making a global coverage claim.
- [ ] **ROMDATA-01-OBJ-REMAINING-DRAW-ROOTS / CONSTRUCTOR-SOURCES /
  GRAPHICS-PAYLOADS:** select individual authenticated missing consumers or
  payloads. Conditional RAM-slot lists `395172`/`39517a` now have source and
  original-writer model evidence, plus an isolated original slot-consumer draw
  comparison for both lists. E129-d128 publishes them, with guarded EUR/Wine
  lifecycle and original-interpreter and translated-native managed-read
  checks. The affected E129 regression matrix passes under RVR-23; ordinary
  use remains open. A distinct source-pinned discovery identifies 16 layered
  OBJ/sequence pairs through descriptor table `3ae1a4`; a strict source model
  and 16 original initializers pass under Wine. E130 managed publication and
  source reads, initializers, initial-frame interpreter/translated draw and the
  affected regression matrix pass; complete animation and ordinary evidence
  remain open. Do not reopen the broad experiment with 61
  truncations. [Source contract](../rom_data_obj.md#conditional-layered-obj-animation-source-at-3ae1a4).
  [Current selections and limits](TASK_HANDOFF.md#rom-data-full-eur).

## 6. Keep explicitly deferred scope visible

These items remain open outside the current EUR/Wine functional selection.
They require an explicit scope change or their stated prerequisite; free disk
space by itself does not select them.

- [ ] **Linux:** validate changed ROM integrations, including the E134 ordinary
  updater, title-language routes, descriptor-1 alias and indexed graphics
  contexts, text substitution callbacks, bounded range lookup, tilemap
  geometry and the E163–E170 pose, archive, callback and text-reader resources
  on native Linux when selected; retain older accepted Linux results.
- [ ] **Wine sandbox access:** if sandbox-only Wine execution is required,
  provide access to its runtime directory and Unix-domain socket binds. The
  runner now refuses these known restrictions before leasing the prefix;
  automatic approval-review availability remains outside the project. An
  interrupted E170 launch left a separate cold-storage lease; its exact marker
  was preserved after host reboot and catalog review (`lease-recovery-20261118`).
- [ ] **USA:** validate regional extraction/readers/scenes when USA work resumes;
  EUR evidence does not prove USA compatibility.
- [ ] **Native Windows:** run the selected build/runtime/input matrix on an
  actual Windows host; Wine evidence remains separately labelled.
- [ ] **New 32:9 scenes:** verify applicable new-resource render coverage when
  that scene scope is selected; existing 16:9 pairs do not close it.
- [ ] **Performance/storage measurements:** resume only after the user restores
  this scope; define comparison conditions and limits before measurements.
- [ ] **ROMDATA-06/07:** begin resource-replacement mods and extended changes
  after the relevant extraction/consumption/verification prerequisites.

## Recording each recovery

Use `scripts/validation_unit.py`, guard the actual ROM/dataset/state/input/cache
inputs, and require explicit PASS results. Inspect Wine/process ownership before
recovering an interrupted lease. Retain failed diagnostics and preserve source
preimages outside disposable scratch. Follow
[local artifact retention](LOCAL_ARTIFACTS.md#default-lifecycle-for-new-validation).

After each completed item, add its evidence and limits, tick only its verified
criterion, reconcile the original TODO/handoff selection, and use the
[memory publication protocol](MEMORY_WORKFLOW.md#coordinated-memory-publication).
Do not infer parent completion from a passing child.
