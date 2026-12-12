<a id="ffta-de-rebuild--save-manager-2d-cronologia-e-titoli"></a>

# FFTA DE-ReBuild — 2D Save Manager, history and titles

**Type:** implementation plan; no code changes.

**Repository examined:** `DragonautMk/FFTARecomp`, branch `main`, commit `8d276a06ec6f5f43e660557a51ffca7c15eb3fc0` (2026-11-05).

**Goal:** keep existing saves compatible while adding horizontal save-state history per slot, vertical navigation between slots, editable titles for each save state and ordinary cartridge `.sav` file, and a fast-scrolling scrollbar.

<a id="1-stato-del-codice-verificato"></a>
## 1. Code status at the time of review

| Component | File | Observed state | Proposed change |
| --- | --- | --- | --- |
| Save-state storage | [`crates/recomp/src/save_state.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/recomp/src/save_state.rs) | `Slots`: 9 or 99 slots; one `slot-N.ffstate` per slot; `FFTA-SL1` header; embedded preview; single-operation Undo | Add versions and an index while retaining legacy reads |
| Cartridge storage | [`crates/recomp/src/game_saves.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/recomp/src/game_saves.rs) | `GameSaves`: `ffta.sav`, `ffta-slot-02.sav` … `-99.sav`; `choices()` uses the filename, not a user title | External metadata associated with files, without changing `.sav` contents |
| Save-state menu state | [`crates/menu/src/save_states.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/menu/src/save_states.rs) | `StateSlot` only contains `occupied`, `preview`, `status` | Version ID, title, date, protection and status |
| `.sav` menu state | [`crates/menu/src/game_saves.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/menu/src/game_saves.rs) | `GameSaveSlot` contains `name`, `status`, `occupied`, `available`, `current` | Separate `filename` from `display_title` |
| Layout | [`crates/menu/src/save_forms.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/menu/src/save_forms.rs) | Vertical form, one selected slot and screenshot | 2D grid/viewer, scrollbar and details panel |
| Navigation | [`crates/menu/src/lib.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/menu/src/lib.rs) and [`crates/menu/src/interaction.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/menu/src/interaction.rs) | `Row::StateSlot`/`Row::GameSaveSlot` open dropdowns; arrows advance by 1; generic focus uses Up/Down | Dedicated Save Manager navigation with row and version indices |
| Dropdown | [`crates/menu/src/theme.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/menu/src/theme.rs) | `dropdown_geometry` and `dropdown_hit` select the individual item under the mouse. The save picker has no draggable scrollbar | New scrollbar with track, thumb and independent hit test; do not simulate repeated clicks |
| Menu/runtime connection | [`crates/recomp/src/play.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/recomp/src/play.rs) | `refresh_state_slots` rereads every slot and preview; `state_operation` saves/loads using only `slot: u8`; `MouseEv::Wheel(bool)` loses scroll magnitude | API with version ID, metadata/lazy loading, pointer drag events and wheel delta |
| Cartridge backup | [`crates/recomp/src/save_backups.rs`](https://github.com/DragonautMk/FFTARecomp/blob/main/crates/recomp/src/save_backups.rs) | Two cartridge backups | Preserve their logic and paths |

**UI constraint:** when Debug is locked, `Page::Saves` shows only Save States and Save Backups (`crates/menu/src/lib.rs`). The **active** cartridge save's name must therefore be visible and editable under the normal Game > Saves section even without enabling Extended saves; navigation among 99 `.sav` files may still depend on the existing option.

<a id="2-comportamento-approvato"></a>
## 2. Approved behavior

### Save State

- **Vertical axis:** one row per existing numeric save-state slot (1–9, or 1–99 with Extended saves). `Quick`, `Manual` and `Automatic` are **proposed UI groups**, not implemented save types; do not invent autosaves without a real source.
- **Horizontal axis:** successive versions of the **same slot**. Each new Save adds a version without replacing the previous one; loading an older version does not delete newer ones.
- **Title:** editable for each version, with a default; editable after saving and independent of the slot. Duplicate titles are allowed; IDs must be unique.
- **Details:** title, type/slot, version number, date and time, size, screenshot if available, readable/unreadable status and deletion protection.
- **Management:** load the selected version; create a version; rename; protect/unlock; delete a version with confirmation. Never implicitly delete history; any future retention policy must be explicitly opt-in.
- **Navigation:** when moving between rows, retain each row's preferred version cursor; if unavailable, choose the latest version. Side elements, header and footer remain stable while scrolling.

<a id="salvataggi-cartuccia-sav"></a>
### Cartridge `.sav` files

- Each numbered `.sav` (including the standard **slot 1** file) can have a custom title, without renaming the file and **without writing the title into SRAM**.
- Show the title as the primary label and the actual filename as secondary information, retaining the active-file indicator.
- `Game > Saves` must allow renaming the active `.sav` when Extended saves is OFF; when ON, show titles for existing slots 1–99.
- Copying a `.sav` to another slot does not automatically inherit the source title: the destination keeps its title or receives a default. Title changes are explicit.
- Do not introduce *`.sav` version* history in this feature: existing cartridge backups remain independent. The requested 2D history is for save states.

<a id="scorrimento-rapido-requisito-centrale"></a>
### Fast scrolling: core requirement

- **Scrollbar thumb drag:** position relative to the whole range (not +1 per event). The cursor follows movement in real time, without confirming or loading a save.
- **Track click:** jump one visible page or position proportionally; choose one common rule, preferably **page jump**, with **Shift+click** for exact positioning if it can be implemented without conflicts.
- **Wheel/trackpad:** retain the delta, allowing proportional multiple steps and a predictable threshold/debounce; do not reduce it to `bool`.
- **Keyboard:** Up/Down one row; Left/Right one version; PageUp/PageDown one page; Home/End first/last; Shift+wheel or horizontal trackpad for versions.
- **Controller:** D-pad for single movements and accelerated repeat while holding a direction in the Save Manager; any contextual multi-step jumps must not interfere with the global L1/R1 volume buttons.
- **Focus:** scrolling **must not** load, save, rename or delete anything.
- **Accessibility:** the same destination must be reachable without a mouse, with feedback such as `Row N / M` and `Version X / Y`.

<a id="3-modello-dati-suggerito"></a>
## 3. Suggested data model

Separate **machine files** from **user metadata**.

### Save State

**Compatibility:** do not change the internal snapshot format or the `FFTA-SL1` envelope unnecessarily. Read existing `slot-N.ffstate` files as a virtual first version of the corresponding slot archive; no destructive migration at startup.

Illustrative layout:

```text
<save-dir>/SaveStates/<ROM-SHA-256>/
  slot-1.ffstate                     # legacy file, untouched
  slot-2.ffstate                     # legacy file, untouched
  index-v2.json                      # metadata and references for versions
  history/
    slot-001/
      <version-uuid>.ffstate
      <version-uuid>.ffstate
    slot-002/
      <version-uuid>.ffstate
```

Example `index-v2.json` (names and hashes are illustrative):

```json
{
  "schema": 2,
  "slots": {
    "1": [
      {
        "id": "legacy-slot-1",
        "file": "slot-1.ffstate",
        "title": "Before Famfrit",
        "created_at": null,
        "protected": true
      },
      {
        "id": "a04d4f62-6f8f-460d-9dd7-000000000001",
        "file": "history/slot-001/a04d4f62-6f8f-460d-9dd7-000000000001.ffstate",
        "title": "After the battle",
        "created_at": "2026-11-05T16:50:00+01:00",
        "protected": false
      }
    ]
  }
}
```

**Path safety:** construct paths only from validated slots and UUIDs; do not interpret user-provided names as paths. Preserve existing count/length limits and ROM/BIOS verification. Do not rely solely on an external `index.json`: detect legacy files even when the index is missing or corrupt.

**Transactional writes:** (1) serialize/validate the machine and preview, (2) create a temporary version file and `sync_all`, (3) publish it without overwriting versions, (4) update the atomic index, and (5) report the result. If a crash occurs between steps 3 and 4, recover or report the orphan file without deleting it. If the last Save is undone, delete the new version and restore the index; Undo Load must retain its previous behavior. Do not remove or overwrite previous files.

**Performance:** the then-current `refresh_state_slots` builds every `preview` for 9–99 slots. Do not extend this to all versions; read the index and metadata, then load only the selected and nearby previews, with a bounded LRU cache. Do not decode machine states for the list.

<a id="cartuccia"></a>
### Cartridge

Use a sidecar associated with the `.sav` file *family*, for example:

```text
Data/saves/
  ffta.sav
  ffta-slot-02.sav
  SaveTitles/
    ffta.sav.json
```

Example:

```json
{
  "schema": 1,
  "titles": {
    "1": "The first adventure",
    "2": "New clan"
  }
}
```

Identify the manifest by the **complete base filename** (`ffta.sav`, `my.progress.sav`), not just its stem, to avoid collisions; it must remain valid when the portable folder moves. Write metadata atomically; validate Unicode, use a suggested maximum length of 80 characters, and treat empty input as restoring the default title. Renaming must leave the `.sav` files and the two backups bit-for-bit unchanged.

<a id="4-fasi-operative-task-da-assegnare-a-codex"></a>
## 4. Implementation phases (tasks for Codex)

| ID | Phase | Work / output | Depends on |
| --- | --- | --- | --- |
| SM-01 | Contracts and legacy tests | Test baseline; storage, Undo, menu, controller and `.sav` invariants; migration cases | — |
| SM-02 | `.sav` metadata | Sidecar and tests for atomic writes, paths, portability, Unicode and missing files | SM-01 |
| SM-03 | `.sav` titles in the UI | Expose the active filename without Debug; rename and display slots 1–99 | SM-02 |
| SM-04 | Versioned save-state storage | Per-ROM index, version ID, legacy enumeration, append versions, load by ID, delete/protect | SM-01 |
| SM-05 | Undo and version safety | Adapt Undo to version ID; guard against races, concurrency, crashes and damaged indices | SM-04 |
| SM-06 | 2D UI model | Two cursors (`slot`, `version_id`), per-row focus memory, stable selection, preview panel | SM-04 |
| SM-07 | Version titles | Rename dialog with IME/keyboard and virtual keyboard/controller; titles and protection | SM-04, SM-06 |
| SM-08 | Real scrollbar | Geometry, hit test, drag/press/release, page jump, wheel delta, fast navigation, trackpad | SM-06 |
| SM-09 | Runtime and performance | `play.rs`: route new actions, lazy previews and cache, feedback and incremental refresh | SM-03–08 |
| SM-10 | QA and documentation | Automated tests, desktop mouse/keyboard/controller checks, migration, updated docs, release audit | SM-09 |

**Recommended order:** cartridge naming (SM-02/03) can proceed alongside versioning (SM-04/05); the new UI (SM-06/07/08) must consume the final APIs, not implement fake index-based history. Use separate PRs for backend, UI, controls and tests, avoiding a single-commit rewrite of `play.rs`.

<a id="5-modifiche-api-suggerite"></a>
## 5. Suggested API changes

- `Slots::versions(slot: u8) -> Result<Vec<StateVersionInfo>, Error>`
- `Slots::save_new_version(machine, slot, preview, optional_title) -> Result<VersionId, Error>`
- `Slots::load_version(machine, slot, version_id) -> Result<(), Error>`
- `Slots::rename_version(slot, version_id, title)` and `Slots::set_protected(...)`.
- `Slots::delete_version(slot, version_id)` only with explicit confirmation and rejection when protected.
- `GameSaves::title(slot)`, `GameSaves::rename(slot, title)` without changing `GameSaves::path`, `switch`, `copy_current`.
- `MenuAction` events with `slot + version_id`, instead of only `slot`; use typed identifiers to avoid mixing them up.
- `SaveManagerViewState { row, version_selection_by_row, vertical_scroll_px, horizontal_scroll_by_row, editing_title, drag }`.
- Pointer input with `Press/Release/Move` and movement while dragging; `Wheel` must contain vertical and horizontal deltas with defined units and scale, not booleans.

<a id="6-test-di-accettazione-obbligatori"></a>
## 6. Required acceptance tests

1. Load all old `slot-N.ffstate` and `.sav` files unchanged; no destructive migration. Slots 10–99 are hidden but not lost when Extended saves is OFF.
2. Saving three times in one slot creates three distinct versions; loading the first leaves all three accessible; creating a fourth after loading does not delete the others.
3. Renaming the second version changes neither the first nor the third, nor the state file. Titles survive restart. Duplicates are allowed.
4. Renaming `ffta.sav` and `ffta-slot-99.sav` changes no cartridge bytes; titles survive restart and moving the portable folder.
5. The active `.sav` can be renamed without unlocking Debug/Extended saves.
6. Dragging the scrollbar from first to last reaches the bottom directly, without 98 clicks; clicking the track jumps a page. Dragging never loads or saves.
7. High-resolution wheel, PageUp/PageDown, Home/End and accelerated controller input reach the same slots without volume or fast-forward conflicts.
8. Up/Down navigation retains the row-specific horizontal position without unexpected jumps.
9. An invalid state or a state from a different ROM/BIOS does not alter the machine. A protected entry is not deleted accidentally.
10. A missing, malformed or stale index does not delete files: recovery/rescan is non-destructive and gives a clear message.
11. Undo Save and Undo Load retain existing guarantees, including checks against external changes. Cartridge-overwrite confirmations remain active.
12. With hundreds of versions, the menu does not load all machines or previews at once; time and memory remain bounded.
13. UI and hit tests cover at least 480×640, 640×480, 1280×720 and 3840×2160; fixed elements do not shift while scrolling.
14. The new UI works with mouse, keyboard and controller; titles can also be entered without a physical keyboard.
15. User states and sidecars do not enter commits or releases (`.gitignore`, package audit).

<a id="7-rischi-tecnici-da-presidiare"></a>
## 7. Technical risks

- **Existing Undo vs history:** existing Undo is one operation *in RAM*, not a history; do not implicitly replace it with persistent history. History and Undo have different semantics.
- **`.sav` vs save state:** loading a snapshot also restores SRAM, which autosave/exit may then write to the active `.sav`. Preserve existing warnings, safeguards and backups.
- **Crash consistency:** the index and machine file require two writes; provide recovery for files created but not indexed and test demonstrably atomic failures.
- **`.sav` file identity:** do not rename a file to reflect its title; doing so breaks `-slot-NN` logic and shared-file selection.
- **Text input:** at review time the runtime forwarded IME to `content_selector`, but not to Save pages. The new title editor needs its own focus and text events (including accented languages), without confusing game input, remapping or menus.
- **Mouse drag:** the reviewed `WindowEvent::MouseInput` considered only presses and `MouseEv::Wheel(bool)` lost the delta. Implement dragging using press/release state without changing other pages.
- **Disk use:** many versions can be large. Show size, available space and explicit deletion; no silent pruning.
- **Portability:** test both portable `Data/saves` and an installation with a custom `.sav` or a path passed with `FFTA_SAVE_PATH`; avoid absolute paths in the manifest.
- **Compatibility and regressions:** preserve `FFTA-SL1`, older raw formats and existing ROM/BIOS mismatch, input recording and cheat provenance guarantees.

<a id="8-definizione-di-completamento"></a>
## 8. Definition of done

The feature is complete when a user can select a slot vertically, choose one of its versions horizontally, assign or change its title, scroll directly among hundreds of items with a real drag-and-drop scrollbar, load that version without losing the others, and separately rename any cartridge `.sav` file (including the standard file), while preserving every existing format and backup. **No code was changed as part of this analysis.**
