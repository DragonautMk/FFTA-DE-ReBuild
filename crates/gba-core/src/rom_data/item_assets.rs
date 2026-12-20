//! Editable items: the 32-byte item records as named fields, and compilation of edits into
//! asset-pack segments. Format and rules: docs/asset_pack.md.
use super::record_assets::changed_runs;
use super::text_assets;
use super::items::{Items, Record, RECORD_BYTES, RECORD_COUNT, SOURCE_OFFSET};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Item types 1–30.
pub const TYPES: [&str; 30] = [
    "sword", "blade", "saber", "knightsword", "greatsword", "broadsword", "knife", "rapier",
    "katana", "staff", "rod", "mace", "bow", "greatbow", "spear", "instrument", "knuckles",
    "soul", "gun", "shield", "helm", "ribbon", "hat", "armor", "clothing", "robe", "shoes",
    "armlets", "accessory", "consumable",
];
pub const ELEMENTS: [&str; 9] =
    ["none", "fire", "wind", "earth", "water", "ice", "lightning", "holy", "dark"];
pub const PLACES: [&str; 8] =
    ["none", "one_hand", "two_hands", "head", "body", "feet", "arms", "accessory"];
/// Bits 0–7. `random_any_stage` adds the item to the stage list used for random rewards.
pub const FLAGS: [&str; 8] = [
    "dual_wield", "one_hand", "two_hands", "discount", "shop_stage_1", "shop_stage_2",
    "shop_stage_3", "random_any_stage",
];
/// The common unit palettes, see `palette_assets`.
pub const ATTACK_PALETTES: [&str; 3] = ["blue", "red", "green"];
/// What wearing the item does, 1–65. Elements come in fives; the strongest of absorb, nullify,
/// halve and weak wins when several items disagree.
pub const EFFECTS: [&str; 65] = [
    "absorb_fire", "nullify_fire", "halve_fire", "weak_fire", "boost_fire",
    "absorb_wind", "nullify_wind", "halve_wind", "weak_wind", "boost_wind",
    "absorb_earth", "nullify_earth", "halve_earth", "weak_earth", "boost_earth",
    "absorb_water", "nullify_water", "halve_water", "weak_water", "boost_water",
    "absorb_ice", "nullify_ice", "halve_ice", "weak_ice", "boost_ice",
    "absorb_lightning", "nullify_lightning", "halve_lightning", "weak_lightning", "boost_lightning",
    "absorb_holy", "nullify_holy", "halve_holy", "weak_holy", "boost_holy",
    "absorb_dark", "nullify_dark", "halve_dark", "weak_dark", "boost_dark",
    "immune_frog", "immune_stop", "immune_slow", "immune_charm", "immune_disable",
    "immune_immobilize", "immune_berserk", "immune_blind", "immune_confuse", "immune_doom",
    "immune_sleep", "immune_petrify", "immune_ko", "immune_silence", "immune_poison",
    "immune_all", "immune_group_1", "immune_group_2", "immune_group_3", "better_steal",
    "drain_hp", "remove_doom", "heal_target", "auto_raise", "auto_reflect",
];

/// One item. Every field is optional in an edit; an absent field keeps its original value.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// English name, for reading only: names are edited in the text tables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub buy_price: Option<u16>,
    pub sell_price: Option<u16>,
    pub attack: Option<i8>,
    pub defense: Option<i8>,
    pub magic_power: Option<i8>,
    pub magic_resistance: Option<i8>,
    pub speed: Option<i8>,
    pub evade: Option<i8>,
    pub r#move: Option<i8>,
    pub jump: Option<i8>,
    pub element: Option<String>,
    pub range: Option<u8>,
    pub place: Option<String>,
    pub flags: Option<Vec<String>>,
    pub effects: Option<Vec<String>>,
    pub ability_set: Option<u8>,
    pub random_category: Option<u8>,
    /// Sprite of the weapon during an attack; the menus have their own drawings.
    pub attack_sprite: Option<u8>,
    pub attack_palette: Option<String>,
}

/// Item number to edit.
pub type ItemEdits = BTreeMap<usize, Item>;

const BUY: usize = 0x04;
const SELL: usize = 0x06;
const TYPE: usize = 0x08;
const ELEMENT: usize = 0x09;
const RANGE: usize = 0x0a;
const PLACE: usize = 0x0b;
const FLAG_BITS: usize = 0x0c;
const ATTACK_PALETTE: usize = 0x0d;
const ATTACK_SPRITE: usize = 0x0e;
const STATS: usize = 0x10;
const RANDOM_GROUP: usize = 0x18;
const EFFECT: usize = 0x1a;
pub const ABILITY_SET: usize = 0x1d;

