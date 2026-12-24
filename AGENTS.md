# FFTARecomp project guidance

## English-first project

Use English as the primary language for maintained documentation, source
comments, user-facing default UI, CLI messages, reports and development tools
in both the root workspace and `AndroidPort/`. Keep optional translations in
explicit locale catalogs; English is the default and fallback. New message
keys and identifiers should be English. Preserve compatibility for existing
machine tokens, paths and schemas when migrating older text.
Preserve upstream license wording, original game/imported data and immutable
historical evidence verbatim; explain them in English where needed. These
preservation exceptions do not exempt maintained guides or current UI from
translation. See [the project language policy](docs/development/ENGLISH_FIRST.md).

For working commands, build/Wine recipes, timings and workstation pitfalls
(notably: never recursively search `target/`, which lives on a slow external
disk), read the [agent quickstart](docs/development/AGENT_QUICKSTART.md).

Start with the short [operational handoff](docs/development/TASK_HANDOFF.md),
including its final **Final handover**, and `git status --short`.
Read only task-relevant source, evidence and PROJECT_STATE sections before
changing code. Existing uncommitted work belongs to the user; preserve it and
inspect the diff before attributing changes. Do not automatically load the
historical archive, full CHANGELOG, full PROJECT_STATE or unrelated large TODOs.

## Resume work without repeating completed tasks

