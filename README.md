<p align="center">
  <img src="Image/de-rebuild-logo.png" alt="FFTA DE-ReBuild logo" width="50%">
</p>

<h1 align="center">FFTA DE-ReBuild</h1>

<p align="center">
  <b>An independently maintained native recompilation project for Final Fantasy Tactics Advance.</b><br>
  Portable desktop builds, widescreen options and an Android preview.
</p>

<p align="center">
  <a href="https://github.com/DragonautMk/FFTA-DE-ReBuild/releases/latest">Download</a> ·
  <a href="https://quiverlauncher.com/apps/final-fantasy-tactics-advance-ffta-de-rebuild">Quiver Launcher</a> ·
  <a href="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild/EUR-Thumb-leaves">ByteMatch</a> ·
  <a href="https://dragonautmk.github.io/FFTA-DE-ReBuild/development/rom-coverage/">ROM coverage map</a>
</p>

<p align="center">
  <a href="https://github.com/DragonautMk/FFTA-DE-ReBuild/releases/latest"><img src="https://img.shields.io/github/v/release/DragonautMk/FFTA-DE-ReBuild" alt="Latest release"></a>
  <a href="https://github.com/DragonautMk/FFTA-DE-ReBuild/actions/workflows/rust.yml"><img src="https://github.com/DragonautMk/FFTA-DE-ReBuild/actions/workflows/rust.yml/badge.svg?branch=main" alt="Rust tests on main"></a>
  <a href="https://github.com/DragonautMk/FFTA-DE-ReBuild/actions/workflows/project-memory.yml"><img src="https://github.com/DragonautMk/FFTA-DE-ReBuild/actions/workflows/project-memory.yml/badge.svg?branch=main" alt="Project memory checks on main"></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/desktop-Windows%20%7C%20Linux-blue" alt="Desktop platforms">
  <img src="https://img.shields.io/badge/built%20with-Rust-orange" alt="Rust">
</p>

<p align="center">
  <b>ByteMatch: European Thumb leaf sample</b><br>
  <a href="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild"><img src="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild/EUR-Thumb-leaves.svg?mode=shield&amp;label=Code&amp;measure=matched_code_percent&amp;version=EUR-Thumb-leaves" alt="ByteMatch matched code in the EUR Thumb sample"></a>
  <a href="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild"><img src="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild/EUR-Thumb-leaves.svg?mode=shield&amp;label=Functions&amp;measure=matched_functions&amp;version=EUR-Thumb-leaves" alt="ByteMatch matched functions in the EUR Thumb sample"></a>
  <a href="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild"><img src="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild/EUR-Thumb-leaves.svg?mode=shield&amp;label=Linked&amp;measure=complete_code_percent&amp;version=EUR-Thumb-leaves" alt="ByteMatch fully linked code in the EUR Thumb sample"></a>
  <a href="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild"><img src="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild/EUR-Thumb-leaves.svg?mode=shield&amp;label=Units&amp;measure=complete_units&amp;version=EUR-Thumb-leaves" alt="ByteMatch completed units in the EUR Thumb sample"></a><br>
  <a href="https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild/EUR-Thumb-leaves.json?version=EUR-Thumb-leaves">Report JSON</a>
</p>

---

## ✨ What is this?

**FFTA DE-ReBuild** recompiles *Final Fantasy Tactics Advance* from a ROM supplied by
the player into a native program. To play on Windows or Linux, use your own
supported USA or European `.gba` file. The desktop builds run without a console
BIOS.

