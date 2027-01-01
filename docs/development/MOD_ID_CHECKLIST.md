# Mod dependencies and ID collisions

The loader should identify which mod defines a new asset, which mods refer to
it, and which mods intentionally change it. Independent additions should
coexist where the game can give them distinct IDs. If they claim the same fixed
ID, report the collision before their data can merge.

## Frozen scope

This document mixes the original MOD-ID scope with later save/lifecycle,
format-audit and Windows work. Until this scope is accepted as a product
requirement, do not add more namespace rows or format audits merely to grow
the checklist.

### In scope for the next API-contract milestone

- new mod/API namespace inventory and API-level declaration;
- runtime and `ffta-mods` catalog parity for namespace IDs and introduced API
  levels;
- generic dependency, version, ordering and option machinery reuse;
- a written cross-mod contract for each new namespace: declaration, scope,
  identity, collision/override, references and save behavior;
- one representative namespace demonstrated end-to-end in check/build/runtime;
- tests for independent claims, authorized override/reference, missing
  dependency/reference and selected options;
- documentation and change record for the API.

### Separate backlog

These are real project work, but are not acceptance criteria for the API-
contract milestone:

- complete fixed-ID coverage for every existing asset format;
- exhaustive format/reference/save inventory;
- save lifecycle publication, autosave, slot/copy/restore/import and consent UI;
- modded save restart/update/rollback acceptance;
- complete remaining allocation/exhaustion handling;
- native Windows and author/in-game diagnostic parity.
- expanded character and race identities: see the linked
  [character, clan and race checklist](CHARACTER_RACE_EXPANSION_TODO.md).

The MOD-ID checklist may remain open for this backlog, but those open items
must not silently become prerequisites for the API-contract milestone.

### API-contract milestone acceptance

The perimeter is complete as a milestone boundary when the following are
accepted together:

| Criterion | Status | Evidence / limit |
|---|---|---|
| Namespace/API inventory | Complete | Runtime inventory and `recomp mods api-contracts`; exact-set/API parity tests with `ffta-mods` config. |
| Catalog/runtime parity | Complete | Both sides validate the namespace set and introduced API levels; catalog has 8 index tests. |
| Shared dependency machinery | Complete | Existing `requires`, version/range, load-order and options infrastructure is reused; no per-API graph copy. |
| Cross-mod contract baseline | Complete for the milestone | [MOD_ID_INVENTORY.md](MOD_ID_INVENTORY.md) records declaration, scope, identity, collision and save status; category-specific contracts remain in the asset guide and remain open where listed. |
| Representative namespace end-to-end | Complete for Linux new-item scope | Independent item-ID collisions, authorized `requires` override, selected references/options and pack ownership reports/build metadata have Linux evidence; save enforcement, gameplay and Windows remain separate backlog. |
| Independent/override/missing/option tests | Complete for representative new-item scope | Existing mod fixtures/tests cover independent claims, direct overrides, missing/removed references and selected choices; not a claim for every namespace. |
| Docs/API/catalog synchronization | Complete for the milestone | Modding/asset-pack/skill guidance, runtime inventory, catalog metadata and change memory exist; future APIs still require an updated inventory and tests. |

This acceptance closes the **API-contract milestone**, not the separate
MOD-ID/save lifecycle backlog. It must not be read as complete fixed-ID
coverage for every existing format or as native-Windows acceptance.

## What already works

- [x] Track mod IDs, version constraints and load order through `requires`.
      Skip a mod whose required dependency cannot load.
