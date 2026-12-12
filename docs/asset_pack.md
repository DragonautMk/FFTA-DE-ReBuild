# Asset files and the compiled pack

Editable game assets for the EUR ROM, and the single file the game loads them from. Text,
items, jobs, abilities and missions are supported. Plan and open work:
[asset pipeline checklist](development/ASSET_PIPELINE_TODO.md).

```text
verified dataset  ->  asset files (JSON)  ->  pack  ->  game
   read-only           people edit these      recomp assets build      --assets PACK
```

## Compatibility rules

User decision, December 12, 2026. They bind from the first public release that accepts mods;
until then the formats can still change.

1. **Mods ship as asset files, never as packs.** A pack fits one game version, so the game
   builds it from the files. `--assets` accepts the folder directly for this reason.
2. **A published format version never changes.** An incompatible change gets a new schema
   name, such as `ffta-text-2`, and the same release ships a converter from the previous
   one. Old files then keep loading without work from their authors. Adding an optional
   field does not need a new version.
3. **Names are permanent.** Locale codes, table names and entry numbers do not change after
   publication. A better title is added beside the name.
4. **One frozen sample mod per version** stays in `crates/recomp/fixtures/assets/` and must
   keep loading. The samples contain original text only.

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
- `--assets` takes a pack or the edit folder itself. A folder is compiled at each start and
  implies `--rom-data`. `play`, `runc` and `frames` accept it.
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
| `range` | Reach code, 0 to 9. 1 is adjacent, 2 is spears; higher codes are bows and guns |
| `place` | `none`, `one_hand`, `two_hands`, `head`, `body`, `feet`, `arms`, `accessory` |
| `flags` | Any of `dual_wield`, `one_hand`, `two_hands`, `discount`, `shop_stage_1`, `shop_stage_2`, `shop_stage_3`, `flag_7`. The list replaces the original one |
| `effects` | Three effect numbers, 0 for none |
| `ability_set` | Row of the table that says which abilities the item teaches, 0 for none |
| `random_group` | Group for random rewards; 0 keeps the item out of them |
| `icon`, `icon_palette` | Weapon graphic and its palette |

- `discount` is proven in the shop: with it the Bronze Helm costs 350 instead of 500 in the
  tested town, without it 500.
- The `shop_stage` flags decide the stock: with only `shop_stage_1` the Bronze Helm leaves the
  shop of a late save.
- `flag_7` is set on 31 items, the Mythril weapons and the consumables. Its purpose is not settled.
- Numbers that point to other tables may not exceed the largest original one, because the
  game does not check them.
- The description number and four unused bytes are not exported. Edit descriptions as text.

## Change a job, ability or mission

Three files with the same form as items: every field is optional, and `name` is a label.

| File | Schema | Keys | Real names are in |
|---|---|---|---|
| `data/jobs.json` | `ffta-jobs-1` | `jobs`, 100 entries | `strings/names` |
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
| `equipment_set`, `job_requirement` | Rows of other tables |

**Abilities**

| Field | Meaning |
|---|---|
| `mp_cost`, `power` | 0 to 255 |
| `ap_cost` | AP to master it, in steps of 10 up to 2550 |
| `element` | One of the item elements |
| `weapon_required`, `targeting_mode`, `horizontal_range`, `vertical_range`, `horizontal_area`, `vertical_area` | Game codes |
| `effect_1` to `effect_4` | Effect numbers |
| `self_target`, `offensive`, `physical`, `reflectable`, `stealable` and 10 other switches | `true` or `false` |
| `ai_condition`, `ai_behavior`, `ai_priority` | Hints for computer-controlled units |

**Missions**

| Field | Meaning |
|---|---|
| `information_fee`, `reward_gil` | In steps of 200 up to 51000. The pub discount applies to the fee |
| `reward_ap` | In steps of 10 up to 2550 |
| `reward_clan_points` and eight skill rewards such as `reward_combat_points` | 0 to 255 |
| `availability_days`, `clear_condition`, `clear_count` | When it is offered and how it is won |
| `required_item_1`, `required_item_2`, `required_skill`, `required_skill_level` | What the clan needs |
| `dispatch_*` | Jobs, skill and threshold for dispatch missions |
| `cancellable`, `hide_item_reward_1`, `hide_item_reward_2`, `hide_card_reward_1`, `hide_card_reward_2` | `true` or `false` |

