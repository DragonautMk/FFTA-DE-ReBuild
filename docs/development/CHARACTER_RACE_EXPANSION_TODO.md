# Additional characters, clan members and races

The goal is to let independent mods add story-style characters, such as a
Vaan and Penelo mod, without replacing existing characters; increase the
number of members that can belong to the clan at once; and then let mods
create and use additional races. These are three related deliverables, not
interchangeable limits. No part is implemented or accepted by this checklist.

The texture-pack work has passed the Wine validation accepted for this
development phase. Native Windows remains unverified.

## Existing boundaries

- `gameplay.linked-metadata14` has 93 fixed 14-byte records with IDs 2–94;
  its validator fixes both the range and original source locations.
  [`metadata14.rs`](../../crates/gba-core/src/rom_data/metadata14.rs)
- `data/characters.json` edits those records; battle `character` fields accept
  at most 94. Events and recruit lists have additional character selectors.
  [`record_assets.rs`](../../crates/gba-core/src/rom_data/record_assets.rs),
  [`battle_assets.rs`](../../crates/gba-core/src/rom_data/battle_assets.rs)
- The documented EUR clan array has 24 slots at stride `0x108`. This is a
  guest-memory layout with readers and writers, not merely a menu limit.
  The byte immediately following the 24th slot, `0x02001940`, is the item
  bag: appending a 25th record in place would overlap it.
  [Clan evidence](../rom_data_gameplay.md#battle-unit-fields),
  [bag access](../../crates/gba-core/src/ffta_lost_items.rs).
- Jobs contain a race field which is currently not editable in the record
  format; race ability lists and names have fixed tables. The current race
  catalog includes monster categories as well as playable races.
  [`record_assets.rs`](../../crates/gba-core/src/rom_data/record_assets.rs),
  [`ability_assets.rs`](../../crates/gba-core/src/rom_data/ability_assets.rs)

## CHAR-1: new character definitions

- [x] Inspect the [Vaan/Penelo mod](https://github.com/KilianDargel/ffta-sky-pirate-vaan)
  without modifying it. Its README and `data/characters.json` identify
  character IDs 0076 and 0093, sprites 0058 and 0055, portraits 0100 and
  0067, and recruit list `quin` as replacements. Its current Vaan recruit is
  a generic Thief; enabling new definitions alone does not migrate that mod.
- [ ] Inventory original character ID widths, reserved/sentinel values and all
  readers/writers in events, recruitment, battle, graphics and dialogue.
  Prove the supported region and safe expansion boundary before using IDs.
  - [x] On the exact EUR ROM, a temporary pack redirects the 11 authenticated
    table literals to an extension containing original rows and synthetic IDs
    95 and 96. The interpreter reads five getter results for IDs 2, 94, 95
    and 96 and reaches the initializer prefix for the two added IDs with and
    without a job override; memory guards pass. The getter cases also pass with
    native translation and interpreter fallback (34 native block dispatches).
    This does not establish a global ID range, native construction, full
    initialization or save support.
    [Test](../../crates/recomp/src/rom_data/metadata14_tests.rs).
  - [ ] Cover three further EUR base-pointer uses found after that probe:
    `08073C3A` (palette fields), `0808AAB8` (job byte), and `0812983A`
    (portrait fields). Their literal loads and original target are authenticated;
    interpreter paths with seeded entry conditions pass for IDs 2, 94, 95 and
    96 when all 14 literals are redirected. The portrait selector accepts
    2–128 at its checked branch; tests cover 1, 2, 128 and 129. Actual scene
    reachability and complete routines remain unverified. A separate Linux
    harness observed native redirected pointer and indexed reads for palette and
    job, plus the job store, for the four IDs on fresh machines
    (`char-table-callback-isolation-g_ghfh5f`); the integrated regression also
    passed (`char-table-native-isolated-wnw8bc41`). Native portrait execution
    and event-adjacent fallback remain unverified.
- [ ] Define a namespaced character identity and allocation contract using the
  shared [mod dependency and ID checklist](MOD_ID_CHECKLIST.md): collisions,
  explicit overrides, references, selected options, exhaustion and updates.
  Review the API level and catalog together; do not silently reuse frozen names.
  A candidate is a fixed numeric claim owned by a mod and a stable local key:
  independent definitions of the same number collide, and a direct dependent
  may edit its owner's definition without taking ownership. Persist the mapping
  with the save and retain reservations when content is removed. This avoids
  changing a character's number merely because mod order changes, but the
  supported number range and missing-content behavior still require proof.
  - [x] Asset packs can carry each added row's owning mod and stable local key.
    The pack decoder rejects duplicate IDs and identities, and snapshots
    distinguish changed owners or keys; old pack versions remain readable
    (`char-owner-pack-xbyo6_hg`). This metadata is not yet populated from mods
    or enforced for cartridge saves. The EUR reader probe also passed using a
    version 3 pack with both the relocated rows and their identities
    (`char-table-owner-integrated-lr6m_c17`).
- [ ] Implement creation and runtime access beyond the original table without
  overwriting existing characters; include names, jobs, portraits, sprites,
  palettes and references from supported events and encounters.
  - [x] Add a low-level EUR relocation builder that preserves provided edits
    to original rows, fills unused gaps, and redirects the 14 probed literals.
    Synthetic bounds/offset tests and the original reader probe passed
    (`char-table-builder-qbbodft8`). It is not connected to a mod format,
    does not validate character references or ownership, and does not prove a
    generally safe ID range.
  Recruitment is a separate consumer: `data/recruits.json` currently accepts
  a fixed set of story names, and the original candidate kind distinguishes
  ordinary recruits from story characters. Event speakers and battle templates
  also validate against the original character range. A new record alone will
  not make a new character recruitable or referenceable in these formats.
- [ ] Verify independent mods, an authorized dependent, missing or disabled
  references and boundary IDs. Show two synthetic added characters alongside
  existing ones in a real game flow, not only in a parser or generated pack.
- [ ] Preserve identities in saves and snapshots across load-order changes,
  restart, update and removal; define safe diagnostics for missing content.
  The existing item ownership journal is a useful transactional example, but
  its writer is not connected to the game-save lifecycle. Startup currently
  only reads it for item diagnostics. Character ownership must cover normal
  writes, slot switching and copies, backup/restore and snapshots together;
  copying that startup check alone would leave saves unprotected. Snapshot
  identity already incorporates the selected pack's content, but this does not
  preserve cartridge-save character ownership.
  - [x] Add an isolated, save-byte-bound character identity journal. It
    rejects changed, missing and renumbered identities, preserves unknown
    provenance and recovers interrupted writes and copies. Eight synthetic
    tests and seven existing item-journal tests passed in the release binary
    (`char-save-owner-batch-q0qx96uu`); no actual saves were modified.
  - [ ] Connect the character journal to every save, switch, copy, backup and
    restore path, and provide explicit handling for unknown provenance. Its
    checks refuse missing, reassigned or renumbered saved identities. A shared
    journal now acquires both legacy locks, imports matching legacy records and
    publishes both namespaces together; the existing item startup diagnostic
    reads the shared record when present. The shared and legacy journal tests
    plus the progress diagnostics passed in the release binary
    (`char-shared-save-batch-32tiyzay`). Its full integration with gameplay
    saves and backups remains open. All participating save writers must hold
    the shared lock; a preimage check alone cannot prevent an external writer
    from changing the file immediately before replacement. Resolve path
    aliases and legacy sidecar locations before relying on those locks for
    production saves.
  - [ ] Connect the ownership-aware backup and restore operations to gameplay
    and verify them there. Their internal path copies both maps, rejects stale
    or incompatible identities and preserves older raw backups as unknown.
    Until all save paths are connected, normal gameplay refuses packs with
    character owners; benchmark mode still runs without writing saves.
    Synthetic backup, ownership and progress tests passed together in the
    release binary (`char-owned-backup-batch-dqqeqvd1`); the in-game gate and
    native Windows behavior were not exercised.
  - [ ] Connect the ownership-aware session and slot operations to gameplay.
    The internal path tracks the save preimage, backs up an overwritten slot,
    copies live cartridge bytes without changing the source and rejects a
    conflicting or aliased destination. Gameplay still uses the guarded legacy
    path until the remaining save lifecycle and path alias checks are complete.
    The release binary passed 13 slot, 15 backup, 27 ownership and six progress
    tests (`char-owned-slots-batch-l0utx6te`); one existing private-resource
    test was ignored. The symlink case was tested on Linux only.

## CHAR-2: more clan members

- [ ] Map the original clan array, capacity checks and every affected reader,
  writer, menu, recruitment, battle selection and save/restore path. Identify
  the actual memory and storage limits before choosing a supported capacity.
  Known consumers to include are the average-level routine `080CDAD8`, the
  mission roster builder `0806349C`, and the host's missing-item cleanup in
  `ffta_lost_items.rs`, which scans 24 unit records in the loaded save. These
  are starting points, not an exhaustive reader inventory.
- [ ] Design and implement expanded storage and iteration, including safe
  migration and compatibility with ordinary saves and snapshots. Existing
  24-member behavior must remain correct with the feature disabled.
- [ ] Package the clan-capacity expansion as a separately installable mod;
  verify its version, dependencies, installation and removal behavior, then
  publish the verified mod as requested. Do not publish an untested pack.
- [ ] Test filling past the original boundary, scrolling and selection,
  recruit/dismiss, deployment and return, restart and save/load, including
  empty, full, overflow and mod-removal cases. Preserve user saves during tests.

## CHAR-3: race management and creation

- [ ] Map race IDs, categories, jobs, equipment, abilities, palettes, sprites,
  portraits, recruitment, laws and UI consumers; distinguish existing
  playable races from monster categories and reserved values.
- [ ] Define mod-owned race IDs and dependencies, collision/override and save
  semantics; integrate their contract into the shared mod API inventory.
- [ ] Implement editing existing races and defining additional races with the
  required jobs, abilities, equipment and presentation. Reject missing or
  incompatible references with actionable diagnostics.
- [ ] Verify two independent race mods, cross-mod references and overrides,
  disabled dependencies, exhaustion and save lifecycle. Exercise an added
  race through creation/recruitment, menus and battle.

## Completion

- [ ] Validate applicable original behavior and unchanged saves against the
  project's [original-code-first workflow](ORIGINAL_CODE_WORKFLOW.md); keep
  any unmatched behavior explicitly partial.
- [ ] Validate runtime, author CLI, dependency diagnostics and save lifecycle
  on Linux and Windows; distinguish Wine from native Windows.
- [ ] Update the modding guide, schemas, API/catalog inventory, change record
  and this checklist as each integrated result is verified.
