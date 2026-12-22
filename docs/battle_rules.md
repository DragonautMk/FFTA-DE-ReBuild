# Battle rules

What the European game does in a battle: the units, the clock, the Fight command, abilities and who wins. It was read in the code
and compared with the running original, so the numbers, the order of the steps and the number of random numbers are
meant to be exact. The optional [Godot version](../godot/README.md) follows this page.

| Part | Code | Compared with the original |
|---|---|---|
| Units of a battle | [roster.rs](../godot/engine/src/roster.rs) | All 2,850 units of all battles equal |
| Clock and what ends with it | [turns.rs](../godot/engine/src/turns.rs) | 8,000 and more random turns equal |
| Fight | [battle.rs](../godot/engine/src/battle.rs), [rules.rs](../godot/engine/src/rules.rs), [flight.rs](../godot/engine/src/flight.rs) | 20,000 and more random fights equal |
| Abilities | [ability.rs](../godot/engine/src/ability.rs), [cast.rs](../godot/engine/src/cast.rs) | 35,000 and more random uses equal |
| Move | [field.rs](../godot/engine/src/field.rs) | 30 of 33 saved battles, see [maps](rom_data_maps.md) |
| Walking, jumps, flights and pushes | [walk.rs](../godot/engine/src/walk.rs) | Each picture of 9,500 and more random moves equal |
| Places, shadows and colored cells | [screen.rs](../godot/engine/src/screen.rs), [field_screen.gd](../godot/project/scripts/field_screen.gd) | By eye and by pixel on one saved battle |

Read in the code only, without a comparison: what a turn starts with, who gains experience for several targets, the
order of Auto-Life and level up, and who wins.

## Random numbers

`08002868`, state at `030034B0`: `s = s * 0x41C64E6D + 0x3039`, and bits 16 to 30 are the number. "1 in 100" below is
this number modulo 101, compared with the chance (`08132E64`).

## Units

