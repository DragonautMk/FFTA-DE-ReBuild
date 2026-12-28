# FFTA2 tools

Tools that take content from **your own copy** of Final Fantasy Tactics A2 (Nintendo DS) and bring it to
DE-ReBuild. The repository holds only the tools: what they read from a ROM stays on your computer
(`raw/` and `converted/` are ignored by Git), and mods made with them can ask players to read their own ROM
instead of shipping FFTA2's pictures.

| Tool | Does | Status |
|---|---|---|
| `read.py` | Reads the ROM into `raw/`: original sizes and colours, laid out like `recomp assets export` | Unit sprites, animations, portraits, battle maps |
| `viewer/index.html` | Shows `raw/`, `converted/` and FFTA exports side by side: sheets, palettes, animations, portraits | Sprites, portraits, maps |
| `convert.py` | Turns `raw/` into mod files within FFTA's limits, by a recipe | Unit sprites; portraits and maps planned |

Only the Python standard library is needed.

## Read the ROM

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

The schemas follow `ffta-sprites-1` and `ffta-animations-1` of DE-ReBuild where FFTA2 works the same, and
keep everything else so that nothing is lost:

- **Sprites.** The pixels keep their original numbers. With 32 colours these are 224 to 255 (0 is
  transparent), and `first_index` says so; `palettes[0]` is the one in the PNG, the others are FFTA2's
  versions for status effects. `pieces` are the rectangles the DS draws, `boxes` the part of each cell a
  frame uses.
- **Animations.** An action has `front` and `back`, mirrored for the other two directions as in FFTA, and
  `front_2`, `back_2` and so on for further layers. A step has `frame`, `time` in sixtieths of a second and
  `flip`. Fields not understood yet are named after their place in the 16-byte step (`x00`, `flags`, `x04`,
  `x08`, `x0a`, `x0c`, `x0e`); a missing one is 0. Action numbers are FFTA2's, not FFTA's.
- **Portraits.** FFTA2 keeps a face as a packed texture plus rectangles that put it together; the PNG is
  the face put together, and `pieces` keep the `source` and `target` rectangles (`x`, `y` up from the
  bottom, width, height). Most faces use more than 200 of their 256 colours, where FFTA allows 47.
