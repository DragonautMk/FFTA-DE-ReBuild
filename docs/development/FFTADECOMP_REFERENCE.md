# fftadecomp reference adapter

The [reference adapter](../../scripts/fftadecomp_reference.py) reads an external
USA function index and its match reports. It writes metadata for a later EUR
comparison. This is separate from the [first reference mapper](DECOMP_REFERENCE_TODO.md)
and follows the [DREF2 plan](FFTADECOMP_EUR_PLAN.md).

## Input and output

The reader joins each index row to its report, checks the reported address and
extent, and compares the report's original and compiled byte strings. It
excludes missing, incomplete, inconsistent or unsupported reports, duplicate
starts and overlapping verified extents. It writes addresses, sizes, hashes,
counts and rejection reasons. It does not write source text or game bytes.

The inspection records the reference commit supplied by the caller as
`revision_claimed`. The tool does not verify that commit. The index hash and
`indexed_reports_sha256` bind the inspected index and reports. The latter is
the SHA-256 of the index bytes followed by each indexed report's four-byte
address and report SHA-256, in index order.

Keep the reference snapshot and output private and outside tracked files. For a
local snapshot and a new output path, set `DECOMP_REF` and `INDEX_OUT`, then run:

```sh
python3 scripts/fftadecomp_reference.py inspect \
  --reference "$DECOMP_REF" \
  --revision fba878c400e86de1d12a0ceb5c58e904fa79cad8 \
  --output "$INDEX_OUT"
```

For a selected comparison, set `USA_ROM`, `EUR_ROM` and a new `MAP_OUT` path:

```sh
python3 scripts/fftadecomp_reference.py map \
  --reference "$DECOMP_REF" --index "$INDEX_OUT" \
  --usa "$USA_ROM" --eur "$EUR_ROM" \
  --selection docs/development/FFTADECOMP_PILOT.json --output "$MAP_OUT"
```

The second command rechecks the reference against the index, validates the USA
SHA-1 and the EUR SHA-256 from the committed seed file, and checks each selected
USA span against its report digest. It checks the frozen selection against that
index and refuses to overwrite an existing output. Use repeated `--address`
arguments to select entries independently. Neither command changes an input.

## Interpreting a location

The search tries exact bytes and then a conservative mask for Thumb calls and
in-span literal words. The PC-relative literal calculation includes the
function's address alignment. Weak masked searches remain unresolved. Candidate
counts stop at two, where two means at least two.

For unresolved functions, the reader records matching caller sites. It emits a
caller-based location only when at least two sites agree and no matched site
points elsewhere. It also lists individual caller targets and vote counts when
they do not meet that threshold. A caller-based location has no verified EUR
extent. Every location is a lead. Its boundaries, behavior and regional
differences still need independent EUR evidence.

## Inspected snapshot

On 2026-12-12, a source archive requested at commit
`fba878c400e86de1d12a0ceb5c58e904fa79cad8` had SHA-256
`c0dc70819bf330c7daa5b3a6716fd4554f9d323eb2e0c28271a8a2febe3fafb8`.
The extracted index and reports contained 7,054 index rows. The reader admitted
5,329 complete report extents and excluded 1,725 rows without a report. One of
the excluded rows also had an unsupported odd alignment. The snapshot had no
malformed index rows, unindexed reports or overlapping admitted extents.

The index is retained in validation unit `dref2-reference-audit-js1fluoo`.
The source archive has no Git metadata, so its claimed revision was not
independently verified by the tool. A report's byte comparison is the upstream
report's claim until checked against an authenticated USA image.

The synthetic unit `dref2-synthetic-d3ohw5_z` passed 21 tests across the new
and existing mappers. It covered reports with different headings, missing and
partial reports, duplicate and overlapping extents, wrong image identities,
exact and masked searches, caller disagreement, a changed reference and an
altered frozen selection. A subsequent source audit
(`dref2-reference-audit-tt3548s6`) reproduced the retained index hash.
Neither unit used a game image.

## Pilot selection

The [frozen sample](FFTADECOMP_PILOT.json) contains 20 USA addresses and the
hashes of their source reports and reported spans. It was selected using the
reference metadata without comparing either game image.

Use the 5,308 admitted entries below `08150000` and take the two controls from
the plan first. For each later group, rank available entries by SHA-256 of the
ASCII string `<revision>:<group>:<eight-digit USA address>`, in ascending
hexadecimal order. Skip addresses already selected. The groups are:

1. `short` takes six entries of 12–24 bytes.
2. `calls` takes six entries of 64–300 bytes whose verification marker contains
   `-calls-`.
3. `duplicate` takes three entries of at least 32 bytes whose reported byte hash
   appears at least twice among admitted entries. Use a different hash each time.
4. `switch` takes three entries of at least 100 bytes whose verification marker
   contains `-switch`.

The controls have existing EUR evidence. All 20 remain in the denominator of
the comparison below.

## Pilot comparison

The static comparison used the 20 frozen entries and authenticated both local
images. The USA SHA-1 was `4ac05441f4de70a4ec3dd932116346c61b8783d9`
and the EUR SHA-256 was
`8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632`.
All 20 USA spans matched their report digest. The table shows the locations.

