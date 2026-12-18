# Original-code-first workflow for the FFTA rebuild

Use this workflow for Godot and headless-engine behavior that is intended to reproduce FFTA: battle rules and menus,
movement, facing, actions, event handling, game timing, audio and their original data readers. The user's chosen
direction is to recover and verify the original routines first, then port them, rather than infer a rule from a few
screens. Work in a small selected slice; a complete decompilation of the game is not a prerequisite.

Ordinary host-only work, such as a new editor, portable-file picker, controller binding or accessibility feature,
does not need an original GBA routine. When that input triggers an original game action, the action itself still
follows this workflow. An explicit later user instruction can change the scope or authorize a provisional result.

## 1. Select and pin the original

- Reconcile the request, [task handoff](TASK_HANDOFF.md), current diff, ownership and relevant existing evidence.
  Reuse valid accepted results; an open parent or a new conversation is not a reason to repeat them. Record the
  selected behavior, target region/revision, boundaries, expected deliverable, unknowns and next proof before a
  build or other expensive work, using the existing handoff protocol.
- Identify the entry point, callers, state-machine transitions and relevant callees. Map inputs, output and mutated
  state, including widths, signedness, overflow, RNG, data tables, timing, input edges, animations and save/restore
  where applicable. Distinguish a known instruction from an inferred name or meaning. Pin ROM, tool and reference
  identities; use read-only inputs and isolated scratch.
- Start with the project's [reference adapter](FFTADECOMP_REFERENCE.md),
  [EUR reference plan](FFTADECOMP_EUR_PLAN.md), [first mapper](DECOMP_REFERENCE_TODO.md) and existing comparison
  tools under `godot/tools/`. A unique masked or caller-based match is a locator, not a proof of function boundaries
  or behavioral identity. A USA match is not automatically an EUR match; verify the target region independently.

## 2. Establish source and matching evidence

For original-dependent behavior, first obtain source for the selected original functions, preferably matching C for
the target revision. Use an existing verified match if its provenance and assumptions still apply; otherwise carry out
or complete a targeted matching decompilation. A local matching claim requires the source, compiler/version/flags,
function extent and target address/relocations to be identified, and the compiled target code to be compared against
the corresponding original bytes. Record the result and failures. Rebuilding the whole game is not required for a
function-level claim, but preserve the caller/callee and data dependencies that its claim relies on.

