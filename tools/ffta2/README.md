# FFTA2 tools

Tools that take content from **your own copy** of Final Fantasy Tactics A2 (Nintendo DS) and bring it to
DE-ReBuild. The repository holds only the tools: what they read from a ROM stays on your computer
(`raw/` and `converted/` are ignored by Git), and mods made with them can ask players to read their own ROM
instead of shipping FFTA2's pictures.

| Tool | Does | Status |
|---|---|---|
| `read.py` | Reads the ROM into `raw/`: original sizes and colours, laid out like `recomp assets export` | Unit sprites, animations, portraits, battle maps with terrain, texts, items and item icons, abilities, jobs and races, characters, missions and battles, events, laws, bazaar, auctions, rumors and notices, clan, world map and area maps, statuses |
| `viewer/index.html` | Shows `raw/`, `converted/` and FFTA exports side by side: sheets, palettes, animations, portraits | Sprites, portraits, maps, texts, items, abilities, jobs, characters, missions, battles, events and the others above, linked to each other |
| `convert.py` | Turns `raw/` into FFTA's formats within its limits, by a recipe | Unit sprites and animations; portraits and maps planned |

Only the Python standard library is needed.

## Read the ROM

In DE-ReBuild, open **System → Extract Advance 2 data**. Choose your
`.nds` file and a destination folder. The game runs the same reader in
the background and writes the dataset to a new `ffta2-data-*` subfolder.
The desktop action requires Python 3 on PATH. On Windows, it also supports
the `py -3` launcher.

Dump the cartridge you own to a `.nds` file, then:

```bash
python3 tools/ffta2/read.py path/to/ffta2.nds
```

Tested with the European ROM (`FFTA2-EU`, `A6FP`). The pictures are expected to be the same in other regions.

### What is in `raw/`

