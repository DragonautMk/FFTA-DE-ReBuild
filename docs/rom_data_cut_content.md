# Enemy-only and unused content (EUR)

This page lists game content of the EUR ROM that the player cannot use and that
the project's save states do not reach. It began as a list of cut content; a
later read of the encounter tables showed that the judge and official jobs are
enemies of Cid's late missions. Each entry says where the content appears, how
it was tested and what breaks. Tests used RAM and ROM pokes in the private
`ffta_unit_probe` only; nothing here changes the ROM, saves or runtime. The
evidence and addresses are in
[Active laws and the judge abilities](rom_data_gameplay.md#active-laws-and-the-judge-abilities-eur);
this page is the summary for a later optional bonus feature.

## Summary

| Content | Where it appears | Player can use it | Works on a player unit when forced |
|---|---|---|---|
| Jobs 112–114 "Judge" | Enemies in missions 390, 393, 396 | No | Yes, except Palaistra on Cid's sprite |
| Command 0x48 "Judgement" | Command of jobs 112–114 | No | Yes |
| Ability 343 Judge Sword | Judgement command | No | Yes |
| Ability 344 Yellow Card | Judgement command | No | Yes |
| Ability 345 Palaistra | Judgement command | No | On a Bangaa; stalls on Cid's sprite |
| Job 77 "Official" | Secondary job of leaders in missions 388, 389, 391, 392, 394, 395 | No | Yes |
| Command 0x49 "Blank Card" | Command of job 77 | No | Yes |
| Ability 346 Blank Card | Blank Card command | No | Yes |
| Laws 26–29 ("xxxx" in English) | Never drawn, no card bits | No | Can never be broken: they test ability property bits 1–4, which no ability has |
| Laws 31 "Full HP", 32 "HP ≥ 1/2" | Never drawn, no card bits | No | Broken at a full-HP unit's first turn; the judgement scene then hangs because this unfinished path never prepares the judge (no fix yet) |
| Laws 51–60, 77–81 (weapon, damage, healing, "Dmg2" race laws) | Never drawn, no card bits | No | Laws 56 and 77 work when forced (cards given); under 57 the AI avoids small heals; 59 allows a 32-HP heal |
| Law 85 "(not used)" | Never drawn, no card bits | No | Works: allows only the Morph command; the enemy AI stops attacking |
| Jobs 80–82, 85 (no name, no command) | No encounter template | No | Not tested |
| Missions 27, 70, 115, 122, 374–376, 397–511 | Mission name "dummy" | Not observed | Not tested (census below) |
| 70 instrument records and 8 PCM samples in the four tone banks | No song or sound effect selects them | Not heard in play | Yes: forcing the program byte plays them (below) |
| Sound-driver extended-command slots 0–7, 10, 11 (`audio.m4a-extended-dispatch`, `370d38`) | Every extended command (`CD`) in the 1,610 tracks uses selector 8 or 9 | No | Not tested |

The player cannot get these jobs: no code assigns them to a party unit, and
the party screen's Change Jobs entry works only for races 1–5 (`08077748` tests
the race byte), so no flag can unlock it for race 23. None of the 302 EUR battle states comes from missions
373–396; the enemy use was found in the tables and then seen in injected
battles of missions 382, 388, 390 and 396 (below).

## Where the jobs appear

The enemy templates (48 bytes from `086EA048`) are grouped by 442 encounter
headers at `0870C8CC` (40 bytes; `+0x00` unit count, `+0x04` template
pointer). A mission record (`08713B3C`, 70 bytes) names an event row with byte
`+0x45`; the event row (`0871C760`, 12 bytes) names the header with halfword
`+2`. Live check: the IN-08 engagement had header 272, whose four templates are
the four enemies in that battle.

| Mission (text selector 5) | Header | Units of note |
|---|---|---|
| 382 Cleanup Time | 442 | Cid as Judgemaster (job 115, unit type 94, name 2:6), flags `0x2000` as Babus in 379 With Babus |
| 388 No Arms Rule, 389 Kissing Rule, 391 No Full HP, 392 No Literacy, 394 No Answers, 395 No Jumping | 430, 432–434, 436, 437 | Leader with secondary job 77 and title override 122 "Official" |
| 390 Immunity Pass | 431 | Leader: Mike (name 2:106), Judge, job 112, unit type 91 |
| 393 Favoritism | 435 | Leader: Reinhold (name 2:105), Judge, job 113, unit type 92 |
| 396 Decision Time | 438 | Three Judges: jobs 114, 112, 113, unit types 90, 91, 92, no name field |