Formerly named FFTARecomp, this repository is an independently maintained fork of
[Jorge262007/FFTARecomp](https://github.com/Jorge262007/FFTARecomp), which is
based on [gba-recomp](https://github.com/JRickey/gba-recomp) by JRickey.
Executable names, packages and data directories retain `FFTARecomp` for
compatibility.

This fork has been developed with the help of AI. The game is playable while
work continues on matching original GBA routines and extracting ROM resources.

## 🚀 Installation

The current release is **v1.3.0**, with Windows and Linux portable builds,
Linux and Steam Deck installer archives, and an Android ARM64 preview.
[Latest downloads](https://github.com/DragonautMk/FFTA-DE-ReBuild/releases/latest) ·
[v1.3.0 release notes](docs/releases/v1.3.0.md)

The release introduces early mod support for the European ROM. See the
[modding guide](docs/modding.md) and [asset format reference](docs/asset_pack.md).

**🧩 Find mods, or add yours:** [mod index](https://dragonautmk.github.io/ffta-mods/)
([repository](https://github.com/DragonautMk/ffta-mods)).

### Quiver Launcher

Quiver puts the desktop build in your library so you can install it, launch it
and check for updates from one place. [Download Quiver Launcher](https://quiverlauncher.com/download/)

1. Install the game for your desktop platform.
   [FFTA DE-ReBuild on Quiver](https://quiverlauncher.com/apps/final-fantasy-tactics-advance-ffta-de-rebuild)
2. Select **Play** and choose your supported ROM in the game's first-launch picker.

The portable packages support pre-launch ROM validation and controls for display
mode, aspect ratio, FPS overlay and master volume in Quiver 4.1 or later.
The [desktop integration guide](docs/portable.md#quiver-launcher-desktop-integration)
covers setup and how to locate portable saves for backup.

### Windows

1. Extract `FFTARecomp-windows-portable.zip` to a writable folder.
2. Run `FFTARecomp.exe` and choose your own FFTA USA/Europe ROM on first launch.

### Linux / Steam Deck

Extract the native `FFTARecomp-linux-portable.tar.gz` and run:

```bash
tar -xzf FFTARecomp-linux-portable.tar.gz
cd FFTARecomp-portable
./FFTARecomp
```

Choose your own FFTA USA/Europe ROM on first launch. The portable archive has
passed automated Linux x86_64 checks. The release includes a separate Steam Deck
installer archive, with testing on Deck hardware still pending.
[Linux runtime requirements](docs/portable.md#start-on-ubuntu--linux-x86_64)

By default, the desktop portable builds keep settings, cartridge saves, backups
and standard save-state slots inside `Data`. Close the game before moving the
portable folder or copying a save. To import progress from another emulator,
back up any existing `Data/saves/ffta.sav` and copy your raw `.sav` to that path.
[Portable storage and migration](docs/portable.md#import-existing-progress-and-settings)

### Android ARM64 preview

Install `FFTARecomp-android-arm64-preview.apk` and select your ROM in the app.
The v1.3.0 APK is `1.2.0-android-preview.8` (build 35), signed with the same
certificate as the previous preview. If you are upgrading from 1.1.2, follow
the save migration steps for the separate preview app.
[Android README](AndroidPort/README.md) ·
[Save migration](AndroidPort/android/README.md#preview-migration-and-signing)

### Optional Godot version (early start)

A rebuild of the game in Godot that uses the assets exported from your ROM. It reads your normal save, shows the
clan and plays the battles of the missions with move, Fight, abilities and wait, against the decisions of the original computer
player. It is not part of the releases.
[Godot version](godot/README.md)

## 🎮 Features

- 🖥️ **Widescreen:** Auto, 16:10, 16:9 (default), 20:9, 21:9 and 32:9.
- 🔍 **Zoom in and out.**
- 🎨 **Video options:** screen model, grid, scaling and vsync.
- 📊 **FPS counter:** internal, external or both, configurable in the Video menu.
- 🔊 **Audio options** and volume control.
- 🔊 **Normal audio mode:** the game fast-forwards while the audio keeps playing at normal speed.
- ⏩ **Fast forward.**
- 🎛️ **Completely redesigned menu.**
- 🎮 **Gamepad support** (generic XInput).
- 🎮 **Configurable menu shortcuts:** keyboard and gamepad button combinations.
- 💾 **Save states:** 9 controller-friendly slots with screenshot previews.
- ↩️ **Undo save/load:** undo the last save-state operation.
- 🛟 **Automatic save backups:** keep two startup copies and restore from the menu.
- 🐧 **Native Linux version.**
- 📦 **Portable on Windows:** extract, pick your ROM and keep all data in one folder.
- 📦 **Portable on Linux:** keep settings, saves and cache in the game folder.
- 🐳 **Docker builds:** compile Linux and Windows editions with containerized build dependencies.
- 🚫 **No console BIOS needed.**

## 🕹️ Controls

> 💡 To open the **Options Menu**, press **Esc** while in-game.

| PC | Game Boy Advance |
|----|------------------|
| Z | A |
| X | B |
| A | L |
| S | R |
| Enter | Start |
| Right Shift | Select |
| Up Arrow | Up |
| Down Arrow | Down |
| Left Arrow | Left |
| Right Arrow | Right |
| Tab | Fast Forward |
| + | Zoom in |
| - | Zoom out |

Controls can be remapped from the Options Menu.

## 🎮 Gamepad default

| Gamepad | Action |
|---------|--------|
| A | GBA A |
| B | GBA B |
| LT | GBA L |
| RT | GBA R |
| LB | Zoom out |
| RB | Zoom in |
| Left stick click | Hold Fast Forward |
| Right stick click | Toggle Fast Forward |
| Start / Menu | Start |
| Back / View | Select |
| D-pad or left stick | Move |
| Guide | Options Menu |
| Start + Back | Options Menu (configurable combo) |

Use **Input > Keyboard/Gamepad > Open menu** to bind a single control or a
combination. Release the activation button, hold the desired combination,
then release all its controls to save it. Escape and Guide remain available.

## ⏩ Fast forward modes

| Mode | Behavior |
|------|----------|
| Silent | No audio (default) |
| Fast audio | Audio speed follows the fast forward speed |
| Normal | Audio keeps playing at normal speed |

## 💬 Text Bubbles

| Option | Behavior |
|--------|----------|
| Manual length | Changes the length of the text bubbles |
| Size | Changes the size of the text bubbles |

## 🔨 Building from source

For Linux, build with dependencies contained in Docker:

```bash
bash scripts/linux/build_linux_docker.sh
```

The portable archive and build information appear in `dist/docker-linux/`.
The host needs Docker with Buildx; compiler and development packages stay in the
container. See [Docker builds and runtime requirements](docs/docker.md).

To build the Android APK from Linux, run `./scripts/linux/build_android_docker.sh`.
It exports the maintained ARM64 preview to `dist/docker-android/`.

For Windows with dependencies inside Docker Desktop (Linux containers), run
from PowerShell:

```powershell
.\scripts\windows\build_docker.ps1
```

The default builds the Windows ZIP. Select `-Platform linux` for the portable
tarball, `-Platform android` for the maintained AndroidPort APK, or
`-Platform all` to build all three into `dist/docker-<platform>/`.
The Android launcher uses Python 3.9+ on the host. Docker supplies the SDK,
NDK, Rust and Java. See [Docker builds](docs/docker.md).

For native builds without Docker, use Rust 1.100.0 to match the pinned
containers, a linker for the selected target, Python 3.11+, and GCC or Clang for TinyCC. On Linux also install
pkg-config and the ALSA/udev development headers.

From the checkout root, build the **Windows desktop package only**:

```powershell
.\build-all.ps1 -SkipLinux -SkipAndroid
```

Or build the native Linux portable package:

```bash
bash scripts/linux/package_ffta_linux.sh
```

Both use `scripts/build_desktop.py`: it builds with `--locked --release`, reads
the actual executable paths from Cargo (including custom target directories),
builds TinyCC beside those executables and packages that exact directory.
Outputs are `dist/FFTARecomp-windows-portable.zip` and
`dist/FFTARecomp-linux-portable.tar.gz`. Plain
`cargo build --locked --release -p recomp -p ffta-play` builds the executables;
the portable helpers also supply TinyCC, public tools, docs and notices.

Without the skip switches, `build-all.ps1` additionally builds Linux/Steam Deck
installers and Android. Those require the separate Windows-to-Linux toolchain
and Android SDK/NDK/JDK prerequisites described in the script and
[portable build guide](docs/portable.md). `-SkipAndroid` alone still builds Linux.

If PowerShell blocks the script, use a single-process override:

```powershell
powershell -ExecutionPolicy Bypass -File .\build-all.ps1 -SkipLinux -SkipAndroid
```

> ⏱️ The first build can take several minutes.

To inspect decoded ROM data with all dependencies inside Docker, run on Linux:

```bash
bash scripts/linux/extract_rom_data_docker.sh
```

On Windows, with Docker Desktop using Linux containers:

```powershell
.\scripts\windows\extract_rom_data_docker.ps1
```

Both commands default to the EUR ROM in `rom/` at the project root and accept a
different ROM path as an argument. They list readable JSON/TOML files under
`target/rom-data/`. See
[extraction options](docs/rom_data.md#run-extraction-with-docker) for output paths
and the optional non-Docker Python script.

Platform-specific helpers are grouped in [scripts/linux, windows, android and unix](scripts/README.md);
shared tools stay directly in `scripts/`.

## 🐞 Known issues

- 👻 In the first level, some sprite silhouettes may appear on screen for 1 to 3 seconds. They don't show up again for the rest of the game.

When reporting a bug, include the build version, your platform, the ROM region
and steps to reproduce it.
[Report a bug or suggest an improvement](https://github.com/DragonautMk/FFTA-DE-ReBuild/issues/new/choose)

## ⚠️ Good to know

- 🚧 This is a work in progress.

> ### 🛡️ Windows or your antivirus shows a warning?
> **The executables are not code-signed**, so Windows SmartScreen or your antivirus may show a warning. Click **More info → Run anyway**, or right-click the `.zip` → Properties → tick **Unblock** before extracting.
>
> The release notes list the published packages and their validation results.
> [Release notes](https://github.com/DragonautMk/FFTA-DE-ReBuild/releases/latest)

## Cartridge save backups

Launching a game automatically backs up its selected `.sav`, keeping the **two
most recent startup copies**. Use **Save backups** in the pause menu to restore
one with the controller; confirm Restore and restart, then Resume to boot the
restored game. See [backup storage and recovery](docs/save_backups.md).

## Save states

Open the pause menu > **Save states**. Select **Slot**, press Confirm, choose one
of **9 slots** with the directions and press Confirm again. Then select Save state
or Load state. Each slot shows a screenshot preview; controller
navigation, overwrite confirmation and feedback stay inside the menu.
**Undo last operation** restores the previous slot file after saving, or the
pre-load game state after loading (one level, current session only).
Files are named `slot-1.ffstate` through `slot-9.ffstate` under
`SaveStates/<ROM SHA-256>/` beside the selected cartridge `.sav`.
See [save state behavior and compatibility](docs/save_states.md); use ordinary
in-game `.sav` saves for transfer to a GBA or another emulator.

## Development history and project skills

### Public progress reports

- **Code matching.** ByteMatch shows matched bytes and functions for a verified
  sample of original European Thumb routines. Use the history to follow its
  measured progress or open a unit to inspect its functions and any linked
  source. The headline percentage applies to that sample.
  [ByteMatch EUR Thumb leaf sample](https://bytematch.dev/DragonautMk/FFTA-DE-ReBuild/EUR-Thumb-leaves)
- **ROM resources.** The ROM coverage map shows identified data ranges and the
  evidence for their use. Use it to find a resource family by name or address.
  [Public ROM coverage map](https://dragonautmk.github.io/FFTA-DE-ReBuild/development/rom-coverage/) ·
  [Coverage guide](docs/development/ROM_COVERAGE.md)

### Local reports and contributions

For local reports, generate and open `index.html` at the repository root. It
collects coverage maps, graphics inspectors and comparisons with search and
filters. Windows: `.\scripts\windows\report_home.ps1 -OpenReport`; Linux:
`bash scripts/linux/report_home.sh`. Both reuse the existing coverage Docker
image. See [homepage generation and scope](docs/report_home.md). The generated
catalog stays local and is ignored by Git.

See [CHANGELOG.md](CHANGELOG.md) for changes since the last release, the
[release notes](docs/releases/) and the [monthly change history](docs/changelog/).
See the [desktop performance TODO](docs/development/PERFORMANCE_TODO.md) for
prioritized optimization work, CPU/GPU candidates and correctness gates.
[AGENTS.md](AGENTS.md) routes the local development, Windows validation and
project memory skills. Follow the [memory workflow](docs/development/MEMORY_WORKFLOW.md)
to record changes and run `python3 scripts/project_memory.py check` before handoff.

## 📜 License and credits

- This fork's original contributions are copyright © 2026 Michele Savarese and
  contributors and are available under the MIT license. See [LICENSE](Licenses/LICENSE).
- The original FFTARecomp project is by [Jorge.R](https://github.com/Jorge262007).
  Its copyright notice remains in the license, alongside the notice for JRickey's
  upstream gba-recomp code.
- [gba-recomp](https://github.com/JRickey/gba-recomp) is available under MIT or
  Apache-2.0. `gamedb.sqlite` is by JRickey and released under CC0 1.0.
- Dependencies, bundled tools and other components retain their own licenses;
  see [credits](Licenses/CREDITS.md) and [third-party notices](Licenses/README.md).
- *Final Fantasy Tactics Advance* and related names belong to their respective
  rightsholders. This fan project is not affiliated with Square Enix or Nintendo
  and does not distribute ROMs or copyrighted game data.

---

## Useful controls and commands

### In-game menu

- **Open the menu:** `Esc` on the keyboard, or `Start + Back` / Guide on a
  gamepad with the default bindings. Menu shortcuts can be remapped.
- **Navigate:** arrow keys or D-pad. Press `Left` at the edge of the content to
  reach the sidebar; press `Right` on a section to enter it. `Tab` / `X` also
  switches focus between the sidebar and content.
- **Change an option:** select it and press `Enter` / `A`, move to the desired
  value, then press `Enter` / `A` again. `Esc` / `B` cancels the pending change.
- **Show complete details:** `F1` / right-stick click (`RS CLICK`).
- **Gamepad shortcuts while the menu is open:** `LB` / `RB` lower / raise volume;
  `LB + RB` toggles mute. `LT` / `RT` lower / raise Fast Forward speed;
  `LT + RT` toggles Fast Forward. The menu displays hints for the last input used.

### Unlock the Debug menu

With the menu open, press the following sequence using the keyboard arrows or
D-pad, releasing between presses:

**Up, Up, Down, Down, Left, Left, Right, Right**

The Debug section is hidden by default. The sequence saves `debug = true`, so
it stays unlocked after restarting. To enable it manually, close the game, add
`debug = true` to `av.cfg`, and restart. Set it to `false` to hide Debug again.
In a portable installation the file is `Data/config/av.cfg`; installed-mode
paths are listed in [portable storage](docs/portable.md#shared-storage). Debug
visibility does not replace the separate isolated-session checks for debug tools.
See [menu unlock and controls](docs/menu_clan_atlas.md#sblocco-permanente-di-debug).

### Commands from the source checkout

Run these from the repository root. Replace example paths with your own files;
ROMs and generated game data stay local. Docker commands require Docker with
Buildx; the PowerShell examples use Docker Desktop with Linux containers.

**Build the desktop executables with the local Rust toolchain:**

```bash
cargo build --locked --release -p recomp -p ffta-play
```

For a portable package, use the native or Docker build commands in
[Building from source](#-building-from-source); packaging also supplies TinyCC,
public tools and documentation.

**Extract decoded data from your EUR ROM with Docker:**

```bash
bash scripts/linux/extract_rom_data_docker.sh "path/to/your-eur.gba"
```

```powershell
.\scripts\windows\extract_rom_data_docker.ps1 -RomPath "path\to\your-eur.gba"
```

The default output is under `target/rom-data/`. See [ROM data extraction](docs/rom_data.md#run-extraction-with-docker) for options and output details.

**Change text, items, jobs, abilities and missions:** see [Making mods](docs/modding.md).
This is an early feature for builds from source.

**Generate the ROM coverage report with Docker:**

```bash
bash scripts/linux/rom_coverage_docker.sh --rom "path/to/your-eur.gba"
```

```powershell
.\scripts\windows\rom_coverage_docker.ps1 -RomPath "path\to\your-eur.gba" -OpenReport
```

The full local report is under `target/rom-coverage-local/`. If `target/` or
its log directory is unwritable, the Linux launcher uses `out/rom-coverage/report/`.
The public aggregate snapshot is under `docs/development/rom-coverage/`. The snapshot
committed to `decomp` is also available as the
[interactive public map](https://dragonautmk.github.io/FFTA-DE-ReBuild/development/rom-coverage/).
Its evidence, limitations and update process are described in the
[ROM coverage guide](docs/development/ROM_COVERAGE.md).

**Refresh the local report homepage** (uses the existing
`ffta-rom-coverage:local` Docker image; no image build or extraction):

```bash
bash scripts/linux/report_home.sh
```

```powershell
.\scripts\windows\report_home.ps1 -OpenReport
```

Open the resulting root `index.html` in a browser. Add `--python` on Linux or
`-Python` on Windows to use local Python instead. See the
[report homepage guide](docs/report_home.md).

**Check project memory and menu reference inventories:**

```bash
python3 scripts/project_memory.py check
python3 scripts/menu_atlas_tasks.py --check
python3 scripts/menu_atlas_inventory.py --check
```

Use `python` instead of `python3` on Windows if that is the installed command.
The [script guide](scripts/README.md) lists additional helpers and requirements.
Maintained documentation and default product/tooling text use English across
both source trees; optional translations remain available. See the
[English-first policy](docs/development/ENGLISH_FIRST.md).


**Create a private Windows portable ZIP with local debug assets:**

```bash
bash scripts/linux/export_debug_assets.sh
```

```powershell
.\scripts\windows\export_debug_assets.ps1
```

The script prints a new ZIP under `dist/debug-assets/`. Extract it into the
project root, open `FFTARecomp-debug-EUR/` and select your own EUR ROM on first
launch. Open `DEBUG-ASSETS.html` in the extracted folder to search all discovered
workspace debug saves, snapshots, inputs, recordings and reports, including later
`target/` assets. Consecutive micro-snapshots are reduced to representative points;
use `bash scripts/linux/export_debug_assets_extended.sh` or
`.\scripts\windows\export_debug_assets_extended.ps1` for the separately named
extended ZIP with every intermediate. Neither edition deletes source states.
Additional numbered EUR/USA
catalogs expose the selected saves without the menu's slot limit. Keep this private ZIP local. Prerequisites,
exclusions and contents: [private debug asset export](docs/private_debug_assets.md).
