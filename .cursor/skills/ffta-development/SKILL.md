---
name: ffta-development
description: Develop FFTARecomp runtime, UI, input, rendering and recompiler features using the project's existing architecture and compatibility constraints.
---

# FFTARecomp development

Read `AGENTS.md`, the short `docs/development/TASK_HANDOFF.md` including its
final **Final handover** section, Git status and only relevant PROJECT_STATE sections.
Do not preload archive, full CHANGELOG/PROJECT_STATE or unrelated TODOs.
Inspect current code and Git state; historical docs include old build
flags and paths, so manifests and implementations resolve disagreements.

Before choosing a work unit, especially after compaction or goal continuation,
read `docs/development/TASK_HANDOFF.md`. Reuse completed infrastructure and
fixtures; an open PERF parent is not permission to redo completed substeps.
Select a remaining criterion with a concrete deliverable, and apply the
repeat/reopen rules in `docs/development/MEMORY_WORKFLOW.md`. Preserve rejected
experiments as decisions until new evidence justifies reopening them.

Resolve the latest user request before following an older next-action queue.
For a workflow-only request, update the workflow and preserve pending runtime
work; do not resume that runtime work merely because a summary lists it next.

Before mutating files or starting expensive work after resumption, record the
selection checkpoint in TASK_HANDOFF as defined by MEMORY_WORKFLOW. Check the
selected ID's existing outcome; completed/rejected work requires a recorded
reopening reason. Validate an already implemented request instead of doing it
again. Check linked terminal results before trusting an old next-action line;
close a completed/rejected selection before choosing another unit.
Closed history goes to TASK_COMPLETED_ARCHIVE; keep only incomplete criteria
under the original IDs in the operational handoff (10–20 KiB). Never append
after its final handover. Publish through the shared-lock/preimage protocol
in MEMORY_WORKFLOW. A pause/interruption selects no replacement task or ROM
exploration. Check async job ownership, handles and outputs without stopping
another agent's process; sandbox ps cannot establish host inactivity.

For FFTA rules, menus, movement, events, timing or other original behavior reproduced by Godot or a rebuilt game
engine, apply [the original-code-first workflow](../../../docs/development/ORIGINAL_CODE_WORKFLOW.md): locate the
original entry and dependencies, obtain/verify a matching source for the selected target, port that logic and run
an original-versus-port comparison. Keep upstream reports, local byte checks, local recompilation and behavioral
coverage as separate evidence levels. A missing match or a screenshot alone does not establish original fidelity;
leave that scope partial unless the user explicitly requests a provisional implementation. Host-only controls and
new tools without an original counterpart do not require a GBA match.

Choose the narrowest relevant area:
- `crates/recomp/src/play.rs`: desktop event loop, pacing and presentation.
- `crates/menu/`: menu navigation, capture state and drawing.
- `crates/input-config/`: persisted settings and backend-independent input.
- `crates/screen/`: presentation, UI layers and GPU/software equivalence.
- `crates/gba-core/`: guest execution, hardware, timing and save bytes.
- `godot/engine/`, `godot/bridge/`, `godot/project/`: rebuilt rules, Godot bridge and presentation/input.
- `crates/recomp-core/`: analysis, generated C, compiler backends and loaders.

## New mod APIs

Adding or extending mod APIs is not only an asset-format or schema change. Before
raising `MOD_API`, define and implement the cross-mod contract for any new
content or namespace, and reuse generic dependency resolution instead of
copying it for each API level.

For every proposed API level, review:
- each new or changed asset namespace and stable ID/key;
- whether IDs are globally unique, mergeable, reusable, or owned by a mod;
- independent claims and collisions, including claims hidden in selected
  options;
- authorized overrides and edits through `requires`, `after`, `incompatible`,
  and (where supported) explicit asset references;
- dependency and reference resolution through direct and transitive requirements;
- missing, removed, renamed or incompatible dependencies/assets;
- version ranges and behavior across mod updates;
- save/persistent ID compatibility and ownership, if IDs are stored;
- check/build/runtime diagnostics that name all involved mods and assets;
- the index and user-facing documentation/catalog metadata that must stay in
  sync;