| File | Schema | Content |
|---|---|---|
| `rom.json` | `ffta2-raw-1` | Title, game code and SHA-1 of the ROM that was read; what was read |
| `graphics/sprites/NNNN.png` | | Every frame of unit sprite `NNNN`, 16 in a row, in cells of the same size |
| `data/sprites.json` | `ffta2-sprites-1` | For each sheet: `frames`, `frame_size`, `origin` (the point on the unit's place), `palettes` |
| `data/animations/NNNN.json` | `ffta2-animations-1` | For each action: the steps of each view |
| `graphics/portraits/NNNN.png` | | Each face, put together, with its 256 colours |
| `graphics/maps/NNNN.png` | | Each battle map put together, in its first palette; `NNNN_texture.png` is the texture it is cut from |
| `data/maps.json` | `ffta2-maps-1` | For each map: its number in the game, picture `size` and `position`, `panels`, `heights`, and the other bytes of each panel |
| `data/maps/NNNN.json` | `ffta2-map-1` | Pieces, palettes and the remaining sections of one map |
| `data/portraits.json` | `ffta2-portraits-1` | For each face: `size`, `colors_used`, and the `pieces` of the packed texture it is put together from |
| `text/<lang>/strings/NN.json` | `ffta2-text-1` | The 47 tables of names, descriptions and menu texts, such as `00` characters, `01` jobs, `03` abilities, `11` items |
| `text/<lang>/quests.json`, `rumors.json`, `notices.json` | `ffta2-text-1` | The text of each quest, rumor and notice, by its number |
| `text/<lang>/events/NNNN.json` | `ffta2-text-1` | The dialogue of each event, in the order the event numbers its lines |
| `data/texts.json` | `ffta2-texts-1` | The languages, and the title, size and first words of each table |
| `data/items.json` | `ffta2-items-1` | Each item by number: equipment, consumables, loot; also `tables` (four items each, which battle units drop) and `job_groups` |
| `graphics/item_icons/NNNN.png` | | The 16x16 menu icon of item NNNN, in its palette |
| `data/item_icons.json` | `ffta2-item-icons-1` | The palette of each icon and the three palettes |
| `data/abilities.json` | `ffta2-abilities-1` | Each ability by number: actives with effects, flags, races and animation; reactions and passives. `unit_actions`: which abilities and sets play each sprite action. `terms`: a copy of `ffta2/ability_terms.json` |
| `data/ability_lists.json` | `ffta2-ability-lists-1` | The 96 ability sets of the jobs: races, and each ability with its cast animation and AP |
| `data/jobs.json` | `ffta2-jobs-1` | Each job by number: race, stats and growth, movement, elements, what it can equip, its ability set, portraits and sprites; `races` with their jobs |
| `data/job_requirements.json` | `ffta2-job-requirements-1` | What unlocks a job: counts of abilities of sets, a story flag, characters |
| `data/characters.json` | `ffta2-characters-1` | Each named unit by number: name, default job, gender, voice, its own job name and description, portraits, sprites and palettes |
| `data/missions.json` | `ffta2-missions-1` | Each mission by number: kind, rank, regions, what it needs, fee, dispatch stats, location, map, battle, events, what it sets when done, rewards, place and lines in the Quest Report |
| `data/battles.json` | `ffta2-battles-1` | Each battle (formation) by number: law, how many of the clan fight and where they start, and each unit: character, job, levels, name, place, abilities, items, loot. `missions`: the missions that use it |
| `data/events.json` | `ffta2-events-1` | Each event script by number: commands, save flags written and tested, story points set, missions and battles named, and the missions it belongs to |
| `data/events/NNNN.json` | `ffta2-event-1` | The commands of event NNNN (offset, name, operand bytes) and the other bytes of the file |
| `data/event_opcodes.json` | `ffta2-event-opcodes-1` | A copy of `ffta2/event_opcodes.json`: length, name and operands of the 185 event commands |
| `data/quest_links.json` | `ffta2-quest-links-1` | For each mission, what it needs and which missions provide it |
| `data/laws.json` | `ffta2-laws-1` | Each law (named by `strings/14`) with its `seen_flag` and the battles that have it; `bonus_items`: the items for keeping the laws |
| `data/bazaar.json` | `ffta2-bazaar-1` | `recipes` by item: the loot needed (and the group and grade); `groups`: the rows of the bazaar, with the story point and flag they need and their recipes |
| `data/auction.json` | `ffta2-auction-1` | Per area: chips, first champion, round and ticks, the lot's items; `houses` with their lots and prizes; `bidders` (clans); `milestones`, `chip_shop`, `holding_bonus` |
| `data/notices.json` | `ffta2-notices-1` | When each rumor and notice is offered (story point, flag, counter, date, pubs), what reading it sets; the missions that put a notice on the board |
| `data/clan.json` | `ffta2-clan-1` | Clan privileges with their flags; clan titles with their discounts and talent changes; the answers of a new game |
| `data/worldmap.json` | `ffta2-worldmap-1` | Areas (their locations, weather, landmass, point on the world map, routes between their locations) and locations (exit, marker and when it changes, hidden, menu, missions there and their battle maps, place on the area's map, the locations a route joins it to); the routes between the areas and the ship's line |
| `graphics/worldmap/` | PNG | `world.png` the world map; `area_NN.png` each area's map; `location_NNNN.png` a location's picture (32×48); `hidden_NNNN.png` the piece put into an area's map when a hidden location is shown |
| `data/statuses.json` | `ffta2-statuses-1` | Each status (icon, colour, sprite, pose, counter); per ability effect the statuses it works on and removes; per reaction those it fires with and ends |
| `data/fields.json` | `ffta2-fields-1` | A copy of `ffta2/fields.json`: what is known and guessed about each field whose meaning is not sure |

The schemas follow `ffta-sprites-1` and `ffta-animations-1` of DE-ReBuild where FFTA2 works the same, and
keep everything else so that nothing is lost:

- **Sprites.** The pixels keep their original numbers. With 32 colours these are 224 to 255 (0 is
  transparent), and `first_index` says so; `palettes[0]` is the one in the PNG, the others are FFTA2's
  versions for status effects. `pieces` are the rectangles the DS draws, `boxes` the part of each cell a
  frame uses.
- **Animations.** An action has `front` and `back`, mirrored for the other two directions as in FFTA, and
  `front_2`, `back_2` and so on for further layers. A step has `frame`, `time` in sixtieths of a second,
  `flip` (`x`, `y`), `op`, `flags`, `at` (an offset in pixels), `palette`, `depth` and `event`; a missing one is 0.
  After the decompilation: `op` 1 shows `frame` (the other ops keep the frame shown), 5 only changes the
  palette, 6 hides the layer for the step, 8 sends `event` to the battle (0 and 2 the weapon's effect, sound
  and the arrow's release, 11 and 16 sounds: FFTA's hit signals); `flags` bit 0 draws the layer, bits 1 and 2
  flip it; `x0e` is never read. `values` per view give `alpha` (drawn as (31 - alpha) / 31) and `texture`
  (0 A3I5, 1 A5I3, 2 256 colours); `header` is not read by the game. Action numbers are FFTA2's, not FFTA's.
- **Portraits.** FFTA2 keeps a face as a packed texture plus rectangles that put it together; the PNG is
  the face put together, and `pieces` keep the `source` and `target` rectangles (`x`, `y` up from the
  bottom, width, height). Most faces use more than 200 of their 256 colours, where FFTA allows 47. The file's
  head (palette size, texture format 2: 256 colours) is kept as `header` only where it differs, `rest` is the
  padding after the palette.
- **Maps.** The picture is put together from `pieces` (`target` and `source` rectangles); pieces marked `fx`
  are left out. A piece stands on a `panel` (`x`, `y`) at a `height`, mostly the panel's own (walls and
  cliffs belong to a lower one); pieces without a panel are drawn over everything. The file is one list
  for the whole map from front to back, by depth (`x + y`) and then by group (checked on all 89 maps), so
  the picture is drawn in reverse. A `group` (byte 6) gathers pieces that the game can switch or animate:
  on Adventurer's Rest the stone wells and boulders are such groups, the ground is one large group; event and
  battle-script commands hide and show groups (decomp: visibility groups 0 to 63). `texture` (byte 50) is the
  texture descriptor a piece uses, the same for all pieces of a group. Two groups that cover exactly the
  same rectangles are `alternatives` (on 8 maps): the game shows one of them, here the wells, so the
  picture leaves the other out. The higher group is taken as shown, which is only checked on Adventurer's
  Rest; `ANIM` holds no start state for them, so it is likely set by the battle's script. `animations`
  (the `ANIM` section, on 45 maps) list per group its `kind` (bit 0 runs from the start, bit 1 loops: 3 loops
  by itself, such as water or cheering spectators; 1 runs once and holds its last frame, and events start it
  again, such as a door opening), the number of `frames`, `ticks` per frame (taken as 1/60 s), the `delay`
  before the first frame (it differs between neighbouring spectators) and per piece its texture spot in each
  frame: an animation only moves the texture spots. The picture shows frame 1.
  `alpha` below 31 is a half-transparent piece. `heights` are written like in `ffta-maps-1`, `-` where there is no
  panel: they are byte 0 of the 12-byte panels. The other bytes are kept as `panel_bytes`; after the
  decompilation, byte 1 is never read: it is the height, one less on exactly the 603 water panels (flag bit 1),
  where wading units stand lower; byte 2 bits 2 to 5 move units next to the panel in depth; bytes 4 to 7 are
  one 32-bit set of panel flags: bits 0, 2 and 3 off the field (2 and 3 cannot be chosen), bit 6 (with 7 and
  8) a slope, bit 13 shading for a unit on it, bit 31 (byte 7 = 128) no panel, and the terrain below; bytes 8
  and 9 sort the cursor and highlight in depth; bytes 3, 10 and 11 are 0 on every panel.
  `terrain` gives each panel's terrain bits as letters, written like `heights` (`ffta2/maps.py` TERRAIN):
  `w` water (bit 1: units whose `water` is cannot_enter stop, stands_in units wade 16 lower; Tsunami needs
  it), `W` deep water (bit 4, always with `w`: only stands_on and floats_over units), `l` lava (bit 9, the
  volcano maps: only floats_over units), and the ground the four Embrace abilities need: `n` natural (bit
  16), `a` artificial (17), `g` grass (18), `d` earth (19). Panels are `ng` (grass), `nd` (soil, rock), `ad`
  (paved) or have none (11 maps, e.g. 101 and the 6001 to 6003). The movement test switches on the unit's
  `water` (battle-slot property 0x45: the job's, or an item's in its place).
  In the viewer, **Panels showing terrain** colours the panels by terrain on the map. As in
  FFTA, a panel is a 32x16 rhombus and a height step is 8 pixels; the top corner of panel `x`, `y` at
  height `h` is at `(512 + 16(x - y), 256 - 8h + 8(x + y))` in map coordinates, where `position` is the
  picture's top left: the pieces of each panel start there. Map numbers are the game's (`3006` is Adventurer's Rest).

- **Texts.** The European ROM has English, German, Spanish and French (`en`, `de`, `es`, `fr`). One byte is one
  character; the markup is FFTA's where FFTA2 does the same: a newline is `\n`, `{more}{clear}` separates the
  pages of a message and `{wait}{clear}` ends it. `{choice:N}` starts answers, each ended by `{option}` (N / 16 + 2 answers; N % 16 the default one);
  `{insert:N}` puts in a name or number, `{icon:N}` a button or element icon, `{hold}` leaves the box until
  the game closes it, `{skip:N}` moves N pixels right. What each `insert` and `icon` number shows was read
  from the texts that use them. After the decompilation, `{sound:N}` (0 to 3, at the start of a page in
  dialogue) plays one of four sounds and silences the typing sound for the page, and `{pause:N}` waits N
  frames (three times, in a diary).
  **[`ffta2/opcodes.json`](ffta2/opcodes.json)** lists every code in braces with its byte, how its value is
  written, how often it is used and a comment, and what each `insert` and `icon` value shows (a `?` marks a
  guess). The reader, the writer and the viewer all take the codes from it, and `data/texts.json` carries a copy
  (`markup`); to name a code, edit that one file. All 132,792 texts of the four languages give the
  same bytes back. `lines`, the height the game gives a box, is only kept where it differs from what the text
  needs (6 texts); `box_lines` false marks tables without it. The titles of the `strings` tables are those of
  Rurusachi's FFTA2 Editor; empty where nobody knows yet.

- **Items.** 635 items: 0 to 411 are equipment, 412 to 430 consumables, 431 to 634 loot; item N is named by
  `strings/11` and described by `strings/39`. Field names are those of FFTA's `items.json` where they mean the
  same (`type`, `place`, `buy_price`, `attack`, `evade`, `element`, `range`, `flags`, `attack_sprite`). Others:
  - `teaches`: up to three abilities, each learned by the jobs of a `job_group` (Jackknife teaches Steal Gil
    to Thieves, Gil Toss to Jugglers). Group 0 is only on the 13 Judge-Sal accessories (Hellfire, Ultima, ...).
  - `bonus`: an effect while equipped, such as Blood Sword's "On Hit: Steal HP" (`bonus_name`, from
    `strings/18`).
  - `order`: the place in the menus. Consumables have `progress`, the point of the story from which shops sell
    them; loot has a `category` and a `rank` (2 is no star, 5 three stars).
  - `attack_effect`, `hit_effect`, `hit_sound`: numbers for the battle, not read yet.

  Reading writes the items back and compares: `rom.json` says `lossless`. The stats match FFTA's for the
  items of both games (Kris: Res 5; Khukuri: Spd 2; Cinquedea: Res 5).
- **Item icons.** Unlike FFTA, every item has its own icon: icon N is item N, 16x16, one of three palettes of
  15 colours, as FFTA's. Icon 635 is a save icon; the slots after it are filled with one colour and are kept
  only as a note (`unused`).

- **Abilities.** 891 abilities: 0 to 821 are active, 822 to 850 reactions, 851 to 890 passive; ability N is
  named by `strings/03` and described by `strings/31`, `help` is an entry of `strings/47`. Item effects are
  abilities: Potion is ability 1. Each active ability has up to four `effects` (`targets`, `effect`,
  `accuracy`, `modifier`), `flags`, the `races` that can learn it, and its `animation`. The names of these
  numbers are in [`ffta2/ability_terms.json`](ffta2/ability_terms.json), from Rurusachi's FFTA2 Editor; a
  number without a name is written as a number.
- **Which sprite action is what.** Two numbers name the actions of the unit sprites:
  - `animation.unit` of an ability is what the user does: 62 for every dance, 14 for every steal, 58 for
    tosses, 64 for spinning attacks; `-1` is the attack of the weapon held, `-2` the cast animation of the set.
  - `cast_animation` of each ability in a set (`ability_lists.json`): 7 for White, Black, Time and Green Magick,
    48 Ninjutsu, 49 Sleight of Hand, 53 Turning, 54 Arcane, 55 Elemental, 56 Summoning Magick.

  `unit_actions` in `abilities.json` lists for each action the abilities and sets that play it; the viewer
  shows them as groups "unit action NN". Sprites such as Vaan's (`0065`) have exactly these actions, so a
  recipe can now choose FFTA2 actions by what the game plays them for.

  Reading writes abilities and sets back and compares (`lossless` in `rom.json`). Three entries of the set
  table belong to no set; they are kept in `unlisted`.

- **Jobs and races.** 163 jobs, named by `strings/01` and described by `strings/38`; the field names are FFTA's
  where they mean the same (`move`, `jump`, `evade`, `base_hp`, `growth_hp`, `affinity_fire`,
  `unarmed_attack`, `sprite`, `alternate_sprite`, `portrait`). `equip` lists the item types a job can wear,
  `ability_set` is a set of `ability_lists.json`, `sprite` a unit sprite and `portrait` a face of `raw/`. A
  race is a field of a job, as in FFTA; `races` in `jobs.json` gathers the jobs of each, and the seven of the
  clan are named by `strings/09` (92 Hume to 98 Gria). Monster races keep the editor's names. The editor reads
  speed as base 7, growth 50 for the Soldier, where the other stats have base about ten times growth: which of
  the two is which is not sure. `job_requirements.json`: Ninja needs 4 abilities of Thievery, Gladiator 2 of
  Arts of War; some need a story `flag` or `characters`. Reading writes both files back and compares.

- **Characters.** 114 characters: how a named unit looks and what it is called. 1 to 9 are Luso, Cid,
  Adelle, Hurdy, Vaan, Penelo, Al-Cid, Montblanc and Illua; `name_entry` is an entry of `strings/00`, `job` a
  job of `jobs.json`. Some show their own `job_name` and `job_description` (Ewen: Nightfall, entry 163 of
  `strings/01` and `strings/38`). From entry 48 on most have name entry 2 (Cid) while their faces show others:
  there the reader leaves `name` empty, and the viewer groups them as "looks without a name". Their portraits
  are most of 0190 to 0283, the ones no job uses. The `characters` of `job_requirements.json` are these
  numbers: Sky Pirate needs Vaan, Dancer Penelo, Bard Hurdy. Levels, abilities and equipment are not in this
  table; they come with the battles that place the units. Reading writes the file back and compares.
- **Missions and battles.** 512 missions, named by `strings/06` and described by `strings/35`; `location` is
  an entry of `strings/05`, `map` the `number` of a map in `maps.json` (map 0046 is 3017), `battle` an entry of
  `battles.json`. 400 battles from `system/rom/entrydata.pak`, two files each (a header, then 60 bytes per
  unit), 2637 units. **Battle 0 is not a fight but the clan's members:** Luso and the starting party with
  their equipment, then who joins and with what (Adelle, Cid, Hurdy, Vaan, Penelo, Al-Cid, Montblanc,
  Frimelda: level range, learned abilities, reaction, passive, items; Vaan level 28 to 50 with Shadow Stalk,
  Razor's Edge, Salvage, Steal, Sticky Fingers, Vigilance), then a recruit per job. Field names are FFTA's
  where they mean the same (`information_fee`, `reward_gil`, `character`, `job`, `name_entry`, `x`, `y`).
  `report` is the mission's place in the Quest Report, 1 to 400 on its grid of 20 by 20, and `report_lines` the
  neighbours the game draws a line to (sysdata file 15; all agree with [thonky.com's
  guide](https://www.thonky.com/ffta2/quest-report)); `report_order` is the order of the report. A mission is
  offered when the story point reaches `story_progress`, save flag `flag` is set and counter `requirement_index`
  reaches `requirement_value` (and `month`, `day`, `required_ability`). Finishing mission N sets flag 736 + N and
  applies `on_success_1` and `_2` (each sets its `_flag` and can set, add to or subtract from a counter);
  otherwise `on_failure_1` and `_2` apply. The game shows the fee as
  `information_fee` x 100 gil and the AP as `reward_ap` x 10; `quest_type` is named by entry 35 + its value of
  `strings/17` (Battle ... Defeat Mark); `reward_negotiation` to `reward_adaptability` are the clan talents
  gained. The notice of mission N is entry N of `text/<lang>/quests.json`, and the first line of the event
  `event_before` (`text/<lang>/events/NNNN.json`) is the victory condition. A battle's `law` is an entry of
  `strings/14`. Rank, fee, days, AP, clan points, gil, items, talents, quest types and laws were checked
  against Devin Morgan's FAQ (see below) and agree for nearly all 300 quests; where they differ is noted in
  `ffta2/fields.json`. Reading writes both back and compares. After the decompilation: `type` 0 is unused, 5
  a further battle of a `group` (one quest of several battles); `listing_days` are the days a notice stays,
  `days` the days to finish it once taken, then `retry_delay_days` (not finished) or `repeat_delay_days`
  (finished) count down: 255 brings it back on its date a year later, 254 never, 253 as soon as its conditions
  hold again. Every reward item is given (a count of 0 is none), reward 4 only for the bonus condition of
  `result_flag`; `reward_exp` is experience (100 is a level); `battle_script` is a program of
  `btscr_all.pak`, `stream` and `music` the battle's music. A battle's units have a `facing`, an `ai` program
  and `flags` (strong, guest, reserve, clan_member, statuses); the header has 12 `player_places`, 4
  `spawn_places` and up to 8 map `objects`.
- **Events:** 966 event scripts of `event/rom/ev_all.pak`, numbered like their dialogue and the missions'
  `event_before`/`event_after`. `data/events/NNNN.json` lists each command (offset, name, operand bytes) and
  keeps the bytes between them, so the file is rebuilt exactly; the 185 commands with their lengths and
  operands are in [`ffta2/event_opcodes.json`](ffta2/event_opcodes.json). `data/events.json` sums up what each
  event writes and tests (save flags), the story points it sets, and the missions and battles it names.
  `data/quest_links.json` puts this together: for each mission, what it needs and which missions provide it
  (done flag, `on_success`, or an event of the mission that writes the flag or sets the story point). These
  agree with 347 of the 421 prerequisites of Devin Morgan's FAQ; the others come from story scenes no mission
  names.
- **Others** (read after itsporkchopper's FFTA2 decompilation; every table is written back and compared):
  - **Laws.** There is no table of laws: a battle's `law` names one (`strings/14`, described by `strings/42`); what
    it forbids is checked by the battle program `battle/low/low000.sbn`, which holds code and no tables. Its
    rules were read by hand with the decompilation's ScriptVm tools and are in `ffta2/laws.py` (`RULES`):
    each law's `checked` (when the program runs: after each effect that lands, at the end of a turn, on an
    opportunity command, a reaction, a knockback or a miss) and `breaks_when`. `laws.json` `rules` says whether
    the ROM has the same program (SHA-1). Some rules differ from the descriptions: Harming Males is any target
    that is not female (monsters without a gender too), Attack only counts when no MP was paid, Items are
    abilities 1 to 38, Targeting an Area is any ability with `area` above 1. "Harms" is pair 75 of the effect
    in sysdata 20 (`statuses.json` `harmful`). Sysdata 45 holds the items given for finishing quests without
    breaking a law (a streak of up to three).
  - **Bazaar.** 355 recipes (sysdata 26): up to three kinds of loot make an item buyable; 106 groups (sysdata 25,
    named by `strings/24`) are the rows of the bazaar with their recipes and grades E to A. All 355 agree with
    Devin Morgan's FAQ.
  - **Auctions.** Areas are the regions of `strings/04`; five houses (Camoa, Graszton, Moorabella, Fluorgis,
    Goug) put up their areas from story point 370; each area has chips, a first champion, ticks and eight lot
    items; 32 bidders are the clans of `strings/13`; milestones, a chip shop and bonuses by areas held.
  - **Rumors and notices.** Sysdata 13 and 14: when each of the 128 rumors and notices is offered (story point,
    save flag, byte counter, month and day, pubs) and the flag set when it is read; a mission's
    `result_unlock` puts a notice on the board.
  - **Clan.** 65 privileges (sysdata 35, `strings/15`), made available by the clan trials' events; 70 titles
    (sysdata 12, `strings/07`) with discounts on fees and prices and talent changes; the 27 sets of answers to
    the questions of a new game (sysdata 44).
  - **World map.** 21 areas and 138 locations (sysdata 8 and 9, `strings/04` and `strings/05`; missions'
    `location`): exits, markers and the story points that open roads, hidden locations (flag 106 + N),
    settlement menus. Missions' `x20` is now `map_marker`, the pin on the location. The maps themselves are in
    `worldmap/`: `World.bin` (a point per area and the routes between them), `AREA_NN_<name>.bin` (a point per
    location and the routes, with the path walked), `ship_line.bin`, the area pictures `NN.tex`, the pieces of
    hidden locations `kakusi/nodeNNN.bin` and the location pictures `node_gra.bin`; the world map picture is the
    menu layout `World_gra` (textures `Map_under` and `World_gra`). All route files are packed back unchanged.
  - **Statuses.** 73 statuses (sysdata 21, `strings/12`), and per ability effect and per reaction the statuses
    it works with, removes or ends (sysdata 20).
- **Battle programs.** Fields the game's code does not read were looked for in all 116 battle programs
  (ScriptVm `.sbn`, after the decompilation's tools): the job's `status_hit_rate` (was `resilience`) is the
  base chance of a status effect landing, read by `battle/calc/h_calc.sbn`; the ability flag
  `usable_when_controlled` (was `counterable`) lets a controlled monster use the ability; `coverable` is Cover;
  the job's `water` is what the map's movement test uses. Job bytes `x2a` to `x2c`, `x2f`, `x34` and ability
  `x04` are read by nothing.
- **Checked against a FAQ.** Prices and equipment stats, loot ranks (`rank` = stars + 2), the abilities items
  teach, MP, range and `area` (panels hit: 1, 5, 13), AP to master (`max_ap` x 10), Blue Magick
  (`blue_magick` points to the Blue Mage ability learned from a monster ability), element affinities, races
  and requirements of jobs, and the story points (`story_progress`; consumables' `progress` is on the same
  scale) and story flags that missions and jobs need agree with Devin Morgan's FAQ (see below). The counts and
  the few differences are in `ffta2/fields.json`.
- **Checked against the decompilation.** Field names and notes of itsporkchopper's FFTA2 decompilation (see
  Credits) confirm many fields, now marked sure in `ffta2/fields.json`: the weapon's `attack_sprite`,
  `attack_effect`, `hit_effect`, `hit_sound`; consumables' `progress` (the story point from which shops sell
  them); the effect timing of ability animations (cues and delays in frames), `result_animation`, the reaction
  animation `flinch_glee` and `script` (a battle script); the races and `slot` of abilities (where a unit keeps
  its AP); and the missions' conditions, save operations, `dispatch` and the `in_report` region bit.
  `reward_4_flag` is now `result_flag`, `animation.x0c` `result_animation` and `animation.target_state`
  `script`. A job's unlock flag links to the mission that sets it. A second pass named most of the rest:
  missions `x0d` (`listing_days`), `info_x02` (`battle_script`), x24 to x2c, x2e, x30 to x32, x62 and x63;
  battles `x02`, places 12 to 15, x24 to x43, the units' x06 to x0d, `faction` (`flags`) and `x3b`
  (`flags_2`); jobs x31, x32, x35 to x3a, x3e and flag bits 4 and 5; the guessed ability flags; the items'
  Doublehand and Monkey Grip flags; the animation steps; the maps' `b50` and `b04`; the text codes `{ce}` and
  `{c6}`. The converter now keeps the frame shown through steps of other ops.
- **Unsure fields.** What is known about a field and the best guess are noted in
  [`ffta2/fields.json`](ffta2/fields.json), per kind of record (`items`, `abilities`, `jobs`); `animation.unit`
  is a field inside `animation`, `flags:unit?` a value of `flags`. Names ending in `?` are guesses. Fields
  named by offset (`x2a`) and flags named by bit (`bit_4`) are not known; their note says what their values
  show. The viewer marks all of these with **?**: hover shows the note, a click opens it. Write a finding there
  and rename the field in the reader once it is sure.

Some numbers to start with: unit sprite `0065` is Vaan, `0066` Penelo; portrait `0215` is Vaan, `0216` Penelo.

## Convert it

```bash
python3 tools/ffta2/convert.py tools/ffta2/recipes/vaan.json --ffta path/to/export
```

The converter shows that FFTA2's own pictures and steps fit FFTA's formats and limits. It makes a **new** unit
sprite; no FFTA sprite is used or replaced. `--ffta` is the folder that `recomp assets export` wrote, of which
only the unit palettes are read. A **recipe** (`recipes/*.json`, schema `ffta2-recipe-1`) holds only numbers;
`recipes/vaan.json` is the example:

| Field | Meaning |
|---|---|
| `name`, `title` | File name of the result, and who it is |
| `sprite.source`, `source_palette` | The FFTA2 unit sprite and which of its palettes |
| `sprite.palette` | The FFTA unit palette the colours go to, such as `units/blue`: the game swaps it for enemies and status effects |
| `sprite.colors` | FFTA2 palette index -> FFTA index, in named groups (hair, skin, ...). Indices left out take the nearest colour, and the report lists them |
| `sprite.outline` | Pixels of these FFTA indices at the edge of the drawing become `to`: FFTA outlines units in black |
| `sprite.actions` | FFTA action -> FFTA2 action: which FFTA2 animation plays when FFTA asks for standing, walking, a hit, ... |
| `sprite.shadow` | FFTA actions whose frames get FFTA's drawn shadow; by default `00` and `32`, as on FFTA's own sheets |

What the converter does, with FFTA's format taken from Marche's sheet (`0043`):

- **Frames.** Every FFTA2 frame that a mapped action shows becomes a 32x40 frame standing on (16, 40), in
  the order they are first shown. FFTA2's origin goes over FFTA's, and the standing frame's feet end on row 33,
  where FFTA's units stand. Frames of standing actions get FFTA's shadow (a 16x6 ellipse that FFTA2 draws
  apart), so an FFTA2 frame that is also walked on becomes two frames.
- **Animations.** The steps of each FFTA2 action, under FFTA's action number, each drawn 8 pixels lower
  (`at`) as FFTA draws its units. Steps of no time are left out, as FFTA needs at least one sixtieth of a second;
  steps longer than 255 are split.
- **Limits.** The report gives each frame's squares of 8x8 pixels (the fewest over every placing of the grid,
  as the build counts; FFTA allows 16), pixels that fall outside the frame, and colours that were guessed.

Vaan comes out as 30 frames and 19 actions in 12 of the 15 colours, with at most 11 squares a frame. Not
converted yet: the signals that tell the battle when a hit lands (which field of FFTA2's steps holds them is
not known), lying poses for FFTA's "fallen" actions (FFTA2 has none), and sprites in water.

The result goes to `converted/<recipe>/`: `graphics/sprites/<name>.png`, `data/animations/<name>.json`, and
`data/sprites.json` with `data/palettes.json` so that the viewer can open the folder; `report.json` holds the
checks.

## View it

Open `viewer/index.html` in a browser and pick a folder with **Choose File**: `raw/`, a mod, or the output of
`recomp assets export`. **Compare** opens a second folder beside the first, for example FFTA2 next to FFTA, and
**Close** goes back to one; the browser remembers which you used last. Nothing leaves your computer.

- The list filters by number or name; the sheet shows every frame with its number, and a click on a frame
  tells which actions use it.
- **Action** and **View** play the steps of an action from the front, the back or mirrored, as the game
  shows the other two directions. The table marks the step being shown; **Step** goes one at a time.
- **Palette** switches FFTA2's palettes, or FFTA's unit palettes when the folder has `data/palettes.json`
  (an export, or `converted/`). **Use x0c, x0e as offset** is a test of what these fields could
  mean.
- **Kind** switches to portraits, maps, texts, items, abilities, jobs, characters, missions, battles or events,
  and under **Others** to laws, bazaar, areas and auctions, locations, clans (bidders), rumors, notices, clan
  privileges, clan titles and statuses. Records link to each other both ways: an item shows its recipe, the
  recipes it is used in, the auctions and law rewards that give it; a battle links its law, a mission its
  location and the notices it opens; save flags name what they stand for (mission done, notice or rumor read,
  privilege, hidden location) and link the missions and events that set them; abilities show the statuses
  their effects remove or skip. Laws, areas and titles show tables of the whole kind above the list (law
  rewards; auction houses, milestones, chip shop; answers of a new game). Areas and locations show the world map
  with the routes between the areas; an area shows its map with its locations and routes (exits in blue, hidden
  locations grey, with their piece dashed), a location its picture, the locations it connects to, the battle maps
  of its missions and its area's map. Click a place on a map to open it. Under Maps, a battle map lists the
  locations fought on it; a mission's map links to it.
- **Missions** lists missions with or without a battle and by `type`; the table shows rank, fee, location, map,
  battle and rewards; a click shows the description, location, map, the battle's size and the rewards by name.
- **Quest Report.** Above the missions, the report's grid of 20 by 20 as the game shows it, coloured by quest
  type, story missions marked ★; hover shows the place (A1-01 style: block column, block row, place), name,
  type and rank, a click picks the mission. The picked mission is outlined white, what it depends on orange,
  what it unlocks cyan, and the detail lists both as links with the reason (done, `on_success`, or the event
  and the flag or story point), from `data/quest_links.json`. The lines the game draws between quests are
  drawn too. An optional `data/mission_links.json` (schema `ffta2-mission-links-1`: `source`, and for each
  mission `after`, the missions it needs, with `post_game` and `month`) is shown apart as `guide_says`; it is
  not read from the ROM and none is shipped (it can be written from a guide for your own use).
  If `data/quest-report.png` exists (a picture of the game's report, 20 by 20 places; not read from the ROM
  and not shipped), it is shown to the right with the same highlights and hover on top.
- **Battles** are named by their missions; a click shows where the clan starts and a table of the units with
  their names, jobs, levels, places and facing, abilities, reaction and passive, items, flags and AI program,
  with the spawn places and map objects. FFTA's `missions.json` and
  `battles.json` open too.
- **Events** lists the event scripts, of missions or not, and those that set story points or write flags; the
  table shows the missions, commands, flags written and tested, story points and battles. A click shows the
  missions it belongs to, the flags it writes with the missions that need them, the dialogue as text boxes,
  and the commands with their operands (hover the bytes for the operand layout). Above the list, a folded
  command reference gives the 185 commands with their operands and how often and in how many events each is
  used; a click on a command lists the events that use it, and a command in a script opens its row.
- **Characters** lists named characters and looks without a name; the table shows portrait, job, gender,
  sprite, portrait number and voice; a click shows the character's own job name and description and the
  jobs it unlocks. FFTA's `characters.json` opens too.
- **Jobs** lists the races; the table shows portraits, move, jump, evade, base and growth (`+`) of each stat; a
  click shows the description, what unlocks the job, its ability set and what it can equip. FFTA's `jobs.json`
  opens too.
- **Abilities** lists all abilities, each ability set, reactions, passives, and each unit action. The table
  shows MP, power, range, area, effects and the animations (in a set also its cast animation and AP); a click
  shows the description and help, the effects in words, the races and the sets that teach the ability. FFTA's
  `abilities.json` opens too, as one list.
- **Items** lists the types; a table shows their items with icons, sorted by any column (click its head), and
  **Find** searches it. A click on an item shows all of it: its description as a text box in the chosen
  **Language**, and what it teaches to whom. It reads FFTA's `items.json` too, so FFTA's and FFTA2's swords can
  be compared side by side, with FFTA's names and descriptions in its five languages (item N: entry N + 123 of
  `strings/names`, entry N - 1 of `archives/archive_24`). Add `&kind=items&sprite=sword&item=0020` to open one.
- **Texts** shows each entry as the boxes the game draws, one per page, with choices as lists and marks for
  inserted names and buttons. **Language** picks one of the ROM's; with **Compare** two languages stand side
  by side. **Find** searches the table, **Markup** shows the text as it is in the file.
- Maps are shown whole, as wide as the pane (**Zoom** `fit`), with their heights on the picture; **Grid at**
  moves the grid.
- FFTA2 maps are drawn from their pieces, which split into FFTA's two layers: a piece goes to the **front
  layer** if it would cover a unit standing on a panel behind it. **Show** draws one layer, **Colour** marks
  the front layer, the depth of the panels or the groups, and a click moves a piece to the other layer.
  **Groups** switch objects on and off; of two alternatives (marked "or"), the hidden one starts unticked.
  **Animate** plays the groups that loop by themselves, or also those that events play (doors).
- Portraits: **FFTA frame** draws the 64x104 box that FFTA's faces must fit in,
  at the bottom right as the game places them; FFTA's portraits can be shown in each of their palettes.

`index.html?left=URL&right=URL&sprite=0065&action=01&view=back&palette=1&t=8&kind=portraits` (texts: `kind=texts&sprite=events/0034&lang=de`) (each also as `left_…` or `right_…`) opens folders by address; with `right` the two are side by side. Browsers allow this
through a local web server, or for `file://` addresses when started with `--allow-file-access-from-files`.

## To do

- **Converter** (`convert.py`): hit signals (the steps' `event`) and offsets (`at`), lying poses and water sprites for units; portraits (47 colours,
  64x104, facing the other way) and maps (two layers, 638 squares, 6 palettes, ground types).
- **Names of FFTA2's actions:** the ability data links abilities to the unit action they play
  (`unitAnimation` in Rurusachi's ffta2-editor), which would name them; it needs FFTA2's ability data and texts.
- **Panel flags in the viewer:** show the panel flags (bytes 4 to 7: off the field, blocked, slope, ground for
  abilities) on the map instead of the height, and compare bits 16 to 19 with FFTA's `ground` on maps that exist
  in both games, such as Adventurer's Rest.
- **Layers:** keep the pieces moved by hand, and pass the two layers to the converter.
- **Events:** which groups a battle shows at the start and when doors open, and the units events place and
  move, are in the event commands; the battle scripts (`event/rom/btscr_all.pak`, ScriptVm programs) are not
  read yet.
- **Texts:** who speaks each line of an event, and in which order, is in the message commands of the event
  scripts: with them, an event can be shown as a conversation with portraits, or as a flow.
- **Quest links:** story points set by scenes that no mission names (74 of the FAQ's prerequisites); following
  scene transitions would find them.
- **Not read yet:** sysdata 22 (a table of item pairs, likely the cut Mix), 23, 37 (a dispatch score per unit
  name) and 38 to 43 (older copies of 10 to 15); the battle programs other than the laws' (calc, process, AI)
  as data, music; the map sections TEX, PLTT, BACK (weather and backdrop) and CLIP and the FX
  pieces.

## Credits

The ROM layouts (archive, unit sprites, texts, items, abilities, jobs, characters, missions, battles), the names in `ffta2/ability_terms.json` and
the character set of `ffta2/text.py` follow Rurusachi's [FFTA2 Editor](https://github.com/Rurusachi/ffta2-editor)
(MIT License, Copyright (c) 2025 Rurusachi). Final Fantasy Tactics A2 and its content belong to Square Enix.
The event script format, the 185 event commands of `ffta2/event_opcodes.json`, the Quest Report grid (sysdata
file 15) and the meaning of the missions' conditions and save operations follow itsporkchopper's matching
decompilation of FFTA2, [ffta2-decomp-public](https://github.com/itsporkchopper/ffta2-decomp-public) (CC0).
Meanings of item, ability, job and mission fields were checked against Devin Morgan's *Final Fantasy Tactics A2 FAQ/Walkthrough*
(v1.25, 2011, [GameFAQs](https://gamefaqs.gamespot.com/ds/937330-final-fantasy-tactics-a2-grimoire-of-the-rift/faqs/53627);
Copyright (c) 2008-2011 Devin Morgan, not copied here) and the Quest Report of
[thonky.com](https://www.thonky.com/ffta2/quest-report).
