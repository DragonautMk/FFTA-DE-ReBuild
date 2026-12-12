# Android preview

This Android app replaces the initial mock hardware, simulated compilation,
and fallback checkerboard with the repository's real `gba-core::Machine`, PPU,
timers, DMA, interrupts, backup media, and C recompiler.

- Import your own exact FFTA USA or Europe ROM through Android's document picker.
  Both SHA1 and SHA256 are checked in Kotlin and Rust; oversized arbitrary
  files are rejected. Nothing is uploaded.
- Compile & play profiles a separate boot, emits C, and invokes the separately
  packaged ARM64 `libtcc.so` inside the app. Native blocks remain in memory.
  Missing blocks use the cached interpreter and are compiled in background
  batches, with content guards for mutable RAM code.
- ROM import is a one-time operation. Subsequent launches automatically load
  the private ROM and cached relocatable native objects. Objects are re-linked
  in memory, never executed as external files. Checksums and a build fingerprint
  invalidate corrupt/incompatible caches. Both base and adaptive blocks persist.
- The game executes on its own clocked worker at 59.7275 frames/second. OpenGL ES
  uploads completed frames; the Compose UI is not recomposed for every frame.
- Zoom changes both render dimensions using the desktop's 2^(1/6) steps and
  1536x800 bounds. Existing terrain, movement and sprite fixes remain in gba-core.
- Pause menu: resume, aspect/zoom, fast-forward, audio, touch/gamepad settings
  and exit. Settings persist between launches. Full screen
  adapts to the actual viewport; 1:1 and the Note10's 19:9 are also available.
  Zoom and speed changes are applied live without opening another menu.
- Video & zoom also controls game brightness from 50% to 150%, in 10% steps.
  The default is 100%; the setting persists and affects the game image and
  its independent UI panels, not Android's system brightness.
- The Screen setting offers Raw, Unlit, Frontlit, Backlit and Classic, using
  the desktop color models with an sRGB output target. Raw is the default and
  preserves the existing Android appearance. Unlit and Frontlit also offer
  automatic or manual Darken. These settings apply to the game and its UI
  panels and persist between launches.
- Video & zoom includes a Grid setting with Auto and a 0–100% strength.
  Auto is off for Raw and Classic and on for the physical panel profiles.
  Android uses the desktop grid's band-limited aperture calculation; the
  effect fades out when the image is too small to resolve it.
- Scaling offers Off (area average), Nearest, Sharp and EPX as on desktop.
  Nearest remains the Android default. EPX disables the pixel grid, while
  the other modes select the corresponding desktop grid footprint. Scaling
  applies to the game world; independent UI panels retain their native size.
- Scrollable menus show a right-hand indicator when more content is available.
- The optional FPS counter shows emulated frames, OpenGL draw callbacks, or
  both. The draw count is not a measurement of display refresh or successful
  buffer swaps; fast-forward can produce multiple emulated frames per draw.
- Menu transparency adjusts the pause panel background from opaque to
  transparent; text and controls stay visible. Android may still dim the
  background while its dialog is open.
- Multitouch supports diagonal movement and simultaneous action buttons.
  Controller defaults: A/B, stick/D-pad, Start/Select, LT/RT for L/R, LB/RB
  for zoom, L3 for temporary speed switching and R3 for toggle fast-forward.
- Audio is real GBA stereo PCM continuously resampled from 65536 to 48000 Hz.
  Fast-forward offers Normal, Fast audio and Silent modes; gamepad bindings
  can be remapped as described below.
- By default saves are stored privately as `files/ffta.sav`, written on pause,
  exit and periodically while playing. Preparing code never advances the game.
- On Android 11 or newer, **Use ROM folder for saves** selects a local folder
  containing the same verified ROM. Android asks for its broad all-files access
  permission so the native core can read and write files directly; cloud and
  virtual folders are not supported. For `My Game.gba`, the active cartridge
  file is `My Game.sav` and the nine slots are `My Game.slot-1.ffstate` through
  `My Game.slot-9.ffstate`, beside the ROM. Cartridge backups and replaced
  state imports are under that folder's `SaveBackups` and
  `SaveStateImportBackups` subdirectories. Compiled native objects remain in
  the app's private storage and are never loaded from the shared folder.
- Choosing a folder copies existing saves and backups without deleting the
  originals. Different files already in that folder are never replaced during
  the copy; the user may cancel or explicitly use the folder's existing files.
  Switching back to the original private saves can expose older progress and
  does not delete the ROM-folder files. Losing the all-files permission blocks
  access rather than silently switching storage. If another app changes the
  cartridge save while the game is running, a detected change stops saving;
  do not edit the same saves concurrently from another app. If the ROM file is
  renamed, select its folder again to copy the existing saves to the new names.
- The app opens on the ROM-selection screen, including when a ROM was selected
  earlier. After its identity has been verified, **Import previous saves** opens
  Android's file picker for a cartridge `.sav` or an individual `.ffstate`.
  Save states must match the selected ROM and
  BIOS; cartridge saves have no game identity, so only their size is checked.
  Existing files require confirmation before replacement. A cartridge save is
  backed up in the normal backup list; a replaced state is retained under its
  ROM-specific import-backup directory and can also be
  undone during the session. State import does not load the state automatically.
