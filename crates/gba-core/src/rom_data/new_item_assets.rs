//! Items that the original does not have. The game finds an item by its number in a few tables, and
//! the bag keeps any number above 375 with the weapons and the armor. So the tables move to the
//! extension with more rows, and the words with their addresses follow. Format: docs/asset_pack.md.
use super::icon_assets::Icons;
use super::item_assets::{self, Item};
use super::items::{Items, Record, RECORD_BYTES, RECORD_COUNT, SOURCE_OFFSET};
use super::new_consumable_assets::{self, Consumable};
use super::record_assets::Edit;
use super::portrait_assets::Image;
use super::text_assets::LOCALES;
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "ffta-new-items-1";
/// 376 to 502 are mission items in some screens, and pictures go on to 521.
pub const NUMBERS: std::ops::RangeInclusive<usize> = 601..=999;
/// Potions and the like, from this number to the last original one, have their own place in the bag.
const FIRST_CONSUMABLE: usize = 362;
/// The game counts what a list of a shop shows in one byte.
const MOST_IN_LIST: usize = 255;
const GUEST_ROM: u32 = 0x0800_0000;

/// The words with the address of the item table, except one for the shops.
pub(crate) const TABLE_WORDS: [u32; 69] = [
    0x2_c4d8, 0x3_9064, 0x3_92ac, 0x3_b8c8, 0x3_ba18, 0x4_7890, 0x4_b014, 0x5_e53c, 0x6_9614, 0x6_aa18,
    0x6_d45c, 0x6_ed80, 0x6_f4d0, 0x6_fd94, 0x6_ff44, 0x7_00fc, 0x7_0400, 0x7_05f0, 0x7_0c14, 0x7_0cec,
    0x7_12c8, 0x7_1ea8, 0x7_2020, 0x7_2150, 0x7_2914, 0x7_706c, 0x7_a898, 0x7_ad10, 0x7_c388, 0x7_c42c,
    0x7_c4d0, 0x7_c574, 0x7_c664, 0x7_c844, 0x7_c9d0, 0x7_ca80, 0x7_cb30, 0x7_cbe0, 0x7_cce4, 0x7_ceb4,
    0x8_2604, 0x8_f660, 0x8_fa64, 0x8_fb08, 0x8_fbac, 0x8_fc50, 0x8_fcf4, 0x8_fddc, 0x8_fee4, 0x8_ff84,
    0x9_0024, 0x9_00c4, 0x9_0164, 0x9_022c, 0x9_12c8, 0xc_e20c, 0xc_f6d4, 0xc_f8dc, 0xd_0224, 0xd_5c78,
    0xd_5cc0, 0x13_0d18, 0x13_1244, 0x13_29c4, 0x13_3780, 0x13_37e8, 0x13_42d8, 0x13_430c, 0x13_433c,
];
/// 08071218 looks for the kinds that a shop sells, first among all items but the consumables and then
/// among those. With a higher last number the first search finds the consumables too, so the second
/// one gets a table where no shop sells any.
pub(crate) const SHOP_KINDS_LAST: u32 = 0x7_12c4;
const SHOP_CONSUMABLES: u32 = 0x7_137c;
/// 080CF820 makes the list of one kind.
const SHOP_LIST_LAST: u32 = 0xc_f86c;

/// 0801ABC0 finds the archive with a text from its number: rows of a kind, a first and a last number.
/// The last one is free. Kind 21 is archive 24, the help of the items.
const HELP_ROW: u32 = 0x37_145c;
const HELP_KIND: u16 = 21;
/// Numbers that no text has.
const FIRST_HELP: usize = 2000;
pub const HELP_ARCHIVE: usize = 24;

/// 080CEC3C says whether an item is a weapon, from its number: 1 to 252.
const IS_A_WEAPON: u32 = 0xc_ec3c;
/// 080CE63C checks what a unit wears. A table has the place of its code for each way to wear an item,
/// here for what is held in one hand, where it asks for the number again.
const WAYS_TO_WEAR: u32 = 0xc_e6f8;
const WAYS: [u32; 7] = [0x080c_e718, 0x080c_e7e0, 0x080c_e83e, 0x080c_e83e, 0x080c_e83e, 0x080c_e83e, 0x080c_e836];
/// In the routine below.
const HELD_IN_ONE_HAND: u32 = 0x24;
/// The words after it, which begin with the place of the item table.
const ROUTINE_WORDS: [u32; 5] = [
    *NUMBERS.start() as u32,
    WAYS[0] + 1,
    0x080c_e847, // not allowed
    0x080c_e831, // a second hand
    0x080c_e75b, // after the question whether it is a weapon
];

