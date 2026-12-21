//! New consumables. Each one gets an ability of its own after the original ones and a row of the Item
//! command after the original rows. The game finds the item of a row and the item of an ability in two
//! switches, which routines with tables replace. Format: docs/asset_pack.md.
use super::conditional_descriptor_bank_zero as bank_zero;
use super::metadata28::{RECORD_BYTES, RECORD_COUNT, SOURCE};
use super::metadata52;
use super::new_item_assets::{overlay, word};
use super::record_assets::{Edit, ABILITIES};
use crate::asset_pack::{Extension, Segment};

const GUEST_ROM: u32 = 0x0800_0000;
/// The item of each row of the Item command, from row 1. Row 15 has ability 265 and no item, and the
/// menu never shows it.
pub(super) const ROW_ITEMS: [u16; 15] = [362, 363, 364, 365, 366, 375, 369, 370, 371, 373, 372, 367, 374, 368, 0];
const ROW_BYTES: usize = 8;
/// In a row: the ability.
const ROW_ABILITY: usize = 4;
/// 080CEDD0 gives the item of a row, 08137878 the item of an ability. Both begin at a word.
pub(super) const ROW_TO_ITEM: u32 = 0xc_edd0;
pub(super) const ABILITY_TO_ITEM: u32 = 0x13_7878;
/// The first ability that uses an item.
const FIRST_ITEM_ABILITY: usize = 251;
/// The words with the address of the ability table.
pub(super) const ABILITY_WORDS: [u32; 17] = [
    0x2_4540, 0x2_48c4, 0x2_6b9c, 0x2_7e88, 0x2_7f20, 0x2_7ff8, 0x2_8220, 0x2_8340, 0x2_8b94, 0x2_8c88, 0xa_af6c,
    0xb_95a0, 0xc_6918, 0xc_6d0c, 0xd_07d8, 0x13_7ae8, 0x13_7de4,
];
/// 08027D80 makes the menu of the Item command from rows 1 to 14, then adds row 15: `cmp r6, #14`.
pub(super) const MENU_LAST_ROW: u32 = 0x2_7e46;
/// 080CF794 gives the list of a shop that shows an item, and takes consumables only from 362 to 375.
/// A routine at its start answers for new ones and goes back after the four instructions it replaces.
pub(super) const SHOP_KIND: u32 = 0xc_f794;
const SHOP_KIND_BACK: u32 = 0x080c_f79c;
const CONSUMABLES_LIST: u32 = 5;
/// 080CF820 makes a list of a shop: all items for the others, 362 to 375 for consumables. This branch
/// goes there, and without it consumables are looked for among all items as well.
pub(super) const SHOP_CONSUMABLES_BRANCH: u32 = 0xc_f862;
/// 080D0258 lists the items of the bag that a list of a shop shows, for selling (0807085E), and the
/// consumables for 0805E09A: from the 14 places of
/// the consumables for list 5, from the other 361 for the rest. New consumables are among the 361, and
/// the 14 places come right after them, so its start is changed to look at all 375 places for every
/// list: the list of each item still decides. Its own entry cannot jump away, because the jump would
/// take r1, the list.
pub(super) const SELL_LIST: u32 = 0xd_0258;
/// The choice between 1 and 362 in 080D0258, up to its call of 080CEC58(item, &count), which gives the
/// places of the bag for an item, and how many when the pointer is not 0.
pub(super) const SELL_LIST_START: u32 = SELL_LIST + 0x12;
/// The places of the bag: 361, then 14 for consumables.
const ALL_PLACES: u16 = 375;
/// Job 1 gives the rows of the Item command: its last one.
pub(super) const ITEM_ROWS_LAST: u32 = metadata52::SOURCE_OFFSET + metadata52::RECORD_BYTES as u32 + 0x2f;
/// The original has 15 rows. The menu of 08027D80 gets its room from a caller: probably menu template
/// 3 of 08394E44, which holds 22 rows, so 7 new ones. 7 were tried in battle.
pub const MOST: usize = 7;

/// What the build needs of a new consumable.
pub struct Consumable<'a> {
    pub item: usize,
    /// The original consumable that it copies.
    pub like: usize,
    /// Entry of `menu_labels` with its name, and number of the text with its help.
    pub label: usize,
    pub help: usize,
    /// Fields of data/abilities.json.
    pub ability: &'a Edit,
}

/// The original tables: the abilities and the rows of the Item command from row 1.
pub struct Sources {
    pub abilities: Vec<u8>,
    pub rows: Vec<u8>,
}