- backward compatibility and tests for lower API levels.

The API is not complete until the new namespace has at least identity and
collision tests, one authorized override/reference test, one missing or
invalid dependency test, and a documented result for independent claims,
selected options and updates. Keep generic dependency and graph logic shared;
add category-specific rules only for new asset/namespace semantics.

For settings, connect storage/defaults, menu controls and runtime behavior.
For gamepad changes, inspect XInput, DirectInput and Gilrs/Linux paths;
capture must not also confirm a menu item or execute a game action.
Preserve individual game bindings when introducing a combo; distinguish
simultaneous chords from sequential presses and account for release state.

Keep guest timing and host presentation separate. FPS INT counts completed
emulated frames; FPS EXT counts successful submissions, not monitor scanouts.
Read the relevant feature doc before changing an existing hook or UI layer.

Save states use `crates/gba-core/src/save_state.rs`, separate from cartridge
saves and native translation caches. Keep decoding transactional; include new
mutable machine/hardware state in serialization and bump the state format
version for incompatible layouts or execution semantics. Never serialize host
pointers or ROM/BIOS bytes. Test deterministic replay and failed-load isolation.
Keep `.ffstate` files out of commits and packages. Slot persistence and preview
headers live in `crates/recomp/src/save_state.rs`; the controller-only picker
lives in `crates/menu/src/save_states.rs`. Preserve the nine default per-ROM
generic paths and the optional 99-slot Debug > Extended saves mode; see
`docs/extended_saves.md` and `crates/recomp/src/game_saves.rs` for numbered
cartridge saves, transactional switch/copy and portable numeric selection.
Keep hidden high slots intact when disabling the option. Preserve
legacy loading, atomic preview/state writes and safe overwrite confirmation.
Keep state-operation errors and success feedback inside the menu. The Slots
owner keeps one session undo entry; replace it only after a successful save or
load and consume it only after a successful undo. Undo save restores exact file
and preview bytes without rewinding gameplay; undo load restores the pre-load
machine with the same frontend reset as load. Preserve recovery after failures
and refuse detected external slot changes instead of overwriting them.

Cartridge backups are distinct from state slots: see
`crates/recomp/src/save_backups.rs` and `docs/save_backups.md`. Back up before
startup can write the selected `.sav`; publish a new complete raw copy before
pruning to two. Restore must prepare a valid clean boot and replace the live
file atomically, so stale RAM cannot re-save the old progress. Preserve backup
integrity/order checks, safe confirmation, and no rotation during restoration.

Use targeted behavioral checks. Shared display globals require serial core
tests. Use the Windows validation skill when building or packaging Windows.
For repeated local runs, use the current dataset, installed toolchain and
canonical build cache. Declare peak growth in the validation runner. If space
admission fails, use the [storage checklist](../../../docs/development/STORAGE_CHECKLIST.md)
before downloading dependencies or building another isolated copy.
Finish with the project-memory skill, recording only observed results and
preserving unresolved limitations.

Portable storage is selected by `portable.txt` beside the executable; see
`docs/portable.md` and `input_config::storage`. Route new mutable app data
through that root in portable mode. Never fall back to AppData or persist an
absolute bundle path there; preserve explicit environment overrides. Test a
folder move with unrelated working directory and keep private Data out of release archives.
Native Linux bundles use `scripts/linux/package_ffta_linux.sh` and the shared portable
packager. Preserve executable tar modes, bundle `tcc/libtcc.so` with its source
and notices, inspect `ldd`/glibc requirements and distinguish Xvfb checks from
physical-controller and Wayland checks.

For containerized Linux builds use `Dockerfile.linux` and
`scripts/linux/build_linux_docker.sh`; keep private game data out of Docker context,
keep build caches separate from host `target/`, and export artifacts without
bind-mounting the checkout writable. Containerized compilation does not bundle
the host GUI/runtime libraries; record the base and observed libc requirements.