/// 080D5C34 draws what a battle without a mission leaves, from these addresses of the table and to these last items.
pub(super) const DRAW_TABLES: [u32; 2] = [0xd_5c78, 0xd_5cc0];
pub(super) const DRAW_LAST: [u32; 2] = [0xd_5c7c, 0xd_5cc4];

/// Places that take any number above 375 for a mission item: rewards, treasures and their names.
struct Choice {
    /// `cmp register, r0` with 375, which the word before has.
    at: u32,
    register: u16,
    /// 375 in the original. Now the routine that chooses, and the comparison goes there.
    word: u32,
    item: u32,
    mission_item: u32,
}
const fn choice(at: u32, register: u16, word: u32, item: u32, mission_item: u32) -> Choice {
    Choice { at, register, word, item, mission_item }
}
const CHOICES: [Choice; 10] = [
    choice(0x1_627e, 2, 0x1_6288, 0x1_6282, 0x1_628c), // names in the pub
    choice(0x1_a710, 2, 0x1_a720, 0x1_a714, 0x1_a724),
    choice(0x3_b85c, 8, 0x3_b8c4, 0x3_b860, 0x3_b8cc), // treasures of the map
    choice(0x3_b9ba, 8, 0x3_ba14, 0x3_b9be, 0x3_ba24),
    choice(0x3_c0ca, 2, 0x3_c0e0, 0x3_c0ce, 0x3_c0e4),
    choice(0x4_0852, 1, 0x4_08d4, 0x4_0914, 0x4_0856), // what to throw away
    choice(0x4_0df6, 5, 0x4_0e08, 0x4_0e10, 0x4_0dfa),
    choice(0x4_779c, 9, 0x4_77f8, 0x4_7800, 0x4_77a0), // gifts of the clan
    choice(0x4_7e06, 4, 0x4_7e38, 0x4_7e44, 0x4_7e0a), // results of a mission
    choice(0x4_7e86, 4, 0x4_7eb8, 0x4_7ec4, 0x4_7e8a),
];
/// The last mission item, in tables that hold both.
const LAST_MISSION_ITEM: u32 = 502;

/// Whether tables that give items to the clan can have this number. Whether a mod defines it comes later.
pub(super) fn can_be_given(item: u32) -> bool {
    item <= LAST_MISSION_ITEM || NUMBERS.contains(&(item as usize))
}

const SHOP_FLAGS: u8 = 0b0111_0000;
const TYPE: usize = 0x08;
const LAST_WEAPON: u8 = 19;
const SHIELD: u8 = 20;
const CONSUMABLE: u8 = 30;
const PLACE: usize = 0x0b;
const FLAG_BITS: usize = 0x0c;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Words {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct NewItem {
    /// The original item that gives everything not written here, the picture included.
    pub like: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The other languages, by their folder of texts.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub translations: BTreeMap<String, Words>,
    /// Fields of data/items.json.
    pub values: Item,
    /// For a consumable: fields of data/abilities.json for what it does.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub ability: Edit,
}
/// Content of the file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct NewItems {
    pub items: BTreeMap<String, NewItem>,
}

fn number(key: &str) -> Option<usize> {
    key.parse().ok().filter(|id| NUMBERS.contains(id) && format!("{id:04}") == key)
}

/// New lines of the texts: language, place after the last original one, and the line.
pub type Lines = Vec<(usize, usize, String)>;

impl NewItems {
    pub fn numbers(&self) -> BTreeSet<usize> {
        self.items.keys().filter_map(|key| number(key)).collect()
    }

    /// Names and descriptions, in the order of the items. An item without its own description gets
    /// that of its model, which `help` gives.
    pub fn lines(&self, help: impl Fn(usize, usize) -> Result<String, String>) -> Result<(Lines, Lines), Vec<String>> {
        let (mut names, mut descriptions, mut errors) = (Vec::new(), Vec::new(), Vec::new());
        for (at, (key, item)) in self.items.iter().enumerate() {
            let mut wrong = |text: String| errors.push(format!("data/new_items.json item {key}: {text}"));
            if item.name.trim().is_empty() {
                wrong("name is missing".into());
            }
            for locale in item.translations.keys().filter(|locale| !LOCALES[1..].contains(&locale.as_str())) {
                wrong(format!("unknown language {locale:?} in translations; use one of: {}", LOCALES[1..].join(", ")));
            }
            let Some(model) = self.model(item) else { continue };
            for (language, locale) in LOCALES.iter().enumerate() {
                let own = item.translations.get(*locale);
                names.push((language, at, own.and_then(|own| own.name.clone()).unwrap_or_else(|| item.name.clone())));
                let text = own.and_then(|own| own.description.clone()).or_else(|| item.description.clone());
                match text.map_or_else(|| help(language, model - 1), Ok) {
                    Ok(text) => descriptions.push((language, at, text)),
                    Err(error) => wrong(error),
                }
            }
        }
        if errors.is_empty() { Ok((names, descriptions)) } else { Err(errors) }
    }