| Result | Count | Interpretation |
|---|---:|---|
| Unique exact-byte location | 5 | The complete USA span occurs once at aligned EUR offsets |
| Unique masked location | 6 | One aligned EUR span matches the compared bytes |
| Unanimous caller location | 5 | At least two matching call sites agree |
| No unique location | 4 | Three missing, one with multiple exact candidates |

Both controls resolve to their previously documented EUR entries. The
announcement function at `080AAF2C` has a larger regional dispatch table, so
the location match does not establish identical behavior. The other control
is `080C61D8`. The prior charlie-troy map also independently located
`080CD9BC` at `080D1410`.

The [ARM/Thumb decoder](../../crates/armv4t/src/lib.rs) cross-check found
matching call-site contexts for 11 of the 16 unique locations
(`dref2-caller-review-ubf4v806`). Four further locations have corresponding
decoded control-flow prefixes, including internal branch targets and returns
where present (`dref2-control-flow-ps5qngfg`). For the remaining location,
USA `0804CAD0` and EUR `0804EA90`, corresponding PC-relative loads reference
the two function pointers. The checked load contexts agree on 12 of 12
unmasked bytes (`dref2-pool-review-9k_ld7wv`). This accounts for all 16
candidate locations. It does not prove that every decoded byte is reached.

The comparison exposes two useful links for later work.