/// Full readable form of one record.
pub fn export(record: &Record, name: String) -> Result<Item, String> {
    let bytes = record.source_bytes();
    let half = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let stat = |i: usize| Some(bytes[STATS + i] as i8);
    let named = |names: &[&str], index: usize, what: &str| {
        names.get(index).map(|n| n.to_string()).ok_or_else(|| format!("unknown {what} {index}"))
    };
    if [0x0f, 0x19, 0x1e, 0x1f].iter().any(|&at| bytes[at] != 0) {
        return Err("unused bytes are not zero".into());
    }
    Ok(Item {
        name: Some(name),
        kind: Some(named(&TYPES, usize::from(bytes[TYPE]).wrapping_sub(1), "type")?),
        buy_price: Some(half(BUY)),
        sell_price: Some(half(SELL)),
        attack: stat(0),
        defense: stat(1),
        magic_power: stat(2),
        magic_resistance: stat(3),
        speed: stat(4),
        evade: stat(5),
        r#move: stat(6),
        jump: stat(7),
        element: Some(named(&ELEMENTS, bytes[ELEMENT].into(), "element")?),
        range: Some(bytes[RANGE]),
        place: Some(named(&PLACES, bytes[PLACE].into(), "place")?),
        flags: Some(
            (0..8).filter(|bit| bytes[FLAG_BITS] >> bit & 1 != 0).map(|bit| FLAGS[bit].into()).collect(),
        ),
        effects: Some(
            bytes[EFFECT..EFFECT + 3]
                .iter()
                .filter(|e| **e != 0)
                .map(|e| named(&EFFECTS, usize::from(*e) - 1, "effect"))
                .collect::<Result<_, _>>()?,
        ),
        ability_set: Some(bytes[ABILITY_SET]),
        random_category: Some(bytes[RANDOM_GROUP]),
        attack_sprite: Some(bytes[ATTACK_SPRITE]),
        attack_palette: Some(named(&ATTACK_PALETTES, bytes[ATTACK_PALETTE].into(), "attack palette")?),
    })
}

fn index(names: &[&str], value: &str, what: &str) -> Result<u8, String> {
    names
        .iter()
        .position(|n| *n == value)
        .map(|i| i as u8)
        .ok_or_else(|| format!("unknown {what} {value:?}; use one of: {}", names.join(", ")))
}

/// Numbers that index other tables may not exceed the largest original value: the game does
/// not check them, so a larger one would read past the end of those tables.
pub(super) fn apply(item: &Item, bytes: &mut [u8; RECORD_BYTES], highest: &[u8; RECORD_BYTES]) -> Result<(), String> {
    let mut indexed = |at: usize, value: Option<u8>, what: &str| match value {
        Some(value) if value > highest[at] => {
            Err(format!("{what} {value} does not exist; the highest is {}", highest[at]))
        }
        Some(value) => {
            bytes[at] = value;
            Ok(())
        }
        None => Ok(()),
    };
    indexed(RANGE, item.range, "range")?;
    indexed(ATTACK_SPRITE, item.attack_sprite, "attack_sprite")?;
    indexed(RANDOM_GROUP, item.random_category, "random_category")?;
    indexed(ABILITY_SET, item.ability_set, "ability_set")?;
    if let Some(effects) = &item.effects {
        if effects.len() > 3 {
            return Err("an item has at most three effects".into());
        }
        bytes[EFFECT..EFFECT + 3].fill(0);
        for (i, effect) in effects.iter().enumerate() {
            bytes[EFFECT + i] = index(&EFFECTS, effect, "effect")? + 1;
        }
    }
    if let Some(kind) = &item.kind {
        bytes[TYPE] = index(&TYPES, kind, "type")? + 1;
    }
    if let Some(element) = &item.element {
        bytes[ELEMENT] = index(&ELEMENTS, element, "element")?;
    }
    if let Some(place) = &item.place {
        bytes[PLACE] = index(&PLACES, place, "place")?;
    }
    if let Some(palette) = &item.attack_palette {
        bytes[ATTACK_PALETTE] = index(&ATTACK_PALETTES, palette, "attack_palette")?;
    }
    if let Some(flags) = &item.flags {
        bytes[FLAG_BITS] = flags
            .iter()
            .try_fold(0, |bits, flag| Ok::<_, String>(bits | 1 << index(&FLAGS, flag, "flag")?))?;
    }
    for (at, price) in [(BUY, item.buy_price), (SELL, item.sell_price)] {
        if let Some(price) = price {
            bytes[at..at + 2].copy_from_slice(&price.to_le_bytes());
        }
    }
    let stats = [
        item.attack, item.defense, item.magic_power, item.magic_resistance, item.speed,
        item.evade, item.r#move, item.jump,
    ];
    for (i, stat) in stats.into_iter().enumerate() {
        if let Some(stat) = stat {
            bytes[STATS + i] = stat as u8;
        }
    }
    Ok(())
}

