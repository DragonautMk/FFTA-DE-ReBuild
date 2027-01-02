# Character race and job ID map

This is the organized reference for the EUR stock race, physical job and
ability-bank maps used by the character-race expansion work. It is a bounded
source map, not a complete consumer or original-code proof.

## Sources and identity boundaries

- Authenticated EUR ROM SHA-256:
  `8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632`.
- Physical job rows: `metadata52::SOURCE_OFFSET` at `0x6E5464`, 116 records
  of 52 bytes.
- Race ability table: `conditional_descriptor_banks::TABLE_ROOT` at
  `0x6DF4D4`, with bank source offsets and counts in
  `conditional_descriptor_banks::BANK_OFFSETS` and `BANK_COUNTS`.
- Internal race labels: `ability_assets::RACES`, aligned with the 23
  descriptor banks.
- English display labels: extracted EUR `text/en/strings/names.json`.
- Physical job row IDs are not canonical selector codes. The 2-byte selector
  table maps canonical codes to physical rows; a physical row and a canonical
  code must not be treated as interchangeable.

The stock ability-list labels are internal asset labels, not a claim that
every label is an official in-game race name.

## Race IDs

| IDs | Current category | Internal labels / notes |
| --- | --- | --- |
| 0 | Empty/invalid row value | Original empty job rows use race 0; this is not a playable category. |
| 1–5 | Existing playable races | `human`, `bangaa`, `nu_mou`, `viera`, `moogle`. |
| 6–22 | Existing monster categories | `goblin`, `jelly`, `bomb`, `drake`, `lamia`, `antlion`, `toughskin`, `tonberry`, `panther`, `malboro`, `floateye`, `undead`, `fairy`, `biskmatar`, `runeseeker`, `totema`, `li_grim`. |
| 23 | Special Judge category | `judge`; jobs 104–106 and 112–115 are in this category, but Change Jobs is disabled for race 23. |
| 24–25 | Added race slots | Mod API 20 uses these contiguous slots; they are not stock playable races. |
| 26–255 | Not mapped | Original stock code and tables do not yet establish a valid category or reserved range. |

Race 23 is not a sixth playable race: its category is used by Judge and
Judgemaster content, and the original Change Jobs gate accepts only races
1–5 plus the controlled added-race probe. Slots 24–25 are a mod-owned
extension contract, not evidence that the original ROM has two stock races.

## Ability property prototype

The EUR property getter at `080D07A4` uses a 16-bit ability ID and an 8-bit
selector. This ID is separate from the race-bank lesson row used by mastery.
The ability reader extension serves a contiguous set of authored IDs starting at decimal
`0512`, leaving raw successor indices after the 347 stock records available
to the original code. The original property switch reads the authored record
for an assigned ID and retains the original table address for other IDs.
Selector 9 returns the address of the record's inline effect bytes.

The exact EUR ROM has these Thumb PC-relative references to the original
table. Offsets in this table are ROM-relative. The prototype redirects the
associated address calculations for assigned IDs. The AI path also reuses
the table base at `0C67DC` for a second ability ID and resolves it separately.

| Reader group | Thumb load offsets |
|---|---|
| Text and display | `024526`, `0248AE`, `027E26`, `027ED0`, `0AAF56`, `0B9576` |
| Other menu and action consumers | `026B38`, `027F82`, `0281D0`, `0282E6`, `028B58`, `028C30` |
| AI and battle | `0C67CC`, `0C6BF2`, `137AB0`, `137DDA` |
| Central property getter | `0D07B6` |