At session start, after context compaction, and on automatic goal continuation,
read [the task handoff](docs/development/TASK_HANDOFF.md) before selecting work.
It contains only active, suspended, partial, interrupted/failed and dependency-
waiting work, with accepted substeps and exact missing criteria. Closed/rejected
history belongs in [TASK_COMPLETED_ARCHIVE.md](docs/development/TASK_COMPLETED_ARCHIVE.md),
read only by specific ID/section to resolve a concrete doubt. An unchecked
parent does not reopen its children.
Check the linked evidence with cheap reads; do not rerun builds, benchmarks or
fixture creation merely to reconstruct context. Follow the repeat/reopen rules
in [the memory workflow](docs/development/MEMORY_WORKFLOW.md#resume-and-repeat-decisions).
Reconcile the latest user request before following an older queue or compacted
summary. A workflow-only request does not require resuming unrelated runtime work.
Record a checkpoint in the handoff before the first expensive or asynchronous
command of a unit (build, Wine/replay run, extraction) or when the unit will
span sessions; short edits need none. Include the latest request, task ID, existing
outcome and evidence, exact deliverable, required evidence, risks, stopping
condition and next action. State which family or parent criteria remain outside
the selected unit. Completed/rejected work requires a concrete reopening reason.
Verify already implemented requests against their evidence.
Check linked terminal results before trusting an old next-action line. Close a
completed/rejected selection immediately, before choosing the next unit.
Update the handoff before ending a work unit or a known context handoff.
Keep its five ordered sections and 10–20 KiB target; **Final handover
must always be last**, with only task, verified result, remaining work, errors,
next action and references. Never append chronology after it. On completion,
verify acceptance, record evidence/limits, append the closed outcome to the
archive and remove obsolete operational instructions. Partial tasks retain
their original IDs, accepted results and missing criteria.

Use the shared lock and both preimage hashes through
`scripts/task_handoff.py update` for coordinated memory writes; merge on conflict.
See [the publication protocol](docs/development/MEMORY_WORKFLOW.md#coordinated-memory-publication).
Do not overwrite another agent's newer update or remove its lock/process.
Pause/interruption never selects new work or authorizes ROM exploration.
Check associated handles, outputs and ownership before touching asynchronous
work; a lost handle/timeout is not failure. Sandbox-only process visibility
does not establish host inactivity. Obtain authorization before resuming paused
work, restarting interrupted processes, modifying shared Wine resources or
changing another agent's selected goal.

For ROM data and validation recovery, prioritize removing a concrete original-ROM
dependency, making the runtime consume extracted resources or unblocking
representative gameplay. Apply the [ROM-data selection rules](docs/development/ROM_DATA_TODO.md#progress-rules)
and [risk-based validation protocol](docs/development/ROM_DATA_VALIDATION.md#risk-based-validation-for-new-work).
Use valid prior evidence and the smallest sufficient set of affected checks.
Stop when the selected evidence passes, unless a concrete correctness risk
requires follow-up. If an essential proof is blocked, record its prerequisite
and stop that investigation. Preserve the existing correctness and safety gates.

## Rebuild original game behavior

For FFTA behavior reproduced in Godot or a rebuilt game engine, follow the
[original-code-first workflow](docs/development/ORIGINAL_CODE_WORKFLOW.md): select the exact original routines and
target region, obtain and verify matching source at the selected boundary, port the documented logic, then compare
against the original. Reuse valid evidence and keep unmatched or observation-only behavior explicitly partial; do
not present a guessed implementation as the original. Host-only additions without an original counterpart follow
normal development guidance. Existing unselected work and explicit user instructions retain their scope.

## Local skills

These skills are versioned in `.cursor/skills/`; `.claude/skills` links there
for Claude Code. Read the relevant `SKILL.md` directly when the client has not
listed it in its skill catalog:

- [ffta-development](.cursor/skills/ffta-development/SKILL.md): runtime, menu,
  input, rendering and recompilation changes.
- [ffta-hd-upscale](.cursor/skills/ffta-hd-upscale/SKILL.md) remasters still
  portraits in the Ritz style and packages HD or native portrait mods.
- [ffta-windows-validation](.cursor/skills/ffta-windows-validation/SKILL.md):
  Windows builds, runtime checks, performance comparisons and packaging.
- [ffta-project-memory](.cursor/skills/ffta-project-memory/SKILL.md): recording
  implemented changes, validation and durable development knowledge.
- [ffta-cleanup](.cursor/skills/ffta-cleanup/SKILL.md): reclaiming space through
  verified compression in `target` and retirement of obsolete generated files.
- [ffta-debugging](.cursor/skills/ffta-debugging/SKILL.md): Terra-led debugging
  with a focused Sol consultation when diagnosis or progress stalls.

## Debugging model workflow

For debugging, read `ffta-debugging` and use GPT-6.1 Terra as the primary model
with Extra High thinking (`xhigh`), selected in the client or CLI. Require
`xhigh` for the Sol consultant too, explicitly setting its delegation effort;
do not silently lower either model's effort. If the cause or next discriminating
check is unclear, delegate a focused diagnosis to GPT-6.1 Sol, then resume implementation
and validation in Terra. This authorizes that diagnostic delegation without
asking again at each handoff. Follow the skill's triggers, evidence packet and
consultant contract; disclose unavailable model/delegation support. Workflow
setup alone does not resume paused runtime tasks. See the
[operating guide](docs/development/DEBUGGING_WORKFLOW.md).

## Finish a change

After a meaningful code, build or agent-workflow change, use
`ffta-project-memory` before the final response. **Write each fact once:** the
technical result goes in the relevant feature document (for ROM data a
`docs/rom_data*.md` section) and the change, checks and limitations go in one
structured record under `docs/changes/`; then run
`python3 scripts/project_memory.py render`. Do not copy unit reports into
`PROJECT_STATE.md` (only lasting architecture facts or decisions),
`ROM_DATA_TODO.md` or the recovery checklist (only add, tick or move open
criteria). Read-only questions do not require a new changelog entry.

Run `python3 scripts/project_memory.py check` before handing off changes.
Also run `python3 scripts/task_handoff.py check`; CI checks its size, final
handover, open states and lossless historical snapshot.
The project-memory checker identifies implementation files without a changed memory
record. Use `check --base <commit>` to cover a branch or commit range.
The CI workflow runs the same check; it does not invent change descriptions.

## Keep local validation output bounded

Follow [local artifact retention](docs/development/LOCAL_ARTIFACTS.md#default-lifecycle-for-new-validation).
Use the [storage checklist](docs/development/STORAGE_CHECKLIST.md) on disk pressure.
Keep toolchains, downloaded dependencies, canonical builds, the shared Wine
prefix and current datasets on the internal disk. The validation runner can
recover space from byte-identical local archives before launch. Closed failed
diagnostics and intermediate snapshots stay locally restorable. External storage
is reserved for explicitly optional completed history.
For new local validation use `scripts/validation_unit.py`: put generated test
copies under its owned `work`, protect actual inputs and require PASS results.
It retains evidence and automatically removes successful scratch; failed/live
units keep their diagnostics. Reuse its coordinated Wine prefix and canonical
Cargo outputs instead of creating a prefix and copying executables per version.
Keep one current dataset per ROM/profile and a previous version only for a named
comparison. Additional extraction is needed only when the selected check or
changed extraction inputs require it. Prefer `--keep-path REL --keep-reason`
for the exact dataset, checkpoint or pinned executable needed later; successful
unselected scratch is removed. Eligible retained outputs are archived by default
with verified Zstandard payloads under `target/cold-storage`. Use `--keep-hot REASON`
for the current dataset or other frequently used retained outputs. Declare inputs
with `--protect`: the runner restores archived paths under a lease and retires
unchanged restored copies after PASS. For legacy commands use
`scripts/cold_storage.py run --input PATH -- COMMAND`; for inspection use its
`list`, `restore` and `verify` commands. Check this catalog before treating a missing
historical payload as lost or rebuilding it. Manual restoration stays available
until explicit retirement; modified/failed inputs are preserved. No automatic
stale-lease recovery. Historical packing requires an exact reviewed inventory,
unchanged completion evidence and host-visible activity checks. Reserve `--keep-work` for whole-unit
diagnosis, with a consumer and retirement condition. Keep source preimages outside
scratch. Declare peak new disk use with `--reserve-gib` (include build, extraction
copies and logs). The runner requires a 5 GiB free-space floor plus that budget
(1 GiB by default); lower budgets require a recorded `--space-exception`, not a
routine bypass. This is a launch check, not a running filesystem quota. Reuse
canonical Cargo outputs; an isolated build must select only its needed executable
for retention, not its entire compiler cache.
For routine compression, restoration and archive consultation, use the catalog,
integrity checks and existing completion receipts. Do not rerun test suites,
gameplay, builds or compression benchmarks merely to archive or read completed
artifacts. New regression tests belong to archive implementation changes or a
specific unresolved fault, not to each storage-maintenance operation.
For older successful managed/native units, after recording preservation/results,
run `python3 scripts/local_artifacts.py complete target/<unit> --apply`; this
older helper removes only `interrupted` and `moved resources` copies. Review
superseded historical datasets separately; do not sweep failed or live units.
Retire old unit-local executables only after verifying they are superseded.
Future preservation maps should guard the selected unit's real inputs, rather
than require every historical mutable test copy to remain present forever.
Cleanup receipts record local availability; missing retired payloads do not
reopen completed acceptance or authorize rebuilding it merely to restore files.

Prefer Windows for the current development focus unless the task specifies
another platform. The root workspace and `AndroidPort/` are separate trees;
do not assume a root change also updates that port. Keep game data, personal
saves, input recordings and generated ROM code out of commits and packages.