- Pause > Restart ROM asks for confirmation, writes the current cartridge save,
  then restarts from boot. Progress not saved inside the game is lost. If the
  cartridge save cannot be written, the game remains paused and is not reset.
- Pause > Exit Game asks for confirmation, writes the current cartridge save,
  and closes the app instead of returning to ROM selection. Cancel returns to
  the pause menu; if saving fails, an error is shown and the app stays open.
- Pause > Save states offers nine ROM-specific slots. Select a slot to save or
  load; replacing an occupied slot and loading a state both require confirmation.
  A successful save or load returns directly to the game. Undo reverses the most
  recent successful save, load or import during the current game session.
  Choose a slot and use Import state file or Export state file to transfer it
  through Android's document picker. New Android states use the desktop raw
  format; desktop also accepts legacy Android raw states. Android accepts raw
  states and desktop SL1, SL2 and SL3 slots with checked previews and preserved
  cheat ancestry. Further saves retain that ancestry and a preview for desktop.
  Match the exact ROM and BIOS. Corrupt or incompatible files are rejected
  before the running machine or occupied slot is changed. An imported desktop
  preview remains in the slot file but is not displayed in the Android menu.
  The desktop and Android cores have different event timing; cross-platform
  restore is not a promise of bit-identical execution after loading.
  A state includes cartridge memory: after loading, subsequent automatic saves
  can replace the ordinary cartridge save with the restored contents. The
  separate cartridge-save backups remain available.
- Save backups keeps the two most recent automatic copies of the cartridge save
  made when a ROM is loaded, separately for each ROM. Pause > Save backups
  lists them and asks for confirmation before restoring one and restarting.
  Damaged, stale or incorrectly sized backups are refused. Backups are private
  to the app and are not save states. The existing Android cartridge-save file
  is shared when switching ROMs in private-storage mode; backups are grouped by
  the ROM being loaded, so a backup cannot establish which ROM originally
  created that shared private file. ROM-folder saves use the ROM filename.
  Backups are published with an atomic no-replace rename, which works on
  Android devices that reject hard links in app storage.

The Android interface and native status messages currently use English; this
port has no interface-language selector. They do not change the language of
the game or imported content.

The Android pause menu is separate from the desktop menu. Desktop temporal
response and debug tools are not yet available here.
Desktop window and VSync settings also do not map directly to the Android
full-screen renderer. The Android aspect choices include the desktop ratios,
as well as device, square and 19:9 modes; mobile zoom is capped at level 6.
The startup, loading and pause menus display the actual preview version name
and build number from the installed APK.

## Preview migration and signing

The 1.2 preview has a different signing key and application ID
(`com.fftarecomp.port.preview`) from 1.1.2 (`com.fftarecomp.port`). Android
installs it as a separate app, so the earlier app and its private data remain
available. They do not share storage automatically.

### One-time transfer with a connected computer

Both previews are debuggable and can be migrated with Android Debug Bridge
(ADB), Python 3.9 or later, and an authorized connected device. Install the
same ROM in both apps and close both completely. From `AndroidPort/`, run:

```sh
python scripts/migrate_legacy_saves.py --backup-root ../../FFTARecomp-private/android-migration-backups
```

Choose another private backup directory outside the source checkout if needed;
use `--serial DEVICE` when more than one ADB device is connected. The helper
copies the old cartridge save, state slots and cartridge-backup files into the
new app after verifying the ROM identities and file hashes. It first preserves
both apps' existing save files in a private local backup, checks that neither
app is running, and rolls back a failed transfer when it is safe to do so. Keep
both apps closed until the command finishes. It does not copy ROM bytes,
settings or signing keys, and a completion marker prevents a later run from
overwriting new progress. Keep the old app until you have checked the result.

This is a one-time computer-assisted transfer; opening the app alone cannot
read the older app's private storage, and the two apps do not stay synchronized.
Android's normal two-backup rotation still applies after the new app starts;
the complete pre-migration backup remains in the chosen private directory.
The ADB workflow has been exercised on Linux with a moto g34; Windows has not
been verified. Protect the backup directory with your operating system's
private-file permissions.

### Manual transfer on the phone

To transfer progress through the apps' document pickers:

1. In 1.1.2, export every state you want to keep from Pause > Save states >
   a slot > Export state file. To preserve the current cartridge progress,
   first make a fresh state in an empty slot and export that state too. If all
   slots are occupied, export them before replacing one.
2. Open the 1.2 preview and select the same ROM and BIOS as before. On the ROM
   selection screen, choose **Import previous saves > Save state (.ffstate)**
   and import each exported file into its intended slot. Alternatively, use
   Pause > Save states > a slot > Import state file while the game is running.
