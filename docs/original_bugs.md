# Bugs of the original game

Mistakes found in the code of the European game while its rules were rebuilt. The [Godot version](../godot/README.md) repeats
them on purpose, because it has to play like the original. This page says where each one is, so that a later
option or mod can correct it. Add new ones here when they are found.

**Sure** means that the code contradicts itself or what is around it. **Likely** means that the result looks unintended, but the
authors may have wanted it. Addresses are those of the European ROM. "Compared" says whether a comparison with the running original
covers the code that repeats it.

## Fight and reactions

| What happens | What one would expect | Sure? | Repeated in | Compared |
|---|---|---|---|---|
| With two weapons, only the first blow of Bonecrusher is one. The reason is forgotten after it, and the second is an ordinary blow | Both are Bonecrusher | Likely | [battle.rs](../godot/engine/src/battle.rs), `strikes` | Yes |
| Auto-Regen gives Regen to the nearest unit that is not undead, friend or enemy. An undead that has it gives it to somebody else | Only its owner | Likely | `battle.rs`, `react` | Yes |
| Auto-Regen draws its random number also for abilities that allow no reaction | No number is drawn | Likely | [cast.rs](../godot/engine/src/cast.rs), `AutoRegen` | Yes |
| Return Magic without enough MP does nothing, but still ends the statuses of who tried | Nothing at all happens | Likely | `cast.rs`, `answer` | Yes |
| Boosts for fire, wind and earth count once, those for the other elements add up | One rule for all | Likely | [rules.rs](../godot/engine/src/rules.rs) | Yes |
| A bullet looks for a unit where its picture is. Just after Cover or a push that is not its cell | It looks at the cell | Likely | [flight.rs](../godot/engine/src/flight.rs) | Yes |

## Abilities

| Where | What happens | What one would expect | Sure? | Repeated in | Compared |
|---|---|---|---|---|---|
| `080A5AD0` | The amount of the third effect is read in the wrong place and is never nothing, so it ends statuses even when it does no damage | As for the first two effects | Sure | `cast.rs`, `nothing` | Yes |
| `083AD72C` | A quarter of the earlier amount is taken without sign. After healing, which is negative, the result is huge | A quarter, with its sign | Sure | [ability.rs](../godot/engine/src/ability.rs), `quarter_of_before` | Yes |
| `08134368` | Whether an ability hurts, for the reactions, is asked without the toss of a coin that some actions depend on | The toss that was already made | Likely | `ability.rs`, `hurts` | Yes |
| `083AD72C` | Stealing armor, helmet, shield or weapon gives as its amount a fixed number: 16, 17, 28, 38. The computer adds it to the value of the ability | No amount | Likely | `ability.rs` | In part |
| `08134C20` | The condition "a friend, but no judge" does not ask whether the target stands. Such an ability can be used on a fallen friend | Only who stands | Likely | `ability.rs`, `fits` | Yes |

## Moving

| Where | What happens | What one would expect | Sure? | Repeated in | Compared |
|---|---|---|---|---|---|
| `080CDD30` | Shoes are looked at after the status Frog, so a frog that wears Fairy Shoes still teleports | A frog walks | Likely | `rules.rs`, `mover` | Yes |

## Clock

| What happens | What one would expect | Sure? | Repeated in | Compared |
|---|---|---|---|---|
| Waking from Hibernate uses the rules of Petrify, which end nearly every status, good ones too | Rules of its own | Likely | [turns.rs](../godot/engine/src/turns.rs), `count_down` | Yes |

## Decisions of the computer

All are in [mind.rs](../godot/engine/src/mind.rs) of the engine, and the comparison with the original covers them, except where the
list below says otherwise.

| Where | What happens | What one would expect | Sure? |
|---|---|---|---|
| `080C12C8` | Cells are sorted "farthest first" by the x distance minus the y distance. A cell 5 away in x comes before one 5 away in both | The two distances are added | Sure |
| `080C61D8` | A `break` is missing after the order by MP, and the order by Defense follows. Every target is in the list twice | Each target once, by MP | Sure |
| `080C5BAC` | A Fight that heals more than the target is missing is cut to a positive number, and so it counts as harm | It counts as healing | Sure |
| `080C305C` | With a bow, a gun or a snowball, a unit that cannot walk accepts every cell in its row or column as its own. `080C456C` then finds that it cannot go there, and the turn is lost | Only its own cell | Sure |
| `080C305C` | With a bow, it only tries the lower way of the arrow. A target that only the higher way reaches is left alone | Both ways, as when the arrow is shot | Likely |
| `080C3648` | When a better cell is found within reach, the place remembered for a later turn is forgotten and not put back | It is kept | Likely |
| `080C1D2C`, `080C1E8C` | For a unit in the area that the ability was not weighed for, the code reads through an empty pointer, in the BIOS. It gets a negative number, so the unit counts as one that the ability helps: an enemy there spoils an attack, a friend there makes it look better | The unit is left out | Sure |
| `080C8984` | A unit alone on its side takes the middle of its friends from memory that nobody has written | Its own cell | Sure |

### Not repeated exactly

- `080C8984`: what is in that memory cannot be known, so the engine takes the cell of the unit itself.
- `080C1D2C`, `080C1E8C`: what the BIOS answers depends on what it did last. After an interrupt, the usual case, the number is
  negative, and the engine always takes that. After a call of a BIOS function it would be positive.

## Related

Odd rules that are not mistakes, like the random number that only chooses how a blow looks, are in the [battle rules](battle_rules.md).
