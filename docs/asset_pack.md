# Asset files and the compiled pack

Editable game assets for the EUR ROM, and the single file the game loads them from. Text,
items, jobs, abilities, missions and unit palettes are supported. This is the format reference; to make a mod,
start with [Making mods](modding.md). Plan and open work:
[asset pipeline checklist](development/ASSET_PIPELINE_TODO.md).

```text
verified dataset  ->  asset files (JSON, PNG, WAV)  ->  pack  ->  game
   read-only           people edit these           recomp assets build      --assets PACK
```

## Compatibility rules

User decision, December 12, 2026. They bind since release 1.3.0 of December 15, 2026, the first public one that accepts mods.
Everything it exports and reads is mod API 1. The development version has level 2.

1. **Mods ship as asset files, never as packs.** A pack fits one game version, so the game
   builds it from the files. `--assets` accepts the folder directly for this reason.
2. **A published format version never changes.** An incompatible change gets a new schema
   name, such as `ffta-text-2`, and the same release ships a converter from the previous
   one. Old files then keep loading without work from their authors. Adding an optional
   field does not need a new version.
3. **Mods declare a level.** `api` in `mod.toml` names the mod API level it was written for. `MOD_API` in
   `crates/recomp/src/mod_info.rs` rises with every addition to the files or to `mod.toml`, and the table in
   [the guide](modding.md#mod-api-level) tells what it brought. `OLDEST_MOD_API` only rises if a format is dropped.
   `id`, `api`, `name`, `version` and `description` are required, so that mods can name exact versions of each other.
   New API levels must also define their cross-mod identity and collision contract
   before acceptance: asset namespaces and stable IDs, ownership and merge rules,
   authorized override/reference behavior, option-specific claims, dependency
   and version/update handling, persistent/save implications and required
   diagnostics/tests. Reuse the generic dependency graph and loader machinery;
   add category-specific logic only when a new namespace needs different
   identity or collision semantics.
4. **Names are permanent.** Locale codes, table names and entry numbers do not change after
   publication. A better title is added beside the name. Named songs, samples and effects receive numbers when mods
   are combined. New item numbers are fixed in cartridge saves. New language selections are also saved as numbers.
5. **One frozen sample mod per version** stays in `crates/recomp/fixtures/assets/` and must
   keep loading. The samples contain original text only. `crates/recomp/fixtures/mods/` has the same for `mod.toml`.
6. **Tests keep the list of published names.** `crates/recomp/fixtures/assets/published_names.txt` has 1,430 fields and words with
   what they stand for. A test fails if one disappears or changes meaning, and if a new one comes without a higher `MOD_API`.
   To add names, raise `MOD_API`, add a part for the new level at the end of the list, and tell it in the guide.
   Write new files, areas and releases also in `config.json` of the [index of mods](https://github.com/DragonautMk/ffta-mods).

| What changes | Effect on a mod |
|---|---|
| Dataset or extractor | None |
| Pack layout | None: the game builds a new pack |
| A native system replaces original code | None intended: limits may grow, not shrink |
| Asset file format, compatible addition | None |
| Asset file format, new version | Converted on load |
| A change of meaning that cannot be converted | The author must update it; avoid these |

## Change a line of text

```sh
recomp assets export <dataset> my-assets     # writes JSON: game data, and text in all languages
# copy the files to change into another folder, keep only the entries you edit
recomp assets build <dataset> my-edits my.ffpack
recomp play <rom> --assets my.ffpack        # or --assets my-edits
```

`<dataset>` is an extracted `e392` dataset folder, the one with `manifest.toml`. The exported
files are game data: keep them out of commits and packages.

`my-edits/text/it/strings/menu_labels.json`:

```json
{
  "schema": "ffta-text-1",
  "locale": "it",
  "table": "strings/menu_labels",
  "entries": { "0008": "Cammina" }
}
```

- A folder may hold only the changed files, and a file only the changed entries. Entries
  equal to the original are ignored.
- The path must match `text/<locale>/<table>.json`. Unknown files, keys, locales and tables
  are errors, so a typing mistake is never skipped in silence.
- The build reports every problem at once and then stops. The previous pack stays in place.
- Export refuses an existing folder, so it cannot overwrite edits.
- `--assets` takes a pack or the edit folder itself. `play`, `runc` and
  `frames` accept it. A folder is compiled at the first start and again after a change to the mods,
  the program or the ROM. The last 8 results stay in `mods` inside the folder of the extracted
  game data; deleting them is safe.
- `recomp assets inspect <pack>` lists what a pack changes.

## Change an item

`my-edits/data/items.json`, schema `ffta-items-1`:

```json
{
  "schema": "ffta-items-1",
  "items": { "0265": { "buy_price": 1234, "defense": 19 } }
}
```

Keys are item numbers, `0001` to `0375`. Every field is optional, and an absent field keeps
its original value.

| Field | Meaning |
|---|---|
| `name` | English name, as a label. Edit the real one in `text/<locale>/strings/names.json`; a different value here is an error |
| `type` | `sword`, `blade`, `saber`, `knightsword`, `greatsword`, `broadsword`, `knife`, `rapier`, `katana`, `staff`, `rod`, `mace`, `bow`, `greatbow`, `spear`, `instrument`, `knuckles`, `soul`, `gun`, `shield`, `helm`, `ribbon`, `hat`, `armor`, `clothing`, `robe`, `shoes`, `armlets`, `accessory`, `consumable` |
| `buy_price`, `sell_price` | 0 to 65535 gil, independent of each other |
| `attack`, `defense`, `magic_power`, `magic_resistance`, `speed`, `evade`, `move`, `jump` | Bonus, -128 to 127. Original items go from 0 to 87 |
| `element` | `none`, `fire`, `wind`, `earth`, `water`, `ice`, `lightning`, `holy`, `dark` |
| `range` | Reach in tiles, 0 to 9: 1 for most weapons, 2 for spears, 5 to 7 for bows, 8 and 9 for guns |
| `place` | `none`, `one_hand`, `two_hands`, `head`, `body`, `feet`, `arms`, `accessory` |
| `flags` | Any of `dual_wield`, `one_hand`, `two_hands`, `discount`, `shop_stage_1`, `shop_stage_2`, `shop_stage_3`, `random_any_stage`. The list replaces the original one |
| `effects` | Up to three [worn effects](#worn-effects) |
| `ability_set` | Which [set of abilities](#change-what-jobs-and-items-teach) the item teaches, 0 for none |
| `random_category` | Category for random rewards, 1 to 30; 0 keeps the item out of them |
| `attack_sprite`, `attack_palette` | The weapon drawn during an attack: a [sprite](#change-a-sprite) from 1 to 184, 0 for none, and `blue`, `red` or `green`. The small pictures in the menus are [item icons](#change-an-item-icon) |

- `discount` is proven in the shop: with it the Bronze Helm costs 350 instead of 500 in the
  tested town, without it 500.
- The `shop_stage` flags decide the stock: with only `shop_stage_1` the Bronze Helm leaves the
  shop of a late save.
- `random_any_stage` lets random rewards include the item at every shop stage. The original sets it
  on 17 Mythril weapons and 14 consumables.
- Numbers that point to other tables may not exceed the largest original one, because the
  game does not check them.
- The description number and four unused bytes are not exported. Edit descriptions as text: the
  help of item N is entry N - 1 of `archives/archive_24`.

### Worn effects

| Names | Effect |
|---|---|
| `absorb_`, `nullify_`, `halve_`, `weak_`, `boost_` + `fire`, `wind`, `earth`, `water`, `ice`, `lightning`, `holy`, `dark` | Reaction to an element, or stronger attacks with it. If items disagree, the first of absorb, nullify, halve, weak wins |
| `immune_` + `frog`, `stop`, `slow`, `charm`, `disable`, `immobilize`, `berserk`, `blind`, `confuse`, `doom`, `sleep`, `petrify`, `ko`, `silence`, `poison` | Protection from one status |
| `immune_all` | Protection from all of them |
| `immune_group_1` | KO, petrify, confuse, berserk, stop, charm, sleep |
| `immune_group_2` | Zombie, blind, silence, frog, poison, slow, immobilize, disable, doom |
| `immune_group_3` | Petrify, frog, confuse, poison, blind, silence |
| `better_steal`, `drain_hp`, `remove_doom`, `heal_target`, `auto_raise`, `auto_reflect` | As named |

## Add an item

`data/new_items.json`, schema `ffta-new-items-1`, adds weapons, shields, clothes, accessories and consumables. A new item starts as a copy
of an original one, `like`, and `values` has the [fields](#change-an-item) that differ.

```json
{
  "schema": "ffta-new-items-1",
  "items": {
    "0601": {
      "like": "0001",
      "name": "Wolf Fang",
      "description": "A short sword with the\nbite of a wolf.{wait}{clear}",
      "translations": { "it": { "name": "Zanna di lupo" } },
      "values": { "attack": 40, "buy_price": 1200, "effects": ["boost_dark"] }
    }
  }
}
```

| Field | Meaning |
|---|---|
| key | The number of the item, `0601` to `0999`. Saves keep it, so never change it after you publish |
| `like` | An original item, `0001` to `0375`. Required. Like one of `0362` to `0375` the new item is a [consumable](#a-new-consumable) |
| `name` | Required, in English. Do not write it inside `values` |
| `description` | The help in the menus, with the [markup](#markup) of the texts. Without it the item has that of its model |
| `translations` | `name` and `description` in `de`, `fr`, `es` and `it`. A missing one is in English |
| `values` | Fields of `data/items.json`. Without `type`, jobs that can wear the model can wear the new item |
| `ability` | Only for a consumable: fields of an ability of [`data/abilities.json`](#change-a-job-ability-or-mission) that differ from those of its model. Not `name` |

- `graphics/item_icons/0601.png` is its picture, with the rules of the [item icons](#change-an-item-icon). Without it the item has that of its model.
- To sell it, give it a `buy_price` and the `shop_stage` flags. Those of the model count when `flags` is absent. A late save looks only at `shop_stage_3`.
- The units of [battles](#change-the-units-of-a-battle) and of a [new game](#a-new-game) can wear it, and the clan can have it at the start.
- A shop shows at most 255 weapons, shields, headgear, armor or other items. The build counts them.
- The bag has room for 361 different items. The original has exactly that many, so with new ones a clan cannot own one of each.
- Missions, [random items](#random-items), the treasures of the [map](#the-world-map) and the gifts of clan skills can give it: write its number where they
  take an item. A battle with a clan leaves it like any item that shops sell at that moment, or with `random_any_stage`.
- Clans do not ask for it or offer it.
- Without the mod, its items leave the bag, the units and the rewards when a save is loaded. The file keeps them until the player saves.

### A new consumable

A new item like one of `0362` to `0375` is used with the Item command in battle. It gets its own row in that menu, after the
original ones and before Draw Weapon, and its own ability, a copy of the model's: number 347 for the first one, 348 for the next,
in the order of the item numbers. Its name in the menu is that of the item.

```json
"0601": {
  "like": "0362",
  "name": "Mega Potion",
  "values": { "buy_price": 900, "sell_price": 450 },
  "ability": { "power": 200 }
}
```

- At most 7 new consumables: the Item menu then has 22 rows, which were seen in battle. The menu has no known room for more.
- A use takes one from the bag. It sits among the 361 places of the other items, not in the 14 places of the original consumables.
- Shops show it with the consumables, and the player can sell it there. `sell_price` is that of the model unless `values` has it.
- Enemies with the Item command use the new abilities as well, as they use the original ones.
- Not yet seen in game: stealing it, a law against items and the auto-battle of a unit that has it.

## Change a job, ability or mission

Four files with the same form as items: every field is optional, and `name` is a label.

| File | Schema | Keys | Real names are in |
|---|---|---|---|
| `data/jobs.json` | `ffta-jobs-1` | `jobs`, 100 entries | `strings/names` |
| `data/characters.json` | `ffta-characters-1` | `characters`, 93 entries from 0002 | `strings/story_names` |
| `data/new_characters.json` | `ffta-new-characters-1` | `characters`, IDs 0095–10093 (0129–0189 require API 11, 0190–9999 require API 12, 10000–10093 require API 14) | Name in the definition |
| `data/abilities.json` | `ffta-abilities-1` | `abilities`, 344 entries | `strings/menu_labels` |
| `data/missions.json` | `ffta-missions-1` | `missions`, 511 entries | `strings/mission_names` |

```json
{
  "schema": "ffta-missions-1",
  "missions": { "0260": { "information_fee": 2000, "reward_gil": 12400 } }
}
```

Several entries can share a name: three jobs are called Judgemaster. The number is the identity.

**Jobs**

| Field | Meaning |
|---|---|
| `move`, `jump`, `evade` | Up to 8, 4 and 100. Equipment and abilities add to them |
| `base_*` | Starting statistics: `hp`, `mp`, `speed`, `attack`, `defense`, `magic_power`, `magic_resistance`. The last four go to 4095, the others to 255 |
| `growth_*` | Growth per level for the same statistics, 0 to 255 |
| `status_defense` | Resistance to status effects, 0 to 255 |
| `innate_element` | One of the item elements |
| `affinity_*` | Reaction to each element: `weak`, `normal`, `nullify`, `absorb`, `resist` |
| `unarmed_attack`, `ai_priority` | Attack without a weapon; hint for computer-controlled units |
| `throws_snowballs` | Fight is a throw at up to 4 cells, whatever the unit holds. On the seven jobs of Snowball Fight |
| `never_turns` | The sprite always shows the same side. On two totemas, Box, Statue and Sphere |
| `movement_mode`, `movement_class` | [How the unit crosses the map](#movement) |
| `clan_palette`, `enemy_palette` | `blue`, `red` or `green`: the [palette](#change-a-unit-palette) of the job's sprite on each side |
| `equipment_set` | What the job can wear: a set of [`data/equipment.json`](#what-jobs-can-wear), 0 for nothing |
| `job_requirement` | Row of the original table behind [`data/job_requirements.json`](#what-a-job-requires), which is easier to change |

`growth_*` counts tenths of a point per level: 84 gives 8 points and a 40% chance of one more.

#### Movement

| `movement_mode` | The unit |
|---|---|
| `walk` | Goes from cell to cell. Other units can stop it |
| `fly` | Passes over units and obstacles, like the Ahriman |
| `teleport` | Appears on the cell, like the Vampire and with Fairy Shoes |

| `movement_class` | Where |
|---|---|
| `wade` | Enters water and stands one step lower. Most units |
| `dry` | Never enters water |
| `water_walk` | Stays on the surface, as with Feather Boots |
| `hover` | Crosses water and lava |
| `climb` | Ignores height, but never enters water, as with Galmia Shoes |

Shoes with one of these effects win over the job. Both fields also have `none`, which only two jobs without battles use.

**Abilities**

| Field | Meaning |
|---|---|
| `mp_cost`, `power` | 0 to 255 |
| `ap_cost` | AP to master it, in steps of 10 up to 1270, for every race that can learn it |
| `element` | One of the item elements |
| `weapon_required` | `none`, `any`, `spear`, `bow` |
| `targeting_mode` | [How you choose the target](#targets-of-an-ability) |
| `horizontal_range` | Distance in tiles, 0 to 15. `weapon`: that of the weapon. `direction`: you choose only a side |
| `vertical_range` | Greatest difference of height, 0 for no limit, or `weapon` |
| `horizontal_area` | How many cells it hits: 1, 2, 4, 5 for a cross, 13 for a cross with two steps; `line`, `all` |
| `vertical_area` | Greatest difference of height inside the area, 0 for no limit |
| `effect_1` to `effect_4` | What it does, in this order: [numbers of effects](#effects-of-an-ability) from 2 to 210, or 1 for none |
| `self_target`, `offensive`, `physical`, `reflectable`, `stealable`, `ignore_confusion`, `allowed_in_link_battle` and 8 other switches | `true` or `false` |
| `announcement` | [Message](rom_data_gameplay.md#the-list-is-the-post-action-banner-queue) that may appear after the action, such as "The laws have changed!". The game checks first that it applies |
| `ai_behavior`, `ai_priority` | Hints for computer-controlled units |

#### Targets of an ability

| `targeting_mode` | You choose | Original example: range, area |
|---|---|---|
| `cursor` | A cell in range | Cura: 4, 5 |
| `everyone` | Nothing: all units | Prominence: 0, `all` |
| `around_user` | Nothing: the cells next to the user | Whirlwind: 0, 4 |
| `breath` | A side | Fire Breath: `direction`, 4 |
| `pierce` | A side | Piercethrough: `direction`, 2 |
| `line` | A side | Earth Render: `direction`, `line` |
| `rush` | A side | Chocobo Rush: `direction`, `line` |

The fields must agree, so copy all five from an ability that works as you want. Then change the numbers: range 15 covers most maps.
`none` belongs to Doublecast, which opens another list.

The numbers that earlier exports wrote for these words, such as 64 for `all`, still work.

#### Effects of an ability

`effect_1` to `effect_4` point to `data/effects.json`, schema `ffta-effects-1`. They are applied in that order. 1 is no effect.
Each effect from 0002 to 0210 answers four questions:

```json
{
  "schema": "ffta-effects-1",
  "effects": {
    "gravity": { "target": "anyone", "action": "damage", "chance": "hit", "amount": "half_hp" },
    "recoil": { "target": "user", "action": "poison", "chance": "if_first_hit", "amount": "none" }
  }
}
```

An ability with `"effect_1": "gravity"` and `"effect_2": "recoil"` takes half of the target's HP, and poisons the user if it hits.

- **Abilities share effects.** `abilities` is a label with the first six that use one, and how many more there are. Effect 0063 is
  the plain damage of 89 abilities, so to change one ability, give it another effect.
- **New effects get a name** instead of a number, and need all four fields, as above. Abilities
  in the same mod use the local name; with Mod API 4, a dependent mod can use
  `mod-id:effect-name`. A directly dependent mod can also use that qualified
  name as an effect entry to override selected fields.
  [How names work](modding.md#new-songs-sounds-and-effects).
  They go to the 17 places that no ability uses: 0209 and 0210, which are empty, and the 15 with an empty label.
- The animation stays that of the ability, with the words it shows. Abate with another effect still says "Stop".
- The computer-controlled units judge an ability by its actions, so they should know how to use a new mix. We have not seen it in game.

`target`: which of the units in the area take the effect. Only `judges` reaches a judge.

| Value | Units |
|---|---|
| `anyone`, `user`, `others` | All, the user, all but the user |
| `enemies`, `allies`, `enemy_people` | By side, seen from the user. People are the units that are not monsters |
| `undead`, `not_undead` | Undead units are hurt by healing: Cure has one effect for each group |
| `people`, `monsters`, `dragons`, `not_dragons` | By kind |
| `fallen_not_undead` | Knocked out units, for revival. The common ones above need a unit that stands |
| `level_multiple_of_3`, `level_multiple_of_5_not_undead`, `level_multiple_of_5_undead` | By level |
| `level_digit_of_user_not_undead`, `level_digit_of_user_undead` | The last digit of the level is that of the user's |
| `level_digit_of_day` | The last digit of the level is that of the day of the month |
| `tossed_side`, `tossed_side_not_undead` | One of the two sides, as for the Gadgeteer's coin |
| `blade_holders` | Who carries a blade, for Resonate |
| `coverable_allies`, `soul_monsters`, `not_judges`, `judges`, `none` | Cover; the monsters of a Morpher's soul; Friend; Abate; nobody |

`chance`: whether it happens.

| Value | Chance |
|---|---|
| `always`, `never` | 100%, 0% |
| `hit`, `hit_doubled`, `hit_halved` | The usual accuracy; twice and half of it |
| `hit_not_protected` | The usual accuracy; never on bosses and other protected units |
| `hit_thrown`, `hit_near_death` | Throw and Hurl; only when the user has a tenth of their HP or less |
| `status` | Accuracy of bad statuses, where immunity and `status_defense` count |
| `status_halved`, `status_any` | Half of it; 100% if at least one status can work |
| `support`, `support_not_protected` | 100% if the target can have the status; the second never on protected units |
| `if_first_hit`, `if_second_hit` | 100% if that effect of the same ability worked |
| `status_if_first_hit`, `status_if_second_hit` | The same, then the chance of `status` |
| `steal`, `steal_ability`, `destroy`, `drop_weapon` | The actions with the same names |
| `remove`, `capture`, `gaze`, `morph` | Oust and Parley; Capture; Stare, which needs the two face to face; a Morpher's souls |

`amount`: how much. `power` of the ability counts in `damage`, `healing` and what comes from them.

| Value | Quantity |
|---|---|
| `none` | For statuses and whatever has no quantity |
| `damage`, `damage_x2`, `damage_x3`, `damage_x4`, `damage_half` | The usual damage, multiplied |
| `damage_random`, `damage_slight` | From half to one and a half times; a tenth of the user's level and a few points |
| `healing`, `drain`, `damage_to_mp` | The usual healing; damage up to what the target has; the same for MP |
| `half_hp`, `quarter_hp`, `random_part_of_hp`, `nine_tenths_of_hp` | Of the HP the target has now. The third goes from a quarter to three quarters |
| `max_hp`, `max_mp` | All the HP or MP of the target |
| `full_hp`, `half_of_full_hp` | The same for a revived unit |
| `hp_of_user`, `lost_hp_of_user` | The HP of the user now; those lost |
| `same_as_before`, `quarter_of_before`, `recoil` | Part of what the effect before did. `recoil` is a quarter, at least 1 |
| `fixed_30`, `fixed_80`, `fixed_999` | Always that number |
| `defeated_x10` | Ten times the units that the target has defeated, for Karma |
| `jp` | JP given by the judges' abilities and JP Gift |
| `thrown_item`, `hurled_item`, `gil_by_damage`, `gil_by_max_hp` | Throw; Hurl; Mug; Aim: Wallet |
| `steal_weapon`, `steal_shield`, `steal_armor`, `steal_helmet`, `steal_accessory`, `steal_ability`, `steal_gil`, `steal_exp`, `steal_jp` | What the action `steal` takes |

`action`: what happens. `damage`, `restore_hp`, `damage_mp`, `restore_mp`, `drain` effects and `reduce_hp` need an `amount`.

| Group | Values |
|---|---|
| HP, MP and JP | `damage`, `restore_hp`, `damage_mp`, `restore_mp`, `reduce_hp`, `swap_hp_mp`, `hurl`, `doom_archer`, `revive`, `revive_fully`, `kill`, `add_jp`, `give_jp` |
| Bad statuses | `poison`, `blind`, `silence`, `sleep`, `confuse`, `charm`, `berserk`, `frog`, `petrify`, `stop`, `slow`, `disable`, `immobilize`, `doom`, `addle`, `zombie`, `bind`, `bad_breath`, `aim_vitals`, `acid` |
| Good statuses | `haste`, `protect`, `shell`, `regen`, `reflect`, `auto_life`, `astra`, `boost`, `advice`, `expert_guard`, `conceal`, `defend`, `hibernate`, `quicken`, `cover` |
| Statistics | `attack_down`, `magic_down`, `defense_up`, `defense_down`, `resistance_up`, `resistance_down`, `speed_down`, `lower_defenses`, `raise_all_stats`, `mow_down` |
| Remedies | `cure`, `cure_all`, `cure_poison`, `cure_blind`, `cure_silence`, `cure_frog`, `cure_petrify`, `cure_zombie`, `cure_disable`, `cure_immobilize` |
| Remove statuses | `dispel`, `soundwave`, `hastebreak` |
| Equipment and gil | `steal`, `steal_money`, `destroy_weapon`, `destroy_armor`, `drop_weapon`, `draw_weapon`, `munch`, `pay_gil` |
| Others | `push`, `reset_turn`, `remove`, `capture`, `control`, `morph`, `change_element`, `change_law`, `reveal`, `abate`, `yellow_card`, `clear_yellow_card`, `none` |

Some originals have a number in place of a word. `chance` 5 does the same as `if_first_hit`, 27 and 28 the same as `always`,
`amount` 14 the same as `fixed_999`, and `target` 1 takes everyone who stands.

#### Statuses and actions

`data/status_rules.json`, schema `ffta-status-rules-1`, says what each action of the
[effects](#effects-of-an-ability) and each reaction does with the statuses of its target:

```json
{
  "schema": "ffta-status-rules-1",
  "actions": { "damage": { "stopped_by": ["knocked_out", "petrify", "protect"] } },
  "reactions": { "counter": { "removes": ["conceal"] } }
}
```

- `stopped_by`: if the target has one of these statuses, the effect does not happen. Its chance is 0, and the
  computer-controlled units know it.
- `removes`: these statuses end when the effect happens. Almost every action ends `conceal`, and harmful ones end `astra`.
- A list replaces the whole original one. An absent list stays as it was.
- Undead monsters count as `zombie`.
- Actions have the names of the `action` table above. Reactions are `last_quicken`, `last_haste`, `last_berserk`,
  `catch`, `reflex`, `block_arrows`, `strikeback`, `counter`, `return_fire`, `bonecrusher`, `return_magic`,
  `dragonheart`, `damage_to_mp`, `auto_regen` and `absorb_mp`.
- An action and its effects share one rule. To change it for one ability only, give that ability another action.

The 44 statuses: `knocked_out`, `quicken`, `auto_life`, `regen`, `astra`, `reflect`, `petrify`, `berserk`, `frog`,
`poison`, `blind`, `zombie`, `conceal`, `defend`, `boost`, `hibernate`, `advice`, `mow_down`, `morph`, `cover`,
`doom`, `haste`, `slow`, `stop`, `shell`, `protect`, `sleep`, `silence`, `confuse`, `charm`, `immobilize`,
`disable`, `addle`, `expert_guard`, `speed_down`, `attack_up`, `attack_down`, `magic_up`, `magic_down`,
`defense_up`, `defense_down`, `resistance_up`, `resistance_down`, `control`.

**Mind the table of Abate.** Its row stops at every status, because judges have none.

**Missions**

| Field | Meaning |
|---|---|
| `rank` | Rank shown in the pub. Rank 0 is never offered there |
| `icon`, `behavior` | `dispatch`, `battle`, `free_area`, `special`; kind of mission as a code: 0 dispatch, 1 clan encounter, 2 to 5 battles and story |
| `information_fee`, `reward_gil` | In steps of 200 up to 51000. The pub discount applies to the fee |
| `reward_ap` | In steps of 10 up to 2550 |
| `reward_clan_points` and eight skill rewards such as `reward_combat_points` | 0 to 255 |
| `reward_item_1`, `reward_item_2` | Item number, 0 for none, 376 to 502 for a mission item, 601 to 999 for a [new one](#add-an-item), `random_1` to `random_7` or `random_mythril`: lists of 20 items |
| `reward_card_1`, `reward_card_2` | Law card number, 0 for none, or `random` |
| `recruit` | [Who may ask to join](#recruits) |
| `month`, `listing_days` | Month code of the offer, 0 for any; days it stays listed, 0 for no limit |
| `condition_*`, `on_success_*`, `on_failure_*` | [Conditions and results](#mission-conditions-and-results) |
| `repeatable`, `repeat_delay_days`, `retry_delay_days` | Whether a completed mission returns and after how long; days before a failed one returns, 0 for never |
| `priority` | Listed first, and even when 64 missions are already listed |
| `availability_days`, `clear_condition`, `clear_count` | Days to finish it and how it is won: `battle`, `days`, `battles`, `enemies`, `none` |
| `required_item_1`, `required_item_2`, `required_skill`, `required_skill_level` | What the clan needs |
| `consume_item_1`, `consume_item_2` | Whether the required item is used up |
| `dispatch_*` | Jobs, skill, excluded item and threshold for dispatch missions |
| `scene`, `territory` | Number of the [scene](#scenes-of-missions), 0 for none; area the mission belongs to, 0 to 30 |
| `cancellable` | The clan may give it up |
| `hidden_in_clan_list` | Once accepted, it is missing from the clan's Mission List. The pub still shows it |
| `withdrawn_by_mission_383` | Accepting mission 383, Memories, removes it |
| `hide_item_reward_1`, `hide_item_reward_2`, `hide_card_reward_1`, `hide_card_reward_2` | The pub hides the reward |

### Scenes of missions

`data/scenes.json`, schema `ffta-scenes-1`, holds 255 scenes. The `scene` of a mission chooses one, and several
missions may share it. `missions` lists them; it is only a label.

| Field | Meaning |
|---|---|
| `place` | Place of the world map, 1 to 30; 0 for none |
| `first_event` | The [event](#change-an-event) that starts the scene; 0 for none |
| `battle` | The [battle](#change-the-units-of-a-battle), 0 for none |
| `clan_battle` | For a fight against a clan: the battle with its members. The ground then comes from the `battle` of the place where the clans meet |
| `clan` | The opponents. 1 to 50 are the entries of `strings/clan_names`, where you can rename them, and of the [clans](#clans). 0 for none |
| `leaders_talk` | The leaders say something before the fight |
| `silent_enemies` | Only your leader speaks |
| `clan_fight` | The fight is one of those against the clans that walk on the map |

### Clans

`data/clans.json`, schema `ffta-clans-1`, holds the 58 clans that the `clan` of a scene can name: 1 to 50 and
115 to 122. Those with `meeting` first talk to you on the world map. You choose between two answers: the first
accepts, the second starts the fight.

```json
{
  "schema": "ffta-clans-1",
  "clans": { "0036": { "asks_for": "gil", "asks_count": 5, "gives": 10, "gives_count": 2 } }
}
```

Here the Blue Geniuses ask for 1,000 gil and give two Victor Swords.

| Field | Meaning |
|---|---|
| `name_entry` | Entry of `strings/clan_names` |
| `place`, `fixed_place` | Place of the world map where the clan appears, 0 for any; it stays there |
| `meeting` | The clan talks before the fight |
| `request_speaker`, `request` | Who speaks first, and the entry of `archives/archive_05` with the words |
| `answers` | Entry of `archives/archive_04` with your two answers |
| `asks_for`, `asks_count` | What the first answer costs: an item or mission item by number, `"law_card_174"`, or `"gil"`. 0 for nothing. Gil are counted in units of 200 |
| `gives`, `gives_count` | What you receive, written the same way |
| `accepted_speaker`, `accepted`, `after_accepted` | If you can pay: who replies, the entry of `archives/archive_03`, and what follows |
| `missing_speaker`, `missing`, `after_missing` | If you cannot pay: the same, with `archives/archive_02` |
| `peace_fails_mission` | The mission fails when it ends without a fight. If false, you get its rewards |
| `on_peace`, `on_peace_value` | Event value that changes when it ends without a fight, and its new value. 0 for none |

- A speaker is `"job_0022"`, `"character_0002"` or `"none"`. The face comes from that job or character.
- What follows is `settled` or `none` (no fight), `fight`, or `leave`. After `missing`, `leave` always fails the
  mission; after `accepted` it is the same as `settled`.
- The text entries go up to 50. Clans 1 to 30 have no meeting in the original game.

### Mission conditions and results

A mission is offered when its three conditions are true. `condition_1` is a number and
`condition_1_value` the value to compare; number 0 means no condition.

| Number | What it is | True when |
|---|---|---|
| 1 to 1535 | Story event, on or off | it equals the value, 0 or 1 |
| 767 + N | Story event "mission N completed" | as above |
| 1536 and up | Counter | it is at least the value |

`on_success_1`, `on_success_2`, `on_failure_1` and `on_failure_2` use the same numbers. The `_change`
field is `set`, or for counters also `add` and `subtract`; `none` does nothing.

Counter **1664** with `set` and a number from 1 to 30 gives the clan that [region](#the-world-map) to place on the map.

### Rumors of the pubs

`data/rumors.json`, schema `ffta-rumors-1`, came with mod API 2. It says when each of the 91 rumors, `0000` to `0090`, is told.
Entry N has its text in entry N of `archives/archive_13` and its title in entry **N + 1** of `strings/misc_labels`:

```json
{
  "schema": "ffta-rumors-1",
  "rumors": { "0010": { "told": true, "town": "cyril", "told_from": 770, "told_from_value": 1 } }
}
```

| Field | Meaning |
|---|---|
| `name` | Label: the original title |
| `told` | Whether the rumor exists. With `false` no pub has it |
| `town` | `any`, or the only town that tells it: `cyril`, `sprohm`, `muscadet`, `cadoan`, `baguba_port` |
| `told_from`, `told_from_value` | Condition that starts it. 0 and 0: told from the beginning |
| `told_until`, `told_until_value` | Condition that ends it. 0: never ends |

- The conditions have the numbers of [missions](#mission-conditions-and-results): 1 to 1535 are events, on or off, with value 0 or 1; from 1536
  they are counters, true when they reach the value.
- **Reading a rumor** turns on event 1281 + N, so a rumor can wait for another: 1291 is the one of entry `0010`. Missions and events can use the
  same number.
- **Free places** for new rumors: `0010`, `0014`, `0015`, `0021`, `0023`, `0050`, `0069`, `0073`, `0075`, `0077`, `0079`, `0081`, `0083`, `0087` and
  `0089`. Their original text is only "dummy". Entries `0000` to `0005` have no text either, but the game can tell them.
- A changed free-slot record or body claims its rumor ID; the loader reports independent claims,
  including changes in different languages. A directly required dependent can edit that rumor.
  A shared title alone needs an explicit API 5 claim. API 5 asset requirements can name the original
  mod and rumor so an update that removes or reassigns it is diagnosed; see the
  [modding guide](modding.md#rumors-of-the-pubs). New uses of a claimed rumor's read flag in supported
  mission, rumor, clan and event fields require its owner. Historical uses and unclaimed flags retain
  their usual meaning. Save ownership and other flag consumers still need work.
- A pub lists them by number, 64 at most; those after are not shown. A rumor not read yet has the sign NEW.
- End the text with `{wait}{clear}`, and each earlier page with `{more}{clear}`.

### Recruits

After the mission the game draws one candidate from a list. The clan needs a free place.

| Name | Candidates |
|---|---|
| `human`, `bangaa`, `nu_mou`, `viera`, `moogle` | One race. Half of the draws offer nobody |
| `fighters`, `mages`, `skirmishers` | Jobs of one kind, any race. About one draw in three offers somebody |
| `basic_jobs`, `advanced_jobs` | 48% and 26% |
| `eldena`, `cheney`, `littlevili`, `pallanza`, `quin`, `lini` | One character, 20% |
| `ezel`, `babus`, `ritz`, `shara`, `cid` | Story character. They also need story events, and join once |
| `from_items` | Decided by the mission items used; without one, nobody |
| `default` | As `from_items`, otherwise `basic_jobs` |

The percentages are for an ordinary mission. Some mission items add 5 to 20 points to every
candidate, as [their file](#mission-items) says. The "Wanted" and "Help?" missions, 123 to 127 and 360 to 364, double every weight.

`data/recruits.json`, schema `ffta-recruits-1`, came with mod API 2. It changes the candidates of the first five rows of this table.
Here the Paladin of `human` comes 40 times out of 100 instead of 4, five levels above the clan and with two abilities:

```json
{
  "schema": "ffta-recruits-1",
  "lists": {
    "human": { "04": { "chance": 40, "level": 5, "abilities": ["First Aid", "Nurse"] } }
  }
}
```

| Field | Meaning |
|---|---|
| `name` | Label: the original job or character |
| `chance` | Out of 100 in an ordinary mission. What the list leaves below 100 is the chance that nobody comes; above 100 is an error |
| `character` | `none`, an original recruit name such as `eldena` or `ritz`, or a qualified `mod-id:key` with API 9 |
| `job` | Job number, 2 to 43. It also decides the race |
| `level` | Added to the average level of the clan, from -3 to 99 |
| `abilities` | Already mastered, by English name. Ordinary recruits accept up to two. Qualified recruits accept abilities from the character's race with API 16 |
| `equipment` | API 16 qualified recruits. Five item numbers in battle-template order, with 0 for an empty position |

A qualified recruit uses the selected definition from the same mod or its
dependency graph. The compiler emits the candidate and the matching EUR
dispatch together. The original level calculation applies, and the offer
is suppressed while the same character is in the clan. The character
definition supplies the job. With API 16, this candidate can add a loadout:

```json
{
  "schema": "ffta-recruits-1",
  "lists": {
    "quin": { "01": { "character": "sky-crew:vaan", "equipment": [1, 0, 0, 0, 0], "abilities": ["First Aid"] } }
  }
}
```

The original constructor applies the equipment and learned ability flags
when creating the recruit. Equipment goes through its usual item checks.

On EUR, append numbered entries after a list's original candidates, up to
candidate `9999`. Each appended entry needs a qualified `character` and an
explicit `chance`. Numbering is consecutive, using the same two-digit
minimum as existing entries. Existing and appended chances share the same
100-point budget. The game's mission modifiers also apply to appended
candidates. A list can contain more candidates than have a nonzero chance
in an ordinary draw.

- The export shows how many candidates each list has, from 1 to 26. Their number cannot change: use chance 0 for those you do not want.
- A new job of another race needs its `abilities` too, even if empty.
- `ezel`, `babus`, `ritz`, `shara` and `cid` have their own job and abilities, so leave out both fields.
- A mission chooses its list with [`recruit`](#change-a-job-ability-or-mission).

### A new game

`data/new_game.json`, schema `ffta-new-game-1`, came with mod API 2. It holds what the clan owns when a new game starts:

```json
{
  "schema": "ffta-new-game-1",
  "gil": 20000,
  "items": { "0001": 1, "0362": 20, "0373": 0 }
}
```

| Field | Meaning | Original |
|---|---|---|
| `gil` | 0 to 99,999,999 | 5,000 |
| `items` | Copies of each item, by item number, 0 to 99 | `0362` 10, `0367` 4, `0373` 4, `0375` 2 |

- Items that you do not write keep the original number; 0 takes one away.
- The bag counts also what the units wear, so a weapon of a starting unit shows more copies than this number.
- The **units of a new game** are those of battle `0028` in [`data/battles.json`](#change-the-units-of-a-battle): change them or add more,
  on free ground.
- Saved games do not change.

### The rules of the game

`data/rules.json`, schema `ffta-rules-1`, came with mod API 2. It holds numbers of the rules that count for everybody:

```json
{
  "schema": "ffta-rules-1",
  "mission_ap": 200,
  "experience": 150,
  "enemy_level": 3
}
```

| Field | Meaning | Values | Original |
|---|---|---|---|
| `mission_gil` | Percentage of the gil that a mission or a battle with a clan pays, up to 999,999 gil | 0 to 1000 | 100 |
| `mission_ap` | Percentage of the AP, in steps of 10 up to 990 AP | 0 to 1000 | 100 |
| `experience` | Percentage of the experience that units of the player learn from an action, up to 100 points | 0 to 1000 | 100 |
| `enemy_experience` | The same for units that the computer plays | 0 to 1000 | 100 |
| `hit_bonus` | Points added to the chance to hit of the player's units | -100 to 100 | 10 |
| `enemy_hit_bonus` | The same for units that the computer plays | -100 to 100 | 0 |
| `critical_bonus` | Points added to the chance of a critical blow of the player's units | -100 to 100 | 0 |
| `enemy_critical_bonus` | The same for units that the computer plays | -100 to 100 | 0 |
| `enemy_level` | Levels added to the units that follow the average level of the clan; the result stays from 1 to 50 | -49 to 49 | 0 |
| `damage` | Percentage of the HP that blows and abilities of the player's units take, up to 999 | 0 to 1000 | 100 |
| `enemy_damage` | The same for units that the computer plays | 0 to 1000 | 100 |
| `fall_damage` | Percentage of the HP that a fall takes from the player's units | 0 to 1000 | 100 |
| `enemy_fall_damage` | The same for units that the computer plays | 0 to 1000 | 100 |
| `turn_mp` | MP that come back to the player's units when their turn starts | 0 to 999 | 5 |
| `enemy_turn_mp` | The same for units that the computer plays | 0 to 999 | 5 |
| `judge_points` | Percentage of the judge points that the player's units get for a defeat. Nobody has more than 10 | 0 to 1000 | 100 |
| `enemy_judge_points` | The same for units that the computer plays | 0 to 1000 | 100 |
| `healing`, `enemy_healing` | Percentage of the HP that abilities, items and absorbed blows give back, by who uses them | 0 to 1000 | 100 |
| `regen`, `enemy_regen` | Percentage of the HP that Regen gives to the unit that has it | 0 to 1000 | 100 |
| `poison`, `enemy_poison` | Percentage of the HP that Poison takes from the unit that has it | 0 to 1000 | 100 |
| `turn_cost`, `enemy_turn_cost` | Charge that a turn takes. The game adds the speed of each unit to its charge until one reaches 1000 | 100 to 1000 | 500 |
| `move_cost`, `enemy_move_cost` | Charge that a turn with a move takes besides | 0 to 1000 | 200 |
| `action_cost`, `enemy_action_cost` | Charge that a turn with an action takes besides | 0 to 1000 | 300 |

- Percentages round down, but an action that teaches something teaches at least 1 point and one that hurts or heals at least 1 HP, unless the
  percentage is 0.
- The original formula for experience is 10 points, and 2 more or less for each level of difference, from 1 to 100.
- The chance to hit is that of Fight and of each effect of an ability, also of those that help: with -100 a cure fails too. What has chance 0
  from the start never hits. The chance on the screen does not count these points, as in the original.
- The original fall takes one eighth of the maximum HP for each level of height beyond the jump of the unit plus one. The rule counts for the unit that falls, whoever pushed it. Units that the original protects from falls stay protected.
- `damage` counts for Fight, reactions, weapons thrown and the [effects](#effects-of-an-ability) that take HP. Healing, poison and falls have their own rules. The
  forecast on the screen shows it, and the computer knows it when it chooses what to do.
- The charge never goes below 0, so costs above 1000 in all change nothing more. With `move_cost` and `action_cost` 0 a unit that waits gains
  nothing over one that moves and acts.
- `enemy_level` counts for the units with `level` 0 in [`data/battles.json`](#change-the-units-of-a-battle), guests too. Units with a level of
  their own keep it, and so do those already created when you load a save.
- Two mods that set the same field follow the [order of the list](modding.md): the later wins.

### The world map

`data/world_map.json`, schema `ffta-world-map-1`, came with mod API 2. It holds the kind of the 30 regions, how often clans appear in them
and the treasures that the clan finds when it places one:

```json
{
  "schema": "ffta-world-map-1",
  "regions": { "12": { "kind": "forest", "clan_weight": 6, "place": 15 } },
  "clan_chances": { "0": 80 },
  "two_alike": { "forest": 499 },
  "other_treasures": { "11": 20 }
}
```

| Part | Meaning |
|---|---|
| `regions` | `01` to `30`. `name` is a label |
| `kind` | `plains`, `forest`, `desert`, `water`, `mountain`, `cave`, `town` or `jagd`. It decides the treasures and the picture on the map |
| `clan_weight` | 0 to 100: how often a new clan chooses this region, compared with the others on the map. 0 is never |
| `place` | 1 to 30: the [place](#places-of-the-map) where the region goes by itself when the clan gets it. 0, as in the original, lets the player choose |
| `clan_chances` | Percentage for a new clan to appear, by how many are already on the map, `0` to `3` |
| `four_alike`, `three_alike`, `two_alike`, `two_and_two`, `other_treasures` | Item of each treasure |
| `places`, `roads` | [Where the places are, and the roads between them](#move-places-and-roads) |
| `palettes` | Colors of the [pictures of the map](#draw-the-world-map) |

**Treasures.** When the clan places a region, the game looks at it, at its neighbours and at theirs. For each one it counts the kinds of the
regions **linked to it by a road and already on the map**. The kind of the region itself does not count.

| Neighbours | Treasure |
|---|---|
| 4 | `two_and_two` if they are two pairs, such as two towns and two forests: `town_forest`. `four_alike` if all are alike |
| 3 | `three_alike` if all are alike |
| 2 | `two_alike` if they are alike |
| 2 to 4, in any other case | One of the 21 `other_treasures`, at random |
| 1 | Nothing |

- A place with a treasure for two neighbours can later get another for three, and another for four. Each comes once.
- The symbol of the region then shakes, and its menu has "Treasure Hunt".
- Treasures are item numbers: 1 to 375, or 376 to 502 for [mission items](#mission-items) 1 to 127. `four_alike` of `plains` is 0 in the original game.
- A kind that a part does not list cannot have that treasure. The export shows all the keys.
- Saves remember the place in the list, not the item, so a mod also changes the treasures that wait in an old save. Those already taken stay taken.

#### Places of the map

With `place`, the game still says which region the clan got. Then the cursor goes to the place and the region is put there, with its treasures.

- If another region is already there, as in an old save, the player chooses as usual. Regions already on the map stay where they are.
- Two regions cannot have the same place.
- Bervenia Palace, Cyril, Giza Plains and Ambervale have no `place`, because the game puts them on the map by itself. Their four places are not free.
- Positions are in squares of 8x8 pixels, from the top left corner of the map. You can [change them](#move-places-and-roads).

| Place | Position | Roads to | Always |
|---|---|---|---|
| 1 | 2, 9 | 2, 3 |  |
| 2 | 7, 6 | 1, 3, 4 |  |
| 3 | 8, 11 | 1, 2, 5, 30 |  |
| 4 | 14, 4 | 2, 5 |  |
| 5 | 13, 10 | 3, 4, 6, 29 |  |
| 6 | 19, 7 | 5, 7, 8 |  |
| 7 | 17, 13 | 6, 10, 29 |  |
| 8 | 22, 11 | 6, 9, 10 |  |
| 9 | 26, 8 | 8 | Ambervale |
| 10 | 23, 16 | 7, 8, 11, 12 |  |
| 11 | 19, 19 | 10, 13, 26 |  |
| 12 | 27, 18 | 10, 13 |  |
| 13 | 24, 22 | 11, 12, 14 |  |
| 14 | 26, 28 | 13, 15, 17 |  |
| 15 | 19, 24 | 14, 16, 18, 26 |  |
| 16 | 20, 29 | 15, 17, 19 |  |
| 17 | 22, 33 | 14, 16, 20 |  |
| 18 | 14, 26 | 15, 19, 23, 25 | Cyril |
| 19 | 15, 32 | 16, 18, 21 |  |
| 20 | 13, 36 | 17, 21, 22 | Giza Plains |
| 21 | 9, 31 | 19, 20, 23 |  |
| 22 | 5, 33 | 20, 24 |  |
| 23 | 7, 27 | 18, 21, 24 |  |
| 24 | 1, 29 | 22, 23, 25 |  |
| 25 | 8, 22 | 18, 24, 26, 27 |  |
| 26 | 13, 20 | 11, 15, 25, 28 |  |
| 27 | 3, 20 | 25, 28, 30 |  |
| 28 | 8, 18 | 26, 27 | Bervenia Palace |
| 29 | 11, 15 | 5, 7, 30 |  |
| 30 | 4, 14 | 3, 27, 29 |  |

#### Move places and roads

In the same file. Here place 11 moves, the road from place 10 takes a new way, and a road joins places 26 and 29 instead of 29 and 30:

```json
{
  "schema": "ffta-world-map-1",
  "places": { "11": { "position": [18, 16] } },
  "roads": {
    "16": { "path": "190,150 170,140" },
    "45": { "between": [26, 29] }
  }
}
```

| Field | Meaning |
|---|---|
| `places`, `position` | Top left corner of the sign of 16x16 pixels, in squares of 8x8: 1 to 27 across, 2 to 40 down |
| `roads`, `between` | The two places that the road joins. `[0, 0]` takes the road away |
| `path` | Points where the clan passes, in pixels of the map, from the first place to the second. The middles of the two places are added by themselves |

- You need only the points where the road bends: between two points the clan goes straight. The export lists every step.
- Without a `path`, the road of a place that moves keeps its shape and follows it. A road between other places is straight.
- **The lines on the map are in its picture**, not here. [Draw them again](#draw-the-world-map) along the `path`, and the circle where the place is now.
- The longer a road is, the longer the clan takes on the screen. The search for the way compares these lengths.
- There are 45 roads, and no more. A place can have four. Every place must be joined to the others.
- A road has 255 steps at most, and no point can be more than 127 pixels away, across or down, from the place with the lower number.
- [Treasures](#the-world-map) follow the roads, so other roads change which regions are neighbours.

#### Draw the world map

`graphics/world_map/` came with mod API 2:

| Picture | Size | Content |
|---|---|---|
| `land.png` | 240x352 | Land, sea, roads and the circles of the places |
| `relief.png` | 240x352 | What the game mixes over the land: mountains, grid, letters and the word Ivalice |
| `bervenia_palace.png` | 80x24 | Put over the land at 32,144 once Bervenia Palace is on the map |
| `ambervale.png` | 32x32 | The same for Ambervale, at 192,64 |

- The four pictures together have 639 different squares of 8x8 pixels. The original leaves about fifty free, and those that you paint over are free
  too. Squares that repeat, also mirrored, count once. The build tells when there are too many.
- Each square uses one of the three `palettes` of `data/world_map.json`. A color near to one of the palette becomes that one. For other colors,
  change the palette. `lcd_a`, `lcd_b` and `tv` are for Color Mode, and `all` sets the three together.
- If you change a palette, you can still draw with the colors of the export: they become the new ones.
- What you draw on the land under the two small pictures disappears when the game puts them. Change those too.
- The game loads the map when you enter it. A save state made on the map shows the old picture until you open a menu such as Party.
- The signs of the regions are in [`graphics/interface/world_map_objects.png`](#change-panels-and-signs). Two mods can paint different squares.

### Mission items

`data/mission_items.json`, schema `ffta-mission-items-1`, came with mod API 2. It says what the 127 mission items do when the clan takes them
on a mission. Entry N is item N + 375, with its name in entry N + 498 of `strings/names`:

```json
{
  "schema": "ffta-mission-items-1",
  "mission_items": {
    "0124": { "attack": 20, "boosts_fire": true, "recruit": "viera", "recruit_chance": 10 }
  }
}
```

| Field | Meaning |
|---|---|
| `attack`, `defense`, `magic_power`, `magic_resistance` | Percentage added to the units of the clan in battle, 0 to 100 |
| `boosts_fire`, `boosts_wind`, `boosts_earth`, `boosts_water`, `boosts_ice`, `boosts_lightning`, `boosts_holy`, `boosts_dark` | Attacks of the clan with this element find the target one step weaker to it |
| `recruit` | The [list](#recruits) of who may ask to join, for missions with `recruit` `from_items` or `default`. `nobody` for none |
| `recruit_chance` | Points added to each candidate of the list, 0 to 100 |

- The percentages of the two items of a mission add up. They do not count in link battles.

### Random items

`data/random_items.json`, schema `ffta-random-items-1`, came with mod API 2. It holds the lists behind the rewards `random_1` to `random_7` and
`random_mythril` of `data/missions.json`, with 20 items each:

```json
{
  "schema": "ffta-random-items-1",
  "lists": { "random_1": { "01": 20, "02": 20 } }
}
```

- The values are item numbers, 1 to 375, or [new items](#add-an-item). The 20 places are equally likely, so writing an item twice makes it come twice as often.
- The item is drawn when the mission is offered. Missions already offered in a save keep theirs.

`clan_battles` says what the clans that walk on the world map leave when you beat them. These battles have no mission:

```json
{
  "schema": "ffta-random-items-1",
  "clan_battles": [9, 27, 37]
}
```

- It is a list of item numbers, 1 to 375 or [new](#add-an-item), each as likely. An empty list leaves nothing. The gil, the AP and the law card stay random.
- Without it the game draws any item with the flag `random_any_stage` or the `shop_stage_*` of the moment: 66 items at first, 159 at the end.
  The export does not show it. Use it instead of those flags, which would also change the shops.
- The item is drawn when the battle is won, so a mod works at once in old saves. Of two mods that set the list, the later wins.

`thrown_from_level_01` to `thrown_from_level_45` are ten more lists of 20 places: what units throw with Throw and Hurl when the computer plays
them. Each list counts from that level of the unit up to the next list; `thrown_from_level_05` is for levels 5 to 9. An enemy throws any item of
the list without owning it. A unit of the player that the computer moves throws it only if the bag has one to spare.

### What jobs can wear

`data/equipment.json`, schema `ffta-equipment-1`, came with mod API 2. It has 34 sets, `01` to `34`, and each job names its set with
`equipment_set` in `data/jobs.json`:

```json
{
  "schema": "ffta-equipment-1",
  "sets": { "01": { "types": { "gun": true, "shield": false } } }
}
```

- `types` says whether the jobs of the set can wear each [type of item](#change-an-item). Types that you leave out stay as they are.
- `name` is a label with the jobs. Those named together share the set: Soldier and Official, or the White Mages of three races. Give a job another
  number in `data/jobs.json` to change it alone.
- `ribbon` is missing because the game decides it by race: all viera and nobody else. Three pieces of clothing and hats also stay for viera only.
- What a unit already wears stays on until the player changes it. The units of battles wear what `data/battles.json` says, without this check.
- **A weapon needs pictures.** A unit whose sprite has no action for that kind of weapon attacks as usual, but is not drawn during the attack. Give
  it one, for example the way it holds a sword, in the [animations](#change-an-animation) of its sprite. With this in
  `data/animations/0000.json`, the Soldier fires a gun:

```json
{ "schema": "ffta-animations-1", "actions": { "28": { "same_as": "21" } } }
```

`recomp assets check` names the jobs and characters that your mod leaves without the pictures for a weapon. It does not look at the weapons
that you put in the hands of single units in battles.

### What a job requires

`data/job_requirements.json`, schema `ffta-job-requirements-1`, came with mod API 2. It says what a unit must have mastered before it can change to
each of the jobs `0002` to `0043`:

```json
{
  "schema": "ffta-job-requirements-1",
  "jobs": {
    "0006": { "requires": { "0005": 4, "0004": 1 } },
    "0014": { "requires": {} }
  }
}
```

The Ninja needs four action abilities of the Thief and one of the Fighter, and the Dragoon nothing.

- `requires` replaces the whole list. It has two jobs at most, of the same race, each with the number of its **action abilities** to master.
  Reactions, supports and combos do not count.
- `{}` opens the job to everybody of that race. With a number higher than the abilities that a job teaches, nobody can take it.
- It counts for the menu Change Jobs. Enemies, recruits and units that already have the job keep it.
- A mod that sets `job_requirement` of a job in `data/jobs.json` cannot list the same job here.

### Story characters

`data/characters.json` holds the people of the story, from Marche (`0002`) to the Cid who joins the
clan (`0094`). One person can have several entries: town clothes, real world, battle version.

| Field | Meaning |
|---|---|
| `name_entry` | Entry of `strings/story_names`. 0 is nobody in particular; the export then shows an empty `name` |
| `base_job` | Job record that gives race, elements and starting statistics |
| `job`, `second_job` | Job at the start, and the job whose abilities fill the second command; 0 for none |
| `sprite`, `alternate_sprite` | [Sprites](#change-a-sprite) on land and in water; `alternate_sprite` 65535 means none |
| `clan_palette`, `enemy_palette` | `blue`, `red`, `green`, or `own_1` and `own_2` together with the next field |
| `clan_own_palette`, `enemy_own_palette` | A palette of the `special/` group loaded for this character |
| `portrait`, `portrait_palette`, `enemy_portrait_palette` | See [portraits](#change-a-portrait) |

### Additional characters

On the European ROM, a mod with `api = 6` can add a character for encounters.
Save a definition like this beside `mod.toml`, in `data/new_characters.json`.

```json
{
  "schema": "ffta-new-characters-1",
  "characters": {
    "0095": {
      "key": "aster",
      "template": 2,
      "name": "Aster",
      "fields": { "job": 2 }
    }
  }
}
```

Choose a free ID between `0095` and `10093` and keep that ID and its key for
future versions. IDs `0095–0128` require API 6, IDs `0129–0189` require API 11,
logical IDs `0190–9999` require API 12, and logical IDs `10000–10093` require
API 14. These ranges provide 9,999 definitions in the character catalog.
The key follows the same spelling rules as a mod ID and
belongs to the defining mod. `template` supplies the original job, portrait,
sprite and palette fields from one ID between 2 and 94. The optional
`fields` can change those fields as in `data/characters.json`. The loader
assigns the name entry from the new ID. Enter plain text in `name`, using
characters present in the font. The name is shared across the original
languages.

Set `"character": "example-mod:aster"` on a unit in `data/battles.json`. Replace
`example-mod` with the ID from the defining mod's `mod.toml`. A separate battle
mod must require that mod directly or through another required mod. Numeric
battle selectors still work for ordinary units and original characters.

Two independent mods cannot claim the same number. To change another mod's
character, add a direct `requires` entry for its owner and give the same
number and key in your definition. Include `"owner": "example-mod"`, a
template and a name. The owner stays attached to the ID, including when you
choose an override in a profile. A battle reference fails when a selected
option removes its definition. Use `recomp assets check` to validate the
set of mods and its options.

To start a new game with added members, append units to battle `0028` with
their character references. Give each new starting unit a `job` (0 uses the
character's job), an `x` and `y`, and set `"enemy": false`.

Definitions with IDs `0095–0189` keep those runtime slots. For logical IDs
`0190–10093`, only characters referenced by the selected battles, recruit lists
or speakers use a slot. The compiler visits referenced logical IDs in numeric
order and assigns the highest available slot in `0095–0189` first.
When any selected mod declares API 13 or later, the compiler can then assign
slots `0190–0243` in descending order for a total of 149 additional characters.
With API 15 it can assign another eleven slots, `0244–0254`, in descending
order. This provides 160 authored slots at a time, including fixed IDs. The
last eleven slots use story-name entries 256–266 via the wide name lookup.
This pool is separate from the number of characters that can join the clan.

On EUR, profiles can link more battle characters by reusing encounter slots.
One campaign profile can reference all 9,999 authored identities across its
content with API 15 or later. For example, add ID `10093` with key
`last-guest` to the `characters` object of `example-mod/data/new_characters.json`.
Use `"character": "example-mod:last-guest"` in the encounter. The highest
authored ID is `10093` because numbering begins at `0095`. The live pool
and the Party roster keep their own capacity limits.
When there are too many references for the fixed pool, the compiler keeps
direct IDs, starting-clan members and characters with custom Party art in
fixed slots. It assigns slots to other qualified battle characters during
encounter construction, to recruits when the original weighted selection
chooses them, and to speakers when the event runs their `say` commands.
`recomp assets check` reports these as temporary encounter slots. The paged
save layout records temporary bindings referenced by the
saved clan or suspended battle and preserves the selected roster capacity.
Keep the matching compiled assets for binding-bearing saves.

Packs that add characters use [separate cartridge saves](save_backups.md#character-mod-ownership).
Saves retain each occupied runtime slot and its owning mod and key. Changing
the set of linked characters may change these assignments. The loader
rejects a save when its recorded assignments are missing or have changed.
Use qualified character references for battle units, the starting clan,
post-mission recruits (API 9) and event `say` speakers (API 10). Numeric
event selectors keep their actor registry behavior. Clan capacity is selected
separately through [clan expansion](modding.md#clan-expansion).

Jobs have the same `sprite` and `portrait` fields. `sprite` accepts numbers that the table already uses.
A monster's sprite on a person works on the unit screen, but the party list has no small picture for
it and shows another unit.

### General rules

- A value that does not fit its step, such as 500 gil, is an error, not rounded.
- `move`, `jump` and the numbers that point to other tables stop near the largest original
  value. Fields described as codes accept only values that the original uses. These limits can be
  raised later without breaking a mod.

### Not exported

Every bit that an original record uses is either a field or in this list, and a test checks it.
The list in the code is `omitted` in `crates/gba-core/src/rom_data/record_assets.rs`.

| Table | Left out | Why |
|---|---|---|
| Jobs | Name entry | It belongs to the text format |
| Jobs | Race, unit kind, action set, redirect marker | Other tables depend on them |
| Jobs | Byte `02` | Purpose unknown |
| Jobs | Byte `2c` | [Initial ability](rom_data_gameplay.md#job-provided-initial-ability-eur) on one path. The row depends on the race list |
| Jobs | Byte `27` | Copy of `growth_magic_resistance` that no known code reads |
| Abilities | Animation, name and description entries | As above |
| Missions | Mission number | Identity of the record |
| Missions | Three-bit number across bytes `03` and `04` | 21 missions use this [location filter](rom_data_gameplay.md#mission-region-filter-eur). Changes to world placement remain untested |
| Missions | Byte `41` bit 1 | On 325 regular missions, off on encounters, "Help" defences and messages. A [getter](rom_data_gameplay.md#mission-bit-1-reader-search-eur) reads it. Its effect remains unknown |
| Missions | Byte `42` bit 3 | On story messages only: skips the usual arrival on the world map |
| Scenes | Byte `07` bit 0 | The game tests the [whole byte](rom_data_gameplay.md#scene-byte-and-script-mode-eur). A battle override and the event exit also affect whether a restart is requested |
| Scenes | Byte `08` bit 2 | [Marks a unit](rom_data_gameplay.md#scene-flag-and-unit-marking-eur) when the lookup succeeds. The effect in play remains unverified |
| Clans | Byte `01` bits 2 to 4 | How the clan walks on the world map. The single values are not settled |
| Clans | Byte `0d` bits 0 to 3 | Two codes, purpose not settled |
| Laws | Byte `0d`, 1 to 8 | Kind of crime kept with the record of the unit. Its use is not settled |
| Laws | Byte `02` bits 1 to 5 | No known code reads them |
| Clans | Byte `14`, kind of change; byte `1a`, number of the record | No known code reads them |
| Progress | The event that titles 1 to 4 need | Its other uses are not settled |
| Progress | Number of a title, number of a gift | Identity of the record |
| Progress | Three bytes after each dispatch chance | No known code reads them |
| Mission items | Byte `08`, on three items; byte `0f`, on two items | No known code reads them |
| Mission items | Item number and name entry | Identity of the record; text format |

## Change what jobs and items teach

In this game each race has one list of abilities. A job teaches a run of rows of its race's list, and an
item teaches single rows to single jobs. `data/ability_lists.json` has all three:

```json
{
  "schema": "ffta-ability-lists-1",
  "lists": {
    "human": { "02": { "ability": "Firaga", "ap_cost": 100 } }
  },
  "jobs": {
    "0002": { "last": 12 }
  },
  "item_sets": {
    "0001": { "teaches": [ { "job": 2, "ability": "Firaga" }, { "job": 13, "ability": "First Aid" } ] }
  }
}
```

| Part | Field | Meaning |
|---|---|---|
| `lists` | `ability` | Any ability of any race, by its original English name. An action replaces an action, a reaction a reaction, and so on |
| `lists` | `kind` | Label: `action`, `reaction`, `support`, `combo`; `monster_action` and `unused` for actions that behave differently |
| `lists` | `ap_cost` | AP to master it here, up to 1270. Without it, the one in `data/abilities.json` counts |
| `jobs` | `name`, `race` | Labels |
| `jobs` | `first`, `last` | Rows of the race's list that the job teaches. Two jobs may share rows |
| `item_sets` | `items` | Label: the items that use the set. Another item joins with `ability_set` |
| `item_sets` | `teaches` | Up to 9 pairs of job and ability. It replaces the whole set |

- Saves remember learned abilities by row. After the example, whoever had mastered Powerbreak, the
  original row 2, knows Firaga.
- The item sets that taught the old ability now teach the new one, because they point to the row.
- Lessons and [battles](#change-the-units-of-a-battle) may use the new name at once. The old name still
  means the same row.
- Sets 0214 to 0221 are not exported: in the original they name a job that does not exist and teach
  nothing. Feather Boots, Galmia Shoes and Fairy Shoes use three of them. A mod can fill them.
- A list cannot get longer. Rows have two digits or more, as in the export.
- `"Goblin #72"` is row 72 of the same list, for the few names that appear twice.

## Change a law

`data/laws.json`, schema `ffta-laws-1`, has the 85 laws and the calendar that gives each day its laws:

```json
{
  "schema": "ffta-laws-1",
  "laws": {
    "0020": { "forbids": "commands", "what": ["item", "steal"], "red_card": "knock_out" },
    "0056": { "forbids": "damage_above", "amount": 150 },
    "0021": { "forbids": "nothing" }
  },
  "calendar": { "1": { "01": 37 } }
}
```

| `forbids` | Also needs | An action breaks the law if |
|---|---|---|
| `nothing` | | Never |
| `commands` | `what`: commands | It belongs to one of these commands |
| `other_commands` | `what`: commands | It belongs to none of them |
| `elements` | `what`: `fire`, `wind`, `earth`, `water`, `ice`, `lightning`, `holy`, `dark` | It has one of these elements |
| `weapons` | `what`: weapon types of `data/items.json` | It strikes with one of these weapons |
| `statuses` | `what`: [statuses](#statuses-and-actions) | It gives one of them to somebody else |
| `any_status` | | It gives a bad status |
| `damage_to_races` | `what`: the races of `data/ability_lists.json` | It damages one of these races |
| `damage_above`, `damage_below` | `amount` | It does more, or less, damage |
| `healing_above`, `healing_below` | `amount` | It restores more, or less, HP |
| `ganging_up`, `copycat`, `fight`, `target_area`, `target_all` | | As the original law of that name says |

- `what` has up to seven words, and replaces the whole original list. An empty list forbids nothing.
- Commands have their English names, such as `white_magic` or `steal`. A wrong word gets the whole list as an answer.
- When you change `forbids`, also give its `what` or `amount`. With `nothing` they do not matter.
- `red_card`: the judge shows the red card at once, without a yellow one first, `never`, after a `knock_out`, or after a
  `knock_out_or_steal`.
- `recommends`: the law whose name the battle menu shows as a recommendation; 0 for none. It is only a hint: no code gives points for it.
- `rank` is from 0 to 7 and `category` from 0 to 9. The exchange of law cards uses them.
- `law_card` and `antilaw_card`: the game can give these cards of the law as a random reward.
- `name` is a label. Names are entries 626 to 710 of `strings/names`: the number of the law plus 625.
- `calendar` has seven lists of 20 days. The story moves from one list to the next. A battle has the law of the day, and
  later in the story also those of the next one or two days.
- Law 82 is special: the game looks at its place in memory. `damage_to_monsters` exists only there.
- Laws 31 and 32, `hp_at_least`, stop the game forever when a battle has them. The calendar refuses them until they forbid something else.
- Laws 26 to 29, `unused`, look for marks that no ability has.
- Some battles have fixed laws: 83, 83 and 84, 83 and 36, or 20.

## Change the growth of the clan

`data/progress.json`, schema `ffta-progress-1`, came with mod API 2. It has what the clan gains, what the towns offer, what
monsters eat, and missions done by one unit:

```json
{
  "schema": "ffta-progress-1",
  "clan_levels": { "05": { "skills": { "combat": 2, "track": 1 }, "shop_discount": 10 } },
  "skill_gifts": { "62": { "item": 375, "count": 3, "skills": { "appraise": 2 } } },
  "titles": { "07": { "battles": 100 } },
  "towns": {
    "cyril": { "cheaper": ["sword", "bow"], "more_items": { "05": 73 }, "fee_increase": 0, "fee_discounts": { "05": 25 } }
  },
  "monster_foods": { "0362": { "likes": { "goblins": 3 }, "up_to": 50 } },
  "dispatch_chances": { "fair": 200 }
}
```

The eight `skills` are `combat`, `magic`, `smithing`, `craft`, `appraise`, `gather`, `negotiate` and `track`. The export leaves out
those with 0. To take one away, write 0.

| Part | Entries | Fields |
|---|---|---|
| `clan_levels` | Levels `01` to `99` | `skills`: points added when the clan reaches the level, 0 to 99. `shop_discount`: percentage off while it has this level, 0 to 90, for items with the flag `discount` |
| `skill_gifts` | 64, `00` to `63` | `item`, 0 to 375 or [new](#add-an-item), and `count`, 1 to 99, given once when all the `skills` are high enough. `63` is empty in the original |
| `titles` | 51, `01` to `51` | `clan_level` 0 to 100, `battles`, `missions`, and `skills`, of which one is enough |
| `towns` | `cyril`, `sprohm`, `muscadet`, `cadoan`, `baguba_port` | `cheaper`: item types with another 10% off. `more_items`: items that the shop adds. `fee_increase` and `fee_discounts`: percentages on the fee of missions, 0 to 255 and 0 to 100 |
| `monster_foods` | Items `0362` to `0375` | `likes`, 0 to 31: how much the value of a monster in the Monster Bank rises for each one it eats. `up_to`, 0 to 100: no effect past this value |
| `dispatch_chances` | `best`, `good`, `fair`, `poor`, `worst` | Times out of 256 that a unit sent alone completes its mission, 0 to 255 |

- **Gifts:** the game takes the first in the list that is due, one for each result screen. A save remembers which ones were given, so
  a gift that a mod changes later does not come again. With `item` 0 there is nothing.
- **Titles:** the clan has the first title in the list whose conditions are all met. The game looks again after a mission, not at once.
  A title without conditions would hide those after it, so it is refused. With `clan_level` 100 a title never comes.
  `name` is a label: titles are entries 1 to 51 of `strings/clan_adjectives`.
- **Titles 1 to 4** also need an event of the game, which is not editable, so they stay rare whatever you write.
- **`more_items` and `fee_discounts`** are numbered by the free regions, from `01` to `30`, shown as Freed Areas in the clan menu. The
  shop has all the items up to the present number. The fee has the discount of that number alone, so fill all of them.
- **Fees:** a town asks `fee_increase` more while its own region is not free, and gives the discount afterwards.
- **`monsters`** are `goblins`, `flans`, `bombs`, `dragons`, `lamias`, `antlions`, `panthers`, `malboros` and `floateyes`.
- `best` means that the unit is above the `dispatch_threshold` of the mission. The others are up to 9, 29 and 49 points below it, or more.

## Change the units of a battle

`data/battles.json` holds the 2,850 units that the game places in its 442 battles. `missions` is a
label with the names of the missions that lead there; battles of events, clans on the map and tutorials
have none. Units keep their number, from `01`. Give only what changes:

```json
{
  "schema": "ffta-battles-1",
  "battles": {
    "0272": {
      "units": {
        "01": { "level": 3, "name_entry": 47, "item_1": 0 },
        "02": { "job": 64, "item_1": 0, "item_2": 0, "item_3": 0, "item_4": 0,
                "abilities": ["Bad Breath", "Counter"], "reaction": "Counter", "support": "none" }
      }
    }
  }
}
```

| Field | Meaning |
|---|---|
| `name` | Label: the original job |
| `character` | 1 for an ordinary unit, an original ID in `data/characters.json`, or a qualified [added character](#additional-characters) |
| `job`, `second_job` | Job numbers; the second one gives the second command, 0 for none |
| `level` | 0 follows the clan: the average level of all its units, give or take one |
| `level_variance` | Adds a random number from 0 to this one |
| `x`, `y` | Cell of the [map](#change-the-ground-of-a-map) where it starts |
| `facing` | `down_left`, `up_left`, `up_right` or `down_right` on the screen |
| `item_1` to `item_5` | Equipment, in any order; 0 for nothing. The build does not check that the job can wear it |
| `hidden_weapon` | Weapon that Draw Weapon may take out, and that Sensor and Mog Peek reveal. Usually one the player cannot get easily |
| `enemy` | Against the player, moved by the game |
| `leader` | Counts for the missions won by defeating the leader |
| `guest` | Fights beside the player without joining the clan |
| `name_entry` | Entry of `strings/story_names`; 0 for a random name |
| `title_entry` | Entry of `strings/names` shown in place of the job, such as 122 "Official" |
| `abilities` | What the unit has learned, including reactions, supports and combos |
| `reaction`, `support` | The equipped ones, or `none` |

- Abilities use the original English names, [written as in the lists](#change-what-jobs-and-items-teach),
  also when a mod renames them.
- An ability must belong to the unit's race. If the new job belongs to another race, give
  `abilities`, `reaction` and `support` again; the build says which are missing.
- `abilities` replaces the whole list. If two mods change the same unit's list, the last one wins.
- New units continue the numbers of the battle, up to `12`, and need at least `job`, `x` and `y`. Without
  other fields they are ordinary enemies without equipment or abilities, at the level of the clan. The
  original units cannot be removed, because events name them by number.
- Each new unit number belongs to its first valid mod within that battle. Another mod can edit it by
  directly requiring its owner. A mod adding a later number must require the mods supplying the preceding
  new units, directly or transitively; the selected options and winners must leave a complete, gapless list.
  Original units retain the usual merge rules.
- The game creates the units when the battle is prepared. A state saved during a battle keeps its own.

A battle also has fields of its own, beside `units`:

```json
"0315": { "player_units": 3, "player_places": "6,5 7,5 8,5 9,5", "player_facing": "down_right", "judge_place": "9,9" }
```

| Field | Meaning |
|---|---|
| `map` | Number in `data/maps.json`, 0 to 161. A story event can still choose another one |
| `player_units` | How many units the player can bring, up to 8 |
| `player_places` | Cells offered to them, as `x,y`, filled in this order. At least one for each unit |
| `player_facing` | Where they look at the start |
| `clan_places` | Cells for the clans met on the world map, taken at random. 10 to 16 |
| `judge` | `none`, `judge_1`, `judge_2`, `judgemaster` or `leslaie`, with the name they have in the game's data |
| `judge_place` | Their cell |
| `music` | Song number, unless an event chooses another. Most battles use 11 and 33 to 41; 0 leaves it to the event |
| `objective` | The goal shown at the start also affects [which actors the game counts](rom_data_gameplay.md#battle-objective-checks-eur). Values are `defeat_leader`, `defeat_all`, `survive`, `destroy_targets` and `snowball`. Only Snowball Fight uses `snowball`, with the same text as `defeat_all`. Events can test for `defeat_leader` with `if_defeat_leader`. Change the events together with the objective |

- Every place must be on free ground of the map: cells marked `.` or `~`. On a new `map` all the places and units of
  the battle are checked, so move those that the build names.
- A fight with a clan on the world map joins two battles. The one of the area, with odd numbers from 0171 to 0233,
  gives the map, the places and the judge. The one of the clan, such as 0272, gives the units and the music, and its
  `x`, `y` and `map` (147) are not used.
- Fights between two linked consoles have places of their own, which are not exported.

## Change the ground of a map

`data/maps.json`, schema `ffta-maps-1`, has the height and the kind of every cell of the 162 maps. `battles` is a
label with the battles that use the map.

```json
{
  "schema": "ffta-maps-1",
  "maps": {
    "0068": {
      "heights": { "05": " 5  5  4  2  2  2  6  2  3  3  3  2  2  2  2  -" },
      "ground": { "05": ".....#.....~...-" }
    }
  }
}
```

A row has 16 cells. Row `00` is at the back; `x` grows along it, down to the right on the screen, and `y`
grows with the rows, down to the left. Give only the rows that change.

| Ground | Meaning |
|---|---|
| `.` | Free |
| `#` | Nobody can stand there |
| `~` | Water: the unit stands one step lower |
| `%` | Blocked water |
| `^` | Lava: blocks everyone but floating monsters |
| `o`, `O` | Outside the field, plain or blocked |
| `-` | No cell. The height must be `-` too |

Heights go from 1 to 31. The [picture](#change-the-picture-of-a-map) of the map does not follow: units on a raised
cell stand in the air until you draw it. Some maps share their ground with others or start from them; an edit changes
only the maps that you name.

## Change the picture of a map

`graphics/maps/0000_back.png` to `0161_back.png` are the maps as you see them, and the `_front.png` files are what can
cover the units: trees, walls, the near edge of a step. Both have 512x512 pixels and lie on top of each other. Any ordinary
PNG works, and you need only the files that you change.

A cell at `x`, `y` with height `h` is a rhombus 32 pixels wide and 16 high. Its box has the corner at
`240 + 16 * (x - y)`, `256 - 8 * h + 8 * (x + y)`.

**To put an object on a cell**, draw it on the front layer and say to which cell it belongs, in `front` of
`data/maps.json`. This column on cell 8,8 of map 40 hides whoever stands behind it:

```json
{
  "schema": "ffta-maps-1",
  "maps": {
    "0040": {
      "heights": { "08": "11 11  6  6  7  7  2  2  7  2  2  2  2  -  -  -" },
      "ground": { "08": "........#....---" },
      "front": {
        "240,320": "8,8", "256,320": "8,8", "240,328": "8,8", "256,328": "8,8",
        "240,336": "8,8", "256,336": "8,8", "240,344": "8,8", "256,344": "8,8",
        "240,352": "8,8", "256,352": "8,8", "240,360": "8,8", "256,360": "8,8",
        "240,368": "8,8", "256,368": "8,8", "240,376": "8,8", "256,376": "8,8"
      }
    }
  }
}
```

- `front` divides the layer into pieces of 16x8 pixels. The key is the corner of a piece, the value its cell as
  `column,row`.
- A piece hides a unit that stands farther back **and** lower than the piece. The height is the one of the cell, so raise the
  cell of an object, and mark it `#` if nobody can stand there. The original maps do the same with their trees. To give
  another height write `column,row,height`.
- `always` hides every unit, `never` none. A piece that is not listed is always behind the units.

**Colors.** A map has up to 6 palettes of 15 colors, and each square of 8x8 pixels uses one of them. Most maps fill them all, so
draw with the colors of the map where you can. New ones take the places that nothing uses, in the three values of Color
Mode. Without a place, the build takes the closest color if it differs little, and otherwise stops and names the first square.

`data/map_palettes.json`, schema `ffta-map-palettes-1`, recolors a map without drawing. `palettes` has the number of the map, the
number of the palette and the lists of a [unit palette](#change-a-unit-palette):

```json
{
  "schema": "ffta-map-palettes-1",
  "palettes": { "0068": { "2": { "all": ["transparent", "#203010", "…14 more colors"] } } }
}
```

The PNG is drawn with the original colors, and this file then changes them.

**Squares.** A map can have 638 different squares of 8x8 pixels, counting both layers; equal ones count once. The build reuses
those that you replace, and most maps have room for 100 to 400 more.

Squares that you leave as they are keep their animation. What you draw over them stays still, unless you also draw the other pictures.

### Moving parts of a map

Running water, smoke and lights are a few pictures shown in turn. The first is the picture of the map. The others have the same name
with a letter for the animation and a number: `0068_back_a2.png`, `0068_back_a3.png`, `0068_back_a4.png`. Each is the whole layer at that moment.

`data/map_animations.json`, schema `ffta-map-animations-1`, has the order of the pictures and how long each one stays, in sixtieths of a second:

```json
{
  "schema": "ffta-map-animations-1",
  "maps": {
    "0040": { "a": [{"picture": 1, "time": 20}, {"picture": 2, "time": 20}, {"picture": 3, "time": 20}, {"picture": 2, "time": 20}] }
  }
}
```

**To make something move on a still map**, copy `0040_back.png` to `0040_back_a2.png` and `0040_back_a3.png`, draw on the copies, and
write the steps as above. Only the squares of 8x8 pixels that differ between the pictures move.

| Rule | Reason |
|---|---|
| A map can have the animations `a`, `b` and `c`, each with its own times | The game has room for four and breaks with one more |
| A square belongs to one animation | |
| All the pictures of a square together have up to 15 colors, from one palette of the map | The game changes the drawing, not the palette |
| Each step lasts at least 1 sixtieth for every 32 moving squares | The game copies 32 of them at a time. Equal squares count once |
| A moving square counts once among the 638 of the map | Its other pictures take no place there |
| Up to 64 pictures and 255 steps. An empty list, `"a": []`, stops the animation | |

If you change a square in the picture of the map, draw it in the other pictures too. The squares that you leave there as in the original
follow the picture of the map.

## Change a unit palette

`data/palettes.json`, schema `ffta-palettes-1`. Units do not have their own colors: almost all of
them share three palettes, so one edit recolors many units.

```json
{
  "schema": "ffta-palettes-1",
  "palettes": {
    "units/zombie": { "all": ["transparent", "#101008", "#5ac68c", "…13 more colors"] }
  }
}
```

| Palette | Used by |
|---|---|
| `units/blue`, `units/red`, `units/green` | All ordinary units. The job chooses one for each side with `clan_palette` and `enemy_palette`. The menus also use `units/blue` for the HP and MP labels and some item icons |
| `units/zombie`, `units/poison`, `units/berserk` | Any unit with that status. Poison shows while it takes damage |
| `units/grey` | Seen on a unit that is hit; other uses not settled |
| `special/mateus`, `adrammelech`, `ultima`, `exodus`, `famfrit`, `remedi` | That character only |
| `special/totema_alternate` | A second version of Mateus, Adrammelech and Famfrit |
| `interface/window` | Frames, titles and text of most windows. Colors 12 and 13 are the green of the frames |
| `interface/message` | The paper boxes of help and questions. Color 4 is the paper |
| `interface/objective`, `interface/objective_label` | The strip that says what to do when a battle begins, and TO WIN above it |
| `interface/target` | The small panel of a unit while you choose a target |

- Every list has 16 colors. The first is never drawn and stays `transparent`.
- `lcd_a`, `lcd_b` and `tv` are the three values of the Color Mode option. `all` covers the modes
  that you leave out.
- The console shows 32 levels per channel, so `#rrggbb` becomes the nearest color it has.
- `interface/window` and `interface/message` have no `lcd_b`: the game uses the colors of `lcd_a` there too.
- The game repeats the three common palettes and those two inside the palettes of the menus, with a darker version
  for units not selected in the party list. The build updates those too.
- [Portraits](#change-a-portrait) have their own palettes. Weapons, effects and the other interface
  colors do too, not exported yet. Neither are special palettes 0 and 1, of units 77 to 80, which have no name.

## Change a portrait

`graphics/portraits/0000.png` to `0102.png` are the faces of the menus, battles and dialogues. Replace
one with your own picture:

- 64x104 pixels, touching the bottom right corner, with a transparent background. Semi-transparent
  pixels become either visible or invisible.
- Up to 47 colors. An ordinary true-color PNG is fine.
- Up to 64 squares of 8x8 pixels may contain something, counted on a grid from the corner: a full
  64x64 picture, or a narrower and taller one. The game draws them with at most eight rectangles, so
  thin detached parts can be refused.
- The game mirrors the picture where needed.

`data/portraits.json`, schema `ffta-portraits-1`, has the colors:

- `portraits` shows who uses each picture, with which palettes. It is only information. To give a
  job or a character another picture, change `portrait` in `data/jobs.json` or `data/characters.json`.
- `palettes` holds 165 lists of 48 colors, written like the [unit palettes](#change-a-unit-palette).

A job has one palette for the clan and one for enemies. The PNG shows the first. If you use only
colors that are already there, both versions follow. New colors take free places in **all** the palettes
of that picture and all color modes, so a completely new face looks the same on both sides. To make
them differ, also edit the palettes, which win over the PNG.

### Add a portrait for an authored character

With API 17, save a PNG as `graphics/new_portraits/<mod-id>/<key>.png`.
Use the owning mod's ID in the path. Set `"fields": { "portrait": "mod-id:key" }`
on the [character definition](#additional-characters). If the image comes
from a library mod, declare that dependency in `requires`.

The image follows the same size, color and tile rules as a replacement. It
has its own palette, generated from the PNG for both sides and all color
modes. The compiler allocates up to 91 independent portraits from the
references in a European profile. Character definitions that use a named
portrait inherit the palette from the image. Existing numeric portraits
remain available in the same profile.

### Add a Party image for an authored character

With API 18, save a 32x40 indexed PNG as
`graphics/party_images/<mod-id>/<key>.png`. Use transparent index 0 and
visible indices 1–15. Party uses the character's in-game palette, so the PNG
palette is a preview and the indices determine the colors drawn. The 32x32
sprite uses the top of the image and the 32x8 sprite uses its bottom.

Set `"fields": { "party_image": "mod-id:key" }` in the character definition.
If another mod owns the image, add that mod to `requires`. The Party image
can be selected independently of the character's larger portrait.

## Change an item icon

`graphics/item_icons/0001.png` to `0521.png` are the small pictures of the menus: one 16x16 file for each item,
with its number. 1 to 375 are the items of `data/items.json`, 395 to 521 the mission items. 376 to 394 have
question marks, cards and unused boxes.

Draw with transparent and the 15 colors of one common [palette](#change-a-unit-palette): `blue`, `red` or
`green`. Any ordinary PNG works. The build keeps the icon's palette if it has all your colors, and otherwise
takes the one that does.

`data/item_icons.json`, schema `ffta-item-icons-1`, has the `name` of each icon as a label and its `palette`.
Change `palette` alone to recolor an icon without drawing:

```json
{
  "schema": "ffta-item-icons-1",
  "icons": { "0265": { "palette": "red" } }
}
```

The weapon swung in battle is another drawing, its [`attack_sprite`](#change-an-item).

## Change other menu pictures

These follow the same drawing rules as item icons.

| Folder | Size | Number |
|---|---|---|
| `graphics/interface_icons/` | 16x16 | 0000 to 0061, in the list below |
| `graphics/job_labels/<locale>/` | 32x16 | The job in `data/jobs.json`, 2 to 43: its face and short name. 0044 says MONSTER and 0045 EXPERT |
| `graphics/window_titles/<locale>/` | 8 high, 24 to 48 wide | 0000 HELP, 0001 NOTICE, 0002 MENU and so on: the titles on the border of windows |
| `graphics/objectives/<locale>/` | 16 high, 96 to 176 wide | 0000 to 0005: what a battle asks for, shown when it begins. 0004 is still Japanese |
| `graphics/status_signs/<locale>/` | 16x8, digits 8x16 | 0000 to 0032, in the list below |
| `graphics/menu_units/` | 32x40 | 0000 to 0041 are jobs 2 to 43, in order. Then a frog, Marche, Mewt, Ritz, Doned, Montblanc, Babus, Ezel, Shara, Cid, a sign and a gate |

These words are part of the drawing, so there is one file for each of `en`, `fr`, `de`, `it` and `es`. Each title and
objective has the size of its place on the screen, which differs between languages. Keep it.

| Status signs | Picture |
|---|---|
| 0000 to 0002 | HP, MP and JP, also in the panel of the unit that acts |
| 0003 to 0005 | Bar of HP and MP: left end, part that fills, full part. MP shows the same picture in red |
| 0006 to 0008 | Lv, Exp and TO |
| 0009 to 0018, 0019 to 0028 | The digits 0 to 9, twice: the second set is drawn 4 pixels lower |
| 0029, 0030 | Battle(s), in two halves |
| 0031, 0032 | A star with a slash, and two slashes |

The panels in battle take Lv, Exp, TO and their digits from the [interface sheets](#change-panels-and-signs).

Menu units stand in the party list and in the choice of a job. They are separate from the
[sprites](#change-a-sprite) that walk on the map and on the unit screen, so a new look for a job needs both.
They must keep their palette: the game gives them the one of the unit, set in `data/jobs.json`.

`data/interface_icons.json`, schema `ffta-interface-icons-1`, has the `palette` of each interface icon. Icons
37 to 41 have none, because the screens choose it; they are exported in blue.

| Interface icons | Picture |
|---|---|
| 0000 to 0004, 0008 to 0012 | Two sets of five framed marks, for kinds of abilities |
| 0005 to 0007, 0013 to 0019 | Chests, masks, plants, scroll, sword, flag, two people, question mark |
| 0020 to 0027 | Eight framed tools |
| 0028 to 0030 | NEW, check mark, red card |
| 0031 to 0036 | Tabs of the item lists: helmet, armor, weapon, shield, accessory, item |
| 0037 to 0045 | NEW and other short words, round or plain |
| 0046 to 0061 | Eight elements in pairs: left part, then the rest |

## Change panels and signs

`graphics/interface/` has the loose pieces of panels, signs and menus, put together as the screens show them. Paint over them.

| Sheet, in the folder of each language | Pieces |
|---|---|
| `title_menu.png` | New Game, Saved Game, Color Mode, Language, Push START |
| `world_map_bars.png`, `world_map_places.png` | Clan funds and day, AP, FORBIDDEN and RECOMMEND; places and Laws |
| `unit_menu.png` | Status screen and equipment: Move, Jump, Weapon, Magic, Speed, kinds of abilities, tabs of the items |
| `unit_panel.png`, `side_panel.png`, `target_panel.png` | Panels in battle: frame, Lv, Exp, TO, digits, HIT, damage |
| `placement.png` | Placing units before a battle: View, Info, To Battle!, Dispatch MODE |
| `objective_labels.png` | TO WIN |
| `item_list.png`, `party_menu.png`, `clan_menu.png`, `trade.png` | Signs of these menus |

| Sheet for all languages | Pieces |
|---|---|
| `languages.png` | Flags and names at the first start |
| `world_map_objects.png` | Places of the world map |
| `speech_box.png` | Corners and sides of speech boxes |
| `field_marks.png` | On the battle map: half of the small and of the large shadow of who jumps, half of the ring around the active unit, CARD, the gem above the active unit, small balls, drops, crests |

- Keep the size of the sheet, and draw only on the pieces. The screens decide where each square of 8x8 goes, so a word cannot
  become longer than its piece.
- Each square has the 15 colors of one palette. Use those that you see in that square. To recolor, change the
  [palette](#change-a-unit-palette): most pieces use `units/blue`, `units/red` or `interface/window`.
- **Grey pieces have other colors in the game.** Their palette is not known, or the game computes it, as for the places of the
  world map. Use the greys that you find there.
- Some words are cut into rows that do not stand together, because no screen showed them yet.
- Two mods can paint different squares of one sheet.

## Visual effects

`graphics/effects/teleport.png` has the frames of an effect on the battle map, and `data/visual_effects.json`, schema `ffta-visual-effects-1`,
says how they show. They are for other programs, such as the Godot version. **Mods cannot change them yet**: the build accepts them only as they are.
The effects of abilities are not there yet.

| Field | Meaning |
|---|---|
| `frames`, `frame_size` | Number of frames, 16 in a row, width and height of each |
| `origin` | Point of a frame that stands on the place of the effect |
| `animations` | Each with its place `at`, the picture when it begins, `start`, and its `steps`: a `frame` and its `time` in sixtieths of a second. The teleport has one for leaving and one for coming |
| `blends` | How the light changes: the first mix `from`, and `steps` with the `time` to reach the mix `to`. A mix is how much of the light to add and how much of the screen to keep, in sixteenths |

## Change a sprite

`graphics/sprites/0000.png` to `0247.png` are the units on the map and the weapons in their hands. Each
file is a sheet with every frame, 16 in a row, numbered from 0. Paint over the frames and keep the
width of the sheet.

- Use only the colors of the sheet: 15 and transparent. They are one of the
  [unit palettes](#change-a-unit-palette), and the game changes it for enemies, status effects and the
  weapon's `attack_palette`. Other colors are refused. Saving as true color is fine.
- Dark purple marks the places that the original frame does not use. You can draw there too.
- A frame can use as many squares of 8x8 pixels as `squares` says in `data/sprites.json`: 16, or 24 for
  large units. The build looks for the division that needs fewest. A drawing of 16x40 pixels needs 10
  when its edges fall on the squares.
- **New frames** go after the last one: in its free places, then in more rows at the bottom of the
  sheet. Nothing shows them until an [animation](#change-an-animation) does. Independent mods drawing the
  same new frame on the same sheet collide; a mod may edit that frame if it directly requires its owner.
  Edits to original frames keep their normal merge rules. An animation using another mod’s new frame
  must require its owner directly or transitively. The selected sheets must still supply the frame,
  including for cross-sheet steps and actions that use `same_as`.
- The shadow is part of the drawing.
- Many weapons share their slash effects. A shared frame is in the sheet of one sprite only, and
  changing it there changes it for all.

`data/sprites.json`, schema `ffta-sprites-1`, describes the sheets. It is only information:

| Field | Meaning |
|---|---|
| `used_by` | Jobs, characters and items that show the sprite. Change who uses it with `sprite` in `data/jobs.json` and `data/characters.json`, or `attack_sprite` in `data/items.json` |
| `palette` | Palette of the sheet |
| `frames`, `frame_size` | Number of frames, width and height of each |
| `origin` | Point of a frame that stands on the unit's place |
| `squares` | How many squares of 8x8 pixels a frame can have |
| `shared_frames` | Frames that other sprites also show |
| `borrows` | Sheets and frames with the rest of this sprite's pictures |
| `same_as` | Another number with the same pictures and animations |

Most units have two sprites: 0 to 123 on land and 188 to 247 in water. A new look needs both. Two mods
can change different frames of one sheet. Two mods that add frames to one sheet must use different
places, otherwise the later one wins and the conflict is printed.

### Add an independent sprite sheet

With API 19 on EUR, put an indexed PNG and a JSON description beside it in
`graphics/new_sprites/<mod-id>/`. Both files use the same key as their
basename. Set `"sprite": "mod-id:key"` in the fields of the
[authored character](#additional-characters). Use `alternate_sprite` to
choose its sheet in water. Add a library mod to `requires` when it owns
the files.

The JSON contains `frame_size`, `origin` and `actions`. Frames are cells
of equal size, numbered from zero left to right and top to bottom. The
origin is the pixel in each cell placed at the unit's location. Use index 0
for transparency and 1–15 for visible pixels. The game uses the character's
[unit palette](#change-a-unit-palette). A frame can occupy up to 16 squares
of 8×8 pixels.

`actions` uses the step lists and `same_as` syntax below. Steps refer
to frames on the new sheet. Supply front and back sequences for the basic
movement, hit, fallen, bare-hand and ability actions (00, 01, 02, 03, 05,
12–14, 17–18). The compiler also checks attack actions for weapons allowed
by the character's base, primary and secondary jobs, and by the effective
job of any encounter unit that references the character. Omitting `job`
on an existing unit keeps its original job selector. Set it to `0` to use
the character's own job. On both facings,
include signal 2 in action 02. Include signals 2, 1, 0, 3 in that order
for bare-hand and weapon attacks, using 2, 0, 3 for actions 26–28.

The EUR regression checks separate primary and alternate sheets above sprite
ID 255. In a retained Fight forecast, the original action controller runs
the equipped-weapon sequence and its four signals for either sheet after
the test puts the resolved ID into the existing actor. The original sprite
getters are checked separately with two live job values. During Giza Plains
deployment, the original constructor picks the compiled primary sheet when
the roster entry carries the authored character ID. Moving an authored unit
into the stream selects its alternate sheet, and cancelling the move restores
the primary sheet. When a character uses a named battle sheet, the Party uses
the current job's standing image by default. Change Jobs updates that preview,
and an explicit `party_image` supplies the character's own image.

## Change an animation

`data/animations/0000.json` to `0247.json`, schema `ffta-animations-1`, say which frames a sprite shows
for each action, in which order and for how long. The number is the one of the sheet.

```json
{
  "schema": "ffta-animations-1",
  "actions": {
    "00": {
      "front": [
        {"frame": 0, "at": [0, 8], "time": 30},
        {"frame": 42, "at": [0, 8], "time": 30}
      ]
    },
    "21": { "same_as": "13" }
  }
}
```

Each action has the unit seen from the front, `front`, and from behind, `back`. The game mirrors them for
the other two directions. `front_2`, `front_3`, `back_2` and `back_3` are further pictures shown at the same time, such as
the trail of a blade. Each one is a list of steps:

| Step | Meaning |
|---|---|
| `frame`, `at` | Show a frame, moved right and down by these pixels from the unit's place. Most originals use `[0, 8]` |
| `sheet` | With `frame`: take it from the sheet of another sprite, such as `"0184"` |
| `flip` | With `frame`: mirror it, `"x"`, `"y"` or `"xy"` |
| `layer` | With `frame`: in front of the unit if above 0, behind it if below |
| `at` alone | Move what is shown |
| `turn` | Mirror what is shown, `"x"` or `"y"` |
| `hide` | `true` hides it until the next `frame` |
| `signal` | Tell the battle that a moment has come. 0 is the hit: damage and effects start there |
| `time` | How long the step lasts, 1 to 255 sixtieths of a second. Every step needs it |

Standing and walking repeat. Most other actions stop at their last step.

| Rule | Reason |
|---|---|
| An animation keeps every `signal` of the original. Move it, do not remove it | The battle waits for it and would stop |
| `same_as` means that the action uses the animations of another one | It follows your changes to that one. Give it its own steps to separate it |
| You may add an action that the sprite does not have, up to the last number of its table | The table cannot grow |
| A weapon has its own animation, with the same signals and times as the unit that holds it | Change both, or the weapon no longer follows the hand |

`shows` tells when the game uses an action. It is only information, and only there when we know it:

| Units | Action |
|---|---|
| 00 to 03, 05 | Standing, walking, hit, weak, fallen |
| 12, 13, 14 | Attack with bare hands, knuckles or soul: target higher, at the same height, lower |
| 17, 18 | Preparing and using an ability |
| 20, 21, 22 | Sword, blade, saber, knightsword, greatsword, broadsword, knife, katana |
| 23, 24, 25 | Rapier, spear |
| 26, 27, 28 | Bow, greatbow. A gun always uses 28 |
| 29, 30, 31 | Staff, rod, mace, instrument |
| 32, 35 | Standing with Defend, Boost or Expert Guard; standing with Morph |

Weapons have actions 00, 01 and 02, for the same three heights. The others are in story scenes or not identified.

## HD pictures

For an 8x portrait, the [FFTA HD Upscale skill](../.cursor/skills/ffta-hd-upscale/SKILL.md)
can select the appearances by name, fit transparent redraws to their original
positions and build a mod ZIP. The side-by-side previews stay outside the ZIP.
The optional native pack uses the same artwork at 64x104. Enable one pack at a time
so the HD layer can match the original colors.

A mod can draw any picture of the game with more detail. The game keeps running with its own
pictures; only the window shows yours over them, so a texture pack never changes the game or its saves.
This needs [mod API level](modding.md#mod-api-level) 3.

Put a PNG in `hd/`, at the path of the game picture it redraws, 1 to 8 times as large, the same
in both directions. For example `hd/graphics/portraits/0001.png`, 256x416, is the face of
`graphics/portraits/0001.png` drawn 4 times as large. Any colors and semi-transparent pixels are
fine: a transparent pixel shows the game picture.

The game finds the squares of 8x8 pixels of the original picture on the screen by their colors,
also mirrored. A picture shown with other colors, such as a job of the enemy side or a unit with
another palette, is a different picture: give it its own pair, with the game picture in those
colors beside it under the same name ending in `.native.png`, for example:

```text
hd/portraits/judge-red.png          the detailed picture, 4 times as large
hd/portraits/judge-red.native.png   the game picture in the colors shown on screen
```

A `.native.png` also works for pictures that are not exported files.

### Start from the template

```sh
recomp assets hd-template <dataset> hd-template
```

writes every picture of the game by category, `graphics/sprites/`, `graphics/portraits/`,
`graphics/maps/` and so on, with beside each one a `.native.png` for every other set of colors the
screen can show it in, already named for `hd/`. Draw a picture, put it in your mod's `hd/` with
the name of the `.native.png` without `.native`, and copy that `.native.png` beside it.
`README.md` and `hd-template.json` in the folder list the variants. The European ROM gives 2380
pictures and 8043 variants, about 77 MB:

| Category | Other colors |
|---|---|
| `sprites` | Blue, red and green side, zombie, poison, berserk and grey, in each Color Mode. Sheets of special characters: their own palette in each Color Mode |
| `menu_units` | The three sides in each Color Mode, also with the copies of the party list (`-party-`) and their darker rows for the units not selected (`-dim-`) |
| `portraits` | Every palette of the picture, for example clan and enemy, in each Color Mode |
| `maps`, `world_map` | Each Color Mode, from the colors of the map. Moving parts, such as `0040_back_a2.png`, too |
| `item_icons`, `interface_icons`, `job_labels`, `status_signs`, `window_titles`, `objectives` | Their own palette in each Color Mode |
| `interface` | Each Color Mode with every palette of the sheet. A palette that several banks of the game copy, with different colors in another mode, gives a variant for each, `-tv` and `-tv-2` |
| `effects` | None: an effect has its own colors, the same in every Color Mode |
| `font` | None: the game writes letters into squares a pixel at a time, at any place, so the squares of the font pictures never show on screen |

Variants that look the same as another on screen are written once: in `window_titles`, `lcd_b`
shows the colors of `lcd_a`. Fades and flashes change the brightness of the whole screen, not the
colors of the pictures, so they need no variant. `recomp runc ... --palettes FILE` writes the palette memory of the last frame, to
compare the colors of a scene with a variant.

Several mods may draw the
same square: the later one in the list wins. A square of one color only is never replaced, so that a
plain background is not redrawn everywhere.

`recomp runc <rom> --assets <mod> --state <file> --frames N --out shot.ppm` also writes
`shot.hd.ppm`, the frame with your pictures, and counts the pixels replaced. `recomp play --state <file>`
opens the window at a saved moment. Pictures that cannot be used are listed when the game starts.

The panels that the wide screen moves to its edges, such as the statistics of a unit in battle,
show the HD pictures of their sprites, portraits and window frames in the window, also where the
panel is lengthened, and with the same fades and blends. Letters stay at game resolution, as
everywhere: the game writes them at any place inside the squares. `runc` frames show those
panels as the 3:2 screen does.

Fades and see-through layers apply to your pictures as to the game's: a fade lightens or
darkens your picture by the same step, and a blend mixes it with the other layer by the same
weights. Where both layers have an HD picture, the blend mixes the two pictures; a transparent
part of the lower picture shows its game color. A see-through panel of the wide screen mixes
with the HD pictures of the world below it; the statistics panel of a battle, which mixes with
its own copy of the background, uses the pictures of that copy.

The rows that a zoomed battle adds above and below the screen get HD pictures as well, and so do
rotated or scaled sprites and backgrounds: each pixel shows the part of your picture for the texel
that it samples. The detail inside a texel is not turned or scaled with the layer, which shows on
a picture shrunk or turned a lot; the game rarely does either.

If the GPU presenter is unavailable, the software window also draws HD pictures, including moved
panels, fades and blends. It uses nearest-neighbor scaling without the screen grid. Its frame is
composed at the HD atlas scale, so a wider-picture variant with a higher scale than the atlas can
lose some detail. Set `FFTA_FORCE_SOFTWARE=1` before starting the game to test this path.
The GPU presenter keeps HD art visible when the screen grid is enabled, including in moved UI
panels. An OpenGL atlas uses array layers even when the pack contains only a few pictures.
Software and OpenGL windows have been checked with a synthetic pack under Wine; native Windows
still needs validation. On one Wine run of the language-selection screen with a synthetic 2× pack,
12 seconds per case, mean CPU time per presentation was 1.01 ms without the pack and 1.60 ms with
it on the OpenGL presenter, and 0.71 ms without and 2.50 ms with it on the software presenter.
Mean core time was 2.19 ms without and 4.22 ms with the pack on OpenGL, and 2.18 ms without and
4.29 ms with it on software. These are CPU wall times, not GPU execution times; other scenes,
larger packs and native Windows remain unmeasured.

### Replace a dialogue portrait by ID

For the exact European ROM, put a PNG at `hd/by-id/portraits/0096.png` to
redraw dialogue portrait `graphics/portraits/0096.png`. Use the four-digit
ID from the export and a uniform integer scale from 1× to 8× of the
64×104 canvas. For example, a 4× PNG is 256×416. The ID applies across color
modes and palettes and needs no `.native.png`. Transparent parts of the PNG
show the original portrait.

The direct path covers the EUR dialogue window's portrait index and special
actors with character-table portraits. It draws within the visible pixels of
the portrait's existing sprite pieces. For two mods that replace the same ID,
the later mod in the resolved order wins. Other HD images can use the regular
tile-matching paths described above.

### Replace a sprite sheet by ID

On the exact European ROM, save a redrawn sheet as
`hd/by-id/sprites/0044.png` for `graphics/sprites/0044.png`. Use the exported
sheet's frame order and full canvas, uniformly scaled from 1× to 8×.
The snowball scene uses sheet `0044` for Marche (512×160 at 1×) and
`0048` for Ritz (384×120 at 1×). Other outfits and scenes can use different
sheets. See `data/sprites.json` for the IDs and their uses.

The renderer identifies a frame from its original ROM tile data. It supports
whole or split copies of complete tiles through DMA or the emulated BIOS
`CpuSet` and `CpuFastSet`, including staging in external work RAM (EWRAM)
before the upload to OBJ VRAM. A write to a staged
tile clears its recorded identity. The replacement needs no `.native.png`
and works across palettes.
The original visible sprite pixels define its footprint. Shared animation
frames use their exporting sheet's ID. When two mods replace the same sheet,
the later mod in the resolved order wins. After loading a snapshot, the HD
sheet takes effect when the game next uploads a recognized frame.
The tracker also recognizes complete tiles in unambiguous partial DMA copies,
aligned copies through EWRAM, and forward copy-mode transfers through emulated
BIOS `CpuSet` and `CpuFastSet`. A write over a tracked tile clears its ID.

### Replace a map layer by ID

On the exact European ROM, put the redrawn battle layers in
`hd/by-id/maps/0000_front.png` and `hd/by-id/maps/0000_back.png` for map
`0000`. Use the 512×512 exported layer as the canvas. For the world map, use
`hd/by-id/world_map/land.png` and `hd/by-id/world_map/relief.png` with the
exported 240×352 canvas. Each PNG can use a uniform integer scale from 1× to
8×. You can replace one layer on its own. The later mod in the resolved
order wins for each layer.

The renderer uses the map ID, layer and position to choose the replacement
across palettes. The PNG needs no `.native.png`. Transparent parts show
the game artwork, and each replacement stays within the layer's visible
pixels.

An animated picture uses its exported frame filename, for example
`hd/by-id/maps/0004_back_a2.png`. Use the 512×512 frame canvas. For picture
1, use `0004_back_a1.png` with the base layer as a reference. Only the
selected animation's squares are replaced. The renderer requires a complete,
distinct native upload for that animation picture.

The world map also accepts `hd/by-id/world_map/bervenia_palace.png` (80×24
at 1×) and `hd/by-id/world_map/ambervale.png` (32×32 at 1×). Each patch
takes effect when the game writes its unlock rectangle to the land layer.

### Extend the HD world map for wider displays

On the exact European ROM with its prepared dataset, put an extended land
image in `wide/graphics/world_map/land.16x9.png` within the mod folder.
Add `wide/graphics/world_map/land.16x9.json` beside it:

```json
{"scale": 2, "left": 44, "top": 0}
```

In this example, use a 656×704 PNG. Its 480×704 base land area starts
88 image pixels from the left. The settings express that offset in game pixels.
Keep the original 240×352 game-pixel land canvas at the specified offset.
Extend the artwork around it and use an integer scale from 1× to 8×.

Add more variants by using other suffixes, for example `land.21x9.png`
and `land.21x9.json`. The renderer chooses the smallest canvas that covers
the current view and uses the largest available variant when none covers it.
The suffix serves as a label. Use the same artwork in the base land area
of each variant. The first variant by filename supplies the base land unless
the mod stack already supplies `hd/by-id/world_map/land.png`.

The extension follows the world map as it scrolls and draws on the visible
backdrop. Nodes, interactive areas and map scrolling still use the game's
coordinates. Use the direct-ID paths above to redraw relief and unlock patches.
A folder containing only these wide files works as a mod in builds that
support wide world maps. If the folder has a `mod.toml`, declare `api = 3`
or later. Select the aspect ratio in the game's video settings to preview the
corresponding view.

### Identify a texture by screen position

Take the coordinates of a pixel in the native `--out` screenshot and replay
the same frame with the generated template folder:

```sh
recomp runc <rom> --state scene.ffstate --frames 1 --out shot.ppm --hd-identify hd-template 200,32
```

Coordinates start at `0,0` in the top-left corner. The `HD_TEXTURE` JSON line
lists the export IDs and the exact `hd_path` for each match. With the exact
European ROM and its prepared dataset, the command can identify supported
sprite sheets, battle map layers and world map layers before any HD pack is
installed. Run without `--assets` to identify the original game. If the
dataset has yet to be prepared, add `--rom-data` to the command.

For a map animation's first picture, the direct ID ends in `_a1.png` and
`template_png` points to the exported base layer. Save the redraw at the
returned `hd_path` to replace only that animation picture.

When the game source does not yield a direct ID, the query matches the
visible tile against the template using its colors and mirrors. For a palette
variant, copy its `template_png` beside your redraw. Shared tiles can return
several IDs. An empty list is common for backdrop colors, text and unexported
pictures. Run the query with the ROM and colors used to generate the template.
After loading a snapshot, sprites receive direct IDs on the next recognized
upload. Replay enough frames for the sprite to update.

## Change an event

`data/events/0001.json` to `0233.json`, schema `ffta-events-1`, hold what happens in a story scene and at
the start and the end of a battle: who speaks, who moves, where the camera goes. A few numbers have no file,
because the game has no commands for them.

```json
{
  "schema": "ffta-events-1",
  "event": {
    "texts": "dialogue/bank_01",
    "commands": [
      {"do": "camera_to_unit", "unit": 2, "kind": 0, "time": 2},
      {"do": "say", "text": 3, "unit": 2, "place": "auto"},
      {"do": "if_flag", "flag": 589, "label": "skip"},
      {"do": "act", "unit": 2, "action": 12, "value": 0},
      {"do": "stand", "unit": 2},
      {"label": "skip"},
      {"do": "leave", "how": 5}
    ]
  }
}
```

| Field | Meaning |
|---|---|
| `missions` | The missions that use the event. Only a label, to find the one you want |
| `texts` | The [text table](#text-tables) of its lines. `mission_lines` means `dialogue/bank_51` to `76`, where each mission has 24 lines: number = (mission number − 1, last digit) × 24 + line |
| `commands` | What happens, in order. The file holds the whole list: copy the original and edit it |
| `same_as` | The event has the commands of another one, and follows your changes to that one. Give it its own `commands` to separate it |

The commands run one after another. A `label` marks a place; `jump`, `run`, `start` and the `if_` commands
lead to it. `run` starts the commands at a label while the others go on, until their `end`, and `wait_tasks`
waits for all of them.

| Commands | Use |
|---|---|
| `say` | A line of a unit, with its portrait. `text` is the number of the entry in `texts`; 240 and above are the common lines of `dialogue/bank_50`, from its entry 0. `place`: `auto`, `top_left`, `top_right`, `bottom_left`, `bottom_right` |
| `show_text`, `ask` | A line without a unit, a question |
| `wait`, `wait_long` | Wait, in sixtieths of a second |
| `camera_to_unit`, `camera_to` | Move the camera |
| `place_unit`, `move_to_cell`, `remove_unit`, `hide_unit`, `show_unit` | Who is on the map, and where |
| `turn`, `turn_to`, `set_facing` | Directions: 0 to 3, the order of `facing` in [battles](#change-the-units-of-a-battle) |
| `act`, `start_action`, `stand` | Play an [action](#change-an-animation) of the sprite and wait for it, play it without waiting, go back to standing |
| `slide_unit`, `slide_to_cell`, `raise_unit`, `jump_unit`, `jump_to_cell`, `shift_unit` | Move a unit by pixels or to a cell. With `by_time` 1, `time` is how long it takes, otherwise how fast it goes |
| `set_path`, `walk` | A straight way between two cells, kept under a number from 0 to 15, and a unit that walks it |
| `fade`, `tint_unit`, `aim_effect`, `start_effect`, `wait_effect` | Darken and lighten the screen, color a unit, show the effect of a spell |
| `play_song`, `fade_song`, `play_sound` | [Music and sounds](#change-the-music). Song 255 is the one of the battle |
| `set_flag`, `if_flag` | Remember something in the save, and ask for it |
| `if_unit`, `if_unit_able`, `if_health_above`, `if_all_out` | Ask about the units |
| `end`, `leave` | End these commands, leave the event |

For commands that use the [unit selector](rom_data_scripts.md#unit-actor-population-flag-command-37-eur),
numbers 2–127 look up a character by ID. Numbers 128–254 use the event's unit registry.
With mod API 10, a `say` command can use `"unit": "mod-id:key"` to name an
authored character from the same mod or a selected dependency. The lookup
uses the character ID even when it is 128. Existing numeric operands still
follow the actor registry rules. If the character is absent, the game uses
the character-table portrait fallback. Other commands keep their numeric
unit operands.

Selector 255 finds the first marked roster unit. [`choose_unit` and `keep_unit`](rom_data_scripts.md#saved-battle-slots-and-commands-34-and-35)
have different jobs. The first can save a battle slot or mark a roster unit. The second restores
a saved slot to the registry. Use it only after saving a valid slot.

The [115 event commands](rom_data_scripts.md#commands-by-name) include names kept for compatibility,
such as [`command_48`](rom_data_scripts.md#scene-setup-command-48-eur). Keep those names in your mod.
The [auxiliary scripts](rom_data_scripts.md#auxiliary-command-reference-eur) use a separate command table.

| Rule | Reason |
|---|---|
| A unit that is not on the map must not speak, move or be followed by the camera | The game does not check it: the camera went off the map in our trial |
| The last command is `end`, `leave`, `change_state` or `jump` | The game would go on with whatever comes next in memory |
| Keep the commands that end an event, such as `leave` and `change_state`, with their values | They tell the game what comes after |
| An event takes up to 32,767 bytes, about 8,000 commands | The game keeps its place in 16 bits |
| Two mods that change the same event do not mix: the later one wins | The commands only make sense together |

The builder refuses unknown commands and fields, values out of range, labels that do not exist and lines that
the table does not have.

## Require a fixed-ID asset

A mod using API 5 can declare required items, dialogue lines, sprite frames,
battle units and rumors by the original owner and their scoped number in
`mod.toml`. These declarations are checked against required mods and their
selected files, even if an update removes an asset or another mod reuses its
number. They supplement the references in the individual asset formats.
[Syntax and examples](modding.md#rumors-of-the-pubs). This check does not yet
record ownership in cartridge saves.

## Change the font

All text that the game writes with letters uses one font of 3,175 letters. The [job labels](#change-other-menu-pictures)
and similar words are pictures.

`graphics/font/0000.png` to `0012.png` hold 256 letters each, 16 in a row, in squares of 16x16. Letter
number = sheet x 256 + row x 16 + column, all counted from 0. The sheets have four colors:

| Color | Use |
|---|---|
| Transparent | Background |
| `#f8f8f8` | Outline |
| `#a0a0a0` | Shadow |
| `#202020` | Body of the letter |

They only tell the parts apart: each screen gives them its own colors. Other colors are refused. Most
drawings start at the left edge of the square and use rows 2 to 13.

`data/font.json`, schema `ffta-font-1`, describes the letters by their four-digit number:

```json
{
  "schema": "ffta-font-1",
  "letters": { "0291": { "text": "Ж", "width": 10 } }
}
```

- `width` is the distance to the next letter, from 1 to 16 pixels.
- `text` is how [markup](#markup) writes the letter. A letter that shows a token there, such as `{g123}`, has
  no character yet: give it one, draw it, and all text files of the mod can use that character. A
  character that already exists cannot be given to another letter, so redraw the one that has it.

Letters 291 to 3174 (`{g123}` to `{gc66}`) are Japanese. A few debug texts use some of them, so the rest
are free for new alphabets. The squares after 3174 must stay empty; the number of letters cannot grow.

Two mods can draw different letters of one sheet. When both give the same character to different letters,
the build stops and names them.

## Change the music

`audio/songs/` holds one file for each song: `0036.mid` has its [notes](#notes-of-a-song), and you can put a
[recording](#recordings) such as `0036.wav` in its place. `music` in
[`data/battles.json`](#change-the-units-of-a-battle) tells the song of each battle.

A new song gets a name: `audio/songs/night-market.mid` or `.wav`, chosen with `"music": "night-market"`.
With Mod API 4, battle music, event songs and instrument samples can use
`"mod-id:name"` to reference an asset from a required mod.
To replace a song from a directly required mod, put a complete replacement at
`audio/overrides/mod-id/songs/name.wav` or `name.mid`; an optional recording
intro is `name_intro.wav`. Sample replacements use
`audio/overrides/mod-id/samples/name.wav`. The dependency must supply the
named original in its selected choices.
[How names work](modding.md#new-songs-sounds-and-effects). Songs 0 to 99 are music, and names take the free numbers: 50 to 99, then 1, 18, 43, 44 and 46. Two mods that change the same song are a conflict, and the later one gives all its files. One mod cannot
change the notes of a song and also give its recording.

### Notes of a song

The 45 songs are exported as MIDI files, which any music editor opens. Any MIDI file of type 0 or 1 is accepted back.
To hear the instruments of the game in your editor, load `audio/instruments.sf2` from the export. This SoundFont is close to
the game, not equal: there is no echo, and volume curves are approximate. It has the original instruments, not your changes, and the build does not read it.

| In the MIDI file | In the game |
|---|---|
| Channel | One part of the song, up to 16. Channel 10 is like the others, not a drum set |
| Program | Number of the [instrument](#change-an-instrument), counted from 0 |
| Marks `[` and `]` | Start and end of the part that repeats. `loopStart` and `loopEnd` work too |
| Tempo | Whole steps of 2 beats in a minute, from 2 to 510 |
| Controllers 7 and 11 | Volume; the game has one, so the two multiply |
| Controller 10, pitch wheel | Side, pitch |
| Controller 6 after 101 and 100 at 0, or 20 | Range of the pitch wheel in half tones; 2 if missing |
| Controllers 1, 21, 26 | Vibrato: depth, speed, and wait before it starts |
| Controller 22 | What the vibrato moves: 0 pitch, 1 volume, 2 side |
| Controller 24 | Fine pitch, 64 in the middle |
| Controller 33 | Importance of a part when too many notes play together |

- **Time:** the game counts 24 steps in a quarter note. Times between two steps move to the nearest one.
- **Repeating:** an editor may drop the marks. A song that repeats in the original then repeats as a whole; the others play once.
  Where the song starts again, volume, instrument and the other settings return to what they were there the first time.
- **Instruments:** the songs use 2 to 10, 20, 21, 30, 40, 41, 43 to 46, 48 to 50, 60, 61, 63 to 67, 70, 102, 105 and 112 to 115. The build
  stops if a number has no instrument, or if a note is outside the range of 10, 20, 30, 50, 64, 65 or 70, and says which ones exist.
  Some instruments sound an octave away from the written note: 10 plays an octave higher.
- **Together:** the game plays 8 notes of samples at once, sounds of the battle included, and one for each of the simple waves 102 to 115.
- **Ignored:** the pedal, the effects of the editor, and every controller that is not in the table.
- One silent part of song 38 is not exported.

### Recordings

A WAV file replaces the notes. It is not part of an export, because the game has no recordings.

- **File:** PCM WAV, 8 to 32 bits or floating point, one or two channels, 1,000 to 192,000 samples in a second. The game
  plays 15,768 in a second with 8 bits, so sounds above 7,500 Hz are lost.
- **Repeating:** a song that repeats in the original plays your file again and again. To play a part only once at the
  start, put it in `0036_intro.wav`, with the same sample rate. A loop that an editor saved in the WAV
  (`smpl` chunk) works too, and then what follows the loop is not played. The part that repeats lasts at least half a second.
- **New songs** repeat, with notes or with a recording. To make one that ends, finish it with some silence and mark that
  silence as the part that repeats.
- **Songs that end:** 2, 3, 4, 5, 6, 8, 10, 13, 16, 23, 32, 42, 47 and 48 play once, unless the file has an intro or a loop.
- **Volume:** a file as loud as a normal music track is about as loud as the original songs. The game cuts what is too
  loud, so leave room for the sounds of a battle.
- **Two channels** are heard with **Enhanced** [audio](audio_controls.md). The game's own mixer plays their average.
  They take twice the space, unless they are equal.
- **Space:** one channel takes about 0.95 MB for a minute. All the larger data of all active mods shares 16 MiB, so about 17 minutes.

Songs from 100 are sounds, such as steps and spells, with 169 to 199, 247, 248, 265 to 274 and 512 to 599 empty. A recording can
replace a sound in the same way. So can notes, with fewer channels and other instruments, but the original notes of sounds are not exported.

## Change a sound

`audio/samples/0000.wav` to `0276.wav` are the pieces of sound that instruments and effects are made of. One can serve
several instruments and songs. They are exported with 8 bits, as the game has them, and any WAV described above is accepted back.
Two channels become one.

- The sample rate of the file sets its pitch. Saving the same sound at another rate keeps the pitch.
- 129 samples repeat a part of themselves while the note lasts. The file holds that part as a loop (`smpl` chunk), and
  everything after it is left out. Some editors drop the loop: the build then keeps the original one if the length is the same,
  and otherwise stops and tells you.
- To play once a sample that repeats, end it with some silence and loop the silence.
- A longer sample is fine. It moves to the shared space.

Two mods can change different samples. 
**New samples** have a name, such as `bell.wav`, and an [instrument](#change-an-instrument) must use them with `"sample": "bell"`, or `"sample": "mod-id:bell"` for a required mod with API 4. They repeat only if
the file has a loop. [How names work](modding.md#new-songs-sounds-and-effects).

## Change an instrument

`data/instruments.json` has four sets. `songs` plays the songs 0 to 99; `sounds_1`, `sounds_2` and `sounds_3` play the sounds from 100.

```json
{
  "schema": "ffta-instruments-1",
  "instruments": {
    "songs": {
      "0002": { "release": 230 },
      "0001": { "sample": 300, "attack": 60, "decay": 250, "sustain": 120, "release": 200 },
      "0018": { "notes": [
        { "from": 0, "to": 59, "instrument": 1 },
        { "from": 60, "to": 127, "instrument": 2 }
      ] }
    }
  }
}
```

An instrument is made of one of these. Choosing another one replaces it.

| Field | What plays |
|---|---|
| `sample` | [Sample](#change-a-sound) number. Note 60 plays the file as it is, and each half tone above makes it faster |
| `square` | Square wave that is high for `12.5%`, `25%`, `50%` or `75%` of the time. `generator` is 1 or 2 |
| `wave` | 32 steps from 0 to 15, one turn of the wave. It sounds an octave below the note |
| `noise` | `hiss` or `buzz`. No original instrument uses it |
| `notes` | Other instruments of the same set, each for some notes. A note between two parts belongs to the nearest |

The volume of a note follows four fields.

| Field | With `sample`, each 60th of a second | With `square`, `wave` and `noise` |
|---|---|---|
| `attack` | Volume added until 255; 255 starts at once | 0 to 7, from at once to slow |
| `decay` | Part of the volume that is left, in 256ths; 0 falls at once | 0 to 7, from at once to slow |
| `sustain` | Volume that stays while the note lasts, 0 to 255 | 0 to 15 |
| `release` | Like `decay`, after the note ends; 0 stops at once | 0 to 7, from at once to slow |

- **Fixed pitch:** `"fixed_pitch": true` plays a sample at 15,768 a second for every note.
- **New instruments:** the numbers that the file does not have are free, up to 116 in `songs`, 127 in `sounds_1` and 126 in the other two.
  Without the four fields, a new instrument starts at once, stays loud and stops at once.
  In `songs`, [two mods can use the same new number](modding.md#new-songs-sounds-and-effects): the game moves one of them, unless it is 0. If there is no free number, the conflicting mod is skipped rather than silently replacing the other instrument. In the sound sets, independently claiming the same new number is a collision; a required or explicitly ordered mod may override it.
- **One at a time:** each generator, the wave and the noise play one note at once. The last note wins if it is as important as the one before.
- Two mods can change different fields of one instrument. If they choose different kinds, the later one wins.

## Text tables

Locales are `en`, `fr`, `de`, `it`, `es`. Entry numbers are the same in all five.

| Tables | Entries per locale | Content |
|---|---:|---|
| `strings/` 9 tables | 3,220 | menu labels, names, missions, places |
| `archives/archive_00`–`28` | 3,407 | help, descriptions, shop and mission text |
| `dialogue/bank_00`–`76` | 8,202 | event dialogue |

A dialogue table can have new lines for [your events](#change-an-event): use a number after the last one, up to
239, or up to 15 in `bank_50`. Other languages show the same text unless you translate it. A new line is owned by
its defining mod across languages; another mod can translate or edit it by directly requiring that mod. Independent
claims to the same bank and number are reported as collisions. [Details](modding.md#events).

Each archive file has a `title` that says what it holds. It is only a label: the number is the identity, and files
without a title still work. The titles come from what the English entries say.

| Archive | Title |
|---|---|
| 00 | Tutorial and new commands |
| 01 | Questions and notices of the menus |
| 02 | Clan meetings: you cannot pay |
| 03 | Clan meetings: you pay |
| 04 | Clan meetings: your answers |
| 05 | Clan meetings: what the clan asks |
| 06 | Shops |
| 07 | Clans |
| 08 | Notices on the map and in battle |
| 09 | Reports of dispatched members |
| 10 | Farewells of members who leave |
| 11 | Mission sheet |
| 12 | Mission goals and dispatch days |
| 13 | News and rumors of the pub |
| 14 | Shop and trade talk |
| 15 | Mission texts, first part |
| 16 | Mission texts, second part |
| 17 | Notices of abilities in battle |
| 18 | Help of the options |
| 19 | Help of the menus |
| 20 | Abilities |
| 21 | Commands |
| 22 | Places |
| 23 | Combos |
| 24 | Items |
| 25 | Monsters and jobs |
| 26 | Laws |
| 27 | Mission items |
| 28 | Goods not yet appraised |

### New languages

A mod for [mod API 3](modding.md#mod-api-level) can add languages after the five of the game: a sixth, a seventh and more, up to 31 in all mods together.
Each one is a folder `text/<code>/` with a code of 2 to 12 lowercase letters, digits or `-`, such as `pt` or
`pt-br`, and three kinds of file:

- `language.json`, its name and the language of the game it starts from:

  ```json
  { "schema": "ffta-language-1", "name": "Português", "like": "es" }
  ```

- `language.png`, 48 x 32, what the chooser at the first start shows: the flag at the top left, 32 x 16, in the
  15 colors of the flags of the game (palette 2 of `ui-raw-palettes` bank `0040FD90`), and the name below it, 48 x 16,
  in the colors of the names (palette 0). The right 16 pixels of the top half stay transparent.
- the text, in the same files as the five languages: `text/pt/strings/names.json` with `"locale": "pt"`, and so on.

`like` is the *base*: the new language shows its pictures, panels and layouts, and every entry that it does not
translate, including edits of other mods to the base. The chooser lists the five languages, then the new ones in
the order of their codes, five rows at a time; it scrolls when there are more.

The save keeps the base in its language byte (`0x1F6E`) and the new language in the next byte (`0x1F6F`, 1 for the
first new language, 0 for none). Loading a save, starting a new game and the save menu keep both. Without the mod,
or with a set of mods that numbers the languages differently, a save plays in its base or in another new language.
The language in the options lists only the five: choosing one of them leaves the new language.

## Markup

Ordinary characters are the letters, digits, accents and punctuation of the game font
([glyph map](rom_data_text.md#readable-glyph-names)), and those that the mod
[adds to it](#change-the-font). A space is the game's command `73` and
a line break is command `6e`.

| Token | Meaning |
|---|---|
| `{wait}` | Wait for a button |
| `{more}` | The same, with the arrow that says that the text goes on |
| `{clear}` | Empty the box and start from its first line |
| `{hold}` | Leave the text on the screen until the game closes the box |
| `{pause:40}` | Wait 40 frames, without a button; 60 are a second |
| `{choice:Yes/\|No}` | Two answers, with the cursor on the first. `{choice2:…}` puts it on the second |
| `{skip:4}`, `{back:1}` | Move 4 pixels right, 1 pixel left. Original texts use it for narrow or wide spaces |
| `{color:0}`, `{color:3}` | The two colors of the box. In a notice 0 is orange and 3 is normal, on mission sheets 3 stands out |
| `{icon:0}` | A small picture |
| `{insert:3}` | A text that the game knows, such as the name of the clan |
| `{sound:1}` | A sound effect, from 1 to 4 in dialogue |
| `{g0fb}` | Font glyph without a known character, by hexadecimal ID |
| `{78}`, `{66:01:02}` | Any other command by number, then its values, all in hexadecimal. The commands above can be written like this too |

`{more}{clear}` separates two pages, and `{wait}{clear}` ends a message. Keep the end of the original entry: a menu that expects
`{hold}{clear}` or an answer may not work without it. Numbers without a mark are decimal.

| `{insert:…}` | Text |
|---|---|
| 0, 3 | Name of the hero, name of your clan: good in any text |
| 4, 16, 27, 58 | Prices: shop, bail, information, trade |
| 12 | Unit that speaks in a mission report |
| 28, 129 to 133, 135 | Mission: name, gil and other rewards, what to do |
| 33, 50 | Item to discard, mission that uses an item |
| 51, 83, 84 | Another clan, targets of a law or mission |
| 69 to 72 | What you obtained: item, clan title, law card, unit |

The others belong to one screen each: look at the original text of that screen. Except for 0 and 3, the game fills them just
before it shows its own text, so elsewhere they can be old or empty. The builder refuses numbers that do not exist.

| `{icon:…}` | Picture |
|---|---|
| 0, 2, 3, 4 | Mission, mission item, item, law card |
| 129 to 133 | Rewards of a mission |
| 134 to 141 | Combat, Magic, Smithing, Craft, Appraise, Gather, Negotiate, Track |

## Limits

- **Length:** an entry may not expand to more bytes than the longest original entry of its
  table in any language. Dialogue banks share one limit. The game copies text into RAM
  buffers whose sizes are not documented, so this is the size known to fit.
- **Width:** the game does not wrap lines. Text past the box edge is cut or drawn outside
  it: "Azioni varie" loses its end in the battle menu. Original lines reach 192 pixels in help texts, 152 in dialogue and 88 in names.
- **Lines:** a box shows as many lines as the original design: two in the help box, three in dialogue.
- **Warnings:** `recomp assets check` and `build` list lines that are wider than the original texts of the same table, pages with
  more lines, and other commands at the end. Menu labels are compared with the five translations of the same label. `{insert:…}`
  counts as nothing, because its width depends on the game.
- **Characters:** only those in the game font, or [added to it](#change-the-font).
- **Table size:** an archive or dialogue bank may not exceed 64 KiB, because the game
  indexes it with 16-bit offsets.

## How an edit reaches the game

Original code still reads GBA-format bytes from ROM addresses. The pack holds the replacement
bytes for a few of those addresses, plus new data from guest offset 16 MiB, past the end of
the cartridge. Longer text therefore never overwrites its neighbours.

| Family | What moves past 16 MiB | What points to it |
|---|---|---|
| Strings | the edited string | its 32-bit table entry |
| Archives | the whole archive, rebuilt | the root literal of the original selector routine |
| Dialogue | the whole bank, rebuilt | every top and variant offset that selects the bank |
| Samples | a sample longer than the original | the wave pointer of each instrument that uses it |
| Notes of a song | a track for each channel and a header | the entry of the song in the song directory |
| Instruments | the 32 steps of a wave, or the list of notes of an instrument made of others | the 12 bytes of the instrument, in their place |
| Recordings | notes of at least 4 seconds, their instruments, two tracks and a header | the entry of the song in the song directory |

A recording is a row of notes that follow each other without a gap, because the game forgets the notes that
play when it stops the music. Each note starts on a frame, 264 samples. The part that repeats is therefore stretched or
shortened by at most half a frame.

Edited programs are stored uncompressed and keep their other header bits. Unchanged programs
in a rebuilt archive keep their exact source bytes.

The bus checks the pack before the decoded dataset and the cartridge image. The interpreter
and translated code use the same reads. `--assets` works with or without `--rom-data`.

## Several folders

`--assets` can be repeated and accepts a folder of mods. Code: `crates/recomp/src/mods.rs`. Rules for
authors: [Use several mods](modding.md#use-several-mods).

1. Read the `mod.toml` files and `mods.toml`. Leave out mods with a missing requirement, also a missing version of one, or
   a declared incompatibility. Then order the rest.
2. Give a free number to each new song, sample and effect that has a name (`crates/recomp/src/mod_names.rs`). Build each mod alone, so that a mistake is reported with the name of its mod.
3. Drop every value equal to the original, then merge the rest field by field. Palettes merge color by
   color, font sheets letter by letter, and other pictures as a whole. `all` in a palette replaces the single modes of earlier mods.
4. Build the result. One pack reaches the game, as with one folder.

## Saves

Cartridge saves (`.sav`) do not depend on the pack.

Snapshots do: guest RAM can hold pointers to relocated text. The ROM identity inside a
snapshot therefore also covers the active pack's content.

| Snapshot made | Loads |
|---|---|
| without modified assets | in any session; the file is the same as before packs existed |
| with modified assets | only where the pack serves the same bytes; otherwise it is refused with a message |

An isolated debug copy of a game with mods carries their pack as `mods.pack`. Input recordings name the pack, and
a replay with another one is refused.

Changing any edit makes earlier modified snapshots unusable, so use the in-game save while
editing. Snapshots share the normal slots.

## Pack file, version 1

Little-endian. Implementation: `crates/gba-core/src/asset_pack.rs`.

| Offset | Size | Field |
|---:|---:|---|
| 0 | 8 | `FFTAPACK` |
| 8 | 4 | version, 1 |
| 12 | 32 | SHA-256 of the base ROM |
| 44 | 32 | SHA-256 of the dataset manifest |
| 76 | 4 | segment count |
| 80 | 4 | payload length |
| 84 | 12 each | segments: guest ROM offset, length, payload offset |
| — | — | payload |
| end | 32 | SHA-256 of everything before it; also the pack ID |

Segments are sorted, non-empty and do not overlap. They end at or before guest offset 32 MiB.
The same edits always give the same file. A pack with a bad checksum, an unsupported version or a
different ROM is refused.

## Pack file, version 2

Packs compiled from mod folders use version 2. They retain the version 1 fields through
offset 83, add a 4-byte metadata length at offset 84, and move the segment table to
offset 88. After the payload, the file stores exactly that many bytes of UTF-8 JSON,
followed by the checksum of all preceding bytes. The JSON has schema
`{"schema":1,"items":[[601,"mod-id"]]}`: entries are in increasing item-number order,
from 601 to 999, with the original defining mod ID. An empty list means no new items;
a version 1 pack has unknown ownership. A declared override retains the original owner.
The metadata is limited to 64 KiB and is validated before a pack is accepted.

The reader still accepts version 1. Older versions of the game cannot load version 2
and require an updated executable. The ownership metadata changes the pack file ID
without changing guest bytes. When new items are present, their owners are also part
of snapshot identity: a snapshot from a legacy pack with unknown owners or from a
different ownership map cannot silently load against the new one. An empty map keeps
the previous snapshot identity. This metadata alone does not protect cartridge saves.

## Pack file, version 3

The runtime can also read and write an internal version 3 pack with the same
header layout and ownership schema 2. Its JSON carries both `items` and
`characters`; each character entry maps a numeric ID to a `mod_id` and stable
local `key`. The reader rejects duplicate numbers or identities, invalid names,
and numbers outside the currently checked portrait-selector range. A version 1
or 2 pack has unknown character ownership; a version 3 empty list is known
empty. The numbers accepted by this container are not yet a promise that every
game path supports them.

Nonempty character identities contribute to snapshot identity even if the guest
bytes are unchanged. Version 1 and 2 reading and their snapshot behavior remain
unchanged. The mod-folder pipeline writes version 3 when it includes
authored characters. Older executables reject that version. A pack with
character owners uses the [ownership-aware cartridge save profile](save_backups.md#character-mod-ownership).
Benchmark mode opens without writing cartridge saves.

## Pack file, version 4

Version 4 is the legacy expanded clan format for the exact EUR ROM. It uses the
version 3 ownership metadata and includes a fixed roster patch allocated
first in the extension area. The decoder verifies the required segments.
This layout contributes to snapshot identity and reserves additional EWRAM
before the game boots.

The original cartridge file remains 64 KiB. Expanded slots store the
overflow roster and an eight-byte layout marker in the fourth sector. The
existing guest checksum covers that marker and the overflow data. Legacy
slots retain their original format and load with an empty overflow roster.
The host refuses cartridge saves that identify the expanded layout when
the expansion is disabled.

## Pack file, version 5

Version 5 enables the 50-member clan for the exact EUR ROM. The ownership
block uses schema 3 with both ownership maps and `"clan_capacity":50`.
The 50-member patch occupies the first allocations in the extension area.
The decoder requires the complete patch, including its exact guest bytes.
Attaching the pack prepares expanded EWRAM and cartridge storage on a fresh
machine. The capacity participates in snapshot identity. Changing from this
layout requires restarting with a fresh machine.

The desktop routes ordinary sessions to `ExpandedClan50Saves`, with an
optional `CharacterModSaves` subdirectory for saves that track character
ownership. A new profile can start from a copy of the selected original or
legacy expanded cartridge file. For owned saves the copy preserves proven item
and character ownership and requires compatibility with the active pack.
It preserves the selected slot number and leaves the source file in place.
Slot switching and backup restore accept both the legacy 64 KiB input and
the checked 50-member image. An empty desktop slot starts with erased Flash.
Saving in game upgrades the selected guest slot.

Version 5 can be loaded as a compiled pack with `--assets` or built from an
[API 8 manifest](modding.md#clan-expansion). ROM code runs through the
interpreter until translated dispatch boundaries are verified for this patch.

Namespace API checks apply when a mod actually declares assets in that
namespace. A mod that does not add languages, items or rumors can keep its
original API level when used alongside newer mods.

## Pack file, version 6

Version 6 is the experimental stock-clan EUR race profile. Its metadata
is the 32-byte race and job ownership fingerprint used in the Flash trailer.
The decoder checks that the save hooks match the declared fingerprint.
Attaching the pack prepares the discovery workspace on a fresh machine.
The fingerprint participates in snapshot identity and desktop campaign
save routing. See [the draft EUR race workflow](modding.md#check-a-draft-eur-race).

## Pack file, version 7

Version 7 combines the 50-member clan runtime with the EUR race discovery
workspace. The ownership block uses schema 4 and adds a nonzero 32-byte
`race_binding` to the version 5 metadata. The decoder verifies the combined
roster and save code. On a fresh machine, the core allocates the extra
discovery banks and opens the 50-member cartridge layout. The binding
participates in snapshot identity and is checked before mounting a
race-owned cartridge. The desktop compiler emits version 7 when a selected
profile adds a race and requests Clan Expansion 50.

## Pack file, version 8

Version 8 is the EUR stock-clan race format used by the desktop compiler.
It retains the 32-byte ownership fingerprint and validates the production
Flash hooks. These write a full four-sector image with the race trailer at
logical offset `0x3FC0`. Readers accept matching version 6 campaign saves
and original stock slots. The next in-game write migrates the selected slot
while other slots keep their corresponding formats.

## Evidence

- Items: an unedited export builds an empty pack. In `recomp runc`, English shop: with
  `buy_price` 1234 and `defense` 19 the Bronze Helm shows 863 gil (30% discount) and 19, the
  shopkeeper asks for 863 and the clan funds fall by 863.
- The item field names come from the [gameplay notes](rom_data_gameplay.md) and the USA
  reference, checked against all 375 EUR items. Only `buy_price`, `defense`
  and `flags` were changed and seen in game. Worn effects were read in the original code.
- Jobs, abilities and missions: every EUR record returns to the same bytes, and an unedited
  export builds an empty pack. In `recomp runc` the status screen, the battle spell list and the
  pub show the edited values of 6 fields: `move`, `jump`, `evade`, `mp_cost`,
  `information_fee` and `reward_gil`. Mission 108 also paid
  an edited 12400 gil and 300 AP, and with `recruit` `human` a human Archer asked to join.
  The `rank` and `icon` edits show in the pub, and `hidden_in_clan_list` empties the clan's list.
  Conditions, results and repeat rules were
  [read in the original code](rom_data_gameplay.md#job-ability-and-mission-field-names), not tried.
  The remaining names come from the same two sources as the items.

- Effects: an unedited export builds an empty pack. In `recomp runc`, Cid used Abate on himself with other effects: 0209 with
  `fixed_30` took 30 HP, 0063 with `fixed_999` knocked him out, and 0209 with `half_hp` then 0210 with `poison` and `if_first_hit` left
  him at 270 of 540 and poisoned. With `judges` neither worked. The other words were read in the original routines, and
  no computer-controlled unit was seen with a changed effect.
- Statuses and actions: every rule returns to the same bytes, and an unedited export builds an empty pack. In
  `recomp runc`, Abate gave Cid Protect and then 30 damage. With `protect` in `stopped_by` of `damage`, he kept all his HP.
  The meaning of the two lists was read in the code that checks a target (`081376D0`) and that removes statuses (`081358A0`).
- Ability lists: an unedited export builds an empty pack. In `recomp runc`, with Firaga and Giga Flare
  in two places of the bangaa list, the White Monk's page and battle menu show them, and Firaga was cast
  with its animation and damage. New job runs, item lessons and AP costs were not tried in game; the
  [readers of the AP cost](rom_data_gameplay.md#where-the-ap-cost-is-read) were found in the code.
- Battles: an unedited export of the 2,850 units builds an empty pack. In `recomp runc`, before and during
  the Blue Geniuses battle: a Malboro in the Alchemist's place, level 7 and 3, a boss called
  Grissom with the title "Official" and no weapon. The purpose of `hidden_weapon` was
  [read in the code](rom_data_gameplay.md#battle-unit-fields).
- Events: the 226 events return to the same bytes, and an unedited export builds an empty pack. In `recomp runc`, at the
  start of a clan battle: three new lines, each place of the window, a jump, an action, a parallel task and a condition
  on a flag. The battle then went on normally. The other commands were read in the original code, not tried.
- Scenes: an unedited export builds an empty pack. In `recomp runc` the mission Blue Geniuses starts another event, with
  `first_event` of its scene changed. The other fields were read in the original code.
- Clans: an unedited export builds an empty pack. In `recomp runc`, with the Blue Geniuses: 1,000 gil paid and an item received,
  an item paid, a law card received, replies with new words and the faces of two story characters, a fight for those who cannot pay,
  and the mission that succeeds or fails as `peace_fails_mission` and `after_missing` say. The places, `on_peace` and
  `meeting` were read in the original code, not tried.
- Font: an unedited export builds an empty pack. In `recomp runc`, English: a new letter `Ж` in slot 291, an
  `e` drawn upside down and a wider `a` show in the unit screen, menus and item list. Both readers of the widths use
  the edited table. The naming screen and the other languages were not tried.
- Maps and places: an unedited export builds an empty pack. In `recomp runc`, White Flowers with 10 enemies, six of them
  new, on chosen cells and facing the four directions, three player units, five places and another judge: units, places and judge
  stand where asked, and the new enemies act. A cell raised from 2 to 6 lifts the unit, and blocked cells limit its
  move. A clan fight in Sprohm's area on the map of White Flowers uses its `clan_places`. `music` was read in the code,
  not heard. White Flowers was reached by changing the event table in the test pack.
- Pictures of the maps: an unedited export of the 324 layers and 923 palettes builds an empty pack. In `recomp runc`, a clan
  fight on map 40 with the column above: it hides the unit behind it and keeps its colors with LCD A, LCD B and TV. New
  colors in every palette of the map show in LCD B and TV too. On map 68 the water still moves beside a new drawing.
- Moving parts of the maps: an unedited export of the 422 further pictures builds an empty pack. In `recomp runc`, a drawing of four pictures
  added to map 40, which has no animation, changes every 20 sixtieths of a second as written, and the rest of the map looks as before. On map 68 the
  water shows a new second picture and the times 30, 10 and 10. Two animations added to one map were not tried in game.
- Palettes: an unedited export builds an empty pack. In `recomp runc`, `units/blue` with magenta in
  place of blue shows on the world map, party list, unit screen and in battle, after loading a
  saved game. `clan_palette` and `enemy_palette` recolor the chosen units. Addresses and
  copies: [Color Mode palettes](rom_data_color_palettes.md#who-uses-each-palette).
- Words of the interface: an unedited export builds an empty pack. In `recomp runc`, mirrored MENU, ACTION and NOTICE, mirrored
  objectives, HP, MP, TO and digits show in a battle and on the status screen, with new colors for windows, messages and the
  objective. Other languages were only exported, and looked at.
- Interface sheets: an unedited export of the 69 sheets builds an empty pack. In `recomp runc`, with every square of the English sheets upside
  down: title menu, languages, placement, panels in battle, status screen, TO WIN, item list and world map show it. Pieces of
  `party_menu`, `clan_menu`, `trade` and `speech_box` were not seen changed, nor were other languages.
- Animations: an unedited export of the 245 files, 3,070 actions, builds an empty pack. In `recomp runc`, in a clan
  fight: Cid shows two new frames, one in a free place and one in a new row, and changes every 30 sixtieths of a second as
  written. With all attacks and weapons twice as slow, the staff stays up longer, the hit and the damage come with the moved
  signal, and the battle goes on. The meaning of the steps was
  [read in the code](rom_data_unit_obj.md#steps-of-an-animation).
- Audio, in `recomp frames` on Linux: a recording with an intro replaced song 36 in a clan fight. The intro played once, the
  rest repeated for 40 seconds without a gap, and the sounds of the battle played over it. A recording of the original
  music had nearly the same volume as the original, and the Enhanced mixer accepted it (correlation 0.98). With 272 samples
  rewritten at twice the rate and length the same scene sounds the same (correlation 0.998). The
  exported 277 samples give an empty pack.
- Notes: each of the 45 songs gives the same notes, at the same time, after it becomes a MIDI file and is compiled again. In
  `recomp frames` on Linux, song 36 compiled again sounds like the original in a clan fight (correlation 0.97 to 1). A tune written
  from nothing, as an editor saves it with 480 ticks for each quarter note, played its 16 notes in order and started again without a gap.
- Instruments: an unedited export gives an empty pack. In `recomp frames` on Linux, a new instrument made of a new sample for low notes and
  a new wave for high ones played the 16 notes of a tune at the expected pitches. FluidSynth loads the SoundFont without errors and
  plays the same tune with the same pitches. `noise` and the curve of simple waves were not tried.
- All 74,145 EUR text entries convert to markup and back without loss. Building an unedited
  export gives an empty pack.
- An edited last entry in all 115 tables and five languages resolves through the original
  pointers, and the sampled neighbours keep their content.
- Named commands: an export with the old numbers and one with names both build an empty pack. In `recomp runc`, a notice with
  the name of the clan, an icon, a color, a space and two new answers, with the cursor on the second. `{pause:…}`, `{sound:…}` and
  `{hold}` are read in the game's code and were not tried in an edit.
- In `recomp runc`, Italian: a longer menu label, dialogue line and help message appear in
  place of the originals. Without the pack the dialogue scene gives the original frame hash.

Both tests that cover every entry need the private ROM: set `FFTA_STATE_TEST_ROM` and run
`cargo test -p gba-core text_assets -- --include-ignored`.

**Growth of the clan.** Tables at `086E79DA` (levels), `086E7DCE` (gifts), `086E80DE` (titles), `086E85BC` (towns), `086E879C` (foods)
and `086E79C6` (dispatch). Seen in saved EUR games on Linux, each next to the original: a clan that reached level 5 gained 10 in every
skill, got 2 Estreledge instead of 10 Hi-Potions, and became Master instead of Counselor. In Baguba Port with 24 free regions,
fees of 280 and 2,800 became 40 and 400, a Short Sword cost 180 instead of 210, and an Elixir numbered `01` was for sale while one more item
numbered `25` was not. Foods and dispatch chances were read in the code (`080CFDA8`, `080D483A`) and not tried with an edit.

**Rumors.** Table at `08713744`, 127 rows; the last 36 have no text and are not exported. `080D56A0` chooses them for the pub, and
`080635A4` turns on the event of the one that was read. Seen in saved EUR games on Linux, each next to the original: a new rumor in place
`0010` with its title, text and NEW; a second one that came only after reading it, while another one ended; one for Sprohm that was there
and not in Baguba Port; one switched off. Conditions on counters were only read in the code.

**Recruits.** Table at `086E92DC`, 160 rows of 12 bytes, drawn by `080D5F3C`. In a saved EUR game, Linux, every mission had the list
`human` and its only candidate was place `11`, changed from Soldier to Paladin with level 5 and two abilities. After White Flowers a level 9
Paladin asked to join a clan of average level 4, and joined with both abilities mastered.
Other lists and characters were not tried with an edit.

**New game.** The gil is a constant read at `080098F8`. The game gives its four items in code, so a pack with edited `items` adds a
small routine that `080097F0` calls and that gives the new list. Seen from the start of a new EUR game on Linux, with translated code and with
the interpreter: 123,456 gil, two more kinds of items, one taken away, one changed, a starting unit with another job and level, and a seventh unit.

**Requirements of jobs.** The table at `086E6BF4` has 20 rows of two pairs, job and number, and byte `+0x30` of a job is its row. `080CC37C` lists the
jobs of a unit, and the clan management handler reads the table at `08064300`. New rows go to a longer copy of the table. In a saved EUR game on Linux, a bangaa
could change to Dragoon, closed before, and no longer to Warrior, Bishop and Templar. The note about a new job after a battle was not tried.

**Equipment and thrown items.** Masks at `086E0B44`, one bit for each type of item, read by `080CE5F0`, `080CEE98` and `080CEFD8`. Lists of thrown
items at `086E914C`, read by `080D6A88`. Seen in saved EUR games on Linux: Cid, a Judgemaster, took a Short Sword that the menu showed in gray
before. Ninja of level 25 and more threw what the list had, for 90 and 222 HP. A Soldier with a gun was not drawn while it fired, and was with the
action above. Hurl and shops were not tried.

**Rules.** These numbers are in the code, so a pack that changes them replaces a few instructions where a call returns to and leads them to a routine
of its own: `080488BC` for the rewards, `081322D6` for experience, `080A5F74` and `080A6716` for the chance to hit, `080A6014` for critical blows, `080CD38C`
for the average level, `08133EC4` and `081357C8` for damage, `0813401A` in `08133FD4` for falls, `080967AE` for the MP of a turn and `080BF38E` for judge points. The program interprets changed code instead of using its translation. Only the places of changed rules are replaced.
Seen in saved EUR games on Linux: 1,600 gil and 40 AP became 4,000 and 80, and then 16,000 and 400; a blow of Cid taught 70 points instead
of 20 with 350%, and missed with -100; enemies learned 3 points instead of 1 with 300%, missed with -100, and took 100 HP instead of 63 with a
sure critical blow; four enemies that follow the clan came at levels 24 to 26 instead of 19 to 21 with 5, and at 1 and 2 with -49.
A spell took 464 HP instead of 232 with 200%, nothing with 0% and missed with -100; a blow of Cid left 1 HP with 50% where it won before; Cid got
20 MP at each turn, and 5 judge points instead of 1 with 500%. An enemy with 178 HP fell six levels: 66 HP, 33 with 50%, 0 with 0%, out with 300%. `critical_bonus` of the player, the MP and the judge points of enemies and the
forecast on the screen were not tried.

**World map.** Kinds at `083959A4`, treasures from `083958BC` to `08395978`, weights and chances of clans at `0871C740` and `0871C73C`.
`0803C428` chooses the treasures, `0803BB54` gives the item and `080D3228` adds clans. In a saved EUR game on Linux, White Flowers with
counter 1664 gave Salikawood, placed beside Cyril. Cyril then had `other_treasures` `11`: a Magic Ring in the original, an Icebrand with the
example list. With Lutia Pass as `forest`, its picture became a forest and Cyril gave `two_alike` `forest`, the mission item Vermillion.
The other groups were read in the code, and so were the weights and chances of clans.
For a region with a `place`, the entry of window 19 in the table at `080363C4` leads to a small routine that runs before `0803F358`. It puts the
cursor on the place and closes the window, as A does; `08033FB8` then puts the region there. In the same
save, Salikawood went to place 4, at the other end of the map, and to place 19, where Cyril got its treasure. With place 15, where Lutia Pass
already was, the player chose. The other regions were not tried.
Places are at `08395CA8`, roads at `08397018`. The picture has one block of tiles and one for each layer, read with the words at `08039DCC`, `08039DD8`
and `08039DDC`; palettes at `08B537A8`, `08B53BA8` and `08B53FA8`. `0803A424` and `0803A3F8` add the two small pictures. In a saved EUR game on
Linux, place 11 went to 18,16 with a new picture: its sign, its name and the cursor were there, and the clan walked to it along the new road. With other palettes the sea
was purple; the word Ivalice went away, and the lines drawn on the picture of Bervenia Palace were there. With road 45 between places 26 and 29,
the clan went straight from one to the other. The picture of Ambervale, Color Mode and a new game were not tried.

**Clan battles.** `080D5C34` draws the item, called by the results of a battle without a mission at `080499FE`. It reads the address of the
item records at `080D5C78` and `080D5CC0`; the pack gives it records of its own, so shops do not change. In a saved EUR game on Linux, the same
victory at Lutia Pass left a Round Shield in the original and a Mythril Spear with a list of the 17 Mythril weapons.

**New items.** The table at `086E0BD0` moves after the ROM with the new rows, and 69 words follow it; names, help and pictures move in the same
way. Help numbers from 2000 use the free last row at `0837145C`. `08071218` and `080CF820` make the lists of the shops. `080CEC3C` and a copy of it in
the check of the equipment, `080CE63C`, take an item for a weapon from its number, 1 to 252; for new items a small routine looks at the type.
In a saved EUR game on Linux, the shop showed the sword above with its picture, numbers and help, and sold it for 660 gil with the discount of
the town. Cid wore one made from the Defender together with a shield, and a Thief one made from the Cinquedea together with a second knife; their attack rose from
579 to 603 and from 604 to 646. In a battle, with the number written into memory, Cid swung it with a forecast of 507 damage, and the enemies fought on with it. Ten places take any
number above 375 for a mission item; there a routine lets new items through. White Flowers gave the sword twice, a clan skill two more, the treasure of Cyril
another, and a beaten clan one more, as Zanna di lupo in Italian; the pub showed it beside a mission item. The rewards of those missions were
written into memory, because a save keeps what was offered. Other types than weapons, stealing it, throwing it, a new game with it and Windows
were not tried.

`0813F58C` loads a save; the program empties the places of unknown new items before it goes on at `0813F5B4`, because the original would crash
on the screen of a unit that wears one. Seen on Linux with an edited save: without the mod Marche had no weapon, with it the sword.

**Mission items and random items.** Tables at `086E4C64` and `086E900C`. `080D6704` adds the percentages, `080D67D4` finds the elements
and `080D3704` draws the rewards. Read in the code, not tried with an edit.

**Laws.** The check is at `08138040` (table of 20 cases, byte `+0x04` of the record), the calendar at `086E8994`. In a saved battle of
the EUR game, Linux, one unit drank a Potion three times from the same point: with every law on `item` the judge came and gave a yellow
card, and the judge points fell from 1 to 0; with `other_commands` on `steal` the same; with `nothing` the turn went on and the
points stayed. With the original laws 83 and 84, and with law 20, the Potion gives the card, and not with the No Laws mod. With `nothing` the enemies then moved, attacked and earned a judge point for a knockout. A calendar with
other laws showed them in the battle menu. The red card comes from `+0x0C`, at `081388FA` and `08138B14`, after a check that the target has no HP or that the
effect is `steal`; this was only read. In another battle, against a clan, Cid's Abate got no card under `other_commands`: not settled.

## Not covered yet

- In `recomp play` the pack is attached and checked at startup, but no edited text was
  viewed in the window.
- No Windows or Wine run of this feature.
- Palettes of the interface and of effects, and the notes of the sound effects.
- Text in `text.localized-inline-ui` and text drawn as graphics is not exported.
