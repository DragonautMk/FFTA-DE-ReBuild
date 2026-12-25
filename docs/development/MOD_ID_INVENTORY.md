# IDs used by mods

This inventory describes the current editable formats and the checks visible in
the host asset builder. The game has other internal IDs that authors cannot add.
A blank or unverified save entry below must be investigated before remapping it.
See the [ownership checklist](MOD_ID_CHECKLIST.md).
This is a reconciled partial inventory, not a complete claim that every
author-selectable ID and cross-file reference has been audited. The checklist
tracks the remaining format/reference audit separately.

| Resource | Declaration and scope | References and limits | Save and collision behavior |
|---|---|---|---|
| Mod | `mod.toml` `id`, global within an active set | `requires`, `after`, `incompatible`, profiles and installed links use the mod ID. Up to 64 lowercase letters, digits, hyphens and underscores. | Profiles and save metadata record mod IDs and versions. Duplicate active IDs are refused. |
| New item | `data/new_items.json` key, global item number | 0601–0999. Icons use `graphics/item_icons/NNNN.png`. New-game inventory, battle equipment, mission rewards, random items, clan gifts and world-map treasures can refer to these numbers. | Cartridge saves retain item numbers. Independent active definitions collide. The first valid owner keeps its number and a direct dependent can override it. |
| Song | Named `audio/songs/<name>.mid` or `.wav`; local to the defining mod | Battle `music` and event `song` accept local or dependency-qualified names. The allocator uses 50–99 and 1, 18, 43, 44, 46, excluding numbers taken by active mods. | The name is assigned a number for the current set of mods. Cartridge-save persistence of song selections needs a source-backed audit. Save states depend on the pack. |
| Sample | Named `audio/samples/<name>.wav`; local to the defining mod | Instrument `sample` accepts local or dependency-qualified names. Allocation begins at 277, with a filename range below 10000. | Allocation is per active set. Cartridge-save persistence is unverified. |
| Effect | Named entry in `data/effects.json`; local to the defining mod | Ability `effect_1` through `effect_4` accept local or dependency-qualified names. The allocator has 17 free positions. | Allocation is per active set. Cartridge-save persistence of effect numbers is unverified. |
| Instrument | `data/instruments.json`, scoped by `songs`, `sounds_1`, `sounds_2` or `sounds_3` | MIDI program numbers and nested `notes[].instrument` use the set's numeric IDs. New positions extend up to 116 in `songs`, 127 in `sounds_1` and 126 in the other two. Sound-set split-note references check their selected owner and requirements. | Different new `songs` instruments can be moved with their MIDI references; a conflict without a free number is rejected. Number 0 is not moved. Independent claims to a new sound-set number are rejected, with explicit ordered overrides retained. Other MIDI and set-specific references need further audit. |
| Dialogue line | `text/<locale>/dialogue/bank_NN.json`, scoped to the bank with the same identity across languages | Events name the table with `texts` and select entries with `text`. New event references check selected owners and transitive dependencies; historical original uses remain unchanged. New lines follow existing entries up to 239, or 15 for bank 50. | Independent active claims to the same new line collide; a direct dependent can translate or edit it. Original lines keep the normal merge rule. Persistence in cartridge saves is unverified. |
| Sprite frame | `graphics/sprites/NNNN.png`, scoped to a sprite sheet and its frame grid | `data/animations/NNNN.json` uses `frame`, optionally with `sheet` to choose another sprite. New frames occupy free positions or new rows. New-frame references require the owner directly or transitively and must remain in the selected sheets, including cross-sheet steps and `same_as`. | Independent drawings of the same new frame collide; a direct dependent can edit it. Original frames retain pixel-level merge behavior. A state saved during a battle depends on its pack. Cartridge-save persistence of frame numbers is unverified. |
| Animation action | `data/animations/NNNN.json`, scoped to a sprite and its action table | Animations can reference frames and `same_as` actions. New actions must fit the existing table. | Conflicting edits merge under the existing rules. Cartridge-save persistence is unverified. |
| Battle unit | `data/battles.json` `battles[NNNN].units[NN]`, scoped to a battle | New units continue the original list without gaps, normally up to 12; each needs `job`, `x` and `y`. Event unit selectors can look up characters or live registry entries, not a fixed battle-unit number; mapping to added units needs further investigation. | Units are created when the battle is prepared. A battle snapshot keeps its state; cartridge-save persistence is unverified. Independent definitions of the same new unit collide; a direct dependent can edit it. Required predecessors and selected winner results must leave a complete, contiguous list. |
| New language | `text/<code>/language.json`, global locale code | Text paths use the locale code and the chooser assigns a number in code order. | The cartridge save stores a numerical language selection. A changed set or ordering can select a different new language. |
| Font slot | `data/font.json` and `graphics/font/`, scoped to the font | Slots include free places for letters up to 3174. Text resolves through the font's characters. | Conflicting edits use the existing merge rules. Cartridge-save persistence of glyph slot numbers is unverified. |
| Rumor | `data/rumors.json` `rumors[NNNN]`, global record 0000–0090; the guide identifies 15 free positions | Body N is in `archives/archive_13`; title N+1 is a shared `strings/misc_labels` entry. Reading sets event 1281+N. New uses in mission, rumor, clan and `if_flag`/`set_flag` event fields check a selected claimed owner; API 5 can require `mod-id:NNNN` even if removed. Other consumers and historical uses need review. | Independent changed records or bodies claim the same new slot across languages; title-only claims are explicit in API 5. Direct dependents can edit it. The read event is saved, but ownership across saves is not protected. |
| Event task or label | Labels and task IDs within one event's commands | `run`, `jump`, `start` and related commands refer to labels or tasks. | Labels are local to the compiled event. Save and snapshot behavior during a running event needs review. |
| HD texture | `hd/` path and native tile colors | The loader matches original 8×8 color squares. Several pictures can claim a square. | Later mods win a matching square. Palette variants and unintended equal tiles need review. |

API 5 `requires_assets` can explicitly require the original owner of a new
item, original-locale dialogue line, sprite frame or battle unit by its scoped
ID. The requirement is checked after selected options and winners; it remains
an additional manifest dependency rather than a replacement for asset-file
references. Custom-locale-only dialogue and saved ownership remain open.

Sources include [modding](../modding.md), [asset formats](../asset_pack.md),
[mod_names.rs](../../crates/recomp/src/mod_names.rs),
[mods.rs](../../crates/recomp/src/mods.rs),
[assets.rs](../../crates/recomp/src/assets.rs) and
[new_item_assets.rs](../../crates/gba-core/src/rom_data/new_item_assets.rs),
[battle_assets.rs](../../crates/gba-core/src/rom_data/battle_assets.rs) and
the [event selector review](../rom_data_scripts.md#unit-actor-population-flag-command-37-eur).
The known list above does not establish that every selectable ID or every
cross-file reference has been found.
