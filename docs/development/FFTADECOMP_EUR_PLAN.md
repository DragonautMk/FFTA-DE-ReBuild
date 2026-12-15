# Using fftadecomp to improve FFTARecomp

**DREF2 · Started on 2026-12-12 · Adapter and static pilot complete.**

Use the USA decompilation to find the EUR code that reads a mod field, explain
what it does and test that explanation. The first useful result for mod authors
is a review of ability fields before the public schema freezes. A later engine
trial can use the same evidence to check one independently written Rust rule.

## What can proceed alongside the asset pipeline

| Work | Owner and boundary | When to coordinate |
|---|---|---|
| Mapping and evidence | DREF2 owns this plan, a new `scripts/fftadecomp_reference.py`, its synthetic tests and private reports. Import the [existing mapper](../../scripts/decomp_reference_map.py) without changing its CLI or output. | Work independently. If a shared helper needs a change, isolate that proposal and continue with the other cases. |
| Mod formats and game integration | Claude owns [ASSET-PIPELINE](ASSET_PIPELINE_TODO.md), including battle and record assets, pack building, mod loading, the UI, [format reference](../asset_pack.md) and [author guide](../modding.md). Read these at a recorded revision. | Raise a field that could mislead authors before AP-7 freezes it. Agree on one editor before changing any shared file. |
| Native gameplay | A separate [engine milestone](ENGINE_REBUILD_TODO.md) owns production rules, dispatch and fallback. | Select a rule and its validation scope before any runtime work. |

