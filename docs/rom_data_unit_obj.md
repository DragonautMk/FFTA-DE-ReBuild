# European unit OBJ source models

This bounded family covers the normal unit graphics path, separate from the
[custom OBJ word banks and UI lists](rom_data_obj.md). EUR schema 1/extractor 57/
decoder 56 publishes `unit-obj-initial-pose.json`, resource
`graphics.unit-obj-initial-pose`, with actual metadata52/14 dependencies.
USA remains e8-d7. The later EUR e58-d57 generation retains this complete
family and adds [Color-Mode unit/UI palettes](rom_data_color_palettes.md). Other
poses, parts, sprite IDs and further palette producers remain open.
The separate [equipment pose model](#equipment-poses-source-model) follows the
item/action producer. EUR e59-d58 now publishes and consumes its typed fields;
[targeted Wine lifecycle/native checks](#equipment-managed-publication-and-runtime-reads)
pass. Actual production CLI create/no-write reuse and the authorized copied EUR
Polly→Hildegard Fight500 positive ordinary full pair now pass below.

## Original source contract

The exact EUR image is authenticated before parsing. Original `0802D394`
obtains its sprite ID through `080233A8` → `080CF144`, stores that ID in a live
task and calls `08022788` at `0802D3F8` with full-word animation 0 and part 0.
`080CF144` reads property 4 of the existing metadata52 job records, or halfword 04
of the existing metadata14 special-unit records. These are actual producer
dependencies, not new copies of their source bytes.

The 110 declared route 0 job records with a concrete ID and 93 special-unit
records project 121 distinct sprite IDs: 0..123 except 42/112/117. Four route FF
job records follow the live alternate job. Job 0/1 contain 65535; their live use
and any sentinel contract are unproved, so this projection exports no graphics
from those values. Neither the producer extents nor these IDs are guest bounds.
Other IDs and later RAM changes must retain the original lookup behavior.

Original `08022174` reads a root from `08394834 + 4*sprite_id`. Animation 0/part 0
selects precisely its first pointer. Only that four-byte cell is owned;
adjacent actions/parts are not inferred from spacing. The result has a u16
frame count, two preserved opaque header bytes and counted 20-byte frames.
This projection contains 121 sequences and 477 frames, all operation 1.

Each frame retains a u32 pixel offset, a u32 object-list offset, a duration,
an operation and ten exact trailing bytes. `08022254` resolves the object list
at `08A50020 + object_offset`. Six lists contain 31 objects in the established
counted six-byte OAM format; the model reuses its lossless attribute decoder.
Original `080221D4` sums transfer tile counts from shape and size: square
counts 1/4/16/64; every nonzero shape, including reserved shape 3, uses 2/4/8/32.
These are transfer branches, not a new PPU interpretation. The cached count
is a u16; LSLS 19/LSRS 16 then computes the DMA word count without a new limit.

The source is `08898A40 + pixel_offset`, copied directly to
`06010000 + 32*live_tile_position`. `08000B14` constructs a live DMA command;
`08000800` executes the queue through the real registers. Neither function is
a decompressor. The 333 distinct requests contain 135168 raw 4bpp bytes, decoded
into 4224 tiles of 8×8 palette indices. Every nibble remains intact; no RGBA
image replaces indexed data or the live palette.

The exact source plan owns 415 nonoverlapping ranges/146358 bytes: 484 directory,
484 first-index, 10024 sequence, 198 object-list and 135168 pixel bytes. Only
adjacent requests with the same role merge. No gap, padding or following table
is exported. Concatenating ranges in offset order gives SHA-256
`397b721c18a26cd080f0835e056f9af411b2c3ab34cfef8bc47291ca17dd490b`.
All ranges are disjoint from the 51 authenticated e56 resource owners. The
static contract passes 94 instruction, 13 BL and 6 literal fingerprints.

## Typed model and reduced Wine validation

The [public source model](../crates/gba-core/src/rom_data/unit_obj_initial_pose.rs)
provides producer projection, bindings, sequences, typed OBJ lists, decoded
indexed tiles and shared source plan. It reconstructs every source byte.
Strict JSON rejects unknown fields; shape, ordering, links, bit widths,
alignment, overflow and physical ownership are checked. Authentication also
rejects coherent edits that satisfy the structural model. Opaque frame/header
bytes remain explicit. The source-model step was accepted under e56; the
subsequent managed/runtime integration below advances EUR to e57.

One Windows frontend test build is warning-free. One new exact Wine filter in
the [source oracle](../crates/recomp/src/rom_data/unit_obj_initial_pose_model_tests.rs)
passes on its first execution:

- All 415 source spans, independent field/hash expectations, JSON roundtrip and
  eleven shape/unknown-field/coherent-edit guards.
- All 121 complete original `08022E20` reset paths, plus one actual `08022788`
  constructor prefix before allocation. Predicted task bytes, untouched RAM,
  stack and callee-preserved registers match their declared endpoints.
- All 477 original scheduler → operation 1 → queue → DMA3 uploads. All VRAM
  matches the decoded tiles; 135168 distinct source bytes are copied. RAM
  outside declared task/pool/queue fields remains unchanged.
- Sixteen original shape/size probes, including every reserved-shape 3 branch.

Observed original load sites cover 9393 distinct nonpixel bytes; DMA covers all
135168 pixel bytes. The 1797 preserved but unread bytes in these probes are 242
opaque header bytes, 1431 frame-tail bytes and 124 OAM bytes unused by the tile
counter. Reconstruction covers them; ordinary consumption is not established.
The 245830 instructions/499 PCs are coverage only.

The frozen test executable has SHA-256
`1d759b0dd687a94364142f67422d8c4423122771b7ae741057559e08d32f37de`.
Private evidence under `target/rom-data-obj-remaining-sources/` includes
`source-contract.json`, `audit-initial-pose.py`, original disassembly,
`windows-model-build.json`, `windows-model-result.json`, `windows-model.log`
and `windows-model-europe/result.json`. These are local evidence, not portable
game fixtures. Generated game data remains outside Git/packages.

The source oracle's scope is separate from the runtime checks below. Other
selectors/palettes, new Linux/USA/native Windows and broader scenes remain
pending. There was no new gameplay fixture, navigation, performance or storage
campaign.

## Managed publication and direct runtime reads

EUR e57-d56 contains 53 generation files/52 resources. All 51 earlier decoded
files, resource records and coverage entries are identical; e56 generations
remain available. The new file is identical to the accepted source model,
SHA-256 `f26afe300dd906b06ffeb048f5c1d88d0ed02744f0d91be645e263acd2474bd7`.
Its dependencies are `gameplay.linked-metadata52` and
`gameplay.linked-metadata14`; producer links are checked before attachment.

The [immutable runtime owner](../crates/gba-core/src/rom_data/runtime/unit_obj_initial_pose.rs)
retains typed bindings, frames, OAM fields and 8×8 indexed tiles. Directory/index
words and header/frame/object bytes come from those fields; pixel bytes are
formed from two decoded palette indices. Temporary source-reconstruction
buffers are discarded after authentication. Exact per-byte segments establish
ownership inside candidate pages, composing with earlier owners and raw holes.
Live frame copies, counters, command pools, guest instructions, DMA and VRAM
remain original. The new counters are transient diagnostics outside saved
machine state and the native ABI.

One affected Windows core/frontend test build is warning-free; core tests were
compiled only. Two new exact Wine filters in the
[integration oracle](../crates/recomp/src/rom_data/unit_obj_initial_pose_runtime_tests.rs)
pass on their first executions:

- Seventeen publication/source/hash/path/JSON/dependency guards reject edits
  transactionally, retaining the previous owner and complete state. Interrupted
  publication, create/reuse/repair/move and e56 retention pass. Load/Undo,
  backup recovery and Restart retain the shared owner with its files unavailable.
- All 146358 owned bytes are read with raw source bytes altered: 484 directory,
  484 index, 484 header, 9540 frame, 198 OAM and 135168 pixel bytes; all 121
  sequences are covered. The earlier OBJ owner in the same page serves its own four bytes
  with no charge to this family.
- Thirty original/interpreter/compiled paths match complete states and guest
  clocks: three resets, raw ID/animation lookup, constructor prefix, six sampled
  scheduler uploads, six original DMA executors, a modified live RAM frame and
  typed/raw/previous-owner reader probes. All 146358 new raw bytes and 20 old OBJ
  bytes are altered during the relevant checks. The compiled read APIs charge
  aggregate bytes `[28,20,8,127,164,1]` for directory/index/header/frame/OAM/pixels.
  The single compiled pixel-reader probe is distinct from actual compiled DMA
  execution, whose full VRAM/state/clock equivalence is checked separately.
- All 415 source edges, byte/halfword/unaligned-word APIs, three ROM mirrors,
  real-BIOS bus mode, CpuSet/FastSet and DMA preserve source routing. A mixed
  transfer crosses 2 new bytes, 1276 raw bytes and 8 previous OBJ bytes; SWI and
  DMA charge exactly 2/8 to the respective owners. An unaligned API word retains
  two deliberately edited raw bytes beside two decoded bytes.

The frozen core/frontend tests have SHA-256
`7a95a9115937bab2ccb9b73cf60dadf6a1db5b3d2634dd785d50f9f34487516c` /
`d0995de8ccfc90d5ddf7b197b4c0b02ea0b251038a524dfec35955983d8470cd`.
The 706 hash/mtime guards and eight compiled inputs pass. The 3542 instructions,
496 PCs and 177 native dispatches are coverage only. Source/model/old-family
oracles were not repeated. Evidence under ignored
`target/rom-data-unit-obj-initial-pose-runtime/` includes
`windows-managed-build.json`, `windows-managed-results.json`,
`windows-managed-europe/{managed,native}-result.json` and
`prior-manifest-audit.json`. The managed manifest file SHA-256 is
`5168faf8b834d6bfc2b2f2854cb4475517113629bb55dfb4cc5118748b6da038`;
the runtime dataset identity reported by the loader is
`ab9286b25a85d46c8b80a967399b948072bdc8d514c5b5902b48cca89996c1ae`.

The targeted scope is distinct from ordinary use below. Whole unit/allocator
ABI, other animation/part/sprite sources, new 32:9 scenes and new Linux/USA/native
Windows coverage remain open. No performance or storage campaign was run.

## Production CLI and positive ordinary Party scene

One changed-code Windows production build is warning-free. Its frozen CLI has
SHA-256 `d4c782c6d84f155a34406c780c5e9e973935d90c540ac7aca337cf79835b1fc3`.
The canonical executable's previous hash and nanosecond mtime are restored;
the existing Cargo-output invalidation touches only main.rs's mtime, with its
content unchanged. No source/model/managed/native checks were repeated.

Three actual CLI processes under Wine create e57, reuse it without writes and
run from an unrelated working directory with the retained native cache. All 53
generation files match the accepted managed files. All 55 managed file hashes
and mtimes remain unchanged on reuse and replay. The actual generation is
`generation-ZV0TqS`, with the same runtime identity and manifest file hash above.

The existing authentic EUR worldmap snapshot has SHA-256
`7701a360c2836d8ce1bac59288786cd34922046163048aa32dfa1f09fadcac9a`; its unchanged
Party-unit input has SHA-256
`bf757e6957e596ba823c9063284c51b6e8766408dbb29247d625869aabae1dfc`.
The 320-frame transition opens the Party unit screen and its animated preview;
the 240×160 endpoint was inspected. This newly tests unit-pixel consumption in
e57 while preserving the earlier UI-family acceptance for the same fixture.
There was no new gameplay snapshot, navigation, input or payload edit.

The CLI locator reads 10962 aggregate new bytes: 8 directory, 16 index, 4 header,
252 frame, 7162 OAM and 3520 pixel bytes, with 8170 bus reads/two sequences. Its
positive pixel gate is independent of earlier metadata/UI resource use.

One Wine full pair on exactly the same 320 frames, actual CLI dataset and frozen
`d0995de8..` test executable passes. Every initial and frame 4519→4839 complete
machine state, guest clock, central/wide image, OAM and dispatch result matches.
Mixed/PSG/FIFO/bitwise-HLE audio matches with sample counts
`[702240,702240,84480,84480,702164]`. The same pixel/source counters are positive;
764 hash/mtime guards pass. The retained cache uses mixed native/fallback work.
A private runner precondition was corrected from a root exit field to the three
CLI process exits before any Wine invocation; the actual full pair ran once.

Private evidence is under `target/rom-data-unit-obj-initial-pose-cli/`:
`windows-build.json`, `windows-cli-no-write.json`, `windows-cli-summary.json`,
`windows-scene-result.json` and `windows-party-unit-full-state-audio.log`.
Source/model/managed/native/actual CLI/positive ordinary criteria are closed for
this declared projection. The other 119 ordinary sequences remain targeted-only;
other poses/parts/IDs/palettes, whole unit/allocator ABI, new 32:9/Linux/USA/native
Windows remain open. There was no performance, startup/RSS or storage campaign.

## Equipment poses: source model

This source projection is separate from the normal unit initial pose. Original
`0809BA84` reads item properties 3, 9, 8 through `080CE1EC`. Property 3 is byte 08;
the guarded values 1..19 select a nonzero equipment style. Property 9 is the u16
at record 0E, and supplies the sprite argument to `08022788` at `0809C07A`.
The live loop requests part 0 and, unless actor flag 2 suppresses it, part 1.
Item 0 bypasses property reads. The 252 eligible records in the authenticated
376-record item owner project 61 sprite IDs 124..184. These are a static
projection, not live item/sprite limits.

The normal equipment branches select animation bases 0, 4, 8. Actions 12/13
explicitly replace the item sprite with 185 and bases 0/4; actions 16/17 select
sprite 126/base 16, except item 45 selects 124. These overrides are included.
Facing stays a live signed byte. Original `08022174` uses full-word sprite
and animation arguments: it reads the root at394834+4*sprite, adds
`6*(animation & !3)`, then 12 for low bits 1/2 or 0 for 0/3. The caller adds
4*part. This projection includes both physical orientations and the original
four directional aliases; it imposes no cap or normalization on other inputs.
No directory or animation extent is inferred from adjacent pointers.

There are 748 distinct selected cells, including 86 real nulls. The constructor
returns -1 for a null before reading a sequence. The662 nonnull cells share258
counted sequences/3439 frames. Original `08022254` dispatches 1911 operation 1,
609 operation 6, 888 operation 8 and 31 operation 0 frames. Only operation 1 reads
words00/04 as relative pixel/OAM sources. Operation6 clears the task graphics
pointer, operation 8 sets the task event byte from frame 0A, and operation 0 takes
the original default return. Other words, duration, opaque header and tail
bytes remain explicit; control commands do not create graphics references.

Operation 1 reaches 12 OBJ lists/25 objects and 280 distinct raw 4bpp requests,
37440 bytes/1170 decoded indexed tiles. The complete source plan has 593
nonoverlapping spans/110666 bytes: 248 directory, 2992 index, 69812 sequence,
174 OAM and 37440 pixel bytes. Every span is disjoint from all 53 authenticated
e58 resources. Ordered source concatenation has SHA-256
`feb6a277c8696b3c5e189c928cbb2cb6936cb2dbdb1a82b3300b1407557c54ae`.
The static audit checks 73 instructions, 4 BL targets, 4 root literals and two
dispatch tables. Private evidence is under `target/rom-data-unit-poses/`,
including `audit-equipment.py` and `equipment-source-contract.json`.

The [public model](../crates/gba-core/src/rom_data/unit_obj_equipment.rs)
retains roots, canonical physical-cell keys/nulls, typed sequence fields,
original OBJ attributes and decoded palette indices. It reuses the accepted
tile/shape arithmetic without reopening its tests. Producer validation uses
the actual item owner; strict JSON, ordering, links, extents and source
authentication protect reconstruction. One affected Windows frontend test build
is warning-free; the frozen executable SHA-256 is
`16670f9da4a6617e937cb3ad918e77acab8cbc28885af8748aad3f942c802289`.
One new exact Wine filter in the
[source oracle](../crates/recomp/src/rom_data/unit_obj_equipment_model_tests.rs)
passes on its first execution:

- All 593 spans reconstruct 110666 bytes and match independent source hashes;
  strict JSON roundtrip and ten shape/link/unknown/coherent-edit/producer guards.
- 1496 actual constructor prefixes before allocation cover both aliases of all
  748 physical cells.86 null reset paths leave the task unchanged;258 complete
  original resets match independently predicted task bytes and preserved RAM.
- Six original command cases cover operation 0/default, operation 6 and every
  distinct operation 8 event argument in this projection, without treating
  their opaque words as graphics references.
- 280 original scheduler → queue → real DMA3 uploads cover all 280 distinct
  pixel requests/37440 bytes. Every VRAM byte and the declared RAM guards match.

The source probes observe 8600 distinct nonpixel load bytes. Remaining opaque
or unread data is reconstructed, without an actual-read claim for every byte.
The 187459 instructions/508 PCs are coverage only. Seven compiled source
preimages and 828 previous hash/mtime guards are retained; a later action-number
comment correction changes no implementation. Evidence includes
`windows-model-build.json`, `windows-model-result.json`, `windows-model.log`
and `windows-model-europe/result.json`. Accepted initial-pose/e58 oracles were
not repeated. At this source/model boundary EUR remained e58-d57/54 files/
53 resources, USA e8-d7. Managed/runtime acceptance was selected separately below.

The broader static caller census also identifies normal/alternate actor
graphics via 233A8/CF144 and 233D8/CF180 (metadata52 properties 4/5 and metadata14
halfwords 04/06), plus explicit actor sprites 42/230. The alternate producer
has 64 concrete IDs and unresolved 65535 job fields. Script opcode 49 has 167
instructions with 13 concrete base-animation values, but their actor pairing
is not yet authenticated. General body/parts/alternate/script sources remain
open; script groups are not crossed with every sprite. Original 22E20 has no
direct BL or exact absolute Thumb-pointer reference in the retained census;
this does not establish dead code. New Linux/USA/native Windows/new 32:9,
whole allocator/scheduler ABI and remaining palettes stay pending. No new
gameplay fixture, navigation, private payload edit or performance measurement.

## Equipment managed publication and runtime reads

EUR schema1/extractor59/decoder58 adds `unit-obj-equipment.json`, resource
`graphics.unit-obj-equipment`, with actual `gameplay.item-records` dependency.
The55 generation files/54 resources retain all53 earlier decoded files,
resource records and coverage entries; e58 remains available and USA stays
schema1/e8-d7. The file is byte-identical to the accepted source model, SHA-256
`23391d28a69a1bb728353d267a6080e47f6a741846c0c72ad7b631d887fb701c`.
The runtime dataset identity is
`2c200038c7c0eecc79931bfee44a8f9ef89bc9c1fea87fba07d6dac8d9cd9ae3`;
the manifest file itself has SHA-256
`aa8bba05cf6c151e4484565898be16183e3f39fd9c9887317c4f9b3d4649b911`.

The [immutable owner](../crates/gba-core/src/rom_data/runtime/unit_obj_equipment.rs)
serves directory roots, index words including real nulls, counted headers,
command fields, OBJ attributes and packed palette indices directly from typed
fields. Temporary reconstruction buffers are discarded after authentication.
Candidate pages only select a possible reader; exact per-byte segments decide
ownership. Previous owners and mutable raw holes compose inside the same read.
Guest facing, commands, task pools, frame copies, DMA, VRAM and palettes remain
original. Diagnostic counters are transient, outside save state and native ABI.

One affected Windows core/frontend test build passes without warnings; core
tests are compiled only. Frozen core/frontend executable SHA-256 values are
`0bc529876cd9280b93edb984b54344e6687d66e34ecbdf486d270ca01d0da834` /
`cd03cda904e1926ca8723aff189b1afa8bc298e6e1740904e3148c62439adb60`.
Two new exact Wine filters in the
[runtime oracle](../crates/recomp/src/rom_data/unit_obj_equipment_runtime_tests.rs)
pass on their first executions:

- Seventeen path/JSON/hash/source/dependency guards reject changes
  transactionally, preserving the attached owner and complete state.
  Interrupted publication, create/reuse/repair/move and e58 retention pass.
  Load/Undo, backup recovery and Restart retain the shared owner while its
  files are unavailable.
- All110666 owned bytes are read with raw sources altered:248 directory,
  2992 index,1032 header,68780 frame,174 OAM and37440 pixel bytes, covering all258
  sequences. Previous OBJ and initial-pose owners each serve four altered raw
  bytes in the same page, with no charge to this family.
- Twenty-six original/interpreter/compiled paths match complete states and
  guest clocks: both parts, real nulls, full-word raw ID/animation inputs,
  commands0/6/8, sampled scheduler/queue/DMA paths, a changed live RAM frame and
  typed/raw/previous-owner reads. Compiled read APIs charge the six categories
  `[32,24,6,47,32,1]` aggregate bytes. The pixel API probe is separate from real
  compiled DMA execution, whose complete state and VRAM are compared too.
- All593 source edges, byte/halfword/unaligned-word APIs, three ROM mirrors,
  real-BIOS bus mode, CpuSet/FastSet and DMA preserve routing. A mixed transfer
  includes2 new bytes,1028 raw bytes and8 previous OBJ bytes; SWI and DMA charge
  exactly2/8 to the respective owners. An unaligned API word retains two
  deliberately changed raw bytes beside two decoded bytes.

The1511 instructions/502 PCs/97 native dispatches are coverage only. The831
build and833 runtime hash/mtime guards pass; eleven source inputs/preimages
are retained. Source/model and earlier family/CLI/scene acceptance are not
repeated. Private evidence under `target/rom-data-equipment-runtime/` includes
`windows-managed-build.json`, `windows-managed-results.json`,
`windows-managed-europe/{managed,native}-result.json`, both Wine logs and
`prior-manifest-audit.json`.

This closes targeted managed/runtime acceptance for the declared equipment
projection. Actual production CLI preparation/reuse and the positive ordinary
EUR Fight500 full pair are closed below. No whole allocator/scheduler or ordinary
ABI claim follows. General actor-body/alternate/script pairings and other palette
sources, new Linux/USA/native Windows/new32:9 remain open. No performance/space
campaign, old accepted test replay, new gameplay fixture/navigation, private
payload edit, Android change or package is introduced.


## Equipment production CLI and ordinary coverage limits

One changed-code Windows production build is warning-free; frozen candidate
SHA-256 `0795d057470ac67658559cd674ff3141232fbeea1516c8600ad8edf6b646118e`.
The canonical executable retains its original hash and nanosecond mtime;
Cargo invalidation touches main.rs's mtime only, with its contents unchanged.
Source/model/managed/native and earlier scene acceptance are not repeated.

Actual Wine CLI create/reuse from an unrelated working directory with the old
native cache verifies all55 generation files against the accepted managed set.
All57 managed file hashes and mtimes remain unchanged on reuse and replay.
Actual e59 generation `generation-nXJuGC` retains dataset identity
`2c200038c7c0eecc79931bfee44a8f9ef89bc9c1fea87fba07d6dac8d9cd9ae3` and
manifest-file SHA-256
`aa8bba05cf6c151e4484565898be16183e3f39fd9c9887317c4f9b3d4649b911`.

Two new-family locators are terminal coverage negatives: the retained genuine
Montblanc Richiamo/Pecorelle cast1000 and F09 Fight-input700 each read zero
new equipment bytes/sequences. Their earlier palette-program observations do
not establish equipment use. Neither receives a full pair, family guard build
or unchanged repeat. The raw spell snapshot's supported FFTA-ST/version1/EUR
identity and payload hash are checked; its first private precondition assumed
a desktop preview wrapper and was corrected before any build or guest run.
The F09 desktop snapshot's preview/core/EUR hashes pass too.

The F09 source snapshot SHA-256 is
`eda24ca6a846878d58497ecea016dbde31c434b602db770c3ebe8be5ddd7e90f`.
Its preview shows Polly's Move/Action/Wait/Status menu. CLI PPM output contains
the guest framebuffer and can omit the separate native UI; a field-only
endpoint image therefore does not prove menu/action execution. A read-only
inspection of the retained211 candidate9BA84 call sites identifies potential
item arguments and dynamic action wrappers, without claiming unique reaching
definitions or live execution. Generic body calls with item0 alone cannot
establish this family; explicit action12/13/16/17 overrides remain part of the
accepted model.

Actual CLI acceptance is closed. Positive ordinary equipment use and one
matching complete state/clock/image/audio pair now pass in the authorized
copied EUR Polly-to-Hildegard Fight500 case described below.
A proposed ordinary-pad checkpoint derivation was not executed after automatic
approval review rejected its new gameplay/checkpoint writes. No new sequence,
checkpoint or cartridge save was created by that command. On 25 October the user
explicitly authorized local checkpoints through ordinary game commands from a
copy of an EURcheckpoint, preserving originals/cartridge saves and keeping all
outputs outsideGit. That authorization clears the previous review block; raw
RAM/HP/status/save/PC edits remain outside scope. Positive-use evidence is still
required before selecting a full pair; that gate and the new pair now pass below.

Private evidence is under `target/rom-data-equipment-cli/`: `windows-build.json`,
`windows-cli-summary.json`, `windows-cli-no-write.json`,
`windows-fight-locator.json`, `fixture-precondition.json`, both endpoint images
and the static caller selection aid. All7623 prior artifact hashes,
833 runtime/891 CLI/893 Fight hash-mtime guards and eleven earlier source inputs
remain intact. New Linux/USA/native Windows/new32:9 remain pending. No
performance/space campaign, old proof replay, private payload edit, Android
change, package, commit or push is introduced.


## Normal-mode battle poses: source projection and typed model

The offline [normal battle model](../crates/gba-core/src/rom_data/unit_obj_normal_battle.rs)
extends the initial0/0 projection through the original actor-body/part selectors.
It uses 121 normal IDs from metadata52 property 4/metadata14 halfword 04, plus the
explicit sprite42 override. The unresolved FFFF job fields and alternate-mode
IDs are excluded. This finite source-query projection does not assert that
every actor can perform every action, and imposes no live sprite/animation cap.

Original 0809BA84's generic control flow yields 19 body bases, with five of them
also selecting the same actor's parts1/2 when the mapped item style is zero.
Direct calls add body4/8/64; status substitution in 0809ACF8 adds 12/20/128/140
only when flag!=0 and the incoming base is zero. Ten direct 0809D9B0 callers add
24/60 (other constants already occur). Explicit 080E1914 and 080E2D08 paths add
body/part12/36/60. Stored actor+36 reloads do not introduce another immediate
selector. Dynamic RAM animation streams and script 49's 13 concrete bases have
unresolved actor pairing and are not crossed with these sprites.

The resulting normal-mode projection contains 29 body bases and 8 extra-part
bases, two physical facing orientations, and 10980 logical keys. Original 08022174
maps facing 0/3 and 1/2 to the same cells; the logical keys resolve 8374 physical
cells, 5293 of them genuinely null. No sequence fallback is invented. The graph
contains 2581 counted sequences/17894 frames,150 OBJ lists/676 objects and3216 raw 4bpp
transfer requests/1202272pixel bytes, decoded to palette indices. Original
shape/size tile arithmetic and DMA word-count narrowing determine pixel lengths.
Only operation1's words00/04 are pixel/list offsets. Operations0/2/3/6/7/8 retain
all words and tail bytes: 2 copies the two halfwords at 0C/0E to live task 18/1A,
3 toggles task flag 8, 6 clears task 28, 8 sets the event byte, and 0/7 take the default
return. Scheduling, task allocation, palette selection, RAM and VRAM remain
original guest work.

All 6022 full-graph spans/1608816 B reconstruct exactly. The model verifies shared
views against the existing initial-pose and equipment models before excluding
146358 B and6984 B respectively from new ownership. The new plan is6021 spans/
1455474 B:4 directory,32948 index,355304 sequence,4018 OBJ-list and1063200 pixel bytes.
Its concatenated-source SHA-256 is
`32b6b2408694e026fcc7858ab618d835aff43562273e46f360a039d6ec1eb8dc`.
An independent static audit of all54current owners finds no other overlap;
internal physical requests have no conflicting roles or pixel extents. Strict
JSON, ordered identities, exact links, extents and byte-identical dependency
views remain separate from authentication against the exact EUR ROM.

The unrestricted normal/alternate cross product was rejected. For sprite247,
produced only by job68's alternate property5 at6E623D, animation104's computed
cell is the independently rooted directory394834. Reading that directory word
as a sequence pointer interprets an index root as a sequence header. Other high
selectors repeat that mistake. No large-frame-count filter, bank size inferred
from adjacency, or global animation limit repairs the missing producer pairing.
Alternate-mode reachability/status constraints therefore remain open.

Private source evidence is under `target/rom-data-battle-poses/`:
`selector-flow.json`, `header-projection.json`, `header-review.json`,
`normal-source-audit.json`, `normal-source-requests.json` and annotated original
traces. Static disassembler use does not execute a Linux game validation.
One affected Windows frontend test build passes without warnings. One exact
new Wine source filter passes on its first execution:12guards,16474constructor
prefixes over8237new physical cells/all three parts,5293null resets and2451new
sequence resets.100command probes cover every distinct operation2halfword pair,
every event argument and the other command kinds.2858original scheduler/queue/
realDMA3uploads match the whole VRAM and all1063200new pixel-source bytes.
89016observed nonpixel load bytes/514PCs/2389335instructions describe coverage;
not every preserved nonpixel byte was read by these reduced probes. Prior-owner
original-reader acceptance is not replayed. The executable is frozen as
ce3fe0a0091e167541d4c049b0c3b526f22ead57d686bae265ca11c0d8479827;
ten compiled source inputs/preimages and893inherited hash-mtime guards pass.

Source/model acceptance is closed for this finite normal-mode projection.
The subsequent e60managed/runtime and positive ordinary-use proofs are covered
below. New Linux/USA/native Windows/new32:9 coverage remains pending. No full allocator/whole actor ABI, alternative
producer pairing, new gameplay checkpoint, performance or storage measurement
is part of this unit.


## Normal battle managed publication and runtime reads

EUR schema1/extractor60/decoder59 adds `unit-obj-normal-battle.json`, resource
`graphics.unit-obj-normal-battle`, with actual metadata52/metadata14/initial-pose/
equipment dependencies. The full semantic model keeps shared views inspectable;
only the6021new spans1455474B enter its ownership plan. The previous54decoded
resources and e59generation are retained; USA stays e8-d7. The source/model
acceptance above remains closed and is not rerun for this integration.

The [immutable typed owner](../crates/gba-core/src/rom_data/runtime/unit_obj_normal_battle.rs)
intersects each typed directory/index/sequence/list/tile item with those owned
spans, retaining the original item offset inside every intersection. Logical
aliases of one physical index cell are deduplicated only after their exact bytes
agree. Shared initial/equipment intervals have no new segment; their existing
owners answer even when the normal-battle model contains the same semantic view.
No raw ROM shadow is retained. Candidate page ranges only select byte lookup;
raw holes and earlier owners compose inside a single read of any supported width.

Counters separately report new directory/index/header/frame/OBJ/pixel bytes.
The 41 word sequence bitset indexes all2581 semantic sequences, but only the2451
with new owned bytes can charge this resource. Counters are transient and remain
outside save states; guest tasks, animation commands, RAM copies, DMA, VRAM,
palette work, native translation/cache and save/load ABI stay original.

The [reduced integration oracle](../crates/recomp/src/rom_data/unit_obj_normal_battle_runtime_tests.rs)
passes both new Wine filters on their first execution. One affected Windows
core/frontend test build is warning-free; the core executable is compiled only,
not run. The frontend is frozen as94ce453c76e6081df58406d4da3062eb86ec0f149cf5f8e4beed3ec692946525;
13 compiled source inputs/preimages,896 build and898 runtime hash-mtime guards pass.

Managed checks pass17 guards, publication failure/create/reuse/repair/move,
unavailable-file attachment, Load/Undo/backup/restart and all1455474new typed
bytes. Their directory/index/header/frame/OBJ/pixel categories are
[4,32948,9804,345500,4018,1063200], with2451 new sequences charged. Poisoned old
OBJ/initial/equipment probes each return four typed bytes with no new charge.
An independent manifest audit verifies56files55resources, all54old decoded
files/resource records/coverage unchanged, accepted model file33d0c76b.. and
all6021owned-source records identical to the source plan. Runtime dataset
identity is4e153572d98b4f4ebcb66503e629d5c8eaae3fda71767591dee162a5e13103c9;
manifest-file SHA-256 is87c4117e03c60572450ada3242aecf00fc871ab935de81ae020c7542da35d9f7.

The native filter passes32original/interpreter/compiled complete-state-clock
paths: all parts0/1/2, nulls, full-word raw ID/animation, live RAM frames,
commands0/2/3/6/7/8, two sampled scheduler uploads and two DMA flushes. All six
compiled API categories are positive [8,36,8,54,20,1]; the pixel API probe is
separate from actual complete-state DMA comparison. All6021span edges, widths,
mirrors, real-BIOS bus behavior, two BIOS copy services and one DMA case pass.
One mixed1610 B window contains2 new,1036 raw,316 initial,248 equipment and8 older OBJ
bytes; exact per-owner charges and complete states agree. A separate unaligned
API case combines2new with2deliberately edited unowned raw bytes. All new
source bytes and relevant older-owner probes are poisoned in these checks.
1945 instructions/512 PCs/118 native dispatches describe coverage only.

Private managed/native evidence is under `target/rom-data-normal-battle-runtime/`:
`windows-managed-build.json`, `windows-managed-results.json`, both logs,
`windows-managed-europe/{managed,native}-result.json`,
`prior-manifest-audit.json` and source preimages. All7767prior artifact hashes
remain unchanged; no source/model or earlier-family original proof is repeated.
Declared managed/native acceptance is closed. Production CLI preparation/reuse
and positive ordinary consumption are now verified below. Alternate/script/live-stream pairings and new Linux/USA/native
Windows/new32:9 checks remain open; no performance/storage campaign is added.


## Normal battle actual CLI and ordinary equivalence

One changed-code Windows production build is warning-free, frozen as
`e54a7970b9a803908fc75649abdf24de191852b9b8b172f8a9f37af00f10b3be`.
The canonical production executable retains SHA-256 f3e277db.. and exact
nanosecond mtime1792570130397888519; `main.rs` changes only its mtime to invalidate
Cargo's restored-output assumption, not its contents. Wine actual CLI creates
and reuses e60-d59 from an unrelated working directory with the existing native
cache. All56 generation files equal the accepted managed output;58 managed files
retain hashes/mtimes through reuse and the locator. The CLI dataset is
`generation-TSOcSZ`, identity4e153572.. /manifest-file hash87c4117e.. . Earlier
source/model/managed/native and old-family acceptance remain closed.

The retained F09 recording is an authentic EUR battle: Wait with Polly, Wait with
Sigmund, enemy monster activation/movement, next player Marche. Its unchanged
snapshot SHA-256 iseda24ca6a846878d58497ecea016dbde31c434b602db770c3ebe8be5ddd7e90f;
input SHA-256 iscd5e4d3e968b310ac4f17652700c07829f7ac737ad54c3430d1bcf6a78760397.
Only the existing3530 relative frames are replayed, from guest8476 through12006;
there is no new gameplay sequence, checkpoint, private payload edit or cartridge
save write. The normal body movement producer gives a positive new-family
locator:842236 aggregate source bytes =40 index+10 sequence-header+26826 frame+
815360pixel bytes across five sequences. This scene charges no new directory
or OBJ-list bytes; their targeted proofs remain separate.

A [test-only family guard](../crates/recomp/src/rom_data/validation_tests.rs)
requires positive decoded pixels in the existing complete-scene oracle. One
changed-guard Windows frontend test build is warning-free, frozen as
656347466d48969e99fc999f948b587bcbdd81c7af5f58b4feb906a716a0f9e3. One Wine3530 frame
full pair using the exact actual CLI generation passes on its first execution:
every complete state/guest clock, central/wide framebuffer, OAM, native dispatch
and mixed/PSG/FIFO/bitwise HLE audio sample agrees. The eight reported family
usage values exactly match the CLI locator. All958 scene guards/14 compiled
source inputs/preimages and8083prior artifact hashes remain intact; thirteen
runtime implementation inputs are unchanged. No second scene or old proof is
replayed, and no timing or storage campaign is run.

Actual CLI and ordinary-use acceptance are closed for this declared projection.
The other2446 new sequences retain targeted source/runtime coverage, with no
exhaustive ordinary playthrough claim. Alternate/script/live-stream pairing,
and new Linux/USA/native Windows/new32:9 remain open. The earlier equipment
checkpoint rejection was superseded by explicit25October user authorization;
ordinary equipment Fight500 now passes its own positive full pair below.

Private evidence is under `target/rom-data-normal-battle-cli/`:
`windows-build.json`, `windows-cli-summary.json`, `windows-cli-no-write.json`,
`windows-scene-build.json`, `windows-scene-result.json`, corresponding logs,
fixture selection, source preimages and the final movement image. No private
ROM, save, snapshot or recording becomes a tracked artifact or package input.


## Alternate battle selectors and explicit shared target views

The alternate-mode source projection now has a static contract, separate from
the closed normal-mode pipeline. Original 0809B734 selects normal/alternate actor
sprite fields using live actor/unit/map state: actor flag0x10000forces normal;
the alternate branch requires unit+0xFD==2, bounded grid coordinates, nonzero
0801DDEC, matching 0801DE78 flags and signed 0801DD88 height above the actor-derived
height. 080CF180reads metadata52property5 or metadata14halfword06; actor flag0x20
forces230. These are original branch/field facts, without an inferred terrain
name or proof that every actor/action pair is reachable. Job redirectFFand
unresolved FFFF remain separate live cases.

The 65 known alternate IDs, including explicit 230, use the same finite 29 body/
8 extra-part bases already derived from original selectors. All 5850 logical keys
remain in the projection. They resolve 5682 physical cells:4709 real nulls,
953 cells naming 706 counted sequences/2771 frames, and20 cells naming independently
rooted normal sprite indexes. The latter are explicit **shared index-root
views**, not sequence headers or missing/null bindings. Every such cell equals
an authenticated initial-pose directory field; its target's first word is the
same sprite's authenticated initial-pose index field. Their witness sprite IDs
are0,3,6,9,12,15,18,21,24,27,30,33,36,39,54,57,66,69,72,75.

The one internal4 B directory/index overlap is exactly sprite247/animation104:
its computed cell394834is also sprite0's directory entry, and the target371494
is sprite0's index root. The prior blanket sequence interpretation remains
rejected. A tagged target model must preserve this pointer and its dependency
witness without interpreting the pointer's low halfword as thousands of frames.
No frame-count threshold, removed binding, global animation cap, guessed bank
extent or guest fallback is introduced. Reachability/status constraints for
these alias-producing queries remain unproved; original guest control remains.

Only operation 1 of the counted sequences supplies OBJ/pixel offsets. The graph
contains30 OBJ lists/108 objects and1203 raw4bpp requests/387008 B; commands2/3/6/8
keep all words/tails under their existing original format. Direct physical
requests cover468944 unique bytes. Exact shared views comprise6232 B initial-pose,
52604 B normal-battle and22 B equipment sources. An independent audit of all55 e60
owners finds no other overlap. No pixel request has varying extents, no typed
request mixes old/new ownership, and the sole role conflict has the explicit
sprite0witness above. External index-root prefix witnesses remain fields of
the existing initial-pose dependency.

The new source plan is3321 spans/410086 B:240 directory,21008 index,46624 sequence,
102 OBJ-list and342112 pixel bytes. It contains606 new sequences/2210 frames,
5252 new cells/4428 new nulls and1079 new pixel requests. Its concatenated-source
SHA-256 is`bdf15f7d79e3af013fae656e16341d5a01d216be364ed881b877850f116bd002`.
Bounds follow exact query addresses, counts and original shape/size DMA
arithmetic. No directory/bank size is inferred from neighboring pointers.

Private static evidence is under `target/rom-data-alternate-battle-poses/`:
`alternate-source-audit.json`, `alternate-source-requests.json`,
`target-view-contract.json`, `audit-alternate.py` and its executed preimage.
The static source contract is closed for this finite tagged-view projection;
the offline tagged model/original-reader Wine proof and managed/runtime checks
below are now closed. EUR e61-d60 adds the typed owner while preserving e60 and
USA e8-d7. Actual CLI/ordinary use, script49/live streams and new Linux/USA/native
Windows/new32:9 remain open. No gameplay checkpoint,
private payload edit, performance or storage measurement is used.


## Typed alternate target model

The [offline model](../crates/gba-core/src/rom_data/unit_obj_alternate_battle.rs)
uses an explicit `Target` tag for null, counted-sequence and shared-index-root
references. Each of the5850bindings keeps its exact sprite/animation/part key,
index source and original pointer. The twenty dependency views remain
non-sequences, and their witness IDs/offsets are checked against initial-pose
fields. They do not create a frame array, null replacement, count cap or guest
fallback. The single4 B directory/index overlap coalesces only when those typed
views agree exactly; all other conflicting physical interpretations fail.

Existing command/frame, OBJ-attribute and indexed4bpp tile types are reused.
The model reconstructs all3635 canonical direct-source spans/468944 B, then
validates byte-identical initial/equipment/normal-battle shares before excluding
their existing ownership. Source IDs, ordering, extents, graph links, producer
keys and strict JSON remain separate from authentication against the exact EUR
ROM. Only the3321 new spans410086 B form its new source fingerprint.

The [source oracle](../crates/recomp/src/rom_data/unit_obj_alternate_battle_model_tests.rs)
is implemented for one reduced new Wine filter. It targets new physical cells,
proper sequence resets, command arguments and new scheduler/DMA uploads;
shared-root aliases receive original constructor-prefix checks only. It does
not schedule fake frames from index words or repeat previous-owner original
acceptance. One affected Windows frontend build is warning-free, frozen as
66abf7cee364967fd3489e87423466ce3535e38a5cf952f444ad65d65e0fabba. Eleven selected
compiled inputs/preimages and958build/960Wine hash-mtime guards pass. One exact
new Wine source filter passes on its first execution:15JSON/source/producer/
shared-view guards, all5850bindings,10544original constructor prefixes over5252
new cells and40shared-target facing aliases,4428null resets and606proper sequence
resets. Shared roots stay non-sequences and no fake frame is parsed or scheduled.
Five original command cases cover the new operation2/3/8arguments; shared
operation6retains earlier coverage.1079original scheduler/queue/realDMA3uploads
match entire VRAM and all342112newpixel-source bytes.40997observed nonpixel load
bytes/506PCs/1141155instructions describe coverage only, not every preserved byte
or whole actor/allocator ABI. Earlier original-reader acceptance is not replayed.

Private source/model evidence is under `target/rom-data-alternate-battle-model/`:
`windows-model-build.json`, `windows-model-result.json`, `windows-model.log`,
`windows-model-europe/result.json`, the tagged JSON output and source preimages.
Declared source/model acceptance is closed; managed/runtime publication is
covered below. Actual CLI and ordinary-use checks remain open; USA e8 is unchanged.
New Linux/USA/
native Windows/new32:9 remain pending, without performance/storage measurements
or new gameplay checkpoints.


## Alternate managed publication and typed runtime reads

The implementation adds EUR e61-d60 `unit-obj-alternate-battle.json` /
`graphics.unit-obj-alternate-battle`, with actual metadata52/metadata14/initial/
equipment/normal-battle dependencies. Previous55 decoded files/resource records
and e60 are retained; USA remains e8-d7. Source/model physical-data acceptance
above remains closed and is not replayed.

The [immutable reader](../crates/gba-core/src/rom_data/runtime/unit_obj_alternate_battle.rs)
projects only3321 new spans410086 B from typed directory, target, frame, OBJ and
indexed-pixel fields. Every item retains its original offset after intersection
with owned sources. Initial/equipment/normal views and all twenty shared index
roots keep their older owners; raw holes compose inside reads. The12 word bitset
indexes706 semantic proper sequences, charging only the606 new ones. Counters stay
outside save state; original task allocation, commands, RAM, DMA, VRAM, palettes,
native translation/cache and save/load ABI remain unchanged.

Inspection of the locked serde implementation found that internally tagged unit
variants consume extra fields despite `deny_unknown_fields`. `Target::Null` now
uses an empty struct variant so the struct-style decoder enforces rejection.
The intended JSON remains `{"kind":"null"}`; comparison with the accepted source
file establishes byte-identical valid output (SHA-256
`cad7771dbddf3d92b93c6a9df6a62fa430b775b9e7e2932253207d71dff35580`). This narrow parser
fix changes no original pointer/frame semantics; only the source oracle's Rust
pattern syntax changes, with its old compiled preimage preserved.

One affected Windows core/frontend test build passes without warnings; core
is compiled only. The frozen frontend SHA-256 is
`8f9a71e42a953360bde04b76d88ab268813a83b7aa22d2b1e4a99a886952c7e8`.
Both exact new [Wine integration filters](../crates/recomp/src/rom_data/unit_obj_alternate_battle_runtime_tests.rs)
pass on their first execution. Managed20guards cover create/reuse/repair/move,
interrupted publication, unavailable files, Load/Undo/backup/restart and failed
attach isolation. Coherent alias offsets, unknown tags and null extra fields
are rejected. All410086 typed bytes are read as240 directory/21008 index/2424 header/
44200 frame/102 OBJ/342112 pixel bytes, charging606 new sequences. All20 shared target
views remain; probes of oldOBJ/initial-directory/initial-index/equipment/normal
fields each charge their previous owner for4B and never charge this new family.

The34 original/interpreter/compiled complete-state-clock paths match: proper
part0sequences, real nulls for alternate parts1/2, shared-target constructor/read
prefixes, fullword IDs/animations, liveRAMframes, commands2/3/8, two sampled
scheduler uploads/two DMA flushes and all six compiled API categories. Shared
roots are never scheduled as fake sequences. All3321 span edges/widths/mirrors/
real BIOS bus/two SWI/one DMA paths pass. The mixed2new780raw8oldOBJ-byte window
preserves exact charges; an unaligned2new+2editedraw read also passes.
1955instructions/508PCs/124native dispatches describe functional coverage only.

Independent audit confirms57 generation files/56 resources, all55 prior decoded
records/coverage unchanged, e60retained, exact new-source plan and actual five
dependencies. Runtime dataset identity is
`5cbe42d14d8b9b7402c50ca7fd14d76b4fba55fe445eca84cd15186da2193105`;
manifest-file SHA-256 is
`6bfbbed6fdb12a81438537de07004c6338a814b683c68eadb32d772f4bb95714`.
All8216 prior artifacts, fifteen selected compiled inputs/preimages and961 build/
963Wine hash-mtime guards remain intact. Source/model/original acceptance stays
closed; it was not replayed for the narrow parser fix.

Private evidence is under `target/rom-data-alternate-battle-runtime/`:
`windows-managed-build.json`, `windows-managed-results.json`, managed/native
logs and result JSONs, `prior-manifest-audit.json`, `prior-preservation.json`
and compiled-source/pre-fix preimages. Declared managed/native acceptance is
closed. Production CLI/ordinary acceptance and new Linux/USA/native Windows/
new32:9 checks remain open; no performance/storage campaign or new gameplay
checkpoint is added.


## Alternate actual CLI and remaining ordinary-use gate

One new e61 Windows production build is warning-free, frozen as
`d3db6585bb082a95d890b328940e7701e35dfa407b18f2eb72757db59ef6ce1c`.
The canonical executable returns to its exact original hash and mtime; main
source content is unchanged (Cargo invalidation changes its mtime only).
The actual Wine CLI creates and reuses57 generation/59 managed files from an
unrelated cwd, preserving every file's hash/mtime on reuse. All57files match
the accepted managed e61generation, including manifest-file SHA-256
`6bfbbed6fdb12a81438537de07004c6338a814b683c68eadb32d772f4bb95714`.
One frame from the immutable authentic F09 snapshot loads the retained native
cache and new e61dataset successfully. This is an attachment smoke: it consumes
zero new alternate bytes and supplies no ordinary positive-use proof. The
accepted normal3530 frame pair is not repeated.

Read-only inspection authenticates81 existing EUR snapshots and checks for a
consistent new alternate sequence task plus matching original sprite/animation
index lookup. No such current task supplies a concrete positive replay lead.
This does not exclude future alternate use in those recordings. The first
Python inspection helper mixed guest pointers and file offsets; its invalid
preimages/results remain separate, and only the cheap static inspection was
corrected. No game test/build/recording is repeated for that helper correction.

All8543 prior artifacts,1023 CLI hash/mtime guards and fifteen runtime source
inputs/compiled preimages remain intact. There is no new implementation change,
scene guard/build/fullpair, pad navigation, checkpoint or private-payload edit.
Actual productionCLI acceptance is closed. Positive ordinary alternate use
remains open until a concrete producer/input lead exists; pending equipment
navigation approval was later explicitly granted for local ordinary-pad EUR
checkpoints on25 October. New Linux/USA/native Windows/new32:9 and
script/live reachability remain open, without performance/storage measurements.

Private evidence is under `target/rom-data-alternate-battle-cli/`:
`windows-build.json`, `windows-cli-summary.json`, `windows-cli-no-write.json`,
actual CLI logs, corrected `existing-scene-leads.json`/`river-scene-leads.json`,
invalid-address helper/result preimages and `preservation-result.json`.


## Script animation selectors require live actor bindings

The167 retained script animation instructions use **decimal opcode49(0x31)**,
whose five-byte command directory entry resolves to original08126CC0. Opcode
hex49(decimal73) is a different command at081270F4. The authenticated existing
script archive retains all instructions and exactly matches the earlier
projection:18 distinct actor selectors and thirteen bases0/4/8/16/20/24/32/40/
48/88/136/140/180. No new script bytes or duplicate resource are needed.

The first operand is a logical actor selector. Original081290EC truncates it
to u8.151 instructions use selectors below128: original080CBD24 searches twelve
records at02002FC4then twenty-four at02000080, stride264, comparing live byte4;
IDs0/1 return null. The other16 instructions use128..254 and resolve through the
live script registry at the pointer held in020159D4, with its original fallback
when no registry is installed. The fallback uses live02003CA6and02002EBC; no
immediate sprite is encoded there. Selector255would select the first of24live
records with flag0x400, but no retained49instruction uses255. These are original
lookup branches, not new input restrictions.

Original0809CC78 then searches actor contexts by matching their unit pointer.
The selected context supplies its current sprite field+34; command49 does not
refresh that field from metadata. A low selector value2 therefore cannot be
exported as sprite2, nor can high selector128 be exported as sprite128. The
lookup, saved unit/job state, registry aliases and prior actor initialization
must remain live.

The group operand is little-endian u16; original shifts derive
`(group << 2) & 0xffff`. Facing comes from signed actor+1F. The handler removes
the two extra tasks through0809D7B4, then calls0809D9C4 with body flag0 and the
same base for body and extra parts. This suppresses the flag-driven base-zero
status substitutions used by other callers. Existing property40facing behavior
still applies; no guessed facing cap, animation cap or blanket script×sprite
projection is introduced.

Nearby creation commands do not establish an unconditional binding. Command31
can patch template byte01only in its new-unit branch; its existing-unit branch
preserves the live value. Command32 repositions an existing resolved unit and
supplies no job/sprite immediate. A textual earlier31or32in the same program
is therefore not proof of a dominating creation or an unchanged current sprite.
All constructor sources remain with their already accepted owners.

The static check authenticates the exact EUR image plus the existing script
archive/command-directory decoded files and their source hashes, all167 five-byte
instructions and67 halfword/nine literal/eighteen BL fingerprints. It identifies
zero context-independent new sprite queries and changes no source ownership,
model, manifest revision, runtime or save/native ABI. An initial decimal/hex
notation correction selected the proper existing handler trace; one private BL
fingerprint was corrected from its second halfword to its first. No guest test,
build, old acceptance replay or new gameplay fixture was run.

This selector classification is closed; complete sprite/animation pairing
remains open. The next useful evidence is a functional observation of resolved
actor sprite/animation/part queries while an existing unmodified EUR recording
executes command49, with explicit source/PC/actor linkage. Current static
selectors alone cannot prove those keys. EUR e61-d60/USAe8-d7 are unchanged;
Linux/USA/native Windows/new32:9 remain pending, with no performance measurement.
Private evidence is under `target/rom-data-script-obj-poses/`:
`script-selector-contract.json`, `script-selector-projections.json`, the static
audit helper and original disassembly. Existing source/model/native/CLI/scene
acceptance and the rejected equipment navigation remain closed/unexecuted.


## Source-linked script query observation

The new [test-only observer](../crates/recomp/src/rom_data/script_obj_query_tests.rs)
wraps the retained native entries for49/0809ACF8/08022788. Each probe reads state
immutably, releases the read borrow and calls the exact retained native function
when present. Missing entries execute the same single original instruction via
`Machine::step` as the normal dispatch fallback. The local instrumented entry
accounting is diagnostic only and does not establish dispatch equivalence.
Original handler stack/return linkage identifies the body invocation; exact
constructor stack/call-site checks bind actual sprite/fullword-animation/part
arguments to the current actor context and authenticated script instruction.
The original functions/instructions and ordinary replay input still perform all
guest work; no guest PC/RAM value is forced.
No product native ABI/cache, source owner, save layout or guest address cap is
changed. Only the observer module and its cfg(test) registration are new code.

The selected existing EUR snowball snapshot at frame 21420 and unchanged 6000 frame
input already have closed script/coordinate/auxiliary acceptance. This new
source census addresses missing resolved actor-query evidence. The first
warning-free Windows frontend build produced an observer that required every
probe to have a native cache entry. Its Wine preflight failed at that assumption
before snapshot load or any scene frame; evidence/preimages are retained.
The corrected observer preserves normal missing-entry interpretation. One
changed-input frontend rebuild passes without warnings, frozen as
`4342f2daa457c3882591b4c035cb3645bce9349257e1f5466bca6a8cb57c1e7c`.

The single actual Wine 6000 frame census passes from 21420 to 27420: six 49 handlers,
six SP/LR-linked body contexts and 18 real constructor queries. All use selector 16,
group 2, resolved sprite 46/animation 8 and parts 0/1/2. Their six script sources are
B94DC1/B94DE6/B94DED/B94E21/B94E28/B95080. The retained cache lacks 49 and body
entries, so those probes execute original missing-entry steps; the constructor
entry forwards its retained native function. No native cache is rebuilt or
changed. Instrumented entry accounting supplies no dispatch-equivalence or
performance claim.

Independent read-only authentication checks every script operand and recorded
index/target word against the original ROM and all56 e61 owners. Body46/8/0 uses
`graphics.unit-obj-normal-battle`. The extra-part queries select two real null
cells at37C760/37C764, currently outside existing ownership. These are eight
source bytes, SHA-256
`af5570f5a1810b7af78caf4bc70a660f0df51e42baf91d4de5b2328de0e83dfc`.
They introduce no new counted sequence or pixel payload. No duplicate body
owner, blanket script×sprite product or state-dependent dataset publication is
introduced. A stable source contract/model/ownership decision for those null
cells remains separate; other161instructions and actor/group/state pairings
remain open. The six observed bindings do not establish a fixed sprite for all
uses of logical selector16.

All1025 Wine hash/mtime guards and six corrected source inputs/preimages remain
intact. No old acceptance, build, full equivalence pair, unchanged81 snapshot scan,
navigation, recording or checkpoint is repeated. Query/summary/source-audit JSON,
first failed preflight and both build preimages remain private under
`target/rom-data-script-obj-queries/`. Source/manifest/runtime/save/native ABI
stays e61-d60; USA e8-d7 and new Linux/USA/native Windows/new32:9 remain pending.
No performance measurement or ordinary-equivalence claim is added.

A cheap independent dependency check also authenticates metadata14**logical
ID16** (not vector index16): its normal/alternate sprite fields are46/188.
The accepted080CBD24 lookup matches unit byte4 to selector16 and the accepted
080CBAD4 predicate routes nonnull unit+4>1 to metadata14. This provides a concrete
next conditional producer lead for low script selectors, preserving normal/
alternate selection, overrides and current actor-field state. It does not turn
selector16 into an unconditional sprite46 binding or justify every script-group
by every sprite. This existing dependency is not re-extracted or replayed.

Final preservation passes8649 prior hashes, both six-input compiled preimage sets,
1023/1024 build and1025 Wine guards. Only the two-line test registration/new
observer plus coherent memory documentation change;330 local feature links,
new-module rustfmt, project-memory default/base7597b92 and whitespace pass.


## Conditional normal script poses for special-unit selectors

The next bounded source projection follows a proven join for the151 low-selector
instructions, with explicit conditions: the resolved nonnull unit byte4equals
its logical selector2..94; the actor's current sprite retains that same unit's
normal CF144 assignment; actor override flag20 is clear; facing is0..3. This is a
conditional original source path, not a guarantee about the current sprite in
all script states. Alternate assignments, explicit42/230 overrides, changed/stale
actor fields and the16high-registry instructions remain separate. These scope
conditions are selected before target inspection; no failed row is pruned.

Original CBD24 compares live byte4 to the low selector; CBAD4 routes nonnull byte4>1
to metadata14. CF144 uses that exact logical ID's halfword04. Original9B820 calls
233A8→CF144, stores the result at actor+34 and only overwrites it with42 when flag20
is set. The new check pins27 halfwords/one literal/three BLs for this join; prior
script49/constructor/facing/pixel-format acceptance is retained. No normal job
catalog or arbitrary sprite set is crossed with the script groups.

All151 source instructions remain referenced by20 selector/base pairs over14
logical metadata14 IDs. Physical aliases reduce these to18 normal-sprite/base
pairs over12 sprite IDs, yielding108 distinct two-orientation/three-part queries.
The groups use eleven bases0/4/8/16/20/24/32/40/88/136/180. They resolve108 physical
cells/76 real nulls/32 proper sequences241 frames,11 OBJ lists64 objects and95 indexed
4bpp requests35968B. There are no index-root target views, conflicting internal
roles, varying pixel extents or partially shared typed items in this projection.
No directory extent or animation limit is inferred from adjacent data.

Full direct sources cover41802 B, concatenated SHA-256
`f64755ef3d0cfc13cb8286965b42e87fa2f7b8d450ecd86a4a97674241c0f4fa`.
Authenticated comparison with all56 e61 resource owners finds4780 shared initial-pose
and30586 shared normal-battle bytes, with no other owner overlap. The new source
plan is33 spans6436 B:240 index/28 sequence-header/920 frame/5248 pixel bytes. It contains
60 new cells/53 new nulls, seven new sequences46 frames and17 new pixel requests.
Every new frame is operation1; commands2/6/8 occur only in existing shared data
and require no new original-command replay. Existing directory/OBJ sources keep
their owners. New source SHA-256 is
`6c3ef9c987b02ad1c06492ac245484b1574a45666cba90bff097c7e1e5cf5027`.
The two previously observed null cells37C760/37C764 are contained in this stable
ROM-derived plan; no private replay state becomes extraction input.

The conditional source contract and lossless model with all151 script references/
20 producer witnesses and108 deduplicated keys are closed. One new reduced
original-reader Wine oracle passes for the60 new cells/seven proper resets/
17 new pixel uploads. Earlier source/model/native/CLI/scene oracles stay closed.
Managed/runtime/actual CLI/ordinary use for this new plan are not implemented;
current EUR e61-d60/USA e8-d7 are unchanged. No build, guest execution, new fixture,
navigation/checkpoint/private payload edit or performance measurement runs in
this static unit. Linux/USA/native Windows/new32:9 remain pending.
Private evidence is under `target/rom-data-script-special-poses/`:
`script-special-source-audit.json`, `script-special-source-requests.json`,
`source-plan-review.json`, `source-contract.json` and executed static helpers.


## Typed normal script-special pose model

The new [source model](../crates/gba-core/src/rom_data/unit_obj_script_special_normal.rs)
retains20 producer records with exact logical selector/base, metadata14 normal
sprite field and all151 script-source references. Binding keys are deduplicated
only after preserving those witnesses;108 keys/12 roots/32 sequences241 frames/
11 OBJ lists64 objects/95 indexed4bpp requests remain inspectable. Existing shared
frame/command, OBJ and pixel formats are reused. No current actor, guest frame
or private recording is an extraction input.

Structural checks reject malformed identity/order/extents, unknown fields,
duplicate/missing instruction references and broken graph links. Dependency
validation separately rebuilds exact producer witnesses from the authenticated
script archive and logical metadata14IDs. Physical reconstruction remains
separate from source authentication. Shared initial/normal views are checked
independently even when their intervals overlap; subtracting their union leaves
33 new spans6436 B, without transferring older ownership or retaining raw ROM bytes.

The [new reduced Wine oracle](../crates/recomp/src/rom_data/script_special_normal_model_tests.rs)
passes first attempt:18 strict input/source/dependency/shared-owner guards,
120 new-cell constructor prefixes,53 null/seven proper resets and17 new pixel
scheduler/queue/real-DMA3 uploads, all5248new pixel bytes and wholeVRAM equality.
Full41802 B and33 new spans6436 B match the independent source plan and both hashes.
Commands2/6/8 are old shared data and their original acceptance is not replayed.
One affected Windows frontend test build passes without warnings; frozen
executable SHA-256 is `2eaa565389788c0b6ac7b47b777df51884f25620553a39039aaae70f01871c5d`.
15461 instructions/494 PCs/613 nonDMA load B are coverage only. No full allocator/native/ordinary equivalence claim,
managed/runtime generation or live input cap is introduced. e61/USA e8 remain;
Linux/USA/native Windows/new32:9 and alternate/override/high-registry/current-state
cases stay open, with no performance/storage measurement or new gameplay fixture.


## Authorized ordinary equipment attack

On25 October explicit user authorization permits local checkpoints derived only
through normal game keys from a copy of an EUR checkpoint, preserving originals
and cartridge saves with all outputs outsideGit. The retained interpreter helper
loads the copied state, advances ordinary keys/frames, and saves/roundtrips new
states; no rawRAM/HP/status/PC/save edits or new native cache are involved.

Copied F09 frame8476 reaches Polly's Action/Fight menu and a genuine occupied
Hildegard target/forecast at8668 via192 normal frames. Read-only original cursor/
range and actor-unit-bodytask formulas distinguish real occupied(1,6) from two
empty probes. The first forecast-A500locator opens the separate Do it/Cancel
prompt and is equipment-negative; it is closed without a fullpair/repeat. A
changed input presses A at0 and48 (releases4 and52) to confirm that normal prompt.
This friendly attack exists only in the private copy and is an ordinary command.

Single actuale61 production WineCLI500 confirmed Fight passes4477 aggregate typed
equipment bytes:8directory/16index/4header/276frame/2765OBJ/1408pixel, two sequences.
All original snapshots/cartridge files/cache/TCC/canonical executable/dataset
hash-mtime guards remain intact. Historical automatic review rejection is
superseded by explicit user authorization. The first navigation wrapper counted
its script in an output glob; actualWinehelper exited0/produced five valid
checkpoints and images. A cheap artifact review corrects that wrapper-only
classification without replaying navigation.

The every-frame scene filter now has an explicit equipmentpixel+sequence guard
(`FFTA_STATE_TEST_REQUIRE_UNIT_OBJ_EQUIPMENT=1`). One affectedWindowsfrontend
scene-guard build passes without warnings, frozen SHA-256
`a13b3aa63ee37beb2c71fe1fea126de1a4003d3e82b797ed0e1725e1d3388764`.
The one exact positive500 frame Winefullpair passes first attempt: all500 complete
states/clocks, central/wide images, OAM, native/fallback dispatch counts and all
fiveaudio streams match from8668 to9168. Its3269 equipment reads/4477 aggregateB/
1408 pixelB/two sequences exactly match the actualCLI locator. Declared equipment
source/model/managed/native/actualCLI/ordinary children are closed; the other256
sequences remain targeted-only, without wholeunit/allocator/actorABI or attack
damage guarantees. Existing negative locators,
source/model/managed/native/actualCLI and earlier families' scenes stay closed.
Private evidence is under `target/rom-data-equipment-ordinary/`. e61/USAe8 remain;
newLinux/USA/nativeWindows/new32:9 and other ordinary sequences remain pending,
without performance/storage measurements.


## Conditional script-special normal managed runtime

The new integration wires `unit-obj-script-special-normal.json` as EUR
`graphics.unit-obj-script-special-normal` in schema1/e62-d61. Its direct declared
dependencies are metadata14, script archive, initial-pose and normal-battle;
producer witnesses are authenticated against the logical metadata IDs and exact
script references, and shared bytes remain with their prior owners. USA stays
e8-d7. The new immutable owner serves only33 new spans6436 B, reconstructing typed
index/header/frame/4bpp pixel bytes without retaining a raw ROM shadow. The
original live actor selection, animation commands, scheduling, queue and DMA
remain guest work; no ID cap/save/native ABI change is introduced.

One affected Windows core/frontend test build passes without warnings; core is
compiled only. Two reduced new Wine filters pass first attempt. The source/model
oracle remains closed.
The managed filter covers prior-file/resource retention, dependencies, coherent
edits, transactional failed attach, publication lifecycle and unavailable-file/
load/Undo/backup/restart ownership. The native filter compares original raw-ROM,
typed interpreter and real compiled guest reads with complete states/clocks,
new null/sequence paths, two representative uploads+DMA, live RAM frames, all33
edges/widths/mirrors/BIOS and mixed new/prior/raw reads. All41802 direct graph bytes
are poisoned to exercise shared owners, while only6436 belong to the new owner.
Old commands2/6/8 and prior source/census/native/ordinary proofs are not replayed.
Actual productionCLI now passes below. Ordinary use for this family and Linux/
USA/nativeWindows/new32:9 remain pending, without performance/storage measurements.


Managed EUR e62-d61 verification publishes58 files57 resources, preserving all56
prior file/resource records and coverage plus retained e61/USAe8-d7.23 attach guards
and6 dependency guards pass, including coherent edits and failed-attach owner/state
isolation. Interrupted publication/create/reuse/repair/move and unavailable-file
Load/Undo/backup/restart preserve the typed owner. Reading all6436 new bytes under
complete41802 graph poisoning gives exactly240 index/28 header/920 frame/5248 pixelB,
seven new sequences and no new directory/OBJ charges. Shared initial/normal
reads remain independently charged to those owners.

The new native filter passes23 original-interpreter-compiled fullstate-clock
paths: part0 proper sequences, part1/2 real nulls, both orientations, fullword rawID,
live RAM frame, two uploads+realDMA, all33 source edges/widths/mirrors/realBIOSbus,
CpuSet/FastSet/DMA and mixed reads. Native API new-role bytes are
[0directory,36index,6header,43frame,0OBJ,1pixel]; DMA is compared separately.
The mixed transfer has2 new+4 normal bytes with exact owner charges; unaligned
API source has2 new+2 deliberately modified raw bytes. New frames all operation1;
old command acceptance is not repeated.1841 instructions/496 PCs/104 dispatches
are functional coverage only. No fullallocator/actor/ordinary claim follows.

Dataset SHA-256 `f131b439ee62dc55ab0383c985f9c1c936a85088106bc4e16c3fab80ed4e69a2`,
manifest-file SHA-256 `2b84c40c03b0c4d81aa80b414f1d2271fd825093bcf94e68275883d89a464499`,
model-file SHA-256 `02e7362e2bb2bea7dad84bf769d5cb0c88b3e6efd3cc59fe77eb911da97e37c5`.
Frozen Windows frontend tests are `b47e885085e927959c388b065301e594f08a1b849c3ce42b291c7852defdaaac`;
core `b47c085aa25b4f588eb38052905997042dfcce27c78fba9356236b5613ca4e00` is compiled
only. Private evidence: `target/rom-data-script-special-runtime/`, managed/native
result JSONs, Windows build and two Wine logs. Actual productionCLI passes below;
ordinary use remains pending, prior source/model/census/scene proofs not replayed.
Linux/USA/nativeWindows/new32:9 remain pending, with no performance/storage work.


## Conditional script-special normal actual production CLI

One changed-code Windows production build is warning-free, frozen SHA-256
`6455958ed9616b269d225a7f9da28f726cbb6624021c461baf567571f1c1c5d0`.
Canonical executable hash and nanosecond mtime1792570130397888519 are restored
exactly. Cargo invalidation touches only main.rs's mtime, preserving its contents.

Actual WineCLI create/reuse from an unrelated working directory verifies58 files
against the accepted managed dataset; all60 managed file hashes/mtimes remain
unchanged on reuse and attachment. Actual generation `generation-SHz1vX` keeps
datasetf131b439.. /manifest-file2b84c40c.. /model-file02e7362e.. identities listed
above, with all four dependencies. The unchanged authentic EURF09 snapshot loads
one frame with the retained native cache and new owner attached. That frame
reads zero new script-special bytes: compatibility smoke only, not an ordinary
source/pixel use or complete-scene equivalence claim. Earlier3530/500/census6000/
source-model/native/CLI/scene acceptances are not replayed.

Actual productionCLI criterion is closed. The retained Snow6000 census observed
two new realnull cells37C760/37C764, providing an ordinary source-use lead. It
does not prove ordinary use of the seven new sequences/pixels; choose that
criterion explicitly before a new scene/fullpair. No new fixture, navigation,
privatepayload edit, performance/space campaign or otherplatform test occurs.
Private CLI evidence is under `target/rom-data-script-special-cli/`: build,
processes/no-write/summary JSONs, threeWine logs and one-frame endpoint image.
Linux/USA/nativeWindows/new32:9 and alternate/override/highregistry/current-actor
source cases remain open. Source/model/managed/native/actualCLI children stay
closed, with no unchanged repeats.


## Script-special ordinary source locators and remaining pixel gate

A single new actuale62 WineSnow6000 locator on the retained authentic snapshot/
input reads48 new index B and zero new headers/frames/OBJ/pixels/sequences. This is
ordinary typednull-source use, consistent with the source-linked two new null
cells; it is not an every-frame differential or ordinary newpixel acceptance.
No actor-query census/source/native proof is repeated and no guardbuild/fullpair
is selected for this null-only observation. The seven new sequences remain
covered by their existing source/targeted native tests.

A new read-only search of81 existing authenticated EUR snapshots for exactly those
seven sequences finds no enabled or dormant matching bodytask. Exact context/
manager/signedcursor reads in retained RIVERdeployment snapshots identify
program158/key168, which has no future newproducer within that program. The
retained Start/Atransition618 with e62 also reads zero new bytes; its archive use
is only5 B/two opcodes/one program. Both locators are terminal in their exact scope.
Do not replay them unchanged or infer that every later scene is negative.

Program159/key169 contains selector2/group34/face0 atBAD829, which is a concrete
new-source producer. Its invocation is still unresolved; provisional battle-end/
battle-start labels are not evidence of reachability. Original12547A reads the
selected key at2192, while09BE8 queues a request at2194. Frozen RIVER first-turn
states keep selectedkey168 with no active script manager. A copiedEURDS20 cancelled-
flee B44 normal menu probe also supplies no new sequence proof; two new snapshots
remain private, originals and cartridge saves unchanged. No further battle
completion or DS20failed-return acceptance is claimed or repeated.

Ordinary newsequence/pixel use and complete-scene equivalence remain open. Next
work can select an independent remaining producer contract, retaining this
missing gate rather than weakening it. Private new evidence and guarded inputs
are under `target/rom-data-script-special-ordinary/`. No performance measurements,
newLinux/USA/nativeWindows/32:9 tests or production code changes occur here;
concurrent Godot/frontend and completed userDS20 work remain separate.


## Conditional alternate script-special source and typed model

The exact same151 low-selector decimal49 instructions now have a separate
alternate projection through metadata14 halfword06 and original233D8/CF180.
The conditions are selected before inspecting targets: a resolved nonnull unit
matches selector byte4, the original special-unit predicate selects metadata14,
its actor retains that same unit's actual alternate assignment under9B734,
override20 is clear and facing is0..3. These witnesses do
not assert every actor's current sprite, global reachability or a terrain name.
The16 high-registry instructions, explicit42/230 override and stale/changed actor
assignments stay separate; no row is discarded or all-sprite product invented.

Twenty logical producer pairs over14 selectors collapse to14 sprite/base pairs
across188/231/232/234. Their84 physical cells contain68 nulls and14 proper counted
sequences64 frames. Four OBJ lists20 objects and26 pixel requests7232 B follow only
operation1; shared commands2/8 keep their raw fields and prior reader acceptance.
All57 e62 resource file/source hashes are checked. No shared-index-root target,
role conflict, mixed old/new typed item or varying pixel extent occurs here.
The9048 B full graph has SHA-256
`52ba9bc267436719dda66f7cc1628bf72a4f98310a276845b6bc1ecd994cab7a`.

Existing ownership is8142 B alternate-battle,38 B initial-pose and52 B normal-battle.
The new20 spans816 B comprise216 index/8 header/80 frame/512 pixel bytes:54 cells52 nulls,
two sequences/four operation1 frames/two pixel requests. New proper bindings are
188/(32,33)/part0, with sequencesAD4950andAD4980. Concatenated new-source SHA-256
is`029ff8a0282346c25be4b436f7b5ea3e219e167d5639d497f7d495b0127a5e2c`.
Counts and original shape/size DMA arithmetic establish extents, with no guessed
bank end or frame-count threshold used to classify a target.

The [offline model](../crates/gba-core/src/rom_data/unit_obj_script_special_alternate.rs)
keeps strict producer/graph/JSON identities, indexed tiles and all original
command fields. It authenticates the exact EUR ROM and producer code, validates
each overlapping initial/normal/alternate typed view independently, then
subtracts their union. An unchanged second dependency cannot hide a mismatch
in the first. The
[source oracle](../crates/recomp/src/rom_data/script_special_alternate_model_tests.rs)
passes one ignored focused Winefilter for new physical cell constructor
aliases/null/proper resets and real scheduler/DMA uploads. One affected Windows
frontend test build is warning-free, frozen SHA-256
`3af29161ee386cf5a5e18ec3260032a14dbbca048151684af38c8db772fe38d2`.
An initial Wine startup failure occurs before the test because sandbox access
to the local server lock is read-only; its log is preserved. The same binary
then passes its first actual filter execution with the required server access.

Nineteen strict JSON/source/producer/shared-view guards pass, including altered
initial/normal views whose bytes also occur in alternate. All84 keys and all9048
source bytes reconstruct exactly; the new20 spans816 B match the independent
source plan. Only the54 new physical cells execute original constructor paths,
with both facing aliases:108 prefixes,52 null resets and two proper resets. Two
new original scheduler/queue/DMA3 uploads match entire VRAM and all512 newpixelB.
Existing shared commands2/8 are not replayed. The284 observed nonpixel load bytes,
492 PCs and7422 instructions describe coverage, without whole allocator/task ABI,
complete-state/native-clock or ordinary reachability claims. Private evidence is under
`target/rom-data-script-special-alternate-poses/` and
`target/rom-data-script-special-alternate-model/`.

At this source/model boundary managed/runtime/actualCLI and ordinary newpixel/
fullscene gates were pending, with production e62-d61 and USA e8-d7. Managed/
runtime and actualCLI are now closed below; ordinary and newLinux,
nativeWindows/32:9 tests remain pending. No game fixture, navigation, payload
edit, performance or storage measurement is selected for this source unit.


## Conditional script-special alternate managed runtime

EUR schema1/extractor63/decoder62 adds `unit-obj-script-special-alternate.json`,
resource `graphics.unit-obj-script-special-alternate`. Its direct dependencies
are metadata14, script archive, initial pose, normal battle and alternate battle;
there is no artificial dependency on conditionalnormal. The new59 generation
files/58 resources retain all57 earlier resource/coverage records and57 earlier
decoded files, while e62 remains available and USA stays schema1/e8-d7. The
accepted model is unchanged, file SHA-256
`96ce4c28cb19366fbb8804e3784782a1a4682551926b12315ae88fafed5ad035`.

The [immutable runtime owner](../crates/gba-core/src/rom_data/runtime/unit_obj_script_special_alternate.rs)
serves only20 new spans816 B, reconstructing typed index words, sequence counts/
opaque headers, command fields and indexed4bpp tiles. All initial/normal/
alternate shares retain their existing owners. Candidate pages386/391/89D/AD4
only select a possible reader; exact per-byte segments establish ownership,
including mixed reads through older owners and mutable raw holes. Temporary
source reconstruction buffers are dropped after authentication. One64 bit
sequence-use bitset covers the14full model sequences; counters remain transient.
No raw ROM shadow, liveID cap, task/animation rewrite, save-state or native ABI
change is introduced. Original selection, RAM task pools, scheduling, commands,
DMA, VRAM and palettes stay active.

The [new runtime oracle](../crates/recomp/src/rom_data/script_special_alternate_runtime_tests.rs)
implements two focused ignored Winefilters: publication/authentication/lifecycle
and original-interpreter/compiled complete-state-clock paths. One affected
Windows core/frontend test build passes without warnings, core compiled only
SHA-256`42a6a5cb05b68eb1e2dcf72c6051c8020d8041689be181aecf4073b48d13bb18`,
frozenfrontend`38d207c59262a94b883cc42b6f5bc909a262c02fd8af7ec80df985ff5f85598f`.
Both new exactWine filters pass on their first executions with required access
to the local Wine server.24 attachment+7 dependency guards, interrupted
publication/create-reuse-repair-move, failed-attach owner/fullstate isolation
and unavailable Load-Undo-backup-Restart/sharedowner lifecycle pass. Every816
newtypedB reconstructs directly:0 directory/216 index/8 header/80 frame/0 OBJ/512 pixel
bytes, two sequences. Earlier initial/normal/alternate probes each charge4Bto
their existing owner, without charging the new owner.

Twenty-four original-interpreter-compiled paths match complete machine states
and guestclocks with all9048 graph bytes altered, including shared older owners.
Part0 proper sequences, parts1/2 realnulls, two orientations, fullwordrawID, live
RAMframe, two uploads+DMA and all20 boundaries/widths/mirrors/realBIOSbus/SWI/DMA
pass. Mixed copies charge2 new+4 alternateB; the unaligned API preserves2 edited
rawBbeside2 newB. Compiled aggregate newrole bytes are`[0,36,6,43,0,1]`; actual
DMA is checked separately.1842 instructions/496 PCs/105 dispatches are coverage
counts, with no whole allocator/scheduler/actor ABI claim. Source/model/old54cell/
source-DMA and shared command2/8acceptance are not replayed.

Dataset SHA-256 is
`4ff51b24688cf1badef741c6b48619a7e20a0b781e8f62f2781453f2375cd3ec`;
manifest-file SHA-256 is
`cab6ea47dcf77ed81275f693bc921825458afc9fe0c772f98d3e61d55bf6401c`. Actual productionCLI and ordinary newpixel/fullscene
coverage stay separate, as do high16/42-230/currentactor contexts and newLinux/
USA/nativeWindows/new32:9. No performance/storage measurements or gameplay
checkpoint/navigation/payload changes are selected. Private evidence is under
`target/rom-data-script-special-alternate-runtime/`.


## Conditional script-special alternate actual production CLI

One new changed-implementation Windows production build is warning-free, frozen
SHA-256`36cba67d8e4094f2620a99aa97a055d3b004927f5167ee6e9f66653c35060ee9`.
The canonical executable is restored in finally with exact hash/mtime; main.rs
content stays unchanged and only its mtime invalidates Cargo's restored-output
assumption. The accepted source model and runtime implementation are unchanged
from their successful tests; no source/native/scene test is replayed.

ActualWine productionCLI prepare/reuse and one-frame oldcache attachment all exit0
from unrelatedcwd. The new e63 generation has59 files/58 resources and61 managed
files including current/lock; every generation file is byte-identical to the
accepted managed dataset. Reuse and attachment preserve all protected hashes
and timestamps, including the previously retained e62generation, ROM, cartridge
saves, authentic states/input, nativecache/TCC and canonical executable.

The dataset remains`4ff51b24688cf1badef741c6b48619a7e20a0b781e8f62f2781453f2375cd3ec`,
manifestfile`cab6ea47dcf77ed81275f693bc921825458afc9fe0c772f98d3e61d55bf6401c`,
model`96ce4c28cb19366fbb8804e3784782a1a4682551926b12315ae88fafed5ad035`.
One immutableF09 frame attaches the new owner but reads zero new source bytes;
this is compatibility smoke, without ordinary source/sequence/pixel or fullscene
equivalence evidence. Positive ordinary newpixel use remains pending and must
be observed before selecting a complete-scene comparison. Source/model/managed/
native/actualCLI children stay closed without unchanged retries. Private evidence
is under `target/rom-data-script-special-alternate-cli/`, including build/
process/no-write/summary JSONs, logs and the one-frame endpoint image.
Linux/USA/nativeWindows/new32:9, high16/42-230/changed-currentactor cases and other
ordinary gates remain pending. No performance or storage measurements occur.


A new read-only search of81 existing authenticated EUR snapshots for exactly the
two new proper sequences AD4950/AD4980(binding188/32-33/part0) finds no enabled
or dormant matching bodytask. This checks different targets from the closed
606 alternate/seven normal scans; neither is rerun. Every snapshot envelope/core/
payload/ROM and before/after hash+mtime is checked, without guest execution,
navigation, new checkpoint or payload edit. The source producer remains exact
selector3/group8/four archive references; current snapshots supply no replay
lead. The locator is terminalnegative in its scope, with no unchanged retry or
guardbuild/fullpair. Ordinary newsequence/pixel/equivalence remains open while
independent remaining override/highregistry source contracts can advance.
Private evidence is `target/rom-data-script-special-alternate-ordinary/`.


## Conditional forced42 and230script pose source model

Original9B734 stores a normal/alternate sprite into actor+34, then flag20 forces
normal42 or alternate230 at9B830/9B818. The source projection selects its conditions
before targets: a resolved nonnull actor retains that same unit's original
forced currentassignment under the actual mode branch, flag20 is set and facing
is0..3. It does not assign a static unit identity to low/high script selectors,
assert every actor/action reachable, invent a terrain name or change a live
selector cap. Flag20 clear/current changed/stale/highregistry source cases remain
separate.

The167 authentic decimal49 references supply13 exact group bases. Pairing those
with only the two original forced constants produces26 conditional mode/base
witnesses and334 reference witnesses over156 physical body/extra-part cells.
There are126 realnulls,28 proper counted sequences140 frames, eight OBJ lists27 objects
and42 pixel requests8000 B. Every key remains; known indexroot targets from all six
current unitOBJmodels are classified before parsing sequences. No shared-root
target, role conflict, mixed old/new typed item or varying pixel extent occurs.
All58 e63 owner file/source hashes,19 halfword/twoBL/five producer-code fingerprints
pass; prior producer evidence is read, without its old guest campaign replay.

The full11722 B graph has SHA-256
`6d0850006ab9c7225eb5930af6cd5f0d9f8737c84024239ff251c04ca6d8e323`.
Previous ownership is6252 normal-battle+4420 alternate-battle B only. New40 spans1050 B
comprise384 index/24 header/360 frame/26 OBJ/256 pixel bytes:96 cells90 nulls/six sequences/
18 frames(16 operation1/two operation2), one list4 objects/two pixel requests.
New-source SHA-256 is
`e47c73e8b278c7894b5f6fa2fb875850ef91474fa0e1a9779bf72ad7a2d5488a`.
Extents follow counts and original shape/size DMA arithmetic, without neighboring
pointer guesses, count-based target classification or removed queries.

The [offline model](../crates/gba-core/src/rom_data/unit_obj_script_override.rs)
uses a strict Normal/Alternate mode tag and exact original assignment provenance.
Both modes mirror the same actual group/reference sets; each mode covers all167
script references. It preserves typed frame words/tails/OBJattributes/indexed
tiles, validates shared normal/alternate views independently and subtracts their
union. Dependencies are the script archive and two actual prior pose views;
metadata14/unit identity is not an invented producer dependency. Production
revision stays e63-d62/USAe8-d7at this source/model boundary.

One [focused source oracle](../crates/recomp/src/rom_data/script_override_model_tests.rs)
is implemented for192 new physical-cell constructor aliases/90 null+6 proper reset/
two newoperation2 argument copies/two newpixel realDMA uploads256 B and strict
mode/reference/JSON/source/sharedview guards. One affected Windows frontend
build passes without warnings, frozen SHA-256
`5c3a9ae9dde8d944141d272960be3effb1f2b864b071ba56c246fbe046a79ef4`.
The single new exactWine filter passes on first execution:19 guards/all156 keys/
all11722 B fullgraph/40 new spans1050 B,192 original constructor aliases over96 new
cells/90 null+6 proper resets/bothnewoperation2 argument copies/two actualDMA3 uploads/
all256 newpixelB/entireVRAM. The458 observed nonpixelB/482 PCs/12422 instructions are
coverage only, without whole allocator/task/native-clock or ordinary proof.
Accepted model-file SHA-256 is
`27d6d0e0683f9cceb17155fbbac8c35fce9db1aceffde8c144ec66f00d1f8698`. No prior command/source/native/scene acceptance, gameplay fixture,
navigation, private payload edit or performance/storage measurement is repeated.
Private evidence is under `target/rom-data-script-override-poses/` and
`target/rom-data-script-override-model/`. Managed/runtime/actualCLI/ordinary and
newLinux/USA/nativeWindows/new32:9 remain pending, without wholeallocator/task ABI
or universal currentactor reachability claims.


## Forced script override managed runtime

EUR schema1/extractor64/decoder63 adds `unit-obj-script-override.json`, resource
`graphics.unit-obj-script-override`, with actual script archive/normal battle/
alternate battle dependencies. The new60 generationfiles/59 resources retain all
58 earlier decoded files/resource records/coverage and e63; USA stays schema1/
e8-d7. The accepted model remains byte-identical, SHA-256
`27d6d0e0683f9cceb17155fbbac8c35fce9db1aceffde8c144ec66f00d1f8698`.
No metadata14/highregistry actor identity is invented as a new dependency.

The [immutable typed owner](../crates/gba-core/src/rom_data/runtime/unit_obj_script_override.rs)
serves only40 newspans1050 B:384 index/24 header/360 frame/26 OBJ/256 pixel bytes.
Frame words/tails preserve both newoperation2 argument pairs; OBJ attributes and
indexed tiles reconstruct their original bytes. Earlier normal/alternate owners
and raw holes compose per byte; candidate pages37B/390/391/959/95A/A50/A95/AE1
only select a possible reader, exact segments establish ownership. One64bit
sequence-use bitset covers28full model sequences, counters remain transient and
source reconstruction buffers are dropped. Original actor selection/flag20
assignments, RAM task pools, scheduling, commands, DMA, VRAM, palettes, save
state and native ABI stay active, with no rawROM shadow or liveID cap.

The [runtime oracle](../crates/recomp/src/rom_data/script_override_runtime_tests.rs)
implements two focused ignored Winefilters: publication/authentication/lifecycle
and original-interpreter-compiled complete-state/clock paths including bothnew
operation2arguments and OBJreads. One affected Windows core/frontend testbuild
passes without warnings, core compiled only, frozen core/frontend SHA-256
`f5245f1747c20b69a884405501051f16bf07e6859664ee240aae4d7e1e818856` /
`d07413a1f75d0263ebf9be25fd5415ca5a299b22c760066fae23c913f8dea9bc`.
Both new exactWine filters pass on their first executions.26 attachment+5 direct
dependency guards, interrupted publication/create-reuse-repair-move, failed
attachment owner/fullstate isolation and unavailable Load-Undo-backup-Restart/
sharedowner lifecycle pass. All1050 newtypedB and six new sequences reconstruct
exactly; priornormal4B/alternate4B retain their existing owners.

Twenty-seven original-interpreter-compiled paths match complete machine states
and guestclocks with all11722 graphB poisoned, including older shares. Proper/null
constructors/bodyparts, two orientations/fullwordrawID/liveRAMframe, bothnew
operation2 argument pairs, newOBJ/two uploads+DMA/all40 boundaries/widths/mirrors/
realBIOSbus/SWI-DMA pass. Mixed copies charge2 new+4 alternateB; unaligned API
preserves2 editedrawB beside2 newB. Compiled aggregate newroles are
`[0,36,6,53,56,1]`, actualDMA checked separately.1755 instructions/486 PCs/110 native
dispatches describe coverage only; no wholeallocator/task/actor or ordinary
claim. Source/model/192prefix/96cell/sourceDMA and oldcommand/scene acceptance
remain closed without repeats.

Dataset SHA-256 is
`40a16bbce4c5f6f78329e389008c00b14ffc28150d349c7df38d3f2faa89659d`;
manifest-file SHA-256 is
`8ebf0ef0b6e6204adda36426dece399e7c0d4b2336bce2ea4467ce23228bf014`. ActualproductionCLI/
ordinary and newLinux/USA/nativeWindows/new32:9 stay separate; no performance/
storage measurement, gameplay fixture/navigation or private payload edit is
selected. Evidence is under `target/rom-data-script-override-runtime/`.


## Forced script override actual production CLI

One changed-implementation Windows production build is warning-free, frozen
SHA-256`8a987e992153db0b7d01ecea8e494f60b593c5944e3ce9fe815f0c3186e3d296`.
The canonical executable is restored in finally with exact hash/mtime, main.rs
content unchanged and mtime-onlyCargo invalidation. Source/runtime implementation
and accepted model remain unchanged from their successful tests; none is replayed.

ActualWine CLI prepare/reuse and one-frame oldcache attachment all exit0 from an
unrelated cwd. The e64 generation has60 files/59 resources and62 managed files with
current/lock. Every generation file is byte-identical to accepted managed output;
reuse/attachment preserve all protected hashes/mtimes, including previous e63,
ROM/cart/snapshots/input/nativecache/TCC/canonical. Dataset remains
`40a16bbce4c5f6f78329e389008c00b14ffc28150d349c7df38d3f2faa89659d`,
manifest-file`8ebf0ef0b6e6204adda36426dece399e7c0d4b2336bce2ea4467ce23228bf014`,
model-file`27d6d0e0683f9cceb17155fbbac8c35fce9db1aceffde8c144ec66f00d1f8698`.

One authentic immutableF09 frame attaches the new owner but reads zero newbytes,
compatibility smoke only. Ordinary newsequence/pixel/fullscene equivalence
remains open, requiring a positive case before a guardbuild/fullpair. Six new
proper sequence targets are distinct from old606 alternate/seven normal/two alternate
script locator targets; any new existing-fixture check must remain read-only and
candidate-only until actualWineusage. Source/model/managed/native/actualCLI
children stay closed/no unchanged retry. Evidence is under
`target/rom-data-script-override-cli/`, with build/process/no-write/summary JSONs,
three Wine logs and the one-frame endpoint image. NewLinux/USA/nativeWindows/
new32:9/highregistry/currentactor and other source cases remain pending, without
performance/storage measurements, gameplay fixtures/navigation or payload edits.


A new read-only81 existing EUR snapshot scan for exactly the six new proper
sequences42/(32,33,40,41) and230/(32,33), allpart0, finds no enabled or dormant
matching bodytask. Header/core/payload/ROM and before/after hash+mtime remain
authenticated. This is a different target set from the closed606alternate/
sevennormal/twoalternate scans; none is repeated. The locator is terminalnegative
in its scope, without newgameplay, navigation, payload edits, build or fullpair.
Ordinary newsequence/pixel/fullscene evidence remains open while independent
highregistry/currentactor source contracts can advance. Private evidence is
`target/rom-data-script-override-ordinary/`.


## Registry selectors and known special-unit source projection

The sixteen retained high-selector decimal49 instructions have seven exact
selector/base pairs:128→8/48/136,129→0/140,132→136,133→136. The registry/fallback
continues to resolve a live unit and the actor lookup compares unit pointers;
no immediate sprite or fixed unit/class identity is encoded in those selectors.
The new source domain is chosen before inspecting targets: the resolved nonnull
unit has byte4 in knownmetadata14 logical IDs2..94, the actor retains that same
unit's original normalCF144/alternateCF180 assignment under the actual mode
branch, override20 is clear and facing is0..3. OriginalCBAD4 reads unit+4>1; the
getters read half04/06 from14×that same logicalID, with actor assignment unchanged.
Forty-one halfword/four literal/eight BL fingerprints and the exact archive/93 row
catalog authenticate that path before any animation target is parsed.

Those source fields produce1302 conditional mode/registryselector/unitlogical/
base witnesses and2976 reference witnesses. They collapse to74 sprites/370 sprite-
base pairs,2220 logical body/part queries and1908 physical cells:1784 logical nulls,
1537 physical nulls,353 proper counted sequences2081 frames,60 OBJ lists279 objects and
841 indexed4bpp requests321088 B. All59 e64 owner file/source hashes are checked.
Known indexroots from all seven current unitOBJmodels are classified before
counted sequences; this projection has none. There are no internal role overlaps,
mixed typed items or varying pixel extents, and no selected key is discarded.
Counts and original shape/size DMA arithmetic establish extents, without a
count threshold or neighboring pointer used to decide a target type.

The full373842 B source graph SHA-256 is
`1151b354c92613f2020980b5825090d205d99b0646dc4da6ac3fe81d1a0ceef9`.
Shared358566 B retain their previous owners:74006 initial/254186 normal/3792 low-script-
normal/25650 alternate/80 low-script-alternate/852 equipment. The new272 spans15276 B
are2392 index/84 sequence-header/1920 frame/10880 pixel bytes:598 cells567 nulls,
21 sequences96 operation1 frames and37 pixel requests, with no newOBJlist. New-source
SHA-256 is`eef259d8b369d5c9e1e8dccf82f6d125a8bb405580e2abd750242fd9fca85169`.
Logical sprite/root aliases remain explicit; they do not duplicate ownership.

This source-contract child is closed. The completed typed model and focused
Wine oracle below retain all1302 witnesses/2220 keys and independently validate
each of the six previous typed views before subtracting their union. The
source-only audit itself performs no model/build/guest/runtime or actualCLI/
ordinary check. EUR e64-d63/USA e8-d7 stay
unchanged; no gameplay fixture, navigation, payload edit, performance or storage
measurement occurs. Private static evidence is under
`target/rom-data-script-registry-special-poses/`.

This domain is conditional on known special-unit rows, without completing
highregistry identity, genericunit0/1, out-of-catalog/redirect/forcedoverride or
changed/stale actor sources. It is not an every-unit/action reachability promise
or a live input cap. Ordinary newpixel/fullscene and Linux/USA/nativeWindows/
new32:9 remain pending while those independent source branches continue.


## Typed registry-knownspecial script pose model

The [offline model](../crates/gba-core/src/rom_data/unit_obj_script_registry_special.rs)
retains all1302 mode/registryselector/unitlogical/base witnesses/2976 conditional
references and2220 logical query keys. An explicit Normal/Alternate tag selects
metadata14 half04/06 for the exact93 logical rows and seven actual high-selector/
base pairs. It keeps74 roots/353 sequences2081 frames/60 OBJ lists279 objects/841 indexed
pixel blocks. No fixed registry unit/class identity, live input cap or removed
query is introduced. Genericunit0/1/out-of-catalog/redirect/changed-currentactor
and global reachability remain separate.

Source reconstruction coalesces only byte-identical logical aliases to1908
physical cells. Contradictory bindings sharing one cell fail, and six previous
full typed views are each checked independently before their union is excluded:
initial, equipment, normal, alternate, low-scriptnormal and low-scriptalternate.
An unchanged overlapping view cannot hide a mismatch in another dependency.
Only272 newspans15276 B form its owned-source fingerprint; the373842 B full graph and
all original frame words/tails/OBJattributes/indexed4bpp pixels remain lossless.

The [focused source oracle](../crates/recomp/src/rom_data/script_registry_special_model_tests.rs)
passes1196 new physical-cell facing-alias prefixes/567 null+21 proper resets and
37 real scheduler/DMA uploads10880 pixelB with entireVRAM equality. Its26 guards
cover strict JSON/metadata/archive/conditional-reference/six-old-view/alias
conflicts. The initial Windows
frontend build found a test-only type mismatch: initialpose::Sequence is distinct
from equipment::Sequence. Its log/source preimages are retained; only the initial
sequence-position lookup is corrected, model/source plan unchanged. Separate
retry build passes without warnings; frozen frontend SHA-256 is
`e55e7b3f60e69e22f8d7496c3bdd1fc99a9eed86293c14631292cedf30b168ce`.
The first actual exact Wine filter passes. No previous command/source/managed/
native/scene acceptance is rerun.

Production e64-d63/USA e8-d7 remain unchanged, managed/runtime/actualCLI/ordinary
newpixel/fullscene criteria remain pending; no native complete-state-clock or
wholeallocator/actor ABI claim is made at this source stage. Evidence is under
`target/rom-data-script-registry-special-model/`. Linux/USA/nativeWindows/new32:9
remain pending, no gameplay fixture/navigation/private payload edit, performance
or storage measurement.


## Managed registry-knownspecial poses and typed guest reads

EUR e65-d64 adds `graphics.unit-obj-script-registry-special` /
`unit-obj-script-registry-special.json`, with actual metadata14/archive producer
dependencies and six shared typed views: initial, equipment, normal, alternate,
low-scriptnormal and low-scriptalternate. All1302 conditional witnesses/2976 refs/
2220 keys and1908 physical cells are retained. The immutable typed owner serves
only272 newspans15276 B (2392 index/84 header/1920 frame/10880 pixel); other bytes
retain their earlier owner or mutable raw ROM. Sequence use spans all353 model
identities while only21 newproper sequences belong to this owner. Animations,
live facing, task allocation, commands, scheduler, DMA and VRAM stay guest work.

One affected Windows core/frontend build passes without warnings. Both first
actual focused Wine filters pass:33 attach+10 dependency guards/create-reuse-repair-
move/59 prior resources and e64 retained/all15276 typedB/21 new sequences, plus
load/Undo/backup/restart with the attached directory unavailable. Failed attaches
retain the previous owner and complete machine state. Four shared bytes read
through each of the six prior owners do not increment this new owner.

Twenty-five original/interpreter/compiled paths preserve complete states and
clocks with all373842 directgraphB altered. They cover new index/header/frame/
pixel fields, realnull parts1/2/two orientations/raw fullwordIDs/liveRAM frames,
272 source boundaries/widths/mirrors/realBIOS-bus/CpuSet/FastSet/DMA and mixed
2 new4 alternate or2 new2 editedraw windows. Compiled category counts are
[0directory,36index,6header,43frame,0OBJ,1pixel]; DMA is checked separately.
No previous command/source acceptance is repeated; no wholeactor/allocator ABI
claim. The source owner remains the only replacement for the selected bytes.

Dataset SHA-256 is
`9bfe0d6e8ded8e31ee33c2bb962adc2b08159518451a869a188498273ed33e26`,
manifest file `7ec5b72ccbd4abc40bb69ecb26a6a0eb7ee086194f43c56435e501253b8841c8`,
model file `fded7e60e6ecbe3b904899b1e6d00a9ed06c85608589f1c7057aaefdc164384b`.
Frozen frontend is
`904aede2247e973b34a65ff0ea2ad34dc7809bf6bf6592392bba3fab1cbe95bc`;
core compile-only `c2da0c37a1e544ad674a985aa509448119efe9eccbca9f6c40a53a5abfab773c`.
Build/Wine1379/1381hash-mtime guards and23compiled inputs remain unchanged.
The justclosed source-model stage's10212prior privatehash proof is reused,
without a repeated whole legacy-artifact campaign.

ActualCLI is closed below; ordinarynewpixel/fullscene/globalregistryidentity and genericjob/
outofcatalog/redirect/changedactor remain separate; Linux/USA/nativeWindows/
new32:9 pending, no performance/storage measurement or fixture/navigation/
private payload edit. Private evidence:
`target/rom-data-script-registry-special-runtime/`.


## Registry-knownspecial actual production CLI

A single warning-free Windows production build freezes
`661c5af78e16f41101aafa33bfb863b2a720296ebe5d36e2616200f46e1da9bb`.
The canonical executable is restored with its exact hash and modification time;
only the main source modification time invalidates Cargo's output assumption,
without a content change. Actual Wine CLI preparation from an unrelated working
directory creates61 generation files/63 managed files in EUR e65-d64, with all61
files identical to the accepted managed dataset and all eight actual dependencies.
The next preparation reuses the same generation without changing any file hash
or modification time.

One frame loaded from the authentic immutable EURF09 checkpoint attaches e65
and loads the existing native cache. Every new registry-special source counter
is zero. This is an attachment/compatibility smoke check; ordinary newsequence/
pixel/fullscene equivalence remains open. No accepted scene/source/runtime
proof is replayed or gameplay fixture created. Original checkpoints, cartridge
saves, cache, loader and recordings retain their protected hash/modification time.
Private evidence: `target/rom-data-script-registry-special-cli/`, generation
`generation-J0yWi0`, accepted dataset `9bfe0d6e..`. Linux/USA/nativeWindows/
new32:9/globalregistryidentity/genericjob/outofcatalog/redirect/changedactor remain
separate, without performance/storage measurements or private payload edits.


The new read-only locator examines the same81 authenticated immutable local
snapshots against exactly21 newproper registry sequences (all newbindingspart0).
It finds no enabled or dormant matching original body task. It checks the task's
first/current frame pointer/count/sprite/animation against the original index
formula and validates header/payload/ROM plus each input hash and modification
time before/after. Previous606 alternate/seven normal/two alternate/six override
target scans are not repeated. This locator is closed without a guest run, new
fixture, navigation, payload edit or fullpair; ordinarynewpixel/fullscene remains
open. Evidence: `target/rom-data-script-registry-special-ordinary/`.


## Registry selectors and generic direct-job source projection

The same16 high-selector decimal49 references/seven exact selector-base pairs
now have a separate conditional generic-unit source contract. The registry
resolves a nonnull unit with byte4equal0or1; its actor retains that same unit's
original normalCF144/alternateCF180 assignment under the actual mode branch,
with override20 clear/facing0..3. The151 low-selector references have selectors
greater than1 and resolve units with matching byte4, so they cannot form this
generic branch. No static registry unit/job identity or every-actor reachability
is assumed.

For properties4 and5, CF144/CF180 call CCC48, which reads currentjob unit+5 and
alternatejob unit+7. These nonzero property IDs bypass the property0 RAMoverride
at unit+100. CBEC8truncates job/property inputs to bytes, applies the original
52-byte stride and routing, then assembles property4from row+7/+8 or property5
from row+9/+10. A direct route0row does not consult the alternatejob value. The
getters and233D8zeroextend their result to16bits; there is no signed-negative/
null guard or fallback here.

All116 known metadata52 rows are classified before animation targets:100 have
concrete normal and alternate fields,10 have a concrete normal field and alternate
FFFF,2 have both FFFF, and4 use livealternate routeFF. The normal concrete domain
has110 rows; the alternate one has100. The first helper's joint110 row assumption
failed on that metadata classification before any target was read; the corrected
contract keeps mode-specific fields and every excluded sentinel/redirect
observation. Normal job0/1FFFF and alternate job0/1/46-50/64-65/69-71FFFF remain
separate source cases, as do the four livealternate redirects. No row is pruned
from the declared mode-specific concrete domain.

The resulting2940 mode/unitkind/registryselector/currentjob/base witnesses retain
6720 conditional reference witnesses. Both unit kinds0/1 and every actual high
selector/base pair remain explicit; the alternatejob is unrestricted on route0.
Eighty-three halfword/six literal-or-dispatch/eleven BL fingerprints and exact
metadata/archive fields authenticate this producer before target parsing. All
60 e65 owner file/source hashes are authenticated before trusting the eight
existing unitOBJmodels' known roots.

The projection has107 sprites/535 sprite-base pairs/3210 logical queries and3210
physical cells,2420 real nulls,777 proper counted sequences5093 frames,45 OBJ lists
231 objects and1895 indexed4bpp requests677280 B. Twelve further nonnull pointers
are explicit shared index-root views: sprite247animations136/137/140/141parts
0/1/2read exactly the initial-pose directory cells for sprite48..59. Each target
is that sprite's authenticated index root and its first word matches the
authenticated initial sequence field. These are not sequence headers; no count
threshold, neighboring bank end or null replacement chooses their type.

The full796992 B source graph SHA-256 is
`78b1f978d4f97e3b1b842998124703d4488b2992ecf9fa232782d37fdec4d3ab`.
Previous owners retain697168 B:72476 initial/436910 normal/185458 alternate/
16 low-scriptalternate/40 registry-knownspecial/2268 equipment. There is no internal
role overlap, mixed old/new typed item or varying pixel extent. The new659 spans
99824 B comprise5544 index/504 header/11760 frame/82016 pixel bytes:1386 newcells/
1260 nulls,126 newproper sequences588 operation1 frames and268 newpixel requests,
with no newOBJlist. New-source SHA-256 is
`44033ff6d5c52eb5ce768cf725db2b1c5bd906fe98a36be7082874304921cdd9`.

This source-contract child is closed. The completed lossless model and focused
Wine oracle below preserve all witnesses/queries/12initial-root views, validate
six previous full typed views independently, and cover2772 newcell facing aliases/
1260 null+126 proper resets/268 actualDMA uploads82016 B/wholeVRAM. Newframescontain
only operation1; prior operation2/8/0/6acceptance stays closed. The static audit
itself performs no model/build/guest/managed/runtime/CLI/ordinary check; EUR e65-d64/USA e8-d7
remain unchanged. No guest, fixture/navigation/private payload edit, performance
or storage measurement occurs. Private evidence:
`target/rom-data-script-registry-generic-poses/`.

Livealternate redirects, FFFF/out-of-catalog/changedcurrentactor/globalregistry
identity and ordinary newpixel/fullscene remain separate. Linux/USA/native
Windows/new32:9 remain pending.


## Typed registry generic direct-job model

The [offline model](../crates/gba-core/src/rom_data/unit_obj_script_registry_generic.rs)
retains2940 mode/unitkind/selector/job/base witnesses6720 refs/107 roots/3210 keys,
777 proper sequences5093 frames/45 OBJ lists231 objects/1895 indexed pixel blocks.
Its strict typed targets preserve12 initialindex-root views alongside realnulls
and proper sequences. Original words/tails/OBJattributes/pixelnibbles remain
lossless; the existingmetadata52 dependency retains every one of116 rows, including
all sentinel/redirect observations outside the conditional concrete domain.

Source reconstruction independently validates initial/equipment/normal/alternate/
low-scriptalternate/registry-knownspecial full typed views before subtracting
their union. It validates all12initialdirectory/index target witnesses and the
inherited alternate model's initial views. Only659 newspans99824 B form its owned
fingerprint; the full796992 B graph remains inspectable. No fixed registryjob,
live cap or discarded selected query is introduced.

One [focused source oracle](../crates/recomp/src/rom_data/script_registry_generic_model_tests.rs)
passes2772 newcell facing-alias prefixes/1260 null+126 proper resets/268 real
scheduler-DMA uploads82016 pixelB/entireVRAM. Its34 guards cover strict JSON/producer/
metadata/archive/six-independent-old-view/shared-root mismatches. One affected
Windows frontend build passes firstattempt without warnings; the first actual
exact Wine filter passes. Frozen frontend SHA-256 is
`bd8727eecdb46327eab68b067d84d6cfbb80f3fd34c849553b35a57ba4eca2ec`.
All1462activeWinehash-mtimeguards/15compiledinputs remain unchanged. Prior
command/source/managed/native/scene acceptance is not replayed; newframesare
operation1only.
Productione65-d64/USA e8-d7 remain unchanged. Managed/runtime/actualCLI/ordinary
newpixel/fullscene and FFFF/redirect/out-of-catalog/changedactor/globalidentity
remain separate. Linux/USA/nativeWindows/new32:9 pending, no fixture/navigation/
privatepayload/performance/storage work. Evidence:
`target/rom-data-script-registry-generic-model/`.


## Managed registry generic direct-job poses and typed guest reads

EUR e66-d65 adds `graphics.unit-obj-script-registry-generic` /
`unit-obj-script-registry-generic.json`, with actual metadata52/archive producer
dependencies and six shared typed views: initial, equipment, normal, alternate,
low-scriptalternate andregistry-knownspecial. All2940 witnesses6720 refs/3210 keys/
777 sequences and12 explicit initial-root targets are retained. The immutable
owner serves only659 newspans99824 B (5544 index/504 header/11760 frame/82016 pixel);
previous owners/raw ROM retain all other bytes. Thirteen64-bit words cover all
777 sequence identities, with only126 newproper sequences owned here. Facing,
tasks, commands, scheduler, DMA and VRAM remain guest work.

One affected Windowscore/frontend build passes firstattempt without warnings.
Both firstactual exact Wine filters pass:36 attach+10 dependency guards/create-
reuse-repair-move/all60 prior resources/e65 retained/all99824 typedB126 newseq, plus
load/Undo/backup/restart with the attached directory unavailable. Failed attaches
retain the previous owner and complete machine state. Four shared bytes read
through each of the six prior owners do not increment this new owner.

Twenty-five original/interpreter/compiled paths preserve complete states and
clocks with all796992 directgraphB altered. They cover new index/header/frame/
pixel fields, realnull parts1/2/two orientations/raw fullwordIDs/liveRAM frames,
659 source boundaries/widths/mirrors/realBIOS-bus/CpuSet/FastSet/DMA and mixed
2 new4 alternate or2 new2 editedraw windows. Compiled category counts are
[0directory,36index,6header,43frame,0OBJ,1pixel]; DMA is checked separately.
No previous command/source acceptance is repeated; no wholeactor/allocator ABI
claim. Only the selected original source bytes change their runtime owner.

Dataset SHA-256 is
`e31fcad69734c355161e78984e1ef7377408e9b2a72541851ccc3af5580c9df3`,
manifest file `6d039fda52185403b61c5e2b3fcd32c519889b94dd9fd0027e77a2cfa2a016a0`,
model file `3bd5b90a5796af349f97a178f4ff9004214f3b2d02d5735b1ceabfdf66ac1fd2`.
Frozen frontend is
`6a853cba672f0e14266e661dee24e968a14c07edea0efcbb7b207935909f7f31`;
core compile-only `cfafc96e349dbb1a99714245fa1339475a75525f6d10e92d882e0aac86992a2c`.
All1463build/1465Wine activehash-mtimeguards and26compiled inputs are unchanged;
closed02/newsource/privateasset proofs are reused without another whole10746
legacy-artifact campaign. Static newsource review proved190mixedalternate index
windows before selecting the runtime boundary case.

ActualproductionCLI is closed below; ordinarynewpixel/fullscene and FFFF/redirect/out-of-catalog/
changedactor/globalregistryidentity remain separate; Linux/USA/nativeWindows/
new32:9 pending. No performance/storage measurement or gameplayfixture/navigation/
privatepayload edit. Concurrent coverage work stays outside this change. Evidence:
`target/rom-data-script-registry-generic-runtime/`.


## Registry generic direct-job actual production CLI

One warning-free Windows production build freezes
`d5092be662f5a16c6fe22e2b0ec82913511a770a982336bf850435c0046ee40b`.
The canonical executable is restored with its exact hash and modification time;
only the main source modification time invalidates Cargo's output assumption,
with no content change. Actual Wine CLI preparation from an unrelated working
directory creates62 generation files/64 managed files in EUR e66-d65. All62 files
match the accepted managed dataset and all eight actual dependencies; the next
preparation reuses the same generation without changing any hash or modification
time.

One frame from the authentic immutable EURF09 checkpoint attaches e66 and loads
the existing native cache. Every new generic-registry source counter is zero.
This closes an attachment/compatibility smoke check; ordinarynewsequence/pixel/
fullscene equivalence remains open. No accepted scene/source/model/runtime
proof is replayed or gameplay fixture created. Protected original checkpoints,
cartridge saves, cache, loader and recordings retain their hash/modification time.
Evidence: `target/rom-data-script-registry-generic-cli/`, generation
`generation-ljTnRy`, accepted dataset `e31fcad6..`. FFFF/redirect/out-of-catalog/
changedactor/globalregistryidentity/Linux/USA/nativeWindows/new32:9 remain
separate, without performance/storage measurements or private payload edits.


The new read-only locator compares exactly126 newproper generic-registry sequences
with the81 existing authenticated immutable local snapshots. All newbindingsare
part0, so the original actor bodytask link+44 applies. It checks first frame/
count/sprite/animation against the original index formula and retains every
currentpointer position: inside, at-end, outside or misaligned. No enabled or
dormant matching bodytask is found; terminal-frame positions are not discarded.
Model/source/bodylink fingerprints and each input's header/payload/ROM/hash/
modification time pass before/after. Prior21 knownspecial/six override/seven normal/
twoalternate/606 alternate target scans are not repeated. This locator is closed
without a guest run, newfixture, navigation, privatepayload edit or fullpair;
ordinarynewpixel/fullscene remains open. Evidence:
`target/rom-data-script-registry-generic-ordinary/`.


## Registry generic jobs redirected to a known alternate job

The high-registry contract also covers current jobs80,81,82 and85 when the
unit's alternate job has a concrete selected field in a known route0 metadata52
row. These four current rows have routing byteFF. CCC48 reads current job at
unit+5 and alternate job at unit+7; CBEC8 keeps the alternate byte in r4 and the
property in r5. For properties4/5, the FFbranch reaches CC35A, selects
`metadata52_base + 52 * r4`, and returns to the same property dispatch at CBEE2.
The selected alternate row supplies the sprite field, followed by the original
u16zeroextension. The primary FFrow's stored sprite fields do not supply it.

The domain is chosen before target inspection: the exact16 high decimal49 script
references/seven selector-base pairs, nonnull unit byte4 equal0/1, retained
same-unit original normalCF144/property4 or alternateCF180/property5 assignment,
the actual mode branch, override20 clear and facing0..3. No fixed registry
identity, live job cap or universal actor reachability is inferred.

All116 rows remain classified. The110 normal and100 alternate concrete effective
rows yield11760 conditional producer witnesses and26880 reference witnesses.
Across four primary jobs and both modes, all928 effective-job classifications
are retained:840 concrete,56 u16FFFF and32 routeFF self-loops. Normal effective jobs0/1
and alternate jobs0/1/46-50/64-65/69-71 retain their FFFF result; an alternate row
with routeFF selects itself repeatedly because r4 does not change. These cases
are outside this concrete graphics projection, without a host fallback.

Ninety-eight halfword, six literal/dispatch and eleven BL fingerprints authenticate
the producer path before targets. All61 current resource files and their source
hashes are then authenticated. Each of the2940 accepted direct-job witnesses has
exactly four primary-job preimages. Their6420 facing queries collapse through the
original aliases to the same3210 canonical cells:2420 null,778 proper-sequence
bindings referencing777 unique sequences, and12 explicit initial-index-root views.
The107 sprites/535 sprite-base pairs/5093 frames/45 OBJ lists/1895 pixel requests and
entire796992 B source graph retain the accepted SHA-256`78b1f978..` and seven current
owners. The generic resource still owns99824 B; newly owned bytes are zero.

This closes additional producer provenance using existing typed metadata52 and
generic graphics resources. EUR stays e66-d65 with62 files/61 resources; no duplicate
asset, decoder change or revision is needed. The closed metadata52Wine source
oracle (6369 original/294 synthetic returning cases and six nonreturning probes),
75 native metadata52 paths and e66 source/model/runtime/CLI proofs are reused.
No unchanged build, guest test, fixture or navigation run is repeated.

Ordinary scene use, global registry identity, FFFF/nonreturning/out-of-catalog
and changed-actor cases remain open. Linux, USA, native Windows and new32:9
validation remain pending; USA stays e8-d7. No private payload edits or
performance/storage measurements occur. Private evidence:
`target/rom-data-script-registry-redirect-known-job/producer-contract.json` and
`source-contract.json`.


## Known generic-job FFFF results and raw bus reads

The remaining known FFFF fields have a separate conditional reader contract.
Direct normal jobs0/1 and alternate jobs0/1/46-50/64-65/69-71, plus the four
primary routeFF jobs selecting those alternate rows, yield196 direct and784
redirected witnesses/2240 reference witnesses. The same16 high script references,
seven pairs, unit kinds0/1, retained original assignment and override20 clear
apply. Effective facing0..3 is measured after the original property40 override;
script49 uses bodyflag0 and the same base for parts0/1/2.

Seventy-one reader halfwords, three exact original code blocks and two literals
authenticate the path before target reads. The getters return zeroextended
65535 and the actor stores/loads the sprite as u16. The original directory helper
22174 shifts the fullword ID by two without a sentinel, sign or range guard.
A zero selected index word triggers the early-1 return at227AE; FFFF is not checked
as a sprite-ID sentinel there.

The earlier actor-property read at083B4C12 returns DC86. The directory read at
083D4830 returns14AE3F1E. All60 facing queries/30 distinct selected-word addresses
remain in the unmapped14 region, with low address bits2. Current CPU LDR aligns
the address then rotates the word16 bits; current MemMap obtains unmapped bytes
from live`bios_open`. This is state-dependent bus behavior, with no authenticated
ROM sequence header. It does not establish a constant null result or universal
nonreturning path.

The two original ROM reads total6 B. Their strict typed model and versioned
runtime ownership are recorded below; this classification phase left them raw.
They are not modeled as a new sprite root or counted sequence, and no pointer correction,
sprite-ID cap or host fallback is introduced. The reader-classification child
is closed, while ordinary reachability, ownership of these6 B, unknown inputs
and global registry/changed-actor conditions remain separate. At this source
classification boundary e66-d65 and USA e8-d7 were unchanged. No new build, guest/fixture/navigation run, private payload edit
or performance/storage measurement occurs; Linux/USA/nativeWindows/new32:9
validation remains pending. Evidence:
`target/rom-data-script-registry-ffff-read/`.


## Typed model for known FFFF reader fields

`unit_obj_ffff_reader_fields` models the two source reads as one unsigned16-bit
property word and one full encoded32-bit directory word, with exact source
offsets and query identity65535. This preserves high bits, zero values and low
pointer bits. Structural validation assigns no ROM target or sequence meaning
to the directory value. The existing property-word, byte-input alias and valid
animation/root models keep their previous domains and bytes.

The model records980 conditional producer witnesses/2240 reference witnesses:
196 direct and784 alternate-job redirects. It derives them from the actual
metadata52 and archive49 data, reusing the existing seven-pair parser and joint
job classification. Direct rows leave the live alternate byte unrestricted;
FF redirects retain the effective returning row. These are conditional
provenance records, with no fixed global registry/actor identity, live sprite
cap or blanket treatment of nonreturning redirects.

Strict JSON, source spans, byte lookup, source authentication and metadata/
archive dependency validation preserve exactly two ranges/six bytes, disjoint
from all63 current e69 resource owners. Canonical source hashes remain
`f3baef64..` for the property word and `5ee0214f..` for the directory word.
No raw-ROM shadow or invented sprite root/header/pixel data is retained.
The serialized model is private validation output, SHA-256
`4985d84c90180c30aeceff37be1e3c2482714238fec87f65b2189d4d6b070d84`.

The first affected Windows frontend test build passes warning-free, frozen
`83ffcd75ef4644a6aed6e90b84d29645fb6b4153a82584403693706281f0b602`.
One new exact Wine filter passes independent comparison of all980 producers/
2240 references and six reconstructed bytes,13 structural/dependency/source
rejections and three full-bit numeric roundtrips. Two complete original readers
execute28 instructions and read all six bytes. The property result is
zeroextended; the directory result preserves its encoded value and original
12-byte selector addition. Callee registers and all declared RAM/VRAM/OAM/palette
outside the original helper's four-byte LR stack write remain intact.

All156 build/157 Wine hash/mtime guards and35 compiled input preimages
remain exact, including the earlier A4 ordinary guard and its accepted evidence.
The closed71-pin/60-query source classification and old model/runtime/scene
acceptances are reused without replay. This filter does not execute the selected
unmapped index load, a native-clock pair or an ordinary scene.

The model child is closed. Versioned publication and typed bus ownership are
recorded below. This model phase left e69-d68/64 files63 resources and USA e8-d7
unchanged. Live unmapped0x14 BIOS/open-bus/unaligned behavior stays guest work.
Linux, USA, native Windows and new32:9 validation remain pending. No fixture,
navigation, private gameplay payload edit or performance/storage measurement
occurs. Evidence: `target/rom-data-unit-obj-ffff-reader-fields-model/`.


## Actor property words from known sprite assignments

Original221C4 reads an unsigned halfword at`08394C14 + 2 * sprite_id`, using the
fullword input without a live index cap. Actor code9ACF8 loads sprite+34 as u16,
calls the getter at9AD0E, zeroextends the result into r8 and passes it to22788 as
argument r3. For a new task, the constructor keeps it in r7, supplies it to22E00
for allocation and writes it to task+16 through22DF4. An existing task instead
reloads its own task+16 word, preserving that value. The inspected2254C path uses it as
an allocation request in a range check; no flag-bitfield or VRAM-unit meaning
is assigned to the raw value.

The source domain is chosen before reading words: retained same-unit original
normalCF144/alternateCF180 assignments from known concrete metadata52 rows and
metadata14 logical IDs2..94, plus the original mode overrides42/230. The110 normal
and100 alternate direct job fields,93 special fields per mode and two overrides
retain398 producer witnesses. Known concrete job redirects produce the same
effective fields through the closed redirect contract. Equipment-to-body
pairing, changed actors, unknown indices and global registry identity are not
inferred. The known FFFF raw6 B remain separate.

Ninety-eight halfword/fifteen BL fingerprints, four exact original code blocks
and the property-base literal authenticate the producer before target reads.
The witnesses derive182 sprite IDs and182 exact two-byte queries. All61 current
resource file/source hashes authenticate before inspecting words. Every word
is unowned: four disjoint source ranges total364 B, with SHA-256
`ad328c8ebccfc43091dc878c06dab33b22521d7b617d4b11232e4a532ffc2208`.
There are139 words equal0x0010 and43 equal0x0018; every u16 bit remains explicit. Gaps stay
raw, and no248-entry catalog extent is inferred from nearby roots.

This source-contract child is closed. Model, managed/runtime, CLI and declared
ordinary validation are recorded below. This source-only phase left EUR e66-d65
and USA e8-d7 unchanged. No build, guest test, fixture,
navigation, private payload edit or performance/storage measurement occurs in
this source phase. New Linux/USA/nativeWindows/new32:9 validation remains
pending. Private evidence:`target/rom-data-unit-obj-property-words/`.


## Typed actor property words and original-reader validation

The [lossless model](../crates/gba-core/src/rom_data/unit_obj_property_words.rs)
retains all398 mode/kind/logical-ID/source witnesses and182 unsigned word records.
Actual metadata52 andmetadata14 views determine producer coherence. Each word keeps
its exact sprite/source identity, gaps remain raw and the four source ranges
reconstruct all364 B. Parsing rejects unknown fields, bad enums, duplicate/order/
identity/source/dependency mismatches. Word values retain every u16bit; the
observed16/24values do not become a format limit.

One affected Windows frontend build passes without warnings. The first exact
[Wine source oracle](../crates/recomp/src/rom_data/unit_obj_property_words_model_tests.rs)
passes20 guards, all independent producer/word/source/hash comparisons and all182
original getter calls/364 read bytes. Three raw fullword-input calls verify the
getter's LSL1behavior: bit31is dropped and higher index bits are not truncated
to a u16sprite ID.

Four original actor-to-new-task prefixes pass the exact word through r8/r3/r7
into the allocation argument, including two fresh synthetic high-bit values.
Two existing-task prefixes preserve their stored task+16word. Four isolated
original22DF4setter calls retain the entire u16value in the destination. Whole
EWRAM and IWRAM outside declared scratch/destinations, VRAM, OAM and palette
guards pass. These are partial constructor prefixes and isolated setters;
there is no full allocator/constructor/native/fullstate-clock/ordinary claim.

All82 build/83 Wine active hash-modification-time guards and11 compiled input
preimages remain exact. Frozen test executable is
`63f029a71393f1cbd2789eacdb14a5303f5c40b990b361151a45d8d85b4001b8`.
No previous metadata/animation acceptance is replayed. This model check left
EUR e66-d65/USA e8-d7 and the production executable unchanged. Managed/runtime,
actualCLI and declared ordinary validation follow below; new Linux/USA/
nativeWindows/new32:9 checks remain pending. No fixture,
navigation, private payload edit or performance/storage measurement occurs.
Evidence:`target/rom-data-unit-obj-property-words-model/`.


## Managed actor property words and typed runtime reads

EUR e67-d66 adds `graphics.unit-obj-property-words` /
`unit-obj-property-words.json`. The dataset has63 files/62 resources and actual
metadata52/metadata14 producer dependencies. All61 previous decoded files and
resource records remain identical; e66 is retained and USA stays e8-d7.

The immutable owner serves exactly the four source ranges/364 B from182 typed
u16 records. It derives each returned byte from its word, retains398 producer
witnesses and uses three64-bit masks indexed by record. The original getter,
allocation, task reuse, scheduler and bus behavior remain guest work. Source
page394 only enables lookup: previous directory bytes, omitted112/117 words and
the two FFFF reader fields totaling6 B retain their old owner or mutable raw ROM.
No live sprite cap, word-value cap, pointer correction or raw overlay is added.

One affected Windows core/frontend build passes without warnings. The first
two exact Wine filters pass17 attach guards, four full-set/dependency guards,
publication failure/create-reuse-repair-move, retained older files, transactional
failed-attach state/owner isolation and load/Undo/backup/restart with the attached
directory unavailable. All364 typed bytes and182 usage-mask records pass; four
old alternate-directory bytes retain that owner and the6 B FFFF reads remain raw.

Sixteen original/interpreter/compiled paths preserve complete states and clocks
with all364 raw source bytes altered. They cover the getter, two partial actor
prefixes, fullword inputs, omitted words, dynamic RAM and compiled typed reads
(21aggregate property bytes). All four range boundaries pass byte/halfword/word
reads, three ROM mirrors and both real-BIOS bus modes. Mixed API windows retain
2 new/2 old or2 new/2 edited-raw bytes. CpuSet transfers4 new/2 old bytes, FastSet28 new/
4 old, and DMA4 new/2 old, preserving complete states/clocks. These checks do not
claim a full allocator/actor ABI or ordinary gameplay reachability.

Dataset SHA-256 is
`dfd7f3e3e4cbf7d3cc9f7b5c3b0d74bb95e0179de01c8936878329b364000d57`,
manifest file `5203bc861fe0c24047aa42bab40cac0d91170e5828fd9facd48e2e290b955442`.
The model file remains `be429aaf9073f5dc811a0272d8d76da35badbc8d6b40ff08f727c2f276ca7bb7`.
Frozen frontend is
`130752e50e10aaa608e0a5fb03517b4a0a6e2f2990e5c3f98759c33e8404f04d`;
core compile-only `d2848fadf413a13141f18030dad49f55c5158a0467959ec1506673e79914c097`.
All84 build/86 Wine active hash-modification-time guards and20 compiled inputs
remain exact. The closed source/model oracle and earlier family acceptances
are reused without replay.

Actual production CLI and the declared ordinary scene are closed below. Raw6 B
migration, unknown/changed-actor/globalregistry conditions and new Linux/USA/
nativeWindows/new32:9 validation remain pending. No gameplay fixture, navigation, private
payload edit or performance/storage measurement occurs. Evidence:
`target/rom-data-unit-obj-property-words-runtime/`.


## Actor property words in the actual production CLI

One new Windows production build passes without warnings and freezes
`2ce56e03d4ad675bbb41315a29e61bbc62f03a20ee825b4531f67a919a80e4ad`.
The canonical executable retains its exact earlier hash and modification time;
only the main source modification time invalidates Cargo's output assumption,
with no content change.

Actual Wine CLI preparation from an unrelated working directory creates63
generation files/65 managed files in EUR e67-d66. All63 match the accepted managed
dataset, including the two actual metadata52/metadata14dependencies. Preparation
then reuses the same generation without changing any hash or modification time.
The accepted dataset remains`dfd7f3e3..`, generation`generation-gpXTBA`.

One frame from the authentic immutable EURF09 checkpoint loads the existing
native cache and attaches the new resource. Its bus/source/word counters are
all zero: this is an attachment/compatibility smoke check. Declared ordinary
positive use and scene equivalence are verified below. No earlier source/model/runtime
or accepted scene is replayed, and no gameplay fixture is created. All154 active
CLI hash-modification-time guards and20 compiled runtime inputs remain exact.

Evidence:`target/rom-data-unit-obj-property-words-cli/`. Linux/USA/nativeWindows/
new32:9, raw6 B migration and the remaining unknown/changed-actor/globalregistry
conditions stay pending. No performance/storage measurement or private payload
edit occurs; USA stays e8-d7.


## Ordinary actor propertyword use and scene equivalence

The new propertyword criterion reuses the authentic EURF09 snapshot, its existing
Wait/movement recording and the old native cache. The earlier normal-battle
scene remains closed; these inputs now exercise the newly migrated property
owner in e67. No gameplay fixture, navigation or private payload edit is needed.

One actual production CLI run over3530 frames reads the new owner10 times,
20 aggregate source bytes across two word records. The actual CLI generation is
`generation-gpXTBA`, dataset`dfd7f3e3..`. A single optional positive-property
guard/report is added to the shared scene validator; existing guards and default
behavior are unchanged. One affected Windows frontend test build passes without
warnings, frozen`a3e255e669b370852ab745cdb9678e8463cdff284db4ee6da37f505c18b9cb16`.

The first exact Wine fullpair passes every one of the3530 frames: complete
serialized state and guest clock, central/wide framebuffer, OAM, native/fallback
dispatch counts and mixed/PSG/FIFO/HLEaudio all match the original path. All five
audio streams have nonzero samples. The decoded arm observes exactly the same
10 reads/20 aggregate bytes/two words as the production CLI. All155 active input-file
hash-modification-time guards and21 compiled input preimages remain exact.

This closes ordinary positive use and equivalence for the declared scene. The
other180 words retain targeted source-reader coverage; this is not all-word
ordinary coverage, a full allocator/actor ABI or a new32:9proof. Source/model/
runtime and earlier-family acceptance are reused without replay. The cost test
is separate and was not selected; the scene worker performs no timing/RSS cost
capture. Linux/USA/nativeWindows, raw6 B migration and unknown/changed-actor/global
registry conditions remain pending. Evidence:
`target/rom-data-unit-obj-property-words-ordinary/`.


## Additional property getter callers and the UI byte-input window

The retained direct-call census contains five calls to `080221C4`. The new
source audit authenticates the four paths beyond the closed actor constructor
path, with 680 halfword, 25 BL and 21 literal/control-flow fingerprints. It
reuses that census instead of rebuilding it. No raw occurrence of the getter's
ARM or Thumb address is found; this does not prove a complete computed indirect
call graph.

At `0A97A2`, `132B90` calls `233A8`, which obtains the normal `CF144` sprite;
the output is stored and loaded as a halfword. At `0AA4B2`, `9B734` updates the
actor using the already authenticated normal/alternate selection, and the
caller loads actor+34 as a halfword. Both paths read the existing allocation
through `22DFC` and supply the new property to `22DF4`. Thus these callers
replace a task's property while retaining its allocation. The earlier
`9ACF8` existing-task path instead retains its own property. Known concrete
producer assignments alias the existing 182 words. Sentinel, unknown, changed
actor and global reachability conditions remain separate.

The other two calls are in `02AB98` state1. Both load context+1085 with `LDRB`.
`02AD5E` requires context+1084 tag2; `02ADEE` requires tag1 and an animation byte
other than 0, 12 or 16. They compare the unsigned property with 16 to select
`083950A4` or `083950B2` for `01F6C`. This is a descriptor selection, separate
from the actor allocation argument.

The builder `02AAA0` stores the low byte of its second stack argument in that
context field. Three direct builder callers obtain the normal `233A8` result
and explicitly truncate it. The fourth uses `D0568`: a byte-indexed lookup at
`08399750`, followed by `CBEC8` property4 and low-byte truncation. That producer
lookup table and the two selected descriptors have no new source extent or
export in this audit. Their further semantic domains remain separate.

The two final `LDRB` operations independently bound their arguments to 0..255.
The audit therefore selects the exact 256 halfword queries before target
inspection. This covers the complete byte-input address window; it establishes
neither a 256-entry sprite catalog nor ordinary gameplay reachability for every
input. The general getter still accepts a full word without a new live cap.
For example, byte truncation of FFFF selects input255, whereas the separate
untruncated FFFF reader remains at `083B4C12`.

All 62 current resource files and source hashes authenticate before the queries.
There are 184 shared words: 182 from `graphics.unit-obj-property-words` and two
from the four `graphics.color-mode-palettes` slice-offset bytes at `394E04`.
Both typed views reconstruct their aliases exactly. The remaining 72 words
need only four new ranges: `394CF4/2`, `394CFE/2`, `394D0C/128`, `394E08/12`.
Their 144 source bytes have SHA-256
`9d1239cc29ec40185c1605aed84b4cf74cedbc21cc217c001efb8348407253f9`.
The words retain arbitrary u16 patterns; a 16/24-only interpretation would lose
information. Shared bytes must keep their existing owners.

This source contract is closed. The lossless model, focused Wine oracle and managed/runtime integration are
recorded below, including actual CLI and declared ordinary scene validation.
This source phase left EUR e67-d66 and USA e8-d7 unchanged. The known FFFF raw six bytes also remain
unchanged. This source-only phase performs no build, guest test,
fixture/navigation run, private payload edit or performance/storage measurement. Linux, USA, native Windows and new32:9 checks
remain pending. Evidence:
`target/rom-data-unit-obj-property-getter-callers/`.


## Typed UI byte property words and original caller validation

The [public model](../crates/gba-core/src/rom_data/unit_obj_byte_property_words.rs)
stores only the 72-word complement of the authenticated byte-input window.
Each record retains its input byte, source offset and complete u16 word. Strict
JSON and validation reject unknown fields, missing fields, out-of-width values,
wrong identities, count, order, source addresses and overlaps. The four ranges
reconstruct all 144 new bytes. Structurally valid high words stay representable;
source authentication rejects coherent edits to the base data.

Shared validation requires the existing actor-property and Color-Mode palette
models. Together the three owners cover exactly the 256 byte-input queries
without overlap. The 184 shared word values are read from those dependencies,
without duplicate stored copies. This is a byte-input address view, not an
extension of the general getter's accepted ID range. The factory authenticates
the exact EUR ROM, original getter/builder/UI code and source hash.

One affected Windows frontend test build passes without warnings; the frozen
executable is `627cd7f49daa71e593fa3fc472e750f4f51a0f97df1410fa728c6af7d1b83f5b`.
One new exact [Wine filter](../crates/recomp/src/rom_data/unit_obj_byte_property_words_model_tests.rs)
passes on its first execution:

- All independent source fields, ranges and hashes, JSON roundtrip and 14
  shape/source/shared-dependency guards. Shared value changes are resolved from
  the dependency itself, demonstrating that the model has no duplicate copy.
- Both original UI caller prefixes for every byte input: 512 prefixes read all
  512 bytes of the window, including all 144 new and 368 shared bytes. The
  selected descriptor matches the full unsigned comparison with 16.
- Eight skip prefixes make no property read. Four synthetic u16 comparison
  cases distinguish 16 from a high-bit word with the same low byte.
- Four original builder writer prefixes preserve low-byte truncation. Six
  prefixes of the two additional existing-task callers replace the property
  while preserving the existing allocation word.
- Entire EWRAM/IWRAM checks outside declared stack/context/task destinations,
  with VRAM, OAM and palette guards.

All 109 build and 110 Wine input hash/mtime guards, plus 13 compiled input
preimages, remain exact. The accepted model JSON has SHA-256
`ac6a296a97a3d27d77379086db8aecd61fc104d6f2dde6fda31a0e8bd53bf675`.
These are partial original caller prefixes on fresh synthetic Machines, not a
full UI/allocator/actor ABI, native clock or ordinary scene proof. Existing
source/model/runtime/ordinary acceptances are reused without replay. There was
no failed build or test retry; a private runner syntax preflight was corrected
before the first Wine launch.

The model/oracle child is closed. Managed publication, typed runtime ownership
and actual CLI validation are recorded below. Equivalence for the declared
ordinary scene is also recorded below; other ordinary coverage stays separate.
This model phase left EUR e67-d66 and USA e8-d7 unchanged. Linux, USA, native Windows
and new32:9 validation remain pending; no performance/storage measurement,
fixture/navigation run or private gameplay payload edit occurs. Evidence:
`target/rom-data-unit-obj-byte-property-words-model/`.


## Managed UI byte property words and typed runtime reads

EUR e68-d67 publishes `graphics.unit-obj-byte-property-words` in
`unit-obj-byte-property-words.json`. The generation contains 64 files and
63 resources, retaining all 62 previous resource records and 63 e67 files.
Actual dependencies are `graphics.unit-obj-property-words` and
`graphics.color-mode-palettes`. Their 184 shared words keep their existing
owners; the new file owns only the four complementary ranges, 72 words/144 B.
USA remains e8-d7.

The [immutable runtime owner](../crates/gba-core/src/rom_data/runtime/unit_obj_byte_property_words.rs)
serves bytes from typed u16 fields. Its usage counters track bus reads, owned
source bytes and unique word records; two u64 masks index the 72 record ordinals,
not the sparse byte-input IDs. Page394 already belongs to the typed bus path.
The original getters, comparisons, task setters, live inputs and clocks remain
guest work. Reads crossing the new ranges combine with prior typed owners or
raw ROM, and source addresses outside the four ranges retain their prior path.
The width-derived byte window imposes no cap on the full-word getter. The
separate known FFFF six-byte source classification remains unchanged.

One affected Windows core/frontend test build passes without warnings. The core
executable is compile-only; two new exact Wine filters pass on first execution
in the [runtime tests](../crates/recomp/src/rom_data/unit_obj_byte_property_words_runtime_tests.rs):

- Managed create/reuse/repair/move, interrupted publication, preservation of all
  previous files/records and e67 generation, 17 transactional attach guards and
  four full-set dependency guards. Failed attaches retain both the existing
  owner and complete Machine state.
- Load/Undo, backup recovery and restart retain the immutable owner after the
  source directory becomes unavailable. Reading every altered raw source byte
  still returns all 144 file-derived bytes and reaches all 72 mask records.
  Shared actor-property and palette bytes keep their own counters.
- Original, decoded interpreter and compiled paths produce equal complete
  serialized state and guest clock for new getters, two UI caller prefixes,
  mixed reads, full-word inputs and dynamic RAM. All 144 raw source bytes are
  altered in the decoded arms, making accidental raw fallback observable.
- Both edges of all four ranges pass byte/halfword/word reads, all three ROM
  mirrors and real-BIOS bus mode. Mixed API reads count 2 new + 2 old property,
  2 new + 2 palette and 2 new + 2 edited raw bytes. CpuSet counts 2 new + 4 old
  property; FastSet 28 new + 4 old property; DMA 4 new + 2 palette bytes. The
  SWI/DMA comparisons also check complete state and clocks.

The native filter covers 22 paths and
31 compiled source bytes. All 111 build and
113 Wine input hash/mtime guards, with 23 compiled input preimages,
remain exact. The frozen frontend is `d5ad2a0987d6b01095cdfe2d7905fd874c9309141737c45198ceb25185fad92e`.
Manifest SHA-256 is `481120aa213bed9d6a1a2097423ce106ff5508b4cc362f9f59b9b34f6b7a6f24`;
the dataset identity is `8df5077b9adb0032bdccd72c9457247b80346fbf3ca101c551a8f432b1b49320`.

Source/model and previous-family acceptances remain closed without replay.
These checks establish typed consumption and partial caller equivalence. Actual
production CLI and declared ordinary scene validation are recorded below;
full UI/allocator/actor ABI and broader ordinary coverage remain unproved. Linux, USA, native Windows and new32:9 remain pending. No
performance/storage measurement, fixture/navigation run, private gameplay
payload edit, Android change, packaging, commit or push occurs. Evidence:
`target/rom-data-unit-obj-byte-property-words-runtime/`.


## UI byte property words in the actual production CLI

One changed Windows production build passes without warnings, frozen as
`0c0f5082887fed66bd514d2084f8305b7dd60c50a9fa41ac04c02dd1a8d3a7a7`.
The canonical executable is restored to its exact original hash and modification
time. `main.rs` content stays unchanged; its modification time alone invalidates
Cargo's cache after that restoration.

The first actual Wine CLI prepare/reuse calls pass from an unrelated working
directory. The CLI publishes 64 generation files/66 managed files and 63 resource
records with the two actual dependencies. Every generation file equals the
accepted runtime dataset. Reuse changes no managed file hash or modification
time. The dataset is e68-d67, identity `8df5077b..`, generation `generation-HlcMpw`.
All 182 active input-file hash/mtime guards and 23 compiled source inputs remain
exact, including the original EUR F09 checkpoint, input and native cache.

One frame from that authentic F09 checkpoint loads the existing native cache,
attaches the new resource and observes 1 bus read/2 aggregate source bytes/1 word.
This is positive use within an attachment smoke check. It does not establish
complete ordinary scene equivalence or use of all 72 words; the separate declared
scene comparison is recorded below. Source/model/runtime and prior scene acceptances remain closed
without replay. No new fixture/navigation, private payload edit or performance/
storage measurement occurs. Linux, USA, native Windows and new32:9 checks remain
pending. Evidence: `target/rom-data-unit-obj-byte-property-words-cli/`.


## Ordinary UI byte property use and scene equivalence

The new ordinary criterion reuses authentic EUR F09, its existing input recording
and native cache for 3530 frames spanning Wait and monster movement. Earlier
normal-battle and e67 property scene children remain closed. These same inputs
now address the newly migrated 144-byte owner, rather than repeat an accepted
criterion for context. Actual production CLI first-frame use was already positive,
so a duplicate 3530-frame CLI locator was unnecessary.

Only a five-line optional positive-resource guard/report is added to the generic
scene validator, under `FFTA_STATE_TEST_REQUIRE_UNIT_OBJ_BYTE_PROPERTY_WORDS`.
Existing guards/defaults and production code remain unchanged. The first changed
Windows frontend test build passes warning-free, frozen
`d320ef331d6b87a8125159170d8493f3417523db3e7a02031cec2d4b02470656`.
The single new exact Wine fullpair passes all 3530 frames using e68-d67
`generation-HlcMpw`, dataset `8df5077b..`.

Every frame has equal complete serialized Machine state and guest clock,
central/wide buffers, OAM, native/fallback dispatch counts and mixed/PSG/FIFO/HLE
audio. All five audio streams have actual nonzero sample counts. The decoded arm
observes 476 bus reads/952 aggregate source bytes/
4 distinct words from the new owner. The other 68 words retain
targeted reader coverage; this is not all-word ordinary coverage. All
183 active scene input hash/mtime guards and 24 compiled input
preimages remain exact.

The declared ordinary positive-use/equivalence child is closed. Full UI/
allocator/actor ABI, new32:9 and broader ordinary reachability remain separate.
Linux, USA and native Windows checks remain pending. Source/model/runtime/CLI
and old scene acceptances are reused without replay. The selected scene function
has no timing/RSS cost calls; the cost test was not selected. No fixture/
navigation, private gameplay payload edit or performance/storage measurement
occurs. Evidence: `target/rom-data-unit-obj-byte-property-words-ordinary/`.


The UI property's selected `3950A4`/`3950B2` lists now have a separate
[counted OBJ source contract](rom_data_obj.md#property-selected-ui-list-source-extension).
A4 contributes one unowned 14-byte/two-object list; B2 is an exact alias of its
existing typed view. Three additional conditional references are authenticated.
The coupled e69-d68 model/publication/runtime extension now passes two reduced
Wine filters, including typed guest/host draws and mixed boundaries.
[Runtime evidence](rom_data_obj.md#managed-ui-property-list-extension-and-typed-consumption).
Actual CLI create/reuse/old-cache attachment and one Dispatch1840 Wine pair
now pass, including every full state/clock/image/OAM/dispatch/audio and positive
A4 guest/host gate. [Ordinary scope](rom_data_obj.md#positive-dispatch-use-and-scene-equivalence).
Property-word acceptances stay closed.


## Managed FFFF reader fields and typed bus consumption

EUR e70-d69 publishes `graphics.unit-obj-ffff-reader-fields` in
`unit-obj-ffff-reader-fields.json`, format `unit-obj-ffff-reader-fields-v1-json`.
There are 65 generation files/64 resources. All 63 previous resource records and
decoded files remain byte-identical, and the retained e69 generation is intact.
Actual dependencies are `gameplay.linked-metadata52` and `engine.script-archive`.
The canonical model remains unchanged; USA stays e8-d7.

The [immutable owner](../crates/gba-core/src/rom_data/runtime/unit_obj_ffff_reader_fields.rs)
serves exactly the property halfword and directory word from typed numeric
fields, six source bytes across two ranges. Pages 3B4/3D4 enter the shared typed
bus path. Reads compose with prior owners and raw neighboring ROM bytes, with
separate counters for each field and a two-bit unique-field mask. Full encoded
pointer bits survive. The original helper still adds its selector offset, and
following the resulting unmapped 0x14 address still uses live `bios_open` plus
the CPU's aligned LDR/rotate 16 behavior. No asset root, sequence/header, null
normalization, index cap, guest-control replacement or raw-ROM shadow is added.

One affected Windows core/frontend test build passes warning-free. The core is
compile-only. Two new exact Wine filters pass on their first execution in the
[runtime tests](../crates/recomp/src/rom_data/unit_obj_ffff_reader_fields_runtime_tests.rs):

- Interrupted publication/create/reuse/repair/move, all previous files/records
  and retained generation,20 transactional attach rejections and four full-set
  dependency rejections. Coherently changed JSON/source hashes still fail
  canonical authentication. Every failure preserves the owner and full state.
- Load/Undo, backup restore and restart keep the same immutable owner after its
  source directory becomes unavailable. All six altered raw bytes still read
  correctly from the file, reaching both field-mask bits. An old property read
  retains its previous owner and does not charge the new counters.
- Original, decoded interpreter and compiled paths agree on complete serialized
  state and guest clock for the getter, two directory selectors, a complete
  zero-selected-word early return, three live-BIOS selected-word prefixes,
  direct/mixed reads and live EWRAM/IWRAM. Only the new six raw bytes are altered
  in decoded arms; nonzero selected-word paths stop before following a bogus
  sprite header or allocator.
- Both source edges, widths 1/2/4, three ROM mirrors and real-BIOS bus mode pass.
  Three mixed API windows preserve edited raw neighbors and each charge two
  new bytes. CpuSet charges 2 new + 6 raw, FastSet 4 new + 28 raw, DMA 4 new + 4 raw. SWI/DMA
  comparisons also check complete state and guest clock.

The native filter covers 14 paths and
35 compiled source bytes. All 158 build/160 Wine hash/mtime guards
and 37 compiled input preimages remain exact. The frozen frontend is
`70ad043e701b8372d66f3f133ba5037ad228fbd58a320bca66f89a4a28573653`.
Manifest SHA-256 is `9ba60adf7e1cb35f444c534b9542c70a6ea744633acb1b98386ccdddc381e311`;
dataset identity is `19a996a5a4577baa6baeb0ab740a1f70dfa614fcfa1fe8e1bb2bf202b0812e6b`.

Source/model and earlier families' acceptances remain closed without replay.
This closes managed publication/typed consumption and declared partial reader
paths. Actual production CLI is recorded below; ordinary reachability remains
pending. No valid FFFF sprite asset or full allocator/actor ABI is claimed. Linux, USA, native
Windows and new32:9 remain to be checked. No fixture/navigation, private game
payload edit, performance/storage measurement, Android/package/commit/push work
occurs. Evidence: `target/rom-data-unit-obj-ffff-reader-fields-runtime/`.


## Actual production CLI for FFFF numeric fields

One changed Windows production build passes warning-free. Its frozen executable
is `e270d556193d5071c8b55bf657db2faf330caa7a9de184711bd26a506cb6b082`. The canonical executable's original content and
mtime are restored exactly; main content is unchanged, with mtime-only Cargo
invalidation after restoring the older binary. No test executable substitutes
for the production CLI.

The first actual Wine prepare/reuse/old-cache-one-frame calls pass from an
unrelated working directory and isolated resource root. They create65 generation
files/67 managed files/64 resources with the actual metadata52/script-archive
dependencies. Every generation file matches the accepted e70-d69 runtime dataset,
including the unchanged canonical FFFF model. Reuse preserves every file hash
and mtime. The authentic read-only F09 checkpoint loads with the previous native
cache and attaches the new dataset; this one-frame check establishes production
attachment only.

Generation `generation-7IX8Oc`, dataset
`19a996a5a4577baa6baeb0ab740a1f70dfa614fcfa1fe8e1bb2bf202b0812e6b`,
manifest `9ba60adf7e1cb35f444c534b9542c70a6ea744633acb1b98386ccdddc381e311`.
Observed new-owner counters: `bus_reads=0 source_bytes=0 property_bytes=0 directory_bytes=0 fields_used=0`.
All 228 active input hash/mtime guards and 37 compiled input preimages
remain exact. The ROM, checkpoint, recording, native cache, TinyCC, canonical
binary and earlier accepted evidence stay unchanged.

Source/model/runtime and prior families remain closed without replay. Ordinary
positive reachability and scene equivalence of the two numeric fields remain
pending. Linux, USA, native Windows and new32:9 remain to be verified. No
performance/storage measurement, fixture/navigation, private gameplay edit,
Android/package/assistant commit/push occurs. Evidence:
`target/rom-data-unit-obj-ffff-reader-fields-cli/`.


## Existing checkpoint locator for FFFF numeric readers

A new read-only locator examines the 81 already authenticated EUR snapshots with
a predicate independent of proper sprite-sequence targets: aligned potential
actor context+34 equalFFFF, a nonnull EWRAM unit with kind0/1, and the currentjob/
alternatejob conditions of the accepted 980 producer records. Both possible modes,
override states, dormant/null/outside body pointers remain eligible. This is an
overinclusive lead search; it infers neither registry identity nor retention of
the same original assignment. The earlier 126 proper-sequence locator and the
closed source/model/runtime/CLI/scene proofs are not replayed.

There are 159 potential contexts across 61 snapshots. All have kind 0/current job 0/
alternate job 0/override 20 clear. Of their body pointers,157 are null and two hold
`01480168`, outside EWRAM. No candidate has an original body task available in
EWRAM. These observations do not prove that FFFF is unreachable during gameplay,
that the raw candidates are all actors, or that a future command could not create
one. They provide no positive ordinary reader scene to validate. The locator is
closed; positive ordinary use and full scene equivalence remain open.

Each input's hash/mtime and slot/header/payload/ROM binding pass before and after
inspection. The model, closed producer contract, ROM bodylink and CLI dataset
are authenticated. No game execution, new test/build, fixture, navigation or
payload edit occurs. Linux/USA/native Windows/new32:9 remain pending; no
performance/storage measurements. Evidence:
`target/rom-data-unit-obj-ffff-reader-fields-ordinary/existing-context-leads.json`.

## Opcode 39 registry pose inventory

The E162 manifest inventory `e164-sprite0-index-inventory-nb3r6_uc` examines
the explicit window `371494..371884`, beginning at the existing sprite-0 index
root. It finds 416 bytes in declared source ranges and 592 bytes outside those
ranges. The window is a sampling choice, not an index-bank extent or guest
limit, and an absent manifest binding alone does not establish runtime use.
The first index word remains with initial-pose and the next with normal-battle;
their existing shared views must not acquire a second owner.

An independent source diagnosis identifies a candidate missing producer:
decimal opcode 39 dispatches through `08126b54` and `0812aa34` to task
`0812a8c4`, which can call `0809d9c4` for the body and extra parts. E162's
script archive contains 2,168 opcode-39 instructions and 71 distinct
high-registry selector/group pairs. One authenticated instruction at `B97ACB`
uses registry selector 128 and group 1. If that registry resolves a generic
unit on direct normal job 2, its current actor retains the job's sprite 0, and
the original branch and facing conditions hold, the extra-part queries select
four currently unbound null words at `3714b0`, `3714b4`, `3714bc` and
`3714c0`. This is a conditional source lead, not an ordinary scene witness.

The earlier registry-generic model selects opcode 49; the opcode-39 producer is
handled by the separate projection below. Other registry states, live actor
assignments, ordinary use, Linux and USA remain open. No game run or performance
measurement was performed for this inventory.

Wine disassembly `e164-script39-dis-wine-3e9ww7tc` authenticates the opcode
handler and task setup; `e164-script39-join-dis-wine-0tx1tr41` covers its
unit-to-actor join. The positive conditional projection additionally requires
a valid manager, a matching nonnull actor context, a direct job with a concrete
sprite for the selected mode, an unchanged current assignment, no override and
a covered facing. An installed registry slot containing null does not invoke
the absent-registry fallback. The original fallback's zero-index path reads a
guest address; this inventory does not replace it with an assumed null return.

Static audit `e164-script39-source-graph-ofuwzj8a` derives 13,230 physical
index cells from all 71 high-registry pairs and direct generic jobs in the two
documented modes. Of these, 6,270 already have a declared E162 source owner;
6,960 do not, including 578 nonnull pointers. The latter lead to 168 already
owned sequences and 410 new sequence candidates; their OBJ lists are already
owned, and 161 pixel blocks are outside declared source ranges. The proposed
new source plan `e164-script39-source-plan-c5fo5wt5` contains 2,301 disjoint
ranges and preserves prior owners. A shared index-root view for sprite 42 is
backed by the normal-battle owner, not the initial-pose owner.

The [typed source model](../crates/gba-core/src/rom_data/script39_registry_poses.rs)
now derives those pairs from the authenticated archive and direct job fields,
subtracts prior source ownership, and represents the new index targets,
sequences and decoded pixel tiles. Wine `e164-script39-model-wine-z2eftm1l`
passes source reconstruction, JSON round-trip, source guards and a controlled
original task join in which a nonmatching actor precedes the matching one.
The 91,712 new source bytes have SHA-256
`2a43dc1998fc1a9eaff8308120aae1d6bd0d309c1fd3d8aa7c4cab39e310cadb`.
EUR e163-d162 publishes the model as `graphics.script39-registry-poses` and
serves its source bytes from typed fields. Wine
`e165-script39-runtime-wine-ga87pps5` creates and reuses the dataset, preserves
all 105 prior resource files and records, and reads all 91,712 new bytes with
their ROM sources altered. Mixed-width boundary reads and the previous
normal-battle owner for the sprite-42 root pass. Six controlled original reset
cases each match raw and managed full states and guest clocks through both the
interpreter and generated instruction blocks; generated blocks may fall back
to interpretation. Production Wine CLI `e165-script39-cli-wine-vgo1cewu`
creates, reuses and verifies all 107 files against the tested generation. Its
11-frame world-map window reads no opcode-39 pose bytes, so it does not establish
ordinary use. Other producer domains, Linux, USA and native Windows remain open.
No performance measurement was made.

### Low-selector special-unit pose projection

The same opcode can resolve low selectors through the special-unit records and
then join the selected unit to a matching actor. A conditional E163 source
audit (`e165-script39-special-source-graph-qcclm5w6`) derives 285 distinct
selector/group pairs from 1,857 script instructions. Two instructions with
group 9 and selectors 20 and 22 take a different original branch and are
excluded from this model. A valid unit, manager,
matching actor context, unchanged assignment, supported facing and the
original branch conditions are required; this audit does not establish
ordinary reachability.

After subtracting existing owners, the source plan
`e165-script39-special-source-plan-stme4uml` identifies 964 index cells, 109
sequences, seven OBJ lists and 87 pixel blocks, totaling 34,026 source bytes in
418 disjoint ranges. The typed model authenticates the script and metadata
sources, reconstructs the original bytes and checks its producer witnesses.
Wine `e166-script39-special-model-wine-aysnyiei` passes the model checks and a
controlled original task join that skips a nonmatching actor before selecting
the matching one. EUR e164-d163 publishes the model as
`graphics.script39-special-poses` and serves its bytes through typed fields.
Wine `e167-script39-special-runtime-wine-jrp5fb0y` creates and reuses the
dataset, preserves all 106 prior resources, and reconstructs all 34,026 source
bytes with their ROM sources altered. Mixed-width boundary reads and the prior
high-registry owner pass. Three controlled original reset cases each match raw
and managed full states and guest clocks through both the interpreter and
generated instruction blocks; generated blocks may fall back to interpretation.
Production Wine CLI `e167-script39-special-cli-wine-72_aby76` creates, reuses
and verifies all 108 files against that generation. Its 11-frame world-map
window reads no new pose bytes.

The existing E169 production Wine home continuation later reads 48 managed
special-pose index bytes in 12 bus reads, and zero sequence, OBJ or pixel bytes
(`e181-text-reader-registry-cli-wine-mr5vn2od`). Raw and managed framebuffer and
OAM match for 1,800 frames, along with the final serialized state and image.
Read-only evidence audit `e169-special-geometry-existing-evidence-db6l43_0`
checks the retained input guards, logs and runtime counter implementation.
A subsequent E170 Wine pair (`geometry-special-ordinary-wine-lby31j3d`)
traces twelve typed index reads, each from a different null cell: `37c580`,
`37c584`, `37c790`, `37c794`, `37c8b0`, `37c8b4`, `37cf04`, `37cf08`,
`37cff4`, `37cff8`, `383c78` and `383c7c`. The managed machine's 3,856
special-pose index bytes and 48 geometry bytes are altered during execution;
full state, guest clock, central/wide video, OAM and five nonempty audio streams
match at each of 1,800 frames. No trace requests were dropped. Address reads do
not establish the producer identities or an uninterrupted opcode-39 animation.
The checkpoint's recorded lineage was not independently reconstructed end to
end. Other ordinary paths, Linux, USA and native Windows remain open; generated
dispatch may fall back to interpretation. No performance measurement was made.

A protected static join (`special-home-producer-join-pot_cegy`) compares those
12 observed cells against all 285 authenticated low-selector/group pairs,
metadata rows and the original index-address calculation. Within that modeled
opcode-39 projection, each cell has one conditional query; the six paired
combinations are selector/group 15/22, 16/4, 16/16, 17/6, 17/16 and 78/5,
all using the normal metadata sprite. Their respective sprites are 44, 46,
46, 48, 48 and 116. Each pair addresses parts 1 and 2; direction classes 0/3
apply to the first three and last pairs, and 1/2 to the other two. The six
pairs have respectively 1, 1, 1, 1, 7 and 1 matching script instructions.
This exhaustive join is restricted to the modeled opcode-39 projection: it
does not identify the actual live reader or establish that any corresponding
script instruction ran in the scene. Other callers and dynamic actor state
remain possible. Input guards passed; no guest execution occurred.

Wine locator `special-reader-attribution-wine-bxmz57hb` observes the first
selected native-dispatch read at relative frame 345, from `37cff4`. Replaying
that frame through the interpreter reads both `37cff4` and `37cff8` through the
typed bus with execution scope `080227a8` in Thumb mode; the full serialized
state, central framebuffer and OAM match the native continuation at the frame
boundary. There are no dropped trace events. The EUR ROM halfword at `080227a8`
is `6800` (`LDR r0, [r0]`), within the original `08022788` pose routine. The
trace's execution scope can include nested operations; this observation does
not independently prove an opcode-39 caller, identify the live unit, establish
an uninterrupted animation or attribute the same instruction to native code.
The static model's selector 17/group 16 is a conditional candidate for these
cells, not evidence that that script ran. Wine drained and input guards passed.

A bounded follow-up (`special-caller-observation-wine-b56w86ji`) observes the
same frame under the interpreter. The entries corresponding to the two loads
have link register `0809ae75`; the authenticated original instruction at
`0809ae70` calls `08022788` and returns at `0809ae74`. Its stack arguments
contain sprite 48, animation 65 and parts 1 and 2 respectively. This matches
the source-address calculation for `37cff4` and `37cff8` and the previously
identified conditional selector 17/group 16 candidate. State, central image
and OAM again match the native continuation; no trace events were dropped.
This establishes the direct caller and arguments in the interpreter replay,
not the earlier task, actual script selector, native instruction attribution,
or a complete animation. Wine drained and protected inputs passed.

A further bounded interpreter observation (`special-task-chain-wine-_uuybpg0`)
records the upstream calls in that frame: task entry `0812a8c4` calls
`0809d9c4` from `0812a93c`, which calls `0809ae1c` from `0809d9e6`, then
`0809ae70` calls the pose reader. The observed link registers and authenticated
original call instructions agree. The task supplies animation base 64,
compatible with group 16 under the task's 16-bit shift and truncation; this
alone does not identify the full task group or the opcode that created it.
The frame's serialized state, central image and OAM match the native
continuation, with no dropped trace events. The actual script selector and
instruction, complete animation, checkpoint ancestry and native instruction
attribution remain unproved. Wine drained; protected inputs passed.

Wine `special-task-fields-wine-v6ydjwg7` repeats the selected interpreter
frame and reads the task input fields at entry: state 0, selector 17, group 16
and flag 0. These observed values agree with the static candidate for the two
null cells and with the task's downstream animation base 64. The frame state,
central framebuffer and OAM match the native continuation; no trace requests
were dropped and protected inputs passed. This observes task fields at
execution; it does not identify the instruction or opcode that created the
task, prove native instruction attribution or establish a complete animation.

Wine `special-creator-candidate-wine-7hy1jqxu` observes the source-backed
candidate at `b95917` in the same relative frame 345. The original interpreter
reads its opcode and four operands through typed sources, enters opcode-39
handler `08126b54` with `r1 = 08b95917`, then enters `0812aa34` with selector
17, group 16 and flag 0. It reaches the allocator `0812569c` with callback
`0812a8c5`, then the previously observed task `0812a8c4` in the same frame.
The task entry registers match the earlier observation; complete frame state,
central image and OAM match native continuation, with zero dropped trace
requests. These observations establish execution of the candidate and a matching
task in the same frame. A subsequent Wine replay (`special-task-identity-wine-s4quofvj`) observes the
task callback before the allocator returns; both its `r0` and the returned
`r0` equal `020163cc`. Protected join `special-task-identity-join-1zjiaoiz`
authenticates the original call chain: `0812569c` calls `080059b8`, whose
`08005a68` loads the task callback, passes the task pointer and calls the
`08145c14` `BX r3` trampoline. The task entry link register points back to
`08005a70`, immediately after that call. Together these observations connect
opcode `b95917` to the task that reads the two null cells in this interpreter
frame. The full animation, native instruction attribution, other paths and
complete checkpoint ancestry remain open. Wine drained and protected inputs
passed.

For the same sprite 48 and animation 65, body part 0 uses the existing
normal-battle owner: index `37cff0` points to the one-frame sequence `a9c660`,
whose frame references OBJ list `a50046` and pixel block `974240`. Wine
`special-body-ordinary-wine-lwnzoodb` compares the recorded 1,800-frame home
continuation with those four source spans altered in the managed machine.
Full state, guest clock, central/wide video, OAM and five nonempty audio
streams match each frame. The trace records respectively 2, 11, 25,941 and 64
typed requests overlapping the index, sequence, OBJ and pixel spans, with no
raw, unclassified or dropped requests in those spans. These address overlaps
establish source use in this scene, not attribution of every request to the
observed task or completion of an animation lifecycle. Generated dispatch may
fall back to interpretation; other scenes and platforms remain open. Protected
inputs passed and Wine drained; no performance measurement was made.

For the excluded instructions, original task disassembly selects action 13
through `0809ba84`: under the same unchanged-assignment and actor conditions it
uses body animation base 48 and equipment sprite 185, base 4. Static E164 audit
`e167-script39-action13-index-audit-wnmiows2` finds all ten resulting physical
index cells already owned by the normal-battle, alternate-battle and equipment
resources. Follow-up `e167-script39-action13-target-audit-4p7yr_3v` finds all
five referenced sequences, four OBJ lists and sixteen pixel blocks fully covered
by existing source ranges. Wine `e168-script39-action13-wine-uto86fc6` runs the
original task prefix with both authenticated operands and a controlled adjacent
group: the first two reach the action-13 callee with the expected actor and
arguments, while the control reaches the default callee. Raw and managed full
states and guest clocks match at callee entry in all three cases. Wine
`e169-action13-callee-wine-_mvdi9t3` continues both action-13 cases through
the original callee and back to the task. It explicitly seeds identical
reusable body, auxiliary and equipment objects in both machines after the task
has cleared the equipment slots. With selected index ROM bytes altered, the
managed path reads four property bytes, sixteen normal-battle index bytes and
24 equipment index bytes; full states and guest clocks match. This controlled
continuation does not prove an uninterrupted allocator path, alternate-sprite
behavior, animation or pixel upload, action-13 ordinary reachability or actor
overrides.

## E635 European physical unit OBJ bank

The original selector at `08022174` loads the directory at `394834`.
The independent property reader at `080221c4` starts the next table at
`394c14`. The 248 directory entries select 245 distinct index arrays
in `371494..394834`. IDs 112 and 113, 117 and 118, and 186 and 187
share their respective arrays. Each 24-byte group contains three part
slots for each of the two physical facings. The original reset at
`08022e20` applies the part offset, tests for null and reads the
counted sequence header.

All 36,072 slots resolve to 29,777 nulls and 6,295 sequence pointers.
The pointers reach 4,934 counted sequences and 27,818 20-byte frames
in `a512a0..ae6dac`. The 37,036 inter-sequence alignment bytes are
zero and outside the counted records. Operation 1 uses relative
object and pixel offsets through the original readers at `08022254`
and `080221d4`. All 19,491 operation 1 frames resolve to 164
counted lists filling `a50020..a5129c` and 5,262 distinct pixel
blocks filling `898a40..a50020`. The original shape and size
branches determine the length of each block. Each repeated pixel
address has the same length.

Wine source audit `5us1ggln` checks 544 original halfwords and
four already managed reader literals. The verified e369 manifest
covers 2,371,724 of the 2,525,756 source bytes. The 4,751 remaining
spans contain 16 directory bytes, 46,384 index bytes, 62,468 sequence
bytes, 44 OBJ-list bytes and 45,120 pixel bytes, for a total of 154,032
bytes. The pixel spans fully include the three large residual gaps
at `a33a40`, `a2ec60` and `a0f780`. All 15 input guards pass
and Wine drains. Result SHA-256
`4f1a28f6803033b0b8d55f45be8c4922d098325bdfcb78403bb3892ffea78794`.

The recovery checklist tracks publication, file-backed readers,
ordinary action producers, translation and deferred platforms.
[Recovery checklist](development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

## E636 Complete European unit OBJ bank at runtime

Dataset `e370-d369` publishes the 154,032 E635 bytes in
`physical-unit-obj-bank.bin`, resource `graphics.physical-unit-obj-bank`.
The file concatenates the 4,751 spans in manifest order. The manifest
identifies the original offsets, source roles and hashes. Eleven earlier
OBJ resources supply their established directory, index, sequence,
list and tile spans. The original reader literals come from
`engine.thumb-pc-literals`. Null cells, directory aliases, original
addresses and zero alignment retain their original behavior.

Wine `vwre68z0` alters the raw backing of the complete graph and four
reader literals. The original reset executes all 11,596 newly served
slots, including 10,717 null cells and paths to all 817 affected
sequences. Six controlled calls check both IDs of each directory alias
with the other facing values. The original frame reader exercises
operations 2, 3, 6 and 8. The original scheduler and DMA queue transfer
all 138 newly served pixel blocks, covering 45,120 new pixel bytes.
Output, destination guards, complete guest state and clock match. The
original calls consume 96,671 bytes from the new file. Every new byte
and 864 mixed and mirrored boundary reads match the original.

The initial Windows test build `6ho1_c3v` compiled the CLI and found a
missing budget argument in the packet test fixture. Retry `u6imbkqm`
reuses the CLI and passes with the corrected fixture. Wine validates
`e369-d368` attachment, rejection of two invalid candidates, and CLI
creation, verification and unchanged reuse. All 170 earlier resources
are byte-identical. All 17 Wine input guards pass and the server drains.
Stage `1gbe3unw` retains 172 verified files. Result SHA-256
`e5839b6454a97a576ea3b973ffac11370f1ef53546370891ba830757757dbe21`.
Manifest SHA-256
`6f30f9ac1c0e4292fe9a86e212ea381108c03d90feacdcf663c88b0c9ac3b0e4`.

Ordinary action producers, translated execution, Linux, USA and native
Windows remain open in the recovery checklist.
[Recovery checklist](development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

## Steps of an animation

Read in the code on 2026-12-14 for the [editable animations](asset_pack.md#change-an-animation), and
checked on all 4,934 animations of the directory at `394834`.

**Directory.** `08022174` takes an action number times four plus a direction. Each action has six
pointers: parts 0, 1 and 2 from the front, then from behind. Directions 1 and 2 use the view from behind;
2 and 3 are mirrored by flag `0x20`. The 245 distinct tables hold 2 to 59 actions. A null pointer means that the
sprite does not have that part.

**Sequence.** A halfword with the number of steps, a halfword that is always 0, then 20 bytes per step.
`08022254` runs a step and `08022400` counts its time, one unit for each sixtieth of a second.

| Byte | Meaning |
|---|---|
| `00`, `04` | Pixels from `898A40` and pieces from `A50020`. Used by command 1 only |
| `08` | Time |
| `09` | Command |
| `0A` | Signal, for command 8 |
| `0B` | Order in depth, signed, for command 1 |
| `0C`, `0E` | Offset, for commands 1 and 2 |
| `10` | No reader found. It repeats the time or the vertical offset less 8 |
| `11`, `12` | Mirror, horizontal and vertical, for command 1 |
| `13` | Always 0 |

| Command | Effect | Steps |
|---|---|---|
| 1 | Show a picture | 19,491 |
| 2 | Move it | 3,242 |
| 3, 4 | Mirror it, horizontally or vertically | 82, 0 |
| 6 | Hide it | 678 |
| 8 | Give a signal | 4,279 |
| 0, 5, 7 | Only wait | 45, 0, 1 |

**Signals.** The task keeps the number with bit 7 set for one step. Only `08022DAC` reads it. Thirty ability routines call it through
`0809D34C` and start the hit at signal 0. The routine at `080E1610` waits for a chosen number.
Attacks give 2, 1, 0 and 3 in this order; we found no fixed reader for 1, 2 and 3.

**Room.** The halfword at `394C14` gives the tiles reserved for a sprite: 24 or 16. The parts of
an attack get 16, from `398DEA`. `08022254` also never copies more than 24 tiles in one frame, so a larger
picture would not appear.

**Action numbers.** `0809BA84` gets a state and chooses the action:

| State | Action |
|---|---|
| 0, 9, 10 | 0. Instead of 0: 3 when the unit is weak, 5 at 0 HP, 32 or 35 with some statuses |
| 1 | 1 |
| 2 | 16, present in 12 sprites |
| 3 | 18 |
| 4 | 17 |
| 5 | 2 |
| 6, 7, 8 | An attack: target higher, at the same height, lower. The item type selects the group |
| 11 | 1 if byte 4 of the unit is 29, 32, 72 or 73, otherwise 0 |
| 12, 13 | 12 with weapon sprite 185 |
| 14, 15 | 7 |
| 16, 17 | 37 and 38, with weapon sprite 126 or 124 |

Groups: 12 for no weapon, knuckles and soul; 20 for sword, blade, saber, knightsword, greatsword,
broadsword, knife and katana; 23 for rapier and spear; 26 for bow and greatbow; 28 for gun at every height; 29 for
staff, rod, mace and instrument. The sprite of the weapon uses action 0, 1 or 2 for the height.

The statuses that choose 32 are Defend, Boost and Expert Guard (`E9` `0x20` and `0x40`, `EC` `0x02`). Morph
(`EA` `0x04`) chooses 35.

**Still unknown:** when the other actions appear, such as 4, 6, 8 to 11, 33, 34, 36 and 39 to 58.
Marche alone has 44 to 58, with a snow-covered one, so they probably belong to story scenes.