    fn model(&self, item: &NewItem) -> Option<usize> {
        item.like.parse().ok().filter(|id| (1..RECORD_COUNT).contains(id) && format!("{id:04}") == item.like)
    }

    /// The new consumables in order, with their place among all new items.
    fn consumables(&self) -> impl Iterator<Item = (usize, &str, &NewItem)> {
        let consumable = |item: &NewItem| self.model(item).is_some_and(|model| model >= FIRST_CONSUMABLE);
        self.items.iter().enumerate().filter(move |(_, (_, item))| consumable(item)).map(|(at, (key, item))| (at, key.as_str(), item))
    }

    /// The names of the abilities of new consumables, in their order.
    pub fn labels(&self) -> Lines {
        let mut lines = Vec::new();
        for (at, (_, _, item)) in self.consumables().enumerate() {
            for (language, locale) in LOCALES.iter().enumerate() {
                let own = item.translations.get(*locale).and_then(|own| own.name.clone());
                lines.push((language, at, own.unwrap_or_else(|| item.name.clone())));
            }
        }
        lines
    }
    pub fn consumable_count(&self) -> usize {
        self.consumables().count()
    }

    /// The whole table of items, and the model of each new one.
    fn table(&self, items: &Items, first_name: usize, done: &[Segment]) -> Result<(Vec<u8>, BTreeMap<usize, usize>), Vec<String>> {
        let mut errors = Vec::new();
        let highest = item_assets::highest(items);
        let mut table: Vec<u8> = items.records.iter().flat_map(Record::source_bytes).collect();
        overlay(&mut table, SOURCE_OFFSET, done);
        let last = self.items.keys().filter_map(|key| number(key)).max().unwrap_or(0);
        table.resize((last + 1) * RECORD_BYTES, 0);
        let mut models = BTreeMap::new();
        for (at, (key, item)) in self.items.iter().enumerate() {
            let mut add = || -> Result<(), String> {
                let id = number(key).ok_or_else(|| format!("new items go from {:04} to {:04}", NUMBERS.start(), NUMBERS.end()))?;
                let model = self.model(item).ok_or_else(|| format!("like {:?} must be one of the items 0001 to {:04}", item.like, RECORD_COUNT - 1))?;
                if item.values.name.is_some() {
                    return Err("write the name beside values, not inside".into());
                }
                let mut bytes: [u8; RECORD_BYTES] = table[model * RECORD_BYTES..][..RECORD_BYTES].try_into().unwrap();
                item_assets::apply(&item.values, &mut bytes, &highest)?;
                let consumable = model >= FIRST_CONSUMABLE;
                if consumable && item.values.kind.as_ref().is_some_and(|kind| kind != "consumable") {
                    return Err("an item like a consumable stays consumable".into());
                }
                if !consumable && item.values.kind.as_deref() == Some("consumable") {
                    return Err(format!("only an item like one of {FIRST_CONSUMABLE:04} to {:04} can be consumable", RECORD_COUNT - 1));
                }
                if !consumable && !item.ability.is_empty() {
                    return Err("only consumables have an ability".into());
                }
                bytes[..2].copy_from_slice(&((first_name + at) as u16).to_le_bytes());
                bytes[2..4].copy_from_slice(&((FIRST_HELP + at) as u16).to_le_bytes());
                table[id * RECORD_BYTES..][..RECORD_BYTES].copy_from_slice(&bytes);
                models.insert(id, model);
                Ok(())
            };
            if let Err(error) = add() {
                errors.push(format!("data/new_items.json item {key}: {error}"));
            }
        }
        errors.extend(long_lists(&table));
        if errors.is_empty() { Ok((table, models)) } else { Err(errors) }
    }

