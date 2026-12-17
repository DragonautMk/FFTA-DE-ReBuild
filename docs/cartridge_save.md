# The cartridge save

How the game keeps its progress in the 64 KiB `.sav` file. The USA and European games use the same layout. It was
read in the European code (look for a save `0813EF24`, write `0813F3B0`, load `0813F6A0`, checksum `0813EEE4`) and
checked on 62 records of 33 real saves of both. The optional [Godot version](../godot/README.md) reads it with
[cartridge.rs](../godot/engine/src/cartridge.rs) and [save.rs](../godot/engine/src/save.rs).

## Records

The file has 16 sectors of 4 KiB, used in turn. A record takes four sectors, not always consecutive. Its first one
starts with a header. An older record of the same kind can remain, so the newest intact one counts.

| Offset | Content |
|---|---|
| `0x00` | `FFTEX000` |
| `0x08` | u32, number of the save; it grows at each save |
| `0x0C` | u32, usual CRC-32 of the content, computed with bytes `0x0C–0x0F` and `0x12–0x16` at zero |
| `0x10` | Kind: 0 File 1, 1 File 2, 2 save made during a battle |
| `0x12` | Four bytes: the sectors of the record, in order |
| `0x30` | u32, play time for the list of files: hours in 10 bits, then minutes in 6 bits |

The content, header included, is a copy of the work memory from `02000000`: `0x2FC4` bytes for File 1 and File 2,
`0x3CA8` for a battle.

## Progress

| Offset | Content |
|---|---|
| `0x0080` | 24 units of `0x108` bytes |
| `0x1940` | 375 items of 4 bytes: u16 item, owned, of which equipped |
| `0x1F1C` | Name of the main character, 20 bytes |
| `0x1F64` | u32 gil |
| `0x1F6C` | u16 battles |
| `0x1F70` | Event flags, one bit each. Mission *n* is cleared when flag `0x2FF` + *n* is set |
| `0x21A0` | Clan name |
| `0x21B4` | Clan level and points, then two bytes for each skill: combat, magic, smithing, craft, appraise, gather, negotiate, track |
| `0x21C6` | Clan title |
| `0x21C8` | 64 missions of the board, 16 bytes each: mission in 10 bits, state in bits 2–4 of byte 2, days in byte 3 |
| `0x2B08` | 64 mission items of 4 bytes |
| `0x2E64` | Law cards, 20 bytes |
| `0x2FBA` | Month, day |
| `0x2FBC` | Play time: u16 hours, minutes, seconds |

A unit:

| Offset | Content |
|---|---|
| `+0x00` | u16, entry of its name. Byte `+0x106` tells the list: 0 first names, 1 story names, 2 the name typed by the player |
| `+0x04` | Character, base job, race, job, second job, level, experience: a byte each |
| `+0x18` | u16 HP, maximum HP, MP, maximum MP, attack, defense, magic power, magic resistance |
| `+0x28` | Flags: bit 0 present, bit 2 away from the clan |
| `+0x2A` | Five u16 items |
| `+0x34` | Number of abilities in its list |
| `+0x3A` | Reaction, support and combo ability: rows of the list of its race |
| `+0x40` | One byte for each ability of its race: bit 7 mastered, the others the AP gained, in tens |
| `+0xD2` | Speed |
| `+0xD6` | Judge points |
| `+0xF1` | Enemies defeated, times defeated |

Text is in pairs `80 glyph` or `81 glyph`, with `40 73` for a space. `A` is glyph `B0`, `a` is `CA`, `0` is `A6`.

## Not known

Header bytes `0x2F` and `0x36`, the options at `0x60–0x7F`, where the regions of the map are, and the fields that
only a battle uses. The converter keeps the whole original content, so nothing of it is lost.
