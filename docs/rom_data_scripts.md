# European script resources

The bounded EUR source projection contains 115 six-byte command records at
`3acebc..3ad16e` (690 bytes). Each has a little-endian u16 stream advance and an
unaligned little-endian u32 callback at +2. All 115 callbacks are distinct, non-null
ROM Thumb entries. Their low bit is preserved for the original BX trampoline;
they differ from the even MOV-PC dispatch words in the
[effect/event directory](rom_data_events.md).

Use the [115 relative event commands](#commands-by-name) for editable story
events and the [17 auxiliary commands](#auxiliary-command-reference-eur)
for the separate battle and event-selection scripts. Check the directory
before interpreting an opcode.

## Boundaries and original consumers

The original interpreter at `081265cc` reads a signed 16-bit stream cursor,
adds it to the live stream pointer, reads an unsigned byte opcode and computes
`3acebc + opcode*6`. Four byte loads at `081265e4..081265f2` assemble the callback.
The call goes through `08145c14` (BX r3). The byte loads at `08126600/08126602`
assemble the advance, which is added to the live cursor and stored as a halfword.
A callback result of `0x110` repeats the interpreter loop; other results return.
None of this control flow is replaced by the host model.

Two independent callbacks root a different byte lookup at `3ad16e` through
literals `1263c4/126468`. This bounds the 115 command records without inferring an
extent from the appearance of callback pointers. An initial 116-record candidate
ending at the existing selector root `3ad174` was rejected before the source plan
or model was created: its last record would include the distinct byte lookup.
The lookup and intervening bytes remain outside this command projection; its
complete semantic domain has not been established. E219-d218 separately serves
the bounded physical window and second root, with original outside-window
behavior. [Evidence](rom_data_runtime.md#e228-script-byte-lookup-window).

Relative commands 0 and 1 separately read the same advance field, add their stream
operand and truncate the target to 16 bits before the original call. These readers
are at `08126628..0812664c` and `08126664..08126688`.

The source projection is not a guest opcode bound. The original unsigned byte
opcode arithmetic has no local 115-entry cap; values 115..255 must retain reads
from the existing owner or raw ROM. The signed cursor, u16 wrap, callbacks,
return values, live operands, waits and sequencing remain original. Observed
advance values 1..10 do not create a new allowed-value restriction.

## Typed model and current scope

`rom_data::script_commands` stores a canonical opcode, u16 advance and typed
Thumb callback per record. Strict JSON rejects unknown fields, overflowing
integers, reordered or missing records and malformed callback offsets. It
reconstructs all 690 source bytes without keeping a ROM-byte shadow. Source
authentication requires the exact European ROM, 106 original-instruction halfwords
and six root/successor words, plus exact source reconstruction and SHA-256.
The range is disjoint from all 43 published e49 resource owners; this directory
has no asset dependency because its callbacks refer to executable code.

A warning-free Windows test build and one corrected Wine source oracle pass:
117 callback-load prefixes, 117 advance prefixes (including raw opcodes 115/255),
115 BX transfers, four signed-cursor prefixes, ten relative-target prefixes and
five callback-return loop branches. All 690 owned source bytes are observed at
original load sites. Seven shape, four source-edit, six JSON and two ROM-identity
guards pass. The 2,905 instructions and 67 PCs count coverage only.

The first Wine attempt failed a test expectation: the original ADDS instruction
at `12660a` writes r0, while the test expected the sum in r1. Only those expected
register values were corrected, then the affected Windows test binary and the
same new filter were rerun. The failed evidence is retained. No production code
or typed-model correction was needed, and no old family proof was repeated.

The source/model criterion above is complete. Managed publication/direct guest
consumption are implemented below; native integration, production CLI and
positive ordinary use have separate completed checks below. USA stays at e8-d7. New Linux,
USA and native Windows checks remain pending. No performance or space
measurements are part of this work.

Private, reproducible local evidence is under `target/rom-data-script-commands/`:
the retained disassemblies, `source-contract.json`,
`static-source-verification.json`, `windows-model-fixed-result.json` and
`windows-model-fixed-europe/result.json`. Game data is not included in tracked docs.

## Managed publication and direct command fields

EUR e50-d49 adds `script-command-directory.json` / `engine.script-command-directory`
as file45/resource44, retaining all43previous decoded files and the e49generation.
The directory has no asset dependency; the resource set also requires the
preceding effect/event owner before activation. One authenticated690-byte source
binding serves the original advance and callback loads from typed commands,
without a ROM-byte shadow. Pages3ac/3ad merge the preceding event bytes, following
selector bytes and raw lookup gap at mixed access boundaries.

Original stream selection, signed cursor, unsigned opcode arithmetic, relative
targets, u16 advance wrap, callback BL/BX and return-controlled loops remain guest
instructions. Save and native ABIs do not change. Aggregate advance/callback
bytes and command-use counters remain outside machine serialization. The ordinary
scene assertion requires actual reads of both advances and callbacks.

A warning-free Windows build and two reduced Wine filters pass on the first run.
Managed validation covers13coherent/source-set guards, failure-atomic publication,
create/reuse/repair/move, all43prior decoded files/e49 retention, transactional
missing-file activation and resident ownership through unavailable files, Load,
Undo, backups and Restart. All690typed bytes and115commands agree with source
while the isolated machine's raw source is altered.

Native validation passes26original/interpreter/native complete-state/clock
prefixes, including raw115/255, signed cursors, u16 advance wrap, relative targets,
BL/BX call prefixes and callback-return loops. Compiled API reads account for
14advance/28callback aggregate bytes. Adjacent old event4B/selector4B remain typed
with their raw sources altered; previous2+new2/new2+raw2 accesses, all widths,
ROM mirrors, real BIOS policy, CpuSet/FastSet and DMA pass.314instructions/70PCs/
32native dispatches count coverage only. The prefix endpoint guard is reused;
production emitter and source model remain unchanged. Ordinary scene acceptance is recorded below, independently of the source/model
and targeted checks above. No closed source or older family proof is
repeated for context; Linux/USA/native Windows stay pending.

## Production CLI and positive ordinary scene

A warning-free Windows production build and reduced Wine actual CLI checks pass:
create/reuse without writes of47managed files, an unrelated working directory,
and loading the existing native cache. All45generation files match the accepted
e50dataset. The canonical executable is restored byte-for-byte.

One clean boot frame first establishes activation/cache compatibility with zero
command reads; it is not ordinary script acceptance. A later locator reuses the
genuine retained EUR suspend boot-to-battle input and save through8476frames at
classic240x160. It positively reads42command bytes, comprising14advance and
28callback bytes from7commands. Visual dialogue or an idle snapshot alone did
not establish this consumer; the source-use counters do.

One Wine fullpair from that actual CLI-published e50generation then passes all
8476complete states/clocks/central-wide image buffers/OAM/dispatch and every
mixed/PSG/FIFO/bitwise HLE audio sample, with the same42bytes/7commands. Audio
sample counts are18599928/18599928/2236876/2236876/18578590. The already built test
executable, native cache, input and suspend save are reused. No source/native/
lifecycle/CLI acceptance is repeated and no new fixture/navigation/payload edit
is needed. The other108commands remain targeted-only; this does not establish
a whole callback/interpreter ABI or new32:9scene acceptance. The preceding event/
selector owner reads zero bytes, so its ordinary criterion remains open.

Private results include `windows-build.json`, `windows-cli-summary.json`,
`windows-cli-no-write.json`, `windows-cli-battle-entry8476.json`,
`windows-scene-result.json` and `windows-battle-entry-script-full-state-audio.log`.
Original data, prior generations and316hash-mtime guards remain unchanged.

The same retained EUR route was also validated against the later E170 dataset
under Wine on 2026-11-19. All 8,476 raw/managed frame pairs matched in complete
state, clock, video, OAM, dispatch and all five nonempty audio streams; the
script-command guard recorded 42 bytes from seven commands. The protected ROM,
save, input, dataset, executable and source files remained unchanged. Local
receipts are in `target/validation/units/e170-suspend-fullscene-wine-9b1qo9ie/`.
This check did not alter ROM sources or establish per-read attribution, other
scenes, native Windows behavior or coverage of the remaining commands.

The producer audit confirms1265cc←125b6a in manager125ac8, dynamically assigned
through literals125ed4/125f10. Producer125e8c resolves the relative script archive
atB946EC using an event key returned by08009aa0 (sourceD68C2C). The complete archive
and event-key projections were still pending at that audit; the following
contract, model and runtime sections now cover them. A read-only audit of63distinct retained EUR transitional boot
snapshots had queued root0 and did not establish an active context by itself.

## Relative script archive and event-key source contract

The next bounded EUR source contains the relative archive at`B946EC..BB064C`
(114528bytes) and234four-byte event keys at`D68C2C..D68FD4` (936bytes), totaling
115464bytes in two disjoint ranges. Both ends come from independently rooted
readers: the localized-text fallback at`08009b04` names`BB064C`, and the coordinate
index reader at`08128922` names`D68FD4`. Neither extent is guessed from byte values.
The ranges are disjoint from all44published e50resource owners.

`08009AA0` returns `08D68C2C + 4 × u16(id)`. Each key contains a script bank
byte, script index byte, text-bank selector byte and one preserved raw byte.
The [scene loader](#story-scene-and-active-auxiliary-slot-eur) also uses
the first byte as an auxiliary slot. The script producer at
`08125E98..08125EAE` selects the top-level entry at `4 × (bank − 1)`,
adds its 32-bit relative offset to `08B946EC`, then adds a second 32-bit
relative offset to that bank's base. Key 0 is a null source record.
This does not imply a guest check for ID 0. Raw IDs
234/239/65535 and all original truncation/address behavior remain outside the
projection contract.

All234key domains independently agree with62top-level banks and all233nested
slot domains. The self-delimiting first relative offsets agree with the same
index lengths:248top-level bytes and932nested-index bytes. There are213distinct
target addresses and20repeated links. Five links name four other bank headers;
two additional links (bank46:slot1 and bank49:slot1) name only FFalignment fill.
Those target views remain explicit. They are not rejected, flattened into copied
programs or declared unreachable.

The remaining physical storage partitions into207nonempty command segments,
35048stored commands using110opcodes,78212raw parameter bytes and45alignment-fill
spans totaling88bytes. Instruction lengths come from the authenticated
[command directory](#boundaries-and-original-consumers). The one-to-three-byte
FFfills end at independently established bank/end alignment boundaries. This is
a storage partition, not a linear execution graph, complete argument semantics
or proof that a guest can never read alignment bytes.

There are493canonical command5a references to49of the existing51effect selectors:
its u8 parameter q references selector`q-1`. These links and every command's
opcode/length establish actual dependencies on`engine.effect-event-directories`
and`engine.script-command-directory`. Other script arguments remain uninterpreted
byte parameters; relative branches and live cursors keep their original semantics.
No new guest q/opcode/ID cap is inferred from this decoded source projection.

The original key byte2consumer at`08009b28` selects a bank in one of five localized
text archives (`BB064C`, `C076F0`, `C5FBF0`, `CB7C48`, `D10644`). These archives are
not yet migrated. Text bank61also has a live variant path at`08009b3a..08009b64`;
it is not flattened into a fixed text choice. Byte3is preserved without assigning
unproved semantics.

Independent static verification reconstructs and hashes every115464source byte
exactly once, verifies234key records and233non-null two-level address formulas, all493selector
links,128original-instruction halfwords and five root words. The first private
builder incorrectly required every nonheader target to contain commands; its
assertion exposed the two FFfill targets and was corrected before writing the
source plan. No model/code/build/guest test was produced from that assumption.
The earlier candidate end`BB0000` was also excluded: the last script head is at
`BB048B`, before the independently rooted end`BB064C`.

This closes the bounded static inventory. The model and runtime results below
complete later criteria; this static check itself left EUR e50-d49/USAe8-d7 unchanged. No new Linux/USA test
or performance/space measurement is added. Private evidence is in
`target/rom-data-script-archive/source-contract.json`,
`static-source-verification.json` and the retained reader disassemblies.

## Typed relative archive model and reduced Wine source oracle

`rom_data::script_archive` now models the entire115464-byte source contract:
234event keys,62banks/233slots,207physical programs/35048stored instructions and
45alignment records. Slots refer to typed Program, Header or Fill targets;
relative source words are reconstructed from those references. Shared payloads
are stored once, and the model has no ROM-byte shadow. Source ownership remains
a physical partition, while header/fill target views remain explicit aliases.

Structural validation checks canonical indices, reference targets, instruction
continuity, nonoverlapping complete physical coverage and strict JSON. Dependency
validation reads actual command lengths and selector domains from the existing
command/effect assets. Raw arguments, the text-bank selector and keybyte3remain
preserved; q0/255and raw key IDs do not gain new guest bounds. Base authentication
rejects edited source data independently of those structural checks.

A warning-free Windows build and one combined Wine oracle pass on the first run:
238key-address prefixes,234two-level targets (including the raw0unaligned case),
234text-bank byte loads,35054opcode prefixes (all35048stored instructions plus
four header and two fill heads),2397relative-target prefixes and493selector
parameter prefixes. All115464bytes reconstruct exactly. Original load sites
observe42333distinct owned bytes;72811raw parameter bytes,234keybyte3bytes and
86fill bytes remain preserved/hashchecked but unread in these prefixes. That is
not a claim that the guest can never read them.

Sixteen shape, six source-edit, three dependency,13JSON and two identity guards
pass. The224382instructions/62PCs count coverage only. This does not establish a
replacement interpreter/callback ABI, native full-state/clock integration or
ordinary reachability. Source-only model work left e50-d49/USAe8-d7 unchanged;
publication and runtime integration are covered separately below.
Five linked localized text archives remain unmigrated. New Linux/USA/native
Windows checks and performance/space measurements are not added.

Private model evidence under`target/rom-data-script-archive/` includes
`windows-model-tests.json`, `windows-model-result.json`, `windows-model.log`,
`windows-model-europe/script-archive.json` and `windows-model-europe/result.json`.
The earlier global memory failure from concurrent Docker coverage work is
resolved by that work's own record; those files and external commits are preserved.


## Managed relative archive and typed guest reads

EUR `v1/e51-d50` adds `script-archive.json` / `engine.script-archive` as file46 /
resource45. All44 earlier decoded files and the e50 generation remain; USA stays
e8-d7. The manifest declares actual command-directory and effect-directory
dependencies. Activation validates command lengths and selector links against
those loaded assets, as well as source authentication and source-set coherence.

Two source bindings cover115464bytes. Guest reads reconstruct top and nested
index words, opcodes, raw parameters, four-byte keys and explicit fill values
from typed records. Mixed reads merge previous owners and raw ROM per byte,
including the earlier palette-effect owner on pageB94. There is no ROM shadow
or host script sequencer. Original IDs, key0 unaligned rotation, header/fill
views, live RAM, branches and callbacks retain their behavior. Counters and
bank/program/key/fill coverage masks remain outside save states.

Two reduced Wine filters pass on their first run after a warning-free Windows
build. The managed check passes13guards, atomic create/reuse/repair/move,
retention of all44 earlier decoded files/e50, failed activation isolation and
resident reads through unavailable files/Load/Undo/backups/Restart. With raw
source bytes altered, all115464typed bytes agree:1180index,35048opcode,
78212parameter,936key and88fill, covering62banks/207programs/234keys/45fills.

The native check passes28original/interpreter/native complete-state/clock
prefixes. Compiled APIs read37index/4opcode/7parameter/12key/1fill aggregate
bytes. Cases include raw IDs0/234/239/65535, low16 truncation, raw0 unaligned
rotation, header/fill targets, q0/255, relative targets and the return loop.
Previous palette-effect callback reads4bytes correctly on the same page; mixed
raw2+new2 and new2+raw2 reads, widths, mirrors, real BIOS, CpuSet/FastSet and DMA
agree. The169instructions/66PCs/28native dispatches count coverage only. These
prefixes do not prove the entire interpreter or callback ABI. Production emitter,
source model and save/native ABIs are unchanged.

## Archive production CLI and ordinary acceptance

The warning-free Windows production CLI creates and reuses48managed files from
an unrelated working directory, without rewriting them, and loads the retained
native cache. All46generation files match the accepted e51dataset. The canonical
production executable is restored byte-for-byte. Candidate SHA-256 is
`2a2ea73929aa9e8c097a2379ce1b025fa05396f44dd5fe9e49a425815b6b4d80`;
dataset SHA-256 is
`2a1f9aa937b20aadc24801adf4326dffc71bb7cba8329865c15440be6b4994dd`.

The genuine EUR suspend-boot-to-battle locator uses retained save/input files
for8476frames in classic240x160 mode. It reads27aggregate archive bytes:
8index/7opcode/10parameter/2key, one bank/program/key record, no fill. These are
new archive counters, independent of the preceding command-directory proof.
One Wine fullpair from the actual CLI-published e51generation passes every
one of8476full states/clocks, central and wide images, OAM, dispatch and mixed/
PSG/FIFO/bitwise-HLE samples. Observed sample counts are
[18599928,18599928,2236876,2236876,18578590]. Archive usage matches the locator.
All366hash-mtime guards pass; source-model, targeted and preceding e50proofs
were not repeated. `windows-scene-result.json` and
`windows-battle-entry-archive-full-state-audio.log` retain terminal evidence.

Other61banks/206programs/233keys/all45fills currently retain targeted coverage;
five localized text archives are subsequently migrated in
[e52](rom_data_text.md#managed-script-text-and-direct-typed-reads), and the
[ordinary event-or-selector criterion](rom_data_events.md#positive-ordinary-book-transition)
is subsequently closed by a new EUR book scene. No whole ABI or new32:9 scene claim. New Linux/USA/native
Windows checks remain pending; no performance or space measurements, new
fixtures, navigation or save/RAM/payload edits. Evidence is under
`target/rom-data-script-archive/`: `windows-managed-results.json`,
`windows-managed-europe/{managed-result,native-result}.json`, `windows-build.json`,
`windows-cli-{processes,no-write,summary}.json` and the corresponding logs.

## European script coordinate paths source contract

The EUR coordinate source at`D68FD4..D69BC4` contains3056bytes. Original reader
`08128914` names the first root at literal`128994`; the independent two-level
archive reader`0800a1f8` names the successor at literal`a234`. The first payload
offset`348` fences an840-byte/210-slot relative directory. All210strictly ordered
targets, u16count prefixes and four-byte record alignment partition the physical
storage through that independent successor. This is a bounded source projection,
not a global live index maximum inferred from a shape or caller subset.

The physical lists contain856unsigned XY pairs:420count bytes and1712coordinate
bytes, followed by42explicit two-byte FFalignment spans/84bytes. Lists have3–18
stored points and coordinates0–13 in this source; these observations do not add
guest count/coordinate caps. The original reader truncates its index to16bits,
loads a u32relative target and copies each pair into a four-byte live record.
The third byte comes from the original map-height reader`0801dd88`, using the
live EWRAM map pointer/width at`02007f10`; the fourth is zero. Height is not ROM
coordinate data and must not be precomputed into this asset.

Destination selection uses original`08125768`: u8destination maps to queued
root +`58 +132*destination`. The count is stored as u32at buffer+`80`; the
public return is its low byte. Original raw indices/destinations/counts remain
guest-controlled; the32-record buffer layout is not a newly proved count guard.

There are68canonical producer links to56paths in the existing primary script
archive. Command`44` has66links: it reads only byte2as the path ID, leaves byte3
raw/ignored and routes through`0812b6d0`→callback`0812acb4`→the coordinate reader
with destination15. Command`45` has2links, both ID1: it reads a full u16from
bytes1–2and a destination byte3. Inferring a u16index for command44from its
five-byte storage length was rejected before the contract; all66ignored bytes
happen to be zero, which does not establish a wider argument. Actual dependency
validation uses`engine.script-archive` and`engine.script-command-directory`.

Independent static verification reconstructs/hashes every3056byte exactly once,
checks68references from original bytes,194halfword/five-word reader/producer/
successor fingerprints and disjointness from all46current e52resource owners.
The previous script-key source ends exactly at this root; later runtime merging
must preserve its owner on the sharedD68page. No guest execution, model/runtime
acceptance, ordinary reachability or global210-path consumer coverage is inferred
from this source inventory. Linux/USA/native Windows checks remain pending;
no performance/space measurements. Private source evidence is under
`target/rom-data-script-coordinates/`.

## Typed coordinate path source model

`rom_data::script_coordinates` now represents the relative directory, count-derived
XYlists, exact alignment and68typed script links. Strict JSON objects reject
unknown fields. Structural validation preserves the complete u8coordinate range;
base-source authentication rejects coherent edits. Dependency validation checks
the actual archive links and command44/45lengths/callbacks, retaining the ignored
command44byte3semantics. All3056source bytes reconstruct and hash exactly.

A warning-free Windows test build and one new Wine source filter pass on their
first execution:24shape/JSON/provenance/dependency guards, every independently
recorded source field and194halfword/five-word fingerprints. Original execution
copies all210paths, plus two calls after changing live map-height cells:212calls
match the entire EWRAM output, count, return and callee-saved registers. The2972
index/count/XYsource bytes are observed at original loadsites;84alignment bytes
are preserved and hash-checked but unread by these cases.

Thirteen additional original index/destination prefixes cover low16/low8wrap and
raw210/255/65535, and13producer prefixes cover byte44versus u16byte45, ignored
arguments, nibbles and the secondary task's fixed destination15. The40116
instructions/134PCs measure coverage only. The controlled scratch map/arguments
are source-oracle setup, without gameplay snapshots or navigation. This does not
establish native/full-state-clock/whole movement-task/allocator or ordinary ABI.

The model-only stage left e52-d51publication/runtime unchanged. The managed,
direct-consumption and ordinary results follow below. New
Linux/USA/native Windows checks remain pending, with no performance/space
measurements. Evidence includes `windows-model-build.json`,
`windows-model-result.json`, `windows-model-europe/{result,script-coordinates}.json`
and `windows-model.log` under the source evidence directory above.


The five linked localized text archives now have a [bounded source contract](rom_data_text.md#script-selected-localized-text-source-contract):
1803744bytes/five ranges,63top entries and26live variants per language,
385physical banks/41010programs,147glyphs already owned by the complete font
asset. The source preserves division/remainder selection, aliases, all program
headers/commands/encoded tails and exact alignment bytes. Static roundtrip,
dependency and earlier-owner checks pass without guest tests. Their [strict
model and new Wine source oracle](rom_data_text.md#typed-script-selected-text-model-and-reduced-wine-source-oracle)
now pass whole-source reconstruction, guards and new selector/index/header/
expansion cases. Their [managed/runtime and CLI integration](rom_data_text.md#managed-script-text-and-direct-typed-reads)
now passes e52-d51publication, typed source reads and targeted compiled checks.
One positive school3000Wine pair now passes every full state/clock/image/audio
with new text source use; other records retain targeted coverage. e51archive
acceptance above stays closed.

## Managed coordinate path publication and typed reads

EUR e53-d52 adds `script-coordinate-paths.json` /
`engine.script-coordinate-paths` as file48/resource47, retaining every46prior
decoded file and e52generation. USA stays e8-d7. Actual archive/command
dependencies validate producer links before activation. One3056-byte binding on
D68/D69serves typed relative indices, counts, XYpairs and explicit alignment.
The original guest reader still selects its raw index/destination, copies the
path and obtains height from live RAM. Guest instructions, clocks, save/native
ABI and movement/allocator control remain unchanged.

One immutable authenticated owner serves interpreter/compiled reads. The D68page
merges earlier text, script keys and the new coordinate directory per byte;
D69BC4and later bytes remain raw. Counters outside guest state distinguish
index/count/coordinate/alignment bytes and used path/alignment records. Data is
owned as typed fields, without a ROM byte shadow or host movement routine.

The affected Windows core test build passes. An initial frontend compilation
finds a new test counter array5versus4; only that test is corrected and the
successful core build reused. The corrected frontend is warning-free. One Wine
managed filter passes first execution:48files/47resources/all46previous decoded
files/e52retention, injected publication failure, create/reuse/repair/move,
14coherent/missing-file guards and both actual dependencies. Failed attachment
retains the previous owner/state; unavailable files, Load/Undo, cartridge backup
restore and restart retain it. All3056typed bytes/four classes/210paths/856points/
42alignment records pass with their raw source span altered.

The first native filter stops in its new observer's remaining hardcoded five-
element loop. It is corrected to zip the four typed counters; failure logs,
test source, executable and ELF are retained. Only the frontend observer rebuild
and native filter repeat; successful managed/core/source checks stay closed.
The corrected Wine native filter passes24original/interpreter/compiled complete-
state-clock cases, including four full coordinate copies and changed live map
heights. Compiled API reads[28index,85count,76XY,2alignment]aggregate bytes.
Raw indices/destinations, earlier text/key owners, upper raw boundary, widths,
mirrors, real-BIOS reads, CpuSet/FastSet and DMA pass.1443instructions/87PCs/
143dispatches count coverage only; whole allocator/movement-task ABI and ordinary
reachability are separate. Evidence is under `target/rom-data-script-coordinates/`.

## Coordinate path production CLI and ordinary scene

A warning-free Windows production build freezes a private e53CLI and restores the
canonical executable's exact hash/mtime. The established Cargo invalidation
touches only main.rsmtime, leaving its content unchanged. Actual Wine CLI
preparation from an unrelated working directory creates/reuses50managed files
without writes, loads the old native cache and matches all48generation files to
the accepted dataset
`0d3cf2cb3f8caa30f658ec2390f481da22f3c635830fc83aa5a77df8918a9841`.

The retained genuine EUR frame21420snowball snapshot and its normal6000-frame
input supply a positive new-family locator:25bus reads/28aggregate source bytes
=4index +14count +10XY, one path, zero alignment. The old e49negative counter
result is not reused as coordinate evidence; this check uses the actual newly
published coordinate owner. No new fixture or gameplay navigation is needed.

One matching Wine6000-frame pair passes every full state/clock, central/wide
image, OAM, dispatch and mixed/PSG/FIFO/bitwise-HLE sample. Audio counts are
[13167000,13167000,1584000,1584000,13166910]; coordinate use matches the locator.
All581hash-mtime guards pass. Other209paths/all42alignment spans retain targeted
coverage. No whole movement/allocator ABI or new32:9scene is claimed; new
Linux/USA/native Windows checks remain pending, without performance/space
measurements. Terminal evidence includes `windows-managed-europe/{managed-result,
native-result}.json`, `windows-native-retry-result.json`, `windows-cli-summary.json`,
`windows-scene-result.json` and `windows-snow-coordinate-full-state-audio.log`.


## European auxiliary script archive source contract

The independent EUR reader `0800a1f8` names root `D69BC4` at literal `a234`.
It loads an unsigned byte action and slot from its context, reads a relative
`u16` bank offset at `root + 2*action`, then a relative `u16` program offset at
`bank + 2*slot`. It stores the resulting program pointer at context+4, zeros
the cursor at context+2 and calls `0800a240`. This is a separate archive from
the primary `B946EC` archive; its index width and dispatch table differ.

The eight banks have 442 slots, with 63 in each bank except bank 2,
which has one. The first bank starts at offset 16. The minimum target offset
in each bank bounds its slot table. The first slot need not point to the
first program. Of the 442 slots, **30 refer to 15 distinct interior
instructions**. The other 412 refer to 111 distinct program starts.

The archive has 133 physical zero-terminated programs. A linear walk from
each indexed entry misses 69 instructions. The complete physical parse
includes 913 opcode bytes, 2,275 parameter bytes, 900 index bytes and ten
`FF` alignment bytes in five gaps. These account for all 4,098 bytes in
`D69BC4..D6ABC6`. The storage boundaries impose no new limits on guest indices.

`D6ABC6` is the end after the last linked zero terminator. The following two
FF bytes remain outside this projection. The independently consumed graphics
base `D6B4C8` (literal `12fad4`, load `12fa5a`) is only an upper ceiling:
including everything up to that base would incorrectly claim2306 further
bytes. No independently rooted successor at `D6ABC8` has been established.

Interpreter `0800A240` uses a separate directory at `370F94`, named by literal
`A288`. Each of its 17 six-byte rows contains a `u16` advance and a distinct
Thumb callback pointer. The 102 bytes end at `370FFA`, exclusive. The next
independently consumed table is `370FFC` (literal `131B0`, load `13142`).
The two intervening zero bytes remain unowned. The auxiliary archive depends
on its own command directory.

All 489 relative targets land on instruction boundaries in the same bank.
Following both outcomes of conditional branches from indexed entries covers
908 of 913 instructions. The five outside this graph are one `01`, one
`05` and three `08` instructions. All remain preserved. The graph describes
possible edges. The game still evaluates the conditions in live memory.

Wrapper `0800A1A4` uses the low bytes of the action and selection flag. A
nonzero flag selects the [active slot](#story-scene-and-active-auxiliary-slot-eur)
at `02002191`. Zero chooses slot 0. The
outer routine `0800A158` compares the full action against 2 before calling
that wrapper and can select action 7. The caller at `0800A6D8` explicitly
supplies action 2 and slot 0. These producers do not establish global live
maxima for any index. Raw aliases and out-of-projection reads must retain
the original guest arithmetic and ROM fallback.

Static verification independently reassembles all4200 bytes exactly once from
typed indices, commands, callbacks, physical instructions and exact gaps. It
checks723 original halfwords/four literal words, independently recomputes all489
relative target formulas, and proves disjointness from all47 published e53
owners. The directory's two zero bytes and archive's final two FF bytes are
explicitly excluded. Evidence is in `target/rom-data-auxiliary-scripts/`:
`source-contract.json`, `static-source-verification.json`, and original consumer
windows. No build or guest execution was needed for this inventory. The source-only inventory did not include a model or guest execution. The
models and reduced Wine source oracle are now verified below; publication,
direct runtime, actual CLI and a positive ordinary scene remain pending. EUR stays e53-d52 and USA
stays e8-d7; new Linux/USA/native Windows checks remain pending. No new gameplay
fixture/navigation or performance/space measurement was performed.


## Typed auxiliary archive and reduced Wine source oracle

`gba-core::rom_data::auxiliary_scripts` now provides strict lossless models for
the separate17-row directory and4098-byte archive projection. Typed bank/slot
references identify a program and an instruction ordinal, preserving all30
interior entries without duplicate payloads. All133 physical programs/913
instructions, raw parameters and five internal alignment spans are retained.
Source views reconstruct both levels of `u16` relative indices, advance fields,
Thumb pointers, opcodes and parameters. No full ROM byte shadow is stored.

Shape checks validate ordering, exact physical coverage, same-bank instruction
entries, program terminators and gaps. Dependency checks require the actual
auxiliary callbacks/advances and instruction-boundary relative targets. All
nested JSON objects reject unknown fields. Coherent parameter/entry/callback
edits remain distinguishable from authenticated source; malformed relative
operands return an error. Public raw-address helpers retain low-byte arithmetic
without imposing stored action/slot/opcode counts on guest execution.

The first Windows build is warning-free. Its new Wine filter passes all source
and canonical assertions, then fails an expectation for raw action8/slot0: that
lookup creates an odd bank address. The original LDRH loads an aligned halfword
and rotates it; the initial test used an unaligned byte slice. Only the new test
observer/expectation is corrected, with all failure sources/executable/logs
retained. The frontend-only rebuild/filter retry passes. Reading the unchanged
CPU implementation then establishes that this rotation acts on the promoted
32-bit value. A further test-only correction and raw8/slot1case verify the high
bits: aligned word000C atD69E98 produces guest target14D69E97. The final frontend
build is warning-free and the same affected Wine filter passes. The model/core
are unchanged across these retries; no old source/runtime test is repeated.

The final single-filter scope passes40 shape/provenance/dependency/JSON/identity
guards and independent fields/hashes/723halfword/four-word fingerprints. Original
execution checks442 context lookups,913 opcode/zero-stop/dispatch prefixes, one
RAM opcode3prefix for the unused canonical command row,80 advance prefixes,
489 relative-update suffixes,10 wrap cases,15 raw-index/signed-cursor/opcode
prefixes and11 wrapper/full-action-before-low-byte probes. Complete EWRAM checks
cover the intended context writes; predicate helpers and whole interpreter/
callback/native/full-state-clock/ordinary ABI are outside this test's scope.

Exactly2887 distinct canonical source bytes are read at the original loadsites:
900indices +913opcodes +978relative operands +96directory bytes. The remaining
1313bytes are preserved/reconstructed/hash-checked:1297other parameter bytes,
10alignment bytes and the6-byte opcode0directory row (zero returns before its
lookup). The31839instructions/177PCs count coverage only. Controlled scratch
arguments are used without loading or editing a gameplay fixture/save/input.

Final evidence is `target/rom-data-auxiliary-scripts/windows-model-final-build.json`,
`windows-model-final-result.json` and `windows-model-final-europe/result.json`;
accepted typed JSON files are in the latter directory. Earlier failure and
narrower passed retry evidence is retained separately. Only two module
registrations changed in existing implementation files at this model stage;
its dataset stayed EUR e53-d52/USAe8-d7. Managed publication/direct consumption
are now verified below. Actual production CLI/positive ordinary scene and new
Linux/USA/native Windows tests remain pending, without performance/space
measurements or new gameplay navigation.


## Managed auxiliary script fields

EUR e54-d53 publishes `auxiliary-script-command-directory.json` /
`engine.auxiliary-script-command-directory` and `auxiliary-script-archive.json` /
`engine.auxiliary-script-archive`:50 generation files/49 resources, preserving all
47 prior decoded files and e53 generations. USA remains e8-d7. The directory has
no asset dependency; the archive requires its actual auxiliary directory. Both
file hashes, bindings, source identities, typed shapes and callback/advance
relationship authenticate before a single shared immutable owner activates.

The owner reconstructs34advance/68callback directory bytes and900index/913opcode/
2275parameter/10alignment archive bytes from typed fields. Source indices retain
interior instruction entries. There is no ROM shadow, host interpreter, new
guest action/slot/opcode guard, second activation or save/native ABI change.
Original low-byte arguments, signed cursor, promoted32-bit unaligned LDRH
rotation, callback predicates and control flow remain guest execution. Shared
page370 retains earlier audio owners; D69 now merges coordinate and auxiliary
fields. From e54 onward the auxiliary projection atD69BC4 is typed, while
D6ABC6and later bytes and directory370FFAand later bytes retain raw fallback.

One warning-free Windows build compiles the affected core/frontend tests; core
tests are not executed. The two new exact Wine filters both pass on their first
execution. Managed checks cover26 coherent/missing-file guards, actual directory
and complete-source-set checks, injected publication failure, create/reuse/
repair/folder move, e53retention and failed-attach isolation. Unavailable files,
Load/Undo, cartridge backup recovery and Restart retain the same owner. All4200
source bytes and all17commands/8banks/133physical programs/five alignment spans
are served correctly after raw source bytes are altered.

The native filter compares44 original/interpreter/compiled prefixes using
complete serialized state and guest clock. Compiled API source-byte counts are
[6advance,65callback,18index,19opcode,15parameter,2alignment]. Cases include
interior entries, signed cursor and advance wrap, raw opcodes/indices, action2
versus102 and the raw8:1high-bit LDRH target. Mixed prior/current/raw owners,
widths, ROM mirrors, real-BIOS mode, CpuSet/FastSet and DMA pass. The624original
instructions/92PCs/52native dispatches count coverage only. This does not prove
whole predicate/interpreter/callback ABI or ordinary reachability.

The accepted dataset ID is
`c3eb7042e1b5d98d2b553db5019eb3fd7d40e01ccde5362fdd7b263a6aa85f10`.
File hashes are `b8ba30cd6f52a97da7cde1b464b8184c2cb54157843c348cd09ceffab8080544`
for the directory and
`bd410f3fde23fb68bec936da0ac5bed89dde2897a640c2e008d6b920351907b3` for the archive.
All587hash-mtime guards pass. Evidence under
`target/rom-data-auxiliary-scripts/` includes `windows-managed-build.json`,
`windows-managed-results.json` and `windows-managed-europe/{managed,native}-result.json`.
The targeted checks do not themselves prove production CLI or ordinary behavior;
those separate criteria are now verified below. New Linux/USA/native Windows/
32:9 checks remain pending. No performance/space
measurement or new gameplay fixture/navigation was performed.


## Auxiliary script production CLI and positive ordinary scene

A single warning-free Windows production build freezes the private e54CLI
`c0cc57a578e015b50f5df0a075dd3f71ef81e8891c872c2cf5941d84ad47afdf` and restores
the canonical executable's exact hash/mtime. Established Cargo invalidation
touches only main.rsmtime; its content remains unchanged. Actual Wine CLI
prepare/reuse from an unrelated working directory creates/reuses52managed
files without rewriting them, loads the old EUR native cache, and matches all
50generation files to the accepted e54dataset
`c3eb7042e1b5d98d2b553db5019eb3fd7d40e01ccde5362fdd7b263a6aa85f10`.

New static caller cues locate the action2/slot0 wrapper at615B4/63914 and the
boolean wrapper atD52FA/D5558. The retained genuine frame21420snowball snapshot
and its normal6000-frame input supply one positive new-family locator. The
auxiliary directory has96bus reads/96aggregate source bytes =32advance +64callback across
six commands. The archive has74bus reads/82aggregate source bytes =16index +20opcode
+46parameter across two banks/two physical programs; alignment is0. Old
source-family scene results are not recounted as auxiliary evidence. No new
gameplay navigation, fixture, save override or checkpoint/input edit is needed.

One corresponding Wine6000-frame pair from that actual CLI generation passes
every complete state/guest clock, central/wide image, OAM, dispatch and mixed/
PSG/FIFO/bitwise-HLE sample, absolute frame21420..27420/classic widescreen0.
Audio counts are[13167000,13167000,1584000,1584000,13166910]; new resource use
matches the CLI locator exactly. All640hash-mtime guards pass. The same frozen
e54test executable/native cache/state/input are reused; no production build,
prepare, locator or old source/targeted/scene acceptance is repeated for context.

Other11directory commands, six banks,131physical programs and all five alignment
spans retain targeted coverage. Whole predicate/interpreter/callback ABI and
new32:9/native Windows/Linux/USA coverage are not inferred from this scene.
No performance/space measurement is made. Terminal evidence under
`target/rom-data-auxiliary-scripts/` includes `windows-build.json`,
`windows-cli-{processes,no-write,summary}.json`, `windows-scene-result.json` and
`windows-snow-auxiliary-full-state-audio.log`. CLI and positive ordinary children
are closed; remaining map/terrain, other assets/GUI/archive/mod work stays open.

## Auxiliary command reference (EUR)

The [auxiliary archive](#european-auxiliary-script-archive-source-contract)
uses hexadecimal opcodes `00` through `10`. The table gives the physical
instruction count, including terminators and instructions outside the
indexed graph. Operand names describe the reads in order. Each operand
occupies one byte unless marked `16`. These descriptions add no editor keys.

**Jump rule.** A jump adds the little-endian 16-bit displacement to the
cursor at context `+2`. The dispatcher then adds the instruction length.
Thus the target is relative to the end of the instruction. Arithmetic
wraps at 16 bits and the next fetch treats the cursor as signed. The table
abbreviates the final two-byte displacement as `jump`.

| Op | Handler | Bytes | Uses | Operands | Effect or condition for taking the jump |
|---|---|---:|---:|---|---|
| `00` | `0800A294` | 1 | 133 | — | End the program. The interpreter returns 1 without calling the stored handler or advancing |
| `01` | `0800A298` | 3 | 161 | `jump` | Always jump |
| `02` | `0800A2A8` | 4 | 146 | `flag16`, `value` | Clear the flag for zero, set it for any other value |
| `03` | `0800A2BC` | 4 | 0 | `index16`, `value` | Write one byte at `02002030 + index`. No physical use in this archive |
| `04` | `0800A2D0` | 5 | 187 | `flag16`, `jump` | The flag is set |
| `05` | `0800A2FC` | 3 | 145 | `event16` | Append an event using the old queue count |
| `06` | `0800A330` | 4 | 28 | `selector`, `jump` | The selected unit passes the [unit checks](#auxiliary-unit-and-turn-checks) |
| `07` | `0800A3DC` | 5 | 14 | `selector`, `turns`, `jump` | The selected unit belongs to the current actor and has taken exactly this many turns |
| `08` | `0800A41C` | 5 | 15 | `index16`, `jump` | The [active index](rom_data_maps.md#active-index-producer-and-event-record-links) at `0200219E` is nonzero and equals the operand |
| `09` | `0800A458` | 5 | 32 | `selector`, `threshold`, `jump` | The unit meets the [HP threshold](#auxiliary-unit-and-turn-checks) |
| `0A` | `0800A4D0` | 4 | 7 | `unit_id`, `jump` | ID lookup succeeds and both guest and enemy bits (`0xA000`) are clear |
| `0B` | `0800A50C` | 4 | 4 | `turns`, `jump` | The sum of turn counts for the included actors equals the operand |
| `0C` | `0800A57C` | 4 | 20 | `slot`, `jump` | The [world slot](#world-location-command-1e-eur) matches. Operand 0 accepts any slot from 1 through 6 |
| `0D` | `0800A5D8` | 4 | 14 | `slot`, `jump` | Calls the same handler as `0C` |
| `0E` | `0800A5E4` | 3 | 4 | `jump` | A valid [saved battle slot](#saved-battle-slots-and-commands-34-and-35) is empty, lacks the leader bit or has either exclusion bit |
| `0F` | `0800A650` | 3 | 1 | `jump` | ID 13 is present and halfword `02003C9C` equals 320. See [event 79](#auxiliary-bank-4-and-event-79) |
| `10` | `0800A68C` | 3 | 2 | `jump` | The [objective count](rom_data_gameplay.md#battle-objective-checks-eur) from `0809DE94` is zero |

Opcode `05` increments the byte at `0200219C` and writes the event number
to `02002194 + 2 × old_count`. No local capacity check precedes the write.
With a synthetic old count of 4 the halfword destination overlaps the
count byte itself. This example does not establish that the game reaches
that count.

### Auxiliary unit and turn checks

Opcodes `06`, `07` and `09` resolve a [live selector](#unit-actor-population-flag-command-37-eur)
through `0812909C`. A failed lookup skips the jump. Opcodes `0A` and
`0F` call the ID lookup `080CBD24` directly. All masks below use the live
unit's halfword at `+0x28` unless a byte is specified.

- **`06`** skips the jump for either bit in `0x0120`. Selector 128 then
  uses the [enemy leader test](rom_data_gameplay.md#two-leader-checks-eur).
  Other selectors require positive HP, `+0xE8 & 0x40` clear and
  `+0xE9 & 0x19` clear. See the [status flags](rom_data_gameplay.md#status-flags-and-their-accessors-eur).
- **`07`** compares the unit pointer with the first word of the actor
  returned by `0809A4A4`. Its operand tests unit byte `+0x101`, previously
  [observed to count turns taken](rom_data_gameplay.md#which-jobs-inflict-each-status).
  All 14 physical uses test for 1. This path assumes a valid actor pointer.
- **`09`** also requires a nonzero unit ID and both bits in `0x0120` clear.
  For thresholds 0–9 it jumps if current HP is at least the operand.
  For 10–255 it requires at least `floor(max_HP × threshold / 100)`.
  The original archive uses 1 thirty times and 50 twice. With 79 maximum
  HP and threshold 50, 39 HP passes and 38 fails.
- **`0B`** gets the actors from object list `+0x10` via `0809D3F4`.
  It sums `+0x101` for units with bit `0x1000` clear. The comparison
  uses the full sum, so 255 plus 1 does not match operand 0.

### Saved battle slots and commands 34 and 35

Auxiliary `0E` reads byte `02002178`. Values outside 1–12 skip the jump.
For a valid slot it reads `02002FC4 + (slot − 1) × 0x108` and jumps if
unit ID `+0x04` is zero, leader bit `0x4000` is clear or either bit in
`0x0120` is set. This test does not inspect HP.

The [relative commands](#commands-by-name) below share that slot with
the auxiliary handler. [Scene setup](#scene-setup-command-48-eur) can
clear all three saved bytes.

- **`34` (`choose_unit`)** at `0812611C` takes the registry path for
  `who` through **253 inclusive**. If the resolved pointer matches one of
  twelve battle records, `place` 0, 1 or 2 saves its one-based slot to
  `02002178`, `02002179` or `0200217A` respectively. Place 0 also copies
  the value to halfword `02003CA6`.
- **254 and 255** instead choose a roster record for bit `0x0400`,
  used by [selector 255](#unit-actor-population-flag-command-37-eur).
  If the ID-2 lookup has a matching actor, the first roster record gets
  the bit. Otherwise the search takes the first actor with mask `0xB000`
  clear. For 254 it also skips IDs 94, 10, 9, 4 and 12. The chosen pointer
  must match a roster record for that write. This path leaves the three
  slot bytes unchanged.
- **`35` (`keep_unit`)** at `08126D44` uses the saved byte for places
  0–2, subtracts 1 modulo 256 and stores the corresponding battle-record
  pointer in the requested registry entry. A saved zero produces index
  **255**. Other place operands leave the index at its initial zero.
  The handler assumes a valid registry entry. In the 14 physical uses,
  the place and registry number pairs are (0, 128), (1, 129) and (2, 130).

### Story scene and active auxiliary slot (EUR)

The story scene at `02002190` and the active auxiliary slot at
`02002191` can differ. The action selects the auxiliary bank. For
example, action 4 with active slot 26 selects **bank 4, slot 26**.

| Producer | Story scene | Active slot |
|---|---|---|
| Initialization at `08009A50` | 1 | 1 |
| Relative `1D` (`set_scene`) at `08126A08` | Operand byte | Same operand |
| Scene loader `08009D04`, nonzero event | Unchanged | Event key byte 0, subject to the queue overrides below |
| Relative `1C` (`queue_event`) at `081269D0` | Unchanged | Unchanged |
| Exit manager processing `leave(7)` at `08125610` | Unchanged | Restored from the story scene |

The loader takes the event from scene byte `+1`. For value 74 it
reads the halfword at `02002194 + 2 × count`, where `count` is the
byte at `0200219C`. A resolved zero skips the key read and leaves
the slot unchanged. For nonzero events the load at `08009D62`
uses the **script bank**. Events 115–116, 117–118 and 121–122
distinguish the two selectors. Their script banks are 40, 41 and 43
respectively, while all six use text bank 61.

`08009BE8` replaces the queue for a nonzero event. Events 162–165,
170 and 171 select slot 60. Event 166 also selects 60 unless flag
`0x265` is clear and both `0x371` and `0x33A` are set. In that case
the routine queues 150, selects 55 and sets `0x265` and `0x48C`.
In contrast, `queue_event` appends a little-endian event number
using the old count, with the same unchecked address calculation
as auxiliary `05`. On exit, manager state 4 clears the activation
flag, removes the first entry at `08125A48`, activates the next
entry if present, then handles the exit code at `08125558`.

### How slot 26 is selected (EUR)

Events 77–81 share script bank 26 and use indices 0–4. Two paths
can supply the active slot for the [event 79 check](#auxiliary-bank-4-and-event-79).

- **Story script.** Event 76 contains the only `set_scene(26)` in
  the 207 physical programs. Its last four commands at `08BA29A6`
  are `set_scene(26)`, `finish_scene`, `queue_event(77)` and
  `leave(2)`. With 76 initially alone in the queue, removing it
  activates 77. Event 77 ends with `leave(4)`. Both bytes remain
  26 across these modeled exits. Event 81 later has a separate
  `set_scene(27)` at `08BA319A` before `leave(5)`.
- **Scene record.** Row 218 at `0871C760 + 12 × 218` has first event
  77 and primary battle header 54. Passing that row to `08009D04`
  selects 26 while preserving the previous story scene. None of the
  512 physical mission records points to 218 through byte `+0x45`.
  A separate live-selector route can supply the row under the conditions
  below. Its ordinary occurrence remains unresolved.

#### Live-selector route to scene row 218

The EUR helper `080D5290` first examines five six-byte live records at
`02002E34`. It selects the first record whose byte 0 has a nonzero low
three-bit value, whose byte 1 has bit `0x80` clear, and whose byte 2
low five bits equal the supplied selector. It returns kind 3 and the
eight-bit value
`((record[3] & 0x7F) << 1) | (record[2] >> 7)`.
For example, row 218 is represented by byte 3 low seven bits 109 and
byte 2 bit 7 clear. Byte 2 low five bits must still match the selector.
An earlier matching record takes precedence.

At `08046960`, a kind-3 result of 218 is stored at the current view's
`+0xA4`, with kind 3 at `+0xA9`. On the separate path beginning
`0803589C`, the game reads the view through `03002810`, clears the
mission halfword at `02003C28`, stores the selector's low byte at
`02003C2A`, and passes row `0871C760 + 12 × view[+0xA4]` to
`0800A12C`. That wrapper calls the scene loader `08009D04`. For row
218, the loader queues event 77 and selects auxiliary slot 26 without
changing the story-scene byte.

Local unit `dref2-row218-viewchain2-ku4ygwk9` checked 480 synthetic
record-to-loader paths and 512 first-match controls using EUR instruction
fragments. The helper called at `0800A138` was supplied a controlled
return. The chain assumes the same view and selector survive between the
two fragments. The source of a real record encoding 218, the intervening
navigation and ordinary gameplay reachability are not established.

The distinction matters on exit. Only event 170 contains `leave(7)`.
If the story scene was 26 before the temporary switch to 60, this
exit restores 26. A prior active slot of 26 alone is insufficient.

### Auxiliary bank 4 and event 79

Only bank 4, slot 26 has a structural path to opcode `0F`. Flag
`0x221` already set skips the check. Otherwise, when unit ID 13 is present
and `02003C9C` equals 320, the program sets `0x221` and queues event 79.

Battle state 49 at `08098B1A` supplies one source of this halfword.
On the checked path with result 1 from `080BB690`, the code saves a pointer
to battle context `+0xA6` at `08098B50`. At `08098C50` it copies the
halfword to `02003C9C`, selects action 4 and enters state 6. With slot
26, the readiness check satisfied and an initially empty queue, the model
entered state 7 and activated event 79 on a match. Otherwise it resumed
at state 89.

The EUR names are **Llednar** (unit 13) and **Omega** (ability 320).
Character record `086E7006` starts with name index 13, which resolves
through the English story table at `08725C40` to `08725858`. Ability
record `08713104` starts with index 511, which resolves through the
English menu table at `08720D40` to `087200D2`. Both names use compact
glyphs. The two conditions test presence and selection independently.
They do not identify the caster or establish that the ability took effect.
The [Llednar effect check](rom_data_gameplay.md#llednar-and-the-effect-check-eur)
tests the target ID and the story scene separately from this event.

Event 79 starts at `08BA2D86`. Its seven commands move the map-height
display off screen, set unit 13's cell from its position, move the camera
to that unit, turn it toward unit 2, request line 43 with unit 13 and
place 164, wait 30 ticks and issue `leave(8)`. No relative `1C`
instruction directly queues 79.

Local `dref2-slot26-` units `inventory-ls55r32q` and `paths3-dlk2n378`
check the original commands, key differences, slot selection and
restoration. `manager-zsmy6ysp` follows the manager through the tails
of 76 and 77, then enters battle state 75 with supplied command data.
Two cases resolved 79 and processed its exit. The other 22 missed
the gate. The model skips intervening scene execution, substitutes
external services and does not establish live scheduling.

### Selected ability in battle context (EUR)

The halfword at battle context `+0xA6` holds the **primary ability ID**
on these paths. Zero is also written explicitly. The four direct stores
below use the state numbers from the table at `080960F0`.

| State and condition | Store | Value |
|---|---|---|
| 28, nonzero result from `08095C10`, choice 3 from `080C4D1C` | `080970C2` | `080C4DAC` reads the selected halfword at `020156B6`. The next halfword goes to `+0xA8` |
| 37, byte `+0xC8` nonzero, command 16 | `08097760` | `080D0FD8` maps the acting unit's byte `+0x06` to an ability in 312–316 |
| 37, same byte nonzero, command 17 | `0809780A` | Zero |
| 75, byte `0200F392` zero, index `+0xAE` zero after reset check | `08097A18` | Low halfword of the result from `080266B4` |

For state 28, the accepted [targeting result](rom_data_targeting.md#how-the-saved-fallback-is-used)
at `020101F8 + 0x5290` supplies halfword `+8` at `080C4432`.
This is the value after evaluation. The evaluator may change it.
The dispatcher reads the choice list at outer `+0x54E4` with count
`+0x54E8` and signed index from battle `+0x1AC`.

For command 16, values 1 and 23 select Mateus (313), 2 selects
Adrammelech (312), 3 and 20 select Ultima (314), 4 selects Exodus
(315) and all other bytes select Famfrit (316). Command 16 sets mask
`0x20` at `02003C24`. State 28 sets or clears that same mask using
`08132E34`, which accepts exactly IDs 312–316. Command 17 sets mask
`0x02`. Neither command supplies Omega.

For state 75, the object pointed to by `0200F438` has a mode byte at
`+4`. Modes 2, 6, 7, 8, 13 and 14 return its word at `+0x14`. Mode
15 also returns this word unless `0200F424 & 0x20` forces 33. A clear
`0x40` in the same flags resets `+0xAE`. A preserved nonzero index
directs the store at `08097A04` to `+0xAA + 2 × index`, leaving
`+0xA6` intact. For nonzero IDs other than 33, the call at `08097A64`
uses selector 27 of `080D07A4`. This reads the throw flag at byte
`+0x12`, bit 0 of ability record `08710E04 + 28 × ID`.

On the checked routes from states 28 and 75, state 33 enters 34.
When the low byte from `0802CB20` is 3 or 19, state 34 pops state
48. Once ready, state 48 passes the actor, primary ID and `+0xA8`
to `080BB6A4` and enters 49. **Doublecast** (33) keeps 33 at
`+0xA6` and passes the indexed halfword at `+0xAA + 2 × index`
instead. State 28 fills both entries via `080C5310`. The Doublecast
proof stops on entry to 49.

Local unit `dref2-fielda6-writers2-nmdxf530` checked eight names,
selector 27 across 347 records, both state 37 commands across all 256
byte values, 56 mode and index cases, eight Doublecast cases and 40
cases through the event gate. The instruction model supplies slot 26,
selection inputs, readiness and helper results. Live slot selection,
other writers and actual battle timing remain open.

### Auxiliary evidence and limits

Local `dref2-auxdir-` validation units use the authenticated EUR directory
and archive. `rows-w5skg2kz`, `selectors-bs2mr8du`, `slot-pf72q83v` and
`relative-y9xe_nkk` verify physical counts and structural links.
`dispatch-ouq80ats`, `hp-pikc9xoi` and `actors-fall0csb` check all 17
dispatcher cases on synthetic memory. `placebridge-6ipejcn4` checks the
two relative commands and auxiliary slot reader. `bank4-w2eecoyf` checks
40 cases through battle states 49 and 6 with supplied inputs and stubbed
presentation and readiness services. These are selected instruction models.
Live scheduling, oversized lists, invalid pointer effects, edited scripts,
other regions, Windows, devices and gameplay remain unverified.

## Commands by name

The [editable events](asset_pack.md#change-an-event) name each command of the story scripts. The names and
meanings come from reading the 115 handlers at `3acebc` in the European ROM, reviewed through 2026-12-16. Those marked as tried in the
[evidence](asset_pack.md#evidence) were also seen in a changed event. A command is its number, then its arguments
in this order. An argument is one byte unless noted; two names after each other in `walk`, `walk_paths`, `join_paths`,
`walk_ready_path` and `place_unit` (`side`, `mode`) share one, the first in the low four bits. In `ask`, `kind` is the high bit.
A label is a signed 16-bit distance from the end of its command.

A handler that returns `0x110` lets the next command run at once. `0x114` and `0x115` wait;
`0x116` and `0x117` wait for the [effect task](#effect-task-commands-57-and-58-eur).

| Number | Name | Arguments | What it does |
|---|---|---|---|
| `00` | `start` | `task`, `label` | Start the commands at a label as task `task` |
| `01` | `run` | `label` | The same, as a task without a number of its own |
| `02` | `end` |  | End this task, or the event |
| `03` | `wait_task` | `task` | Wait for a task |
| `04` | `wait_tasks` |  | Wait for all tasks |
| `05` | `command_05` |  | [Stop numbered tasks](#stop-numbered-tasks-05) and clear all 16 slots |
| `06` | `fade` | `kind`, `time`, `light` | Change brightness. `light` 0 is black and 100 is normal. Originals use `kind` 49 to darken and 19 to lighten. [Mode 3](rom_data_gameplay.md#scene-byte-and-script-mode-eur) skips this fade |
| `07` | `fade_again` |  | Request a fade with its own parameters, including in mode 3 |
| `08` | `blend_on` |  | Set up color blending |
| `09` | `blend_off` |  | Remove color blending |
| `0a` | `command_0a` | `unit`, `value` | [Set sprite mode](#sprite-mode-and-alpha-commands-0a-and-0b-eur). Originals use 1 for semitransparent and 0 for normal. |
| `0b` | `mosaic` | `from`, `to`, `time` | [Move both alpha coefficients](#sprite-mode-and-alpha-commands-0a-and-0b-eur) to their targets over `time` updates and wait. |
| `0c` | `load_scene` | `scene` | Load a map. 0 is the one of the mission |
| `0d` | `finish_scene` |  | Close the scene |
| `0e` | `text_layers` | `on` | Make room for text over the map, or remove it |
| `0f` | `say` | `text`, `unit`, `place` | Show a line with a portrait |
| `10` | `set_text_time` | `time` (16 bits) | Store a time used by texts; not tried |
| `11` | `show_text` | `text` | Show a text in the middle |
| `12` | `ask` | `text`, `kind` | Show a question and wait. [Command 71](#question-results-and-branches-6e-and-71-eur) tests the stored choice. |
| `13` | `command_13` |  | Closes a text |
| `14` | `command_14` | `value` | Does nothing |
| `15` | `wait` | `time` | Wait, in sixtieths of a second |
| `16` | `wait_long` | `time` (16 bits) | The same, above 255 |
| `17` | `leave` | `how` | End the event. Values 4 and 8 have special handlers. [Event 170](rom_data_gameplay.md#event-170-exits-and-restart-request-eur) uses 7 to enter the exit sequence or 12 to queue event 162 |
| `18` | `change_state` | `state` | 3 opens a battle and resets the mode. [Arguments 6 and 7](rom_data_gameplay.md#script-and-battle-callbacks-eur) request a battle callback. Mode 3 skips the transition requested by 9 |
| `19` | `jump` | `label` | Go on from a label |
| `1a` | `set_flag` | `flag` (16 bits), `value` | Set a bit of the save; flags are the ones of mission conditions |
| `1b` | `set_counter` | `counter` (16 bits), `value` | Set a byte of the save. No original event uses it |
| `1c` | `queue_event` | `event` (16 bits) | Append an event, preserving the [active slot](#story-scene-and-active-auxiliary-slot-eur) |
| `1d` | `set_scene` | `scene` | Set both the story scene and the active auxiliary slot. See [slot 26](#how-slot-26-is-selected-eur) |
| `1e` | `command_1e` | `value` | Select a world-map location through a placement slot and reset a counter; [details](#world-location-command-1e-eur) |
| `1f` | `place_unit` | `unit`, `cell`, `facing`, `side`, `mode`, `job` | Put a character on the map. `facing` 0 to 3; `job` 0 and 1 keep its own |
| `20` | `move_to_cell` | `unit`, `cell`, `facing`, `visible` | Put a unit that is there on a cell |
| `21` | `place_at_start` | `unit`, `place` | Put a unit on one of the starting places of the battle |
| `22` | `remove_unit` | `unit` | Take a unit away; 0 is all of them |
| `23` | `hide_unit` | `unit` | Hide a unit |
| `24` | `show_unit` | `unit` | Show it again |
| `25` | `turn` | `unit`, `facing`, `value` | Turn a unit, through the directions between |
| `26` | `turn_to` | `unit`, `other` | Turn a unit towards another one |
| `27` | `act` | `unit`, `action` (16 bits), `value` | Play an action of the sprite and wait for its end |
| `28` | `stand` | `unit` | Go back to standing |
| `29` | `set_facing` | `unit`, `facing` | Change the direction at once |
| `2a` | `restore_unit` | `unit` | Give back health, magic and good status |
| `2b` | `tint_unit` | `unit`, `from`, `to`, `time` | Change the colors of a unit between two values, 100 is normal |
| `2c` | `restore_tint` | `unit`, `value`, `time` | The way back; used once |
| `2d` | `set_status` | `unit`, `status`, `on` | Give or remove a status |
| `2e` | `shift_unit` | `unit`, `x` (signed, 16 bits), `y` (signed, 16 bits), `height` (signed, 16 bits) | Move a unit at once, by pixels |
| `2f` | `set_unit_cell` | `unit`, `x` (signed), `y` (signed) | Set the cell a unit belongs to. −1 takes it from where the unit is |
| `30` | `unit_depth` | `unit`, `kind`, `value` | What stands in front, and whether the unit is visible |
| `31` | `start_action` | `unit`, `action` (16 bits), `value` | Play an action without waiting |
| `32` | `restore_palette` | `unit` | Give back the colors of a unit |
| `33` | `command_33` | `value_1`, `value_2`, `value_3`, `value_4`, `value_5`, `value_6`, `value_7`, `value_8` | [Place a unit](#choose-a-cell-and-facing-33) using three candidate cells and a unit to face |
| `34` | `choose_unit` | `who`, `place` | [Save a battle slot](#saved-battle-slots-and-commands-34-and-35) for selectors through 253. Values 254 and 255 choose a roster unit for selector 255 |
| `35` | `keep_unit` | `place`, `unit` | [Restore a saved slot](#saved-battle-slots-and-commands-34-and-35) to the unit registry. A saved zero wraps to index 255 |
| `36` | `wait_unit` | `unit` | Wait for a unit |
| `37` | `command_37` | `unit` | Set a unit flag that excludes it from one actor-population pass; [details](#unit-actor-population-flag-command-37-eur) |
| `38` | `raise_unit` | `unit`, `height` (signed, 16 bits), `by_time`, `time` (16 bits) | Move a unit up or down, by pixels |
| `39` | `slide_unit` | `unit`, `x` (signed, 16 bits), `y` (signed, 16 bits), `by_time`, `time` (16 bits) | Move a unit, by pixels |
| `3a` | `slide_to_cell` | `unit`, `x` (signed), `y` (signed), `by_time`, `time` (16 bits) | Move a unit to a cell; −1 keeps that coordinate |
| `3b` | `command_3b` | `value_1`, `value_2`, `value_3`, `value_4`, `value_5`, `value_6`, `value_7` | Does nothing |
| `3c` | `command_3c` | `value_1`, `value_2`, `value_3`, `value_4`, `value_5` | Does nothing |
| `3d` | `jump_unit` | `unit`, `x` (signed, 16 bits), `y` (signed, 16 bits), `kind`, `by_time`, `time` (16 bits) | Like `slide_unit`, in a jump |
| `3e` | `jump_to_cell` | `unit`, `x` (signed), `y` (signed), `kind`, `by_time`, `time` (16 bits) | Like `slide_to_cell`, in a jump |
| `3f` | `set_path` | `from`, `to`, `path` | Keep a straight way between two cells |
| `40` | `set_path_from_unit` | `unit`, `cell`, `path` | The same, from the cell of a unit |
| `41` | `walk` | `unit`, `path`, `pace`, `value` | Walk one way |
| `42` | `walk_paths` | `unit`, `first`, `last`, `value` | Walk several ways in a row |
| `43` | `join_paths` | `path`, `other`, `result` | Join two ways |
| `44` | `walk_ready_path` | `unit`, `path`, `value`, `pace`, `kind` | Walk a way that the game has ready |
| `45` | `load_path` | `ready_path` (16 bits), `path` | Copy a ready way to a number |
| `46` | `camera_to_unit` | `unit`, `kind`, `time` | Move the camera to a unit. `kind` 1 at once or in a time, 0 and 2 at a speed, 3 without waiting |
| `47` | `camera_to` | `x` (signed, 16 bits), `y` (signed, 16 bits), `kind`, `time` | Move the camera to a point of the map |
| `48` | `command_48` | `value` | Prepare scene state and choose callback paths; [details](#scene-setup-command-48-eur) |
| `49` | `battle_screen` | `on` | Start or stop the screen of the battle |
| `4a` | `command_4a` |  | [Load primary battle units](#primary-battle-units-4a) and copy their starting cells |
| `4b` | `play_song` | `song` | Play a song; 255 is the one of the battle |
| `4c` | `play_sound` | `sound` (16 bits), `player` | Play an effect; `player` 255 is the usual one |
| `4d` | `fade_song` | `volume`, `time` (16 bits), `players` | Bring the volume to 0–100 in a time. `players` is a set of bits, 1 is the music |
| `4e` | `command_4e` |  | [Load battle units](#load-battle-units-4e) from the active encounter or a second encounter |
| `4f` | `command_4f` | `value`, `on` | [Change selected actors](#select-actors-4f) using different filters for the two actions |
| `50` | `command_50` | `value` | [Show a mission or clan name](#mission-or-clan-name-50) and wait for the display task |
| `51` | `command_51` |  | [Move the map-height display off screen](#map-height-display-51) and set a context flag |
| `52` | `command_52` |  | [Reset battle state](#roster-reset-52) and refill HP and MP in 24 roster slots |
| `53` | `start_scene` | `event` (16 bits) | Start the story scene that begins with an event |
| `54` | `command_54` | `value` | [Request a particle effect](#particle-modes-54) or let the current particles finish |
| `55` | `command_55` | `value_1`, `value_2`, `value_3`, `value_4` | [Start screen shake](#screen-shake-55-and-56) with axes, amplitude, interval and random variation |
| `56` | `command_56` |  | [Stop screen shake](#screen-shake-55-and-56) on both axes |
| `57` | `command_57` |  | Start an effect task and wait until it is ready; [details](#effect-task-commands-57-and-58-eur) |
| `58` | `command_58` |  | Request effect-task closure and wait for its release; [details](#effect-task-commands-57-and-58-eur) |
| `59` | `aim_effect` | `unit` | The target of the next effect |
| `5a` | `start_effect` | `effect` | Show the effect of a spell |
| `5b` | `wait_effect` |  | Wait for its end |
| `5c` | `command_5c` | `value` (16 bits) | [Start a sprite animation](#sprite-animation-and-hold-time-5c) with a hold count at the final index |
| `5d` | `command_5d` | `value_1`, `value_2` | [Store the judge's cell](#judge-placement-and-entrance-5d-and-5e) as x and y. Flag `0x253` selects it. |
| `5e` | `command_5e` |  | [Animate the judge's entrance](#judge-placement-and-entrance-5d-and-5e), creating an actor if needed, and wait |
| `5f` | `command_5f` | `value` | [Play effect `0x15B` on a selected actor](#actor-effect-5f) and wait |
| `60` | `command_60` |  | Process selected zero-HP actors with an effect, message and removal; [details](#zero-hp-actor-cleanup-command-60-eur) |
| `61` | `command_61` |  | [Clear link state](#link-state-and-delay-61) and delay serial shutdown when game byte 13 equals 1 |
| `62` | `command_62` | `value_1` (16 bits), `value_2` (16 bits), `value_3` (16 bits), `value_4` (16 bits) | [Fade a background image in and out](#background-images-62-and-63-eur), optionally waiting for completion |
| `63` | `command_63` |  | [Prepare the background](#background-images-62-and-63-eur) and enter the script countdown |
| `64` | `if_unit` | `unit`, `label` | Jump if the unit is there |
| `65` | `if_flag` | `flag` (16 bits), `label` | Jump if the flag is set |
| `66` | `if_unit_flag` | `unit`, `value`, `label` | Jump by a bit of the unit |
| `67` | `if_more_than` | `value`, `label` | Jump if a counter of the scene is above the value |
| `68` | `if_kind` | `kind`, `label` | Jump on a matching [world slot](#world-location-command-1e-eur). Operand 0 matches slots 1 through 6 |
| `69` | `if_mission_bit_1` | `label` | Jump by bit 0 of the scene record |
| `6a` | `if_no_mission_bit_2` | `label` | Jump if bit 1 of the scene record is not set |
| `6b` | `command_6b` |  | Does nothing |
| `6c` | `if_unit_able` | `unit`, `label` | Jump if the unit has none of several statuses |
| `6d` | `if_defeat_leader` | `label` | Jump if the battle's `objective` is `defeat_leader` (header byte `0x22` is 0). Earlier name `if_no_mission_value`, still accepted |
| `6e` | `if_answer` | `label` | Jump when game byte 13 equals 1. [The published name can mislead](#question-results-and-branches-6e-and-71-eur). |
| `6f` | `if_health_above` | `unit`, `health`, `label` | Jump if health is above a number up to 9, or a percentage |
| `70` | `if_all_out` | `label` | Jump if no common unit can fight |
| `71` | `command_71` | `label` | [Jump on choice zero](#question-results-and-branches-6e-and-71-eur) in game byte 19. Cancel falls through. |
| `72` | `if_language` | `language`, `label` | Jump by the language of the game |

Where the data leads:

- `08125e8c` starts an event. Its key at `d68c2c` gives the script bank, the place in it and the text bank. Nothing else
  reads the archive, so a changed event can live anywhere in the ROM address space.
- `08009b08` and `08009b7c` find a line. Lines from 240 come from event 170, whose table is `dialogue/bank_50`. Text bank 61
  takes `(mission − 1) % 10 * 24 + line` from one of 26 tables, chosen by `(mission − 1) / 10`.
- The `say` position holds x and y in three bits each, as negative numbers. Values below −2 let the unit's direction decide.
- A mission leads to a 12-byte record at `71c760`, whose byte 1 is its first event. The other events of the scene are in the same
  script bank. That gives the label `missions`.
- 226 of the 234 keys lead to commands; 19 of them repeat another one.
- Event 178 and others after it show lines that their table does not have, so their texts were removed. Only event 179
  is named by a record, 224, of a mission called "dummy". Nothing else that starts them was found. They may be earlier
  versions of scenes or tests.


### Event speaker selectors (EUR)

The `say` handler loads the unit byte at `081296C2` and passes it to
`0812909C`. The latter looks up IDs below 128 in the unit roster and sends
128–254 through the event actor registry. Selector 255 has its own marked-unit
path. An actual actor supplies the portrait through the actor-backed window.
If the lookup misses, the fallback at `08129806` accepts numeric IDs 2–128
and reads the portrait and palette bytes from the relocated character table.

Consequently, a raw `say` unit value of 128 can resolve a registry actor even
when character 128 exists in the clan. A qualified character selector needs
an explicit representation to distinguish those two meanings.

The runtime route keys explicit character lookup by the relocated address of
each registered `say` command. The event operands remain the original four
bytes. A command without a registered address still calls the actor resolver,
even if it uses the same numeric operand as a registered command.

API 11 allows IDs 129–189 to use the absent-actor fallback for registered
speakers. The hook at `08129808` preserves the original 2–128 branch and checks
the relocated command address before widening the range. An unregistered
numeric command retains its original portrait range.

For the absent-actor fallback, `08013260` saves the portrait and palette
indices at window offset `0x2C`, the OBJ tile offset at `0x30`, and the
resolved portrait archive pointer at `0x754`. The draw routine at
`08011D4C` passes that pointer and tile index to sprite submission when the
window is ready.

The fallback transfer at `0801216C` decodes the selected tile stream and
queues two copies to OBJ VRAM. It also decodes the selected palette into
IWRAM staging at `03003B20`. The DMA queue consumer at `08000800` transfers
the tiles, and the draw routine's staged OAM entry refers to their destination.

The opening-scene regression replaces the first `say` speaker in event 1.
It drives New Game from cold boot and compares two portrait selections on the
same framebuffer frame. With the actor entered in the clan before the line,
the window stores a unit pointer. With the actor absent, the window stores
packed portrait and palette indices. Both selections change the right-side
portrait pixels.

## World location command 1E (EUR)

The `command_1e` name remains the asset-format token. In EUR, opcode `1E`
has a two-byte instruction and calls `08126A34`. Its operand is a one-based
slot in the live world-location records: `080377BC` reads the byte at
`02002CC3 + 12 * (value - 1)`. The handler stores the returned location byte
at `02001F69`, clears `02003C2B`, and calls `08037A10` with that location.
The handler returns `0x110` to continue the script. It does not itself draw
or animate the world map.

`08037A10` first calls `080379B8`, then writes the location's low five bits
into byte `02002E54`, preserving its high three bits. `080379B8` searches
five six-byte records at `02002E36` for the first low-five-bit match. When
one exists, it makes four calls to `08037988` and can replace the matching
record's low five bits with a nonzero result. The four calls observe earlier
writes; the present review does not name this list or claim its full effects.

The input is not a location ID directly. For example, operand 3 reads byte
`02002CDB` from the third live record; the value stored as the location depends
on that record. `080377BC` has no local 1–30 check: operand 0 reads
`02002CB7`, before the 30-record array. Other out-of-range bytes likewise
retain their original address calculation; no new restriction is implied.

The existing `if_kind` command `68` converts the location at `02001F69` back
to the first matching one-based slot through `080377DC`, then compares it to
its operand, or to 1–6 when its operand is zero. Its special guards for
location values 9 and 28 can return zero, as can no match. Duplicate values
can select an earlier slot, so a `command_1e` / `if_kind` pair does not always
round-trip its input. The related [mission region filter](rom_data_gameplay.md#mission-region-filter-eur)
uses that same inverse lookup on selected list paths.

The reset at `02003C2B` also has a separately checked connection to battle:
`080A5A08` and `08136710` increment this byte on selected knockout paths when
Auto-Life is clear and the knocked-out unit has enemy-side flag `0x8000`.
The increment wraps as an eight-bit store; the adjacent per-unit `+0xF2`
counter instead saturates at 255. This identifies two writers, not the complete
meaning, lifetime or all readers of the global counter.

The authenticated EUR archive contains 207 physical script programs and 35,048
parsed instructions. There is one physical `1E` instruction, with operand 3,
in a program referenced by event key 59. That inventory does not establish
whether the instruction is reached in play or exclude other script sources.

`dref2-script1e-decode-4ib5yyzb`, `dref2-script1e-context-d6h_fnqu`,
`dref2-script1e-effects-sp6qzx3t` and `dref2-script1e-counter-loatds3n`
retain the EUR instruction windows. `dref2-script1e-inventory-xq8krqiz`
records the source census. Independent `dref2-script1e-proof-jvu3tcxy` pins
the selected instructions, literals and calls and models the handler, lookup
and low-five-bit store on 6,144 invented states. The nested five-record update
is stubbed in that model. No guest code or gameplay ran; complete list and
counter semantics, actual reachability, edited events, regional equivalence,
Windows and devices remain unverified.

## Unit actor-population flag: command 37 (EUR)

The asset-format token remains `command_37`. In EUR the two-byte opcode `37`
calls `08126DB4`, which resolves the `unit` operand through `0812909C`. If the
result is non-null, the handler sets bit `0x0100` in the unit's halfword at
`+0x28`, preserving the other bits. A null result makes no write. Both paths
return `0x110`, so the script may continue. This handler does not itself
create or remove an actor.

The selector is live state, not an immediate sprite ID. Values `0..127` use
`080CBD24`, which searches twelve unit records and then twenty-four by their
`+0x04` byte; values 0 and 1 return null. Values `128..254` use the live
registry lookup `081257C4`. Value 255 instead scans the twenty-four-record
group at `02000080` for the first unit with `+0x28 & 0x0400` set, returning
null when there is none. The [script selector review](rom_data_unit_obj.md#script-animation-selectors-require-live-actor-bindings)
describes the live lookup and registry fallback in more detail.

In the EUR routine `0809C9F8`, two loops visit groups of 24 and 12 unit
records with stride `0x108`. A record reaches the call to `08095B5C` only if
its byte `+0x04` is nonzero, its `+0x28` flag `0x0001` is set, and flags
`0x0020` and `0x0100` are clear. Thus the bit set by `command_37` skips that
call on this particular population pass. `08095B5C` first looks for an
existing actor context through `0809CC78`; otherwise its selected creation
path initializes one, including a sprite lookup through `080233A8`. This
connection does not establish instant disappearance, deletion of an existing
actor, or every effect and writer of the flag. The separate [command `60`](#zero-hp-actor-cleanup-command-60-eur)
also sets this bit during a selected zero-HP actor cleanup, before removing
that actor; `command_37` does not itself call that cleanup.

The authenticated EUR relative script archive has 255 physical opcode `37`
instructions in 51 of its 207 parsed programs. Each of those programs has five
such instructions, with selector operands 10, 9, 4, 12 and 94 in that order
(decimal). Physical occurrences do not prove that the instructions are reached,
and the census does not cover other script sources or generated commands.

`dref2-script37-discovery-demfwgho` retains the decoded EUR windows and
`dref2-script37-inventory-vv5hwpcj` records the census. Independent
`dref2-script37-proof-uol386z2` pins the selected instructions and calls and
executes a synthetic Thumb-subset model over 131,072 handler cases and 262,144
cases for the two population gates. The handler model stubs the selector as
null or non-null; it does not execute the game. Actor lifecycle, actual event
reachability, other flag readers and writers, edited events, regional
equivalence, gameplay, Windows and devices remain unverified.

## Effect-task commands 57 and 58 (EUR)

The existing event-format tokens remain `command_57` and `command_58`. Both
instructions are one byte long. Command `57` calls `080D727C`, which uses
the task-manager pointer at `0200F430` to create a parentless task with callback
`080D6D18` and requested payload size `0xB28`. The returned handle is stored
at `020159C8`. The callback manages display state and a child task. The new
task is also the parent used by selected `start_effect` (`5A`) paths. `57` returns
`0x116` rather than continuing immediately.

When the script dispatcher at `08125AC8` has a non-null script context, state
`0x116` calls `080D7308`. That check obtains the task payload and requires
both bits `0x0001` and `0x0002` of its halfword at payload `+0x02`. Only then
does it put the script back in state `0x100`. On the traced callback path,
`080D6E96` and `080D6E9A` call the setters for these two bits. This identifies
the readiness condition without claiming all ways that the flags can change.

Command `58` calls `080D72BC`, which obtains the current task's payload and
stores zero in its first byte, then returns `0x117`. In that script state,
`080D72D4` checks the handle. If it is non-null and the task's halfword at
`+0x14` equals 2, the function passes the task to `08005908` for removal and
clears the handle. It still returns zero on that call: a subsequent poll sees
the null handle, returns one and lets the script continue in state `0x100`.
The opening path stores its new handle without first checking for an existing
one; the close request derives the payload from the current handle without a
local null check. Behavior of malformed or overlapping edited scripts remains
unverified.

In the authenticated EUR relative script archive, the two commands each have
331 physical occurrences in the same 96 programs. Within each program's linear
parsed order they alternate `57`, `58`; all 331 resulting spans contain both
`5A` and `5B`, and 268 also contain `59`. This is a physical layout census,
not evidence that each span executes, completes, or runs in that order after
jumps and concurrent tasks are considered. Other script sources are outside
the census.

`dref2-script57-discovery-vgw50v5n` and `dref2-script57-scheduler-xw2z8dd2`
retain decoded EUR instruction windows. `dref2-script57-context-ooxto3wh`
records the physical ordering, and `dref2-script57-proof-qmy3x8ki` pins the
selected calls and instructions and models 65,536 readiness cases, 11 cleanup
cases and 256 stop requests. Task creation and deletion are stubs in that
model. No guest code or gameplay ran; scheduler timing, visuals, actual event
reachability, edited events, regional equivalence, Windows and devices remain
unverified.

## Scene setup command 48 (EUR)

The asset-format token remains `command_48`. Its two-byte instruction passes
the operand to `08127924`, which performs different setup work according to
the byte. Values `0..6` take a common path and then one of seven branches;
`7` takes a separate path before that common work. Values `8..255` take the
common path but no branch of the seven-entry table. They are not rejected by
this handler. The meaning of each installed callback is not established by
this trace.

For every value except `7`, the common path writes zero to game byte `0x35`,
clears bit IDs `0x244..0x24D` and `0x253` through `080CCECC`, and clears
bytes `02002178..0200217A` and halfword `02003CA6`. It also calls the helper
from vector `08370EB0` with destination `02002FC4` and length `0xC60`, the
size of twelve `0x108`-byte unit records. With the original startup copy
intact, that vector selects the zero-clear routine copied from `08D96838`, so
the call clears the entire group. The [earlier copy proof](rom_data_runtime.md#e589-european-cached-object-copy-bank)
and [startup mapping](rom_data_ui_palettes.md#source-and-consumer-contract)
establish that helper; later changes to its live IWRAM body are not excluded.
The field at `02003CA6` is also used by the [unit-selector fallback](rom_data_unit_obj.md#script-animation-selectors-require-live-actor-bindings),
whose result depends on other live state.

The branches below write game byte `0x33` through `080CCF18` and install the
listed Thumb callbacks through `08006B40`. That helper writes a slot in the
table referenced by `03002710` and clears its corresponding flag byte. In
addition to the entries shown, each value `0..6` directly installs slot 2 as
`0809A595`, slot 4 as `0802440D`, and slot 6 as `08024419`.

| Operand | Direct byte `0x33` write | Slot 5 | Slot 7 |
|---|---:|---|---|
| 0 | 0 | `080D71C1` | zero |
| 1 | 0 | `080D71C1` | `08024491` |
| 2 | 1 | `08063879` or `0805F17D` | `080671A9` or `0805F301` |
| 3 | 3 | `0805A8E1` | no direct write |
| 4 | 2 | `0806AF25` | no direct write |
| 5 | 4 | `080564B9` | no direct write |
| 6 | 5 | `08052F55` | no direct write |

For value 2, the first pair is selected when game bit `0x40` is set and the
second pair otherwise. Values `2..6` also directly clear byte `02003C2B`,
the counter linked to selected knockout paths in [command `1E`](#world-location-command-1e-eur).
Indirect helpers can have additional effects, so the table describes these
direct writes and calls, not a complete final-state guarantee.

Value 1 additionally clears bits `0x0400` and `0x0080` in the `+0x28`
halfword of each of the 24 records at `02000080` whose byte `+0x04` is
nonzero. It clears bit IDs `0x220..0x226`, masks the word at `02003C24` with
`~0x17`, clears halfwords `0200F424` and `0200F426`, writes `0xFFFF` to
`02003C2E` and `02003C9C`, and clears bytes `02003C9E` and `02003C9F`.
The `0x0400` bit is also tested by [selector 255](#unit-actor-population-flag-command-37-eur),
which scans all 24 records without the same `+0x04` condition; clearing it
on present records alone does not establish that the selector returns null.

Value 7 instead calls `08127874`: among its direct operations it sets bit
`0x0080` in halfword `0200F424`, reads game byte `0x35`, and installs the
same five slots as value 1. It passes `02002190 != 2` to `080039E0`. It does
not directly perform the common clears or the `0x33` write above. Values
`8..255` run the common prelude and then leave the branch table without a
direct callback-slot or `0x33` write in this routine.

After setup, `081270D0` reads game byte 13 at `0200203D`. If its value is
exactly 1, the handler returns `0x119`; every other byte value returns `0x110`.
For `0x119`, the script dispatcher waits for bit 1 of `020157E6` before
returning to state `0x100`, provided the script context is non-null. Earlier
[game-byte evidence](rom_data_gameplay.md#job-ability-and-mission-field-names)
connects byte 13 to a likely link-battle path, but no link session has been
observed and the meaning of the waited bit remains open.

The authenticated EUR relative archive contains 198 physical instructions in
161 programs: operand 0 occurs 136 times, operand 1 occurs 55 times, and each
value `2..8` occurs once. Physical order does not prove runtime reachability;
other script sources are outside this census.

`dref2-script48-discovery-e4hga40a` and `dref2-script48-support-dism7fu2`
retain decoded EUR windows. `dref2-script48-inventory-vd63cxt1` records the
operand census; independent `dref2-script48-proof-bdqcg8wz` pins the selected
code and models 257 mode cases, all 256 game-byte-13 values, 512 dispatcher
wait cases and five value-7 field cases. Called helpers, including the clear,
bit and slot operations, are modeled as stubs from separately pinned bodies.
No guest code or gameplay ran. Callback effects, actual scene transitions,
edited events, link behavior, regional equivalence, Windows and devices remain
unverified.

## Zero-HP actor cleanup: command 60 (EUR)

The asset-format token remains `command_60`. The one-byte command calls
`0812F930`, clears byte `+0x06` in the script context, starts a task with
callback `0812F5A4`, and returns `0x115`. The task creates a cleanup context
and polls it with the pressed-key halfword at `03000002`. Once the cleanup
returns zero, the task releases its context and, after its next states, writes
1 to the script context's `+0x06` byte. The script dispatcher accepts exactly
1, clears it and resumes at state `0x100`; a non-null script context is
required by the dispatcher's earlier guard.

The initializer `080BFD44` gathers actor entries from the current context and
selects an entry only when its unit pointer is non-null and all of the
following hold:

- Current HP, the unit halfword at `+0x18`, is zero.
- Unit flags `0x8000` and `0x2000` at `+0x28` are both clear.
- Bit `0x40` of unit byte `+0xED` is clear.

The `0x8000` flag is associated with the AI-controlled side in the existing
[unit-flag review](rom_data_gameplay.md#status-flags-and-their-accessors-eur).
The encounter asset format labels template flag `0x2000` as `guest`. Builder
`080CCFC0..080CCFC8` ORs the template halfword at `+0x2A` into unit
`+0x28`. Getter `080CBBB8` tests the same `0x2000` bit on that unit.
The cleanup filter consequently skips zero-HP units carrying this guest
flag. Bit `0x0100` is not one of these selection tests: an entry already
carrying it can still pass the shown filter. The initializer takes this
selection from the actor list; it does not establish which actors will
actually be present when an event runs.

The same getter also feeds the player-side objective callback `0809C2C8`.
When that callback's filter bit 0 is set, a guest-flagged unit does not
increment the count. The separately described [player count](rom_data_gameplay.md#battle-objective-checks-eur)
sets that filter. Event command `4F` with `value = 2` selects actors with
the bit set. These are individual checks and do not establish every gameplay
rule for guests.

In the 2,850 template occurrences reached through the 442 EUR encounter
headers, 20 have `0x2000`, across 14 headers. In this census none of those
20 also has template bits `0x8000` or `0x4000`; those combinations remain
possible inputs to the code. Local unit `dref2-guest-proof-v8z_89t7`
checked the authenticated census and 431 synthetic instruction-model
cases across the builder, objective callback and cleanup filter. Actor
presence, other flag writers and actual gameplay remain unverified.

For each selected entry, the cleanup state machine first requests a camera
move to that actor and waits for it. It then uses the same effect-task
lifecycle described for [commands `57` and `58`](#effect-task-commands-57-and-58-eur)
to run effect ID `0x169`. After that effect finishes, it ORs `0x0100` into
the unit halfword at `+0x28` and `0x00000005` into the actor word at `+0x30`.
It then calls `0802689C` with message ID `0x2F` and the unit's word at `+0x00`;
the helper stores the ID as `0x802F`. This review does not identify the text.

The message-state counter starts at zero. With no skip input it advances after
120 updates; once the incremented counter is greater than 15, a pressed A or B
sets it to 120. It then requests message closure and waits for the relevant
UI helper to report completion. The next step calls `0809D2C4` and then
`0809CCD8` for the actor. The latter releases associated resources and calls
`080071D4` to free the actor object. The loop continues with the next selected
entry; with no selected entries the cleanup reports completion without this
per-actor sequence. This does not by itself prove a permanent deletion of the
unit record or the outcome of an edited event.

The authenticated EUR relative script archive contains 105 physical opcode
`60` instructions in 53 programs. This count does not establish actual
execution and excludes other script sources.

`dref2-script60-discovery-4b595io7` and `dref2-script60-support-p0gnsh0_`
retain decoded EUR instruction windows. Independent
`dref2-script60-proof-3fv9q1bg` pins the selected code and calls and models
49 filter cases, 40 flag-write cases, 610 message-counter cases, four script
wake cases and one complete selected-actor path. Actor, allocator, effect,
camera and UI helpers are stubs in that model. No guest code or gameplay ran;
actual actor-list contents, message text, visuals, timing, event reachability,
edited events, regional equivalence, Windows and devices remain unverified.

## Battle event commands 4E through 52 (EUR)

The five commands keep their published names and byte layouts. The script
loop at `081265CC` adds the instruction length to the offset after the handler
returns. It reads another command immediately on `0x110`. A wait therefore
resumes **after** the command that requested it.

### Load battle units (4E)

`081272C0` reads two [battle numbers](rom_data_maps.md#battle-header-fields).
With zero at `02002172`, `081291F8` walks the primary header's 48-byte unit
templates. With a nonzero second number, `081286D8` takes the count and
templates from the **second** header and the placement data from the
**first** (`02002170`). It draws indices from the first header's `+0x0D`
count, records them in a 16-bit mask and retries a previously used index.
The pairs at the pointer in `+0x14` supply unit bytes `+0xF6/+0xF7`. In
this path a second encounter requiring more positions than the available
indices can exhaust the choices. No failure exit appears in the retry loop.

Both paths search the 12 slots at `02002FC4` with stride `0x108`. A full
list advances the destination to the address just past slot 12 before
`080CCF9C` is called. The search alone offers no capacity guarantee for
edited events. No overflow or hang has been observed in play.

When game byte 13 (`0200203D`) equals 1, the loader passes the list and 12
to `080CA1A0` and stores its result through `08125918`. The handler checks
the byte again and returns `0x11A` for 1. In that state, with a script context,
the dispatcher keeps waiting while the low byte from `080CAE0C` is nonzero.
On zero it calls `080CAEA0` with the saved handle, calls `0812880C` to
populate actors and resumes at `0x100`. The ordinary loader calls `0812880C`
directly and the handler returns `0x110` when the byte is still different from 1.

### Select actors (4F)

The handler at `08127304` gathers the current actor list. The first operand
selects actors by the halfword at unit `+0x28`. These tests can overlap.

| `value` | Selection on a valid unit |
|---|---|
| 0 | All three bits `0x8000`, `0x2000` and `0x1000` clear |
| 1 | Bit `0x8000` set |
| 2 | Bit `0x2000` set |
| 3–255 | No group filter in either branch |

With any nonzero `on`, `081282D8` calls `0809BA84(actor, 10, signed byte at actor +0x1F, 0)`
for each match. With zero, `08128374` calls `0809DC88(actor, 2, 0)` only
when the group matches **and** all of the following hold.

- Current HP exceeds `floor(max HP / 10)`. Equality fails.
- Unit masks `+0xE8 & 0x40`, `+0xEA & 0x80`, `+0xE9 & 0x80` and `+0xEB & 4` are clear.
- Byte `+0x07` is outside 49, 50 and 69–71. Byte `+0x04` is outside 30 and 57–63.

Both branches return `0x110`. The zero path can skip actors selected by the
nonzero path, so toggling `on` does not guarantee restoration. The precise
visual action of each helper remains open.

### Mission or clan name (50)

`08127324` starts the display task at `0812BBCC` through `0812C280`. The
task copies the operand to its byte `+0x06` and to `02002182`. It selects a
name through `080D2588` and passes it to `08015200`. The mode also selects
the presentation through `080D262C`.

| `value` | Name source | Physical uses |
|---|---|---:|
| 0 | Mission when halfword `02003C28` is nonzero, otherwise clan | 36 |
| 1 | Mission, including index zero | 18 |
| 2 | Clan regardless of the mission index | 5 |
| 3–255 | Same name-selection branch as 2 | 0 |

The mission path passes the halfword to `08016768`. The clan path uses the
scene index at `02003C2A`, follows scene byte 6 into the 27-byte parameter
table and passes its first byte to `08016828`. See the [localized name
tables](rom_data_text.md#usa-reference-text-tables-and-eur-selectors).
The clan path uses presentation index 6. The mission path uses the low byte
of field 2 plus 15, wrapped to a byte, unless field 1 equals 1, which selects
6. Both fields come from `080D1F30`.

The launcher clears script byte `+0x06` and returns `0x115`. With bit
`0x0400` of halfword `0200F424` clear, callback state `0x10C` writes 1 to
that script byte and sets the task state to 3. With the bit set, the callback
takes an earlier cleanup path. The dispatcher checks for exactly 1 with a
live context, clears the byte and resumes at `0x100`.

### Map-height display (51)

`08127338` calls `0809D978` with the current context and zero, setting
bit 0 of the word at context `+0x24`. It then calls `080ACDD0`. The display
object at `0200FFC8` is the same one that `080ACD5C` updates via `080AC8A4`
using the [cell height](rom_data_maps.md#live-terrain-and-display-state).

If bit 0 of display byte `+0x10` is clear, the display is left alone. Otherwise
the helper saves the old target pair at `+0x0C/+0x0E` and sets a new target
at `+0x08/+0x0A`. It chooses `(192, −32)` for a signed current Y of 4 or
less and `(192, 160)` above 4. It writes 5 to `+0x10`. When the update finds
the object at either target in that mode, it clears the display byte. The
command returns `0x110` immediately. The separate context bit's other
consumers remain open.

### Roster reset (52)

`08127350` clears byte `02002184`, runs `0802EBFC` and `0802EAEC` in order,
then calls `080D6A3C` and `0809E068`. It returns `0x110`.

- The first two routines process occupied entries in the 24-slot roster
  and the 12-slot battle list. The first runs only if game bit ID `0x40`
  is set. It clears flags including `0x0020` and `0x0040` at unit `+0x28`.
  The second has a branch requiring `0x0020` and `0x0008` on a roster entry.
  That branch calls `080CEF08` and sets game bit `0x5AC`. The earlier
  pass can therefore prevent this call.
- `080D6A3C` counts nonzero unit type bytes at `+0x04` in the 24 slots and
  sets bit ID `0x5A7` for five or fewer, clearing it for six or more.
- `0809E068` processes **all 24 slots**, including empty ones, starting at
  `02000080` with stride `0x108`. It copies max HP and MP (`+0x1A/+0x1E`)
  to current HP and MP (`+0x18/+0x1C`), zeros halfwords `+0xD0/+0xD4`,
  then calls the IWRAM routine via `08370EB0` on `+0xE8` with 8 and
  `+0xD8` with 16. The final pass does not refill the 12-slot battle list.

### Evidence for commands 4E through 52

The EUR archive contains 268 physical instructions across 131 programs.
`4E` and `50` each occur in 55 programs, 53 in common. All 54 programs
containing `52` have a preceding `51` in physical order, never immediately
adjacent. Jumps and multiple tasks can change execution order.

Local `dref2-script51-*` units retain the decoded EUR windows and their
hashes. The context census is `z341wd_y`. Synthetic Thumb models
`q_aaktti`, `kzlohg_9` and `lg24ff2t` check the selections, waits,
display targets and roster writes. The models substitute inputs or stubs
for actor lists, battle construction, polling services, allocation, name
lookup endpoints, mission fields, rendering, equipment and the IWRAM call.
Live actors, actual UI and timing, edited events, gameplay, other regions,
Windows and devices remain unverified.

## Question results and branches 6E and 71 (EUR)

Use `command_71` to jump when the stored choice is zero. The published
name `if_answer` belongs to a different condition. Both command names and
their `label` arguments stay unchanged.

| Opcode | EUR handler | Condition for the jump |
|---|---|---|
| `6E` (`if_answer`) | `081277EC` | Game byte 13 at `0200203D` equals 1. [Command 4E](#load-battle-units-4e) also tests this byte. |
| `71` (`command_71`) | `08127818` | Game byte 19 at `02002043` equals 0. The value comes through `080134D8`. |

Each handler adds the little-endian displacement to the script offset
only when its condition holds, then returns `0x110`. The interpreter adds
three for the instruction itself, so the label is relative to the end of
the instruction. The additions wrap at 16 bits.

`ask` (`12`, handler `081268F8`) passes the low seven bits as the text
number. A set high bit selects mode 1 and a clear high bit selects mode 2.
`08129F6C` starts callback `08129B38` and the script waits in `0x115`.
Callback state `0x101` polls the dialogue routine `0801194C`. In dialogue
state 9, once the delay has expired, the input path at `08011B50` works
as follows.

- A stores the selection byte at dialogue offset `+0x41` in game byte 19.
  A takes precedence if A and B are pressed together.
- B stores `0xFF` in both places. That makes `71` fall through.
- Otherwise a directional repeat toggles the low bit of the local choice.
  Byte `+0x42` selects the axis, zero for horizontal and nonzero for vertical.
  Changing the local selection alone leaves the stored result unchanged.

Callback state `0x103` signals the waiting script via context byte `+0x06`.
The result byte is separate. Neither branch checks which dialogue wrote
it, and zero alone does not establish a particular answer such as “yes”.

In the EUR archive, the only `71` is instruction 110 (zero-based) in bank
1, slot 5. It follows `ask` directly. A zero result jumps forward 29 bytes
to instruction 122, while a nonzero result continues at 111. Both destinations
begin with `wait`. None of the 12 physical `ask` instructions is immediately
followed by any of the 53 occurrences of `6E`.

Local `dref2-script71-*` evidence includes the order check `021y62o4` and
Thumb model `bg4z0z9s`. The model checks separate callback states and uses
stubs for allocation, sound and UI refresh. The initial selection, other
possible writers, actual dialogue flow and the visible results of edited
events remain unverified.

## Background images 62 and 63 (EUR)

`command_62` takes four little-endian 16-bit values in an event file.
The task reads **six fields** from the eight argument bytes. Offsets below
include the opcode at offset zero. Times are counts of task updates.

| Published argument | Byte offsets | Meaning | Values in the EUR archive |
|---|---|---|---|
| `value_1` | 1–2 | Delay before fading in, minimum 2 | 0, 60, 70, 90, 100 |
| `value_2` low byte | 3 | Fade-in steps | 60, 70 |
| `value_2` high byte | 4 | Background image index | 0–24 |
| `value_3` | 5–6 | Hold time before fading out, minimum 2 | 200, 210, 220, 230, 250 |
| `value_4` low byte | 7 | Fade-out steps | 60, 80 |
| `value_4` high byte | 8 | Nonzero makes the script wait for this task | 1 |

For example, index 3 with a 60-step fade-in gives `value_2 = 3 × 256 + 60 = 828`.
A 60-step fade-out with a wait gives `value_4 = 256 + 60 = 316`. Changing
that argument to 60 also turns off the wait. Keep the index within 0–24.
The callback computes `083AD318 + 12 × index` without checking the end of
the [25-row graphics directory](rom_data_graphics.md#e605-european-background-effect-graphics-bank).

The handler at `08127550` calls `08130108`, which passes the instruction
pointer and script context to task `0812F970`. For a nonzero wait byte the
launcher clears context byte `+0x06` and the handler returns `0x115`.
Otherwise the task still starts and the script continues immediately via
`0x110`. All 50 physical uses in this archive request a wait.

1. State `0x100` queues four tile transfers. State `0x101` decrements the
   first delay, queues the tilemap at 1 and starts the fade at 0.
2. State `0x102` steps the blend from 0 to 16. The two coefficients at
   `0300098C` and `0300098D` receive the current value and 16 minus it.
   State `0x103` counts down the hold time and prepares the reverse fade.
3. **Image 24 waits for a new A press** in state `0x105` before entering
   the reverse fade at `0x104`. Other images enter `0x104` directly.
   This input check depends on the image index, independently of whether
   the event script waits. A zero step count initializes the interpolator
   at its endpoint and skips the coefficient-writing loop for that fade.
4. State `0x106` requests a zero fill of 640 halfwords, restores the saved
   display halfword and four blend bytes, and writes 1 to script byte
   `+0x06` only if a wait was requested. The task then enters state 3.

`command_63` calls `0812945C`. It zeroes the halfwords pointed to by
`03000E84` and `03000E88` and the halfword at `03003922`. It requests a
16-halfword fill with `0x1111` at the base from `03000E90` plus `0x7FE0`
and queues a 1,024-halfword fill with `0x63FF` at the destination from
`03000E94`. Its return code `0x114` uses the existing script halfword at
`+0x04`. The command does not set a duration. With a live script context,
the next poll resumes on zero or after decrementing 1 to zero. Larger
counts need further polls.

In bank 34 slot 3 and bank 53 slot 1, `63` occurs five instruction positions
before the first `62`. Each program contains all 25 image indices once in
ascending physical order. These are stored instructions. Whether a scene
reaches every image and how the changes appear on screen remain open.

Local `dref2-script62-*` units retain the handler and callback traces,
the physical directory join (`t6klwzir`) and synthetic state checks
(`4ou1x9rv`). The model stubs allocation, palette and display copying,
CpuSet and transfer services. It follows only in-range graphic descriptors.
No gameplay, edited events or other regions were tested.

## Sprite mode and alpha commands 0A and 0B (EUR)

The published name `mosaic` can mislead. The two arguments `from` and
`to` are **both targets**. They control the first and second alpha
coefficients respectively. The task reads the starting values from the
[display shadow](rom_data_graphics.md#blend-program-producer-inventory).
For example, after `blend_on` sets the pair to (16, 0), this instruction
moves it to (0, 16) over 30 updates.

```json
{"do":"mosaic","from":0,"to":16,"time":30}
```

### Actor selection and sprite mode

`081267B8` passes the `unit` byte to `081290EC`. Selectors 0–127 use the
unit lookup, 128–254 use the script registry path, and 255 searches the
24 roster slots for the first unit with flag `0x0400`. The resulting
unit pointer goes to the actor lookup at `0809CC78`. The handler assumes
a valid actor and first instance. It calls the setter for the instance
at actor `+0x54`, then also for `+0x58` if that pointer is nonzero.

The [OBJ callback](rom_data_obj.md#e217-european-battle-obj-support-fields)
at `08397F98` points to Thumb code at `03006B54`. Its ROM source at
`08D97514` stores the entire `value` byte at instance `+0x17` and zeros
bytes `+0x18..+0x1A` and halfword `+0x1C` for these calls.
On the direct render path with a list at `+0x154` and zero at `+0x150`,
`08092436` forwards `+0x17` to the draw routine via `08397F90`. Its
original code at `08D97132` inserts the low two bits into OBJ attribute
0 bits 10–11. The adjacent writes clear bits 12 and 13 with the supplied
zeroes. These are separate fields for mosaic and color depth. The handler
returns `0x110` without waiting. The visible result also depends on the
active layers, object and blend settings.

### Two alpha targets

The `0B` handler at `08126814` starts callback `0812A574` via `0812A6FC`
and returns `0x115`. State 0 creates two interpolators using the bytes
at `0300098C` and `0300098D` as starting values and the first and second
operands as independent endpoints. Both use the third byte as the step
count. State `0x100` advances both and writes their low bytes back to
the shadow of `BLDALPHA`. For zero steps, initialization selects the
endpoints and the first update writes them. Once both are done the task
enters `0x102`, writes 1 to script byte `+0x06` on that callback and
sets its own state to 3. The launcher does not itself clear that byte.

All nine physical programs containing `0A` also contain `0B`, `blend_on`
and `blend_off`. The 33 sprite calls use mode 1 28 times and mode 0 five
times. The 38 alpha commands target (0, 16) or (16, 0). The hardware
coefficients remain independent even though these pairs sum to 16.

Local `dref2-script0a-*` evidence includes the census `aisphyic` and
model `090lo__3`. The model uses the original copied-code source, separate
draw stages, synthetic objects and stubbed lookup and task services.
Mutated IWRAM, alternate render paths, missing actors, on-screen output,
edited events and gameplay remain unverified.

## Task control and placement (EUR)

### Stop numbered tasks (05)

Use `wait_tasks` (`04`) to wait for completion. Use `command_05` to
request removal. Handler `081266FC` calls `081293A8`, which visits slots
0–15 at `[020159D4] + 0x14 + 4 × slot`. For each nonzero handle it calls
`081256C8`, passing the manager and handle to `08005908`, then zeros the
slot via `08125830`. The handler returns `0x110`. This loop only covers the
numbered slots. Removal of an arbitrary unnumbered task is unproved.

### Choose a cell and facing (33)

The eight bytes divide into two selectors and three ordered pairs.

| Published fields | Reader at `08128F68` |
|---|---|
| `value_1` | Unit to place |
| `value_2` | Unit to face, using the [actor selector rules](#actor-selection-and-sprite-mode) |
| `value_3`, `value_4` | First candidate x, y |
| `value_5`, `value_6` | Second candidate x, y |
| `value_7`, `value_8` | Third candidate x, y |

Handler `08126D34` probes the cells in order. `0809CD5C` uses callback
`0809E2C8` to compare signed input bytes with the unit's cell at
`+0xF6/+0xF7`. The first probe without a matching actor wins. Three
matches leave the initialized pair **(0, 0)**. This test alone gives no
terrain or map-boundary guarantee.

If the reference actor exists, `081285F0` derives facing from the selected
cell and the reference cell. Otherwise the direction is zero. `08127DC4`
receives the unit selector, raw cell bytes, direction and extra arguments
`0, 0, 2`. The caller sets bit 0 in the returned actor word at `+0x30`
and continues immediately.

### Primary battle units (4A)

`08127160` uses the primary battle number at `02002170` even with a
nonzero secondary number. `0809A534` passes the corresponding
[battle header](rom_data_maps.md#battle-header-fields), destination
`02002FC4` and limit 12 to `080CE18C`. The source uses its own 48-byte
templates. [Command 4E](#load-battle-units-4e) has a separate path that
can mix two encounters.

The limit caps the number of templates processed. The inner scan at
`080CE1BC` advances by `0x108` while slot byte `+4` is nonzero, without
a separate end check. With twelve occupied slots and a synthetic empty
slot just beyond them, the first copy would target `02003C24`. The model
stopped at that call. Check free capacity before introducing a load.

After loading, the caller visits all twelve slots, including previously
occupied ones. For each occupied slot it calls `08095B5C` and copies the
associated unit's x and y from `+0xF6/+0xF7` to `+0xF9/+0xFA`. It
returns `0x110`. The sole original instruction follows scene setup `48`.

## Scene effects and link state (EUR)

### Particle modes (54)

`081273F0` writes `value` to game byte `0x35` at `02002065` and to
the requested mode at `[020101F0] + 0x1CA`. It returns immediately.
The current mode is a separate byte at `+0x1C8`. `080C0680` accepts
requests 1 and 2 when idle. Request 0 lets the effect end.

| Mode | Motion of an active particle in the update routine |
|---|---|
| 1 | `080C03B4` adds velocity to position, then subtracts 12 from horizontal velocity and adds 23 to vertical velocity. |
| 2 | `080C04F8` changes horizontal velocity by ±12, reversing the increment near ±512, and adds 2 to vertical velocity before moving. |

The values are in internal units. The draw loop at `080C0954` shifts both
coordinates right by eight. When the request changes, the old mode stops
adding particles. Once every entry in the list at `+0x1C0` has zero at
`+0x11`, the routine clears the 536-byte object and restores the requested
byte. A later update can start the new mode. The visible motifs of the two
effects still need confirmation.

### Screen shake (55 and 56)

The four bytes passed by `0812740C` to `0801EF24` have independent roles.

| Field | Role |
|---|---|
| `value_1` | 1 horizontal, 2 vertical, 3 both. Other values select neither axis. |
| `value_2` | Amplitude. Zero disables the selected axis in the update loop. |
| `value_3` | Updates before each sign change. An initial zero wraps to 255 on the first decrement. |
| `value_4` | Random variation. Zero skips the random draw. |

`0801EFF8` counts down each enabled axis separately. On expiry it starts
with negative amplitude, alternates sign on successive expiries and
reloads the interval. For nonzero variation `r`, the offset also includes
the remainder of the random draw divided by `2r + 1`, minus `r`.
The original random helper at `08002868` returns bits 16–30 of its
updated seed. The offsets at `02008164/66` feed the scroll writes
through `0800356C` and `080035BC` at `0801AE54/60`.

Both original starts affect both axes, with amplitude/interval pairs
1/6 and 2/10 and variation 1. `08127428` calls `0801EF90(3)` to disable
both, clear bit `0x400` and set `0x200` at `02007F6C`. Both commands
return `0x110`.

### Sprite animation and hold time (5C)

`081274B4` launches a 176-byte task through `0812F3F4` and returns
`0x110`. The little-endian operand becomes the hold counter at task
payload `+6`. Callback `0812F21C` selects a palette using the low two
bits of `02002FC2`, queues four transfers starting at `06013C00` and
initializes animation 0 with tables `084166C4` and `0841154C`.

In state `0x103`, the counter decreases **only when the updated animation
index equals the entry count minus one**. The original eight-entry
sequence reaches its final index on update 77. That update already
counts toward the hold. With the sole original operand, 100, update 176
selects state `0x104`. The next callback ends the task. Zero wraps to
65,535 on the first qualifying decrement. These counts describe updates
within one state. Scheduler timing and the picture shown remain unverified.

### Judge placement and entrance (5D and 5E)

`081274CC` stores `value_1` and `value_2` as x and y at `02002176/77`
and returns immediately. **Writing this pair leaves flag `0x253`
unchanged.** All nine original uses have `set_flag` (`1A`) for `0x253`
with value 1 immediately before them in physical order. The common
[scene setup](#scene-setup-command-48-eur) clears that flag.

The judge coordinate readers `080CBE4C` and `080CBE88` use the stored
bytes when the flag is set. Otherwise they use the pair pointed to by
primary header `+0x1C`. Of the 442 one-based headers, 322 supply that
pointer. Among the 120 with no pointer, 49 have a nonzero judge selector.
These counts alone cannot show whether a particular scene needs an override.

`081274E8` launches callback `0812F62C` and waits in `0x115`.

1. The callback keeps the last actor whose unit has bit `0x1000` at
   `+0x28`. Reusing an actor skips the coordinate lookup.
2. With no match, it takes primary header byte `+0x21` as a one-based
   index into the four 48-byte templates of battle 29. It initializes
   a free slot, sets the judge bit, clears facing and writes the selected
   cell at `+0xF6/+0xF7` before creating the actor.
3. The entrance changes blending and sprite mode, offsets actor halfword
   `+0x0A` by 80 and moves it back toward the saved value. State `0x105`
   sets script byte `+6` to 1 and ends the task.

The creation path assumes a valid template, coordinates and free slot.
It subtracts one even for selector zero. When all twelve slots are occupied,
`080CBCFC` returns zero and the code reaches `080CCF9C` with that destination.
Real reachability of these conditions is unverified.

### Actor effect (5F)

`081274F8` takes one [actor selector](#actor-selection-and-sprite-mode)
and starts callback `0812F414` via `0812F908`. The three original selectors
are 128, 13 and 91. The callback resolves the actor via `081290EC`, opens
effect `0x15B` and waits for readiness. In state `0x102` it toggles bit 0
of actor word `+0x30` for 32 updates. At indices 0, 10 and 20 it passes
the actor's three coordinates and values 6, 5 and 4 respectively to
`080E6710`. It leaves bit 0 set, waits for the effect, releases it and
signals completion through script byte `+6`. Both `5E` and `5F` clear
this byte at launch and return `0x115`. The update assumes a valid
actor. The visible result and later actor state are unverified.

### Link state and delay (61)

`0812751C` reads [game byte 13](rom_data_gameplay.md#job-ability-and-mission-field-names),
also used by [branch 6E](#question-results-and-branches-6e-and-71-eur).
Values other than 1 return `0x110` immediately. For 1 it clears the byte,
writes 16 to script halfword `+4`, sets bit `0x40` at `020157E6` via
`080CACC0` and returns `0x11B`. The dispatcher at `08125C4E` counts
down to zero, calls the serial reset routine at `08004CA4` on the 16th
update and resumes at `0x100`. A live link session remains untested.

## Event command coverage and open questions

The [command table](#commands-by-name) gives a role or an observed no-op
for every opcode from `00` through `72`. These eleven entries account
for 39 physical instructions in the EUR relative archive.

| Opcode | Instructions | Programs |
|---|---:|---:|
| `5D` | 9 | 7 |
| `05` | 8 | 8 |
| `54` | 7 | 4 |
| `61` | 4 | 4 |
| `5F` | 3 | 3 |
| `55` | 2 | 1 |
| `5E` | 2 | 2 |
| `33` | 1 | 1 |
| `4A` | 1 | 1 |
| `56` | 1 | 1 |
| `5C` | 1 | 1 |

The original inventory `dref2-script-gaps-census-kw39djut` used a fixed
list that omitted `71`. The follow-up `dref2-script71-audit-qz0mue6p`
checked all 115 command names and argument lists in this guide against
`event_assets.rs`, compared their widths with the EUR directory, and
counted all 35,048 instructions. Five opcodes have no physical occurrence
in these 207 programs (`14`, `1B`, `3B`, `3C`, `6B`). Physical order
does not establish execution across branches or tasks.

Local `dref2-scripttail-*` evidence includes the physical census
`q0vf_6uy`, the flag neighbors in `p8erzeiq` and the one-based header
review in `xomiv2om`. Use the latter for header totals. The exploratory
scan included index zero and omitted 442. Models `lyvs65bl`, `yr3q7bd5`,
`xomiv2om` and `0x5bx6i5` check selected EUR Thumb paths with synthetic
memory. They substitute external services including task scheduling,
actor lookup and creation, template copies, random draws, rendering and
serial reset. Timing uses the original animation initializer and update
routine. Live display, edited events, gameplay, other regions and devices
remain unverified.
