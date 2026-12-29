# TODO — Modern asset formats, compiled pack and mods

Turn the verified EUR dataset into files people can edit, compile them into one fast pack,
and let the game read that pack. Mods come after the formats, as folders of replacement files.
User decision, December 12, 2026. Task ID: `ASSET-PIPELINE`.

This checklist selects and orders work already outlined in
[ENGINE_REBUILD_TODO](ENGINE_REBUILD_TODO.md) (RB-02, RB-03, RB-04, RB-07) and
[ROM_DATA_TODO](ROM_DATA_TODO.md) (ROMDATA-06, ROMDATA-07). Tick a criterion here and link
it there; do not copy reports. Contract: [asset pack and text format](../asset_pack.md).
Follow the [character, clan and race checklist](CHARACTER_RACE_EXPANSION_TODO.md) for
the requested expansion beyond the original limits.

## The three layers

| Layer | What it is | Who writes it |
|---|---|---|
| 1. Dataset | Extracted files with ROM offsets and hashes. Read-only reference | Extractor |
| 2. Asset files | UTF-8 JSON, PNG, WAV with stable names and no ROM offsets | Exporter, then people |
| 3. Pack | One indexed binary built from layers 1 and 2. The only layer the game loads | Builder |

Rules that hold for every step:

- A mod depends on layer 2 only. Layers 1 and 3 can change without breaking it.
- Layer 2 follows the [compatibility rules](../asset_pack.md#compatibility-rules).
- An unedited export must build a pack that serves the original bytes.
- Original game code still reads GBA-format bytes. The pack serves them until a native
  routine replaces that code, so new capabilities arrive system by system (AP-8).
- Exported assets are game data: never commit or package them.
- Out of scope for now: new coverage campaigns, USA, performance campaigns, scene searches.
  Existing Wine validation is accepted as sufficient (user, December 12, 2026).

## AP-0. Close the extraction review

- [x] Accept the current Wine and Linux evidence for e392 and close `ROMDATA-REVIEW-E392`
  at 180 of 185 families. The five left are listed with reasons in the
  [December 12 record](../changes/2026-12-12-judge-combo-soil-steal-reads.json).
- [x] Shorten the `ROM-DATA-FULL-EUR` handoff entry. Move its child list to the archive and
  reopen a child only for a concrete bug or when an asset family needs it.
- [x] Point the handoff's next action at this checklist.

## AP-1. Specify the pack and the text format

- [x] Write the pack layout: magic, version, base identity, segments, payload, checksum.
- [x] Reserve guest offsets from 16 MiB to 32 MiB for data that outgrows its original place.
- [x] Write the text markup: what is plain text, how commands and unmapped glyphs look, how
  an edited entry picks its encoding.
- [x] Fix stable table names, locale codes and entry keys.
- [x] State which edits are impossible in each text family and why.

## AP-2. Text: export

- [x] Convert text units to markup and back. Every string and program in the five languages
  must return to the same units.
- [x] `recomp assets export` (first named `export-text`): write one UTF-8 JSON file per table and locale from a
  verified dataset. Two exports must be identical.
- [x] Cover the nine string tables (menus, names, missions, places), the 29 localized
  archives (descriptions, help, mission text) and the 77 dialogue banks.
- [x] Record in an index the base ROM, the dataset and each table's entry count.

- [x] Name the commands after confirming each one in the original reader, for example
  page break, wait and end of message. Accept the raw form too. [Names](../asset_pack.md#markup).
- [x] Give the 29 archives descriptive titles next to their stable numbers: `title` in each file, [list](../asset_pack.md#text-tables).

## AP-3. Text: check and build

- [x] Accept sparse edits: a folder may hold only the changed files and keys.
- [x] Reject bad input with file, table, entry and reason: unknown key, wrong schema,
  character without a glyph, malformed command, text too long.
- [x] Warn when an edit drops the commands that end the original entry.
- [x] Warn when a line is wider than the longest original line of its table, using the
  font widths.
- [x] Build string-table edits. The edited string moves to the extension area and its
  pointer changes.
- [x] Build dialogue edits. The edited bank moves to the extension area and its 32-bit
  offsets change.
- [x] Build localized-archive edits. Their roots are Thumb literals at fixed distances from
  each reader; the pack serves new literals. Limit: 64 KiB per archive.
- [x] An empty edit folder builds an empty overlay. Two builds of the same input have the
  same hash.
- [x] `recomp assets inspect`: list what a pack changes.

## AP-4. Text: read the pack in the game

- [x] Load and check a pack: magic, version, checksum, sorted segments without overlap,
  matching ROM. A bad pack must be refused with a clear message.
- [x] Serve pack bytes ahead of the dataset and the ROM, for 8, 16 and 32-bit reads,
  including reads that cross a segment edge and reads beyond 16 MiB.
- [x] `--assets PACK` in `recomp runc` and the interpreter command.
- [x] Show one changed menu or name string in game, in Italian, longer than the original.
- [x] Show one changed dialogue line at the same cue.
- [x] Run the same input without the pack: the frame must match the base frame.
- [x] `--assets PATH` in `recomp play`, with a pack or an asset folder.
- [ ] View an edited text in the `play` window.
- [x] Give save states the identity of the active pack and refuse a different one:
  RAM can hold pointers into the extension area.
- [ ] Windows build and one Wine run of the same edit.

## AP-5. Startup and read speed with extracted data

Measured on December 12, 2026: one `runc` frame took 17.4 s with `--rom-data`. The text JSON was
not the main cause. Each of about 155 resource families hashed the whole cartridge again, and
startup extracted the ROM and read the files twice. It now takes 4.5 s.

- [x] Hash the cartridge once for each extraction.
- [x] Reuse the verified extraction and dataset when attaching them to the machine.
- [x] Serve ROM reads from a flat copy filled on first use, instead of asking every family at
  each read. [Times and limits](../changes/2026-12-12-rom-data-startup.json).
- [x] Compile changed mods without checking the whole dataset against the cartridge: 1.3 s and
  0.4 GB instead of 4.9 s and 1.25 GB. The complete check still runs when a file is missing or
  damaged, or when a mod has mistakes. [Measurements](../changes/2026-12-17-lighter-hooks-and-mod-start.json).
- [x] Read the files while the cartridge is decoded, and compare them only once: 3.0 s instead
  of 4.6 s with `--rom-data`. [Measurements](../changes/2026-12-17-faster-start-with-extracted-data.json).
- [ ] Reduce peak memory (about 1.2 GB) of a start with `--rom-data` or ROM + DATA, starting
  with the file bytes kept after checking.
- [ ] Only if startup or memory is still a problem: build a full text pack so the game does not
  parse the two text files (280 MB of JSON for about 3.8 MB of source), then compare every
  source byte with the existing owners.

## AP-6. The other families, in this order

Each family needs a schema, an export, a build step, a lossless round trip and one edit seen
in game.

- [x] **Items:** `data/items.json`, 375 items with named fields, lossless round trip and limits.
  First edit: an item's price, seen in the shop and deducted.
  [Format](../asset_pack.md#change-an-item).
- [x] Items: `range`, worn effects, `random_category` and `random_any_stage` have settled
  meanings and names.
- [x] **Jobs, abilities, missions:** the same form. Fields with an unknown meaning are
  listed, not exported. First edits: a job's movement, an ability's MP cost, a mission's fee
  and reward. [Format](../asset_pack.md#change-a-job-ability-or-mission).
- [x] Missions: rewards, recruits, conditions, results and repeat rules are editable; an edited
  reward was paid and an edited recruit offered in game.
- [ ] Try in game: a mission unlock chain and one worn effect.
- [x] Give names to the area, targeting and movement codes before the names are frozen.
- [x] **Effects:** `data/effects.json`, 209 effects made of target, action, chance and amount, in words, with two free places. Seen in
  battle. [Format](../asset_pack.md#effects-of-an-ability).
- [x] **Statuses and actions:** `data/status_rules.json`, which statuses stop each of the 91 actions and 15 reactions and
  which ones they end. Seen in battle. [Format](../asset_pack.md#statuses-and-actions).
- [x] **Laws:** `data/laws.json`, what each of the 85 laws forbids, its cards, and the calendar of 140 days. Seen in battle.
  [Format](../asset_pack.md#change-a-law). First mod: [No Laws](https://github.com/DragonautMk/ffta-no-laws).
- [x] **Growth of the clan:** `data/progress.json`, the first addition of mod API 2: clan levels, gifts of the skills, titles, goods and fees
  of the towns, foods of monsters, chances of units sent alone. Levels, gifts, titles and towns seen in game.
  [Format](../asset_pack.md#change-the-growth-of-the-clan).
- [x] **Rumors of the pubs:** `data/rumors.json`, when and where each of the 91 is told, with 15 free places for new ones. Seen in game.
  [Format](../asset_pack.md#rumors-of-the-pubs).
- [x] **Recruits:** `data/recruits.json`, the 136 candidates of 21 lists: chance, character, job, level and abilities. Seen in game.
  [Format](../asset_pack.md#recruits).
- [x] **New game:** `data/new_game.json`, gil and items; the units are battle `0028`. Seen in game. [Format](../asset_pack.md#a-new-game).
- [x] **New items:** `data/new_items.json`, weapons and equipment 601 to 999 with names, help and pictures. Seen in the shop, worn, in a battle,
  and as reward of missions, clans, treasures and clan skills.
- [x] **New consumables:** an item of `data/new_items.json` `like` 0362 to 0375, with its own row in the Item menu and its own
  ability (347 and up), `ability` with fields of `data/abilities.json`. At most 7: 22 rows seen in battle. Seen in game: menu,
  use and count, buying, selling, all sell tabs. [Format](../asset_pack.md#a-new-consumable).
  - [ ] Not yet seen: stealing one, the law against items, auto-battle; Windows.
- [ ] **New languages:** a mod adds any number of languages to the chooser, after the five of the game. Facts: the
  saved language byte `02001F6E` is read through 197 literal cells (`02000000` + `0x1F6E`), by text selectors and by
  many picture, layout and panel selectors; values above 4 fall back to English or skip the upload. The text goes
  through 29 archive selectors (`08016588` and the next ones, each `table[language][n]`), 9 pointer-string selectors,
  the dialogue selector `08009AB0` (values above 4 fall back to 0) and two name-keyboard roots. The chooser at the
  first start is a column of five groups, a flag and two text OBJ pieces each, 18 pixels apart; its selection is the
  byte at `+2` of the structure behind `0201C3D4` (`0200F3D6`), written at `0813FFCA`.
  Design: the byte stays 0 to 4, the *base* of the new language (its pictures, layouts and every text it does not
  translate). A second saved byte, 0 for none, says which new language is on; only the text selectors look at it.
  Without the mod a save plays in the base language.
  - [x] Facts: on A the chooser stores the selection at `0813FF64` (`020021A0 - 0x232` = `02001F6E`) and calls
    `080CD820(language)`, which walks the units at `02000080`, probably for their names in that language. Down and Up
    wrap over 0 to 4 at `0813FF92`/`0813FFB0`; the quill is at y `0x26 + 18 * selection`. The groups are drawn unrolled
    from `0814001A`: per language two `08001F6C` calls, the flag (`083ADFD2`, x `0x54`, y `0x1C + 18k`, frame `0x10k`,
    palette 2) and the name (`083ADFDA`, x `0x70`, y `0x24 + 18k`, frame `0xCk`, palette 1 when chosen). Flags use OBJ
    tiles below `0x50`, names `0x50` to `0x8B`, the quill `0x8C`/`0x90`.
  - [x] Facts: the chooser starts at `0813FE44`, which unpacks its tiles from `0840ED44` to OBJ VRAM `06010000` and
    loads the palettes `0840FD90`; `0813FECC` runs it each frame, from the boot scene only while `030009C4` is 0.
  - [ ] Facts: the title menu entry Language (same chooser or not).
  - [x] Facts: the saved byte `0x1F6F`, after the language byte and before the event flags, is 0 in the saves seen and no
    literal reaches it; the four reads of `0x1F6C` are u16. It holds the new language, 0 for none.
  - [ ] Facts: the 9 pointer-string selectors, the inline UI text directories (E649) and the short-string catalog:
    which ones need the new byte.
  - [x] Format: `text/<code>/language.json` (`ffta-language-1`: name, `like` one of the five), and the text files of
    that code in the layout of the five. New languages are numbered in the order of their codes; `language.png`
    is the flag and the name in the chooser.
  - [x] Build: each table of a new language that it or its base edits gets its own copy (the base, its edits, then the
    translation); a routine in place of the 9 string, 29 archive and dialogue readers gives it when `0x1F6F` names
    that language, and goes on with the original otherwise, also for a number that no mod has. Run on all 40 readers
    with the ROM; seen in a shop with `0x1F6F` set by hand.
  - [x] Chooser: the new groups (flag and name from `text/<code>/language.png`), the cursor over all of them, five rows
    that scroll; the commit writes the base and the new byte. Seen in game with six languages.
  - [x] Saves: loading (`0813F588`, the save menu at `0813DD74`), a new game (`080097F0`) and the options
    (`0813A6B4`) read and write the language as a halfword, so the new byte stays. Seen in game: a save loaded after
    choosing a new language keeps it.
  - [ ] Font: letters that a new language needs, through `data/font.json` (exists).
  - [ ] In game: choose a new language at the first start and from the title, menus, help, dialogue, names keyboard,
    save and load, the mod removed; two mods with a language each.
- [x] **Equipment of jobs:** `data/equipment.json`, the types of items of 34 sets, and the lists of thrown items in `data/random_items.json`. Seen in
  game. [Format](../asset_pack.md#what-jobs-can-wear).
- [x] **Requirements of jobs:** `data/job_requirements.json`. Seen in the menu Change Jobs. [Format](../asset_pack.md#what-a-job-requires).
- [x] **Rules:** `data/rules.json`: gil and AP of missions, experience, chances of blows and critical blows, damage, falls, healing, Regen, Poison, cost of turns, MP, judge points, level of the enemies that follow
  the clan. Seen in game. [Format](../asset_pack.md#the-rules-of-the-game).
- [x] **World map:** `data/world_map.json`: kinds of the regions, places where they go by themselves, treasures, weights and chances of
  clans, position of the places and roads. The picture of the map is in `graphics/world_map/`. Seen in game, except weights and chances.
  [Format](../asset_pack.md#the-world-map).
- [x] **Loot of the clans on the map:** `clan_battles` in `data/random_items.json`. Seen in game, with the mod
  [Mythril Clans](https://github.com/DragonautMk/ffta-mythril-clans). [Format](../asset_pack.md#random-items).
- [x] **Mission items and random rewards:** `data/mission_items.json` and `data/random_items.json`. Read in the code, not tried with an edit.
  [Format](../asset_pack.md#mission-items).
- [ ] Find a use for the bits still [not exported](../asset_pack.md#not-exported) when related
  code is read.
- [x] **Unit palettes:** `data/palettes.json`, 14 palettes in three color modes, with their menu
  copies, and the palette choice of each job. Seen on the map, in menus and in battle.
  [Format](../asset_pack.md#change-a-unit-palette).
- [x] **Portraits:** 103 PNG pictures, 165 palettes, and `data/characters.json` with the look and job
  of the 93 story characters. Any drawing that fits the limits works: the build cuts it into pieces.
  Seen in the party list, unit screen, battle and dialogue. [Format](../asset_pack.md#change-a-portrait).
- [x] **Battle units:** `data/battles.json`, job, level, equipment, abilities, name and side of the
  2,850 units in 442 battles. Seen in battle. [Format](../asset_pack.md#change-the-units-of-a-battle).
- [x] Battles: new units, starting places, map, judge and number of player units. Seen in battle.
- [x] Battles: `objective`, header byte `0x22`, the goal shown at the start; event command `6d` tests it. Seen in battle.
- [ ] Battles: places for linked consoles (header slot 2).
- [x] **Ability lists:** `data/ability_lists.json`, what each race, job and item teaches, and AP costs.
  [Format](../asset_pack.md#change-what-jobs-and-items-teach).
- [x] Palettes of windows, messages, objectives and the target panel. Seen in battle.
- [ ] Other palettes: effects, and the [rows without a known use](../rom_data_color_palettes.md#who-uses-each-palette).
  Export each one together with the pictures that use it.
- [ ] Find the screens behind the
  [unchecked copies](../rom_data_color_palettes.md#who-uses-each-palette) of the blue palette.
- [x] **Unit and weapon sprites:** 242 PNG sheets with 5,262 frames, and who uses them.
  Seen in battle. [Format](../asset_pack.md#change-a-sprite).
- [x] **Animations:** `data/animations/`, steps of 3,070 actions, and new or larger frames on the sheets. Seen in battle.
  [Format](../asset_pack.md#change-an-animation).
- [ ] Sprites: more than 248 of them, frames of more than 24 tiles, names of the
  [unidentified actions](../rom_data_unit_obj.md#steps-of-an-animation).
- [x] **Item icons:** `graphics/item_icons/`, 521 PNG pictures of 16x16 and their palettes. Seen in the
  equipment menus. [Format](../asset_pack.md#change-an-item-icon).
- [x] **Other menu pictures:** 62 interface icons, 44 job labels in five languages, 54 menu units.
  Seen in the party list, job choice, item list and item page.
  [Format](../asset_pack.md#change-other-menu-pictures).
- [x] **Words of the interface:** window titles, objectives and the signs of the status screen in five languages. Seen in battle.
  [Format](../asset_pack.md#change-other-menu-pictures).
- [x] **Panels and signs:** 68 sheets with the pieces of the interface put together, in five languages. Seen on the title, map, menus and
  in battle. [Format](../asset_pack.md#change-panels-and-signs).
- [ ] The interface sheets [not exported yet](../rom_data_ui_graphics.md#layouts-of-the-interface-sheets), and colors for the grey pieces.
- [ ] The other indexed archives, listed in
  [the notes](../rom_data_indexed_graphics.md#other-menu-pictures), then effects.
- [x] **Maps, ground:** `data/maps.json`, height and kind of each cell. Seen in the reachable cells.
  [Format](../asset_pack.md#change-the-ground-of-a-map).
- [x] **Maps, pictures:** two PNG layers for each of the 162 maps, their palettes and what hides units. A new object
  and new colors seen in battle. [Format](../asset_pack.md#change-the-picture-of-a-map).
- [x] **Clans:** `data/clans.json`, 58 clans: their words, what they ask for and give, peace or fight. Seen on the world map.
  [Format](../asset_pack.md#clans).
- [x] **Maps, moving parts:** the pictures of running water and the like as PNG layers, `data/map_animations.json` with their times, and new
  animations on still maps. Seen in battle. [Format](../asset_pack.md#moving-parts-of-a-map).
- [x] **Fonts:** 13 PNG sheets, widths, and characters for new letters. A new letter seen in menus.
  [Format](../asset_pack.md#change-the-font).
- [x] **Audio, sounds:** 277 samples as WAV with loop points, and recordings that replace songs or use free numbers.
  Checked in a battle by measuring the output. [Format](../asset_pack.md#change-the-music).
- [x] **Audio, notes:** 45 songs as MIDI files, accepted back from any editor. A new tune checked in a battle by measuring
  the pitches. [Format](../asset_pack.md#notes-of-a-song).
- [x] **Audio, instruments:** 429 instruments and new ones, new samples, and a SoundFont so that editors play the sounds of the game.
  A new instrument checked in a battle by measuring the pitches. [Format](../asset_pack.md#change-an-instrument).
- [ ] Audio: notes of the sound effects, whose parts repeat each on its own.
- [ ] Audio: hear a recording stop and come back after another song, in the normal window.
- [x] **Events:** named commands with typed arguments; unknown ones kept raw.
  First edit: one dialogue reference.

## AP-7. Mods

Start after AP-4 and at least one family of AP-6.

Compatibility, required before mods are public:

- [x] Every asset file names its schema version, and other versions are refused.
- [x] Mods are folders of asset files that the game compiles itself.
- [x] Keep one frozen sample mod per published schema and load it in a test.
- [ ] Convert older schema versions on load, starting with the first incompatible change.
  A release that adds a version without its converter is not acceptable.
- [x] Freeze names and entry numbers. Mod API 1 is public since release 1.3.0, and tests compare
  [1,426 published names](../asset_pack.md#compatibility-rules).
- [x] Cache the compiled pack, keyed by program, ROM and mod files: 0.2 s instead of 5 s.
  [Rules](../asset_pack.md).

Mod handling:

- [x] `mods/<id>/mod.toml`: ID, version, base, dependencies. Schema versions stay in each file.
- [x] Layered builds: fixed order, field-by-field merge. [Use](../modding.md#use-several-mods).
- [x] Two mods that change the same value: the later one wins and the conflict is printed.
- [x] Enable and disable from the menu, **System > Mods**; changes apply on restart.
  [Use](../modding.md#use-several-mods).
- [x] Separate save with mods; the base `.sav` is never written. Snapshots already belong to one pack.
- [x] Merge two mods that redraw different frames of one sprite sheet, as font letters and map squares already do.
- [x] Choose the load order from the menu.
- [x] Debug copies carry the active pack, input recordings name it, and a replay with another one is refused.
- [x] Mod API level declared by the game and by each mod. [Rules](../modding.md#mod-api-level).
- [x] Areas and shared values of each mod, shown before it is turned on.
- [x] Install from a link, keep it, look for updates at startup, go back one version, open the folder.
  [Use](../modding.md#install-mods).
- [x] Install, update and the folder button under Wine, with a stand-in for `curl.exe`.
- [x] Profiles with their own save, a copy before a save loses a mod, and a start without mods after a failed one.
- [x] Remove a mod or bring back its previous version from the menu.
- [x] Show conflicts value by value in the menu, and what a mod is before it is installed.
- [x] `requires` with exact versions and ranges, and a link to install the missing mod. Updates that another mod
  does not accept are held back. [Rules](../modding.md#need-another-mod).
- [ ] Track ownership of new asset IDs and resolve references through mod dependencies.
  [Checklist and verified cases](MOD_ID_CHECKLIST.md).
- [x] Complete `mod.toml` required, with strict IDs and versions, before the first public mods.
- [x] Names instead of fixed numbers for new songs, samples and effects. [Use](../modding.md#new-songs-sounds-and-effects).
- [x] `recomp mods new`.
- [x] Schemas for editors, with `recomp assets schemas`. [Use](../modding.md#make-a-mod).
- [x] Updates show the notes of the author before they are installed, and never delete changes of the player.
- [x] Options that a mod offers to the player. [Use](../modding.md#let-the-player-choose).
- [x] Choose the winner of a single conflict, not only the load order. [Use](../modding.md#see-what-mods-change).
- [x] A catalogue of mods: [page](https://dragonautmk.github.io/ffta-mods/) and [repository](https://github.com/DragonautMk/ffta-mods). Authors add a link or a `.zip`
  with one form. Not tried yet: a `.zip` dropped in the form by a person.
- [x] Two mods with the same number for a new instrument: the later one is moved, in its MIDI files too, because these cannot hold names.
  The sets of the sounds keep the old rule. [Use](../modding.md#new-songs-sounds-and-effects).
- [ ] Real `curl.exe` and the mods page on Windows.
- [ ] Comparison profiles with mods.
- [x] Bad mods: skip the whole mod and those that need it, and say why. The others still load, so no
  older pack is needed.
- [x] [Author guide](../modding.md) with examples that contain no extracted game data. Keep its
  tested and untested lists current.
- [ ] Optional example: restore documented [unused content](../rom_data_cut_content.md).

## AP-8. Native systems that use the new formats directly

Here the GBA limits go away. Choose each one when its assets exist.

- [ ] Text drawing: proportional layout, any Unicode font, no line-length limit.
- [ ] Audio: play replacement recordings instead of rebuilt MP2K data.
- [x] Graphics: draw higher-resolution replacements ([HD pictures](../asset_pack.md#hd-pictures), mod API 3).
  - [x] Tile sources per pixel in the PPU, `hd/` pictures keyed by colors, atlas in the window shader and in `runc` frames;
        seen in a Linux window with a 4x portrait.
  - [x] Sprites and portraits of the panels moved to the edges by the wide screen, in the window.
  - [x] Blended or faded pixels, with the same fade or blend applied to the HD picture.
  - [x] Blends of two HD pictures (seen on the world map) and see-through panels over the HD world, the battle statistics panel included.
  - [x] Rows added by the battle zoom, on the serial and the parallel (Android) path.
  - [x] Window frames of moved panels, with their lengthened backing and fades or blends (letters cannot be matched).
  - [x] Affine layers: sprites and backgrounds name the texel they sample (detail inside a texel not transformed).
  - [x] `recomp assets hd-template`: every picture by category with a `.native.png` for each known set of colors.
  - [x] Direct HD replacement by ID for supported EUR dialogue portraits.
  - [x] Direct HD replacement by sheet ID for EUR sprites uploaded through original OBJ DMA.
  - [x] Direct HD replacement by ID for static EUR battle and world map layers.
  - [x] [Wide HD world map](../asset_pack.md#extend-the-hd-world-map-for-wider-displays) with aspect-aware variants and direct land anchoring.
  - [x] Direct HD replacement by ID for distinct EUR animation pictures and for the Bervenia Palace and Ambervale world map patches.
  - [x] Track sprite sheet IDs through unambiguous partial DMA, EWRAM staging, and emulated BIOS `CpuSet` and `CpuFastSet` copies.
  - [x] Identify supported map and sprite IDs by screen position on the original EUR game using the extracted dataset, before a replacement pack is installed.
  - [ ] Resolve animated pictures with indistinguishable or relocated uploads, and sprite uploads through the guest BIOS or other untraced copy routines.
  - [x] Every interface palette in each Color Mode, party-list copies and dim rows, effects, map animations.
  - [x] CPU scaling fallback for the world and moved UI; composition tests and a software window with a synthetic pack passed under Wine.
  - [x] OpenGL atlas and grid preserve HD pictures; Wine window with grid off and at full strength, and HD UI readback on Vulkan and OpenGL.
  - [x] Measure representative per-frame CPU cost with and without a synthetic HD pack under Wine; see the [scope and results](../asset_pack.md#hd-pictures).
  - [x] Windows binaries: GPU and software window checks under Wine, the validation accepted for this phase.
- [ ] Follow-up: validate HD packs and performance on native Windows hardware.
- [ ] Measure before and after, when the user asks for performance work.