The controlled prefix tests compare the original register and flag state
after each direct address calculation for unassigned IDs. For authored
IDs each prefix changes the resulting record address while preserving the
other registers. An original-action-menu replay exercised the Cure effect with
one authored ID. The mod schema exposes a bounded range for Cure variants
and resolves action lesson links through the selected dependency graph.
See [Create actions for added races](../modding.md#create-actions-for-added-races).

## Physical stock job rows

The table uses physical EUR `metadata52` row IDs 0–115. Rows 0–1 are empty.
The English `strings/names` entries are display labels from the extracted EUR
dataset; an unnamed row has no name entry.

| Race | Physical job IDs and English labels |
| --- | --- |
| 1 human | 2 Soldier, 3 Paladin, 4 Fighter, 5 Thief, 6 Ninja, 7 White Mage, 8 Black Mage, 9 Illusionist, 10 Blue Mage, 11 Archer, 12 Hunter |
| 2 bangaa | 13 Warrior, 14 Dragoon, 15 Defender, 16 Gladiator, 17 White Monk, 18 Bishop, 19 Templar |
| 3 nu_mou | 20 White Mage, 21 Black Mage, 22 Time Mage, 23 Illusionist, 24 Alchemist, 25 Beastmaster, 26 Morpher, 27 Sage |
| 4 viera | 28 Fencer, 29 Elementalist, 30 Red Mage, 31 White Mage, 32 Summoner, 33 Archer, 34 Assassin, 35 Sniper |
| 5 moogle | 36 Animist, 37 Mog Knight, 38 Gunner, 39 Thief, 40 Juggler, 41 Gadgeteer, 42 Black Mage, 43 Time Mage |

The first 42 actual jobs are 2–43. Each row has kind 1, which the original
party job metadata uses for player-facing job rows.

| Race/category | Physical job IDs and English labels |
| --- | --- |
| 6 goblin | 44 Goblin, 45 Red Cap |
| 7 jelly | 46 Jelly, 47 Ice Flan, 48 Cream |
| 8 bomb | 49 Bomb, 50 Grenade |
| 9 drake | 51 Icedrake, 52 Firewyrm, 53 Thundrake |
| 10 lamia | 54 Lamia, 55 Lilith |
| 11 antlion | 56 Antlion, 57 Jawbreaker |
| 12 toughskin | 58 Toughskin, 59 Blade Biter |
| 13 tonberry | 60 Tonberry, 61 Masterberry |
| 14 panther | 62 Red Panther, 63 Coeurl |
| 15 malboro | 64 Malboro, 65 Big Malboro |
| 16 floateye | 66 Floateye, 67 Ahriman |
| 17 undead | 68 Zombie, 69 Vampire |
| 18 fairy | 70 Sprite, 71 Titania |
| 19 biskmatar | 86 Biskmatar; 87 unnamed |
| 20 runeseeker | 83 Runeseeker, 84 Hermetic |
| 21 totema | 97–101 Totema, 102 unnamed |
| 22 li_grim | 88 Li-grim, 89 unnamed; 108 Battle Queen |
| 23 judge | 104–105 Judge, 106 Judgemaster, 107 Mr. Leslaie; 112–114 Judge, 115 Judgemaster |

Rows 44–71 are kind 2 battle/monster rows. Race 19 and 20 rows 83–87 are kind
1 despite their category labels; race 21 rows 97–102 are kind 2; race 22 rows
88–89 and 108 are kind 2; race 23 rows 104–107 and 112–115 mix kind 2 and kind
1 as shown below.

| IDs | Race/kind | Current meaning |
| --- | --- | --- |
| 0–1 | 0 / 0 | Empty rows. |
| 72–76 | 0 / 0 | Empty rows. |
| 77 | 1 / 1 | Official, title/secondary job content. |
| 78–82 | 1 / 1, 1 / 2, 1 / 1, 4 / 1, 5 / 1 | Unnamed rows. |
| 85 | 4 / 1 | Unnamed row. |
| 87 | 19 / 1 | Unnamed row. |
| 89 | 22 / 2 | Unnamed row. |
| 90–94 | 1 / 1 | New Kid, Librarian, Class Head, PE Head, D.J. |
| 95–96 | 4 / 1 | Nurse, Custodian. |
| 102 | 21 / 2 | Unnamed Totema row. |
| 103 | 1 / 2 | Judgemaster battle row. |
| 104–105 | 23 / 2 | Judge battle rows. |
| 106 | 23 / 2 | Judgemaster battle row. |
| 107 | 23 / 2 | Mr. Leslaie battle row. |
| 108 | 22 / 2 | Battle Queen battle row. |
| 109–111 | 1 / 2 | Box, Statue, Sphere. |
| 112–114 | 23 / 1 | Judge party rows. |
| 115 | 23 / 1 | Judgemaster party row. |

This establishes which physical jobs belong to each race field and which rows
are empty, unnamed, story/special or battle-only. It does not prove every
consumer or that a battle-only row is playable.

## Stock ability banks

The authenticated EUR race table at `0x6DF4D4` has one 8-byte entry per
ability-list row. Each entry carries an ability ID at `+4`; row 0 is empty in
all 23 banks. The descriptor bank source offsets and record counts are
`conditional_descriptor_banks::BANK_OFFSETS` and `BANK_COUNTS`.

| Race | Internal label | Bank / entries | Ability-list meaning |
| --- | --- | --- | --- |
| 1 | human | 1 / 142 | Player-facing human lessons and commands. |
| 2 | bangaa | 2 / 77 | Player-facing Bangaa lessons and commands. |
| 3 | nu_mou | 3 / 95 | Player-facing Nu Mou lessons and commands. |
| 4 | viera | 4 / 85 | Player-facing Viera lessons and commands. |
| 5 | moogle | 5 / 88 | Player-facing Moogle lessons and commands. |
| 6 | goblin | 6 / 8 | Goblin category battle abilities. |
| 7 | jelly | 7 / 22 | Jelly category battle abilities. |
| 8 | bomb | 8 / 9 | Bomb category battle abilities. |
| 9 | drake | 9 / 13 | Drake category battle abilities. |
| 10 | lamia | 10 / 11 | Lamia category battle abilities. |
| 11 | antlion | 11 / 10 | Antlion category battle abilities. |
| 12 | toughskin | 12 / 10 | Toughskin category battle abilities. |
| 13 | tonberry | 13 / 9 | Tonberry category battle abilities. |
| 14 | panther | 14 / 9 | Panther category battle abilities. |
| 15 | malboro | 15 / 9 | Malboro category battle abilities. |
| 16 | floateye | 16 / 9 | Floateye category battle abilities. |
| 17 | undead | 17 / 10 | Undead category battle abilities. |
| 18 | fairy | 18 / 9 | Fairy category battle abilities. |
| 19 | biskmatar | 19 / 11 | Biskmatar category battle abilities. |
| 20 | runeseeker | 20 / 11 | Runeseeker category battle abilities. |
| 21 | totema | 21 / 17 | Totema category battle abilities. |
| 22 | li_grim | 22 / 11 | Li-grim category battle abilities. |
| 23 | judge | 23 / 9 | Judge/Judgemaster rows: empty row, then abilities 338–345. |

Bank counts are not ability-ID ranges. The table contains sparse ability IDs
and repeated IDs, and row 0 is empty. The human bank has 142 rows but ability
IDs include 0, 76–83, 6, 15, 1, 87, 94 and 346; the Bangaa bank has 77 rows
and a different sparse sequence. A consumer map must use the actual 8-byte
entry sequence, not assume contiguous ability IDs.

The race 23 bank is the bounded exception already verified in
`rom_data_gameplay.md`: empty row 0, then abilities 338–345.

This map establishes bank ownership and row count. It does not enumerate
every ability ID in the other 22 sequences or trace which consumer uses each
entry.

## Ability-row kind counts

The kind is byte `+6` of each 8-byte bank entry. The project labels kinds
`unused`, `action`, `reaction`, `support`, `monster_action` and `combo`.
Counts include row 0.

| Race | unused | action | reaction | support | monster_action | combo |
| --- | --- | --- | --- | --- | --- | --- |
| 1 human | 3 | 105 | 10 | 13 | 0 | 11 |
| 2 bangaa | 1 | 56 | 7 | 6 | 0 | 7 |
| 3 nu_mou | 2 | 71 | 6 | 8 | 0 | 8 |
| 4 viera | 1 | 65 | 6 | 5 | 0 | 8 |
| 5 moogle | 2 | 65 | 9 | 4 | 0 | 8 |
| 6 goblin | 1 | 3 | 2 | 2 | 0 | 0 |
| 7 jelly | 1 | 6 | 3 | 3 | 9 | 0 |
| 8 bomb | 1 | 4 | 2 | 2 | 0 | 0 |
| 9 drake | 1 | 6 | 3 | 3 | 0 | 0 |
| 10 lamia | 1 | 4 | 2 | 2 | 2 | 0 |
| 11 antlion | 1 | 4 | 2 | 2 | 1 | 0 |
| 12 toughskin | 1 | 4 | 2 | 2 | 1 | 0 |
| 13 tonberry | 1 | 2 | 2 | 2 | 2 | 0 |
| 14 panther | 1 | 4 | 2 | 2 | 0 | 0 |
| 15 malboro | 1 | 4 | 2 | 2 | 0 | 0 |
| 16 floateye | 1 | 4 | 2 | 2 | 0 | 0 |
| 17 undead | 1 | 4 | 2 | 2 | 1 | 0 |
| 18 fairy | 1 | 3 | 2 | 2 | 1 | 0 |
| 19 biskmatar | 1 | 6 | 2 | 2 | 0 | 0 |
| 20 runeseeker | 1 | 6 | 2 | 2 | 0 | 0 |
| 21 totema | 1 | 12 | 2 | 2 | 0 | 0 |
| 22 li_grim | 1 | 6 | 2 | 2 | 0 | 0 |
| 23 judge | 1 | 8 | 0 | 0 | 0 | 0 |

The player-facing banks 1–5 have actions, reactions, supports and combos;
their `unused` count is the empty row plus other unused entries. Monster
categories generally have actions, reactions and supports, with
`monster_action` present only in selected banks. Race 23 has one empty row
and eight action rows.

These counts classify bank entries, not ability IDs. A repeated ability ID
can appear in entries with different kinds, and the 28-byte ability record
is a separate table.

## Stock equipment-set map

The job record field `equipment_set` is byte `+0x2D`. Set 0 means no
equipment. `equipment_assets::LAST_SET` is 34. Set values are compatibility
masks; the set name in `data/equipment.json` is a label, not an identity.

| Race/category | Stock equipment-set values |
| --- | --- |
| 1 human | Player jobs 2–12 use sets 1–11. Official row 77 uses set 1. Story/special rows 78–82 and 90–94 use set 0. |
| 2 bangaa | Player jobs 13–19 use sets 12–18. |
| 3 nu_mou | Player jobs 20–27 use sets 6, 7, 19, 8, 20, 21, 22, 23. |
| 4 viera | Player jobs 28–35 use sets 24, 25, 26, 6, 27, 10, 28, 29. Unnamed/special rows 81, 85, 95–96 use set 0. |
| 5 moogle | Player jobs 36–43 use sets 30, 31, 32, 4, 33, 34, 7, 19. Unnamed/special row 82 uses set 0. |
| 6–18 monster categories | Rows 44–71 use set 0. |
| 19 biskmatar | Row 86 uses set 2; row 87 uses set 0. |
| 20 runeseeker | Row 83 uses set 23; row 84 uses set 20. |
| 21 totema | Rows 97–102 use set 0. |
| 22 li_grim | Rows 88–89 and 108 use set 0. |
| 23 judge | Battle rows 104–107 use set 0. Party rows 112–115 use set 2. |

The race 4 Viera rule is separate from the job set: the game gives ribbons
to Viera whatever their job. `equipment_assets::BY_RACE` names this
race-specific ribbon rule. The equipment set mask still controls the other
item types.

The map establishes set ownership, not the full item-type mask of every set.
The next equipment pass should enumerate the 34 masks and then trace
weapon/sprite action requirements for each set.

## Stock palette map

The current asset format exposes:

- sprite palette low/high at job bytes `+0x07`/`+0x09`;
- clan/enemy unit palette in the low/high nibbles of byte `+0x0B`;
- portrait/enemy portrait palette at bytes `+0x0E`/`+0x0F`.

The unit palette nibble values are `0 blue`, `1 red`, `2 green`.

| Race/category | Sprite palette low/high | Clan/enemy palette pattern | Portrait/enemy portrait pairs |
| --- | --- | --- | --- |
| 1 human | 0–10 / 188–198 | Blue/red alternating; selected jobs use red/blue in the opposite side | 0/1 through 20/21 |
| 2 bangaa | 11–17 / 199–205 | Blue/red alternating | 22/23 through 34/35 |
| 3 nu_mou | 18–25 / 206–213 | Blue/red alternating | 36/37 through 50/51 |
| 4 viera | 26–33 / 214–221 | Blue/red alternating | 52/53 through 66/67 |
| 5 moogle | 34–41 / 222–229 | Blue/red alternating | 68/69 through 82/83 |
| 6 goblin | 88 / 239 | 0/0 then 1/1 | 84/84, 85/85 |
| 7 jelly | 89 / 255 | 1/1, 0/0, 2/2 | 86/86 through 88/88 |
| 8 bomb | 90 / 255 | 1/1, 0/0 | 89/89, 90/90 |
| 9 drake | 91 / 240 | 0/0, 1/1, 2/2 | 91/91 through 93/93 |
| 10 lamia | 92 / 241 | 1/1, 0/0 | 94/94, 95/95 |
| 11 antlion | 93 / 242 | 0/0, 1/1 | 96/96, 97/97 |
| 12 toughskin | 94 / 243 | 0/0, 1/1 | 98/98, 99/99 |
| 13 tonberry | 95 / 244 | 0/0, 1/1 | 100/100, 101/101 |
| 14 panther | 96 / 245 | 1/1, 0/0 | 102/102, 103/103 |
| 15 malboro | 97 / 255 | 0/0, 1/1 | 104/104, 105/105 |
| 16 floateye | 98 / 246 | 0/0, 1/1 | 106/106, 107/107 |
| 17 undead | 99–100 / 247–255 | 0/0, 1/1 | 108/108, 109/109 |
| 18 fairy | 101 / 255 | 0/0, 1/1 | 110/110, 111/111 |
| 19 biskmatar | 0 / 0 | 0/0 | 0/0 |
| 20 runeseeker | 0 / 0 | 0/0 | 0/0 |
| 21 totema | 0 / 0 | 0/0 | 0/0 |
| 22 li_grim | 0 / 0 | 0/0 | 0/0 |
| 23 judge | 0 / 0 | 0/0 | 0/0 |

The table is a bounded EUR stock map. Race 19/20 special rows, Totema,
Li-grim, Judge battle rows and Judge party rows have zero sprite/portrait
palette fields in the 116-record table. Official row 77 repeats Human
Soldier's sprite palette 0/188 and clan/enemy 0/1 with portrait 0/1.
Story/special rows 78–82, 85, 90–96, 103 and 109–111 also have zero fields.

This map does not prove the runtime palette consumer or the original
`metadata52` portrait-palette property. It maps the current asset-format
fields and the 116-record source bytes.

## Stock sprite and portrait map

The current asset format exposes sprite and alternate sprite as 16-bit
fields at job bytes `+0x07` and `+0x09`, and portrait as byte `+0x0D`.
`65535` means no alternate sprite.

| Race/category | Sprite / alternate | Portrait |
| --- | --- | --- |
| 1 human | 0–10 / 188–198 | 0–10 |
| 2 bangaa | 11–17 / 199–205 | 11–17 |
| 3 nu_mou | 18–25 / 206–213 | 18–25 |
| 4 viera | 26–33 / 214–221 | 26–33 |
| 5 moogle | 34–41 / 222–229 | 34–41 |
| 6 goblin | 88 / 239 | 42 |
| 7 jelly | 89 / 65535 | 43 |
| 8 bomb | 90 / 65535 | 44 |
| 9 drake | 91 / 240 | 45 |
| 10 lamia | 92 / 241 | 46 |
| 11 antlion | 93 / 242 | 47 |
| 12 toughskin | 94 / 243 | 48 |
| 13 tonberry | 95 / 244 | 49 |
| 14 panther | 96 / 245 | 50 |
| 15 malboro | 97 / 65535 | 51 |
| 16 floateye | 98 / 246 | 52 |
| 17 undead | 99–100 / 247–65535 | 53–54 |
| 18 fairy | 101 / 65535 | 55 |
| 19 biskmatar | 0 / 0 | 0 |
| 20 runeseeker | 0 / 0 | 0 |
| 21 totema | 0 / 0 | 0 |
| 22 li_grim | 0 / 0 | 0 |
| 23 judge | 0 / 0 | 0 |

The player-facing races have one primary sprite, one alternate sprite and
one portrait per physical job. Monster categories share the same sprite and
portrait across their rows where the source does; alternate sprites are
absent for Jelly, Bomb, Malboro, Vampire and Fairy. Race 17 Undead has
Zombie 99/247/53 and Vampire 100/65535/54.

Official row 77 repeats Human Soldier's primary/alternate/portrait
0/188/0. Story/special rows 78–82, 85, 90–96, 103 and 109–111 have zero
fields. Race 19/20 special rows 83–87, Totema 97–102, Li-grim 88–89/108,
Judge battle rows 104–107 and Judge party rows 112–115 also have zero fields.

This is a source-row map, not proof of the runtime sprite reader, animation
set, portrait consumer or that every zero-field row is unreachable.

## Stock recruitment map

The ordinary EUR recruit table accepts job IDs 2–43, the 42 physical jobs
of the five playable races. The table's candidate kind 0 terminates a list.
The stock `data/recruits.json` lists are:

| List | Race/job coverage |
| --- | --- |
| `human` | 11 ordinary candidates from race 1 human jobs. |
| `bangaa` | 7 ordinary candidates from race 2 bangaa jobs. |
| `nu_mou` | 8 ordinary candidates from race 3 nu_mou jobs. |
| `viera` | 8 ordinary candidates from race 4 viera jobs. |
| `moogle` | 8 ordinary candidates from race 5 moogle jobs. |
| `basic_jobs` | 16 ordinary candidates across races 1–5. |
| `advanced_jobs` | 26 ordinary candidates across races 1–5. |
| `fighters` | 13 ordinary candidates across races 1–5. |
| `mages` | 15 ordinary candidates across races 1–5. |
| `skirmishers` | 13 ordinary candidates across races 1–5. |

The race-specific lists contain only their race's jobs. The mixed lists use
jobs from multiple playable races, so a race is not a list identity.

The story lists are separate:

- constructor-backed characters: `ezel`, `babus`, `ritz`, `shara`, `cid`;
- named story candidates: `eldena`, `littlevili`, `cheney`, `pallanza`,
  `quin`, `lini`.

The named story candidates carry jobs from the playable races:
Eldena Red Mage, Littlevili Sniper, Cheney Hunter, Pallanza Gladiator,
Quin Sage and Lini Mog Knight. The constructor-backed story characters
receive their own character/job setup.

Monster categories 6–22 and the special Judge category 23 have no ordinary
stock recruit list. Added races 24–25 can use the Mod API 20 optional recruit
definition, but that is a mod-owned contract, not a stock list.

This map covers the exported stock lists and candidate jobs. It does not
prove every mission's selected list, every story event gate or every
cross-mod recruit override.

## Stock law map

The law record check 17 is `damage_to_races`; its word parameters use the
23-entry race label table. Law 82 is special: check 17 with parameter 0 is
`damage_to_monsters`, not a race parameter.

| Law | Check / parameters | Current mapping |
| --- | --- | --- |
| 77 | 17 / 1, 23 | Name "Dmg2: Human"; parameter 1 is Human, but the second parameter 23 is Judge. The second parameter remains to reconcile with the name and the runtime. |
| 78 | 17 / 2 | Bangaa. |
| 79 | 17 / 3 | Nu Mou. |
| 80 | 17 / 4 | Viera. |
| 81 | 17 / 5 | Moogle. |
| 82 | 17 / 0 | Monsters instead of a race parameter. |

Laws 57–60 are healing thresholds:

- 57 below 50;
- 58 below 100;
- 59 above 50;
- 60 above 100.

They are general laws, not race-specific. Law 61 is above 0. Laws 51–60,
77–81 are not drawn in the ordinary calendar and have no card bits; forced
proofs have exercised law 77 Human, law 57 healing below 50 and law 59
healing above 50.

The race law map therefore establishes the five playable-race parameters
and the monster special case. It does not prove the runtime meaning of law
77's second parameter 23, every race/category consumer, or the complete
calendar/UI selection.

## Known stock UI consumers

The UI map below is bounded to consumers already traced in the project.
It is not a proof that every menu or every race/category has a dedicated
runtime screen.

| UI consumer | Stock race/job behavior |
| --- | --- |
| Change Jobs gate | Original gate accepts races 1–5. Race 23 is disabled; races 6–22 are outside the gate. Controlled race 24 probe accepts only the scratch added race. |
| Class/job list | Original candidate filter recognizes the five playable races and controlled race 24. Race 23 Judge rows are excluded; monster categories 6–22 are not offered as player classes. |
| Ability list UI | Race 1–5 banks are player-facing. Race 6–22 banks are monster-category ability lists. Race 23 bank is Judge/Judgemaster actions 338–345. |
| Recruit UI | Ordinary candidates use jobs 2–43 of races 1–5. Story recruits are separate. Monster categories 6–22 and Judge 23 have no ordinary stock recruit list. |
| Law UI | Laws 77–81 target races 1–5. Law 82 is the monster special case. General healing laws 57–60 do not target a race. |
| Party/unit detail | Race field and job metadata select the current job, ability list and presentation. Judge party rows 112–115 are race 23; monster rows 44–71 are battle/monster kind 2. |
| Internal race labels | `ability_assets::RACES` publishes internal labels for races 1–23. These labels are asset/mod identities, not proof of official in-game UI names. |

Mod-owned races 24–25 have a current API 20 draft compiler and save binding,
but their UI consumer map is not complete. The controlled race 24 probe is
not evidence for normal race 24/25 UI behavior.

The original Change Jobs gate is documented in `rom_data_gameplay.md`.
The controlled race 24 gate and class-list behavior are in
`crates/gba-core/tests/race_ability_bank.rs` and
`crates/gba-core/src/rom_data/race_assets.rs`. Internal labels are in
`crates/gba-core/src/rom_data/ability_assets.rs`.

## Per-category consumer summary

This table summarizes the bounded source maps above. It does not prove every
runtime consumer or every original scene.

| Race/category | Equipment | Abilities | Palette / sprite / portrait | Recruitment | Laws | Known UI |
| --- | --- | --- | --- | --- | --- | --- |
| 1–5 playable | Player jobs use sets 1–34; shared sets occur across races. | Banks 1–5, with actions/reactions/supports/combos. | Player sprite, alternate, portrait and palette fields; clan/enemy unit palette nibble. | Race-specific and mixed ordinary lists use jobs 2–43. | Laws 77–81 target race parameters 1–5. | Change Jobs, class list, ability list, recruit, Party/job metadata. |
| 6–18 monster categories | Rows 44–71 use set 0. | Banks 6–18; selected monster_action entries occur in Jelly, Lamia, Antlion, Toughskin, Tonberry, Undead and Fairy. | Category sprite/portrait/palette fields; selected alternate sprites are 65535. | No ordinary stock recruit list. | Law 82 is the monster special case. | Ability list and battle/Party monster presentation. |
| 19 biskmatar | Row 86 set 2; row 87 set 0. | Bank 19. | Special rows have zero sprite/portrait/palette fields. | No ordinary stock recruit list. | Law 82 monster special case. | Ability list and special battle/Party rows. |
| 20 runeseeker | Rows 83/84 use sets 23/20. | Bank 20. | Special rows have zero sprite/portrait/palette fields. | No ordinary stock recruit list. | Law 82 monster special case. | Ability list and special battle/Party rows. |
| 21 totema | Rows 97–102 use set 0. | Bank 21. | Totema rows have zero sprite/portrait/palette fields. | No ordinary stock recruit list. | Law 82 monster special case. | Ability list and battle/Party Totema rows. |
| 22 li_grim | Rows 88–89/108 use set 0. | Bank 22. | Li-grim rows have zero sprite/portrait/palette fields. | No ordinary stock recruit list. | Law 82 monster special case. | Ability list and battle/Party Li-grim rows. |
| 23 judge | Battle rows 104–107 use set 0; party rows 112–115 use set 2. | Bank 23: empty row, then abilities 338–345. | Judge rows have zero sprite/portrait/palette fields. | No ordinary stock recruit list. | Law 77 has parameter 23 in addition to Human 1; runtime meaning remains to reconcile. | Change Jobs disabled; Judge party rows and ability list. |
| 24–25 added | Mod-owned race/job contract; no stock set map. | Added race banks are compiler-owned. | Named sprites, portraits and Party images are mod-owned references. | Optional API 20 recruit definition. | No stock law mapping. | Controlled draft/UI evidence exists; normal public UI consumer map remains open. |

The 24–25 row is a mod-owned contract, not a stock category. The 26–255
range remains unmapped.

## Ability-entry sequences

Each sequence is the ability ID at `+4` of every 8-byte entry, in row order.
Row 0 is included. The sequence is not a contiguous range: IDs repeat, are
missing and are sparse.

### Race 1 human

```text
0,76,77,78,79,80,81,82,83,6,15,1,87,94,88,90,95,91,92,93,5,2,2,112,
113,114,115,108,109,110,111,10,7,7,3,163,164,165,166,167,168,169,170,
171,8,9,23,148,149,150,151,152,153,154,155,2,8,15,1,2,3,4,5,6,7,8,9,
4,8,23,24,25,26,27,28,29,30,31,11,5,9,43,44,45,46,47,48,49,50,15,10,
16,266,267,269,271,274,275,276,277,278,282,288,287,290,293,294,297,300,
301,304,305,308,309,13,11,12,10,172,173,174,175,176,177,178,179,6,13,
26,180,181,182,183,184,185,186,187,188,14,1,19,346
```

### Race 2 bangaa

```text
0,76,77,78,79,80,84,85,86,6,15,1,124,125,126,127,128,129,130,131,12,4,
96,101,94,95,97,98,99,100,3,2,20,112,113,114,115,116,117,118,119,7,7,
7,102,108,103,109,104,105,106,107,5,8,21,2,10,11,12,13,15,16,14,11,10,
22,59,120,60,121,41,122,42,123,10,1,5
```

### Race 3 nu_mou

```text
0,1,2,3,4,5,6,7,8,9,4,8,23,24,25,26,27,28,29,30,31,11,5,9,42,34,35,
36,38,41,39,40,1,12,43,44,45,46,47,48,49,50,15,10,16,59,61,62,60,63,
64,65,67,3,9,18,189,190,191,192,193,194,195,196,197,198,199,200,201,2,
11,28,202,203,204,205,206,207,208,209,210,13,29,17,18,15,16,19,20,21,
22,5,2,15,17
```

### Race 4 viera

```text
0,140,141,142,143,144,145,146,147,5,15,6,51,52,53,54,55,56,57,58,15,
14,12,23,26,29,1,32,64,33,4,3,11,1,2,3,4,5,6,7,8,9,4,8,68,69,70,71,
72,73,74,75,10,13,172,173,174,175,176,177,178,179,6,13,26,156,157,158,
159,160,161,155,162,9,24,223,219,220,221,222,224,225,226,14,25
```

### Race 5 moogle

```text
0,227,228,229,230,231,232,233,234,6,30,132,133,134,135,136,137,138,139,
2,15,31,235,236,237,238,239,240,241,242,13,27,163,164,165,166,167,168,
169,170,171,8,9,23,211,212,213,214,215,216,217,218,4,9,32,243,244,245,
246,247,248,249,250,14,13,33,23,24,25,26,27,28,29,30,31,11,5,9,42,34,
35,36,38,41,39,40,1,12
```

### Race 6 goblin

```text
0,266,8,2,267,268,6,1
```

### Race 7 jelly

```text
0,269,270,23,24,25,8,2,269,270,29,30,31,6,1,269,270,26,27,28,5,5
```

### Race 8 bomb

```text
0,271,272,8,2,271,273,6,1
```

### Race 9 drake

```text
0,274,129,8,2,275,127,6,1,276,128,5,5
```

### Race 10 lamia

```text
0,277,279,280,8,2,278,280,281,6,1
```

### Race 11 antlion

```text
0,282,283,8,2,282,284,285,6,1
```

### Race 12 toughskin

```text
0,286,288,8,2,287,289,286,6,1
```

### Race 13 tonberry

```text
0,290,291,8,2,290,292,6,1
```

### Race 14 panther

```text
0,293,295,14,8,294,296,14,6
```

### Race 15 malboro

```text
0,297,298,8,2,297,299,6,1
```

### Race 16 floateye

```text
0,300,302,8,2,301,303,6,1
```

### Race 17 undead

```text
0,304,306,8,2,305,306,307,6,1
```

### Race 18 fairy

```text
0,308,310,8,2,309,311,6,1
```

### Race 19 biskmatar

```text
0,320,321,8,2,322,323,324,325,6,1
```

### Race 20 runeseeker

```text
0,317,318,39,40,8,2,319,59,6,1
```

### Race 21 totema

```text
0,331,332,333,334,335,336,337,8,2,46,28,122,40,35,6,1
```

### Race 22 li_grim

```text
0,326,327,8,2,320,328,329,330,6,1,0,312,313,314,315,316
```

### Race 23 judge

```text
0,338,339,340,341,342,343,344,345
```
