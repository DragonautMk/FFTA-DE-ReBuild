# Additional characters, clan members and races

The goal is to let independent mods add story-style characters, such as a
Vaan and Penelo mod, without replacing existing characters; increase the
number of members that can belong to the clan at once; and then let mods
create and use additional races. These are three related deliverables, not
interchangeable limits. Each checked item records a bounded result.

The texture-pack work has passed the Wine validation accepted for this
development phase. Native Windows remains unverified.

## Existing boundaries

- `gameplay.linked-metadata14` has 93 fixed 14-byte records with IDs 2–94;
  its validator fixes both the range and original source locations.
  [`metadata14.rs`](../../crates/gba-core/src/rom_data/metadata14.rs)
- `data/characters.json` edits those records. Numeric battle selectors still
  have the original range. Qualified battle selectors can use added characters.
  Events and recruit lists have additional character selectors.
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

- Race/job/ability ID map: [CHARACTER_RACE_ID_MAP.md](CHARACTER_RACE_ID_MAP.md).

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
  - [x] Define fixed claims and qualified battle references in
        [mod API 6](../asset_pack.md#additional-characters). Keep the original mod
        and stable key through direct overrides.
  - [x] Synchronize the local mod catalog with API 6, including the file
        and qualified reference checks. Catalog publication remains open.
  - [x] Asset packs can carry each added row's owning mod and stable local key.
        The pack decoder rejects duplicate IDs and identities, and snapshots
        distinguish changed owners or keys; old pack versions remain readable
        (`char-owner-pack-xbyo6_hg`). The EUR reader probe also passed using a
        version 3 pack with both the relocated rows and their identities
        (`char-table-owner-integrated-lr6m_c17`).
- [ ] Implement creation and runtime access beyond the original table without
      overwriting existing characters; include names, jobs, portraits, sprites,
      palettes and references from supported events and encounters.
  - [x] Add a low-level EUR relocation builder that preserves provided edits
        to original rows, fills unused gaps, and redirects the 14 probed literals.
        Synthetic bounds/offset tests and the original reader probe passed
        (`char-table-builder-qbbodft8`).
  - [x] Connect declarations to relocated rows and story names, pack ownership
        and battle templates. The original new-game routine appended IDs 95 and
        128 alongside all six original members in the controlled interpreter run
        (`char-original-starting-clan-dnp5b5zf`).
  - [ ] Extend event speakers and post-mission recruits. Those selectors retain
        their original bounds. `data/recruits.json` uses a fixed set of story
        names and the candidate kind distinguishes ordinary and story recruits.
    - [x] Verify all five original story-recruit duplicate checks against slot 50.
    - [x] Verify the original recruit constructor call at `080D6422` accepts
          relocated IDs 95 and 128 with the expected job and level. The stock
          EUR recruit table uses no candidate kind in 160–193.
    - [x] Route selected candidate kinds 160–193 to the EUR constructor for
          enabled IDs 95–128. Controlled tests cover both endpoints, disabled
          IDs, a duplicate in slot 50, and both original constructor paths.
    - [x] Compile qualified references in `data/recruits.json` through selected
          mod dependencies and emit the candidate rows and runtime dispatch
          together. See the [API 9 change record](../changes/2026-12-28-authored-character-recruit-data.json).
    - [x] Verify an actual post-mission offer and acceptance using a compiled mod.
          See the [EUR input replay](../changes/2026-12-29-authored-character-recruit-mission-replay.json).
    - [x] Verify encounter slot reuse after refusing a paged post-mission offer.
          See the [EUR mission 182 regression](../changes/2026-12-31-eur-paged-recruit-refusal.json).
    - [x] Compile candidate-specific equipment and mastered abilities with API 16.
          See the [issue 6 replay](../changes/2026-12-30-authored-recruit-loadouts.json).
    - [x] Verify the EUR event actor and portrait selector boundaries for
          added IDs. See [event speaker selectors](../rom_data_scripts.md#event-speaker-selectors-eur).
    - [x] Route registered `say` commands to the character lookup while
          preserving numeric actor-registry behavior at other addresses.
    - [x] Compile qualified event speaker references and their relocated
          command addresses. See the [API 10 record](../changes/2026-12-29-authored-character-event-speaker-compile.json).
    - [x] Verify the original actor-window and fallback portrait call arguments
          for an explicit speaker. See [the EUR proof](../changes/2026-12-29-authored-character-speaker-windows.json).
    - [x] Verify fallback portrait tile DMA, palette staging and OBJ submission
          for an authored speaker. See [the transfer proof](../changes/2026-12-29-authored-character-portrait-transfer.json).
    - [x] Verify the actor-backed and fallback portraits in a continuous EUR
          opening replay. See [the framebuffer regression](../changes/2026-12-29-authored-character-speaker-render.json).
    - [x] Run the API 10 compiler, speaker routing and portrait replay tests
          with a Windows executable under Wine. See [the validation record](../changes/2026-12-29-api10-windows-speakers.json).
    - [x] Prepare and test catalog validation for API 9 recruits and API 10 speakers.
    - [x] Deploy the catalog API update with runtime 1.5.0. See the
          [catalog and mod validation record](../changes/2026-12-29-mod-catalog-release-1-5-0.json).
- [x] Compile independent mods and a direct override with IDs 95 and 128.
      Verify load order, collisions, disabled options and missing dependencies.
      Start a new clan from the resulting pack in the original EUR interpreter
      and check all six original members plus the two authored characters.
      See the [change record][authored-characters].
- [x] Extend the authored character range with [mod API 11](../asset_pack.md#additional-characters).
- [x] Link [API 12 logical IDs through 9999](../asset_pack.md#additional-characters) into the existing runtime pool.
- [x] Raise the simultaneous EUR limit to 149 linked characters with API 13.
      See the [capacity and boundary checks](../changes/2026-12-29-expanded-live-character-pool.json).
- [x] Raise the live EUR limit to 160 with API 15. See the
      [recruitment, portrait and persistence checks](../changes/2026-12-29-wide-character-runtime-pool.json).
- [ ] Enable 9,999 additional characters in one EUR campaign.
  - [x] Support 9,999 definitions in an API 14 catalog, with stable logical
        IDs through 10093. See the [catalog checks](../changes/2026-12-29-character-catalog-9999.json).
  - [x] Prove wide story-name reverse encoding and locale rebinding through
        entry 266. [Direct lookup and tagged decode](../rom_data_text.md#eur-story-name-indices-beyond-255)
        handle entry 10105 in a controlled probe.
  - [x] Compile and resolve all 9,999 identities in one pack. Exercise
        encounter binding reuse for 161 distinct identities and round-trip
        the expanded cartridge. [Linux full-range check](../changes/2026-12-31-eur-full-character-profile.json)
        and [Windows executable checks under Wine](../changes/2026-12-31-eur-character-profile-windows-wine.json).
  - [ ] Verify when an encounter's and an event's byte slots can be rebound.
        Track units that survive those transitions, including recruits and the
        starting clan. Suspended or restored battles must recover the same bindings.
        [Giza Plains and encounter 69 prove controlled reuse through construction](../rom_data_gameplay.md#guest-character-ids-at-battle-return-eur).
        [One-pack snapshot bindings also pass the controlled replay](../rom_data_gameplay.md#paged-character-table-within-one-asset-pack-eur).
        [Controller progression from White Flowers to Desert Peril and snapshot restores](../changes/2026-12-31-eur-campaign-guest-slot-reuse.json)
        verify reuse under one campaign asset pack.
        [Save Now and Resume Battle](../changes/2026-12-31-eur-campaign-guest-suspend.json)
        verify the original suspend menu under the same profile.
        Defer the full in-game retry run until intensive validation resumes.
        Select a mission whose controller route reaches the pre-mission
        restore at `08066D4C`; verify the surviving authored bindings there.
  - [x] Remap occupied cartridge bindings within the same compiled pack.
        See the [EUR cartridge reload checks](../changes/2026-12-31-eur-cartridge-slot-remap.json).
  - [x] Verify the desktop backup and snapshot managers with real paged
        campaign checkpoints. `issue6-real-owned-backup-ktmzy69r` passes owned
        backup restore, copied snapshot import and Undo Load.
  - [ ] Defer the full desktop menu replay until intensive validation resumes.
        Restore the owned backup from the desktop menu, resume the battle
        from the title menu and check the same guest. Exercise the snapshot
        import and undo menu actions with the same profile.
  - [ ] Defer native Windows coverage of the full campaign replay until a
        native test environment is available and intensive validation resumes.
- [x] Compile and render named EUR portraits with independent palettes.
      See the [API 17 checks](../changes/2026-12-30-named-character-portraits.json).
- [x] Compile independent Party pictures for authored characters.
      See the [API 18 upload and refresh checks](../changes/2026-12-30-authored-party-images.json).
- [x] Link independent sprite sheets and verify the EUR animation and tile-room readers.
      See the [API 19 reader checks](../changes/2026-12-30-named-character-sprite-sheets.json).
- [x] Run a real Fight command with each independent sheet installed in the
      live actor and observe its tile and attack signals.
      See the [EUR Fight regression](../changes/2026-12-31-eur-named-sprite-fight.json).
- [x] Verify that the deployment constructor selects the authored character's
      primary sheet. See the [Giza deployment regression](../changes/2026-12-31-eur-named-sprite-deployment.json).
- [x] Verify automatic alternate sheet selection on entering water and restore
      the primary sheet when undoing the move.
      See the [Giza movement regression](../changes/2026-12-31-eur-named-sprite-water.json).
- [x] Verify that the Party preview changes with the selected job and the
      character retains its named battle sprite.
      See the [EUR job change regression](../changes/2026-12-31-eur-named-sprite-job.json).
- [ ] Validate APIs 11–19 on Windows and publish their catalog mappings with a supporting release.
- [x] Import a compatible cartridge save into an empty character mod profile
      via [the play command](../save_backups.md#character-mod-ownership).
      See the [EUR import verification](../changes/2026-12-30-import-character-profile-save.json).
- [ ] Verify save and snapshot identity in real gameplay across load-order
      changes, restart, update and removal, including wrong and missing owners.
  - [x] Add an isolated, save-byte-bound character identity journal. It
        rejects changed, missing and renumbered identities, preserves unknown
        provenance and recovers interrupted writes and copies. Eight synthetic
        tests and seven existing item-journal tests passed in the release binary
        (`char-save-owner-batch-q0qx96uu`); no actual saves were modified.
  - [x] Connect the shared journal to startup, autosave, exit, slot operations,
        backup and restore. Verify byte-bound ownership and unknown-provenance
        behavior in the release test binary. See the [change record][owned-saves].
  - [x] Save the two added members through the original EUR Flash writer and
        reload the resulting cartridge bytes into a fresh interpreter. Both IDs
        and story names survive, including a custom locale in the name test
        (`char-cartridge-roundtrip-6j8vt8xp`).
  - [x] Exercise cartridge and snapshot persistence for two authored characters,
        including member 50, across reordering, restart, numbered-slot copies,
        backup restoration and rejection of missing or conflicting owners.
        See the [combined save regression][combined-save].
  - [ ] Verify the in-window save, slot and recovery paths with a generated
        character mod on Wine and native Windows.

[owned-saves]: ../changes/2026-12-27-character-mod-save-lifecycle.json
[authored-characters]: ../changes/2026-12-27-add-authored-story-characters.json
[combined-save]: ../changes/2026-12-29-clan-fifty-owned-save-regression.json

## CHAR-2: more clan members

- [ ] Map the original clan array, capacity checks and every affected reader,
      writer, menu, recruitment, battle selection and save/restore path. Identify
      the actual memory and storage limits before choosing a supported capacity.
      Known consumers to include are the average-level routine `080CDAD8`, the
      mission roster builder `0806349C`, and the host's missing-item cleanup in
      `ffta_lost_items.rs`, which scans 24 unit records in the loaded save. These
      are starting points, not an exhaustive reader inventory.
  - [x] Locate the EUR cartridge roster loops. The writer at `0813F1D0`
        converts 24 name pointers to indices before publication and rebinds them
        afterward. The reader at `0813F588` also decodes exactly 24 roster
        records. The save writer computes the checksum over a 0x2FC4-byte block for the
        ordinary slots and a 0x3CA8-byte block for the suspend slot. Expanded
        storage must preserve these existing ranges and the item bag.
  - [x] Relocate the main menu's list and both dispatch lists. Verify the
        two original dispatch callers select the 27th unit and preserve the
        adjacent context fields. See the [roster-reader record][clan-readers].
  - [x] Resize the filtered-menu, equipment and event-picker callers of
        the common ordering routine. The original guest prefixes build their
        expanded outputs with bounded allocations. See the [ordering record][clan-ordering].
  - [x] Expand the Party screen's separate ordering list and display entries.
        Verify its allocation, ordering and seventh-row reads in the
        [Party record][clan-party].
  - [x] Provide conflict-free Party icon tiles and verify navigation and
        selection in the seventh row during a game. See [Party icons][party-icons].
- [ ] Design and implement expanded storage and iteration, including safe
      migration and compatibility with ordinary saves and snapshots. Existing
      24-member behavior must remain correct with the feature disabled.
  - [x] Verify the 27-member workspace, Flash transport, legacy slot import,
        snapshot isolation, rejected damaged reads and preview behavior in the
        release interpreter. See the [storage record][clan-storage].
  - [x] Reserve and verify a distinct experimental 50-member workspace,
        preserving the 27-member layout and rejecting cross-layout snapshots.
  - [x] Verify isolated EUR 50-member admission, count, lookup and compaction.
  - [ ] Implement and validate persistent 50-member saves, migration from
        stock and 27-member saves, and protection when the mod is disabled.
        Account for the game's selected Flash sectors, save generation, profile
        size checks, backup/restore and older runtimes.
    - [x] Test an isolated generation-bound storage codec and stock/27 import.
    - [x] Verify its logical-image binding against all three EUR save paths.
    - [x] Test opt-in cartridge backing, legacy record import and format guards.
    - [x] Test staged cartridge/roster commits, rollback and pending snapshots.
    - [x] Guest save hooks in `clan_fifty_hooks.rs` keep the live, loaded and
          pre-mission copies of all 50 members, with digest and Flash-failure checks.
    - [x] Verify original and 27-member saves load and migrate at the next save
          with the EUR interpreter in a managed unit.
    - [x] Integrate desktop save profiles and backup/restore for the 50-member layout.
          See the [desktop profile record](../changes/2026-12-28-clan-fifty-desktop-profiles.json).
  - [ ] Expand the 50-member Party, icon allocation, roster consumers and
        deployment paths; test and publish the resulting mod.
  - [ ] Remaining 50-member work, from static analysis:
    - [x] Share the ordering, menu and dispatch layout between 27 and 50
          members and exercise dispatch candidate selection at slot 50.
    - [ ] Close the remaining paths in the [24-slot inventory](#char-2-24-slot-inventory).
    - [x] Expand Party rows, icon allocation and cursor handling. Verify
          navigation to member 50, dismissal and return to the world map.
          See the [50-member Party record][clan-fifty-party].
    - [x] Replay EUR recruitment, paid dispatch and mission return using member 50.
    - [x] Extend the battle setup, restoration and scripted clan flag
          routines. Verify slot 50 at the relevant guest boundaries.
    - [x] Relocate the ordinary battle deployment list and select and deploy
          member 50 in the EUR Giza Plains replay.
    - [x] Verify the scripted battle exit's removal and survivor count at slot 50.
    - [x] Verify member 50's AP, equipment and return to Party through
          the EUR Giza Plains replay with a controlled battle outcome.
    - [x] Integrate and validate the local installable `clan_capacity = 50` mod.
    - [x] Publish [Clan Expansion 50 v0.1.0][clan-fifty-release] in the mod catalog.
    - [ ] Verify the API 8 release on Windows and check compatibility with the other catalog mods.
  - [ ] Test two suspected 27-member faults, not reproduced at runtime: Party
        rows from the 25th share cursor sprites; some loads or copied saves may
        lose members beyond the 24th.
  - [x] Recover the Party, dispatch and pub fixtures through the original
        validation receipts and rerun their 27-member tests.
  - [x] Wire the storage to the API 7 mod. Verify mixed stock and expanded
        slots, save-profile routing and refusal with the mod disabled.
        See [Clan Expansion][clan-runtime].
- [x] Package, verify and publish [Clan Expansion 0.1.0][clan-release] as a
      separately installable API 7 preview.
- [ ] Test filling past the original boundary, scrolling and selection,
      recruit/dismiss, deployment and return, restart and save/load, including
      empty, full, overflow and mod-removal cases. Preserve user saves during tests.
  - [x] Dismiss member 27 from the Party detail menu and return to the world
        map with restored tiles and an unchanged item bag. See [Party icons][party-icons].
  - [x] Return member 27 from a real EUR dispatch with the original AP and
        item rewards. See [Dispatch return][clan-return].
  - [x] Accept a recruit into slot 27 and pay to dispatch the 27th member
        in the EUR pub. See [Recruitment and dispatch][clan-admission].

[clan-storage]: ../changes/2026-12-28-clan-capacity-workspace-and-flash.json
[clan-readers]: ../changes/2026-12-28-clan-roster-readers.json
[clan-ordering]: ../changes/2026-12-28-clan-ordering-callers.json
[clan-party]: ../changes/2026-12-28-clan-party-rows.json
[clan-fifty-release]: https://github.com/DragonautMk/ffta-mods/tree/mod/clan-expansion-50
[clan-fifty-party]: ../changes/2026-12-28-clan-fifty-party.json
[party-icons]: ../changes/2026-12-28-clan-party-icons-and-dismissal.json
[clan-return]: ../changes/2026-12-28-clan-dispatch-return.json
[clan-admission]: ../changes/2026-12-28-clan-recruit-and-dispatch.json
[clan-runtime]: ../changes/2026-12-28-clan-expansion-mod-runtime.json
[clan-release]: https://github.com/DragonautMk/ffta-clan-expansion/releases/tag/v0.1.0

### CHAR-2: 24-slot inventory

European ROM offsets in hexadecimal; add `0x08000000` for the address. This
The inventory started with 26 candidates and 8 additional function groups.
Static matches may be incomplete. Confirm the array, stride, bound and
downstream pointer or buffer use before patching a candidate.

Roster-reader audit:

| Function     | Bound        | Notes                                                                                                                                                                                                                                                                                           |
| ------------ | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 19fbc        | 19fe4, 1a008 | Extended and exercised at member 50, with the original mission pointer.                                                                                                                                                                                                                         |
| 242cc        | 24310        | Covered by the shared reset at `0809e068`.                                                                                                                                                                                                                                                      |
| 2eaec        | 2eaf0        | Roster loop extended. The separate guest loop keeps its original base and length.                                                                                                                                                                                                               |
| 2ebfc        | 2ec0c        | Roster literal and bound extended.                                                                                                                                                                                                                                                              |
| 2ee68        | 2eea6        | Tested the reset at member 50 and the separate bank of twelve guest units.                                                                                                                                                                                                                      |
| 2f120        | 2f18c        | Member 50 matched by its mission reference.                                                                                                                                                                                                                                                     |
| 31324        | 313c4        | Inner roster loop tested at member 50. The 24-entry outer list at 313d0 keeps its original bound.                                                                                                                                                                                               |
| 31600        | 31bc0        | Roster update extended. Full event execution remains open.                                                                                                                                                                                                                                      |
| 48904        | 4912e        | The dispatch result lookup reaches member 50, and both result branches publish its relocated pointer. A missing mission match exits without using an out-of-range index. |
| 64204        | 6423c, 6426a | Both selection branches reach member 50 and accept original pointers for the first 24 records.                                                                                                                                                                                                  |
| 98930 (site) | 98932        | Covered by the shared reset at `0809e068`.                                                                                                                                                                                                                                                      |
| 9a2bc        | 9a35e        | Battle setup clears bit 0 for 50 clan members and the original guest bank.                                                                                                                                                                                                                      |
| 9c9f8        | 9ca16        | Live restoration reaches slot 50 at the battle-object callback; an unrelated buffer retains the original scan.                                                                                                                                                                                  |
| bb988        | bb9e0, bba26 | The relocated selector lists all 50 eligible members and retains member 50 when the EUR Giza Plains battle starts. |
| cd74c        | cd7ce, cd7d8 | Duplicate candidate search covers slot 50 before the separate 12-unit guest scan. |
| d0670        | d06b2        | The flag scan finds an eligible unit in member slot 50.                                                                                                                                                                                                                                         |
| d6a3c        | d6a4a        | The occupancy scan uses the full roster. Its event behavior remains open.                                                                                                                                                                                                                       |
| 12611c       | 1261d4       | Script marks both an original roster pointer and slot 50. Guest pointers miss.                                                                                                                                                                                                                  |
| 127350       | 12736e       | Covered by the shared reset at `0809e068`.                                                                                                                                                                                                                                                      |
| 127924       | 127a8e       | Script clears both pending clan flags at slot 50.                                                                                                                                                                                                                                               |
| 127dc4       | 127ed0       | Script finds a pending unit at slot 50 and preserves the original pointer for stock units.                                                                                                                                                                                                      |
| 127fa4       | 127fe4       | The marked-unit search uses the 50-member roster. Full event execution remains open.                                                                                                                                                                                                            |
| 128a90       | 128a92       | The participation sweep marks member 50 for mission AP. The controlled Giza replay earned the original reward and returned to Party. |
| 1293f0       | 1293f8       | Scripted exit removes marked members through slot 50 and preserves the result word and guest bank. |
| 2f020        | 2f04e        | The inner survivor scan reaches slot 50. The 24-entry outer list keeps its original bound. |
| 12fc54       | 12fcf6       | The original loop is followed by cleanup of the matching live or staged overflow. An unrelated buffer keeps the original 24-record scope.                                                                                                                                                       |
| 135830       | 13584c       | Pointer membership accepts original stock pointers and aligned expanded roster pointers. Tests reject the bag, guest array and non-record pointers.                                                                                                                                             |

To recheck; some constants may be unrelated to the roster:

| Function | Constants or reason                                                                                                                                                                          |
| -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 78dd0 | 79200 counts all 50 records. 78e8a, 78e92, 78eaa, 7948e, 7950a and 797d6 are UI state transitions. |
| 79e5c | 7a576 and 7aa92 count all 50 records. 7ae40 bounds a UI scroll position at 030009E0 + 0x164. |
| 7b0bc | 7b42a counts all 50 records. 7b12e and 7b62c are UI state values; 7b3c2 supplies an initializer argument. |
| 82bd8 | 83240 counts all 50 slots and 83252 gates the recruit copy. The destination at 02002C78 comes from the free-slot helper via 125DDA. 82c52 and 832f6 are UI states; 82efc, 83152, 83160, 831b8 and 831c6 supply UI initializer arguments. |
| 89324 | 89400, 894f0, 89564, 895ca, 8962e, 89692, 896a2, 89702 and 89780 supply UI initializer arguments. |
| 9e22c | Wrapper passes the live game base to the already extended restoration routine at 9c9f8. |
| 125c70 | 125cf2 and 125d46 read the active mission halfword at 02003C28. 125dda uses the expanded free-slot helper. |
| 12fd94 | 12fe4c calls the extended mission cleanup on the staged save. The surrounding loops traverse seven mission roots and 64 mission descriptors. |

Leave the 24-entry list at `0x02003C3C` unchanged: it is not the roster.
Offsets of about 0x1940-0x3410 from the alias base fall in the overflow area
and need their literals rebased.
The constants at 3694a, 89ab6 and 7a50e are passed to the UI initializer
`08011838`, which stores them in its UI context at `+0x1a`. They are not
roster iteration limits.

## CHAR-3: race management and creation

- [x] Map race IDs, categories, jobs, equipment, abilities, palettes, sprites,
      portraits, recruitment, laws and UI consumers; distinguish existing
      playable races from monster categories and reserved values.
  - [x] Map stock race IDs and mod-owned slots; distinguish playable races,
        monster categories, the special Judge category, empty rows and
        unmapped values.
  - [x] Map stock physical job IDs, names, race fields and kind values for
        the five playable races, monster categories, empty rows and special
        Judge/story/battle rows.
  - [x] Map stock ability-bank owners, row counts and sparse-entry behavior;
        verify the special Judge sequence.
  - [x] Enumerate every stock ability entry in row order for all 23 banks,
        including repeated, sparse and empty entries.
  - [x] Classify stock ability rows by the six project kind labels and
        summarize per-bank counts.
  - [x] Map stock equipment-set ownership for player, monster, special,
        story and Judge rows; record the Viera ribbon exception.
  - [x] Map stock sprite, clan/enemy unit and portrait palette fields by
        race category, including zero-field special rows.
  - [x] Map stock sprite, alternate sprite and portrait IDs by race
        category, including absent alternate sprites and zero-field rows.
  - [x] Map stock ordinary recruit lists, race-specific/mixed coverage,
        story recruits and the absence of monster/Judge stock lists.
  - [x] Map stock race-damage laws, the monster special case and
        general healing laws; record the law 77 second-parameter discrepancy.
  - [x] Map known stock UI consumers: Change Jobs, class list, ability
        list, recruit, law, Party/job metadata and internal race labels.
  - [x] Map equipment, abilities, palettes, sprites, portraits, recruitment,
        laws and UI consumers for each race category as a bounded source map.
  - [x] Verify ability descriptor relocation and the original constructor's
        race count store on EUR.
  - [x] Identify the Change Jobs row gate and verify the original class
        candidate comparison and scan range on EUR.
  - [x] Verify original eligibility, mastery and the twelve-entry list capacity
        using explicit higher job slots in an isolated race-24 pack.
  - [x] Verify independent appended EUR job slots through original descriptor,
        reverse lookup and class list readers.
  - [x] Exercise the original Change Jobs menu with an appended job on the
        retained EUR campaign checkpoint in scratch memory.
  - [x] Isolate race-24 class discovery from stock flags and verify snapshot
        reload on the stock-size EUR probe.
  - [x] Reevaluate race-24 class requirements after AP mastery in the original
        reward handler.
  - [x] Emit a host event only for classes with prerequisites newly
        discovered by the original AP reward handler.
  - [x] Verify per-slot discovery persistence in the stock-size EUR cartridge
        probe, including legacy loads and damaged extension refusal.
  - [x] Surface class-specific unlock notices in the desktop draft frontend.
  - [ ] Integrate discovery into production saves with stable mod ownership.
    - [ ] Carry per-save discovery flags in the normal production cartridge
          save payload, not only the isolated `FFRACE02` probe.
          Source boundary: `build_owned_races_with_stock_edits` currently
          always calls `race_save_probe::build`; `build_owned_races_probe`
          reaches the same function. Production and controlled probe builds
          therefore need separate build modes. The isolated probe keeps
          `FFRACE02` at suspend offset 0x3ca8. A normal production save can
          use the unused stock-size tail at 0x3fc0: marker 8 bytes, owner
          binding 32 bytes and discovery flags 16 bytes through 0x4000.
          A normal production build mode should reuse the probe write/read
          overlay logic with a separate trailer address and 0x4000 read size:
          write clears/copies the stock-size payload, selects the loaded/retry/
          current discovery source, writes marker/binding/flags at 0x3fc0,
          then Flash-writes 0x4000; read loads 0x4000, accepts no marker as
          legacy, rejects `FFRACE01`, rejects `FFRACE02` with mismatch, and
          for equality copies saved flags to the loaded workspace and current
          slot discovery state. Probe build keeps the existing 0x3ca8 trailer.
    - [ ] Bind normal production saves to the stable race/job owner
          fingerprint and refuse mismatched/unknown ownership safely.
          Current save ledger routing sends `race_binding` to
          `race_save_probe::validate_binding`, which accepts only the isolated
          64 KiB `FFRACE02` Flash image. A normal production cartridge save
          payload is not yet bound by this path.
          Existing tests cover probe binding, wrong-owner encode, attach,
          selected folders, save path and validator at `0xca8`; the
          `race_ability_bank` probe test covers raw Flash/damaged trailer.
          No test covers normal marker `0x3fc0`, normal binding, legacy normal
          save or unbound normal marker.
          Current host behavior: `validate_binding` scans only `0xca8`, so a
          normal 64 KiB save with marker/binding at `0x3fc0` is ignored.
          No marker, `FFRACE01` and `FFRACE02` with mismatch are all accepted
          by that path; normal binding equality is likewise not checked.
    - [ ] Preserve legacy stock loading, migration and refusal behavior
          while adding the production discovery extension.
          Current runtime probe read accepts no marker as legacy and clears
          flags. It rejects `FFRACE01` unbound marker; host
          `validate_binding` rejects `FFRACE01` too. Normal production save
          migration/refusal has no equivalent test.
- [x] Define mod-owned race IDs and dependencies, collision/override and save
      semantics; integrate their contract into the shared mod API inventory.
  - [x] Bind an isolated EUR race and its appended class IDs to stable mod
        identities in the draft compiler and Flash generations.
  - [x] Resolve selected definitions in the isolated author check and validate
        dependency visibility and overrides across mods.
  - [x] Compile qualified class prerequisites and verify original mastery
        checks against the generated table.
  - [x] Build and attach an explicit desktop race pack with its own
        campaign save family.
  - [x] Attach the selected draft profile from normal desktop mod folders
        using the same campaign binding as an explicit pack.
  - [x] Combine stock job, stock item and menu label edits with a race draft
        using shared extension allocation and the relocated stock job table.
  - [x] Compose edited stock and authored class prerequisites in one table
        and exercise both classes through the original eligibility reader.
  - [x] Combine ordinary and race lesson edits by field and diagnose
        incompatible assignments, costs and edited item teaching.
  - [x] Register supported race and job namespaces in Mod API 20 and use
        the desktop compiler for standard author checks and pack builds.
  - [x] Export the EUR editor schema for API 20 race definitions and
        associate it with the authoring file.
  - [x] Integrate additional asset families with the race compiler:
        named primary/alternate sprites, portraits and class-owned Party
        images use selected mod dependencies and the existing named builders.
- [ ] Implement editing existing races and defining additional races with the
      required jobs, abilities, equipment and presentation. Reject missing or
      incompatible references with actionable diagnostics.
  - [x] Author a display name for an added class and verify it through the
        original localized name reader and Party menu.
  - [x] Author independent mastery costs for stock and added EUR race banks.
        Verify stock-only and combined packs through the original AP award.
  - [x] Reassign compatible abilities in stock and added race banks and
        verify the original descriptor and equipped-reaction readers.
  - [x] Author equipment and mastered abilities for added-race starters and
        recruits and verify both loadouts after Flash reload.
  - [x] Compile independent primary and alternate sprites and portraits for
        added classes and exercise the original EUR graphic readers.
  - [x] Observe the named primary sprite upload during EUR Giza deployment
        and the authored portrait pixels in Party unit details.
  - [x] Compile class-owned Party images and verify the original grid upload
        and single-icon refresh after an added class change.
  - [x] Confirm a Move into water and verify alternate walking and idle
        sprite requests and the named tile upload.
  - [ ] Exercise named sprite animations for class actions through ordinary input.
    - [x] Extend the original F09 Cure Action replay to the named-art
          fixture and assert named-sheet selection plus named-tile upload
          during the ordinary-input class action.
    - [ ] Run the protected replay with the private EUR ROM, matching dataset
          and original Action checkpoint; verify the named action animation
          and retain the evidence.
- [x] Verify two independent race mods, cross-mod references and overrides,
      disabled dependencies, exhaustion and save lifecycle. Exercise an added
      race through creation/recruitment, menus and battle.
  - [x] Exercise original New Game construction and cartridge reload with a
        named added class as the seventh clan member.
  - [x] Verify the original mission draw, accept handler and Flash reload with
        an added-race recruit in a saved EUR draft campaign.
  - [x] Deploy an added-race unit in EUR Giza Plains, reach the original
        rewards and verify the same unit on return to Party.
  - [x] Replay acceptance and refusal in the EUR recruitment UI and verify
        that Party lists the accepted added-race member.
  - [x] Compile two independent EUR draft race mods, create and recruit
        members of both races, compare their class lists and reopen them from
        the same Flash save. Preserve the single-race binding.
  - [x] Confirm a basic Fight from the original EUR forecast with an added
        race and class, comparing damage and animation to the stock class.
  - [x] Cast an assigned Cure through the original class command, target
        selection, forecast and confirmation with an added-race unit.

## Completion

- [ ] Validate applicable original behavior and unchanged saves against the
      project's [original-code-first workflow](ORIGINAL_CODE_WORKFLOW.md); keep
      any unmatched behavior explicitly partial.
  - [x] Stock-size legacy save loading and race owner-binding lifecycle:
        original keys, different-owner refusal, staging/retry/corrupt checks
        and two-race cold reopen/refusal under a single-race pack.
  - [ ] Validate the full applicable original behavior and unchanged saves
        against the original-code-first workflow; keep unmatched behavior
        explicitly partial.
- [ ] Validate runtime, author CLI, dependency diagnostics and save lifecycle
      on Linux and Windows; distinguish Wine from native Windows.
  - [x] Linux public API author check requires API 20 and accepts API 20.
  - [x] Linux runtime, dependency diagnostics and save lifecycle for draft
        races are covered by the two-race guest/Flash, resolver, folder
        activation and owner-binding evidence.
  - [x] Run the public API author diagnostic under Windows GNU/Wine 10:
        API 19 rejects the public schema and API 20 accepts it.
  - [ ] Validate runtime, dependency diagnostics and save lifecycle on
        native Windows; distinguish Wine from native Windows.
- [ ] Update the modding guide, schemas, API/catalog inventory, change record
      and this checklist as each integrated result is verified.
  - [x] Update the modding guide, editor schema, API namespace inventory,
        change record and this checklist for the integrated race/job results.
  - [ ] Publish the public catalog API 20 race/job namespace with the next
        project release and verify catalog/runtime parity. The user deferred
        publication now as unnecessary. The local catalog clone is dirty and its
        latest commit is API 3. Its `config.json` namespace list and
        `test_namespace_contracts` expected set lack `authored-race` and
        `authored-job`; `index.py` has no race/job namespace or file check.
        Runtime inventory and runtime exact-set test contain both API 20
        entries. A separate `/tmp/ffta-mods-api20` worktree from the same API 3
        HEAD carries the current dirty catalog baseline plus API 20 namespace,
        file-area, public-schema and exact-set changes. Its 11 catalog tests
        PASS, including API 19 refusal, API 20 acceptance and probe-schema
        refusal. Publication with the next project release and authenticated
        catalog/runtime parity remain open.