/// The largest value of each byte in the original.
pub(super) fn highest(items: &Items) -> [u8; RECORD_BYTES] {
    let mut highest = [0; RECORD_BYTES];
    for record in &items.records {
        for (top, byte) in highest.iter_mut().zip(record.source_bytes()) {
            *top = byte.max(*top);
        }
    }
    highest
}

/// Compile edits. `name` gives the original English name and the text entry that holds it.
pub fn build(
    items: &Items,
    edits: &ItemEdits,
    name: impl Fn(usize) -> Result<(String, u16), String>,
) -> Result<Vec<Segment>, Vec<String>> {
    let highest = highest(items);
    let mut segments = Vec::new();
    let mut errors = Vec::new();
    for (&id, item) in edits {
        let result = (|| {
            // Record 0 is the game's "no item".
            let record = items
                .records
                .get(id)
                .filter(|_| id != 0)
                .ok_or_else(|| format!("no such item; they go from 0001 to {:04}", RECORD_COUNT - 1))?;
            if let Some(given) = &item.name {
                let (original, entry) = name(id)?;
                if !text_assets::same_text(given, &original) {
                    return Err(format!(
                        "name is only a label here; edit entry {entry:04} of text/<locale>/strings/names.json"
                    ));
                }
            }
            let original = record.source_bytes();
            let mut bytes = original;
            apply(item, &mut bytes, &highest)?;
            let start = SOURCE_OFFSET + (id * RECORD_BYTES) as u32;
            segments.extend(changed_runs(start, &original, &bytes));
            Ok(())
        })();
        if let Err(error) = result {
            errors.push(format!("data/items.json item {id:04}: {error}"));
        }
    }
    if errors.is_empty() { Ok(segments) } else { Err(errors) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Items {
        let mut sword = [0u8; 32];
        sword[..0x18].copy_from_slice(&[
            124, 0, 0xc3, 2, 0x2c, 1, 150, 0, 1, 0, 1, 1, 0b0111_1011, 2, 124, 0, 25, 0, 0, 0, 0, 0, 0, 0,
        ]);
        sword[0x1a] = 9;
        sword[0x1d] = 1;
        let record = |row: &[u8; 32]| Record {
            halfwords_00_06: std::array::from_fn(|i| u16::from_le_bytes([row[2 * i], row[2 * i + 1]])),
            bytes_08_0f: row[8..16].try_into().unwrap(),
            signed_10_17: std::array::from_fn(|i| row[16 + i] as i8),
            bytes_18_1f: row[24..].try_into().unwrap(),
        };
        Items { source_offset: SOURCE_OFFSET, records: vec![record(&[0; 32]), record(&sword)] }
    }
    fn name(_: usize) -> Result<(String, u16), String> {
        Ok(("Short Sword".into(), 124))
    }

    #[test]
    fn a_full_export_builds_nothing_and_an_edit_only_its_bytes() {
        let items = items();
        let mut item = export(&items.records[1], "Short Sword".into()).unwrap();
        assert_eq!((item.buy_price, item.attack), (Some(300), Some(25)));
        assert_eq!(item.flags.as_ref().unwrap().len(), 6);
        assert_eq!(build(&items, &BTreeMap::from([(1, item.clone())]), name), Ok(vec![]));
        item.buy_price = Some(301);
        item.attack = Some(-1);
        assert_eq!(
            build(&items, &BTreeMap::from([(1, item)]), name).unwrap(),
            [
                Segment { offset: SOURCE_OFFSET + 0x24, bytes: vec![0x2d] },
                Segment { offset: SOURCE_OFFSET + 0x30, bytes: vec![0xff] },
            ]
        );
    }

    #[test]
    fn values_the_game_cannot_resolve_are_refused() {
        let items = items();
        let error = |json: &str, id: usize| {
            let item: Item = serde_json::from_str(json).unwrap();
            build(&items, &BTreeMap::from([(id, item)]), name).unwrap_err().remove(0)
        };
        assert!(error("{}", 0).contains("no such item"));
        assert!(error("{}", 2).contains("no such item"));
        assert!(error(r#"{"attack_sprite":125}"#, 1).contains("highest is 124"));
        assert!(error(r#"{"attack_palette":"pink"}"#, 1).contains("use one of: blue, red, green"));
        assert!(error(r#"{"effects":["absorb_mud"]}"#, 1).contains("unknown effect"));
        assert!(error(r#"{"type":"swrod"}"#, 1).contains("unknown type"));
        assert!(error(r#"{"name":"Sabre"}"#, 1).contains("entry 0124"));
        assert!(serde_json::from_str::<Item>(r#"{"price":1}"#).is_err());
        assert!(serde_json::from_str::<Item>(r#"{"attack":200}"#).is_err());
    }
}