Template byte `+0x2D` is stored at unit `+0x100`; `080CCC48` returns it instead
of the job name, so the leaders show the title "Official". Their secondary job
77 gives them the Blank Card command, which rerolls the laws (below).

**Injected battles** (2026-12-10). No save reaches these missions, so their
encounters were forced from a world-map state by setting the engagement's
header argument (setter `08009CF0`), then left to the enemy AI. Results:

- Header 438 (396): the Judges used Judge Sword (343), Yellow Card (344, Cid
  got the card) and Palaistra (345, Cid 540 → 357 HP) and the battle went on.
- Header 431 (390): the Judge (job 112) used Palaistra (Cid 540 → 143 HP).
- Header 442 (382): Cid (name 2:6) is built as a Judgemaster on the player's
  side, a guest: his `+0x28` is `0x2001`, without the AI-side bit `0x8000` that
  the five enemies have (`0xC001`, `0x8001`). He used Judge Sword (339).
- Header 430 (388): the Official leader carries secondary command 0x49; the AI
  evaluated Blank Card but did not use it in about 12,500 frames.
- Headers 432–437 (389, 391–395): in 434 (392 No Literacy) the Official used
  **Blank Card** ("The laws have changed!", laws 2, 47, 17 → 73, 61, 3); in the
  other four Official battles it was evaluated but not used. In 435 (393)
  Reinhold, the Judge 113 leader, used Palaistra.

