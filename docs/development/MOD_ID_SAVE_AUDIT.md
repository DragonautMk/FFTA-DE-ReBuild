# New item IDs and cartridge progress

This audit traces the current desktop implementation. Its purpose is to define
the remaining ownership work in [the checklist](MOD_ID_CHECKLIST.md).

## Current behavior

- New items use numbers 601–999. The mod builder rejects two independent
  active definitions of the same number. A directly required mod may override
  the owner's item. Numeric references in a dependent are validated against
  the items supplied by its dependency graph. See
  [mods.rs](../../crates/recomp/src/mods.rs) and
  [new_item_assets.rs](../../crates/gba-core/src/rom_data/new_item_assets.rs).
- Cartridge progress stores item numbers. The game removes unknown new items
  while loading a save, before the original code can consume them. If another
  active mod defines the same number, the existing loader sees a known number.
  Its owner is not recorded in the cartridge. The
  [game-data guide](../asset_pack.md#add-an-item) describes these paths.
- At a desktop start with a nonempty mod pack, [play.rs](../../crates/recomp/src/play.rs)
  selects the profile's modded save. It calls
  [mod_progress.rs](../../crates/recomp/src/mod_progress.rs), which records the
  active mod IDs and versions in a sibling file. A missing mod or changed
  version triggers a raw save copy before loading. A change to the set returns
  a notice for missing mods.
- That record stores the most recent active list, not the item IDs each mod
  owned. A missing or unreadable record is treated as an empty list. A copy in
  SaveBackups/before-mod-changes holds raw save bytes. Opening progress without
  the old mod and later enabling another mod with the same item number does not
  leave enough information in this record to identify the original owner.
- [game_saves.rs](../../crates/recomp/src/game_saves.rs) can switch and copy
  numbered cartridge saves while the game is running. It works on cartridge
  bytes and does not run the startup mod-history check for each destination.
  [save_backups.rs](../../crates/recomp/src/save_backups.rs) restores a verified
  raw save and prepares a clean boot; it has no item-owner metadata.
- A manually selected assets path takes the place of the mod folder.
  The startup history check runs only when a mod folder is active. Sessions
  without an active mod pack use the normal save path. Snapshots separately
  check the exact pack.

## Criteria for a complete ownership design

- Record the owner of every new item number that can enter a save, using the
  actual selected options and the mods that survived compilation. Keep the
  record with the save or in a durable ledger that also covers every restored
  and numbered save. Preserve existing records when migrating older versions.
- Check a known owner before loading or writing a save with a different mod
  claiming its number. A declared override must retain the original owner's
  identity. Record a clear conflict and preserve the original bytes until the
  player selects a compatible mod set or an explicit recovery action.
- Cover normal startup, a cached pack, manually selected assets, switching or
  copying numbered saves, startup recovery and backup restore. Compare the
  selected pack's ownership with the destination save before loading it.
  Ensure that restoring old bytes cannot be paired silently with newer
  unrelated metadata.
- Define what happens when an old or imported save has no trustworthy owner
  record. Current saves cannot recover ownership solely from their item number.
  Distinguish an unknown owner from a confirmed safe match.
- Test interrupted writes, stale or invalid metadata and concurrent changes.
  The saved bytes and the last usable ownership record need a recoverable
  outcome if publication fails. Keep base saves and backups intact.
- Test with synthetic saves first, then a copy of a representative modded save.
  Verify restart, owner removal, number reuse, update, rollback, restore and
  separate profiles on the supported desktop platforms.

The present audit does not claim that save ownership is enforced. The
[existing change record](../changes/2026-12-24-mod-new-item-id-collisions.json)
covers collisions within one active set and its stated Linux tests.

## Save-bound ownership backend

The host backend in `save_item_owners.rs` keeps a separate versioned record
beside a cartridge save. It binds ownership to the hash of the exact save bytes,
and stores both the previous and pending associations before publishing new
bytes. Either association can be recognized after an interrupted write. A
separate retained lock file coordinates cooperating writers. The backend refuses
malformed records, unexpected bytes and conflicting known owners. It preserves
reservations after a mod disappears, including when provenance becomes unknown.
For copying or restoring from another file, the backend can lock the source and
publish its byte-bound provenance with the destination. It refuses to replace
identical bytes with different provenance, because an interrupted write could
not distinguish the two. A caller must preserve any overwritten destination
backup together with its ownership separately.

An existing save without a record is unknown, never automatically assigned to
the currently active mods. The API requires explicit caller consent before
writing unknown provenance and keeps it unknown afterwards. A new file can be
known only when its caller can establish that the supplied bytes are new progress.
An unknown pack similarly requires consent and taints the save's provenance;
previously known reservations are retained. The API must not be used to claim
that externally supplied bytes are a new save.

The backend is not yet connected to the gameplay save lifecycle. Autosave,
slot changes/copies, backups, restore/import and confirmation UI need
coordinated integration. A writer that ignores the lock can race a publication;
future integration must guard external changes and refuse stale associations.
Older executables do not honor the record. These limitations leave the
save-protection checklist open.

The modded startup path now performs a read-only diagnostic when the active
pack exposes item ownership: it inspects the save-bound ledger and reports a
saved/active item-owner conflict in the startup notice, including existing
numbered save slots. Missing slots are skipped and unknown/unrecorded
provenance remains neutral. It does not promote unknown provenance, write a
ledger, block the selected mods, switch/modify slots or publish save metadata.
Autosave, slot changes/copies, backups, restore/import, confirmation and
Windows behavior remain separate open integration work.
