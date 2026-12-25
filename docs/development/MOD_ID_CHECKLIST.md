# Mod dependencies and ID collisions

The loader should identify which mod defines a new asset, which mods refer to
it, and which mods intentionally change it. Independent additions should
coexist where the game can give them distinct IDs. If they claim the same fixed
ID, report the collision before their data can merge.

## What already works

- [x] Track mod IDs, version constraints and load order through `requires`.
      Skip a mod whose required dependency cannot load.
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

- [ ] Inventory every ID that authors can allocate. For each type, record
      where it is declared, all files and fields that refer to it, its scope
      (global or local to a table, sheet or map), its limits and whether it is
      written to a save. Start with new items, songs, samples, effects, instrument
      programs, dialogue entries and sprite frames. Check the remaining formats
      against the [asset guide](../asset_pack.md). See the [partial inventory](MOD_ID_INVENTORY.md).
- [ ] Give new assets an identity that includes their type, owning mod and
      local name or ID. Define how another mod refers to that identity and which
      supported file formats can express the reference. Keep existing unqualified
      names local to the mod that uses them.
- [ ] Specify and validate the dependency required for a reference or
      intentional override. Define what happens across dependency chains and
      when the target asset disappears in a version that still satisfies the
      manifest. Keep load ordering and misdeclared dependencies diagnosable.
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
- [ ] Allocate free numbers deterministically for assets that can move and
      update all supported references, including numeric fields in binary files.
      Report how to resolve exhausted ID space or an unsupported reference.
- [ ] Keep published IDs recorded in saves stable across updates, load order
      changes and mod removal or reinstallation. Verify existing saves on copies
      before introducing any persistent allocation or migration. See the [save-path audit](MOD_ID_SAVE_AUDIT.md).
- [ ] Use the same ownership checks in `recomp assets check`, pack builds and
      game startup. Show what blocks a new mod or update in **System > Mods**
      before applying it. If a mod is skipped, leave its assets and dependent
      mods out of the active set on both fresh and cached starts.

## Acceptance tests and documentation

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
