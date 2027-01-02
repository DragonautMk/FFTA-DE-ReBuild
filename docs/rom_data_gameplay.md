# European static gameplay records

Current EUR schema 1 / extractor 27 / decoder 26 adds fixed
`linked-metadata4.json`, resource `gameplay.linked-metadata4`, format
`linked-metadata4-v1-json`: 20 two-pair records / 80 source bytes. All 22 files /
21 resources authenticate together; all 20 earlier decoded files and e26
generations remain unchanged, USA stays e8-d7. Actual parsed metadata52 indices
and pair selectors validate against each other. Typed selector/value bytes feed
original CPU/DMA/native code, preserving counting, contiguous walking, unsigned
values/signed comparisons, tally wrapping, live ability scans, clock and
save/native ABI. Two focused Wine integration checks and a positive 540-frame Change Jobs
full-state/image/audio/actual CLI pair pass with 32 selector / 6 value bytes.

EUR schema 1 / extractor 26 / decoder 25 added fixed
`linked-metadata52.json`, resource `gameplay.linked-metadata52`, format
`linked-metadata52-v1-json`: 116 records / 6032 source bytes. All 21 files /
20 resources authenticate together; all 19 prior decoded files and e25
generations remain unchanged, USA stays e8-d7. Typed header/routing/packed/tail/
opaque fields feed original CPU/DMA/native reads while the original getter,
alternate indices, redirect behavior, live records, guest clock and save/native
ABI stay intact. Two focused Wine integration checks and one positive 540-frame Change Jobs
full-state/image/audio/actual CLI pair pass with 664 newly typed source bytes. Detailed packed-field semantics retain structural
names.

EUR schema 1 / extractor 25 / decoder 24 added fixed
`linked-metadata16.json`, resource `gameplay.linked-metadata16`, format
`linked-metadata16-v1-json`: 128 sixteen-byte records / 2048 source bytes. The
full dataset has 20 files / 19 resources; all 18 previous decoded files and e24
generations remain unchanged, USA stays e8-d7. Original CPU/DMA/native readers
consume typed fields while live-list lookup, indices, RNG state, arithmetic,
shifts, guest clock and save/native ABI remain original. Focused Wine source,
managed/native/lifecycle and one positive 520-frame Clan Mission Item
full-state/image/audio/actual CLI pair pass. That ordinary scene reads 6 typed
display bytes; broader field names remain structural.

EUR schema1/extractor24/decoder23added fixed `item-links.json`, resource
`gameplay.item-links`, format `item-links-v1-json`:225counted pair records/
4500source bytes. It depends on the authenticated item-record resource and
checks all376parsed item owners. That e24dataset has19files/18resources;
every17previous decoded file and e23/older generation remains unchanged.
Typed count/selector/value/opaque bytes feed original CPU/DMA/native logic.
Retained reduced Wine source/managed/native/lifecycle and ordinary headgear
scene/CLI acceptance remain valid. New Linux/USA/native Windows and wider
gameplay catalogs stay pending.

EUR schema1/extractor23/decoder22introduced fixed `items.json`, resource
`gameplay.item-records`, format `item-records-v1-json`. Its376static records
own12032source bytes; that e23dataset had18files/17resources and retained all16
previous decoded files/e22. USA stays e8-d7. Live unit/inventory/task state and
property modifiers remain original RAM/code. The source contract and retained
Wine acceptance for that earlier resource remain below.

## Item record source

The next sixteen-byte metadata table has a separate
[source-only contract](#sixteen-byte-linked-metadata-source-contract). Its
semantic family remains unproved; managed/runtime acceptance follows below.

Following the original shop list071030through category classifier0cf794roots
property reader080ce1ec. Its checked literal080ce20ccontains086e0bd0and
original instructions compute base + (u16item_id <<5). Independent list builder
080cf820uses the same source via literal080cf8dc; it enumerates1..361or
362..375for the separate mission category. Original inventory helper080cec58
independently uses boundary IDs361/375and mission count14, but returns live
EWRAM inventory02001940, not static item records.

The next independently rooted table is086e3ad0. Reader08072134loads the item
base through08072150, fetches item byte1dand uses it as a20byte index into that
next table through08072154. Together the independent roots and enumerated IDs
bound376records ×32bytes =12032bytes at ROM6e0bd0..6e3ad0(exclusive), including
record0without inventing a meaning for it. This span overlaps no e22resource.
A raw pointer-word search finds70matches to the item root; these are discovery
candidates, not70verified code readers.

## Original field access contract

Property reader080ce1ectruncates item ID to u16and property ID to u8. It has
no local item-ID bounds check. Properties0..18dispatch through a code jump
table at080ce214; other property values return0. That table remains code.

Properties0/1/2read unsigned halfwords at offsets00/02/04;3..8read unsigned
bytes08..0d;9reads halfword0e;10..17read signed bytes10..17;18reads unsigned
byte1d. Every32byte record must be preserved, including fields not exposed by
this getter. A lossless candidate representation separates four halfwords00..06,
eight bytes08..0f, eight signed bytes10..17and eight bytes18..1f. Semantic names
for most fields remain unproved; do not infer item names, prices, abilities or
job rules solely from plausible numeric values.

The European name lookup is now separately supported by an original caller:
`08019F28` loads an item ID, calls `080CE1EC` with property 0, and passes the
returned value directly to localized text reader `080165E8`. The getter's
property-0 target reads the unsigned halfword at record offset 00. Protected
source unit `item-name-source-disasm-3oqgxrxf` retains the selected disassembly.
The viewer follows this relationship only for the authenticated EUR item and
text catalogs; it does not infer other item properties, live availability or
behavior outside the extracted record set.

Properties10..13are dynamic. Original getter080ccf00reads live EWRAM bytes at
02002030+u16index. With byte13nonzero, the property reader returns the raw
signed field. With that byte zero, item IDs0033/012e/0094/011eadd live bytes
1/3/2/4to properties10/11/12/13respectively, then apply the original unsigned
comparison/clamp to255. Negative raw values and that unsigned clamp must not
be normalized into a new rule. Live modifiers remain guest code/state, never
frozen into extracted ROM records.

## Evidence and next criterion

Private read-only evidence stays under ignored target/rom-data-gameplay-items:
shop-inventory-071030.txt, callee-080cf794.txt, callee-080ce1ec.txt,
callee-080cec3c.txt, callee-080cec58.txt, item-reader-*.txt,
item-live-modifier-reader.txt, inventory-items.py, item-inventory.json and
item-records-independent.json. Independent static checks verify the exact EUR
hash, selected LDR literals/stride instructions/code targets, both enumeration
bounds, nonoverlap and complete12032byte typed-field roundtrip.

The main-record static inventory is closed. The item-linked20byte table has
the source and managed/runtime acceptance below; jobs/abilities/laws/AI, other
item semantics/readers and regional catalogs remain separate work.

## Typed file and direct consumption

Strict JSON stores four u16halfwords00..06, eight u8bytes08..0f, eight i8fields
10..17and eight u8tail bytes18..1fper record. Fixed array types, exact source
extent/count and original root/stride/enumeration/code-target checks preserve
all32bytes and record0. Source equality rejects coherent payload edits,
reordering, missing/extra records and foreign ROM images. A2MiB file-read guard
bounds malformed inputs; this is not an extracted-space optimization budget.

All18files authenticate before transactional attachment and contribute to whole
identity. Managed preparation retains e22and earlier generations through create/
reuse/repair/move. CPU/DMA/native and guest-BIOS reads project the exact source
byte from typed fields, including reads crossing record/family/source edges.
Source/typed-prefix-halfword/signed/remaining-byte counters are nonserialized.
Original property dispatch, live02002030bonuses, signed loads, unsigned255clamp,
secondary table reads and inventory updates keep executing with their clocks.
No property routine or host ROM consumer is replaced. Save/native ABI and base
ROM identity remain; ownership survives Load/Undo/backup/restart with dataset
files unavailable. PPU/audio continue consuming original live outputs.

## Reduced Wine verification

One original-source check passes14371calls: all376records/19properties under
both live-modifier branches, special-item bonuses, u16/u8truncation and invalid
property handling; independent12032byte roundtrip/source/hash/strict JSON guards
and stack/callee/live-RAM guards pass. The shipped signed fields all happen to
be nonnegative. The first fixture wrongly assumed a negative exists and failed
before executing original code; corrected evidence is retained.240isolated
in-memory negative-byte cases then prove sign extension, bonuses and unsigned
clamp without changing/authenticating/publishing real source data.354477original
instructions/139distinct PCs are coverage only. An initial permission-review
timeout created no process; one permitted retry started the test.

Two focused integration checks pass publication interruption/create/reuse/
repair/move/e22retention, all16old decoded files unchanged, coherent prefix/
signed/tail/reorder/source/dependency/path/role transactional rejection, and
unavailable-copy Load/Undo/backup/restart.86sampled original/interpreter/native
calls with only12032new raw bytes altered match complete states/clocks. Native
reads consume100typed source bytes(24prefix-halfword/40signed/36remaining),
with live bonuses/clamp/truncation active. All bytes/edges/widths/mirrors/real-BIOS
bus/CpuSet/FastSet and4typed DMA bytes pass. The full source-only14371+240oracle
is not repeated. Windows test/production builds are warning-free; canonical
executable restored. Private evidence additionally includes windows-original-
result.json, windows-original-europe/{items.json,result.json},
windows-managed-results.json, windows-managed-europe/{managed-result.json,
native-result.json} and Windows build logs in the same ignored directory.

Actual CLI through Wine creates/reuses e23without dataset writes from unrelated
cwd using the existing native cache. The retained320-frame worldmap→Party→Unit
input positively consumes40new source bytes, all signed fields. One320-frame
ordinary Wine pair matches every complete state/clock/central-wide image/OAM/
dispatch and mixed/PSG/FIFO/HLE audio sample with the same positive consumption.
Prefix/tail ordinary use is not claimed; targeted original/native checks prove
those fields separately. Final Unit menu image is inspected. No new input,
direct RAM/language fixture edit or extra locator was needed. Protected ROM/
states/inputs/e22dataset/cache/loader/canonical remain unchanged; new Linux/USA/
native Windows, wider GUI/archive/gameplay/mod gates remain pending. No
performance/startup/RSS/space campaign or AndroidPort change. Additional evidence:
windows-cli-summary.json, windows-scene-result.json,
windows-unit-items-full-state-audio.log and party-unit-items.png.

## Item-linked pair source contract

A standalone typed source catalog now owns ROM6e3ad0..6e4c64(exclusive):
225records ×20bytes =4500bytes. Twelve checked LDR literals root the table;
next table6e4c64is independently loaded at080d5e80through080d5e9cwith16byte
index arithmetic. All376item records select by byte1d, referencing220distinct
rows0..224; unreferenced rows214..217/219are retained. This source directly
adjoins the existing item table and overlaps no e23resource.

Each record contains a u8count0..9, opaque u8byte1and nine fixed pairs of
u8selector/u8value. All20bytes remain exact, including every slot beyond count.
The current header byte1and all unused pairs are zero; the model preserves them
rather than treating them as absent. There are472active pairs, eight with
selectorff. Semantic names beyond the original byte contracts remain unproved.
Links::validate_items requires every parsed item to have a table owner; raw
for_item uses the original u16item-ID truncation. The source-only phase kept the managed dataset at e23; e24integration is
described below.

Original item-chain080d0cb2uses property18and20byte arithmetic. Bounded query
080d0cc2reads count, ignores selector0, compares a nonzero pair selector with
live unit byte7and pair value withr5, and stops on the first match. It does not
read slots beyond count. Original normal publication prefix080d09ccORs80into
live unit byte40+value before its downstream call. A context mismatch with
selectorffinstead follows080d09f0and stores the value at live unit byte3d.
These are original bounded prefixes, not a reconstructed full job/ability
system; later calls, the52byte table at6e5464and live unit state remain separate.

One focused Wine source check passes378original item selectors(includingu16
truncation),1394queries covering all225rows,464normal and8isolatedffpublication
prefixes.2244cases/61906instructions/66PCs, independent full4500byte roundtrip,
source/JSON/count/extent/owner/coherent opaque/unused/active/reorder guards and
live-unit/outer-RAM/stack guards pass. Four isolated in-memory queries prove
ignored zero selector, duplicate first match and nonzero unused slots without
publishing/authenticating synthetic data. A separate eight-case Wine check
covers the original selector load/context mismatch/ffbranch/unit store from
080d09c4with live unit selector2;80instructions, without repeating the main
source oracle. Both Windows test builds are warning-free. No performance
measurement, new Linux/USA/native Windows or ordinary pair-table use is claimed.

Private evidence under ignored target/rom-data-item-links: links-inventory.json,
link-records-independent.json, inventory-links.py, candidate-literal-readers.json,
item-detail-072158.txt, candidate-reader-*.txt, secondary-reader-*.txt,
windows-original-result.json, windows-original-europe/{item-links.json,result.json,
sentinel-gate-result.json}, windows-sentinel-gate-result.json and Windows logs.
Source-only and ordinary earlier-item proofs remain closed; the subsequent
e24integration below does not repeat those oracles. Wider gameplay/maps/audio/
GUI/archive/mod work and new Linux/USA verification remain pending.

## Managed and direct item-link consumption

EUR e24-d23appends item-links.json to the existing source-authenticated set,
using fixed filenames and an explicit gameplay.item-records dependency. Every
17previous decoded file remains byte-identical; e23/older generations remain
retained. Strict file parsing and source/whole-manifest equality precede
transactional attachment; owner validation uses the actual parsed item resource.
A2MiB file-read guard bounds malformed inputs, not extracted-space acceptance.

Typed count/selector/value/opaque fields project every source byte for original
CPU/DMA/native/guest-BIOS reads, including slots beyond count. Live unit byte7,
normal bit7flags, FFbyte3dpublication, later job/ability calls and original
branch/copy/clock work remain active. Immutable session ownership survives
Load/Undo/backup/restart with dataset files unavailable. Nonserialized counters
distinguish count/selector/value/opaque consumption; save/native ABI remains.

Two focused EUR Wine checks pass publication interruption/create/reuse/repair/
move/e23retention, all17old file equality, coherent count/opaque/unused/reorder/
source/dependency/path/role transactional guards and unavailable-copy lifecycle.
62sampled actual selector/query/publication paths with all4500new raw bytes
altered match complete interpreter/native states/clocks. Native compiled reads
consume36count/114selector/56value bytes, covering all eight observed count
shapes and actual FFmismatch gates. Original bounded paths do not read opaque
byte1; all source bytes including that field are separately bus-proved.
Selector fixtures use a separate native table excluding theirD0CC2stop, which
is also a query entry; no chained overshoot or source-oracle repeat is needed.

All4500bytes/edges/widths/mirrors/real-BIOS bus/CpuSet/FastSet and4typed DMA
bytes pass. A narrow word crossing the adjacent old/new source boundary with
both raw spans altered proves2typed old item bytes+2typed new link bytes.
Windows test/production builds are warning-free, canonical executable restored,
protected e23data/originals/cache/loader intact. New integration evidence in
ignored target/rom-data-item-links includes windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json} and Windows
build logs. Source-only final evidence remains source-final-summary.json and
source-final-source-hashes.json.

Actual Wine CLI creates/reuses e24without dataset writes from unrelated cwd,
using the existing native cache. The first400-frame ordinary Equipment slot
entry reads0new link bytes; it is retained as negative evidence without a full
pair/repeat. Its image shows five equipped slots. A justified normal Down/A
extension opens an equipment inventory, and the560-frame final image explicitly
shows headgear(Wizard Hat/Cross Helm/Diamond Helm/Green Beret/Feather Cap).
Private artifact names retain weapon-list as a locator; no weapon-list scene
is claimed from that filename.

The560-frame CLI reads574new source bytes(287count/205selector/82value,0opaque).
One560-frame ordinary Wine pair matches every complete state/clock/central-wide
image/OAM/dispatch and mixed/PSG/FIFO/HLE audio sample with identical positive
count/selector/value use. No source/native/lifecycle proof is repeated, and no
RAM fixture edit is used. Protected original ROM/states/inputs/e23data/cache/
loader/canonical remain intact. Additional evidence: windows-cli-summary.json,
windows-cli-weapon-list.json, windows-scene-result.json,
windows-weapon-list-item-links-full-state-audio.log and weapon-list.png.
New Linux/USA/native Windows/wider gameplay/GUI/archive/mod gates stay pending;
no performance/startup/RSS/space campaign or AndroidPort change is included.


## Sixteen-byte linked metadata source contract

Standalone `metadata16::Catalog` preserves128records/2048bytes at EUR
6e4c64..6e5464: a raw u16alias and fourteen u8bytes02..0f. Twenty-three
checked original LDRreferences and sixteen-byte indexing identify the root;
CBEDA/CBEF0independently roots the following52byte table and fixes the end.
Independent field reconstruction roundtrips every byte without e24overlap.
Strict JSON rejects unknown fields, overflow, wrong array/count/extent and
coherent source edits. No law/mission/ability name is inferred from numeric
patterns. At source-only closure this standalone model added no managed file or resource;
EUR remained e24-d23/19files/18resources and USA e8-d7. Subsequent e25direct
consumption is documented below.

Rows1..127have alias375+row. Original39070loads that halfword and uses
(base-375*16)+alias*16to read byte2; alias0would point before this table, so
its caller precondition is unproved and no zero fallback is invented.
Original161e4reads byte2directly; both bounded paths produce display index0
for zero and394+value otherwise. This is a display helper index, not a proved
text/string ID. The opaque bytes and record0remain intact.

Four original readers use live linked records: head020028c8points to nodes
with record pointer+0/next+8; identity is byte0|((byte1&3)<<8). Record bytes4/5
select two metadata rows, with zero meaning skip. D5E20truncates input IDu16,
resolves the list and sums unsigned metadata byte0d, returning0on missing/null.
D5EA0does the same lookup for byte0e: zero yields the other value, then1yields
the other value; when both exceed1it calls the original02868LCG, updates live
IWRAM030034b0and selects using the low bit of the returned value. The source
proof checks the actual RNGstate transition, not a frozen choice.

D6704/D67D4instead read activeu16ID02003c28and return0when inactive. For a
nonzero IDthey require an existing linked record; unlike the first two readers,
no missing-record fallback is assumed. D6704truncates the selectoru8and sums
bytes09..0cfor selectors10..13, wrappingu8after each addition. D67D4tests raw
byte07using original register-ASR(value,selector-1)&1and ORs the two results;
zero/large selector shift behavior stays exact. All live records/indices/list
links and RNGremain guest state/code. The preceding D5DC0function has an
unproved r7base and is excluded from this table's contract.

One reduced Wine original-code check passes2581real-source cases and19isolated
synthetic cases:128direct display paths,127nonzero alias paths, every row in
pair sums/choice/flags, first/second list matches, first-two-reader missing/null,
inactive IDs, input truncation and selector edges. Shipped byte0ehas no value1;
isolated machine-owned fixtures prove that priority branch plus unsigned sum
wrap and flag shifts. Synthetic records fail authentication and are never
published. Complete live-list/callee/outer-RAM/stack guards and strict source/
JSON/extent/coherent-edit checks pass.156038instructions/319distinct PCs are
coverage counts only. Initial Windows test compilation omitted the Bus trait
import; retained diagnostics all report that fixture issue. Corrected build16512
is warning-free; Wine16242passes the new test only. All27protected ROM/e24file/
cache/loader/canonical/candidate/fixture hashes remain unchanged.

Evidence under ignored target/rom-data-metadata16: metadata16-inventory.json,
metadata16-records-independent.json, inventory-metadata16.py, reader-*.txt,
windows-{initial-failed-tests-build,tests-build}.{jsonl,log}, windows-original.log,
windows-original-result.json and windows-original-europe/{metadata16.json,
result.json}. Managed preparation, direct CPU/DMA/native projection and lifecycle were
subsequently completed below; ordinary scene/CLI remains a separate criterion.
New Linux/USA/native Windows checks remain pending; no performance or space
campaign, no AndroidPort change and no old source/scene oracle repeated.


## Managed and direct metadata16 consumption

EUR e25-d24adds fixed linked-metadata16.json/resource gameplay.linked-metadata16,
format linked-metadata16-v1-json with the base-dimensions dependency. All20files
are authenticated before transactional activation;18prior decoded files and
e24generations remain unchanged. A2MiB read guard bounds malformed input,
not a space optimization budget. Typed u16alias/raw bytes serve CPU/DMA/native
reads and merge prior owners on crossing accesses. Nonserialized counters
separate alias/display/flag/value/opaque source bytes. Original routines keep
resolving live list nodes/IDs/indices and executing sums, shifts, branches and
LCGupdates; no reader is replaced by a host shortcut. Save/native ABI is intact.

Warning-free Windows test build23604and two focused Wine80528checks pass
publication interruption/create/reuse/repair/move/e24retention, coherent alias/
opaque/value/reorder/source/dependency/path/role transactional guards, and
unavailable-copy Load/Undo/backup/restart.42sampled original/interpreter/native
paths run with all2048new raw ROMbytes altered and match complete states and
clocks:2133instructions/76dispatches as coverage,8compiled alias/17display/
22flag/24value bytes. Opaque fields are not read by these sampled original paths
and are separately bus-proved. All source bytes, record/source edges, widths,
ROMmirrors, real-BIOS bus reads, CpuSet/CpuFastSet and4typed DMAbytes pass.
A narrow crossing word with old-link and new-metadata raw spans both altered
proves2typed bytes from each owner. Source2581+19oracle stays closed.

Evidence:target/rom-data-metadata16/{windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json},
windows-managed-tests-build.{jsonl,log}}. Ordinary scene/actual CLI acceptance
was subsequently completed below. No old acceptance/performance/space/Linux/
USA/native Windows/Android campaign was run.


## Ordinary metadata16 use and CLI

Warning-free Windows production build77128restores the original canonical
executable. Actual Wine CLI15733creates/reuses e25from an unrelated directory
with the old native cache. Its first replay fails before execution because the
new private input lacked the required gba-input v1header; the failed input/log
remain retained. Corrected replay15780selects Area List and reads0new bytes.
Start-only99771and Party→Start11378inspect actual menu contexts and also read0;
Party inventory-tab cycle24270covers ordinary equipment/consumables and reads0.
These negative locators have no full pair and are not repeated.

The already retained Clan image visibly identifies Mission Item at row3.
Extending that input with three Down/Aselects the distinct new scene: CLI42237
passes520frames with6new display-field bytes and an inspected final Chocobo Egg
entry(1/64). One520-frame Wine pair72249matches every complete state/clock,
central/wide framebuffer, OAM, dispatch and mixed/PSG/FIFO/HLE audio stream,
with the same6positive display bytes. Ordinary alias/flag/value/opaque use is
not claimed; source/native/bus proofs above cover those fields. The observed
screen identifies Mission Item usage; the catalog keeps structural field names.

Initial CLIharness aborted before its final no-write assertion, so a narrowly
justified prepare-reuse-only invocation59534completes that uncovered criterion:
all22managed file hashes/timestamps and the file set remain unchanged. Functional
prepare/reuse and the positive scene were not repeated. No direct RAM edit or
new recording was used. Source/managed/native/lifecycle acceptance remains closed.
Evidence:target/rom-data-metadata16/{windows-build.json,windows-cli-initial-summary.json,
windows-cli-{menu-down2,start-menu,party-start,inventory-tabs,clan-mission-item}.json,
windows-cli-no-write.json,windows-scene-result.json,
windows-clan-mission-item-metadata16-full-state-audio.log,clan-mission-item.png}.
New Linux/USA/native Windows, broader gameplay/maps/audio/GUI/archive/mod work
remain pending. No performance/space campaign or AndroidPort change was made.


## Fifty-two-byte linked metadata source contract

The standalone `metadata52::Catalog` owns EUR 6e5464..6e6bf4: 116 records of
52 bytes, 6032 source bytes. Eight checked LDR literals root the table, the
original CCE28 enumerator visits 0..115 (CCE82 compares 0x73), and two independent
readers root the following four-byte table at 6e6bf4. All bytes roundtrip from
five prefix bytes, an explicit routing byte, 26 middle bytes and 20 tail bytes;
there is no overlap with e25 resources. The structural name avoids assigning
unproved meanings to packed fields. At source-only closure this catalog added no managed file/resource: EUR
remained e25-d24 with 20 files / 19 resources, USA e8-d7. The subsequent
e26 managed/direct integration follows below.

Getter CBEC8 truncates the row, alternate row and property inputs to u8 and
dispatches 48 properties through checked code targets at CBEF8. Property 2
returns raw byte05 immediately. Other properties read their field when byte05
is zero, redirect to the caller's alternate row when it is FF, and redirect to
the named row for any other nonzero value. The shipped table has 112 zero-route
records and four FF records (80, 81, 82, 85), with no other nonzero routes.
Alternate indices remain caller inputs. Properties at least 48 busy-loop at
CBEE2; FF and ordinary redirect cycles can also remain in the getter. The
standalone comparison helper returns None for a nonreturning/out-of-contract
path; it is never an emulated fallback and is not called by the runtime.

The property map preserves unsigned assembled 16-bit fields, bytes, nibbles,
three-bit fields crossing byte boundaries and four 12-bit fields. Property order
is not source order. Unknown and unexposed bytes stay exact. Original 1344B4
uses live record byte05 as an index and reads raw offset33; 137DB4 with its
second argument truncated to u16 zero reads raw offset32 instead. Its nonzero
argument path addresses another table and is outside this bounded proof. The
other surrounding live record/ability/unit logic is not frozen into ROM data.

The literal 6e6850 at 36976 is a discovery false lead for ownership: its original
path uses a 14-byte stride and an index at least 128, giving minimum actual
address 6e6f50. It is not an internal metadata52 owner or an earlier boundary.
The retained counted-pair source independently has 464 normal selectors in
2..43, all within the 116-record owner, plus eight FF selectors with the separate
original publication contract. This does not prove all surrounding FF caller
preconditions. Parsed-owner validation is implemented in the subsequent integration below.

One focused Wine source oracle passes 6369 returning real-source cases: all
116 records and 48 properties with valid alternate inputs, multiple alternates
for each FF row, u8 truncation and the two raw live-index tail readers. Four
bounded original probes retain invalid-property and FF-cycle nonreturning
behavior. Because ordinary nonzero routes are absent, 294 isolated synthetic
calls prove zero/high/mixed packed bits, a two-step ordinary redirect chain,
an FF-to-chain path and raw tail bytes; two further bounded probes retain
ordinary/FF-to-ordinary cycles. Synthetic records fail authentication and are
never published. Full source/JSON/fixed-array/count/extent/coherent-edit and
callee/stack/live-record/outer-RAM guards pass. The 223421 instructions and
524 distinct PCs are coverage counts only. Windows build21334 is warning-free;
Wine20105 runs only this new source test. All 28 protected ROM/e25 files/cache/
loader/canonical/candidate/fixture hashes remain unchanged.

Evidence remains ignored under target/rom-data-metadata52: candidate-roots.json,
metadata52-inventory.json, metadata52-records-independent.json, reader-*.txt,
item-link-cross-reference.json, windows-tests-build.{jsonl,log},
windows-original-result.json, windows-original-europe/{metadata52.json,result.json}.
Managed preparation, direct CPU/DMA/native ownership and lifecycle were
subsequently completed below; ordinary scene/CLI is an independent criterion. New Linux/USA/native Windows
checks remain pending; no old source/integration/scene proof or performance/
space campaign was repeated and AndroidPort is unchanged.


## Managed and direct metadata52 consumption

EUR e26-d25 adds linked-metadata52.json / gameplay.linked-metadata52, format
linked-metadata52-v1-json, with an explicit item-link dependency. Attachment
validates the actual parsed counted-pair owner: active non-FF selectors must
name one of 116 rows, while FF retains its separate original contract. All 21
files authenticate before activation; 19 previous decoded files and e25
immutable generations remain unchanged. A 2 MiB read guard bounds malformed
inputs rather than setting a space optimization target. Exact typed byte views
merge prior metadata16 ownership across source boundaries. Nonserialized
counters separate header/routing/packed/tail/opaque bytes. No host property
shortcut replaces original field extraction, caller-alternate selection,
redirect loops, raw live-index tail readers or guest work/clock. Save/native
ABI and original ROM identity remain intact.

Warning-free Windows build26387 and Wine96091 pass two focused checks:
publication interruption/create/reuse/repair/move/e25 retention, coherent
routing/opaque/packed/reorder/source/dependency/path/role transactional guards,
normal-selector116 rejection with separate FF acceptance, and unavailable-copy
Load/Undo/backup/restart. Seventy-five sampled original/interpreter/native paths
cover all 48 properties, four FF rows with alternate inputs, truncation and raw
tails. With all 6032 new raw ROM bytes altered, complete states and clocks match;
2414 instructions / 169 dispatches are coverage only. Compiled reads consume
18 header / 83 routing / 68 packed / 8 tail bytes. Opaque bytes are not read by
these sampled original paths and are separately bus-proved. Every source byte,
record/source edges, widths, mirrors, real-BIOS bus, CpuSet/FastSet and 4 typed
DMA bytes pass. A narrow crossing word with both adjacent raw owners altered
proves 2 typed metadata16 bytes plus 2 typed metadata52 bytes. Closed source
6369+294 returning calls and bounded nonreturning probes were not repeated.

Evidence:target/rom-data-metadata52/{windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json},
windows-managed-tests-build.{jsonl,log}}. Positive ordinary scene/actual CLI
acceptance was subsequently completed below. No new Linux/USA/native Windows, performance/space
campaign or AndroidPort change was made.


## Ordinary metadata52 use and CLI

Warning-free Windows production build71119 restores the original canonical
executable. Actual Wine CLI96132 prepares e26, reuses it without changing file
hashes/timestamps, and runs from an unrelated cwd using the old native cache.
The retained worldmap→Party→Unit context gains two ordinary Down presses and
A to open Change Jobs. Its 540-frame replay consumes 664 new bytes: 74 header,
335 routing and 255 packed bytes. The final Marsh/Thief job-selection image is
inspected; ordinary tail/opaque use is not claimed.

One 540-frame Wine pair6205 matches every complete state/clock, central/wide
framebuffer, OAM, dispatch and mixed/PSG/FIFO/HLE audio stream with the same
664 typed bytes. This is a distinct job-change scene; older Unit/Equip and
Mission Item acceptance was not repeated. No source/native/lifecycle oracle,
negative locator, failed harness or test was repeated in this integration.
No direct RAM edit or new recording was used. Read-only fixture/ROM/cache/
loader/canonical/candidate hashes remain protected.

Evidence:target/rom-data-metadata52/{windows-build.json,
windows-cli-{processes,no-write,summary}.json,windows-scene-result.json,
windows-change-jobs-metadata52-full-state-audio.log,change-jobs.png}.
New Linux/USA/native Windows and broader gameplay/maps/audio/GUI/archive/mod
work remain pending. No performance/space campaign or AndroidPort change.


## Four-byte two-pair source contract

Standalone `metadata4::Catalog` owns EUR 6e6bf4..6e6c44: 20 records of four
bytes, 80 source bytes. Two checked LDR literals root this table, and two
independent readers root the following two-byte map at 6e6c44. Each row preserves
two selector/value byte pairs. All 116 metadata52 records' raw offset30 indices
cover the complete range 0..19; all 40 new selectors name metadata52 rows.
There are 26 nonzero selectors, in 2..42, with values 1..5. Zero selectors and
unused payload bytes remain exact. There is no overlap with e26 resources.
At source-only closure this catalog added no managed file/resource: EUR
remained e26-d25 with 21 files / 20 resources, USA e8-d7. Subsequent e27direct
consumption follows below.

Both original consumers count nonzero selectors across both slots: CC424→CC44E
stores the count on the shared stack; 642FE→64330 keeps it in r10. Walking is a
different contract: CC474 and 64350 start only when the first selector is nonzero,
then stop at the first zero or after two pairs. An isolated hole can therefore
have count1 but no leading pair; it must not be normalized into a compact list.
The new model exposes both `active_count` and `leading_count` for comparison.
Neither is a replacement for original runtime instructions.

Selector prefixes CC41A and 642F4 call original metadata52 property39 and then
index the four-byte table. Their actual outer loops enumerate job IDs 2..43
with the same alternate index; FF rows 80/81/82/85 are not included in that
caller contract. The original threshold prefixes CC4EC and 643C2 compare a
live qualified-count register as signed against an unsigned value byte. Passing
increments the success tally with u8 wrapping, advances by two bytes and either
enters the next pair or exits. Deeper scans of live unit ability/progress fields
remain original code; the bounded oracle does not freeze those scans or claim
whole surrounding functions/global caller preconditions.

One focused Wine source check passes 320 real cases across both versions of
Count/Select/Gate/Threshold: all 20 rows, actual caller job IDs 2..43 and counts
below/equal/above each active value. Twenty-four isolated synthetic cases prove
holes, nonzero unused payload, unsigned value255, the signed comparison edge
and success-tally u8 wrapping. Synthetic records fail authentication and are
never published. Shared-stack, preserved prefix-register and outer-RAM guards
pass, as do strict JSON/arrays/count/extent/coherent-source and parsed metadata52
owner checks. These are bounded mid-function prefixes, not whole-function ABI
proofs. The 9560 instructions / 136 distinct PCs are coverage only. Windows
build21229 is warning-free and Wine74773 runs only this new test; no old source,
native/lifecycle or ordinary-scene acceptance is repeated.

Evidence remains ignored under target/rom-data-metadata4: candidate-roots.json,
reader-*.txt, inventory-metadata4.py, metadata4-inventory.json,
metadata4-records-independent.json, windows-tests-build.{jsonl,log},
windows-original-result.json and windows-original-europe/{metadata4.json,result.json}.
Managed preparation, direct CPU/DMA/native ownership and lifecycle were
subsequently completed below; ordinary scene/CLI is an independent criterion. New Linux/USA/native Windows checks stay
pending; no performance/space campaign or AndroidPort change was made.


## Managed and direct metadata4 consumption

EUR e27-d26 adds linked-metadata4.json / gameplay.linked-metadata4, format
linked-metadata4-v1-json, with an explicit metadata52 dependency. Actual parsed
metadata52 raw offset30 indices must name the new rows; all new selector bytes
must name metadata52 rows. All 22 files authenticate before transactional
activation; 20 previous decoded files and e26 immutable generations remain
unchanged. A 2 MiB read guard bounds malformed input rather than a space target.
Typed selector/value bytes preserve both slots and unused values and merge
prior metadata52 ownership on crossings. Counters are not serialized. The
runtime does not replace original count/leading-walk or qualification logic,
signed comparisons, unsigned loads, tally wrapping or guest work/clock. Deeper
ability scans keep running with live inputs; save/native ABI remains intact.

Warning-free Windows build42571 and Wine33626 pass two focused checks:
publication interruption/create/reuse/repair/move/e26 retention, coherent
selector/unused value/reorder/source/dependency/path/role transactional guards,
parsed cross-owner bounds, and unavailable-copy Load/Undo/backup/restart.
Fifty-six sampled original/interpreter/native count/selection/gate/threshold
prefixes cover count shapes0/1/2, values1/2/3/5, second-slot checks, signed
comparison and tally wrapping. With all 80 new raw ROM bytes altered, complete
states and clocks match; 1307 instructions / 81 dispatches are coverage only.
Compiled reads consume 54 selector / 34 value bytes. Every byte, edges, widths,
mirrors, real-BIOS bus, CpuSet/FastSet and 4 typed DMA bytes pass. A narrow
crossing word with both raw owners altered proves 2 typed metadata52 bytes
plus 2 metadata4 bytes. These remain bounded prefix proofs, not whole-function
ABI proofs; source320+24 acceptance was not repeated.

Evidence:target/rom-data-metadata4/{windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json},
windows-managed-tests-build.{jsonl,log}}. Positive ordinary scene/actual CLI
acceptance was subsequently completed below. New Linux/USA/native Windows, performance/space
campaign and AndroidPort work remain outside this integration.


## Ordinary metadata4 use and CLI

Warning-free Windows production build59395 restores the original canonical
executable. Actual Wine CLI36972 prepares e27, reuses it without modifying file
hashes/timestamps, then replays from an unrelated cwd using the old native cache.
The retained ordinary 540-frame Change Jobs input is used for the newly migrated
80-byte family, with its own positive-use gate; prior e26 metadata52 acceptance
is not reopened. The replay reads 38 new bytes: 32 selector and 6 value bytes.
The final Marsh/Thief job-selection image is inspected.

One 540-frame Wine pair48436 matches every complete state/clock, central/wide
framebuffer, OAM, dispatch and mixed/PSG/FIFO/HLE audio stream with the same
38 typed bytes. Deeper original live ability scans keep executing in that scene;
targeted tests remain bounded prefix proofs. No direct RAM edit, new recording,
old source/native/lifecycle oracle or failed locator was repeated. The private
generator's multiline-template mismatch was corrected before any build; all
integration builds and runtime checks pass.

Evidence:target/rom-data-metadata4/{windows-build.json,
windows-cli-{processes,no-write,summary}.json,windows-scene-result.json,
windows-change-jobs-metadata4-full-state-audio.log,change-jobs.png}.
New Linux/USA/native Windows and broader gameplay/maps/audio/GUI/archive/mod
work remain pending. No performance/space campaign or AndroidPort change.


## Two-byte forward and inverse source contract

Standalone `metadata2::Catalog` owns EUR 6e6c44..6e6c9c: 44 records of two
bytes, 88 source bytes. Checked LDRs CCD4C/CCD5E root it; independent literal
127E46 roots the following 48-byte copy source at 6e6c9c. The last pair
[43,19] is a real record, rather than padding. All stored keys currently equal
their indices and fit the 116 parsed metadata52 owners; both bytes remain
explicit fields. Semantic names for the values remain unproved.

Original CCD48 truncates the index to u8 and reads byte1 without a local bound.
The owned-source proof covers indices 0..43, including row43. `forward` returning
None outside this extent is a diagnostic, never an emulated fallback. Original
CCD58 truncates the query to u8, scans only rows 0..42, returns the first
matching stored key byte and returns zero on a miss. Duplicate values and this
unequal extent must not be normalized. The live wrapper CBD74 loads byte7 from
a live record and calls the direct getter; its bounded proof stops at CBD7C
with the caller frame retained. Four direct callers and one inverse caller are
checked statically; broader caller bounds and whole functions remain unclaimed.

Warning-free Windows build99948 and one Wine56417 source oracle pass 348 real
cases: all44 direct/live indices, all256 inverse values and truncation cases.
Thirteen isolated synthetic cases prove high bytes, duplicate first-match
stored keys and a last-row-only value readable forward but excluded inversely.
Synthetic records fail authentication and parsed-owner validation and are never
published. Exact results, inverse cursor, callee registers, stack/live-record/
outer-RAM guards, strict JSON, extent and coherent-source rejection pass.
75352 instructions / 27 PCs are coverage only. All31 protected files remain
unchanged; no old source/native/lifecycle/scene proof was repeated and no
build/test failure occurred.

Evidence:target/rom-data-metadata2/{metadata2-inventory.json,
metadata2-records-independent.json,reader-*.txt,caller-*.txt,
windows-tests-build.{jsonl,log},windows-original-result.json,
windows-original-europe/{metadata2.json,result.json}}. Source-only closure
leaves EUR e27-d26/22files/21resources and USA e8-d7 unchanged. Managed
publication, typed runtime ownership, lifecycle and ordinary scene/CLI were
subsequently completed below. New Linux/USA/native Windows and broader TODO remain pending; no
performance/space campaign or AndroidPort change.


## Managed and direct metadata2 consumption

EUR e28-d27 adds linked-metadata2.json / gameplay.linked-metadata2, format
linked-metadata2-v1-json, with metadata52 dependency and actual parsed stored-key
owner validation. All23files/22resources authenticate before transactional
activation; all21previous decoded files and e27generations remain unchanged.
A2MiB read guard bounds malformed input rather than a space target. Typed key/
value bytes merge earlier ownership at crossings, while original forward44/
inverse43 instructions, duplicate/first stored-key/miss0/u8truncation and live
byte7caller work keep executing. No new guest bound/fallback, instruction skip,
clock or save/native ABI change is introduced; counters are not serialized.

Initial Windows95465compile caught three existing budget-test calls missing the
new zero argument; corrected without changing their behavior, failed logs
retained. Corrected Windows91568build is warning-free; Wine80052two focused
checks pass publication interruption/create/reuse/repair/move/e27retention,
coherent key/value/lastrow/reorder/source/dependency/path/role transactional
rejection, parsed metadata52key bounds and unavailable-copy Load/Undo/backup/
restart.21sampled original/interpreter/native direct/inverse/live-byte paths
with all88raw ROM bytes altered match complete states/clocks;1705instructions/
28native dispatches are coverage only. Compiled reads use7key/235value bytes.
Allbytes/edges/widths/mirrors/real-BIOS bus/CpuSet/FastSet/DMA4B and a narrow
crossing with2oldmetadata4/2newmetadata2typed bytes pass. The source348+13oracle
stays closed; whole surrounding functions/global caller bounds remain unproved.

Evidence:target/rom-data-metadata2/{windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json},
windows-managed-tests-build.{jsonl,log},windows-initial-failed-managed-tests-build.*}.
New Linux/USA/native Windows and broader TODO remain pending; no performance/
space campaign or AndroidPort change.

## Ordinary metadata2 mission use and CLI

Warning-free Windows production98775build restores the canonical executable.
Actual CLI16539prepares/reuses e28without writes from an unrelated cwd with the
old native cache. Its retained540frame Change Jobs input reads0new bytes and
is coverage-negative. Pub560navigation instead enters Rumors; bounded230/290/
365prefixes and B-return480observations identify the branch, with the native
separated Pub root absent from PPM. The existing measured Pub contract identifies
Rumors/Missions/Quit Mission/Leave order. Corrected Down210/A300reaches the
Missions LIST at620; A380is too early for that list. These locator results are
preserved, with no full differential or unchanged locator rerun.

After the stable list, three Down presses and A860/A1060enter the selected
mission path; its1260frame probe still reads0bytes. Additional ordinary
A1300/A1600confirmations yield one1840frame Pub mission-requirement replay
with4new typed value bytes and0key bytes. Actual CLI24738and one full Wine
pair2490match every complete state/clock, central/wide framebuffer, OAM,
dispatch and mixed/PSG/FIFO/HLE audio stream, with the same4new bytes. Inverse
key reads are proved by focused native checks, not claimed in this scene.
The final Pub background image is inspected; separated panels, selected unit
and complete mission outcome are not inferred from that image. No direct RAM
edit, new recording or persisted save write: runc never writes its preload.
Retained Pub snapshot/input reuse is justified by the new88Bfamily and separate
positive-use gate; old source/native/lifecycle/scene acceptance is not reopened.

Evidence:target/rom-data-metadata2/{windows-build.json,windows-cli-{processes,
no-write,summary,pub-mission-details,pub-menu-prefix,pub-options-prefix,
pub-selection-prefix,pub-return-options,pub-missions,pub-dispatch-mission,
pub-dispatch-confirm}.json,windows-scene-result.json,
windows-pub-mission-metadata2-full-state-audio.log,pub-dispatch-confirm.png}.
The CLI managed25file set/hashes/timestamps and protected original inputs,
e27dataset/candidates/cache/loader/canonical remain unchanged. Source and new
native/lifecycle checks are not repeated for the ordinary scene. New Linux/USA/
native Windows and broader gameplay/maps/audio/GUI/archive/mod remain pending;
no performance/space campaign or AndroidPort change.


## Default constructor template source contract

Standalone `default48::Catalog` owns EUR6e6c9c..6e6ccc, exactly48bytes from
checked127E46→127EDCliteral and original copy length48. It stores byte00/01,
bytes02..04, argument bytes05..07,17full halfwords08..28, flags2a and two full
halfwords2c..2e; semantic names outside the observed patches remain unproved.
The following240bytes resemble five48byte shapes, but have no independently
found root/consumer and are not owned or normalized into extra records.

Constructor127DC4truncates input bytes and copies only when mode is1or2;
other modes return0. IDs20..23dereference ROM70cd58→6eca78 and select four
separate48byte sources. Every other u8ID uses the default template. The common
patch writes byte00only when the signed ID is nonnegative, byte01only when the
selector exceeds1, and bytes05..07from call arguments. Flag1/2/3ORs8000/2000/
1000into flags2a, preserving preexisting bits; other flags leave it intact.
The new `patched` helper is diagnostic; it does not replace runtime guest work.
The proof stops at127EB0before allocation/live-unit lookup, retaining the caller
frame. Invalid-mode checks additionally prove actual return0/callee/SP restore.

Existing original initializer027EE..027FEexecutes10instructions and installs
ROMd96838..d968e8atIWRAM03005e78..03005f28. Its copy entry03005ee9is selected
through ROM370eb4and original BXr3trampoline145C14. No snapshot, new fixture or
old acceptance rerun is needed. Windows54305is warning-free and one new Wine
source oracle passes271real cases: all256IDs/default-vs-four-alternate sources,
mode1/2/rejection/truncation, signed-ID edge, selector0/1/2/255and flags0/1/2/3/
255.30isolated nonzero/high-bit synthetic cases prove untouched fields and OR
preservation; they fail authentication and are never published. All48source
bytes reconstruct independently; strict JSON/fixed arrays/source/coherent-edit,
scratch/frame/incoming-argument/invalid-callee/outer-RAM guards pass.48812guest
instructions/155PCs are coverage only. All32protected original/e28/candidate/
cache/loader/canonical/source fixtures remain unchanged; no build/test failure.

Evidence:target/rom-data-default48/{constructor-127d60.txt,
constructor-tail-127f00.txt,nearby-literal-candidates.json,
raw-pointer-candidates.json,inventory-default48.py,default48-inventory.json,
default48-fields-independent.json,windows-tests-build.{jsonl,log},
windows-original-result.json,windows-original-europe/{default48.json,result.json}}.
Source-only closure leaves EUR e28-d27/23files/22resources and USAe8-d7unchanged.
Managed publication/runtime ownership/lifecycle/ordinary scene/actualCLI for
this template were subsequently completed below. Four alternate192bytes and their ROM pointer remain
unowned. New Linux/USA/native Windows/broader TODO remain pending; no performance/
space campaign or AndroidPort change.


## Managed and direct default constructor template

EUR e29-d28 adds default-constructor-template.json /
gameplay.default-constructor-template, format default-constructor-template-v1-json,
with no invented semantic owner dependency. All24files/23resources authenticate
before transactional activation; all22prior decoded files/e28generations remain
unchanged. A2MiB read guard bounds malformed input rather than a space target.
Typed header/argument/full-halfword/flag/tail bytes merge previous metadata2
ownership at crossings. Original ROM/IWRAM copy, signed-ID/selector/live argument/
ORflag patches, mode and alternate selection, allocation work, clock/save/native
ABI remain; counters are not serialized. The diagnostic patched helper is not
used to shortcut guest execution.

Initial Windows21352compile caught a stale two-element thread-local macro
counter alongside the new five-field counters; corrected, failed logs retained.
Corrected55456Windows build is warning-free. Wine5227two focused checks pass
publication interruption/create/reuse/repair/move/e28retention, coherent header/
opaque/flag/tail/source/spurious dependency/path/role transactional rejection and
unavailable-copy Load/Undo/backup/restart.16sampled original/interpreter/native
constructor prefixes include real copied IWRAM helper blocks and all48rawbytes
altered; complete states/clocks match. Eight alternate/rejected paths read0new
source bytes. Compiled header/argument/halfword/flag/tail use is39/21/272/16/32B;
2319instructions/1061dispatches are coverage only. Allbytes/edges/widths/mirrors/
real-BIOS bus/CpuSet/FastSet/DMA4B and a narrow crossing with2oldmetadata2/
2newdefault48typed bytes pass. Source271+30proof stays closed. Allocation/live
unit tail remains original, not a whole-function ABI proof; four alternate192B/
ROMpointer/following240B remain unowned.

Warning-free production83840build restores the canonical executable. Actual
WindowsCLI33995prepares/reuses e29without dataset writes from unrelated cwd and
replays the retained397frame Pub entry with old native cache. New-family use
is96B:10header/6argument/68halfword/4flag/8tail. One397frame Wine63615pair
matches every complete state/clock, central/wide framebuffer, OAM, dispatch and
mixed/PSG/FIFO/HLEaudio stream with those same96typed bytes. The final Pub image
is inspected. This retained scene/input is justified by the newly migrated48B
family and independent positive gate; older graphics/text/metadata2acceptance
is not reopened. No negative locator, RAM edit, new recording or persisted
save write was needed; no source/native/lifecycle oracle was repeated.

Evidence:target/rom-data-default48/{windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json},
windows-managed-tests-build.{jsonl,log},windows-initial-failed-managed-tests-build.*,
windows-build.json,windows-cli-{processes,no-write,summary}.json,
windows-scene-result.json,windows-pub-default48-full-state-audio.log,pub.png}.
Original inputs/e28data/candidates/cache/loader/canonical remain protected; CLI
26file-set/hash/mtime guards pass. New Linux/USA/native Windows and broader
maps/gameplay/audio/GUI/archive/mod remain pending; no performance/space campaign
or AndroidPort change.


## Next rooted constructor sources

Static inventory now separates four alternate constructor records at
6eca78..6ecb38/192B and their4Bpointer70cd58..70cd5c,196Btotal. Checked
127E1A→127E38loads header70cd54; LDR+4at127E28selects the base. Gatedu8IDs
20..23and original48byte indexing/copy bound the four records without owning
the neighboring header. All byte/halfword fields reconstruct independently,
with no e29overlap. Original CCF9C..CD046reads five equipment halfwords08..10
through item properties6/3; all20references fit actual parsed376item owners.
Byte01values104..107remain structural, with no new semantic-owner assertion.

Evidence:target/rom-data-constructor-alternates/{inventory-constructor-alternates.py,
constructor-alternates-inventory.json,constructor-alternates-records-independent.json,
template-consumer-0ccf9c.txt}. The private inventory's misplaced CD034LDRHassertion
was corrected toCD032before output/build; static checks pass. Source model/oracle were subsequently completed below; no managed resource or
runtime projection yet at this boundary. Current EUR e29-d28/
24files/23resources and USAe8-d7stay unchanged. Next is the reduced source-only
proof for these four records; closed default271+30/native16/397scene proofs
are not reopened. New Linux/USA/native Windows remain pending; no metrics.


## Typed constructor alternates source proof

Strict `constructor_alternates::{Record,Alternates,Catalog}` preserves all four
IDs20..23, their fixed source offsets and full byte/halfword fields, plus parsed
base pointer70cd58. Two disjoint ranges own192record bytes and4pointer bytes.
The first five halfwords of each record validate against actual parsed376item
owners. Source-offset/count/order/ID/fixed-array/JSON/coherent-edit guards retain
all196bytes. Byte01meaning and neighboring header ownership remain unclaimed.

Warning-free Windows39935and one Wine61563source oracle pass24real four-ID
copy/live-patch cases coveringu8truncation, selector0/1/2/255and flag/mode edges.
Eight isolated synthetic records retain high bits, unused fields, valid high
item IDs and preexisting ORflags; they fail source authentication and are never
published. Existing original initialization executes10instructions to install
the real IWRAMcopy helper; original constructor127DC4→127EB0keeps its scratch/
caller frame and live incoming arguments. Outer RAM guards pass.5560instructions/
137PCs are coverage only; allocation/live-unit tails remain unclaimed. Closed
default271+30/native16/397scene acceptance was not repeated. All32protected
original/e29/item-owner/candidate/cache/loader/canonical/source files stay intact;
no build/test failure. HEAD advanced externally toe180772during this unit,
committing prior e29content without changing this source scope; no agent commit.

Evidence:target/rom-data-constructor-alternates/{windows-tests-build.{jsonl,log},
windows-original-result.json,windows-original-europe/{constructor-alternates.json,
result.json}}. Managed preparation, direct typed pointer/record ownership,
lifecycle and positive ordinary scene/actualCLI were subsequently completed below; EUR e29-d28/
24files/23resources and USAe8-d7unchanged. New Linux/USA/native Windows and the
rest of the TODO remain pending; no performance/space campaign/AndroidPort change.


## Managed and direct constructor alternates

EUR e30-d29 adds constructor-alternate-templates.json /
gameplay.constructor-alternate-templates, format constructor-alternate-templates-v1-json,
with actual parsed Items dependency for all20equipment references. All25files/
24resources authenticate before transactional activation; all23previous decoded
files/e29generations remain unchanged. A2MiB read guard bounds malformed input,
not an extracted-space target. Typed4Bbase pointer and192Brecord bytes project
through pages6ec/70c, preserving ID/order/offsets and all header/argument/full-
halfword/flag/tail fields. Per-record masks/counters are nonserialized. Original
ROM/IWRAMcopy, pointer/index/mode selection, live patches, allocation work,
clock/save/native ABI remain; no guest routine or fallback is replaced.

Initial Windows89684build is warning-free; pre-Wine review corrects an inherited
zero-use guard direction for the new family and adds an old-default positive
coexistence check. Corrected Windows61725and production92748builds are warning-
free; no compiler/runtime failure. Wine39423two focused checks pass publication
interruption/create/reuse/repair/move/e29retention, coherent header/opaque/flags/
tail/byte01swap/pointer/source/dependency/path/both-source-role transactional
rejection, parsed item bounds and unavailable-copy Load/Undo/backup/restart.
14sampled original/interpreter/native paths include real IWRAMcopy blocks and
all196rawbytes altered during guest execution; complete states/clocks match.
Assertions that read raw records run only after execution stops and spans are
restored. All four records are positively typed(mask15); compiled pointer/
header/argument/halfword/flag/tail use is36/45/27/306/18/36B. Five default or
rejected paths read0newB; old default ownership remains positive.2151instructions/
979dispatches are coverage only. All196bytes/edges/record boundaries/widths/
mirrors/real-BIOS bus, both source spans in CpuSet/FastSet and DMA4B each pass.
Raw-header/pointer and final-record/following-source words each preserve2typed
and2rawbytes. Source24+8/default271+30/native16/397proofs stay closed.

## Ordinary alternate-record use and CLI

Production92748restores the canonical executable. Actual WindowsCLI52141creates/
reuses e30without dataset writes from an unrelated cwd and uses the old native
cache. The retained3000frame clean-boot input reaches the school courtyard but
reads0newbytes; it is a coverage-negative locator, with no full pair or timing.
Local text lookup for metadata52rows104/105yields Judge and106Judgemaster; this
is scene-discovery evidence without renaming the structural file fields.
Retained worldmap hover/A200plus A500/A900/A1300reaches a Lutia battle-map laws
NOTICE at1700, still0newbytes; this negative locator also remains closed.

Ordinary A1800/A2100/A2400/A2700and Start3000/A3300advance the NOTICE/deployment.
Actual CLI26234and one3600frame Wine68173pair pass with45newbytes:4pointer/
6header/3argument/28halfword/2flag/2tail, record mask1(ID20only). Every complete
state/clock, central/wide framebuffer, OAM, dispatch and mixed/PSG/FIFO/HLEaudio
sample matches. The final Lutia battle image is inspected. This ordinary proof
covers the observed direct pointer/field reads; it does not claim every48B or
the whole constructor runs in that scene. All four records/full-copy behavior
remain targeted-only. Reused input/snapshot are justified by the new196Bfamily
and separate positive gate; no direct RAM edit, new recording, persisted save
write or old source/native/lifecycle acceptance repeat. No full pair is run on
negative locators. Existing shared scene tooling supports both cleanboot and
snapshots, so no additional fixture or oracle feature is added.

Evidence:target/rom-data-constructor-alternates/{windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json},
windows-managed-tests-build.{jsonl,log},windows-managed-tests-pre-guard-review-build.*,
windows-build.json,windows-cli-{processes,no-write,summary,engage-battle,deploy-start}.json,
scene-class-label-locator.json,windows-scene-result.json,
windows-deploy-constructor-alternates-full-state-audio.log,deploy-start.png}.
Protected originals/e29/item-owner/candidates/cache/loader/canonical and CLI
27file-set/hash/mtime guards pass. HEAD advanced externally toe180772during the
source unit; unrelated user todo2.md additions remain untouched. New Linux/USA/
native Windows and broader maps/gameplay/audio/GUI/archive/mod remain pending;
no performance/space campaign or AndroidPort change.


## Next bounded fourteen-byte records

Static discovery separates physical6e6f6c..6e7482/1302Binto93fourteen-byte
records with logical IDs2..94. Original getters use biased base6e6f50, rooted
by CD05C→CD07Cand ten other selected literals. CBAD4routes nonnull liveunit+4>1
to these records; IDs0/1keep their original normal job/property branch. A separate
12Bindexed source at6e7484is independently rooted by13762E→137640; only whole
14Brecords before it are owned, leaving two zero bytes unowned. Global caller
upper bounds and constructorID0remain unproved; no fallback is invented.

Fields preserve bytes00..03, full halfwords04/06, packed08..0a, byte0b and bytes
0c/0d. CF144/180return halfwords4/6, CF1BCbyte11and CF1F0byte12foru8argument1or
byte13otherwise. CF08Cretains original packed palette bank/selector lookup/copy.
All186byte01/02values fit parsed116metadata52rows, but that range alone is not
semantic owner proof forbyte01. Original initializer copies byte02to liveunit+7
when descriptor override01is zero; this supports the byte02job link. All1302B
reconstruct independently without overlap with e30resources.

The earlier6e6dbcroot hypothesis was rejected: its reader uses4Bindexing,
and6e6ee4is also separate. Supposed14Baliases6e7484/6e78d4actually have12Bstride.
Evidence:target/rom-data-metadata14/{reader-*.txt,readers-*.txt,
predicate-0cbab0.txt,inventory-metadata14.py,metadata14-inventory.json,
metadata14-records-independent.json}. Model/source oracle were subsequently completed below; managed/runtime remain
next at this boundary, EUR e30-d29/25files/24resources and USAe8-d7unchanged. No new
build/test or closed acceptance repeat; newLinux/USA/nativeWindows and other
families remain pending, no metrics/space work.


## Typed fourteen-byte records source proof

For character expansion, a EUR probe redirects the eleven
authenticated metadata14 literals to a temporary extension containing the
original rows and two synthetic rows at IDs 95 and 96. Five original getter
results remain correct for IDs 2 and 94 and read the synthetic values for 95
and 96. The original constructor reaches its existing prefix boundary for
both synthetic IDs, with and without a descriptor job override; checked memory
guards remain intact. This is a bounded proof of those access paths, not a
published character format, proof of all readers or an expanded save format.
The getter cases also pass with the existing native translation and interpreter
fallback (34 native block dispatches); native construction was not tested.
An aligned EUR ROM search and local Thumb disassembly also found three more
uses of the same biased table pointer outside the original eleven slots:
`08073C3A` indexes palette fields, `0808AAB8` indexes job byte 2, and
`0812983A` indexes portrait bytes 11 and 12. Their instruction-to-literal
links and original values were checked, and interpreter paths entered with
seeded conditions read the expected fields for IDs 2, 94, 95 and 96 when all
14 slots are redirected. The portrait path's unsigned byte check accepts IDs
2–128; tests cover the adjacent boundary values 1, 2, 128 and 129. The probe
does not establish actual scene reachability or complete routines. In a separate
Linux harness, fresh machines for IDs 2, 94, 95 and 96 executed the translated
palette and job paths, with callbacks observing both redirected literal loads
and indexed byte reads, plus the job store
(`char-table-callback-isolation-g_ghfh5f`). This does not cover the native
portrait path, event-adjacent interpreter fallback or a complete game scene;
those remain separate requirements for a distributable mod.
The integrated regression also passed with the same fresh-machine callback
observations (`char-table-native-isolated-wnw8bc41`).
`Metadata14::build_relocated` now constructs that layout from an authenticated
EUR dataset and explicit edited/new rows, allowing other extension allocations
to precede it. Its bounds, sparse gaps, preserved original edits and pointer
segments passed synthetic tests; the existing EUR reader probe passed using the
builder (`char-table-builder-qbbodft8`). The builder is not yet a mod format or
an identity/save solution.
See the [character expansion checklist](development/CHARACTER_RACE_EXPANSION_TODO.md#char-1-new-character-definitions).

Strict `metadata14::{Metadata14,Record,Catalog}` separates biased address6e6f50
from physical6e6f6c..6e7482, retaining93records/1302B/logicalIDs2..94and every
byte/full-halfword/packed field. Byte02validates against actual parsed116metadata52
job owners. Byte01has no proven semantic owner: a synthetic value250or255is
structurally accepted but fails source authentication. IDs0/1/95plus and the
2Btrailing gap are not owned; diagnostic recordNone never becomes a guest fallback.

Warning-free Windows18151and one Wine66692oracle pass504real cases:471getter
calls over all93IDs and u8argument truncation,22packed-palette cases across live
books0/1/2/default3and11initializer prefixes. Getter results preserve unsigned
u16/u8values. Palette tests observe the original source returned byCF5DC, verify
original32Bcopy/destination bank/512Bguards and keep the live book byte02002fc2.
No palette payload ownership is inferred. Initialization stops atCD0B6after the
original CCF9Cprefix, checking byte02fallback/descriptor overrides/live auxiliary
byte/flags/264Bunit contents and retained mid-function frame, not allocation tails.

13isolated synthetic cases preserve highu16/u8fields, bank15, unused bytes,
unprovedbyte01and a valid highjob selector. StrictJSON/fixedarray/bias/ID/order/
count/source/coherent-edit/byte02owner/callee/scratch/descriptor/unit/palette/
outer-RAM guards pass; synthetic records unauthenticated/unpublished.23627guest
instructions/380PCs and10original helper-init instructions are coverage only.
All33protected original/e30/metadata52owner/candidate/cache/loader/canonical/source
fixtures remain unchanged; no build/runtimefailure or old acceptance repeat.
HEAD2d66955advanced externally during this unit, committing prior e30/cleanup/
user-doc changes; inspected/preserved without agent commit.

Evidence:target/rom-data-metadata14/{windows-tests-build.{jsonl,log},
windows-original-result.json,windows-original-europe/{metadata14.json,result.json}}.
Managed publication/direct CPU-DMA-native ownership/lifecycle/positive ordinary
scene/actualCLI were subsequently completed below; this source-only boundary
retained EUR e30-d29/25files/24resources and USAe8-d7.
Normal live job/property branches, global caller bounds, neighboring families,
newLinux/USA/nativeWindows and the broader TODO remain pending. No performance/
space campaign or AndroidPort change.

## Managed and direct fourteen-byte special-unit metadata

EUR `v1/e31-d30` adds `linked-metadata14.json`, resource
`gameplay.linked-metadata14`, format `linked-metadata14-v1-json`. All 26 files /
25 resources authenticate together; all 24 earlier decoded files and e30
generations are retained. The declared dependency is the actual parsed
`gameplay.linked-metadata52` owner for byte02. Byte01 remains unconstrained by
that dependency. USA retains e8-d7. The 2 MiB file limit guards malformed input;
this change does not enforce a performance or extraction-space target.

Typed fields serve exactly 1,302 bytes at 6e6f6c..6e7482 through CPU, compiled
native, DMA and SWI reads on pages 6e6/6e7. Reads crossing a source boundary
merge typed and original bytes; IDs0/1, the following two-byte gap and higher
indices retain their existing sources. Nonserialized field counters and two
64-bit record masks distinguish positive use of these 93 records. Original
getter routing, live palette books and 32-byte copies, descriptor overrides,
initialization/allocation, guest clock and save/native ABI remain active.

The warning-free Windows test build and two Wine checks (75387) pass managed
publication interruption/create/reuse/repair/move, e30 retention, coherent
field/source/dependency/path/role edits, parsed byte02 owner validation and
transactional attachment. With the dataset copy made unavailable, Load/Undo,
backup restoration and restart retain the in-memory resources. Byte01=255 is
structurally valid but cannot authenticate as original data.

37 original/interpreter/compiled paths with all 1,302 raw source bytes altered
match complete states and clocks. IDs2/20/28/94 consume compiled byte/halfword/
packed/tail fields (13/12/35/9 bytes); two normal-ID0/1 paths consume no new
source bytes. All bytes, record-mask boundary, edges, widths, mirrors, real-BIOS
bus, CpuSet/FastSet, cross-record DMA and typed/raw padding crossings pass.
4,793 instructions and 2,502 dispatches describe coverage only. The source
504+13 oracle and earlier runtime acceptance remain closed and were not repeated.

Production build7465 is warning-free and restores the canonical executable.
ActualCLI9489 creates and reuses the dataset without file/hash/mtime changes,
then replays the retained 397-frame Pub transition with the old native cache
from an unrelated working directory. It reads 27 new bytes from two records:
4 byte fields, 8 halfword bytes, 12 packed bytes and 3 tail bytes. The final Pub
image is inspected. One Wine24398 pair matches every complete state/clock,
central and wide image, OAM, dispatch and mixed/PSG/FIFO/HLE audio stream with
the same positive source counters. No additional scene locator is needed.

Evidence: `target/rom-data-metadata14/` contains windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json}, windows-build.json,
windows-cli-{processes,no-write,summary}.json, windows-scene-result.json,
windows-pub-metadata14-full-state-audio.log and pub.png. Protected originals,
e30 data, source proof, snapshots, input, cache, loader and canonical executable
are retained. Global caller bounds, byte01 semantic meaning, palette payloads,
allocation tails, adjacent families and broader TODO coverage remain open.
New Linux/USA/native Windows checks are pending; no performance, space or
AndroidPort work is included.

## Indexed twelve-byte packed pair source contract

Two distinct indexed banks occupy 6e7484..6e78d4 (92 rows / 1,104 bytes) and
6e78d4..6e7994 (16 rows / 192 bytes). Original literals13762e→137640 and
137652→137664, both original multiply-by-12 paths and shared reader135a1c
establish the contract. The following independent root1377a2→1377b0 points to
6e7994 and is excluded. All 1,296 bytes reconstruct without e31 overlap.
These are separate from the earlier fourteen-byte special-unit source.

Each row stores 48 two-bit values. The strict `metadata12` model keeps twelve
groups of four values (0–3), IDs, offsets, bank order and counts of 92 and 16.
The [reaction readers](#reaction-status-masks-eur) give the second bank's
two bits distinct roles. Their loops visit slots 0–43. Stored pairs 44–47
retain every bit. Original code chooses the low
bit when the mode's low byte is zero and the high bit for any other low byte.
Rows use the full32-bit input and slots retain signed/wrapping shift arithmetic;
there is no local row/slot bound. A diagnostic None never supplies a guest
return value or changes original access outside the catalog.

One reduced Wine88437 source oracle passes 1,640 real calls over every row,
boundary slots and all48pairs in first/last rows, plus ten raw outside/wrapping
calls: next-bank/global-source reads, row256 distinct from row0, large row wrap,
negative slot and slot48. 384 isolated synthetic calls cover all pair values,
high bits and mode0/0x101/0xff/0x100. Every call observes the exact original
byte address/one LDRB and checks return value, callee, stack and outer RAM.
Strict JSON/fixed shapes/pair range/order/count/ID/source/coherent edits pass.
Synthetic sources fail authentication and remain unpublished. 75,515 guest
instructions / 54 PCs describe coverage only.

Initial Windows99149 compile exposed test setup field/type errors; these are
corrected and the22815build is warning-free. Wine has no failure. All34protected
ROM/e31/candidate/cache/loader/canonical/sourcefixture hashes remain unchanged;
no earlier source/runtime/scene proof was repeated. Evidence lives in
`target/rom-data-metadata12/`: metadata12-inventory.json, independent records,
bounded reader/caller disassembly, windows-initial-failed-tests-build.*,
windows-tests-build.*, windows-original-result.json and
windows-original-europe/{metadata12.json,result.json}.

At this source-only boundary managed EUR e31-d30 / 26 files / 25 resources and
USAe8-d7 remain unchanged. Managed publication, direct CPU/DMA/native ownership,
lifecycle and positive ordinary use were subsequently completed below. Global caller row bounds,
meaning of pair values, the separately rooted global bit source, newLinux/USA/
nativeWindows and wider gameplay/maps/audio/mod phases remain open. No
performance, space or AndroidPort work is included.

## Managed and direct twelve-byte packed pair banks

EUR `v1/e32-d31` publishes `linked-metadata12.json`, resource
`gameplay.linked-metadata12`, format `linked-metadata12-v1-json`. All27files /
26resources authenticate together. Both source roles retain exact1104/192-byte
bank extents; every earlier25decoded file and e31 generation stays unchanged.
The original semantic owner of these flags is unproved, so no foreign-key
dependency is invented. USA retains e8-d7. Parsing limits guard malformed input;
no extraction-space or performance target is measured.

Typed bytes from the 48two-bit fields in each row serve original CPU/native,
SWI and DMA reads on page6e7. Cross-bank words combine both banks; outside
bytes retain existing owners/ROM. Nonserialized bank counters and two64-bit
record masks gate the108records. Full32row, signed/wrapping slot, low8mode,
original routines, clock and save/native ABI remain active. Diagnostic None
never replaces a guest read or return value.

Warning-free Windows36670 and two Wine22271 checks pass publication failure,
create/reuse/repair/move/e31 retention, coherent pair and unused-tail edits,
source/dependency/path/both-role guards, transactional attachment and unavailable
copy Load/Undo/backup/restart.49original/interpreter/compiled paths with all
1296raw bytes altered match complete states/clocks. Four records are positive;
compiled primary/secondary reads are23/22bytes. Three outside paths use0new
bytes; full32, wrapping and next-bank accesses retain their original behavior.
All1296bytes/edges/mask boundaries/widths/mirrors/real-BIOS, both-bank CpuSet/
FastSet and cross-bank4typed/trailing-global2typed2raw DMA checks pass.
1828instructions/153dispatches describe coverage only. Only a comment and
injected-error wording were cleaned after compiling the test; assertions and
production behavior were unchanged. The source1640+10+384 and e31 acceptance
were not repeated.

Windows94316 production build is warning-free and restores the canonical
executable. ActualCLI prepares/reuses e32 without managed-file/hash/mtime changes,
then uses the existing native cache from an unrelated working directory.
The positive ordinary sample is 2200-frame Echo Grass confirmation: ROM_DATA_METADATA12_SCENE frames=2200 bus_reads=44 source_bytes=44 records_used=1 primary_bytes=44 secondary_bytes=0.
One Wine pair matches every complete state/clock, central-wide image, OAM,
dispatch and mixed/PSG/FIFO/HLE audio stream with the same counters; the final
image is inspected. Pub397, Lutia deployment3600 and the earlier3530enemy-movement replay are
coverage-negative and retained without full pairs. Bounded original action
callers guide menu navigation from a retained frame12006baseline snapshot,
avoiding3530prefix repeats. Its serialized separate-UI setting overrides the
pre-load locator environment; existing BG-layer diagnostics expose Steal and
Item menus without changing runtime code. EchoGrass1200reaches Do it/Cancel,
so it is a pre-effect locator. One extra physical A1300commits the action and
makes the2200sequence positive. No RAM/snapshot edit or new fixture is needed;
the old rejected ROM-seed experiment is not reopened when reusing its baseline.
Ordinary coverage is44primary-byte reads/one record/0secondary; the secondary
bank remains targeted-only.

Evidence: `target/rom-data-metadata12/` contains windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json}, windows-build.json,
windows-cli-*.json, windows-scene-result.json and the full-state/audio log.
Protected ROM/e31/sourceproof/fixtures/input/cache/loader/canonical/candidates
remain unchanged. Global caller bounds, flag semantics and the separately rooted
global bank remain unclaimed. NewLinux/USA/nativeWindows, other gameplay/maps/
audio/GUI/archive/mod coverage remain pending; no performance, space or
AndroidPort work is included.

## Global packed pair flags source proof

The original13779c wrapper roots6e7994 through1377a2→1377b0 and discards its
incoming r0: there is no row stride. Its only direct caller1377e0 belongs to
the1377b4 live-RAM mask loop over slots0..43, mode0. This proves the minimum
44two-bit fields / 11bytes at6e7994..6e799f. The independent next root6e79a2
(D2DB0→D2F20, original byte-pair reads) leaves three zero bytes unowned.
No12-byte shape, extra slots or padding ownership is inferred from adjacency.

`global_pair_flags::{GlobalPairFlags,Catalog}` keeps eleven fixed groups of
four values0..3, exact source offset and every stored bit. Diagnostic flags
accept slots0..43 and retain u8mode selection; original signed/wrapping slot
arithmetic and raw adjacent accesses remain guest code. High-mode direct
wrapper behavior is proved; ordinary callers' high-mode use is unclaimed.
The live-mask filter scans only set RAM bits, exits at the first false low
flag and accepts an empty mask. High live-mask tail bits beyond43 are ignored.

Warning-free Windows91155 and one Wine35647 oracle pass102real cases,10raw
outside/wrapping cases and91isolated synthetic cases. These cover all44fields/
bothbits, u8mode, ignoredr0, live empty/all/sparse/tail-only/single masks, source
padding/next-root/negative slot/wrap, high bits, full44scan and early rejection.
Exact source-load address sequences/return values, callee/stack/liveRAM guards,
strictJSON/fixedgroups/pairrange/offset/source/coherent edits pass. Synthetic
sources fail authentication and remain unpublished.13601instructions/70PCs
are coverage only; there is no build or Wine failure or old oracle repeat.

Evidence: `target/rom-data-global-pair-flags/` contains bounded reader/next-root
disassembly, global-pair-flags-inventory.json, independent fields,
windows-tests-build.*, windows-original-result.json and
windows-original-europe/{global-pair-flags.json,result.json}. Protected ROM/e32/
candidate/cache/loader/canonical/sourcefixtures remain unchanged. At this
source-only boundary EUR e32-d31 /27files/26resources and USAe8-d7 are unchanged.
Managed publication/direct CPU-DMA-native/lifecycle were subsequently completed
below; positive ordinary global use remains pending. Three adjacent bytes, semantic labels, other callers/conditions and new
Linux/USA/nativeWindows checks remain open; no performance/space/AndroidPort work.

## Managed and direct global packed pair flags

EUR `v1/e33-d32` adds `global-pair-flags.json`, resource
`gameplay.global-pair-flags`, format `global-pair-flags-v1-json`. All28files /
27resources authenticate together; all26earlier decoded files/e32 generations
remain unchanged. The exact11Bsource and44two-bit fields retain their single
root and original live-mask filter; no semantic dependency, row stride or
ownership of the following three bytes is invented. USA retains e8-d7.

Typed source bytes serve CPU/native/SWI/DMA reads on page6e7, merging prior
metadata12ownership and raw tail bytes. Nonserialized source counters/11-bit
byte-position mask distinguish new global use. Original ignoredr0, signed-
wrapping slot, low8mode, live RAM-mask/earlyexit, clock and save/nativeABI remain.
A byte mask observes source-byte positions, not which bit-pair a caller selected.

Warning-free Windows61276 and two Wine84782 checks pass publication interruption,
create/reuse/repair/move/e32retention, coherent pair/tail/sourceoffset/hash/
unexpecteddependency/path/role edits, transactional attachment and unavailable
copy Load/Undo/backup/restart.28original/interpreter/compiled paths with all11raw
bytes altered match complete states/clocks;17compiled byte reads/mask1059prove
new use. Eight outside paths use0new bytes. All11B/edges/widths/mirrors/real-BIOS,
prior2metadata12+2global typed crossing with both raw sides altered, CpuSet and
FastSet exact11typed bytes and DMA3typed1raw/1typed3raw pass.3076instructions /
231dispatches describe coverage only. Source102+10+91/e32proofs were not repeated.

Windows73677 production is warning-free and restores the canonical executable.
ActualCLI13165 creates/reuses e33 without managed-file/hash/mtime changes, using
the old native cache from an unrelated working directory. Its only new-global
ordinary locator reuses2200EchoGrass:0global bytes/mask0, while metadata12still
reads44bytes, confirming the action executes. This is coverage-negative; no
full pair is run on it. Bounded original131db8..131de8gates the global filter
behind nonzero descriptor halfword4 and liveunit+e8mask. A positive ordinary
scene and corresponding full-state/image/audio pair remain pending; further
selection needs concrete evidence of those conditions. High-mode ordinary
use also remains unclaimed.

Evidence: `target/rom-data-global-pair-flags/` contains windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json}, windows-build.json,
windows-cli-{processes,no-write,summary}.json and caller-131d8c.txt. Protected ROM,
e32/sourceproof/fixtures/input/cache/loader/canonical/candidates are retained.
Three adjacent bytes, semantics/other callers/conditions, newLinux/USA/nativeWindows
and wider graphics/text/maps/gameplay/audio/GUI/archive/mod coverage remain open.
No performance, space or AndroidPort work is included.

## Evaluation parameters source proof

The original D2DB0→D2F20 literal roots 6e79a2. Its score prefix D2DB0→D2E6A
uses seven divisor/weight pairs and two conditional bonus pairs, exactly18bytes
through6e79b4. The first quotient uses unsigned division and u8 truncation;
the remaining six use signed32 division by positive u8 divisors. Products and
sum retain32-bit wrap. The two bonuses inspect separate calls to the original
live predicate, comparing its low byte with1 and0 respectively; the first
byte of each bonus pair remains structural and unused by these branches.
Live unit attributes and original equipment/getter work are not cached here.

The full D2D44 function returns0..5; D483A calls it before the D4840 zero gate
and D4844 multiply-by-four threshold path. Literal D4846→D4888 supplies address
bias6e79c2. Active classes1..5 own five4-byte records at6e79c6..6e79da: one
threshold byte and three opaque bytes each. Class0 reads no threshold and calls
no RNG. The14-byte score gap and4-byte row0 remain unowned. The next independent
root6e79da (04B45C→04B49C, original*10pointer publication) corroborates separation.
Earlier whole32/24-byte gap assumptions are rejected;38owned bytes reconstruct
without overlap with e33. No actor/action name or foreign dependency is inferred.

The strict `evaluation_parameters` model keeps fixed7/2/5arrays, IDs, order,
offsets, all coefficient/bonus bytes and opaque tails. Its finite diagnostics
retain original arithmetic. A zero divisor yields diagnosticNone; the original
guest helper remains unchanged and its zero-divisor path is outside this proof.
Threshold comparison uses signed low16 draw modulo256, then a signed comparison
with the u8 threshold. Actual02868LCGupdates030034b0 and returns15bits, so negative
draws are tested only in isolated original-code suffixes with injected arguments.

Warning-free Windows60074 and one Wine42263 oracle pass132actual-source cases:
12live score prefixes,49arithmetic/12bonus fragments,39RNG/class0 prefixes and
20raw-draw suffixes.52mutated-source cases cover high divisors/weights, signed
values, u8 truncation/wrap, conditional arguments, thresholds0/255 and opaque
high bits. Exact source addresses, values, branches, original RNG state, register/
stack/liveunit/context guards and strictJSON/fixedshape/ID/order/offset/source/
coherent edits pass. Synthetic records fail authentication and are unpublished.
24147instructions/442PCs describe coverage only; no build/Winefailure or earlier
source/native/scene oracle repeat. All protected originals/e33/candidates/cache/
loader/canonical/source fixtures retain hashes.

Evidence: `target/rom-data-numeric-pairs/` contains the independent inventory,
records, bounded readers/calls/division/RNG/predicate/next-root disassembly,
windows-tests-build.*, windows-original-result.json and
windows-original-europe/{evaluation-parameters.json,result.json}. At this
source-only boundary EUR e33-d32/28files/27resources and USAe8-d7 are unchanged.
Managed publication/direct CPU-DMA-native/lifecycle/positive ordinary score use
were subsequently completed below; class1 threshold ordinary use is now verified in the acceptance prefix linked below. Classes2..5 remain targeted-only. Whole-function tails, semantic names/other consumers, unused gaps and new
Linux/USA/nativeWindows remain open; no performance/space/AndroidPort work.

## Managed and direct evaluation parameters

EUR `v1/e34-d33` adds `evaluation-parameters.json`, resource
`gameplay.evaluation-parameters`, format `evaluation-parameters-v1-json`.
All29files/28resources authenticate together; every27earlier decoded file and
e33generation remains unchanged. Both source roles preserve18score and20threshold
bytes with exact IDs/order/offsets. No semantic foreign dependency is inferred.
The14-byte score gap/4-byte row0 stay unowned. USA retains e8-d7. Parsing limits
bound malformed input; no extraction-space or performance target is measured.

Typed bytes serve original CPU/native/SWI/DMA reads on page6e7, merging raw
bytes at all four boundaries. Nonserialized divisor/weight/bonus/opaque/threshold
counters and a five-class mask distinguish new use. Original live producers,
unsigned-u8 first quotient, six signed32 divisions, wrapping score, conditional
low8predicates, RNG/signed-low16 threshold comparison, clock and save/nativeABI
remain active. Diagnostic scoreNone for a zero divisor supplies no guest fallback;
that helper edge remains unclaimed, with the guest routine unchanged.

Initial Windows51951compilation succeeds with an unused-model import warning,
which the strict wrapper rejects. Pre-Wine review also replaces isolated native
fragments whose stop addresses overlap the complete score trace with27complete
score/shared-threshold prefixes. Corrected68404build is warning-free; the source
132+52oracle already proves isolated arithmetic/bonus fragments and is not rerun.
Wine32104two checks pass publication interruption/create/reuse/repair/move/e33
retention, coherent divisor/weight/unused-bonus/opaque-threshold/source/dependency/
path/both-role guards, transactional attachment and unavailable-copy Load/Undo/
backup/restart. No Wine failure occurs.

27original/interpreter/compiled prefixes with all38raw bytes altered match
complete states/clocks. Compiled reads consume82divisor/84weight/12bonus/
14threshold bytes and0opaque bytes; thresholdmask31covers all five classes.
Class0 consumes no new bytes. All38bytes/edges/widths/mirrors/real-BIOS, four
typed/raw word crossings, both-source CpuSet/FastSet (18/20typed bytes) and
2typed2raw DMA checks pass. All18gap/row0bytes remain raw without new counters.
13068instructions/342dispatches describe coverage only. Unused fields retain
exact bytes through typed all-byte tests, not invented original field reads.

Warning-free Windows87827production restores the canonical executable.
ActualCLI7961creates and reuses e34without managed-file/hash/mtime changes,
then uses the old native cache from an unrelated working directory. Bounded
063768→D2D44candidate evaluation justifies the retained1840Pubmission input.
The first sample is positive:15score reads,7divisors/7weights/1bonus,0opaque/
threshold bytes and thresholdmask0. One Wine71943pair matches every complete
state/clock, central-wide image, OAM, dispatch and mixed/PSG/FIFO/HLE audio
stream with those counters. The final Pub background is inspected; separated
panels do not independently establish selected-unit or completed-mission state.
That score pair reads no thresholds. The later short acceptance proof below
closes class1 ordinary use. No negative scene locator, new fixture, directRAMedit,
persisted save write or old source/e28/e33acceptance repeat.

Evidence: `target/rom-data-numeric-pairs/` contains windows-initial-warning-managed-
tests-build.*, windows-managed-tests-build.*, windows-managed-results.json,
windows-managed-europe/{managed-result.json,native-result.json}, windows-build.json,
windows-cli-{processes,no-write,summary}.json, windows-scene-result.json,
windows-pub-evaluation-parameters-full-state-audio.log, pub-dispatch.png,
class-callers.json and caller-063724.txt. Protected originals/e33/sourceproof/
fixtures/input/cache/loader/canonical/candidates remain unchanged. Whole-function
tails, semantic labels/other consumers/unused gaps, the separate11Bglobal ordinary
condition gate, newLinux/USA/nativeWindows and broader gameplay/maps/audio/
GUI/archive/mod phases remain open. No performance, space or AndroidPort work.

## Next ten-byte progression and price records

Static discovery roots6e79da through CF68E→CF6D8,04B45C→04B49C and
04B4B2→04B4DC. Original multiply-by-ten publishes a selected ROM row through
0201F530; the default branch publishes row0. Normal index producer04B3E0..
04B416reads020021b4, increments only an old value at most98 and writes a value
at most99. This establishes100normal records/1000bytes through6e7dc2. The
candidate101st row is rejected as ownership evidence; twelve zero bytes before
the independent6e7dce root (0487F6→048868) remain unowned.01A5A6displays an
adjacent progress byte and does not establish the index bound. Invalid imported
states and out-of-range indices retain original raw access; no fallback is added.

Fields00..07are eight u8 deltas. Checked original callers04B56E/580/592/5A4/
5B6/5C8/5DA/5F0pass them through original04870c to live level/progress slots1..8
with flag bits2..256. That routine retains live growth, u8addition/wrap, carry,
level99cap and behavior for an already invalid old level. Specific skill names
and global initialization preconditions remain unproved. Field08is the discount
byte read by CF674 from the live index; byte09is structural and unused here.

The price reader uses the same6e0bd0base as actual parsed Items, truncates mode
tou8/itemtou16and gates discount on itembyte0c&8. Its live predicate can add10
to the discount with u8wrap. Original signed32 base*(100-discount)/100,
unsigned comparison with minimum price and final zero→1remain distinct. These
records store no item IDs or other proven foreign keys, so no owner dependency
is inferred merely from the consumer. Strict `ProgressionRewards`/`Record` now
preserves fixed IDs0..99/source offsets/eight delta bytes/discount08/opaque09.
Validation does not constrain deltas/discount to the values observed in this ROM.
`record` returns diagnostic None for unowned IDs without changing guest access.

Windows13783build is warning-free; one reduced Wine62460original-code oracle
passes362real cases:7default/indexed publisher prefixes,232original caller→
full04870cdelta helpers and123completeCF674prices. Every row participates;
all eight delta fields, original live growth/progress/carry/u8wrap/cap99/flags
and old99/255 behavior are checked. Prices use actual source-authenticated
parsed Items, original mode2..6mask lookup/item getter and live predicate, plus
u8mode/u16item truncation, ungated reads and raw outside indices100/255.
68isolated high-delta/opaque/discount/u8+10wrap/signed quotient/unsigned minimum/
zero cases pass. Synthetic copies remain unauthenticated/unpublished. Strict
JSON/fixed arrays/IDs/order/offset/coherent edits/all1000Broundtrip/callee/SP/
complete EWRAM and stack guards pass;64148instructions/404PCs are coverage only.
The arithmetic suffix stops before its epilogue and does not claim whole ABI.
Whole progression caller, semantic skill names, managed preparation/direct
consumption/positive ordinary use and newLinux/USA/nativeWindows remain pending.

All1000bytes reconstruct without overlap with e34. Evidence is under
`target/rom-data-metadata10/`: progression-rewards-inventory.json, independent
records, discovery.json and bounded selector/field/price/live-consumer/next-root
disassembly. Current EUR e34-d33/29files/28resources and USAe8-d7remain unchanged.
New source evidence: `windows-tests-build.{jsonl,log}`,
`windows-original-result.json`, `windows-original-europe/{progression-rewards,
result}.json`, source-final-summary.json and source-final-source-hashes.json.
All37protected ROM/e34dataset/cache/loader/canonical/candidate/source fixtures
remain unchanged; no old source/native/scene proof is repeated. External
HEADe634dd8committed earlier e34/static work; preserved without agent commit.
No performance/space campaign or AndroidPort change is included.


## Managed and direct progression rewards

EUR `v1/e35-d34` adds `progression-rewards.json`, resource
`gameplay.progression-rewards`:30files/29resources with all28prior decoded
files and the retained e34generation unchanged; USA remains e8-d7. Preparation,
bounded parsing, manifest/file/source-role authentication and immutable runtime
ownership bind the exact1000Brow fields. No item foreign-key dependency is added:
these records store no item IDs. Original index publication, live growth/level/
progress/flags, mode masks/item getter/predicate/prices, instructions, clock,
save/native ABI remain unchanged. Reads outside0..99and twelve trailing bytes
retain raw access. Typed views compose with earlier resources at shared edges.

Warning-free Windows84154build and Wine80590two focused checks pass. Managed
publication interruption/create/reuse/repair/move/e34retention, coherent edits
to delta/lastrow/discount/opaque/reordered records/source/dependency/path/role,
transactional owner/state preservation and unavailable-file Load/Undo/backup/
restart pass. All1000typed bytes and all100record-mask bits are verified.
27selected original/interpreter/native paths match complete states/clocks with
all1000raw source bytes altered: compiled17delta/4discount/0opaque bytes;
6publisher/ungated/outside paths use0newbytes. Original whole-price paths and
nonoverlapping delta fragments share safe exits; isolated arithmetic suffixes
from the closed source oracle are not added to that native object.
Allbytes/record boundaries/8-16-32bit widths/three mirrors/real-BIOS flag,
12unowned trailing bytes, crossing2old evaluation+2new progression bytes,
CpuSet/FastSet32typed bytes each and DMA2typed+2raw bytes pass.3792instructions/
96native dispatches are coverage only. Source362+68proof is closed, not repeated.

Evidence: `target/rom-data-metadata10/windows-managed-results.json` and
`windows-managed-europe/{managed-result,native-result}.json`. ActualCLI25924prepare/reuse/no-write/old-cache/unrelated-cwd checks pass;
all32managed files retain hashes/mtimes. First600frame town→Shop→Buy locator
reads7discount bytes/record4(mask16), with no delta/opaque reads. One Wine52469
full pair matches every complete state/clock/central-wide image/OAM/dispatch
and mixed/PSG/FIFO/HLE audio stream, with the same7typed discount bytes.
Final shop background is visually inspected; the separated inventory panel
is absent from the raw PPM, so item selection/transactions are not inferred
from that image. Delta use at this earlier600frame boundary is targeted-only; the later e36
1000frame dispatch completion below proves all8delta fields of row0. No negative locator, new
recording/RAM edit/persisted save write or old accepted proof is repeated.
Production33726build is warning-free and canonical binary restored by hash.
Evidence: windows-build.json, windows-cli-{processes,no-write,summary}.json,
windows-scene-result.json, windows-shop-progression-rewards-full-state-audio.log,
shop-buy.png and final-summary/final-source-hashes/final-protected.json in the
same ignored directory. All protected fixtures remain unchanged.
NewLinux/USA/nativeWindows,
whole progression caller/semantic names and the broader TODO remain pending.
No performance/space measurements or AndroidPort changes are included.


## Next progression gates and returned receipts

Static inventory bounds64records×12bytes at6e7dce..6e80ce (768B). Original
0487F6→048868roots the table; offset+=12/index0..63in0487c8establish its finite
extent. Independent D23E6→D24A8roots exactly6e80cefor another stride16consumer,
corroborating the exclusive end without owning any next-table bytes. The
12zero bytes between e35progression rewards and this source remain unowned;
none of the768bytes overlap existing e35resources.

Each record preserves byte00, little-endian halfword01assembled from bytes1/2,
byte03and eight u8requirements04..0b. Byte00currently equals the physical row
index but is not read by this consumer; do not use that observed equality to
normalize/drop it or select the received-bit index. Original0487c8reads a live
u64mask at02002c08, scans unmarked physical indices in ascending order and
compares each of eight live bytes020021b6+2*k(k0..7)unsigned against the minima.
The first comparison is separate from the following seven-step loop. First
eligible record sets its physical bit in the original mask through the original
145bd0u64shift helper, writes byte03to the caller output and returns halfword01.
A miss writes output0and returns0without marking. These results are distinct:
row63has zero requirements/return/output but still marks bit63 on success.
A scalar0is therefore insufficient to diagnose a miss.

Caller04B60Epasses its stack output byte, truncates/tests the returned halfword
and only enters047670when nonzero. That receiver retains its <=375and larger
encoded-value branches. All actual64returned values fit the source-authenticated
376Items (0..375), but their complete downstream receipt semantics/foreign-key
contract is not yet proved; keep the two-byte field structural. Specific skill/
reward names and whole receipt UI behavior remain unclaimed.

Exact EUR root/stride/count/field/load/store/mask/return/caller/next-root opcodes,
all768Broundtrip and no-e35overlap pass statically. Private inventory initially
compared a decoded BL ROM offset with a guest address; the address base was
corrected before producing its successful result. The earlier047678tail locator
is superseded by the true047670function entry. That inventory did not add a
model/build/runtime check; the source contract is now proved below. Managed/
runtime/ordinaryuse/newLinux/USA/nativeWindows remain pending, current
e35-d34/30files/29resources unchanged.
Evidence: `target/rom-data-progression-gates/{inventory.py,discovery.json,
progression-gates-inventory.json,progression-gates-independent.json,
consumer-0487c8.txt,result-consumer-047670.txt,next-root-0d23b0.txt,
next-0d2420.txt,static-summary.json,static-source-hashes.json}`. No performance/
space or AndroidPort work is included; e35source/native/600Shop checks stay closed.


## Progression gates source contract

Strict `ProgressionGates`/`Record` preserves64physical IDs/source offsets,
byte00, halfword01, byte03and fixed eight-byte requirements without constraining
byte00to its observed ID, minima to0..50or returned halfword to item IDs. The
finite diagnostic `Outcome` carries matched ID separately from returned value,
output byte and updated received mask. Original0487c8and its u64shift helper
remain responsible for guest state; no routine or event work is replaced.

Warning-free Windows75099and one Wine11775original full-function oracle pass:
80actual-source cases select every physical row at its exact eight minima,
fail below each dimension, exercise multiple eligible rows/physical ordering,
bits31/32/63/fullmask/levels0-255and distinguish zero-valued row63success from
miss.25isolated copies with unrelated high byte00/high u16receipts/output128-255/
unsigned128minima test above/equal/below and early failures; synthetic copies
remain unauthenticated/unpublished. All704used source bytes (eleven per row)
are read; all64unused byte00fields are preserved by the768Broundtrip and never
read by this original consumer. Strict JSON/fixed-array/count/ID/order/offset/
coherent-edit/source/hash guards and complete EWRAM (only received mask/output
changed), callee registers/SP/stack guards pass.121113instructions/132PCs are
coverage only. No downstream receipt UI/foreign-key/semantic skill claim.

Evidence: `target/rom-data-progression-gates/windows-tests-build.{jsonl,log}`,
`windows-original-result.json`, `windows-original-europe/{progression-gates,
result}.json`, source-final-summary.json and source-final-source-hashes.json.
All38protected ROM/e35dataset/cache/loader/canonical/candidate/source fixtures
remain unchanged. External HEAD4423b91committed prior e35work and this source
implementation during compilation; its diff is inspected/preserved without an
agent commit. New managed publication/direct reads/lifecycle/ordinaryuse and
Linux/USA/nativeWindows remain pending; no old accepted proof is repeated.


## Managed and direct progression gates

EUR `v1/e36-d35` adds `progression-gates.json`/`gameplay.progression-gates`:
31files/30resources, all29prior decoded files/e35generation retained; USAe8-d7
unchanged. Strict parsed immutable records/source-role/file/manifest checks bind
all768B, with fixed-page routing on6e7and6e8and typed requirements/return/output/
unused fields. Physical record-mask diagnostics cover all64bits. Original live
levels/mask/firsteligible/64bitshift/receipt caller/instructions/clock/save-native
ABI remain unchanged;12Bpreceding gap/nextroot at6e80ceremain raw. No invented
item/receipt foreign-key dependency or byte00-ID equality constraint is added.

Warning-free Windows68535and Wine97635two reduced checks pass. Publication
interruption/create/reuse/repair/move/e35retention, coherent requirement/return/
output/unused/lastrow/reorder/source/dependency/path/role tampering and failed
attach owner/state preservation pass. An unavailable-copy Load/Undo/backup/
restart retains owned resources; all768typed bytes/all64record bits are checked.
19original/interpreter/native full0487c8paths share the same return exit and
match complete states/clocks with768raw bytes altered. Compiled counters read
369requirement/18return/9output/0unused bytes;two fullmask paths read0newbytes,
two zero-valued successes still set the physical received bit. Allbytes/record
edges/8-16-32widths/mirrors/real-BIOS flag/bothpages/pagecrossing/12rawgap bytes
and oldreward2/newgate4typed coexistence pass. Cross-page CpuSet/FastSet read
32typed bytes each; DMA reads2typed+2raw.28874instructions/158native dispatches
are coverage only. Source80+25and earlier e35proof are closed, not repeated.

Evidence: `target/rom-data-progression-gates/windows-managed-results.json`,
`windows-managed-europe/{managed-result,native-result}.json` and
managed-final-summary.json/managed-final-source-hashes.json. Production and
ordinary scene05are now verified below. The original ordinary call04B60Eis gated by
04B5FC..04B606checking live0201f504&0x1feafter the eight delta calls; context
pointer0201f508and selected row pointer0201f530remain original. It must be
reached through normal gameplay, not a RAM edit or unrelated blind Shop/Pub
replay. Source/native proof does not establish ordinary receipt/UI behavior.
NewLinux/USA/nativeWindows/downstream receipt semantics/FK/other consumers and
wider TODO remain pending; no performance/space or AndroidPort work included.


## Ordinary progression gates dispatch completion

Windows65421productionbuild is warning-free and restores the canonical binary
by hash. ActualCLI70968create/reuse/no-write/unrelated-cwd and a one-frame
old-native-cache/battle-snapshot startup pass;33managed file hashes/mtimes stay
unchanged. That startup reads0newbytes and is compatibility-only. A read-only
retained-snapshot locator inspects174EURheaders/49checksum-verified representative
payloads: none has the needed newlevel flags. It includes old targeted and
rejected-candidate states and provides no ordinary acceptance. A1840prefix
rendering probe still lacks detached panels because snapshot DialogueState
restores separation after runc's environment setting; no product code is changed.

One isolated Wine/Xvfb/Vulkan GUI session follows normal gameplay. Mad Alchemist
requires10dispatch days/no items/jobs/skills; Sigmund is sent for600gil on day9.
Normal map travel through the western node/Nubswood reaches day19. An observed
encounter on the eastern route is avoided with normal Load of the new day9slot;
no ROM/RAM/snapshot payload is edited. New private UI slots2(day9accepted),
3(day18pre-return),4(day19MissionCleared) support this previously missing
criterion; the original copied slot1and all source fixtures remain unchanged.
The inspected GUI shows Mission Cleared/unit returned,3400gil/80AP/MythrilPick/
TerreRod and skill levels8,1,11,3,2,8,42,2→8,2,11,4,2,8,42,2. Only isolated
storage/config/test cartridge files may change; no personal save is written.
GUI counters read209new requirement bytes/8delta bytes/1evaluation threshold
(class1). This does not infer newly unlocked receipts: new return/output reads0.

First new1000frame CLI replay29523from day18slot3 is positive209requirements/
8deltas. One Wine57387full pair matches every complete state/clock/central-wide
image/OAM/dispatch/mixed-PSG-FIFO-HLEaudio stream with identical counts. New
record mask6155840078674362367shows observed unmarked-row tests, not all64ordinary
rows. e35delta ordinary use is now proved for row0/all8delta fields; earlier600
Shop/362+68source/27native proof is not repeated. e36return/output and all-record
success coverage remain targeted-only. The signing/fee sequence occurs before
slot3, so this pair reads0thresholds; its separate paired acceptance prefix is
now verified below. No fullpair runs on negative
coverage and no benchmark/profiling/performance/space measurement is performed.

The shared test executable was overwritten by parallel Debug-save work. Its
e36scene validator/ROM-data implementation is checked unchanged; the current
Windows test artifact is frozen as recomp-tests-scene.exe (9e5e6f0cfa4db6c9c4af8469
11e7012a6fef2fe29db859454709a4c351623e17) before this new full pair. It includes
that parallel compiled code; the normal9-slot format/loader used here is
unchanged. The e36production candidate is46c8cb78cadb9c7e2d7d41f236135afaee39ca8e6
05b89fc504eaec412daff1d. Source/native19proof remains on its original artifact;
no current binary is falsely identified as that earlier proof. External3ea9b61
commits e36source/runtime; other Debug-save source/docs/skill changes are
inspected/preserved without agent edits or commit. Normal-play host diagnostics
remain in GUI logs without performance interpretation; volume0is not an audible
quality test. NewLinux/USA/nativeWindows/whole receipt UI/FK/other consumers/
remaining TODO stay pending.

Evidence under `target/rom-data-progression-gates/`: windows-build.json,
windows-cli-{processes,no-write,summary,dispatch-original-ui,dispatch-completion}.json,
retained-state-locator.json, windows-dispatch/{commands,result,scene-inputs}.json
and inspected captures, dispatch-completion.input, scene-executable.json,
windows-scene-result.json, windows-dispatch-progression-gates-full-state-audio.log,
final-summary.json/final-protected.json/final-source-hashes.json. Private data
and states remain ignored and excluded from commits/packages.

## Ordinary evaluation threshold acceptance

One new normal Wine GUI checkpoint captures Mad Alchemist/Sigmund immediately
before Accept conditions Yes. The isolated normal9-slot menu saves slot2;
confirmation shows the600gil fee/funds7109, then the GUI closes0. Source ROM,
original states and copied slot1 retain their hashes; no ROM/RAM/state payload
or personal save is edited. This GUI stops at the fee dialogue and reads no
threshold: the observed boundary includes confirmation and fee acknowledgement,
not the Yes press alone.

The first400frame actualCLI70012from this checkpoint reads16evaluation bytes:
7divisors/7weights/1bonus/1threshold, thresholdmask1/class1, no opaque bytes.
One Wine96264pair matches all400complete states/clocks/central-wide images/OAM/
dispatch and every mixed/PSG/FIFO/HLE audio stream, with the same positive
threshold read. The normal Yes/fee sequence closes the class1 ordinary gap;
classes2..5, whole caller and downstream outcomes retain their earlier scopes.
No gate/reward use is inferred from this short scene.

Frozen e36production46c8cb78/test9e5e6f0c, e36dataset, native cache and loader
are reused without a build. Source132+52/native27/1840score and1000dispatch
completion proofs remain closed. Evidence in `target/rom-data-progression-gates/`:
windows-accept-threshold/{commands,result,scene-inputs}.json and inspected captures,
threshold-accept.input, threshold-scene-inputs.json, windows-cli-threshold-accept.json,
windows-threshold-scene-result.json and windows-threshold-accept-full-state-audio.log.
CLI33managed hashes/mtimes and all scene input hashes remain unchanged. NewLinux/
USA/nativeWindows remain pending; no performance/space/AndroidPort work.

## Progression selection gates source contract

Original D2390 roots6e80ce and scans physical indices1..64 with stride16,
therefore the owned source is6e80de..6e84de/1024bytes. Its unused row0/16bytes
remain unowned. Independent16192→161B0roots the next source at6e84e0, leaving
another2bytes unowned. The structural name avoids assigning a rank/title meaning
to the returned selector without tracing its display consumers.

Each record preserves selector00, unsigned minimum01, little-endian unsigned
minimum02/minimum04, eight any_minima06_0d and a little-endian flag0e. Nonzero
minimum01compares live020021b4; minimum02compares02001f6c; minimum04compares the
u16result of original D22FC. Every hard minimum must pass. For the eight live
bytes020021b6+2*k, if any corresponding minimum exists, at least one active
minimum must pass. Zero minima do not count as passes. Nonzero flag0e must pass
original CCE98. No selector00==physical ID or observed-range constraint is added.

Physical order is significant. The first eligible row with at least one condition
writes selector00to020021c6. A row with no conditions explicitly writes0and stops,
even if selector00is nonzero. Exhausting64rows performs no output store, retaining
the old byte. Actual row52is the zero-condition terminal;53..64remain lossless
storage without an ordinary reachability claim. Diagnostic Outcome keeps the
matched physical index and optional output store separate.

The original function's low8input, when nonzero, first clears flags5a1/5a2/5a3/5a9
through CCECC. The original D22FCaggregate counts live flags for a separate
300-entry raw source plus flag36or a linked017fitem fallback. Those live helpers
and that separate raw source remain original; the diagnostic model takes their
result and the post-reset flag view. Six original callers pass reset0or1,
including04B464/04B4B8and063C54/063CC8. No model is published or attached to guest
reads in this step; EUR e36-d35/31files/30resources and USAe8-d7 remain unchanged.

Static opcode/root/extent/no-overlap and independent1024byte roundtrip pass.
The strict source-only Catalog requires the exact EUR ROM; fixed64records,
physical IDs1..64/order/offset, exact arrays and unknown-field guards preserve
all fields. Windows21065testbuild is warning-free. One Wine82907oracle passes
138real-source cases and80unauthenticated/unpublished mutated-source cases through
full original D2390and its original reset/count/flag helpers. It observes831distinct
original field bytes through row52; all64rows are selectable in synthetic scope.
Unsigned u8/u16/higher-bit inputs, any one of8active minima, 300live-flag counts,
flag36/linked017ffallback, low8reset0/1/0x100/0x101, selectors0/255, no-condition
zero store and exhausted no-store match. Full EWRAM changes only by original
reset flags/output; SP/callee registers/stack guards pass. 2657243instructions/
248PCs describe coverage only. Strict JSON/ID/order/source/coherent-edit guards
and all1024bytes roundtrip pass. The raw aggregate-helper source is not migrated.

Protected39ROM/e36dataset/candidate/cache/loader/canonical/inventory inputs stay
unchanged. No build/Wine failure or closed source/native/scene proof is repeated.
Managed publication, direct consumption, lifecycle and ordinary scene acceptance
remain pending. NewLinux/USA/nativeWindows/semantic display consumers are
unverified; no performance/space/AndroidPort work.

Private evidence: `target/rom-data-rank-gates/` contains independent records,
inventory, bounded consumer/helper/caller/next-source disassembly, discovery,
windows-tests-build.*, windows-tests.json, recomp-tests-original.exe,
windows-original-result.json, windows-original.log and
windows-original-europe/{progression-selection-gates.json,result.json}.

## Managed and direct progression selection gates

EUR `v1/e37-d36` adds `progression-selection-gates.json`, resource
`gameplay.progression-selection-gates`, format `progression-selection-gates-v1-json`.
All32files/31resources authenticate together; every30prior decoded file and the
e36generation remain intact. USA stays e8-d7. The same fixed physical IDs1..64,
1024byte span, source binding and source-equal JSON are verified transactionally.
No rank/title interpretation, selector00==ID or semantic foreign dependency is
inferred. Row0/16bytes and the next2byte gap retain raw ROM behavior.

Typed CPU/native/SWI/DMA reads use the model fields on source page6e8 and merge
raw/prior-family bytes at each boundary. Nonserialized counters separate
selector00/minimum01/minimum02/minimum04/any_minima06_0d/flag0e and a64bit physical
record mask. Original D2390reset/count/flag helpers, unsigned comparisons,
ANY thresholds, physical order, terminal store/no-store and every guest
instruction/clock remain unchanged. Save/native identities stay unchanged.

Two focused Wine73517checks pass publication interruption/create/reuse/repair/
move/e36retention; coherent fields/lastrow/reorder/source/dependency/path/role/
missing binding/hash and transactional attachment; unavailable-copy Load/Undo/
backup/restart; all1024bytes/64recordmask. Initial48254test compile misses the
32nd argument in an existing aggregate-guard fixture; its zero placeholder is
corrected, failed logs retained and corrected77778build is warning-free.

18full original D2390/interpreter/native paths with all1024raw bytes altered
match complete states/clocks. Compiled counts are selector15/minimum01 282/
minimum02 505/minimum04 462/ANY1635/flag162. All bytes/record edges/widths/mirrors/
real BIOS,16raw row0bytes/2raw trailing gap bytes, CpuSet/FastSet32typed bytes
each, CpuSet oldgate2/raw16/newselection2coexistence and DMA2typed2raw pass.
211068instructions/11893dispatches describe coverage only. Original setup/run
is factored unchanged to share these18new paths; the closed138+80source oracle
is not repeated. No original helper or output semantics are replaced by host code.

ProductionCLI and ordinary scene are now verified below; newLinux/USA/
nativeWindows/semantic consumers remain pending. No performance/space/AndroidPort work. Private evidence
under `target/rom-data-rank-gates/`: windows-managed-tests-build.*,
windows-initial-failed-managed-tests-build.*, windows-managed-results.json,
recomp-tests-managed.exe, windows-managed-europe/{managed-result,native-result}.json
and protected manifests. External99fb9fdcommits prior source/threshold/Debugcatalog
work; new coverage-tool changes are preserved without agent edits or commit.

## Ordinary progression selection dispatch completion

Warning-free production34174restores the canonical Windows binary by hash;
private e37candidate SHA870a964806a6d6b19e458280aa375b5a190ee8b05ccec655d31e3a192f3fd20a.
ActualCLI43381creates and reuses e37from an unrelated working directory without
changing34managed file hashes/mtimes, then replays with the existing native cache.
The first400frame Yes/fee locator reads0selection bytes; it is closed negative,
with no full pair and no change to the earlier class1threshold acceptance.

The existing normal-UI day18checkpoint and1000frame dispatch-completion input
reach original04B464/4B4B8. FirstCLI9298reads277new selection bytes: selector1,
minimum01 26/minimum02 46/minimum04 42/ANY152/flag10. Mask67108863observes the
first26physical rows, not all64ordinary selections. One Wine3138full pair matches
all1000complete states/clocks/central-wide images/OAM/dispatch and every
mixed/PSG/FIFO/HLE audio stream with the same277bytes/all6fields positive.
The inspected final image shows Sigmund/MadAlchemist success and skill levels
08,02,11,04,02,08,42,02. No new GUI/fixture, ROM/RAM/state-payload edit or personal
save write is needed. This new pair proves e37only; source138+80/native18 and
accepted e36/8delta/class1threshold proofs remain closed.

The frozen corrected77778test executable is37a243230d39db1e34a40ac3b7782b5565efe5c99
bca89ca0ca2aa23077358ed, validator84b5d4230b8386b2b50d52746ddb1b3edfe8287809e4567e26b
0fc742c461e5c. Evidence under `target/rom-data-rank-gates/`: windows-build.json,
windows-cli-{processes,no-write,summary,dispatch-completion}.json,
windows-scene-result.json, windows-dispatch-selection-gates-full-state-audio.log,
scene-executable.json and dispatch-completion.png. ROM/state/input/dataset/cache/
loader/candidates/canonical hashes are protected, CLI also checks file mtimes.
NewLinux/USA/nativeWindows/all64ordinary rows/other callers/semantic display
consumers and the rest of the TODO remain pending; no performance/space/
AndroidPort work or agent commit/push.

## Aggregate flag keys source contract

The raw ordered table at6e9a5c..6e9cb6owns602bytes:300little-endian u16slots
and terminalffffat6e9cb4. Original D2300→D2344and13FB22→13FB74independently
root the two counters. Independent29AF4→29B0Croots the next table at exactly
the exclusive end6e9cb6. All602bytes roundtrip without overlap with e37.
Other indexed lookup/publication readers50354/5165C/51E50/52110are statically
located; this does not prove their complete UI contracts or arbitrary indices.

Original D22FCcounts global flags at02001f70;13FB1Ccounts flags in the passed
context atctx+1f70. Both add0x2ffto each stored key and truncate to u16before
their original flag predicate. Count is by occurrences, preserving order and
duplicates. Affffinside a slot stops immediately; later slots remain lossless
storage. The explicit terminalffffkeeps the declared stream bounded. The exact
base contains300unique keys3..315with gaps; uniqueness/value==ID/range/foreign-key
constraints are not imposed on the model. Synthetic high/wrapping keys are
separate unauthenticated cases and are never published.

After the key loop, either live flag36or an original linked list containing
masked ten-bit ID017fadds one, with OR/short-circuit behavior. Global list head
is020028c8; context list head isctx+28c8. Original pointer chasing/flag getters/
return-u16 remain active. A diagnostic model reads a flag closure and a linked
match input; it does not replace guest code, bind an unrelated context or write
RAM. Strict fixed300slot IDs/order/offset/terminal/unknown-field/source checks
and exact602byte authentication preserve the structural contract.

Windows5092testbuild is warning-free. One Wine38100oracle passes32real-source
and26mutated-source cases through both complete counters and original flag/
linked predicates. All602source bytes are observed. Global/context flag isolation,
key+2ffu16wrap, duplicate occurrences, early slotffffat0/1/149/299, flag36ORmasked
linked first/second matches and short circuit pass. Full EWRAM stays read-only;
SP/callee/stack guards pass. 506977instructions/177PCs describe coverage only.
The previous e37source/native/scene proofs are not repeated. Protected ROM/
e37data/states/inputs/cache/loader/candidates/canonical retain hashes.

This step adds a source-only model; EUR e37-d36/32files/31resources and USAe8-d7
remain unchanged. Managed publication/direct consumption/lifecycle/ordinary
scene and newLinux/USA/nativeWindows/whole other UI readers remain pending.
Private evidence: `target/rom-data-aggregate-flag-keys/` contains independent
records/inventory/literal readers/bounded disassembly, windows-tests-build.*,
windows-tests.json, recomp-tests-original.exe, windows-original-result.json,
windows-original.log and windows-original-europe/{aggregate-flag-keys.json,result.json}.
No performance/space/AndroidPort work or agent commit/push is included.

## Managed and direct aggregate flag keys

EUR `v1/e38-d37` adds `aggregate-flag-keys.json`, resource
`gameplay.aggregate-flag-keys`, format `aggregate-flag-keys-v1-json`.
All33files/32resources authenticate together; all31prior decoded files/e37
remain unchanged. USA stays e8-d7. Strict fixed300slots/terminal/source binding
and source-equal JSON attach transactionally. Readability is retained without
an extraction-space target; malformed-file parsing guards remain bounded.

Direct typed reads project602bytes on page6e9, merging neighboring raw/prior
bytes. Nonserialized counters separate600key bytes from2terminal bytes and
track all300physical slots in five64bit words. An in-slotffffis still a keyfield;
the original counter decides its early-stop behavior. Original global/context
arguments, key+2ffu16wrap, flag36ORlinked017f/count/return-u16, every instruction/
clock and save/nativeABI remain active. No host replacement of live code occurs.

Windows76657testbuild is warning-free. Two focused Wine87184checks pass
publication interruption/create/reuse/repair/move/e37retention; coherent key/
duplicate/earlyffff/terminal/ID/order/binding/source/dependency/path/role/hash/
coverage and atomic owner guards; unavailable-copy Load/Undo/backup/restart;
all602bytes/300entry mask including the last44bits of the fifth word.

16full original/interpreter/native global and context counter paths with
all602raw bytes altered match complete states/clocks. Compiled key/terminal
counters are9540/30bytes. All bytes/entry edges/widths/mirrors/real BIOS,
preceding8/following4raw bytes, terminal-word2typed2raw, CpuSet/FastSet32typed
each plus terminal CpuSet2typed2raw, and DMA2typed2raw pass. 168888instructions/
10357dispatches describe coverage only. Original key/terminal reads and every
live predicate/context/linked pointer remain original code; source32+26is not
repeated. No build or Wine failure occurs.

ProductionCLI and ordinary scene are now verified below; newLinux/USA/
nativeWindows/whole other UI readers remain pending. No performance/space/AndroidPort work. Evidence under
`target/rom-data-aggregate-flag-keys/`: windows-managed-tests-build.*,
windows-managed-results.json, recomp-tests-managed.exe,
windows-managed-europe/{managed-result,native-result}.json and protected manifests.

## Ordinary aggregate keys dispatch completion

Warning-free production59636restores the canonical Windows executable by hash;
private candidate SHA2dfdd6096c948234e34b33cf3e3af3757771b882868e7001af436e1b63428f25.
ActualCLI44401creates and reuses e38from an unrelated working directory with
35managed file hashes/mtimes unchanged, then replays with the old native cache.
The first1000frame replay of the existing normal-UI day18dispatch checkpoint
reads1204new source bytes:1200key/4terminal, with all300physical slots in the
five-word mask (last44bits). Counts include rereads;1204is not a distinct-ROM-
byte count and does not establish both counter entrypoints in ordinary play.

One Wine11196full pair matches all1000complete states/clocks/central-wide images/
OAM/dispatch and every mixed/PSG/FIFO/HLE audio stream with the same counters/
mask. The final image shows Sigmund/MadAlchemist success and skill levels
08,02,11,04,02,08,42,02. Existing state/input suffice: no new GUI/fixture, ROM/RAM/
state-payload edit or personal save write. The new pair proves e38only;
source32+26/native16/e37same-input and earlier accepted proofs remain closed.

The frozen76657test artifact is4369f09cfb2ba859cc0d1513e50d9fd0d1916aba3ec2920b261
f4d5ce77e5af4, validatora3838598b36ba49861a5257904713ab1f270cb0e6e77c0c2af78b4d950589074.
Private evidence in `target/rom-data-aggregate-flag-keys/`: windows-build.json,
windows-cli-{processes,no-write,summary}.json, windows-scene-result.json,
windows-dispatch-aggregate-keys-full-state-audio.log, scene-executable.json and
dispatch-completion.png. Protected ROM/data/state/input/cache/loader/canonical/
candidate hashes and35CLIfile hash/mtime guards pass. NewLinux/USA/nativeWindows/
whole other UI readers/both ordinary counter entrypoints and the rest of the
TODO remain pending; no performance/space/AndroidPort work or agent commit/push.


## Adjacent halfword lookup discovery

The table rooted at6e9cb6 has16 verified literal references. The next independent
root is6e9d8a, leaving a212-byte candidate interval. Its106halfwords alone do not
prove the natural indexed domain. Generic readers dereference RAM indices;
62818mode1 uses a signed low16argument plus41, with no established0..64guard.
Fixed indices64/67 and bounded lists16..20 and21,22,4,23 are verified, but the
live producers of the other UI indices remain unresolved. An apparent6B4C0
reference is not accepted without control-flow evidence. No model or owner is
created from numeric patterns or the neighboring boundary. Reopen this partial
inventory only when a producer bound or another ownership proof is available.
Private static evidence stays under `target/rom-data-adjacent-halfword/`.

### E698 Adjacent halfword selector paths

The four original readers at `05386e`, `056ce6`, `05b2d6` and `05c68e`
use UI selector bytes to index intermediate halfword tables, then access
the table rooted at `6e9cb6`. The second path reads a byte from the final
address, while the other three read a halfword. A fifth path at `06b84e`
uses another intermediate halfword table. The accesses do not clamp the
UI selector to the physical length of those tables.

The generic setter at `0190f4` stores its byte argument at object offset
`11`. In the first UI context, `054168` writes zero and `054228` writes six.
The path at `0541d4..0541ea` accepts an input byte at most seven, subtracts
one and narrows it to a byte. A zero input can therefore produce 255 unless
an earlier producer excludes it. The refresh helper at `054694` copies its
second argument back through the setter. Its three direct callers pass zero
or the existing selector byte. These observations do not establish all
initialization, aliases or live input bounds.

Wine readers `u70tp8tt`, `o5t0diz5`, `1x1yn19e`, `9g55fmpl`, `qkckzm1f`,
`ax6utkcj` and `iafhbldm` authenticate the relevant original instructions
against `e400`; all Wine servers drained. The 212-byte candidate remains
unowned. Proving the upstream input domain and remaining writers is required
before claiming the whole table. Ordinary scenes, translated execution,
Linux, USA and native Windows remain open.

### E662 European localized text ID table

The separate table at `6e9d8a..6ea048` contains 351 little-endian
halfwords. The original readers at `04d3de`, `0540d2` and
`054c28` pass the selected value to `01abfc`, whose helper
`01abc0` resolves the catalog selector and index. Four other
original readers use the same root. The reader at `04da4a`
stores the value in a 20-byte menu record. The readers at
`051044` and `068ad4` return the selected value plus one,
narrowed to 16 bits.

The three nonzero runs cover all 347 identifiers in the original
selector 23 interval, `1209..1555` inclusive, with the order
preserved. The zero slots at indices 0, 178, 264 and 350 are also
preserved. The original range resolver maps zero through selector
16. The range descriptors at `37140c..371464` already have an
owner. The following unit-template bank begins at `6ea048`.

Wine `3ntrurud` attests 306 original halfwords and verifies the
702 table bytes and seven four-byte literals as unowned against
e382. All 13 input guards pass and the server drains. Source
result SHA-256
`d85d1b1106e9bedcfee11fafb837da2a6cbb6059ad281389da2585154f662b14`.
Live index producers, the separate table at `6e9cb6`, runtime
use and deferred platform checks remain in the
[recovery checklist](development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

### E663 European localized text IDs at runtime

`e383-d382` adds the 351 halfwords and seven original reader
words to `engine.bounded-range-lookup` as a typed optional field.
The original 11 descriptors retain their values and source range.
The adjusted resource supplies all 730 E662 bytes at the original
addresses and the e382 layout still attaches.

Windows GNU build `l4dfgvna` and Wine `vpkxtzkm` pass. With the
selected ROM backing altered, six original reader prefixes cover
all 351 slots. The byte-index reader covers all 256 of its physical
indices. The original resolver selects catalog 23 for the 347
nonzero IDs and catalog 16 for the four zero slots. Complete state
and guest clock match. All 768 mixed and mirrored boundary checks
pass, and the neighboring raw read reflects the altered backing.
Both invalid attachments leave the current resources in place.

The Wine CLI creates, verifies and reuses 183 files. All 181
other resources are byte-identical to e382. All 17 input guards
pass, the server drains and stage `fyae8o78` retains e383 with
manifest SHA-256
`b722d6cb959de89bc42398c1e709004d0e07431373311884398cabf6ed583cea`.
Ordinary producer, rendering and translated checks, Linux, USA
and native Windows remain in the
[recovery checklist](development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

## Trade parameters source contract

Original selectorD0744 truncates its input to u8, accepts physical IDs2..6 and
returns five explicit pointers at6e85bc/6e861c/6e867c/6e86dc/6e873c. Other IDs
return null. The price readerD26AC independently uses biased root6e84fc plus
96times the u8ID. The next independent rootCFDE2→CFE14 is6e879c, establishing
five96-byte records/480owned bytes at6e85bc..6e879c. Earlier biased rows and
other indices remain unowned. A nearby counter over30live RAM rows bounds an
internal discount argument; the initial30-ROM-record hypothesis is rejected.

The strict source-only model stores physical ID, source offset,64opaque bytes,
a little-endian u16markup at40/41 and30discount bytes42..5f. Discount count0
reads byte41, also the high byte of markup. Counts1..30 read the tail. This
alias has one stored owner. The model imposes no percentage limit, header
meaning, equality across records or semantic foreign key. All480bytes roundtrip;
320opaque bytes have no price-field-read claim.

D26AC truncates its first argument to u16 and passes it to original D1F30 with
property36. That getter uses a separate70-byte source at713b3c; property36
returns byte3e times200. It is not the already decoded32-byte item catalog,
and its source is not owned by this model. Zero returns before reading any
trade parameters or live flags. Otherwise flags at02002cb4+12*ID, byte1, select
one of two paths. Both bits0and1 set select byte41+u8count and subtract
(base times percentage)/100 from base; other flags select u16markup and add
the same quotient. Multiplication and add/subtract wrap at32bits; original
146474 divides unsigned. This diagnostic arithmetic does not replace guest
code, RAM flags, division, source getter or clocks. Out-of-bank source and
discount counts above30 return no diagnostic value, never an invented guest
fallback; the zero-base early return remains defined even for those inputs.

Windows73640testbuild is warning-free. One Wine52757source oracle passes499
real-source cases,160unauthenticated/unpublished edited-source cases and15
separate arithmetic cases that explicitly inject the getter return operand.
The latter are arithmetic-tail evidence, not authenticated ROM behavior. All256
low8descriptor inputs/null outside2..6, price flags/truncation/zero skip,
count0alias/count1..30tail and all31possible live RAM counts pass. Full original
D0744/D26AC/D1F30/146474/D2728 execute. High synthetic markup proves unsigned
quotients; isolated injected operands prove32bit product/add/subtract wrapping.
All160price-field bytes are read, while320opaque bytes roundtrip only. Strict
JSON/ID/order/offset/arrays/coherent source rejection and full EWRAM read-only/
SP/callee/stack guards pass.72810instructions/184PCs describe coverage only.
146protected-file hashes including the frozen test binary match; prior source/
runtime/ordinary proofs are not repeated. No build or Wine failure occurs.

Managed publication/direct consumption/lifecycle/ordinary scene and newLinux/
USA/nativeWindows are separate pending criteria.
EUR e38-d37/33files/32resources and USAe8-d7 remain unchanged. No performance,
space or AndroidPort work is included. Static evidence remains under
`target/rom-data-stride96/`; independent fixture and the new original oracle
are under `target/rom-data-trade-parameters/`.


## Managed and direct trade parameters

EUR `v1/e39-d38` adds `trade-parameters.json`, resource
`gameplay.trade-parameters`, format `trade-parameters-v1-json`. All34files/
33resources authenticate before transactional attachment; all32previous decoded
files and e38generations remain unchanged. USA remains e8-d7. No dependency
on items.json or the separate70B source is invented. Fixed five physical IDs,
source-equal fields, source binding/role/path/hash/coverage and publication
failure guards preserve the declared480byte owner.

Typed projections on page6e8 serve CPU/native/guest-BIOS/SWI/DMA reads, merging
prior owners and raw gaps. Nonserialized counters distinguish64opaque bytes,
markup low byte40, shared byte41 and30discount tail bytes per record, plus a
five-bit physical record mask. Byte41 counts its address without inferring
which branch read it. Earlier biased rows and other indices remain raw.
Original descriptor selection, separate D1F30getter, zero early return, live
flags/count, arithmetic/division and every instruction/clock remain active.
Save/native ABI stays unchanged; immutable ownership survives Load/Undo/backup/
restart without dataset files. A shared original setup/run helper skips its
raw-source assertion only when typed ownership is attached, with no added
observer read or change to the closed source-only oracle.

Windows21694testbuild is warning-free. Two focused Wine20164checks pass
publication interruption/create/reuse/repair/move/e38retention;20coherent field/
ID/order/source/dependency/path/role/hash/coverage guards, missing-file failure
and transactional ownership; unavailable-copy Load/Undo/backup/restart. All480
bytes match after altering raw source, with320opaque/5markup-low/5shared41/
150discount-tail bytes and physical mask31.

28full original/interpreter/native paths match complete states/clocks with only
480new raw bytes altered. Compiled opaque/markup-low/shared41/discount-tail counts
are0/5/10/10: no original opaque-field price read is inferred. Descriptor/null/
zero skip/flags/count/getter remain original. All bytes, record/field boundaries,
widths, mirrors, real BIOS,222preceding raw gap bytes/4following raw bytes,
tail word2typed2raw, CpuSet/FastSet32typed each, tail CpuSet2typed2raw, earlier
selection2/rawgap222/newtrade2coexistence and DMA2typed2raw pass.
3377instructions/109dispatches describe coverage only. The closed source-only
499+160+15oracle is not repeated. No build or Wine failure occurs.

ProductionCLI and ordinary scene are verified below; newLinux/USA/nativeWindows
remain separate pending criteria.
Evidence is retained under `target/rom-data-trade-parameters/`.


## Ordinary trade parameter fee acceptance

Production46740is warning-free and restores the canonical Windows executable
by hash. The private candidate SHA is59892c74d251ff35c5144e5773d4110c69a12bd8a441
fbf67da167581e3defbe. ActualCLI17191creates/reuses e39from an unrelated working
directory with36managed file hashes/mtimes unchanged, then replays the existing
normal-UI pre-Yes slot2/threshold-accept input through the old native cache.
The first400frames read14new source bytes:7markup-low/7shared41, mask1 for
physical ID2. Counts include rereads; no14distinct-byte claim is made.

One Wine89539full400pair matches every complete state/clock/central-wide image/
OAM/dispatch and all mixed/PSG/FIFO/HLE audio samples, with the same14bytes/mask.
The final inspected image shows the Pub mission list and7109funds. No new GUI,
fixture, ROM/RAM/state-payload edit or personal save write is needed. This pair
proves e39only: the earlier class1threshold400/e38/source499+160+15/native28/
managed/lifecycle proofs remain closed and are not repeated. Ordinary discount
tail/opaque fields/all5records/other callers remain targeted-only or unverified.

The frozen21694test SHA is4070866db2c4fb6825f3f0df8e9d17dd2bf76157397ef4b677761531
f8a9bc0c, validator SHA ded241a5520283cb3b658244afd3e306f61c598e49feeda8485cbe0518cc7ed5.
Evidence under `target/rom-data-trade-parameters/`: windows-build.json,
windows-cli-{processes,no-write,summary}.json, windows-scene-result.json,
windows-fee-accept-trade-parameters-full-state-audio.log, scene-executable.json
and threshold-accept.png. Protected original/canonical/cache/loader/fixture/data/
executable hashes and CLI file mtimes remain unchanged. NewLinux/USA/native
Windows and the wider TODO remain pending; no performance/space/AndroidPort work.


## E218 European indexed 16-byte records

EUR `v1/e209-d208` publishes `gameplay.indexed-records16`, a lossless typed
projection of 86 physical 16-byte records at `6e8aac..6e900c` (1,376 bytes).
The fields retain their byte positions, the original little-endian flag word,
seven adjacent slot bytes and the remaining individual bytes. Their broader
game meanings are not assumed; live state and interpretation remain guest work.

The exact EUR source, selected original reader windows and source hash are
authenticated. Original code at `080cfac6` multiplies the index by 16 and one
conditional path checks it against `0x55` before reading the flag word. An
independent original reader roots the next source at `6e900c`; the original
literal `6e8fcc` aliases record 82 inside the new resource. Other readers may
use different indices, so the physical extent never clamps guest access.

Wine `e218-indexed-records-wine-68wakt20` verifies all 1,376 bytes, the alias,
poisoned mixed boundaries and mirrors, source authentication, 123 unchanged
prior resources, and DMA/CpuSet/CpuFastSet. It compares 36 original
interpreter/generated byte and halfword reader cases, including indices 86 and
255 outside the projection, and checks snapshot-owner retention.
Wine `e218-llednar-records-wine-z_mmhop1` matches full state, guest clock,
video, OAM, dispatch and five nonempty audio streams for 600 retained Llednar
battle frames with the selected ROM backing altered. It serves 36 source bytes
from physical records 24, 51, 66, 67, 68 and 72, using fields 01 and 04.
The earlier source save ancestry is unknown; this continuation used no new
cheat or state forcing.
Wine production CLI `e218-indexed-records-cli-wine-r1aazv8q` creates, reuses
and verifies the 125-file dataset, matching the tested generation.

Reclassification `e218-llednar-residual-aijf3pxc` assigns nine previously
unowned sampled bytes to these records. It leaves 3,832 sampled bytes outside
the E209 manifest, including four at or above `300000`; the address-only audit
does not identify executing PCs or establish whole-game coverage. Other readers,
indices and scenes, real-BIOS and UI save/Load, Linux, USA and native Windows
remain open. No performance comparison was made.

## E620 European grouped selection banks

Four European tables hold 25 groups of twenty little-endian
halfwords. The seven groups at `6e8994` are read by the original
scans at `080d5d34` and `080d5d8e`, which derive their group count
from the original flags and scan twenty entries per group. The first
group retains its White Flowers owner. The previous E218 record
table begins immediately after these seven groups at `6e8aac`.

The seven groups at `6e900c` serve the mission tokens `fff1..fff7`
read by `080d3a8e` and `080d3b20`. Token `ffff` selects the
standalone twenty-entry group at `6e9124`. Both paths take the
nonnegative original random value modulo twenty. A third caller
clamps its group to 9 before looking up one of the ten groups at
`6e914c`. A census of offsets 34 and 36 in all 512 mission records
confirms the seven encoded tokens in both positions.

The 160 twelve-byte weighted rows occupy `6e92dc..6e9a5c`.
Original `080d5faa` adds twelve times the start row to the base.
Mission getter 29 loads byte 53, and the equipment fallback reads
byte 14 from the existing sixteen-byte metadata. The original
special value 1 becomes row 94 when it survives the fallback.
The 512 mission and 128 equipment records yield 21 known
starts. Each group's weights sum to 100. The original scan
subtracts the previous weight and compares its next random
value to the live weight plus the nonnegative equipment bonus.
The same group bounds hold for doubled weights in the selected
mission-ID ranges. The last known terminal row is 158.

Wine `rbnnyhbv` verifies 827 original halfwords and the e362
ownership plan. The 2,956-byte plan includes all 500 halfwords,
160 weighted rows and nine literal words. It finds 2,912 residual
bytes after retaining the White Flowers group and its existing
literal. All 11 input guards pass and Wine drains. Result
SHA-256 `d03910125ea49b6543aad98baa0a7f97284e2b0fa59145b1fc04805b5011bbdb`.
Other live producers and deferred platforms remain in the
[recovery checklist](development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

## E621 European grouped selection runtime

Dataset `e363-d362` publishes `gameplay.grouped-selection-tables` in
`grouped-selection-tables.bin`. The 2,912-byte E620 projection serves original
guest addresses through the opt-in dataset binding. Its two dependencies
retain the White Flowers row and shared Thumb literal. All 163 earlier
resources are byte-identical. The e362 dataset still attaches.

Wine `xkqkbee5` executes the original EUR readers over all 500 pool entries,
six accessed fields in each of the 160 weighted rows, ten literal reader
sites and 42 terminal paths with the original random-number generator.
The comparison alters 2,912 new source bytes and 44 bytes served by the
two earlier owners. It observes 4,111 managed bytes and equal complete
guest state, clock and random-number generator state. The 1,056 mixed and
mirrored boundary reads pass. Two invalid candidates leave the existing
attachment in place.

Windows GNU build `4wnqbnmw` and Wine CLI creation, verification and reuse
pass. Stage `gj9_e_65` keeps the verified 165-file generation, and all 17
Wine input guards pass with a completed server drain. Stage result SHA-256
`88656d8e0d41fe47ad559258b4c7be0ed7d2038ada3aae37450594c591e3e371`; manifest SHA-256
`66234ade484d1bc59d50dfb40245751a35d5c4a544b7048969f65a07c5d66fee`.
Ordinary gameplay producers, other live indices, translated execution and
deferred platforms remain in the
[recovery checklist](development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

## Item effect parameter static contract

Eleven verified literals root6e879c. Original getterCFE28 and helpers CFDA8/
5AAAC use7-byte records. Four independent readers root the next table at6e87fe,
exactly14records/98bytes later. Existing original item enumeration362..375/
14records and explicit subtraction of362 agree with physical IDs0..13. This
reuses the closed item enumeration proof; it does not assign item names or
reclassify the existing catalog. Arbitrary other indices remain raw/unclaimed.
The new source begins exactly at the e39trade parameter end, without overlap.

Each56-bit record stores nine5-bit coefficients in bits0..44, an8-bit cap in
bits45..52 and three opaque bits53..55. All98bytes roundtrip independently;
the contiguous bit representation matches each original split-byte getter.
Low8properties0..19 map to coefficient indices
0,0,1,1,1,2,2,3,3,3,4,4,5,5,6,6,7,7,8,8. Higher low8property values return0 before
source access. The getter truncates its record index to u8 without a local
14-record guard; the declared bank does not invent behavior outside its owner.

CFDA8 truncates slot to u8, item to u16 and quantity to u8. Its cap lookup uses
the full (item−362)u16index, while the coefficient getter uses that index's low8.
These are distinct address rules. With live current byte02002e7f+16*slot, it
returns coefficient×quantity when the sum fits the cap,0when current is already
at/above cap, otherwise (cap−current)u16. It writes no live value itself.
The UI wrapper5AAAC/caller5DA44 has extra cap>99 branches and live selection;
its complete write behavior is not yet verified.

The source model and original oracle are verified below. EUR e39-d38 and
USAe8-d7 remain unchanged; managed/runtime/ordinary/newLinux/USA/nativeWindows
remain pending. Private evidence: `target/rom-data-stride7/`, including
item-effect-parameters-{inventory,independent}.json, literal/caller maps and
bounded original disassemblies. No previous item oracle, fixture or benchmark
is repeated.


## Item effect parameter source model and original oracle

The strict source-only model stores14fixed physical IDs0..13, item IDs362..375,
source offsets, nine5-bit coefficients, cap45..52u8 and opaque53..55three bits.
JSON rejects unknown/missing fields, wrong arrays/IDs/item mapping/order/offsets
and values exceeding packed widths. Source equality rejects coherent field
changes; parsed376item-owner validation confirms all declared item identities.
The diagnostic getter preserves both low8arguments and invalid-property early
zero. The delta diagnostic requires the fullu16cap source index, leaving other
indices unowned; live current/quantity/cap arithmetic remain guest code/RAM.

Windows94173testbuild is warning-free. One Wine94185full originalCFE28/CFDA8
oracle passes540real cases,4explicit raw-cap alias probes and166isolated
unauthenticated/unpublished synthetic cases. All98bytes are observed in original
reads and roundtrip. Getter20property mapping/truncation/invalid earlyzero,
fullu16item-minus362cap index versus low8getter, live current byte, quantityu8,
fit/zero/remaining and u16return pass. Synthetic coefficients0/1/15/16/31,
caps0/1/99/100/255 and all opaque high-bit values preserve the original packed
rules. Four observed raw cap addresses outside the declared source are neither
owned nor a diagnostic fallback. Full EWRAM stays read-only; SP/callee/stack
guards pass.31740instructions/156PCs describe coverage only.

No build/Wine failure or old14371item/e39proof repetition occurs. Existing ROM,
owner datasets, saves/inputs/cache/loader/canonical and frozen original binary
retain258protected hashes. Private evidence under
`target/rom-data-item-effect-parameters/`: windows-tests-build.*,
windows-tests.json, recomp-tests-original.exe, windows-original-result.json,
windows-original.log and windows-original-europe/{item-effect-parameters,result}.json.
The static artifacts remain under `target/rom-data-stride7/`.

This source-only step retains e39-d38/34files/33resources/USAe8-d7. Managed
publication/direct consumption/lifecycle/ordinary/newLinux/USA/nativeWindows
and the full UI wrapper remain pending. No performance/space/AndroidPort work,
new gameplay fixture or personal save write is included.


## Managed and direct item effect parameters

EUR `v1/e40-d39` adds `item-effect-parameters.json`, resource
`gameplay.item-effect-parameters`, format `item-effect-parameters-v1-json`.
All35files/34resources authenticate together; all33previous decoded files and
e39generations remain unchanged. USA stays e8-d7. The original item IDs give an
explicit `gameplay.item-records` dependency, validated against the parsed376
item owner. Fixed98-byte source/ID/item/order/packed-width/source-binding/
path/role/hash/coverage guards attach transactionally.

Typed page6e8 reads merge the immediately adjacent e39trade owner and following
raw source. Exclusive nonserialized counters track bytes00..04 (coefficients),
byte05 (coefficient+cap), byte06 (cap+opaque), plus a14-record mask. Shared bits
retain one stored byte owner; counters do not invent semantic bit-read counts.
Original CFE28getter, fullu16cap index versus low8getter, out-of-bank raw cap,
live current/quantity/cap arithmetic, all instructions/clocks and save/nativeABI
remain active. Immutable ownership survives unavailable files and Load/Undo/
backup/restart; no guest routine or source outside98bytes is replaced.

Windows93110testbuild is warning-free. Two reduced Wine21177checks pass
publication interruption/create/reuse/repair/move/e39retention;22coherent field/
bitwidth/ID/item/order/source/dependency/path/role/hash/coverage guards, missing
file and transactional owner; unavailable-copy Load/Undo/backup/restart. All98
bytes match with raw source altered, counters70/14/14 and record mask16383.

50full original/interpreter/native paths with all98raw bytes altered match
complete states/clocks, including the explicit raw-cap alias distinction.
Compiled coefficient/shared05/shared06 counts are36/37/23. All7-byte record and
field edges/widths/mirrors/real BIOS,4following raw bytes, tail word2typed2raw,
CpuSet/FastSet32typed each, tail CpuSet2typed2raw, adjacent trade2/itemeffect2
owned crossing and DMA2typed2raw pass.2406instructions/134dispatches describe
coverage only. The closed540+4+166source oracle is not repeated; no build or
Wine failure occurs.

ProductionCLI and one EUR ordinary path are now verified below. Other items/
monsters/cap>99UI paths/newLinux/USA/nativeWindows remain pending. Existing bank
references identify EUR5AEE4/5E7B4; the earlier USA DS-22proof is not reused as
EUR evidence. A new ordinary EUR checkpoint is exported through guest input. Private evidence under
`target/rom-data-item-effect-parameters/`: windows-managed-tests-build.*,
windows-managed-results.json, recomp-tests-managed.exe,
windows-managed-europe/{managed-result,native-result}.json and protected guards.
No performance/space/AndroidPort work is included.


## E670 European tiered draw rows

The 406 bytes after the item effect parameters, `6e87fe..6e8994`, are seven
58-byte rows read by the original item-list builder at `0cf994`. It draws
`rand(11)+10` entries into the 20-byte buffer at `02002e64` and clears the
rest. Each draw picks a tier with `rand(100)`: up to 64 reads column
`rand(20)`, up to 89 column `20+rand(20)`, up to 94 column `40+rand(5)`,
otherwise column 45. A zero retries. After a draw, the 16-byte record at
`6e8aac` decides whether 0x55 is added to the value. Columns 46..57 are zero in
every row and are not read.

The live byte `02001f6a` selects the row. Its only producers are the cascade
at `0372ec`, which stores 6, 5, 4, 3, 2 or 1 for story flags `0x36`, `0x215`,
`0x211`, `0x20c`, `0x209` and `0x206` (otherwise 0) and then rebuilds the list
when the value changed, and `12fdb4`, which stores 6. The domain is
therefore 0..6, exactly the seven rows. `2ecd6` and `3af52` only read the byte.
The bank sits between two existing owners (item effect parameters and the
White Flowers rows at `6e8994`). Four PC-relative literals at `0cfa24`,
`0cfa60`, `0cfaa0` and `0cfaf8` were unowned.

`gameplay.tiered-draw-rows` (`e387-d386`) is a fixed registry entry that packs
the four literals and the rows into 422 bytes, after the indexed pair and
membership tables; its dependency is `gameplay.indexed-records16`. Wine unit
`e670-tiered-draw-rows-wine-zh72dwl3` creates, verifies and reuses the
185-file dataset (183 earlier resources identical to e386). The original-reader
test runs all four literal loads and the whole builder 24 times for each row,
with the new sources and both neighbouring owners corrupted in the managed
ROM image. The 2,494 draws match the raw machine and the source rows. The
dataset serves 12,486 bus bytes, the 480 mixed mirror boundary reads match,
an unowned neighbour stays raw, two invalid candidates are rejected and the
final state and clock are equal. The verified dataset is kept in
`stage/e670-validation/staging` unit `e670-e387-stage-7_c0l0ee`.

The semantic meaning of the rows, ordinary gameplay use, translated execution,
save-restored values of `02001f6a`, Linux, USA and native Windows remain open.

## E671 European configuration and callback sources

Original code at `08061e00` copies a 16-byte source record selected by a
byte from `3976e8`. Its later switch handles values 1 through 7, but the
copy occurs before that switch and the reader itself does not impose that
limit. Eight physical 16-byte slots precede an eight-byte selector table at
`397768`; the first 14 bytes of slot zero are already owned by
`graphics.obj-static-lists`. The three selector readers use offsets 0 through
6, minus one through 7, and 1 through 7 respectively. The minus-one case
reads the preceding byte when its input is zero.

Two original readers select words from `397770` using a byte-sized index and
dispatch them through `08145c08`, whose original instruction branches to the
loaded address. The physical run before the next independently owned OBJ
list at `397884` contains 69 distinct, ordered Thumb pointers. The dispatcher
does not check that count: indices beyond it keep their original address and
must not be rejected by resource loading. A second original path loads the
first slot as an OBJ list through the existing draw wrapper. Seven original
PC-relative literals reference these physical sources.

Wine source unit `ym9aqezj` checks 1,032 attested original halfwords, the
seven reader literals, four bounded direct-call censuses and the physical
source layout against e387. The ownership join identifies 426 unowned bytes
in ten spans and 28 neighboring or overlapping bytes owned by
`graphics.obj-static-lists`. All 18 protected inputs pass and the Wine server
drains. Result SHA-256
`2841eddd64f6685c8f23fb11c07300d914f4b5b98b10953cc803f261a91b42a1`.
The physical layout is not a bound on live guest indices. Runtime publication,
verified in E672 below, does not establish the actual producers and domains.
Ordinary and translated paths, Linux, USA and native Windows remain in the
[recovery checklist](development/ROM_DATA_VALIDATION_RECOVERY_TODO.md).

## E672 European configuration and callback runtime

`e388-d387` publishes the E671 spans as
`engine.configuration-callback-sources` with a dependency on the existing
OBJ static-list owner. Original addresses and unchecked guest indexing remain
unchanged.

Windows build `yo_da1mg` and Wine unit `7uokr8om` pass. With the new sources
and both neighboring OBJ lists altered in the managed ROM backing, the
original readers exercise seven literal loads, 13 configuration copies through
the relocated IWRAM helper, 23 selector cases and all 69 callback entries
through each original dispatcher. Callback execution stops at entry. Eight
out-of-table reads cover the following OBJ owner and a later raw address;
the 960 mixed-width mirror boundaries and a separate raw-neighbor check pass.
Complete guest state and clock match the raw machine.

The CLI creates, verifies and reuses 186 files with all 184 preceding resources
byte-identical. e387 attaches and two invalid candidates preserve the active
attachment. All six protected Wine inputs pass and the server drains. Stage
`qsntvba4` retains the e388 dataset. Result SHA-256
`1342117d8d82b1a451f3126e288325a8469f4a7b583d21ec7988c57a104afa2d`.
Live producer domains, ordinary and translated execution, Linux, USA and
native Windows remain in the recovery checklist.

## Ordinary item effect parameters in the European Monster Bank

Production4620is warning-free and restores canonical Windows SHA f3e277db…;
private candidate SHA9f1093246640762e89383f566a55b2748ce6c219e91c227d14b45f0209b64927.
ActualCLI59404creates/reuses e40from an unrelated working directory with37
managed file hashes/mtimes unchanged. CLI50707then loads the old native cache
and replays400frames from an ordinary EUR Goblin Play checkpoint. It reads3
new source bytes: coefficient1/shared051/shared061, physical record mask1.

The retained EUR IN-13snapshot comes from the earlier ordinary boot/load of
its unchanged imported SRAM. A frozen existing Windows replay/export helper
uses only game buttons: travel to Cyril, MonsterBank→List, actual Goblin Lv4,
then Play/Release with Play selected. Normal guest state exports supply
`bank-eur-IN13/open-feed-1.ffstate`; four spaced A presses form bank-play.input.
No guest RAM/state payload, ROM, original cartridge file or personal save is
edited. The actual native-size captures show the owned monster and Play menu.

Initial BagubaPort(Pub/Shop) and Sprohm(Pub/Shop/Prison) probes did not reach a
bank. The guessed64,184target/constant long-hold speed was rejected. Existing
accepted Cyril pre-Yes state proves120,216/place18; short key pulses reach it
from IN13world112,168 without repeating boot/old asset checks. Those failed
navigation guesses remain terminal evidence, not an extraction/runtime failure.

One Wine5779full400pair matches every complete state/clock/central-wide image/
OAM/dispatch and all mixed/PSG/FIFO/HLE audio samples, with the same3bytes/mask.
The ordinary replay mixes1379881native and2741618fallback dispatches; these are
coverage context, not an all-native or performance claim. Source540+4+166/
native50/e39/earlier proofs are not repeated; this pair proves newly migrated
e40only. The final bank-background image is inspected, but serialized separate
UI omits its panels from CLI PPM (the existing capture limitation). No final
food count/confirmation is inferred from that image.

The frozen93110test SHA isa6e7037b4c6aa567945a303f9a659e1fa47114c1a9a74a920e0894154e0c11d3; validator SHA is7a1356a3218159919a4b0137737c5c11267c71caa89099c49cd359caa34ef93c.

Evidence under `target/rom-data-item-effect-parameters/`: windows-build.json,
windows-cli-{processes,no-write,summary}.json, windows-scene-result.json,
windows-bank-play-item-effect-parameters-full-state-audio.log,
scene-executable.json, bank-play.png, bank-locator-protected.json and
bank-eur-IN13/{known-cyril-*,enter-bank-*,open-monster-*,open-feed-*}.
All original/SPS/SRAM/snapshot/cache/loader/canonical/candidate/dataset hashes
and37managed CLI file mtimes remain unchanged. Other14item/20monster/cap>99UI
ordinary paths/newLinux/USA/nativeWindows and the rest of the TODO remain
pending; no performance/space/AndroidPort work is included.


## Twenty-slot job lookup source contract

The separate root `08399750` supplies one unsigned job byte per selected slot.
Six original EUR readers share it: `0D0538` returns the byte directly;
`0D0548/0D0568/0D0588/0D05A8/0D05C8` pass it as both job arguments to `0CBEC8`
with metadata52 properties1/4/6/9/0. The first four property wrappers keep their
low8result; the property0wrapper continues through the original name helper
`0165E8`. This classifies the lookup without inventing game-specific slot names.
The prior UI property-getter contract explicitly left this producer table out.

The source domain is chosen before table inspection from original `12CA98`.
It scans20live16-byte slots at `02002E78`, adding each nonnull slot's index to a
20-byte stack list. Mode3 selects the maximum live slot+5 value, with inclusive
ties; conditional on a single occupied slot, each index0..19can be selected.
The chosen index stays in r6 across `0CFF70`, which clears the live slot while
preserving r6. `12CB64/66` forwards that index to `0D05C8`. This is a declared
producer projection, with no universal gameplay reachability, whole physical
table extent, global20input cap, neighboring-root end or replacement of live
selection/RNG/slot state inferred. The readers' other u8inputs remain outside
this selected source domain.

268halfwords across three complete original code blocks,27critical pins,
nine literals and eight BL edges authenticate that source path. The original
six shared-root references are explicit. Narrow raw Thumb BL candidates for
other callers are retained separately; raw matches, including the one to the
property9wrapper, are not automatically treated as authenticated semantic
callers or universal input bounds.

The selected range is `399750..399764`,20bytes in one span, SHA-256
`969b2cd56b835c15f5bec9d962d9f007a8746ea192857bf0ac25527a44019a38`.
All20job references are distinct and resolve to20rows in the authenticated
`gameplay.linked-metadata52` resource. Each full row reconstructs its original
52bytes. The new range is disjoint from all64current manifest owners, using the
accepted e70-d69 dataset and its existing source-authentication evidence.
No sprite/animation target is followed and no duplicate metadata is selected.

This source-contract child is closed. The strict lossless model and focused
original Wine reader proof are recorded below; managed publication and typed
consumption remain pending. EUR remains e70-d69/65files64resources; USA remains e8-d7.
These checks use static reads/disassembly only, with ROM/tool/contract/model/
dataset hash/mtime guards. No build, game/test execution, fixture, navigation,
private gameplay edit, performance/storage measurement, Android/package/
assistant commit/push occurs. Linux, USA, native Windows and new32:9 checks
remain pending. Evidence: `target/rom-data-ui-job-lookup-source/`.


## Typed twenty-slot job lookup and original reader proof

The [slot-job model](../crates/gba-core/src/rom_data/slot_job_lookup.rs) preserves
exactly20ordered(slot,u8job)references at the authenticated source base. Strict
JSON/source/span/byte lookup validation and direct metadata52row references keep
lossless numeric values. The canonical Catalog authenticates the exact EUR ROM,
three original producer/reader blocks, source hash and actual metadata52data.
The twenty-entry structural projection is not a guest input limit; no original
selection, slot mutation, redirect, property extraction or name reader is replaced.

This model phase connected only two module declarations and left production
e70-d69/65files64resources and USAe8-d7 unchanged. Versioned extraction/runtime
ownership are recorded below; all earlier resource contents remain unchanged.

The first affected Windows frontend build passes warning-free, frozen
`110342c94d99d30ef88b3d9263b2e7fb29440d86e2d29ae1d39d0fcc95bcb7a5`.
One new exact [Wine test](../crates/recomp/src/rom_data/slot_job_lookup_model_tests.rs)
passes independent20entry/source comparison, JSON roundtrip, twelve structural/
JSON/dependency/source rejections and disjointness from all64current owners.
It executes123original reader paths:21bare job lookups,81complete low8property
wrappers and21property0prefixes preserving the full identifier before `0165E8`.
Three high-input aliases verify the original low8argument behavior. All20source
bytes are observed at the six actual original LDRBsites. Callee registers,
full EWRAM/IWRAM outside the original20-byte stack footprint, VRAM/OAM/palette
remain equal to their guarded inputs. These are source/reader checkpoints,
without a native-clock/full allocator/name-reader/ordinary equivalence claim.

All 231 build/232 Wine hash/mtime guards and
39 compiled input preimages remain exact. Canonical model JSON
SHA-256 is `2cea5e7cd140ce7cb19e179ce4997cf627cd514ee5410d5d6b86a9b9d7adfdb6`.

The closed268-pin/source contract and old metadata52/FFFF/A4/managed/native/CLI/
scene acceptances are reused without replay. Publication/runtime/actualCLI/
ordinary and Linux/USA/native Windows/new32:9 remain pending. No fixture,
navigation, private gameplay edit or performance/storage measurement occurs.
Evidence: `target/rom-data-slot-job-lookup-model/`.


## Managed twenty-slot job lookup and typed bus consumption

EUR e71-d70 publishes `gameplay.slot-job-lookup` in `slot-job-lookup.json`,
format `slot-job-lookup-v1-json`, with the actual `gameplay.linked-metadata52`
dependency. The generation has66files/65resources. All64previous resource
records and decoded files remain byte-identical, and the retained e70generation
is unchanged. The canonical twenty-entry model remains intact; USA stays e8-d7.

The [immutable owner](../crates/gba-core/src/rom_data/runtime/slot_job_lookup.rs)
serves exactly20u8job references at399750..399764from typed fields. Page399enters
the shared source path; counters report owned bus bytes and twenty record-mask
bits. Reads crossing either edge combine the file-derived bytes with prior
owners or raw ROM. Source addresses outside the selected projection retain
their original path. Original low8argument casts, metadata52properties/name
identifier, live slot selection, clearing, RNG and guest clocks remain live.
The twenty-entry projection introduces no guest input cap or host replacement.

One affected Windows core/frontend test build passes warning-free; the core is
compile-only. Two exact [Wine filters](../crates/recomp/src/rom_data/slot_job_lookup_runtime_tests.rs)
pass after the external disk failure described below:

- Interrupted publication/create/reuse/repair/move, all64prior records/files and
  retained e70,18transactional attach rejections and three full-set dependency
  rejections. Coherent changes to a job byte and source/file hashes still fail
  canonical authentication. Every failed attach keeps the owner and full state.
- Load/Undo, backup restore and restart share the immutable owner after its
  source directory becomes unavailable. All20altered raw source bytes still read
  correctly from the file and reach all20mask bits. Prior FFFFproperty reads keep
  their own owner and do not charge the new counters.
- Sixteen original/interpreter/compiled paths agree on complete state and guest
  clock with all20new raw bytes altered. They cover getter/property/name-ID
  prefixes, high-input alias, outside-slot20raw lookup, dynamic EWRAM/IWRAM, and
  the original12CA98mode3/single-occupied-slot19selection through CFF70clear and
  D05C8before165E8. The selected index and cleared live slot are checked; the
  name helper and ordinary actor/allocator ABI are not claimed complete.
- Both edges, widths1/2/4, three ROM mirrors and real-BIOS bus mode pass. The
  old64owner map confirms the neighboring bytes are raw. Two mixed API windows
  preserve edited raw neighbors and each charge2new bytes. CpuSet reads20new+
  4raw, FastSet20new+12raw and DMA20new+4raw, with complete state/clock equality.

The native filter observes 16 compiled job-source bytes.
All 233 build/235 Wine input hash/mtime guards and
41 compiled input preimages remain exact. Frozen frontend:
`5f80cdaaa0215b0935283cf801fe83f0ec4573eac25e28280b3154cde3c2e46a`.
Manifest SHA-256: `7ca7bef37999223b2475917c71c3cdbec164c5a6c5524c3119c2fa17a57356b7`;
dataset identity: `aa4588755ddad92406d9082335f96ca125e4c0ebad9e9bdcee0978ed06bbf97c`.

The first managed Wine attempt stopped with `StorageFull` while copying the
retained e70generation; the native filter had not started. Regenerable Linux
compiler libraries were relocated reversibly to a separate temporary filesystem,
with hash/mtime preservation. The failed log/result/scratch remain archived.
The two uncompleted filters then ran with the same frozen binaries, sources and
inputs, using temporary dataset and scratch directories. No product change or
rebuild was needed. A workspace link records the local validation root; these
private artifacts remain local and can be unavailable after temporary cleanup.
This recovery addresses an actual filesystem failure, not a storage-budget or
performance measurement campaign.

The closed source268-pin/model123-reader proof and previous families' results
are reused without replay. This closes managed publication and declared typed
bus/native paths. Actual production CLI is recorded below; ordinary positive
use/equivalence remain pending. Linux, USA, native Windows and new32:9 remain to be checked.
No fixture/navigation/private gameplay edit/performance-storage measurement/
Android/package/assistant commit/push occurs. Evidence:
`target/rom-data-slot-job-lookup-runtime/`.


## Actual production CLI for the twenty-slot job lookup

The first changed Windows production build passes warning-free, frozen
`720843b54da9089975c48ddc695cecf23c7670adc5d1f5ce3a03914a25c0c765`. The canonical executable's original hash and mtime
are restored exactly; main content is unchanged, with mtime-only Cargo
invalidation. The actual CLI is used for these checks.

The first three Wine calls pass prepare/create, no-write reuse and one-frame
old-native-cache attachment from an unrelated working directory. The isolated
resource root has66generation files/68managed files/65resources with the actual
metadata52dependency. All66generation files match the accepted e71-d70runtime
dataset, including its canonical twenty-entry job model. Reuse keeps each hash
and mtime unchanged. A workspace link to a separate temporary filesystem avoids
the actual ENOSPC encountered in the runtime stage; no further cleanup, format
change, build retry or performance/storage campaign is introduced.

The authentic read-only F09 checkpoint loads with the previous native cache and
new dataset. This single-frame result proves production attachment; it does not
establish positive ordinary use or full scene equivalence.

Generation `generation-GmxCy2`, dataset
`aa4588755ddad92406d9082335f96ca125e4c0ebad9e9bdcee0978ed06bbf97c`,
manifest `7ca7bef37999223b2475917c71c3cdbec164c5a6c5524c3119c2fa17a57356b7`.
Observed counters: `bus_reads=0 source_bytes=0 slots_used=0`.
All 304 active input hash/mtime guards and 41 compiled
input preimages remain exact, including the ROM/checkpoint/recording/native
cache/TinyCC/canonical executable and accepted runtime evidence.

Closed source/model/runtime and previous-family acceptances are not replayed.
The declared Bank120ordinary result is recorded below. Linux, USA, native
Windows and new32:9 remain pending. No fixture/navigation/private gameplay edit/Android/
package/assistant commit/push occurs. Private temporary artifacts can become
unavailable after cleanup; the recorded outcome remains separate from that
availability. Evidence: `target/rom-data-slot-job-lookup-cli/`.


## Ordinary Bank scene use of the twenty-slot job lookup

The existing EURbank checkpoint copy and its original Down8..20input are reused
for120frames,16:9/zoom0, with the actual e71production CLI and accepted dataset
`generation-GmxCy2`. The copy still matches its protected source checkpoint;
neither is rewritten, and cartridge saves are not selected. The prior A4negative/
B2positive observation remains closed; the new criterion is file-derived job
lookup use after the new owner was introduced.

The first new Bank120CLI call is positive:2bus reads/2owned job bytes/one slot
record. It selects the exact same input/state/dataset/frame range for one new
Wine fullpair. Only a five-line optional
`FFTA_STATE_TEST_REQUIRE_SLOT_JOB_LOOKUP` guard/report is added to the generic
[scene validator](../crates/recomp/src/rom_data/validation_tests.rs). Runtime,
production defaults, all previous guards, state formats and data remain intact.

One first changed Windows frontend test build passes warning-free, frozen
`f6c4291038785e3887677132e313a2a7b6f0a6313cf42180238c8d4f57553e03`.
The first exact Wine filter passes every120complete serialized Machine states
and guest clocks from frame3660through3780, central and wide framebuffers, OAM,
per-frame native/fallback dispatch and mixed/PSG/FIFOleft/FIFOright/HLE audio.
HLE floating samples are compared by bit pattern. Allfive actual sample counts
are `[263340, 263340, 31680, 31680, 263264]`. Execution is mixed; this is not an all-native claim.
The required new-owner report is2reads/2B/one slot, exactly matching the actual
CLI lead. The other19slot records retain their targeted source/runtime proof.

The CLI capture was inspected:284×160city/Bank exterior background; the bank
UI panels are absent from that raw framebuffer capture. No fully composed GUI,
whole actor/name/allocator ABI, all20ordinary slots or new32:9claim is inferred.
The fullpair compares the declared captured buffers and complete state.

All 308 active scene input hash/mtime guards and
41 compiled input preimages remain exact. The e71dataset,
checkpoint/copy/input/native cache/TinyCC/canonical executable and accepted
source/model/runtime/CLI evidence stay unchanged.

The declared ordinary child is closed. Source268-pin/model123-reader/managed/
native/CLI/F09/A4/previous scene acceptances are not replayed for their old
criteria. No new fixture/navigation/private gameplay edit/performance-storage
campaign/Android/package/assistant commit/push occurs. Linux, USA, native Windows,
new32:9 and the broader ROM TODO remain open. Evidence:
`target/rom-data-slot-job-lookup-ordinary/`.


## Live state helpers following the slot-job lookup

The exact EURentries `0D05E8`, `0D0618` and `0D0650` have a separate live-memory
classification. Their source code is authenticated independently of the preceding
job lookup; code adjacency is a discovery locator, not a data-table boundary.

- `0D05E8` returns1when any of the20first words at
  `02002E78 + 16 * index`, index0..19, is nonzero; otherwise it returns0.
  It stops at the first nonzero word. This tests nonnull words without validating
  pointed objects or proving actor liveness.
- `0D0618` counts nonzero first words of those same20live16-byte slots and
  returns0..20. It reads twenty4-byte windows, not the entire320-byte slot region.
- `0D0650` reads the live byte at `02001F68` and increments it only if its old
  value is at most98. Existing99..255values remain unchanged. No blanket clamp99
  or meaningful scalar return value is inferred.

All three ROMentry bodies ignore incoming arguments for these addresses. Their
six literal words supply fixed RAMbase/offset constants; those are executable
context support, with no referenced immutable ROMasset root in these helpers.
The mutable slot contents and counter remain guest state; exporting them into a
base resource would freeze live behavior. No new decoder/resource/owner or
revision is needed. The20loop bound does not establish the full physical extent
of the preceding ROMjob table or a global getter input limit.

68halfwords across three complete code blocks,30critical pins and six literal
words pass against the exact EURimage. Narrow even-Thumb BLencodings below370000
produce3/2/1caller candidates, retained as raw references; they are not assumed
to be every semantic caller or proof of ordinary reachability. The partial next
entry `0D0670` is outside this classification.

The source child is closed for these three entries. e71-d70/66files65resources
and USAe8-d7 remain unchanged. Existing source/model/runtime/CLI/Bank results stay
closed without replay. No build/game/test/fixture/navigation/private payload
edit/performance-storage campaign/Android/package/assistant commit/push occurs.
Static disassembly is not Linux runtime validation; Linux, USA, native Windows
and new32:9 remain pending. Evidence:
`target/rom-data-post-slot-lookup-readers/source-contract.json`.


## Isolated model for observed task parameter fragments

This e73 milestone describes the earlier two-phase model. The current e75
[phase-zero extension](#conditional-phase-zero-threshold-extension) below adds
phase0 and supersedes its current query/source-span counts; its old acceptance
remains closed.

`rom_data::observed_task_parameters` models two independent EUR fragments in
`ObservedTaskParameters`: two `PhaseThresholds` rows for phases1/2 at371065..67,
and four `VerticalCorrections` rows for indices4..7 at394E14..1C. Entries retain
their explicit phase/index, unsigned threshold or signed16 correction, plus
fixed source identity. Strict structural validation, JSON and source-byte
projection preserve all ten bytes over two disjoint spans. Exact EUR identity,
the two existing authenticated reader windows/literals and source hashes bind
the model; coherent edited fields fail source verification.

The original018DCA..18DF2 prefix increments the RAM counter first, compares its
OLD u16 value against the selected u8 threshold and advances/wraps the phase
only after that comparison. No duration units or global prelookup phase cap are
inferred. Phase0 and every other unmodeled byte remain outside this fragment.
Original0264EA..F8 shifts the task byte right once and subtracts a signed16
correction from projected r2. Both low-bit aliases are preserved. Earlier
indices0..3 retain the existing byte-property owner; indices8..127 remain outside
the model. The four-row fragment does not establish a physical-table extent or
new guest cap.

One first Windows frontend build passes without diagnostics; frozen hash
is8ce94211f4b4469de4e5a0471eb09969ede481ddf6de998d6cb157985aba8122. One reduced
Wine filter passes independent fields, all ten reconstructed bytes/two spans/
boundaries, strict JSON/negative-signed roundtrip and27structural, coherent,
unknown-field, range, source and truncation guards. Eighteen original prefixes
pass: ten phase1/2 cases with old counters0/7/8/9/65535, and eight task bytes8..15
for correction aliases and subtraction across signed/unsigned32 boundaries.
The expected RAM counter/phase changes, all other RAM, OAM/VRAM/palette and
callee/control registers agree with the model contract.

The private canonical model hash is
4b52c5f12f7633de0b1f790c5182ec5a727150a9460eb358eac3f41374788618.
All79selected input/frozen-executable guards and compiled implementations stay
exact. Both existing hubs differ only by module declarations. The production
extraction/owner pipeline, EUR e72-d71/66files65resources/current76OBJlists and
USAe8-d7 remain unchanged; these ten bytes are disjoint all current owners and
are not yet published. Completion helper retires zero paths.

The isolated model milestone is closed. Its later managed/runtime integration
is recorded below; actual CLI and ordinary new-owner checks remain pending. The closed source contract and two-
list/source/model/runtime/CLI/scene proofs are reused without replay. The452
lower audit bytes remain separate. Linux/USA/native Windows/new32:9 remain
unverified; there is no new fixture/navigation or performance/storage campaign.
Evidence: `target/rom-data-observed-task-parameters-model/`.


## Managed observed task parameters and typed bus consumption

EUR e73-d72 publishes `observed-task-parameters.json` as the bounded resource
`gameplay.observed-task-parameters`, format `observed-task-parameters-v1-json`.
The two independent field groups keep their established model and source
identities: two unsigned phase thresholds and four signed16 vertical corrections,
over exactly ten bytes/two spans. There are no fabricated foreign dependencies.
The generation now has67files/66resources; every65earlier file/record, the current
76OBJlists and the e72generation are retained. USA stays e8-d7.

The new immutable owner reconstructs only371065..67 and394E14..1C on candidate
pages371/394. It combines each byte with the preceding owner's result or raw
ROM, preserving phase0/other phase queries, old correction owners and unmodeled
indices. Original increment/OLD-counter compare/phase-wrap and signed-load/
subtraction instructions remain live. Guest timing, CAPI/native ABI, mutable
machine fields and save format do not change. Coverage counters distinguish
threshold/correction bytes and the two/four used rows; they are outside snapshots.

The first Windows build compiles the core but finds two omitted arguments in
historical frontend budget tests. Only those two zero arguments are corrected;
the archived failure and source preimage are retained. The incremental frontend
retry passes without diagnostics, frozen hash
1823c1ab2f14e02fc9e016a073c268e5ef71454a8c1b969fd75f46f04276d694.
Two first exact Wine filters pass. Managed checks cover interruption, create/
no-write reuse, repair of damaged/missing data, relocation,13transactional attach
guards and three full-set guards. Coherent edits to either field kind, malformed
or omitted rows, source plans/hashes/dependencies/revisions preserve the active
owner and complete guest state. Directory-unavailable Load/Undo/backup/restart
retain the owner; all ten bytes and six rows remain readable with raw altered.

Twenty-four original/interpreter/native prefixes have identical complete state
and guest clock with all ten raw source bytes altered. Cases include threshold
boundaries/old-u16 overflow/phase wrap, all eight low-bit correction aliases,
phase0/3/255 and correction inputs0/16/255. Both edges, all widths/three mirrors/
real-BIOS bus and six DMA/CpuSet/FastSet transfers pass. Mixed native API reads
combine2new+2old typed bytes even when both raw sources are altered, and2new+
2edited raw bytes around the phase fragment. Native API serves26typed bytes;
316original instructions/24native dispatches describe coverage only.

All67file/source checks pass. Dataset identity:
fe0839b7f50a40333d72318a573a05a85c9bb319a1f38c2060949022710ff207;
manifest SHA256ced88a054f0f999c4476605d886e3a2ba9b32b21aac96fc3bb198f87290c6bdd.
The published JSON exactly matches the model's4b52c5f12f7633de0b1f790c5182ec5a727150a9460eb358eac3f41374788618.
All74selected input/frozen-executable guards and compiled implementations stay
exact. Required completion retires only interrupted/moved fixture copies;
accepted offline data, current executable and logs/results/preimages remain.

Managed/runtime, actual production CLI and the declared ordinary12frame
comparison below are closed. Broader ordinary coverage remains separate. No completed model/source/ABI/scene oracle,
fixture/navigation or performance/storage campaign is repeated. Broader inputs,
full task/allocator ABI,452lower audit bytes and Linux/USA/native Windows/new32:9
remain separate or unverified. Evidence:
`target/rom-data-observed-task-parameters-runtime/`.


## Actual CLI for observed task parameters

CLI acceptance finishes on2026-10-27 using one warning-free Windows production
build, frozen hashc7f47bd4fdf6263845fdf0cfc3440b3e30fd79fc19a15079231d9417d4112f94.
The canonical executable's original hash/mtime are restored exactly; main source
content stays unchanged with mtime-only Cargo invalidation.

A user interruption leaves the first prepare without a current pointer or final
result. Read-only process/artifact checks confirm incompleteness; its generation
and log are retained in `aborted-cli-prepare`. The same frozen CLI then passes
create/reuse/oldcache-oneframe, all child exits0, from an unrelated directory.
All67generation files match the accepted runtime dataset, with69managed files,
66resources/two new spans10B/no dependencies. Reuse preserves every managed hash
and mtime. No accepted command or build is repeated to reconstruct context.

The first F09 frame reads one threshold byte/one phase and no corrections. Its
both-kind presence gate is explicitly negative and preserved. A new call at the
12frame bound from the retained source audit uses20reads/28typed bytes:
12threshold bytes/16correction bytes, both phases and all four correction rows.
It uses the same original checkpoint/input/cache and16:9. This establishes the
ordinary bound; it is not a complete-state equivalence result.

All145selected input/output/frozen-executable guards and implementation content
stay exact. The two userAtlas edits remain unchanged and unattributed. Artifact
completion retires zero paths and retains the interrupted preparation. Actual
CLI and the later12frame ordinary full-state pair are closed. Linux/USA/
native Windows/new32:9 and broader scenes stay open; no new fixture/navigation
or performance/storage campaign. Evidence:
`target/rom-data-observed-task-parameters-cli/`.


## Ordinary twelve-frame equivalence for observed task parameters

The declared ordinary child uses F09guest frames8476→8488 because the actual
CLI positively reaches both parameter kinds and all six rows at that12frame
bound. The first-frame correction-negative and interrupted preparation remain
closed evidence. Only five optional guard/report lines are added to the existing
scene validator; its frame loop is unchanged. The first affected Windows frontend
build passes without diagnostics, frozen hash
isde380af6bf577eafd28c2b7e3c0a87dacb22bf3dae53b922f8b29a95e3c68ae3.

One exact Wine filter with the current e73 CLI dataset, original checkpoint/
input/cache and16:9 passes every complete serialized Machine state and guest
clock, central/wide captured buffer, OAM, native/fallback dispatch and all mixed/
PSG/FIFO/bitwise-HLE audio. All five streams have actual sample counts
`[26334, 26334, 3168, 3168, 26258]`. The new guard requires both kinds/all six
rows. Its20reads/28source bytes/12threshold bytes/16correction bytes/2phases/4rows
exactly match CLI.88123native/279744fallback dispatches describe coverage only.

All76selected input/frozen-executable guards and original state/input/cache/
current67file dataset/canonical executable remain exact. The source preimage
confirms the exact five-line addition and no other implementation change; the
two userAtlas edits remain unchanged and unattributed. Required artifact
completion retires zero paths.

Source/model/managed/runtime/actual CLI and this declared ordinary child are
closed. The proof is bounded to twelve frames; broader scenes/indirect sources,
full task/allocator ABI, final composed GUI and new32:9 remain open. No prior
source/model/runtime/CLI/collector/scene acceptance, fixture/navigation or
performance/storage campaign is repeated.452lower audit bytes and Linux/USA/
native Windows remain separate or pending. Evidence:
`target/rom-data-observed-task-parameters-ordinary/`.


## Conditional phase-zero threshold extension

EUR e75-d74 extends the same `gameplay.observed-task-parameters` file with the
conditional phase0 byte at371064. The already authenticated original18DCA–18DF8
reader and18DF4 literal establish base371064; the three conditional phases0/1/2
have unsigned thresholds16/8/8. The source span grows from2B at371065 to3B at
371064. The earlier two rows and four signed correction rows are exact, giving
11source bytes in the same two independent spans3B/8B. Source SHA256 for the
three thresholds isee8357f0303dac80be96e10b1b49913c294c163771824fca6152057a6e1da957.
This neither establishes a prelookup global phase cap nor changes the original
OLD-u16-counter comparison, increment/store, wrap or outside-query behavior.

`PhaseThresholds::threshold` now supports0–2 and returnsNone for3–255. Runtime
coverage reserves three phase bits before the four correction bits, so phase0
and correction4 remain independent. The owner composes raw edges with allthree
file-derived bytes; the correction source/earlier owners and guest logic remain
unchanged. File format and count remain68files/67resources. All66other e74
resource records/files,80OBJlists and the earlier10parameter bytes are retained.
USA stays e8-d7; no Machine/CAPI/save/native-cache ABI changes.

One first Windows frontend build is warning-free. One Wine filter passes four
new original phase0 prefixes (old counters0/15/16/65535), seven new attach guards,
six original/interpreter/native complete-state-and-clock prefixes (four phase0,
two outside3/255), four explicit compiled phase0 bytes with raw371064 altered,
disjoint3phase/4correction coverage, all11typed bytes/raw edges and three DMA/
CpuSet/CpuFastSet full-state comparisons. Existing prefix helpers changed only
visibility; old1/2/vertical/constructor acceptance was not replayed.

One first Windows production build preserves the canonical executable's hash/
mtime and main content exactly. A single actual Wine CLI auto-prepare/runc call
uses the existing F09 snapshot/input/cache for a NEW28frame bound:8476–8504,
68generation/70managed files, all68equal the accepted dataset. The CLI child exits0
and uses36reads44B/28threshold16correction bytes/all3phases4rows. Its private log
matcher initially expected the explicit prepare-subcommand format; read-only
finalization recognizes `resources: created` for auto-prepare without rerunning
the command. These counts prove new phase0 use after the old1/2 wrap.

The same frontend executable then passes one Wine28frame fullpair: every
serialized state/clock, central/wide framebuffer, OAM, dispatch and all mixed/
PSG/FIFO-left/FIFO-right/HLE-bit audio comparisons. Actual samples are
[61446,61446,7392,7392,61370];207600native/650135fallback are coverage only. All
seven parameter rows are required; counts match the actual CLI exactly. The
optional five-line `FFTA_STATE_TEST_REQUIRE_PHASE_ZERO_THRESHOLD` guard leaves
the existing comparison loop byte-identical when removed. This is the newly
positive28frame criterion, not a repeat of the closed12frame milestone.

All215selected input/output/frozen hash-mtime guards and compiled source content
pass. Required artifact completion finds zero disposable paths. Dataset identity
eefc7e329ae9bb6104c63867e5ba6331f2466a41752e1237fce92757694aac86,
manifestb43670c8212648ee249874f261b10e4ce5bbaa01bcfeb102e0aa6d8b065dd351,
parameterJSON9c9de34b938d53b4a2fba244d615226b52e3f03d71e03ec0928b01db824a8bee.
No new gameplay fixture/navigation or performance/storage campaign belongs to
this phase-zero unit. Constructor-animation ordinary discovery remains a
separate partial child;371034signed-byte source, broader scenes/all-use/physical
archive extents and Linux/USA/native Windows/new32:9 remain open. Evidence:
`target/rom-data-phase-zero-threshold/` (`source-contract.json`,
`windows-phase-result.json`, `windows-cli-positive28-result.json`,
`windows-ordinary28-result.json`, `preservation-result.json`, `artifact-cleanup.json`).


## Conditional European task-cycle delta source and model

`task_cycle_deltas::Catalog` authenticates a conditional48-byte projection at
EUR371034–371064 as48signed-i8 increments. It checks the exact EUR image, the
complete18DAC–18E5C mode gate/reader/literals and the1464EC–1465A2 nonzero-divisor
helper. The source hash is
a586d9892013a2a3c8dce2bd1629b4f6c611fed7b53e6dbb4a6ba542f13db020.
Both source literals18E18/18E58 point to08371034. The full48-byte projection is
disjoint from all67e75 resource owners; immediately following371064–371067
already belongs to the independent phase-threshold resource.

The entry18DAC copies its task argument to r4 and flags from task+10hex to r5.
A nonzero task firstword and flag mask02 enable the update. Mask04 selects the
separate threshold path; when clear, the signed delta path tests mask08. It
loads the OLD unsigned byte at task+12hex, stores its increment truncated to u8,
and uses the OLD byte for the unchecked lookup. Mask08 set uses LDRSB at18E10
and subtracts the delta; clear uses LDRB at18E2A followed by LSL/ASR24 and adds
it. Both store the low16bits into task halfword+8. No coordinate axis, physical
unit or task lifetime is inferred from that field.

Afterward the reader reloads the already stored u8 increment, passes it as r0
with r1=48 to1464EC and stores the return as the new phase. This helper returns
the unsigned remainder in r0: inputs below48 return directly; larger inputs
use scaled subtraction, track speculative fractional subtractions in r2 and
reverse those fractions at146574–14659C before returning. The fixed nonzero
argument excludes the divisor-zero error branch. MOV PC,LR preserves Thumb.
Thus newphase is `old.wrapping_add(1) % 48`, including old255→0, rather than a
remainder computed before the byte wrap. The0–47domain follows normalization;
it is not a check before the original lookup or proof of every initializer.

The lossless JSON model has a fixed source offset and ordered phase0–47 entries
with signed-i8 delta fields, rejecting unknown fields and invalid signed ranges.
`delta(48..255)` and byte queries outside the projection return None. Source
verification rejects coherent value edits. Guest lookup indices48/49/50 read the
previous phase-threshold owner; other indices may reach other owners/raw ROM.
No guest clamp or arithmetic replacement is introduced. Managed publication and
direct runtime consumption are separate remaining children; this isolated model
keeps e75-d74/68files67resources and USA8-7 unchanged.

One first Windows test build is warning-free; the first reduced Wine filter
passes all48rows,23rejection guards,58original reader prefixes and eight helper
boundaries. These include signed add/subtract and low16overflow, prelookup
outside indices48/49/50/254/255, stored-u8 wrap and complete RAM/callee-register
guards. All77selected input/frozen hash-mtime guards and compiled sources pass. No ordinary scene or managed/native consumption is
claimed by this source/model test. Linux/USA/native Windows/new32:9 remain to do;
no performance or storage measurements. Private source/model evidence is under
`target/rom-data-task-vertical-deltas/`.


## Managed task-cycle deltas and typed consumption

EUR e76-d75 registers `gameplay.task-cycle-deltas` in
`task-cycle-deltas.json`/`task-cycle-deltas-v1-json`, one48-byte source span and
no immutable dependencies. It appends the resource after the67prior entries,
leaving their file bytes, records and coverage order intact:69generation files/
68resources. USA stays e8-d7. Preparation, source equality, file hashes, coverage
and ordered source binding use the existing transaction boundary. Coherent
signed-value edits and metadata/source edits must fail without replacing the
attached owner or changing serialized guest state.

The private typed owner serves only371034–371064 on page371, composing every
byte with an earlier owner or raw memory. In particular an unaligned C-API
read32at08371062 includes the final two new delta bytes and the first two old
phase thresholds; each owner supplies its own bytes. Indices48/49/50 still reach
that earlier owner. The original task's sign handling, byte increment, wrapping,
helper call and stores execute unchanged; there is no guest input clamp. A
48bit usage mask tracks observed rows outside guest serialization, alongside
bus-read and source-byte counts. These are coverage counters, not performance
measurements. No Machine/C-API/save-state/native-cache ABI changes.

One first Windows frontend build is warning-free. One first focused Wine
filter passes69files/68resources with all67previous resource records/files exact,
injected interruption at the new file, nine transactional attach failures and
two full-set presence checks. Eight original/typed-interpreter/compiled-native
prefixes match complete serialized state and guest clock with all48raw source
bytes altered; five explicit compiled new-byte reads prove native consumption.
Both signs and stored-byte/helper wrap are covered; outside48/254/255 preserve
prior/raw reads. The106compiled instructions/37dispatches are coverage only.

The same filter verifies all48typed rows, mixed read32at371062 with two bytes
from each owner, raw outer edges and ROM mirrors, plus three fullstate-clock
DMA/CpuSet/CpuFastSet transfers crossing into the prior threshold owner. The
attached owner survives unavailable files, failed reattachment, state load and
slot Load/Undo, with continued typed reads from altered raw bytes. All154actual
input/output/frozen hash-mtime guards and compiled implementation hashes pass.
Required artifact completion removes the disposable interrupted copy, retaining
the69-file accepted dataset, original inputs, logs/results, preimages and frozen
executable. Dataset identity:
d4f66549ea79aa8c45be7f44484056d2f92daeb754a459f09826473635368254;
manifestbd0881e0c16abbf9602a1faefd2243defbd64be3c884b37962b24081060ddf3b;
cycle JSON2e5b3fab16b60356084606eba7ed856a7e6c0bae5cde6e1abcbd7a9a333a3f45.

The completed source/model filter above remains closed. Actual production CLI
and a positive ordinary48frame scene are verified below.
Linux/USA/native Windows/new32:9 remain pending. Evidence locator:
`target/rom-data-task-cycle-runtime/`.


## Actual CLI for task-cycle deltas

One first Windows production build is warning-free; the frozen CLI hash is
d83ade6ca106d2dfe95945326d48188e79148e3a591e65e368f0dbd3ad30e2bb.
The canonical executable hash/mtime is restored exactly and main source content
is unchanged (only Cargo invalidation mtime updated). Three first Wine commands
pass: explicit prepare, reuse and runc with zero frames. All69generation files
match the accepted Rust dataset, all68runtime resource IDs/hashes match the
manifest, the new owner registers48rows and the existing native cache loads.
The entire71-file managed path set, hashes and mtimes remain unchanged after
reuse and startup. All226actual input/output/frozen guards and compiled source
hashes pass. There are zero guest frames/native dispatches/fallback steps and
zero cycle-read counters: this proves attachment, not positive ordinary use.

Dataset identity/manifest/cycle-file hashes match the runtime evidence above.
Private evidence under `target/rom-data-task-cycle-cli/` includes
`windows-build.json`, `windows-cli-processes.json`, `windows-cli-no-write.json`,
`windows-cli-summary.json`, `preservation-result.json` and cleanup receipt.
A source-backed normal scene reaching the signed cycle mode is now verified
in the ordinary48frame criterion below. No task flag was manually forced. Linux/USA/native Windows/new32:9 stay
pending, with no new gameplay fixture or measurements in this CLI unit.


## Ordinary European task-cycle scene

The signed-cycle family now has one complete ordinary EUR/Wine acceptance on
a newly selected48frame neutral-input Bank bound, guest3660–3708. It uses an
exact byte/hash/mtime copy of an existing normal Bank snapshot, the current
actual-CLI69-file e76-d75 dataset, and the unchanged original native cache. No
navigation, guest RAM/ROM/task mutation, cartridge save write or replay of the
old Bank12/F09/source/model/runtime acceptance was needed.

Source inspection found the initializer at18D6C: low-u8 r3zero selects default
flags03 and resets phase0, with callbackr2/context r1. The generic015E48 caller
selects03or07 according to owner halfword+14mask0100 and adds08 for maskC0==80.
The raw Thumb-BL inventory has11initializer,3update and89flag-update candidates;
these are leads with inspected windows, not a complete authenticated call graph.
Read-only header/payload-hash-validated inspection of three existing normal
snapshots finds Banktask02023CA4=root02022F64+D40, flags03/phase21/context02023C84/
callback08018FC5. Its address matches the5C1F8 flag-update caller. That caller's
argument03alone is not a universal signed-mode proof: helper18E5C preserves old
mode04/sign08 when the new flags include01. The snapshot supplies actual03mode
evidence. F09start/end candidates instead have07/threshold mode. RAM candidates
alone are not liveness proof, and no particular task is attributed to each read.

One existing frozen production CLI observation of the selected neutral48frames
exits0 and consumes48reads/48source bytes/all48phases. The managed71-file pathset,
hashes and mtimes remain unchanged. No production rebuild is repeated. One first
Windows frontend build for a five-line optional positive-use guard is warning-free,
frozen843b6f39bfc277e7b934b1e8ab1b803753f75d645de3f088a04a7604c8cfe77d.
Removing only `FFTA_STATE_TEST_REQUIRE_TASK_CYCLE_DELTAS` restores the old
comparison module byte-for-byte.

One first exact Wine fullpair passes every serialized state/guest clock,
central/wide framebuffer, OAM, dispatch and all mixed/PSG/FIFO-left/FIFO-right/
HLE-bit audio comparisons across those48frames. Actual sample counts are
[105336,105336,12672,12672,105260];96165native/333103fallback are coverage only.
The guard requires all48rows and its48/48/48counts exactly match the actual CLI.
All97selected input/output/frozen hash-mtime guards, compiled implementations
and the old-loop preimage pass. Required artifact completion finds zero
eligible paths. Private evidence under `target/rom-data-task-cycle-ordinary/`
includes source/caller/snapshot reports, `windows-cli-positive48-result.json`,
`windows-scene-build.json`, `windows-ordinary48-result.json`, preservation and
cleanup receipts; snapshots/input/image remain outside Git.

This closes the declared cycle source/model/publication/runtime/CLI/ordinary
children, while full ROM migration remains open. Coordinate axis/unit, every
initializer/task lifetime, complete physical extent/all-use and other scenes
are unproved. Constructor-animation ordinary coverage remains independently
partial; its four negative routes are not reopened. Linux/USA/native Windows/
new32:9 remain pending; no performance or storage campaign.


## European encounter unit templates and shared ownership

The authenticated442 encounter-header backlinks now define a complete physical
partition of2,850 unit templates at `6EA048..70B6A8`:48 bytes per record,
136,800 bytes with SHA-256 `15cc1b488912bf0609d6e2bc45cd3f8b28fcb5eb414b1aa3b32fac60199d636e`. The cached header counts and
pointers match every contiguous group and the original CE18C importer advances
by48. Observed counts1..13 are data values, not a guest limit. The importer
still uses its live `r2` bound and skips occupied264-byte unit slots. This is the
header-linked catalog; no census of all possible template sources is claimed.

All records reconstruct independently, preserving the following layout:

- Five separate bytes00..04, with descriptor/job selectors and original zero
  fallback/override/generated-level branches retained.
- Three bytes05..07 copied to live unit fieldsF6..F8; five equipment halfwords
  08..10, also copied as exactly10 bytes by the original helper; one full
  halfword12 loaded before truncation to live unit byte105.
- Twenty physical bytes14..27 used by the dynamic bit reader, separate bytes28
  and29 for optional live substructure fields, and full16-bit flags2A ORed into
  the existing live flags.
- Separate control bytes2C and2D: nonzero2C gates the original callback that
  replaces live unit word0 and sets flag106; nonzero2D writes live unit byte100.
  Bytes2E..2F remain opaque for the inspected importer/helpers. Their original
  zero values do not authorize rejecting or normalizing edited nonzero bytes.

The bit reader uses `template[0x14 + (i >> 3)] & (1 << (i & 7))`, with `i`
derived from the live unit/job count. There is no proven20-byte or160-bit guest
cap; retain out-of-projection prior/raw behavior. The physical20-byte field is
not permission to replace the original loop, randomness or live rules. Full
importer/all-caller execution remains a later verification scope.

All14,250 equipment references fit the existing376 parsed items. Actual byte00
values are special1 or valid metadata14 IDs2..94; actual byte01 values fit the
116 metadata52 job owners. These are source/reference checks, not observed-value
caps for a lossless model. Byte01 zero is still an original fallback branch.
At e81, the later unconditional metadata14 lookup for descriptor1 reached a
row1 prefix outside that revision's owners. The later e97 packed-lookup owner
covers the same physical bytes; see the controlled alias proof below. No
metadata14 row or guest fallback is invented.

The existing `gameplay.constructor-alternate-templates` owner already has
`6ECA78..6ECB38` (192 bytes), records225..228 in zero-based physical order,
all four in encounter header29. Their full48-byte projections match. The new
ownership plan must skip these bytes, retain their prior owner/statistics and
validate full-record coherence, with mandatory encounter-header and constructor
alternate dependencies. Its two new fragments are:

- `6EA048..6ECA78`,10,800 bytes,
  SHA-256 `4bc593217bf764f851ffd363838e7463d70ccbeac02eba50d534e0833ead53c5`.
- `6ECB38..70B6A8`,125,808 bytes,
  SHA-256 `bbbead1d73e9cf995a8f3a15a1d81c3dc5210fd628c4c353bf2415cb6b00e7d5`.

Together they add136,608 bytes disjoint from all49,795 source spans of the72
accepted e80 owners. The full source authentication includes the192 shared
bytes; the new byte projection must omit them. Item, metadata14 and metadata52
owners are identified separately from shared physical ownership.

Five new bounded windows complete the importer tail and its two template
helpers, reusing three closed header/constructor/metadata14 windows. All39
instruction pins, four direct BL targets, complete record projections, shared
coherence and41 actual preservation guards pass. No new build, Wine/game test,
checkpoint, global root census, old acceptance replay or performance measurement
occurs. Private evidence is in `target/rom-data-encounter-unit-templates/`:
`source-contract.json`, `reader-fields.json`, `source-windows.json`,
`partition-analysis.json`, reconstructable `template-records.json`, header groups,
two-span plan and final/preservation/cleanup receipts.

The next criterion is a strict lossless model with header/shared/reference
coherence and one focused Wine original-reader proof, followed by managed
publication, typed consumption and ordinary use. Schema1/e80-d79 and USAe8-d7
are unchanged. Coordinate payloads, global/all-caller/full-ABI proof, Linux,
USA, native Windows, new32:9 and the full ROM TODO remain pending.


## Typed encounter unit templates and original-reader proof

`encounter_unit_templates::{Record,EncounterUnitTemplates,Catalog}` now models
all2,850 header-linked48-byte records losslessly. Each record retains its
physical index/offset and encounter-header/ordinal metadata. Separate u8, u16,
fixed arrays and opaque-tail fields reconstruct the full136,800 source bytes.
Strict JSON rejects unknown fields, wrong fixed-array lengths and numeric types;
structural validation checks fixed physical count/order/offsets. It does not
require observed value ranges, zero opaque bytes or canonical flags.

Dependency validation is separate:442 encounter headers must partition the
records with matching pointers/counts/header IDs/ordinals; all four constructor
alternate records must match their complete48 bytes; equipment, descriptor and
resolved job selectors must reference actual parsed item/metadata14/metadata52
owners. Byte01 zero retains the descriptor fallback or descriptor1's direct
job0 path. The descriptor1 metadata14-row1 prefix was outside the e81 owners;
the later e97 packed-lookup owner covers its physical bytes. Full source
authentication checks the exact EUR ROM, original reader windows, full
source digest and decoded model. No guest constructor, live importer, random
rule or dynamic bit loop is replaced.

Two source spans contain136,608 newly owned bytes. `byte_at` deliberately
returns `None` for the old192-byte constructor range, preserving prior ownership.
A shared-record edit leaves both new spans unchanged, but fails full48-byte
constructor coherence and source authentication. Header grouping/reference
checks also remain distinct from lossless shape checks. The physical `record`
lookup is diagnostic; it does not introduce guest index truncation or a cap.

One warning-free core-only Windows build `e0ae0d5c..` uses512 stable source files
(224 core inputs), based on the accepted ordinary source copy plus
only the new model/test and module wiring. Only the affected core-test fingerprint
is isolated; no global clean, old source edit or frontend build occurs. One
focused Wine filter passes38 guards and2,100 selected original prefixes:
1,020 actual single-load cases across distinct source field values and boundary/
shared records, plus1,080 original dynamic-bit prefixes. The latter include120
indices beyond the physical20-byte bit field, exercising control/tail/next-record
and raw-after-catalog bytes without inventing a160-bit guest cap. Opaque means
no dedicated field interpretation: the generic dynamic reader can still alias
these bytes at out-of-field indices.

Actual addresses/widths/destinations/values, single-load register/flag/PC
preservation and dynamic-bit results/register bounds are checked. RAM, VRAM,
OAM, palette and the ROM remain exact. The selected reads cover1,531 distinct
newly owned bytes,102 prior-owned shared bytes and four raw bytes outside the
catalog; this sample does not establish execution coverage of every field in
all2,850 records. The full source projection is independently checked for all
136,800 bytes, including the192 prior-owned bytes. The17,232 guest instructions
are coverage only, not performance measurements or full importer ABI proof.

All34 actual model-unit guards,512 frozen source hashes and
41 closed source-contract guards remain exact; artifact completion retires zero
paths. Evidence is retained under `target/rom-data-encounter-unit-template-model/`:
independent model/probes/coverage/spans, source snapshot, build and Wine results,
static probe-input check and final/preservation/cleanup receipts. No new ordinary
fixture/navigation, prior constructor/header/source/ordinary acceptance replay
or performance campaign occurs.

Managed publication and typed consumption are next: e81-d80/index72,
`encounter-unit-templates.json`, with explicit header/constructor/item/metadata14/
metadata52 dependencies, source pages6EA..70B and the shared192-byte hole.
Actual CLI and an ordinary positive pair follow. Current schema1/e80-d79 and
USAe8-d7 remain unchanged. Linux, USA, native Windows, new32:9, coordinate
payloads, global/all-caller/full-ABI verification and the full ROM TODO stay open.


## Managed encounter unit templates and typed guest reads

EUR e81-d80 adds `encounter-unit-templates.json`, resource
`gameplay.encounter-unit-templates` at index72:74 generation files and73 resources.
All72 previous resource records/files remain exact, and USAe8-d7/schema1 remain
unchanged. Five explicit dependencies bind encounter headers, constructor
alternates, item records, metadata14 descriptors and metadata52 jobs. Strict
parsing, full source authentication, header partition/full48 shared coherence and
reference checks precede transactional activation.

The immutable owner projects the two authenticated fragments (136,608 bytes),
leaving the192 constructor bytes with their existing owner. Nine byte classes
separate selectors, argument triples, equipment, auxiliary halfwords, ability
bits, optional bytes, flags, controls and opaque bytes. Record/header usage masks
count newly owned reads; a shared-only read does not claim a new record or header.
Per-byte composition retains prior owners/raw bytes through mixed reads and ROM
mirrors. Both the global routing gate and local owner cover source pages6EA..70B.
Original guest algorithms, dynamic bit indexing, live importer limits, randomness,
Machine/C API, native-cache and save ABI remain unchanged. The64MiB parser input
guard bounds malformed files; no storage/performance campaign is performed.

One warning-free Windows integration build `3d4b2af2..` uses514 stable source
files from the accepted512-file model copy plus integration paths. Parallel state
diagnostics/Debug/frontend work is excluded. Only affected core-library/test
fingerprints are isolated, preserving old sources and executables. Private edit
preparation stopped on mismatched inherited presence/constructor anchors and an
isolated-script variable; only unfinished edits resumed from saved preimages.
Budget-call arity was checked statically before this first build. No failed build
or replay of the closed source/model/header/constructor/ordinary proofs occurs.

One reduced Wine filter passes new-file interrupted publication,14 attach guards
and seven full-set guards, retaining the prior owner and complete machine state
on activation failure. The27 original-ROM/interpreter/compiled-native prefixes
match complete states and guest clocks with all136,800 raw template bytes
poisoned after Load/setup. They include actual byte/halfword loads and dynamic
bit indices beyond the physical20-byte field, shared/next-record/raw-after-end
reads and ROM mirrors. Native calls explicitly consume
25 newly owned bytes and8 prior-owned bytes;
32 compiled instructions are coverage only, not full importer ABI proof.

The full bus proof reads all136,608 new bytes plus192 old bytes while raw source
is poisoned. Exact class counts are14,230 selector,8,538 argument,28,460 equipment,
5,692 auxiliary,56,920 bit,5,692 optional,5,692 flags,5,692 control and5,692 opaque
bytes. It touches2,846 new records and441 headers; the four old records/header29
stay with the constructor owner. Widths, mirrors, shared-hole crossings, page
boundaries, changed raw outer bytes and an older owner also pass. Load, slot
save/load and Undo retain the immutable owner while dataset files are unavailable.

DMA3, CpuSet and CpuFastSet match complete states/clocks across the full template
range and a raw suffix. DMA uses34,202 words in32-bit mode, CpuSet68,404 halfwords
and CpuFastSet34,208 words. All destinations start at EWRAM10000 and fit; no
oversized16-bit DMA length or wrapping destination is used. All215 actual
guards,514 integration source hashes and512 closed model source preimages remain
exact. Artifact completion retires only the interrupted dataset copy, retaining
the accepted offline dataset, source preimages, executable and results.

Private evidence is retained under `target/rom-data-encounter-unit-template-runtime/`:
build/filter results, native and bus/lifecycle result, final/preservation/cleanup
receipts, accepted dataset and source snapshot. Dataset identity is
`2b624164053d24680f9a7914a5a1469ef38a62f813c78217456488379079af90`, manifest SHA-256
`7b2e21ae7690aa07028599957faaa74dfe4fe46d4e395632b088ddbb94824d53` and new JSON SHA-256
`037cd9f9783fc98b95fb9b69d05fb1e09bf2f3888072c7bd17f9ef6e42153788`.
Actual production CLI/create-reuse/no-write/startup and one positive ordinary
pair are next. This integration is not full importer/ABI, all-caller/global
archive or coordinate-payload proof. Linux, USA, native Windows, new32:9 and the
full ROM TODO remain pending; no new ordinary fixture/navigation or metrics.


## Actual encounter unit-template CLI and ordinary consumption

The actual e81-d80 Windows production CLI now passes three Wine commands:
prepare creates the generation, a second prepare reuses it without writes, and
normal `runc` enters White Flowers from the retained Giza menu. All74 generation
files match the accepted runtime dataset; all73 logged resource IDs/hashes match
the manifest. All76 managed files retain hashes and mtimes through reuse and
normal startup. The five dependencies and two source fragments retain the192
prior constructor bytes. The original28859 translated blocks load.

Exact normal state/input copies cover guest19409→20109 (700 frames). Template
usage is `{"ability_bit_bytes": 41, "argument_bytes": 15, "auxiliary_bytes": 10, "bus_reads": 186, "control_bytes": 10, "equipment_bytes": 80, "flag_bytes": 10, "headers_used": 1, "opaque_bytes": 0, "optional_bytes": 10, "records_used": 5, "selector_bytes": 35, "source_bytes": 211}`. Positive byte classes are
`selector_bytes, argument_bytes, equipment_bytes, auxiliary_bytes, ability_bit_bytes, optional_bytes, flag_bytes, control_bytes`; unobserved byte classes are `opaque_bytes`.
The selector/argument/equipment/flag positive-use criterion is satisfied before
selecting one ordinary full equivalence pair. Usage counts are correctness
coverage, not performance measurements. This single battle-entry case does not
establish all2,850 records, all442 headers, every branch or full importer ABI.
Any zero class remains covered separately by the targeted bus/source/native
proofs, without adding navigation merely to increase a counter.

One warning-free production build `afeaef25..` uses the accepted514-file runtime
source copy, excluding unrelated Debug/frontend changes. Only the affected
production fingerprint is isolated; unchanged core artifacts are reused and the
canonical executable's hash and mtime are restored exactly. All184 actual
guards and514 frozen source hashes pass; artifact completion retires zero paths.
Evidence is retained under `target/rom-data-encounter-unit-template-cli/`: build,
three command logs, no-write/summary/final/preservation/cleanup receipts, exact
normal copies and the production executable. The actual dataset is
`target/rom-data-encounter-unit-template-cli/windows-cli/resources/8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632/v1/e81-d80/generation-GJRgcu`.

No new fixture/checkpoint/navigation, closed model/runtime/header/constructor
acceptance replay or performance campaign occurs. One ordinary full pair with
all13 usage fields equal to this CLI run is next. Linux, USA, native Windows,
new32:9, coordinate payloads and the remaining ROM TODO stay pending.


## Ordinary encounter unit-template battle-entry equivalence

One Wine ordinary equivalence pair now closes the retained700-frame Giza menu
→White Flowers deployment case, guest19409→20109, using the actual e81-d80 CLI
dataset. Every complete machine state and guest clock matches the original-ROM
path. Classic, central and wide images, OAM, native/fallback dispatch and all
five audio streams also match. Dispatch counts are `[3316146, 8054486]` and audio
sample counts are `[1536150, 1536150, 184800, 184800, 1536026]`. These counts are correctness/coverage
evidence; no performance measurement or comparison is made.

All13 unit-template usage fields equal the production CLI exactly:
`{"ability_bit_bytes": 41, "argument_bytes": 15, "auxiliary_bytes": 10, "bus_reads": 186, "control_bytes": 10, "equipment_bytes": 80, "flag_bytes": 10, "headers_used": 1, "opaque_bytes": 0, "optional_bytes": 10, "records_used": 5, "selector_bytes": 35, "source_bytes": 211}`. The eight semantic byte classes are positive,
covering five template records in one encounter header. Opaque ordinary usage
remains zero, covered separately by the source/full-bus proof. This is one
positive battle-entry case, not all2,850 records, all442 headers, every conditional
initializer path, full importer ABI or global archive coverage.

An optional five-line `FFTA_STATE_TEST_REQUIRE_ENCOUNTER_UNIT_TEMPLATES` block
requires positive selector, argument, equipment, auxiliary, bit, optional, flag
and control-byte use, and reports all13 usage fields. Removing only that block
reproduces the prior validator byte-for-byte, preserving every older guard. One
warning-free514-source Windows test build `33c61082..` and one Wine filter pass.
Only the affected test fingerprint is isolated; core code is unchanged from the
accepted runtime. All104 ordinary guards/514 frozen pair-source hashes and
184 closed CLI guards/514 production-source hashes remain exact.
Artifact completion retires zero paths.

Evidence is retained under `target/rom-data-encounter-unit-template-battle-ordinary/`:
validator preimage/added block, stable source copy, build, full-pair result and
final/preservation/cleanup receipts. No new fixture, checkpoint or navigation,
closed source/model/runtime/CLI-registration/header/constructor acceptance replay
or metrics occur. Linux, USA, native Windows, new32:9, coordinate payloads and
the remaining ROM TODO stay pending.


## European indexed 28-byte metadata source contract

The EUR table rooted at710E04 now has a declared physical source contract:
347 records of28 bytes, indices0..346,9716 bytes ending at7133F8, SHA-256
`68cea1f29a7c4a6a50e2184538d2df954c00d792f84eb59405643221410fa192`. Seventeen exact root literals and their PC-relative
loaders use28-byte arithmetic. Two independent consumers root the following
family at7133F8 and use four-byte indexing and different byte fields. These
start/stride/successor-type witnesses establish the declared physical partition;
347 is not a guest-input limit. The proposed resource name is
`gameplay.linked-metadata28`, without inferring an ability, law or mission name.
All records reconstruct byte-for-byte and are disjoint from all74 accepted
resources/50488 source spans in e82-d81.

The original getter D07A4 narrows its index to low16 and selector to low8.
Selectors0/1 read unsigned halfword+0/byte+2;2..8 read bytes4..10;9 returns the
original source address+12;10 returns the full word+16. Selectors11..31 test
bits0..20 of that word and normalize to0/1. Selectors32/33 read halfword+20 and
byte+11. Selectors34..255 return0 without a record-data load. Address computation
remains unchecked; index347 and higher must preserve raw or other-owner behavior.
No logical index cap or global null-record fallback is introduced. Row0 is
physical data and has byte3=1, even though many of its other bytes are zero.

Direct readers additionally establish unsigned halfword+22, branch-dependent
byte+24 dispatch, byte+25 comparisons with2/3 and byte+26 reads. The latter has a
separate zero-alias path through existing metadata52. Bytes3 and27 remain opaque.
Selector9 exposes an inline four-byte region12..15; one original consumer loops
through its first three byte indices0..2 and uses the following four-byte family.
Byte15 remains uninterpreted in the inspected loads. The returned view itself
has no new three-byte bound. All full flags, raw values and opaque bytes stay
exact; observed values do not become enums, Boolean storage or zero policies.

An original European text path at `08027E1E..08027E2C` uses the same 28-byte
root and passes the record's first halfword to localized reader `08016588`.
The separate path at `080AB21A..080AB220` passes selector 0 to `080D07A4` and
feeds its result to that reader. Source unit `action-name-source-disasm-ndhlj_2c`
retains both bounded disassemblies. The viewer follows the documented index
for authenticated EUR record and text catalogs, while retaining the source
fields without claiming every row's live role or the effects of an action.

Twenty authenticated windows (14 new/six reused) and69 instruction/literal/
jump-table pins pass. Additional successor/neighbor windows remain exploratory
diagnostics. All122 actual guards pass; artifact completion retires zero paths.
Evidence under `target/rom-data-linked-metadata28/` retains the source contract,
reconstructable records, span, complete getter and direct-reader windows,
successor candidates, pins and final/preservation/cleanup receipts. This unit
uses static original-code inspection and byte/hash checks. It runs no build,
Wine/game test, checkpoint, navigation or performance measurement.

Next is a strict lossless model and focused Wine original-reader proof, then
managed publication, typed consumption, actual CLI and ordinary use. Schema1/
e82-d81 and USAe8-d7 remain unchanged. The following four-byte family, all indirect
callers/full ABI/global archive, Linux, USA, native Windows, new32:9 and the full
ROM TODO remain pending. Closed coordinate/header/template proofs stay closed.


## Typed indexed 28-byte metadata and original-reader proof

The standalone core `rom_data::metadata28` model now retains347 ordered records
and every9716 source byte in typed unsigned fields, fixed byte arrays, a full
32-bit flag word and explicit opaque bytes. Shape checks validate the fixed
source/count/physical index order; they impose no observed value caps, enums,
opaque-zero policy or global null fallback. Exact EUR ROM identity, all20
source-contract windows and source hash authenticate `Catalog::from_rom`.
`verify_source` separately checks that decoded values equal the authenticated
base. JSON rejects unknown/missing fields, wrong array sizes and wrong numeric
types or widths. `source_spans` publishes one disjoint source plan; managed
publication and runtime attachment remain the next integration criterion.

`record` narrows to low16 and returns `None` outside physical ownership; this is
not a guest fallback. `lookup` narrows the selector to low8, preserves scalar/
full-word/21 bit-query behavior and distinguishes `SourceAddress` from `Scalar`.
Selector9 returns the encoded original address+12 even outside the owned table;
selectors34..255 return0 without requiring record data. Other unowned scalar
reads remain `None` for later raw or prior-owner composition. The helper neither
turns the inline view into a host pointer nor adds a three-byte bound.

One warning-free Windows core-only build `358dba2c..` uses a frozen520-file copy
of the accepted518-source ordinary unit with only the core module declaration
and two new leaves. Only the exact core-test fingerprint is isolated; parallel
Debug work is excluded from this proof. One focused Wine filter passes27 shape,
JSON and authentication guards and14517 actual original-code prefixes:
12088 full D07A4 getter calls (all347 records ×34 selectors, all222 default
selectors once, low16/low8 aliases and raw outside indices),1388 unsigned
single-load tail prefixes and1041 five-instruction inline/successor
prefixes. They observe all8675 interpreted source bytes. The other1041 bytes
(positions3/15/27 per record) retain exact serialization and bus projection.
The selected inline prefix preserves its raw following-family lookup.

Nine isolated source variants, never ordinary checkpoints, exercise unsigned
high bytes/halfwords, full-word bit31, queried bit20 and changed opaque bytes.
All342 additional original prefixes agree and source authentication rejects
these modified models. Original RAM outside the retained four-byte stack word,
callee registers, SP/LR, VRAM, OAM, palette and final ROM bytes remain exact.
The `347169` executed instructions describe test coverage only;
no host performance or guest-clock equivalence claim follows from this model
oracle. Native full-state/clock proof belongs to runtime integration.

All36 actual model guards/520 frozen source hashes and122 closed source
contract guards remain exact; artifact completion retires zero paths. Evidence
under `target/rom-data-linked-metadata28-model/` includes independent values and
probe plans, isolated variants, stable sources, build/test logs, executable and
final/preservation/cleanup receipts. Schema1/e82-d81 and USAe8-d7 stay unchanged.
Next are managed e83-d82 publication and typed consumption, then actual CLI and
ordinary use. Full caller ABI, the following four-byte family, global archive,
Linux, USA, native Windows, new32:9 and the full ROM TODO remain pending.


## Managed indexed 28-byte metadata and typed guest reads

EUR e83-d82 adds `gameplay.linked-metadata28` at resource index74, serialized as
`linked-metadata28.json` / `linked-metadata28-v1-json`. The generation contains
76 files and75 resources. All74 previous resource records and decoded files
remain exact; schema1 and USAe8-d7 stay unchanged. Its single9716-byte source
span710E04..7133F8 is disjoint from previous owners and declares no invented
cross-resource dependency. Source reconstruction, file hash, source span/role
and exact decoded-base equality are checked before transactional attachment.
Existing fixed input guards retain their parser-safety role; no space campaign
or compression optimization is performed.

The immutable owner holds the typed model and six record-mask words. Its eight
counters report reads, source bytes, halfword-field bytes, scalar-byte bytes,
inline bytes, flag bytes, opaque bytes and distinct records used. Five classes
partition each physical record6/12/3/4/3 bytes. The inline fourth byte15 remains
opaque alongside bytes3/27; all values stay exact. Local and global source-page
selection include710..713. Every read composes per byte with the prior owner or
raw ROM, so the header to the left and raw four-byte successor to the right keep
their behavior and counters. Low16/low8 indexing, scalar/address/default getters,
bit queries, caller gates and live algorithms remain original guest work.
Machine/C API, native cache and save-state ABI are unchanged.

One warning-free522-source Windows build `040133f5..` and one focused Wine filter
pass publication76/prior74 equality, interruption before manifest publication,
14 attachment and two complete-set guards. Every failed attach preserves the
existing resource owner and complete guest state. The accepted520-source model
copy is the build base; only integration hubs and two new leaves are overlaid,
excluding parallel Debug work. Only affected core-library/test fingerprints are
isolated; old source copies and the canonical executable stay exact.

Twenty-three original/interpreter/native cases compare complete serialized
states and guest clocks with all9716 raw bytes poisoned after Load/setup:
17 load prefixes cover five classes, record boundaries, mirrors, the prior
header and raw successor; six complete D07A4 calls cover source-address/no-data
branches, full flags, bit queries, aliases and raw outside indices. The compiled
path actually consumes31 new bytes and1 prior-header byte.
Two analysis families keep full-getter and single-load stops disjoint, asserting
that neither family compiles its stop; Thumb BL pairs remain fused.
The56 compiled instructions and28 dispatches describe coverage only.
This is selected native behavior, not full caller ABI or ordinary reachability.

The bus proof poisons all9716 source bytes and reads them through a ROM mirror:
2082 halfword-field,4164 scalar-byte,1041 inline,1388 flag and1041 opaque bytes,
all347 records. Mixed16/32-bit reads cross all347 record ends, page boundaries,
prior-header and raw successor edges; other-owner reads leave these counters
unchanged. Unavailable files/failed reattachment, Load and private-slot Load/Undo
retain the same owner. DMA3 and CpuSet4860-halfword copies and CpuFastSet2432-word
copy cover the full source and raw tail; all three compare complete state/clock
against the ROM path. Source poison is restored before state comparison.

All216 actual guards,522 integration source hashes and520 closed model preimages
remain exact. Artifact completion retires only the disposable interrupted dataset
copy; accepted data, logs, executable, compiled objects and source preimages stay
available under `target/rom-data-linked-metadata28-runtime/`. Dataset identity is
`66bc5dbd8fe08af1b949de272215870a7f74fe929eb6e2041b498e8f16becb0f`, manifest `16015edba717322a7839e517b9ba0edfb4ac5e78557f2a8b2a6efc34dace2920` and metadata JSON
`590ba29559b1f5a44212f3ac9e09eab723c14dcc32c5a8e4642097ec64b60966`. Build/runtime/final/preservation/cleanup receipts
record actual scope. The closed source and14517+342 model oracle are not replayed.

Next are actual production CLI create/reuse/startup with positive field use, then
one ordinary equivalence pair. The retained Giza700 window is a candidate whose
new usage counters must be observed first. Full caller ABI/global archive, the
following four-byte family, Linux, USA, native Windows, new32:9 and the full ROM
TODO remain pending. No new checkpoint, ordinary fixture, navigation or game run,
performance measurement, Android change, package, assistant commit or push occurs.


## Actual indexed metadata28 CLI registration and ordinary locators

The production e83-d82 Windows CLI passes generation creation, reuse and normal
startup. All76 generation files match the accepted runtime dataset; all75 logged
resource IDs/hashes match the manifest. All78 managed files retain hashes and
mtimes through reuse and every observed startup. The original
28859 translated blocks load with the single9716-byte source span and
empty dependency list intact. Registration is closed. Positive ordinary usage and one complete ordinary
pair are now verified by the [Steal menu case](#ordinary-metadata28-steal-menu-equivalence)
below.

Four bounded normal locators all report zero in every metadata28 counter:
Giza menu-to-deployment700 frames19409→20109; retained Change Jobs540 frames
4519→5059; Ability-set selection700 frames4519→5219; and Battle Tech R-info800
frames4519→5319. These are negative observations, not positive consumption or
per-frame equivalence proofs. The last two use normal inputs derived on a copied
checkpoint after inspecting the Unit menu (Equipment0/Ability1/Change Jobs2)
and the visible R-info command. The final image actually shows First Aid,
Powerbreak, Mug, Shieldbearer and Mindbreak; that menu still does not read this
physical table. No input/guest-state value is forced to make a counter positive.
Do not repeat these locators. The later dry-ground Steal combat menu supplies positive field-use evidence.
The four unrelated menu/deployment views and basic index0/default attack alone
do not establish that use.

One warning-free production build `0acb352e..` uses a frozen522-file copy of the
accepted runtime. Its only source overlay corrects three metadata28 error labels
that previously named coordinates. Reversing those three string edits restores
the accepted core file byte-for-byte; all other521 source files are exact.
Only affected core-library/production fingerprints are isolated; the canonical
executable hash and mtime are restored exactly. There are six recorded CLI
commands (prepare/reuse/four locators), plus one230-frame menu observation.
Source/model/runtime acceptances are not replayed for the diagnostic text.

All220 actual guards and522 CLI source hashes remain exact; artifact completion
retires zero paths. Evidence under `target/rom-data-linked-metadata28-cli/` keeps
normal input derivation/provenance, source copy, three-label preimage/inverse
receipt, build/command logs, zero-case histories, menu images and registration/
preservation/cleanup receipts. Dataset: `target/rom-data-linked-metadata28-cli/windows-cli/resources/8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632/v1/e83-d82/generation-GuUcax`. No new checkpoint,
manual guest RAM/task/ROM/cartridge edit or performance measurement occurs.
Linux, USA, native Windows, new32:9, the following four-byte family, full caller
ABI/global archive and the full ROM TODO remain pending.


## Ordinary metadata28 Steal menu equivalence

Normal game inputs on copies of retained EUR checkpoints now provide a positive
metadata28 case: opening the Steal command list on dry ground in Giza. The actual
menu shows Steal Armor, Steal Weapon, Steal Gil, Steal JP and Steal Ability.
The accepted suffix spans42 frames, guest22669→22711, and serves five records:
`{"bus_reads": 15, "byte_bytes": 10, "flag_bytes": 0, "halfword_bytes": 10, "inline_bytes": 0, "opaque_bytes": 0, "records_used": 5, "source_bytes": 20}`. These are served-byte counters, not an inferred
distinct-byte union. Halfword and byte fields are positive; inline, flag and
opaque ordinary use remain zero and retain their separate targeted proofs.
No ability effect or steal result is executed or claimed by this menu window.

The existing production CLI `0acb352e..` replays that suffix
with exactly the same eight counters, all75 logged resource IDs/hashes matching
e83-d82 and all78 managed paths retaining hashes and mtimes. It loads the same
28859-block native cache. One Wine full pair on the actual CLI dataset then
compares every complete serialized state and guest clock against the original-ROM
path, with classic/central/wide images, OAM and all five audio streams equal at
every frame. Native/fallback dispatch counts are `[205895, 591653]` and audio sample
counts are `[92168, 92168, 11088, 11088, 92082]`; these describe correctness/coverage, not speed.

An optional five-line `FFTA_STATE_TEST_REQUIRE_METADATA28` block requires positive
reads, source bytes, records and at least one interpreted byte class, reporting
all eight counters. Removing only that block restores the prior validator
byte-for-byte. A test-only normal-input observer loads a copied checkpoint,
advances the original native frame runner with keyboard inputs and observes
resource counters. It retains a rolling16-frame pre-read checkpoint, input suffix,
end state/image and up to32 positive continuation frames within the input bound.
ROM identity is asserted unchanged. There is no manual guest RAM, register,
task, ROM or cartridge edit, original save writer or forced action index.

One warning-free523-source Windows test build `5a6c81be..` supplies both capture
and comparison; core code is unchanged from the accepted522-source CLI. Only
the affected test fingerprint is isolated. Seven normal capture steps execute
1182 frames, plus one neutral CLI frame inspects the full viewport. The initial
water branch has Action disabled and is abandoned without an equivalence claim.
A retained pre-move dry checkpoint has Move selected/Action enabled; ordinary
Down/A opens Action and then Steal. The final capture observes the first new
read and32 continuation frames, retaining the42-frame suffix. No old source,
model, runtime, CLI registration, four negative locators or constructor acceptance
is replayed. No production/core rebuild is needed for discovery or the full pair.

All177 current guards/523 frozen source hashes and220 closed CLI guards/522
production source hashes remain exact, including original seeds, cache, loader,
canonical executable and all78 managed files. Artifact completion retires zero
paths. Evidence under `target/rom-data-linked-metadata28-combat/` includes normal
input plans and capture endpoints, `07-open-steal/before-activation.ffstate`,
`activation.input`, CLI and42-frame pair logs/results, validator preimage/guard,
frozen sources/executable and final/preservation/cleanup receipts.

This closes the declared source/model/managed/runtime/CLI and one positive
ordinary case for metadata28. It does not prove every347 records, inline/flag/
opaque ordinary use, executed ability effects, full caller ABI or global archives.
The following four-byte family's declared source, model, runtime, CLI and one
ordinary case are described below. Linux, USA, native Windows, new32:9 and the
full ROM TODO remain pending. No performance measurement, space campaign, Android
change, package, assistant commit or push occurs.

## European linked four-byte record source contract

**ROMDATA-01-LINKED-RECORDS4 — source contract complete, 2026-10-28.** The declared
EUR physical partition `7133F8..713744` contains844 bytes, retained as211 ordered
four-byte slots, with SHA-256
`85d556e39da8baaec49308c815125532aa8947a476e2c59131532a5bf0334fa9`.
Six exact root literals and their original PC-relative loads establish the
four-byte indexing. The independently rooted next family at713744 uses an
eight-byte step and its own loop. This establishes a physical partition, not a
guest index cap or the semantic number of active records. The neutral proposed
resource ID is `gameplay.linked-records4`.

All four fields are individually loaded as unsigned bytes. Field00 appears in
the B8548 reader and the global/instance getters134CBC/134CD6. Field01 is loaded
at C5524, C5A42 and132FE6; its branch and dispatch comparisons belong to those
callers. Original134E24/134E26 and134E40/134E42 load fields03/02 separately as
arguments to live logic. Getter13510C reads field02. Other consumers use field00,
field02 and field03 as indices into separate encoded code-pointer tables rooted
at3AD638,3AD6AC and3AD72C. Those external tables and their extents were outside
this source contract; E192 subsequently integrates the physical partitions below.
No ability/effect names, enums, value caps, Boolean
conversion or signed reinterpretation are introduced.

The selected original loops obtain the metadata28 getter's encoded inline
address and read its first three positions. Across347 parent rows these give
1041 references to194 distinct four-byte slots, all inside the declared
partition. Three references select index0. Repeated indices alias the same
original row; equal row contents remain separate physical identities. The
observed maximum208 is a property of these references, not an accepted index
limit. The fourth inline byte is not newly classified as a reference.

Original context initialization retains the inline address at live+2C and
`087133F8 + 4 * inline_index` at live+30. The two later selector setters store and
reread the low byte of the inline position before loading the row index. Their
address calculation has no universal three-position or211-record guard. The
eventual model/runtime must retain original encoded addresses and leave reads
outside its owned partition to the appropriate existing owner or raw ROM.

Slots0,1,209 and210 contain identical zero bytes and are preserved individually.
The inspected loops read index0 normally; no global null, terminator or fallback
rule follows from a zero row. The two trailing zero slots209/210 have no proven
reserved/padding meaning and remain undecided. The next family's first-byte
zero check skips an eight-byte entry and advances its loop; it is not a
terminator for either catalog.

All211 slots reconstruct the complete844 source bytes exactly. The partition
does not overlap any of the75 accepted e83-d82 resources or their50489 source
spans. Thirteen authenticated instruction/literal windows, six new and seven
cached, and45 exact pins support the contract. Two additional exploratory
windows are retained separately. All112 input guards preserve the ROM, static
disassembler, accepted76 dataset files, cached witnesses and completed proof
receipts. Artifact completion retires zero paths. An expected ADD encoding in
the private checking helper was corrected before acceptance and a missing
literal window was added; no build or runtime test failed.

Evidence under `target/rom-data-linked-records4/` includes the source contract,
ordered private records, reference list/counts, root/loader inventory,
authenticated windows and pins, source spans and final/preservation/cleanup
receipts. This unit uses static inspection only: no build, Wine invocation,
gameplay, fixture derivation or previous completed proof is repeated. The strict
typed model, managed/runtime binding, actual CLI and one ordinary Wine case are
now complete below for this declared partition. Linux, USA, native
Windows, new32:9, full caller ABI, indirect catalogs and the full ROM TODO remain
pending; no performance or storage campaign is performed.

## Typed four-byte linked records and original reader proof

**ROMDATA-02-LINKED-RECORDS4 — complete for EUR/Wine, 2026-10-28.** The standalone
core `rom_data::records4` model preserves all211 ordered physical slots and all
844 bytes, including distinct zero slots0,1,209 and210. `Record` contains its
physical `u8` index and four separate unsigned byte fields. Strict JSON parsing
rejects unknown/missing fields and invalid numeric types or widths. Validation
checks the declared source, slot count, order and indices without inventing
enums, a null row, value caps or meaning for the trailing zeros. One source span
has role `linked-records4-slots` and reconstructs the complete partition.

`source_address(index: u8)` returns the original encoded guest address, including
indices211..255 outside this model's ownership. `record` returns `None` for an
unowned slot and `byte_at` does so outside7133F8..713744. These are ownership
diagnostics, not guest zero/fallback behavior. The original dynamic inline
selector is not constrained to three positions. Shape validation remains
separate from `verify_source`: base authentication requires the exact full EUR
ROM, source fingerprint and all13 authenticated reader/boundary windows, then
compares decoded content. Modified but well-shaped values are not accepted as
the original base dataset.

One warning-free core-only Windows build produces executable SHA-256
`a727058074a5c1e546a2528538cf9ff81507e147c5d62c4c8a35bdf740d43bb7`.
Its frozen525-file source snapshot derives from the accepted523-file metadata28
ordinary snapshot with only the new model/test leaves and module declaration
overlaid. It has233 core/build inputs. Only the exact affected core-test
fingerprint is isolated; the current parallel debug sources and all accepted
snapshots remain untouched.

One new Wine filter passes20 model/parser/authentication guards and1567 calls
or prefixes through original guest instructions:

- 1055 field probes run five readers for every211 slots: global and instance
  field00 getters, field01 prefix, global field02 getter and the field03/02
  argument prefix. Actual LDRB effective addresses cover all844 owned source
  bytes, including unreferenced and zero slots. The argument prefixes stop
  before calls into live game logic.
- 512 full setter calls run both original global and instance setters for all
  256 byte indices. High bits in the input selector are discarded by the
  original byte store/read. Checks include the selected inline byte, encoded
  row address and all five permitted EWRAM write bytes, including addresses for
  unowned211..255. No three-position or211-record cap is introduced.
- Two isolated high-bit variants run10 additional field probes, exercising
  unsigned values128..255 in every field. They pass shape validation, fail
  original-base authentication and remain separate synthetic oracle inputs.

Every field probe preserves EWRAM; setter probes preserve the full buffer apart
from the expected selector byte and pointer word. All probes preserve callee
registers, SP/LR, IWRAM, VRAM, OAM and palette; the final ROM equals its original
copy after the isolated variants are restored. The9808 executed instructions
are coverage evidence only. This oracle does not compare native clock behavior,
full caller ABI, ordinary gameplay or managed runtime consumption.

All125 actual input guards,525 frozen source hashes, the three current
implementation hashes and112 closed source-unit guards remain exact. Artifact
completion retires zero paths. Private evidence under
`target/rom-data-linked-records4-model/` retains independent model/source/probe
inputs, isolated variants, source preimage/snapshot, current executable,
build/Wine logs and final/preservation/cleanup receipts. Source classification
and all older model/runtime/ordinary proofs are not replayed. Schema1/e83-d82,
save/native/C API layouts and the existing managed dataset are unchanged.

Managed publication, typed bus ownership, targeted native/Load/Undo/DMA checks,
actual CLI and one positive ordinary case are now complete below. Linux, USA, native Windows, new32:9, full caller ABI,
external dispatch-table extents, indirect catalogs and the full ROM TODO remain
pending. No gameplay, checkpoint derivation, performance measurement, storage
campaign, Android change, package, assistant commit or push occurs in this unit.


## Managed four-byte linked records and typed runtime reads

**ROMDATA-03-04-LINKED-RECORDS4-RUNTIME — complete for EUR/Wine, 2026-10-29.**
EUR e84-d83 adds `gameplay.linked-records4` at resource index75, serialized as
`linked-records4.json` / `linked-records4-v1-json`. The generation contains77
files and76 resources. Every preceding75 resource record and payload remains
exactly equal to the accepted e83-d82 dataset. The new844-byte source span
7133F8..713744 is disjoint, with no invented dependencies. Dataset identity is
`e285ffd1c2b595b07515d6d300e668d6b8fb16027b97c305348af40efce75917`, manifest SHA-256
`5a9456200ae5b219e9dc7f3805a403e6dbc2c42c18b6dfabdf4ef6952637fd4b` and new JSON SHA-256
`e9c1dc49c709f8821d7702b067a68590c11c904b27c812113d122a1b17362c20`.

The runtime owns an immutable typed `Records4` value. Guest reads obtain its four
unsigned fields directly; encoded indices, source pointers, selectors and live
dispatch remain original guest code. Seven diagnostic counters report reads,
served source bytes, four field-byte totals and distinct physical slots. A
four-word mask retains all211 slot identities, including the zero rows. These
are use/correctness counters, not performance measurements. Neither a semantic
record count nor a new index, null or selector limit is introduced.

Local and global source-page gates include page713. Each byte of a wide access
composes the existing metadata28 owner on the left, the new typed owner inside
the partition and raw ROM on the right. Unowned indices211..255 retain original
address calculation and read behavior. No raw shadow image is reconstructed for
the new family. File parsing/binding, base-source authentication and publication
are integrated with the existing transactional loader; save, native and C API
layouts are unchanged. The USA extraction branch remains8/7 without new claims.

Three Windows test builds were required. The first failed on a new test's
`&&Call` predicate and a stale cached menu library. Exact cache evidence showed
the old menu artifact marked fresh despite the frozen current source containing
the required APIs. The predicate was corrected and only the affected menu/host
fingerprints invalidated. The second build was warning-free and never run.
Before Wine, static inspection confirmed that guest LDR word aligns its bus
address before rotating; two test expectations were corrected accordingly.
The third build is warning-free, with accepted executable SHA-256
`33144a8c39e141e46d78ecce60a8128353c7a96aaffb7f3fa3cfe4088beec716`. Its551-file frozen snapshot includes the
current committed workspace and the seven integration paths. Both earlier551
snapshots and the unused second executable are retained as diagnostics. The
525 accepted model source preimages remain exact; no production debug/menu code
is changed and no debug test queue is executed.

One new Wine filter passes publication/interrupted-write rejection,14 attach
guards, two complete-set guards and retention of the same owner and complete
machine state after failed attachment. Recomputed file hashes cannot admit
modified fields, wrong physical indices/count/source offsets, unknown JSON
fields or counterfeit source bindings, dependencies, formats and coverage.

The same filter compares21 original-ROM interpreter, file-derived interpreter
and compiled native cases using complete serialized states and guest clocks.
All844 raw source bytes are altered **after** Load/setup in the file-derived
arms. Cases comprise13 loads, four complete original getters, one two-field
argument prefix and three complete original pointer setters, across four
analysis families that each exclude their stop boundaries. The41 compiled
instructions read21 new typed bytes and six prior metadata28 bytes. Widths,
mirrors, all fields, outside-owner reads, low-byte selector aliases and original
encoded pointers are covered. Unaligned guest word loads use aligned physical
bus reads; separate direct C API checks cover byte composition across owner
edges. The21 native dispatches are coverage evidence only.

Full-bus checks recover every844 byte from the typed owner despite altered raw
data, count211 bytes for each field and211 distinct slots, and verify every211
record-end read32 crossing plus width/mirror and prior/raw boundaries. Reads of
unrelated owners leave the new counters unchanged. Unavailable files and failed
attachment preserve the owner; Load and private slot Load/Undo retain the same
Arc and still serve typed bytes. DMA3 and CpuSet transfer424 halfwords and
CpuFastSet216 words, including raw tail bytes, with complete state/clock equality
against original ROM in all three cases.

All237 actual guards,551 accepted source hashes, both551 diagnostic hash
sets,525 model preimages and seven current implementation hashes remain exact.
Artifact completion retires only the disposable interrupted-write copy. Evidence
under `target/rom-data-linked-records4-runtime/` retains accepted
`windows-managed-europe/offline dataset`, native objects, source preimages and
snapshots, executables, build/Wine logs and final/preservation/cleanup receipts.

This closes managed/runtime integration and targeted lifecycle/native-clock
equivalence for the declared family. Actual production CLI create/reuse/startup
and one positive ordinary case are now verified below. No source,
model or previous ordinary acceptance is replayed. Linux, USA, native Windows,
new32:9, full caller ABI, external dispatch catalogs and the full ROM TODO remain
pending. No gameplay/checkpoint derivation, performance measurement, storage
campaign, Android change, package, assistant commit or push occurs in this unit.


## Actual linked four-byte record CLI registration

**ROMDATA-04-LINKED-RECORDS4-CLI — registration complete, 2026-10-29.** The later
positive ordinary case below closes the remaining consumption criterion. One warning-free Windows production build from551 source
files, byte-identical to the accepted runtime snapshot, produces executable
SHA-256 `bcf632fa30c6cb5c31c3d2f34e49dbb4ad3064cec87fcdc2a8dff6c3a1c3b64a`.
There is no source overlay or diagnostic-label correction. Only the exact
core-library/production fingerprints are isolated. The canonical executable's
hash and modification time are restored exactly after the build. Unfinished
parallel audio/debug sources remain separate from the accepted snapshot.

Three actual CLI Wine children exit0: dataset creation, reuse and a new normal
120-frame command selection. All77 generation files match the accepted e84-d83
runtime dataset exactly; all76 resource IDs/file hashes appear during startup.
The same79 managed paths retain their hashes and modification times across reuse
and the normal run. The old native cache loads28859 blocks. This verifies actual
CLI registration, publication and startup, not consumption of every resource.

The normal locator starts from a copy of the retained dry-ground Steal menu at
guest frame22711, with Steal Armor visibly selected. A single ordinary A press
at relative8, held12 frames, reaches the target screen by22831. All seven new
records4 counters are zero. That observation is retained as a closed negative;
no equivalence pair is run for it and no positive ordinary consumption is
claimed. It does not reopen the earlier Steal42 menu-opening acceptance or the
four closed metadata28 negative locators. No new endpoint checkpoint is saved
by this CLI command, and target pixels alone are not a new machine checkpoint.

All187 actual guards,551 frozen CLI source hashes and551 accepted runtime source
hashes remain exact, including original/copy checkpoints, ROM, native cache,
TinyCC loader, canonical executable and77 accepted dataset inputs. Artifact
completion retires zero paths. Evidence under
`target/rom-data-linked-records4-cli/` retains the frozen sources/executable,
canonical preimage, three CLI logs/process journal, no-write receipts, normal
input/seed copy and target PPM/PNG, manifests and final/preservation/cleanup
receipts. The generation is
`windows-cli/resources/8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632/v1/e84-d83/generation-ginqZq`.

The later following-turn case below now verifies positive records4 reads and
complete per-frame state/guest-clock/pixel/audio equivalence, reusing this
production executable and dataset. Do not repeat
this identical negative120-frame locator or source/model/native proofs merely
to reconstruct context. Linux, USA, native Windows, new32:9, full caller ABI,
external catalogs and the full ROM TODO remain pending. No performance or
storage campaign, manual guest edit, new checkpoint derivation, Android change,
package, assistant commit or push occurs in this unit.


## Ordinary linked four-byte turn equivalence

**ROMDATA-04-05-LINKED-RECORDS4-COMBAT — one EUR/Wine ordinary case complete,
2026-10-29.** Normal game controls on authorized checkpoint copies produce a
positive following-turn case after Fight and final-facing confirmation. The
retained40-frame suffix runs guest24755..24795 with neutral keys, before and
after the first new source read; the endpoint visibly shows Lalle's turn.
Capture, actual production CLI and the original-ROM/file-derived comparison
agree in all seven counters:223 bus reads/223 served bytes, field00=64,
field01=132, field02=11, field03=16 and two physical slots. Served bytes are not a
distinct-byte union. All four fields are observed; this does not prove every211
slot or assign semantic names to the numeric fields.

The actual CLI reuses executable `bcf632fa..` and the existing e84-d83 generation
without a new production build or preparation. All76 logged IDs/file hashes
match the manifest, all79 managed paths remain unchanged and the old28859-block
native cache is loaded. One complete Wine equivalence pair passes every40
serialized machine states and guest clocks, classic and wide pixels, OAM,
dispatch and all five audio buffers. All seven counters match the CLI and
capture exactly. Native/fallback dispatch counts are[325898, 579939], and audio
sample counts are[87780, 87780, 10560, 10560, 87686]; these are correctness/coverage evidence only.
Both ordinary arms use the same existing native cache. Interpreter/native
clock equivalence remains the separately closed targeted21-case runtime proof,
not a new whole-game interpreter/native claim.

An optional five-line `FFTA_STATE_TEST_REQUIRE_RECORDS4` guard rejects a scene
without new source/field/slot use and reports all seven counts. Removing only
that block restores the previous validator byte-for-byte. The new ignored
`records4_scene_tests::normal_gameplay_observes_records4` observer loads copied
states and normal input scripts, uses the existing native frame runner, and
retains a rolling pre-activation state followed by32 positive continuation
frames. It changes only normal input and host audio observation buffers; it
does not manually edit guest RAM, registers, task flags, ROM or cartridge saves.
The original ROM hash remains exact after every capture.

One warning-free Windows host-test build from552 frozen files produces
`a5b2fc8428c13280aa4d7910d6b89fb4f23a3b6b391de9ca068114caf0636522`. It derives from the accepted551 CLI sources with
only the observer leaf, test-module declaration and validator guard overlaid.
Core code is unchanged. The exact host-test and menu dependency fingerprints
are isolated so concurrent audio/menu work cannot supply a mismatched cached
dependency; no parallel source is changed or its test queue executed. The same
executable handles all discovery and the full pair, with no subsequent rebuild.

Ten captures execute2084 frames through normal cancellation, a verified dry
approach from6,5 to3,5, Fight selection, adjacent target Dandree at3,6, HIT
prediction, final Do it and facing confirmation. Earlier zero-use phases remain
closed observations and are not equivalence claims. The attack-success outcome
is not inferred from the prediction screen. One additional classic CLI frame
was only a UI observation. Subsequent menu checks use read-only extraction of
the already serialized classic framebuffer: FFSTATE checksum and RGB555 vector
shape are checked, and the accompanying complete wide pixels must equal the
saved native PPM byte-for-byte. This supplies current menu labels without
additional game execution, Wine launches, checkpoint edits or helper rebuilds.
The last capture first observes reads at relative152 and continues32 frames;
rolling relative144 supplies the40-frame accepted suffix. Discovery then stops.

All210 unique actual input guards/552 frozen hashes/three current implementation
hashes and187 closed CLI guards/551 CLI hashes remain exact. Original seeds,
input copies, cache, loader, canonical executable and managed data are preserved.
Artifact completion retires zero paths. Evidence under
`target/rom-data-linked-records4-combat/` retains normal plans/endpoints,
`10-finish-facing-next-turn/before-activation.ffstate`, `activation.input`,
observations/framebuffer projections, CLI/full-pair logs and results, source
preimages/snapshot, current executable and final/preservation/cleanup receipts.

This closes the declared source/model/managed/runtime/CLI and one ordinary
case for linked four-byte records. Source, model, targeted native/lifecycle,
registration and earlier negative acceptances are not replayed. All211 ordinary
slots, full caller ABI, attack/effect success semantics, indirect catalogs,
Linux, USA, native Windows, new32:9 and the full ROM TODO remain pending.
The following independently rooted eight-byte family has its source contract
documented below; its migration remains pending. No performance measurement, storage campaign,
Android change, package, assistant commit or push occurs in this unit.

## European conditional eight-byte record source contract

**ROMDATA-01-CONDITIONAL-RECORDS8 — source contract complete, 2026-10-29.**
The original scan at `D56A0..D57B4` starts at `713744`, advances by eight bytes
and visits at most127 positions, with loop ordinals1..127. Its1016-byte source
partition ends exactly at `713B3C`, with SHA-256
`d52e829c2ae2e3f8a519fc1fe28797a1005fcdc0e2afc81201e872024608b18b`.
Two independently inspected readers of the next root use a different70-byte
stride. This closes the eight-byte extent without declaring that successor's
extent or interpreting the data as missions, jobs or rumors. The neutral
proposed resource is `gameplay.conditional-records8`.

Byte00 is a nonzero gate. Zero skips that position and continues scanning;
it never terminates the table. Byte01 is either zero for a wildcard or an
unsigned equality filter against the full incoming32-bit context. The first
encoded key occupies bytes02..03, assembled little-endian from separate unsigned
loads, and its unsigned operand is byte04. The second key occupies bytes05..06
and its unsigned operand is byte07. All eight bytes are preserved. These keys
select live predicates, rather than ROM payload pointers.

Keys0000..05FF select a normalized live flag at
`02001F70 + (key >> 3)`, bit `key & 7`. Higher keys select an unsigned live
counter at `02002030 + low16(key - 0600)`. The first counter predicate requires
counter greater than or equal to its operand; the second requires counter less
than its operand. Their flag predicates also have different polarity: the first
rejects flag1/operand0 and flag0/operand1, while the second rejects flag1/operand1
and flag0/operand0. Other operand values pass those Boolean branches without
coercion. Only the second key0 bypasses the predicate. A first key0 still reads
flag0, and the original first flag path may call its reader twice. The scan
does not invoke the neighboring live-state setters.

The source contains76 nonzero-gate rows and51 entirely zero rows. Each zero
position retains its physical identity. All byte01 values happen to be zero,
and each nonzero byte00 happens to equal its physical index plus one; neither
observation becomes a validation restriction or trusted row index. The enabled
rows contain105 live references,104 to flags and one to a counter, reaching63
distinct live keys with24 repeated-key groups. Repeated keys alias live
predicates while the source rows remain distinct. The counter reference uses
operand2, which must remain numeric. Forty-seven enabled rows bypass their
second predicate using key0. Mutable flag/counter memory is not a base asset.

Accepted rows produce their original encoded ROM pointers, in physical order;
the return value is the accepted count. The original routine passes its output
pointer and `capacity << 2` to an executable helper before scanning. It then
decrements the full32-bit capacity only after writing each accepted pointer.
There is no entry guard making capacity0 an empty-list request. Both inspected
direct callers pass64 and narrow their context to a byte; that does not impose
a new restriction on the routine itself. The helper vector at370EB0 and the
145C10 `BX r2` trampoline retain their earlier executable-support classification.
They are not a zero fill-value resource or part of this partition, and their
mutable IWRAM body/full ABI is not reauthenticated here.

One aligned32-bit pointer inventory over encoded addresses71373C..713B44 finds
the exact source root only atD570C, the successor root at38 locations, and no
interior or origin-minus-eight pointer in that representation. Two candidate
direct Thumb calls are verified in their caller windows. This does not establish
all indirect/unaligned references or full caller ABI. All127 slots reconstruct
the1016 bytes exactly, with no overlap against76 accepted e84-d83 resources and
their50490 source spans. Eight authenticated windows, six new and two reused,
and93 exact instruction/literal pins support the contract. All96 input guards
preserve ROM, static disassembler, accepted77 dataset files, cached witnesses
and closed receipts. Artifact completion retires zero paths.

Private evidence under `target/rom-data-conditional-records8/` retains ordered
records, live references/aliases, root/caller inventory, source contract/spans,
authenticated windows/pins and final/preservation/cleanup receipts. This is
static source inspection only: no build, game/Wine test, checkpoint, navigation,
previous completed proof or helper classification is repeated. Schema1/e84-d83
and the76-resource dataset remain unchanged. The strict typed model and original
selection-loop Wine proof are now complete below. Managed/runtime publication,
actual CLI and ordinary use of this family remain pending, together with Linux,
USA, native Windows, new32:9 and the full ROM TODO. No performance or storage
campaign occurs.

## Typed conditional records and original selection-loop proof

**ROMDATA-02-CONDITIONAL-RECORDS8 — complete for EUR/Wine, 2026-10-29.** The
standalone `rom_data::conditional_records8` model preserves127 ordered physical
slots and all1016 source bytes. Each record retains its physical index, unsigned
gate/filter/operands and two little-endian16-bit encoded keys. Strict JSON
parsing rejects unknown or missing fields, wrong numeric types and widths.
Shape validation requires the declared extent, count, physical order and indices;
it does not impose the observed header=index+1, zero filters, Boolean operands
or semantic names. Equal zero slots remain distinct. `byte_at` and `record`
return `None` outside physical ownership, without introducing a guest fallback.
One source span reconstructs the entire source partition.

`LivePredicates` supplies mutable flags and counters separately from the base
asset. `eligible` retains literal first/second polarity, numeric thresholds,
the first flag reader's repeated query and the second-key-zero bypass.
`select` returns original encoded row pointers in physical order and decrements
the full32-bit capacity after acceptance, including its wrap from zero. It
models selection only; it does not initialize a guest output buffer or execute
the external clear helper. The filter compares against the full32-bit context.
Shape validation is separate from exact base authentication: `verify_source`
requires the exact EUR ROM, source fingerprint and all eight authenticated
reader/caller/boundary windows, then compares decoded content. Well-shaped
modified values are not authenticated as base data.

One warning-free Windows core-only build from554 frozen files/239 selected
core inputs produces executable SHA-256
`c6f5406d1f0e91595791aa90d606bf018edd555af4e8d07d2281679962485b44`.
The snapshot derives from the accepted552-file preceding ordinary proof with
only this module, its test leaf and one core-hub module declaration added.
Removing that declaration restores the hub preimage byte-for-byte. Only the
affected core-test fingerprint is isolated; parallel frontend/audio/debug source
is preserved and not included in this unit's validation.

One focused Wine filter passes24 parser/shape/authentication guards and109
original-loop cases. Sixteen base cases vary live flag patterns, counter values
and capacities0/1/64/FFFFFFFF. Ninety-three isolated synthetic cases cover flag
keys0/05FF, second-key-zero bypass, counter keys0600/0682/FFFF, numeric boundary
operands through255, unsigned header255, filters128/255 and full-context mismatch,
and a zero header that suppresses all live calls. An independent Python oracle
provides expected pointers and live-call sequences. The actual original loop
`D56CE..D57A4` and its real `CCE98`/`CCF00` callees agree with both that oracle and
the typed selection. Pointer order, accepted count, remaining capacity, visited
physical positions and exact live-call traces match. The original entry clear
helper and return epilogue are excluded explicitly; full caller ABI is not proven.

The original base cases actually load612 distinct source bytes. Synthetic cases
load134 distinct positions and cover all eight bytes of their final physical
slot. These observations are separate from lossless reconstruction of all1016
base bytes, rather than a claim that the scan reads every field of disabled rows.
All EWRAM matches expected pointer writes exactly, including untouched output;
IWRAM is exact except the real flag reader's four-byte return-link scratch.
Stack pointer, r11/r12, VRAM, OAM, palette and the final restored ROM pass.
The198372 executed instructions are coverage only; no time, RSS, profiling or
other performance/storage measurement is interpreted.

All120 unit input guards,554 frozen hashes, three current implementation hashes
and96 closed source guards remain exact. Original seeds, managed77-file dataset,
canonical executable and closed proof receipts remain unchanged. Artifact
completion retires zero paths. Evidence under
`target/rom-data-conditional-records8-model/` retains the independent model,
cases/source spans, preimage/snapshot/core hashes, executable, build/Wine logs
and final/preservation/cleanup receipts. No gameplay, ordinary checkpoint,
navigation, previous completed proof or IWRAM helper reconstruction is repeated.

Schema1/e84-d83,76 managed resources, Machine/save/native-cache/C API remain
unchanged in that model unit. Managed publication, immutable typed bus service
and affected native/state-clock/lifecycle/DMA now pass below. Actual CLI and
ordinary consumption remain pending. Linux, USA, native Windows, new32:9,
full caller ABI, indirect references, successor70-byte extent and the full ROM
TODO remain pending. No Android/package/assistant commit/push occurs.

## Managed conditional records and typed runtime reads

**ROMDATA-03-04-CONDITIONAL-RECORDS8-RUNTIME — complete for EUR/Wine,
2026-10-29.** EUR schema1/e85-d84 appends resource index76,
`gameplay.conditional-records8`, file `conditional-records8.json`, format
`conditional-records8-v1-json`. The dataset has78 files/77 resources; every
preceding76 resource record and payload remains byte-for-byte exact. One
1016-byte span covers713744..713B3C with role `conditional-records8-slots` and no
invented dependencies. USA remains e8-d7 and unverified.

Extraction, strict parsing/source binding, bounded input accounting, publication,
loading and runtime logs share the same model. An immutable typed owner serves
all eight bytes of every physical slot. Six logical classes distinguish the
gate, filter, first key, first operand, second key and second operand; the keys
retain both little-endian bytes. A two-word mask tracks127 physical slots.
Nine counters report bus requests, served source bytes, the six field classes
and distinct slots used. Page713 is registered in both routing layers. Each
byte composes with preceding records4 ownership or the raw successor, including
unaligned C API reads across the two boundaries. Guest selection, live flag/
counter reads and original encoded pointer identity remain unchanged.

One initial Wine filter verifies publication, a deliberately interrupted new
file write,14 failed-attach cases and two missing/full-set guards. Every failure
retains the exact machine state and prior owner. Its first16 native cases pass
complete serialized-state/clock comparison against raw interpretation:14 loads
cover the eight original byte readers, wider reads, mirrors and prior/raw edges;
two prefixes assemble the encoded keys. All1016 raw source bytes are altered
after Load/setup in both typed interpreter and native candidates, then restored
before full-state comparison. The original code and source authentication are
preserved, and native case groups exclude their own stop boundaries.

The final original selection-loop case initially stops on an observer discrepancy:
direct read8/16/32 callbacks account607 bytes while609 are expected. A remaining
case-only diagnosis proves raw/typed/native complete state and clock agree, and
actual typed/native owners both serve609 bytes. Two grouped native dispatches
atD5732 andD5772 each contain one additional source read through the real
`interp_one` fallback. The test observer now delegates to that original callback
and accounts its source delta separately. A final case-only Wine proof passes
the original strict609 expectation, exact typed/native actual counts and full
state/clock, with607 direct bytes plus two fallback bytes and no unattributed
dispatch. Runtime, translation, guest logic and C API implementation are not
changed to repair the observer.

The combined acceptance covers17 distinct native cases. Their native paths serve
631 new bytes in total,629 through direct callbacks and two through the existing
fallback, plus five prior records4 bytes. These are served-byte counts, not a
distinct-byte union or a claim that every instruction is compiled. Five retained
native objects contain118 emitted entry points across the separate case groups;
the full selection case uses100 entries/392 dispatches as coverage only.
Publication, attach guards and the first16 passing cases are not repeated during
the remaining-case work.

The remaining diagnosis also verifies all1016 typed bus bytes, all six field
classes and127 slots, every127 record end, wider/mirrored reads and prior/raw
composition. Temporarily unavailable files, failed attachment, state Load,
slot Load/Undo and owner `Arc` identity pass. DMA3, CpuSet510 halfwords and
CpuFastSet256 words cross the successor boundary and each preserve the complete
raw-reference state and clock. These checks are not repeated in the final
observer-only run.

Four Windows builds are warning-free from568 frozen current, mutually consistent
core/menu/frontend inputs. The first is never executed after static review finds
an inherited4096 dispatch guard too small for the full scan. The second supplies
the initial observer failure and accepted earlier scopes, the third supplies the
remaining diagnosis/lifecycle proof, and the fourth supplies the complete
callback observer. Only the test harness changes after the first build. Exact
core-library, host-test and initially menu fingerprints are isolated; no global
clean or parallel-source edits occur. The accepted executable SHA-256 is
`f60055e6d77ae4039bc0fdfa872a3182c47f14d40991c10307ae604576eb1371`.

All261 actual input guards,568 accepted hashes, three diagnostic568-file snapshots,
554 model preimages, seven current implementation hashes and77 old/78 accepted
dataset files remain exact. Artifact completion retires only the disposable
interrupted copy. The accepted dataset is
`target/rom-data-conditional-records8-runtime/windows-managed-europe/offline dataset`,
identity `3f13d6e5432b0dbff85284d15013b5c6179d877f3f9c4532f953acb81e5db004`.
Its manifest SHA-256 is
`2b4221213ebed5a65d55642e66743cf9ce0b02cb27563c30906b2e82167abbb6`;
the new JSON SHA-256 is
`ed324120046a3e854da483d311c23822cdb68aa860449ca986887fa99836c254`.
Private evidence retains all build/run receipts, object/preimage copies,
diagnostic and final source traces, final/remaining results, preservation and
cleanup receipts. Acceptance is combined from these explicit scopes; the
initial failed full-filter receipt is retained as a failure.

No ordinary game/checkpoint/navigation, closed source/model proof, performance
or storage campaign is repeated. Machine/save/native-cache/C API ABI remain
unchanged. Actual production CLI registration now passes below; ordinary positive
consumption remains pending. Linux, USA, native Windows, new32:9, full caller ABI,
indirect references, successor70-byte extent and the full ROM TODO remain pending.

## Actual conditional-record CLI registration

**ROMDATA-04-CONDITIONAL-RECORDS8-CLI — registration/startup complete for
EUR/Wine, 2026-10-29.** One warning-free Windows production build uses568 files
byte-identical to the accepted runtime snapshot, with no source overlays.
Its executable SHA-256 is
`72d44985a5e6531605990cb7769378195c5eb65cf1894de099b8764ad4d22c9f`.
Only the affected core-library/production fingerprints are isolated; the menu
source matches the selected runtime. The canonical executable's original hash
and modification time are restored in the build's `finally` path.

Three real CLI children under Wine exit0: `rom-data prepare` creates e85-d84,
a second invocation reuses it, and `runc --rom-data` loads that generation for
one neutral frame. All78 generation files, including the manifest, equal the
accepted runtime dataset. All77 logged resource IDs/hashes match its manifest.
All80 managed paths retain hashes and modification times during reuse/startup,
and the existing28859-block native library is loaded unchanged. These counts
establish registration and reuse rather than an extracted-code percentage.

After the successful first preparation, the private orchestration helper stops
on a stale index75 assertion against the new resource at76. The actual CLI
command has succeeded and the generation is valid. The helper is corrected,
its initial preimage is retained, and only the two unexecuted children resume
against that same generation and binary. Preparation and compilation are not
repeated. No runtime/resource implementation changes follow from this assertion.

Startup uses an exact local copy of the retained normal before-activation state
at guest24755, with one neutral input frame to24756. The seed SHA-256 is
`79be0fcf4f674f69975c915f17410c0610df8bb4b1e7f899cbc4251f373e27ff`.
All nine new-family counters are zero in this single frame. No action,
navigation, new ordinary checkpoint or saved endpoint is derived, and neither
positive ordinary consumption nor full-pair equivalence is claimed here.

All189 actual guards,568 CLI hashes and568 accepted-runtime hashes remain exact.
Original seeds/input copies, ROM, native cache, TinyCC loader, canonical
executable and accepted78 files are preserved. Artifact completion retires zero
paths. Private evidence under `target/rom-data-conditional-records8-cli/` includes
build/CLI process and no-write results, initial/corrected helpers, final summary,
source snapshot, preimage/current executable, seed copy and preservation/cleanup
receipts. The generation is `windows-cli/resources/<EUR SHA>/v1/e85-d84/generation-hw22uM`.

The source, model, native/lifecycle and earlier-family proofs remain closed.
One positive ordinary use and matching complete state/clock/image/OAM/audio pair
now pass below. Linux, USA, native Windows, new32:9,
full caller ABI, indirect references, successor70-byte extent and the full ROM
TODO remain pending. No performance/storage campaign, Android/package, assistant
commit or push occurs in this unit.

## Ordinary conditional-record Rumors-entry equivalence

**ROMDATA-04-05-CONDITIONAL-RECORDS8-PUB — complete for one ordinary EUR/Wine
case, 2026-10-29.** Normal Pub input reads the new conditional-record family.
The accepted42-frame suffix runs guest15181..15223 from a checkpoint derived
only through normal game controls. It serves468 new bytes in468 requests:
gate127, filter76, first key152, first operand76, second key34 and second
operand3. All six field classes are positive. The127 physical slots touched
include the51 zero-gate headers; this is not127 active records, all fields of
every slot, a distinct-byte union, or all predicate branches/caller contexts.
Capture, actual CLI and the complete-pair test report identical nine counters.

The seed is the already-retained normal Missions-list endpoint from the eligible
quest locator, at guest14969 with SHA-256
`b3195906e512e163cce1a88c051d5bce39e7865c4a11daf2da3be31dc3acd5a0`.
Its old620-frame route and older397-frame Pub acceptance are not replayed. The
authenticated classic image shows Desert Peril selected in the mission list.
One normal B press returns to Pub options after180 frames; all nine new counters
remain zero. Its image shows Missions selected with Rumors immediately above.
The next capture presses Up for three frames and A for12, first reads the new
source at relative42, and stops after32 frames of continuation. It executes74
frames, with the rolling relative32 checkpoint supplying the42-frame accepted
suffix. Discovery stops once all six field classes are observed.

The final image contains the NPC prompt “Heard the latest rumors?”; no displayed
rumor list, selected rumor or completed mission outcome is inferred. Both normal
captures execute254 frames on local copies. No guest RAM/register/task/ROM edit,
cartridge writer or forced guest identifier is used. The zero-use B phase is a
closed observation and is not repeated.

Image inspection uses read-only extraction from the saved FFSTATE. The full
payload checksum, source ROM hash, unique38400-pixel classic vector, following
1228800-pixel wide vector and valid RGB555 values are checked. The older Pub PPM
is240x160 classic with conversion `component * 255 / 31`, unlike the recent
wide/bit-replication profile initially assumed by the helper. Its complete pixels
match the authenticated classic vector exactly. The helper now verifies the
actual matching framebuffer/conversion and records that profile explicitly.
The old FFSTATE/observation retain their earlier guards; the old PPM/PNG are
treated as auxiliary outputs, not falsely claimed to appear in that guard map.
All three classic projections use saved data without another Wine UI run,
guest execution or mutation, and the earlier helper preimage is retained.

One warning-free Windows host-test build from569 frozen files produces
`63584945ab7a1ff6d0cdbf9ddc98b6b274ae0b86ec6640caf8915ee0250e54ba`.
It derives from the accepted568 CLI sources with only the passive observer leaf,
its test-module declaration and optional five-line positive-use guard overlaid.
Removing the declarations/guard restores both preimages byte-for-byte. Core and
runtime code are unchanged, and only the affected host-test fingerprint is
isolated. The same executable performs both captures and the full pair.

The existing72d44985 production CLI and e85-d84 generation-hw22uM replay this
new42-frame suffix without preparation, rebuilding or navigation. All77 logged
ID/hashes match, all80 managed paths retain hashes/mtimes, the existing28859-block
native cache stays exact, and all nine counters match the capture. One Wine
full pair using the same63584945 test executable then compares every42 complete
serialized states/guest clocks, classic/wide pixels, OAM and five audio streams.
All pass with those exact counters. Both ordinary arms use the same old native
cache; this is data-service equivalence rather than whole interpreter/native
parity. Dispatch counts202704/276411 and audio sample counts
`[92168, 92168, 11088, 11088, 92106]` are coverage only.

All143 actual guards,569 frozen source hashes,568 CLI hashes, three current
implementation hashes and80 managed files remain exact. Original normal seeds,
ROM, canonical executable, TinyCC loader and native cache are preserved.
Artifact completion retires zero paths. Private evidence under
`target/rom-data-conditional-records8-pub/` retains normal plans/endpoints,
`02-select-rumors/before-activation.ffstate`, `activation.input`, observations,
framebuffer projections, source preimages/snapshot, executable, CLI/pair results
and final/preservation/cleanup receipts.

This closes the declared source/model/managed/runtime/actual CLI chain and one
ordinary case for conditional-records8. No closed proof is replayed, and no
performance/storage campaign, Android change, package, assistant commit or push
occurs. Full caller ABI, all indirect references, successor70-byte extent, Linux,
USA, native Windows, new32:9 and the full ROM TODO remain pending. The next
independent source lead is713B3C with a70-byte reader stride; it requires its own
extent/field/overlap contract before a model or runtime claim.

## European mission-record source contract

**ROMDATA-01-MISSION-RECORDS70 — complete for the declared EUR source contract,
29 October 2026.** The catalog occupies `0x713B3C..0x71C73C`: 512 ordered records
of 70 bytes, totaling 35,840 bytes. Its SHA-256 is
`bbdbc955b9b3f7ed678123aa6bea8b6098f25f6a13a4ab94de669d1e103253dc`.
The mission association reuses the already-closed normal mission-selection and
event-join evidence; other field names remain structural.

Two independent scans start at `0x713B82`, index 1, advance by 70 and include
index 511. The getter directly addresses index 0. The resulting end is also
an independently rooted byte array at `0x71C73C`; the separate 30-byte array at
`0x71C740` has stride-one readers. These witnesses establish the physical
extent. The separate accessor returning 300 does not establish a catalog cap.

The original getter at `0x0D1F30` narrows its index to the low 16 bits and its
selector to the low 8 bits. Selectors 0 through 64 dispatch through 65 entries;
selectors 65 through 255 return zero without reading record data. There is no
guest index check against 512. Its unsigned scalar loads compose little-endian
values from individual bytes, including unaligned fields. All offsets below
are hexadecimal; selector numbers are decimal:

- Selector 0 reads LE16 at `+00`. Selectors 8/10/12 read LE16 at `+05/+08/+0B`,
  with selectors 9/11/13 reading the following unsigned operand bytes.
- Selectors 1/2 extract three bits at bit positions 0/3 of byte `+02`;
  selector 3 extracts six bits starting at bit 6 across `+02/+03`;
  selector 4 reads bits 4..6 of `+03`, and selector 7 extracts three bits
  starting at bit 7 across `+03/+04`.
- Selectors 14..18 extract widths 3/8/8/3/8 from starting byte/bit positions
  `+0E:0`, `+0E:3`, `+0F:3`, `+10:3`, `+10:6`.
- Selectors 19 and 20 return the same original encoded address, record `+12`.
  Selectors 21/22/23/24 return addresses at `+16/+1A/+1E/+22`.
  The getter does not read the pointed bytes or impose an element count.
  A separate direct reader composes LE16 from `+12/+13`.
- Selectors 25..28 read four LE16 values at `+22/+24/+26/+28`, sharing storage
  with the view returned by selector 24.
- Selectors 29/31 read unsigned bytes at `+35/+34`. Selector 30 returns
  byte `+33` multiplied by 200, and selector 54 similarly uses `+3E`.
- Selector 32 returns the original encoded address at `+2A`; selectors 33..41
  read the nine unsigned bytes at `+2A..+32`, sharing that storage.
- Selectors 42/44/53 map bytes `+36/+37/+3D` through the pure helper at
  `0x0CEEEC`: zero remains zero, otherwise add `0x0177` (375). The getter
  narrows the result to 16 bits. This helper has no live-memory dependency.
- Selectors 46..52 extract widths 4/7/6/4/7/6/6 from starting byte/bit positions
  `+38:0`, `+38:4`, `+39:3`, `+3A:1`, `+3A:5`, `+3B:4`, `+3C:2`.
- Selectors 5/6/55/56/43/45/61/62/63/64 expose bits 0 through 9 of LE16
  storage at `+41`. Selector 63 reads only byte `+42`; the others read both
  bytes. The complete two-byte storage remains intact.
- Selectors 57/58 read bytes `+3F/+40`; selector 59 reads LE16 at `+43`.
  Selector 60 reads the event-row byte at `+45` (69 decimal).

All storage survives reconstruction, including the 16 inline bytes at
`+12..+21`, unused getter bits in byte `+04`, byte `+11` and the flag word,
raw mapped/scaled operands, record zero, and every physical record identity.
The observed low ten bits of `+00` equal each physical index in the base ROM;
this observation does not become a parser constraint or a new guest bound.
No stored word is classified as a ROM pointer merely from its numeric value.

The already-closed normal selected-mission producer reads byte `+45` and
uses `0x71C760 + 12 * event_row`. The 512 numeric references have 173 distinct
values and four repeated-value groups. The zero value retains caller-specific
handling; it does not establish a universal null rule or the event catalog's
extent. Computed inline views preserve their original encoded addresses and
aliases rather than becoming separate owners.

All 35,840 bytes reconstruct exactly in original order. The span is disjoint
from all 77 accepted e85-d84 resources and their 50,491 source spans. Nineteen
authenticated windows (nine new, ten cached), 157 instruction/literal pins and
110 input hash/mtime guards pass. Legacy cached text is checked instruction by
instruction against its protected ROM window and pinned with its current text
hash; an unavailable historical text guard is not claimed. The aligned encoded
word census finds 38 base literals, two origin-plus-stride literals and two
interior data-word candidates without a proven reader role. It does not claim
all indirect or unaligned references.

This unit performs static inspection only: no build, Wine runtime test, game
execution, checkpoint, navigation or previous-proof replay. Schema 1, e85-d84
and the accepted 78 files remain unchanged; artifact completion retires zero
paths. Private evidence under `target/rom-data-mission-records70/` includes
the source contract, selectors, lossless records, numeric references/aliases,
root census, authenticated windows, pins and preservation/cleanup receipts.

The strict model and original-getter Wine proof now pass below; managed runtime,
actual CLI and ordinary use remain pending. Full caller ABI, all unnamed field meanings,
global inline-view element counts, successor-array and event-catalog contracts,
Linux, USA, native Windows, new32:9 and the full ROM TODO are unverified. No
performance or storage campaign, Android change, package, assistant commit or
push occurs here.

## Typed mission records and original-getter proof

**ROMDATA-02-MISSION-RECORDS70 — complete for the declared model and EUR/Wine
getter proof, 29 October 2026.**
[`mission_records70`](../crates/gba-core/src/rom_data/mission_records70.rs)
adds a strict, lossless core model of all 512 records and one 35,840-byte source
span. Scalar integers, fixed byte arrays, packed residual bits, mapped/scaled
raw operands and physical order remain intact. Unknown JSON fields, wrong
numeric types/widths, array lengths and physical shape are rejected. Shape
validation is separate from authentication against the exact EUR ROM, complete
source hash and all 19 source-contract windows; it does not impose new value
enums or require the observed header/index relationship.

`Records70::query` narrows index/selector to their original low 16/8 bits.
Invalid selectors return `Some(0)` without a record lookup. The seven address
selectors compute their original encoded addresses even for indices outside
this physical owner. An unowned scalar returns `None`, meaning that the owner
cannot answer that original read; it introduces no guest bounds check or null
fallback. Inline aliases, zero mapping, multiplication by 200 and every unsigned
selector projection retain the source contract.

One warning-free Windows core-test build uses 571 frozen source files and 242
selected core inputs, preserving all 569 accepted preimage hashes. Only the
new model/test leaves and one public module declaration are overlaid; removing
that declaration restores the core hub byte-for-byte. The executable SHA-256 is
`663e8b87330b587bae353fb103acdf0bf39f3ef55c153cd218c31de6500ae72a`.
No frontend or parallel menu/content/debug change is compiled in this unit.

One focused Wine filter passes 21 format/authentication guards and 698 calls
through the original getter, from its entry at `0x0D1F30` through its return,
including the real pure helper at `0x0CEEEC`. The 438 base cases cover all 65
selectors at physical indices 0/1/58/299/300/511, high-bit normalization,
invalid-selector zero, computed views beyond this owner and scalar reads at
indices 512/65535. Those scalar probes verify the real raw getter result while
the model correctly reports no owned value. The 260 synthetic calls use four
isolated 70-byte patterns at record 511 with high incoming index/selector bits.
No ordinary checkpoint, cartridge save or game fixture is edited.

Independent Python expectations, the typed model and actual return values
agree. Each observed unsigned-byte load has the expected effective address and
order, including the one-byte path for flag bit 8. All EWRAM, VRAM, OAM and
palette bytes are unchanged. IWRAM matches exactly, including the expected
main/helper return-link words; SP, R4 through R12, Thumb return state and final
ROM bytes are checked. The original getter reads 324 distinct owned source
bytes across the base cases and 54 across the synthetic cases. These are
separate from complete 35,840-byte reconstruction: address-returning selectors
do not dereference the 16 inline bytes at `+12..+21`. The 17,213 executed
instructions are coverage only.

All 139 preservation guards, 571 frozen hashes, three current implementation
hashes, 569 prior accepted hashes and 110 closed-source guards remain exact.
Artifact completion retires zero paths. Private evidence in
`target/rom-data-mission-records70-model/` retains independent model/cases/source
expectations, source preimages/snapshot, executable, Windows build and Wine
results, read-coverage counts and final/preservation/cleanup receipts.

Schema 1, e85-d84, 77 managed resources and 78 accepted files remain unchanged.
Managed runtime/native-clock/lifecycle checks now pass below; actual CLI and
ordinary use are the next work. Full caller ABI, other field meanings, indirect references,
successor arrays/event-catalog contracts, Linux, USA, native Windows, new32:9 and
the full ROM TODO remain pending. No completed proof is replayed, and no
performance/storage measurement, Android/package change, assistant commit or
push occurs.

## Managed mission records and typed runtime reads

**ROMDATA-03-04-MISSION-RECORDS70-RUNTIME — complete for combined EUR/Wine
publication and runtime scopes, 29 October 2026.** e86-d85 adds resource index
77, `gameplay.mission-records70`, file `mission-records70.json`, format
`mission-records70-v1-json`. Its single 35,840-byte source span has no
dependencies. The generation contains 79 files and 78 resources; all 77 prior
resource records and payload files remain exact.

The immutable owner serves original source bytes on pages `0x713..0x71C`,
composing the previous conditional-record owner on the left and raw successor
bytes on the right. Original guest selectors, encoded addresses, event joins
and timing remain guest code. Ten disjoint physical storage classes count word,
packed, operand, inline, byte-list, scaled, scalar, mapped, flag and event bytes.
Together with request/served-byte counts and physical records used, these form
13 counters; eight 64-bit masks retain all 512 physical identities. These names
classify storage and do not assign new game semantics.

Two warning-free Windows host-test builds use 573 matched frozen sources and
243 selected core inputs. The first executable, `73326ad9..`, passes creation,
all 77 prior payload/manifest identities and interrupted publication of the new
file. Its first positive attach then fails the historical 1 KiB shared/OBJ
allocation cap, before attach guards, native cases or lifecycle checks execute.
That calculation includes the entire growing `RuntimeResources` structure and
its resource handles; it is not a measurement of the new payload or process RSS.

Following the requested deferral of space limits, attach no longer rejects the
authenticated owner using the historical 1 KiB shared/OBJ or 64 KiB BG allocation
caps. Three legacy allocation assertions are removed. Input parsing bounds,
complete ROM/source authentication, typed bindings and transactional attach
remain active. No capacity optimization or performance/RSS campaign is run.

The second executable is
`455bdb1cd8aef0ccd72df16ceafbb0f483d6b4cebb36891c492251efaccf7276`.
A remaining-only Wine filter reuses the same published generation, hydrates only
its file hashes into independently ROM-derived metadata and validates every
source/format/dependency/order identity. It passes 14 rejected-attach cases,
two incomplete-resource-set cases and unchanged complete state/owner after
failure. Creation and interrupted publication are not repeated. The initial
failed filter remains a failure; acceptance combines its closed publication
scope with the second filter's runtime scope.

Forty-one original-code cases compare complete serialized states and guest
clocks across raw interpreter, typed interpreter and typed compiled execution:
16 load prefixes and 25 getter calls, including the pure helper, normalized
inputs, an invalid selector, an unowned scalar and an unbounded inline address.
All 35,840 raw source bytes are altered **after** Load/setup. Three saved native
objects retain libraries through use, fuse Thumb BL pairs and exclude each
family's stop boundary. Every native dispatch accounts for direct read callbacks
and the real `interp_one` callback. Native execution serves 52 new bytes and five
previous-family bytes, all attributed; its fallback-source deltas are zero.
These are served-byte totals, not a distinct-byte union or whole-catalog native
coverage. The 168 compiled entries and 69 dispatches are coverage only.

Separate bus checks read all 35,840 altered bytes through the typed owner, all
ten classes and 512 identities, 512 record boundaries, widths, ROM mirrors and
typed/prior/raw edge compositions. Missing files and failed attach preserve the
same owner. Load, slot Load and Undo retain the same Arc. DMA and CpuSet copy
17,922 halfwords; CpuFastSet copies 8,968 words. All three transfers compare
complete states and guest clocks, including the raw bytes beyond this owner.
The generation's 79 payload/manifest hashes still match the first publication.

The dataset SHA-256 is
`0c170fce4b8a04b6a5beb839ec7dbfca810824fb4da87b7417f728b0825fc575`,
the manifest hash is
`8dc9d972ff9d6603522f879f77c7c04676dbd17565db5a4d4bdf1ec98055eeaa`,
and the new JSON hash is
`e41044165ac3391e091d3cd4174f3b98c9d96e7c62645d7251e482c6752ce5ce`.
All 860 guards, accepted/diagnostic 573-file snapshots, 571 model preimages,
eight current implementation hashes and 78 prior files remain exact. Artifact
completion retires only the disposable interrupted-publication copy. Private
evidence under `target/rom-data-mission-records70-runtime/` retains the accepted
dataset, both executables/snapshots/logs, allocation-fix preimages, native
objects/observations and combined `close-final.py` receipts. The original
`close-runtime.py` assumptions are obsolete and that script is not executed.

No source/model/old ordinary proof, normal checkpoint, navigation or cartridge
write is replayed. Machine/save/native-cache/C API ABI remain unchanged. Actual
production CLI registration now passes below; one positive ordinary suffix/full
pair is next. Full caller ABI, indirect references, successor-array/event-catalog
contracts, Linux, USA, native Windows, new32:9 and the full ROM TODO remain
pending. Parallel menu/content/debug/package work is preserved and excluded
from these frozen builds. No performance/storage campaign, Android change,
package, assistant commit or push occurs.


## Actual mission-record CLI registration

**ROMDATA-04-MISSION-RECORDS70-CLI — registration/startup complete for EUR/Wine,
29 October 2026.** One warning-free production Windows build uses 573 files
byte-identical to the accepted runtime snapshot, without source overlays. Its
executable SHA-256 is
`738b7f204da2fb45b0615c3673114ec604fb72a654810edbb3567be3d996f382`.
Only the affected core-library/production and matching-menu fingerprints are
isolated. The canonical executable's original hash and modification time are
restored in the build's `finally` path. Parallel menu/content/debug/package
changes are preserved and excluded from the frozen source snapshot.

Three actual CLI children under Wine exit zero: creation of e86-d85, reuse of
that same generation, and `runc --rom-data` startup for one neutral frame. All 79
generation files equal the accepted runtime dataset, all 78 logged resource
ID/hash pairs match, and all 81 managed paths retain hashes and modification
times during reuse/startup. The old 28,859-block native library loads unchanged.
The new entry is index 77, `gameplay.mission-records70`, with its single
35,840-byte source span and no dependencies.

The private generator initially matches the wrong dictionary-index token and
stops on its own assertion before any Wine child. Only its generator section is
corrected; the manifest's actual new-resource index is checked before launch.
The 573-file snapshot, canonical preimage and ongoing valid build remain intact.
No source copy, compilation or actual CLI preparation is repeated.

Startup uses an exact local copy of the retained normal guest24755 state and
one neutral frame to24756. Its original SHA-256 is
`79be0fcf4f674f69975c915f17410c0610df8bb4b1e7f899cbc4251f373e27ff`.
All 13 mission-record counters are zero. No action, navigation, new checkpoint
or saved endpoint is produced. This proves registration/startup, without
accepting a positive ordinary case, a new negative locator phase or full-pair
equivalence.

All 195 guards, 573 CLI and 573 accepted-runtime source hashes, original inputs,
79 accepted files, canonical executable, native library and TinyCC loader remain
exact. Artifact completion retires zero paths. Private evidence under
`target/rom-data-mission-records70-cli/` retains source/canonical preimages, the
corrected generator, executable, CLI child/no-write receipts and final summary.
The generation is `windows-cli/resources/<EUR SHA>/v1/e86-d85/generation-hu7Ei8`.

Source, model, native and lifecycle proofs remain closed. One positive ordinary
mission-information suffix and complete state/clock/image/OAM/audio pair now pass
below. Linux, USA, native
Windows, new32:9, full caller ABI, indirect references, successor-array/event
catalog contracts and the full ROM TODO remain pending. No performance/storage
campaign, Android/package change, assistant commit or push occurs.


## Ordinary mission-information equivalence

**ROMDATA-04-05-MISSION-RECORDS70-MISSIONS — complete for one ordinary EUR/Wine
case, 29 October 2026.** Normal input opens the Giza Plains mission-information
page. The accepted33-frame suffix runs guest15017..15050 and serves five new
bytes in five requests, all in the packed-byte class, touching one physical
record. All13 counters match capture, actual CLI and full-pair replay. The other
nine field classes are zero: this does not prove all fields of that record, all
512 records, five distinct bytes, acceptance of a mission or a battle outcome.

The original normal Missions-list checkpoint at14969 retains SHA-256
`b3195906e512e163cce1a88c051d5bce39e7865c4a11daf2da3be31dc3acd5a0`.
Its already-authenticated classic PNG and projection receipt are read and
inspected without rendering or replaying the earlier620/397-frame routes.
Desert Peril is selected, with Giza Plains immediately below. One new capture
presses Down for three frames at relative8 and A for12 at relative40. The first
new-source read is at relative49, guest15019. The observer stops after its
32-frame activation window, executing81 frames in total. Its rolling relative48
checkpoint supplies the33-frame suffix: A held for four frames, then29 neutral.
Discovery stops after this single positive capture.

The capture's actual Wine child and test pass. Its private parent helper then
fails while registering completed outputs because a steps list was absent.
Only existing output registration is repaired; no second capture, Wine child,
game input or build is run for that bookkeeping error. The endpoint's complete
wide284x160 PPM matches the authenticated FFSTATE framebuffer with bit-replicated
RGB conversion. The derived classic PNG shows Giza Plains, rank1, information
page1/3. The old seed receipt separately retains its classic240x160/scaled-color
profile. No guest RAM/register/task/ROM edit, forced identifier or cartridge
write is used.

One warning-free Windows host-test build uses574 frozen files: the accepted573
CLI sources plus one passive observer leaf, its test-module declaration and an
optional five-line positive-use guard. Removing the module/guard restores both
hubs byte-for-byte, and core/runtime sources are unchanged. Its SHA-256 is
`3d21e89cd252485aed02065e58c158712772c6e677582ff284e7af800172528e`.
The same executable performs the capture and complete pair.

The existing738b7f20 production CLI and e86-d85 generation-hu7Ei8 run the new
33-frame suffix without preparation, rebuilding or navigation. All78 logged
ID/hash pairs match, all81 managed paths retain hashes/mtimes, and the old
28,859-block native cache remains exact. One Wine full-pair test using the same
3d21e89c executable compares every33 complete serialized states/guest clocks,
classic/wide pixels, OAM and five audio streams. All pass with the exact13
counters above. Both arms use the same old native cache; this is data-service
equivalence, not whole interpreter/native parity. Dispatch168998/217502 and
audio sample counts `[72418, 72418, 8712, 8712, 72342]` are coverage only.

All133 guards,574 frozen hashes,573 CLI hashes, three current implementation
hashes, original seeds and81 managed files remain exact. Artifact completion
retires zero paths. Private evidence under
`target/rom-data-mission-records70-missions/` retains the seed/projection
receipts, normal plan, accepted `01-select-mission/before-activation.ffstate`,
`activation.input`, endpoint/observations, source preimages/snapshot, executable,
CLI/pair results and final preservation/cleanup receipts.

This closes the declared mission-record source/model/managed/runtime/actual CLI
chain and this ordinary case. Full caller ABI, all indirect references, other
ordinary field classes, successor byte-array/event-catalog contracts, Linux,
USA, native Windows, new32:9 and the full ROM TODO remain pending. No closed
proof, old route or fixture is recreated; no performance/storage campaign,
Android/package change, assistant commit or push occurs.


## European selection-byte-table source contract

**ROMDATA-01-SELECTION-BYTE-TABLES — complete for the declared EUR source
contract, 29 October 2026.** Two unsigned-byte views occupy34 bytes:
`0x71C73C..0x71C740` contains four count thresholds, and
`0x71C740..0x71C75E` contains30 ordinal weights. The combined SHA-256 is
`d758af5f1a07613f1c2047257d42ef9cbfac83b63783ee6fd0e7b3879370b8dd`.
The proposed neutral resource is `gameplay.selection-byte-tables`; semantic
mission/region names are not inferred from neighboring assets.

The original routine at `0x0D3228` counts nonzero low-three-bit headers in five
live six-byte records at `0x02002E34`. It examines all five headers and permits
only counts0..3 to read the first array; counts4/5 exit before that ROM load.
The independent second root begins exactly four bytes later. The threshold is
loaded unsigned and compared against a signed16 result from external numeric
helpers, with equality/below continuing. Their second argument is100 at this
stage. This establishes the data's role without imposing a percentage range,
RNG distribution, modulo formula or new guest-wide count limit.

Two stride-one scans independently reload the weight root and use ordinals
1..30, corresponding to physical positions0..29. Each queries the real helper
at `0x0377BC`. That helper narrows its input to eight bits and returns the raw
live byte at `0x02002CC3 + 12 * (low8(ordinal) - 1)`, using32-bit address
arithmetic. The helper itself has no0/30 guard and does not normalize to bool;
its callers treat any nonzero low byte as eligible. Mutable EWRAM is excluded
from the exported base data.

The first scan adds each eligible unsigned weight and still visits every
ordinal when a value is zero. A zero total exits before the next numeric stage.
The second stage retains the full32-bit helper result as a rank; its second
argument is the first-scan total. A fresh live query precedes each eligible
weight read. The original subtracts the unsigned weight with32-bit wrap and
advances while the resulting signed rank is nonnegative. The first negative
result selects its ordinal; exhaustion at31 exits the routine path. No extra
negative-rank rejection, zero-weight shortcut or cached eligibility is invented.
These describe the observed stages, not a complete routine/RNG model.

All34 bytes reconstruct exactly in physical order. Equal values remain distinct
positions; there are no stored ROM pointers or implied pointer aliases. The
aligned encoded-word census finds one literal for each root and36 for the next
root at `0x71C760`, whose independent reader uses stride12. The two bytes at
`0x71C75E..0x71C760` remain opaque and unowned; no padding/header or event-catalog
extent is inferred. The new spans are disjoint from78 accepted e86-d85 resources
and50,492 existing source spans.

Six authenticated static windows (two new, four cached),95 instruction/literal
pins and96 input hash/mtime guards pass. The additional windows establish the
live-header base and exact eligibility reader; the already-closed mission
source/ordinary proofs are not repeated. The cached text is authenticated
against both its exact ROM window and opcode bytes. Artifact completion retires
zero paths. Private evidence under `target/rom-data-selection-byte-tables/`
retains arrays, per-position/live-input references, equal-value groups, two
source spans, root census, authenticated windows, pins and preservation receipts.

This is static inspection only: no build, Wine/game execution, fixture or
navigation. Schema1/e86-d85/79 files remain unchanged. The strict typed model
and original-prefix Wine proof now pass below; managed runtime also passes.
Actual CLI and one ordinary threshold-use case now pass below. Full routine ABI, numeric-helper internals/distribution, all indirect
or unaligned references, global ordinal semantics, the opaque gap, event-catalog
extent, Linux, USA, native Windows, new32:9 and the full ROM TODO remain pending.
No performance/storage campaign, Android/package change, assistant commit or
push occurs.


## Typed selection-byte tables and original-stage proof

**ROMDATA-02-SELECTION-BYTE-TABLES — complete for the declared EUR model and
Wine stages, 29 October 2026.**
[`selection_byte_tables`](../crates/gba-core/src/rom_data/selection_byte_tables.rs)
retains the four thresholds and thirty weights as fixed unsigned-byte arrays,
with their two physical source offsets. Strict JSON rejects unknown fields,
wrong lengths/types and values outside u8. Shape validation checks offsets
without inventing value enums or percentage caps. Exact EUR ROM/source and
six reader-window fingerprints are authenticated separately. The two-byte gap
after the arrays is excluded from byte ownership; equal values keep their
physical positions. All34 bytes and both source spans reconstruct exactly.

Diagnostic methods count all five low-three-bit live headers, sum eligible
weights, and scan for the first signed-negative result after a wrapping32-bit
subtraction. Each scan requests the original raw live status byte in ordinal
order. A zero weight still participates; a supplied negative rank is not
rejected. These methods describe individual stages, not the numeric helpers
or the complete routine. The guest's zero-total exit precedes the second
numeric stage. Negative-rank/zero-total combinations in isolated choice probes
do not establish that the complete routine can produce them.

One warning-free Windows core build uses576 frozen files/245 selected core
inputs. It overlays only two leaves and one module declaration onto574 accepted
source hashes; removing the declaration restores the core hub byte-for-byte.
Executable SHA-256:
`b40503b87caafceae22f9b023a498df868e6fa31a7e49c71868f9d0b187d1ebc`.
One Wine filter passes18 shape/JSON/authentication guards,45 base and24
isolated synthetic stage cases. It executes original count/threshold code
from `0x0D323C`, sum/zero-total code from `0x0D327E`, and choice code from
`0x0D32B4`, including actual live reader `0x0377BC`. Independent Python
expectations, the typed projections, actual results, live-query order and
unsigned ROM-load order agree. Cases include counts0..5, masked high bits,
zero/nonzero live bytes, exhaustion, zero/all255/alternating/numeric source
patterns and signed32 extremes with wrap.

The original stages observe all34 base source bytes and32 synthetic bytes;
complete reconstruction remains a separate check. EWRAM/IWRAM/VRAM/OAM/palette
remain byte-exact; SP/R8..R12 and final ROM bytes are checked. The30,480 executed
instructions are coverage only. All123 preservation guards,576 frozen hashes,
three current hashes,574 accepted preimages and96 closed-source guards pass.
Artifact completion retires zero paths. Private evidence under
`target/rom-data-selection-byte-tables-model/` retains independent cases/model/
source expectations, preimages, immutable snapshot, executable, build/Wine
results and final preservation/cleanup receipts.

This model unit leaves Schema1/e86-d85/79 managed files unchanged. Managed
publication and typed bus/native state-clock/lifecycle checks now pass below
as e87-d86. Actual CLI and one ordinary threshold-use case now pass below. Numeric-helper internals/distribution, prologue/
epilogue/full routine ABI, all indirect references, opaque gap/event-catalog
extent, Linux, USA, native Windows, new32:9 and the full ROM TODO remain open.
Parallel frontend edits are preserved outside this core snapshot. No ordinary
checkpoint is changed or navigation repeated, and no performance measurement
is performed.


## Managed selection-byte tables and typed runtime reads

**ROMDATA-03-04-SELECTION-BYTE-TABLES-RUNTIME — complete for the declared
EUR/Wine managed and runtime scope, 29 October 2026.** e87-d86 adds index78,
`gameplay.selection-byte-tables`, in `selection-byte-tables.json` with format
`selection-byte-tables-v1-json`, two source spans of4/30 bytes and no dependency.
All78 prior resource records/coverage entries and payloads remain exact; there
are80 files/79 resources. Schema1 and USAe8-d7 remain unchanged.

The immutable fixed-array owner supplies only34 bytes on physical page71C.
Reads compose with the previous mission-record owner and raw bytes beyond
`0x71C75E`, including the opaque gap and next event root. Original count, live
eligibility, numeric helpers, wrapping rank arithmetic and guest control flow
remain original instructions. Six nonserialized counters distinguish bus reads,
served bytes, threshold/weight bytes and physical threshold/weight positions.
Repeated equal values keep separate position bits. No guest Machine, save-state,
native-cache or C API ABI changes. Strict bounded parsing and complete source/
format/dependency/full-set authentication precede transactional attachment; no
allocation cap is introduced.

One warning-free Windows host-test build uses578 frozen files/246 core inputs
from576 accepted model sources plus two new leaves. Executable SHA-256:
`e5b4566884e6e4d3c41565c5e0aefef0c808842c3f3bd181e6e04c8826ebd29d`.
One Wine filter passes new80-file publication, all78 prior records/files exact,
and failure while writing the new JSON without publishing a valid manifest.
Fourteen forged payload/offset/source length/hash/role/extra span/dependency/
format/coverage/JSON cases and two incomplete-set cases are rejected. Failed
attachment preserves the same owner and complete serialized guest state.

Twenty original/interpreted/native cases compare complete state and guest clock:
12 byte/halfword/word prefixes cover both arrays, mirrors, the prior owner and
raw right border; eight count/sum/choice stages include count rejection, zero
weight total, selection and exhaustion with the real live helper. Four separate
native families exclude their stop boundaries. All34 raw source bytes and four
prior-owner bytes are changed only after Load/setup; restoring the ROM before
state comparison preserves exact identities. Actual typed service totals76 new
bytes and five previous-owner bytes, all attributed to read8/16/32 or interp_one
callbacks, with zero fallback-source deltas. These are served-byte counts, not
a distinct-byte union or full routine/ABI proof. The91 compiled entries and119
dispatches are coverage only.

Bus checks read every34 bytes, all4/30 physical positions and both storage
classes, then test unaligned C API widths, mirrors, both array boundaries and
prior/raw composition. An unrelated old owner leaves the new counters unchanged.
With dataset files unavailable, failed reattach, snapshot Load, slot Load and
Undo retain the same Arc and exact states. DMA3/CpuSet20 halfwords and CpuFastSet
16 words match complete states/clocks, including the raw surrounding bytes.

All243 guards,578 frozen hashes,576 model hashes, seven current implementation
hashes and79 prior files pass. Cleanup retires only the successful interrupted
publication copy; the80-file accepted dataset, source preimages, executable,
four native objects and build/Wine/results remain under
`target/rom-data-selection-byte-tables-runtime/`. Dataset identity:
`2721d6d198605abc19a9f073ca3c82117171bfafb916b3015f6951212c3f2405`.
Manifest SHA-256:
`3915947729adcea74b01c2017ec55d5d1f42a2317860a8973141ca13618707c7`.
JSON SHA-256:
`b02a0019a8fe571869d4c08dea47b92b64e6b345abd5fe9cffe7c7bf9fd1ccdb`.

Actual production CLI registration/reuse and one ordinary threshold-use case now
pass below. Numeric-helper internals/distribution, full routine ABI, all indirect
references, opaque gap/event-catalog extent, Linux, USA, native Windows, new32:9
and the full ROM TODO remain pending. Source/model/old acceptance proofs are not
repeated; ordinary checkpoints/navigation and parallel frontend edits stay
outside this unit. No performance or storage campaign is performed.


## Actual selection-byte CLI registration

**ROMDATA-04-SELECTION-BYTE-TABLES-CLI — complete for actual EUR CLI
registration/startup, 29 October 2026.** One warning-free production Windows
build uses the same578 accepted runtime sources, with no source overlays.
Its SHA-256 is
`22af4132047c497ec11c461cd911f7a531b50062113578b841c4aa5be37da1d1`.
The canonical executable is restored with its original hash and modification
time after the build. Parallel frontend edits remain outside this snapshot.

One Wine orchestration runs three actual commands: create the e87-d86 dataset,
reuse it and start one neutral frame from a copy of the retained normal
frame24755 checkpoint. All exit0. All80 generation files match the accepted
runtime dataset, all79 runtime ID/hash pairs match the manifest, and all82
managed paths retain their hashes/mtimes during reuse and startup. Index78 has
the correct ID/format, no dependencies and two source spans totaling34 bytes.
The old28,859-block native cache is loaded unchanged; no translation is rebuilt.

The guest advances24755→24756 with all six new usage counters zero. This
verifies attachment/startup, not positive ordinary consumption or scene
equivalence. No action, navigation, new checkpoint derivation, saved endpoint,
source/model/runtime proof replay or performance measurement occurs. All192
preservation guards,578 CLI and578 runtime source hashes,80 accepted payloads,
ROM, native cache, TinyCC, original seed and canonical executable pass. Artifact
completion retires zero paths. Private evidence under
`target/rom-data-selection-byte-tables-cli/` retains preimages, immutable source
snapshot, executable, three command logs, no-write/summary/preservation/cleanup
receipts and the e87-d86 generation-ZloxMx dataset.

One ordinary positive threshold-use suffix and complete state/clock/image/OAM/
audio comparison now pass below. Full routine ABI, numeric-helper internals/distribution, indirect
references, opaque gap/event-catalog extent, Linux, USA, native Windows, new32:9
and the full ROM TODO remain open. No unrelated parallel work is attributed
to this validation.


## Ordinary selection-threshold travel equivalence

**ROMDATA-04-SELECTION-BYTE-TABLES-ORDINARY — complete for one ordinary EUR
threshold-use case on Wine, 29 October 2026.** New static caller inspection
finds the direct Thumb call at `0x0D3724` into `0x0D3228`. Its caller narrows
the incoming argument to eight bits and skips this path when zero. Two other
direct callers supply zero; wrapper `0x0D6970` supplies one and has three direct
call candidates. Eight bounded new windows/354 opcode pins authenticate this
chain. This is a direct-call census, not complete indirect reachability.

Readonly decoding of four selected, checksum-authenticated EUR snapshots finds
initial guard byte6 and one/two nonzero low-three-bit headers. The existing
normal Giza map checkpoint at guest19049 is selected, with two headers and
seven nonzero live status bytes. Its cached map image is inspected without
rerendering or regenerating the checkpoint. The old Giza travel proof remains
closed; this capture supplies the new owner's missing ordinary-use criterion.

A test-only passive observer leaf, one module declaration and an optional
five-line positive-use guard are overlaid onto the accepted578-source CLI
snapshot. The579-file Windows build is warning-free; executable SHA-256:
`8f3bee9797a1bb3666697ba487ae67b83584537646d9ef05ba9d2c7642b0d7de`.
Inverse hub/validator edits reproduce the preimages exactly; core/runtime
sources remain unchanged. Parallel frontend work is excluded.

One normal capture on an exact seed copy uses A for12frames from relative1,
then neutral input, bounded to360frames. It stops after129frames,19049→19178,
with first source use at relative97/guest19147. The retained rolling point at
relative96 gives a33-frame suffix19145→19178. Discovery stops after this one
positive capture. ROM, original checkpoints and cartridge saves remain unchanged;
there is no manual RAM/register/task/ID edit or numeric/RNG forcing.

All six counters agree across capture, the same22af4132 production CLI and the
same8f3bee97 test executable's complete pair:

- bus reads1; served source bytes1; threshold bytes1; weight bytes0;
- physical threshold positions1; physical weight positions0.

The ordinary path therefore proves one threshold position, not all four, any
weight position, successful selection or an event/mission outcome. Weight use
and wider source coverage retain the targeted source/model/native evidence.
The authenticated fullwide284×160 PPM matches the complete saved framebuffer;
a readonly classic projection shows the world-map/calendar screen near Giza.

The actual CLI reuses the same e87-d86 generation-ZloxMx without preparation,
rebuilding or navigation. All79 ID/hash pairs and82 managed path hashes/mtimes
remain exact, with the old28,859-block native cache unchanged. One Wine full
pair compares all33 complete serialized states/clocks, central/wide pixels,
OAM and five audio streams; every comparison passes with identical six counts.
Both arms use the same old native cache: this is data-service equivalence, not
a claim of whole interpreter/native parity. Dispatch203258/519441 and audio
counts `[72418, 72418, 8712, 8712, 72342]` are coverage only.

All140 guards,579 frozen source hashes,578 CLI hashes, three current paths,
original seed and82 managed files remain exact. Artifact completion retires
zero paths. Private evidence under
`target/rom-data-selection-byte-tables-ordinary/` retains caller windows/gates,
normal seed copies/input, accepted33-frame checkpoint/suffix, endpoint images/
projection receipt, source preimages/snapshot, executable and CLI/pair/final
preservation/cleanup results.

This closes the declared source/model/managed/runtime/actual CLI chain and one
ordinary case. Other ordinary threshold/weight positions, full routine ABI,
numeric-helper internals/distribution, indirect references, opaque gap/event-
catalog extent, Linux, USA, native Windows, new32:9 and the full ROM TODO remain
pending. No closed source/model/native/registration proof is replayed, and no
performance/storage campaign, Android/package change, assistant commit or push
occurs.


## European event-record source contract

**ROMDATA-01-EVENT-RECORDS12 — complete for the declared EUR source contract,
29 October 2026.** `0x71C760..0x71D360` contains256 ordered12-byte records,
3,072 bytes, SHA-256
`e74541202207ed2249fcec14f6ca56073ce3b786acaa08f8b0efbdec1d858f24`.
The proposed resource is `gameplay.event-records12`, with one physical owner.
It is disjoint from79 accepted e87-d86 resources/50,494 source spans.

The extent combines three witnesses: the explicit backward scan of indices
255..1 from `base + 255*12`, a live unsigned-byte selector addressing0..255,
and the independently rooted next catalog at `0x71D360`, used with stride27.
This establishes physical storage, not a new global guest index cap. Another
reader loads an unsigned16 index and computes `base + 12*index` without checking
256; queries beyond physical ownership retain their original outside reads.
Index0 is retained even though this script scan skips it.

The lossless layout is structural: unsigned header00/key01 bytes, unsigned
little-endian primary02/alternate04 halfwords, unsigned parameter06/byte07,
raw flags08 halfword and two opaque bytes at0A..0B. The original flags reader
masks8; byte07 is tested for zero/nonzero. Residual bits and all opaque bytes
remain intact. Zero tails are not declared padding, and no value enum, global
null rule, new foreign-key cap or stored ROM-pointer interpretation is added.
All3,072 bytes reconstruct in order; repeated values/records retain positions.

The pointer at `0x71D1EC` is exactly physical row225 of this owner, with31
remaining physical positions. It is a shared interior view, not another asset.
The conditional reader at `0x009D04` narrows its argument to eight bits. When
the supplied record's alternate04 is nonzero, it reads primary02 from
`0x71D1EC + 12*low8(argument)` and keeps the supplied alternate04; otherwise it
uses direct primary02 and alternate0. That helper has no31-position guard,
so high arguments may refer outside this owner. The selection suffix separately
uses ordinals1..30 into this view, corresponding to physical rows226..255.
No host cap or duplicate child ownership is introduced.

The script callback at `0x127388` reads a complete16-bit key from two operand
bytes, then compares it against unsigned key01 while scanning255..1. It stops
on the first backward match, so repeated keys choose their highest physical
row. A key above255 cannot match; row0 is excluded regardless of its contents.
A match stores the physical byte index at `0x02003C2A` and passes primary02 with
alternate0 to the original live setter. Eight duplicate-key groups and one
identical-record group are retained. This is static behavior, not new script
or event execution acceptance.

The closed normal mission-selection evidence supplies a separate join from
mission byte45 to an unsigned event-row index. Event key01 feeds original event
start logic, including the special4A live-selector path. Parameter06 feeds
the independently rooted27-byte catalog at `0x71D360`; its extent and field
semantics remain a separate task. Primary/alternate targets retain their own
owners and outside behavior; this contract imposes no unconditional target cap.

Fifteen authenticated windows (ten new/five cached),67 explicit instruction/
literal pins and112 hash/mtime guards pass. Cached windows are checked against
their declared ROM hashes and every opcode; the old initial preservation map
does not contain every later window, so no missing historical text stamp is
invented. A private helper stopped before writing outputs on that missing-key
assumption; it was corrected to authenticate those cached windows directly.
No disassembly, build, test or old acceptance is repeated to repair that helper.

The full-ROM aligned encoded-word census is reused:36 base literals, two
interior-view literals and25 next-root literals; there are no other candidates
inside this range in that representation. This is not all indirect or unaligned
references. Artifact completion retires zero paths. Private evidence in
`target/rom-data-event-records12/` retains ordered records, references, interior
views, source span, root census, authenticated windows, pins and preservation
receipts. Source tracing uses no build, Wine/game execution, fixture or
navigation. Schema1/e87-d86/80 managed files remain unchanged.

The strict typed model/original-prefix Wine proof and managed runtime now pass
below; actual CLI and one ordinary mission-entry case also pass below. Full routine ABI, live script/
event state effects, indirect references, the preceding two-byte opaque gap,
next27-byte catalog extent, Linux, USA, native Windows, new32:9 and the full
ROM TODO remain pending. No performance/storage campaign, Android/package
change, assistant commit or push occurs.


## Typed event records and original-prefix proof

**ROMDATA-02-EVENT-RECORDS12 — complete for the declared EUR model/prefix scope
on Wine, 30 October 2026.**
[`event_records12`](../crates/gba-core/src/rom_data/event_records12.rs) retains
256 ordered12-byte records, unsigned fields, all flags and the two opaque tail
bytes. Strict JSON rejects unknown fields, wrong types/widths/array lengths;
shape validation checks source offset, count and ordered physical index only.
It imposes no observed-value enum, zero-null rule or foreign-key cap. Exact EUR
ROM/source and all15 source-window fingerprints are authenticated separately.
All3,072 bytes and one source span reconstruct exactly.

Physical `record`/`byte_at` queries return absence outside this owner. The
computed view narrows its supplied index to16bits and retains the original
encoded address beyond physical index255. The shared interior view narrows
its argument to8bits; physical indices225..255 answer arguments0..30, while
higher arguments retain an encoded address and unanswered owned data. This
introduces no guest bounds check or raw-zero fallback. The conditional pair
uses the supplied record's alternate04 as the gate: direct primary/zero when
zero, alias primary/original alternate when nonzero. The script projection
compares the full16-bit key and finds the first match in backward255..1 order,
with row0 excluded even for synthetic data. Live setters/event start remain
original guest work.

One warning-free Windows core build uses581 frozen files/248 core inputs from
579 accepted preimages plus two leaves. Removing the one module declaration
restores the core hub byte-for-byte. Executable SHA-256:
`a4b88a69137416bfcfbecc75f1817146b637091ca9709293c2b011e1de2425e2`.
One Wine filter passes20 format/shape/authentication guards,51 base and37
isolated synthetic original-prefix cases. Independent Python expectations,
typed projections, actual results and byte-load order agree.

The original pair executes from `0x009D04` to immediately before its live
setter. The script scan executes from `0x127388` to immediately before the
matched setter or unmatched continuation. Seven unsigned byte/halfword load
prefixes cover header/key/primary/alternate/parameter/byte07/flags; another
prefix verifies the live-u16 computed view, including indices256/65535 and
high incoming values narrowed through the original halfword input. Pair cases
cover alias arguments30/31/255 and high-bit truncation; base keys include
values above255. Four synthetic byte patterns exercise full unsigned values,
nonzero opaque tails and repeated-key highest-match behavior. A separate
synthetic key confined to row0 proves its exclusion. These isolated patches
do not derive or modify an ordinary game checkpoint.

The original prefixes observe302 distinct base bytes and268 synthetic bytes;
this is separate from complete3,072-byte reconstruction. EWRAM matches exactly
except the expected matched script-index store. IWRAM matches including the
actual pair/scan prologue pushes; VRAM/OAM/palette remain exact. Prefix-final
SP/R8..R12 and restored ROM bytes are checked. Whole-routine entry/return ABI,
epilogues, live continuations and native clock equivalence are outside this
unit. The9,959 executed instructions are coverage only.

All133 preservation guards,581 frozen hashes, three current implementation
hashes,579 accepted preimages and112 closed-source guards pass. Artifact
completion retires zero paths. Private evidence under
`target/rom-data-event-records12-model/` retains independent model/cases/source
expectations, preimages, immutable source snapshot, executable, build/Wine
results and final preservation/cleanup receipts.

This model unit leaves Schema1/e87-d86/80 managed files unchanged. Managed
publication/typed bus/native-clock/lifecycle checks now pass below as e88-d87;
actual CLI and one ordinary case now pass below. Full routine ABI/live script-event effects, indirect references,
the preceding opaque gap, next27-byte catalog extent, Linux, USA, native
Windows, new32:9 and the full ROM TODO remain open. No closed proof, ordinary
fixture/navigation or performance measurement is repeated.


## Managed event records and typed runtime reads

**ROMDATA-03-04-EVENT-RECORDS12-RUNTIME — complete for the declared EUR/Wine
managed/runtime scope, 30 October 2026.** e88-d87 adds index79,
`gameplay.event-records12`, file `event-records12.json`, format
`event-records12-v1-json`, one3,072-byte source span and no dependency. There
are81 files/80 resources, with all79 prior resource records/coverage entries
and payloads exact. Schema1 and USAe8-d7 remain unchanged.

The immutable owner covers256 physical12-byte records on pages71C..71D. Its
row225 interior alias shares the same owner, without another asset/span or a
new guest bounds check. Reads compose with the two preceding selection-weight
bytes, the opaque two-byte gap and raw bytes beyond the end. Eight disjoint
storage classes cover header, key, primary, alternate, parameter, byte07, flags
and opaque tails. Eleven nonserialized counters include bus/served bytes,
those eight classes and physical records used; four mask words retain all256
positions independently of repeated values. Original script matching, live
setters/event start, alias arithmetic and outside reads remain guest work.
No Machine/save-state/native-cache/C API ABI change or allocation cap is added.

One warning-free Windows host-test build uses583 frozen files/249 core inputs,
from581 accepted model sources plus two new leaves. Its SHA-256 is
`9225a3bc69ac7ad586592653d203099b18594995b7b4a0f6bd2b64d5f882f698`.
New concurrent menu/debug-input changes remain outside this source snapshot.
One Wine filter passes publication of81 files, preservation of all79 prior
records/payloads and interrupted new-file publication without a valid manifest.
Fourteen payload/shape/source/hash/role/dependency/format/coverage/JSON forgeries
and two incomplete-set cases are rejected, preserving the same active owner
and complete guest state. Strict bounded parsing and full source authentication
precede transactional attachment.

Twenty-two controlled original/interpreted/native prefix cases compare complete
state and clock:14 load probes cover all eight storage classes, widths/mirrors,
physical borders and the interior view; eight pair/scan/u16-view prefixes cover
direct versus aliased pairs, outside alias arguments31/255, full16 nonmatching
keys and computed views beyond index255. Operand registers are assigned only
for isolated unit probes; this is not ordinary reachability. Four native
families exclude stop boundaries. All3,072 raw bytes and two prior-owner bytes
are changed after Load/setup, then restored before state comparison.

Actual service totals296 new bytes and three prior selection bytes. All deltas
are attributed to real read8/16/32 or interp_one callbacks; two of the296 new
bytes are served through interp_one fallback, zero prior bytes use that callback.
This is not296 direct native bytes, a distinct-byte union or whole-catalog
native coverage. The51 compiled entries/30 dispatches are coverage only.

Bus checks read every3,072 bytes, all eight classes and all256 physical records,
then verify unaligned C API widths, mirrors, all256 record boundaries, shared
alias and prior/raw-gap/next-root composition. An unrelated old owner leaves
the new counters unchanged. With dataset files unavailable, failed reattach,
snapshot Load, slot Load and Undo retain the same Arc and expected complete
states. DMA3/CpuSet1,538 halfwords and CpuFastSet776 words match complete states
and clocks, including the raw bytes after the resource.

All253 guards,583 frozen hashes,581 model hashes, seven current implementation
hashes and80 prior files pass. Cleanup retires only the successful interrupted
publication copy. Accepted81-file dataset identity:
`9cc80461861935b25821d297af7a57320dd365bf30f82b07c014a67a53d87326`.
Manifest SHA-256:
`7aaae9f77aae81f95f01b98cffac156ee2f44599fbbdd3369776ddb11f033834`.
JSON SHA-256:
`2983a4918e74524edc4ae3e06744979d8c3b4d08e4c5816b7154ca138e157d6c`.
Private evidence under `target/rom-data-event-records12-runtime/` retains that
dataset, source preimages/snapshot, executable, four native objects and build/
Wine/final preservation/cleanup receipts.

Actual production CLI registration/reuse and one ordinary positive suffix/full
pair now pass below. Full routine ABI/live script-event effects, indirect
references, the preceding opaque gap, next27-byte catalog extent, Linux, USA,
native Windows, new32:9 and the full ROM TODO remain pending. No closed model/source/selection
proof, ordinary checkpoint/navigation or performance/storage measurement is
repeated.


## Actual event-record CLI registration

**ROMDATA-04-EVENT-RECORDS12-CLI — complete for actual EUR registration/startup,
30 October 2026.** One warning-free Windows production build uses the same583
accepted runtime sources without overlays. SHA-256:
`b9a60501ab6ef92011eadd81d79b2cd3720c25be7468ed392ba1ea8d243844bb`.
The canonical executable retains its original hash/mtime after restoration.
Concurrent debug-tool edits remain outside the selected snapshot.

One Wine orchestration runs three actual commands: create e88-d87, reuse it,
and start one neutral frame from a copy of the retained normal frame24755
checkpoint. All exit0. All81 generation files equal the runtime dataset, all80
logged ID/hash pairs match the manifest, and all83 managed paths preserve
hashes/mtimes during reuse/startup. Index79 has the correct ID/format, no
dependencies and one3,072-byte span. The old28,859-block native cache loads
unchanged, without rebuilding a translation.

The guest advances24755→24756 with all11 event-resource counters zero. This
is registration/attachment evidence, not ordinary positive consumption or
scene equivalence. No action/navigation/new checkpoint endpoint or closed
source/model/native/CLI proof is repeated. All194 guards,583 CLI/runtime source
hashes,81 accepted files, ROM/native cache/TinyCC/original seed and canonical
executable pass. Artifact completion retires zero paths. Private evidence under
`target/rom-data-event-records12-cli/` retains preimages, source snapshot,
executable, command logs, no-write/summary/preservation/cleanup receipts and
the e88-d87 generation-3iczRx dataset.

One ordinary positive suffix/full state-clock/image/OAM/audio comparison now
passes below. Full routine ABI/live script-event effects, indirect references,
the preceding opaque gap, next27-byte catalog extent, Linux, USA, native Windows,
new32:9 and the full ROM TODO remain pending. No performance/storage measurement is performed.


## Ordinary event-record mission-entry equivalence

**ROMDATA-04-EVENT-RECORDS12-ORDINARY — complete for one EUR mission-entry case
on Wine, 30 October 2026.** The existing normal checkpoint at guest19409 shows
the Giza Plains menu with White Flowers selected. Its guarded original state
and cached image are reused on a copy; the already-closed selected-mission
producer/event-reader witnesses establish this route. No old700-frame battle
route or source/model/native/CLI preparation proof is replayed.

A passive eleven-counter observer leaf, module declaration and optional
five-line positive-use guard are overlaid onto the accepted583-source CLI
snapshot. Core/runtime sources remain exact; inverse hub/validator edits
restore their preimages byte-for-byte. One584-file Windows build is warning-free:
`0b6581cbf4f09f3da2b10accd63e9c81d7332830865b3172c5abb139c08d8042`.
Concurrent debug-tool work stays outside this snapshot.

One capture uses normal A input for12frames starting at relative1, then neutral,
with a240-frame bound and stop31frames after first source use. It stops after
34frames,19409→19443, with the first read at relative2/guest19412; the rolling
point is relative0, so the accepted suffix is the same34frames. Discovery stops
after this one positive capture. No manual guest RAM/register/task/ID/ROM or
cartridge edit, numeric/RNG forcing or new route search occurs.

All eleven counters agree across capture, the same b9a60501 production CLI and
the same0b6581cb full-pair test executable:

- bus reads4; served source bytes6; key bytes2; primary bytes2; alternate bytes2;
- header/parameter/byte07/flags/opaque bytes0; physical records used1.

The two key reads are counted as service, not a distinct-byte union. This
proves three storage classes in one physical record, not all eight classes,
all256 records, an alias branch or a battle/mission outcome. Other source
coverage retains its targeted proofs. The fullwide284×160 PPM is authenticated
against the complete saved framebuffer; the readonly classic projection shows
the Giza world map during early mission entry.

The actual CLI executes the same34-frame suffix without preparation, rebuilding
or navigation. Its child exits0 and the identity/no-write/frame checks pass.
The local collector then raises a TypeError because it selects the previous
selection-byte resource's usage line. A new offline registration helper checks
the existing log's event-resource ID and all11 counters, then records the result.
The original helper/log are retained; no CLI command or guest frame is repeated
to repair collection. All80 ID/hash pairs and83 managed file hashes/mtimes
remain exact, with the28,859-block old native cache unchanged.

One Wine full pair passes all34 complete serialized states/guest clocks, central
and wide pixels, OAM and five audio streams, with the exact11 counters above.
Both arms use the same old native cache: this verifies data-service equivalence,
not whole interpreter/native parity. Dispatch128240/218562 and audio counts
`[74612, 74612, 8976, 8976, 74488]` are coverage only.

All126 guards,584 frozen source hashes,583 CLI hashes, three current paths,
original seed, ROM/native cache/TinyCC/canonical executable and83 managed files
remain exact. Artifact completion retires zero paths. Private evidence under
`target/rom-data-event-records12-ordinary/` retains guarded seed copies, normal
input, accepted34-frame checkpoint/suffix, endpoint images/projection receipt,
source preimages/snapshot, executable, original collector failure, offline
registration and CLI/pair/final preservation/cleanup receipts.

This closes the declared event-record source/model/managed/runtime/actual CLI
chain and one ordinary case. Wider ordinary fields/records/alias use, full
routine ABI/live script-event effects, indirect references, the preceding
opaque gap, next27-byte catalog extent, Linux, USA, native Windows, new32:9
and the full ROM TODO remain pending. No performance/storage campaign,
Android/package change, assistant commit or push occurs.


## Observed European parameter records with 27-byte stride

**ROMDATA-01-PARAMETER-RECORDS27 — observed source fragments complete,
30 October 2026; whole catalog extent remains unknown.** The authenticated
256 event records supply exactly59 distinct `parameter06` indices:0..50 and
115..122. Original getters multiply this unsigned byte by27 and add
`0x0871D360`. These selected physical records form two source runs,
`0x71D360..0x71D8C1` and `0x71DF81..0x71E059`, containing1593 bytes in total.
Their ordered concatenation has SHA256
`40d4e406d08f42caaa9c87da76a143166a185656d7e8bf987828c562bd3edf75`.
The proposed neutral resource is `gameplay.parameter-records27`.

The59 indices describe the observed fragment's ownership. Separate readers
use a raw unsigned live byte at view offset`0xA8` and compute the same address
without checking127,128 or59. Other indices must retain raw reads until their
sources are classified. The independent next root`0x71E0E0` uses stride38.
Its distance from the27-byte root is insufficient to prove128 records, so that
candidate count is rejected. In particular, the holes and trailing zeros are
neither padding nor implicitly owned records.

Byte00 is an unsigned header. Bytes01..06 are retained as individual packed
bytes, including shared nibbles: original readers compose
`(byte01 >> 5) | ((byte02 & 31) << 3)`,
`(byte03 >> 5) | ((byte04 & 15) << 3)`, and the adjacent nibble pairs04/05 and
05/06. Bits0 and1 of byte01 and masks`0x30`/`0xC0` of byte0D have separate
consumers. All other bits remain intact; no enum is inferred from current values.

Offsets07,0A and12 are unsigned little-endian16-bit values assembled from byte
loads. Bytes0C and15 are explicitly read with `LDRSB`:0C can be multiplied
by200, while15 is subsequently encoded in the low16 bits of an argument.
Byte09 is unsigned and has a separate scale-by200 path. Bytes0E/0F and10/11
are separate operands: a marker`0x8000` is ORed into the even byte's operand,
while the odd byte is passed independently. They are not declared pointers or
combined halfwords. Byte14 and bytes16..1A remain opaque and lossless.

All1593 bytes roundtrip, all256 event links resolve into the observed fragment,
and neither source run overlaps the80 accepted e88-d87 resources/50495 source
spans. Twenty-seven static windows(23 new/four cached),70 instruction/literal
pins and125 hash/mtime guards authenticate the source contract. All25 exact
root literals in the cached aligned-word census are covered; that census does
not establish the absence of indirect or unaligned aliases. Shared packed
views retain one owner. Repeated values and records retain their physical indices.
No build, Wine run, game input, checkpoint creation, old acceptance replay or
performance measurement was needed for this source-only unit.

The strict model, original-prefix Wine proof, managed publication/runtime,
actual CLI and ordinary use are pending. Full catalog extent, the unowned
indices, helper implementations, whole-routine ABI/live effects, indirect
references, Linux, USA, native Windows, new32:9 and the full ROM TODO also remain
open. The completed event12 chain remains closed.


## Sparse parameter-record model and original-prefix Wine proof

**ROMDATA-02-PARAMETER-RECORDS27 complete for the59 observed EUR records,
30 October 2026.** `gba_core::rom_data::parameter_records27` exposes a strict
`ParameterRecords27` model with ordered physical indices0..50 and115..122,
individual unsigned/packed fields, three little-endian16-bit values, two signed
bytes and exact opaque bytes. Shape validation allows edited field values;
`verify_source` separately requires the authenticated EUR ROM and source data.
Unknown/missing JSON fields, invalid integer types/ranges, wrong opaque lengths,
incorrect source root and missing/reordered/duplicated/unobserved indices fail.

`record` and `byte_at` answer only for the two observed runs. Neither fills the
unowned gap nor truncates a high physical index to a byte. `encoded_view`
separately preserves the original low8-bit address computation for every input,
including indices51,114,123,127,128,255 and wrapping high arguments. This
separation adds no guest bound. The model emits two spans totaling1593 bytes;
shared packed projections read the same underlying fields.

One warning-free Windows core build from586 frozen files(accepted584-file
ordinary snapshot plus two new leaves) produced executable SHA256
`49c72f02f144924f84e952a318e7c4121b5d1aefda608c825a8fc96295156dcd`.
One Wine filter passed25 validation guards and73 original-ROM/48 isolated
synthetic prefix cases. An independent Python oracle supplies the decoded
model, source spans, results and exact read order. Original unsigned, packed,
nibble-pair, unsigned16, signed/scaled, marker-operand and computed-view
instructions match, including signed127/-128 and negative low16 encoding.
Every RAM region checked(EWRAM/IWRAM/VRAM/OAM/palette), SP, R8..R12 and final
ROM matches its expected preimage. These prefixes stop before external helpers,
prologues/epilogues and live continuation.

The tests observe95 distinct owned bytes from the base cases and20 from
synthetic cases; the separate roundtrip checks all1593 bytes. The739 executed
instructions are coverage only. They do not establish whole-routine ABI,
native/interpreter guest-clock parity or ordinary scene equivalence. No game
checkpoint or normal input was created. Preservation verifies143 hash/mtime
guards,586 frozen source hashes,251 core inputs,584 accepted preimages,
125 source-contract guards and the inverse module edit. Artifact retention
removes no files. Parallel DBG/menu/script/input changes remain excluded.

Managed publication/runtime, actual CLI and positive ordinary use remain
pending at schema1/e88-d87. The full catalog extent, unowned indices, external
helpers, indirect references, Linux, USA, native Windows, new32:9 and the full
ROM TODO remain open. No performance or storage campaign was run.


## Managed sparse parameter records and typed runtime reads

**ROMDATA-03-04-PARAMETER-RECORDS27-RUNTIME complete for the59 observed EUR
records, 30 October 2026.** Schema1/e89-d88 adds `parameter-records27.json`,
resource `gameplay.parameter-records27`, format `parameter-records27-v1-json`
at manifest index80. The dataset contains82 files/81 resources; all80 earlier
resource records and payloads remain exact. Two source spans own1593 bytes in
total. The file is self-contained and declares no dependencies.

The immutable owner composes with prior event records on page71D and covers
the second observed run on page71E. Unclassified indices/gaps and the next
independent root retain their actual raw bytes, including mixed-width reads
across each border. Packed projections share the same physical storage.
Twelve disjoint storage classes expose15 counters: bus reads, served bytes,
header, packed bytes01..06, value07, byte09, value0A, signed0C, flags0D,
operands0E/0F, operands10/11, value12, signed15, opaque bytes and records used.
Four mask words retain physical indices, with59 observed positions. This adds
no guest index, allocation or file-count cap and changes no Machine/save/native
cache/C API ABI. Dataset parse/binding remains transactional and authenticated.

The reduced Wine validation combines two scopes. The first warning-free588-file
build(`51e19ef0..`) passes publication, all80 prior payloads, interrupted-file
publication,14 failed-attach/two full-set guards, and the first17 native
full-state/clock cases. Its test oracle then incorrectly expects two prior-owner
bytes for an aligned32-bit load that actually serves four. Typed/native/API
counts all agree on four. This failure and its initial source snapshot,
executable, objects and observations are retained.

Only the test leaf changes: the prior-owner predicate now covers all3072 event
bytes, and a remaining mode selects the16 unfinished native cases plus bus/
lifecycle tests. The second warning-free588-file build has SHA256
`278d6d23bda33d888462e1fc8c28df39a0ab0e0ca760687586e8134cb88b852e`. One remaining-only Wine filter passes,
reusing the same82 payloads and13 native objects with exact hashes/mtimes.
Publication, attach guards and the first17 native cases are not repeated.
The combined result is33 complete-state/clock cases(20 controlled loads and13
original arithmetic/load prefixes), with all callback deltas accounted.
They serve37 new bytes and five prior event bytes; these are served totals,
not distinct-byte coverage. The remaining16 cases report zero source bytes
through `interp_one`; no fallback breakdown exists for the first17 cases, so
this is not an all-direct-native claim. Remaining75 visited instructions and16
dispatches are coverage only.

The independent bus checks cover all1593 bytes, all12 classes/59 records and
59 record borders, mirrors/widths, deliberately changed raw gap/next-root bytes,
prior-owner composition, failed attachment, unavailable files and Load/slot/Undo
owner retention. DMA/CpuSet1664 halfwords and CpuFastSet832 words match complete
state and guest clock across both sparse runs and their raw gap. No ordinary
checkpoint or game input was created. Preservation verifies291 hash/mtime
guards, the accepted and diagnostic588-file snapshots,252 core inputs,
586 model preimages, seven current implementation paths and81 prior files.
The artifact helper retires only the disposable interrupted publication copy.
An inherited uppercase task label in a private collector is corrected offline;
no build or test is repeated for metadata. `accepted-selection.json` identifies
the accepted snapshot; the original `selection.json` remains diagnostic.

Dataset SHA256:`13c76015188dc8a80c10d060d650d0d9ec2ae1f06c508140958b3c65713fd61b`.
Manifest SHA256:`1b523648ad9d0fd9aa72fb7668053504356bf8b419445c1983b1bbc76e93359f`.
JSON SHA256:`fc94e9aa59110f2ae0f72e3a7351f14e8c461711f41f3a16e81c24c239549a48`.
Private evidence: `target/rom-data-parameter-records27-runtime/`.

Actual production CLI preparation/reuse/startup and positive ordinary use
remain pending. Whole catalog extent, unowned indices, full routine ABI/live
helpers/effects, indirect references, Linux, USA, native Windows, new32:9 and the
full ROM TODO remain open. No performance or storage campaign was run.


## Actual sparse parameter-record CLI registration

**ROMDATA-04-PARAMETER-RECORDS27-CLI complete for creation/reuse/startup,
30 October 2026.** One warning-free Windows production build uses the same588
accepted runtime source files with no overlays, including the corrected test
leaf that is excluded from production. Executable SHA256:
`bd99ac5be727adf1153a28888bb1097d41a504c4041132031fd0bcf6b4c663c8`.
The canonical executable is restored in a `finally` block with exact hash/mtime.
Parallel DBG/menu/script/input changes remain outside the frozen source set.

One Wine orchestration runs the real CLI three times: `rom-data prepare`
creates the e89-d88 generation, a second preparation reuses it, and `runc`
loads a retained normal frame24755 checkpoint copy with neutral input for one
frame. All three processes exit0. The82 generated payloads match the accepted
runtime dataset byte for byte; all81 logged resource ID/hash pairs match the
manifest, including index80/two source spans/1593 bytes and no dependencies.
All84 managed paths retain exact hashes/mtimes during reuse and startup, and
the unchanged native cache loads28859 translated blocks.

The startup reaches frame24756 with all15 parameter-record counters zero.
This proves registration and compatibility, not positive ordinary consumption
or scene equivalence. No game navigation, input action or new checkpoint is
created. Preservation checks197 guards,588 CLI source hashes and588 runtime
source hashes, the ROM/original seed/native cache/TinyCC/canonical executable
and all82 accepted files. Artifact retention removes no paths. No source/model/
runtime/older ordinary proof or performance campaign is repeated.
Private evidence: `target/rom-data-parameter-records27-cli/`.

A positive ordinary suffix/full state-clock/image/OAM/audio pair remains
pending, as do whole catalog extent, unowned indices, full routine ABI/live
helpers/effects, indirect references, Linux, USA, native Windows, new32:9 and
the full ROM TODO.


## Ordinary sparse parameter-record reachability remains partial

**ROMDATA-04-PARAMETER-RECORDS27-ORDINARY remains open, 30 October 2026.**
A passive observer reports all15 counters and records normal input/checkpoints
without modifying guest RAM/registers/ROM/task IDs or RNG. A five-line optional
positive-use guard in the existing scene validator requires source reads,
physical record use and the sum of all12 storage classes. The observer module
and guard remove exactly to their588-file CLI preimages. One warning-free
589-file Windows test build has SHA256
`8f0c02b7b9010247d0db4e4e69758a8e45841a122dc3c1370f0354f18344920b`;
core/runtime sources remain identical to the accepted CLI snapshot.

The first two Wine captures on authorized copies complete with all15 counters zero:
normal R12 from the existing Giza mission-info page1/3 checkpoint runs180 frames,
15050→15230; the endpoint still shows page1/3. Normal A12 at relative1/161 from
the retained visible White Flowers opening-dialogue checkpoint runs240 frames,
21889→22129; the endpoint shows the ensuing camera scene. These are closed
negative bounds, not positive fixtures or equivalence acceptance. No positive
suffix, positive CLI or full scene pair is run. Both sets of checkpoints,
images, inputs and logs remain diagnostic evidence.

Nine bounded static windows identify the header getter `D2588`, its text
formatter/task callers, constructor `12C280` and script callback `127324`.
The latter passes instruction byte1 as a raw mode. The task copies that mode
to its byte06/live formatter byteB2 before calling the getter. Seven selected
old checkpoints have formatter gateB4=0, which is only a read-only gate
observation, not an execution claim.

A new read-only join of the accepted command directory, script archive and
event records identifies opcode80/advance2/callback127324. Five direct mode2
instructions belong to programs53/65/74/93/95 and keys56/68/77/96/98; the
matching event rows are216..220 and parameter indices116..120. White Flowers
uses event58/parameter0/program163. Further guesses in that mission-info or
intro route are stopped. This direct join does not rule out indirect script
links or mode0 reads when the live override is zero.

A later guarded scan checks aligned EWRAM contexts for all five mode-2
programs in 345 distinct authenticated EUR payloads. None contains a matching
program pointer, valid instruction cursor and original task callback in the
checked representation. This is a bounded saved-value result; it does not
exclude other task layouts, later scheduling, indirect entry or ordinary
execution. Evidence: `target/validation/units/`
`e129-parameter-mode2-contexts-17fibtc2/`.

Authenticated key 98 links program 95 to English text bank 32; its stored
dialogue includes Mewt and references to the world and wishes. Event row 216
names key 98 and parameter index 116, and program 95 contains opcode 80/mode 2
at `ba587a`. The user-supplied IN-04/EUR cartridge save is reported to be
before the final battle, with movement starting it. This is a scene lead, not
proof that the save reaches that script or that the parameter is read. Source
and save guards passed without executing the game:
`target/validation/units/e129-parameter-final-script-link-rt1l_msv/`.
At its normal source entry, program 95 begins with opcode 83 and operand 98.
The authenticated command directory maps that opcode to the original backward
event-key lookup, whose only row for key 98 is row 216. Its mode-2 instruction
occurs later in source order. This connects the entry to the candidate parameter
conditionally; intervening control flow, task scheduling and the user's route
still require observation. Evidence: `e129-prefinal-self-event-um4woe5u/`.
An initial EUR boot from a protected save copy reached the language screen and
then the Square Enix splash after 1,022 frames. The execution unit passed, but
its result text incorrectly claimed that file selection had been reached; a
separate guarded visual classification corrects that claim. No game file or
final scene was selected in this window. Evidence:
`target/validation/units/e129-prefinal-file-select-pitocqyj/` and
`e129-prefinal-boot-classification-8gj5atae/`. The private boot checkpoints
remain retained for the continuation.
A further 600 neutral frames reached an animated opening sequence, rather than
the file menu; the checkpoint and guarded output remain available in
`target/validation/units/e129-prefinal-neutral-boot-hc018h_n/`.
Start followed by 120 neutral frames then reached the visible title screen;
the file menu remains ahead. Evidence: `e129-prefinal-start-boot-vwgrgaqt/`.
The next Start/neutral step reaches the title menu with Saved Game highlighted;
no game file has yet been selected (`e129-prefinal-title-start-qyb35ep8/`).
Selecting it opens the submenu with Load highlighted and Resume Battle as a
separate choice (`e129-prefinal-saved-game-62i8an2r/`).
Load shows two internal files with the same visible summary; File No. 2 is
highlighted. The screen alone does not establish which file contains the
user-reported scene (`e129-prefinal-load-menu-wrln03gg/`).
Each internal file was then loaded from an independent copy. Both endpoints
show the same world-map image; this does not prove equal internal game state
or identify the next movement. No map movement was attempted. Evidence:
`e129-prefinal-load-both-tetl2uln/`.
At these two boundaries the source-pinned world-event view has pending field
zero; the saved current event is 140/key 168 with parameter zero and override
353. Their EWRAM differs in 1,584 bytes. These saved values do not establish
task liveness or rule out a later transition to key 98, and EWRAM is not a
complete machine-state comparison. Guarded read-only evidence:
`e129-prefinal-world-values-zl8jq8cu/`.
The previously recorded USA Ambervale path ended on the map after declining a
save prompt; its retained screenshots do not show a subsequent location-entry
action. The user's EUR scene report and a walkthrough's Ambervale finale lead
justify checking that distinct action on a protected EUR copy. The recorded
Area List input reaches the visible list from File No. 2; no location has been
selected in this continuation (`e129-prefinal-area-list-7l7q0jaw/`). The
walkthrough is a lead, not evidence that this save has the required state:
[FFTA campaign walkthrough](https://jokingjoystick.com/guide/games/final-fantasy-tactics-advance/).
The recorded list-scroll input highlights Ambervale on that EUR copy; no map
travel or location entry has yet occurred (`e129-prefinal-list-bottom-d7z1mluu/`).
Selecting Ambervale and following the recorded travel inputs reaches a Save
Game prompt on the EUR copy; no save was confirmed and no location-entry
action was attempted in that unit (`e129-prefinal-amber-travel-e6f35beg/`).
The recorded No response returns the copy to the map with Ambervale visibly
selected; this matches the stopping point of the older USA observation
(`e129-prefinal-decline-save-2sd3z1gq/`).
One A press followed by 180 neutral frames at that selected node leaves the
copy on the visible world map. This bounded observation used the old private
replay helper, which does not report managed parameter reads; it does not
exclude other inputs, later transitions or a different internal file. Evidence:
`e129-prefinal-enter-amber-w0g_06jd/`.
The other internal file followed the same recorded route on a separate copy.
Its Area List, Ambervale selection, travel prompt and post-decline images each
matched the corresponding File No. 2 image before the next input was applied.
That visual agreement does not prove equal game state; entry was still pending
at this checkpoint (`e129-prefinal-file1-route-ug1_n7do/`).
From the File No. 1 checkpoint, the production E129 EUR Wine CLI observed the
same A/180-frame window: the final image remains on the map and all parameter
resource counters are zero. This is a negative for that input window, not a
proof about the other file, another route or later frames. Protected inputs
passed (`e129-prefinal-file1-managed-cnn46jxx/`); no pair was run.
The separate File No. 2 checkpoint produces the same final image and zero
parameter-resource counters for the same bounded input under the E129 CLI
(`e129-prefinal-file2-managed-ezg_8pwv/`). This does not establish whole-state
equality or exclude another route, a different input or later execution.
A separate lead concerns leaving Ambervale: the user described movement as the
trigger, and the cited walkthrough places the final sequence after departure.
From the retained File No. 2 map checkpoint, the recorded menu input opens Area
List with Bervenia Palace highlighted; no departure occurred in this step
(`e129-prefinal-departure-list-8xpzle5k/`). The game conditions for that
walkthrough route remain unverified for this save.
Selecting that list entry places the cursor on Bervenia Palace while the clan
remains at Ambervale; movement is still pending
(`e129-prefinal-departure-target-38au96zf/`).
An E129 CLI observation of A followed by 180 neutral frames shows the clan in
transit and reports zero parameter reads so far. The window ends before arrival
and therefore cannot decide the departure lead
(`e129-prefinal-departure-managed-a453zcur/`).
The same input extended to 906 frames reaches Bervenia Palace with zero
parameter-resource reads and no visible final battle. The prefix was replayed
only because the CLI does not export its endpoint state. This closes the
bounded departure observation, not the user-reported route or other game
conditions (`e129-prefinal-departure-extended-inl3r0yl/`).
The user subsequently clarified that both internal files seemed valid and the
route went right. In separate E129 CLI observations from the initially loaded
maps, six frames of Right plus 180 neutral frames leave both copies on the map
with matching final images and zero parameter reads. This short press does not
establish the effect of holding Right or confirming a destination. No earlier
RIVER save is currently available according to the user. Evidence:
`e129-prefinal-right-both-uzn93ifp/`.
Holding Right for 60 frames and waiting 180 neutral frames on File No. 2 moves
the map cursor toward the right edge without a visible battle or parameter
reads (`e129-prefinal-right-long-7spjoc_j/`). This is only one input duration;
it does not identify whether an intermediate destination needs confirmation.
A separate uninstrumented replay sampled the continuous rightward input every
six frames: the visible cursor moves horizontally toward the map edge, with no
scene transition in those 60 frames. It does not report resource reads or prove
which destination the user intended (`e129-prefinal-right-steps-imvk_t8x/`).
The user later clarified that the destination is the location to the right.
Ambervale is on that side of the map. Since the cited walkthrough describes a
pre-finale save, a separate protected File No. 2 copy accepted the earlier
Save Game prompt and reached the internal save-slot screen; no slot was
confirmed in that step (`e129-prefinal-accept-save-e5pp971x/`). The original
cartridge save remains guarded.
Selecting File No. 2 on the isolated copy opens an overwrite confirmation with
No highlighted; no overwrite was confirmed in that observation
(`e129-prefinal-save-slot-kwjql3jz/`).
After selecting Yes on that isolated copy, the slot list reappears with File
No. 2's displayed time advanced by a minute. The observation did not export
or independently verify the emulated cartridge bytes; both original save
files were guarded (`e129-prefinal-save-confirm-vqi01771/`).
Exiting the slot screen returns to the visible Ambervale map without an
immediate final scene (`e129-prefinal-save-exit-bi3ydyny/`); no managed
parameter-read observation was made in that helper run.
One A press followed by 180 neutral frames from that post-save checkpoint
also leaves the E129 CLI on the visible Ambervale map and reports zero
parameter-resource reads (`e129-prefinal-postsave-managed-l_97lwxn/`). This
does not exclude other paths and later execution. The user subsequently
confirmed that Ambervale is the intended location.

A different [walkthrough](https://gamefaqs.gamespot.com/gba/560436-final-fantasy-tactics-advance/faqs/25637)
describes saving at Ambervale and then attempting to leave. From the protected
post-save checkpoint, the recorded Area List selection and departure toward
Bervenia reach an interior sequence, dialogue, deployment and the Royal Valley
battle. The prior departure had followed a declined save and is a distinct
observation. The visible mission objective is to defeat Llednar. The user notes
that the final battle has three phases; only the first has been reached here.
Original cartridge save files were guarded; the emulated save bytes were not
independently exported.

Production E130 EUR Wine observations report zero parameter reads in the
recorded departure and 540-frame interior windows (`e130-postsave-departure-cli-
sy3u_w_7/`, `e130-postsave-scene-cli-0wn913u1/`), in selected dialogue and
deployment windows (`e130-royal-dialogue-cli-49x7kldv/`,
`e130-royal-dialogue-d-cli-lv2qc1z1/`, `e130-royal-card-cli-lehd4bi7/`,
`e130-royal-deploy-cli-uizyhsi_/`), and in a battle start, neutral wait and
separate Llednar dialogue window (`e130-royal-begin-cli-powx7tex/`,
`e130-royal-battle-wait-cli-_2b3dmip/`,
`e130-royal-battle-dialogue-cli-vmkkg4y0/`). These are selected windows, not
continuous coverage of the entire route. Replay-helper checkpoints show the
same endpoint images for the matched observations; image equality alone is
not a complete state, timing, OAM or audio comparison.

Following the user’s mission-menu lead, System → Mission opens Royal Valley
page 1/5. Four Right presses traverse pages 2–5. Production E130 EUR Wine
reports zero parameter reads and zero records used for opening the menu (372
frames) and traversing the pages (504 frames); the corresponding helper
endpoint images match (`target/validation/units/e130-royal-mission-cli-
8uyoaj0w/`, `e130-royal-mission-pages-cli-j5xi9tdq/`,
`e130-royal-mission-pages-knfopfdx/`). This bounds those inputs only; the
source link to program 95, later phases, a positive ordinary read and the
full raw/managed pair remain unproved. No cheat was used in these observations.

The English text bank linked to candidate key 98 contains dialogue about the
world returning and Remedi having disappeared. This supports a later-finale
lead but does not establish when program 95 executes, that this saved game
reaches it, or that its mode-2 instruction is taken. The user notes three
final-battle phases and authorizes a victory cheat if needed. A readonly E130
EUR Wine CLI inspection of the existing source-bound cheat catalog reports
CH-0329 (Clear Mission) as a conditional KEYINPUT read and EWRAM halfword
write; the linked source master checksum matches the actual EUR ROM. At that
inspection CH-0341 (Win After 1st Attack) was rejected because the decoder did
not yet support a conditional slide. Neither candidate had been applied in
that observation. The later bounded decoder support and actual application are
documented in [the cheat guide](cheats.md). An external [code listing](https://almarsguides.com/Retro/Walkthroughs/GBA/Games/FinalFantasyTacticsAdvance/CodeBreaker/Europe/)
describes Select+Up at Engage for Clear Mission, but this is an unverified
source instruction, not proof of this ROM's behavior or effect on the final
sequence. Evidence: `target/validation/units/e130-victory-cheat-inspect-
7069a4oq/`. A cheat-assisted setup would need explicit provenance and cannot
by itself establish an ordinary playthrough.

A follow-up sampled the first Royal Valley battle transition at ten-frame
intervals for 180 frames and then at twenty-frame intervals for another 360
frames. The inspected images show the boss objective, GET READY and the first
turn, but do not establish the exact timing or presence of an ENGAGE prompt.
From a retained ordinary checkpoint shortly before GET READY, a standalone
Windows interpreter helper ran two copies with identical input: Select+Up for
100 frames and neutral for 600. In the experimental copy only, the decoded
CH-0329 conditional was applied at each frame boundary while the input matched;
its EWRAM halfword changed from `0004` to `0b14` on the first of 100 writes.
No altered state was exported. Four sampled images (after 100, 200, 400 and
700 frames) match the control, and the last visibly remains in battle. This
is a bounded negative for that frame-boundary interpretation and window, not
proof that the original device hook or another timing fails, or that complete
machine state matches. The helper, trace and source checkpoint are retained
under private validation units; original ROM and saves were protected.
Evidence: `target/validation/units/e130-royal-engage-sample-r5jrgox9/`,
`e130-royal-engage-sample2-fw3664__/`,
`e130-cheat-get-ready-compare-ydn836j6/`. Two direct Rust compilation attempts
failed to resolve the prebuilt core; the isolated Cargo build succeeded after
a workspace-manifest correction (`e130-cheat-observer-cargo-retry-nvow9m0z/`).
The sampling launcher also had one corrected protected-path typo before unit
creation. No later phase, positive parameter use or pair has been demonstrated.

A separate 540-frame ordinary interpreter trace from the earlier battle-start
checkpoint identifies immediate-offset Thumb accesses overlapping the cheat's
halfword at `0200f424`. The original source windows load base `0200f390` and
add `94`; the halfword is treated as a bit field by the observed code. Three
executed Thumb stores changed it `0002 → 0000` at `08096652`, `0000 → 0001`
at `081293de`, and `0001 → 0004` at `081255e4`. The corresponding static
windows respectively clear bit 1, set bit 0, and clear bit 0 while setting
bit 2. Other observed readers test bit 0, bit 1 or bit 7. These source-backed
operations do not identify a victory condition, validate the cheat or prove
the complete set of readers and writers. The trace covers immediate-offset
CPU operations only, excluding register-offset/block transfers and DMA.

The trace command exited successfully and its original protected-input checks
passed, but the validation unit retained its private source copy and reports
FAIL at its cleanup policy. A separate read-only verifier rechecked all eight
protected input snapshots, the exact trace and the terminal receipt without
replaying the game; it passed (`e130-f424-trace-verify-retry-455wigtv/`).
Static disassembly and literal resolution passed separately
(`e130-f424-source-windows-ejx3rhi3/`). The initial source-trace build had a
corrected syntax error, and the first receipt-verification attempt lacked the
script import path. All failed units remain retained.

The local mGBA-derived CodeBreaker decryptor independently decodes the six
CH-0341 source lines as two equality conditions on `0200f59e`, comparing 4
and 260 respectively, followed in each case by an eight-halfword slide from
`02002fdc` at stride `0108`, writing zero. This is decryption under the
selected source seed, not validation of conditional-slide device semantics.
Four retained first-battle snapshots have condition values 0 or 3, so neither
condition is met at those saved boundaries. Their eight candidate halfwords
are 225, 162, 169, 194, 194, 191, 0 and 50; saved values do not prove live
use or unit ownership. At a separate Laetitia display checkpoint, the third
candidate and its next three halfwords are 169, 169, 166, 166; the visually
inspected UI shows HP 169/169 and MP 166/166. This is a strong correlation,
not proof that all eight cells are enemy HP or that a write yields a victory.
No CH-0341 cheat was applied. Guarded read-only evidence:
`e130-ch0341-oracle-decode-h3h17z_r/`,
`e130-ch0341-battle-snapshot-values-nth8f3ss/`, and
`e130-ch0341-visible-hp-correlation-ie6cc3x5/` under `target/validation/units/`.

A separate 1,800-frame, neutral-input EUR Wine interpreter trace from the
first battle-start checkpoint observes the candidate condition halfword change
from 0 to 3 at guest frame 14953, 3 to 4 at 15560, 4 to 5 at 15812, 5 to 6
at 15844 and 6 to 3 at 15855. Each recorded change came from a Thumb byte
store; the observation spans the initial enemy action. The value 4 is thus
observed between those stores, not merely inferred from a saved endpoint.
This trace does not apply the cheat or establish device semantics, and covers
only immediate-offset CPU accesses, not register-offset/block or DMA paths.
All protected inputs passed; evidence:
`target/validation/units/e130-f59e-enemy-turn-trace-5sk95az7/`.

Two isolated interpreter runs then start from the same protected checkpoint
with 2,400 neutral frames. The experimental run applies the independently
decoded eight-halfword zero slide at each frame boundary when the condition is
4 or 260; the control performs no writes. The first application occurs at
guest frame 15561, with the eight preceding values 225, 162, 169, 194, 194,
191, 0 and 50. It is active for 133 frames and performs 1,064 writes. After
1,400 frames the experimental image shows a dialogue that the control does
not show at that point; the 2,400-frame experimental endpoint is still at
that dialogue. This is an observable divergence, not yet a verified victory
or later phase. The host-frame implementation is an explicit interpretation,
not verification of the original device hook or conditional-slide behavior.
No altered state was exported, and original saves and ROM were protected. The
first helper build failed on a Rust borrow check; its corrected build passed.
Evidence: `target/validation/units/e130-ch0341-first-attack-compare-rbnqpyx5/`
and `e130-ch0341-observer-build-retry-4ukbop_g/`.

A distinct replay reproduces the experimental setup, with the 1,400-frame
image exactly matching the prior experimental image. Ten A presses separated
by neutral frames advance the displayed dialogue; subsequent sampled images
show **MISSION CLEARED** and then a black transition at frame 2,660. This
verifies that the first Royal Valley battle cleared under this host-frame
cheat interpretation, not that the unmodified route or original device
produces the same outcome. The later phase has not yet been observed. No
altered state was exported; inputs and writes remain in the private helper
and log. Evidence: `e130-ch0341-dialogue-continuation-98imcbve/`.

On 2026-11-06 the user separately reported that CH-0341 worked in the second
phase of the final battle and after the action “Energiga”. The user did not
provide an instrumented trace or specify the actor, target, exact trigger or
side effects; the third phase is still unverified. This report extends the
observed use beyond the above first-phase controlled test without establishing
ordinary, cheat-free progression or the original device-hook semantics.

A further reproduction matches that black-transition image and runs 1,500
neutral frames. It reaches and remains at Babus's dialogue on the Royal
Valley map; no later battle is established yet. Evidence:
`e130-ch0341-transition-continuation-3zmx9owi/`. No altered state was exported.
A further reproduction matches the prior Babus image, disables the experimental
cheat after frame 1,400, and advances six recorded A presses. The endpoint
remains in Babus's dialogue; no later battle or state export is established.
The setup still has 133 active cheat frames and 1,064 writes, all before the
dialogue (`e130-ch0341-babus-dialogue-ru_rvm7u/`).

A later private research helper reproduces that endpoint, matches its image,
and stores a cheat-derived checkpoint in an owned ZIP envelope. The envelope
contains the machine payload, source and catalog identities, decoded plan,
input schedule, frame/clock, helper source and a per-active-frame write trace;
all members are SHA-256 checked. A fresh machine loads the payload and reports
the same saved frame and clock. The raw temporary state was removed after
packaging, and the envelope is explicitly marked cheat-derived. This local
research mechanism does not change the product's save/recording guard or
implement DBG2-23 provenance, and the derived setup is not evidence of a
cheat-free route. Source ROM and original saves were protected. Evidence:
`target/validation/units/e130-ch0341-research-checkpoint-vl7_be9p/`.
A separate continuation validates every envelope member and source identity,
loads the payload in the private replay helper, and reproduces the saved
endpoint image. Six normal A presses advance Babus and Marche's dialogue;
no further cheat runs. The endpoint and input plan are stored in a new
cheat-derived envelope linked by its parent hash; transient raw states were
removed. This tests the private research mechanism, not product replay
provenance (`e130-ch0341-envelope-dialogue-h1mqf3s4/`).
A second guarded six-A continuation advances the same conversation, again
without additional cheat writes and with a parent-hash-linked private
checkpoint (`e130-ch0341-babus-dialogue-next-xwyjrubj/`).
A third six-A continuation reaches Marche’s indication to go onward, retaining
another linked private checkpoint (`e130-ch0341-babus-dialogue-third-qyeib9xo/`).
One normal A and 600 neutral frames from that checkpoint reach a darkened
interior transition; its linked cheat-derived checkpoint is retained. No
parameter counters were measured in this helper (`e130-ch0341-post-babus-
transition-ez1rwhwi/`).
The production E130 EUR Wine CLI separately observes the same 606-frame
input from its validated cheat-derived ancestor: parameter reads and records
used are zero, and the endpoint image matches the helper. This is a bounded
negative, not a complete machine-state pair or cheat-free reachability proof
(`e130-ch0341-interior-managed-cli-w86jlv7k/`).
A further 600 neutral frames from the linked transition checkpoint reach a
visible Remedi dialogue; the helper does not measure parameter reads
(`e130-ch0341-interior-neutral-1eosf4pk/`). The checkpoint remains
cheat-derived and no additional cheat was applied.
The corresponding production E130 EUR Wine CLI window reports zero parameter
reads and records, with a matching endpoint image; it is a bounded negative
from a cheat-derived ancestor (`e130-ch0341-remedi-neutral-cli-tv6s85m8/`).
Six normal A presses advance the Remedi/Marche dialogue and retain a linked
private checkpoint; the helper does not measure reads
(`e130-ch0341-remedi-dialogue-328r3omo/`).
The same 756-frame dialogue input observed by the production E130 EUR Wine
CLI reports zero parameter reads and records; the endpoint image matches the
helper. This is a bounded result from a cheat-derived ancestor, not a whole
state pair (`e130-ch0341-remedi-dialogue-cli-rv_nf881/`).
A further six normal A presses continue from that linked checkpoint without
new cheat writes. The production E130 EUR Wine CLI reports zero parameter
reads and records over 756 frames and matches the interpreter endpoint image.
This is a bounded negative from the same cheat-derived ancestry, not a full
state comparison. An initial runner failed before guest execution due to an
incorrect Windows path. A second execution used mismatched widescreen settings
and failed image comparison; its interpreter continuation was retained and
reused for the corrected 240-pixel CLI comparison. The prior execution and
both diagnostics remain retained. Evidence: `target/validation/units/`
`e130-ch0341-remedi-next-2noigxqj/`, `e130-ch0341-remedi-next-8ar_sj07/`
and `e130-ch0341-remedi-next-corrected-sf_82ei4/`. A second linked six-A
continuation likewise reports zero reads and records over 756 frames, with a
matching endpoint image and no further cheat writes
(`e130-ch0341-remedi-next2-9bktbfkt/`). A third linked six-A window also
reports zero reads and records, with matching endpoint images and no further
cheat; its endpoint shows a scene transition
(`e130-ch0341-remedi-next3-j51vbt5o/`). A subsequent 600 neutral frames
reach a new dialogue and again yield zero parameter reads and records, with
matching endpoint images and no further cheat
(`e130-ch0341-remedi-neutral-4wdu4xf_/`). Six further A inputs advance the
new dialogue to another transition; the E130 Wine CLI reports zero parameter
reads and records, with matching endpoint images and no further cheat
(`e130-ch0341-remedi-next4-lo0j5s2d/`). A further 600 neutral frames reach
dialogue, also with zero reads and records and matching endpoint images
(`e130-ch0341-remedi-neutral2-94brol1g/`). Six additional dialogue inputs
also produce no parameter reads or records, with matching endpoint images
(`e130-ch0341-remedi-next5-ui6j0xrz/`). Six further A inputs reach a battle
deployment screen; the Wine CLI again reports zero parameter reads and records
and its endpoint image matches (`e130-ch0341-remedi-next6-ux997ti6/`). A normal Start input followed by 600
neutral frames reaches the visible Begin battle confirmation, with zero
parameter reads and records and matching endpoint images
(`e130-ch0341-final-deployment-rwq263vh/`). Confirming Yes and continuing
600 neutral frames produces a positive observation: the E130 Wine CLI reports
one parameter-record header byte read and one record used. The endpoint image
matches the interpreter. This checkpoint retains its inherited cheat ancestry;
the positive observation does not by itself establish an unmodified playthrough
(`e130-ch0341-final-confirm-n_gtb4e5/`). A separate 608-frame native
raw/managed pair of the same input passes full state/clock, images, OAM,
dispatch and five audio streams, and independently observes the same single
header read and record. The prebuilt Windows test executable matches its build
receipt and was built after E130; that receipt does not preserve a complete
source snapshot. A fresh test build could not find the MinGW `dlltool` in the
current environment. A separate Wine check finds no parameter read during the
first eight frames of the confirmation. Authenticated saved endpoints both
show event ordinal 217; the ROM row associates that ordinal with parameter
index 117; endpoint values alone do not identify the read. A separate bounded
Wine interpreter watch on an isolated copy applies the same eight-frame A prefix
and observes byte `0x0871dfb7` (record 117 header, value 124) at instruction
`0x080d25fc` and guest frame 28885. The native pair independently records one
header read but does not report its address. The matched pair and interpreter
watch remain cheat-derived and do not prove an unmodified ordinary route. Evidence: `target/validation/units/`
`e130-parameter-positive-pair-qxc7cb30/`,
`e130-parameter-positive-first8-zy8no8eu/`,
`e130-parameter-positive-event-context-89kcbs4a/`,
`e130-parameter-read-watch-corrected-xzrt0lna/`, and failed build units
`e130-parameter-positive-scene-build-xxuugo6q/` and
`e130-parameter-positive-scene-build-gkvigvnj/`. Linux, USA and native Windows
remain unverified; no performance measurements were made.

A later guarded source join checks all 512 physical mission records and their
referenced event keys against these five direct mode-2 candidates. None of the
512 references has candidate key 56, 68, 77, 96 or 98. Their conditional primary
headers are 47, 51, 54, 59 and 60; none appears in the previously measured
header values of 16 retained EUR checkpoint observations. The source and saved
values are not proof of current encounter activity or unavailability. Indirect
script links, other entry paths and mode-0/override behavior remain open. The
first local helper used the validation work directory as its repository root
and stopped before reading source data; the corrected guarded read-only check
passes. Successful scratch was removed; the failed diagnostic remains. Evidence:
`target/validation/units/e128-parameter-mode2-mission-join-corrected-g_7vvb92/`
and `e128-parameter-mode2-mission-join-210xnxgf/`. No guest instructions ran.

A distinct mode-0 source/checkpoint join authenticates 36 encoded opcode-80
mode-0 instructions and examines 18 distinct retained EUR state payloads.
Nine states contain a zero override, a nonzero event parameter and event key 168,
whose archive projection points to program 158 containing a mode-0 instruction.
Their formatter gate is zero. These are saved values and a conditional source
association, not proof that program 158 is currently live, that the event is
active or that the formatter executes. A source-specific scene transition is
still needed before a positive-use attempt. The initial scan read the formatter
bytes at incorrect offsets; its gate/mode results are rejected. A corrected
scan used the authenticated `020020d0` base; a final guarded scan additionally
protected the DS-20 input and pins the mode-byte instruction. All used read-only
source/checkpoint access, not gameplay. Evidence:
`target/validation/units/e128-parameter-mode0-retained-scan-1txwwau7/`,
`e128-parameter-mode0-retained-scan-corrected-dh_8wdma/` and
`e128-parameter-mode0-retained-scan-guarded-8cnnyb8v/`.
A source-pinned read of a separately retained RIVER deployment context places
program 158's mode-0 instruction at relative offset 22 and its saved cursor at
28. This checkpoint is therefore after the instruction in linear source order;
that alone does not exclude a branch back. The earlier accepted 618-frame
Start/A capture tested a different graphics family and did not measure this
parameter resource. A prior checkpoint or proven return to the instruction is
needed before selecting a new parameter probe. Evidence:
`target/validation/units/e128-parameter-river-script-cursor-9aarc8ce/`.
The authenticated program tail further narrows the direct continuation: at
offset 28, opcode 21 stores a 30-unit wait in the context and returns `114h`;
at offset 30, opcode 23 with argument 4 calls other routines and returns
`11dh`. Each directory advance is two bytes, and the interpreter repeats its
loop only on return `110h`. The enclosing scheduler maps `11dh` to return 3.
Neither encoded tail instruction is a relative branch back to offset 22. This
is a conditional source path, not proof that the saved context is live or that
an external routine cannot later restart or replace the script. No guest
instructions ran. Evidence: `target/validation/units/`
`e129-parameter-158-tail-contract-pgg1_zpq/`,
`e129-parameter-158-tail-source-e9ohc13n/` and
`e129-parameter-158-return-source-846u23xv/`.
A guarded follow-up inspects all nine saved-value candidates: one has a matching
program 158 context, at cursor 28; the other eight have none in the scanned
EWRAM representation. A wider, separate read of 370 retained ROM-data snapshot
paths contains 279 distinct readable EUR payloads (two distinct inputs are
non-EUR or invalid). It finds 27 matching contexts, all at cursor 28, and no
matching pre-offset-22 context with zero override and nonzero event parameter.
These counts do not prove scheduling, exclude other representations or rule out
branches back. Evidence: `target/validation/units/`
`e128-parameter-mode0-context-candidates-syolhe_k/` and
`e128-parameter-prior-script-contexts-xypp8e8t/`.

A separate source-pinned scan examines the other 34 archived programs with
35 opcode-80/mode-0 instructions in the same 279 readable EUR payloads. It
finds twelve matching aligned EWRAM contexts with the original task callback;
all are program 163 after its mode-0 instruction, with event parameter zero
and a nonzero override. None satisfies the saved-value candidate conditions
of a target at or after the cursor, zero override and nonzero event parameter.
This does not prove task liveness, linear control flow, event association or
absence in other checkpoints and representations. No guest instructions ran.
Evidence: `target/validation/units/`
`e129-parameter-other-mode0-contexts-fiwafu0k/`.
Another 66 valid EUR payloads, disjoint by SHA-256 from that sample, were
checked against all 35 programs containing 36 mode-0 instructions. Twenty
matching aligned task-callback contexts were found: one program 158 context
at cursor 28 and nineteen program 163 contexts at cursors 29 or 91. All are
after their respective mode-0 instructions, so none meets the same
saved-value candidate conditions. This remains a bounded snapshot result,
with the same liveness, control-flow and representation limits. Evidence:
`e129-parameter-disjoint-mode0-contexts-sbzc98kz/`.

A second source-bound join of physical mission references to archive programs
with an encoded mode-0 instruction finds 20 mission indices with nonzero event
parameters: 15 and 104–122. None of the same 279 readable snapshot payloads
has one of these indices in its saved selected-mission field. Mission values,
archive links and instruction presence do not establish availability, execution
or the necessary zero override. The first broader join stopped at a Python
syntax error before source reads; its corrected guarded check passed. Evidence:
`target/validation/units/e128-parameter-all-mode0-mission-candidates-xvqpelh1/`
and `e128-parameter-all-mode0-mission-candidates-fixed-4skuahmi/`. No guest
instructions ran and no closed negative capture was repeated.

The 66 disjoint EUR payloads subsequently used for the script-context scan
were also joined to the same 20 source candidates. None has a matching saved
selected-mission value. Together the two joins cover 345 distinct payloads;
this is a bound on saved values, not on event entry, later selection or other
representations. Guarded evidence passed with scratch removed:
`target/validation/units/e129-parameter-disjoint-mission-join-dcqvuonz/`.

An authenticated original code window at `0803589c..080358c8` clears the
halfword at `02003c28`, reads a halfword at offset `a4` from the object reached
through `03002810`, and passes its indexed event row to `0800a12c`; that helper
forwards to the event starter. A guarded read of the same 279 distinct EUR
payloads finds 88 in-range root/view pointer pairs and one nonzero candidate
field, White Flowers event 58 with parameter 0. No field value matches key 168
with a nonzero parameter. A matching pointer or field is not proof of the
correct live task, branch execution or event availability. Evidence:
`target/validation/units/e128-parameter-pending-world-event-lc91avw3/`.

An additional exploratory scan treated 256 stride-264 RAM locations as quest
records. The original reader authenticates its access for selected indices, but
the unrestricted physical range and row ownership were not established. Its
matches are rejected as scene leads and must not be used to infer a mission or
resume navigation. The guarded diagnostic is retained at
`target/validation/units/e128-parameter-mode0-physical-quest-rows-_x9xnsnq/`.
No guest instructions or save changes occurred in either check.

Nine further normal captures reuse the same observer without rebuilding. A180
from the authenticated IN13 Sprohm checkpoint opens the town information menu
(3020→3200), B32 closes it, and five source-guided cursor steps reach the
visible Nubswood node. A360 travels there (3448→3808), ending at the visible
The Cheetahs menu. A240 enters the Cyril Pub from a retained town-menu copy
(3315→3555), and A120 advances its entry (3555→3675). All15 source counters
remain zero in all eleven captures. No mission ID is inferred from the visible
label, no further encounter is selected and no RNG resampling is attempted.

Six authenticated existing EUR bank snapshots expose nonzero event/live-view
parameter candidates but no formatter gate. These read-only values are not
reachability proof. Cached original node geometry corrects the initial movement
estimates; the source hitbox is inclusive and the actual endpoint label is
checked before travel. An additional80-byte initializer window authenticates
40 original halfwords without proving which displayed mission is active.
The initial broad RAM entity projection is unproved outside its source-supported
entries and is not used as a clan census or an event selector.

The Pub endpoint provides no readable choices. One additional neutral Wine
frame uses the existing production CLI with host dialogue layout disabled only
for render inspection; exit0, no resulting state is saved or adopted. Read-only
classic/wide projection authenticates the complete saved framebuffer, and a
source-ordered projection of the saved76800-pixel native UI layer shows only
the Gil counter. Neither diagnostic establishes a menu choice, positive use or
equivalence. Blind Pub/world navigation is stopped.

Preservation checks233 hash/mtime guards,589 observer source hashes,588 CLI
source hashes and the three current observer/module/validator paths, including
84 managed paths and the original ROM/seeds/native cache/canonical executable.
Initial two-capture receipts remain retained alongside the updated eleven-capture
summary. The partial unit retains all diagnostics; no completion cleanup is
requested. Private evidence: `target/rom-data-parameter-records27-ordinary/`.

Resume this ordinary criterion only with a concrete normal scene and a source-
specific trigger, reusing this observer and the existing bd99ac5b CLI/e89
dataset. The eleven captures and render diagnostics are not rerun to reconstruct
context. Independent source contracts may progress while this criterion is open.
Source-positive ordinary use and full state/clock/image/OAM/audio equivalence
remain required. Linux, USA, native Windows, new32:9, whole catalog extent and
the full ROM TODO remain pending. No performance campaign or forced fixture
was used.


## Observed European world records with 38-byte stride

**ROMDATA-01-WORLD-RECORDS38 — declared observed source catalog complete,
30 October 2026.** All512 authenticated mission records supply exactly31
six-bit indices0..30 through `(packed02[0] >> 6) | ((packed02[1] & 15) << 2)`.
Their source root is`0x71E0E0`, stride38, with1178 bytes ending at`0x71E57A`.
The complete byte roundtrip has SHA256
`cd2b33e95a5b46a53703f8a32f89a6f1c0eea4d1b562dfd86ee7c4836084d483`.
The proposed neutral resource is`gameplay.world-records38`.

The initializer`D347C` takes the argument's low8 bits, multiplies by38 and
adds the root. A separate selector at`D4C4C` retains its full32-bit R2 argument
and computes the wrapping address without truncation. Neither introduces a31
cap. The accepted source catalog and the original encoded address domain stay
distinct; unclassified outside reads remain raw. The two inspected flag-range
callers map flags1415..1438 to physical indices7..30. Their full routine ABI and
ordinary execution are not established by this static join.

An interior literal`0x71E106` points at physical row1 of this same owner.
The bounded updater`D3508` iterates ordinals6..29, selecting physical rows7..30;
it does not introduce a second overlapping resource. A distinct following root
at`0x71E57C` indexes32-bit pointers. The intervening two zero bytes remain
unowned; neither their value nor the distance between roots proves padding or
an additional record. The512 mission links and bounded updater provide the
extent evidence, not distance alone.

Byte01 is unsigned. Its initializer uses an external helper with`byte01 >> 1`,
adds the original byte, keeps the low8 result and replaces zero with1. This
records the observed projection without replacing RNG or helper behavior.
Bytes02/03 compose a little-endian16-bit operand, while byte02 also has an
independent unsigned consumer. Bytes04/05 retain their complete16-bit value;
the observed copy writes only its low10 bits. Bytes07..25 form31 unsigned
thresholds, indexed by a live count explicitly clamped to0..30; the original
branch compares the signed external result against`100 - threshold`. No100
cap is imposed on stored thresholds. Bytes00 and06 remain opaque, with all
zeros, FF values and unused bits preserved and no enum or pointer invented.

Static verification authenticates12 windows (ten new, two cached),58 explicit
instruction/literal pins and107 hash/mtime guards. All1178 bytes roundtrip,
all512 links resolve and the span overlaps none of the81 accepted e89-d88
owners/50497 source spans. All two exact-root literals and the interior literal
in the cached aligned census are covered; indirect/unaligned references are
not exhaustively excluded. The existing82-file managed dataset remains exact.
No build, Wine run, gameplay input, checkpoint creation, earlier acceptance
replay or performance/space measurement occurs in this source unit.
Private evidence:`target/rom-data-world-records38/`.

A strict model/original-prefix Wine proof, managed publication/runtime, actual
CLI and ordinary use remain pending. Opaque semantics, outside/indirect readers,
external helpers/RNG, full routine ABI/live effects, Linux, USA, native Windows,
new32:9 and the full ROM TODO remain open. Sparse27 ordinary reachability stays
partial independently; its negative navigation bounds are not reopened.


## World-record model and original-prefix Wine proof

**ROMDATA-02-WORLD-RECORDS38 complete for the declared EUR catalog,
30 October 2026.** The strict lossless model retains31 ordered records, one
1178-byte source span and all opaque bits. Unknown/missing JSON fields, numeric
width violations, malformed threshold arrays and reordered/missing/extra rows
are rejected. Shape validation permits changed field values, including raw255
thresholds; exact source verification independently requires the authenticated
16MiB EUR ROM,12 reader windows and the full source digest.

Physical`record`/`byte_at` ownership ends at`0x71E57A`, leaving the two-byte gap
and next root raw. Separate encoded views reproduce the initializer's low8
argument, the selector's full32-bit wrapping arithmetic and the updater's
interior-row1 address. None caps the guest address to31 records. Model methods
retain byte02 both separately and within the LE16 operand, all16 bits of
value04 with its low10 copy projection, the byte01 divisor and post-helper
wrap/zero-to-one arithmetic, and the original live-count clamp/signed threshold
comparison. External RNG and helper execution remain guest behavior.

One warning-free590-file Windows core-test build has SHA256
`ed4d65c8df45523e5d5c66362427a2222e7664c50d8797ffdc775a1f6ba42029`.
Its single reduced Wine filter passes19 parser/source guards,41 base and19
isolated synthetic original prefixes. These execute actual unsigned loads,
LE16 composition, low10 destination writes, count clamp and signed branches,
post-helper wrapping/zero handling and all three address views. Synthetic cases
cover zero/one/128/255 byte01, helper result wrap, high16-bit storage, raw255
thresholds with negative/equal comparison edges, count31/255 and u32 address
overflow. No ordinary checkpoint, task ID, RNG or game input is forced.

All1178 source bytes roundtrip. Actual original reads cover23 distinct base
bytes and six distinct synthetic bytes; these are separate coverage sets,
not a claim that every source byte executes. The353 instructions are coverage
only. Results and load order, complete EWRAM/IWRAM/VRAM/OAM/palette, expected
isolated destination writes, SP/R8..R12 and final ROM are exact. Register
checks account for the selected prefix's intentional R9 assignment. This is
not a full routine ABI, cycle/native, helper/RNG or ordinary scene proof.

Preservation checks26 unit hash/mtime guards,107 closed-source guards,590
frozen build sources/254 core inputs,588 accepted CLI preimages and three
current implementation paths. Removing the new module declaration restores
the exact prior core hub; unrelated frontend edits are excluded. Artifact
retention removes no paths. Private evidence:
`target/rom-data-world-records38-model/`.

Schema1/e89-d88 and the accepted82-file managed dataset remain unchanged.
Managed publication/typed runtime, native full state-clock/lifecycle/DMA, actual
CLI and ordinary use are separate pending criteria. Opaque/outside/indirect
semantics, full helpers/RNG/live effects, Linux, USA, native Windows, new32:9 and
the full ROM TODO remain open. No completed proof, navigation or performance
campaign was repeated.


## Managed world records and typed runtime reads

**ROMDATA-03-04-WORLD-RECORDS38 complete for EUR/Wine,30 October 2026.**
Revision e90-d89/schema1 adds`gameplay.world-records38` at index81 in
`world-records38.json` (`world-records38-v1-json`, no dependencies). The managed
dataset has83 files/82 resources; all81 prior resource records, coverage entries
and payloads remain exact. Its single1178-byte source span is the declared
31-record catalog, not a new bound on original guest addresses.

An immutable typed owner on page71E composes the existing sparse27 owner,
the unowned preceding gap, its own records, the following two-byte gap and the
independent next root. Storage counters partition byte01, bytes02/03, bytes04/05,
31 threshold bytes and opaque00/06. Eight counters and one physical-record mask
observe served bytes/31 slots without reinterpreting unknown fields. Original
live arithmetic, RNG/helper calls and outside reads remain guest behavior.
No Machine/save-state/native-cache/C API ABI or allocation cap is introduced.

One warning-free592-file Windows host-test build has SHA256`271dcebaea48bd973d492534e9623b4f9a2efc8f02b1d64335c3ab560766a995`.
The compiler child completed successfully; the wrapper's final guard caught a
private runner start-label edit made while that wrapper held its old selection.
Offline registration rechecked the frozen/current sources and inputs, then
adopted the same executable. No compilation or accepted test was repeated.

One reduced Wine filter passes83-file publication, prior81 equality, interrupted
new-file publication,14 forged/missing attachment cases and two complete-set
guards. Failed attachment retains the owner and complete machine state.
Twenty-seven complete-state/clock comparisons use17 controlled original loads
and ten original prefixes in ten stop-safe native families. All actual read8/
16/32 and real interpreter-fallback callbacks are accounted. Native callbacks
serve23 new bytes and5 prior parameter bytes, including fallback
counts[0, 0]; these are served counts, not distinct-byte unions or a claim
that every callback is a direct native load. Visited instructions and dispatch
counts are coverage only. All1178 new raw source bytes and five prior bytes are
poisoned only after isolated Load/setup, then restored before state comparison.

Bus checks cover all1178 bytes/five classes/31 records, all31 record ends,
mirrors/widths and prior/raw-gap/next-root composition. Load/slot Undo retains
the owner while files are unavailable. DMA, CpuSet704 halfwords and
CpuFastSet352 words match complete state/clock across both owners and raw gaps.
These are isolated probes; no ordinary checkpoint, task ID or RNG is forced.

Preservation checks269 guards,592 frozen files/255 core inputs,
590 model-source hashes, seven current implementation paths and82 prior files.
The current sparse27 observer module is preserved; only the frozen host overlay
excludes it and retains the accepted validator preimage. Parallel DBG/menu work
is preserved and excluded. Artifact retention retires only the disposable
interrupted copy, retaining the accepted dataset/logs/source preimages/objects.
Private evidence:`target/rom-data-world-records38-runtime/`.

Actual production CLI creation/reuse/startup and positive ordinary scene
equivalence remain separate pending criteria. Full routine ABI/helpers/RNG/live
effects, opaque/outside/indirect semantics, Linux, USA, native Windows, new32:9
and the full ROM TODO remain open. Sparse27 ordinary use stays partial. No old
source/model/native/ordinary proof, route or performance campaign is repeated.


## Actual world-record CLI registration

**ROMDATA-04-WORLD-RECORDS38-CLI — registration/startup complete,
30 October 2026.** One warning-free592-file production build has SHA256
`6d95f7050cbddf6e8143961f81f66928224e44e8c6c0529f9af4538d76374f7c`. It uses the exact accepted runtime snapshot without overlays; the
canonical executable's original hash and mtime are restored in a finally block.

One Wine orchestration runs three actual CLI commands: prepare creates an
e90-d89 generation, prepare reuses it, and runc resumes an authorized copied
checkpoint at24755 with one neutral frame, ending24756. All children exit0.
All83 generation files equal the accepted runtime dataset; all82 logged
resource ID/hash pairs match the manifest, and all85 managed paths preserve
hash/mtime during reuse and startup. Index81 binds`gameplay.world-records38`,
the expected format/no dependencies and one1178-byte source span. The old
native cache loads28859 blocks without modification.

All eight new counters are zero in this startup. This proves registration and
compatibility, not positive ordinary consumption or scene equivalence. No game
navigation, input action, new recording or saved endpoint is created.
Preservation checks201 guards,592 CLI and592 runtime source hashes, the
ROM/original seed/native cache/TinyCC/canonical executable and83 accepted files.
Artifact retention removes no paths. No closed source/model/runtime/older CLI
or ordinary proof or performance campaign is repeated.
Private evidence:`target/rom-data-world-records38-cli/`.

Positive ordinary use with a selected suffix/CLI/full scene pair remains open,
as do full routine ABI/helpers/RNG/live effects, opaque/outside/indirect
semantics, Linux, USA, native Windows, new32:9 and the full ROM TODO. Sparse27
ordinary reachability remains partial independently.


## Ordinary world-record counter-expiration equivalence

**ROMDATA-04-WORLD-RECORDS38-ORDINARY complete for one EUR scene,
30 October 2026.** A passive eight-counter observer and optional five-line
positive-use guard use one warning-free593-source Windows host-test build,
SHA256`ee93928887dcac3a02a7682678c4e0753c7d4492519a2bdce93a04cedb51103e`.
Core/runtime match the592-file production CLI exactly. Removing the new module
and guard restores their preimages; the existing sparse27 observer/guard remain
in the current tree and are excluded only from this frozen build overlay.

The first normal A12 travel from the retained Nubswood-selection copy runs
360 frames,3448→3808, with all eight counters zero. This bound is closed,
not a positive fixture. Read-only source/snapshot checks explain the relevant
branch: `CCF00` reads a live byte at`EWRAM2030 + low16(counter index)`.
The only enabled row in this context has its counter fall32→30, remaining
outside the source-read branch. The seven source-supported path slots0..6
become FF at the endpoint. These RAM observations support input selection;
they are not direct PC execution proof or a broad entity/clan census.

Four selected existing EUR world-bank snapshots are authenticated. IN08 has
an enabled physical13 live row with counter1, making its threshold branch a
candidate after two original daily updates. A copied IN08 world checkpoint
starts at3020 with Aisenfield selected. One normal Down48/96-frame cursor
capture ends3116 at the actual placed node18, beyond intended Cyril; the
source graph has at least three edges from player node25 to that destination.
The movement estimate is corrected from the observed coordinates, and the
actual destination is used without replaying navigation. No town/mission
identity is inferred from the omitted label in the world PPM.

One subsequent normal A12 capture stops after189 frames,3116→3305. The first
new source read occurs at relative157/guest3274; the rolling checkpoint yields
a45-frame suffix3260→3305. Discovery stops immediately after the required31
following frames. No additional travel, RNG resampling, manual RAM/register/
ROM/task/ID editing or old route reconstruction occurs. The new trigger is
live-counter expiration, not a claim that any world travel reads this catalog.
Bounded static inspection reuses three cached windows and authenticates the
new entry/gate/counter windows; the gate window overlaps an already cached
caller and is diagnostic inspection, not a replay of its old acceptance.

The SAME6d95f705 production CLI runs that suffix once on the accepted e90-d89
generation. All82 logged resource ID/hash pairs match;85 managed paths and the
old28859-block native cache retain hash/mtime. The SAME593-source test binary
runs one raw-ROM/managed pair for all45 frames. Every complete serialized
state/clock, classic/central-wide pixels, OAM and all five audio streams match.
Capture, actual CLI and pair report exactly two bus reads/two served bytes:
one threshold byte and one byte01, one physical record, other three classes
zero. These are served counts; the counters do not identify the record's
index or prove all five classes/31 records execute in ordinary gameplay.

The authenticated framebuffer projection matches the complete284×160 wide PPM
with bit-replicated RGB555 conversion. Its classic image shows ordinary world
travel/Madmoon Day4, without proving arrival, a mission choice or outcome.
Dispatch261766 native/702117 fallback and audio sample counts
[98754,98754,11880,11880,98670] are coverage only. Both pair arms use the same
old native cache; this is not global interpreter-versus-native parity.

Preservation checks165 guards,593 observer/592 CLI source hashes, three current
implementation paths/inverse hubs and all85 managed paths, original seeds,
inputs, ROM/cache/TinyCC/canonical executable. Successful-unit retention removes
no paths; diagnostics for the earlier negative bound remain retained.
Private evidence:`target/rom-data-world-records38-ordinary/`.
Other ordinary records/classes, full routine ABI/helpers/RNG/live effects,
opaque/outside/indirect semantics, Linux, USA, native Windows, new32:9 and the
full ROM TODO remain open. Sparse27 ordinary reachability stays partial.
No performance or space campaign is run.

## European conditional four-byte lookup projection

The independently rooted table at `6e6dbc` is read with four-byte indexing;
the earlier hypothesis that it belonged to the 14-byte records remains
rejected. Original readers reconstruct two little-endian 16-bit fields from
each row. Eleven aligned root literals were found; other indirect references
and the semantic names of the fields remain unproved.

**Field names** (2026-12-10). The table is the command table, indexed by the unit's
command bytes `+0x35`/`+0x36` and by job `+0x10`. Halfword `+0x00` is the command's name
id in text selector 0: 1 Item, 9 White Magic, 10 Black Magic, 30 Morph (job 26's
command), 71 Advanced Law, 72 Judgement and 73 Blank Card, the last three matching
the names shown in battle menus. Halfword `+0x02` equals `+0x00` + 405 in all 73
non-empty rows (row 0 is 0, 0); in selector 0 those ids are other text ("Dummy" for
581–583), so `+0x02` likely indexes another catalog, probably the help text.

The metadata52 search at `0cce28` enumerates rows 0–115. For suitable original
search inputs, property 12 supplies each nonzero index 1–73 to a list consumed
by the reader at `080300`. The authenticated metadata has four `ff` routing
rows: a same-row redirect can fail to return and must not become a successful
fallback. A separate conditional original path can clear the selected object's
byte `36`; its reader accesses row 0 without a zero guard. This is source
reasoning under the stated conditions, not an observed ordinary refresh.

These witnesses support a bounded 74-row, 296-byte source projection at
`6e6dbc..6e6ee4`, SHA256
`76c83105709e84c7852de2d88b19c7b50b7862b443b57a478de4854ebb3a0ea1`,
without overlap against the accepted e95 manifest. They do not establish a
global index bound: other original readers take live values, and reads at 74
or above retain their original raw behavior. Exact EUR ROM, source windows,
metadata and manifest checks are retained in `target/rom-data-6e6dbc-lookup/`.
The source milestone itself added no runtime owner. The later model and managed
publication are documented below. Ordinary use and Linux/USA checks remain
open. No gameplay or performance measurement was performed.

## Typed conditional four-byte lookup model

The EUR source projection has a strict model of 74 rows with two independent
`u16` fields. It reconstructs all 296 original bytes and authenticates both the
exact ROM and the source digest. The encoded-address helper retains original
32-bit wrapping arithmetic; looking up an index outside the declared projection
returns no modeled row and does not add a guest-side check.

One isolated Windows build and focused Wine test passed source and JSON checks,
malformed/coherent-edit rejection, and original field and byte-reader prefixes
for indices 0, 1, 73, 74, 255 and `u32::MAX`. The original metadata52 getter
also returned 73 for row 77/property 12. Protected inputs and frozen sources
remained unchanged; evidence is in `target/rom-data-6e6dbc-model/`.

This model milestone was followed by managed publication below; it is not an
ordinary gameplay proof. Linux, USA and native Windows remain open.


## Managed conditional four-byte lookup

The complete managed lookup filter later passed under EUR Wine with the
e127-d126 generation. It checked 296 owned bytes and boundaries, three native
prefixes for six indices, full state/clock equality and transactional tamper
rejection. The corrected report derives 100 current and 85 previous resource
counts from their manifests. The retired e95 predecessor was staged only in
test scratch from current payloads whose records and hashes match the retained
e95 manifest; protected inputs remained unchanged and successful scratch was
removed. Evidence: `target/validation/units/rvr09-conditional-e127-8sr2f8c_/`.
This does not add a new ordinary scene or native Windows, Linux or USA claim.

The EUR e96-d95 dataset adds `gameplay.conditional-four-byte-lookup`, with
74 authenticated two-field records and one 296-byte source binding. Strict
activation checks the decoded model against the exact original source, even
when an edited file and its manifest hash agree. Runtime reads reconstruct
source bytes from the typed fields, composing at span boundaries with earlier
owners and the original ROM. The original selectors and arithmetic still run;
indices beyond this conditional projection are not capped. The resource
reports read and per-field byte counters.

One isolated Windows build and focused Wine test passed: all 85 previous
resource records and files remained identical; poisoned source bytes, mirrors
and mixed-width span edges read correctly; coherent tampering was rejected
without replacing the existing owner or state. Three translated original
prefixes were compared with the raw interpreter at indices 0, 1, 73, 74, 255
and `u32::MAX`: complete state and clock matched, with 15 in-projection native
bytes served and none for the outside cases. Protected inputs and frozen sources
were unchanged. Evidence is in `target/rom-data-6e6dbc-runtime-retry/`; the
initial failed build and budget-test correction are retained separately in
`target/rom-data-6e6dbc-runtime/`. This is not ordinary gameplay or full caller
ABI coverage. Production CLI, ordinary use, Linux, USA and native Windows
remain to verify. No performance measurements were made.


## Conditional lookup production CLI

An isolated production Windows binary under Wine created and reused the EUR
e96-d95 generation, then advanced one frame from an existing neutral input and
state. All 87 generation files matched the accepted managed test dataset, all
86 runtime resource IDs and hashes matched the manifest, and 89 managed files
remained unchanged during reuse and startup. The ROM, input, state, native cache,
canonical executable and frozen build sources were protected and unchanged.
Evidence is in `target/rom-data-6e6dbc-cli/`. This establishes registration and
startup, not ordinary use of the lookup or full gameplay equivalence. Linux,
USA and native Windows remain to verify; no performance test was performed.


## Conditional lookup ordinary-route candidate

The existing normal-input EUR Ability navigation is a source-supported
candidate, not an observed lookup read. The retained frame-4519 state and input
reach an Ability screen whose saved screenshot shows Item as the first category.
Original code copies the four-byte map `01 02 03 05`, uses the selected category
in state 0 and calls the list builder with the mapped value; its value-1 branch
consumes indices through the lookup at `08080306` and `08080316`. Entry into
that state, a nonempty list and actual reads remain to be observed. The existing
input's A press at frame 500 and release at 512 justify one bounded 540-frame
observation. Source check/disassembly are retained under
`target/rom-data-6e6dbc-ordinary-route/`, with state/input provenance under
`target/rom-data-linked-metadata28-cli/`. The old metadata28 negative concerns
a different resource; neither it nor the zero-read one-frame CLI startup proves
that this lookup is unused. No gameplay replay or performance measurement was
performed for this source selection.


## Ordinary conditional lookup use in Ability navigation

One Wine run of the existing normal-input Ability route, frame 4519 through
5059, reported 55 typed bus reads and 55 source bytes: 27 from the first field
and 28 from the second. This is positive aggregate use of the EUR projection;
it does not identify each instruction or establish all gameplay paths. The run
used the e96 production runtime and existing native cache; 199 guarded files and
691 frozen source hashes were unchanged. Evidence is in
`target/rom-data-6e6dbc-ordinary/`. The full same-input raw/typed scene pair,
Linux, USA and native Windows remain to verify; no performance was measured.


## Ordinary Ability scene differential

The same existing 540-frame Ability route passed a Wine differential between
raw ROM and the e96 managed runtime. At every frame the complete state and
clock, central and wide video, OAM, dispatch counts and five audio outputs
matched. An opt-in assertion inside this same comparison recorded 55 typed
lookup reads: 27 first-field bytes and 28 second-field bytes. The 108 guarded
files and 691 frozen source hashes stayed unchanged. Both arms shared the
existing native cache; this does not cover every scene or establish general
interpreter/native equivalence. Evidence is in
`target/rom-data-6e6dbc-ordinary-pair/`. Linux, USA and native Windows remain
unverified; no performance measurements were taken.


## European conditional packed four-byte projection

Three original readers use root `086e6ee4` and four-byte indexing, with the
index taken from `u16(descriptor+4)`. The original `080d0ed4` getter selects
an eight-byte descriptor from the pointer table at `086df4d4` using two live
`u8` inputs. Reader `08134168` checks `descriptor[6] == 5`, then reads the low
five bits of row byte 1. Another reader combines the upper three bits of byte 1
with the low two bits of byte 2; a third reads byte 3. Unused bits and byte 0
remain structural until their meanings are established.

The UI category-3 path maps to type 5, builds a list filtered by descriptor
type and can assign the selected descriptor to the unit. Availability, unit
count/progress/equipment and a valid confirmation gate the actual selections.
Within 23 consecutive source pointer intervals, 42 type-5 descriptors provide
static witnesses covering indices 1–33. This supports the conditional 33-row
projection `6e6ee8..6e6f6c` (132 bytes, SHA-256
`5f8c27c41576800b3eded5d5c7e57c7ceb10f5a1ca9e31d8c07fb72c19cfcae9`),
which has no e96 owner overlap. It does not prove every witness ordinarily
reachable or establish a global bound; the final pointer interval is unbounded.
There is no source witness for row 0 in the examined intervals. Other descriptor
types can supply indices above 33: one static type-1 index 251 points into the
existing metadata14 owner. The two readers lacking a type guard preserve their
original address arithmetic and any prior owner. No new fallback is implied.

Exact EUR ROM, scoped source census, per-index witnesses and original reader,
producer and assignment disassemblies are retained under
`target/rom-data-6e6ee4-root/`. This is a source classification only, with no
new runtime owner or ordinary-use proof. Linux, USA and native Windows remain
to verify; no performance measurement was made.


## Typed conditional packed lookup model

The source-authenticated EUR model preserves 33 rows at indices 1–33 as byte 0,
byte 1 split into low five and high three bits, byte 2 split into low two and
high six bits, and byte 3. It reconstructs all 132 original bytes and rejects
wrong source, shape, bit ranges and coherent edits. Address calculations retain
original 32-bit wrapping; row 0 and indices outside the projection do not gain
a guest-side check.

One isolated Windows build and focused Wine test passed the model roundtrip and
original descriptor getter, packed reader and type guard on authenticated
descriptors for indices 0, 1, 33 and 251. Index 251 remains outside the model
and reaches bytes also owned by metadata14. Evidence is under
`target/rom-data-6e6ee4-model/`. The model is not yet a managed/runtime resource
or ordinary-use proof; Linux, USA and native Windows remain open. No performance
measurement was made.


## Managed conditional packed lookup

The full managed packed-lookup filter later passed under EUR Wine with e127-d126.
It checks 132 source bytes and boundaries, composition with the metadata14
alias, two native prefixes, full state/clock equality and transactional tamper
rejection. The corrected report derives 100 current and 86 prior resources
from their manifests. The e96 predecessor was staged in scratch from current
payloads authenticated by its retained manifest; guarded inputs remained
unchanged and scratch was removed. Evidence:
`target/validation/units/rvr10-packed-e127-74y398c2/`. This is not a new
ordinary scene or native Windows, Linux or USA validation.

The EUR e97-d96 dataset adds `gameplay.conditional-packed-lookup`, with 33
authenticated four-byte records at indices 1–33. Strict activation compares
the parsed data against the exact original source even if a modified file and
manifest hash agree. The runtime reconstructs the declared bytes from their
typed fields and composes them with preceding owners and the raw ROM. Guest
selectors and arithmetic are unchanged; row 0 and indices beyond 33 are not
capped. Per-byte-field counters expose actual use.

One isolated Windows build and focused Wine test passed: all 86 previous
resource records and files stayed identical, all 132 source bytes and mixed
width/mirror boundaries were correct, and coherent tampering was rejected
without replacing the existing owner or state. Two translated original reader
prefixes over descriptor indices 0, 1, 33 and 251 matched the raw interpreter's
complete state and clock. With the source bytes poisoned, index 251 was served
by the existing metadata14 owner; the adjacent owner also supplied the mixed
boundary. Evidence is under `target/rom-data-6e6ee4-runtime/`; protected inputs
and frozen sources were unchanged. Production CLI, ordinary scene, Linux, USA
and native Windows remain to verify. No performance measurements were made.

## Special encounter descriptor aliases the packed lookup

The original encounter importer computes the descriptor-1 row at
`6e6f5e..6e6f6c`. Although that row is outside the separate metadata14
resource, its 14 physical bytes lie within the later
`gameplay.conditional-packed-lookup` projection `6e6ee8..6e6f6c`; adding a
second owner would duplicate the source. The authenticated EUR encounter
catalog contains 2,601 templates with descriptor byte 1. This count establishes
source references, not how many are reached in ordinary play.

Wine `e158-special-descriptor-alias-fix-wine-56wpztn8` executes the original
`080cd42e..080cd43e` importer prefix with the first authenticated descriptor-1
template. In both interpreter and translated execution, the selected template
byte and row-1 byte are served by their respective typed owners while their
ROM copies are poisoned; the trace records one typed row read and no raw reads
in the selected spans. Full machine states and clocks match the raw-ROM
interpreter. The packed owner records the row byte and metadata14 records none.
The first attempt `c8t9zyf0` failed because the test did not activate a trace
frame; its server drained and the corrected test passed. This controlled prefix
alone does not prove ordinary invocation, full importer behavior or all alias
consumers.

Wine `e158-special-alias-ordinary-wine-gpir8qjh` then follows the retained
normal-input Giza-to-White-Flowers battle-entry route against E158. At relative
frame 186, the original `080cd43c` reader accesses the descriptor-1 row: the
trace records one typed read, no raw reads of that row, and the packed owner
serves one byte while the ROM source is poisoned. The first reader frame matches
the original complete state and clock, framebuffer, wide framebuffer, OAM and
mixed audio. A later E170-d169 Wine run
`alias-battle-translated-wine-3s1xbvpx` compares 240 frames of the same recorded
route with the 14 row bytes altered in the managed machine. At every frame,
full state and guest clock, central/wide framebuffer, OAM and five nonempty
audio streams match. Five typed row requests and no raw, unclassified or
dropped requests are observed. Generated dispatch executes but can fall back
to interpretation, so the row reads are not attributed to translated code.
Full importer, other scenes/consumers, Linux, USA and native Windows remain
open. Protected inputs passed and Wine drained. No performance measurement
was made.

Wine `alias-full-importer-wine-_hfk7lti` additionally observes the ordinary
`080ccf9c` converter from its real entry through its return to the caller.
For this invocation, the original `080cd43c` instruction performs one typed
descriptor-1 row read with the row's ROM bytes altered; no row reads are raw
or unclassified. The raw and managed interpreter executions match after
25,222 instructions in full serialized state, clock, framebuffer, wide
framebuffer, OAM and mixed audio. The call stays within one input frame.
The trace does not establish that batch wrapper `080ce18c` was the caller,
nor does it prove other calls, consumers or translated attribution. Protected
inputs passed, scratch was removed and Wine drained. Initial Wine unit
`l4i2lrcu` sought the batch wrapper and did not find a matching call; it is
retained as a failure, not evidence against the converter.

Wine `alias-native-attribution-wine-049hqes5` repeats the recorded 240-frame
translated pair with row tracing enabled only inside generated dispatches.
All five typed row requests occur during such dispatches and have no recorded
interpreter instruction scope. Full state, clock, central/wide video, OAM and
five nonempty audio streams match on every frame with the managed row altered.
The trace does not identify the guest PC for those unscoped accesses or exclude
every nested non-interpreter helper, so it is not per-instruction attribution.
The shared unfiltered test also passes (`t8kj9i3n`). Both units protect inputs,
remove successful scratch and drain Wine; other routes and native Windows remain
open.

Wine `alias-direct-native-wine-1gs1xgeu` strengthens that observation with
test-only wrappers around the memory API passed to generated blocks. All five
observed row requests call that API directly, serve five packed-owner bytes,
and occur outside an `interp_one` call; the 240-frame state, clock, video, OAM
and nonempty audio comparison still passes. The original comparison without
the wrappers also passes (`0zpte7lm`). Both units protect inputs, remove
successful scratch and drain Wine. This attributes the five API requests on
this route, not their exact guest instruction PCs or all other consumers.

Wine `alias-batch-importer-wine-g2cugem4` calls the complete `080ce18c`
batch wrapper in a controlled state derived from the retained ordinary route.
It uses authenticated encounter header 3, whose two unit templates both use
descriptor 1, and compares raw and managed execution with the row ROM bytes
altered. Limits 0, 1, 2 and 3 return 0, 1, 2 and 2 respectively; a second
limit-2 case skips an occupied first destination slot without changing it.
Each case matches full serialized state, clock, framebuffer, wide framebuffer,
OAM and mixed audio at return. The expected original reader issues one typed
row request per imported unit, with no raw or unclassified row requests.
The destination occupancy is synthetic and input is fixed during each call;
ordinary batch-wrapper reachability, other headers and callers, native read
attribution and other platforms remain open. Inputs passed protection checks,
successful scratch was removed and Wine drained.

An authenticated E170 source join `alias-batch-script-route-7xxd2a4i`
connects event key 161 to script program 151, whose opcode 74 conditionally
calls the batch wrapper. In the declared archive it is the only program
containing that opcode. The event/mission audit `alias-batch-event-key-dlkjby8u`
finds no direct key-161 event among 256 rows. Row 22 instead uses the special
key 74, which selects a halfword from live RAM; mission record 22 references
that row. In 279 valid retained snapshots, the selected halfword is never 161
(`alias-batch-selector-states-3xgls5b2`). These are bounded source and saved
state observations, not evidence that the event runs, that its future RAM
value cannot change, or that other dynamically supplied event sources cannot
reach the wrapper. Ordinary batch execution remains unproved.
The same retained-state collection contains no value 22 in the event-index
byte at `02003c2a` (`alias-batch-event22-states-_13erapb`). That byte can be
stale and is written on a specific event callback path, so this is not a
census of all mission-entry states or a proof that mission 22 is unreachable.

Source audit `alias-key161-selector-script-writers-6d1p8x1c` pins two
operand-based writers of the selector table: main script opcode 28 and
auxiliary script opcode 5. Both increment the selector byte and store their
little-endian operand at `02002194 + 2 * old_selector`. Among the declared
E170 archives, all 46 main and 145 auxiliary instances of those opcodes have
operands other than 161. This bounds those source instances and writers:
the selected index can change, addresses can alias, RAM may be modified by
other code, and guest-generated or out-of-archive streams remain possible.
No bound on the original selector or ordinary reachability is inferred.

Source audit `alias-key161-queue-init-source-o9iv4u54` also connects the
nonzero-key queue initializer at `08009be8` to the existing copied-IWRAM
zero-clear helper through the original `BX r2` trampoline. Conditionally on
that IWRAM body matching its ROM source, the initializer clears the eight
bytes at `02002194`, sets the selector byte at `0200219c` to 1 and writes
the queued key to slot 0. With no intervening write, the special event
selector reads slot 1 and obtains zero. This is a source-level ordering result,
not a live execution observation or a restriction on later selector changes,
other writers, aliases or generated inputs.


## Conditional packed lookup production CLI

An isolated production Windows binary under Wine created and reused EUR
e97-d96, then advanced a retained neutral frame. All 88 generation files
matched the accepted dataset, 87 runtime resource identities and hashes matched
the manifest, and 90 managed files were unchanged during reuse and startup.
ROM, input, state, native cache, canonical executable and frozen build sources
were protected. Evidence is in `target/rom-data-6e6ee4-cli/`. This verifies
registration and startup, not ordinary use. Linux, USA and native Windows
remain to verify; no performance measurements were made.


## Conditional packed lookup ordinary-route candidate

A retained EUR Polly-to-Hildegard Fight checkpoint and its existing 500-frame
input are a source-backed candidate for ordinary use, not yet a positive read.
At the initial forecast state, a combat wrapper points to a unit whose selected
descriptor has type 5, lookup index 1 and active progress; the actor uses a
different wrapper. The original node adapter passes wrappers to the combat
callback, which can reach the byte-3 reader through the flag-8 path. The
authenticated state contains bit 47 in the inspected bitset, outside the
original 0–43 scan; an earlier inference that bit 43 blocked this path was
incorrect. Whether the retained attack takes the constructor branch and admits
that wrapper remains unobserved.

Evidence, corrected gate check and source windows are under
`target/rom-data-6e6ee4-ordinary-route/`; the existing input and state are
under `target/rom-data-equipment-ordinary/`. One bounded Wine observation can
distinguish use in this particular segment. No gameplay replay or performance
measurement was performed for this source selection; Linux and USA remain open.

Another retained EUR battle seed has Marche's bank-1 type-5 descriptor row 11
(packed index 1) learned and already assigned to slot `3c`; the Ability
screenshot shows Combat Combo. Its saved unit and global bytes satisfy the
inspected Combo menu gates, unlike a previously documented disabled Combo in a
different scene. A conditional combat prefix would also pass its inspected
gates if invoked for this unit. Original command 17 installs callback
`0802a231`, but its continuation has not yet been connected to a packed
reader for that unit. This is a static candidate, not observed packed-lookup use or
justification to replay the prior negative; the dispatch and a normal input
remain to establish. No performance measurements were made.

An independent Wine disassembly of the command-17 installation and callback
confirms that the inspected callback initializes menu context, dispatches via
a six-way jump table and writes the result state. It contains no direct call
to the packed reader in the inspected body. The later execution and participant
identity are still unconnected; this bounded inspection does not establish
global absence of a route. Windows are under
`target/rom-data-6e6ee4-combo-dispatch/`; no gameplay replay was performed.


## Conditional packed lookup F09 observation

One bounded Wine run of the retained 500-frame F09 confirmed Fight, from guest
frame 8668 to 9168, reported zero bus reads and zero bytes for the packed
lookup. It used the e97 production runtime and the existing state, input and
native cache; 206 guarded files and 695 frozen source hashes were unchanged.
This result closes only that observed segment. The candidate source chain has
conditional branches and callbacks, and the zero counters do not establish
global absence or identify which branch was taken. No full scene pair followed
the negative. Evidence is in `target/rom-data-6e6ee4-ordinary/`; positive
ordinary use, Linux, USA and native Windows remain open. No performance
measurements were taken.


## European conditional eight-byte descriptor banks

The original getter at `080d0ed4` selects a bank pointer at `086df4d4` and
an eight-byte descriptor using two live `u8` values. UI and other original
readers access the three little-endian halfwords at offsets 0, 2 and 4 and
the bytes at 6 and 7. Their full meanings and all indirect callers remain
open; the getter itself does not cap either index.

A separate original producer calls `080cd938` for bank values 1–23 and stores
its result in the unit's live count byte. Those counts support a conditional
projection of 23 pointer words at `6df4d8..6df534` and 684 eight-byte records:
`6df5b4..6e0acc` and `6e0afc..6e0b44`. The bank-23 count is nine and its end
coincides with an independently rooted pointer table. The bank-22 count is 11,
although 17 records fit before the next pointer; the 48-byte gap remains raw.
The count producer returns zero for bank 0. A separate mode-3 path suggests
a conditional use of bank-0 rows 1–15, but its complete producer and ordinary
reachability are not yet established, so bank 0 and pointer 0 remain raw.
These counts describe this producer, not a global guest-side index limit or
proof that every record is reachable. None of the declared source ranges
overlaps e97 owners.

Exact EUR source hashes, the original count jump table and per-bank counts,
next-root and reader disassemblies are retained under
`target/rom-data-6df4d4-descriptors/`. This is a source classification only;
model, runtime, ordinary use, Linux, USA and native Windows remain to verify.
No performance measurement was made.


## Additional race boundaries (EUR)

The original race ability table at `086DF4D4` has 23 counted banks and a
separate bank 0. The draft relocation builder preserves these pointers and
adds bank 24 in an asset-pack extension. The selector at `080D0ED4` indexes
the relocated pointer table and computes the eight-byte row address. In the
unit constructor starting at `080CD9E8`, the code reads live race byte
`+0x06`, calls the count routine at `080CD938` and stores the result in
unit byte `+0x34`. The builder leaves the original count dispatch in place
for every race except 24.

The original Change Jobs row at `08077748` checks the same race byte and
disables the row for values above 5. The class list routine at `080CC37C`
clears twelve output bytes and scans job IDs 43 down to 2. At `080CC3F8` it
compares job record byte `+0x04` with the unit's race. An isolated run of this
comparison accepted a scratch race-24 job at ID 2 and never considered the
same race field at ID 112. Eligibility and mastery checks start after this
comparison. The wheel at `08088544` separates bit 7 into another field and uses
the low seven bits as the job ID. The scan can emit a marked entry when a job
has no prerequisites or qualifies on the current check. An already discovered
job can also remain in the list without the marker when the unit falls below
its mastery threshold.

The draft race-24 job list uses one to twelve explicit existing job slots in
descending order and reuses the original race comparison and AP checks. An
initial scan through every intermediate slot hung at job 85: its alias byte
`0xFF` makes the original selector retry the same record when the candidate
is also passed as the fallback. The explicit list avoids this path and the
scratch pack provides direct records for those candidates. The original scan
remains active for the other races. The list checks action-kind descriptors
and compares the unit's AP to the stored cost.

Stock class discovery uses key `job + 3` in the shared flags at `02001F70`.
Expanding that formula to job 59 would reach key 62, which a clan management
routine clears at `08064288`. The draft race-24 class list now
uses keys `0x8000 + job`. The flag helpers at `080CCE98` and `080CCECC`
route these keys to a separate sixteen-byte bitset in the prepared EUR
workspace and keep reading and writing the original bank for stock keys.
The stock-size clan probe and the combined 50-member core pack have discovery
workspaces. These bytes follow the machine snapshot, preserving unlocks on
restore even when the unit has since dropped below its mastery threshold.

The secondary requirements reader at `08064300` belongs to the clan management
handler at `08064204`. In the reward handler at `08048904`, the code writes
earned AP at `0804AF88` and queues a mastered ability when an award crosses
its cost. The draft patch at `0804AFA4` calls the original class list for
race 24 after that unit's lessons have been processed, provided at least one
ability became mastered. The normal mastery result data is still published.

The AP hook compares discovery flags immediately before and after the
class-list call. It reports newly set bits for added classes with mastery
requirements to the host through the race workspace's halfword event port.
Ordinary eligibility checks, classes available without prerequisites, and
repeated mastery awards do not emit this event. Pending host events are
transient and do not enter cartridge saves or machine snapshots.

The desktop frontend drains those events after each completed guest frame.
It reads the job metadata and English names table from the active pack and
queues a notice for each reported class. Both presenters use the same
notice layer. A notice receives three seconds of visible presentation time,
and restoring a state clears the notices from the previous timeline.

The EUR stock-size cartridge probe stores an eight-byte format marker, an
ownership fingerprint and sixteen discovery bytes starting at logical offset
`0x3CA8`. The original Flash writer and reader checksum the entire extended image while keeping
the normal and suspend payloads at their existing offsets. Each slot
restores its own discovery state. Legacy slots start with an empty discovery
bank, and a damaged extension fails before replacing live discovery flags.

The probe keeps live, staged-load and pre-mission copies separately. It
activates the staged bits with the corresponding world image and clears all
three copies for a new game. Flash data carrying the marker requires the
prepared stock-size race profile. The fingerprint includes the race's
`mod-id:key` and every appended job's owner and stable key in numeric slot
order. Changes to class data keep the same binding when the identities and
slots stay fixed. A changed race owner, moved job or missing binding causes
the slot to fail before activation. Early probe images marked `FFRACE01`
lack ownership metadata and are rejected by the current probe. Clan Expansion 50
uses a separate save format.

The stock-clan production writer stores the same fingerprint and discovery
flags starting at logical offset `0x3FC0`. It validates the full four-sector
image. Loading can fall back to the earlier probe checksum span or the stock
span, depending on the markers. A stock slot starts with empty flags, and an
owned probe slot retains its flags when it is next saved in the production
format. Host preflight checks ownership at both trailer offsets.

The 50-member generation codec reserves logical offset `0x3CA8` for the
`FFRACE50` marker, the race profile fingerprint and sixteen discovery bytes.
This range follows the stock suspend payload and precedes the 50-member
marker. The extension's logical image hash and the generation digest cover
the discovery payload. The combined pack stages the flags from the same
world copy as the roster before writing, keeps preview loads away from live
flags, and restores the corresponding flags when a staged load or mission
retry becomes active. Legacy generations omit the payload and start with
empty flags. Loading with an absent or different race binding fails before
replacing the mounted cartridge.

The draft job table relocates the 116 stock records from `086E5464` and
appends up to twelve direct race-24 records at IDs 116–127. All eight aligned
table references certified by the metadata52 catalog point to the relocated
copy. The adjacent requirements table at `086E6BF4` stays in place. The
original property reader at `080CBEC8` and the two raw tail readers use the
appended records. The inverse lookup at `080CCE28` extends its upper bound
only for race 24. The isolated list can select the appended endpoint IDs
116 and 127.

An added class can point its name halfword to an appended entry in the
shared names table. The compiler relocates each language's pointer table
through the existing text builder and preserves the original pointer
entries. The original property reader `080CBEC8` gives the class's name
index to the shared reader at `080165E8`, including in Party.

There are three race gates for Change Jobs: the row at `08077758`, the menu
redraw at `0807792E` and confirmation at `080792CA`. The draft menu patch
allows race 24 alongside every value accepted by the original threshold.
On the retained EUR campaign checkpoint, a scratch race-24 unit opened the
wheel using ordinary button input. The original wheel decoded both appended
job IDs, and confirmation changed the unit's live job byte from 116 to 127
while keeping its race at 24.

The internal profile compiler requires one stable identity per appended job
and checks its ability row range against the new race's bank. The draft
`assets check-race-probe` command gathers identities from the existing
resolver's selected layers and options. Qualified race references require a
visible definition. An override preserves the original owner and slot and
requires a direct dependency. This command checks the compiler output in
memory.

An optional starter definition resolves a qualified added job through the
selected dependencies. The EUR patch supplies a private seven-template list
to the New Game loop at `08009854`. The original six templates and shared
encounter header stay intact. The original constructor initializes the
generic seventh unit from its appended job and race ability bank. The starter
inherits neither equipment nor mastered abilities from the template.

An optional recruit definition resolves a qualified added job against the
same dependency scope. The draft compiler patches one existing generic row
at `086E92DC + 12 × row`, retaining the original chance, level offset, kind
and trailing bytes. It writes the appended job and clears the two inherited
ability fields. The original drawing and construction routine `080D5F3C`
uses this list and resolves the new race through the appended job metadata. The
mission 182 replay uses the stock `basic_jobs` list, opens the original
Yes/No prompt and checks that only acceptance adds the candidate to Party.

The EUR battle-result dialogue selectors at `0804988A` and `0804A06E`
multiply the live race ID by eight before selecting from the stock message
bank. The follow-up selector adds four to the base. Race 24 would index
192 and 196 respectively before the line variation. Both selectors use
the configured stock template for an added race. They leave the live race
and class intact and keep the original stock and special character paths.

The original F09 Fight forecast can execute a basic attack with an added
race and class. A clone of its stock class keeps the fixture's equipment,
stats and animation. Under the same confirmation input, the target loses
the same HP on the same frame and the original body task emits the same
four signals in order. This test begins with a live actor and a selected
target. A separate arm of the replay supplies the added class's named sheet
to that existing actor. The original Fight task requests the named sheet
for action 21, uploads its OBJ tile and emits signals 2, 1, 0 and 3.

A two-race draft extends the count dispatcher and ability-bank pointer table
to race 25. The class list seeds each race from its own highest declared job
and follows links only within that race. Jobs share the appended metadata
slots, and prerequisite jobs must use the same race's ability bank. The
results dialogue selects each race's own template. The two-race Flash
fingerprint binds both race owners and every job's owner and race assignment.
A single-race draft still uses the original fingerprint.

Desktop attachment accepts the same draft definition from selected mod
folders and from an explicit pack. Folder attachment resolves the active
options and dependency graph before compiling and caching the race pack.
It routes the campaign using the same ownership fingerprint as the explicit
pack. Stock item, stock job and built-in menu label edits compile through
the general asset pipeline and share the race pack's extension allocator.
The stock job changes are copied into the relocated job table as well as
applied at their original offsets. Added jobs continue to derive from the
authenticated original templates. Starter and recruit item checks account
for edited equipment slots. Stock race edits can also share an expanded clan
profile. The compiler preserves the general pack's ownership metadata and
cartridge layout for these edits. For added race IDs with Clan Expansion 50,
the compiler emits a combined pack that uses the expanded cartridge bridge
and binds discovery state to the authored identities.

Mod API 20 registers authored race and job identities. The public
`ffta-new-races-1` schema uses the same slot ownership and campaign binding
as the earlier probe format. Install checks the public manifest and file,
while `assets check --rom` and `assets build --rom` validate and compile with
the runtime's selected profile rules. The author check also validates
alternate mod options against the same ROM and dataset.

The EUR editor schema lists the fixed race and job slots and derives the
available job templates from the dataset's direct playable stock records.
It describes the complete definition, while the author compiler validates
the merged options, cross-mod references and race-specific lesson ranges.

When ordinary job prerequisites create new rows, the race compiler extends
that compiled table and preserves its stock row indices. Both guest
requirement pointers use the same final table. Stock selector edits travel
with the relocated job records, while added jobs get selectors for their
own prerequisite rows.

Ordinary ability list edits contribute to the stock descriptor banks and
the relocated stock job table. On each edited stock lesson, the compiler
compares the effective ability descriptor and AP cost separately. Identical
changes share their bytes and incompatible writes report the relevant
field. An assignment also checks that it does not change the resolved
lesson of an item set edited in the same profile. The appended race banks
continue to derive from their original templates.

A stock race AP edit replaces only byte seven of an existing descriptor
row. The original reward path at `0804AF26` obtains that byte through the
race and lesson row before deciding whether to award mastery. The draft
compiler applies edits to appended banks separately from their stock
templates, so a combined pack can give the same lesson different costs in
the original and added races. Stock-only edits use the ordinary asset-pack
format because they introduce no persistent race or job IDs.

Ability assignments replace the first three halfwords of a selected
lesson with those of a stock descriptor of the same kind. The original
descriptor and equipped-reaction readers consume the altered metadata.
Row indices and the mastery bits stored against those indices are
preserved. AP changes remain a separate field.

The EUR Action menu for an added class resolves its bounded lesson list
through `080D0ED4`. In the F09 replay, job 116 reads its only lesson from
race 24 row 65, assigned to Cure from stock race 1 row 58. Selecting the
caster's tile forecasts action 1 through `08131820`. Confirming the forecast
and then the original Do it prompt applies healing to the caster and a
nearby ally and deducts the MP cost. In this Action checkpoint the caster's
body task advances the existing sequence while Cure resolves. The replay
does not establish a new named casting pose.

The E465 Shell and Protect previews provide a separate casting-pose
checkpoint. Both call `0809ACF8` with animation request `0x3C` on
the caster's actor, and its body switches to animation `0x3D`. The
added-class replay keeps those original action contexts, substitutes the
class and its cached custom sheet on the deployed actor, and confirms with
the same controller inputs. The named sheet supplies the casting animation
and uploads its tile. Both actions still reach their original effect and
spend three MP.

A separate API 21 replay starts from the E464 Action checkpoint before
the class command opens. The added class exposes Shell and Protect
variants through its two learned lessons. The original menu resolves
their authored names and IDs, the forecast uses those IDs, and the
original tasks apply Shell and Protect for three turns. Wanda's Half MP
reduces the configured costs in battle.

The original EUR support lookup at `080D0F60` uses the lesson index in
unit byte `+0x3B`. Its race-bank read returns the low byte of the
lesson's ability field. A named support variant keeps the stock ID
there and uses its own lesson name. In the E464 replay, both the stock
Half MP lesson and a named variant assigned to another support lesson
halve the same authored Shell cost from 14 MP to 7 MP.


The E130 Montblanc checkpoint provides an offensive replay before
the Black Magic menu opens. The control casts Firaga and the added
class casts the authored equivalent at Stin. Stin starts with 300 HP
in both comparisons so the hit can be measured without a knockout
clamping the result. The original power of 50 yields the same damage
for both IDs. Setting the authored power to 20 reduces the damage,
while the original Fire damage routine and targeting still run.

Starter and recruit loadouts share the original descriptor layout. Five item
IDs occupy offsets `0x08..0x11`. The learned lesson bitmap starts at
`0x14`, with zero-based bit index equal to the one-based lesson row minus
one. The normal recruit path builds the descriptor first. A hook at
`080D6350` writes the loadout only when the weighted draw selected the
authored row. Both routes use the original unit constructor, including
its normal stat and mastery initialization.

An appended job can refer to named battle sprite sheets and a portrait.
The draft compiler writes their resolved IDs into the existing 52-byte
job fields at offsets `0x07`, `0x09` and `0x0D`. It fills both portrait
palette selectors with the added palette ID. The sprite, portrait and
palette directories use the existing named-asset builders and share the
pack's extension allocator with the job and save patches.

Normal Giza deployment selects the added class's primary sheet at
`0809B824` and uploads its tile to OBJ VRAM. Party details read the
same class's portrait through `080CF298` and paint its palette color
in the framebuffer. The authored portrait still uses the stock
bottom-right anchor, so a Party crop can exclude art above the visible area.

In Giza, confirming a Move into water selects the added class's alternate
sheet at `0809B80C` and uploads its tile to OBJ VRAM. The actor's original
body task requests that sheet for walking and idle. This uses a generic
clan member identity. Original story identities can retain their own
alternate sprite through the character record.

The Party grid and single-icon refresh use the same standing-image loader.
The added-class image table indexes the unit's active job byte at `+0x07`
when selecting the 640-byte OBJ tile payload. The original palette and
object layout are still used. A missing image entry falls back to the
standing preview selected by the original job sprite path.

Class-specific announcements and expanded clan integration remain open.

## Typed conditional descriptor bank model

The EUR model represents the 23 selected bank pointers and 684 records as
three `u16` fields and two bytes per record. It strictly validates bank IDs,
source offsets, count bindings and exact ROM/source hashes, and reconstructs
all 5,564 bytes in the three declared source spans. The original getter's
`u8` truncation and address arithmetic remain available without a new guest
limit; bank 0, the bank-22 gap and other out-of-projection addresses are not
modeled.

One isolated Windows build and focused Wine test passed strict JSON/shape and
coherent-edit guards, every selected source byte, the original count dispatcher
for banks 0–24, seven original unit-count stores and eleven original descriptor
address cases including bank 0 and the bank-22 gap. Evidence is under
`target/rom-data-6df4d4-model/`; protected inputs and frozen source hashes were
unchanged. Managed publication, runtime use, ordinary scenes, Linux, USA and
native Windows remain open. No performance measurement was made.


## Managed conditional descriptor banks

The EUR e98-d97 dataset adds `gameplay.conditional-descriptor-banks` with
23 pointer words and 684 eight-byte records in three authenticated source
spans. Strict activation compares decoded data against the exact original
source even when an edited file and its manifest hash agree. Runtime reads
reconstruct those bytes from typed fields and compose with prior owners and
raw ROM; the original `u8` pointer and row arithmetic is unchanged. Bank 0
and the bank-22 gap remain raw. Per-field counters expose actual use.

One isolated Windows build and focused Wine test passed: all 87 previous
resource records and files were identical; the source bytes, mirrors and
mixed-width boundaries read correctly; coherent tampering was rejected without
replacing the active owner or state. Five translated original pointer and field
prefixes over eight inside/outside bank-row cases matched the raw interpreter's
complete state and clock. Poisoned selected bytes proved typed reads, while
separately poisoned pointer 0 and the 48-byte bank-22 gap remained raw. Evidence
is under `target/rom-data-6df4d4-runtime/`; guarded inputs and frozen sources
were unchanged. Production CLI, ordinary scenes, Linux, USA and native Windows
remain to verify. No performance measurements were made.

The complete EUR/Wine filter also passes against e127-d126 with 100 current
resources and 87 authenticated predecessor resources. Its report now derives
both counts from the manifests. [Recovery record](changes/2026-11-04-verify-e127-descriptor-mask-regressions.json).


## Conditional descriptor banks production CLI

An isolated production Windows binary under Wine created and reused EUR
e98-d97, then advanced one retained neutral frame. All 89 generation files
matched the accepted dataset, all 88 runtime resource identities and hashes
matched the manifest, and 91 managed files remained unchanged on reuse and
startup. The guarded ROM, input, state, native cache, canonical executable and
frozen sources were unchanged. New descriptor counters were zero in this one
frame; registration does not establish ordinary use. Evidence is under
`target/rom-data-6df4d4-cli/`. Linux, USA and native Windows remain to verify;
no performance measurements were made.


## Conditional descriptor banks ordinary-route candidate

The retained normal-input Ability route is a source-backed candidate for the
new descriptor owner. The original `08077074` panel renderer loops over five
entries; entries 2, 3 and 4 load the bank pointer using unit byte 6 and read
descriptor halfwords 0 and 2 using slots `3a`, `3b` and `3c`, without a zero
or type guard. The retained state has selected unit bank 1, and the existing
540-frame input reaches this panel. This connects a real scene and original
code, but e98 descriptor reads and instruction PCs have not yet been observed.
The visible Fighter Tech text is a list row and must not be mistaken for the
separate internal category-3/type-5 selector.

The original renderer window and authenticated literals are under
`target/rom-data-6df4d4-ordinary-route/`; state/input provenance is under
`target/rom-data-linked-metadata28-cli/`. One bounded Wine observation of the
existing input is the next discriminator. No gameplay replay or performance
measurement was made for this source selection; Linux and USA remain open.


## Ordinary descriptor use in Ability navigation

One Wine run of the existing normal-input Ability route, frames 4519–5059,
reported 19 typed reads and 64 bytes: 52 pointer bytes, six from field 0 and six
from field 2. Field 4, kind and byte 7 were not exercised. This is aggregate
positive use of the EUR descriptor projection, not instruction attribution or
coverage of every field. The e98 production runtime used the existing native
cache; 212 guarded files and 699 frozen source hashes were unchanged. Evidence
is under `target/rom-data-6df4d4-ordinary/`. The full raw/typed scene pair,
other fields, Linux, USA and native Windows remain open. No performance was
measured.


## Ordinary Ability descriptor scene differential

The same existing 540-frame Ability route passed a Wine differential between
raw ROM and the e98 managed runtime. At every frame complete state and clock,
central and wide video, OAM, dispatch counts and five audio outputs matched.
An opt-in assertion in this comparison recorded 52 typed pointer bytes and six
bytes each from fields 0 and 2; field 4, kind and byte 7 were not exercised.
The 118 guarded files and 699 frozen source hashes remained unchanged. Both
arms shared the existing native cache; this does not cover all scenes or
establish general interpreter/native equivalence. Evidence is under
`target/rom-data-6df4d4-ordinary-pair/`. Other fields, Linux, USA and native
Windows remain unverified; no performance measurements were made.

The separately retained e99 battle Item-menu observation also logged two
reads of `gameplay.conditional-descriptor-banks`: four pointer bytes and one
kind byte, with its other fields zero. This establishes aggregate kind use in
that bounded scene, without attributing a specific record or instruction. The
same-scene raw/e99 pair passed, but its assertion covered bank 0 rather than
this secondary resource. The accepted manifest identifies the descriptor-banks
file as SHA-256 `31f6b49dc4ca7c7efc8138a1ec46bef0b325bcf2011606aabdf799294ea370c7`;
the retained log is under `target/rom-data-6df4d4-bank0-field4/`. At that
point field 4 and byte 7 for this resource remained ordinarily unobserved.
No replay or performance measurement was made for this reconciliation.

## Ordinary Battle Tech descriptor information

The original information builder reads fields 0, 2, kind and byte 7 of
enabled non-Item descriptors. The retained EUR Battle Tech R-info screenshot
shows a populated list. One e99 Wine observation of its existing 800-frame
state and input served 128 typed descriptor-bank bytes: 76 pointer, 16 field 0,
16 field 2, 10 kind and 10 byte 7; field 4 was zero. All 219 guarded files and
703 frozen sources were unchanged. The aggregate counters do not identify
individual records or executed PCs. Evidence is in
`target/rom-data-6df4d4-banks-info/`.

The existing Windows differential harness was reused for a Wine raw/e99 pair
on the same 800 frames. Full state and clock, central and wide video, OAM,
dispatch and all five audio outputs matched per frame. The harness asserted
pointer and field-0/2 use, and its emitted counters were separately checked for
ten kind and ten byte-7 bytes; field 4 remained zero. All 123 guarded files and
703 frozen sources were unchanged. Both arms shared the existing native cache;
this does not establish general native/interpreter equivalence. Evidence is in
`target/rom-data-6df4d4-banks-info-pair/`. Ordinary field-4 use, Linux, USA and
native Windows remain to verify. No performance measurements were made.

## Conditional property-selected mask table

Original EUR readers at `080ce64a`, `080cee9e` and `080ceff4` use the
literal `086e0b44`. They obtain metadata52 property `0x24`, multiply it by
four and load a 32-bit mask used in a bit test. All 116 authenticated physical
metadata52 records were reconstructed from the accepted e99 dataset and the
original ROM; property `0x24` corresponds to byte 45 and its values cover
every index from 0 through 34. The resulting 35 words occupy the exact
140-byte span `6e0b44..6e0bd0`, SHA-256
`89fa534fce962ae4e48c9812619d9f41467ce37442cfb598d4beebf81fc6e065`.
It begins at the end of descriptor bank 23, ends at the existing Item table,
and does not overlap an e99 resource source. Evidence is in
`target/rom-data-6e0b44-masks/` and the retained original Wine disassembly in
`target/rom-data-6df4d4-descriptors/`.

This is a conditional source classification, not proof that dynamic or invalid
selectors are globally limited to those values. Original arithmetic and
out-of-span raw behavior remain unchanged; a typed model, runtime publication,
ordinary use, Linux, USA and native Windows remain to verify. No performance
measurements were made.

The standalone typed model now preserves the 35 little-endian u32 masks and
reconstructs the 140 authenticated source bytes. It checks extent and rejects
coherent edits against the original source without adding a guest selector
limit. One isolated Windows build and focused Wine test verified every byte
and boundary, strict JSON and malformed shapes, the original load prefix for
indices 0, 1, 34, 35, 255 and u32 maximum, and original metadata property
results 0, 1 and 34 for three rows. Input and frozen-source guards remained
unchanged. Evidence is under `target/rom-data-6e0b44-masks-model/`. This is
conditional prefix evidence; managed publication, ordinary use, Linux, USA
and native Windows remain to verify. No performance measurements were made.

EUR e100-d99 publishes these masks as `gameplay.conditional-property-masks`.
Strict activation authenticates the decoded words against the original source,
and the runtime serves their bytes through the existing CPU/DMA/native reads
with separate usage counters. Guest instructions and selector arithmetic remain
unchanged; reads outside the projection retain their existing behavior.

An isolated Windows build and focused Wine test verified that all 89 e99
resources and files remain identical, every new source byte and mixed-width
edge is correct, and separately poisoned adjacent descriptor and Item bytes
still compose with their earlier owners. A coherent edited file plus updated
manifest hash was rejected without replacing the active owner or state. One
translated original load prefix for six inside/outside indices matched raw
interpreter state and clock, serving 12 typed native bytes. Inputs and frozen
sources were unchanged. Evidence is under
`target/rom-data-6e0b44-masks-runtime-retry/`; production CLI, ordinary use,
Linux, USA and native Windows remain to verify. No performance measurements
were made. The initial build's missing test trait import was corrected before
the successful retry.

The complete EUR/Wine filter also passes against e127-d126 with 100 current
resources and 89 authenticated predecessor resources. Its report now derives
both counts from the manifests. [Recovery record](changes/2026-11-04-verify-e127-descriptor-mask-regressions.json).

An isolated production Windows build subsequently created and reused e100
under Wine and advanced one retained neutral frame. All 91 generation files
matched the accepted dataset, 90 runtime resource identities matched the
manifest, and 93 managed files remained unchanged on reuse and startup.
The mask counters were zero in this frame; it does not establish ordinary
mask use. Evidence is under `target/rom-data-6e0b44-masks-cli/`. Linux, USA
and native Windows remain to verify; no performance measurements were made.

The original headgear inventory path can call the equipment check that reads
these masks; its retained EUR state has five nonzero equipped items and the
documented input opens the headgear list. One e100 Wine observation of that
existing 560-frame scene recorded 91 typed reads and 364 source bytes; all
224 guarded files and 707 frozen sources were unchanged. These aggregate
counts do not identify executed PCs, selectors or distinct source bytes.
Original windows and observation are in
`target/rom-data-6e0b44-masks-ordinary/`.

One isolated Windows test build and Wine raw/e100 comparison then passed for
the same 560 frames: complete state and clock, central and wide video, OAM,
dispatch and five audio outputs matched at every frame. The test asserted the
same 91 typed reads and 364 source bytes; all 128 guarded files and 707 frozen
sources remained unchanged. Both arms shared the native cache, so this is not
a general native/interpreter comparison or a count of distinct mask bytes.
Evidence is under `target/rom-data-6e0b44-masks-ordinary-pair/`. Linux, USA and
native Windows remain to verify. No performance measurements were made.

## Ordinary Steal-menu descriptor field 4

The original non-Item battle menu obtains the selected unit's descriptor bank,
checks descriptor kind and learned progress, then reads field 4. The retained
EUR seed selects bank 1 and has learned Steal records; its existing screenshot
shows Marche's populated Steal list. One e99 Wine observation of the existing
280-frame input served 131 typed descriptor-bank bytes: 48 pointer, 10 field 0,
60 field 4 and 13 kind; field 2 and byte 7 were zero. All 218 guarded files
and 703 frozen sources were unchanged. These aggregate counters do not
identify exact records or PCs. Evidence and authenticated original source
windows are in `target/rom-data-6df4d4-banks-field4/`.

An isolated Windows test build and Wine raw/e99 pair then passed on the same
280 frames: complete state and clock, central and wide video, OAM, dispatch
and five audio outputs matched every frame. The narrow test assertion
confirmed pointer and field-4 use, including the same 60 field-4 bytes.
All 123 guarded files and 703 frozen sources were unchanged. Both arms shared
the existing native cache; this is not a general native/interpreter comparison
or coverage of all records and scenes. Evidence is in
`target/rom-data-6df4d4-banks-field4-pair/`. Linux, USA and native Windows
remain to verify. No performance measurements were made.


## Conditional descriptor bank 0 source

The original mode-3 producer `080d08b4` reads pointer 0 from `086df4d4`
even when the selected unit's byte `37` is zero. It takes the interval 1–15
from authenticated metadata52 row 1. Caller `081379f0` tests unit byte `37`
before scanning those descriptors; all 15 records in this interval have kind 1
and field-4 values 251–265. The original initializer can set byte `37` to 1
when a nonnull unit has byte `7 == 24` and the normal-count branch is entered.
Its false branch skips that store; a separate producer can clear it. Metadata52
row 24 exists, but an ordinary instance reaching this initializer has not been
proved. A bounded read-only census of 62 retained snapshots found no matching
nonzero slot or predicate witness; that is not global absence.

This supports two conditional source bindings: pointer 0 at
`6df4d4..6df4d8` and records 1–15 at `6df53c..6df5b4`. Record 0 and other
indices remain raw; the original selector arithmetic and bounds are unchanged.
Neither binding overlaps e98 owners. Exact hashes, source windows, predicate
and state checks are under `target/rom-data-6df4d4-bank0/`. This is source
classification only: model, runtime, ordinary use, Linux, USA and native
Windows remain open. No performance measurement was made.


## Typed conditional descriptor bank 0 model

A strict standalone EUR model reuses the descriptor fields for pointer 0 and
records 1–15, reconstructing the two authenticated spans (124 bytes). Record
0 and other indices remain outside the model; no guest-side bound or fallback
is introduced. Shape and coherent source edits are rejected.

One isolated Windows build and focused Wine test passed the original predicate
for null and unit-byte values 23/24/25; the original initializer preserved the
false-branch slot and stored 1 for 24. Original mode 3 returned pointer 0 and
bounds 1–15 with slot 0 or 1, and the original caller found the first and last
field-4 values only with a nonzero slot. These are conditional original-code
checks, not a proof of ordinary use. Evidence is under
`target/rom-data-6df4d4-bank0-model/`; managed publication, runtime, Linux,
USA and native Windows remain open. No performance measurement was made.


## Managed conditional descriptor bank 0

The EUR e99-d98 dataset adds `gameplay.conditional-descriptor-bank-zero` for
pointer 0 and records 1–15 in two authenticated spans. Strict activation
compares decoded data against the original source even when a modified file
and manifest hash agree. Runtime reads reconstruct these bytes from typed
fields and compose with the existing descriptor owner; original selector
arithmetic is unchanged and record 0 remains raw.

One isolated Windows build and focused Wine test passed: all 88 previous
resource records and files remained identical; source bytes, mirrors and mixed
width boundaries were correct; coherent tampering was rejected without
replacing the owner or state. Poisoned adjacent pointer 1 and bank-1 record 0
proved composition with the earlier owner; separately poisoned bank-0 record 0
remained raw. Three translated original pointer/field prefixes over five
inside/outside cases matched raw interpreter state and clock. Evidence is under
`target/rom-data-6df4d4-bank0-runtime/`; guarded inputs and frozen sources were
unchanged. Production CLI, ordinary use, Linux, USA and native Windows remain
to verify. No performance measurements were made.

The complete EUR/Wine filter also passes against e127-d126 with 100 current
resources and 88 authenticated predecessor resources. Its report now derives
both counts from the manifests. [Recovery record](changes/2026-11-04-verify-e127-descriptor-mask-regressions.json).


## Conditional descriptor bank 0 production CLI

An isolated production Windows binary under Wine created and reused EUR
e99-d98, then advanced one retained neutral frame. All 90 generation files
matched the accepted dataset, 89 runtime resource IDs and hashes matched the
manifest, and 92 managed files stayed unchanged during reuse and startup.
Guarded ROM, state, input, native cache, canonical executable and frozen build
sources were unchanged. This proves registration and startup, not ordinary
bank-0 use. Evidence is under `target/rom-data-6df4d4-bank0-cli/`; Linux, USA
and native Windows remain open. No performance measurements were made.


## Ordinary Item-info access to descriptor bank 0

The original Item-info path provides another route to bank 0: the selected
Item set is copied to unit byte 36 and passed to the mode-2 descriptor getter.
Its slot-1 fallback selects pointer 0 and records 1–15. In the Item branch,
the information constructor bypasses the progress/type filters and reads
record fields 0, 2, 6 and 7. This route does not require unit byte 37 or job 24.

One bounded EUR Wine run opened Item information from the retained frame-4519
state, using the existing R-info input with its intervening Down press removed.
Over 800 frames, typed bank-0 counters recorded 4 pointer bytes, 30 field-0
bytes, 30 field-2 bytes, 15 kind bytes and 30 byte-7 bytes; field 4 remained
unobserved. All 219 guarded files and 703 frozen source files were unchanged.
Evidence is in `target/rom-data-6df4d4-bank0-ordinary/`. These aggregate
counters do not identify executed PCs or establish coverage of every scene.

An isolated Windows test build and one Wine raw-versus-e99 comparison then
passed on the same 800 frames: full state and clock, central and wide video,
OAM, dispatch and all five audio outputs matched at every frame. The test
asserted the same pointer, field-0, field-2, kind and byte-7 use; field 4
remained zero. All 123 guarded files and 703 frozen sources were unchanged.
Both arms used the existing native cache, so this is not a general comparison
of native and interpreter execution. Evidence is in
`target/rom-data-6df4d4-bank0-ordinary-pair/`. Ordinary field-4 use, Linux,
USA and native Windows remain to verify. No performance measurements were made.


## Ordinary battle Item-menu bank-0 field 4

The original battle Item-menu builder receives the selected unit's mode-2
descriptor bank. For slot 36 equal to 1, the getter selects bank 0; the builder
adds record 15 and reads its field at offset 4. The retained EUR battle seed
has Marche's slot 36 set to 1, and the retained Item-menu screenshot shows his
Item list. This identifies a candidate without requiring slot 37 or job 24.

One Wine observation of that existing 340-frame input served 100 typed bank-0
bytes: 56 pointer, 12 field 0 and 32 field 4. Field 2, kind and byte 7 were
zero in this scene. All 218 guarded files and 703 frozen sources were
unchanged; the counters do not establish exact executed PCs or every record.
Evidence is in `target/rom-data-6df4d4-bank0-field4/`.

An isolated Windows test build and Wine raw-versus-e99 comparison passed for
the same 340 frames. Full state and clock, central and wide video, OAM,
dispatch and all five audio outputs matched per frame; the test asserted
pointer and field-4 use and observed the same 32 field-4 bytes. All 123
guarded files and 703 frozen sources were unchanged. Both arms shared the
existing native cache, so this does not establish general native/interpreter
equivalence. Evidence is in `target/rom-data-6df4d4-bank0-field4-pair/`.
Linux, USA and native Windows remain to verify. No performance measurements
were made.

## Normal-input continuation toward the final-battle event

From the retained user-supplied IN-04/EUR route, no cheat or forced memory,
RNG or task changes were applied by this continuation. A previously retained
first-battle checkpoint (`e130-royal-battle-dialogue3-wkwtlqfi/`) has Marche's
turn open. Normal Down/A inputs select Action, then Black Magic and Firaga; the
target-selection screen opens. A single Left input and other cursor probes
identify Stin and Laetitia; a Firaga preview on Laetitia also highlights Marche,
so the continuation instead targets Stin. Normal confirmation executes the spell,
reducing Marche's displayed MP from 85 to 61. Marche moves two tiles left and
finishes the turn; Montblanc's command menu appears. A first targeting inspection
found Stin outside reach, so the continuation returns to the retained turn
checkpoint, moves Montblanc, and casts Firaga at Stin; the observed forecast was
216 damage at 95% and a level-up animation followed. After the turn, 1,200 neutral
frames show the opposing side acting. Marche's second turn moves adjacent to
the game-identified Llednar and executes Fight; the following screenshot shows
Llednar's dialogue. Normal dialogue inputs and neutral frames then reach Remedi's
palace dialogue, which says that Llednar is gone. No further cheat or state forcing
was applied to the continued copy. The navigation helper did not report parameter counters. Screenshots and
checkpoints are retained under `e130-battle-llednar-attack-8zstmxnt/`,
`e130-battle-aftermath-next4-ujsqpdiv/` and
`e130-battle-palace-neutral2-wnffngyj/`. The supplied save's earlier cheat
history remains unknown. The retained screenshots and checkpoints identify the selected inputs but this
helper does not report parameter counters (`e130-battle-stin-cast-z26ex8v8/`,
`e130-battle-turn-confirm-93t0v5_d/`, `e130-battle-mont-stin-cast-_13w5jvt/`,
`e130-battle-enemy-next-9hz_v10v/`, `e130-battle-llednar-attack-8zstmxnt/`, as well as
`e130-battle-action-menu-micqao95/`, `e130-battle-action-open-650u5d7_/`,
`e130-battle-magic-menu-8m0w3stj/`, `e130-battle-magic-open-__i3t415/`,
`e130-battle-firaga-menu-s_uaqo4k/`, `e130-battle-firaga-target-q5owbxlp/`,
`e130-battle-firaga-left-aol8a27l/` under `target/validation/units/`). The
private replay helper did not observe parameter-resource counters in these
windows; the source save's earlier cheat history is not established by its
provenance. Two initial dialogue continuations inadvertently repeated inputs
from older retained checkpoints (`e130-unmodified-battle-dialogue-un8z1c9r/`,
`e130-unmodified-battle-next-zb3l_zu9/`); later navigation starts from the
more advanced retained checkpoint.

Continuing with ordinary dialogue and Start reaches the second-battle Begin
battle confirmation (`e130-clean-battle2-start-kko2z_mf/`). Eight frames of A
and 600 neutral frames produce one E130 parameter header-byte read and one
record used; the Wine managed CLI endpoint image matches the interpreter
(`e130-normal-final-confirm-68sozvmg/`). The 608-frame native raw/managed Wine
pair independently passes state, clock, images, OAM, dispatch and five audio
streams with the same aggregate one-read/one-record observation
(`e130-normal-positive-pair-863o0cng/`). Those aggregate counters do not identify
the address or prove global record/consumer coverage. A separate Wine interpreter
watch, after the same eight-frame A prefix, hits record 117 header address
`0x0871dfb7` (value 124) at Thumb `0x080d25fc`, frame 45107
(`e130-normal-read-watch-4bo1a6k1/`); it does not attribute the native pair
counter to an address. The initial watch attempt used the pair test frame
index, one above the debugger start, and is retained as a failed diagnostic
(`e130-normal-read-watch-swm8jjxe/`). The pair executable
matches its post-E130 build receipt, but its full source snapshot is unavailable.
No cheats were added in this continuation; the supplied save's earlier ancestry
is unknown, so a fully cheat-free source-save claim remains unproved. Linux, USA
and native Windows remain unverified; no performance measurements were made.

## Conditional item-derived four-byte parameters

Five original EUR reader literals use root `0x086e84e0` and a four-byte
stride. Three reader chains take their index from byte `0x18` of an item in the
authenticated 376-record item catalog. Those item fields contain exactly indices
0 through 30, justifying a conditional 31-record, 124-byte projection at
`0x6e84e0..0x6e855c`. It is disjoint from the E131 owners. The biased trade
base `0x6e84fc` is inside the projection, but its separately owned records
begin at `0x6e85bc`; no new guest selector restriction follows.

The lossless records preserve byte 00, byte 01 and the little-endian halfword
at 02. Original readers consume byte 00 with a 31 offset, byte 01 with a
`0x2af` offset, and the halfword with a 200 multiplier. Two formatter paths use
the full live `u16` at `0x020020de` without a local bound; values outside the
conditional projection retain previous-owner or raw-ROM behavior. The model
checks its dependency on the actual typed item records and authenticates the
source ROM, source span and reader instructions.

A Wine model test passes 190 original reader prefixes, including full-u16
outside indices 256 and 65535. A separate E132 managed Wine test passes 194
raw/interpreter versus translated-managed full-state/clock prefixes, including
raw fallback for indices 31/256 and existing-owner composition for 55/65535.
All 31 projected records are read, coherent tampering is rejected without
replacing the active owner, and all 102 E131 resource files remain identical.
Evidence: `e131-6e84e0-source-contract-5824yqku/`,
`e131-6e84e0-model-wine-704fz9n3/`, and
`e132-6e84e0-runtime-wine-q_6h2m4p/` under `target/validation/units/`.
The production EUR Wine CLI creates, reuses and verifies E132 with 103
resources/104 files, retains the 102 E131 resource files and starts one managed
frame without reading this new owner (`e132-6e84e0-cli-wine-_al2e8me/`). The
one-frame startup does not establish ordinary reachability. Whole caller ABI,
global formatter-index domain, Linux, USA and native Windows remain open; no
performance measurements were made.

A later 600-frame EUR Wine observation reuses the retained normal Shop-to-Buy
input solely to observe the new E132 counter. The endpoint shows the Bronze Helm
purchase confirmation, but the new owner reports zero reads and no records in
that window (`e132-6e84e0-shop-ordinary-ca62vnkk/`). This is a bounded negative,
not evidence that ordinary use is impossible or a full-state pair for the new
resource. The original state, input, ROM and E132 dataset were protected.

Static EUR callback tracing narrows an ordinary-use lead without establishing
production use. The shop state dispatcher routes state `0x18` to installation
of callback `0x0806fb09`; that callback has a state `0x15` path containing a
new-owner reader. A separate menu callback routes cursor index 2 to state
`0x18` only in the four-entry variant; in the three-entry variant that index
routes to `0x28`. This is a conditional source path, not proof that all
selections reach the reader. The retained normal-input prefix shows the
three-entry **Buy / Sell / Leave** menu at frame 235, so it does not identify a
usable four-entry scene. The frame-210 and frame-340 captures show the shop
interior and Buy inventory respectively; all three prefixes report zero new
owner reads. No new game input was introduced. Evidence under
`target/validation/units/`: `e132-6e84e0-dispatcher-candidates-3tiuvo_3/`,
`e132-6e84e0-dispatcher-window-vjo29ugi/`,
`e132-6e84e0-state-p_845270/`, `e132-6e84e0-shop-root-cbitrkgd/`,
`e132-6e84e0-shop-choices-09zvat6w/`, and
`e132-6e84e0-shop-menu-o2glsvir/`, `e132-6e84e0-shop-menu2-mk5srw4e/`,
and `e132-6e84e0-shop-menu3-npkk8ypf/`.
At that point, the four-entry menu label and its ordinary execution were not
yet observed; the IN-08 continuation below supplies a scoped positive case.

The user-supplied advanced EUR cartridge save is byte-identical to the earlier
USA source. With isolated normal inputs, EUR File No. 2 reaches Sprohm and
shows **Buy / Sell / Trade Items / Leave**; the menu checkpoint is
`e132-trade-eur-menu-jtn43ivm/` and its earlier route units are retained.
A subsequent EUR Wine CLI diagnostic selects Trade Items and ends at “All out
today, come back later”, with zero new-owner reads. The CLI exited zero and
the runner checked its protected inputs, but the validation unit itself is
**FAIL**, because a generated `.input` remained in disposable scratch; its
work and output are retained at `e132-trade-eur-observe-z6roe6x6/`. This is a
bounded diagnostic, not a passing scene pair or proof of ordinary owner use.
Static EUR disassembly at `e132-trade-check-zkbmyo_f/` shows that function
`0x080d022c` counts nonzero halfwords in five slots at `0x02001f30..0x02001f3a`.
At that checkpoint, a stocked scene and its full native/raw pair remained open;
the later IN-08 observation below supplies a separate positive case.

A source-linked stock screen inspected six EUR snapshot payloads without guest
execution (`e132-trade-screen-9cm6nns2/`). All five stock slots were zero in
those snapshots, but IN-08 had event flags `0x3a` and `0x31a` set, and `0x3d`
clear. The EUR shop state `0x50` tests `0x3d` first, then calls the stock
producer at `0x080d01e8` when both `0x3a` and `0x31a` are set, clearing
`0x3a` afterwards. The scoped direct-BL and aligned-pointer scan found one
candidate caller, `0x0806b2d8` (`e132-trade-producer-candidates-c3t6hmo8/`);
this does not exclude indirect or unaligned references. The read-only snapshot
screen checks wrapper preview and core hashes plus the postcard CPU/EWRAM prefix,
not full machine deserialization or BIOS binding.

From the existing EUR IN-08 state, ordinary map inputs reached Sprohm. The
shop announced new trade items, and the four-entry menu selected Trade Items.
The actual production Wine CLI then displayed five items and recorded 10 new
owner bus reads, including five byte01 and ten value02 bytes across a nonzero
record mask during 600 frames (`e132-in08-observe-zhv66qtp/`). This proves a
scoped positive CLI observation; the save's earlier ancestry is unknown.
A 600-frame Wine native raw-versus-managed pair from the same state and input
passes full serialized state and clock, images, OAM, dispatch, and five audio
streams; the new scene gate confirms 10 owner reads, five byte01 bytes and ten
value02 bytes (`e132-in08-positive-pair-s1u33fng/`). The byte00 field was not
read in this scene. Linux, USA, native Windows, global caller coverage and
verified pre-save cheat-free ancestry remain open.

A separate EUR Wine lifecycle test copies the E132 dataset into an isolated
temporary directory, activates it and then makes those copied files unavailable.
A failed reactivation leaves the existing owner and machine state intact. Slot
load/Undo, cartridge-backup restore and restart retain the same owner; typed
reads before and after the lifecycle still return the authenticated bytes when
the corresponding ROM bytes in the temporary machine are altered. The ROM is
restored in memory before save identity checks, and the real ROM and dataset
are protected. Evidence: `e132-lifecycle-wine-6k2_x7_1/`. The first test
`e132-lifecycle-wine-4mny_y1a/` failed because it left the temporary ROM altered
during backup identity verification; diagnostics are retained. This is a
targeted lifecycle proof, not full save/rollback or platform coverage.

### Ordinary byte00 reachability investigation

The two `0x08016196`/`0x080161a4` byte00 reads are in one formatter case,
selected by argument 1 at dispatcher `0x08015e9c`; the earlier `0x08019f02`
reader consumes byte01. An extended text command `40 67 01` supplies that
selector through `0x08015410`. The compact opcode `81 01` maps to the same
command via `0x0801448c`/`0x08014544`. A separate formatter entry at
`0x08016414` receives the selector in its first argument; bounded Thumb BL and
aligned-pointer scanning finds two candidate callers, `0x08012950` and
`0x08015882`, whose examined instructions take the argument from a live text
byte. Indirect references and other dynamic producers remain open.

A protected EUR Wine static screen checked the E132 manifest-bound
`text-catalogs.json`, `script-text.json` and `short-texts.json`: among 58,045
programs and 16,635 expanded strings, no extended `67 [1]`, compact `81 [1]`
or expanded string `40 67 01` occurred. Compact `81 [0]` occurred 15 times.
The earlier IN-08 Trade Items pair reads byte01 and value02 but no byte00.
Select in that scene is linked to item-help text, yet no source-backed byte00
trigger has been established; it was not replayed. These results apply only to
the declared projections: generated RAM text, other sources, direct arguments
and global reachability remain unproved. Evidence under `target/validation/units/`:
`e132-byte00-dispatch-x_kvdhlr/`, `e132-byte00-callers-46bhd9gj/`,
`e132-byte00-compact-81n7kxzq/`, `e132-byte00-direct-5qdyz2e1/`,
`e132-byte00-direct-refs-i3y2fh32/`, `e132-byte00-producers-uvjzdkyv/` and
`e132-byte00-textscan-78suaoix/`. New Linux, USA and native Windows checks
remain pending; no performance measurements.

Wine `e158-byte00-dispatch-refs-wine-1quaoj7v` scans aligned Thumb BL
candidates in EUR ROM `08000000..08150000` and aligned words across the ROM
for dispatcher `08015e9c/9d`. It finds only direct BL candidates `0801541e`
and `080164f6`, and no aligned pointer words. The retained caller windows
show the first obtains `r1` from byte +2 of a live text pointer; the second
forwards its first argument, itself loaded from text at its known callers.
This narrows the examined direct-call routes but does not establish actual
execution or exclude computed/indirect calls, generated text, other code
ranges or unaligned pointers. Linux, USA and native Windows remain pending;
no performance measurement.

Wine `e158-byte00-buffer-helpers-dis-wine-8bksdmpz` inspects the RAM text
substitution path at `08015846..5c`. It invokes `08019e94` or `0801738c`
with `SP+10` as destination, saves the old text pointer and returns to the
parser with that RAM buffer. Helper `0801738c` calls the short-string selector
`08016648`, then the expansion/copy routine `08019d98`; for entries in the
already authenticated short catalog, the earlier expanded-string screen
found no literal `40 67 01`. This is conditional on that catalog and does
not bound the selector globally. Helper `08019e94` clears the output then
calls a live indexed callback from table `371158`; its output, valid index
domain and later parser reachability remain open. Original parser jump-table
inspection maps command bytes `25`, `72` and `67` to the two substitutions
and formatter path respectively. No generated output or ordinary byte00 use
is claimed from these static observations. Linux, USA and native Windows
remain pending; no performance measurement.

Wine `e158-byte00-substitution-screen-wine-t03ndh68` screens the same
authenticated declared text projections for command units with opcode `25`.
It finds 2,333 units with one-byte operands covering 75 candidate values; no
`40 25` byte pattern appears in the screened expanded strings. The words at
`371158 + 4*operand` are zero for candidates 19, 85, 86 and 135, and nonzero
for 71 others. These are source candidates and literal table words, not proof
that those programs reach this parser or safely invoke those entries. The
scan does not cover generated RAM text or other resources. Callback outputs,
ordinary byte00 reachability, Linux, USA and native Windows remain open; no
performance measurement.

The same 75 candidate words are now managed by the EUR e160 text catalog;
the Wine test verifies their source reads only up to the original dispatch
prefix. This does not establish callback output or the byte00 trigger.
[Source and limits](rom_data_text.md#european-text-substitution-callback-candidates).

Wine `e158-byte00-ram-source-literals-wine-rl7cunl4` scans exact aligned
`02001f1c` literal words and Thumb PC-relative loads in `08000000..08150000`,
finding seven candidate load sites. The bounded disassembly
`e158-byte00-ram-source-dis-wine-1o2klth5` shows that, at `0812dc7c` and
`0812e198`, `08016648(2)` supplies a short-string source and `08019d98`
writes its expansion to `02001f1c`; the following `08145230` CpuSet calls
use that buffer as source for ten halfwords copied to a live RAM destination.
The `08019eb8` callback later passes the same address as a source to
`08019d98` when selected through table `371158`. Other literal loads include
address forwarding and source use. These are conditional static paths: they
do not prove the buffer's contents at callback time, writer exclusivity,
callback invocation or ordinary byte00 use. Address arithmetic, mirrors,
indirect pointers, other code ranges and unaligned literals remain outside
the scan. Linux, USA and native Windows remain pending; no performance
measurement.

Wine `e158-byte00-ram-forward-dis-wine-ds4kthpq` resolves the candidate
`0812e464`: its caller passes `02001f1c` as the second argument. The routine
examines halfword-aligned `40 73` padding at live context+`312`, copies the
remaining conditional segment to stack scratch, trims trailing zero/`40 73`
pairs, then uses `08145230` CpuSet to copy ten halfwords from scratch into
the passed destination. Thus this is another conditional writer of the
callback buffer, sourcing a live RAM field rather than exclusively the
short-string catalog. It does not establish the field's producer, allowed
contents, invocation order, callback use or a `40 67 01` occurrence in
ordinary execution. Aliases and other writers remain open; Linux, USA and
native Windows remain pending. No performance measurement.

Wine `e158-byte00-field-producers-dis-wine-74fsrd3b` and
`e158-byte00-field-input-dis-wine-dj84lsa9` identify a conditional input
path for live context+`312`: original `0812e6b4` obtains a two-byte code
from `0812f15c`, writes its high and low bytes to the selected field position,
and may restore the prior field after a length check. A separate path writes
`40 73` padding. The previously authenticated name-keyboard contract describes
three six-row pages and their navigation widths.

Wine `e158-byte00-keyboard-domain-wine-hlejcxyw` checks the 163 cells within
those declared widths: their only values below `8000` are three `4073` space
codes, and no two consecutively selected two-byte codes contain `40 67 01`.
Consequently the target sequence is absent from a field made exclusively
from such valid selections. This conditional result does not authenticate
initial/saved field bytes, other writers, invalid selectors, field aliases,
callback invocation or ordinary byte00 reachability. Linux, USA and native
Windows remain pending; no performance measurement.

Wine `e158-byte00-field-init-dis-wine-tdombygl` identifies two conditional
initialization branches of the same field at context+`312` in the handler
starting at `0812dbe0`. When its state halfword is `0100`, the branch at
`0812dc76` uses `08016648(2)` if context+`6` is nonzero, or `08016828(0)`
if it is zero. Both expand the selected string with `08019d98` and copy ten
halfwords to the field. Wine `e158-byte00-field-selectors-dis-wine-y865vpe4`
shows `08016828` selects one of five ROM pointer-table bases according to
live byte `02001f6e`, falling back to the default base for other values, and
indexes that table with its argument. Thus the zero-context branch is a
distinct localized source that must be checked independently; these static
windows do not establish the selected contents, actual state transitions,
callback invocation or ordinary byte00 use. Other initialization paths and
saved or aliased contents remain open. Linux, USA and native Windows remain
pending; no performance measurement.

Wine `e158-byte00-field-copy-dis-wine-wvq_b39w` inspects the original
`08019d98` expansion: an initial `01` expands each following nonzero byte to
`80` plus that byte minus one; the other path copies low bytes singly and
high-bit bytes in pairs, then writes a zero terminator. Wine
`e158-byte00-field-localized-screen-wine-dgzrlx3q` authenticates the EUR ROM,
reads entry zero at each of the five `08016828` table bases and applies that
observed grammar. All five entries use the `01` format, produce 11–17 bytes
including the terminator, and contain no `40 67 01` within those generated
bytes. Other language-byte values use the default table. The ten-halfword
copy includes bytes after the terminator, which this screen does not bound;
prior buffer contents, subsequent field modifications, callback execution and
ordinary byte00 reachability remain unproved. This is a conditional static
source result, not a gameplay observation. Linux, USA and native Windows
remain pending; no performance measurement.

A conditional zero-barrier argument narrows the trailing-byte concern for the
`08016828(0)` branch. Wine `e158-byte00-field-zero-barrier-wine-m0m6rtgn`
checks the five authenticated expansions: each begins with `80`, consists
of two-byte `80 xx` units and has its terminator at an even offset at most
16. If the field is unchanged between the initial copy and `0812e464`, its
first pair is not `40 73`, so the routine copies the first nine halfwords,
including that terminator, to scratch. Its trailing cleanup can only replace
bytes with zero. A subsequent callback through `08019eb8` calls `08019d98`,
which copies the `80 xx` pairs and stops at that aligned terminator. Thus
arbitrary copied bytes after the terminator cannot reach that callback's
output on this exact, unmodified path. This combines checked source data and
examined original instructions; it is not a guest-execution proof. Any field
modification, alternate writer, aliases, different callback, execution order
or ordinary byte00 use remains open. Linux, USA and native Windows remain
pending; no performance measurement.

Wine `e158-byte00-candidate-callbacks-dis-wine-nxd4bals` inspects callback
candidate 28 (`0801a370`), corresponding to 374 opcode-25 candidate units
in the earlier declared-text screen. It selects between a live-byte-driven
`080d2588` path and `08016768`, then calls `08019d98` to expand the selected
string. On the latter path, a non-null live pointer supplies a ten-bit index;
the null-pointer fallback supplies a halfword index. Wine
`e158-byte00-callback28-selectors-dis-wine-6zw8vl88` shows `080d2588` also
conditionally returns a result of `08016768` or `08016828`, using live and
ROM-derived indices. The authenticated catalog owns 512 and 128 entries per
language for these selectors. Conditional on indices within those respective
catalogs, the earlier `e132-byte00-textscan-78suaoix` checked their expanded
strings and found no `40 67 01`. The original selectors do not enforce those
catalog limits here: a ten-bit or halfword index can exceed 511, and the
`080d2588` route's derived indices and live conditions are not globally
bounded. Opcode occurrences do not prove parser or callback execution. Other
callbacks, generated/indirect data, ordinary byte00 use, Linux, USA and native
Windows remain open; no performance measurement.

Wine `e158-byte00-callback28-event-join-wine-k7p3b_ey` bounds one of
`080d2588`'s paths more tightly. On its event-derived branch, the routine
uses the live byte at `02003c2a` to select one of 256 twelve-byte EUR event
rows, uses row byte 6 to select a 27-byte parameter record, then passes that
record's first byte to `08016828`. The Wine source join authenticates the
exact EUR ROM and both existing source contracts: all 256 event ordinals
select one of the 59 owned parameter indices, and every resulting first byte
is in `0..127`, within the 128-entry selector catalog. Combined with the
previous expanded-string screen, this conditional branch cannot produce
`40 67 01` from these catalog strings. This is not evidence of branch or
callback execution; the live-halfword branch, direct callback path, other
producers, modified sources, aliases and ordinary byte00 use remain open.
Linux, USA and native Windows remain pending; no performance measurement.

Wine `e158-byte00-active-id-literals-wine-c228ps17` scans aligned EUR ROM
literal words equal to `00003c28` and Thumb PC-relative loads in
`08000000..08150000`. The candidate windows are retained in
`e158-byte00-active-id-windows-wine-k0siw7ox`; this literal scan does not
cover alternative address construction, aliases or indirect stores. Wine
`e158-byte00-active-id-writers-dis-wine-tcle99g9` identifies two conditional
stores at `0803592a` and `080359d0` to the `02003c28` halfword. Each combines
a live low byte with bit 0 of a second live byte shifted by 8, so its stored
value is in `0..511` regardless of those byte values. A separate branch at
`0803594a` stores zero. If one of these is the last relevant store before
`080d2588` reads that halfword, the value fits the 512-entry `08016768`
catalog and its expanded strings exclude `40 67 01` under the existing
screen. Another original store, `0803d10a`, copies an unbounded live halfword
from an object at offset `20`; other inspected stores and the direct callback
branch remain to be bounded. These source paths do not establish live
execution, last-writer exclusivity, absence of mirrors or ordinary byte00 use.
Linux, USA and native Windows remain pending; no performance measurement.

Wine `e158-byte00-active-id-helper-dis-wine-_emiu3kp` inspects
`080d5538`, which can store a ten-bit value assembled from a live list
record into `02003c28`. When a selected record's ROM byte `45` is nonzero,
the helper writes mode 2 and returns that unsigned byte; otherwise it writes
mode 1 and returns the ten-bit value. An earlier zero return also exits the
helper. Wine `e158-byte00-active-id-preserve-dis-wine-kqba3yet` shows the
caller at `08033a54` rejects zero, tests the returned mode and routes mode 2
to `08033b12`, which stores the returned value as the active halfword. Thus,
conditional on the mode byte and returned register surviving intervening
calls and on no later write, this specific mode-2 store is in `1..255` and
fits the `08016768` catalog. The caller's mode-1 path instead writes the
ten-bit return to object+`20`; `0803d10a` may later copy such an object
field, but object identity, intervening mutations and live values are not
established. Wine `e158-byte00-active-id-callees-dis-wine-sy1sh_8p` inspects
the intervening original calls; it does not prove their complete indirect
memory effects or runtime order. Other writers, aliases, callback execution
and ordinary byte00 remain open. Linux, USA and native Windows remain pending;
no performance measurement.

Wine `e158-byte00-outside-catalog-screen-wine-fnub_9js` reads the literal
pointer words selected by `08016768` for all indices `512..1023` at each of
its five EUR roots. All 2,560 words lie outside the primary `08000000..08ffffff`
ROM window; this is an address classification, not a claim about guest bus
mapping or returned text. A separate Wine check
`e158-byte00-outside-id-candidates-wine-76wmjx5f` applies two necessary
ROM-byte conditions from the mode-1 `080d5538` path to these indices. Eight
indices pass: 515, 524, 531, 536, 553, 574, 607 and 646. These reads are
outside the 512-record authenticated mission extent; they do not establish
valid missions, list membership or executable paths. Wine
`e158-byte00-outside-candidate-pointers-wine-7vncx8y0` checks the five
literal pointer words for each of those eight candidates: none has high byte
`02` or `03`. Across all 2,560 words, one has each of those high bytes, but
neither belongs to this restricted candidate set. Address mirrors, BIOS,
other guest mappings, other writer paths, actual execution and parser behavior
remain unclassified. In particular these observations do not prove a global
absence of `40 67 01` or ordinary byte00 use. Linux, USA and native Windows
remain pending; no performance measurement.

A focused Sol consultation requested as `gpt-6.1-sol`/`xhigh`
(`/root/sol_byte00_list_producer`; effective settings not independently
reported) distinguished the `080d457c` record operation from a list insertion
in `080d3704`. Wine `e158-byte00-list-identity-dis-wine-4ajfe58a` and
`e158-byte00-list-producer-dis-wine-aizksk7l`, together with the retained
`target/rom-data-mission-records70/index-one-0d3710.txt`, show one insertion
path constructing a scratch record at `03002850`: its low ten ID bits come
from the `080d3704` loop ordinal, which runs from 1 through 511. After the
scratch record is prepared, the inspected path copies 16 bytes into an
available live record slot and links a node at the `020028c8` list head or
tail. Wine `e158-byte00-list-record-source-dis-wine-_13cqeec` and
`e158-byte00-list-source-origin-dis-wine-nm930x2k` retain intervening
windows. Conditional on the inspected path and scratch identity remaining
unchanged, that insertion cannot itself create any of the eight IDs above
511. This is not a global list invariant: `080d5538` calls `080d3704(0)`,
which skips the three conditional initializers, so pre-existing nodes,
other producers, save restoration, aliases and intervening effects remain
open. Separately, the inspected tail of `080d457c` unlinks an existing node
and appends it to the list tail; it does not establish the origin of that
node or its ID. No gameplay execution or ordinary byte00 use is proved.
Linux, USA and native Windows remain pending; no performance measurement.

Wine `e158-byte00-list-reset-dis-wine-oc803tkd` identifies `080d6934` as
a conditional reset of the 64 16-byte record slots at `020021c8`, 64 12-byte
node slots at `020025c8`, and the list-head word at `020028c8`, using the
previously classified zero-clear helper. A bounded direct Thumb BL scan
`e158-byte00-list-caller-scan-wine-9p3cag2u` finds one candidate call at
`0803153e`, whose surrounding original window is retained in
`e158-byte00-list-reset-caller-dis-wine-cy1tqrkx`. This establishes neither
when that path executes nor whether a later save restore or another writer
changes the cleared memory. The same scan finds `080d3c4c` as the only direct
candidate caller of `080d27fc`; that routine copies its live input record to
a list slot, and its examined caller is inside the loop-based producer above.
Indirect calls, alternative address construction and other ranges remain open.

A distinct insertion inside `080d4c4c` builds a scratch record from a live
index into root `71e0e0`, stride 38: its ID comes from the low ten bits of
record bytes 4..5 (`e158-byte00-list-second-source-dis-wine-1jq3_d11`,
`e158-byte00-list-storage-writers-dis-wine-rwpkftan`). Wine
`e158-byte00-world-id-domain-wine-m8am6hhs` authenticates the existing 31-row
world catalog and finds all 31 low-ten-bit IDs in `0..358`. Conditional on an
index in `0..30` and an unmodified scratch record, this insertion cannot
introduce an ID above 511. The examined function does not itself establish
that live-index bound, ordinary execution or exclusivity; other indices,
restore paths, callbacks, aliases and global byte00 reachability remain open.
`e158-byte00-list-storage-literals-wine-ygyq6pf2` retains a bounded literal
reference census; `e158-byte00-list-refresh-callees-dis-wine-zwt6r7cc`
shows that another refresh helper conditionally updates or removes existing
nodes rather than establishing a general reset. Linux, USA and native Windows
remain pending; no performance measurement.

Wine `e158-byte00-world-insert-callers-wine-d25kty3u` finds two candidate
direct Thumb BL calls to `080d4c4c` in `08000000..08150000`. The original
caller windows in `e158-byte00-world-insert-caller-dis-wine-a4_woxfy` show
both pass an unsigned byte from live `view+1d` as the third argument. Wine
`e158-byte00-world-byte-index-screen-wine-sli5ztgr` applies the original
root/stride/field arithmetic to all 256 byte values on the exact EUR ROM.
Indices `0..30` are the authenticated world records; among `31..255`, 75
positions produce low-ten-bit values above 511. None produces any of the eight
above-511 values satisfying the two necessary ROM conditions of the previously
examined `080d5538` mode-1 branch. Thus, conditional on these direct callers,
unchanged ROM and inserted record, and that exact subsequent helper path,
those eight candidates are not introduced by this byte-index source. Bytes
beyond row 30 are outside the world catalog: their arithmetic values do not
establish valid records or reachability. Indirect callers, other producers,
state mutations, save restoration, callback execution and ordinary byte00 use
remain open. Linux, USA and native Windows remain pending; no performance
measurement.

Wine `e158-byte00-view1d-store-scan-wine-93go4vih` scans Thumb immediate
`STRB` offset `1d` in `08030000..08050000`; its six instruction candidates,
examined in `e158-byte00-view1d-writers-dis-wine-hrbvrx_w`, copy byte `1b`
of a live view into byte `1d` on their respective paths. A matching bounded
scan for offset `1b` (`e158-byte00-view1b-store-scan-wine-kjoamsgi`) finds
six candidates. Their examined windows (`e158-byte00-view1b-writers-dis-wine-t_vqnwj1`)
show two zero stores, three stores of `(view+8c - 1) & 7f`, and one store of
the `0803784c` return. Wine `e158-byte00-view1b-helper-dis-wine-l4_ach_9`
shows that helper returns zero or a one-based index 1..30. Therefore these
specific writers produce `0..127`; this is conditional on the same live
view, last-writer order and no intervening mutation. It does not prove a
`0..30` bound: the existing fixed-ROM screen has 26 indices in `31..127`
whose arithmetic yields IDs above 511. The immediate-store scans do not
cover other code ranges, address arithmetic, indirect writes, aliases,
save restoration or guest execution. Other callbacks and ordinary byte00
use remain open. Linux, USA and native Windows remain pending; no performance
measurement.


Wine `e158-byte00-view8c-writers-dis-wine-ye3ufpha` examines candidate
writers of the byte used above: `08031a5a` stores zero, `08031ad6` stores
three, and `08031c5a` and `0804a6e6` store the return from
`080ccf00(0x80)`. The getter reads the byte at `02002030 + index`, hence
these two stores read live address `020020b0`; the nearby tests in the latter
path do not bound that stored value (`e158-byte00-view8c-source-dis-wine-acxbx3u4`).
The preceding address-add/store search is heuristic and bounded to
`08030000..08050000` (`e158-byte00-view8c-store-scan-wine-fxi1vl_f`).

A bounded scan of Thumb direct BL candidates to the generic byte setter
`080ccf18` finds 51 candidates in `08000000..08150000`, none with a literal
`movs r0, #0x80` in the preceding 48 bytes
(`e158-byte00-var80-setter-scan-wine-dl5g_k32`). This is not a complete
argument or writer analysis. One dynamic setter candidate at `080d35ce`
belongs to a loop whose index runs from 6 through 29 and passes index plus
`0x15`, yielding `0x1b..0x32`; its decrement does not write variable `0x80`
(`e158-byte00-var80-index-origin-dis-wine-7ic5mznx`). Other setter calls,
computed arguments, direct writes, restoration, aliases and actual execution
remain open. In particular, the value of variable `0x80` and ordinary
byte00 reachability remain unproved. Linux, USA and native Windows remain
pending; no performance measurement.


A focused Sol follow-up (`/root/sol_byte00_list_producer`, requested
`gpt-6.1-sol`/`xhigh`, effective settings unconfirmed) identified script
operands as a possible computed setter destination. Wine
`e158-byte00-script-setter-dis-wine-s_dg62yh` confirms both primary callback
`081269b8` and auxiliary callback `0800a2bc` assemble a little-endian index
from script bytes 1..2 and pass byte 3 to `080ccf18`. Their authenticated
command directories map them to primary opcode 27 and auxiliary opcode 3,
respectively. The protected Wine source join
`e158-byte00-script-var80-screen-wine-svjlcy7s` checks the existing 207
primary and 133 auxiliary physical program projections against the EUR ROM:
these contain zero primary opcode-27 instructions and zero auxiliary opcode-3
instructions. Consequently neither callback has a declared instruction in
those particular projections, including one targeting variable `0x80`.
This does not rule out entry at other offsets, other scripts, commands, direct
or bulk writes, restoration, aliases or live execution. Linux, USA and native
Windows remain pending; no performance measurement.


Wine `e158-byte00-all-setter-windows-wine-epy6ixhg` retains windows for the
51 bounded direct setter candidates. Two candidate callers, `080d49a8` and
`080d5990`, derive a mission-record address from a live ID and read two of
four key/mode/operand slots at offsets `12`, `16`, `1a` and `1e`. The key is
a little-endian halfword; modes 1, 2 and 3 can call `080ccf18` with key minus
`0x600`, so key `0x680` selects variable `0x80`. Their instruction windows
and two-iteration loops are retained in
`e158-byte00-dynamic-key-origins-wine-3b1ncdqm` and
`e158-byte00-mission-key-loop-wine-9xmjtx3w`.

The Wine screen `e158-byte00-mission-var80-screen-wine-jnkbjfyx` hashes the
complete 512-row EUR mission source and examines all four physical slots in
each row. Exactly 27 slots use key `0x680`; all are slot 0, mode 3, with
operands in `1..30`. On either examined mode-3 path, selecting one of these
slots writes its operand directly to variable `0x80`. If this is the last
relevant write and the same view subsequently copies the variable, the
previous `(view+8c - 1) & 7f` writer produces an index in `0..29`. This
conditional bound does not establish live selection or last-writer order.
The `080d5990` path can derive a ten-bit mission ID and does not locally
establish the authenticated `0..511` row bound; out-of-catalog data, other
writers, restoration, aliases and ordinary byte00 execution remain open.
Linux, USA and native Windows remain pending; no performance measurement.


Wine `e158-byte00-world-clear-callers-wine-d8jrfcjt` finds one direct Thumb
BL candidate to `080d6ae8` in `08000000..08150000`. At `0804a1d6`, the
caller builds its argument from six bits of a mission record; the adjacent
branch passes the same six-bit construction to `080d347c`
(`e158-byte00-world-clear-caller-wine-pdzm4ife`). The setter indices at
`080d6b0c` and `080d34d0` are the unsigned byte argument plus `0x14`
(`e158-byte00-dynamic-key-origins-wine-3b1ncdqm`). Thus these two specific
caller paths can select only variable indices `0x14..0x53`, excluding
`0x80`, regardless of the selected record bytes. This bounded direct-call
scan does not cover indirect callers, alternative entry points or direct
writes, and it proves no live execution. A separate bounded direct BL census
for `080d347c` finds this caller and two further candidates, `080d4b1a` and
`080d5af6` (`e158-byte00-world-init-callers-wine-17k0_b_u`). Both latter
callers require a key in `0x587..0x59e`, then pass `(key + 0x80) & 0xff`;
the helper adds `0x14`, so these specific paths select variable indices
`0x1b..0x32` and cannot target `0x80`
(`e158-byte00-world-init-guard-wine-q0h2f10_`). Indirect calls, alternate
entries and other stores remain open. Linux, USA and native Windows remain
pending; no performance measurement.


Wine `e158-byte00-var-0390-index-wine-s17tfsmr` shows the setter candidate
at `080d0390` is inside `080d0330`. For byte arguments `2..6`, its jump
table selects indices `0x0e..0x12`; for other arguments, it reaches the
getter/setter path with the caller's `r6` instead. The intermediate helper
`080d2728` saves and restores `r6`
(`e158-byte00-var-0390-callee-wine-l4kbmaue`). A bounded direct BL census
finds one candidate caller, `0806b184`
(`e158-byte00-var-0330-callers-wine-yubooxtq`). On the examined normal caller
path, its five-iteration loop leaves `r6` as `0x0839797c` or `0x00004bfc`
(`e158-byte00-var-0330-caller-wine-dce65adz`); the generic getter and setter
use only its low 16 bits. Therefore this caller's examined path cannot target
variable `0x80`, even for an argument outside `2..6`. Alternate entries,
indirect callers, intervening mutation and execution remain unproved.

The `080670be` setter candidate similarly receives an index selected as
`1`, `2` or `4` by the examined function, conditional on preservation of its
`r5` across intervening calls (`e158-byte00-var-670be-index-wine-st534xw1`).
Neither result establishes a complete writer inventory or an ordinary byte00
trigger. Bulk and direct writes, restores and aliases remain open. Linux, USA
and native Windows remain pending; no performance measurement.


Wine `e158-byte00-var80-literals-wine-nm187c_p` screens aligned literal words
in the EUR ROM and Thumb PC-relative loads in `08000000..08150000`. It finds
13 words equal to `020020b0` but no matching loads in that code range, no
aligned word equal to `02002030`, and five candidate loads of the offset
`00002030`. Two are the known getter/setter; the other three occur in
`0805ea16`, `0805eb78` and `0805f010`. Their local windows are retained in
`e158-byte00-var80-offset-context-wine-5w9di6ai`. For example, `0805ea16`
builds addresses from a live pointer read at `0200f42c` and calls `0805f15c`,
which writes two halfwords at offsets `2030 + 2*i` and `2034 + 2*i` from
that pointer. The live pointer and index domains are not established, so
this access cannot be excluded as an alias of `020020b0`. The literal census
is not a complete write search: alternative address arithmetic, pointers,
bulk copies, unaligned data, other instruction sets/ranges, save restores,
aliases and execution remain open. Linux, USA and native Windows remain
pending; no performance measurement.


A bounded Thumb literal-reference census for `0200f42c`
(`e158-byte00-var80-pointer-literals-wine-vy7c2gwa`) identifies the window
`0805e7e6..0805e7f0`, which requests `0x2038` bytes from `080239b0` and stores
the returned pointer to `0200f42c`
(`e158-byte00-var80-pointer-windows-wine-jaefvyhn`). The inspected wrapper
reads its allocator context from `0200f434`, while `0800719c` returns zero
on failure or an allocator result plus `0x0c`
(`e158-byte00-var80-pointer-allocator-wine-phfyxv23`). This establishes one
pointer initialization path, not the allocator's live address range or an
exclusive last writer. Allocation failure, pool metadata, other pointer
writers, stale values, aliases and save restoration remain open; no non-overlap
or execution claim follows. Linux, USA and native Windows remain pending; no
performance measurement.


Wine `e158-byte00-pool-context-literals-wine-cyganob6` finds a bounded
literal-reference candidate at `08023986`. Its original initialization
window (`e158-byte00-pool-init-wine-vsbrdslr`) supplies start `020159d8`
and size `02040000 - 020159d8` to `0800712c`, which initializes allocator
metadata there (`e158-byte00-pool-invariants-wine-i_i5iqa6`). Conditional on
that initialization, a successful `0x2038`-byte allocation entirely inside
that interval, intact metadata and an unchanged pointer, the object base lies
in `020159d8..0203dfc8`. For the `0805ea22` halfword stores and any eight-bit
loop index, Wine `e158-byte00-pool-overlap-wine-q9cpd9yg` bounds byte offsets
before mirroring to `17a08..401fb`. The runtime's EWRAM mask maps these to
`17a08..3ffff` or `00000..001fb`; neither includes offset `020b0`.

This excludes overlap only for that specific allocation and store path under
the stated assumptions. It does not prove those assumptions during ordinary
play or classify allocation failure, stale/restored pointers, other writers,
other memory mappings or the ordinary byte00 trigger. Linux, USA and native
Windows remain pending; no performance measurement.

### Conditional live event-selector sources for parameter records

Two EUR writers at `0x08034d20` and `0x080351b4` read the live halfword
`view+0xa4`, index the 12-byte event records and copy their byte06 to
`view+0xa8`; subsequent readers use that byte as the 27-byte parameter index.
The writers impose no local 256-row limit. A protected Wine static join pins
the original instructions and verifies the parameter byte of all 256
authenticated event rows: conditional on an event selector in `0..255`, the
result is exactly the existing 59-index set (`param27-conditional-writers-js3rbve5/`). This does not classify outside event rows or other view writers.

The original helper at `0x080d5290` has output kinds 0, 1, 2 and 3. Kind 0
returns zero; kind 2 returns an unsigned mission byte45; kind 3 combines bits
into an eight-bit value. Kind 1 may instead return a ten-bit live mission ID
when mission byte45 is zero. The caller at `0x08046960` first stores that
return to `view+0xa4`, but for kind 1 copies it to `view+0x20` and replaces
`view+0xa4` with event 211 before joining. The authenticated event 211 uses
parameter index 0, already owned. A static check of all 512 mission records
found 21 IDs above 255 satisfying the examined ROM-only type/byte45 filters;
actual list membership and other runtime conditions are not established. The
nonzero kind 2/3 paths retain their eight-bit selector to the local join.

These caller conclusions require the output scratch at `SP+0x40` not to alias
the view through RAM mirrors. For kind 0 or a zero kind 3 result, the caller
invokes further helpers before the join. The complete local body of
`0x080d57b4` writes at most 16 pointers
at the original `view+0x24..0x63` and modifies live list records; it calls
`0x080cce98`. The leaf at `0x08037418` writes `view+0x64/0x65`. The direct
body of `0x08045f2c` writes other view fields and calls several further helpers;
its nested effects and root/view identity remain unclassified. In those nested
windows, `0x080cce98`, `0x08036e90` and `0x08036eb4` are read-only leaves.
`0x08036cb4` writes `view+0` and `root+0xf3e`, then calls `0x0804e494`;
`0x08046390` calls `0x080463b0`, which writes several bytes and a halfword in
a root-relative slot, plus one byte in the following slot. The latter calls
`0x080471f8`, `0x0804db1c` and `0x08047164`; its root is reloaded after
calls, so the slot formulas alone do not prove object stability. The inspected
`0x0804e494` chain writes a 28-byte descriptor through a live pointer;
`0x0804db1c` writes a path through a live destination, with no demonstrated
path bound; `0x08047164` writes additional root-relative slot fields. The
`0x080471f8` body has no direct data store; its callee `0x080377bc` is also
a read-only leaf. Four candidate stores of the descriptor pointer call
`0x0800719c` with size `0x740`; a fifth derives it from another live context.
The helper requests `0x1d0` words from `0x08006f24` and returns its nonzero
result plus 12 bytes, or zero on failure. The latter selects an arena block
through `0x08006cec`. On normal return, a
nonzero selected header has a recorded size at least the requested `0x1d0`
words, provided header data stay stable and the output/stack writes do not
alias it. This does not prove arena validity, physical extent, free status,
non-aliasing, tree completeness or termination. The bounded search is not an
exhaustive writer inventory, and the initializer reaching this scene is
unproved. A static view of 32 possible graph rows found
90 active neighbor slots in rows 0..29, all pointing within 0..29; the eight
active slots in rows 30..31 contain values above 31. The scan does not prove
that the latter rows are graph records or that live start/target values are in
0..29. The 30-node projection, including its 90 opposite-direction links, was
already authenticated in the [world-node contract](rom_data_maps.md#world-node-record-source-projection).
It also does not establish predecessor termination, physical non-aliasing
through RAM mirrors or pointer stability. Thus no global selector cap, new
owned rows or ordinary reachability follows.

For the separate `0x080463b0` path, an examined six-byte live record supplies
an unsigned event index from one bit of byte02 and seven bits of byte03; the
path origin is `(byte02 & 31) - 1` modulo 256. The call is gated by a decoded
type of 2 or 4, but that alone does not bound the origin. A protected Wine
join verifies all 256 authenticated event rows and their referenced parameter
bytes: event 104 selects constant destination 0; events 106, 112 and 120
select live bytes at `0x02002cff`, `0x02002cdb` and `0x02002cf3`, respectively,
then subtract one modulo 256; the other 252 select the sentinel 255. This is
the source projection, not proof that all of those events reach the call or
that the live values are valid. Existing world-travel snapshots belong to a
different caller. A read-only projection of the same two retained snapshots
found no records with type 2 or 4 among the five candidates, so it gives no
positive evidence for this path. No snapshot was replayed or modified.

The original constructor entry `0x080d457c` takes a pointer to a live record
and reads the 10-bit mission ID from its first two bytes. A bounded Thumb BL
scan found one direct caller, `0x0806119e`. In the examined dispatcher, state
17 and the input bit at `0x03000002` lead to that call using the selected
record pointer from the menu context. A protected read of the previously
accepted 14-entry pub-list checkpoint found none of mission IDs 104, 106, 112
or 120. It was not replayed, and this negative says nothing about other pub
lists, saves, indirect calls or execution after a selection. A later read-only
inspection found that the retained DS-19 checkpoint has no valid list context;
the Cyril-town checkpoint also lacks one, and the pub-options checkpoint has
an empty context. The retained rumors checkpoint has 14 interpretable entries,
identical in order to the already examined pub-list projection. These states do
not supply a new positive candidate or prove that the rumors context is an
active quest list.

A further protected source join identifies two candidate constructors of those
six-byte records. The first selects an ordinal 1..30 and writes event 225 plus
that ordinal; none of events 226..255 has a parameter type of 2 or 4 in the
authenticated 256-event projection. The second follows a mission with
`mission.byte02 & 7 == 1` through `mission.byte45`, the event row and its
parameter. Across 512 authenticated mission rows, four meet that ROM-only
criterion and select types 2/4: mission/event 104, 106, 112 and 120. Runtime
mission eligibility, other producers, later record changes and indirect calls
remain open. The producer's origin uses the event's byte00 and the live getter;
it is distinct from the destination selector in the parameter.

The four cases depend on five one-based live world-location bytes at ordinals
2, 3, 5, 6 and 16. In the two retained Giza snapshots, ordinals 2 and 3 are
enabled and have node selectors in 1..30; ordinals 5, 6 and 16 are disabled
and have selector 0. This is a read-only observation of those two states, not a
proof of those missions running or a global range. The previously documented
world-location reader uses byte03 of a 12-byte save record and checks its
byte01 enabled bit; the producer's getter reads the byte directly and does not
itself enforce that flag or a 1..30 range. The absolute RAM records coincide
with the `save+0x224` consumer in those snapshots, not necessarily in every
state.

For placement writes, `0x08031444` stores the low byte of its second argument
plus one at `save+0xb3+12*index`; it imposes no local index or value bound.
A bounded Thumb BL search found four direct calls, with region/node pairs
8/20, 2/18, 1/28 and 30/9. Initializer `0x08031488` also zeros that byte for
all 30 rows when invoked with zero, before two of those calls. Another writer,
`0x08034020`, reloads the view and stores its byte `+0x1a` using a region index
from view `+0x8c`. The previously authenticated cursor helper `0x080375f8`
returns 0 or 1..30 on normal return and its examined caller writes that result
to view `+0x1a`. This only constrains that producer: other writers, save loads,
root/view stability and the conditional helper call between the check and the
`0x08034020` store are still open. In particular, the checked nonzero value
is read again after that call. These are not a global 1..30 invariant or proof
that any of the four missions runs.

The bounded reference scan found one direct
Thumb BL candidate to the helper, not a proof against indirect calls. Evidence:
`param27-writers-541cg0s5/`, `param27-event-id-writers-pjywz1nj/`,
`param27-helper-018bboaf/`, `param27-helper-caller-0nf9a49k/`,
`param27-caller-flow-8j_cycwm/`, `param27-helper-audit-yokwurma/`,
`param27-helper-refs-_jjl0u0z/`, `param27-zero-callees-dfkkpeh8/`,
`param27-zero-tail-mxvvfwd8/`, `param27-nested-effects-7lnjv3mo/`,
`param27-nested-tail-07i6btyo/`, `param27-transitive-55sms0pp/`,
`param27-pointer-callee-zmn946lo/`, `param27-pointer-stores-ly1pb883/`,
`param27-pointer-init-qq_9fyre/`, `param27-pointer-helper-rdoh3hcc/`,
`param27-pointer-helper-inner-i6t2mw81/`,
`param27-graph-first30-yjh8l5ml/`, `param27-arena-select-retry-czaqq1ca/`,
`param27-event-target-join-4wtrz1ss/`, `param27-retained-context-l3xag_2z/`,
`param27-live-literals-chvkr18b/`, `param27-live-producers-a2x2_mze/`,
`param27-mission-producer-join-retry-zbsuv7dk/`, `param27-event-types-r9_7r79c/`
`param27-live-location-snapshots-z7m9qhd5/`,
`param27-placement-literals-qneecjg8/`, `param27-placement-heuristic-4zej9q4x/`,
`param27-placement-writers-4rbvjzmc/`, `param27-placement-callers-vjq635n9/`,
`param27-placement-contract-f2wuxi8g/`, `param27-placement-intervening-21dea3in/`
`param27-placement-intervening-inner-8d_phfu5/`,
`param27-mission-entry-retry-7cwx844a/` and
`param27-mission-route-retry-sbupsq5k/`, `param27-ds19-list-0p9do6w0/`,
`param27-retained-pub-lists-q9bens5q/` and `param27-pub-list-compare-m1p_8lhy/`
under `target/validation/units/`. The first graph audit `param27-graph-domain-ub05xwlh/` failed its own opcode assertion
because its script used the preceding instruction address; the corrected
`param27-graph-domain-fixed-i3uyqxp5/` passed. The first arena selection launch
`param27-arena-select-30hzy25i/` was refused because a shared Wine lease was
held; the retry passed after it was released. The first mission join
`param27-mission-producer-join-il3agjv8/` failed because its script contained a
truncated expected event hash; the corrected retry passed. The first mission
entry launch `param27-mission-entry-zbtg0hxm/` was refused while another Wine
lease was active; the retry ran after release. The first route audit
`param27-mission-route-u87u2ufq/` failed an instruction-address assertion;
the corrected retry passed. Wine static analysis and read-only snapshot
projection only;
Linux, USA and native Windows remain pending, with no performance measurements.

## Battle task phase thresholds at 37101c

The EUR task at `080131b8` loads a signed live phase and reads a byte at
`37101c + phase`, comparing it with the old counter after storing its
increment. Only after the comparison does an advancing phase above two wrap to
zero. Thus the three phase-0..2 bytes are a conditional source fragment, not a
prelookup guest cap. Their bytes happen to match the older `371064` threshold
fragment, but their physical source and consumer remain independent. The original
reader was disassembled in `e148-battle-37101d-dis-wine-hykbr3_9`; one retained
EUR battle audit observed phase-1 and phase-2 reads
(`e145-battle-residue-wine-3pq4rwye`). E148-d147 serves these bytes through the
existing task-parameter resource while preserving older dataset parsing. Wine
checks all poisoned source bytes, mixed boundaries and ten original-prefix cases,
including signed phases -1 and 3. Three interpreter/native-dispatch raw/managed
battle frames match full states and clocks with three typed requests and no raw
source reads per arm (`e148-battle-phase-wine-vu2q576j`). Production Wine CLI
create, no-write reuse, verification and one-frame startup pass
(`e148-battle-phase-cli-wine-6yxh8kcc`); 102 other files match E147. Ordinary
phase 0, other consumers, per-read native attribution, frontend UI, Linux, USA
and native Windows remain open. No performance was measured.


## Observed vertical correction indices 8 and 9

An ordinary EUR Llednar battle reads indices 8 and 9 of the signed correction
table through `080264f6` (`e150-llednar-residue-wine-ek23m5tm`). Original
code shifts the live task byte right before the lookup, so each index has two
byte aliases; this does not limit the original table's full index domain.
E151-d150 extends the existing `gameplay.observed-task-parameters` fragment by
four source bytes at `394e1c..20`, retaining the E150 projection and accepting
the older four-row representation. Correction-use accounting remains separate
from the battle phase bits. Wine unit `e151-vertical-extension-wine-92o14x87`
checks poisoned bytes, mixed-width boundaries, four original prefix cases and
three ordinary frames with equal raw/managed states and clocks in interpreter
and native-dispatch paths. Each arm records three typed requests and zero raw
reads of the extension. The scope does not prove all task values or consumers,
and per-read native attribution, frontend UI, Linux, USA and native Windows
remain pending. No performance measurement.

Production Wine CLI `e151-vertical-cli-wine-_w2bvosq` passes create, no-write
reuse, verification and one-frame managed startup, with 102 other resource
files identical to E150. Startup reports two correction source bytes used;
the counter aggregates the correction owner.


## Conditional dialogue draw sequence at 370ffc

Original EUR routine `08013130` increments task+`38` and uses the old signed
byte to read from `370ffc`; only after drawing does it mask the new byte by
`1f`. The post-mask continuation therefore has 32 conditional entries, but
the first lookup and external writers are not capped. A Llednar dialogue
observed indices 12..14 (`e153-llednar-dialogue-residue-wine-g51e3yzn`), and
the original reader is documented in `e153-dialogue-source-dis-wine-sro_6w4u`.
E154-d153 serves the 32-byte `370ffc..37101c` fragment through the existing
task-parameter resource, retaining older dataset parsing and the separately
owned adjacent `37101c` threshold. Wine `e154-dialogue-sequence-wine-397wfb6_`
validates all poisoned bytes, mixed boundaries including the `370`/`371` page
crossing and adjacent owner, five original prefix cases including -1 and 32,
and three ordinary interpreter/native-dispatch raw/managed frames with equal
states and clocks. Each arm records three typed requests and no raw reads of
the fragment. Initial values, other writers/consumers/scenes, per-read native
attribution, frontend UI, Linux, USA and native Windows remain open. No
performance measurement.

Production Wine CLI `e154-dialogue-sequence-cli-wine-huydule1` passes create,
no-write reuse, verification and one-frame managed startup, reporting one
draw-sequence source byte; 102 unrelated resource files match E153.

## E176 European constructor template at 14d1f0

The EUR original has a 64-byte initial template at `14d1f0..14d230`. The
constructor beginning at `08010a28` loads its address at `08010a8e` and invokes
the initialized IWRAM copy helper for exactly 64 bytes at `08010ab4`.
`e176-constructor64-source-n33tj6pd` authenticates this source and instruction
window and verifies that no preceding resource owns the span. The E172 Red
Spring address inventory observed all 16 source words, but does not establish
which dynamic caller made those reads.

EUR E176-d175 publishes `engine.constructor-template64` as 16 little-endian
words without assigning unproved field meanings. Guest reads are overlaid from
the authenticated dataset; allocation, copying and later live-record writes
remain the original guest's work. Wine `e176-constructor64-wine-nibv6hif`
preserves the previous 116 resource files and records, tests altered source,
mirrored and boundary reads, and compares the original interpreter and
compiled copy prefix including complete state and guest clock.

In Wine `e176-constructor64-scene-wine-2efs1kas`, the recorded 600-frame Red
Spring action reads 256 managed source bytes while all 64 backing ROM bytes
are inverted on every managed frame. Complete state, clock, central/wide
video, OAM, dispatch and audio match at every frame. Production Wine CLI
`e176-constructor64-cli-wine-0qyhd6ao` creates, reuses and verifies 118 files
matching the tested dataset. This proves the selected scene uses the managed
source, not the identity of its caller or the complete
set of consumers. The other 3,856 bytes of the E172 sample outside E173–E176
still require classification. Linux, USA and native Windows remain pending;
no performance measurement was performed.

## E192 linked-record callback tables

EUR E192-d191 extends `gameplay.linked-records4` with three original Thumb
callback partitions at `3ad638..3ad6ac`, `3ad6ac..3ad72c` and
`3ad72c..3ad7e4`: 29, 32 and 46 words, respectively. The next independently
rooted table at `3ad7e4` has a different 12-byte record structure. The physical
partitions do not bound guest indices: the original index calculation and
callback execution remain in guest code, and reads outside the owned ranges
continue through their existing owners or the ROM. The source data preserves
encoded addresses and Thumb bits.

Source `e192-callback-source-vgus1zn1` authenticates the 428 bytes, selected
readers and successor; 16 bytes were observed as unowned in E172. Wine
`e192-callback-trace-wine-i99518dm` observes one reader for each table through
interpreter fallback. Wine `e192-callback-wine-rg_ejxyn` preserves the previous
records4 fields and 121 other resources, rejects coherent file/hash edits,
checks altered backing bytes and mirrored/mixed boundaries, and compares three
original interpreter/separately compiled load-and-branch entries with matching
full state and guest clock.

Wine `e192-callback-scene-wine-ditx_b0y` compares the recorded 600-frame Red
Spring action while all 428 backing bytes are altered in the managed machine.
All three tables are read from the resource; full state, guest clock,
central/wide video, OAM, dispatch and audio match every frame. Wine
`e192-callback-cli-wine-yzo92bp7` creates, reuses and verifies 123 files matching
the tested generation. The reader and scene logs each contain a D-Bus
`pending != NULL` assertion before the tests complete successfully; its cause
was not established by these checks. Other paths and consumers, revision-pinned
records4 fixtures, Linux, USA and native Windows remain open. No performance
measurements were made.

## E193 action-callback records

EUR E193-d192 extends `gameplay.linked-records4` with 93 original 12-byte
records at `3ad7e4..3adc40`. Each record retains a Thumb callback and two
original 32-bit words. The [amount calculation](#effect-amounts-and-unit-writes-eur)
reads the low bytes of those words as an effect class and a signed multiplier.
The stored words remain lossless. The
next independently rooted data begins at `3adc40`. The bounded physical
partition does not impose a guest index limit: the original reader, selection
and callback execution remain guest code, with reads outside the partition
continuing through their existing owners or the ROM.

Source `e193-action-source-2po3wuk9` authenticates all 1,116 bytes, selected
readers and the distinct successor. Six bytes were sampled as unowned in E172.
Wine `e193-action-trace-wine-fqhwgje1` observes the original callback read at
`0813752e` and the byte read at `08137610`, both through interpreter fallback.
Wine `e193-action-wine-jcz5bcc5` preserves previous records4 fields and 121
other resources, rejects coherent file/hash edits, checks altered backing bytes
and mirrored/mixed boundaries, and compares the two original interpreter and
separately compiled readers, including the callback branch, with full state and
guest clock equal.

Wine `e193-action-scene-wine-vys970r2` compares the recorded 600-frame Red
Spring action with all 1,116 backing bytes altered in the managed machine.
The scene reads each of the three fields from the resource; full state, guest
clock, central/wide video, OAM, dispatch and audio match every frame. Wine
`e193-action-cli-wine-5zlmal_2` creates, reuses and verifies 123 files matching
the tested generation. Reader and scene logs contain D-Bus pending-call
assertions before the successful tests finish; their cause remains unestablished.
Other paths and consumers, older revision-pinned records4 fixtures, Linux, USA
and native Windows remain open. No performance measurements were made.

## E214 European signed task lookup projection

E206-d205 extends `gameplay.observed-task-parameters` with four signed bytes at
`371020..371024`. This is a physical projection of an original byte-indexed
lookup, not a claim that the guest table or its valid index domain ends there.
The original readers at `08012414`, `0801283e` and `08012fe4` fetch a byte
using a live unsigned byte index and sign-extend it; the reader at `08012834`
adds the signed value to a task halfword. Extraction authenticates those reader
windows and their literals as well as the four source bytes, whose SHA-256 is
`108926562b2303b9fffdfaa34f5aeeaf701a785231d1de42a2c9d5948fc6bc3e`.

Wine `e214-signed-wine-qo5za07r` verifies the four source bytes, mixed and
mirrored boundaries, source authentication, owner retention and 122 unchanged
resources. It compares 12 indices in both original interpreter and generated
instruction dispatch at `08012834`, including the maximum byte index 255.
Indices outside the new projection continue into existing tilemap, task-cycle,
phase and indexed-graphics owners or raw ROM as appropriate; no guest index cap
is added. Generated dispatch can fall back to interpretation. Earlier linear
reader-window evidence `bounded-range-nearby-root-windows-7zra4rc1` contains
a D-Bus assertion; it is source inspection, not the behavioral proof.

Wine `e214-home-scene-wine-aj4omulx` matches full state, guest clock, video,
OAM, dispatch and five nonempty audio streams across 600 recorded European home
frames while the four source bytes in the managed ROM backing are altered. The
owner serves three aggregate byte reads across indices 1 and 2. The scene's
address-only evidence does not establish the executing PCs. Wine production
CLI `e214-signed-cli-wine-yozdoyrs` passes create, reuse and verify with 124
files matching the tested dataset. Wine servers drained, and the local overlay
avoided the previously observed D-Bus assertion in these new tests.

Static reconciliation `e214-home-residual-jd33pjgk` leaves 2,108 of E207's
8,544 originally unowned sampled bytes outside E206 source ownership. None of
those remaining sample bytes is at or above `300000`; this is a statement about
that recorded sample, not the complete ROM or a classification of the lower
bytes. Other indices, readers, scenes, real-BIOS and UI save/Load paths remain
open; Linux, USA and native Windows are deferred. No performance comparison was
performed.

## E219 European indexed word lookup

EUR E210-d209 publishes `gameplay.indexed-words-3959a4`, 30 physical
little-endian words at `3959a4..395a1c` (120 bytes). Original readers including
`08036e04`, `080385ec`, `0803887c`, `0803a5d6` and `0803c4a8` root the
lookup, apply a four-byte stride and load a byte. An independent original
reader at `0803e8de` roots the distinct structure at `395a1c`; the physical
projection does not impose a limit on guest indices. Reads outside it continue
through existing owners or raw ROM. The [event 170 check](#how-battles-select-event-170-eur)
uses low byte 8 for a location-dependent override. Other value meanings and
the full guest index domain remain open. Exact EUR source and reader fingerprints, including the
independent successor, are required, and the new span is disjoint from prior
owners.

Wine `e219-indexed-words-wine-hdglegnr` checks all 120 source bytes and all
124 previous resources, coherent edits, altered backing with mixed and mirrored
boundaries, DMA/CpuSet/CpuFastSet and snapshot-owner retention. It compares 32
original interpreter and generated instruction-reader cases, including indices
outside the projection. Wine `e219-llednar-words-wine-des5bafu` compares 600
retained European battle frames with the managed ROM backing altered; the
resource serves the byte at record 29 and full state, guest clock, video, OAM,
dispatch and five nonempty audio streams match every frame. The earlier save's
ancestry is unknown; no new cheat or state forcing was used in this continuation.

Wine production CLI `e219-indexed-words-cli-wine-snb6pezg` creates, reuses and
verifies all 126 files against the tested dataset. Static reconciliation
`e219-llednar-residual-v236zapk` leaves 3,831 of the E215 sampled bytes outside
E210 ownership, including three at or above `300000`. The audit identifies
addresses, not executing PCs, and does not describe other scenes. Other readers,
index domains, meanings, real-BIOS, UI save/Load, Linux, USA and native Windows
remain open. The Wine server drained and the local Bluetooth overlay avoided
the known assertion; no performance comparisons were performed.

## E302 European Firaga scene ROM-read inventory

The retained European Stin-target checkpoint and its recorded six-frame A
confirmation followed by 600 neutral frames provide a battle continuation
distinct from the previously inventoried Llednar action. The checkpoint and
input plan match the earlier `e130-battle-stin-cast-z26ex8v8` evidence; the
source save's earlier history is unknown. No new cheat or forced state change
was applied in this continuation.

Wine `e302-firaga-scene-audit-wine-fxu8xxli` compares the original and E248-d247
managed machines for all 606 frames. Complete state, guest clock, video, OAM,
dispatch and five nonempty audio streams match at every frame. The audit records
234,386 distinct physical ROM bytes observed by the selected bus and host
readers; 8,283 of them lie outside declared E248 source spans, including 868
below `300000` and 7,415 at or above it. All 8,283 occur in bus observations;
2,182 also occur in SpritePeek observations. These counts describe unique
addresses, not bytes independently attributable to each reader.

The inventory is address-only: unowned observations may include code support,
and neither executing instruction sites nor asset boundaries are established.
Interpreter fetches, folded constants, unselected host readers and other scenes
are outside its coverage. The protected checkpoint, ROM, native library, build
inputs and dataset were retained unchanged; Wine drained and the local overlay
avoided the known D-Bus assertion. Attribution and integration of genuine
remaining data, broader gameplay, Linux, USA, real-BIOS and native Windows
checks remain open. No performance comparison was made.

## E338 Firaga vertical lookup source projection

Protected plan `e338-firaga-vertical-extension-source-plan-hmwlk2jk` compares
the E302 address-only Firaga sample with the E266 manifest and the previously
authenticated `080264f6` signed halfword lookup at base `394e0c`. The sample
contains all 22 bytes at `394e20..36`, corresponding to physical indices 10
through 20; E266 owns none of them. Its existing six entries at `394e14..20`
remain authenticated. The original task byte is shifted before lookup without
a local range guard. The sample does not attribute an individual read to this
PC, and these indices do not establish a guest bound, semantic table extent
or all consumers. The source plan publishes no runtime resource.

Runtime publication, isolated accounting and one altered-source Wine scene
were subsequently verified in E339 below. Other indices, callers and scenes,
real BIOS, UI save/Load, Linux, USA and native Windows remain open. No
performance comparison was made.

## E339 Firaga vertical lookup runtime projection

EUR E267-d266 extends `gameplay.observed-task-parameters` from six to 17
represented signed halfwords, preserving the older four- and six-entry formats.
The 22 additional source bytes represent physical indices 10..20 of the
original uncapped lookup; other indices continue to use prior owners or ROM
fallback. The original guest reader and index calculation remain active.
Correction usage now has an independent bitset so the extended indices cannot
collide with battle-phase or signed-lookup accounting.

Wine reader `e339-firaga-vertical-extension-readers-wine-tzkb51gc` verifies all 145 other resources, older representations,
source authentication, poisoned mirrors and mixed boundaries, isolated
accounting, 56 interpreted/generated original-reader cases, DMA/CpuSet/
CpuFastSet and snapshot owner retention. The tested indices include adjacent
and outside values; their results and complete guest state/clock match.

Wine scene `e339-firaga-vertical-extension-scene-wine-kf23c29b` compares 606 retained Firaga frames while the 22 selected
ROM bytes are altered. All 11 new projection entries are consumed (correction
mask `0x1ffff`); state, guest clock, video, OAM, dispatch
and five nonempty audio streams match every frame. The source save's earlier
history is unknown. Wine CLI `e339-firaga-vertical-extension-cli-wine-huxmebx6` creates, reuses and verifies 147 matching
files. All Wine servers drained using the local Bluetooth overlay.

Static join `e339-firaga-vertical-extension-sample-residual-o6wga3mh` leaves 83 E302 sampled addresses outside E267 sources.
This address-only sample does not attribute every read to an instruction or
establish a full semantic table or global coverage. Other indices, callers and
scenes, real BIOS, UI save/Load, older revision-sensitive fixtures, Linux, USA
and native Windows remain open. No performance comparison was made.

## Mission, item and recruit fields read from EUR code

December 12, 2026. Static reading, with the in-game checks listed in the
[asset evidence](asset_pack.md#evidence). Meanings for authors are in the
[format reference](asset_pack.md#change-a-job-ability-or-mission); this section holds the addresses.

| Subject | Code | Result |
|---|---|---|
| Mission offer | `080D3704` | Conditions +05/+08/+0b: below 600h a story event compared for equality, above it a counter compared with "at least". +0e month and listing days, +41 bit 0 priority, bit 3 repeatable |
| Mission completion | `080D5990` | Two changes on success (+12, +16) and two on failure (+1a, +1e). Event 2FFh + N marks mission N completed. +3f and +40 are the two delays |
| Recruit | `080D5F3C` | +35 is **not an item**, as the USA reference says. It is the first row of a weighted list at `086E92DC`, 160 rows of 12 bytes: weight, level offset + 3, name kind, job, two mastered abilities, remaining weight. A row without a name kind ends the list and offers nobody |
| Recruit by item | `080D5EA0`, `080D5E20` | Mission item rows at `086E4C64`, 16 bytes: +0e list, +0d added chance. Value 1 falls back to row 94. The chance is added to the weight of every candidate. Missions 123–127 and 360–364 double each weight |
| Story recruits | `080D6010`–`080D62CA` | 150 Ezel, 152 Babus, 154 Ritz, 156 Shara, 158 Cid, each behind story events and only if not already in the clan. Name entries at `080D6398`: 138 Eldena, 140 Littlevili, 142 Cheney, 144 Pallanza, 146 Quin, 148 Lini |
| Clan mission list | `080D44E4`, `080D4C4C` | Skip missions with +42 bit 2. The pub list does not test it |
| Mission 383 accepted | `080611E0`, `080D6864` | Removes accepted missions 388–396 and those with +42 bit 4 (379–382, 385–387), except those in state 3 |
| Message missions | `08031CD8` | +42 bit 3 leaves the arrival routine early |
| Random item rewards | `086E900C`, `080D5C34` | Seven lists of 20 items and one of Mythril weapons. Item +18 is the category, flag bit 7 keeps the item at every shop stage |
| Worn effects | `0813359C`, `08133784`, `081307D4` | Five per element in the order absorb, nullify, halve, weak, boost; then 41–55 single status, 56 all, 57–59 groups |

At that checkpoint no reader had been found for the three-bit number at +03
bit 7 or +41 bit 1. The later [mission region-filter trace](#mission-region-filter-eur)
identifies direct readers of the first field; the second remains unresolved.

## European clan storage expansion

The original clan occupies 24 records of 0x108 bytes at `02000080`. The item
bag begins at `02001940`, immediately after the final record. The expanded
workspace gives roster readers an alias at `02400080`. Its first 24 records
still address the original roster. The emulator backs the next three records
and a separate Flash transfer area with additional RAM.

A separate experimental workspace reserves room for 50 records and resizes
the dispatch lists without changing the existing 27-record layout. A machine
cannot switch between these layouts in place, and snapshots require a matching
workspace size. The 50-member layout is enabled in the European test pack.

For a larger persistent roster, the original writer fills a slot header with
its slot number and save counter, obtains a list of physical sectors, and uses
that list while writing the four chunks (`0813F420` through `0813F4C4`). An
extension cannot assume that one logical slot always occupies a fixed 0x4000
range of the cartridge file. The existing managed save profiles also require
the exact backup size. The original Flash sectors and the additional roster
must belong to the same verified logical save generation.

The experimental `clan_fifty_save` codec stores 26 serialized records for
each of the three tested logical slots, retaining two generations per slot.
It binds each roster to the supplied logical save image, verifies its header
and records, rejects conflicting rosters for the same image, and can prepare
stock or legacy expanded imports in an unused slot.
The fingerprint normalizes header bytes `0x12..0x16`: the EUR reader clears
these sector-list bytes before verifying the checksum, while the writer's
buffer contains the selected physical sectors. The 50-member guest transport
adds a marker and a roster digest to the logical save, so a save that has
lost its appended extension fails to load.

An opt-in EUR machine backend can append this extension to a 64 KiB Flash
image, restore checked extensions, and expose serialized roster import and
lookup. Stock and legacy sessions reject the longer image. Flash chip
erase affects the emulated hardware capacity rather than the appended data.
During a staged transaction, cartridge-save readers receive the last complete
image until both Flash and roster changes are committed. The retained image is
integrity-checked. Failed transactions can be aborted, and snapshots preserve
the pending state. The original guest paths preserve three copies of the
overflow roster for live play, staged loads and battle retries. A successful
save migrates an original or legacy expanded slot. See [the version 5 pack format](asset_pack.md#pack-file-version-5)
for desktop save profiles and backup compatibility.

The post-load mission cleanup at `0812FC54` runs the original 24-record pass
then clears matching mission IDs and flags in the corresponding overflow.
Live saves use the live roster, and staged saves use the loaded roster. Other
buffers keep the 24-record pass. Removed-item cleanup similarly handles the
loaded overflow and only updates the active clan on a live load.

An isolated 50-member EUR admission patch expands the original free-slot,
count, lookup, average-level and compaction routines. A guest-interpreter test
filled all 50 records, found the last slot and compacted it without changing
the item bag. The 50-member test pack uses capacity-aware ordering,
menu lists and dispatch buffers. Its common ordering
routine and both dispatch selection paths reach member 50.

The EUR battle setup clears the live clan's battle flag at `0809A35E`.
Restoration at `0809C9F8` passes eligible stock records, overflow records
and then the separate guest bank to the battle-object builder. It reaches
the overflow only for the live game buffer and preserves the original
pointers for stock and guest records. The scripted battle paths at
`081261C0`, `08127EB4` and `08127A84` respectively mark a clan member,
search the clan in slot order for the marked member, and clear the pending
flags. These paths cover the 50-slot roster and keep the guest bank separate.

Ordinary battle deployment allocates a separate candidate list. The original
context stores pointers starting at +0x0C, with menu state beginning at +0x9C.
The experimental 50-member selector allocates 0x3A4 bytes and stores the list
at +0x2AC, referenced through the word at +0x0C. The constructor still uses the
original eligibility filter and roster order. It retains the alias while
comparing sort keys and publishes original addresses for stock members before
the menu calls the battle-object builder. Overflow candidates keep their
workspace addresses. Existing selection and placement state keeps its offsets.

The battle-start participant sweep at `08128A90` marks deployed units with
flag 0x80 for the original mission reward reader at `08047AC4`. Its
roster pointer and loop bound now cover the overflow. The sweep still
decrements the counter at unit +0xF0 and clears the byte at +0x101.

For scripted battle exits, `081293F0` removes occupied units with flag
0x100 and records the result at `02003C24`. It now walks the 50-member
alias while keeping that result word in ordinary EWRAM. Its caller then
uses `0802F020` to count qualifying clan units for each result entry.
Only the inner roster scan expands. The outer result list at `02003C3C`
still has 24 entries.

The European Flash writer at `0813F3B0` writes four 4 KiB sectors per in-game
slot, including ordinary saves. The stock checksum ranges are 0x2FC4 bytes for
an ordinary slot and 0x3CA8 bytes for suspend. The extended transfer preserves
those prefixes and stores three serialized records after 0x3CA8. The
eight-byte layout marker starts at 0x3FC0, so the extended checksum covers
0x3FC8 bytes. The game still uses the original sector allocation and
the same 64 KiB cartridge file. The transport converts each
added unit's name with the original name helpers before saving and after
loading. A legacy slot can open through its original checksum with empty
overflow records. A slot preview leaves the active overflow roster in place.

The clan menu's original index list begins at `0201F518` and ends at the
progress pointer at `0201F530`. The trial uses a separate 27-entry list at
`02408100` for both original builders and their menu consumers. The
mission dispatch context similarly has 23 pointer entries at offset
`0x11EC` before the temporary unit record at `0x1248`. It has 24 indices at
`0x149C`. The clear, both candidate builders and selection now use
separate storage for the pointers and indices. The list count remains at
context offset `0x11A8`.

The original language switch rebinds names in the three additional
records. Loading an actual cartridge slot clears removed mod items from
their equipment as it does for the first 24 records. Preview reads leave
the equipment of the active overflow roster in place. The original
new-game initializer can also create 27 members using expanded starter
descriptors. The trial's ordinary roster and item bag keep their positions.

The equipment selection path at `0806A3F8` reserves 28 bytes for indices
before its saved count. Its caller also allocates eligibility flags for
27 entries. The filters at `080565E8` and `08056668` now write indices at
the end of an enlarged context. This keeps the original count, cursor and
statistics fields at their original offsets. The battle-script picker at
`080BB988` allocates a 28-byte ordering list and compares roster pointers
through the same alias that its caller uses.

The Party screen has a separate sorter at `08074648`. Its two constructors
now reserve 0x751C bytes for the trial, with the sorted indices, 20-byte
display records and icon metadata in the enlarged tail. The row initializer
and scroll readers accept the seventh row, which begins at vertical position
248 before applying the scroll offset.

The 50-member Party experiment reserves 0x7734 bytes for either constructor.
The ordered indices start at context offset 0x7266, the 20-byte records at
0x72A0, and the per-member palette bytes at 0x7700. The thirteenth row
begins at vertical position 488 before scrolling. Rows are indexed by
display position, while the palette and icon data follow the roster index.
The draw and hide paths assign positions 24 through 49 to sprite records
27 through 52, reserving records 24 through 26 for the original cursor and
status overlays.

The 50-member uploader uses the original icon generator to stage 640 bytes
per member at `02410000`. The draw branches transfer the visible icons to
the 24 stock OBJ tile ranges using the display position modulo 24. At most
20 positions pass the original clipping in a draw pass. The staging
memory belongs to the experimental machine workspace and is included in
matching snapshots. The cartridge format is unaffected.

The Party icon uploader at `0808A920` and its individual refresh share
the same tile table as the four draw branches. The 24 original positions
are preserved. The three extra icons use `06010080`, `06010300` and
`06010580` while the map is hidden, leaving the labels at
`06017B00..06018000` intact. The original map graphics initializer restores
the lower OBJ tiles when Party closes.

API 18 reads an authored character's Party image by its linked character
slot. Both paths in `0808A920` capture that slot before the original
palette selection and replace the source of the final `CpuSet` when an
image is selected. The indexed tiles follow the two-piece list at
`08B4BC84`: sixteen tiles for the upper square and four for the lower
strip. The same source selection feeds the original OBJ upload and the
50-member staging workspace. The game retains its normal palette choice.

The confirmation branch at `0807549C` reads the index from the enlarged
display records. The detail menu, status pane and icon refresh use the
same roster alias as the selected row. The [Party validation record][party-icons]
covers the seventh row, dismissal and the return to the world map.

The mission results handler searches the expanded roster at `080495F8`
for the completed mission ID. Its dialogue and AP readers use the same
alias. The finalizer at `080D2B4C` clears the mission and away flag from
the matching record after the rewards. The [return validation][clan-return]
compares ability mastery and item rewards for the original slot and slot 27.

[party-icons]: changes/2026-12-28-clan-party-icons-and-dismissal.json
[clan-return]: changes/2026-12-28-clan-dispatch-return.json

## Battle unit fields

Read on 2026-12-12 in the EUR code, for the 2,850 [encounter templates](#european-encounter-unit-templates-and-shared-ownership):

- **Level.** `080CD36C`: a nonzero level argument wins; then template `+0x03`; 0 takes the average
  level of the occupied clan slots (`080CDAD8`, 24 records from `02000080`) plus −1, 0 or 1.
  `+0x04` then adds a random 0…n. The callers that place battle units pass 0.
- **Character.** With `+0x00` from 2, the race comes from the base job of the `metadata14` row;
  `+0x01` and `+0x02` replace its jobs unless `+0x01` is 0.
- **Hidden weapon.** `+0x12` holds a weapon on 37 records, nearly always of the same type as the one
  worn, and its low byte goes to unit `+0x105`. Unit `+0x107` is the worn weapon. Application routine 16
  (`08135C4C`, effect 17, only Draw Weapon) equips the chosen item in the first free place, and replaces
  `+0x105` with `+0x107` if that was the one taken. `080C4C60` lets the AI choose the hidden weapon in
  31 draws of 101. Routine 34 (`08136134`, effect 83, Sensor and Mog Peek) hands `+0x105` to the display.
- **Flags `+0x2A`.** `0x8000` enemy side, `0x2000` guest, `0x4000` leader.
  Named bosses have the leader bit. The [auxiliary selector check](#two-leader-checks-eur)
  at `0800A36C` reads the live unit's flags at `+0x28`.
- **Abilities.** All 88,388 set bits, 496 reactions and 431 supports fall inside the list of the unit's
  race, with rows of kind 2 for reactions and 3 for supports. Bit *n* is row *n* + 1.
- **Names.** `+0x2C` is an entry of `story_names`, `+0x2D` one of `names`, shown as the job.

`080CDCB0` copies the five items as they are.

## Where the AP cost is read

Read on 2026-12-12. An ability's AP cost exists twice: at `+3` of its 28-byte record and at `+7` of
each row of the race lists at `6DF4D4`. All 473 action rows repeat the value of the record.
The AP gain (`0804AF2C`) and the checks on worn items (`080CE920`, `080CEA42`) use the row. No code that
loads the address of the ability table reads its byte `+3`.

Item-link records (`6E3AD0`, 20 bytes) hold a count and up to nine pairs of job and row. 8 pairs
name a row outside the run of the job, all in sets 214 to 221 with job 255
and values 1 to 8. The readers compare that byte with the unit's job (`080D0A82`, `080D0BB8`), so these
never match; Feather Boots, Galmia Shoes and Fairy Shoes have sets 218, 220 and 221.

## Job, ability and mission field names

The [decompilation reference](development/DECOMP_REFERENCE_TODO.md) maps three
USA tables onto existing EUR owners: jobs (`metadata52`), abilities
(`metadata28`) and missions (`mission_records70`). Their layouts were already
proved from the original EUR getters. DREF-05 adds names without changing any
serialized format, dataset file or runtime path:

- `metadata52::PROPERTY_NAMES` names all 48 job properties.
  `property_index` resolves a name.
- `metadata28::SELECTOR_NAMES` names the 34 ability selectors. Selectors 11–31
  are bits 0–20 of `flags10`. `UNSELECTED_FIELDS` names bytes that no selector
  reads: AP cost in tens, description text, the three AI bytes and padding.
- `mission_records70::SELECTOR_NAMES` named 35 of the 65 mission selectors, and more since the
  [second reading](#mission-item-and-recruit-fields-read-from-eur-code).
  These are type, deadline and clear rules, gil, AP, item and clan-point
  rewards, required items and skills, the fee, cancellation, hidden reward
  previews and the six dispatch fields
  ([below](#mission-dispatch-rating-eur)). 2 stay `unnamed_N`.

The names are leads from the USA reference. One was kept only where an EUR
check agrees with what the name implies. `reference_field_names_tests` runs
these checks on the authenticated catalogs; its ROM-gated case uses
`FFTA_TEST_ROM`.

| Table | EUR evidence |
|---|---|
| Jobs | Redirect marker FF only on rows 80, 81, 82, 85, 0 elsewhere. Unit kind 0/1/2 with 7/63/46 rows. Eight resistance slots in 0–3, slots 1 and 2 equal. Innate element ≤ 8, the ability element range. Unexposed +0x27 equals growth_resistance in all rows. Twenty rows set the morph-family bit. Each race's ability lists are consecutive ranges starting at 1. |
| Abilities | Element ≤ 8, weapon requirement ≤ 3, targeting mode ≤ 7. The horizontal-area value set is {0,1,2,4,5,13,64,128}. Flag bits 1–4 are never set; bits 5, 8, 14 and 20 are set in 236, 92, 246 and 327 rows. Padding is zero. AI behavior counts are 60/185/97/5. |
| Missions | The index field equals the row. Required items are 0 or ids ≥ 376, past the 376-row item table, and 92 missions set one. The dispatch exclusion item is always 0. Skill code ≤ 8, clear condition ≤ 4. The second card-preview flag is clear. |

The EUR ability table differs from USA in one byte. Ability 289's AI condition
(+0x18) is 13 instead of 0, the value abilities 224 and 225 already use.
This is a regional data change, not a layout difference.

**Ability property bit 20 and game flag 13** (2026-12-10, static, EUR). The reference
(USA) finds that bit 20 of the ability's `+0x10` word is tested when "rule `0x0D`" is
active, and leaves that rule open. On EUR the query is `080CCF00(0x0D)`, the generic
game-flag getter (byte `02002030 + index`, so `0200203D`), not a law. 125 call sites
pass index 13. Its setter `080CCF18` writes 1 only in `08064678`, a state handler listed
in the table at `08397770` (`0806441D`, `080644D5`, …); the same module clears the flag
at `08066FD4` and then calls `08004CA4`, which zeroes the serial registers (literal
`0x04000134`, RCNT) beside the other SIO routines at `08004BD4..08004F10`. Flag 13 is
therefore set by the link (multiplayer) module, and is most likely "link battle".
The 19 abilities 1–346 without bit 20 are 66 Break, 67 Item, 91 Parley, 95 Drop Weapon,
126 Wyrmtamer, 181 Oust, 188 Capture, 202–210 the Morph forms (Goblin … Floateye),
218 Mythril, 265 Draw Weapon and 311 LV? Holy: steals, captures, removals and
transformations. The yellow-card counter increment in `08138688` is also skipped when
flag 13 is 1 (see "A broken law in ordinary play" below). No link session was run, so the link reading rests on the code
layout only.

The reference describes mission selectors 16 (availability days) and 18 (clear
count) as 6-bit fields. The original EUR getter returns 8 bits. Both agree on
all 512 retail rows, so the getter's width stays and only edited data could
tell them apart. Semantic names such as base stats, growths, AI bytes and
reward units still lack an ordinary-use observation in our runtime. Unit
names, text ids and the reference's executed accessor proofs were not
re-derived.

### Mission dispatch rating (EUR)

When a unit is dispatched on a mission, the rating function at EUR `080D2D44`
(r0 a dispatch record whose low 10 bits hold the mission index and whose bytes `+4`/`+5` hold two items, r1 the unit, r2 a flag) returns a grade from 0 to 5.
It was read on EUR by disassembly (2026-12-07, DREF-13). The reference names the
same function in USA. This section adds names for six mission selectors:

1. **Blocked job** (selector 52, `+0x3C` bits 2–7). If it is non-zero and equals
   the unit's canonical job (`080CCD48` on unit `+0x07`), the grade is **0**.
2. **Excluded item** (selector 53, `+0x3D`). When r2 is set, a match with either
   item byte of the dispatch record also gives 0. All 512 missions leave it 0.
3. **Base score.** Six (divisor, weight) pairs from the byte table at `086E79A2`
   give `2 × level + max HP / 15 + max MP / 15 + (attack + defense + magic power
   + resistance) / 10`, with integer division per term. The unit fields are
   `+0x09`, `+0x1A` and `+0x1E`. The four combat values come through
   `080CDE48`/`080CDEC0` with selector 1 or 2, whose leaves start from `+0x20`,
   `+0x22`, `+0x24` and `+0x26`. A seventh pair (0, 0) adds nothing, and an
   eighth adds **10** when `080CBD74` returns 0. That function returns 1 for the
   canonical jobs 1, 4, 6, 7, 10, 12, 16, 21, 24 and 30: Soldier, Thief, White
   Mage, Black Mage, Archer, Warrior, White Monk, Beastmaster, Fencer and Animist,
   the jobs that need no other job first. Every advanced job gets the +10.
   Canonical codes come from byte `+1` of the 2-byte rows at `086E6C44`, indexed
   by the unit's job.
4. **Favored job** (selector 51, 6 bits from `+0x3B` bit 4). If it equals the
   unit's canonical job, the score becomes `score × 12 / 10`. 167 missions set
   one, with codes ≤ 34.
5. **Clan-skill bonus** (selector 49, `+0x3A` bits 1–4, codes 1–8; selector 50,
   7 bits from `+0x3A` bit 5). If the clan's level in that skill (byte pairs at
   `020021B4`) reaches the value, the score becomes `score × 105 / 100`.
6. The highest value of the unit's four item slots (`+0x2A..+0x30`, through
   `080CE1EC(item, 10)`) is added.
7. **Threshold** (selector 59, u16 at `+0x43`). A score above it gives grade 1.
   Otherwise, with `gap = threshold − score`: gap ≤ 9 gives 2, ≤ 29 gives 3,
   ≤ 49 gives 4, and more gives 5.

EUR data: 161 missions set a skill and level pair, always both or neither, with
codes ≤ 8. Eleven missions block a job. The threshold reaches 356 and is 0 on 293
missions. `reference_field_names_tests` checks these facts.

**Acceptance predicate** (`080D2900`, read on EUR). Called with the mission index
from `080D29FE` and `080D3C8C`, it returns 1 or 0:

- For each of the two required items (selectors 42, 44), when non-zero, it scans 64
  four-byte entries from `02002B08` for a byte equal to the item. If none matches,
  it returns 0.
- For the required skill (selector 46), when non-zero, it reads the clan's level byte
  at `020021B4 + 2 × code`. It returns 0 if that level is below selector 47.

**The item scan, resolved statically.** The getter returns required items as
`byte + 375` (`080D21A6` → `080CEEEC`), always ≥ 376, but this scan compares single
bytes (`ldrb`). The list holds raw bytes: in 5 of the 6 distinct lists found in
1,191 saved states, held bytes match the missions' raw `+0x36`/`+0x37` values (for
example DS-20 holds 0x30, required by missions 240 and 243). Each list entry is 4
bytes: raw item, flags (bit 0 "used"), u16 mission.

So `080D2900` can never find a required item. The pub UI does not depend on it.
Its item lookup `0805FF70`, called from `08060350`/`080603A0`, first subtracts 375
(literal `0xFE89`, that is −0x177). It then takes the first free entry
(`+2 = 0`) with that raw byte, marks it used, and stores the mission in it. This
matches the earlier in-play evidence: the Gold Vessel was accepted for Swimming
Meet, and Girl In Love was refused without the White Thread (USA, see
[debug saves](development/debug%20saves.md)). The flawed predicate is reached only
from:

- `080D3704`, which walks all missions and links them into 12-byte nodes from a
  64-node pool. It calls the predicate at `080D3C8C` only once the pool count is
  64 or more, and skips the mission when the predicate fails.
- `080D29AC`, which picks the entry to evict from a full board (see
  [Pub mission board](#pub-mission-board-eur)).

So with a full pool, item-gated missions are never added. Natural play did not
reach a full pool:

- **Pub states.** None of 17 pub states called `080D3704`, `080D29AC` or `080D2900`
  within 600 idle frames.
- **Month rollovers.** The test used a scratch copy of IN-08 (world map). The day is
  byte `02002FBB` and the next byte down, `02002FBA`, is the month: the writer
  `08037584` resets the day to 1 after 20 and advances the month. Each trip was made
  with the day poked to 20; an encounter was dismissed with Surrender. Every day
  change called `080D3704` from `080D5552` (r0 = 0) and `080D6974` (r0 = 1). Across
  eight month changes the board's 12-byte nodes went 34 → 42 → 41 → 48 → 51 → 53 →
  53 → 52 → 52.
- **Result.** The 64 needed for the gate was never reached, so `080D2900` was never
  called. A board filled by RAM edits did reach it: see
  [Pub mission board](#pub-mission-board-eur).

**Required job** (selector 48, `+0x39` bits 3–7 with `+0x3A` bit 0) is not part of
the grade; it filters the candidate list. The roster builder at `0806349C` walks the
24 clan slots (`02000080`, stride `0x108`). It skips empty slots (`+0x04 = 0`),
units of type 2 or 8 (`080CBAEC`, a test of `+0x04`), and units with persistent
flag `0x0004`, `0x0008` or `0x0010` (getters `080CBC68`, `080CBC30` and `080CBC4C`;
the `0x0010` getter is not in the reference's list).
When a mission is given and its selector 48 is non-zero, it keeps only units whose
canonical job (`080CCD48`) equals that value. Twenty missions set it.

### Mission fields on the pub screen (EUR)

The pub's mission details were read in play (2026-12-07) from the state
`rom-data-conditional-records8-pub/01-back-to-pub-options`, with `ffta_unit_probe
--keys`. Missions → A, then Right twice on each detail. The listed missions were
identified from the board nodes at `020025C8`: each node's `+0` points to a 16-byte
entry whose low 10 bits are the mission index.

| mission | name on screen | clear (selectors 17/18) | gil (selector 30) | cancellation (selector 55) |
|---:|---|---|---:|---|
| 6 | Desert Peril | 0 → "Win battle" | 35 → 7000 | 0 → "No Cancellations" |
| 255 | Giza Plains | 3, 3 → "[Dpatch] enemies:3" | 12 → 2400 | 1 → "Cancellations Accepted" |
| 40 | Village Hunt | 0 → "Win battle" | 21 → 4200 | 1 → "Cancellations Accepted" |
| 128 | Watching You | 2, 2 → "[Dpatch] battles:2" | 14 → 2800 | 1 → "Cancellations Accepted" |
| 58 | White Flowers | 0 → "Win battle" | 8 → 1600 | 1 → "Cancellations Accepted" |
| 182 | Mad Alchemist | 1, 10 → "[Dpatch] days:10" | 17 → 3400 | 1 → "Cancellations Accepted" |

All six show "–" for required items, skills and jobs, and all six records have 0
there. So the cancellation bit (`+0x41` bit 2), the clear codes (0 win battle,
1 days, 2 battles, 3 enemies, with selector 18 as the count) and the ×200 gil
reward agree with the game's own screen. Non-zero requirements are checked in
[Pub mission board](#pub-mission-board-eur).

### Pub mission board (EUR)

Read from `080D3704` on EUR and tested in play (2026-12-08). The board has three
parts in EWRAM:

- **Entries**: 64 × 16 bytes at `020021C8`. A slot is free when its low 10 bits are 0.
- **Nodes**: 64 × 12 bytes at `020025C8`, `{entry pointer, previous, next}`. A node is
  free when its entry pointer is 0.
- **Head**: the first node's address, at `020028C8`.

`080D3704` builds a new entry in a 16-byte buffer at `03002850`, cleared first:

| bytes | contents |
|---|---|
| 0–1 | bits 0–9 mission index; bits 10–15 the record halfword `+0x10` bits 6–11 |
| 2 | bits 0–1 the same halfword's bits 12–13; bits 2–4 state, set to 2 (0 when record `+0x02 & 7` is 4 or 5) |
| 3 | days, record halfword `+0x0E` bits 3–10; 0xFF when that is 0 |
| 6–7 | RNG modulo 310 |
| 8–9, 10–11 | rewards from record `+0x22` and `+0x24`; 0xFFFF draws one of 20 halfwords at `086E9124`; 0xFFF1 + c draws one of the 20 at `086E900C + 40c` |
| 12–13, 14–15 | record `+0x26` and `+0x28`; 0xFF draws from `080D5CC8` (below) |

`080D5CC8` draws by story tier. The tier count is 1, plus one for the last set
of the story flags `0x206`, `0x209`, `0x20C`, `0x211`, `0x215` and `0x21D`
(`080CCE98`: bit `id & 7` of byte `02001F70 + (id >> 3)`). Each tier t adds the
value `0xAB + t` with weight 1, then its 20 items at `086E8994 + 40t`. An item adds
itself if bit 0x80 of its record halfword `086E8AAC + 16·id + 2` is set, and
`id + 0x55` if bit 0x40 is set. One RNG draw picks among all these. Every random
field of the 91 game-built entries in three states lies in the set this model
gives.

It copies the buffer into the first free entry, then links a free node:

- Record `+0x41` bit 0 set: at the head (`080D3C18`). With no free entry it calls
  `080D27FC` instead.
- Bit 0 clear, fewer than 64 nodes: at the tail (`080D3F88`).
- Bit 0 clear, 64 nodes: it calls `080D2900` on the new mission and skips it on 0.
  Otherwise `080D29AC(1, 2)` walks back from the tail for a victim: state 2,
  `080D2900` = 0, and mission index outside `0x150`–`0x166`. The victim is unlinked,
  its entry cleared, and the new mission is appended at the tail.

On posted entries, byte 3 counts down by day and the state changes (seen: 0, 1, 2, 3);
byte 1 bits 2–7 were also 0 on most entries in state 3.

**Insertion by RAM, tested.** `scripts/mission_board.py` builds entries the same
way and prints a `--ram-poke` list for `ffta_unit_probe`. On 34 game-built entries
in IN-08 its output matches every byte except the countdown, the state and the
random fields. Two tests:

- **Pub screen.** Missions 53 (required item byte 21) and 39 (skill 1, level 10) were
  posted at the head in `rom-data-conditional-records8-pub/01-back-to-pub-options`.
  Both appear in the pub list, as Staring Eyes (900) and Twin Swords (3000). Their
  details show "Req. Items: Ahriman Eye" (21 + 375 = item 396) and "Req. Skills:
  Combat/Lv.10". So the pub reads the required item as byte + 375 and skill code 1
  as Combat.
- **Full board.** Thirty item-gated missions (138–190) filled IN-08 to 64 nodes; then
  a month rollover ran (`stage/dref13-work/cycle.sh` method: day 20, travel, Surrender).
  `080D2900` was called from `080D3C90` for missions 134, 135, 217, 231, 246 and 250,
  and from `080D2A02` (the victim search) for board entries. 134, 135 and 217 were
  appended at the tail; 231, 246 and 250 were skipped. Missions 183, 185, 188, 189 and
  190, the inserted entries nearest the tail, were evicted. Missions 44 and 384 were
  linked at the head. The board stayed at 64 nodes.

Direct calls of `080D2900` on IN-08 (`ffta_unit_probe --call`) agree. It returns 0
for missions 53, 69, 158 and 198, which need items, even though IN-08 holds them;
it returns 1 for missions without requirements. For skill-gated missions 39 and 77 it
returns 1 with the skill at 99, and 0 after `020021B6` is poked to 5.

`mission_board.py` draws the random fields with this model, using Python's RNG
(`--seed`). Limits: a posted mission also needs its progress flags to make sense.
The mission-item list at `02002B08` is not touched by posting.

**Cleared missions.** Flag `0x2FF + mission` (same bitfield as the story flags,
`080CCE98`) marks a cleared mission. `080D22FC` counts how many of the 300 missions
listed at `086E9A5C` (3–315, `FFFF`-terminated) have it set; it ran at every day
change in IN-08, which has 358 such flags, against 16 in early saves. The pub
screen shows "★CLEARED" next to the rank when the flag is set: Wanted! (mission 30)
shows it, and it disappears when `02001FD3` bit 5 is cleared. `mission_board.py
list` prints `cleared` for those entries. The game itself keeps cleared missions
on the board (mission 279, state 3, in the pub state below).

The flag setter is `080CCECC(id, value)`, the write counterpart of `080CCE98`.
Three of its 176 call sites pass `0x2FF + mission` with value 1:

| Caller (entry) | Mission id from | Condition |
|---|---|---|
| `08063AB4` | halfword `+0xCE` of its work area | a state machine with 12 states; the set is in a branch taken when bit 0 of a word in that area is set |
| `080D49A8` | 9-bit id in record bytes `+4`/`+5` | record byte `+3` bit 7 set (cleared on entry) and `(+5 & 0xFE) == 0xC8` |
| `080D5990` | 10-bit id in record bytes `+0`/`+1` | its second argument is non-zero |

**Observed at a won mission battle** (2026-12-08). Four private Giza states have mission
58 (board entry `02002268`, bytes `3A 00 16 00 00 00 C8 00`, state 0) under
way. With the CH-0341 cheat ("Win After 1st Attack", decoded by the project decoder as
a zero slide over the eight unit HP fields while `0200F59E` is 4 or 260) replayed per frame
by `ffta_unit_probe --cond-write`, the battle ended after the first enemy action. Pressing
A through the result screens, `080D5990(02002268, 1)` ran once from `0804A664` and
`080CCECC` set bit 1 of `02001FD7`, flag `0x339` = `0x2FF + 58`. In a river encounter
won the same way (not a mission) `080D49A8` ran with a record whose `+5` byte is not
`0xC8`/`0xC9` and set nothing; no other cleared flag changed in 15 battles won this way.

The last two also index a `0x46`-byte-per-mission ROM table at `08713B3C` with
the same id. No call site computes `0x2FF + mission` with value 0, but both
record functions clear the constant id `0x36D` (mission 110's position) when a
value they compare equals `0x2E` (`080D4B7C`, `080D5B58`); whether that id is
used as mission 110's flag is not established.

Posting cleared missions 30 and 124 at the head of
`rom-data-conditional-records8-pub/01-back-to-pub-options` works like any other:
both are listed (Wanted! 600, Bangaa Wanted 300), and Wanted! can be taken again
(fee 7749 → 7149 gil, "Accept these conditions?", the entry goes to state 0 and
leaves the list). Clearing the flag only removes the badge.

**The pub's item lookup `0805FF70`.** It returns a pointer, not a flag. It
subtracts 375 from the item id, then scans a list of pointers to `02002B08`
entries: the count is byte `+0x11AA` and the list starts at `+0x1248`, both from the
pub work area whose address is at `0200F448`. It returns the first entry with that
raw byte and `+2 = 0` (free), or 0. The pub menu setup `0805F45C` clears that
area; the list is filled on the "Choose what to bring" screen. On IN-08
(world map) the work-area pointer is stale (`0x37676582`), which explains the 0 a
direct call returned there. Test on the pub state above, with mission 240 posted
(it needs raw item 48, held once):

- Accepting it filled the list (count 1, pointer `02002B08`) and reserved the item
  (entry `30 01 F0 00`: used, mission 240).
- `0805FF70(48 + 375)` then returns 0, because the entry is taken. With `+2`
  poked back to 0 it returns `0x02002B08`; with 48 or 422 it returns 0.

## Battle-unit field layout

`rom_data::unit_stats` gives the byte layout of a battle unit, read off the
original EUR unit-stat getter at `080CB7FC`. That address is found through its
callers by the [decompilation reference map](development/DECOMP_REFERENCE_TODO.md).
The getter checks `stat <= 0x44` (larger ids return 0) and jumps through 69
case pointers at `080CB818`. Every case is one of a few Thumb shapes:

- a direct `ldr`/`ldrb`/`ldrh` from the unit;
- `mov r0, r2; add r0, #k`, then nothing (the address is returned), `ldrb`/`ldrh`,
  or `mov r1, #0; ldrsh`.

Each case ends with a branch to the shared `pop {r1}; bx r1` at `080CBAD0`.
`unit_stats::decode` reads these instructions and refuses anything else. A
ROM-gated test checks that the EUR getter decodes exactly to `STAT_FIELDS`.

Result: 63 ids load a field and 6 return an address.

| ids | offsets | access |
|---|---|---|
| `00` | `+00` | u32 |
| `01`–`08` | `+04`–`+0B` | u8 |
| `09` | `+0C` | address (`0A`–`12`: u8 at `+0C`–`+14`) |
| `13`–`1B` | `+18`–`+28` | u16 |
| `1C` | `+2A` | address (`1D`–`21`: u16 at `+2A`–`+32`) |
| `22` | `+34` | address |
| `23`–`25` | `+D0`, `+D2`, `+D4` | s16 |
| `26` | `+D6` | u16 |
| `27` | `+D8` | address (`28`–`37`: u8 at `+D8`–`+E7`) |
| `38` | `+E8` | address |
| `39`–`43` | `+F1`–`+FB` | u8 |
| `44` | `+FC` | address |

`STAT_NAMES` (with `stat_index`) carries the reference's meanings, for example
`current_hp` at `+18`, `charge_time` at `+D0` and `tile_x`/`tile_y` at `+F6`/`+F7`.
These names are leads, not observed in play: DREF-10 still has to tie them to
runtime reads. The layout does not give where units live in RAM, and the
reference's 0x108-byte slot stride is not re-derived here.

### Runtime observation of the unit layout

`cargo build --release --locked -p gba-core --example ffta_unit_probe` builds a
private diagnostic (no ROM data, writes nothing). It loads EUR save states,
including desktop `FFTA-SL1/2/3` slots, in the `gba-core` interpreter and runs N
frames with optional held keys. On every original getter call it compares the
returned value with a direct RAM read through `STAT_FIELDS`. It also logs the
first argument of the EUR CT tick `080A1694`, turn manager `080A1774` and turn
driver `080A18F8`. These are the reference's functions moved by +0x3718: each
one's first 24 bytes equal USA, and they are the same callers of the speed getter
`08131FF0`.

Results on the private EUR states in `debug_saves/` (2026-12-04):

- **Getter agreement.** Ten states (several are copies of the same scene) made 744 getter calls in 60 frames. A
  1,800-frame replay made 4,352 more, and a 2,400-frame one 3,300 more. Every
  result equals the direct read; no stat id above `0x44` occurred. Idle battle
  screens call mostly `persistent_status_flags`.
- **Live units.** In all five battle scenes checked, the getter's unit pointers
  are `02000080 + 0x108·k` (clan side) and `02002FC4 + 0x108·k` (other units),
  with at most 6 slots of each observed. `battle_list_index` runs 0..n−1 without
  repeats.
- **Visible values.** Slot previews agree with the decoded fields. One shows the
  active unit at level 3 with HP 37/37 and MP 28/28; that unit has CT 1000 and
  level 3 in RAM. Another shows HP 307/307, MP 124/124 at level 40. In the
  phase-three scene the enemy HP 576, 470 and 475 equal the halfwords recorded
  earlier for the same scene ([cheats](cheats.md)).
- **Turn order.** A replay held Down, Down, then A four times from a command menu
  (aimed at **Wait**), then no input for 1,500 frames. It entered the turn driver
  and manager 21 times and the CT tick 18 times, always with `020159EC`. That
  struct's word 0 was 12, the unit count. Twelve 0x108-byte slots from +4 held
  copies of the 12 live units (same job, HP, tile and list index) with their own
  CT values. This agrees with the reference's slot stride. Among the live units,
  the actor's CT went from 1000 to 314, and another unit reached 1000 and became
  the most-read unit.

Confirmed by observation: `current_hp`, `max_hp`, `current_mp`, `max_mp`,
`level`, `charge_time` (1000 marks the actor) and `battle_list_index`. The
other names remain reference leads; [field names in ordinary
play](#field-names-in-ordinary-play) adds speed, jobs and others. Not established:
the clan array's full capacity, whether `020159EC` is fixed across battles, and the
AI paths.

- **Every stat through the original getter.** `--call-getter` calls `080CB7FC`
  directly for all 69 stat ids. It does this for 24 slots of each live array, in
  System mode with IRQs masked, from each loaded state. It compares every result
  with the `STAT_FIELDS` read. All 18 private EUR states (15 desktop slots and the
  royal-valley slots 2–4) agreed on 3,312 of 3,312 calls each: 59,616 in total,
  no differences and no calls that failed to return. The layout's offsets and
  access widths are therefore those the game uses for every stat id. This does
  not confirm the reference's names for the fields.

### Guest character IDs at battle return (EUR)

In the Giza Plains replay, the normal result script entered `081293F0`
with the tagged guest ID 96 still in its live unit record. The previously
observed CT copy no longer held that ID. A later cleanup started from the
guest bank at `02002FC4` and walked 12 records with stride `0x108`. On the
observed branch it removed a matching script binding before the fill at
`08128218`. The ID byte cleared inside the IWRAM fill at `03005E8E` with
LR `0812821D`.

The original turn advance and copy-back path at `080A2F68` did not run
between results and the end of the world-map input sequence. The clan member
tagged with ID 95 kept that ID when Party opened.

After Party opened, the same machine accepted a second overlay with the
same clan row and relocated table address and a different row for ID 96.
The original encounter 69 loader at `081291F8` reached the constructor
return at `0812923E`. Its lookup resolved ID 96 to the reused guest record
with the second story name and the clan record stayed byte-for-byte equal.
The first encounter snapshot was rejected under the second overlay. Loading
it with its original overlay recovered the previous binding. The controlled
overlay switch proves reuse at the construction boundary. Automatic
selection, a complete second scene, and cartridge persistence remain open.

### Paged character table within one asset pack (EUR)

The paged backend redirects the authenticated character table readers to
EWRAM at `02418000`. Installing the pack seeds the original rows while
its immutable catalog retains the additional definitions. A live row is
paired with a 16-bit logical ID and a 16-bit story-name entry. The
constructor at `080CD430` reads that entry for bound slots and uses the
original name path for other slots.

The catalog can seed fixed bindings when the pack is attached. It copies
their character rows and name entries into the same workspace and reserves
their byte slots before any unit is constructed. Guest cleanup only releases
temporary bindings, even when a fixed slot has no current live unit.

The workspace is part of machine RAM, so restoring a snapshot restores the
bindings and rows with the same asset pack identity. A slot with an existing
owner can change owners only after guest cleanup has marked it reusable and
the owner is absent from both live banks. Clearing the ID byte alone leaves
the binding reserved. Cleanup still has to run at a boundary where previous
turn copies and script references have expired. In the Giza probe, released
guest slot 96 resolved logical ID 10093 in encounter 69, with clan ID 95
retained. The two snapshots restored their respective bindings under the
same pack.

The experimental encounter dispatcher associates a unit descriptor pointer
with a logical ID. The shared constructor entry at `080CCF9C` selects a
released or previously unused slot and substitutes a scratch descriptor.
Unlisted pointers take the original constructor path with the caller's
level argument intact. The Giza cleanup hook starts at `08128210`, leaving
`0812821C` available to the empty-record branch. It marks a binding reusable
after the guest record is cleared and the ID is absent from both live banks.

The battle compiler can emit descriptor addresses for qualified logical
references. Each encounter with such a reference gets its own relocated
descriptor list. The compiled edits for that encounter follow its list,
while fixed character selectors keep their original byte encoding. This
allows two encounters with shared source descriptors to use different
logical identities.

The profile compiler uses fixed bindings for direct IDs, the starting clan
and characters with custom Party images.
When the fixed linker cannot accommodate a profile, eligible battle
references use their compiled descriptors and share the remaining guest
slots. Fixed story-name indices keep their established numbering, and
temporary characters use distinct indices above that range. Qualified recruit
candidates can share that pool. At `080D5FD4`, the paged dispatch uses the
candidate row selected by the original weighted draw to resolve the logical
identity. The original constructor and per-candidate equipment and mastery
setup then use the resolved slot.
An extended recruit list lives in a relocated sequence of 12-byte rows. At
`080D5FA4` the guest loads the chosen list's start pointer, then runs the
original weighted loop through its kind-zero terminator. Loadouts and
logical identities use the relocated candidate addresses.

A qualified speaker can also use the pool. At `081296F8`, the relocated
`say` command resolves its logical ID. The guest uses the bound unit when
one exists and the character metadata for a portrait otherwise. A speaker
binding created solely for dialogue can be reused after the handler reads
it. Numeric selectors still use the original actor registry. Paged packs
search the sorted command addresses by bisection. The full-range probe
compiles 9,999 referenced identities into two events in one pack. It steps
each command through speaker lookup and verifies the resulting unit name,
reusing one temporary byte slot for 9,904 identities.

For a profile with paged recruits, the offer reserves its temporary slot
while the original prompt holds the candidate. At `080835D4`, the prompt
cleanup clears the candidate through the original fill and then drops the
reservation if it matches the cleared ID. A recruit who joins is protected
by their live clan record. The Party dismissal path at `0806424C` marks the
chosen member's slot as released before the original unit fill and clears
any matching reservation. Allocation also checks the retained save and
retry copies.

The controlled Giza replay uses a compiled descriptor for automatic
selection in encounter 69 and restores both binding snapshots. The
profile probe attaches through the normal mod loading path. The regular
encounter loader and the alternate guest loader call the same constructor
with the registered pointer. The profile probe also alternates normal guest
construction and the original guest fill continuation across 161 distinct
encounters in one machine. It recreates the same guest while an alternate
record still holds its slot and verifies a different identity takes another
slot until that record is cleared. Paths that copy descriptors and full retry
remain open.

The continuous campaign replay uses an API 19 profile with 9,999 definitions
and 66 battle references that require paging. White Flowers (encounter 315)
constructs logical ID 10092 at byte slot 190 in both its live and turn
records. The original rewards and cleanup return to Party. Controller inputs
then travel to Cyril, accept Desert Peril at the pub, and start it at Eluut
Sands. Encounter 35 binds logical ID 10093 to slot 190 in the same asset pack.
Member 50 retains their identity, equipment and ability data when the second
encounter initializes its battle fields. Restoring each battle snapshot also
restores its original slot owner.

The paged cartridge hooks inspect the serialized clan and, for the suspend
slot, the serialized guest records. When a record needs a temporary slot, the
writer captures the authored bindings referenced by the save. An unbound slot
fails before Flash publication. The reader validates the roster and its binding
map before it copies either clan or guest records into the game.

In Desert Peril, the compiled campaign profile reaches the original
cartridge writer from System → Save Now. The title menu's Resume Battle
loads suspend slot 2 and restores logical character 10093 at guest slot 190.
The byte slot is absent at the title screen between the two operations.
An independent file-copy check reads the committed cartridge from that
campaign and restores a byte-for-byte copy after replacing the in-memory
cartridge with erased Flash. The original slot reader restores the name and
byte slot, and the saved binding map resolves slot 190 to logical ID 10093.
With the same campaign checkpoints, the desktop backup manager archives the
suspend cartridge with its ownership records and restores it after the live
suspend slot is consumed. The original slot reader then recovers the guest.
The desktop snapshot manager also imports a copy into another slot, restores
the guest and its Flash image, and returns to the preceding checkpoint on
Undo Load.

The versioned clan extension can store a pack identity and the
physical-slot to logical-ID map alongside each roster generation. The record
checksum covers both. Legacy records can be upgraded without discarding either
generation, and records with bindings require a binding-aware reader.
A paged profile uses the new layout for both its working cartridge image and
its committed backup. The extension records whether it stores the original
24-member roster, the 27-member roster or the 50-member roster. The 24-member
variant uses the original Party and roster code and carries no overflow unit
records. The 27-member variant keeps three overflow records and reads older
27-member slots before migrating them on the next save.
A binding-bearing generation needs the same compiled pack content. The
reader resolves each logical identity to its current slot, its saved slot
when available, or another free slot. It rewrites the staged unit IDs
in the clan, overflow and suspend guest records before the original name
decoder runs. Staging preserves the live roster and committed cartridge.
If the assignments cannot fit, the loader restores the previous binding
table and reservations. The staged roster reserves its assigned slots.
The pre-mission copy at `08067138` reserves its slots separately.
A guest can be cleared while either copy still needs its slot. A different
identity can claim the slot only after the remaining copies and live records
release it. Replacing the pre-mission copy updates its reservations.

### Unit panel in play

`gba_core::ffta_units::battle_view` reads 24 clan slots and the other array's 12
records through `STAT_FIELDS`, and the RNG state word `030034B0`. It hides slots with no
maximum HP or a level outside 1–99, and sorts by `battle_list_index`. Turn
struct word 0 counts as a battle only when it is 1–48. The desktop runtime shows
the result in **Debug > Traces and inspectors > Unit panel**, a separate
read-only window redrawn every 250 ms; it never writes guest memory or changes
timing.

On private EUR states rendered offline through the same code (2026-12-05), a
desktop battle slot showed 12 units with list indices 0–11. The active unit at
level 3, HP 37/37, MP 28/28 had CT 1000, as the game's own turn display shows.
The royal-valley phase-three scene showed no battle count and the enemy HP 576,
470 and 475 recorded earlier. Outside battle the clan array holds the whole
roster, so the panel lists more than 20 units there.

### Field names in ordinary play

`ffta_unit_probe --track-fields` prints every stat that changes in a live unit, frame by
frame. At each entry of the CT tick `080A1694` it also snapshots the turn struct's
copies, calls the speed getter `08131FF0` on each, and prints each copy's CT before and
after the tick. `--job-race` compares each unit's `race` with the job catalog row
(`metadata52`) of its `active_job` and `base_job`. Two 6,000-frame replays ran with
**Wait** taken every 400 frames: slot-8 (Down, Down, then A four times) and
royal-valley slot-3 (Start, A, A, then the same cycle from frame 1150). Results,
2026-12-05:

- **Speed.** Many ticks add exactly the effective speed returned by `08131FF0`:
  328 of 2,031 CT increases in slot-8 and 218 of 1,523 in royal-valley. If the step
  were another unit's speed, about 10 and 5 would match. The effective speed equals
  the `speed` field for 20 of 22 units; two show 110 → 115 and 133 → 135.
  **The bonus is equipment** (2026-12-08). `08131FF0` starts from `080CDFC8`, which adds
  item property `0x0E` (through the item getter `080CE1EC`) of each non-zero item id in
  the five halfwords `+0x2A..+0x33` to the signed `+0xD2` speed field and clamps the sum at
  0. It then halves it once if Speed Down (`+0xEC` bit 2) or the Mow Down speed penalty
  (`+0xEA` bit 1) is set, doubles it for Haste (`+0xEA` bit 5) and halves it for Slow
  (`+0xEA` bit 6). Calling `080CDFC8` on every unit of 40 private battle states gave
  205 of 205 results equal to this sum, 12 of them above the speed field.
  `08131FF0` equaled the base for all 1,281 units of the 302 states (none had those
  statuses). RAM pokes of the status bits on one unit with base 123 confirmed the order:
  Haste 246, Slow 61, both 123, Speed Down or Mow Down or both 61, Mow Down with Haste 122.
- **CT in the copies and in the live units.** In the turn struct's copies, a unit
  that reaches 1000 restarts at CT 0. Its `charge_carry` then refills by its
  effective speed up to 500, and the overflow passes into CT (39 cases). In other
  tick calls `charge_carry` moves together for every unit (for example 500 → 190 → 307)
  and CT jumps by amounts that are not speed steps. The copies appear to simulate
  the coming turn order. Those calls are not explained. The live units' `charge_time`
  changes only at turn changes, where the game writes it back rounded to tens (838 →
  840, 676 → 660) and resets the actor (1000 → 500 on **Wait**).

  **Turn struct and its copies explained** (2026-12-07). The "copies" at `0x020159F0` are
  the unit slots of a 0xE1C-byte battle struct at `0x020159EC` (word 0 = unit count,
  slot *i* at `+4 + i*0x108`). `080A15AC` rebuilds it: it clears the struct, stores
  pointers to the live records in a list at `+0xD6C`, bubble-sorts that list by each
  unit's `+0x104` byte and copies the records into the slots. `080A16A0` is the CT tick
  on the slots, the same algorithm the reference documents for its turn-order code: for
  each unit that passes the skip checks, `CT += effective speed + charge_carry` and
  `charge_carry = 0`; when the highest CT exceeds 1000, `delta = min(max − 1000, 500)` is
  removed from every unit, and `charge_carry` receives `delta` (or the whole CT when the
  unit had less). `080A2F70` copies each slot back into the live record named by the
  `+0xD6C` list. In the Clan Dip battle (below) this copy-back happened once per turn,
  while the slots were rebuilt and ticked again in consecutive frames; those repeated
  ticks are the unexplained calls above, and the KO'd zombie's countdown also ran down
  inside them. Applying the tick formula to the live values before the frame-168
  copy-back reproduces the CT of six of seven units after it (347, 299, 633, 1000, 673,
  633) and the common `charge_carry` 117 for all seven, after two ticks; the seventh
  (Marche) fits an effective speed of 115 for a `speed` field of 110, the bonus noted
  under **Speed**. The KO'd unit kept charging.

  The repeated ticks are a **turn-order forecast**. Counting entries with
  `--count-calls` over 2,000 frames of that battle: the real advance `080A2F68` (rebuild,
  `080A18F8` advance, copy-back) ran twice, once per turn, and in the next frame
  `080A2EA4` ran, called from `0809D188` inside the per-frame battle routine `08095EA0`.
  `080A2EA4(source, out, n)` allocates the 0xE1C-byte struct (so `0x020159EC` is a heap
  block), rebuilds it, then n times advances to the next actor, zeroes that slot's CT and
  carry and appends the actor's record pointer to `out`; then it frees the struct.
  `0809D188` asks for n = 20 and writes a rank into halfword `+0x5C` of each unit's battle
  object (`0x90`-byte objects from `0x020223B4`), in order of first appearance. That rank
  plus one is the "TO n/7" on the unit panel: Marche (acting) had 0 and the panel showed
  "TO 1/7"; Hans had 3 and showed "TO 4/7".

  Marche's +5 is equipment: the EUR item table (`0x6E0BD0`, 0x20-byte rows; the
  reference's USA table matches row for row) gives item 84, which he carries, a speed byte
  (`+0x14`) of 5.
- **Jobs.** In all 18 private states, every unit's `race` equals the race of its
  `active_job` and `base_job` rows: 203 of 203 units, with many states copies of the
  same scenes. Other-array slots 13–21 failed the check in 9 states (unit races such
  as 153 or 195). This agrees with the reference's fixed array of twelve records
  there, so the panel reads 12 slots of that array.
- **Other changes seen.** `tile_x`/`tile_y` change when a unit moves. `current_hp`
  drops during enemy turns (37 → 27, 241 → 127, 307 → 180). `experience` rises after
  the unit acts (+6, +10). `recent_targets` became 255 for every unit at once and then
  242 for one actor. `persistent_status_flags` went 1 → 129 for the six clan units at
  one moment. One unit's `tile_height` toggles 0 ↔ 1 about every 400 frames, so that
  name stays a lead.

- **Resistances.** Across the 98 distinct unit records in the 18 states,
  `resistance_fire` … `resistance_dark` (`+0x0D`–`+0x14`) equal, in order, the eight
  3-bit `resistance_slot_0`–`7` of the unit's `active_job` row. `resistance_neutral`
  (`+0x0C`) is 1 in every record; job bits 0–2 of byte 18, before slot 0, are 0. This
  shows the eight values come from the job; which element each one is stays the
  reference's naming.
- **Equipment.** `--equipment-names 1` prints each unit's job and item names. Item
  record halfword 0 is a text id in the job-name catalog (selector 1). In the 49
  distinct units, the 12 monsters carry nothing, and 35 of 37 playable units carry
  equipment that suits the job: bows for Archers and Snipers, lances for Dragoons, rods
  for Black Mages, staffs for White Mages and Summoners, rapiers for Fencers. The five
  `equipped_item_N` fields are an unordered list: the weapon sits in slot 0, 1, 2 or 3
  depending on the unit.
- **Ability state.** `+0x34` is a 12-byte header followed by one byte per entry of the
  unit's race ability list (EUR race tables at `0x6DF4D4`). In the header, `+0x34` is
  the list length, and `+0x3A`, `+0x3B` and `+0x3C` are the equipped reaction,
  support and combo as indices into that list (getters `080D0EEC`, `080D0F00`,
  `080D0F14`; `080D0F28` returns the entry's ability id). Checked on 2026-12-08 on
  the Clan Dip units: Shieldbearer (support) on two clan units, Combat Combo on
  Marche, and the enemies' template values below. `+0x38` (u16) holds an ability id, not a list
  index: `08131820(unit, target, ability, …)` stores it there. In the enemy-turn
  replay it was called 13 times from `08131D66`, once per live unit, with ability 294
  (Hastebreak) while an enemy chose its action, and the turn copy-back then kept 294.
  Clan units keep an ability of their current job (Thief: Steal: Armor or Steal: EXP;
  Archer: Take Aim or Boost; Sage: Water; Animist: Sheep Count; White Mage: Esuna; a
  Ninja: Potion), unchanged across a dispatch, so it reads as the last ability
  used or chosen. Its readers were not found in battle frames: `--watch-reads` over the
  live units and the turn-struct slots in the 3,530-frame enemy-turn replay saw only the
  block copy `03005F04` (from the rebuild `080A15AC` and the copy-back `080A2F70`), and
  of the 14 `ldrh [rN, #0x38]` sites in `08090000..08140000`, `080AAC44` uses another
  structure, and `--reg-at` on all 14 base registers over 31 private battle states (1,500
  `--auto-wait` frames each) saw only `080A3D6E` run, on a stack buffer in IWRAM. In the
  IN-08 engagement, `--watch-reads` on Cid's `+0x38` (value 341) over Cid's JP Gift turn and
  the next 800 frames saw only the same block copy, from `080A165F`. `+0xD0` onwards holds other
  fields (CT). In the per-entry bytes, bit 7 means the ability is learned and bits 0–6 count AP in tens; race
  entry byte 7 is the AP cost in tens (10, 20, 30, 40 or 100). Dumps of clan units from
  32 states with distinct clans, plus the enemies of one advanced battle (2026-12-05):
  - Learned with exactly the cost (`0x8A`/`0x94`/`0x9E`/`0xA8` for 10/20/30/40):
    1,930 bytes, on action, reaction and support entries.
  - Not learned: all 49 values without bit 7 (`0x03`–`0x1D`) are below their cost, so
    they hold partial AP.
  - `0xE4` (learned, 100 regardless of cost): 280 bytes on clan units and on some
    entries of each enemy's current job range, so it is written by something other
    than AP gain (recruitment or generation, not established).
  - Learned with less than the cost (`0x80`–`0x9D`, `0xC0`): 125 bytes, for example
    `0x80` on Marche's and other starting units' first abilities in an early save.
  - The clans of the advanced validation states, which come from downloaded late-game
    saves, have `0xEE` on every byte, including the two bytes past the 142-entry human
    list; they come from a cheat (below) and are excluded from the counts.

  **AP gain** (2026-12-06). EUR debug-save slot 1 (DS-01, day 18, Sigmund away on the
  Mad Alchemist dispatch) was driven to Sprohm (Right 22 frames, Up 8, then A); day 19
  shows Sigmund's results with **50 AP**. Sigmund (`02000290`, Ninja) has one nonzero
  ability byte, entry 48 = ability 148 Throw (cost 10), already `0x8A`, so an unchanged
  run wrote no ability byte. With `--ram-poke` setting that byte first, the reward wrote
  it once from `0804AF88` (frame 1,301, results screen):

  | Before | After | Meaning |
  |---|---|---|
  | `0x00` | `0x05` | +5 tens = 50 AP |
  | `0x02` | `0x07` | +5, still below the cost |
  | `0x80` | `0x85` | AP also added to an ability learned below its cost |
  | `0x06`, `0x09` | `0x8A` | capped at the cost and bit 7 set; the screen showed "Sigmund mastered Throw." |
  | `0x88` | `0x8A` | capped at the cost |
  | `0x0A` | not written | already at the cost |

  The counter stops at the cost, so `0xEE` (110) and `0xE4` (100) on abilities that
  cost less are not produced by AP gain. `0xE4` is a constant (2026-12-07): `080CD9E8`, called from
  `080CD406` when a unit record is built, walks the race list and, for every entry whose
  bit is set in a bitmask at `+0x14` of its source record, stores `0xE4` and calls
  `080D0A98`. Watching the first enemy's ability bytes while the Clan Dip battle loaded,
  this store wrote `0xE4` to three entries at frame 472. Its source records are ROM
  templates: for the five Clan Dip enemies `08128748` passed `0x086FAED8 + 0x30 * k`, and
  for every enemy bit *n* of the template's bitmask at `+0x14` matched the `0xE4` byte at
  ability-state offset `+0x0D + n` (16 of 16 bytes). The earlier notes attributed one
  more enemy write to `080CDC74` and named `080CBC60` as its getter. The corrected
  [job-field trace](#job-provided-initial-ability-eur) identifies `080CCC48` and records
  the remaining question about the effective job at that earlier write.

  **Enemy template layout** (2026-12-07), from the builder `080CCF9C(unit, template,
  level)` and the five Clan Dip templates compared with the records it built:

  | Template | Use in the builder | Clan Dip check |
  |---|---|---|
  | `+0x00` | unit type → `+0x04`; types 20–23 also set flag `0x1000` in `+0x28` | 1 on all five; the type-20 Biskmatar has flags `0x1001` |
  | `+0x01` | job → `+0x05` and `+0x07` | 11, 2, 33, 31, 39 |
  | `+0x02` | → `+0x08` (secondary set) | 0 |
  | `+0x04` | level variance: a random 0…n is added to the level argument | 0; all built at level 5 |
  | `+0x05`–`+0x07` | → `tile_x`, `tile_y`, `tile_height` | written (1, 3, 0 for the first) and overwritten in the same frame by the battle setup (`08128796`, `0812879C`, `081287C8`, from `081286D8`) with the map placement (9, 4, 1) |
  | `+0x08`–`+0x11` | five u16 item ids, checked by item type | match `equipped_item_0..2` |
  | `+0x12` | u16 stored as a byte at unit `+0x105` | 0 |
  | `+0x14`… | learned-ability bitmask (bits seen up to 126, byte `+0x23`) | 16 of 16 `0xE4` bytes |
  | `+0x28` | reaction ability, as a race-list index → unit `+0x3A` (`080CDAAE`, in `080CD9E8`; 0 keeps the default) | 62 Block Arrows, 41 Counter |
  | `+0x29` | support ability, as a race-list index → unit `+0x3B` (`080CDAB8`) | 127 Concentrate on the first enemy |
  | `+0x2A` | u16 OR-ed into `persistent_status_flags` | `0x8000` → flags `0x8001` |
  | `+0x2C` | nonzero: passed to a name lookup whose pointer goes to `+0x00`; unit `+0x106` = 1 | 0 |
  | `+0x2D` | nonzero: stored at unit `+0x100` | 0 |

  Readings of the unused rows are limited to these five templates; the
  [section below](#battle-unit-fields) settles them on the whole table. `080CDC74` can store `0xE4` into an
  entry chosen through the job getter, as explained in the linked trace. The ROM's only immediate `0xEE` byte stores
  (`08075B6E`, `080768EA`, `08076A50`) go to offset `+0xCC` of a different object, so no
  game code was found that writes `0xEE` to an ability byte. **`0xEE` comes from a cheat**
  (2026-12-07). The 616 loadable debug states with `0xEE` clan ability bytes are the
  user-supplied `royal-valley-final-2026-11-06` snapshots (whose archive README records
  cheat ancestry), two cheat-interface test units and validation units of the late-game
  series e129–e132 (lineage judged by unit names, not re-traced). The related IN-04
  pre-final-battle `.sav` already contains the value. In that 64 KiB
  cartridge save each unit record already holds 144 `0xEE` bytes at record offset `+0x40`
  (40 runs, stride 0x108), so the game reloads the value as stored. The local cheat
  catalog's CodeBreaker entries CH-0060 to CH-0079 ("All Jobs & All Abilities", one per
  clan slot) are halfword slides `4200xxxx EEEE 00000048 0002`: 0x48 halfwords of `0xEEEE`
  from clan slot *k*'s `+0x40`, exactly 144 bytes through `+0xCF`, including the bytes
  past a 142-entry list. Sigmund's `persistent_status_flags` was 4
  while he was away and was written 0 on his return (frame 1,980).

  The USA Prison Break results screen (slot 62, **40 AP**), advanced to the map, wrote
  nothing to the clan array; that clan has `0xEE` everywhere.

- **Knockouts and MP.** A 30,000-frame royal-valley replay (the same input cycle)
  ran until frame 13,251. At frame 6,389 an enemy took a clan unit from 127 HP to 0.
  In the same frame the victim's `kos_suffered` and the attacker's `kos_inflicted` went
  0 → 1, and at frame 6,915 the attacker's `judge_points` went 0 → 1. At frame 10,811
  one enemy's `current_mp` fell 241 → 217 while two clan units lost HP in the same and
  next frame, as an area spell would.

Removal counters other than knockouts (statuses: see below): in these tests only a
successful Parley changed one (result below).
Dismissing a unit does not touch them (2026-12-06): from EUR debug-save slot 1, Party →
No. 4 (Hildegard, Fencer) → Leave Clan → Yes removed her record and moved every later
clan record up one slot (`02000398` took the next unit's fields, and so on) in a single
frame; `other_removals`, `parley_removals` and `oust_removals` stayed 0 on every unit.
Marche's and Montblanc's Leave Clan entries do not act.

Losing and prison did not touch them either:
- EUR debug-save slot 20 (DS-20), flee → **Yes** → defeat → map: no removal counter
  changed. One unit's `persistent_status_flags` went `0x81` → `0x01` after the defeat;
  the dispatched unit's went 4 → 0 when it returned.
- USA slot 6 (DS-06, Totema with a Target All violation), with `--allow-usa`: four
  enemies' `kos_suffered` rose and Marche's `kos_inflicted` went 154 → 158; his
  `judge_points` went 99 → 0 and his flags `0x481` → `0x4E9` → `0x489` around the red card
  and prison. No removal counter changed. At the Game Over (frame 2,674) every clan
  counter became 0 as the game restarted.

The three counters belong to abilities that remove a target from the battle: Parley
(Paladin, ability 91), Oust (Hunter, 181) and Wyrmtamer (Dragoon, 126) and similar
outcomes for `other_removals` (field comments in the reference). No saved battle has
an enemy with these jobs. With the Biskmatar poked into a Hunter or Paladin (2026-12-07),
16 runs with its whole job range learned and 12 with only Oust or only Parley learned
never used them; the AI chose damage or a plain attack. Poking Marche's job bytes
(`+0x07`, `+0x08`, live record and turn copy) during a deployment or later left his
Action menu on the Thief set: the battle menu reads the record when the battle loads.

**Parley raises the target's counter (2026-12-07).** From EUR debug-save slot 1, Marche
was made a Paladin on the world map with `--ram-poke` (`+0x05`/`+0x07` = 3 and his
ability bytes for the Paladin range set to `0xE4`); the Party screen then shows
"Paladin". After travelling to Sprohm, accepting a mission and engaging the nearby clan
("Clan Dip"), his battle Action list held the Paladin abilities (under the label
"Steal"). He moved next to an enemy, "Hans" (record `020033e4`, job 39), and
used Parley:
- At 53/53 HP the preview showed a 0% hit; executed, it failed and no counter changed.
  Poking `parley_removals` on Marche or on Hans, or `+0xF3`/`+0xF5` on Marche, to 5 kept
  the preview at 0%.
- With Hans's current HP (`+0x18`) poked to 10/53 the preview showed 56%. Executed (four
  runs, three with `--rng-seed`), Hans left the map and his own `parley_removals`
  (`+0xF4`) went 0 → 1 in the same frame; Marche's counters did not change.

So the counter belongs to the removed unit, like `kos_suffered`, not to the user. The
reference reads the shared removal hit formula as a target-HP threshold of
`50 + 10 * parley_removals - kos_inflicted`, which matches 0% at 53 HP.

Oust and Wyrmtamer behave the same way, also on the removed unit. From the same map state
Marche was made a Hunter (job 12, race-1 entries 129–140 learned) and, separately, a
Dragoon (job 14, race byte `+0x06` set to 2, entries 12–21 learned); both menus showed the
job's abilities. Against Hans with his HP poked to 10:
- Oust ignored the confirm button while Hans kept his own race; with his race byte
  (`+0x06`) poked to 7 or 16 (monster races) it offered "Do it", then "Hans escaped!"
  and his `oust_removals` (`+0xF5`) went 0 → 1.
- Wyrmtamer accepted Hans only with race 9 (Icedrake, Firewyrm, Thundrake), not 7; then
  "Hans escaped!" and his `other_removals` (`+0xF3`) went 0 → 1 (two runs, one with
  `--rng-seed`).
Marche's counters never changed. Oust therefore targets monsters and Wyrmtamer dragons.
The other three long replays (slots 7, 8 and 12) stopped changing
early, because the input cycle no longer matched their screens.

### Status durations in play

To find states with advanced units, `ffta_unit_probe --summary` loaded every
`.ffstate` under `debug_saves/`: 5,164 files, 3,204 unique by SHA-256. 1,334 load
on EUR and 175 are in battle, with nine distinct unit compositions. Four of those
battles have clan units at level 35–50. Their enemies include an Assassin, a Gunner,
an Illusionist, an Alchemist, a Time Mage and Red, Blue, White and Black Mages.
Thirteen states from those four battles ran for 12,000 frames with the **Wait**
cycle and `--track-fields`. Every changed-field line now also names the ability
being resolved: halfword `+0x10` of the turn struct, named through the ability
catalog and text selector 0.

The actor is the live unit whose `charge_time` was 1000 at that frame (2026-12-05):

| Field | Change | Ability | Actor → target |
|---|---|---|---|
| `silence_duration` | 0 → 3 | 241 Silenshot | enemy Gunner → Soldier (Marche) |
| `charm_duration` | 0 → 3 | 239 Charmshot | enemy Gunner → Soldier |
| `slow_duration` | 0 → 3 | 151 Earth Veil | enemy Ninja → clan Black Mage |
| `haste_duration` | 0 → 3 | 42 Haste | enemy Time Mage → enemy Alchemist, and itself |
| `kos_suffered` / `kos_inflicted` | +1 each | 0 (attack) | an enemy Assassin was knocked out during its own attack turn, and the Soldier's count went 154 → 155 (consistent with a counter-attack; not confirmed on screen) |
| `kos_suffered` / `kos_inflicted` | +1 each | 328 Alpha | royal-valley enemy Li-grim → clan Black Mage |

- Every status was set to 3. Each decrement (silence 3 → 2, haste 3 → 2 → 1: 3 of 3)
  happened in the frame the target's own `charge_time` reached 1000. The durations
  therefore count the unit's turns, not time.
- `charm_duration` went 3 → 0 in the frame the charmed unit lost 76 HP, so damage
  ends charm.
- `kos_inflicted` is a running total: the Soldier's was already 154.

### Which jobs inflict each status

`ffta_unit_probe --abilities` lists each ability with its four effect ids (ability
record bytes `+0x0C..+0x0F`; 1 is filler, 63 is damage) and the jobs that learn it
as an action. Job → ability comes from the EUR race tables at `0x6DF4D4`: one
pointer per race to 8-byte entries, with the u16 ability id at `+4` and the type at
byte 6 and the name's text id (selector 0) at `+0`. Byte 6 is the kind: 1 action
(464 entries), 2 reaction (74, Counter, Reflex), 3 support (72, Shieldbearer,
Doublehand), 5 combo (42, Combat Combo), 4 spell entries (17, Fire, Fira) and 0
fillers. Job bytes 46/47 give the job's 1-based
range in its race's list. Only type-1 entries are counted.

The replays below confirmed one effect id per status. The other rows group
abilities by the same effect id or by their names (marked *inferred*).

| Status | Effect id | Jobs and abilities | Evidence |
|---|---|---|---|
| silence | 110, 111 | Gunner (Silenshot 110), Ninja (Water Veil 110), Time Mage (Silence 111), Assassin (Aphonia 111); Templar (Silence) | observed |
| charm | 140 | Gunner (Charmshot); Kiss, learned by no job | observed |
| slow | 103, 104 | Ninja (Earth Veil 103), Time Mage (Slow 104), Assassin (Ague 104); Totema (Spellbind 103) | observed |
| haste | 105 | Time Mage, Templar (Haste) | observed |
| sleep | 97 | Red Mage (Sleep), Assassin (Nightmare), Animist (Sheep Count) | observed |
| confuse | 93 | Ninja (Fire Veil), Gunner (Confushot) | observed |
| doom | 170, 171 | Assassin (Nightmare), Fencer (Checkmate), Sniper (Death Sickle); monster Life Render 171 | observed |
| addle | 132, 188 | Ninja, Assassin (Oblivion 132, observed); Hunter (Addle 188, inferred) | observed |
| shell | 45 | White Mage (Shell) | observed |
| protect | 78 | White Mage (Protect) | observed |
| stop | 48, 47 | Time Mage (Stop 48, observed); Assassin (Shadowbind), Juggler (Ring), Runeseeker (Stillness), Gunner (Stopshot 47) | observed once |
| immobilize | 73 | Archer (Aim: Legs) | observed |
| disable | 69, 27 | Archer (Aim: Arm 69, observed); Ninja (Earth Veil 27), Totema (Spellbind 27), monster Hand Slap 27: never set | observed |
| blind, poison, toad, zombie | — | see `--abilities` output | inferred |

Nightmare carries both 170 and 97 and set doom and sleep. Earth Veil carries 103
and 27 but set only slow.

Measurements (2026-12-05): `--auto-wait` passes each player turn with **Wait** by
reading the battle-command cursor byte `0x0202DDE1` (0 Move, 1 Action, 2 Wait,
3 Status) and pressing Down until it is 2. It replayed the 93 debug states that are
in battle with a unit at level 40 or more, 10,000 frames each, with `--track-fields`.
Results on the live unit arrays (the turn copies at `0x020159F0` count down and
reset within single frames and were ignored):

- Every set value was 3: addle 1, charm 2, confuse 1, doom 2, haste 2, shell 7,
  silence 1, sleep 2, slow 5.
- Every decrement of a live duration (shell 7, haste 2, slow 2, silence, confuse,
  addle, doom 1 each) happened in the frame the target's own `charge_time` reached
  1000. Doom also counted down once at another frame.
- Sleep ended in the frame the target lost HP (2 of 2), as did charm and one slow.
- One unit's doom and confuse both went to 0 when its HP returned to maximum with no
  ability being resolved, probably at the end of the battle; not checked on screen.
- Knockouts: `kos_inflicted` and `kos_suffered` rose together for Omega (4),
  Death (2), Thundaga, Firaga, Mug, Heart Render and 6 plain attacks.

A second pass (`--rng-seed HEX` overwrites the RNG word `0x030034B0` after loading)
replayed 12 states of the main advanced battle with 8 seeds each and 5 states of the
Time Mage battle with 4 seeds, 15,000 frames each (116 runs):

- Every status but stop was again set to 3: silence 10 (Water Veil 5, Silence 2,
  Silenshot 2, Aphonia 1), slow 13, protect 9, confuse 5, haste 5, shell 4, doom 4,
  addle 3, sleep 3.
- **Stop** (Time Mage's Stop) set `stop_duration` to **2**, in one run. It fell 2 → 1
  at a frame where the stopped unit's live CT was rewritten 740 → 332, not at its own
  turn, and 1 → 0 in the frame its CT reached 1000.
- Decrements at the target's own turn: 54 of 62.
- Sleep ended on HP loss 3 of 3; confuse, addle and slow also ended on HP loss
  (1, 1 and 3 times).
- A knockout cleared doom (Omega: HP 210 → 0, doom 2 → 0, `kos_suffered` 0 → 1). No
  doom countdown reached 0 within the replays.

A third pass replayed the 34 summarized battle states with an enemy Archer or Totema,
with three RNG seeds each (102 runs, 15,000 frames):

- Aim: Legs set `immobilize_duration` to 3 (22 times); all 44 decrements and 20 clears
  fell at the target's own turn, so immobilize lasts its three turns.
- Aim: Arm set `disable_duration` to 3 (2 times). Damage did not end it (26 → 16 → 7
  HP kept 3 → 2), but a knockout cleared it in the same frame both times.
- Shell was set 62 times; its 80 decrements and 8 clears were all at the target's turn.
- No Totema used Spellbind.

Blind, poison and toad have no duration byte: they are bits of `live_status_flags`
(`+0xE8`, typed as an address in the field table, so `--track-fields` skipped it).
`--track-raw` prints every changed byte of the live slots; seven replays rerun with
it, chosen because they resolved those abilities, gave:

| Byte | Bit | Set by |
|---|---|---|
| `+0xE9` | 0 (`0x01`) | Toad (Alchemist) → **toad** |
| `+0xE9` | 1 (`0x02`) | Abyss (2) → **poison** |
| `+0xE9` | 2 (`0x04`) | Blackout (Archer), Blindshot (Gunner) → **blind** |
| `+0xE9` | 3 (`0x08`) | Zombify (Vampire) → **zombie** |
| `+0xEA` | 6 | Earth Veil (also sets `slow_duration`) |
| `+0xEB` | 0 | Shell (2) |
| `+0xEB` | 6 | Aim: Legs (also sets `immobilize_duration`) |
| `+0xEC` | 0 | Oblivion (also sets `addle_duration`) |

So the flags mirror the durations: each status has a bit, and timed statuses also
have a turn counter. A knockout cleared the blind bit (one unit) and the poison bit
(another) in the frame its HP reached 0; the shell and immobilize bits were cleared
at turn changes. Per-turn poison damage was not isolated: the poisoned
units also took other damage.

**Zombie** (2026-12-07). No class in the race lists has Zombify as an action (type 1);
it is entry 8 of race 17's list with type 4, inside the range of job 69 (Vampire,
entries 5–9). No saved battle has a Zombie or Vampire. The enemy Biskmatar at
`02002FC4` was turned into a Vampire with `--ram-poke` (job bytes `+0x05`/`+0x07` = 69,
race `+0x06` = 17, ability bytes cleared and entries 5–9 set to `0xE4`) in five battle
states that pass turns under `--auto-wait`. Their unchanged copies all advanced.
In 15 interrupted 15,000-frame runs with RNG seeds it used Zombify once (the same
event in two runs from identical states): `+0xE9` bit 3 was set on clan unit `02000188`, with no change to
`zombie_countdown`. The unit lost HP afterwards (226 → 88 → 72) and was not knocked
out within the run, so the countdown and the cure behaviour were not observed.
Type-4 race entries were not counted in the job → status table above.

**Zombie knockout and revival** (2026-12-07). In the Clan Dip engagement described under
[field names in ordinary play](#field-names-in-ordinary-play), the enemy Hans
(`020033e4`) got `+0xE9 = 0x08` and 1 HP by `--ram-poke`, and Marche knocked him out with
Fight:
- In the KO frame his `zombie_countdown` (`+0xD8`) went 0 → 3, together with
  `kos_suffered` 0 → 1 and Marche's `kos_inflicted` +1; a "3" appears over the body. The
  same KO without the zombie bit left the countdown at 0 (two runs each).
- With `--auto-wait` the live countdown fell 3 → 2 → 1 → 0 at frames 1,354, 5,671 and
  9,092 of the replay, apparently once per turn that the KO made him skip (see `+0x101`
  below). His slot in the battle struct (`02015c00`) counted the same value down to 0 in
  consecutive frames, during the repeated ticks described under **CT in the copies**.
- 43 frames after reaching 0, his `current_hp` went 0 → 26 (half of 53, rounded down).
  At frame 9,200 `+0xE9` was still `0x08` and `kos_suffered` still 1; `+0x101` (below)
  had gone 1 → 2 in the frame the countdown reached 0.
So a knocked-out zombie returns with half HP after three of its turns and stays a zombie.
The battle then ended in defeat (Marche fell); the cure behaviour was not observed.

**`+0x101` counts turns taken** (2026-12-07). In the same replay every deployed unit's
`+0x101` rose by one in the frame its turn began, the same frame as its own status
decrements (Marche's `immobilize_duration` 3 → 2 with `+0x101` 1 → 2, and so on): 15
increments over 10,000 frames, by one each. Benched clan units kept 0. The KO'd Hans was
the exception: his three countdown steps came in frames where another unit's turn began,
without touching his `+0x101`; it rose 1 → 2 only when he revived. So `+0x101` counts the
turns a unit actually takes in the current battle, and a knocked-out unit's turns pass
without counting.

### Status flags and their accessors (EUR)

The six live status bytes `+0xE8..+0xED` have corresponding getter and setter
families, except that `+0xE8` bit 0 has no accessor in this family. The
[reference map](development/DECOMP_REFERENCE_TODO.md) identifies these families;
the EUR getters run from `080D1308` to `080D1758` and the setters from
`080D1770` to `080D1DD4` (USA + `0x3A54` for the mapped accessors).
`ffta_unit_probe --disasm` checked 93 accessors on EUR (2026-12-07): each one
loads exactly the expected byte and tests or writes exactly the expected mask.
A [later independent trace](#scene-flag-and-unit-marking-eur) confirms the
previously omitted 94th accessor: `080D1758` reads `+0xED` bit 7, paired with
setter `080D1DD4`. Getters are 24 bytes (`add r0,#byte; ldrb; and mask; bool`),
and setters clear the bit, then set it again when `r1` is non-zero.

Status names come from the USA decompilation's behaviour evidence (effect handler →
setter). Bold names were also observed in EUR play, as a live bit or a duration ([status durations](#status-durations-in-play),
[which jobs inflict each status](#which-jobs-inflict-each-status)). An arrow gives the
status's turn-duration byte.

| byte | bit 0 | bit 1 | bit 2 | bit 3 | bit 4 | bit 5 | bit 6 | bit 7 |
|---|---|---|---|---|---|---|---|---|
| `+0xE8` | — | Quicken | Auto-Life | Regen | Astra | Reflect | Petrify | Berserk |
| `+0xE9` | **Frog** | **Poison** | **Blind** | **Zombie** | Conceal | Defending | Boost | Hibernate |
| `+0xEA` | Advice | Mow Down speed penalty | Morphed | Cover | **Doom** → `+0xD9` | **Haste** → `+0xDA` | **Slow** → `+0xDB` | **Stop** → `+0xDC` |
| `+0xEB` | **Shell** → `+0xDD` | **Protect** → `+0xDE` | **Sleep** → `+0xDF` | **Silence** → `+0xE0` | **Confuse** → `+0xE1` | **Charm** → `+0xE2` | **Immobilize** → `+0xE3` | **Disable** → `+0xE4` |
| `+0xEC` | **Addle** → `+0xE5` | Expert Guard | Speed Down | Attack Up | Attack Down | Magic Up | Magic Down | Defense Up |
| `+0xED` | Defense Down | Resistance Up | Resistance Down | Controlled | Petrify critical-HP snapshot | *unnamed* | *unnamed* | *unnamed* |

- **Durations.** Thirteen getter/setter pairs, 8 bytes apart, read and write
  `+0xD9..+0xE5`. Getters are at `080D1DFC..080D1E5C` and setters at
  `080D1E74..080D1ED4`; all 26 were checked on EUR.
- **Status links.** `+0xD8` is the Zombie revival countdown ([Zombie, above](#which-jobs-inflict-each-status)).
  `+0xE6` is a status link id (Cover stores the protected unit's `+0x104`), and
  `+0xE7` packs the last two distinct target ids in nibbles, starting at `0xFF`.
  These two are USA leads, not yet observed on EUR.
- **Unnamed bits.** `+0xED` bits 5–7 stay unnamed in the reference. Bit 6 excludes a
  unit from CT charging, targeting and the [command `60` cleanup selection](rom_data_scripts.md#zero-hp-actor-cleanup-command-60-eur),
  but no retail code sets it.
- **Persistent flags** (u16 `+0x28`). The EUR getters were checked at
  `080CBB98..080CBCBC` (USA + `0x3958`). Their masks are `0x0004`, `0x0008`,
  `0x0020`, `0x0040` (Yellow Card), `0x0100`, `0x1000` (also set by template types
  20–23), `0x2000`, `0x4000` and `0x8000` (AI-controlled side). A tenth getter in
  the same family, `080CBC4C`, tests `0x0010`; the dispatch roster skips units with
  it set ([dispatch rating](#mission-dispatch-rating-eur)). `0x0800` is the
  persistent Zombie bit. It has no getter in this family, and the Zombie test
  `08134588` accepts it. The [`0x0100` flag](rom_data_scripts.md#unit-actor-population-flag-command-37-eur)
  is set by event command `37` and skips one actor-population path.

### AI ability evaluator at runtime

The reference's AI ability evaluator `(user, target, ability, flag)` is the EUR
function `080C6B58`. DREF-03 found it through its single caller; it is an edited
version, with 3,512 of 3,712 compared bytes equal. Static reading of the EUR code
gives two jump tables with the same sizes as USA: 8 entries at `080C6D14` and 92
at `080C6EBC`. Before the 92-way jump (`080C6EB4`) the index is
`*(u16 *)r6 - 1`, checked against `0x5B`.

`ffta_unit_probe` hooks the evaluator and the jump. A 10,000-frame replay of a
private EUR battle state held Down, Down, A, A every 400 frames to pass player
turns with **Wait**; captured frames confirmed the Wait. Results:

- The evaluator ran 127 times; 77 returned nonzero. All returns were 0 or 1.
- Each user was an enemy-side live unit (`02002FC4 + 0x108·k`) whose CT was 1000
  or more at the call. Five units called it; the type-20 unit in the last slot
  never did. Each user tried its candidate actions against every live unit as
  target. The flag argument was always 0. Enemy tile positions changed after
  their turns.
- The ability argument points to EWRAM records spaced 0x14 bytes apart
  (`02010270`, `02010284`, …). Their first halfword was 0, 293 or 294. At the
  jump `r6` was always argument + 4, and its halfword was 21 (73 jumps) or 28
  (11 jumps). The jump target equaled the table entry for that index every time.
  These records are not copies of the ability table: ability 0 is an empty row,
  and the ROM effect bytes at +0x0C of abilities 293 and 294 do not contain 21
  or 28. Their meaning is not established.

The reference's AI rules (MP check, the half-HP rule for class-2 abilities,
priority bytes) and its strategy profiles remain leads. The probe shows where
to observe them; it does not test each rule.

#### Rule checks by edited re-runs

`ffta_unit_probe --ai-variants N` tests individual rules. At each of the first N
distinct (user, target, first halfword) evaluator calls it saves the machine,
re-runs the same call with one edit, then restores the state and lets the game
continue. The edits are none, target HP just below half (`max/2 − 1`), target HP
exactly half (`⌈max/2⌉`) and user MP 0. It prints the ROM ability record's byte
4 (`mp_cost`) and byte `0x19` (the reference's AI behavior class), treating the
first halfword as the ability id.

Results from three replays (168 distinct calls). The slot-8 Wait replay gave
102 calls. The two final-battle states gave 53 and 13: those replays pressed
Start and confirmed with A at deployment, then used the same Wait cycles from
frame 1,150, and captured frames confirmed the route.

- Every unedited re-run returned the same result as the real call that followed.
- **Half-HP rule:** 17 calls used class-2 abilities (294, 122, 326). In the two
  that returned 1 (ability 294 in one state, ability 122 in another), HP below
  half turned the result into 0, while HP exactly half kept 1. For example, a
  target with 396 max HP stayed accepted at 198 HP and was rejected at 197. None
  of the 151 calls with class 0 or 1 changed with HP. This matches the
  reference's rule (class-2 abilities are rejected when current HP is below half
  of max HP) on two positive cases with no counterexample. It also supports
  reading the first halfword as the ability id.
- **MP cost:** setting the user's MP to 0 changed none of the 168 results,
  including abilities with ROM costs 6–32. So with flag 0 this evaluator does
  not make the reference's MP check; any MP check happens elsewhere, or only on
  another path. The next section shows that EUR never takes the flag ≠ 0 path.

#### The evaluator flag is always 0

The evaluator has one caller, `080C40C0`. Its flag (`r3`) is bit 3 of byte
`0x54AF` of the AI context, a global at `020101F8`; the probe's
`--reg-at 80c40b8:3` read the byte address as `020156A7` on all 122 calls in
slot-8. `--watch-writes 20156a7-20156a8` recorded every store to that byte in
12,000-frame replays of slot-8 and the royal-valley slot-2 and slot-3 states. The
only stores were:

- a word fill of zero from the IWRAM routine `03005E8E`, called from `080C3BF6`;
- bit 0 at `080C42E8`;
- bit 4 at `080C444A`.

Nothing set bit 3. The ROM agrees. Every load of the offsets `0x54AC`–`0x54AF`
in the AI code is followed by a byte read or a single-bit update:

| Site | Effect on byte `0x54AF` |
|---|---|
| `080C3C6E` | set bit 2 |
| `080C3C94` | set bit 6 |
| `080C42E6` | set bit 0 |
| `080C4446` | set bit 4 |
| `080C4DEA` | set bit 1, clear bit 2 |
| `080C40BA`, `080C45CE` | read bit 3 (evaluator flag, and a branch before reading bit 6) |
| `080C4238` | read bit 6 |

No code path sets bit 3, so in EUR the evaluator always runs with flag 0, and
the reference's flag-dependent checks (including its MP check) are unreachable.
The static search covers those literals and the 29 loads of the context base
`020101F8`: none of the accessors writes within `0x54AC`–`0x54AF` except
`080C4DEA`. An address computed some other way would escape the static search;
the runtime watch saw no such store.

#### AI priority

The reference's priority predicate (`sub_0812F1DC`) is EUR `08132E64`, found by
the mapper with BL and literal words masked. The evaluator calls it at
`080C6E38` with the low 16 bits of `r7`. The probe logs every predicate call
(argument, result, and whether it ran inside an evaluator call). It can also
re-run an evaluator call with the predicate's result forced, or replace ROM
bytes in the interpreter's in-memory copy (`--rom-poke OFFSET:VALUE`, applied
after the state loads; the file is never changed). Results on the slot-8 Wait
replay, with the predicate counts also taken from the two final-battle replays:

- **The predicate gates the evaluator.** Forcing its result to 0 turned every
  accepted call into 0. Forcing 1 accepted the calls that it had rejected.
- **Its argument is byte `0x10` of the action record** passed to the evaluator.
  This held on all 80 predicate calls in those re-runs. That byte is filled
  before the evaluator runs, so editing ROM during the call changes nothing.
- **Sources of that byte.** For an ability action it is the ability's ROM byte
  `0x1A` (`metadata28`), or 100. For the ability-0 action it is byte `0x32` of
  the user's job record (`metadata52`), or 100; byte `0x32` is not one of the
  48 getter properties. Edits made before the run proved both sources. Job 63
  byte `0x32` 65→44 and job 48 byte `0x32` 30→77 changed those users'
  ability-0 values to 44 and 77; ability 293 byte `0x1A` 60→57 changed its
  value to 57. Values not edited were unchanged. When the byte is 100 instead
  is described below.
- **The predicate's law at the ends.** Argument 100 returned 1 in all 84 + 59
  logged calls. Argument 0 (made by setting ability 293 and job 62 to 0)
  returned 0 in all 10 calls. Values in between gave both results, as a random
  test would. The keep rate (about `priority/100` in the reference) is not
  measured here.

#### Where priority 100 comes from

`--watch-writes 2010000-2010800:64` records every store of 100 into the
action-record area. In the phase-three replay all such stores come from one
instruction, `080C6B2E`. It belongs to EUR `080C61D8` (USA `080C2940`, shift
+0x3898), which is called from `080C4014` and `080C4022`. The reference
describes that USA function as the candidate sort; it does not mention this
store.

At the end of the function there is a loop over an array of candidate groups:

| Field | Location |
|---|---|
| Group array | `[sp+0x24]` |
| Group size | `0x328` bytes |
| Group count | u16 at array `+0x2908` |
| Group word 0 | a pointer, stride `0x90`: the same per-target structures as the banner entries |
| Candidates | at group `+4`, stride `0x14`, at most 40; count u16 at group `+0x324` |
| Candidate fields | ability id `+0`, signed value `+0x0C`, priority `+0x10`; others below |

The loop loads `r9 = 100` (`080C6A88`) and, per group:

1. If there are at least two candidates and the first one's value is positive,
   it walks forward. It remembers the last candidate whose value has the same
   sign as the remembered one, skipping zeros. At the first sign change, the
   remembered candidate gets priority 100.
2. The last candidate of every group gets priority 100.

The 100 makes the priority predicate keep that candidate always, so the random
filter can never empty a group. `ffta_unit_probe --dump-candidates` prints every
group before (`080C6A6E`) and after (`080C6B3A`) the loop. The rule above
predicted the result for all 110 groups: 39 in phase three, 71 in slot-8.

In those dumps the damage actions have positive values; abilities 26 and 27
had negative values in one slot-8 group. That group (−105, −96) does not start
positive, so only its last candidate got 100. No group had the positive-then-
negative order that triggers step 1 there. At this point the candidates are not
always in priority order (26 of 110 groups).

A wider run (2026-12-08) requested 1,500 `--dump-candidates --auto-wait` frames
for each of 302 private battle states. Its original analysis kept the last
before and after record for each state, frame and group key: all 834 retained
keys matched the rule. In 28 of them step 1 marked a candidate other than the
last. For example, a river-map group of abilities 177, 173, 0, 172 with values
104, 90, 103, −100 left with priorities 80, 80, 100, 100: ability 0 (the last
positive before −100) and the last candidate. Another (0, 172, 177 with 105,
−100, 105) gave 100, 30, 100. The later comparison below also retains repeated
occurrences of a key.

#### Standalone priority-rule trial

The experimental [Rust model](../scripts/ffta_priority_trial.rs) applies this
priority assignment to one already-decoded group. It leaves an empty group
unchanged. For a nonempty group it sets the last priority to 100; if the
first signed value is positive and a later one is negative, it also sets the
last positive priority before that first negative to 100. Zeros in between
are ignored. The function preserves the candidate values and all other
priority bytes. It neither reads nor writes guest memory and is not connected
to the game or asset pipeline.

The authenticated EUR instruction window `080C6A6E`–`080C6B3A` was decoded
in `dref2-priority-decode-auiqgo3o`. Static proof and the standalone Rust
suite passed in `dref2-priority-formatted-ul9n_wgc`, including empty groups,
signed boundaries and all 9,841 sign patterns through eight candidates. Run
the synthetic suite without a ROM or saved state:

```sh
rustc --edition=2021 --test scripts/ffta_priority_trial.rs -o /tmp/ffta-priority-trial-tests
/tmp/ffta-priority-trial-tests
```

The companion [comparison tool](../scripts/ffta_priority_compare.rs) reads an
existing `ffta_unit_probe --dump-candidates` log. It pairs before/after groups
with the same frame and group number, checks that their group pointer and
record counts agree, and compares every record byte with the modeled result.
It reports the first difference and rejects malformed records, conflicting
text and raw bytes, duplicate unmatched groups, unmatched groups, and logs
with no candidate records. A key can occur again after its previous pair has
been matched. The tool does not create a capture or run the game:

```sh
rustc --edition=2021 scripts/ffta_priority_compare.rs -o /tmp/ffta-priority-compare
/tmp/ffta-priority-compare path/to/probe.log
# Pass - instead of a path to read standard input.
```

The comparator's 12 Rust tests and file/stdin command checks passed with
invented logs in `dref2-priority-comparator-formatted-3sq44ch5`. A capture whose two
halves fall in different frames cannot be paired by this tool. The probe caps
captured groups, records and lines; a successful comparison covers only the
records present, and cannot detect complete pairs omitted from the log.

The previously recorded corpus was compared directly with the Rust model in
`dref2-recorded-priority-corpus-z60ptzjn`, without rerunning the game. The
comparison processed each file independently and removed only the historical
state-name prefix from its candidate lines. All 1,263 logged before/after
group occurrences matched, covering 2,639 candidate records and every byte of
each 20-byte record. These occurrences include 429 repeated keys in addition
to the 834 distinct state, frame and group keys reported earlier; repeated keys
are not necessarily different battle situations. Each nonempty file had one
distinct state prefix.

Of the 302 historical output files, 76 contained candidate lines and 226 were
empty. The capture script filtered its output and suppressed command failures,
so these files alone do not prove every requested run completed or that no
events were omitted. The comparison covers only recorded, paired data; it does
not treat an empty file as a successful gameplay case. Shadow execution beside
the guest, other AI behavior, gameplay, Windows and device validation remain
open. No native dispatch or guest fallback was changed.

#### Status-effect gates

Many evaluator effect cases test `Rand() % 101` against a fixed threshold. A
static scan counts every `movs rX, #0x65` (101) followed within 24 bytes by
`cmp #0x0A` or `cmp #0x31`. The scan covers the 92 case bodies from table
`080C6EBC`, which span `080C702C`–`080C8012` in EUR and `080C3794`–`080C477A`
in USA (same size). Both ROMs have 42 gates with threshold 10 and 43 with
threshold 49. The reference reads these as about 11% acceptance for
self-targets and 50% for other targets. Its USA strategy profiles edit these
two constants together with the priority bytes. In EUR the constants and their
number are the same, so those levers sit in the same places relative to the
evaluator. The profile tool itself patches USA ROMs and is outside this port.

#### Effect cases and status bits

Each ability record carries four raw effect ids (bytes `+0x0C..+0x0F`). The raw id
indexes a table of 4-byte descriptors that starts right after the ability table, at
EUR `087133F8`. Descriptor byte `+0x01` is an **internal case ID**. The
evaluator switch at `080C6EBC` covers cases 1–92. Of the 211 physical
descriptors, 194 distinct IDs occur in the four effect slots of the 347
physical ability records. Three of these IDs (0, 1 and 194) have case 0.
Several raw IDs share one case, for example
Poison 125 and Poison Claw 124 → case 61, or Blind 87 and Blindshot 85 → case 35.

The other three descriptor bytes select original routines (2026-12-08). Each one
indexes a table of Thumb function pointers, and the reads were seen in the enemy-turn
replay (`--watch-reads` on the descriptor table):

| byte | table | entries | read at | role |
|---|---|---:|---|---|
| `+0x00` | `083AD638` | 29 | `08134C56`, `08134C9C` | Effect handler. The largest stored value, `0x1C`, takes a separate path |
| `+0x02` | `083AD6AC` | 32 (max used 31) | `081350D4`, `0813510C` | Hit chance. A nonzero callback byte becomes 100 if target `+0xEA & 2` is set |
| `+0x03` | `083AD72C` | 46 (max used 44) | `081357B4` | [Amount callback](#effect-amounts-and-unit-writes-eur). The clamp at `08135768` is specific to slot 45, unused by these descriptors |

Among the 194 referenced descriptors, `+0x03` is 0 on status-only effects (Poison 125, Blind 87,
Esuna 38, Quicken 29) and non-zero where an amount exists: damage 63 uses 30,
Ether 36 uses 34, Elixir 162 uses 22, Gil Toss 26 uses 2. Poison 125 and Poison
Claw 124 share case 61 but use hit routines `0x15` and `0x18`. The individual
routines are not read one by one.

The table below was derived on EUR (2026-12-07) by joining three things:

- every ability's raw effects, except filler 1 and damage 63, through the
  descriptor table;
- each case body's Thumb `BL` targets, matched against the verified
  [status accessors](#status-flags-and-their-accessors-eur);
- the `Rand() % 101` gate scan from [status-effect gates](#status-effect-gates).

"Reads" gives the status bits the evaluator tests before scoring a case, written
`byte.bit` (`EB.7` is `+0xEB` bit 7). Ability names are followed by their raw effect
ids. Names with text placeholders are omitted, and longer lists are truncated.

| case | gate | reads | abilities (raw effect ids) |
|---|---|---|---|
| 1 |  |  | Earth Veil 27, Hand Slap 27, Spellbind 27, Suffocate 28 |
| 2 |  |  | Quicken 29, Smile 29 |
| 3 | yes | `EC.3` `EC.5` `EC.7` `ED.1` | Dragon Force 30 |
| 4 |  |  | Doom Archer 31 |
| 5 |  |  | Matra Magic 32 |
| 6 |  |  | Knife 33 |
| 7 |  |  | Judge 34, Judge Sword 208 |
| 8 |  |  | Exodus 151, Heart Render 35, Magic Hammer 35, Magicbreak 35, Manastrike 35, +3 |
| 9 |  |  | Elixir 162, Ether 36 |
| 10 | yes | `E8.4` | Astra 37, Mog Shield 37 |
| 11 |  |  | Chakra 38, Esuna 38, First Aid 38, Mog Aid 38, Nurse 38, +2 |
| 12 | yes | `E9.0` | Frogsong 40, Poison Frog 39, Toad 40 |
| 13 |  | `E9.0` | Maiden Kiss 41 |
| 14 |  |  | Cover 42 |
| 15 | yes |  | Gil Toss 26 |
| 16 |  |  | Draw Weapon 17 |
| 17 | yes | `EA.0` | Advice 44 |
| 18 |  |  | Elementalshift 46 |
| 19 | yes | `EA.7` | Ring 48, Shadowbind 48, Stillness 48, Stop 48, Stopshot 47 |
| 20 | yes | `EC.2` | Howl of Rage 49, Shadowstick 49, Speedbreak 49, Warcry 49 |
| 21 |  |  | Adrammelech 153, Angel Whisper 180, Backdraft 18, Beatdown 66, Blitz 65, +67 |
| 22 | yes | `EB.7` | Aim: Arm 69, Dagger 68, Fire Whip 68, Resonate 4 |
| 23 |  | `EB.7` | Bandage 70 |
| 24 | yes | `EB.6` | Aim: Legs 73, Goo 73, Heavy Dust 72, Wood Veil 72 |
| 25 |  | `EB.6` | Bandage 74 |
| 26 |  |  | Furycircle 75, Mog Attack 75, Presence 75, Rush 75, Tremor 75 |
| 27 | yes | `E8.7` | Catnip 77, Firebomb 76, Provoke 155 |
| 28 | yes | `EA.5` `EA.7` `EA.6` | Hastebreak 79 |
| 29 |  | `EB.7` `EB.6` `E9.2` `E8.7` | Aim: Vitals 80 |
| 30 |  | `EB.7` `EB.6` `EA.6` `EA.7` | Acid 81 |
| 31 | yes | `E8.3` | Aura 195, Kirin 165 |
| 32 | yes | `E8.5` | Carbuncle 82, Reflect 82 |
| 33 | yes | `E8.2` | Angel Whisper 166, Aura 166, Auto-Life 166 |
| 34 |  |  | Mog Peek 83, Sensor 83 |
| 35 | yes | `E9.2` | Blackout 87, Blind 87, Blindshot 85, Devil Gaze 86, Metal Veil 85, +3 |
| 36 |  | `E9.2` | Eye Drops 88 |
| 37 | yes | `EA.1` | Mow Down 22 |
| 38 |  |  | Angel Whisper 168, Chakra 91, Cuisine 89, Cura 168, Curaga 168, +26 |
| 39 |  |  | Full-Life 14, Phoenix 14 |
| 40 |  |  | Aim: Wallet 43, Mug 192 |
| 41 | yes | `EB.5` `EB.4` | Ball 95, Confushot 93, Evil Gaze 169, Fire Veil 93, Stare 94 |
| 42 | yes | `EA.4` | Black Ingot 13, Checkmate 170, Death Sickle 170, Kiss 170, Life Render 171, +1 |
| 43 | yes | `EA.6` `E9.2` `EB.4` `EB.3` `E9.0` `E9.1` `EB.2` | Bad Breath 96 |
| 44 |  |  | Burial 183, Exorcise 183, Oust 187, Parley 157, Wyrmtamer 191 |
| 45 | yes | `EB.2` | Azoth 201, Chroma Gem 8, Night 161, Nightmare 97, Sheep Count 97, +1 |
| 46 | yes | `E8.6` | Blaster 98, Break 98, Rockseal 98 |
| 47 |  | `E8.6` | Soft 99 |
| 48 | yes | `ED.0` `ED.2` | Guard-Off 100 |
| 49 |  |  | Aim: Armor 101 |
| 50 | yes |  | Death 173, LV5 Death 148, Last Breath 173, Roulette 172 |
| 51 | yes | `EA.6` | Ague 104, Earth Veil 103, Sliprain 103, Slow 104, Spellbind 103 |
| 52 | yes | `EA.5` | Haste 105, Red Spring 9 |
| 53 |  |  | Amber Gleam 106, Blue Screw 10, Dispel 106, Holy Sign 106, Hunting 10, +1 |
| 54 |  |  | Soundwave 107 |
| 55 | yes | `EC.1` | Expert Guard 108 |
| 56 | yes | `EB.3` | Aphonia 111, Devil Gaze 110, Silence 111, Silenshot 110, Water Veil 110 |
| 57 |  | `EB.3` | Echo Grass 112 |
| 58 |  |  | Hibernate 113 |
| 59 | yes |  | Steal: Ability 122, Steal: Access. 117, Steal: Armor 118, Steal: EXP 116, Steal: Gil 115, +4 |
| 60 | yes | `E9.4` | Conceal 123 |
| 61 | yes | `E9.1` | Abyss 124, Beso Toxico 124, Bio 124, Green Gear 11, Miasma 124, +4 |
| 62 | yes | `E9.1` | Antidote 126 |
| 63 | yes |  | Zombify 127 |
| 64 |  |  | Holy Water 128 |
| 65 | yes |  | Munch 176 |
| 66 | yes |  | Aim: Weapon 129 |
| 67 | yes |  | Drop Weapon 156 |
| 68 |  |  | Life 15, Phoenix Tail 15, Raise 15, Revive 15 |
| 69 | yes | `EC.4` | Circle 130, Logos 130, Powerbreak 130 |
| 70 | yes | `E9.6` | Boost 131, Cheer 131 |
| 71 | yes | `EC.0` | Addle 188, Oblivion 132 |
| 72 | yes | `ED.0` | LV3 Def-less 146 |
| 73 | yes | `EC.7` | Mighty Guard 133 |
| 74 |  |  | Capture 189 |
| 75 |  |  | Hurl 134 |
| 76 | yes | `EC.6` | Circle 136, Logos 136, Mindbreak 137 |
| 77 | yes | `ED.2` | LV3 Def-less 147 |
| 78 | yes | `ED.1` | Mighty Guard 138 |
| 79 |  |  | Cureall 139 |
| 80 | yes | `EB.4` `EB.5` | Charmshot 140, Cupid 142, Kiss 140, Logos 142, Tail Wag 142 |
| 81 |  |  | Blank Card 143, Lawshift 143 |
| 82 | yes | `EB.1` | Barrier 78, Protect 78, Yellow Spring 3 |
| 83 | yes | `EB.0` | Barrier 45, Shell 45, Yellow Spring 5 |
| 84 |  |  | Defense 135, Mog Guard 135 |
| 85 |  |  |  |
| 86 |  |  | Bomb 193, Bug 193, Dragon 193, Fairy 193, Flan 193, +8 |
| 87 |  |  | Bomb 200, Bug 200, Dragon 200, Flan 200, Floateye 200, +4 |
| 88 |  |  | Abate 203 |
| 89 |  |  | Bind 204 |
| 90 |  |  | JP Gift 205 |
| 91 |  |  | Yellow Clip 206 |
| 92 |  | `28:0040` | Yellow Card 207 |

- **Inflict and cancel pairs.** Each inflicting case has a neighbour, one id higher,
  that tests the same bit without a gate: 12/13 Frog and Maiden Kiss, 22/23 Disable and
  Bandage, 24/25 Immobilize and Bandage, 35/36 Blind and Eye Drops, 46/47 Petrify and
  Soft, 56/57 Silence and Echo Grass. 61/62 Poison and Antidote also pair, but the
  scan finds the gate in both.
- **Composite cases** test several bits. Dragon Force (3) tests the four "Up" bits.
  Hastebreak (28) tests Haste, Stop and Slow. Bad Breath (43) tests the seven statuses
  it inflicts. Aim: Vitals (29) and Acid (30) test what they inflict, and Guard-Off (48)
  tests Defense Down and Resistance Down.
- **No status read.** Cases 1–2, 4–9, 11, 14–16, 18, 21, 26, 34, 38–40, 44, 49, 50,
  53, 54, 58, 59, 63–68, 74, 75, 79, 81 and 84–91 call no status accessor. They
  include damage (21), healing (11, 38), revival (39, 68), stealing (40, 59) and
  removal (44: Parley, Oust, Wyrmtamer, Burial and Exorcise, which matches the
  [removal counters](#field-names-in-ordinary-play) measured in play). Zombify (63)
  reads no single status accessor. After the gate it skips targets whose persistent
  `+0x28` (stat `0x1B` through `080CB7FC`) has `0x0800`. It then calls `08134CC4`,
  a wrapper of the Zombie test `08134588`: 1 if persistent `0x0800` is set,
  otherwise the live getter `080D13F8` (`E9.3`). Checked on EUR by disassembly.
- **Yellow Card (92)** reads persistent `+0x28` mask `0x0040`. Its neighbour
  Yellow Clip (91) is the switch's shared exit and has no body of its own.
- **Statuses without a test.** Cover (14), Hibernate (58), Defending (84), Controlled
  (86) and Morphed (87) have abilities, but their cases test no status bit. Expert
  Guard (55) does test `EC.1`.

The [descriptor table](#effect-cases-and-status-bits) identifies the
handler and hit-chance indices. Individual callback formulas remain
partly understood.

#### Effect amounts and unit writes (EUR)

The effect context at `0200F3F0` holds the source and target pointers
at `+0` and `+4`. Reader `08132FB0` selects a raw effect ID from the
list at `+0x2C` and puts the descriptor pointer at `+0x30`. With both
units present, `08135798` calls the descriptor's amount routine, then
uses the case ID to index [12-byte action records](#e193-action-callback-records)
at `083AD7E4`. Two fields have distinct roles.

- **`+0x08` is a signed multiplier.** `08137600` sign-extends the
  byte before multiplication at `081357C8`. There are 58 values of
  +1 and 35 of −1. A negative multiplier reverses the sign of the
  callback result. The upper three bytes of both stored words are
  zero across all 93 records.
- **`+0x04` is the default amount class.** `081375E8` reads this
  byte. `08132FE0` overrides it for case 59 when the amount routine
  index is 6, 9 or 17. These select classes 4, 6 and 7 respectively
  for raw effects 114, 115 and 116. The other six case-59 descriptors
  keep class 0.

The following counts distinguish all physical descriptors from those
referenced by ability records. The last column follows the switch at
`080A6850` with redirection disabled. It describes local writes before
later effect processing.

| Class | Physical | Referenced | Effect at this switch |
|---|---:|---:|---|
| 0 | 135 | 122 | Skip the indexed branches |
| 1 | 60 | 57 | Subtract the signed amount from HP (`+0x18`) through `080A5928`, bounded by zero and max HP |
| 2 | 5 | 4 | Subtract from MP (`+0x1C`), bounded by zero and max MP |
| 3 | 1 | 1 | Split the amount between HP and MP. A zero amount leaves both portions zero |
| 4 | 4 | 4 | Subtract from judge points (`+0xD6`) with a floor of zero |
| 5 | 0 | 0 | Continue at `080A6B3E` |
| 6 | 4 | 4 | A nonzero amount sets result mask 8 and stores the halfword at result `+0x24`. Zero jumps to `080A6E20` |
| 7 | 1 | 1 | Continue at `080A6B3E` |
| 8 | 1 | 1 | Exchange HP and MP, respecting their respective maxima |

#### Reaction status masks (EUR)

Unit byte `+0x3A` is the equipped reaction's **list index**. For a
nonzero index, `080D0F28` uses bank `unit[6]` in the pointer table at
`086DF4D4` and returns byte 4 of the indexed eight-byte row. Zero or
a null unit yields zero. This reader assumes a valid selection. It
does not check the row kind. The 74 kind-2 entries in the projected
lists resolve to 15 reaction IDs. For example, human row 114, nu mou
row 81 and moogle row 64 all give reaction 13 and English menu entry
179 (`Damage > MP`).

An authored reaction variant replaces the lesson's name and uses the
chosen stock reaction ID in that same descriptor. The authored mod slot
binds the definition to the campaign. The `Damage > MP` replay compares
an equipped stock lesson with an authored variant in a different
added-race lesson. Both reach the same original reaction dispatch on
Stin's incoming Firaga and spend the same MP while preserving his HP.


For a nonzero reaction ID and nonzero HP, `0813232C` calls `08137754`
on the [status bytes](#status-flags-and-their-accessors-eur) at unit
`+0xE8`. Status number `s` is bit `s % 8` of byte `+0xE8 + floor(s / 8)`.
The reaction ID selects a 12-byte row at `086E78D4 + 12 × ID`.
The two bits for status `s` start at bit `2 × (s % 4)` in row byte
`floor(s / 4)`.

- **Low bit, eligibility.** A set status with a zero low bit rejects
  the reaction. All 15 reactions reject 0 (unnamed), 31 (Disable),
  32 (Addle) and 43 (Controlled). The table lists additional blockers.
- **High bit, removal.** When called, `081377FC` clears each status
  with a set high bit via `080D12D8(unit, s, 0)`. This call is
  separate from eligibility. Both loops stop after status 43.

| Reaction ID and English name | Additional blockers | Cleared by the removal routine |
|---|---|---|
| 1 Last Quicken, 2 Last Haste | 6, 23, 27 | 14 |
| 3 Last Berserk | 6, 11, 18, 23, 27 | 4, 12, 13, 14, 15, 19, 28, 29, 33 |
| 4 Catch | 6, 8, 18, 23, 26 | 12, 14 |
| 5 Reflex, 6 Block Arrows | 6, 23, 26 | 12, 14 |
| 7 Strikeback, 8 Counter | 6, 15, 18, 23, 26 | 12, 14 |
| 9 Return Fire, 10 Bonecrusher | 6, 8, 15, 18, 23, 26 | 12, 14 |
| 11 Return Magic | 6, 7, 8, 15, 18, 23, 26, 27 | 12, 14 |
| 12 Dragonheart | 6, 11, 18, 23, 26, 27 | 12, 14 |
| 13 Damage > MP, 15 Absorb MP | None | 12 |
| 14 Auto-Regen | 6, 11, 23, 26, 27 | 12, 14 |

#### Damage to MP (EUR)

With **Damage > MP** active and at least 1 MP, the selected branch
charges the whole damage amount to MP. For example, with 60 HP,
1 MP and an amount of 11, the write leaves 60 HP and 0 MP. The
result records 11. No excess goes to HP here. Starting with 0 MP
instead leaves 49 HP and 0 MP.

Two stack words in `080A5AD0` explain the decision.

| Stack offset (decimal) | Source and meaning |
|---|---|
| `SP + 756` | Per-target reaction enable value. The low byte of argument 4 is saved at `SP + 796` and copied at `080A5C1C`. Zero skips the lookup |
| `SP + 780` | Current reaction ID, initially zero. The lookup at `080A5C26` supplies the equipped ID after HP and status checks. Later branches can clear or replace it |

Both battle calls at `0809927C` and `080992D4` pass bit 1 of
`02003C24` through `080AB940` to `080A7A5C`. The latter XORs it
with 1 for the call at `080A7F72`. Thus a set bit disables the
lookup on this route. The separate call at `080A81BA` passes 1.

At target setup, `08132D6C` checks the unit's coordinates against
the map window and requires a nonzero first cell byte. Unit byte
`+0xFD` equal to 2 also requires mask 2 clear in the second cell
byte. A failed check, ability 265 or identical source and target
actor pointers clears the reaction ID. For a nonzero ability,
IDs 5, 7 and 9 clear both words. On the checked throw path,
`080A66D0` clears the ID when source and target have the same
`+0x28 & 0x8000` value.

At `080A67EE`, conversion requires all of the following.

1. The enable word is nonzero and the current reaction ID is 13.
2. Result halfword `+0x0C` has mask `0x40` clear. Ability selector
   17 returns zero (`ignore_reaction`, bit 6 of ability byte `+0x10`).
3. The [amount class](#effect-amounts-and-unit-writes-eur) is 1,
   target MP is nonzero and the signed amount is nonnegative.

The code changes the local class to 2 at `080A6828`. A positive
amount also sets mask `0x80` in the result word at `+0x10`. Zero
still selects the MP branch without setting that mask, including
when the [Llednar check](#llednar-and-the-effect-check-eur) has
already zeroed the amount. The MP branch sets result mask 2 at
`+0x0C`, stores the amount at `+0x20` and bounds the new MP by
zero and maximum MP. The result row starts at action context
`+0x20 + 44 × target index`.

Local `dref2-mp-` units `statuses-vfymcgth`, `gates2-y4b4mi0n`,
`route3-zuwg4fng` and `caller-kcxcyvwj` cover the reaction rows,
status bits, map checks, argument paths and resource writes. The
instruction models supply battle contexts, successful hit and
applicability checks and controlled callback results. Caller fragments
skip intervening scheduling. The removal dispatch is described below.
Later effects and live play remain open.

#### When reactions clear statuses (EUR)

In `080A7A5C`, removal happens during setup of a follow-up action.
The [removal mask](#reaction-status-masks-eur) alone does not establish
that a reaction clears anything in play. For example, ID 13 (Damage > MP)
has a mask for Conceal, but a queue entry with ID 13 skips removal.

At `080A81E2`, the result index (`SP + 64`, decimal) is compared with
the count byte at action context `+0x2C0`. The two paths interpret
offset `+0x0E` differently.

**While scanning results**, the fallback at `080A8810` reads a halfword
from the current 44-byte result. Value 4 calls `081377FC` with ID 6
(Block Arrows) at `080A8856`. Value 3 calls it with ID 7 (Strikeback)
at `080A88C6` only if the reacting unit passes `080D10FC`. This check
rejects zero HP, Petrify (6), Stop (23) or Sleep (26). Value 4 skips
that check here. Both paths take coordinates from the previous actor,
replace `SP + 116` with the result's actor pointer and clear Conceal and
Boost on **that result actor's unit**.

**Once the index reaches the count**, the dispatcher reads 16-byte
entries through `SP + 108`. A null cursor or null first actor ends the
scan. The append cursor at `SP + 112` starts at the same buffer.
The writers at `080A852A`, `080A85E6` and `080A87D6` store the result
actor at entry `+0`, a second actor at `+4`, coordinates at `+10/+11`
(decimal), a follow-up code at `+12` and the reaction ID **byte** at
`+14`. The table at `080A822C` dispatches on that ID.

| Queued IDs | Checks before removal | Removal call |
|---|---|---|
| 8 Counter, 10 Bonecrusher | First unit passes `080D10FC`, second unit has HP | `080A82CC` |
| 15 Absorb MP | Skips both checks | `080A82CC` |
| 11 Return Magic | Low byte of `080B8518(first unit, second unit, ability, 0)` is nonzero, second unit has HP, first passes `080D10FC` | `080A834E` |
| 1–3, 12, 14 | Second unit has HP, first passes `080D10FC`. The writer stores the same actor twice | `080A834E` |
| 4–7, 9, 13 and IDs outside 1–15 | Advance without removal | None |

Both calls operate on the first actor's unit. Appending leaves its
statuses intact. The reader advances by 16 even on rejection. Successful
setup clears `0200F890`, selecting the return to `080A7BFA` at `080A89B2`.

Local `dref2-clear-writers-pg2j44uz` checked 136 queue cases, 40 result
cases, two end conditions and nine writer-to-reader paths. The EUR
instruction model uses synthetic units and controlled returns for
`081326CC`, `080D07A4`, `080B8518` and `08132D60`. It enters the writers
after selection. Which battles reach each writer, the full Return Magic
selection and later scheduling remain unverified. The predicate is described
below for the bounded catalog.

#### Return Magic target check (EUR)

The Return Magic queue writer at `080A8594` requires a nonzero ability,
ability selector 17 clear and selector 26 set. Within the 347 documented
28-byte ability rows, 42 nonzero IDs satisfy those two selector bits
(`+0x10` mask `0x0040` clear and `0x8000` set). This count describes
the catalog. It does not show that each ability reaches this writer in play.

The later call `080B8518(reactor, original attacker, ability, 0)` scans
the first three effect descriptors. It rejects a target with unit `+0x28`
mask `0x1000`, unless any descriptor has type 28. After initializing
the shared effect context at `0200F3F0`, it calls the applicability
dispatcher `08134C50` for all three positions. That dispatcher also
rejects unit `+0xED` bit 6 and requires both unit pointers. A nonzero
result from any position makes the outer call succeed.

For these 42 rows, the descriptor types are 0, 6, 8, 19, 22 and 27.
Type 0 always fails, type 6 requires a living target identical to the
source, type 8 requires a living target, and types 19 and 22 divide
living targets according to the Zombie test. Type 27 accepts a target
without `0x1000`. The catalog contains 39 rows with type 8, two rows
with both types 19 and 22, and one with type 27. Consequently, with
valid nonnull units and a living original attacker, the predicate
succeeds for each of the 42 rows exactly when that target has both
`+0x28 & 0x1000` and `+0xED & 0x40` clear. Zombie does not change
that result. The subsequent queue reader separately checks the original
attacker's HP and the reactor's `080D10FC` conditions.

Type 28 occurs in catalog row 338, which fails the writer's selector
filter. It was checked separately to cover the exception above.
Local unit `dref2-magic-predicate-fq419g37` executes the original
EUR instructions over 2,752 synthetic combinations for the 42 rows and
row 338. Its shared-context reset and indirect dispatch are modeled.
Ability zero uses a separate path and was not checked in this unit.

#### Llednar and the effect check (EUR)

For **Llednar as the target**, the check at `08133054` succeeds when
the [story scene](rom_data_scripts.md#story-scene-and-active-auxiliary-slot-eur)
is 22 or 26, target ID `+0x04` is 13 and game byte 13 at `0200203D`
differs from 1. It reads `02002190` even when the active slot at
`02002191` is 60. The [event 79 check](rom_data_scripts.md#auxiliary-bank-4-and-event-79)
separately tests presence and ability selection.

`081344FC` returns 1 immediately on that match. Otherwise it can
still return 1 if **all** the following conditions hold.

- Game byte 13 is nonzero, both target bits in `+0x28 & 0xC000`
  are set, flag 65 is set and source bit `+0x28 & 0x8000` is clear.
- With flag 66 clear, the source pointer matches one of the 24
  roster starts at `02000080 + 0x108 × index`. With flag 66 set,
  the pointer must miss all 24. `0813783C` calls `08135830` for
  this exact address comparison.

The two game-byte tests differ for values above 1. Synthetic tests
covered that distinction without assuming those values occur in play.

**Amount.** For classes 1–5, a positive check forces the amount to
zero, including a negative scaled result. Otherwise class 3 raises
results below 2 to 2. Other classes bypass this check in `08135798`.
For example, Omega (320) selects raw effect 197, case 21, class 1.
Its slot-31 callback at `0813554C` doubles the base result from
`08135514` and clamps it to −999…999. The class check follows.
With a supplied base of 11 and 60 initial HP, the modeled write at
`080A59B0` left Llednar at 60 HP in scene 26 with game byte 13
clear. The same setup in scene 25 left 38 HP.

**Hit chance.** The check has different consequences at different
call sites. The prefilter at `08132F54` first requires a nonzero game
byte 13 and both target bits in `0xC000` before testing `081344FC`.
On a match it rejects default classes 0, 6–8 and cases 39, 68 and 74.
The hit callback at `08134FD8` (slot 31, raw effects 32, 57 and 58)
also returns zero on a match. At `081350EA` the wrapper calls
`080D14B8` only for a nonzero callback byte. Target `+0xEA` bit 1
then forces 100. Bit 7 alone does not force 100 at this step.
Individual callbacks can apply their own conditions.

Local `dref2-ll-` evidence includes `predicate-okngk8l_`,
`amount-c_t6fill`, `writes-lt48hpvb` and `controls-354vkse2`.
The models use authenticated EUR instructions and synthetic RAM,
with supplied base amounts, hit eligibility, raw chances and split
randomness. They align the selected target with the unit receiving
the write. Other callers, redirection, later changes, actual battles
and link sessions remain unverified.

#### Other candidate-record fields

The probe's `--dump-candidates` also prints each record's raw `0x14` bytes.
Short replays of slot-8 and phase three (6,000 frames each) gave 245 records
over 17 abilities:

| Offset | Observed | Reading |
|---|---|---|
| `+0x02` | always 0 | padding or unused |
| `+0x04` | 21, 28, 38 or 81 | evaluator effect kind of the first effect; for abilities 26 and 27 it is 21 for some targets and 38 for others |
| `+0x06` | 0, 35, 51 or 61 | second effect's kind; nonzero exactly for abilities 283, 293 and 331, which have a second ROM effect |
| `+0x08` | 0, or 1 for ability 331 | third slot; 331 is the only ability here with a third ROM effect |
| `+0x0A` | 1, 2 or 3 | number of ROM effect ids other than filler 1 (attack: 1; 283 and 293: 2; 331: 3) |
| `+0x0E` | equal to `+0x0C` except four ability-0 records (105 vs 118) | a second value, related to `+0x0C` but not always equal |
| `+0x11` | 2 for abilities 26, 27 and 46, else 0 | not established |
| `+0x12` | always 0 | padding or unused |

The effect-kind values index the evaluator's own case table, not the ROM
effect ids at ability `+0x0C`. The readings in the last column rest on these 17
abilities only.

#### Who reads the AI bytes

`ffta_unit_probe --watch-ability-ai` (build with `--features rom-data-read-audit`)
records every ROM read of the aligned word holding bytes `0x18`–`0x1B` of each
ability record, with the reading instruction. It uses the existing
`read_audit::SiteCapture`. In the slot-8 and phase-three replays:

| Byte | Read at | Abilities | Notes |
|---|---|---|---|
| `0x18` AI condition | `080AAFC0` | 313, 332 (phase three only) | not read at all in slot-8 |
| `0x19` AI class | `080C6BF6` | those evaluated | inside the evaluator: the half-HP rule |
| `0x19` AI class | `080C67D0`, `08137AEC` | those evaluated | outside the evaluator |
| `0x1A` AI priority | `08137DDE` | those evaluated | inside the priority fetch below |

The priority fetch is EUR `08137DB4`, the reference's `sub_0813413C` moved by
+0x3C78. 45 of its first 48 bytes equal USA; the only differences are its
literal, which in EUR points to the job table `086E5464`. For ability 0 it
returns job byte `0x32`; otherwise it returns ability byte `0x1A`. This matches
the ROM-edit results above.

Changing the AI condition of ability 293 (slot-8: 0→1, 2, 3, 5, 11, 13) or of
abilities 313 and 332 (phase three: 0→1, 5, 13) left every evaluation, result,
frame count and getter count identical to the control. The tracing below
explains why. Slot-8 never reads the byte. In phase three the condition function
rejects 1, 5 and 13.

**The condition dispatch differs between USA and EUR.** At `080AAFC0` the
reader loads byte `0x18` from the record in `r1` and stores it at `r5 + 4`.
Zero exits. Otherwise it runs `switch (condition - 1)` through a table at
`080AAFE4`. The USA copy is `080A78A0` (+0x3720) with table `080A78C4`. The two
versions differ in size:

| | USA | EUR |
|---|---|---|
| Cases (`cmp r0, #N`) | 19 (`#0x12`) | 53 (`#0x34`) |
| Shared exit, also taken by 0 and out-of-range values | 11, 18 | 11, 18, 20–50 |
| Conditions 51, 52, 53 (abilities 341, 342, 344, same bytes in both ROMs) | exit, as if 0 | 51: new code; 52 and 53: the code of 16/17 |

Cases 1–19 keep the USA grouping in EUR: {1, 8, 9}, {2, 6, 12, 14}, {4, 10,
19}, {16, 17}, and singletons 3, 5, 7, 13 and 15. Their first 16 code bytes
equal USA except for relocated addresses. The ROM-gated test
`eur_ai_condition_switch_extends_usa` checks the EUR side.

#### The condition function at runtime

The switch belongs to EUR `080AAF2C` (USA `080A780C`). Its arguments are an
output entry (`r0`), the turn struct `020159EC` (`r1`), a per-target record
(`r2`) and a mode (`r3`). It exits through `080AB228` when the turn struct's
first word or its ability id (`+0x10`) is zero. Otherwise it locates that
ability's record and branches on the mode:

| Mode | Call site | Output entry (`+0` word, `+4` code, `+6` half) |
|---|---|---|
| 1 | `080AB3B4` | code `0x12`, word copied from the target record; returns the ability id |
| 2 | `080AB2FA` | code `0x187`, word from the target record, then two helper calls on target `+0x2A` |
| 3 | `080AC1CE` | code `0x31` or `0x32`, chosen by `080CCE98(0x42)`; word 0 |
| 0 | `080AB288`, `080AB3D8` | the ability's condition byte (`0x18`), through the switch |

The caller at `080AB3D8` passes the list base `0200F8C0` plus 12 × count,
where the count is a byte. It increments the count only when the result is
nonzero, so an accepted condition appends a 12-byte entry to that list. A
rejected condition still writes its code at `+4`, but the next accepted call
overwrites it.

`ffta_unit_probe --trace-always 80aaf2c` records every call and its output
entry. In the phase-three replay (slot-3 of the royal-valley final, 12,000
frames) the function ran ten times in mode 0 from `080AB3D8`. That covered
abilities 313 (six target records, stride `0x2C` from `02015A0C`) and 332.
Both have condition 0, so every call returned 0. The probe then repeated the
replay with conditions forced on both abilities via `--rom-poke`:

| Forced condition | Ability 313 | Ability 332, first target |
|---|---|---|
| 1, 2, 5, 7, 51 | rejected | rejected |
| 11 (shared exit) | rejected | rejected |
| 13 | rejected; word = a per-target pointer (`020223B4`) | rejected; word `02022444` / `020224D4` |
| 3 | (not executed) | accepted: word `02022444`, code rewritten to `0x20` |
| 4, 15, 19 | (not executed) | accepted: word `02022444`, `+8` = ROM pointer `0874FE26` |
| 16, 52 | (not executed) | accepted: code only |

"(Not executed)" means the run diverged after the accepted entry, so ability
313 never came up. The words `020223B4`, `02022444` and `020224D4` are `0x90`
apart, which suggests one structure per target. In the accepted cases, after
the code at `+4`, bytes `+8`–`+B` hold the ROM pointer `0874FE26` (4, 15 and
19) or zero (3, 16 and 52).

**The byte is read during action resolution, not by the AI evaluator.** Its
only reader is this function, which receives the turn struct of the action
being resolved. An accepted condition adds an entry to a per-action list. A
rejection leaves the run unchanged, which is why earlier edits to 1, 5 and 13
had no visible effect.

#### The list is the post-action banner queue

`080AC148(turn)` fills `0x10C` bytes at `0200F8C0`, builds the list through
`080AB234` (mode 0, once per target record) and returns the list, or 0 when the
count at `+0xC1` is zero. `080AC184` adds the mode-3 entry. Both are called
from the battle-scene code at `08099526`–`080995B6`. That code stores the
result at `+0x58` of its scene structure; a nonzero list queues scene state
`0x42`. The probe's new `--watch-reads START-END` option, built on
`debug_memory::Capture`, records the instructions that read an address range.
With an accepted condition, `080AACE6`–`080AAF02` read the list for about 60
frames: entry count `+0xC1`, a cursor at `+0xC0`, bytes `+0xC2` and `+0xC4`,
and each entry's word, code and pointer. The control run reads only the count.

Screenshots at the same frames show a one-line banner at the top of the screen
with each accepted condition, and none in the control. The game text is in the
EUR ROM's Italian; the English is a translation:

| Condition | Banner (English meaning) | Entry `+8` |
|---|---|---|
| 3 (code rewritten to `0x20`) | "Found nothing!" | 0 |
| 4 | "Montblanc fled!" | target name |
| 15 | "New equipment for Montblanc!" | target name |
| 16 | "The laws have changed!" | 0 |
| 19 | "Montblanc is a zombie!" | target name |
| 52 (EUR only) | "Yellow card cancelled!" | 0 |

So byte `0x18` selects which **post-action announcement** an ability may raise,
and the switch decides whether the outcome warrants it. `0874FE26` is the
target's name text (Montblanc). `02022444` is the per-target structure, stride
`0x90`. The reference's name "AI condition" does not describe it.

#### Active laws and the judge abilities (EUR)

The judge and official content found here (Judge jobs 112–114, the Judgement and Blank
Card commands, abilities 343–346) is summarized in [Enemy-only and unused content](rom_data_cut_content.md).

Abilities 341 JP Gift, 342 Yellow Clip and 344 Yellow Card (conditions 51–53) belong to
race 23, the race of jobs 104/105 (Judge) and 106 (Judgemaster) and of the judge unit
present in battle (DS-20: `type` 20, job 104). The race ability lists (pointers at
`086DF4D4`, 8-byte entries: two halfwords, the ability id, a byte 1 and the AP cost) give
race 23 the list at `086E0AFC`: an empty entry, then abilities 338–345, with the AP costs of
their records (341: 10, 342: 20, 343: 10, 344: 100). In IN-08 the clan has **Cid**, a level-50
Judgemaster (roster record `02001838`, race byte 0x17, job byte 0x73) whose action set is
"Advanced Law". His ability state has list length 9 (`+0x34`), entries 1–5 (abilities
338–342) at `0xE4` (learned) and 6–8 (343–345) at 0, and `+0x38`, the ability the record
keeps from the last action, is 341 (JP Gift). So JP Gift and Yellow Clip are learnable
abilities of the Judgemaster's Advanced Law, available to the player through Cid.

**Cid uses them in battle** (2026-12-09). From IN-08, travelling between towns drew an
engagement by the clan "Blue Geniuses" at Sprohm; Cid and Safra (a Bonecrusher, judge
points 10) were deployed side by side. Cid's Action menu has Fight, Advanced Law and Item;
Advanced Law lists Abate (338, 32 MP), Judge Sword (339), Bind (340, 16 MP), JP Gift (341)
and Yellow Clip (342, 8 MP). Both reach adjacent tiles.
- **JP Gift** ("Give own JP!", preview +1 at 100%) on Safra: the announcement switch read
  ability 341's byte `0x18` at `080AAFC0` (value 0x33, condition 51) and accepted it
  (`r0` = 0x33 at `080AAFCA`); the banner read "Safra received JP!". Cid's judge points
  went from 1 to 0; Safra's stayed at 10, the cap.
- **Yellow Clip** ("Nullify a yellow card!") on Safra with a yellow card poked (`+0x28`
  `0x0481` → `0x04C1`, `+0x103` = 1): byte `0x18` of ability 342 read 0x34 (condition 52),
  accepted, banner "Yellow card canceled!"; Safra's `+0x28` returned to `0x0481` and `+0x103`
  to 0, her judge points unchanged.
- Setting Cid's entries 6 and 7 (abilities 343 and 344) to `0xE4`, before the battle
  started or during it, left the list at those five abilities. The menu walks the race
  list from a start to an end index (`08027F3C`, bytes `+4`/`+5` of a descriptor), and
  the job table (`0x6E5464`, 52-byte records) holds the start and end at `+46..+47`
  (`+45` is `equipment_set`, not a command set: 1 for Soldier and Official, 2 for
  Paladin and the judge rows; the command is `+0x10`, `a_ability_index`, see below): job 115 (Cid) has
  entries 1–5, jobs **112, 113 and 114** entries 6–8 (abilities 343–345), jobs 104–107
  none. No unit in the 302 battle states has job 112–114; they are enemies of Cid's late
  missions (next paragraph).

**Where the judge and official jobs appear** (2026-12-09, static read of the EUR ROM).
The enemy templates (48 bytes from `086EA048`) are grouped by the 442 encounter headers at
`0870C8CC` (40 bytes: `+0x00` unit count, `+0x04` template pointer); the table ends at
the ability table `08710E04`. Headers 429–442 are reached from missions 373–396 (mission
records `08713B3C`, byte `+0x45` = event row; event rows `0871C760`, halfword `+2` =
header, passed to the setter `08009CF0`). In the IN-08 engagement the live header
indices were `02002170` = 177 (one template) and `02002172` = 272, whose templates have
jobs 22, 24, 7, 42, the four enemies in battle; the river battle's 198 holds the Clan
Dip jobs. Mission names are text selector 5:

| Mission | Header | Units of note (template `+0x00` type, `+0x01` job) |
|---|---|---|
| 382 Cleanup Time | 442 | type 94, job 115 Judgemaster, name field 6 "Cid", flags `0x2000` (as Babus in 379 With Babus) |
| 388 No Arms Rule, 389 Kissing Rule, 391 No Full HP, 392 No Literacy, 394 No Answers, 395 No Jumping | 430, 432–434, 436, 437 | leader: secondary job (`+0x02`) 77 "Official", `+0x2D` = 122, flags `0xC000` |
| 390 Immunity Pass | 431 | leader type 91, job 112 Judge, name field `+0x2C` = 106 "Mike" |
| 393 Favoritism | 435 | leader type 92, job 113 Judge, name field 105 "Reinhold" |
| 396 Decision Time | 438 | types 90, 91, 92 with jobs 114, 112, 113 |

Template `+0x2D` is stored at unit `+0x100`, which `080CCC48` returns instead of the job
name for slot 0; 122 is the job-name text "Official". So those leaders show the title
"Official" and carry the Official job as secondary, whose command is Blank Card. Jobs
112–114, 77, their commands and abilities 343–346 are therefore enemy content of these
missions, not unused data.

**Injected mission battles** (2026-12-10). No save reaches these missions, so their
encounters were injected: from a world-map state with Marche's clan (IN-08, Cid in
the party), the first engagement's header setter `08009CF0` was forced with
`--set-reg 8009cf0:1:<header>` while walking onto the next town (keys Down, A). The
game then built that header's enemies through `081272C0` → `081286D8`, with the
usual deployment and "Begin battle?" screens; the player units waited (`--auto-wait`)
and the enemy AI acted alone. Ability reads are those of the resolver `080B8542` and
the announcement check `080AAFC0` on the records at `08710E04 + 28 × id`:

| Header (mission) | Enemy action seen | Evidence |
|---|---|---|
| 438 (396 Decision Time) | A Judge used **Palaistra** on Cid; the battle went on | Banner "Palaistra"; Cid 540 → 357 HP |
| 438 | A Judge used **Judge Sword** (343) | Banner "Judge Sword"; resolver reads of 343 from frame 1266 |
| 438 | A Judge used **Yellow Card** (344) on Cid | Message "Yellow card!", Cid's `+0x103` 0 → 1; 344's condition byte (53) read at frame 2784 |
| 431 (390 Immunity Pass) | The Judge (job 112) used **Palaistra** | Banners "All-direction damage!" and "Palaistra"; Cid 540 → 143 HP |
| 442 (382 Cleanup Time) | Cid, built as a guest Judgemaster on the player's side (`+0x28` = `0x2001`, no AI-side bit `0x8000`; the five enemies have `0xC001`/`0x8001`), used **Judge Sword** (339) | Resolver reads of 339 at frame 1940 |
| 430 (388 No Arms Rule) | The Official leader never used Blank Card in about 12,500 frames | AI evaluation (`080C551C`, `080C5A3A`) read 346's record; no calls to `0802ECC8` or `08137210`; laws unchanged |
| 432 (389), 433 (391), 436 (394), 437 (395) | The Official leaders did not use Blank Card in 8,000 frames each | The AI evaluation read 346's record once per battle; Cid ended at 312, 432, 342 and 31 HP |
| 434 (392 No Literacy) | The Official leader **used Blank Card** | Resolver reads of 346 at frame 7,914; banners "Blank Card" and "The laws have changed!"; `08137210` → `0802ECC8` six times (arguments 0, 2, 3, 7, 10, 18); laws 2, 47, 17 → 73, 61, 3 |
| 435 (393 Favoritism) | Reinhold (Judge 113) used **Palaistra** | AI evaluation of 343–345 from frame 1,300, resolver reads of 345 at 6,617; Cid KO'd |

In header 430 the leader at `02002FC4` had secondary job `+0x08` = 77, primary command
`+0x35` = 0x11, secondary command `+0x36` = 0x49 (Blank Card) and title `+0x100` = 122.
The 438 battle ended in "Mission Failed" after Cid was KO'd; a Judgement screen also
showed a card for Cid under the law "Morph". So the enemy judges do use 343–345, and
Palaistra works with their own sprites: the stall seen before belongs to Cid's sprite.
An Official does play Blank Card, but rarely: once in seven Official battles (about
60,000 frames in all). Blank Card and Lawshift share AI case 81, whose evaluator entry
(`080C704C`) returns 1 at once, without testing the target, like cases 5, 18, 26, 39,
40, 44 and 68; what decides the rare choice was not traced.

**Injected jobs 112–114** (2026-12-09). With Cid's job bytes (`+0x05`, `+0x07`) set to
112, 113 or 114 and entries 6–8 set to `0xE4` before "Begin battle?", each battle gave him
an Advanced Law list of **Judge Sword** (343), **Yellow Card** (344, 20 MP) and
**Palaistra** (345); the three jobs gave the same list. With job 112, against Safra:
- **Yellow Card** ("Yellow-card a foe!", 100%): banner "Yellow Card"; Safra's `+0x28`
  `0x0481` → `0x04C1` and `+0x103` 0 → 1, judge points unchanged at 10. Ability 344's
  byte `0x18` (`087133BC`) was not read and the announcement switch did not run.
- **Judge Sword** 343 ("Damage & steal JP!", 284 at 69%, 100% with Stop poked on Safra):
  HP 342 → 77, judge points: Safra 10 → 8, Cid 1 → 3, banner "2 JP stolen!"; the switch
  ran with condition 1.
- **Palaistra** 345 ("All-direction damage!"): Safra's HP 342 → 81, then the scene stayed
  dark with Cid's sprite gone for over 1,700 frames; the action did not finish.
So the three abilities work on Cid, apart from Palaistra's end.

**Judge content, follow-up** (2026-12-09, IN-08, ROM pokes only in the probe).
- **Job rows.** Jobs 112–114 are named "Judge" (job-name text 69), 115 "Judgemaster"
  (68). All four are race 23 with kind 1 (`+0x06`, the value of party jobs; the
  battle judges 104–107 have 2) and index 1–4 in the race (`+0x02`). Their stat bytes `+0x17..+0x27` differ per row
  (for example `+0x17`: 65, 85, 75, 72; `+0x20`: 82, 94, 102, 93). The only code that
  compares with these ids besides the ability menu found so far is `080CE7B6`, the
  shield rule of the equip-flag routine (below), for jobs 13, 27, 28, 37, 83 and 112–115 (Warrior, Sage,
  Fencer, Mog Knight, Runeseeker, Judge, Judgemaster; job read through getter
  `080CB7FC` case 4). No instruction stores an immediate 112–114 into a unit's job
  byte; the three `movs #0x73` stores at `08006F8E`, `08007052` and `08007158` write a
  two-byte block tag ("ps"), not a job.
- **Party screen.** With Cid's job bytes set to 112, 113 or 114 on the world map, his
  unit screen shows the title "Judge" with unchanged stats (they are stored in the
  unit), and **Change Jobs** stays disabled, as it is for the Judgemaster. Pick
  Abilities → Info lists every learned race-23 entry, not the job's range.
- **What disables Change Jobs** (2026-12-10). The unit menu routine `08077748` reads the
  race byte `+0x06` (`08077756`) and draws the Change Jobs row in its normal style only
  when the race is 1–5, the five playable races; above 5 it takes the disabled branch
  (`080777B8`). Setting Cid's race to 1 on the party screen enabled the row and A opened
  the job wheel (empty for him); setting his unit type `+0x04` to 1 changed only the
  portrait. With race 23 A on the row does nothing. There is no unlock flag: the job
  wheel is never offered to race 23, so jobs 112–114 cannot be reached in play.
- **Ability records.** 343 is a copy of 339 (both named "Judge Sword") except for the
  name id `+0x00` (0x21B against 0x217) and the halfword `+0x14` (0x152 against 0x14E); `+0x14` runs 0x14D–0x155 for abilities
  338–346. 345 Palaistra matches 113 Wild Swing in effect (`0x3F`), shape bytes
  `+0x08..+0x0A` (3, 4, 2) and most flags, and differs in the name and description ids
  (`+0x00`, `+0x16`), `+0x11` (0x32/0x72), `+0x14` (0x154/0x6E), `+0x19` (2/1) and
  `+0x1A` (0x28/0x50). Race 23's list entry 8 (`086E0B3C`) is name 0x21D,
  description 0x1DC, ability 0x159, 1, AP 20.
- **Palaistra's stall is Cid's sprite.** Setting 345's `+0x14` to 0x6E, `+0x19`
  to 1 or `+0x1A` to 0x50 did not end Cid's stall. Replacing list entry 8's ability
  with 113 made Cid announce "Wild Swing" and stall the same way. During the stall
  the CPU mostly waits for VBlank (`0800044C`), so tasks run but the action never
  ends. With Bangaa list entry 44 (`086DFB84`, first of job 17) replaced by 345, Safra
  used Palaistra on Cid (107 at 45%, a miss): the swing played and her turn menu
  returned. Palaistra therefore works for a Bangaa; Cid's character sprite lacks the
  all-direction swing motion that 113 and 345 use. The enemy judges of missions 390,
  393 and 396 have their own unit types (90–92) and were not tested. In a later run Cid's Palaistra took
  Safra from 342 to 45 HP and his Wild Swing from 342 to 73 before the stall; Safra's
  Palaistra left Cid at 540.
- **Judge jobs and shields.** `080CE5F0` computes the equip flags of one item for a
  unit (343 calls when Cid's Equip Items opens, one per listed item). For items of
  category 2 (getter case 6 = 2: ids 0x28–0x33, Defender to Sequence, and the shields
  0xFD–0x108), a shield passes through `080CE7D0` only if the unit's active job
  (getter `080CB7FC` case 4, `+0x07`) is 2 or 3 (Soldier, Paladin) or one of 13, 27,
  28, 37, 83, 112–115; otherwise it falls through `080CE7C6`/`080CE7CA`. Run on Cid's
  Equip Items, jobs 115 and 112 took `080CE7D0` for all eleven shields; jobs 104 (the
  battle Judge) and 7 (White Mage) took `080CE7CA`. The Judge rows 112–114 thus share
  the Judgemaster's shield rule (Cid has a Sacri Shield equipped).
- **Official and Blank Card.** Job 77 is "Official" (job-name text 122): Hume, kind 1,
  equipment set 1, race-list range 141–141, the single entry `086DFA1C` = Blank Card 346
  (name 0x21E, AP 100). No unit has job 77 in the 302 battle states (it is the secondary
  job of the mission leaders above); job 78, which has
  no name or range, appears once, on a 10-HP level-1 placeholder unit. With race 23's
  entry 8 replaced by 346, Cid used Blank Card (target confirmation, then "The laws have
  changed!", announcement condition 16 at `080AAFCA`), and his turn continued. The
  active laws went from 2, 47, 17 to 1, 8, 42. The effect is `08137210`: unless bit
  0x10 of the action's `+0x26` is set, it calls `0802ECC8(rand() % 20)`. `0802ECC8` is
  the law setup that battle start runs with byte `02001F6B` (`0802EEF0`, also
  `08064F66`): it clears `02003C33..02003C3B` and rebuilds the laws from the 40-byte
  set records at `086E8994`, selected by byte `02001F6A`. In this battle it ran six
  times on confirmation, matching the six units on the field; the last result stays.
- **Unit command bytes.** A unit's primary command is stored in the unit at `+0x35`
  and its secondary at `+0x36` (Cid 0x47 and 1, Item; Safra 0x16 and 6, Sacred Tech);
  the Action menu reads them, not the job. A job change writes `+0x35` from the job
  row's byte `+0x10` (job getter `080CBEC8` field 0x0C, store at `080CC61C`; Safra
  White Monk 0x16 → 0x17). `+0x10` is 0x47 for job 115, **0x48 for jobs 112–114** and
  **0x49 for job 77**, 0 for the battle judges 104–107. The command-name catalog
  (text selector 0) has 176 "Advanced Law", 177 "Judgement" and 178 "Blank Card".
  With the job bytes, `+0x35` and the list entries set before "Begin battle?", Cid's
  Action menu showed **Judgement** (Judge Sword, Yellow Card, Palaistra) for job 112
  and **Blank Card** (Blank Card) for job 77; without `+0x35` both showed Advanced Law.
  Blank Card under job 77 (race byte set to 1) changed the laws 2, 47, 17 to 17, 24,
  33. Cid's sprite does not follow the job or race bytes.

The battle's active laws are in EWRAM: byte `02003C33` is their count and halfwords
from `02003C34` are law ids. Each id indexes a 16-byte record of the table at
`086E8AAC` (200 records; the reference's USA table at `08528F34`, matched exactly by
`decomp_reference_map.py --table`). The loop at `08138800` (USA `08134B88`, shift
`+0x3C78`, found by masked byte comparison) passes `0x086E8AAC + id × 16` for each
active law to the matcher `08138040` (USA `081343C8`). DS-20 has one law, id 23, and
its Laws panel shows one ban, Thunder ("Tuono"), and one recommendation, Wind
("Aria"); the river battle has id 4.

Replacing the river battle's law with each id 1–120 (`--ram-poke`, which stays in RAM)
and running 2,000 frames of `--auto-wait` raised no non-zero announcement condition
(`r0` at `080AAFCA`): the enemies broke none of them, and the probe's units only wait.

**Law names on screen.** With DS-20's law replaced by each id and the Laws panel opened
(System → Leggi), the ban column shows these names (game text, verbatim). DS-20's own law
23 shows Tuono (Thunder), with recommendation Aria (Wind). The names are read off the
panel, not decoded from the record.

| Ids | Ban shown (Italian build) |
|---|---|
| 1–10 | 1 Talenti, 2 Tecniche, 3 Magia Color., 4 Cavalleria, 5 Preghiera, 6 Difesa, 7 Elementi, 8 Caccia, 9 Carica, 10 Magia Temp. |
| 11–20 | 11 Mira, 12 Precisione, 13 Balistica, 14 Rubare, 15 Accerchiam., 16 Controllo, 17 Trasformismo, 18 Richiamo, 19 Invocazione, 20 Oggetti |
| 21–30 | 21 Fuoco, 22 Gelo, 23 Tuono, 24 Sacro, 25 Aria, 26 dummy, 27 dummy, 28 dummy, 29 dummy, 30 Coalizione |
| 31–40 | 31 dummy, 32 dummy, 33 Copiare, 34 Attacco, 35 Area Bersaglio, 36 Colpisci Tutti, 37 Spade, 38 Lame, 39 Sciabole, 40 Spade Nobili |
| 41–50 | 41 Bastarde, 42 Spadoni, 43 Pugnali, 44 Stocchi, 45 Katane, 46 Lance, 47 Strumenti, 48 Nocche, 49 Anima, 50 Missili |
| 51–60 | 51 Oscuro, 52 Aste, 53 Rami, 54 Mazze, 55 Mani Nude, 56 Danno > 100, 57 Cura < 50, 58 Cura < 100, 59 Cura > 50, 60 Cura > 100 |

**Law record fields** (16 bytes, read against the panel names above):

| Byte | Meaning |
|---|---|
| `+0x01` | id of the paired recommendation shown next to the ban (0 = none): 1↔2, 21→22, 23→25, 20→51, 34→3, 5→15, 50→37 all match the panel |
| `+0x04` | kind: 1 command sets, 2 element, 3 and 5 `dummy`, 4 Coalizione, 6 Copiare, 7 Attacco, 8 Area Bersaglio, 9 Colpisci Tutti, 10 weapon type, 12 damage above, 13 healing below, 14 healing above |
| `+0x05..+0x0B` | parameters: up to seven command-set ids (kind 1; Talenti lists four, Tecniche seven), one element (kind 2: Fuoco 1, Aria 2, Gelo 5, Tuono 6, Sacro 7, Oscuro 8), one weapon type (kind 10; Missili lists three), or a threshold (kinds 12–14: 50 or 100, matching the names) |
| `+0x0C` | read by the active-law loop at `08138D1C` when a law is broken: 1 takes one branch (law 20 in the yellow-card run), 2–3 another that sets bit `0x10` of a record's `+0x26`, other values neither. Ids 1–60: 0 for 14, 30–32, 51–53, 57–60; 3 for 26–29; 1 for the rest |
| `+0x0D` | read by `0802EFD8` during the same violation and stored in the high nibble of byte `+1` of a record near the law list (literal `02003C3C`). Ids 1–60: 1 for 1–7, 9–15, 19, 35–36, 51–56; 2 for 8, 16–18; 3 for 20; 4 for 21–25, 30; 5 for 26–29; 6 for 34; 7 for 37–50; 8 for 31–33, 57–60 |
| `+0x00` | rank 1–7 (7 only for ids 83–85), not read in that violation; read by three card paths (static, below): the card value `080CFC78`, the getter `080D0480` and the hand check at `080288A6` |
| `+0x02` | flag halfword; only bits 7 and 6 have readers. Bit 7: may be drawn as a law card; bit 6: may be drawn as an anti-law card (id + 0x55). Ids 1–25, 30, 33–50, 62–76 and 82 have both, 61 only bit 6, the others neither. The low bits (values 0, 2, 4, 8, 12, 16, 20, 32, 36, 40, 56) have no reader among the 24 table loads |
| `+0x0E` | category 1–9: 1 and 2 split ids 1–25 and 51, 3 = 26–29, 4 = 30 and 33–36, 5 = 31–32 and 56–61, 6 = 37–50 and 52–55, 7 = 62–76, 8 = 77–82, 9 = 83–85. Compared with the market bytes `02002E5E`/`02002E5F` by `080CFC78` |
| `+0x03`, `+0x0F` | 0 in all 85 records; no reader |

**The matcher's law kinds and the unused laws** (2026-12-10, EUR). The matcher
`08138040(unit, target, ability, flag, …)` skips the check when its byte stack argument
is set and the kind needs an action, then jumps on record `+0x04` through a 20-entry
table whose base is the literal at `081380A0` (= `081380A4`; kind *k* uses
`081380A4 + 4(k − 1)`). The English law names are job-name text (selector 1) entry
625 + id: 1:626 "Skills" is law 1.

| Kind (handler) | Laws | Check |
|---|---|---|
| 1 (`081380F4`) | 1–19 etc. | Violation when the action's command set (from `0813713A`) is one of the seven parameter bytes `+0x05..+0x0B` (loop at `0813865A`) |
| 3 (`08138194`) | 26–29, English names "xxxx" (1:651–654) | Parameter *p* = 1–4 tests ability property `0x0B + p` through `080D07A4`, i.e. bit *p* of the ability's `+0x10` word. No ability 0–346 has bits 1–4 set (the reference also lists them as unused), so these laws can never be broken |
| 5 (`081381F6`) | 31 "Full HP" (1:656), 32 "HP ≥ 1/2" (1:657) | Only in the per-unit pass (stack byte set): violation when current HP (`+0x18`, unit stat 0x13) ≥ max HP (`+0x1A`, stat 0x14) × parameter / 100; the parameters are 100 and 50 |
| 20 (same handler as kind 1) | 84 "OnlyClr Magic" (1:709, commands 9–12), 85 "(not used)" (1:710, command 0x1E) | The command list is an allow list: a match returns no violation, and after the seventh byte without a match `0813866E` returns a violation for kind 20 |

The per-unit pass is `0813929C(unit)`, called once from the turn routine at `0809690E`;
it runs every active law with the stack byte set and no ability. Command 0x1E is the
Morpher's command (job 26, `+0x10` = 0x1E), so law 85 would allow only Morph.

Battle start (`0802ECC8`) uses fixed laws for some battles, keyed by halfword
`02003C28`: 0x2C gives 83 "Law Cards" and 84; 0x2B and 0x2E give 83 alone; 0x2D gives 83
and 36 "Target All"; byte `02002190` = 2 gives law 20. Otherwise the laws are drawn from
the seven groups at `086E8994`, which never list 26–29, 31, 32, 51–60, 77–81 or 83–85.
Laws 26–29, 31, 32, 51–60, 77–81 and 83–85 also lack both card bits in `+0x02`. So laws
26–29, 31, 32 and 85 have no source in the code read so far; 51–60 and 77–81 have
real names (weapon types, damage and healing thresholds, "Dmg2" races) but no source
either. The ROM loads the list address (`02003C34`, or `3C34` added to `02000000`) at 25
literal sites; the stores among them are the battle-start setup `0802ECC8` (also run
by Blank Card), the list compaction `0802EA68` (it only shifts ids over empty slots),
law-card use at `08030430` (a card ≤ 0x55 stores its own id; an anti-law card above
0x55 clears its law, `0803040C`), and the link module's copy of the list into its own
buffer (`08066510`). Cards exist only for laws with a card bit, so none of these paths
can produce laws 26–29, 31, 32, 51–60, 77–81 or 85 in retail.

Forced tests (`--ram-poke 02003C34:<id>` on the first law of a battle, `--auto-wait`):

- **Law 26** (header 431 battle): kind 3 ran 325 times in 5,000 frames, read parameter
  1 at `081381AA` and never matched; the battle went on normally.
- **Law 85** (header 431): the AI evaluation path reported 56 potential violations
  and the enemies did not attack in 5,000 frames (Cid stayed at 540 HP).
- **Laws 31 and 32** (header 431, whose Judge leader starts at full HP, and the IN-08
  clan battle with a referee, where Safra starts at full HP): the per-unit pass ran
  once, at the first turn, and returned a violation; the screen then showed only a
  judge sprite on the blue backdrop and stayed there. A presses for 1,500 frames from
  the stalled state did not move it on. Whether the original game also hangs is
  unproven, but the sequence that follows this violation never completes here.
  The handlers explain why only these laws reach it: with the per-unit stack byte set,
  every kind except 5 returns "no violation" at once (kinds 1–4, 6–17 and 19 run their
  check only when the byte is clear and otherwise branch to `0813815A`; kind 18 is a
  no-op), so the turn routine's violation branch (`0809691C` → `081387B0`, which then
  appends battle-script commands such as 0x11 to the list at `[sp + 0x84]`) is reached
  only by laws 31 and 32, which retail never draws. The hang therefore sits in a path
  the finished game never runs.
- **Laws 56, 57 and 77** (header 431, 2026-12-10; laws 51–60 and 77–81 have record
  kinds 12, 13, 14 and 17, which no drawn law uses). Law 56 (1:681 "Damage {g103} 100",
  kind 12, parameter 100): after one enemy hit dealt 126 damage to Cid, `08138688`
  (called from `081387A4`) ran once with the attacker, the Judge leader Mike, and his
  card counter `+0x103` went from 0 to 1. Law 77 (1:702 "Dmg2: Human", kind 17,
  parameter race 1): Mike got two cards. Law 57 (1:682 "Heal {g102} 50", kind 13): no
  healing happened and no card was given. So at least the damage-threshold and
  race-damage kinds work as real laws when placed in the active list.
  `{g102}`/`{g103}` are glyph codes, probably the comparison signs ("<" and ">" if
  law 56 means "damage over 100").
- **Laws 57 and 59** (header 236 battle: a Thief (job 5), a job-13 unit and a White
  Mage (job 7); the Thief's HP set to 1 at battle start, 6,000 frames of
  `--auto-wait`). With law 59 (1:684 "Heal {g103} 50", kind 14) the Thief was
  healed from 1 to 33 HP, AI effect case 37 was chosen 8 times, and no card was
  given (a 32-HP heal is under 50). With law 57 (1:682 "Heal {g102} 50", kind 13)
  effect case 37 was never chosen and the Thief stayed at 1 HP. The AI evaluation
  therefore treats a small heal as a law-57 violation and avoids it, as it avoided
  every non-Morph action under law 85. One run per law; a card for a healing law
  was not observed.
- **Where it hangs** (IN-08 clan battle, law 32). The turn routine is a state machine:
  halfword `+0xDC` of the battle context (`0200F4E8` here) selects one of 127 handlers
  from the table at `080960F0` (bounds check at `080960DA`), and the values appended to
  the queue (0x14, 0x4C, 0x11, 0x6F, 0x15) are state numbers. State 0x11 is queued
  only at `08096934`, i.e. only by this per-turn branch; normal action violations
  never use it. Its handler (`08098E4A`) starts the judgement scene through
  `080C005C(ctx+0x40, ctx+0x04, ctx+0x44, ctx+0xB2)`, here the unit context `02022714`,
  `02022684`, `02022E34` and the violation byte 0, then moves to state 0x12, which
  polls `080C0084` and stays while it returns non-zero. The scene object at
  `020100C8` has its own 27-state machine (halfword `+0x20`, table `080BE78C`). It
  stopped in state 13 (`080BE902`), after state 12 (`080BE8A4`) had computed a path for
  the judge (unit context `+0x00`, walking actor `+0x08`) next to the violator: the walk
  never finishes, and the map layers stay hidden behind the judge sprite.
- **Why the walk never ends** (same state, 2026-12-10). State 13 loops twice a frame
  over `0809EFA4(judge)`, which dispatches on the judge object's halfword `+0xDC`
  through the 28-entry table at `0809EFF0`; it returns non-zero while the actor is
  busy. The actor at scene `+0x08` (`02022E34`, passed as `ctx+0x44`; called the
  judge above) is in actor state 5 (`0809FD44`, walking a path:
  `+0xDE` steps left, step states at `+0xE0`). Each step calls `0809EDE8(actor)`,
  which moves the sprite object (`[actor]`, here `02022714`) toward the step target:
  x (`sprite+0x08`) toward `actor+0x10`, y (`sprite+0x0C`) toward `actor+0x14`, by
  speed `actor+0x1C` along direction `actor+0x27` (0: y + 1, 1: x − 1, 2: y − 1,
  3: x + 1). The position is clamped to the target only when it would pass it; the
  step ends when both coordinates equal the target. Here the target is (0x110, 0x110),
  the direction is 1 and the speed 2: x has already passed below the target
  (0xF3A0 = −3168, falling by 4 per frame) and y stays at 0xB0 because direction 1
  never changes y. The step can therefore never complete: the walk target and the
  walk direction disagree, so the walking sprite moves off the map for ever. That
  sprite object, `02022714`, is the unit context passed as `ctx+0x40` (the
  judge, see below).
- **The path the walk follows** (same state). Scene state 12 (`080BE8A4`) allocates a
  0x1000-byte buffer (`scene+0x18`, here `020159EC`), fills it with
  `0809DD1C(scene+0x00, x = scene+0x0D, y = scene+0x0E, 0x40, buffer)` and stores the
  step count in `scene+0x14`; with fewer than two steps it skips the walk. Here the
  target tile is (8, 8) and the buffer holds two 4-byte steps, (9, 8) and (8, 8); then
  `080A0B7C(scene+0x08, scene+0x00, buffer, count)` starts the walk. Tile *n* has its
  centre at 0x20·*n* + 0x10, so the step target (0x110, 0x110) is tile (8, 8) and the
  walk from (9, 8) to (8, 8) correctly uses direction 1 (x − 1). The path is sound;
  what is wrong is the sprite it moves: `02022714` sits at y = 0xB0 (row 5) and at an
  x already left of 0x110, not at tile (9, 8), so it can never reach (8, 8) along −x.
  The scene therefore walks an object that is not standing at the path's start.
- **Whose sprite it is.** In the battle context `0200F4E8`, `+0x04` is the current unit's
  context `02022684` (unit record `02001730`, tile bytes `+0xF6/+0xF7` = (9, 8), sprite
  at (0x130, 0x110), i.e. tile (9, 8)): the violator. `+0x40` is `02022714`, whose
  record is `020033E4`, the fifth enemy slot, i.e. the battle's referee judge (job 104
  in header 272), standing at tile (5, 5); `+0x44` is its walking actor `02022E34`. So
  the walker is the judge after all, and the path starts at the violator's tile
  (9, 8): the scene expects the judge to be at the violator's position, then step to
  (8, 8). The judge's sprite was never moved there, so it walks from (5, 5) toward a
  target it can never reach. The step that would place the judge, which the ordinary
  violation scenes perform before this walk, is the missing input on the dead path;
  it was not located.
- **The scene's script.** The scene setup (`080BE578` onward, run at the violation)
  stores the three contexts, picks the target tile with `080C4E04` (it reads the
  violator record's tile bytes `+0xF6/+0xF7`; result in `scene+0x0D..+0x0F`), then
  pushes the scene's states onto a stack (`scene+0x22` depth): state 0 runs first and
  each finished state pops the next. Watched writes of `scene+0x20` from the law-32
  violation (frame 71 of the run from the IN-08 clan battle) show the order
  0 → 1 (frame 72) → 3 (97) → 4 (98) → 12 (162) → 13 (163). State 0 starts a camera
  move to the judge (`[scene+0x00]`), 1 waits for it, 3 plays the judge's animation 7
  with sound 0x87, 4 waits 64 frames, 12 builds the path and 13 walks it. No state in
  this order moves the judge's sprite to the path's start, so the placement belongs
  either to a state this script skips (state 2, a camera move to the violator, is
  never pushed) or to the code that runs before ordinary violation scenes.
- **The missing input: the movement map** (2026-12-10). The path builder (`0809DD1C` →
  `0809C0C4`) does not start from the unit it is given: it reads the shared movement
  map at `ctx+0x3C` (`02021A1C` for every unit context) and walks back from the target
  to that map's origin. The map is rebuilt only by `0809DCF8(…, 1, unit)` from the turn
  routine at `08097312` (through `0814C2D8` and `0814C524`). An ordinary violation
  (law 56 forced in the header 431 battle) runs: card to the violator Mike at frame
  11980, map rebuilt for the referee judge `020225F4` at 11982, scene start at 11987;
  the path then starts at the judge's own tile (5, 5) (buffer (5, 5), (6, 5), (7, 5),
  …, seven steps to (10, 6)) and the walk ends after about 58 frames. On the law-32
  path the order is: map built for the judge `02022714` at its turn (frame 13361),
  per-turn law check for the next unit (`0813929C`, record `02001730`) at 13372, map
  rebuilt for that unit, the violator `02022684`, at 13374, scene start at 13392. The
  scene therefore uses the violator's map, so the path starts at the violator's tile
  (9, 8) while the judge's sprite is at (5, 5), and the walk can never end. The dead
  path is missing the judge map rebuild that ordinary violations get before their
  scene; queuing that step (or calling `0809DCF8` for the judge before scene state
  12) looks like what a fix for a bonus would need.
- **A first patch attempt failed.** From a state saved just after the judge's turn
  (frame 13367), `--set-reg 809730E:2:02022714` replaced the violator with the judge
  as the third argument of the post-check `0809DCF8` call (seen once, frame 13374).
  The scene still ran 0 → 1 → 3 → 4 → 12 → 13 and stopped in 13 with the same
  two-step path (9, 8) → (8, 8). So that argument does not set the map's origin; the
  origin comes from another source, probably the turn routine's current unit, which
  an ordinary violation switches to the judge before its scene. Which field that is
  was not found (the object `0201F13C` passed as the first argument holds no unit
  context pointer in its first 0x200 bytes). The patched run's movement map did
  differ from the unpatched one at frame 20 (409 bytes in `02021AC4`–`02021F9x`), and
  the path builder was called once, at frame 13484, as `0809DD1C(02022714, 8, 8)`,
  yet it returned the same path. `0809DCF8` only queues a job (`0814C224`, at most 16)
  that `0814C2D8` runs later, so the map's origin and the path walk-back are not
  settled by this test.
- **How the ordinary violation prepares the judge** (law 56 run, segment from frame
  11640, writes of the battle context `0200F4E8`). At the card (frame 11980) the
  violation code at `080998C2` copies `ctx+0x40` (the judge) into `ctx+0x08`, the
  current unit, then queues turn state 0x11 (the judgement scene) and switches to
  state 0x4D; state 0x4E follows at frame 11981, and the handler around `08097300`
  rebuilds the movement map for `ctx+0x08`, now the judge. The dead per-turn branch
  (`0809691C` → `08096934`) instead appends 0x11 directly, followed by the ordinary
  turn-start states 0x6F, 0x15 and 0x4C, so `ctx+0x08` stays the violator and the
  judge-preparation states 0x4D/0x4E never run. Reproducing that preparation (set
  `ctx+0x08` to the judge and run 0x4D before 0x11) is the likely fix; it was not
  tested. This is game logic
  on values set by the scene's path step (state 12), so the hang is most likely the
  same on hardware; which input to state 12 is missing in this unused path (for
  example the violator's position) was not traced.
- The enemy Judge leader of header 431 (name field 106) is shown as "Mike". Template
  name fields index text selector 2 (unique names): 2:105 Reinhold, 2:106 Mike, 2:6 Cid,
  2:10 Ezel and so on.

**Card readers of the law table** (static, 2026-12-09). The ROM loads the table address
(`086E8AAC`) at 24 sites. Ids 1–0x55 are law cards, 0x56–0xAA the anti-law card of id − 0x55,
and ids above 0xAA index 4-byte records at `08399734` (171–176 have byte 0 = 6, 177 has 7).

- `080CF994` (the E670 builder, below) turns a drawn law id into an anti-law card always when
  bit 7 of `+0x02` is clear, never when only bit 7 is set, and with `rand(2)` when bits 7
  and 6 are both set.
- `080D5CC8`, called from `08047F18`, `08047F64`, `08049A04`, `080D3B54` and `080D3B7E`,
  draws one card from the first 1–7 groups of `6e8994` (the count comes from story flags, as
  in E620). Each listed law weighs 1 if bit 7 of `+0x02` is set (gives the law card), plus 1
  if bit 6 is set (gives the anti-law card); each group adds 1 for card 0xAB + group.
- `080CFC78(card)` returns a value: for a law or anti-law card `+0x00` × 2, × 4 when `+0x0E`
  equals `02002E5E`, × 1 when it equals `02002E5F`. For cards above 0xAA it is byte 0 × 4,
  × 8 or × 2 when `02002E5E` or `02002E5F` is 9. Its five callers (`08054014` … `08055214`)
  sit in a UI module (`08053DB8..08055400`) that also reads the card list at `02002E64`;
  the screen is the **Card Keeper** in Cadoan (below). Earlier saves do not reach it: the
  world map Laws panel, Party, Clan → Mission Item, Area List, System, the Sprohm shop
  (IN-13) and the Baguba Port shop and pub (IN-19) neither call it nor read
  `02002E5E..02002E77`. (The yellow and red icons on the Party unit panel are that unit's
  yellow- and red-card counts, not law cards.)
- `080CFB3C` (called from `0800986E`) fills `02002E5E`–`02002E61` with `rand(9)+1`, never 3 or
  5, each pair with two different values. `080CFBF8`, called from the day-advance routine
  `08037584` every fourth call (a 2-bit counter in bits 2–3 of `02002E58`), copies
  `02002E60`/`02002E61` into `02002E5E`/`02002E5F` and draws a new pair. Categories 3 and 5
  (the `dummy` laws and 56–61) are never chosen. Observed in IN-08: travelling to Cyril
  (Madmoon day 2 → 4) ran it from `080375D7`; `02002E58` went from `0x0B` to `0x03` and the
  four bytes from `06 08 08 01` to `08 01 04 09`.
- `080288A6`, in a loop over twenty card slots, marks an anti-law card usable when its law
  is in the active list (`02003C34`; the loop bound is byte `02003C32`, 2 in DS-20,
  where the count `02003C33` is 1; empty slots are skipped) and a card 0xAB–0xB0 usable when
  an active law has `+0x00` equal to card − 0xAA.
- The world map Laws panel (L) reads only `+0x01` (`0803AFCA`), for the listed laws.

**The Card Keeper** (2026-12-09, EUR IN-08, a late save: row byte `02001F6A` = 6). In
IN-08 the Clan menu has a **Law Cards** entry (the 20 owned cards; discarding is offered)
and a pub rumour, "Ezel's Secret Shop", says a shop for law card traders opened in Cadoan.
Cadoan's town menu has **Card Keeper** (Trade, Gossip, Leave). Trade lists the 16 cards of
`02002E64` (`02 03 6d 02 57 03 58 …`: law cards with a pink icon, anti-law cards such as
`6d` = Holy, law 24, with a yellow one) and shows for the selected card **Rate**
(`080CFC78`, called from `08054018`) and **Rank** (`080D0480`, `+0x00`). With `02002E5E` = 8
and `02002E5F` = 1: Techniques (law 2, rank 6, category 1) shows Rate 6 (rank × 1); Color
Magic (law 3, rank 5, category 2) and Holy show Rate 10 (rank × 2). Choosing a card opens
the player's cards, each with its RANK; the panel adds up Cards and Rank. Offering Ganging
Up and Instruments (rank 3 each) for Techniques (Rate 6) gave "That looks like a trade to
me."; one of them alone (Cards 1, Rank 3) did not. So a trade needs offered ranks adding
up to the Rate, and the market categories halve or double what a card costs.

A `--watch-reads` scan of the law table over 600 `--auto-wait` frames in the 302 battle
states saw, besides the readers of `+0x01`, `+0x04` and `+0x05..+0x0B` listed above, one card
path: in `river-deploy-start-2` (and `river-magic-menu-3`) the builder `080CF994` ran once at
frame 43, called from `08128A8C`, and read `+0x02` at `080CFAD0`. Row byte `02001F6A` was 0.
The list at `02002E64` went from 10 to 16 cards (`42 2c 73 9f 29 9d 96 43 6e 4b 2c 22 32 2b
46 73`): all from row 0, five anti-law cards (`73`, `9f`, `9d`, `96`, `6e`) and eleven law cards, every
one of a law with bits 7 and 6 set, as the rule above allows. The other card paths
(`080CFC78`, `080CFBF8`, `080D5CC8`, `080288A6`) are static readings and were not observed.

**A broken law in ordinary play** (2026-12-09). In DS-20 with law 20 (Oggetti, Items) Polly used
a Potion on herself (Action → Items → Potion → Execute). The matcher `08138040` ran once
with Polly as source and target (from `08138CEE`), the judge walked to her and the banner
"Polly: Yellow card!" ("Cartellino giallo!") appeared. The announcement switch read only
the Potion's condition (251, value 0); no record of abilities 341–344 was read and the
banner list at `0200F8C0` was only cleared. The card was given by `08138688(unit, …)`,
which on Polly's record cleared `+0xD6`, incremented byte `+0x103` (0 → 1; the increment
is skipped at 9 or when the byte read by `080CCF00(0x0D)` is 1) and set persistent
`+0x28` bit `0x0040` (Yellow Card; 0x0081 → 0x00C1). Its other branch increments byte
`+0x102` and sets `0x0068` instead. So the judge's yellow card does not go through
ability 344's condition 53.

**Second offence: red card.** Repeating the same Potion with Polly's `+0x28` poked to
`0x00C1` (Yellow Card) and `+0x103` to 1 took the other branch: the judge showed a red card
on screen and Polly left the field. `08138688` cleared `+0xD6`, set `+0x102` to 1,
`+0x28` to `0x00E9` (adding `0x0008` and `0x0020` to Yellow Card) and byte `+0xF0` to 2;
about 800 frames later every live and timed status byte (`+0xD8..+0xED`) was cleared.

Abilities 341, 342 and 344 use descriptors 205–207 (handler 8, internal cases 90, 91 and
92, the AI cases described under [effect cases](#effect-cases-and-status-bits)). Neither
card above read them, nor did a run where the enemies knocked out clan units set to 1 HP,
so these readers do not use them; Cid's Advanced Law does (below, for 341 and 342). The user-supplied final-battle
snapshots (phases 2 and 3) include a job-106 Judgemaster as an enemy; 5,000 frames of each
phase after START with `--auto-wait` read the condition byte of abilities 331, 332 and 334
and the AI bytes of abilities 23–336, but never a record of 341–344.

**Judge points on a knockout** (2026-12-09). In DS-20 Polly (judge points 1, "GP" on her
panel) moved next to the Bangaa at `020030cc` (HP poked to 1, Stop poked on `+0xEA` so the
hit showed 100%) and used Attacca. The target dropped to 0 HP, a star appeared over Polly
and her halfword `+0xD6` went from 1 to 2 (Exp 69 → 83 at `+0x0A`). The store is at
`080BF3B8`: for each 8-byte entry of a list on the action struct (count byte `+0x6E`) it adds
the entry's byte `+4` to the unit's `+0xD6` and caps the sum at 10; the same block calls
`080CC38C(0x43, 1)`. `--watch-reads 08713340-087133B0` (the 28-byte records of abilities
341–344 in the table at `08710E04`) saw no read during the attack, the knockout and the
award. So `+0xD6` holds the judge points: both cards above clear them. Ability 341
(JP Gift) is not what awards them for a knockout.

#### Announcement case rules

The case bodies (`080AB0B8`–`080AB232`) test the target record passed in `r2`
(stride `0x2C`): a flag halfword at `+0x0C`, signed halfwords at `+0x22`,
`+0x24` and `+0x26`, and a halfword id at `+0x2A`. An accepted case stores
the turn struct's first word at entry `+0`, a number at `+6` and a pointer at
`+8`. "Fallback" means: accept only when flag `0x1000` is set, with
`+6 = |id − 1|`.

| Conditions | Abilities (EUR) | Accepts when | Entry `+6` / `+8` |
|---|---|---|---|
| 1, 8, 9 | 13, 339, 343; 170; 184 | flag `0x0004`, else fallback | `\|+0x22\|` / 0 |
| 2, 6, 12, 14 | 81; 168; 217; 226 | flag `0x0008`, else fallback | `\|+0x24\|` / 0 |
| 7 | 169 | flag `0x2000`, else fallback | `\|+0x26\|` / 0 |
| 3 | 83, 137 | always; id 0 changes the code to `0x20` ("found nothing") | 0 / text for the id |
| 13 | 224, 225, 289 | id ≠ 0 | 0 / text for the id |
| 5 | 163–167, 171 | flag `0x1000`; then a check through `08132xxx` picks one of two text sources | 0 / text |
| 4, 10, 19, 15 | 91, 126, 181; 188; 307; 265 | always | 0 / target's name |
| 51 (EUR only) | 341 | `+0x22` ≠ 0 | 0 / target's name |
| 16, 17, 52, 53 | 326, 346; 288; 342; 344 | always | unchanged |
| 11, 18, 20–50 | 202–210 use 11 | never (shared exit) | — |

The probe's `--trace-always` also records the `0x2C` bytes at `r2` on entry.
With them, the replays of the condition table above were checked against these
rules: 112 of 112 calls matched (13 runs, conditions 0–5, 7, 13, 15, 16, 19, 51
and 52). In that state every target record had flags `0x8081` and zeros at
`+0x22`–`+0x27` and `+0x2A`. So these runs prove the rejecting branches and the
cases that always accept. The branches that accept on a flag, an amount or an
id are read from the code only. What sets the flag bits and the amounts in the
target record is not traced.

## Job-provided initial ability (EUR)

Job-record byte `+0x2C` is a race ability-list row used by one unit-construction
path. EUR `080CD40C` calls `080CDC74` after the template ability initializer.
That helper calls `080CCC48(unit, 0x21)`, which passes the unit's job bytes
`+0x05` and `+0x07` to `080CBEC8` as the primary and alternate rows. The
getter's selector `0x21` reaches `080CC294`, which reads job byte `+0x2C`
after the normal redirect handling. For a zero result, `080CDC74` skips its
ability-byte write. For a nonzero result *n*, it writes `0xE4` to unit
`+0x40 + n`. This marks the selected list entry learned and stores 100 in
its low seven-bit AP counter; the AP display uses tens as described above.
This particular helper does not equip that entry as the unit's support
ability. The nonzero path does not check the list length before the write.

In the 116 original EUR job records, only rows 62 and 63 have nonzero values:
3 and 7 respectively. Both have race 14 and no redirect. Their selected rows
are inside their own job ranges, 1–4 and 5–8. The two race-list entries have
the same descriptor values: kind 3 (support), ability ID 14 within that kind,
and the same name and description references. The field stores the **list
row**, not that ability ID. The asset implementation labels race 14 `panther`.

The earlier Clan Dip summary above reports one additional `080CDC74` write
and lists template jobs 11, 2, 33, 31 and 39. In the authenticated EUR table,
all five of those direct job rows have redirect byte zero and `+0x2C` zero.
If the unit's primary job at the call matched one of those rows, this helper
would skip the write. The effective job at the reported write and its
provenance need reconciliation before assigning it to one of those templates;
no new replay was run.

The authenticated census and decoder results are retained in
`dref2-job2c-discovery-pss5w_7h`, `dref2-job2c-context-miz_4bga` and
`dref2-job2c-builder-decode-omrn640n`. The independent instruction assertions
and invented state examples passed in `dref2-job2c-proof-wampfn8r`. The call
search is bounded and does not exclude indirect or dynamic consumers. Other
writers, ordinary reachability, regional equivalence and gameplay effects
remain unverified.

## Job flags in animation and targeting (EUR)

Selector 40 of `080CCC48` passes the unit's primary and alternate job bytes
to `080CBEC8`. After its redirect handling, the getter reads byte `+0x31` of
the effective 52-byte job record. This byte is currently omitted from
`ffta-jobs-1` and has previously been associated with monster families. The
following EUR paths establish additional uses of two of its bits; they do not
establish a complete name or meaning for the byte.

**Both bits are fields of `ffta-jobs-1` since 2026-12-17.** Bit `0x04` is `throws_snowballs`: `080BB650` gives a Fight of
these jobs, the seven of Snowball Fight, 4 cells of range whatever the unit holds. Bit `0x02` is `never_turns`: context
`+0x20` is the facing that the unit had when its figure was made (`0809A888`), so the sprite keeps showing that side.

In `0809ACF8`, the incoming offset byte is saved at animation context `+0x1F`.
When bit `0x02` is set in the unit's effective job byte, the code instead uses
the signed byte at context `+0x20` as the offset added to the animation value
passed to `08022788`. In `0809AE1C`, the same bit makes the third argument's
signed animation offset zero before it is added to the animation value sent
to that helper. The unit is read through the context's first pointer. These
are code paths, not a visual test of any particular sprite.

Bit `0x04` affects a different path. With a non-null unit, `080B82A4` chooses
shape flags `0x1C0` for generator mode 0 or `0x1C2` for a nonzero mode;
both select shape `0x40` after masking. The selected mode-0 generator uses
radius 4. The nonzero-mode generator uses budget 1 and writes the center via
the direct case described in the [targeting review](rom_data_targeting.md#shape-0x40-generators).
Other target checks can still apply.

Across the 116 raw EUR job rows, byte `+0x31` has values 0, 1, 2 and 4 in
84, 20, 5 and 7 rows respectively. The five rows with bit `0x02` are 99,
100 and 109–111; the seven with bit `0x04` are 90–96. This is a census of
the original rows: redirects and alternate job bytes determine the effective
value at a call, and no global restriction on edited values is implied.

`dref2-job31-discovery-a_cne2m5` authenticated the EUR census and located
bounded direct-call leads. `dref2-job31-animation-decode-0tmfxvwg` and
`dref2-job31-routing-decode-d3fri1qn` decoded the selected instruction
windows. `dref2-job31-proof-eivkxy_d` independently checked the getter,
redirects, selected bit tests, animation arguments and targeting branches.
It also checked invented bit combinations; no guest code was executed. Other
consumers, actual target outcomes, visual behavior, regional equivalence and
gameplay remain unverified.

## Mission region filter (EUR)

The mission record's three-bit value spanning `+0x03` bit 7 and `+0x04`
bits 0–1 is returned by selector 7 of `080D1F30`. It is separate from the
editable `territory` and `rank` fields in the adjacent bits. In three passes
of `080D3FC4`, the game reads this value directly while walking the linked
mission board described in [Pub mission board](#pub-mission-board-eur).
After the preceding checks for each pass, a zero value passes this particular
comparison. A nonzero value must equal the routine's third argument; a
mismatch skips the entry in that pass. A match can still fail later checks.

Two checked callers, `0805F5D6` and `08060A60`, derive that argument by
passing the byte at `02001F69` to `080377DC`. On its ordinary lookup path,
that helper compares the input against byte `+3` of the 30 twelve-byte world
records beginning at `02002CC0` and returns the first matching record's
one-based position. It can return zero when no position matches or when its
earlier special-case guards apply. The selected callers pass the result to the
mission-list routine with a maximum of 16 entries.

For example, on these calls a field value of 3 passes this comparison when
the helper returns 3 and is skipped when it returns 2 or 0. Field value 0
passes this comparison for any helper result. The authenticated EUR mission
table has 21 nonzero values: seven 2s, three 3s, four 4s, five 5s and two 6s.
This describes a location-dependent filter on selected list-building paths,
not the complete conditions for offering or completing a mission.

Selector 6 still returns bit 1 of byte `+0x41`; 325 original rows set it.
The bounded direct-call search in
`dref2-mission-opaque-discovery-rdyrzm8y` found no immediate selector-6 call
in its 32-byte lookback, but cannot rule out indirect calls, dynamic
selectors or direct record reads. Its meaning remains unknown; see the
[bounded reader search](#mission-bit-1-reader-search-eur).

`dref2-mission-filter-decode-_7s7sc3o`,
`dref2-mission-filter-callers-bf51ylf_`,
`dref2-mission-filter-context-j7dwxila` and
`dref2-mission-region-tail-1xlheclk` retain the decoded EUR windows.
`dref2-mission-region-proof-wtxpw2iw` checks those paths and exhaustively
compares invented packed-byte values and local filter outcomes. No guest code
or gameplay was run; other callers, final screen behavior, regional
equivalence and the selector-6 meaning remain open.

## Mission bit 1 reader search (EUR)

A bounded follow-up searched the authenticated EUR code range
`08000000..08150000` for references to the start of the 70-byte mission
table or its next row. It found 40 aligned literal words and 41 possible
PC-relative loads. Within 512 bytes after those loads, the `add #65` and
nearby byte-load pattern identified 12 distinct candidate instruction sites.
These are syntactic candidates: proximity alone does not establish that every
site receives a mission-record pointer or that it is reached in play.

One candidate, `080D2096`, is the previously known selector-6 getter. Under
local record-pointer assumptions, the other 11 candidate windows isolate these
masks of the little-endian `+0x41..+0x42` word, rather than bit `0x0002`:

| Mask | Candidate sites |
|---|---|
| `0x0001` | `080D2082` |
| `0x0004` | `080D69A0` |
| `0x0008` | `080D378C` |
| `0x0010` | `080D2BCA` |
| `0x0020` | `080D2C0C` |
| `0x0400` | `080D4144`, `080D4534`, `080D4CC0`, `080D4D70` |
| `0x0800` | `08031CC6` |
| `0x1000` | `080D68B8` |

A further search over the same literal-load neighborhoods found no candidate
using either `add #64` followed by a byte load at offset 1, or `mov #65`
followed by a three-register add and a byte load at offset 0. Both searches
use bounded instruction gaps and do not cover all possible encodings.

`dref2-mission-bit1-discovery-0b1brqdw` retains the candidate census and decoded
windows; `dref2-mission-bit1-alt-6usi5frg` retains the alternative-pattern
search. `dref2-mission-bit1-mask-proof-3i1rem53` checks each candidate's local
instruction sequence against all 65,536 invented packed values, assuming the
record-pointer aliases for that window. No guest code was executed. A consumer
of selector 6 or a direct test of its bit remains the prerequisite for naming
it; dynamic selectors, other address derivations, pointer provenance, other
code ranges, regional equivalence and gameplay are still unverified.

## Scene flag and unit marking (EUR)

Bit `0x04` of scene-record byte `+0x08`, currently omitted from
`ffta-scenes-1`, has a reader in the original EUR code. In the state-1 branch
of `08125C70`, `08125CAC` calls `08128EF0` before advancing the state byte to
2. The helper uses the selected scene index at `02003C2A` to read the
little-endian flags at `0871C760 + 12 * index + 8`. With bit `0x04` clear,
it skips the following conditional unit lookup and write.

With the bit set, `080CBD24(2)` searches the twelve live unit records at
`02002FC4`, then the 24 at `02000080`, in that order. Their stride is
`0x108`; it returns the first whose byte `+0x04` equals 2, or zero. The result
is passed to `0809CC78`, which searches the actor list owned by the pointer
at `0200F4B0` for an actor whose first word matches that result. When the
actor search returns nonzero, `080D1DD4(unit_pointer, 1)` sets bit `0x80`
in unit byte `+0xED`, preserving the other bits. The caller does not explicitly reject
a zero unit result before the actor search. All branches then continue into
the shared scene-state cleanup. The lookup and matching conditions matter;
the scene bit alone does not prove that a unit is changed.

The previously unrecorded getter `080D1758` returns that unit bit as 0 or 1.
On one path through dispatcher `080BBC9C`, when its second argument has bit
0 clear and bit 1 set, `080BD40E` applies the getter to the selected actor's
unit. If the bit is set, the path calls `08144F04` with sound-directory ID
106 and takes the dispatcher's shared return with result 1. If clear, it
continues at `080BD424`, calling the same audio helper with ID 104. The
helper starts the selected sound only when bit `0x02` at `020084D8` is set.
This describes the checked branch; it does not prove that a particular scene
reaches it or that the marked unit is the one selected later.

The authenticated EUR scene table has 33 rows with the scene bit set: 1–26,
51, 116 and 216–220. This census includes all 256 physical rows and is not a
restriction on edited values. `dref2-scene04-discovery-v36w3ibd` retains the
reference-led location and census. EUR instruction windows are retained in
`dref2-scene04-context-px34ue37`, `dref2-scene04-actors-d10gs31c`,
`dref2-scene04-getter-mt0rtkuf`, `dref2-scene04-audio-r1b108yn`,
`dref2-scene04-dispatcher-k63gyk3w` and `dref2-scene04-branch-x4nns8xi`.
The independent `dref2-scene04-proof-hcu_uq23` checks opcode, literal, call
and branch pins.
No guest code or gameplay ran. Actor identity continuity, other readers,
observable effects, edited scenes, USA equivalence, Windows and devices remain
unverified. The separate [scene byte `+0x07` trace](#scene-byte-and-script-mode-eur)
describes another conditional path.

## Scene byte and script mode (EUR)

In the state-5 branch of `08125C70`, the original code reads the selected
scene at `0871C760 + 12 * byte(02003C2A)`. If the **whole byte** at `+0x07`
is nonzero, or bit `0x04` of the word at `02003C24` is set, it writes 3 to
halfword `0200F426` and clears byte `0200F391`. Otherwise it writes 2 to
`0200F426`, without that byte clear. Both paths advance the command state byte
from 5 to 6. The prior call and other state updates still occur.

The authenticated 256-row EUR table contains 207 zero bytes and 49 bytes equal
to 1 at this offset. The observed data therefore uses only bit 0, but the code
tests all eight bits for zero. An edited value such as `0x80` also selects 3;
the census is not a restriction on edited data.

The selected mode has these independently checked consumers:

- Event command `06` (`fade`) uses handler `0812670C`. When the current
  halfword at `0200F426` is 3, it returns `0x110` without calling the fade
  helper. For other values it calls `0812A638` and returns `0x115`. Command
  `07` at `08126738` calls that helper and returns `0x115` even in mode 3.
- Event command `18` (`change_state`) with argument 9 uses the branch at
  `0812602E`. It first stores the argument in its command state. Mode 3 then
  returns `0x110` without calling the transition helper `0812DBBC`. With
  another mode, story flag `0x40` and another helper can also prevent that
  call; reaching mode 2 alone does not guarantee a transition.
- Battle state 106 reads only the low byte via `0809E018`. The
  [script and battle callbacks](#script-and-battle-callbacks-eur) coordinate
  the two paths with a separate request bit.
- The [exit routine](#event-170-exits-and-restart-request-eur) compares the
  whole halfword with 3. Reaching that comparison depends on the event exit.

`dref2-scene07-discovery-hju1vpl3` retains the source census, command-directory
join and EUR windows; `dref2-scene07-battle-e3eunpdt` and
`dref2-scene07-transitions-rw_4_emu` retain the other decoded windows.
`dref2-scene07-proof-3dz_inu3` independently checks opcode, literal, call and
branch pins and models the selected instructions on 3,072 invented memory
states, including all 256 possible byte values. The following sections extend
that static evidence through selected callbacks and event exits.

## How battles select event 170 (EUR)

**Event 170 is the only program in the EUR relative archive that uses
`change_state(7)`.** This command selects the mode from scene byte `+0x07`
and the override at `02003C24 & 0x04`. No scene names 170 as its
`first_event`. Looking only at that field misses the battle code that
queues the event.

Battle state 126 at `0809869C` queues 170 directly. On another path, state 6
calls `0800A6B4` at `08096544`. For selectors 3, 5 and 6, `0800A158` passes
the preceding auxiliary script result, reduced to 0 or 1, to `08009F88`.
This routine selects the secondary [battle header](rom_data_maps.md#battle-header-fields)
when `02002172` is nonzero and the primary at `02002170` otherwise.
The first successful diversion below queues event 170 and returns 1.

| Test in order | Condition | Effect on override bit `0x04` |
|---|---|---|
| `08009D80` | First roster unit at `02000080` has at least one bit from each of `0x0081` and `0x0120` in halfword `+0x28` | Set |
| `08009EBC`, byte `02002190` equals 8 | Unit ID 10 has any bit in `+0x28 & 0x0120`. The lookup searches the 12 battle slots before the 24 roster slots | Set |
| `08009EBC`, other byte values | Scene 49 or 57 and the first battle slot at `02002FC4` meets one of the conditions below | Preserve |
| `08009FD6` | Header byte `+0x24` is zero and the player count is zero | Set if `080D2790(0)` succeeds, otherwise preserve |

Game byte 13 equal to 1 skips both early helpers. Story flag `0x40` blocks
both branches of `08009EBC`. For scenes 49 and 57 the first battle slot
qualifies if unit ID `+0x04` is zero, HP is zero with `+0xE8 & 4` clear,
`+0xE8 & 0x40` is set, or either bit in `+0x28 & 0x0120` is set. Both
scenes have a zero mode byte. A previously set override can still select 3.

`080D2790` returns zero if story flag `0x40` is set. Otherwise its low-byte
argument chooses the test.

- Zero converts location `02001F69` to a [one-based world slot](rom_data_scripts.md#world-location-command-1e-eur)
  with `080377DC`. The reader at `0803A5D4` takes the low byte at
  `083959A4 + 4 × (slot − 1)`. Only slots **27, 28 and 29** have value 8
  in the 30 physical [E219 words](#e219-european-indexed-word-lookup).
  Slot zero reads the preceding word, whose low byte differs from 8.
- Nonzero tests whether the **primary** header's judge byte `+0x21` is zero.
  The zero-player branch passes zero, so a missing judge alone cannot
  explain this override.

`08009BE8` replaces the queue with one entry at `02002194`. For event 170
it writes 60 to `02002191`. Activation at `0800A0BC` copies the event number
to `02002192` and sets flag `0x21F`. The manager at `08125460` resolves that
key through `08125E8C` and requests a task with callback `08125AC8`.

## Battle objective checks (EUR)

Byte `+0x24` is zero in all 442 EUR battle headers. A nonzero value would
skip the player count at `08009FE4` and go to the objective switch.
The player count uses list `+0x14` of the object returned by `0809A498`.
The objective checks use list `+0x18`. For a valid unit pointer in the
actor's first word, callback `0809C2C8` counts the actor when all apply.

- HP at `+0x18` is nonzero or unit byte `+0xE8` has bit `0x04`.
- Neither `+0xE8` nor `+0xED` has bit `0x40`.
- Filter bit 0, when set, excludes units with `+0x28 & 0x2000`. Filter
  bit 1, when set, requires unit ID `+0x04` in 30–31, 57–70 or 82–84
  (`080CBE18`). The player count at `0809DED0` sets only bit 0.

If execution reaches the switch at `0800A020`, a positive count keeps
the incoming result. The table gives the other cases. A return of 2
requests auxiliary selector 7 at `0800A192`. The event script still
determines what follows.

| Header `+0x22` | Reader and filter | Result with no qualifying actor |
|---|---|---|
| 0, `defeat_leader` | `0809DFE0`, [leader check](#two-leader-checks-eur) | 1 on late diversion, otherwise **incoming result** |
| 1, `defeat_all` | `0809DE94`, filter 0 | 1 on late diversion, otherwise 2 |
| 2, `survive` | `0809DE94`, filter 0 | 2 |
| 3, `destroy_targets` | `0809DF60`, filter 2 | 1 on late diversion, otherwise 2 |
| 5, `snowball` | Default branch, no count here | Incoming result |

The late check `08009DCC` requires `080D2790(0)`. It queues 170, sets
the override and returns 1 when the first roster unit has any `0x0081`
bit and either zero HP or bit `0x0100` in `+0x28`. It also sets flag
`0x256` for zero HP with `+0xE8 & 0x40` and `+0x28 & 0x0120` clear.
If that unit does not divert execution, the helper looks up ID 8. With
any `0x0081` bit, zero HP, `+0xE8 & 0x40` clear and `+0x28 & 0x0100`
clear, it sets flag `0x257` and returns **zero**.

### Two leader checks (EUR)

The list check at `0809DFE0` visits units with `+0x28 & 0x4000` through
`0809E460`. It clears the count byte and leaves its adjacent filter byte
untouched. On the checked path from the successful player count, the filter
comes from the preceding stack frame.

1. Let `S` be the caller's stack pointer at `08009FE4`. The player counter
   uses 24 bytes. At `0809DEF4` it stores callback pointer `0809C2C9` at
   `S − 16`.
2. The leader counter at `0800A042` uses 16 bytes. Its byte store at
   `0809DFE8` clears `S − 16` only. In the checked sequence the last write
   covering `S − 15` still comes from the callback pointer.
3. The little-endian second byte is `0xC2`. Its low two bits select the
   restricted ID set above. With otherwise identical synthetic leaders,
   ID 30 passed and ID 1 did not. This depends on the call sequence and
   stack contents. The evidence does not establish intent.

Separately, **auxiliary** opcode `06` at `0800A330` resolves a single
unit. For selector 128 it skips the jump when the lookup fails or
`+0x28 & 0x0120` is nonzero. Otherwise it jumps for a unit missing either
the enemy or leader bit. An enemy leader takes the jump only with nonzero
HP and `+0xE8 & 0x40` clear. This branch uses no inherited ID filter.
The [relative archive's opcode `06`](rom_data_scripts.md#commands-by-name)
belongs to a different directory and controls a fade.

## Script and battle callbacks (EUR)

The [relative event command](rom_data_scripts.md#commands-by-name) `18`
enters `08125FC8`. For the arguments below the handler returns `0x11C`.
The task dispatcher calls `08125C70` using the state byte at script context
`+6`. The table distinguishes that byte from the mode at `0200F426`.

| Argument | Physical uses | Context states | Mode write | Bit to wait for in `0200F424` |
|---|---:|---|---|---|
| 3 | 52 | 1 → 2 | 0 at `08128F4A`, after [conditional unit marking](#scene-flag-and-unit-marking-eur) | `0x02` |
| 6 | 52 | 3 → 4 | 1 at `08125D0A` | `0x08` |
| 7 | 1 | 5 → 6 | [2 or 3](#scene-byte-and-script-mode-eur) at `08125DAE` | `0x08` |

Argument 3 clears byte `0200F391`, clears bit 0 of `0200F424` and sets
`0x02`. After the bit clears (one site is `08096652`), state 2 calls
`081293D0` and resumes at `0x100`.

Arguments 6 and 7 clear mask `0x81` and set `0x08` in `0200F424`. If
halfword `02003C28` is zero they also set `0x10`. A nonzero value leaves
that bit unchanged. With flag `0x21F` active, battle state 7 sees the
request and advances to 106. The low byte read at `0809E01C` selects
the following paths.

| Mode | Work in battle state 106 | Condition for releasing the script |
|---|---|---|
| 1 or 2 | Set bit 0 in `02003C24` for 1, clear it for 2. Call `08094F04` with 0 or 1 respectively, adding 128 if `0x10` is set in `0200F424` | State 109 waits for a zero low byte from `08094FD8`, calls `08094EA0` and clears `0x08` at `0809897E` |
| 3 | Call the [localized animation constructor](rom_data_obj.md#e607-european-localized-indexed-obj-animation-banks) at `08095480` | States 107 and 108 check the animation and clear `0x08` at `08098942` |

State 107 requires a nonzero low byte from `08095564` and a successful
`080959C0` comparison. The signed halfword at object `+0x0E` must reach
the unsigned halfword pointed to by `+0x18`. Then `080959E0` writes 3 to
`+0x64`. State 108 waits for a zero low byte from `08095564`, calls
`080959A4` and passes 24 roster slots to `0809E068`.

Both paths reach battle state 110. When the request bit clears, script
state 4 or 6 sets bit 0 in `0200F424` and resumes at `0x100`. The mode
survives that sequence in the model. Independently, [scene setup `48(1)`](rom_data_scripts.md#scene-setup-command-48-eur)
clears the mode at `08127A52`. The initialization call at `08025230`
also covers both mode bytes when vector `08370EB0` still selects the
original clear routine. Its 152-byte range starts at `0200F390`.

## Event 170 exits and restart request (EUR)

**Mode 3 alone does not establish a restart.** Flag `0x244` selects the
exit before the outer controller tests the mode. Command numbers here
are zero-based indices in the 41-instruction program.

- At entry, [branch `6E`](rom_data_scripts.md#question-results-and-branches-6e-and-71-eur)
  tests game byte 13. When it equals 1, the program sets `0x244`, clears
  `0x41` and runs [command `61`](rom_data_scripts.md#link-state-and-delay-61),
  which clears byte 13. Other values skip these writes. Command 10
  tests the byte again, so its value can differ from the entry value.
- If that second test fails and flag `0x40` is clear, the program clears
  `0x24D` and tests world slots 27, 28 and 29 with `if_kind`. A match sets
  `0x24D` and checks `0x256` for an extra presentation branch. The other
  paths that skip the entire slot check preserve the incoming `0x24D`.
- Command 23 at byte offset 79 is `change_state(7)`. After the battle
  callback releases it, `0x24D` selects [zero-HP cleanup](rom_data_scripts.md#zero-hp-actor-cleanup-command-60-eur).
  Then `change_state(9)` runs, command 28 clears `0x24D` and the script
  requests a [roster reset](rom_data_scripts.md#roster-reset-52). The
  [mode checks](#scene-byte-and-script-mode-eur) affect both argument 9
  and the later fade.

Command 35 tests `0x244`. The `leave` handler at `08126960` writes its
operand to manager byte `+0x0C`. The manager dispatches it at `08125558`.

| Flag `0x244` | Exit | Consequence |
|---|---|---|
| Clear | Command 36, `leave(7)` | Copies `02002190` to `02002191` and writes 18 to outer state byte `0200F390` |
| Set | Commands 37–40, `leave(12)` | Clears `0x244`, requests `battle_screen(1)` and waits before leaving. The manager queues and activates event 162 and sets `0x0100` in `0200F424`. This branch has no direct state-18 write |

Another route bypasses the scene test. In battle state 121, result 3
from `080C0BE4` reaches `080242B8` via `0809875A`. This writes mode 3 at
`080242C0` and outer state 17.

With the dispatcher enabled and its waits satisfied, `080253C8` advances
17 → 16 → 12 or 18 → 12. Both paths set byte `0200F39E` to 1 and continue
through 13 to 8. State 8 returns 254 to the controller at `08025114`.
On the next update `0802531C` tests the mode at `08025340`.

- A value other than 3 reaches the clear at `080253B2`. The controller
  advances to 255.
- For 3, `080243E4` writes marker `0x5DA3` at `03000ED0` and loops on
  the display wait at `080033FC`. This path bypasses the ordinary mode
  clear. A separate call at `08000518` reaches `080021A4`. Given the
  marker, that routine clears it, resets display and interrupt registers
  and branches through `08145C08` to `08000000`. The model entered the
  marker consumer separately. Scheduling it during the wait and observing
  the restart on hardware remain unverified.

### Evidence and limits

Local validation units below share the prefix `dref2-scene07-`. Their
receipts, scripts and decoded windows are under
`stage/dref2-validation/target/validation/units/`. The models follow selected
EUR Thumb instructions against synthetic memory. They supply external
services, task signals and readiness results where indicated in the receipts.

| Evidence | Scope |
|---|---|
| `modeptr-lpvvrxxe`, `lookup1`–`lookup24` | 1,379 candidate Thumb literal loads below `08150000`, bases `0200F200..0200F428`, up to 80 instructions with call clobbers. Six distinct direct stores and four loads overlap the mode |
| `modeorder-z1xkdy6q`, `modeflow-ylm6xkq5`, `mode170-_8wilyxh`, `modeflags-bvyn3ld5`, `modehead-tha5zdmq` | 226 event keys resolve to 207 programs. Five other nonzero keys point to bank headers and two to padding. Physical order alone cannot prove execution |
| `modeheaders-zzvzkmsq`, `modeinputs-yptlckw1`, `modecriteria-qthqvflx` | 442 headers, 248 location and judge cases, 2,816 actor counts, 1,024 leader filter variations and 80 objective cases with primary and secondary headers |
| `modelate-vst1euke`, `modeaux-kcwaosbu` | 2,140 early, late and objective cases, 512 auxiliary selector-128 cases and 32 selector-10 searches |
| `modeentry-mqlii7tb`, `modeprefix-q_t275ns` | Queue and task lookup, ten argument-3 cases and 1,488 event prefixes. 1,452 reached the mode request. The other 36 stopped at opcode `46` on the extra branch |
| `modesync-3qc96k78` | 512 stack traces and 512 callback sequences across all 256 scene rows with the override clear and set. Mode 2 survived 207, mode 3 survived 305. Six additional cases varied the presentation arguments |
| `modetail2-wvmvmqnt`, `modeexit-bzo5vm7i` | 32 event tails, ten fade cases, both outer routes, readiness waits, mode and marker comparisons and the modeled bulk clear |

The checks cover separate paths. Indirect writes, intervening tasks, actual
actor identity, edited events and scenes, visual effects, battle results,
restart timing, other regions, Windows and devices remain open. No gameplay ran.