The repository already has an independent [four-byte EUR C pilot](../../matching/eur_pilot.c), an ARM/objdiff
comparison in `scripts/bytematch_report.py` and [pilot setup instructions](ROM_COVERAGE.md#bytematch-eur-pilot).
Use these as a starting point for the next slice: identify or obtain the target-compatible compiler and flags, then
build an isolated comparison for the selected function with authenticated original bytes. The existing report
generator is fixed to the pilot and does **not** establish a match for the cancellation routine; extend or replace
the comparison for that boundary before claiming success. Do not assume the pilot's GCC version or flags are the
original compiler settings. Local tools and private inputs are prerequisites, not committed artifacts.

Report these evidence levels separately:

| Evidence | What it establishes | What it does not establish |
|---|---|---|
| Reference or upstream matching report | A reported source-to-binary match for its stated version | A local rebuild, or a match for another region |
| Locally checked original bytes | The compared original span matches a pinned digest or another span | That the reported C was rebuilt locally, or that masked bytes and callees are equivalent |
| Locally rebuilt matching C | The compiled function matches the declared original span under the recorded build conditions | The original authors' names or source text, the surrounding call graph, timing or a native port |
| Original-versus-port comparison | Agreement for the recorded inputs, outputs, side effects and execution domain | Unexercised branches, other versions, all gameplay or universal equivalence |

A reference report checked against a USA ROM plus an exact EUR byte match is stronger than an unverified locator,
but it is not itself a locally rebuilt EUR function. Preserve provenance and scope instead of relabeling it.
Function pointers, literal pools, relocations and calls must be checked in their target context. Data names, comments
and type interpretations remain hypotheses until justified by the original instructions or independent evidence.

Existing third-party decompilation snapshots with no identified reuse license are private reference inputs, not
project source: follow their existing [reference rules](DECOMP_REFERENCE_TODO.md#rules) and
[second-reference rules](FFTADECOMP_EUR_PLAN.md#dref2-01-read-the-second-reference-offline). Do not copy their source,
assembly, reports, ROM bytes or extracted assets into the project. ROMs, saves and snapshots stay private.

## 3. Port the verified routine

Choose the smallest coherent boundary, including the fields, callbacks and data readers the routine actually uses.
Translate the verified control flow and side effects into the game's existing Rust core, or use an explicitly selected
original-code execution boundary where appropriate. Preserve integer widths, signed operations, wraparound, order of
writes and RNG calls, and original quirks; document any mapping from GBA state to Godot presentation. Matching C
compiled for ARM/GBA is not automatically a correct native PC implementation: host pointers, hardware registers,
layout, timing and calling conventions require an adapter or an independent port.

Do not invent a missing original rule or present a UI observation as a source-derived implementation. If matching or
necessary dependencies are unavailable, continue the independent investigation or another authorized task and mark
that behavior partial. A user-requested temporary implementation must be labeled provisional and retain the exact
missing proof. Do not silently downgrade the user's matching-first requirement. Preserve previously accepted
features; do not relabel or redo them in bulk solely because this workflow was introduced.

## 4. Compare the original and the port

Build a reproducible differential check for the selected scope: same pinned reference, initial state, relevant input
sequence, random state and data, then compare the affected outputs and side effects. Include representative normal
cases, boundaries and branch/error paths relevant to the change; compare turn/input state, unit fields, facing, RNG,
events and timing where those affect behavior. Record the first mismatch and resolve it instead of adjusting an
expected value to the port. Test the actual Godot input/presentation path separately when it is part of the feature.

Keep private ROMs, snapshots, exports, screenshots and game data outside commits. Use `scripts/validation_unit.py`
with protected inputs, bounded scratch and explicit results; see [agent quickstart](AGENT_QUICKSTART.md). Reuse
`ffta_call` and the relevant `godot/tools/compare_*.py` tools when they cover the selected question. Do not treat
synthetic-only tests, a single replay, a function-byte match or a screenshot as proof of all supported behavior.

## 5. Record the result and the limits

In the relevant feature document and one change record, identify the target ROM/revision, original entry/span and
relevant callers or data, evidence level above, source/provenance, port boundary, actual comparison and known missing
cases. Report matching status separately from behavioral coverage and platform/device coverage. For incomplete work,
keep a stable partial task ID, the next concrete original-code proof and the prerequisite in the handoff; close only
criteria that were actually verified. Follow [project memory](MEMORY_WORKFLOW.md) and the shared lock/preimage
protocol. Do not claim a matching decompilation or complete original fidelity without the corresponding proof.

A minimal evidence note for each selected slice can use this checklist:

```text
Task and target: <behavior, region and ROM identity>
Original boundary: <entry and extent, callers/callees, data and state>
Source and provenance: <source revision/location and applicable reuse rule>
Matching: <reported / original bytes checked / locally rebuilt; compiler, flags, extent, result>
Port boundary: <implementation, host/GBA state mapping and known differences>
Comparison: <protected inputs, cases, outputs/side effects, first mismatch or result>
Remaining: <unmatched routines, untested paths, timing, regions and devices>
```

A checked box or a test receipt applies only to its declared slice and inputs. Link actual reports and tests instead
of filling unavailable values by assumption.

## Current example: movement cancellation

The existing [EUR cancellation observation](../battle_rules.md#cancelling-movement-and-actions-eur-observation)
locates restoration of coordinates and facing and compares two directions and two action orders in one snapshot.
It is an observation plus a port test, **not** a locally rebuilt matching C implementation or proof of the complete
cancel state machine. The earlier unguarded read-only lookup identified the USA `08099E68` / EUR `0809D580` setter as
a candidate whose 56-byte spans appeared identical; the USA index reported a match, but no local C rebuild was run.
Treat that as a lead to verify with protected inputs and the reference protocol, not as a completed matching result.
Continue `GODOT-CANCEL-ORIGINAL` from the selected state machine and its dependencies, obtain the applicable match,
and only then promote its source-level coverage. Preserve the earlier pilot and report teleport, longer paths,
timing, other battles and regions separately.