- A value that does not fit its step, such as 500 gil, is an error, not rounded.
- `move`, `jump` and the numbers that point to other tables stop near the largest original
  value. These limits can be raised later without breaking a mod.
- Not exported because they are graphics links or their meaning is not settled. Jobs: race, unit kind,
  sprite, palette, portrait, movement style, ability list and byte `27`. Abilities: animation,
  description and unnamed flags. Missions: byte `35`, card and item previews, and unnamed selectors.

## Text tables

Locales are `en`, `fr`, `de`, `it`, `es`. Entry numbers are the same in all five.

| Tables | Entries per locale | Content |
|---|---:|---|
| `strings/` 9 tables | 3,220 | menu labels, names, missions, places |
| `archives/archive_00`–`28` | 3,407 | help, descriptions, shop and mission text |
| `dialogue/bank_00`–`76` | 8,202 | event dialogue |

## Markup

Ordinary characters are the letters, digits, accents and punctuation of the game font
([glyph map](rom_data_text.md#readable-glyph-names)). A space is the game's command `73` and
a line break is command `6e`.

| Token | Meaning |
|---|---|
| `{63}`, `{3e:10}` | Game command, then its operand bytes, all in hexadecimal |
| `{g0fb}` | Font glyph without a known character, by hexadecimal ID |

Keep the commands of the original entry, above all those at the end such as `{61}{63}`.
Their names are not settled yet. In dialogue `{70}{63}` separates two pages and `{61}{63}`
ends a message. The builder checks that a command exists and has the right number of
operands. It does not check that a sequence makes sense.

## Limits

- **Length:** an entry may not expand to more bytes than the longest original entry of its
  table in any language. Dialogue banks share one limit. The game copies text into RAM
  buffers whose sizes are not documented, so this is the size known to fit.
- **Width:** the game does not wrap lines. Text past the box edge is cut or drawn outside
  it: "Azioni varie" loses its end in the battle menu. The builder does not check this.
- **Lines:** a box shows as many lines as the original design, two in the help box.
- **Characters:** only glyphs in the game font.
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

Edited programs are stored uncompressed and keep their other header bits. Unchanged programs
in a rebuilt archive keep their exact source bytes.

The bus checks the pack before the decoded dataset and the cartridge image. The interpreter
and translated code use the same reads. `--assets` works with or without `--rom-data`.

## Saves

Cartridge saves (`.sav`) do not depend on the pack.

Snapshots do: guest RAM can hold pointers to relocated text. The ROM identity inside a
snapshot therefore also covers the active pack's content.

| Snapshot made | Loads |
|---|---|
| without modified assets | in any session; the file is the same as before packs existed |
| with modified assets | only where the pack serves the same bytes; otherwise it is refused with a message |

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
The same edits always give the same file. A pack with a bad checksum, another version or a
different ROM is refused.

## Evidence

- Items: an unedited export builds an empty pack. In `recomp runc`, English shop: with
  `buy_price` 1234 and `defense` 19 the Bronze Helm shows 863 gil (30% discount) and 19, the
  shopkeeper asks for 863 and the clan funds fall by 863.
- The item field names come from the [gameplay notes](rom_data_gameplay.md) and the USA
  reference, checked against all 375 EUR items. Only `buy_price`, `defense`
  and `flags` were changed and seen in game.
- Jobs, abilities and missions: every EUR record returns to the same bytes, and an unedited
  export builds an empty pack. In `recomp runc` the status screen, the battle spell list and the
  pub show the edited values of 6 fields: `move`, `jump`, `evade`, `mp_cost`,
  `information_fee` and `reward_gil`. The other fields were not changed in game. Their names
  come from the same two sources as the items.

- All 74,145 EUR text entries convert to markup and back without loss. Building an unedited
  export gives an empty pack.
- An edited last entry in all 115 tables and five languages resolves through the original
  pointers, and the sampled neighbours keep their content.
- In `recomp runc`, Italian: a longer menu label, dialogue line and help message appear in
  place of the originals. Without the pack the dialogue scene gives the original frame hash.

Both tests that cover every entry need the private ROM: set `FFTA_STATE_TEST_ROM` and run
`cargo test -p gba-core text_assets -- --include-ignored`.

## Not covered yet

- In `recomp play` the pack is attached and checked at startup, but no edited text was
  viewed in the window. There is no menu entry yet.
- No Windows or Wine run of this feature.
- Graphics, maps, audio and events.
- Text in `text.localized-inline-ui` and text drawn as graphics is not exported.