    /// `first_lines` are the places of the first new name, description and name of an ability,
    /// `pictures` those that replace the one of the model, and `done` all other changes, which the
    /// moved tables keep.
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        &self,
        items: &Items,
        [first_name, first_help, first_label]: [usize; 3],
        abilities: &new_consumable_assets::Sources,
        icons: &Icons,
        pictures: &BTreeMap<usize, Image>,
        done: &[Segment],
        out: &mut Extension,
    ) -> Result<Vec<Segment>, Vec<String>> {
        let (table, models) = self.table(items, first_name, done)?;
        let unknown: Vec<_> = pictures.keys().filter(|id| !models.contains_key(id)).map(|id| format!("{}: data/new_items.json has no such item", icons.file(*id))).collect();
        if !unknown.is_empty() {
            return Err(unknown);
        }
        let last = table.len() / RECORD_BYTES - 1;
        let mut segments = icons.grow(&models, pictures, done, out)?;
        let build = || -> Result<(), String> {
            let moved = GUEST_ROM + out.add(&mut segments, table)?;
            // A mod can give the draw a table of its own.
            let own_draw = done.iter().any(|segment| segment.offset == DRAW_TABLES[0]);
            segments.extend(TABLE_WORDS.iter().filter(|offset| !(own_draw && DRAW_TABLES.contains(offset))).map(|offset| word(*offset, moved)));
            if !own_draw {
                segments.extend(DRAW_LAST.map(|offset| word(offset, last as u32)));
            }
            for choice in &CHOICES {
                let routine = GUEST_ROM + out.add(&mut segments, choice.routine())?;
                // bx r0, after the original `ldr r0, =word`.
                segments.push(Segment { offset: choice.at, bytes: vec![0x00, 0x47] });
                segments.push(word(choice.word, routine + 1));
            }
            let mut routine: Vec<u8> = ROUTINE.iter().flat_map(|code| code.to_le_bytes()).collect();
            routine.extend([moved].into_iter().chain(ROUTINE_WORDS).flat_map(u32::to_le_bytes));
            let routine = GUEST_ROM + out.add(&mut segments, routine)?;
            // ldr r1, =routine; bx r1. Odd addresses are Thumb code.
            let entry = [0x00, 0x49, 0x08, 0x47];
            segments.push(Segment { offset: IS_A_WEAPON, bytes: entry.into_iter().chain((routine + 1).to_le_bytes()).collect() });
            let ways = [routine + HELD_IN_ONE_HAND].into_iter().chain(WAYS[1..].iter().copied());
            let ways = out.add(&mut segments, ways.flat_map(u32::to_le_bytes).collect())?;
            segments.push(word(WAYS_TO_WEAR, GUEST_ROM + ways));
            let none = out.add(&mut segments, vec![0; (RECORD_COUNT - FIRST_CONSUMABLE) * RECORD_BYTES])?;
            segments.push(word(SHOP_CONSUMABLES, GUEST_ROM + none - (FIRST_CONSUMABLE * RECORD_BYTES) as u32));
            segments.extend([SHOP_KINDS_LAST, SHOP_LIST_LAST].map(|offset| word(offset, last as u32)));
            let first = FIRST_HELP - first_help;
            let row = [HELP_KIND, first as u16, (FIRST_HELP + self.items.len() - 1) as u16];
            segments.push(Segment { offset: HELP_ROW, bytes: row.into_iter().flat_map(u16::to_le_bytes).collect() });
            Ok(())
        };
        build().map_err(|error| vec![format!("data/new_items.json: {error}")])?;
        let consumables: Vec<Consumable> = self
            .consumables()
            .enumerate()
            .map(|(at, (place, key, item))| Consumable {
                item: number(key).unwrap_or(0),
                like: self.model(item).unwrap_or(0),
                label: first_label + at,
                help: FIRST_HELP + place,
                ability: &item.ability,
            })
            .collect();
        if !consumables.is_empty() {
            let moved = segments.iter().find(|segment| segment.offset == TABLE_WORDS[0]).map(|segment| u32::from_le_bytes(segment.bytes[..4].try_into().unwrap()));
            segments.extend(new_consumable_assets::build(&consumables, abilities, moved.unwrap_or(0), done, out)?);
        }
        Ok(segments)
    }
}