- [x] Reconcile the remaining audio format inventory: songs/samples/effects
      use named identities and runtime allocation; instruments are scoped by
      set and numeric programs, with collision/exhaustion/override checks.
      Battle/event and qualified API 4 references are covered in part; cartridge
      save persistence and the exhaustive remaining MIDI/set/reference audit
      remain open. [Audio rules](../modding.md#new-songs-sounds-and-effects),
      [inventory](MOD_ID_INVENTORY.md).
- [x] Allocate separate runtime numbers for new songs, samples and effects
      with the same local name. Remap new MIDI instrument programs where supported.
      [Current rules](../modding.md#new-songs-sounds-and-effects).
- [x] Detect independent definitions of the same new item ID in
      `data/new_items.json`, including identical definitions. Keep the first
      valid owner and allow an override by a mod that directly requires it.
      [Linux validation](../changes/2026-12-24-mod-new-item-id-collisions.json).
- [x] Check a mod's numeric references to new items against its required
      dependencies, including transitive dependencies and selected options.
      Leave an unrelated mod out of that validation.
      [Linux validation](../changes/2026-12-24-mod-item-dependency-references.json).
- [x] Report accepted new item owners for mod folders, preserving the original
      owner through overrides and excluding items removed by a selected winner.
      [Linux validation](../changes/2026-12-24-mod-item-owner-report.json).
- [x] Carry those item owners in a standalone pack and distinguish a known
      empty map from unknown ownership in a legacy pack. Tie modified snapshots
      to nonempty ownership maps.
      [Linux validation](../changes/2026-12-25-mod-item-owner-pack.json).
- [x] Allow an ability to reference a named effect from a required mod,
      including a transitive dependency, with API 4. Check selected choices and
      chosen winners before using it.
      [Linux validation](../changes/2026-12-25-mod-qualified-effects.json).
- [x] Allow battle music, event songs and instrument samples to reference a
      named asset from a required mod with API 4. Validate dependent samples and
      relocated instruments, selected choices and cached starts.
      [Linux validation](../changes/2026-12-25-mod-qualified-audio.json).
- [x] Allow a direct dependent to override fields of a named effect with API 4,
      preserving the defining mod as owner and checking selected winners.
      [Linux validation](../changes/2026-12-25-mod-qualified-effect-overrides.json).
- [x] Allow a direct dependent to override a named song or sample through a
      portable API 4 path, retaining the original owner and checking options and
      selected winners. [Validation](../changes/2026-12-25-mod-qualified-audio-overrides.json).
- [x] Detect independent claims to a new dialogue line across languages,
      scoped by bank, and allow edits by a direct dependent. Preserve ordinary
      merging of original lines. [Validation](../changes/2026-12-25-mod-dialogue-id-collisions.json).

## Define ownership and references

- [x] Add a runtime namespace inventory and author-facing
      `recomp mods api-contracts` view for mod, allocated-name, fixed-ID,
      language, rumor and HD namespaces. Each entry records declaration,
      scope, identity, collision policy and save behavior.
      [Runtime inventory](../../crates/recomp/src/mod_info.rs),
      [CLI](../../crates/recomp/src/mods_cmd.rs).
- [x] Reconcile the `mod` namespace: strict lowercase/digit/hyphen/underscore
      IDs, duplicate active-ID refusal, version constraints and load
      dependencies are already the mod-identity infrastructure. Profiles own
      separate enabled/mod/winner state. Save-bound mod provenance and
      long-term UI/update parity remain separate open work.
      [ID validation](../../crates/recomp/src/mod_versions.rs),
      [resolution](../../crates/recomp/src/mods.rs),
      [test](../../crates/recomp/src/mods_tests.rs).
- [x] Make manifest namespace fields consume the runtime contract:
      `claims.rumors` and `requires_assets` are checked against namespace/API
      registrations; runtime manifest tests cover valid and low-API forms.
      [Manifest checks](../../crates/recomp/src/mods.rs),
      [tests](../../crates/recomp/src/mods_tests.rs).
- [x] The fixed-ID resolvers for new items, battle units, sprite frames,
      instruments, dialogue lines and rumors consult their registered
      namespace/API contracts before category-specific ownership checks.
      This is an API guard, not a replacement for those collision/override
      rules. [Resolver guards](../../crates/recomp/src/mods.rs),
      [test](../../crates/recomp/src/mods_tests.rs).
- [x] Named effect, song and sample allocation consults the registered
      namespace/API contracts. Qualified reference and allocation behavior
      remains category-specific. [Allocator guard](../../crates/recomp/src/mod_names.rs),
      [tests](../../crates/recomp/src/mod_names.rs).
- [x] The `new-language` pack-compilation block consults the API 3 namespace
      contract. The low-API case is tested. Locale-code ownership,
      independent declarations and direct `requires` overrides are tested;
      options/selected sets and numeric save selection remain open.
      [Runtime block](../../crates/recomp/src/mods.rs),
      [test](../../crates/recomp/src/mods_tests.rs).
- [x] The `hd-texture-square` namespace block consults API 3 before pack
      compilation when a mod contains `hd/`. The low-API case is tested.
      Tile/palette identity and matching-tile ownership are not an asset-ID
      collision system in this block: existing HD behavior says a later folder
      wins for a matching tile. Detailed tile/palette claims, option choices
      and save/pack persistence remain open.
      [Runtime block](../../crates/recomp/src/mods.rs),
      [test](../../crates/recomp/src/mods_tests.rs).
- [x] Font slots declared in `data/font.json` use fixed-slot ownership:
      independent mods claiming one slot collide even if they set disjoint
      fields; a direct `requires` can authorize an override and retains the
      original owner. Font-sheet 16x8 part merges remain separate.
      [Runtime block](../../crates/recomp/src/mods.rs),
      [test](../../crates/recomp/src/mods_tests.rs).
- [x] Animation JSON is linked to the registered `animation-action`
      namespace during pack compilation. Existing action merge and `same_as`
      behavior remain category-specific; no fixed claim/ownership model for
      new actions is asserted by this guard. [Runtime block](../../crates/recomp/src/mods.rs),
      [test](../../crates/recomp/src/mods_tests.rs).
- [x] Event JSON is linked to the registered `event-task` namespace during
      pack compilation. Labels and task IDs are local to one event; this guard
      does not assert a global fixed-ID/ownership model. Cross-event task
      semantics and running-event save/snapshot behavior remain open.
      [Runtime block](../../crates/recomp/src/mods.rs),
      [test](../../crates/recomp/src/mods_tests.rs).
- [x] Synchronize the `ffta-mods` catalog namespace metadata and manifest
      namespace checks with the runtime inventory. The catalog test suite
      covers namespace/API levels and low-API `claims`/`requires_assets`.
      Exact namespace-set/API parity guards now exist in both runtime and
      catalog tests; API-level additions still require intentional updates
      in both trees. The API 20 `authored-race`/`authored-job` entries are
      absent from the local catalog clone's API 3 config/test set, so current
      catalog/runtime parity for those two namespaces remains open. A
      separate API 20 preparation worktree from that HEAD passes 11 catalog
      tests with both namespace entries, API 20 file handling and public
      schema checks; the user deferred authenticated publication to the next
      project release.
      [Catalog config](../../../ffta-mods/config.json),
      [catalog checks](../../../ffta-mods/index.py),
      [catalog tests](../../../ffta-mods/test_index.py).

- [x] Publish a [partial ID inventory](MOD_ID_INVENTORY.md) covering the mod
      identity and the 14 asset namespaces currently tracked, with declaration,
      scope/reference summary and save/collision status.
- [x] Start a format audit matrix in the [partial inventory](MOD_ID_INVENTORY.md)
      for the asset guide: category checks, partial namespaces and not-completed
      format families are separated. This matrix is an audit map, not acceptance
      for every declaration/reference/save case.
- [x] Reconcile the jobs/abilities/missions format family: schemas and numeric
      record identities are documented; runtime asset parsing/validation and
      selected ability-effect/mission-item/scene checks provide partial
      evidence. Cross-mod fixed-record ownership and save persistence are not
      complete, and no claim is made for every mission/reward/reference consumer.
      [Asset format](../asset_pack.md#change-a-job-ability-or-mission),
      [inventory](MOD_ID_INVENTORY.md).
- [x] Reconcile scenes/clans, world map, random/mission items, progress and
      rules in the format audit: fixed numeric/section formats are parsed and
      many item/reference validations have runtime evidence, but format-wide
      cross-mod fixed-record ownership and save persistence remain open.
      [Scenes/clans](../asset_pack.md#scenes-of-missions),
      [world map](../asset_pack.md#the-world-map-and-its-treasures),
      [inventory](MOD_ID_INVENTORY.md).
- [x] Reconcile the remaining format families in the audit matrix:
      maps, portraits/icons/interface, equipment/job requirements and text
      beyond dialogue have dedicated loaders/checks and are now marked partial;
      remaining graphics/audio formats remain partial/not-completed. This
      records available evidence only and does not claim complete
      declaration/reference/save coverage.
      [Inventory](MOD_ID_INVENTORY.md).
- [x] Reconcile Maps as the first detailed remaining-format block:
      162 fixed numeric records are declared in `data/maps.json`
      (`ffta-maps-1`), with ground/front data and `graphics/maps/` ground,
      front, palette and moving-part assets. Battles/scenes/world references
      consume map numbers and runtime asset checks/merge behavior exist.
      Cross-mod fixed-record ownership and cartridge/save-state persistence
      remain open; no format-wide collision claim is made.
      [Asset format](../asset_pack.md#change-the-ground-of-a-map),
      [inventory](MOD_ID_INVENTORY.md).
- [x] Reconcile portraits as a detailed remaining-format block:
      103 fixed pictures are 64x104 in `graphics/portraits/0000.png` through
      `0102.png`; `data/portraits.json` (`ffta-portraits-1`) describes palettes
      and usage rather than assigning a picture to a job or character.
      `data/jobs.json` and `data/characters.json` reference portrait numbers;
      dialogue and battle presentation consume them through units/jobs/characters.
      Dedicated runtime asset checks exist. Cross-mod fixed-picture ownership
      and save/persistence coverage remain open.
      [Asset format](../asset_pack.md#change-a-portrait),
      [inventory](MOD_ID_INVENTORY.md).
- [x] Reconcile item/menu icons and interface as a detailed remaining-format
      block: item icon 0001–0521 ranges and dedicated interface/icon folders
      are fixed-path/slot formats; item/interface detail JSON can set palettes
      and labels. Jobs/items/menu/interface presentation consume these assets,
      and dedicated loaders, merge/presentation checks and interface-square
      merge behavior exist. Cross-mod fixed-picture/slot ownership and save/
      persistence coverage remain open.
      [Asset format](../asset_pack.md#change-an-item-icon),
      [inventory](MOD_ID_INVENTORY.md).
- [x] Reconcile equipment and job requirements: 34 equipment sets in
      `data/equipment.json` are referenced by `data/jobs.json equipment_set`;
      jobs 0002–0043 have job-requirement rows in `data/job_requirements.json`
      or the `job_requirement` field alternative. Runtime validation covers
      set types/wearers, prerequisites and the mutually exclusive declaration.
      Cross-mod fixed-set/row ownership and save persistence remain open.
      [Asset format](../asset_pack.md#what-jobs-can-wear),
      [inventory](MOD_ID_INVENTORY.md).
- [x] Reconcile text beyond dialogue as a partial format block:
      identities are `(locale, table, entry)` across five original locales
      and the 9 `strings/*` tables plus archives `archive_00`–`archive_28`;
      custom locales add roots/variants rather than a separate fixed record
      identity. Dedicated fields in jobs/items/missions/clans/world-map/rules
      and events consume many entries; dialogue-qualified and rumor/title
      references have category checks. A format-wide audit of remaining
      string/archive consumers and save/persistence behavior is open.
      [Text format](../asset_pack.md#text-tables),
      [inventory](MOD_ID_INVENTORY.md).
- [ ] Complete the inventory audit against every author-selectable format:
      for each type, verify the declaration, every referring file/field,
      scope (global or table/sheet/map-local), limits and save representation.
      The partial inventory explicitly does not establish completeness or every
      cross-file reference; reconcile it with [the asset guide](../asset_pack.md)
      and mark unresolved formats without claiming they are audited.

  - [ ] Determine when an event selector can be tied to a new battle unit
        before validating cross-mod references; selectors may use live state.
  - [x] Track claims for free rumor IDs across changed records and bodies;
        support explicit title claims and owner-qualified requirements.
        [Validation](../changes/2026-12-25-mod-rumor-ids.json).
  - [ ] Protect rumor ownership across saves and audit remaining consumers of
        read events and other game flags.
- [ ] Give new assets an identity that includes their type, owning mod and
      local name or ID. Define how another mod refers to that identity and which
      supported file formats can express the reference. Keep existing unqualified
      names local to the mod that uses them.
- [ ] Specify and validate the dependency required for a reference or
      intentional override. Define what happens across dependency chains and
      when the target asset disappears in a version that still satisfies the
      manifest. Keep load ordering and misdeclared dependencies diagnosable.

  - [x] Check newly introduced event references to dialogue lines against the
        defining mod and its selected files, including transitive requirements,
        shared commands and `same_as`. Keep historical original uses unchanged.
        [Validation](../changes/2026-12-25-mod-dialogue-references.json).
  - [x] Check animation references to newly drawn frames against required
        owners and selected sheets, including cross-sheet steps and `same_as`.
        [Validation](../changes/2026-12-25-mod-animation-frame-references.json).
  - [x] Validate new uses of claimed rumor read flags in mission, rumor and
        clan records and supported event commands; validate explicit owner
        requirements after choices and updates. [Validation](../changes/2026-12-25-mod-rumor-ids.json).
  - [x] Support explicit owner-qualified requirements for fixed item, dialogue,
        sprite-frame and battle-unit IDs; check selected winners and removals.
        [Validation](../changes/2026-12-25-mod-fixed-asset-requirements.json).
  - [x] Check split-note references in sound instruments against required mods
        and selected definitions. [Validation](../changes/2026-12-25-mod-sound-instrument-ids.json).
  - [ ] Complete equivalent reference checks for the remaining ID types and
        investigate historical event uses and additional custom locales.
- [ ] Preserve the existing merge rules for edits to base game data. Define
      how to identify an intentional edit to another mod's asset when adopting
      the common ownership rules. Keep published instrument behavior compatible
      when moving legacy mods to those rules.

## Enforce the rules when mods are combined

- [ ] Validate the selected files for the active profile and options before
      merging. Report fixed ID collisions even when the definitions are identical
      or edit different fields. Include both mod IDs, the asset type and the
      affected ID or file path. Keep field-level winner choices separate from
      competing claims to a new ID.

  - [x] Detect independent claims to new fixed instrument IDs in each sound
        set; allow an intentional override through `requires` or the previously
        supported `after` rule. [Validation](../changes/2026-12-25-mod-sound-instrument-ids.json).
  - [x] Report disjoint-field claims to new item and sound-instrument IDs;
        validate partial required-item overrides and supported selected item-reference formats.
        [Validation](../changes/2026-12-25-mod-item-selected-ownership.json).
  - [x] Detect independent claims to a drawn new sprite frame on the same
        sheet; a direct dependent can edit it. Original frame edits retain the
        usual merge rules. [Validation](../changes/2026-12-25-mod-sprite-frame-ids.json).
  - [x] Detect independent claims to new battle-unit IDs; validate required
        partial overrides, consecutive units and selected winners.
        [Validation](../changes/2026-12-25-mod-battle-unit-ids.json).
  - [ ] Apply equivalent checks to the remaining fixed-ID types.
- [ ] Allocate free numbers deterministically for assets that can move and
      update all supported references, including numeric fields in binary files.
      Report how to resolve exhausted ID space or an unsupported reference.

  - [x] Reject a conflicting new song instrument if no free program number
        remains, with a diagnostic and dependent-mod exclusion. Preserve the
        published rules for identical definitions and intentional overrides.
        [Validation](../changes/2026-12-25-mod-instrument-exhaustion.json).
  - [ ] Complete allocation and exhaustion handling for the other ID types.
- [ ] Keep published IDs recorded in saves stable across updates, load order
      changes and mod removal or reinstallation. Verify existing saves on copies
      before introducing any persistent allocation or migration. See the [save-path audit](MOD_ID_SAVE_AUDIT.md).
- [x] Read-only startup save diagnostic: modded startup inspects a save-bound
      item-owner ledger and reports a conflict with the active pack. Unknown
      provenance is not promoted or assigned, and no ledger/save metadata is
      written by this path. The transaction backend, lifecycle integration,
      consent UI and Windows behavior remain open.
      [Save audit](MOD_ID_SAVE_AUDIT.md),
      [startup check](../../crates/recomp/src/mod_progress.rs),
      [play integration](../../crates/recomp/src/play.rs).
- [x] Startup diagnostic coverage distinguishes known conflicts from
      unrecorded and unknown provenance; focused Linux tests pass. It does not
      interpret unknown provenance as an owner or silently assign one.
- [x] Existing numbered cartridge save slots are included in the read-only
      startup diagnostic. Missing slots are skipped; known conflicts are named
      with their slot. Unknown/unrecorded provenance remains neutral. This does
      not switch or modify slots, write ledger metadata or add confirmation UI.
      [Slot scan](../../crates/recomp/src/mod_progress.rs),
      [play integration](../../crates/recomp/src/play.rs).
- [ ] Use the same ownership checks in `recomp assets check`, pack builds and
      game startup. Show what blocks a new mod or update in **System > Mods**
      before applying it. If a mod is skipped, leave its assets and dependent
      mods out of the active set on both fresh and cached starts.

## Acceptance tests and documentation

- [x] Closure pass for the frozen API-contract milestone: reconcile
      namespace, dependency/reference/options evidence against one representative
      end-to-end namespace (new items) and close covered subcriteria. The
      acceptance table above records the Linux/new-item scope and its limits.
      Save/lifecycle, Windows and complete-format backlog stay in their separate scope.
- [x] Namespace contract guardrails: runtime inventory/CLI, manifest fields,
      fixed-ID resolvers, named allocations, font slots, animation actions, event tasks and the new-language block have
      focused tests. Catalog namespace/API checks have a focused test suite.
      HD API 3 also has a focused guard. Current remaining namespace work is
      category ownership/references, font-sheet parts/new-language/HD selected options/save
      persistence and other save persistence,
      not basic API registration.
- [ ] Test two independent mods with the same local name, two mods that claim
      one fixed ID, and the same number in unrelated asset types or tables.
- [ ] Test a valid cross-mod reference and override, a missing or disabled
      dependency, an incompatible version, a removed asset and a dependency cycle.
- [ ] Verify deterministic results for repeated builds of the same set. Check
      that changing a profile, an option or an installed version refreshes the
      collision report and the pack.
- [ ] Verify a modded save through restart, update and rollback. Confirm that
      an item held by the player still resolves to its original owner while that
      mod is installed. On removal, verify that another mod cannot silently take
      its place in the saved inventory.
- [ ] Verify the author CLI and in-game diagnostics on Linux and Windows.
      Keep the published mod fixtures passing. Document supported ID types,
      dependency references, conflict recovery and any schema or Mod API changes
      in the [modding guide](../modding.md).

Start with the ID inventory, then test one more resource type end to end.
Keep the remaining types open until their declarations, references and
compatibility have been checked.
