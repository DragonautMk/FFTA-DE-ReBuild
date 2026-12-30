# Automatic cartridge-save backups

For the desktop portable editions, settings are under `Data/config` and the
normal cartridge save is `Data/saves/ffta.sav`. When the private debug-save
worktree is available, backups of numbered debug saves use that worktree.
Backups of the normal cartridge save stay beside that save.
See [portable storage and migration](portable.md). Installed-mode paths below
apply when `portable.txt` is absent.


Automatic backups are **on by default**. To change this, open the pause menu
and choose **Game > Saves > Automatic save backups**, then select **OFF** or
**ON**. The setting is saved in `av.cfg` as `save.automatic_backups` and
applies to later startup captures as well as numbered-save selection and
confirmed replacement. Turning it off does not remove existing copies: they
remain available under **Save backups**. With automatic backups off, replacing
a numbered save does not create a recovery copy first. Existing legacy backup
migration and recovery remain available independently of this setting.

When enabled, each desktop game launch protects the currently selected **cartridge `.sav`**
before loading it into the machine or allowing gameplay/autosave. The two most
recent startup copies are retained. The first launch with an existing save
creates one copy; the next creates the second. Each subsequent launch creates
a new complete copy before removing the oldest one. Unchanged launches can
produce identical copies. No copy is invented when the `.sav` does not yet exist.

These are separate from the `.ffstate` slots and their one-step undo.
[Extended saves](extended_saves.md) gives each numbered `.sav` its own backup
folder, protecting an existing target before selection or confirmed replacement.
[Restart ROM](restart_rom.md) reboots using current cartridge memory without
rotating or restoring these startup copies.

## Restore using the controller

Open the pause menu and choose **Save backups**:

- **Copy 1 - latest** is the newest startup copy.
- **Copy 2 - previous** is the preceding startup copy.
- Empty, damaged or incompatible copies cannot be selected for restoration.

Use Up/Down and Confirm (A/South on the standard gamepad layout, Enter on the
keyboard). Restoration asks for confirmation inside the menu and initially
selects Cancel. Choose **Restore and restart** explicitly. Back/B/Escape cancels
without changing the current save.

Restoration atomically replaces the selected `.sav` and resets the emulated
machine to its startup state with that cartridge memory. The game remains
paused; return to the main menu and choose Resume to boot from the restored
save. Current session progress is replaced. A subsequent autosave or clean exit
uses the restored machine, so old RAM cannot immediately overwrite the recovery.
Window, bindings, video/audio settings and the native translation remain in use.

Restoring does **not** rotate the two backup files or launch another OS process.
You can try either copy in the same session. A later normal launch creates its
usual startup backup and rotates the set. Save-state slots stay on disk, but
the session's save-state undo entry is cleared by the game reset. Restoration
is refused while input recording is active, since its linear format cannot
represent the reset.

## Character-mod ownership

A pack with added character identities starts in a separate save profile under
`CharacterModSaves/` beside the regular save. The profile path stays stable when
you reorder mods. Existing saves stay in place, and the character profile
starts empty the first time you use it.

Automatic backups, slot copies and **Restore and restart** retain the recorded
item and character identities together with the cartridge bytes. Keep the
`.mod-owners.json` ownership file beside its matching `.sav` when moving a copy.
If an identity is missing, has moved to another ID, or belongs to a different
mod, the game stops before loading or restoring that save. Enable the mod that
provided the saved identity, or select an empty slot. The same guard refuses
an existing cartridge file with unknown ownership in a character profile.

To start an empty character mod slot from an existing cartridge file, use
`recomp play ROM --import-character-save SOURCE.sav`. The usual ROM, mod
profile and save-slot selection determine the destination. With an explicit
asset pack, add `--assets PACK` as you would for normal play.

The import preserves a source with compatible recorded ownership. For a
64 KiB European stock save without ownership records, the game reads the
cartridge's normal and suspend slots and checks for mod-only character and
item IDs before creating a new ownership record. The source bytes stay in
place. Select an empty destination with no backups. The import command
then starts play using the imported copy.

For a paged 27-member profile, the same command can import a legacy
27-member cartridge. The import checks the original and overflow members
for authored names, characters and items. A legacy cartridge with added
content needs its matching ownership file. The next in-game save converts
the imported copy to the binding-aware format.