/// The ability of an original consumable.
fn ability_of(rows: &[u8], item: usize) -> Option<usize> {
    let row = ROW_ITEMS.iter().position(|own| usize::from(*own) == item)?;
    let bytes = rows.get(row * ROW_BYTES..)?;
    Some(u16::from_le_bytes([bytes[ROW_ABILITY], bytes[ROW_ABILITY + 1]]).into())
}

/// The ability of the `at`-th new consumable.
pub fn ability_number(at: usize) -> usize {
    RECORD_COUNT + at
}

/// `items` is the address of the table of items, with the new ones.
pub fn build(consumables: &[Consumable], sources: &Sources, items: u32, done: &[Segment], out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
    if consumables.len() > MOST {
        return Err(vec![format!("data/new_items.json: the Item command can have {MOST} new consumables; there are {}", consumables.len())]);
    }
    let mut abilities = sources.abilities.clone();
    overlay(&mut abilities, SOURCE, done);
    let mut rows = sources.rows.clone();
    overlay(&mut rows, bank_zero::RECORD_OFFSET, done);
    let (mut table, mut new_rows, mut errors) = (abilities.clone(), Vec::new(), Vec::new());
    let mut items_of_abilities = vec![0u16; RECORD_COUNT - FIRST_ITEM_ABILITY + consumables.len()];
    for (row, item) in ROW_ITEMS.iter().enumerate().filter(|(_, item)| **item != 0) {
        let ability = u16::from_le_bytes([rows[row * ROW_BYTES + ROW_ABILITY], rows[row * ROW_BYTES + ROW_ABILITY + 1]]);
        items_of_abilities[usize::from(ability) - FIRST_ITEM_ABILITY] = *item;
    }
    for (at, consumable) in consumables.iter().enumerate() {
        let place = format!("data/new_items.json item {:04}", consumable.item);
        let Some(model) = ability_of(&rows, consumable.like) else {
            errors.push(format!("{place}: item {:04} is not a consumable", consumable.like));
            continue;
        };
        let number = ability_number(at);
        let mut record = abilities[model * RECORD_BYTES..][..RECORD_BYTES].to_vec();
        record[..2].copy_from_slice(&(consumable.label as u16).to_le_bytes());
        for (key, value) in consumable.ability {
            let set = if key == "name" { Err("the ability has the name of the item".into()) } else { ABILITIES.set(&abilities, number, &mut record, key, value) };
            if let Err(error) = set {
                errors.push(format!("{place}: ability {error}"));
            }
        }
        table.extend(record);
        let row = rows.chunks_exact(ROW_BYTES).find(|row| usize::from(u16::from_le_bytes([row[ROW_ABILITY], row[ROW_ABILITY + 1]])) == model).unwrap();
        new_rows.extend((consumable.label as u16).to_le_bytes());
        new_rows.extend((consumable.help as u16).to_le_bytes());
        new_rows.extend((number as u16).to_le_bytes());
        new_rows.extend(&row[ROW_ABILITY + 2..]);
        items_of_abilities[number - FIRST_ITEM_ABILITY] = consumable.item as u16;
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut segments = Vec::new();
    let build = || -> Result<(), String> {
        let moved = GUEST_ROM + out.add(&mut segments, table)?;
        segments.extend(ABILITY_WORDS.map(|offset| word(offset, moved)));
        let all_rows: Vec<u8> = [0; ROW_BYTES].into_iter().chain(rows).chain(new_rows).collect();
        let last_row = all_rows.len() / ROW_BYTES - 1;
        let moved_rows = GUEST_ROM + out.add(&mut segments, all_rows)?;
        segments.push(word(bank_zero::POINTER_OFFSET, moved_rows));
        segments.push(Segment { offset: ITEM_ROWS_LAST, bytes: vec![last_row as u8] });
        // Row 15 has no item, so the loop leaves it out by itself.
        segments.push(Segment { offset: MENU_LAST_ROW, bytes: vec![last_row as u8, 0x2e] });
        let row_items = [0].into_iter().chain(ROW_ITEMS).chain(consumables.iter().map(|c| c.item as u16));
        for (function, first, items) in [(ROW_TO_ITEM, 0, row_items.collect::<Vec<_>>()), (ABILITY_TO_ITEM, FIRST_ITEM_ABILITY, items_of_abilities.clone())] {
            let routine = GUEST_ROM + out.add(&mut segments, lookup(first as u32, &items))?;
            // ldr r1, =routine; bx r1. Odd addresses are Thumb code.
            segments.push(Segment { offset: function, bytes: [0x00, 0x49, 0x08, 0x47].into_iter().chain((routine + 1).to_le_bytes()).collect() });
        }
        let first_new = consumables.iter().map(|c| c.item).min().unwrap_or(0) as u32;
        let routine = GUEST_ROM + out.add(&mut segments, shop_kind(first_new, items))?;
        segments.push(Segment { offset: SHOP_KIND, bytes: [0x00, 0x49, 0x08, 0x47].into_iter().chain((routine + 1).to_le_bytes()).collect() });
        // mov r8, r8
        segments.push(Segment { offset: SHOP_CONSUMABLES_BRANCH, bytes: vec![0xc0, 0x46] });
        segments.push(Segment { offset: SELL_LIST_START, bytes: sell_list_start() });
        Ok(())
    };
    build().map_err(|error| vec![format!("data/new_items.json: {error}")])?;
    Ok(segments)
}

/// The new start of 080D0258 up to its call, which stays in its place: the code that returns from it is
/// the same with or without the change. 375 places from item 1, and the call does not change how many.
pub(super) fn sell_list_start() -> Vec<u8> {
    #[rustfmt::skip]
    let codes: [u16; 7] = [
        0x2000 | (ALL_PLACES / 2), // mov r0, #187
        0x0040, // lsl r0, r0, #1
        0x3000 | (ALL_PLACES % 2), // add r0, #1
        0x9000, // str r0, [sp]: how many
        0x2001, // mov r0, #1
        0x2100, // mov r1, #0
        0x46c0, // nop
    ];
    codes.into_iter().flat_map(u16::to_le_bytes).collect()
}

/// The start of 080CF794: list 5 for new items of the type of consumables, from `first`.
fn shop_kind(first: u32, items: u32) -> Vec<u8> {
    #[rustfmt::skip]
    let codes: [u16; 20] = [
        0x0401, // lsl r1, r0, #16
        0x0c09, // lsr r1, r1, #16
        0x4a08, // ldr r2, =first
        0x4291, // cmp r1, r2
        0xd307, // bcc original
        0x4a08, // ldr r2, =items
        0x014b, // lsl r3, r1, #5
        0x189b, // add r3, r3, r2
        0x7a1b, // ldrb r3, [r3, #8]: the type
        0x2b1e, // cmp r3, #30
        0xd101, // bne original
        0x2000 | CONSUMABLES_LIST as u16, // mov r0, #5
        0x4770, // bx lr
        // original: what the jump replaced
        0xb530, // push {r4, r5, lr}
        0x0400, // lsl r0, r0, #16
        0x0c04, // lsr r4, r0, #16
        0x1c25, // add r5, r4, #0
        0x4b03, // ldr r3, =back
        0x4718, // bx r3
        0x0000,
    ];
    codes.into_iter().flat_map(u16::to_le_bytes).chain([first, items, SHOP_KIND_BACK + 1].into_iter().flat_map(u32::to_le_bytes)).collect()
}

/// A routine that gives `items[number - first]`, or 0 outside the table, which follows it.
fn lookup(first: u32, items: &[u16]) -> Vec<u8> {
    #[rustfmt::skip]
    let codes: [u16; 14] = [
        0x0400, // lsl r0, r0, #16
        0x0c00, // lsr r0, r0, #16
        0x4905, // ldr r1, =first
        0x1a40, // sub r0, r0, r1
        0x4905, // ldr r1, =count
        0x4288, // cmp r0, r1
        0xd203, // bcs none
        0x0040, // lsl r0, r0, #1
        0xa104, // add r1, pc, #16: the items
        0x5a40, // ldrh r0, [r0, r1]
        0x4770, // bx lr
        // none:
        0x2000, // mov r0, #0
        0x4770, // bx lr
        0x0000,
    ];
    let words = [first, items.len() as u32];
    codes.into_iter().flat_map(u16::to_le_bytes).chain(words.into_iter().flat_map(u32::to_le_bytes)).chain(items.iter().flat_map(|item| item.to_le_bytes())).collect()
}
/// Where the table starts in a lookup routine.
#[cfg(test)]
pub(super) const LOOKUP_ITEMS: usize = 14 * 2 + 2 * 4;

#[cfg(test)]
#[path = "new_consumable_assets_tests.rs"]
mod tests;