At each start, read the [handoff](TASK_HANDOFF.md), check Git status and inspect
the relevant diff. Recheck the field against the latest asset revision before
handing it over. If Claude has already resolved it, link the decision and skip
the duplicate edit. A pending format decision blocks only that integration.
Publish shared records through the [memory workflow](MEMORY_WORKFLOW.md#coordinated-memory-publication).
Keep `stage/assets`, shared builds, Wine and active validation units untouched.

## First finding for the asset owner

At FFTARecomp `050c5f90`, [the ability schema](../../crates/gba-core/src/rom_data/record_assets.rs)
exposes byte `+0x18` as `ai_condition`. The [format guide](../asset_pack.md#change-a-job-ability-or-mission)
groups it with AI settings. Existing [EUR observations](../rom_data_gameplay.md#the-list-is-the-post-action-banner-queue)
show that it selects a possible **post-action announcement**. The outcome of
the action determines whether the message appears.

The current asset work names this field `announcement`. The
[field review](FFTADECOMP_FIELD_REVIEW.md) records the existing EUR evidence
and a compatibility concern for the earlier `ai_condition` key. The asset
owner can resolve that concern without changing this mapper. This is existing
EUR evidence. It does not count as a discovery by DREF2.

## DREF2-01. Read the second reference offline

The [first reference](DECOMP_REFERENCE_TODO.md) is charlie-troy/ffta-decomp.
Its 207 mapped Thumb entries remain a comparison set. The second reference,
[shubshub/fftadecomp at fba878c4](https://github.com/shubshub/fftadecomp/blob/fba878c400e86de1d12a0ceb5c58e904fa79cad8/README.md),
reports 5,308 matches among 5,600 indexed functions starting below `0x08150000`
on USA/Australia AFXE. Keep late-ROM spans separate. These counts describe the
upstream build only.

- [x] Read a pinned source snapshot outside this repository in read-only mode. Record its
  full commit and the tool revision. No reuse license was identified during
  planning. Keep external source, text, reports and game bytes out of this tree.
  Write independent tests with invented inputs. No upstream build is needed.
- [x] The current mapper expects `data/functions.json`. Build a separate reader
  for the [function index](https://github.com/shubshub/fftadecomp/blob/fba878c400e86de1d12a0ceb5c58e904fa79cad8/symbols/functions.txt).
  Treat each row as a candidate. Join its start to `docs/match/<address>.md`. Require
  a complete match and a verified extent before admitting a USA function. Track
  discrepancies between index and report, including literal pools. Isolate
  partial reports, conflicting spans, unsupported instruction modes and invalid
  ranges. Never infer size from the next start.
- [x] Test malformed input, missing and partial reports, duplicate starts,
  overlapping spans, incorrect ROM identity, ambiguous matches and disagreeing
  callers. Check that the report is deterministic and contains no payloads.
  Run the [existing synthetic tests](../../scripts/tests/test_decomp_reference_map.py)
  and the new `scripts/tests/test_fftadecomp_reference.py` without a reference
  checkout or real ROMs.

**Exit** — One offline adapter passes both suites. The original mapper and its
existing reports remain unchanged. [Reader and validation](FFTADECOMP_REFERENCE.md).

## DREF2-02. Check 20 functions before scaling up

Only start the ROM comparison when that work is selected. Verify the private USA
image against the pinned AFXE SHA-1 and the EUR image against `rom_sha256` in
[the EUR seed file](rom-coverage/code-seeds.json). Check each admitted report's
claimed match against the corresponding USA bytes locally. Stop on a wrong
image and quarantine any inconsistent entry.

- [x] Freeze the sample before inspecting EUR results. Use the two controls below,
  six short routines, six routines with calls or literal loads and six harder
  cases with repeated bodies or branches through tables. [Selection and method](FFTADECOMP_REFERENCE.md#pilot-selection).
- [x] Keep unresolved cases in the denominator when reviewing the sample.
- [x] Search for a unique aligned exact match, then mask relocatable calls and
  literal words, then compare independent caller sites. Record candidate counts,
  bytes compared and caller agreement. Conflicting votes stay unresolved.
  A caller can identify an entry even when the EUR body or length differs.
  Verify EUR boundaries independently before assigning an extent.
- [x] Compare the results with prior mappings and documented EUR readers after
  matching. Never feed an expected address into the search. Check every proposed
  unique result against EUR control flow or a known caller. Record false matches,
  ambiguities and misses. [Results and limits](FFTADECOMP_REFERENCE.md#pilot-comparison).
- [x] Record review time by group for the next selected batch. The pilot did
  not record it; the later [callback-callee batch](FFTADECOMP_REFERENCE.md#callback-callee-batch)
  records its wall-clock review interval without rerunning the pilot.

| Control from the pinned USA reports | Expected result from existing EUR evidence |
|---|---|
| [`080A780C`](https://github.com/shubshub/fftadecomp/blob/fba878c400e86de1d12a0ceb5c58e904fa79cad8/docs/match/080A780C.md) | [`080AAF2C`](../rom_data_gameplay.md#the-condition-function-at-runtime) handles announcements. Its dispatch table has 53 cases in EUR and 19 in USA. Reject a claim of identical behavior. |
| [`080C2940`](https://github.com/shubshub/fftadecomp/blob/fba878c400e86de1d12a0ceb5c58e904fa79cad8/docs/match/080C2940.md) | [`080C61D8`](../rom_data_gameplay.md#where-priority-100-comes-from) assigns priority 100 to selected candidates. Its different address shift rules out a global relocation offset. |

**Decision** — Expand only if both controls are accounted for, no reviewed false
match remains accepted and the sample identifies a useful lead beyond the first
reference. Otherwise record the failing case and narrow the next check to it.
Manual identifications stay separate from automated results.

## DREF2-03. Measure what the new reference adds

The [callback-callee](FFTADECOMP_REFERENCE.md#callback-callee-batch) and
[targeting-helper](FFTADECOMP_REFERENCE.md#targeting-helper-callee-batch)
batches are recorded; the broader map and coverage comparison remain open.

- [ ] Map eligible functions in batches. Keep a versioned private `eur-map.json`
  under `stage/decomp-reference/shubshub/<revision>/`. Retain the mapper's
  status (`unique`, `multiple`, `none`) and method (`exact`, `masked`, `call`).
  Track meaning separately (unknown, EUR reader verified, observed in play).
  Include both image hashes, reference and mapper revisions, addresses,
  extent evidence and rejection reasons.
- [ ] Report admitted and excluded counts, unique EUR starts, overlapping ranges
  and newly identified readers relative to the first map. Count each byte once.
  Compare with [existing coverage](ROM_COVERAGE.md#reference-derived-code-opt-in-layer)
  separately. Leave committed seeds, public ByteMatch numbers, translation hints
  and runtime defaults unchanged.
- [ ] Prioritize readers of open AP-6 fields. Stop broad mapping if it yields
  only duplicates. Preserve a list of unresolved cases and the missing evidence
  for each. Publish only independently established EUR findings.

## DREF2-04. Deliver one useful field review

- [ ] Start with ability `targeting_mode` values 5–7. EUR reads and three
  consumers are documented in the [targeting reference](../rom_data_targeting.md).
  Determine which targets each permits and whether `horizontal_area` or
  `vertical_area` changes the result. Follow the EUR reader to an accepted and
  a rejected target. Keep the numeric values while those observations are missing.
- [ ] Next consider movement across terrain, then the [unexplained job and
  mission bits](../asset_pack.md#not-exported). For each question, check whether
  the current asset owner already has stronger evidence before starting.
- [ ] Record findings in a separate `docs/development/FFTADECOMP_FIELD_REVIEW.md`
  when the first review is ready. Give the asset owner the revision, schema and
  key, observed values, EUR reader and branch, regional differences, supporting and contrary
  examples, proposed wording, compatibility impact and tests still needed.
  Distinguish a static inference from a replay observation. A documented unknown
  is preferable to a permanent name based on a guess.

**Exit** — The owner can decide whether to clarify a description, expose a
field or leave it raw. No code change or response from Claude is needed to
finish the review. Track any resulting implementation separately.

## Later integration and tests still to run

- [ ] **DREF2-05 · Asset owner.** If a change is selected, test the old sample
  mod, invalid values, an unchanged round trip and a single edited value. Check
  the intended effect in EUR and restore the baseline with the mod disabled.
  A published incompatible schema needs its converter in the same release.
- [ ] **DREF2-06 · Engine trial.** Use EUR evidence to specify just the final
  priority-100 assignment. Keep guest execution as the default.
  - [x] Implement the standalone Rust rule and cover one candidate, zeros,
    sign changes and the last candidate with synthetic inputs.
  - [x] Compare it with recorded before/after groups. The
    [comparison](../rom_data_gameplay.md#standalone-priority-rule-trial) covers
    captured records; omitted events and incomplete runs remain unknown.
  - [ ] Run it alongside guest code without writing game state and report the
    first differing field.
- [ ] **DREF2-07 · Runtime decision.** Only for a selected replacement, replay
  identical inputs and initial state using [RB-01 and RB-05](ENGINE_REBUILD_TODO.md).
  Check side effects, RNG order, guest clock, state, video and audio. Demonstrate
  that the selected rule runs with its guest fallback disabled. On divergence,
  restore guest dispatch and retain the failing case. This trial covers one
  rule, leaving the rest of the encounter open.

Real gameplay, Windows and device checks remain **pending**. Follow the
[validation protocol](ROM_DATA_VALIDATION.md#risk-based-validation-for-new-work)
for any selected run. This plan leaves suspended ROM, performance and replay
work in place. It requires no new extraction, scene search or benchmark.

## Effort estimate

For one developer, allow **1–2 working days** for the adapter and synthetic
tests, **1–3 days** for the pilot and first batch, **2–5 days** for field
reviews and **1–2 weeks** for a first native rule specification and comparison.
These are planning estimates. Revise them after the pilot using time per reviewed
function, unresolved cases and newly useful readers. Integration, physical tests
and a full EUR decompilation are outside these estimates.
