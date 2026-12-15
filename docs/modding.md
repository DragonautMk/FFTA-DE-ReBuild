# Making mods: what works today

Status on December 14, 2026, for the EUR ROM. A mod is a folder of small JSON files, PNG pictures and WAV sounds. You write
only the values you change, and the game reads the folder when it starts. No programming and no
ROM patching.

This is an early version. It exists only in builds made from source, and field names can still change until the first public release that accepts mods. From then on they are
[permanent](asset_pack.md#compatibility-rules).

## What you can change

| Area | Amount | Examples |
|---|---|---|
| Text | 14,829 entries in each of five languages | Names, menus, help, shop and mission text, story dialogue |
| Font | 3,175 letters | A new style, the letters of another alphabet, spacing |
| Items | 375 | Price, bonuses, element, shop stage, worn effects, abilities taught |
| Jobs | 100 | Movement, starting statistics, growth, resistance to each element |
| Abilities | 344 | MP and AP cost, power, element, range and area, stealable or not |
| Effects of abilities | 209 | Whom an ability touches, what it does, how often and how much; two free places for new effects; which statuses stop or end each action and reaction |
| Unit colors | 14 palettes | The blue, red and green sets shared by all units, status tints, some bosses |
| Sprites | 242 sheets, 5,262 frames | New drawings for units on the map and weapons in battle |
| Animations | 3,070 actions of 245 sprites | Another order, speed or position of the frames, new frames, new poses |
| Item icons | 521 pictures | New drawings or colors for items and mission items in the menus |
| Other menu pictures | 62 icons, 44 job labels in five languages, 54 units | Tabs, marks, the short name of a job, the units of the party list |
| Portraits | 103 pictures | A new face for a job or a character, drawn in any editor |
| Characters | 93 | Job, name, sprite, colors and portrait of the people of the story |
| Ability lists | 661 places, 87 jobs, 216 item sets | What each job can learn, its AP, what each weapon teaches |
| Battles | 2,850 units in 442 battles | Job, level, equipment, abilities, name, side and place of every enemy and guest, more enemies, the map, the judge, how many units you bring |
| Maps | 162 | New drawings and colors, moving parts such as water, what stands in front of the units, height of each cell, walls, water |
| Music and sounds | 45 songs, 409 effects, 277 samples | The notes of a song as a MIDI file, your own recordings, new battle music, another sound for an instrument |
| Instruments | 429 | Volume curve, sample, simple waves, which notes each sound plays, new instruments with your samples |
| Events | 226 scenes | What people say and do in the story and around battles, new lines, camera, music |
| Scenes | 255 | Which event and which battle a mission starts, and where |
| Clans | 58 | What a clan says on the world map, what it asks for and gives, whether it fights |
| Missions | 511 | Fee, rewards, who may join, when it appears, what it unlocks |

Every field is in the [format reference](asset_pack.md).

## What you cannot change yet

- The pictures of spells and of the world map.
- The notes of the sound effects. You can replace a sound with a recording.
- The size of a table: you can rewrite a mission or an item, not add one.
- How many abilities a race can learn.
- The USA and Japanese ROMs.

## Make a mod

You need the `recomp` program and your own EUR ROM.

1. **Prepare the game data** (once). The command prints where it put the dataset, a folder that
   contains `manifest.toml`.

   ```sh
   recomp rom-data prepare my-eur.gba
   ```

2. **Export the originals** into a new folder. Use it to look values up, not to edit.

   ```sh
   recomp assets export <dataset> originals
   ```

3. **Create your mod folder** with only the files and values you change:

   ```text
   my-mod/
     data/items.json
     data/jobs.json
     data/abilities.json
     data/missions.json
     data/palettes.json
     graphics/portraits/0015.png
     text/en/strings/menu_labels.json
   ```

4. **Check it.** This lists every mistake at once and changes nothing in the game.

   ```sh
   recomp assets check <dataset> my-mod
   ```

5. **Play with it.** Restart after each change.

   ```sh
   recomp play my-eur.gba --assets my-mod
   ```

## Examples

Find an entry by its `name` in the exported `data/` file, then use that entry's number. Text
tables have their own numbering: the Bronze Helm is item `0265`, but its name is entry `0388`
of `strings/names`.

### Items

A cheaper, stronger Bronze Helm that stops poison and halves fire damage, in `data/items.json`:

```json
{
  "schema": "ffta-items-1",
  "items": {
    "0265": { "buy_price": 1234, "defense": 19, "effects": ["immune_poison", "halve_fire"] }
  }
}
```

### Jobs and abilities

One more step for job 2, and a 1 MP spell, in two files:

```json
{ "schema": "ffta-jobs-1", "jobs": { "0002": { "move": 6 } } }
```

```json
{ "schema": "ffta-abilities-1", "abilities": { "0005": { "mp_cost": 1 } } }
```

### What jobs and items teach

In `data/ability_lists.json`. This teaches Firaga to human Soldiers, with the Short Sword:

```json
{
  "schema": "ffta-ability-lists-1",
  "lists": { "human": { "02": { "ability": "Firaga", "ap_cost": 100 } } },
  "item_sets": { "0001": { "teaches": [ { "job": 2, "ability": "Firaga" } ] } }
}
```

Row 2 held Powerbreak, so units that had learned it know Firaga instead. Each job teaches a run of rows:
the `jobs` part of the file shows which. [How lists work](asset_pack.md#change-what-jobs-and-items-teach).

### Unit colors

To give a job another of the three color sets, edit the job. White Monks of the clan in green, and
enemy Soldiers in blue:

```json
{
  "schema": "ffta-jobs-1",
  "jobs": { "0017": { "clan_palette": "green" }, "0002": { "enemy_palette": "blue" } }
}
```

To change the colors themselves, copy a palette from the exported `data/palettes.json` and edit its
`#rrggbb` values. All units that share the palette change together.
[Palette list and rules](asset_pack.md#change-a-unit-palette).

### Portraits and looks

Save your drawing as `graphics/portraits/0015.png` and every White Monk gets that face, in menus,
battles and dialogue. Keep it 64x104 pixels with a transparent background and at most 47 colors. The
exported `data/portraits.json` tells which number belongs to whom.
[Size rules and enemy colors](asset_pack.md#change-a-portrait).

To give the Cid of your clan another existing sprite, in `data/characters.json`:

```json
{
  "schema": "ffta-characters-1",
  "characters": { "0094": { "sprite": 43, "alternate_sprite": 231 } }
}
```

### Item icons

Draw a 16x16 PNG and name it after the item: `graphics/item_icons/0265.png` is the Bronze Helm. Use the colors of
one common palette; the exported originals show them. [All the rules](asset_pack.md#change-an-item-icon).

[Other menu pictures](asset_pack.md#change-other-menu-pictures) work the same way, words on windows included. [Panels and signs](asset_pack.md#change-panels-and-signs), such as Move and Jump, are on larger sheets. To recolor all windows,
change `interface/window` in [`data/palettes.json`](asset_pack.md#change-a-unit-palette). If you draw a new sprite for a job,
draw its `graphics/menu_units` picture too: the party list does not use the sprite.

### Sprites

Export the originals, find the sheet in `data/sprites.json`, and paint over
`graphics/sprites/0015.png` (White Monk) with the colors it already has. Put only the sheets you
changed in the mod:

```text
my-mod/
  graphics/sprites/0015.png
  graphics/sprites/0203.png
```

The second one is the same unit standing in water.
[All the rules](asset_pack.md#change-a-sprite).

To add frames, draw them after the last one, also in new rows at the bottom of the sheet. Then show them in
`data/animations/0015.json`. This gives the White Monk a slower breath that ends with a new frame, number 42:

```json
{
  "schema": "ffta-animations-1",
  "actions": {
    "00": {
      "front": [
        { "frame": 0, "at": [0, 8], "time": 24 },
        { "frame": 1, "at": [0, 8], "time": 12 },
        { "frame": 42, "at": [0, 8], "time": 24 }
      ]
    }
  }
}
```

[Steps, actions and their numbers](asset_pack.md#change-an-animation).

### Enemies

`data/battles.json` lists every battle with the missions that lead to it. This gives the Blue Geniuses
a Malboro and a boss with a new name:

```json
{
  "schema": "ffta-battles-1",
  "battles": {
    "0272": {
      "units": {
        "01": { "name_entry": 47 },
        "02": { "job": 64, "level": 30, "item_1": 0, "item_2": 0, "item_3": 0, "item_4": 0,
                "abilities": ["Bad Breath", "Counter"], "reaction": "Counter", "support": "none" }
      }
    }
  }
}
```

`"level": 0` makes an enemy follow the average level of your clan. A job of another race needs
its own abilities, and the build does not check equipment against the job.
[All fields](asset_pack.md#change-the-units-of-a-battle).

The battle itself has the map, the starting places and the judge. This adds a Flan to the battle and lets
the player bring only four units:

```json
"0315": { "player_units": 4, "units": { "06": { "job": 47, "x": 5, "y": 9, "facing": "up_right" } } }
```

To find cells, read the map in `data/maps.json`: `x` is the place in the row and `y` the row.
[Rules for places](asset_pack.md#change-the-units-of-a-battle) and
[for the ground](asset_pack.md#change-the-ground-of-a-map).

### Maps

To redraw a map, copy `graphics/maps/0040_back.png` or `0040_front.png` from the export and paint on it in any editor.
The back is the map itself. The front is for what covers units, and `data/maps.json` says on which cell each piece stands.
`battles` in that file tells you which battles use a map; it is often more than one.
[Example with an object, colors and limits](asset_pack.md#change-the-picture-of-a-map).

### Music

To change the notes, open `audio/songs/0011.mid` from the export in a music editor, and save it as MIDI with the same name
in your mod. Keep the marks `[` and `]`: they say which part repeats. The program numbers are the instruments of the game: load
`audio/instruments.sf2` from the export in your editor to hear them. [What each channel and controller does](asset_pack.md#notes-of-a-song).

To use a recording instead, save your track as a WAV and name it after the song: `audio/songs/0011.wav` is the most common battle music. Put a part
that plays only once at the start in a second file:

```text
my-mod/
  audio/songs/0011_intro.wav
  audio/songs/0011.wav
```

The second file repeats for as long as the battle lasts. `music` in the exported `data/battles.json` tells the song of each battle. To add a
song instead of replacing one, use a free number such as `0050.wav` or `0050.mid` and write it as the `music` of your battle.
[All the rules](asset_pack.md#change-the-music).

To make a new instrument, add its sound as `audio/samples/0300.wav` and describe it in `data/instruments.json`. Then choose its number as
the program of a channel. [Fields and example](asset_pack.md#change-an-instrument).

### Mission rewards and recruits

In `data/missions.json`:

```json
{
  "schema": "ffta-missions-1",
  "missions": {
    "0108": { "reward_gil": 12400, "reward_item_1": 265, "recruit": "human" },
    "0260": { "rank": 6, "information_fee": 2000 }
  }
}
```

- Money is stored in steps of 200 gil and AP in steps of 10. 500 gil is refused, not rounded.
- `reward_item_1` takes an item number or a random list, from `random_1` (early items) to
  `random_7` (best ones) and `random_mythril`.
- A mission already offered or accepted in your save keeps the reward items it drew earlier. Gil, AP
  and recruits follow the mod at once.
- `recruit` chooses the list of units who may ask to join. It is a chance, not a promise: the
  `human` list offers someone about half of the time. The clan also needs a free place.

### A chain of missions

Finishing mission *N* turns on story event 767 + *N*. To offer mission 260 only after
mission 108, ask for event 875:

```json
{
  "schema": "ffta-missions-1",
  "missions": {
    "0260": { "condition_3": 875, "condition_3_value": 1 }
  }
}
```

Each mission has three conditions, and all must be true. Mission 260 uses two, so the third is
free. Replacing a used one removes the original requirement: read the original entry first.
[How conditions and results work](asset_pack.md#mission-conditions-and-results).

### Text

`text/it/strings/menu_labels.json` renames one command in Italian. Other languages keep theirs:

```json
{
  "schema": "ffta-text-1",
  "locale": "it",
  "table": "strings/menu_labels",
  "entries": { "0008": "Cammina" }
}
```

The same works for a whole translation. If your language needs letters that the game lacks,
[add them to the font](asset_pack.md#change-the-font).

The words in braces are commands: `{wait}` waits for a button, `{clear}` starts a new page, `{insert:3}` is the name of the clan.
You can add them, but keep those at the end of the original. [All commands](asset_pack.md#markup).

The game does not wrap lines, so text that is too wide is cut. `recomp assets check` warns you about it.

### Events

Each file in `data/events` is one scene. Look for the name of your mission in the files, copy the one you want and edit its
commands. This adds a line that the game did not have. First the text, `text/en/dialogue/bank_50.json`:

```json
{
  "schema": "ffta-text-1",
  "locale": "en",
  "table": "dialogue/bank_50",
  "entries": { "0009": "This line did not\nexist before!{wait}{clear}" }
}
```

Then the command, in your copy of the event. Numbers from 240 are the lines of `bank_50`, so entry 9 is 249:

```json
{"do": "say", "text": 249, "unit": 128, "place": "bottom_left"}
```

Only use units that are in the scene. [All about events](asset_pack.md#change-an-event).

## Use several mods

Put each mod in its own folder inside one folder, and give every mod a `mod.toml`:

```text
mods/
  mods.toml          optional: which ones, in which order
  round-faces/
    mod.toml
    graphics/portraits/0015.png
  cheap-shop/
    mod.toml
    data/items.json
```

```toml
id = "round-faces"
api = 1
name = "Round faces"
version = "1.0"
author = "You"
description = "New portraits for the clan"
changes = ["portraits"]
source = "https://github.com/you/round-faces"
requires = ["other-mod >= 1.2"]
after = ["cheap-shop"]
```

`id` is how other mods name yours, so keep it forever: lowercase letters, digits, `-` and `_`. Leave out
the lines you do not need.

| Field | Effect |
|---|---|
| `api` | The [mod API level](#mod-api-level) you wrote the mod for. With it, `name`, `version` and `description` are required too |
| `changes` | The [areas of the game](#see-what-mods-change) it changes |
| `source` | Where you publish it. **Check for mod updates** also looks there when a player copied the folder by hand |
| `requires` | Those mods must be active. They load first. `>= 1.2` asks for that version or a later one |
| `after` | Those mods load first if they are active |
| `incompatible` | This mod is left out if one of them is active |
| `game` | `"eur"`, the only choice today |

### Mod API level

The level says what mods can use. The game has one level, shown in **System > Mods** and by `recomp mods`.
It rises when the files or `mod.toml` gain something new.

| Level | What it brought |
|---|---|
| 1 | Everything in this guide |

- Write `api` with the level of the game you test with.
- A mod for a higher level than the game has is skipped, and the player is told to update the game.
- A mod for a lower level keeps working. If an old format ever has to be dropped, mods below that level
  are skipped with a message that asks for an update of the mod.
- A mod without `api` still works from the folder, with a notice. Installing from a link requires it.

### Install mods

Players find everything in the game menu, under **System > Mods**.

**From a link.** Copy the address of the mod in the browser, then choose **Add a mod from the copied link**.
The game downloads it, checks it and turns it on. **Restart with these mods** applies it.

| Link | What is installed |
|---|---|
| A repository, `https://github.com/author/mod` | The highest version tag, such as `v1.2`. Without version tags, the main branch |
| A branch, or a folder in it | That branch |
| A release or a tag | Always that version |
| A `.zip` or `.tar.gz` file | That file |

GitHub, GitLab, Codeberg, Bitbucket and other public Git services work, without an account. A repository can hold one mod in
its main folder, or several up to two folders deep. Several are installed turned off, so that you can choose.

The link is kept. The game looks for later versions by itself and tells you in the menu. It never installs one by itself: choose **Install updates**. **Look for mod updates at startup**
turns the search off. An update replaces the folder of the mod, including files you changed there. The version
before is kept, and `recomp mods restore <id>` brings it back.

**Many mods are looked up in turns.** Sites limit how much they can be asked in an hour, so the game never asks about
all mods together:

- When it starts, and then every ten minutes while you play, it asks about at most five links of each site. The mods
  not asked about for longest go first, and each one is asked about every six hours at most.
- Each site has its own count for the hour: 30 requests for GitHub and GitLab, 20 for Bitbucket and Codeberg, 15 for any other.
  These are careful numbers of this game, not the limits of the sites. The automatic search uses half of them, so that you can still
  add or update mods.
- A site that answers "too many requests" is left alone for as long as it says. The other sites go on.
- **Check for mod updates** asks about all mods at once, as far as the hour allows. The rest is left for later, and the
  menu says how many. **Install updates** only asks about the mods with a known update.

The counts are kept in `links.toml`, in the mods folder, so restarting does not reset them.

Only data files are installed: programs, scripts and links inside a download are left out. The download needs
the program `curl`, which Windows 10 and later and most Linux systems have.

**By hand.** Choose **Open the mods folder** and put the folder of the mod there. The game looks at the folder
each time it starts and each time you open the menu.

Press Enter on a mod to choose what to do with it:

| Choice | Effect |
|---|---|
| **Turn on**, **Turn off** | From the next start |
| **Load earlier**, **Load later** | Changes the order. Active mods come first in the list, in load order |
| **Previous version** | Brings back the version before the last update. Choose it again to undo it |
| **Remove** | Takes the mod out of the list. Its folder goes to `.removed` in the mods folder, so you can put it back by hand |

The line at the bottom tells what the selected mod is and what it changes, or why it was skipped. **F1** shows
all of it.

### Profiles

A profile is a set of mods with its own order and **its own progress**. Use one for each way to play, such as a
hard mode beside a game with only new portraits. In **Mod profile** choose **New profile with these mods**, then
change the mods and choose **Restart with these mods**. Its progress starts as a copy of your normal save.

New profiles get a number. To choose the name, use `recomp mods profile new "Hard mode"`, or change `name` in `mods.toml`.
**Remove this profile** forgets the set of mods but keeps the save.

The same from a terminal:

```sh
recomp mods                 # every mod: API level, areas, shared values, link
recomp mods add <link>
recomp mods check
recomp mods update [id]     # the updates that a check found, or one mod
recomp mods restore <id>    # the version before the last update
recomp mods remove <id>
recomp mods open
recomp mods profile                 # list; also: new <name>, use <id>, remove <id>
```

### See what mods change

The game finds the areas of each mod from its files and shows them. `changes` lets you declare them, and
`recomp assets check` warns when the two do not match, which often means a file that you did not want to share.

`abilities`, `battles`, `characters`, `clans`, `events`, `font`, `interface`, `items`, `jobs`, `maps`, `missions`,
`music`, `portraits`, `sounds`, `sprites`, `status`, `texts`, `unit_colors`

Two mods in one area usually work together. The list also says when two mods set **the same value differently**, and how
many times, even before you turn them on. Then choose the order, because the later mod wins. `recomp assets check`
names each of those values. The count in the menu does not look at the original data, so a mod
that contains whole exported files can count too many.

### Folders and rules

| Installation | Folder |
|---|---|
| Portable | `mods` beside the program |
| Windows | `%LOCALAPPDATA%\FFTARecomp\mods` |
| Linux | `~/.local/share/FFTARecomp/mods` |

`FFTA_MODS_DIR` names another folder and `--no-mods` ignores it once. While you write a mod, `--assets` is
quicker. It takes the place of the player's folder:

```sh
recomp play my-eur.gba --assets mods
```

- `mods.toml` contains `enabled = ["cheap-shop", "round-faces"]`, and the profiles if there are any. Without it every mod is
  active, in alphabetical order. The menu writes this file and puts a mod that you turn on last.
- Mods combine **value by value**. One can change the price of an item and another its defense. When two
  change the same value, the one that loads later wins and the game prints it. A picture counts as one
  value, with three exceptions: each letter of the font, each frame of a sprite and each 8x8 square of a map stands alone.
- Only differences from the original count. A mod that contains a whole exported file does not undo the
  mods before it.
- A mod with a mistake is skipped, with the reason, together with the mods that need it. The others
  still work. A single mod given on its own must be correct, otherwise the game does not start.
- To try folders without moving them, repeat the option: `--assets mod-a --assets mod-b`.

`recomp assets check <dataset> mods` shows the load order, the skipped mods and the conflicts without
starting the game. A mod folder may also contain `.md` files, `LICENSE`, `preview.png`, hidden files, and the folders `docs`,
`tools` and `source` for your own work. The game does not read them.

## When a value is refused

A mod with a mistake does not start. The message gives the file, the entry and the reason:

```text
data/missions.json entry 0260: reward_gil must be a multiple of 200
```

Unknown names are refused too, so a spelling mistake never passes in silence. Some limits, such as
`move` up to 8, are near the highest original value, because the game does not check them itself.
They may be raised later.

The check covers form, not balance or logic. It accepts a mission that can never appear.

## Share a mod

Share the folder, not the `.ffpack` file: a pack fits one game version only, while the game
compiles a folder by itself. Include only the entries you changed, and nothing from the `originals`
folder, which contains the game's own data.

The easiest way is a public repository with `mod.toml` in its main folder. Players paste its link, and get your
updates:

1. Change `version` in `mod.toml` and commit.
2. Add a tag with the same version, such as `v1.1`, and push it. Tags like `v2.0-beta` are not offered.

Without version tags players follow the main branch, and every commit is an update. Keep the `id`: an update with another
one is refused.

## Saves

- **In-game saves** with mods go to their own file, such as `ffta-mods.sav` beside `ffta.sav`. It starts as a
  copy of the normal save. The game with mods never writes the normal one.
- Each [profile](#profiles) has its own file, such as `ffta-mods-hard-mode.sav`.
- Inside one profile, what the game already wrote stays when you turn a mod off: money earned, units recruited,
  missions completed. A save can also hold things that only existed in that mod. So the game remembers the
  mods of each save, in a file such as `ffta-mods.mods.toml`:
  - **Restart with these mods** warns you when the progress was made with a mod that is now off. Choose it again to
    go on.
  - The save is copied to `SaveBackups/before-mod-changes` before it is used without one of its mods, or
    with another version of one. The last ten copies are kept. To go back, close the game and put a copy in place
    of the save.
- **If the game stops in its first minute with mods**, the next start leaves them out once and uses the normal
  save. The menu says so, and **Restart with these mods** tries them again.
- **Snapshots** made with a mod load only with exactly the same mod content. Use the in-game save
  while you are still editing.
- A snapshot made without the mod still holds the old colors in memory. Load an in-game save to
  see a palette edit everywhere.

## How much has been tested

| Level | What |
|---|---|
| Seen working in game | Longer text in a menu, a dialogue and a help box. Item price and defense, shop stage. Job move, jump and evade. MP cost. Mission fee, rank, icon, gil and AP reward paid, choice of recruits. Common unit palettes and the job's choice of palette. New portraits in the party list, unit screen, battle and dialogue. Three mods combined, one skipped. Sprite and portrait of a job and of a character. Job, level, name, title, equipment, place and direction of enemies. New enemies, another map, starting places, a judge. Raised and blocked cells. A new object on a map that hides a unit, and a recolored map, new moving parts and other water. A job's action replaced by another race's, cast in battle. New colors for a unit on the map and for a weapon during an attack. New frames for a unit, its animation, and slower attacks. New item icons, also with another palette. A new letter, a redrawn one and a wider one. Units in the party list and job choice, job labels on item pages, tabs of the item list. A changed event with new lines, an action and a condition. A recording as battle music, and rewritten samples, checked by measuring the sound. The requests, gifts and replies of a clan. An ability with new effects, one after the other |
| Read in the original code, not tried with an edit | Worn effects, AP costs, abilities taught by items, hidden weapons, mission conditions and results, repeat and retry days, reward item lists, boss and status palettes, enemy portrait colors, the other character fields |
| Name from the USA reference, checked for consistency on EUR data | Most other fields |

Edits were tried on Linux with the test commands. In the normal window, also on Linux, we tried the mod
list, the restart and the separate save. Windows has not been tested yet.

Data whose purpose is still unknown is not editable. It is
[listed with what we know](asset_pack.md#not-exported), and you are welcome to help identify it.

## What comes next

More graphics, and the notes of the sound effects. See the [plan](development/ASSET_PIPELINE_TODO.md).
