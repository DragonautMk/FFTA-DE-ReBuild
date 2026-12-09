# Cut and unused content (EUR)

This page lists game content that the EUR ROM contains but ordinary play never
reaches, found while decoding laws, cards and the judge abilities. Each entry
says what exists, how it was reached in tests and what breaks. The tests used
RAM and ROM pokes in the private `ffta_unit_probe` only; nothing here changes
the ROM, saves or runtime. The evidence and addresses are in
[Active laws and the judge abilities](rom_data_gameplay.md#active-laws-and-the-judge-abilities-eur);
this page is the summary for a later optional bonus feature.

## Summary

| Content | In the ROM | Reachable in play | Works when forced |
|---|---|---|---|
| Jobs 112–114 "Judge" | Party-kind job rows, race 23, own stats | No | Yes, except Palaistra on the judge sprite |
| Command 0x48 "Judgement" | Command of jobs 112–114 | No | Yes |
| Ability 343 Judge Sword | Second "Judge Sword", nearly a copy of 339 | No | Yes |
| Ability 344 Yellow Card | Gives a yellow card | No | Yes |
| Ability 345 Palaistra | All-direction swing, like Wild Swing | No | On a Bangaa; stalls on the judge sprite |
| Job 77 "Official" | Hume party-kind row | No | Yes |
| Command 0x49 "Blank Card" | Command of job 77 | No | Yes |
| Ability 346 Blank Card | Rerolls the active laws | No | Yes |
| Laws 26–29, 31, 32 | Records named "dummy" on the Laws panel | Not observed | Not tested |

"Not reachable" means: no code found that assigns these jobs or commands, no
unit has them in the 302 EUR battle states, and the party screen's Change Jobs
entry is disabled for race 23. An unlock flag was not searched for.

## The Judge jobs (112–114) and the Judgement command

- **Rows.** Job table `0x6E5464` (52-byte records). Jobs 112–114 are named
  "Judge" (job-name text 69), race 23, kind 1 (`+0x06`, the party value; the
  battle judges 104–107 have 2), index 1–3 in the race (`+0x02`), command
  `+0x10` (`a_ability_index` in `rom_data::metadata52`) = 0x48, equipment set
  `+0x2D` = 2 (as Paladin and the Judgemaster), race-list range `+0x2E..+0x2F` =
  6–8, job requirement `+0x30` = 0. Their stat bytes
  `+0x17..+0x27` differ from each other and from the Judgemaster (job 115, the
  one Cid has: index 4, command 0x47 "Advanced Law", range 1–5).
- **Abilities.** Race 23's list (`086E0AFC`) holds 338–345; entries 6–8 are
  343 Judge Sword, 344 Yellow Card (20 MP) and 345 Palaistra.
- **Equipment.** The equip-flag routine `080CE5F0` accepts shields only for jobs
  2, 3, 13, 27, 28, 37, 83 and 112–115; jobs 112 and 115 both pass, the battle
  judge 104 does not. The Judge rows share the Judgemaster's shield rule.
- **Party screen.** With the job bytes set, the unit screen shows the title
  "Judge"; stats are stored in the unit and do not change.

## Abilities 343–345

| Ability | Record (`08710E04`, 28 bytes) | Forced test on Safra or Cid |
|---|---|---|
| 343 Judge Sword ("Damage & steal JP!") | Same as 339 except the name id `+0x00` (0x21B, 0x217 in 339; both read "Judge Sword") and `+0x14` (0x152, 0x14E) | Damage, steals 2 judge points ("2 JP stolen!") |
| 344 Yellow Card ("Yellow-card a foe!") | Effect 0xCF, condition byte `+0x18` = 0x35 | Sets the yellow card (`+0x28` bit 0x40, `+0x103` = 1); condition 53 not read |
| 345 Palaistra ("All-direction damage!") | Matches 113 Wild Swing in effect, area and most flags; differs in `+0x00`, `+0x11` (0x32/0x72), `+0x14`, `+0x16`, `+0x19`, `+0x1A` | Damage, then Cid's action never ends |

**Palaistra's stall.** It depends on who performs the swing, not on the record:
Wild Swing put in Cid's list stalls the same way; Palaistra put in a Bangaa's
list (Safra) plays its swing and her turn continues. Changing 345's `+0x14`,
`+0x19` or `+0x1A` to Wild Swing's values did not help. The judge sprite
apparently lacks the all-direction swing motion; a bonus would have to give
Palaistra to a race that has it or add the motion. The sprite data was not
read.

## Job 77 "Official" and Blank Card

- **Row.** Job 77, job-name text 122 "Official": Hume (race 1), kind 1, command
  `+0x10` = 0x49, equipment set 1 (as Soldier), range 141–141. Hume list entry 141 (`086DFA1C`) is ability 346
  Blank Card (AP 100). Job 78, without name or range, appeared once on a 10-HP
  level-1 placeholder unit; jobs 79–80 have no name either.
- **Effect.** Blank Card targets every unit. Its effect `08137210` calls the
  battle-start law setup `0802ECC8` with `rand() % 20` instead of byte
  `02001F6B`; the setup rebuilds the laws at `02003C33..02003C3B` from the set
  records at `086E8994` chosen by `02001F6A`. It runs once per unit on the field
  and the last result stays. Observed: laws 2, 47, 17 became 1, 8, 42 and, in
  another run, 17, 24, 33; the banner reads "The laws have changed!"
  (announcement condition 16).

## Enabling the content on a unit

A unit's commands are stored in the unit, not derived from the job at display
time: primary `+0x35`, secondary `+0x36`. A real job change copies the job
row's `+0x10` into `+0x35` (`080CC61C`). To give a unit a cut job, set, before
the battle starts:

| Unit byte | Judge | Official |
|---|---|---|
| `+0x05`, `+0x07` (jobs) | 0x70–0x72 | 0x4D |
| `+0x06` (race) | 0x17 | 0x01 |
| `+0x35` (primary command) | 0x48 | 0x49 |
| learned entries (`+0x40 + entry` = 0xE4) | 6, 7, 8 | 141 |

With these bytes on Cid (IN-08), the Action menu showed **Judgement** (Judge
Sword, Yellow Card, Palaistra) and **Blank Card** (Blank Card); with only the
job bytes changed it still showed Advanced Law. The unit's battle sprite
follows the character, not the job or race bytes, so Cid kept his sprite.

## Other unnamed or unused rows

These rows exist but were not tested; they may be cut content or support data
for story units:

- Jobs 74–76: empty rows (race 0). Jobs 78–82, 85: no name, no command.
- Jobs 87, 89, 102: no name, with commands 0x42, 0x44, 0x46 next to the named
  rows 86 Biskmatar, 88 Li-grim and 97–101 Totema (commands 0x41, 0x43, 0x45).
- Jobs 90–96: story roles without commands (New Kid, Librarian, Class Head,
  PE Head, D.J., Nurse, Custodian); 109–111: Box, Statue, Sphere.
- Laws 26–29, 31 and 32 show "dummy" on the Laws panel.

## Open questions

- Whether a flag or condition can enable Change Jobs for race 23.
- The table that maps command indexes to their names (the names were read on
  screen: 0x47 Advanced Law, 0x48 Judgement, 0x49 Blank Card).
- The missing motion in the judge sprite, read from the sprite data.