`080CCF9C(unit, template, level)` creates a unit of a battle from its [template](asset_pack.md#change-the-units-of-a-battle).

1. Somebody in particular (character above 1) takes the base job from the table at `086E6F50`. The job and second job
   come from there too, unless the template has a job.
2. Each starting value of the job becomes `b + b/20 - r`, where `r` is `(r1 + r2 - r3 - r4) / 2` and each of the four is
   a random number from 0 to `2 * (b/20)` (`0800289C`). So values stay within a tenth, mostly near the middle. Order: HP,
   MP, attack, defense, magic power, magic resistance, speed. HP or MP of 0 become 10.
3. The level is that of the template. When it is 0, it is the average of the clan (`080CDAD8`) and -1, 0 or +1. Then a
   random number from 0 to `level_variance` is added.
4. The unit starts at level 1 and gains the levels one by one (`080CD4D8`). A growth of 84 gives 8 points and, 4 times in
   10, one more. 999 and level 50 are the limits.

Characters 20 to 23, the judges, have level 10 and the plain values of their job. Jobs 68 and 69 are undead
(`080CDC74`). The judge of a battle is one of the four units of battle `0029`.

`0809C338` numbers the units when the battle starts: by x and then y, the highest cell first. The units of the clan look
to the enemy leader, or to the first enemy (`08128122`).

## The clock

`080A2F68` finds who is next.

- **Tick** (`080A1694`): every unit adds its speed and its carry to its charge. When the highest passes 1000, all go
  back by the excess, at most 500, and what each one lost becomes its carry.
- **Speed** (`08131FF0`): with worn items, halved by Speed Down or Mow Down, doubled by Haste, halved by Slow.
- **Who** (`080A1774`): whoever has Quicken, otherwise the highest charge from 1000 up. Between equals the one with the
  higher number goes first.
- Petrified units, those that left and those with speed 0 do not count. Judges do.

When the turn comes (`080A18F8`), in this order:

1. Control ends. Stop counts down. With Stop still on, nothing else happens except Quicken, which is used up.
2. Hibernate ends, with Frog and nearly all the others: the original uses the list of Petrify here.
3. Doom counts down. The unit falls at 0; Auto-Life stays.
4. Quicken, Defend, Expert Guard, Mow Down and Cover end. At 0 HP, Regen and Poison too.
5. Shell, Protect, Silence, Immobilize, Disable, Addle, Sleep, Confuse and Charm count down. Then Haste, or Slow.
6. A fallen undead counts down and rises after three turns.

Who is stopped, or asleep without Regen and Poison, goes back to charge 0 unless something ended just now.

**The turn starts** (`08096718`) with 5 MP. An undead that rises has half of its HP. Doom, Regen and Poison act, then
Auto-Life. Who cannot act (`08132130`) ends the turn at once.

- Regen: `(max MP + magic resistance) / 16 - 5 + 0..10`, at least 1 (`08134084`).
- Poison: `max HP / 8 - 5 + 0..10`, at least 1 (`08134034`).

**The turn ends** (`080A3004`): the charge loses 500, 200 more after a move and 300 more after an action.

## Fight

`080AB940` starts the command, `080A7A5C` follows the blows, `080A5AD0` does one of them.

### Whom it strikes

- **By hand** (`080BB51C`, `080BB650`): 1 cell, from 3 lower to 2 higher. A spear also reaches 2 cells in a line and
  strikes both; how high depends on the cell between them. Bows, greatbows and guns have their range at every height.
  The jobs of Snowball Fight throw at up to 4 cells.
- **An arrow** (`080A4A14`) flies to the last cell within range in that direction. `080A3F6C` gives two arcs, low and
  high, as cubic curves. It strikes the first unit within 12 of the middle of its cell (a cell is 32 wide) and from its
  feet to `0x30` above. The game takes the arc that strikes the target, then one that strikes the side of the target,
  otherwise it leaves it to chance. The second of two bows always strikes whom the first did.
- **A bullet** (`080A3CDC`) goes straight, in steps of a quarter of a cell, and strikes the first unit in the way.
- **Cover** (`080A7994`): before the first blow, whoever covers a target changes places with it, and the targets are
  looked for again.

The fallen are never targets, nor are judges.

### Whether it hits

`08132C1C`: `100 - evade`, where evade is that of the job and the items.

1. 100 for a target that fell, is petrified, hibernates, is stopped, asleep or under Expert Guard.
2. 0 with Strikeback or Reflex ready, and for an arrow with Block Arrows.
3. 100 under Mow Down.
4. Evade counts half from the side and a quarter from behind. Blind target -20, confused target -10, blind attacker +50,
   Concentrate -50. It then stays between 5 and 95.

The player's units get 10 more when they strike (`080A5F5E`), and for each effect of an ability (`080A6712`). The game does not show it: the chance on the screen is
without it.

### Damage

`08133AC0`, all divisions toward zero, factors in 256ths rounded down.

1. Attack of the unit, with the bonus of dispatched items for the clan. Weapon Atk+ and Doublehand `0x133`, Berserk
   `0x133`, Frog 25, Boost `0x180`, Attack Up `0x119`, Attack Down `0xE6`.
2. Defense of the target: Weapon Def+ `0x166`, Protect `0x166`, Petrify `0x1CC`, Frog 25, Defend `0x166`, Defense Up
   `0x166`, Defense Down `0xB3`. Then that of the items, up to 999.
3. `(attack - defense / 2) * attack of the items / 100`, at least 1. A second weapon does not count. Without a weapon
   it is the `unarmed_attack` of the base job.
4. Element: weak `0x180`, resist half, nullify 0, absorb heals. Worn items of the target decide in place of its own
   affinity. Items that boost the element, and Geomancy, make the affinity one step worse.
5. A critical blow `0x180`; its chance is a tenth of the evade of the job, and 30 more with Advice (`08131D84`).
6. Expert Guard: 0. Then up to a tenth more or less.
7. Bonecrusher `0x180`. It heals with `heal_target`, and with `drain_hp` against an undead. 999 is the limit.
8. Nothing hurts Llednar in missions 22 and 26 (`081344FC`, `08133054`): damage above 0 becomes 0. In the data these are
   battle `0058` and, as the only other one of that moment of the story with him, `0054`. The same function has a second
   rule with event flags `0x41` and `0x42` for a leader in a link battle, which we did not study.

A critical blow pushes the target one cell, unless it is occupied, higher, or the target covers somebody or cannot move
(`0809C594`). A fall of more than jump + 1 takes an eighth of the maximum HP for each level beyond it. With two weapons
only the last pushes.

Damage ends the statuses that `damage` removes in `data/status_rules.json`, like Sleep.

### Reactions

| Reaction | When |
|---|---|
| Strikeback | In place of the blow, when its weapon reaches the attacker |
| Return Fire | Catches an arrow and sends it back along the same arc. Others can be in its way |
| Damage > MP | MP in place of HP, while there are any |
| Counter | After the blows, if its weapon reaches. Also after a miss |
| Bonecrusher | The same, only after a hit |
| Last Haste, Last Quicken, Last Berserk | After damage, with a quarter of the HP or less |
| Dragonheart, Auto-Regen | After damage, when the status is not there yet |

No reaction works against the blow of a reaction, nor with the statuses that `status_rules.json` lists for it.

### Oddities of the original

They are part of the rules, and the rebuild keeps them. Those that look like mistakes are explained in [bugs of the original
game](original_bugs.md).

- One random number is used at the start of each Fight only to choose how the blow looks.
- Auto-Regen gives Regen to the nearest unit that can have it, friend or enemy: an undead gives it to somebody else.
- The second blow of Bonecrusher is an ordinary one.
- Boosts for fire, wind and earth count once. Those for the other elements add up.
- A bullet looks for a unit where its picture is, which differs from its cell just after Cover or a push.

### Experience

`080D10FC`: `10 + 2 * (level of the target - own level)`, from 1 to 100, for a blow that hits. With several targets the
best counts. Whoever strikes back learns too. 100 gives a level and starts from 0 again, whatever was left over. Jobs
above 82 learn nothing. The sum stops at 99 on level 50.

## Abilities

`080AB940` is the entry, for Fight too, and `080A7A5C` goes through the steps:

1. Some abilities draw a random number first: 233 becomes one of 68 to 75, and 329 one of 312 to 316. Then one number is
   a toss (`% 101 > 49`) that some actions look at.
2. The MP go. With fewer than the cost nothing happens. Turbo MP doubles the cost and Half MP halves it, rounded up.
3. `080A7118` finds the targets. Then Cover can change one of them, and they are looked for again.
4. `080A5AD0` carries out the effects on one target after the other.
5. The reactions follow.

### Whom it reaches

| Aim | Cells |
|---|---|
| Cursor, around the user | 1 cell; with area 4 or 5 one step around, with 12 or 13 two. Even areas leave the middle out |
| Breath | 1 cell ahead and the 3 after it |
| Line | As many cells ahead as the area |
| Rush | As many ahead as the area, then as many behind |
| Everyone | All units. Roulette takes one that stands |

The vertical area counts from the middle, and 0 is any height. When none of the targets is the user, an effect for `user` adds it; it gets only that
effect. With more than one cell the judge is tried too, and who takes no effect is left out.

### What one effect does

Each ability has up to three effects of `data/effects.json`. An effect has a condition (`083AD638`), a chance (`0813500C`), an amount
(`08135798`, `083AD72C`) and an action (`08137504`). An effect can ask that one before it has hit.

- `08130E54` gives the chance of a status: relations of the units, evasion of who is hit, its resistances and what it wears.
- The chance for somebody near death looks at the HP of the **user**: less than a tenth and at most 9.
- The abilities of the Beastmaster, 189 to 201, fit one race each, and never frogs.
- Hastebreak on somebody with Haste gives Stop.
- Statuses with turns last 3, Stop 2.
- Reflect sends back what can be reflected, after the other targets. Return Magic answers with the same ability, which costs its MP. Without
  enough of them the answer fails, but still ends the statuses of who tried.

### Who can use one

`08137A90`: enough MP, and not fallen, Disable, Addle or Berserk. A frog has only Hibernate. Silence and Confuse leave the abilities with
`ignore_silence` and `ignore_confusion`. Some need a spear or a bow. Immobilize takes Move away from the menu (`08029118`), Disable the whole Action
(`0802913A`).

The menu (`080D08B4`) has the rows of the job in the [ability list](rom_data_gameplay.md) of its race, then those of the second job.
A row shows when it is mastered or when something worn teaches it. Both are the same bit, `0x80` of byte `0x40 + row` of the unit.

### Who covers

`0809CBAC`: of several that cover one unit, the one whose turn comes first. They change places, once for each use and only before the first blow.
Who is only added to the targets is not covered.

### Oddities

See also the [bugs of the original game](original_bugs.md).

- The third effect of an ability always ends statuses, also when it does no damage: the original reads another amount.
- Auto-Regen still draws its random number for abilities that allow no reaction.
- A user counts among the units that it defeated, unless it was only added to the targets.
- Mug draws a random number even where the original only shows an average.
- What is worn and no longer allowed after a change of equipment is taken off (`080CEF7C`). This is not rebuilt.

## Space

Units move in a space of their own. A cell is 32 wide, a step of height 16, and a unit stands in the middle of its cell:
`X = 32x + 16`, `Y = 16 * height`, `Z = 32y + 16` (`0809D580`; a figure has them at `+8`, `+0A` and `+0C`). `0801DA88`
finds the place on the 512x512 picture of the map:

```text
across = (X - Z) / 2 + 256        down = (X + Z) / 4 - Y / 2 + 256        order = X + Z
```

256 is the same for all maps: `0801BAF0` passes 32 squares of 8 pixels to the loader `0801AE88`. The point is where the feet are. The
pictures of a [sprite](asset_pack.md#change-a-sprite) are drawn there, moved by `at` of the step.

- **Height**: that of the cell. Only a unit of class `wade` stands one step lower in water (`08135858`).
- **In water**: the wet sprite shows while the cell is water, the class is `wade`, the unit is lower than the cell, and the action is not
  22, flying (`0809B11C`).
- **Order**: the larger is drawn later.
- **Behind the map**: a [piece of the front layer](rom_data_maps.md) hides a part of a sprite if its own cell is not farther and is higher
  than the unit. `0801FAC4` then looks at the cells around the unit. With the same order, and another cell, the piece does not hide the
  unit when the cell before it in x or y touches the piece and is at least as high as its own. It hides it when one of the two
  cells after is higher than its own. Otherwise it hides it, unless the piece belongs to a cell before that is higher. The
  original decides once for each part of a sprite. The Godot version decides for each piece, so a part can be hidden in part.

**Shadow** (`0809B61C`). Actions 0, 3, 4 and 50 have it in their pictures. For the others it is drawn on the ground of the cell below the unit, or 48 above
the feet of another unit there, if the first is higher than that. Characters 31 and 64 to 70 have none. `0809D80C` gives the small one
to people (byte 6 of the job is 1) and to characters 6, 14, 18, 23, 30, 57 to 63 and 75. The export has no byte 6, so the
Godot version goes by the race of the job. Only the seven jobs of the school, 90 to 96, then get the wrong size.

**Active unit** (`08026490`). A ring under it, and a gem 40 to 46 pixels above the ground that goes round its 21 heights in 42 pictures.

**Colored cells** (`0801E7A0`, `0801E080`). One quarter of 16x8 pixels, mirrored for the others, on the ground and above any water. A quarter goes
under the front layer where a piece that is not farther is higher than the cell. The colors turn by one place every 8 pictures, and 14/16 of
them are added to 9/16 of the map.

## Moving

One picture is a sixtieth of a second, exactly 280,896 cycles of 16,777,216 in a second. `0809EFA4` moves a unit along its way.

- **Level**: 2 in each picture, so 16 pictures a cell. The unit does action 0, and the place decides which of the four steps shows
  (`0809E838`). Action 1 is not for walking: only Adrammelech and Famfrit, characters 29, 32, 72 and 73, walk with it.
- **One step up or down**: the same speed in an arc, with action 1. Before going down it waits for one picture.
- **More than one step, or a leap over a cell**: it crouches for 8 pictures (action 23), springs for one (24), and flies in an arc, at
  4 a picture in a leap. After a leap, or going up, it crouches again for 8. After a leap to another height it holds action 1 for 8 more.
- **Arc**: a cubic spline through the start, a top and the end (`080084E4`, `08008734`). The top is 8 above the higher end, and 24 above both
  when they are equal.
- **Flying**: who can fly still walks, unless somebody blocks the way, there is water, or its jump is not enough for a step or for the
  whole way (`0809E72C`). The flight is a uniform B-spline over marks above the highest cells (`080A3134`, `080A330C`,
  `08007CE8`), at 3 a picture, 4 where it is steep. Over another unit the way is one step higher. After a leap the original
  miscounts the cells and leaves out the last ones.
- **Teleport**: no way at all, see below. The unit goes on looking where it looked.

A **push** (`080A03EC`) goes 4 a picture to the next cell, then the unit falls: 0x99/256 faster in each picture. If the fall hurts, action 2
starts again on the ground. Who flies or hovers, and is not petrified or stopped, comes down softly.

A **teleport** (`0809EF30`, then states 10 to 18 of `0809EFA4`) shows effect 356 where the unit leaves and 357 where it comes. Both are
`080E6E98`, with tables at `39B080` to `39B0EB`:

1. The unit holds step 1 of action 1. A copy of it on a layer over everything is added to the screen (BLDCNT `3348`), growing from 0 to
   16 sixteenths in 20 pictures (`39B0D0`, `080D77C4`, `080E4118`).
2. The unit disappears and its light fades in 20 more (`39B0DA`). White shards fly apart for 28 (`39B098`, sprites in `6B474C`).
3. The camera goes to the new cell (`0809A658`), then two pauses of 8 pictures.
4. The light grows again while the shards come together, for 24 (`39B0B0`). When it is full the unit is there, and the light fades.

Sound 144 plays 10 pictures after the start of each. `data/visual_effects.json` and `graphics/effects/teleport.png` have the pictures and times.
The Godot version leaves out the sound, the camera, which it does not move, and the time that the original takes to load the effect,
some 14 pictures.

## Cancelling movement and actions (EUR observation)

In one EUR battle snapshot, moving one cell left or right and pressing B from the command menu returned the figure to
its previous cell and facing, then reopened movement targeting. B from that targeting screen returned to the command
menu. The original keeps the starting cell and facing in the unit record while the figure has already moved:
`0809A068` reads signed coordinates at unit offsets `F6` and `F7` and passes them to `0809D580`; `0809A084` compares
and restores the direction at `F8`. A watched run recorded the figure-coordinate writes at `0809D590` and `0809D59A`.
In the observed case the figure returned at frame 24 after B; this is one menu transition, not a universal timing.

With a nearby enemy arranged in an isolated copy of that snapshot, both Fight and the selected ability showed a
preview and then a **Do it / Cancel** choice. B from the choice returned to the preview. An attack before movement
remained applied when the later movement was cancelled; after both actions, the original asked for facing, and B from
that facing choice returned to movement targeting. After movement followed by an attack, B from the automatic facing
choice did not undo the attack or the movement in the observed run. When Wait was chosen manually after movement,
B returned to the command menu first. The enemy position and, for the ability, MP were changed only in emulator RAM.

The local Godot implementation follows these observed transitions. The reproducible original check
`godot/tools/verify_original_cancel.py` covers two directions and both action orders in that snapshot, rearranging an
enemy in emulator RAM for the action cases; synthetic Godot tests cover the menu transitions and checkpoints. They do
not prove all maps, movement modes, abilities, action effects, other regions or frame-accurate UI behavior. Godot currently returns the figure immediately, without the original menu delay.

### EUR cancellation dispatch (static)

The caller containing `0809A068` begins at `08095EA0` and has a shared return at `0809A240`; the next observed prologue is at
`0809A248`. Its large span includes a 127-entry jump table and inline data, so its span is not a count of matched
instructions. The dispatch reads a halfword at context `+DC`, accepts values through 126, and selects table
`080960F0`. All 127 table targets lie inside the observed caller span.

State 29 selects `0809A068`: it passes the signed bytes at the unit's `+F6/+F7` to the matched position setter.
It then compares the signed figure byte at `+1F` with the unsigned saved byte at unit `+F8`. On inequality it calls
`0809BA84` with the signed saved byte, then calls `0809DD3C` and writes state 30 at context `+DC`.

State 30 selects `0809A0AE` and calls `0809C1A0` with the figure. A zero result leaves the state at 30; a nonzero
result decrements the halfword index at context `+DE`, reads a halfword from `context + E0 + 2 * index`, and stores
it at `+DC`. That decrement wraps to 16 bits and this branch contains no bounds check. The earlier initialization,
all possible writers, helper effects and actual reachability of each transition remain outside this static trace.
The initial work before dispatch can also have effects; this description covers these two selected branches only.

### Matched EUR figure-animation helper

The facing restore enters the `0809BA84` dispatcher in mode 0. Its case 0 calls `0809ACF8` with the figure,
animation 0, the saved direction and a nonzero flag. The dispatcher and its final literal span
`0809BA84..0809C0C4`, including the 12-case jump table and embedded data.

The independently written [figure-animation helper](../matching/eur_cancel_animation.c) at `0809ACF8..0809AE1C`
locally rebuilds all 292 linked bytes exactly, including its 11 direct calls to ten resolved helper addresses.
Its integer arguments are narrowed at entry to the low halfword and signed low byte, matching the observed behavior;
the original C parameter types are not established. It stores the requested animation at figure `+36` and the incoming direction at `+1F`. For a flagged zero-animation
request, figure flags select possible animation overrides. If bit `0x02` of the effective job flags is set, the
signed figure byte at `+20` replaces the incoming direction in the animation offset, while the stored byte at `+1F`
remains the incoming direction. The helper also updates a sprite and may initialize an effect. Field and helper
names are descriptive rather than original symbols; the called helpers and their wider effects are not independently
matched here. The static job-flag trace is described [separately](rom_data_gameplay.md#job-flags-in-animation-and-targeting-eur).

### Matched EUR sprite helpers

Four independent C routines called by the facing dispatcher rebuild exactly against EUR ROM SHA-256
`8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632`, using the pinned agbcc and ARM tools. The
first three have no direct calls or literal pools (`match-eur-sprite-leaves26-final-qbzgwog1`):

- [Sprite flags](../matching/eur_sprite_flags.c), `08022F54..08022F66` (18 bytes): its two 16-bit arguments clear
  selected bits and then set selected bits in the word at sprite `+00`.
- [Sprite mode](../matching/eur_sprite_mode.c), `08022F98..08022FAC` (20 bytes): it stores the low halfword of the
  mode at `+0C`, clears the halfword at `+0A`, and writes the pointer from `+34` plus `20 * mode` to `+38`.
- [Sprite palette](../matching/eur_sprite_palette.c), `08022FD4..08022FD8` (4 bytes): it stores the low byte of
  its second argument at sprite `+1D`.
- [Sprite finish](../matching/eur_sprite_finish.c), `08022FD8..08022FE8` (16 code bytes) plus the four-byte literal
  at `08022FE8`: it clears bits `0x00020080` and sets `0x00090000` in the word at sprite `+00`. Its code and
  literal match and it has no direct calls (`match-eur-sprite-finish40-proof-xzeq3yci`).

The field and function names describe the observed accesses; they are not claims about the original source names.
The pointer calculation is a GBA matching candidate, not a proven portable host implementation.

### Matched EUR facing dispatcher

The independent [dispatcher candidate](../matching/eur_cancel_facing.c), linked at `0809BA84`, matches all 1,600
bytes of the selected EUR span through `0809C0C4`, including the four-byte literal at `0809C0C0`. The selected
layout contains six jump tables with 58 entries, eight literal loads and 37 direct calls to ten targets. The
original layout is independently checked before the entire linked candidate is compared; matching bytes at the
same address also preserve those call and literal targets. The linked candidate has no unresolved relocations.

The matching source uses 18 empty compiler-specific assembly constraints and fixed-register hints to reproduce the
pinned Thumb compiler output. They emit no instructions and do not establish the original C source. The candidate
also converts a shared integer zero to a pointer for the pinned ARM build; this conversion is not asserted to be
portable. Source and field names remain descriptive hypotheses.

The local [survey](../scripts/survey_eur_facing_dispatcher.py) checks this layout and compares original and candidate
in synthetic ARM execution. Unit `match-eur-sprite-finish41-real-proof-aw2ybd_8` passed 14,660 cases with
deterministic helper stubs and the same 14,660 cases with the sprite flags, mode, palette and finish helpers executed
from the ROM on both sides. It compares helper calls, figure bytes, observed sprite bytes and preserved registers;
all other helpers remain stubs. The finish helper ran 320 times. Nineteen comparator tests passed, and separate
mutations of each real sprite helper, two source changes and a truncated simulated getter were detected. The proof also reconfirmed all 292 animation-helper bytes and its
11 direct call targets. The promoted source differs from the tested source only in its header comment and preprocesses
identically (`match-eur-facing-loop-39-promote-6ommkqb8`). Other helper effects, gameplay, the Godot port, other
regions and devices remain unverified. The item getter selectors 3 and 8 load bytes at record offsets 8 and 13,
while selector 9 loads a halfword at offset 14; the survey checks these fields before testing boundary values.

To repeat it, set `MATCH_AGBCC`, `MATCH_ARM_BIN` and `MATCH_ROM` as below, `MATCH_RUSTC` to a compiler compatible
with an existing `MATCH_GBA_CORE_RLIB`, and protect the inputs in the validation runner:

```bash
python3 scripts/validation_unit.py --root stage/matching-validation --name match-eur-facing-survey \
  --protect "$MATCH_ROM" --protect "$MATCH_AGBCC" --protect "$MATCH_RUSTC" --protect "$MATCH_GBA_CORE_RLIB" \
  --protect "$PWD/matching/eur_cancel_facing.c" --protect "$PWD/scripts/eur_facing_differential.rs" \
  --protect "$PWD/scripts/survey_eur_facing_dispatcher.py" --protect "$PWD/scripts/match_eur_cancel_setter.py" \
  --result survey.json -- python3 "$PWD/scripts/survey_eur_facing_dispatcher.py" \
  --rom "$MATCH_ROM" --compiler "$MATCH_AGBCC" --tool-bin "$MATCH_ARM_BIN" --rustc "$MATCH_RUSTC" \
  --gba-core-rlib "$MATCH_GBA_CORE_RLIB" --output survey.json
```

The receipt reports `byte_comparison.exact` separately from the synthetic survey status.

### Matched EUR figure-coordinate setter

The independent C in [eur_cancel_setter.c](../matching/eur_cancel_setter.c) locally rebuilds the EUR Thumb function
at `0809D580..0809D5B8` exactly: all 56 linked instruction bytes match the authenticated EUR ROM. The call at
`0809D59E` resolves directly to Thumb address `0809D334`; the comparison also checks the function symbol, extent and
absence of unresolved relocations. The matched function writes the figure's coordinates at `+08`, `+0A` and `+0C`
and the unit's grid bytes at `+F6` and `+F7`. Its field and helper names are descriptive, not original symbols. The
caller's full cancellation state machine is not covered by this match.

The independently written [height wrapper](../matching/eur_cancel_height.c) at `0809D334..0809D348` also matches
all 20 linked bytes. It passes the figure's unit pointer and signed coordinates to `08135858` and returns the
result. The branch at `0809D340` is resolved and checked at that address.

The independent [terrain calculation](../matching/eur_cancel_terrain.c) at `08135858..0813589E` matches all 70
instruction bytes, including direct calls to `0801DD88` and `0801DE78`. It converts both coordinates to unsigned
bytes, gets a byte from each callee, and returns the first value minus one only when bit 1 of the second value is set
and the unit's byte `+FD` is 2; otherwise it returns the first value. When the first value is zero, the subtraction
returns -1. Both [map-reader callees](rom_data_maps.md#locally-matched-eur-terrain-byte-readers) now also have local
code and literal-pool matches; context initialization and valid coordinates remain separate requirements.

The local build used [pret/agbcc at `da598c1d918402c42c0c0d7128ba14567f3175e9`](https://github.com/pret/agbcc/tree/da598c1d918402c42c0c0d7128ba14567f3175e9),
built serially from its `gcc` directory with host GCC 15.2.0. The resulting Thumb compiler identifies itself as
`2.9-arm-000512` and has SHA-256 `26cd1fd939d9e518cb6f6441c0ac381c248dcc1bba308b49a465f4d6292e06e9`. ARM GCC
14.2.1 preprocesses the independent source with `-E -P -ffreestanding -x c`; agbcc uses
`-mthumb-interwork -O2 -fhex-asm -fprologue-bugfix`, and GNU assembler uses `-mcpu=arm7tdmi`. These settings produce
this match; they do not establish the original game's compiler or flags. The retained local compiler is in validation unit
`match-agbcc-build-serial-9rkh7274`.

To repeat the comparison, set `MATCH_AGBCC` to that compiler or another built agbcc and `MATCH_ARM_BIN` to a directory
containing the ARM GCC and binutils executables. Use the validation runner so the ROM and source remain protected:

```bash
MATCH_ROM="$PWD/rom/1194 - Final Fantasy Tactics Advance (E)(Surplus).gba"
mkdir -p stage/matching-validation
python3 scripts/validation_unit.py --root stage/matching-validation --name match-eur-cancel-setter \
  --protect "$MATCH_ROM" --protect "$PWD/matching/eur_cancel_setter.c" \
  --protect "$PWD/matching/eur_cancel_height.c" \
  --protect "$PWD/matching/eur_cancel_terrain.c" \
  --protect "$PWD/matching/eur_cancel_animation.c" \
  --protect "$PWD/matching/eur_map_position_value.c" --protect "$PWD/matching/eur_map_position_flags.c" \
  --protect "$PWD/scripts/match_eur_cancel_setter.py" --protect "$MATCH_AGBCC" \
  --result comparison.json -- python3 "$PWD/scripts/match_eur_cancel_setter.py" \
  --rom "$MATCH_ROM" --compiler "$MATCH_AGBCC" --tool-bin "$MATCH_ARM_BIN" --output comparison.json
```

Select `--routine height`, `terrain`, `map-value`, `map-flags` or `animation` for the other functions; the default
remains the setter. Unit `match-eur-cancel-height-state-proof-_my7_noh` checked the state branches above. Unit
`match-eur-cancel-animation-proof-q4txsgvj` passed all six exact comparisons and eleven synthetic tool tests. It
rejected modified C for each function, a same-size synthetic wrong ROM, protected output paths, an incorrect linked
data address and an altered literal pool even when the instructions matched. Failed comparisons preserved an existing receipt. The
70-byte function symbol is compared independently of the two-byte Thumb alignment padding in its linked section;
both calls are checked. Reports contain hashes and metadata, not ROM bytes. These checks do not prove the full
dispatcher, the Godot port, other game states or regions, timing, physical input or Windows. They do not change the
separate ByteMatch pilot or its public totals.

## Who wins

The clan loses when none of its units stands; guests do not help. It wins when no enemy of the
[objective](rom_data_gameplay.md#battle-objective-checks-eur) stands. Auto-Life still counts as standing, petrified does
not. The defeat is looked for first.

## What the computer does

`080C3CF4` decides for one unit ([mind.rs](../godot/engine/src/mind.rs)). `08095C10` says for whom: enemies, guests, and everybody who is
confused, charmed or berserk. An enemy under Control obeys the player while its master can act.

1. **Who is there** (`080C574C`). Charm swaps friends and enemies, Confuse tosses a coin for them. Concealed enemies are left out
   unless the unit has the support ability Reveal.
2. **What it can do.** Each ability has a `behavior` and a `priority` in the data. Those of behavior 3 only count at a quarter of the HP or
   less. Abilities that only change statuses stay with a chance equal to their priority. The list is shuffled, and Fight goes to a random place.
3. **How good each ability is against each unit** (`080C5BAC`): the average amount plus the chance, negative when it helps. For each target the list is sorted
   by priority and cut to 10.
4. **Whom first.** To harm: by HP, Defense, Resistance, MP, good statuses or turn meter, whichever its abilities are good
   for, mostly the lowest first (`080C61D8`). To help: those at a third of their HP or less first, and itself before all others.
5. **Whether it wants to** (`080C6B58`). Help comes before harm. The priority is the chance of each ability. The unit does not
   heal above a third of the HP or give a status that is there. Against someone whose reaction spoiled an earlier
   blow (it remembers two units, in byte `+0xE7`), it avoids what that reaction answers.
6. **Where from** (`080C3A68`): as many of the right units in the area as possible, none of the wrong ones. Blows come from behind if possible, then
   from the sides. Bows and guns shoot from as far away as possible. It does not stop in water that it wades through.
7. **If nothing is in reach**, it walks to a place for a later turn. Without one it goes near the middle of its friends, on the side away
   from the enemies (`080C8984`).
8. **At the end** it looks at the nearest enemy (`080C2288`).

When it acts without having moved, it thinks again afterwards and may still walk. Its [mistakes](original_bugs.md#decisions-of-the-computer)
are repeated. `godot/tools/compare_mind.py` lets units think in both versions. It clears the laws and leaves out units with
Doublecast.

## Items of the clan

`02001940` has 375 places of four bytes: the item, how many the clan owns, and how many of these its units wear. What is worn is not
free ([stock.rs](../godot/engine/src/stock.rs)). The addresses were read in the EUR code; no matching C was rebuilt.

- **Items** is second job 1, a list of its own that nobody has to learn: abilities 251 to 264, each with one item (`080CEDD0`, `08137878`).
  What has run out is not shown (`08027D80`). A frog can only use a Maiden Kiss. Only units of the clan use items up: others
  with this job always have them all.
- **Throw and Hurl** take any free weapon of the clan (`08028918`).
- The item is gone before the effects, also when it does nothing (`080A65B8`). Whoever of the clan catches a thrown one keeps it.
- What is stolen from the clan or destroyed is gone, what the clan steals is added, up to 99. What a unit of the clan only drops goes back to the clan.

In the Godot version nothing of this is written to the save.

## Not rebuilt yet

- For the computer: Doublecast, its fear of the laws, and Throw and Hurl. It takes a random weapon by level from ten lists at
  `086E914C` (`080D6A88`), exported in `data/random_items.json`.
- The moves of the judge, laws and cards.
- Combos. Draw Weapon, whose table of who can wear what (`086E0B44`) is exported in `data/equipment.json`.
- The actions that capture, turn into a monster, steal an ability, change laws or give cards. Abilities with them cannot be chosen.
- Learning an ability by being hit (`080AB234`), and JP.
- How the user of an ability moves and what flies around it: the Godot version shows its name and the numbers.
- Whether the original lets one aim at cells where nobody is reached. The Godot version does not.
- Four items whose strength grows with the story: `0x33`, `0x94`, `0x11E` and `0x12E`, by the bytes `02002031` to
  `02002034`.
- Chance and damage shown before a blow were not compared as a whole, only the functions they use.
