# Making mods: what works today

Status on December 17, 2026, for the EUR ROM. A mod is a folder of small JSON files, PNG pictures and WAV sounds. You write
only the values you change, and the game reads the folder when it starts. No programming and no
ROM patching.

You need release 1.3.0 or later, 1.4.0 for what [level 2](#mod-api-level) brought, and a build supporting the level required by your mod for levels 3 through 7. The names and words in this guide are [permanent](asset_pack.md#compatibility-rules) since
1.3.0: a mod that loads today keeps loading in later versions.

## What you can change

| Area | Amount | Examples |
|---|---|---|
| Text | 14,829 entries in each of five languages, and new languages | Names, menus, help, shop and mission text, story dialogue |
| Font | 3,175 letters | A new style, the letters of another alphabet, spacing |
| Items | 375 | Price, bonuses, element, shop stage, worn effects, abilities taught |
| New items | Up to 399 | Weapons, armor, accessories and up to 7 consumables that the game does not have, with name, help and picture |
| Jobs | 100 | Movement, starting statistics, growth, resistance to each element |
| Abilities | 344 | MP and AP cost, power, element, range and area, stealable or not |
| Effects of abilities | 209 | Whom an ability touches, what it does, how often and how much; 17 places for new effects; which statuses stop or end each action and reaction |
| Laws | 85 laws, 140 days | What each law forbids or that it forbids nothing, when a red card comes, its law cards, which laws each day has |
| Growth of the clan | 99 levels, 64 gifts, 51 titles, 5 towns, 14 foods | Skills and discounts of each level, the items that skills bring, the conditions of titles, what each town sells more and cheaper, fees of missions, what monsters like to eat, how often a unit sent alone succeeds |
| Recruits | 136 candidates in 21 lists | Who may ask to join after a mission: job, level, abilities and chance |
| New game | Gil, items and units | What the clan has at the start |
| Rules | 29 numbers | How much gil, AP, experience, MP and judge points everybody gets, the chance of blows and critical blows, how much they and falls hurt, how much healing, Regen and Poison count, how soon a unit has its next turn, the level of the enemies that follow the clan |
| World map | 30 regions, 68 treasures, 30 places, 45 roads, 4 pictures | The kind of each region, where it goes by itself, what the clan finds when it places one, where and how often clans appear, the position of the places, the roads, the drawing and the colors of the map |
| Mission items | 127 | What they add in battle, which elements they help, who they attract |
| Equipment | 34 sets of 28 types | Which weapons and armor each job can wear |
| Requirements of jobs | 42 jobs | Which abilities a unit must master before it can take a job |
| Random items | 18 lists of 20 items | What a mission with a random item can give, what the clans of the world map leave and what enemies throw |
| Unit colors | 14 palettes | The blue, red and green sets shared by all units, status tints, some bosses |
| Sprites | 242 sheets, 5,262 frames | New drawings for units on the map and weapons in battle |
| Animations | 3,070 actions of 245 sprites | Another order, speed or position of the frames, new frames, new poses |
| Item icons | 521 pictures | New drawings or colors for items and mission items in the menus |
| Other menu pictures | 62 icons, 44 job labels in five languages, 54 units | Tabs, marks, the short name of a job, the units of the party list |
| Portraits | 103 pictures | A new face for a job or a character, drawn in any editor |
| HD pictures | Every picture of the game | [Texture packs](asset_pack.md#hd-pictures): the same pictures with up to 8 times the detail, for each set of colors; `recomp assets hd-template` writes them all to start from |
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

- The pictures of spells.
- The notes of the sound effects. You can replace a sound with a recording.
- The size of most tables: you can rewrite a mission, a job or an ability, not add one. [Items](#a-new-item) can be added.
- How many abilities a race can learn.
- The USA and Japanese ROMs.

## Make a mod

You need the `recomp` program, which is in the folder of the game, and your own EUR ROM.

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

   **Help while you type.** This command adds descriptions of the files to your mod:

   ```sh
   recomp assets schemas <dataset> my-mod
   ```

   Open `my-mod` in VS Code. It then suggests fields and values, and underlines unknown fields and wrong
   values. The files are in the hidden folder `.vscode`, which the game ignores. If you already have settings
   there, they stay as they are, and you add the descriptions yourself from `.vscode/schemas`. The editor only advises,
   so it can miss a mistake that `recomp assets check` finds.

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

### A new item

A sword that the shops sell from the start, in `data/new_items.json`, with its picture in `graphics/item_icons/0601.png`:

```json
{
  "schema": "ffta-new-items-1",
  "items": {
    "0601": {
      "like": "0001",
      "name": "Wolf Fang",
      "description": "A short sword with the\nbite of a wolf.{wait}{clear}",
      "values": { "attack": 40, "buy_price": 1200, "effects": ["boost_dark"] }
    }
  }
}
```

It has everything else from item 1, the Short Sword. Choose a number from 601 to 999 that other mods do not use, and keep it, because saves
remember the number. The file needs `api = 2`. [Fields and limits](asset_pack.md#add-an-item).

When two active mods define the same new item ID independently, even if they
write different fields, the first valid mod in load order keeps the ID. The game skips the later mod and any mods that
require it. `recomp assets check` names both mods and the ID. An explicit list of
individual mod folders fails on the collision. If both mods are already published,
use only one until their authors provide compatible versions. Changing an item's
ID in an update would change what existing saves refer to.

The check, pack build and game startup reports for mod folders list each accepted new item as
`New item 0601: owner mod-id`. The owner is the first valid defining mod; a
dependent override does not become the owner. Skipped and disabled mods are not
listed as owners. The compiled pack carries the same ownership map, including
when it is empty; older packs have unknown ownership. The map does not record
or protect ownership in a save. Packs with this metadata require a version of
the game that supports [pack format 2](asset_pack.md#pack-file-version-2).

To edit another mod's new item on purpose, include its mod ID in
[`requires`](#need-another-mod) and supply a valid item entry with the same
number. You may supply only the fields you change; the required mod supplies
the rest. Fields then combine by the usual load-order rules. An `after` entry
only changes load order. Selected winners must leave a complete item for the
checked item-reference formats; otherwise the affected mods are skipped.

To use a new item from a required mod in a battle, reward, starting inventory
or another item list, use its number and declare the owning mod in
`requires`. A dependency of a required mod can supply the item as well.
The loader checks the item against the choices active in that dependency.
If the dependency no longer supplies the number, the referencing mod is
skipped with an error. Verify version ranges when publishing.

An item `like` a potion, `0362` to `0375`, is a consumable with its own row in the Item menu of battles. `ability` changes what it does:
`"ability": { "power": 200 }` heals more. [A new consumable](asset_pack.md#a-new-consumable).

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

A drawn new frame belongs to the first valid mod that defines its number on
that sheet. An independent mod claiming the same number is skipped with its
dependents, even when the drawings match; an intentional edit must directly
require the owner. Frame numbers on different sheets are separate. An animation
that uses another mod’s new frame must require its owner, directly or through a
dependency. The selected sheet must still contain the frame after winner and
option choices; this also applies to cross-sheet steps and `same_as` actions.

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

New unit numbers belong to the first valid mod that defines them in each battle.
Independent mods cannot claim the same new number; a mod may edit that unit if
it directly requires its owner. New numbers must remain consecutive, so a mod
adding the next one must require the mods that supply its predecessors, directly
or transitively. Selected options and winners must leave the required units and
fields present. Existing units keep their normal merge rules.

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
song instead of replacing one, [give it a name](#new-songs-sounds-and-effects). [All the rules](asset_pack.md#change-the-music).

To make a new instrument, add its sound as `audio/samples/bell.wav` and describe it in `data/instruments.json`. Then choose the number of the instrument as
the program of a channel. [Fields and example](asset_pack.md#change-an-instrument).

### New songs, sounds and effects

Things that the original does not have get a name instead of a number. Put `audio/songs/night-market.wav` in your mod and
choose it by that name in `data/battles.json`:

```json
{ "schema": "ffta-battles-1", "battles": { "0004": { "music": "night-market" } } }
```

| New | Where it is | Where you choose it |
|---|---|---|
| Song | `audio/songs/<name>.mid` or `.wav`, with `<name>_intro.wav` for a part that plays once | `music` of a battle, `song` of `play_song` in an event |
| Sample | `audio/samples/<name>.wav` | `sample` of an instrument |
| Effect | `<name>` in `data/effects.json`, with all four fields | `effect_1` to `effect_4` of an ability |

- A name begins with a letter and has `a-z`, `0-9`, `-` and `_`.
- The game chooses a free number for each name when it puts the mods together, so two mods can both have a `night-market`.
  `recomp assets check` prints the numbers.
- Unqualified names belong to their own mod. To reference an effect, song or
  sample from a different mod, use `mod-id:name` in the fields listed above and
  declare `api = 4`. The defining mod must be in the `requires` dependency
  graph; `after` alone is not enough. For example, `base-effects:venom` refers
  to `venom` in `base-effects`, even if another mod has its own `venom`.
  If the dependency or named asset is missing for the selected choices, including
  when a chosen winner removes it, the referencing mod is skipped with
  a reason. Installation checks syntax first;
  the complete dependency and choice checks run when the mods are combined.
  To intentionally change a named effect, put an entry such as
  `"base-effects:venom": { "action": "damage" }` in your own
  `data/effects.json`. Declare the defining mod directly in `requires` and
  use `api = 4`; `after` or an indirect dependency alone is not enough. Only
  the fields you provide change, including a field set back to the original
  game's value. The original mod remains the owner. Missing effects and
  choices that remove the original are reported.
- To replace a named song or sample from a directly required mod, use portable
  paths such as `audio/overrides/base/songs/theme.wav`,
  `audio/overrides/base/songs/theme.mid`, or
  `audio/overrides/base/samples/bell.wav`. Declare `api = 4` and `base` directly
  in `requires`. The named original must exist in the dependency's selected
  choices. A song replacement is complete: supply its own main recording or MIDI
  and, if needed, `theme_intro.wav`; it does not inherit the original intro. The
  original mod remains the named owner. If a replacement wins, references to the
  original name use it. A selected option replaces a song and its intro together.
- All active mods together can have 55 new songs and 17 new effects. The mod that goes over is skipped, with the reason.
- New instruments have numbers instead, because MIDI files name them by number. If two mods bring different instruments with the same new number in
  `songs`, the later mod gets another free number by itself, in its songs too. It replaces the instrument instead if its `mod.toml` names the other mod in
  `requires` or `after`. Do not use 0 for a new instrument: it never moves.
  If no free song instrument number remains, the later conflicting mod and its
  dependents are skipped, with a diagnostic naming the other mod and the number.
  A check or build given individual
  mod folders fails instead. Disable another mod with new song instruments, or
  declare an intentional replacement. Equal definitions retain their existing
  shared-number behavior.
- New instruments in each sound set (`sounds_1`, `sounds_2`, `sounds_3`) use
  fixed numbers. Independent claims to the same new number in the same set are
  rejected even if their values match. The same number in different sets is
  independent. To edit another mod's new sound instrument, name its owner in
  `requires` or, for compatibility, `after`. A split instrument that uses a
  new instrument from another mod must require it; selected choices and winners
  must still provide the referenced instrument. Existing instruments keep their
  ordinary merge rules.

### Laws

The law "Items" also forbids stealing, "Fire" forbids nothing, and the first day of the story has the law "Swords", in `data/laws.json`:

```json
{
  "schema": "ffta-laws-1",
  "laws": {
    "0020": { "what": ["item", "steal"] },
    "0021": { "forbids": "nothing" }
  },
  "calendar": { "1": { "01": 37 } }
}
```

A law keeps its name until you edit it in `strings/names`. [No Laws](https://github.com/DragonautMk/ffta-no-laws) is a complete mod that
switches every law off. All the words are in the [format reference](asset_pack.md#change-a-law).

### Growth of the clan

Each clan level from 2 to 4 also brings two points of Combat, the first gift for Appraise is three Phoenix Tails, and Cyril sells the
Estreledge from five free regions on, in `data/progress.json`:

```json
{
  "schema": "ffta-progress-1",
  "clan_levels": {
    "02": { "skills": { "combat": 2 } },
    "03": { "skills": { "combat": 2 } },
    "04": { "skills": { "combat": 2 } }
  },
  "skill_gifts": { "62": { "item": 375, "count": 3 } },
  "towns": { "cyril": { "more_items": { "05": 73 } } }
}
```

This file needs `api = 2` in `mod.toml`, so a game that does not have it tells the player to update.
[All the parts and their rules](asset_pack.md#change-the-growth-of-the-clan).

### Rumors of the pubs

A new rumor in Cyril after mission 3, with a second one that comes after reading it, in `data/rumors.json`:

```json
{
  "schema": "ffta-rumors-1",
  "rumors": {
    "0010": { "told": true, "town": "cyril", "told_from": 770, "told_from_value": 1 },
    "0014": { "told": true, "told_from": 1291, "told_from_value": 1 }
  }
}
```

Write the texts in entries `0010` and `0014` of `text/en/archives/archive_13.json`, and the titles in the entries with **one more**, `0011` and
`0015`, of `text/en/strings/misc_labels.json`. The file needs `api = 2`. There are 15 free places:
[list and rules](asset_pack.md#rumors-of-the-pubs).

A mod that changes a free rumor's record or body claims that number, even when
another mod makes identical changes or uses a different language. Independent
claims collide. To edit another mod's rumor, require its owner directly. A title
is also shared with ordinary game text, so changing a title alone does not claim
a rumor. To claim a title-only rumor, use API 5 in `mod.toml`:

```toml
api = 5
[claims]
rumors = [10]
```

This reserves the ID for every option of the mod; it does not itself create the
rumor. For a dependent whose mission or event uses another mod's read flag, API
5 can also require the specific owner and number:

```toml
api = 5
requires = ["news-mod"]
[requires_assets]
rumors = ["news-mod:0010"]
```

The requirement must resolve through `requires`, directly or transitively. The
selected files must still contain a changed record, body, or an authorized
claimed title for that rumor. An update that removes it or an unrelated mod that
reuses its number will cause the dependent to be skipped. Use the numeric flag
`1291` in the mission or event itself; the manifest requirement identifies what
that flag depends on. Existing generic flag uses remain valid when no mod claims
the rumor. This validation does not yet protect ownership in cartridge saves.

The same API 5 table can require other fixed-ID assets, using their original
owner and their scope:

```toml
[requires_assets]
items = ["equipment-mod:0601"]
dialogue = ["story-mod:01:0095"]
sprite_frames = ["sprite-mod:0000:0044"]
battle_units = ["battle-mod:0003:03"]
```

These are respectively item number, dialogue bank and line, sprite sheet and
frame, and battle and unit. Add each owner to `requires` directly or through a
dependency. The selected asset must still exist under that owner: changing
options, choosing another winner, updating a dependency, or another mod using
the same number cannot silently satisfy it. Dialogue requirements currently
check selected entries in the five original locales. These declarations do not
replace the numeric references in asset files, and do not yet protect saves.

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

### Who may ask to join

Make the Paladin of the `human` list more likely, stronger and already trained, in `data/recruits.json`:

```json
{
  "schema": "ffta-recruits-1",
  "lists": {
    "human": { "04": { "chance": 40, "level": 5, "abilities": ["First Aid", "Nurse"] } }
  }
}
```

`level` is added to the average of the clan. The chances of a list make 100 at most, and what is missing is the chance that nobody
comes. The file needs `api = 2`. [Lists and rules](asset_pack.md#recruits).

With `api = 9`, a candidate can reference an added character by its owning
mod ID and stable key. For example, set `"character": "sky-crew:vaan"` on
an existing candidate row. If another mod owns the definition, include that
mod in `requires` or depend on a mod that requires it. The selected files must
provide the character definition, which supplies the job. With API 16 the
candidate can also set [equipment and mastered abilities](asset_pack.md#recruits).


### The start of a new game

More gil and 20 Potions, in `data/new_game.json`:

```json
{
  "schema": "ffta-new-game-1",
  "gil": 20000,
  "items": { "0362": 20 }
}
```

The file needs `api = 2` and changes only new games. The starting units are in battle `0028` of
[`data/battles.json`](asset_pack.md#change-the-units-of-a-battle). [Details](asset_pack.md#a-new-game).

### Weapons for another job

Soldiers can use guns, in `data/equipment.json`:

```json
{
  "schema": "ffta-equipment-1",
  "sets": { "01": { "types": { "gun": true } } }
}
```

The Soldier has no pictures for a gun and would vanish while firing; `recomp assets check` warns about it. Lend it those of its sword, in `data/animations/0000.json`, where `0000` is the
`sprite` of the job:

```json
{ "schema": "ffta-animations-1", "actions": { "28": { "same_as": "21" } } }
```

The file `data/equipment.json` needs `api = 2`. [The sets and the numbers of the actions](asset_pack.md#what-jobs-can-wear).

### Open a job sooner or later

A Ninja that needs four abilities of the Thief and one of the Fighter, and a Dragoon for every bangaa, in `data/job_requirements.json`:

```json
{
  "schema": "ffta-job-requirements-1",
  "jobs": {
    "0006": { "requires": { "0005": 4, "0004": 1 } },
    "0014": { "requires": {} }
  }
}
```

The file needs `api = 2` and works at once in old saves. [The rules](asset_pack.md#what-a-job-requires).

### Easier or harder rules

Twice the AP, half again the experience, and enemies three levels above the clan, in `data/rules.json`:

```json
{
  "schema": "ffta-rules-1",
  "mission_ap": 200,
  "experience": 150,
  "enemy_level": 3
}
```

A field that you leave out stays as in the original. Enemies with a level of their own keep it. The file needs `api = 2`, and works at
once in old saves. [All the fields](asset_pack.md#the-rules-of-the-game).

### The world map and its treasures

Placing a region can leave a treasure in the towns and places around it. In `data/world_map.json`, Lutia Pass becomes a forest, and a place
beside two forests holds an Icebrand:

```json
{
  "schema": "ffta-world-map-1",
  "regions": { "12": { "kind": "forest" } },
  "two_alike": { "forest": 20 }
}
```

The file needs `api = 2`. It works in saves too, for the treasures not yet taken. It also says where and how often clans appear.
[All treasures and rules](asset_pack.md#the-world-map).

A region can also go to a place by itself, so the player does not have to choose. Here Lutia Pass goes to place 15, beside Cyril:

```json
{
  "schema": "ffta-world-map-1",
  "regions": { "12": { "place": 15 } }
}
```

The [places](asset_pack.md#places-of-the-map) have numbers from 1 to 30. If another region is already there, the player chooses.

The map itself can change too. Paint over `graphics/world_map/land.png`, and move a place in the same file:

```json
{
  "schema": "ffta-world-map-1",
  "places": { "11": { "position": [18, 16] } }
}
```

Its roads follow, for the clan that walks on them. Their lines are in the picture, so draw them again there.
[Places, roads and pictures](asset_pack.md#move-places-and-roads).

To give a region after a mission, set counter 1664 to its number, in `data/missions.json`. `on_success_2` of mission 58 is free:

```json
{
  "schema": "ffta-missions-1",
  "missions": { "0058": { "on_success_2": 1664, "on_success_2_change": "set", "on_success_2_value": 19 } }
}
```

### Mission items and random rewards

Vermillion helps fire attacks, in `data/mission_items.json`:

```json
{
  "schema": "ffta-mission-items-1",
  "mission_items": { "0124": { "boosts_fire": true, "attack": 10 } }
}
```

The first two places of the early random rewards become an Icebrand, in `data/random_items.json`:

```json
{
  "schema": "ffta-random-items-1",
  "lists": { "random_1": { "01": 20, "02": 20 } }
}
```

The clans that walk on the world map leave a Mythril Sword or a Mythril Blade, in the same file:

```json
{
  "schema": "ffta-random-items-1",
  "clan_battles": [9, 27]
}
```

Both files need `api = 2`. Details: [mission items](asset_pack.md#mission-items), [random items](asset_pack.md#random-items).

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

A mod can also add a whole new language, which the player picks at the first start after the five of the game:
`text/pt/language.json` names it and says which language it starts from, `text/pt/language.png` is its flag and
name in the chooser, and the files under `text/pt/` translate what you want. [How](asset_pack.md#new-languages).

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

New dialogue lines are identified by their bank and entry number, shared by all
languages. If independent active mods add the same line, the later mod and its
dependents are skipped; `recomp assets check` reports both mod IDs and the line.
Choose a different number for a new line. To translate or edit another mod's
new line, list its original author directly in `requires`. Ordering with `after`
or choosing a winner does not establish ownership. Edits to original lines keep
the normal merge rules. `assets check` also reports collisions in a player's
other available options, even when the current selection builds successfully.
An event can use another mod's new line by number if that mod is in its
`requires` graph, directly or through another requirement. Newly introduced
references are checked against the selected files, including shared commands,
`same_as` and the common lines. If a selected choice removes the line or an
unrelated mod owns it, the event's mod is skipped. Historical original uses are
left unchanged. Dialogue ownership in saved progress and cross-mod translations
into additional custom locales have not been verified.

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
requires = [{ mod = "big-heads = 1.2", source = "https://github.com/someone/big-heads" }]
after = ["cheap-shop"]
```

`recomp mods new round-faces` makes this folder with a `mod.toml` to fill in, and turns it on.

| Field | Effect |
|---|---|
| `id` | Required. How other mods name yours, so keep it forever: up to 64 lowercase letters, digits, `-` and `_`. A common word may be taken already; `yourname-faces` is safer than `faces` |
| `api` | Required. The [mod API level](#mod-api-level) you wrote the mod for |
| `name`, `description` | Required. What players see |
| `version` | Required. One to four numbers with dots, such as `1.2`. Raise it with each release |
| `author` | Shown after the name |
| `changes` | The [areas of the game](#see-what-mods-change) it changes |
| `source` | Where you publish it. **Check for mod updates** also looks there when a player copied the folder by hand |
| `requires` | Those mods must be active, in the [versions you ask for](#need-another-mod). They load first |
| `after` | Those mods load first if they are active. Only IDs |
| `incompatible` | This mod is left out if one of them is active. It can name versions too, such as `"big-heads < 2"` |
| `game` | `"eur"`, the only choice today |
| `[[options]]` | What the [player can choose](#let-the-player-choose) |
| `[claims]`, `[requires_assets]` | Explicit rumor claims and fixed-asset requirements; [formats and examples](#rumors-of-the-pubs); API 5 |

A field that the game does not know is an error, so a spelling mistake does not pass in silence.

### Need another mod

| In `requires` | Accepts |
|---|---|
| `"big-heads"` | Any version |
| `"big-heads = 1.2"` | Only that release. `1.2` and `1.2.0` are the same |
| `"big-heads >= 1.2"` | That one or a later one |
| `"big-heads >= 1.2, < 2"` | All conditions together: `=`, `>=`, `>`, `<=`, `<` |

Add `source` to let the game download it, as in the example above. Then:

- Whoever installs your mod sees what comes with it, and gets the highest version that fits. The versions are the
  [version tags](#share-a-mod) of its repository.
- **An exact version stays.** The game does not update a mod past what another one accepts. It says which update it
  held back and for whom.
- If two mods want different versions of a third, they cannot be installed together, because only one version of a mod can be in the
  folder. So ask for an exact version only if your mod really depends on it, and for a range otherwise.
- Without `source` the player has to find the mod. The message says which version is needed.

### Let the player choose

A mod can offer choices, such as a difficulty or two sets of portraits. Describe them at the end of `mod.toml`:

```toml
[[options]]
id = "prices"
name = "Prices"
choices = [
  { id = "low", name = "Low" },
  { id = "lower", name = "Very low" },
]
```

Then put the files of each choice in a folder with its ID:

```text
my-mod/
  mod.toml
  data/items.json                        always
  options/prices/lower/data/items.json   only with "Very low"
```

- **The first choice is the one in use** until the player picks another one. A choice without a folder, like `low` here, changes nothing.
- The files of a choice go on top of the others of the mod, value by value. Pictures and sounds are replaced whole, and a
  song comes whole from one place, notes or recording.
- There can be 16 options, each with 2 to 16 choices. Names have up to 40 characters. The IDs follow the rules of the mod's `id`.
- With several options, the later ones in `mod.toml` go on top.
- `recomp assets check` tries every choice, each with the other options at their first choice. It does not try all the combinations.
- Keep the IDs in later versions, because the game remembers the choice with them. A choice that is gone counts as the first.

Players choose in **System > Mods**: they press Enter on the mod, and pick for example **Prices: Very low**. In a terminal it is
`recomp mods option <id> prices lower`. The choice belongs to the profile and applies from the next start.

### Mod API level

The level says what mods can use. This development version has level 18, shown in **System > Mods** and by `recomp mods`.
It rises when the files or `mod.toml` gain something new.

Planning a new API level must include the cross-mod identity and collision
contract before the format is accepted. The API can reuse the generic
dependency, version, ordering and option machinery, but every new asset
namespace or ID type needs explicit rules for:

- what identifies one asset and whether IDs are globally unique or mergeable;
- independent claims and collisions, including assets in mod options;
- intentional overrides or edits by a mod that requires the owner;
- qualified references and missing or removed referenced assets;
- direct and transitive dependencies, version ranges and mod updates;
- persistent/save IDs and ownership, where applicable;
- diagnostics that name the involved mods and assets;
- the mod index and catalog metadata affected by the API.

An API is not complete only because its files and schema work. Add tests for
independent claims, authorized override/reference behavior, missing or invalid
dependencies, selected options and updates for each new namespace. A new API
must not copy or reimplement the generic dependency graph if the existing
implementation can be reused. Also update `MOD_API`, the API table, schemas,
published names/files/releases in the mod index, compatibility fixtures and
the format reference together.

| Level | What it brought |
|---|---|
| 1, from release 1.3.0 | Everything in this guide except what follows |
| 2, from release 1.4.0 | [`data/progress.json`](#growth-of-the-clan) and the area `progress`; [`data/rumors.json`](#rumors-of-the-pubs) and the area `rumors`; [`data/recruits.json`](#who-may-ask-to-join) and the area `recruits`; [`data/new_game.json`](#the-start-of-a-new-game), in the area `progress`; [`data/rules.json`](#easier-or-harder-rules) and the area `rules`; [`data/equipment.json`](#weapons-for-another-job) and [`data/job_requirements.json`](#open-a-job-sooner-or-later), in the area `jobs`; [`data/world_map.json`, `graphics/world_map/`](#the-world-map-and-its-treasures) and the area `world_map`; [`data/mission_items.json` and `data/random_items.json`](#mission-items-and-random-rewards), and [`data/new_items.json`](#a-new-item), in the area `items` |
| 3, from the release after 1.4.0 | [New languages](asset_pack.md#new-languages): `text/<code>/language.json`, `language.png` and the text of a code that is not one of the five, in the area `texts`; [HD pictures](asset_pack.md#hd-pictures): the folder `hd/` and the area `hd_pictures` |
| 4 | Dependency-qualified [effect, song and sample references](#new-songs-sounds-and-effects) |
| 5 | Explicit [rumor claims and fixed-asset requirements](#rumors-of-the-pubs) |
| 6 | [Additional characters](asset_pack.md#additional-characters) and qualified encounter references |
| 7 | Legacy clan profile format |
| 8 | [50-member clan profiles](#clan-expansion) via `clan_capacity = 50` in `mod.toml` |
| 9 | [Qualified authored recruits](#who-may-ask-to-join) in `data/recruits.json` |
| 10 | [Qualified event speakers](asset_pack.md#change-an-event) in `data/events/` |
| 11 | [Additional character IDs 0129–0189](asset_pack.md#additional-characters) in `data/new_characters.json` |
| 12 | [Logical character IDs 0190–9999](asset_pack.md#additional-characters) linked to free runtime slots per profile |
| 13 | [Up to 149 additional characters per European profile](asset_pack.md#additional-characters), using extra runtime slots for logical IDs |
| 14 | [Catalogs with up to 9,999 character definitions](asset_pack.md#additional-characters), using logical IDs through 10093 |
| 15 | [Up to 160 live authored slots on EUR](asset_pack.md#additional-characters), with temporary slot reuse when the profile exceeds the fixed pool |
| 16 | [Equipment and mastered abilities for authored recruits](asset_pack.md#recruits) |
| 17 | [Named EUR portraits with independent palettes](asset_pack.md#add-a-portrait-for-an-authored-character) |
| 18 | [Named Party images for authored characters](asset_pack.md#add-a-party-image-for-an-authored-character) |
| 19 | [Independent sprite sheets for authored characters](asset_pack.md#add-an-independent-sprite-sheet) |
| 20 | [Additional EUR races and classes, and edits to stock race lessons](#additional-eur-races-and-classes) |
| 21 | [Create actions for added EUR races](#create-actions-for-added-races) |

Developers can inspect the built-in cross-mod namespace inventory with
`recomp mods api-contracts`. It lists the declaration, scope, identity,
collision and save behavior currently known for mod, item, audio, text,
sprite, battle, language, rumor and HD namespaces. This is not a substitute
for category-specific loader rules; it is the API-author checklist and a guard
that new API work cannot omit those contract fields. The inventory and the
API table must be updated together when a namespace or API level is added.

- Write `api` with the highest level of what your mod uses, so that more players can have it. `recomp assets check` warns when it is too low.
- A mod for a higher level than the game has is skipped, and the player is told to update the game.
- A mod for a lower level keeps working. If an old format ever has to be dropped, mods below that level
  are skipped with a message that asks for an update of the mod.

### Clan expansion

Clan Expansion 50 raises the EUR Party limit to 50. Set `api = 8`,
`game = "eur"` and `clan_capacity = 50` in `mod.toml`. See the
[Clan Expansion 50 manifest](../examples/mods/clan-expansion-50/mod.toml).
Identical active requests share one layout. Conflicting requests return an
error that names both mods. Dependencies, load order and selected asset
options cannot override a capacity declaration. The
declaration applies to the whole mod and remains active across its option
choices and updates while that field is present. Use `requires` with a
version constraint when a mod depends on a specific expansion mod. The load
order does not change the layout, and invalid capacities are rejected.

In the expanded European game, the Party command bar shows the current
number of clan members and the configured capacity, such as `24/50`.
A separate number, such as `#3`, shows the selected member's position in the
current sort order. Both indicators follow the bar as the roster scrolls.

The expanded game uses its own profile saves under `ExpandedClan50Saves`.
It can import a copy of a save from a legacy clan profile.
For a new profile with an existing standard save, the game copies the
standard save. When authored characters are enabled, the corresponding
expanded character profile starts with its own ownership journal.
Disabling the expansion returns to the previous save family. An expanded
cartridge file requires the expansion even if its filename has changed.

### Install mods

**Find mods in the [index](https://dragonautmk.github.io/ffta-mods/)**: choose **Copy link** on one.

Players find everything in the game menu, under **System > Mods**.

**From a link.** Copy the address of the mod in the browser, then choose **Add a mod from the copied link**.
The game downloads it and checks it, but installs nothing yet. The row becomes **Install** with the name, and the line at the bottom
tells what the mod is, which others come with it, and how many values it shares with your active mods. Press Enter to choose
**Install** or **Do not install**. **Restart with these mods** then applies it.

| Link | What is installed |
|---|---|
| A repository, `https://github.com/author/mod` | The highest version tag, such as `v1.2`. Without version tags, the main branch |
| A branch, or a folder in it | That branch |
| A release or a tag | Always that version |
| A `.zip` or `.tar.gz` file | That file |

GitHub, GitLab, Codeberg, Bitbucket and other public Git services work, without an account. A repository can hold one mod in
its main folder, or several up to two folders deep. Several are installed turned off, so that you can choose.

The link is kept. The game looks for later versions by itself and tells you in the menu. It never installs one by itself. **Look for mod updates at startup** turns the search off.

**Install updates** downloads the later versions and shows first what they bring: the notes of the author since your
version, the areas of the game that the mod did not change before, and the other mods that come with them. **F1** shows all of it. Then choose
**Install** or **Do not install**.

An update replaces the folder of the mod. The version before is kept, and **Previous version** brings it back. If you
changed files of the mod yourself, the game tells you before the update, and your copy is never deleted: later updates
move it to `.changed` in the mods folder. To keep your changes active through updates, put them in
[a mod of your own](#make-a-mod) that loads after this one.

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
| The options of the mod, such as **Prices: Very low** | Changes the choice. The line at the bottom shows the one in use |
| **Choose who wins** | Only if other active mods set some of the same values. [Decides them one by one](#see-what-mods-change) |
| **Load earlier**, **Load later** | Changes the order. Active mods come first in the list, in load order |
| **Get what it needs** | Only if a mod it needs is missing, off or in another version. Finds it, and shows what would be installed |
| **Previous version** | Brings back the version before the last update. Choose it again to undo it |
| **Remove** | Takes the mod out of the list. Its folder goes to `.removed` in the mods folder, so you can put it back by hand |

The line at the bottom tells what the selected mod is and what it changes, or why it was skipped. **F1** shows
all of it, with the values that it and another mod set differently: first its own value, then the other's.

### Profiles

A profile is a set of mods with its own order and **its own progress**. Use one for each way to play, such as a
hard mode beside a game with only new portraits. In **Mod profile** choose **New profile with these mods**, then
change the mods and choose **Restart with these mods**. Its progress starts as a copy of your normal save.

New profiles get a number. To choose the name, use `recomp mods profile new "Hard mode"`, or change `name` in `mods.toml`.
**Remove this profile** forgets the set of mods but keeps the save.

The same from a terminal:

```sh
recomp mods                 # every mod: API level, areas, shared values, link
recomp mods new <id>        # start a mod of your own
recomp mods show <link>     # what it is and what comes with it, without installing
recomp mods show <id>       # what its update would bring, without installing
recomp mods add <link>      # installs it without asking again
recomp mods option <id>     # what it lets you choose; add an option and a choice to change it
recomp mods prefer          # the values with a chosen winner
recomp mods needs <id>      # install what it needs
recomp mods conflicts [id]  # every value that active mods set differently, or one mod and all others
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

`abilities`, `battles`, `characters`, `clans`, `events`, `font`, `hd_pictures`, `interface`, `items`, `jobs`, `laws`, `maps`, `missions`, `progress`,
`music`, `portraits`, `recruits`, `rules`, `rumors`, `sounds`, `sprites`, `status`, `texts`, `unit_colors`, `world_map`

Two mods in one area usually work together. The list also says when two mods set **the same value differently**, and how
many times, even before you turn them on. **F1** and `recomp mods conflicts` name the values. Then choose the order, because the later mod wins.

To decide a single value against the order, press Enter on an active mod and pick **Choose who wins**. The page lists the values that
it and other active mods set differently. Press Enter on one and pick a mod, or **Load order** to undo it. In a terminal, copy the value from `recomp mods conflicts`:

```sh
recomp mods prefer my-mod "data/items.json items 0265 buy_price"
recomp mods prefer - "data/items.json items 0265 buy_price"   # back to the load order
```

The choice is kept in the profile. It has no effect while the chosen mod is off or does not set that value. A picture is chosen whole: the squares, frames
or letters that only the other mod changes are lost too.

These lists do not look at the original data, so a mod that contains whole exported files can count too many. `recomp assets check`
compares with the original and is exact.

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
2. Add a tag with the same version, such as `v1.1`, and push it. Tags like `v2.0-beta` are not offered. The game refuses a
   release whose tag and `version` differ, because other mods rely on them.
3. Keep the old tags: another mod may need exactly that release.
4. Tell what is new in a `CHANGELOG.md` in the main folder of the mod. Players see the part about the versions they do not have yet.
   Put the version in the heading:

   ```markdown
   ## 1.1
   - Hats are cheaper
   ```

**Put it in the [index of mods](https://dragonautmk.github.io/ffta-mods/#add)** so that players find it: paste its link there, or send a `.zip` if you have no repository.
It is checked and listed by itself, and new versions too.

Without version tags players follow the main branch, and every commit is an update. Keep the `id`: an update with another
one is refused.

## Saves

- **In-game saves** with standard mods go to their own file, such as `ffta-mods.sav` beside `ffta.sav`. It starts as a
  copy of the normal save. The game with mods never writes the normal one.
- Each [profile](#profiles) has its own file, such as `ffta-mods-hard-mode.sav`.
- A pack that adds character identities uses a separate
  [character save profile](save_backups.md#character-mod-ownership).
- Inside one profile, what the game already wrote stays when you turn a mod off: money earned, units recruited,
  missions completed. A save can also hold things that only existed in that mod. So the game remembers the
  mods of each save, in a file such as `ffta-mods.mods.toml`:
  - **Restart with these mods** warns you when the progress was made with a mod that is now off. Choose it again to
    go on.
  - The save is copied to `SaveBackups/before-mod-changes` before it is used without one of its mods, or
    with another version of one. The last ten copies are kept. To go back, close the game and put a copy in place
    of the save. Move the matching ownership file with the copy when one is present.
- **If the game stops in its first minute with mods**, the next start leaves them out once and uses the normal
  save. The menu says so, and **Restart with these mods** tries them again.
- **Snapshots** made with a mod load only with exactly the same mod content. Use the in-game save
  while you are still editing.
- A snapshot made without the mod still holds the old colors in memory. Load an in-game save to
  see a palette edit everywhere.

## How much has been tested

| Level | What |
|---|---|
| Seen working in game | Longer text in a menu, a dialogue and a help box. Item price and defense, shop stage. Job move, jump and evade. MP cost. Mission fee, rank, icon, gil and AP reward paid, choice of recruits. Common unit palettes and the job's choice of palette. New portraits in the party list, unit screen, battle and dialogue. Three mods combined, one skipped. Sprite and portrait of a job and of a character. Job, level, name, title, equipment, place and direction of enemies. New enemies, another map, starting places, a judge. Raised and blocked cells. A new object on a map that hides a unit, and a recolored map, new moving parts and other water. A job's action replaced by another race's, cast in battle. New colors for a unit on the map and for a weapon during an attack. New frames for a unit, its animation, and slower attacks. New item icons, also with another palette. A new letter, a redrawn one and a wider one. Units in the party list and job choice, job labels on item pages, tabs of the item list. A changed event with new lines, an action and a condition. A recording as battle music, and rewritten samples, checked by measuring the sound. The requests, gifts and replies of a clan. An ability with new effects, one after the other. A law that forbids something else, one that forbids nothing, and other laws on a day. What a clan gains at a level, its gift and its title; fees, prices and more items of a town. The kind of a region, the place where one goes by itself, a treasure, a region given by a mission, and what a clan of the map leaves |
| Read in the original code, not tried with an edit | Bonuses of mission items, random reward lists, where clans appear, foods of monsters, chances of a unit sent alone, worn effects, AP costs, abilities taught by items, hidden weapons, mission conditions and results, repeat and retry days, reward item lists, boss and status palettes, enemy portrait colors, the other character fields |
| Name from the USA reference, checked for consistency on EUR data | Most other fields |

Edits were tried on Linux with the test commands. In the normal window, also on Linux, we tried the mod
list, the restart and the separate save. Windows has not been tested yet.

Data whose purpose is still unknown is not editable. It is
[listed with what we know](asset_pack.md#not-exported), and you are welcome to help identify it.

## Additional EUR races and classes

Declare `api = 20` or later in `mod.toml` and use the schema `ffta-new-races-1`.
Run `recomp assets schemas <EUR dataset> <mod folder>` to generate the editor
schema for `data/new_races.json`. It covers complete definitions and lists the
valid race slots, job slots and stock job templates. The author check resolves
references, selected options and ability rows against the actual profile.

To play from folders, enable the race mod and its dependencies in
**System > Mods**, or run `recomp play <EUR ROM> --assets <mod folder>`
and repeat `--assets` for each dependency.
Desktop play compiles the selected definitions, including the selected mod
options. It prepares the EUR dataset when custom class or ability names
or named battle art require it. A race mod can share a profile with stock item edits
(`data/items.json`), stock job and prerequisite edits (`data/jobs.json` and
`data/job_requirements.json`), ordinary lessons (`data/ability_lists.json`)
and built-in menu label edits
(`text/<locale>/strings/menu_labels.json`). Added classes
derive from their original templates. Edits to those templates' stock jobs
apply to the stock jobs. Both stock race edits and added races can be used
with Clan Expansion 50. Select the race mod and Clan Expansion 50 in the
same desktop profile, or supply both folders to the check and build commands.

An ordinary lesson edit and a race edit can change different fields of the
same stock row. An identical change is shared. If they disagree about the
ability or AP cost, the compiler reports the race and row. It also reports
a conflict if a race assignment would change a lesson taught by an item set
edited in the same profile.

Check the selected mods and their options with
`recomp assets check --rom <EUR ROM> <dataset> <mod folder>...`.
Build the same profile that desktop play uses with
`recomp assets build --rom <EUR ROM> <dataset> <mod folder>... race.pack`.
Start the matching local ROM with `recomp play <EUR ROM> --assets race.pack`.
The original probe commands and schema are still accepted for existing drafts.
Packs that add races route campaign saves under
`RaceProbeSaves/<ownership fingerprint>/`. With Clan Expansion 50, they
use `ExpandedClan50Saves/RaceProbeSaves/<ownership fingerprint>/`.
Renaming the pack or adjusting class data keeps the save path when the
race and job owners and their slots stay the same.
For a stock-size clan, the current desktop pack can reopen a campaign from
the earlier race probe when the fingerprint matches. The game migrates
each slot when it saves that slot. Use the current desktop pack to open
a migrated campaign.

An optional starter adds a generic member when a new campaign is created.
An optional recruit can join after a mission.

Put race definitions in `data/new_races.json`:

```json
{
  "schema": "ffta-new-races-1",
  "races": {
    "0024": { "key": "tern", "data": { "template": 1 } }
  },
  "jobs": {
    "0116": { "key": "scout", "data": { "race": "race-library:tern", "template": 2 } }
  },
  "starter": { "job": "race-library:scout", "level": 4 },
  "recruit": { "list": "human", "candidate": 1, "job": "race-library:scout" }
}
```

In this example the declaring mod ID is `race-library`. The prototype
accepts race 24 and optionally race 25, each with at least one class.
The two races share a contiguous set of job IDs from 116 through 127.
`template` selects a stock ability bank for the race or a playable
stock class from that race for each job. A job may set
`first_ability` and `last_ability` within the copied bank.

The selected mods can declare one `starter`. Its job must be visible to
the declaring mod and have no mastery prerequisites. Choose a level from
1 to 99. The game adds the starter after the six original clan members,
using the loadout options below.

The selected mods can declare one `recruit`. Select a named list from the
EUR recruit data, an existing generic candidate by its number starting at 1,
and a job defined by the declaring mod or one of its required mods. A mission
that draws that candidate offers the added class with the original chance
and level offset. A saved campaign in the same race pack family can receive
the offer after loading.

Both `starter` and `recruit` accept optional `equipment` and `abilities`
fields. For example, `"equipment": [1, 0, 0, 0, 0]` passes stock item 1
with four empty positions to the original constructor. Use equippable EUR
item IDs, with a zero for each empty position. The original constructor
initializes the unit with that descriptor. With `"abilities": [1, 3]`, the unit
starts with lesson rows 1 and 3 mastered in its race's final ability bank.
Use distinct row numbers. Omit the fields for an empty starting loadout.



In battle results, an added race uses its template race’s stock dialogue.
The clan member keeps its authored race and job after the rewards.

The optional `requires` field inside a job's `data` maps up to two qualified
job keys to the number of action abilities the unit must master in each.
For example, `"requires": { "race-library:scout": 1 }` requires one mastered
action from Scout. The referenced jobs must be visible through the selected
mod's dependencies or defined by that mod, and belong to the same race.
Cycles, zero counts and counts above the referenced job's action range
are rejected.

A job can reference a race from the mod itself or a required mod.
To override an existing row, preserve its slot and `key`, set `owner`
to the defining mod ID and list that mod directly in `requires`.
A job override preserves its race and a race override preserves its
template ability bank. Independently claimed slots and
references removed by a selected option are errors. A second mod can own race 25
and its classes independently. A pack with both races gets its own save
family. A rebuilt race-24-only pack continues using the original save
family when its owners and slots match.

### Name an added class

Set `"name": "Dune Scout"` in the added job's `data`. Pass
`--dataset <EUR dataset>` immediately after the ROM path. The name is plain
text using the original game font and appears in all five built-in languages.
It can change without changing the job key or campaign save family. Omit the
field to use the template class name.

When AP unlocks a class with mastery prerequisites for the first time, desktop
play displays a short **Class unlocked** notice with its name. Several
unlocks from the same reward are displayed in sequence.

### Add class sprites and portraits

An added job's `data` can set `sprite`, `alternate_sprite` and `portrait`
to qualified keys such as `art:scout`. A named sprite uses matching JSON
and indexed PNG files under `graphics/new_sprites/art/`. A named portrait
uses a PNG under `graphics/new_portraits/art/`. Use the existing [sprite sheet](asset_pack.md#add-an-independent-sprite-sheet)
and [portrait](asset_pack.md#add-a-portrait-for-an-authored-character) formats.
Declare `art` as a required mod if it owns the files. Omitted fields use the
class template.

Use the dataset that matches the EUR ROM when a class refers to a named sprite
or portrait. The compiler checks the sprite actions required by the template
class. For the legacy probe commands, pass the dataset with `--dataset`
immediately after the ROM path. To customize the EUR Shell and Protect
casting pose, provide action `"15"` in the named battle sheet.

Set `party_image` to a qualified key for a 32×40 indexed PNG in
`graphics/party_images/<mod-id>/`. The image uses the unit's normal
clan palette, with index 0 transparent. The Party uses the active job
to select this image, including after a class change. Omit the field for
the normal standing preview. A pack with Party images as its only custom art can be built without
`--dataset`.

### Edit race abilities and mastery costs

Use `race_edits` in the same file. For example, this changes the first
ability row of stock race 1 to 120 AP:

```json
{
  "schema": "ffta-new-races-1",
  "race_edits": {
    "0001": { "key": "human-ap", "data": { "ability_ap": { "0001": 120 } } }
  }
}
```

Race IDs `0001` through `0005` select the original playable races. Use
four-digit row IDs from the race's ability list, and AP costs from 0 to
1270 in steps of 10. The edit keeps the ability, its row ID and any
recorded mastery. A mod can override the whole edit by preserving its
key, naming its owner and directly requiring that mod.

Use `ability_assignments` to replace the ability in an existing row.
For example, `"ability_assignments": {"0020": {"race": 2, "row": 20}}`
copies stock race 2's lesson row 20 into the selected race's row 20.
The source and destination must contain abilities of the same kind.
The destination keeps its AP cost unless `ability_ap` also changes it.
Saved progress follows the row, so a unit that mastered it retains
mastery when the assignment changes.

An added race can set either field inside its own `data`. These edits
apply to its copied bank. Both source rows and templates are read from
the original EUR ROM. A pack that only edits stock lessons uses the ordinary
desktop asset-pack save routing.


### Create actions for added races

With `api = 21`, declare `abilities` in `data/new_races.json` and use
`ability_links` in an added race's `data` to place them in action lessons.
For example, the following sections define Field Cure and put it in row
`0065` of a race based on stock race 4. The example uses mod ID `terns`.

```json
{
  "schema": "ffta-new-races-1",
  "abilities": {
    "0512": {
      "key": "field-cure",
      "data": { "template": 1, "name": "Field Cure", "mp_cost": 3 }
    }
  },
  "races": {
    "0024": {
      "key": "tern",
      "data": {
        "template": 4,
        "ability_links": { "0065": "terns:field-cure" },
        "ability_ap": { "0065": 40 }
      }
    }
  },
  "jobs": {
    "0116": {
      "key": "healer",
      "data": {
        "race": "terns:tern",
        "template": 34,
        "first_ability": 65,
        "last_ability": 65
      }
    }
  }
}
```

Choose consecutive decimal IDs starting at `0512`, up to `0527`, across
the selected mods. The supported templates are Cure (`1`), Shell (`8`),
Protect (`9`), and Firaga (`25`). Each template keeps the original
targeting, effect and description. Supply a plain-text English name and
an MP cost from 0 to 99. Set optional `power` to an integer from 0 to
255 to change the value used by effects such as Firaga damage. Omit
it to keep the template's power. A link can reference a definition in
the same mod or a required mod. To override an existing definition, require its owner directly and
preserve the ID and key.
Each destination must already be an action lesson. Use either
`ability_assignments` or `ability_links` per row. Use `ability_ap` to change
its mastery cost.

Ability owners, IDs and linked lesson rows are part of the campaign binding.
Changes to the displayed name, MP cost or power keep the same binding.

### Define a reaction for an added race

Use the same `abilities` and `ability_links` fields with Mod API 21.
For a reaction, use `"kind": "reaction"`, an authored slot from `0528`
through `0543`, and a stock reaction ID from 1 to 15 as the template.
The reaction slots can be assigned independently. Give the variant its
own name, and use `ability_ap` on the lesson to set its mastery cost.
The reaction keeps the template's rules, trigger and description.

For example, add this entry under `abilities` in your `terns` mod
to give Damage > MP a custom name:

```json
"0528": {
  "key": "mana-ward",
  "data": { "kind": "reaction", "template": 13, "name": "Mana Ward" }
}
```

For a Human-based added race, put `"ability_links": {"0114": "terns:mana-ward"}`
inside that race's `data`. The destination must already be a reaction lesson.
The slot and link are part of the campaign binding. See the [stock reaction
IDs](rom_data_gameplay.md#reaction-status-masks-eur) for other templates.

### Define a support ability for an added race

Use `"kind": "support"` in an ability definition, with an authored slot from
`0544` through `0559` and an original support ID from 1 through 13 or 15.
Use `ability_links` to place the definition in an existing support lesson.
Use `ability_ap` to set the lesson's mastery cost. Each variant keeps the
effect and description of its stock support.

For example, define Half MP as Efficient Casting under `abilities`:

```json
"0544": {
  "key": "efficient-casting",
  "data": { "kind": "support", "template": 10, "name": "Efficient Casting" }
}
```

For a Viera-based added race in the `terns` mod, link lesson `0052` to
`terns:efficient-casting`.

## What comes next

More graphics, and the notes of the sound effects. See the [plan](development/ASSET_PIPELINE_TODO.md).