With Clan Expansion 50 and authored characters enabled together, the desktop
uses the `CharacterModSaves` directory inside `ExpandedClan50Saves`. A
cartridge save restores the expanded roster and its character identities
when the active mods still supply those identities. A snapshot additionally
requires compatible compiled guest assets because its RAM can contain pointers
into those assets.

## Files, integrity and failure behavior

Backups are scoped to the selected save file. The normal cartridge save uses
`SaveBackups/<save-filename>/` beside that save, including in portable mode.
With the private debug-save worktree available, numbered debug saves use:

```text
<asset-root>/debug_saves/runtime/SaveBackups/<ROM-SHA-256>/<save-filename>/
  backup-<20-digit-sequence>-<SHA-256>.sav
  backup-<20-digit-sequence>-<SHA-256>.sav
```

Existing numbered-save backups are copied into the private directory without
replacing an existing destination; the previous copies remain available.
Without the private worktree, numbered saves use the legacy directory beside
the save. The normal save is never copied to the private backup directory by
this routing. If the normal save and its local backups are missing but a prior
version left backups in the private directory, those copies are restored to the
local backup directory without overwriting or deleting the private copies.
Existing local backups are not merged with that earlier private history.
Names encode order and integrity without an extra index file; the UI displays
the friendly Copy 1/Copy 2 labels. The copies are raw cartridge bytes and can
also be copied/renamed manually when recovering outside the application.
Different selected save filenames have separate folders. A missing remembered
or ROM-named primary file keeps its location when recognized backups exist,
so recovery does not silently switch to another `.sav` in the directory.
`FFTA_SAVE_PATH` and
the normal save-path resolution still decide which save is protected.

When automatic backups are enabled, the runtime loads exactly the bytes captured
at startup. When disabled, it reads the same cartridge save without creating a
new startup copy; read errors still prevent launch. The new copy is fully
written and synced before publication, then older recognized backup files are
removed. Failed backup creation aborts startup before gameplay can save over
unprotected data. Unrelated filenames are left alone. A crash between publication
and cleanup can leave an extra copy; successful startup cleanup returns to two.
A cleanup error is reported rather than silently deleting other files or running
without completing the requested protection.

Restoration checks the selected generation, content hash and cartridge-memory
size, and prepares a valid clean-boot machine before changing the live file or
machine. A missing/changed/damaged copy, bad boot snapshot or failed write leaves
the running machine and current `.sav` untouched. Feedback stays inside the menu.
Hashes detect backup-file damage; they do not validate game-specific save checksums
or prove that the original progress was valid before it was backed up.

The reader bounds cartridge saves to 128 KiB; FFTA's tested EUR Flash saves are
64 KiB. Existing backups and the primary file remain untouched if a larger source
cannot be protected. When filesystem problems prevent launching the game, the raw
backup files can still be recovered manually if readable.

No ROMs, personal saves or backup files belong in public commits or releases.
The selected private worktree can track numbered debug-save backups; Git still requires
explicit review, commit and push. Existing packaging and audit rules apply.

## Validation

On Linux, eight numbered-save tests, eight backup tests and three save-path
tests passed with synthetic saves; one optional resource-backed test was
ignored. An isolated X11 startup also confirmed that a normal save and its
backup stay local while a numbered save and its backup use the selected private
debug root. Recovery of older private primary-save backups was tested without
deleting them. Real saves and native Windows were not used for these checks.
The Windows checks below precede this path change.

Windows GNU release under Wine: **33 menu + 42 runtime tests passed**. Coverage
includes two-copy retention, exact raw-byte capture, per-save isolation, safe
confirmation with a pinned generation, main/video layout distinction, clean-boot
restore and subsequent normal save, damaged/missing copies, a blocked atomic
publication, recovery of a missing primary, and preserving old copies/unrelated
files after a failed capture. Five memory-tool tests, development skill validation
and whitespace checks also passed.

The controller-only simulated-XInput smoke exercised three starts, first/second
copy creation, default Cancel, restoring the older save, clean exit without stale
RAM overwriting it, and retention of exactly two copies on the third start.
Both remaining file hashes matched their encoded checksums. A separate final-build
smoke recovered a missing primary from existing copies and preserved it on exit.
Logs/screenshots are under ignored `target/save-backups-*` paths. These are Wine
and simulated-controller checks; native Windows and physical controllers remain
unverified. AndroidPort remains unchanged.