- **Maps.** The picture is put together from `pieces` (`target` and `source` rectangles); pieces marked `fx`
  are left out. A piece stands on a `panel` (`x`, `y`) at a `height`, mostly the panel's own (walls and
  cliffs belong to a lower one); pieces without a panel are drawn over everything. The file is one list
  for the whole map from front to back, by depth (`x + y`) and then by group (checked on all 89 maps), so
  the picture is drawn in reverse. A `group` (byte 6) gathers pieces that the game can switch or animate:
  on Adventurer's Rest the stone wells and boulders are such groups, the ground is one large group. `b50`
  is the same for all pieces of a group; what it means is not known. Two groups that cover exactly the
  same rectangles are `alternatives` (on 8 maps): the game shows one of them, here the wells, so the
  picture leaves the other out. The higher group is taken as shown, which is only checked on Adventurer's
  Rest; `ANIM` holds no start state for them, so it is likely set by the battle's script. `animations`
  (the `ANIM` section, on 45 maps) list per group its `kind` (3 loops by itself, such as water or cheering
  spectators; 1 is played by events, such as a door opening), the number of `frames`, `ticks` per frame
  (taken as 1/60 s) and per piece its texture spot in each frame; `b04` differs between neighbouring
  spectators and is likely a start offset. The picture shows frame 1.
  `alpha` below 31 is a half-transparent piece. `heights` are written like in `ffta-maps-1`, `-` where there is no
  panel: they are byte 0 of the 12-byte panels. Byte 1 is one less on 603 panels (slopes or steps), byte 7
  is 128 where there is no panel; the other bytes are kept as `panel_bytes` until they are understood. As in
  FFTA, a panel is a 32x16 rhombus and a height step is 8 pixels; the top corner of panel `x`, `y` at
  height `h` is at `(512 + 16(x - y), 256 - 8h + 8(x + y))` in map coordinates, where `position` is the
  picture's top left: the pieces of each panel start there. Map numbers are the game's (`3006` is Adventurer's Rest).

Some numbers to start with: unit sprite `0065` is Vaan, `0066` Penelo; portrait `0215` is Vaan, `0216` Penelo.

## Convert it

```bash
python3 tools/ffta2/convert.py tools/ffta2/recipes/vaan.json --ffta path/to/export
```

`--ffta` is the folder that `recomp assets export` wrote. A **recipe** (`recipes/*.json`, schema
`ffta2-recipe-1`) holds only numbers, no pictures: which FFTA2 unit sprite (`source`, `source_palette`) draws
which FFTA sprite (`target`), and how. The FFTA sprite keeps its sheet layout and its animations, with their
timing and the signals the battle waits for; only its frames are drawn again:

| Field | Meaning |
|---|---|
| `target_palette` | The FFTA palette the colours are matched to, such as `units/blue` |
| `colors` | FFTA2 palette index -> FFTA index, in named groups (hair, skin, ...). Indices the recipe leaves out take the nearest colour, and the report lists them |
| `outline` | Pixels of these FFTA indices at the edge of the drawing become `to`: FFTA outlines units in black |
| `frames` | FFTA frame -> FFTA2 frame, or `{"frame", "dx", "dy", "flip", "rotate", "shadow"}`; `{"original": true}` keeps the FFTA frame (a weapon drawn in the sheet), `{"same_as": N}` copies a frame |
| `columns` | Moves a drawing by up to 3 pixels so it covers no more than this many columns of 8 pixels, and warns otherwise |

Each FFTA2 frame is placed with its feet where the FFTA frame has them; frames with a drawn shadow get the
shadow of FFTA frame `shadow_frame` (0). `rotate` (90, 180 or 270, counter-clockwise) makes lying poses,
which FFTA2 does not have. The result goes to `converted/<recipe>/`: `graphics/sprites/NNNN.png` is what a mod
needs; `data/` holds copies of the FFTA files so that the viewer can show the new sheet with its animations
and in each unit palette, and `report.json` lists the frames, guessed colours and warnings.

`recipes/vaan.json` draws Vaan (`0065`) into Llednar's sheet (`0055`), which the Sky Pirate job shows. It
gives the same sheet, pixel for pixel, as the hand-made one of the Sky Pirate Vaan mod, which was tested in
the game.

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
- **Kind** switches to portraits or maps. Maps are shown whole, as wide as the pane (**Zoom** `fit`), with
  their heights on the picture; **Grid at** moves the grid.
- FFTA2 maps are drawn from their pieces, which split into FFTA's two layers: a piece goes to the **front
  layer** if it would cover a unit standing on a panel behind it. **Show** draws one layer, **Colour** marks
  the front layer, the depth of the panels or the groups, and a click moves a piece to the other layer.
  **Groups** switch objects on and off; of two alternatives (marked "or"), the hidden one starts unticked.
  **Animate** plays the groups that loop by themselves, or also those that events play (doors).
- Portraits: **FFTA frame** draws the 64x104 box that FFTA's faces must fit in,
  at the bottom right as the game places them; FFTA's portraits can be shown in each of their palettes.

`index.html?left=URL&right=URL&sprite=0065&action=01&view=back&palette=1&t=8&kind=portraits` (each also as `left_…` or `right_…`) opens folders by address; with `right` the two are side by side. Browsers allow this
through a local web server, or for `file://` addresses when started with `--allow-file-access-from-files`.

## To do

- **Converter** (`convert.py`): propose `frames` from a table of FFTA actions -> FFTA2 actions (FFTA2's own
  action numbers are not named yet), the water sheet (FFTA units have a second sprite in water; Vaan's FFTA2
  sheet has no frames in water), then portraits
  (47 colours, 64x104, facing the other way) and maps (two layers, 638 squares, 6 palettes, ground types).
- **Panel bytes in the viewer**, to find out what the unknown ones mean:
  - a selector that shows one panel byte (b01 to b09) on the map and in the table instead of the height;
  - a bit mode for the bytes that look like flags (b02, b04, b08, b09): panels where one chosen bit is set;
  - b08 and b09 drawn as lines on the sides of the panel, in case they are walls or edges per direction;
  - all 12 bytes of the panel under the mouse;
  - FFTA's `ground` in the same selector, to compare with FFTA2's b06 on maps that exist in both games, such as
    Adventurer's Rest.
- **Layers:** keep the pieces moved by hand, and pass the two layers to the converter.
- **Events:** which groups a battle shows at the start and when doors open is likely in the battle and event
  scripts, which are not read yet.
- **Not read yet:** texts, game data (jobs, abilities, items), events, music; the map sections TEX, PLTT, BACK
  and CLIP and the FX pieces.

## Credits

The ROM layouts (archive, unit sprites) follow Rurusachi's
[FFTA2 Editor](https://github.com/Rurusachi/ffta2-editor) (MIT). Final Fantasy Tactics A2 and its content
belong to Square Enix.