impl Choice {
    /// The opcode of `cmp register, r0`.
    fn compare(&self) -> u16 {
        if self.register < 8 { 0x4280 | self.register } else { 0x4580 | (self.register - 8) }
    }
    fn routine(&self) -> Vec<u8> {
        let codes = [
            0x4804, // ldr r0, =last number below the new items
            self.compare(),
            0xd802, // bhi item
            0x4804, // ldr r0, =last item
            self.compare(),
            0xd801, // bhi mission item
            0x4803, // item: ldr r0, =item
            0x4700, // bx r0
            0x4803, // mission item: ldr r0, =mission item
            0x4700, // bx r0
        ];
        let words = [*NUMBERS.start() as u32 - 1, RECORD_COUNT as u32 - 1, GUEST_ROM + self.item + 1, GUEST_ROM + self.mission_item + 1];
        codes.into_iter().flat_map(u16::to_le_bytes).chain(words.into_iter().flat_map(u32::to_le_bytes)).collect()
    }
}

pub(super) fn word(offset: u32, value: u32) -> Segment {
    Segment { offset, bytes: value.to_le_bytes().to_vec() }
}

/// Repeats in `bytes`, which were at `offset`, what `segments` change there.
pub(super) fn overlay(bytes: &mut [u8], offset: u32, segments: &[Segment]) {
    let end = offset as usize + bytes.len();
    for segment in segments {
        let start = segment.offset as usize;
        for (at, byte) in (start..).zip(&segment.bytes).filter(|(at, _)| (offset as usize..end).contains(at)) {
            bytes[at - offset as usize] = *byte;
        }
    }
}

/// Lists of a shop that could not show all their items.
fn long_lists(table: &[u8]) -> Vec<String> {
    let kind = |row: &[u8]| match (row[PLACE], row[TYPE]) {
        (3, _) => "headgear",
        (4, _) => "clothes and armor",
        (_, 0..=LAST_WEAPON) => "weapons",
        (_, SHIELD) => "shields",
        _ => "other items",
    };
    let mut sold = BTreeMap::new();
    for row in table.chunks(RECORD_BYTES).filter(|row| row[FLAG_BITS] & SHOP_FLAGS != 0 && row[TYPE] != CONSUMABLE) {
        *sold.entry(kind(row)).or_insert(0) += 1;
    }
    let long = sold.into_iter().filter(|(_, count)| *count > MOST_IN_LIST);
    long.map(|(kind, count)| format!("data/new_items.json: shops can show {MOST_IN_LIST} {kind}; with the original ones there are {count}")).collect()
}

#[rustfmt::skip]
const ROUTINE: [u16; 50] = [
    // is a weapon: 0x0
    0x0400, // lsl r0, r0, #16
    0x0c00, // lsr r0, r0, #16
    // weapon: 0x4
    0x1e41, // sub r1, r0, #1
    0x29fb, // cmp r1, #251
    0xd908, // bls yes
    0x4917, // ldr r1, =first new item
    0x4288, // cmp r0, r1
    0xdb07, // blt no
    0x4914, // ldr r1, =items
    0x0140, // lsl r0, r0, #5
    0x1840, // add r0, r0, r1
    0x7a00, // ldrb r0, [r0, #8]
    0x2813, // cmp r0, #19
    0xd801, // bhi no
    // yes: 0x1c
    0x2001, // mov r0, #1
    0x4770, // bx lr
    // no: 0x20
    0x2000, // mov r0, #0
    0x4770, // bx lr
    // held in one hand: 0x24
    0x4810, // ldr r0, =first new item
    0x4286, // cmp r6, r0
    0x4810, // ldr r0, =original check
    0xdb1a, // blt leave
    0x786c, // ldrb r4, [r5, #1]
    0x0660, // lsl r0, r4, #25
    0x0e40, // lsr r0, r0, #25
    0x2801, // cmp r0, #1
    0x480e, // ldr r0, =not allowed
    0xd814, // bhi leave
    0x78a9, // ldrb r1, [r5, #2]
    0x2900, // cmp r1, #0
    0xd111, // bne leave
    0x4642, // mov r2, r8
    0x2a07, // cmp r2, #7
    0xd109, // bne hand
    0x4907, // ldr r1, =items
    0x0170, // lsl r0, r6, #5
    0x1840, // add r0, r0, r1
    0x7b00, // ldrb r0, [r0, #12]
    0x0780, // lsl r0, r0, #30
    0x0fc0, // lsr r0, r0, #31
    0xd002, // beq hand
    0x2000, // mov r0, #0
    0x4907, // ldr r1, =second hand
    0x4708, // bx r1
    // hand: 0x58
    0x0030, // mov r0, r6
    0xf7ff, 0xffd3, // bl weapon
    0x0001, // mov r1, r0
    0x4805, // ldr r0, =kind of weapon
    // leave: 0x62
    0x4700, // bx r0
];

#[cfg(test)]
#[path = "new_item_assets_tests.rs"]
mod tests;
