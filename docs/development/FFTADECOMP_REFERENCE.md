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
Review time was not recorded by sample group. A future batch should record it
without repeating this comparison merely to recover timings.

These are static location checks. They do not prove complete function
boundaries, identical behavior, guest execution, native engine equivalence or
mod behavior. No gameplay, Windows or device test was run for this pilot.