3. Load the freshly created state to restore its cartridge memory, then use
   Pause > Exit Game and confirm. The preview writes that cartridge memory to
   its own normal save. Keep the old app and exported files until the new app's
   progress has been checked.

Loading a state restores the cartridge memory captured in that state; an older
state can therefore contain older progress. Settings and automatic cartridge
backup history are separate and are not copied by this process.
The previous version does not export a standalone `.sav` from its menu. A raw
`.sav` copied to the phone separately may instead be selected under **Cartridge
save (.sav)**. The picker cannot browse the older app's private files: export a
state or use the computer-assisted transfer before selecting a file.

The distribution keystore must remain outside the source tree, with a protected
offline backup of both it and its password. To sign the maintained port with
that key, use the standalone Docker driver from `AndroidPort/`:

```sh
python scripts/build_android_docker.py \
  --signing-keystore /private/path/ffta-preview.keystore \
  --signing-password-file /private/path/preview-password.txt
```

The keystore alias is `ffta-preview`; the password file supplies both the store
and key password. Both files are passed as BuildKit secrets, not included in the
source context or APK. The build verifies the resulting signer. A build without
these options uses its local debug cache and is not guaranteed to update the
distributed preview. Missing signing files are never regenerated by the build.

## Build on Windows

Requires Rust 1.100.0 with `aarch64-linux-android`, Android SDK 37.2,
build-tools 37.0.0, NDK 30.0.16248370, JDK 25 for Gradle 9.9.2, Python, and a host gcc/clang
for TinyCC's small build-time header generator. The Gradle wrapper and build
scripts are included. Specify your actual SDK and Java paths:

```powershell
$env:JAVA_HOME = 'C:\path\to\jdk'
$env:ANDROID_HOME = 'D:\Android\SDK'
rustup target add aarch64-linux-android
python scripts/build_android.py --sdk $env:ANDROID_HOME
```

Output: `APK/FFTARecomp-android-arm64-preview.apk` (debug-signed,
ARM64 only). The script pins and checksums TinyCC's source download, compiles
both native libraries, builds the app and runs its local unit tests. No ROM
is needed to build the distributable APK.

Open `android/` in Android Studio to edit the UI. Before assembling there,
run the same Python script with `--native-only` to generate `jniLibs` and
the license/source assets. Keep the same signing key to update an installed
preview without uninstalling and deleting its private save.

## Verification and limits

Host tests compare framebuffer and OAM for 600 actual FFTA frames against the
desktop interpreter with zero extra area. A separate synthetic test also
compares CPU and keys. Kotlin tests check render bounds/zoom expansion and
independent input-source releases. These tests do not measure a phone's FPS,
ARM64 compiler correctness or touch/audio quality on physical hardware.

Debug-only internal metrics distinguish real native dispatches from interpreter fallback and
report actual frames, CPU time, native/Java heap, frame hash and audio underruns.
There is no diagnostics screen/button in the user interface.
No fake compilation test or fallback animation is reported as game execution.

TinyCC is LGPL-2.1-or-later and dynamically loaded. Its upstream source ZIP,
configuration, build script and license are included in the APK under
`assets/licenses/tinycc/`. Existing dependency notices are included alongside it.
The original Android Studio project is left untouched; this directory is the
maintained source integrated into this repository.

Zoom-out is capped at level 6 on mobile. Fast-forward offers Normal (1x audio
with a private temporary backlog, discarded when the mode changes), Fast audio
and Silent, matching the desktop choices. Input separates Touchscreen and
Gamepad. Connecting or using a controller hides the touch overlay; a finger
touch restores it. Packaged third-party notices remain in APK assets, without
an About menu.

Gamepad mapping supports A/B/X/Y, shoulders, triggers, Start/Back/Guide,
stick clicks, both sticks and d-pad directions. Bindings persist across restarts;
select an action and press a controller input in the waiting prompt. Defaults match desktop,
including LT/RT for GBA L/R and LB/RB for zoom. Android may reserve Guide.
Touchscreen settings remain unchanged.

Input > Keyboard configures a physical keyboard separately from the gamepad.
Select an action and press a key; an occupied key swaps assignments. Bindings
persist across restarts and can be reset. Existing Z/X, Tab, Enter, arrow and
minus/equals controls remain the defaults; A/S provide L/R, F holds fast
forward, T toggles it, and P opens Pause. Escape cancels capture, and Android
system keys listed on the settings page cannot be assigned. Input from multiple
keyboards and controllers is tracked independently; Android may reserve other
keys before they reach the app.

Touchscreen > Edit layout pauses the game and places a tinted layer behind the
draggable controls. Buttons toggles individual visibility (including an optional
hold-fast-forward button). Save persists normalized positions and visibility;
Cancel discards edits; Default restores the initial layout. Optional brief
haptics respect Android's system feedback settings. Android Back remains
available if the on-screen Pause button is hidden.

The on-screen Menu button opens the pause menu and appears above the D-pad by
default. It follows the D-pad until moved separately in Edit layout. Existing
custom button positions are preserved when upgrading; Menu can still be hidden
through Buttons.