- USA `08009A14` maps to the existing EUR script-key reader `08009AA0`.
  Three corresponding call-site contexts support the location. The reader's
  previously established role is recorded in the
  [script archive contract](../rom_data_scripts.md#relative-script-archive-and-event-key-source-contract).
- USA `0809F7F0` maps to EUR `080A2F08`. Its checked prefix calls EUR
  `080A18F8`, the previously observed [turn driver](../rom_data_gameplay.md#runtime-observation-of-the-unit-layout).

Among the four unresolved entries, `080895D0` has at least two exact
locations. `080241B4` and `08122160` each have one caller vote, below the
two-site threshold. `08014D44` has no accepted location. The report keeps
these separate from the 16 candidates. No reviewed candidate was found to
conflict with its corroborating evidence.

The metadata-only report is retained in `dref2-static-pilot-47j0umjb`.
Its SHA-256 is `5b92a68b2f051a63ace278cbf96cac40f9c4c2a0e7cd2ea1ee2897f356c48c1b`.
The pilot did not record review time by sample group. The next batch records
its interval below without repeating this comparison merely to recover timings.

These are static location checks. They do not prove complete function
boundaries, identical behavior, guest execution, native engine equivalence or
mod behavior. No gameplay, Windows or device test was run for this pilot.

## Callback-callee batch

A first DREF2-03 batch follows the USA callback at `080BEF28`, previously
located at EUR `080C27C0`. Before comparing this batch with EUR, the selection
took up to 20 distinct, eligible targets of Thumb BL-like pairs within the
authenticated USA callback span, excluding the earlier DREF2 selections and
ordering by first USA site. The first-reference map was checked afterward. Seven met those criteria. The initial scan may also see data; the
subsequent decoder checks establish instruction decoding at the selected
sites, not that every site is reached. The selection is retained in
`dref2-batch-selection-4269d2n3`.

The pinned source archive was recovered outside the repository and matched the
previously recorded SHA-256. Its inspected index reproduced the retained index
exactly (`dref2-batch-restore-local-sg79l6yx`). The archive has no Git metadata,
so this does not independently verify its claimed revision. Both ROM identities
and each selected USA report digest were checked by the existing mapper.

| USA start | EUR candidate | Method | Prior first-reference start |
|---|---|---|---|
| `080B4A1C` | `080B82A4` | masked | no match |
| `080B7EA0` | `080BB728` | exact | no match |
| `080BDA30` | `080C12C8` | masked | no match |
| `080BE074` | `080C190C` | masked | no match |
| `080BE3B8` | `080C1C50` | exact | no match |
| `080BE7AC` | `080C2044` | masked | no match |
| `0812F0D8` | `08132D60` | exact | same USA/EUR starts |

All seven produced unique candidate starts: three exact and four masked.
`dref2-batch-caller-review-l7rihf8d` independently decoded 14 corresponding
USA/EUR direct callsite pairs in the previously matched callback, and each
points to its proposed target. The first-reference comparison covered unique
function and named **starts**, not overlapping extents. It found one
duplicate and six starts absent from that earlier map. The target generator,
membership helper, initial filter and equipment-list wrapper were already
discussed in the [EUR targeting analysis](../rom_data_targeting.md); the
batch itself established no new reader behavior. A later independent EUR
analysis identifies the [position score](../rom_data_targeting.md#position-score-in-states-1-and-3)
at `080C1C50` and a [map check](../rom_data_targeting.md#map-check-before-position-scoring)
at `080C190C`. EUR `080C12C8` also has a documented
[candidate ordering](../rom_data_targeting.md#ordering-of-mode-0-positions);
the actual target outcome remains open.

The mapping command took 2.25 seconds. For the `callback_callee` group, the
interval from the mapper result file to the caller-review result file was
approximately 113.225 seconds by file timestamps, including the initial
callsite check, tooling and waiting. The narrower monotonic timer recorded
67.313 seconds after that initial check. Neither is hands-on effort. The
metadata-only partial map is retained privately
at `stage/decomp-reference/shubshub/fba878c400e86de1d12a0ceb5c58e904fa79cad8/eur-map.json`
(initial SHA-256 `c48516f218aae02c10209803da5a87e0993fea5f1900b52c5b7e73dc0f75914a`,
receipt `dref2-batch-version-ip13zv_f`). The later score review updates that
file's meaning status (SHA-256
`f43c093036a9bcf8195929eff583f878b795eff11892fb649587bc1dcdc01713`, receipt
`dref2-position-score-map-9b5q3mp2`). The map-check review updated it again
(SHA-256 `d9909b5e7aaf92041c0fefba2e5f6afcb4ebe07b75607bb7e1be779c521b7ab2`,
receipt `dref2-predicate-map-720fm1lr`). The ordering review updates the last
unknown meaning in this batch (SHA-256
`805b324a8d1bb4aa0e0832af03be8ac05fc94c8ef922372dd3e23482e551102c`, receipt
`dref2-candidate-order-map-o63_6jlu`). All seven now have a documented EUR
path, not necessarily a complete function meaning. At that checkpoint, the
map contained this batch only, with identities, methods, caller checks and
separate meaning status.

None of the seven EUR extents is verified by this batch, so it adds no
claimed byte coverage. Callsites may be unreachable and matching starts do
not prove identical regional behavior. No guest execution, gameplay, Windows
or device test was run.

## Targeting-helper callee batch

The next DREF2-03 batch selects direct-call candidates from four previously
matched USA helpers: `080B4A1C`, `080BE7AC`, `080BE074` and `080BE3B8`.
Before inspecting EUR candidates, `dref2-generator-batch-selection-yi1dinvz`
froze the first 20 distinct, eligible, previously unmapped targets found in
those authenticated USA spans, ordered by parent and first callsite. Nine
met the criteria. BL-like data can enter this initial selection; the review
below decodes the chosen sites but does not prove they are reachable.

The pinned archive was downloaded again and matched its previously recorded
SHA-256. `dref2-generator-batch-map-jowck5s4` extracted it only inside the
validation unit, rechecked the reference index and both image identities, and
removed the temporary copy after passing. All nine candidates had a unique EUR
start: four exact and five masked.

| USA start | EUR candidate | Method | Paired callsites | Existing EUR path description |
|---|---|---|---:|---|
| `080C92F0` | `080CCC48` | exact | 2 | [Job getter](../rom_data_maps.md#descriptor-fields-and-terrain-cells-in-play) |
| `080B7C2C` | `080BB4B4` | exact | 1 | Not yet reviewed |
| `0809D66C` | `080A0D84` | exact | 3 | Not yet reviewed |
| `080B479C` | `080B8024` | masked | 3 | [Line generator](../rom_data_targeting.md#area-checks-in-the-line-generator) |
| `080B48CC` | `080B8154` | masked | 1 | Not yet reviewed |
| `080B4678` | `080B7F00` | masked | 1 | [Shape `0x40` generators](../rom_data_targeting.md#shape-0x40-generators) |
| `080B44F8` | `080B7D80` | masked | 1 | [Shape `0x40` generators](../rom_data_targeting.md#shape-0x40-generators) |
| `080BE5F4` | `080C1E8C` | masked | 1 | [Candidate evaluation](../rom_data_targeting.md#per-candidate-evaluation-in-state-0) |
| `081493AC` | `0814CD70` | exact | 2 | [Movement-cost reader](../rom_data_targeting.md#movement-cost-behind-the-fallback) |

`dref2-generator-batch-review-kp_b44d6` independently decoded 15 paired
USA/EUR direct callsites in the matched parent functions; all point to the
proposed targets. None of these nine had a matching USA or EUR start among the
unique function and named starts in the first-reference map. That comparison
does not check overlapping ranges. Four EUR paths were already documented at
the batch checkpoint; the batch itself did not establish additional behavior.
The later shape review linked above documents two more EUR paths.

The mapping command took 2.292 seconds; automated caller review, including
decoder compilation and subprocesses, took 1.809 seconds. Neither timing is a
hands-on review estimate. The guarded private map update
`dref2-generator-batch-private-map-565z0ny7` has SHA-256
`d55e732fba421d1d7b3be83ebcbd93b1c468e2f1f554bb4682a788011cf852bc` at
that checkpoint. The guarded shape-review update
`dref2-area-diamond-private-map-08qah7o2` changes two meanings, producing
SHA-256 `0d0c6d37ea7d862aa3c120be49a098145eada8ce2eebda7031ff526e59a87de5`.
Across both batches the partial map contains 16 unique starts: 15 absent from
the first-reference start list and one previously matched, with 13 documented
EUR paths and three unknown meanings. None has a verified EUR extent, so no
new byte coverage is claimed. Actual target outcomes, guest execution,
gameplay, Windows and devices remain unverified.