Details and evidence are in
[rom_data_gameplay.md](rom_data_gameplay.md#active-laws-and-the-judge-abilities-eur).

## The Judge jobs (112–114) and the Judgement command

- **Rows.** Job table `0x6E5464` (52-byte records). Jobs 112–114 are named
  "Judge" (job-name text 69), race 23, kind 1 (`+0x06`, the party value; the
  battle judges 104–107 have 2), index 1–3 in the race (`+0x02`), command
  `+0x10` (`a_ability_index` in `rom_data::metadata52`) = 0x48 (command table
  `086E6DBC` row 72: name text 177 "Judgement"), equipment set
  `+0x2D` = 2 (as Paladin and the Judgemaster), race-list range `+0x2E..+0x2F` =
  6–8, job requirement `+0x30` = 0. Their stat bytes `+0x17..+0x27` differ from
  each other and from the Judgemaster (job 115, the one Cid has: index 4,
  command 0x47 "Advanced Law", range 1–5).
- **Abilities.** Race 23's list (`086E0AFC`) holds 338–345; entries 6–8 are
  343 Judge Sword, 344 Yellow Card (20 MP) and 345 Palaistra.
- **Equipment.** The equip-flag routine `080CE5F0` accepts shields only for jobs
  2, 3, 13, 27, 28, 37, 83 and 112–115; jobs 112 and 115 both pass, the battle
  judge 104 does not.
- **Party screen.** With the job bytes set, the unit screen shows the title
  "Judge"; stats are stored in the unit and do not change.

## Abilities 343–345

| Ability | Record (`08710E04`, 28 bytes) | Forced test with Cid |
|---|---|---|
| 343 Judge Sword ("Damage & steal JP!") | Same as 339 except the name id `+0x00` (0x21B, 0x217 in 339; both read "Judge Sword") and `+0x14` (0x152, 0x14E) | Damage, steals 2 judge points ("2 JP stolen!") |
| 344 Yellow Card ("Yellow-card a foe!") | Effect 0xCF, condition byte `+0x18` = 0x35 | Sets the yellow card (`+0x28` bit 0x40, `+0x103` = 1); condition 53 not read |
| 345 Palaistra ("All-direction damage!") | Matches 113 Wild Swing in effect, area and most flags; differs in `+0x00`, `+0x11` (0x32/0x72), `+0x14`, `+0x16`, `+0x19`, `+0x1A` | Damage, then Cid's action never ends |

**Palaistra's stall.** It depends on who performs the swing, not on the record:
Wild Swing put in Cid's list stalls the same way; Palaistra put in a Bangaa's
list (Safra) plays its swing and her turn continues. Changing 345's `+0x14`,
`+0x19` or `+0x1A` to Wild Swing's values did not help. Cid's character sprite
apparently lacks the all-direction swing motion. The enemy judges (unit types
90–92) have their own sprites and use Palaistra without a stall (injected
missions 390 and 396). A bonus that gives
Palaistra to Cid would have to avoid this or add the motion.

## Job 77 "Official" and Blank Card

- **Row.** Job 77, job-name text 122 "Official": Hume (race 1), kind 1, command
  `+0x10` = 0x49, equipment set 1 (as Soldier), range 141–141. Hume list entry
  141 (`086DFA1C`) is ability 346 Blank Card (AP 100).
- **Effect.** Blank Card targets every unit. Its effect `08137210` calls the
  battle-start law setup `0802ECC8` with `rand() % 20` instead of byte
  `02001F6B`; the setup rebuilds the laws at `02003C33..02003C3B` from the set
  records at `086E8994` chosen by `02001F6A`. It runs once per unit on the field
  and the last result stays. Observed: laws 2, 47, 17 became 1, 8, 42 and, in
  another run, 17, 24, 33; the banner reads "The laws have changed!"
  (announcement condition 16).

## Enabling the content on a player unit

A unit's commands are stored in the unit, not derived from the job at display
time: primary `+0x35`, secondary `+0x36`. A real job change copies the job
row's `+0x10` into `+0x35` (`080CC61C`). To give a unit one of these jobs, set,
before the battle starts:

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

These rows exist. Template uses below come from a static scan of the 48-byte
encounter templates (`+0x01` job, `+0x02` secondary job); only the laws were
run in battle:

- Jobs 74–76: empty rows (race 0).
- Jobs 78 and 79: no name and no command; they appear only in the story-cast
  encounter headers 369–373 (job 78 once seen on a 10-HP level-1 placeholder
  unit). Job 103 is a second "Judgemaster" row (name 68), used for Cid in the
  story casts 368–380. Headers 368–380 have no event row and are not reached
  through the mission tables read so far.
- Jobs 80, 81, 82 and 85: no name, no command, redirect marker FF at `+0x05`
  (races 1, 4, 5, 4). No encounter template uses them.
- Jobs 87, 89, 102: no name, with commands 0x42, 0x44, 0x46. They are the
  **secondary jobs of the three totema-related leaders**, not cut content:
  Babus/Biskmatar's 0x42 ("Flair") in headers 50, 54, 58, 165, 428, 429;
  Li-grim's 0x44 ("Wicca") in 60, 165, 332–336; the Totema's 0x46
  ("Magestorm") in 36, 42, 51, 59, 60, 164. The primary rows are 86 Biskmatar,
  88 Li-grim and 97–101 Totema (commands 0x41, 0x43, 0x45).
- Jobs 90–96: story roles without commands (New Kid, Librarian, Class Head,
  PE Head, D.J., Nurse, Custodian), in header 30 (mission 1's school scene) and
  the story casts 370/371. Jobs 109–111 (Box, Statue, Sphere) are map objects
  in headers 277, 318/323 and 305.
- Laws 26–29, 31 and 32 show "dummy" on the Italian Laws panel.
- **Missions named "dummy"** (text selector 5, static census 2026-12-10): 27, 70,
  115, 122, 374–376 and 397–511.
  - 374–376 follow the three letters 371–373 (Ezel's, Ritz's, Cid's Letter) with
    the same behavior code 2 but icon group 0 instead of 3. Their event rows
    155–157 all name encounter header 170, five generic units (jobs 5, 13, 33,
    21, 2), while the letters' rows 152–154 name headers 427–429.
  - 70, 115 and 122 have event rows 70, 115 and 122, which name header 174: one
    unit of job 2, also used by event rows 27 and 225. Mission 27 has no event
    row.
  - 397–406 and 497–507 hold partial records (397–406: behavior 4 with
    requirement bytes; 497–507: mostly reward or threshold bytes) and no event
    row; the other 94 records from 407 to 511 are empty apart from their id.
  These look like reserved or placeholder slots rather than finished missions;
  none was started.
- **Unused laws, tested by forcing them** (2026-12-10). The violation matcher
  treats law kind 3 (26–29) as "ability has property bit 1–4", which no ability
  sets, so they never trigger. Kind 5 (31 "Full HP", 32 "HP ≥ 1/2") is checked once
  per turn by `0813929C`: a unit at 100 % or 50 % HP or more breaks it, and in two
  battles the judgement scene that follows never finished, because a walk step
  in the scene moves in a direction that cannot reach its target (judge sprite on the
  blue backdrop, input ignored). Only kind 5 can produce a violation in that
  per-turn pass, so this judgement path is dead in retail, which fits an
  unfinished feature. Law 85, named "(not used)", is an allow list
  with only command 0x1E, the Morpher's Morph; forced, it works and the enemy AI
  avoids every other action. Laws 51–60 and 77–81 have real names but are never
  drawn and carry no card bits; the only stores into the active list (battle
  start, Blank Card, law cards, compaction) cannot produce them, so they are
  unreachable in retail. Forced into the list, law 56 (damage over 100) and
  law 77 ("Dmg2: Human") gave real cards to the attacker; law 57 (a healing
  threshold) saw no healing and gave none. In a battle with an enemy White
  Mage, law 59 ("Heal > 50") allowed a 32-HP heal without a card, while under
  law 57 ("Heal < 50") the AI never healed. Details:
  [rom_data_gameplay.md](rom_data_gameplay.md#active-laws-and-the-judge-abilities-eur).

## Unused instruments and samples

The four MP2K tone banks (`14d9fc`, `14df78`, `14e578`, `14eb6c`, 12-byte
records) hold 70 records that no song or sound-effect sequence selects with
its VOICE command (`081483e4`). The runtime publishes them, with the
note-map bytes for notes no sequence plays, the unused samples and six CGB
waves, as `audio.physical-tone-banks` ([E611](rom_data_audio.md)).

- 29 records are placeholders: type 01 (square wave) with an empty pointer
  (0, 1 or 2) and the default envelope `00000f00`. Seven more are CGB wave
  instruments (type 03), two are noise instruments (type 02), one is a
  key-split map (type 40) and one a rhythm map (type 80).
- 30 records are DirectSound (type 00) instruments. Eight samples are used
  only by these records:

| Sample | Used by (bank, record) | Rate | Length | Loop |
|---|---|---:|---:|---|
| `193f4c` | 0, 42 | 8,000 Hz | 0.34 s | from sample 1,463 |
| `1cf35c` | 0, 62 | 15,768 Hz | 0.21 s | from 1,862 |
| `1dbc10` | 0, 68 | 48,000 Hz | 0.16 s | one-shot |
| `1ecca8` | 0, 75 | 26,519 Hz | 0.76 s | from 12,860 |
| `1f1b9c` | 0, 81 and 91 | 7,108 Hz | 1.47 s | from 5,237 |
| `227e2c` | 1, 27 | 11,025 Hz | 0.49 s | one-shot |
| `23ae20` | 1, 57 | 10,000 Hz | 0.12 s | one-shot |
| `275620` | 1, 101 | 5,512 Hz | 0.90 s | one-shot |

**Forced playback.** From power-on (A at frame 200) the first music selects
bank-0 instruments between frames 400 and 600. With the program byte
replaced in `r3` at `081483ee` (probe `--set-reg 81483ee:3:N`), the song
plays with record N: records 42, 62, 68, 75 and 81 sound, and the runtime
reads their samples from the extracted file. The bank-1 records need a
sequence that uses bank 1; not tried. A sample can be listened to by
writing its signed 8-bit data (after the 16-byte header) as a WAV at the
listed rate; such exports are game data and stay out of the repository.

## Unused sound-driver extended commands

The sound driver's extended-command dispatcher at `08149e8a` reads a selector
byte and calls the callback at `08370d38 + 4*selector`. The extracted sequence
model holds 105,253 instructions in 1,610 tracks; only four are extended
commands, at `36696e`, `366971`, `3669d2` and `3669d5`, and they use selectors
8 and 9 (owned by the sequence resource). Slots 0–7, 10 and 11 are never
selected by game data: they look like the driver library's default table
rather than game content, and ordinary play cannot read them.

## Dormant fields and flags

Code paths that work but that no retail data uses (EUR checks, 2026-12-10):

- **Mission `+0x3D`, excluded dispatch item**: the dispatch rating returns 0 when
  it matches a dispatch item, but all 512 records hold 0
  ([dispatch rating](rom_data_gameplay.md#mission-dispatch-rating-eur)).
- **Mission `+0x42` bit 1, second law-card reward hidden**: no record sets it
  (bit 0 is set in 11, and `+0x41` bits 6–7 in 35); the reference shows its
  `????` branch works when injected (USA).
- **Unit `+0xED` bit 6**: excludes the unit from CT charging and targeting, but no
  retail code calls its setter; bits 5 and 7 are also unnamed
  ([status flags](rom_data_gameplay.md#status-flags-and-their-accessors-eur)).
- **Ability `+0x10` bits 1–4**: set in no ability; only laws 26–29 test them.

## Open questions

- How to make laws 31 and 32 work. Ordinary violations make the judge the
  current unit (`ctx+0x08` = `ctx+0x40`) and run turn states 0x4D/0x4E, which
  rebuild the judge's movement map, before the scene; the dead law 31/32 branch
  queues the scene directly. Reproducing that preparation is the likely fix, not
  yet tested; passing the judge to the map rebuild call alone was not enough. The hang is explained: the path
  builder walks back to the origin of a shared movement map; ordinary violations
  rebuild that map for the judge just before their scene, while the dead law 31/32
  path checks the law before the next unit's turn and then rebuilds the map for
  the violator, so the judge is sent along a path that starts at the violator's
  tile and can never finish
  ([details](rom_data_gameplay.md#active-laws-and-the-judge-abilities-eur)).
