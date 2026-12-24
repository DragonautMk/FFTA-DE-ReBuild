//! Editable start of a new game: money and items. The units are battle 28 of data/battles.json.
//! 080097F0 prepares a new game; its numbers are constants of the code. Format: docs/asset_pack.md.
use super::record_assets::changed_runs;
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "ffta-new-game-1";
const GIL: u32 = 5000;
/// The money shown has eight digits.
const MOST_GIL: u32 = 99_999_999;
const ITEMS: [(u16, u8); 4] = [(362, 10), (367, 4), (373, 4), (375, 2)];
const LAST_ITEM: u16 = 375;
const MOST_COPIES: u8 = 99;

const GUEST_ROM: u32 = 0x0800_0000;
/// Constants that the original code reads as data.
const GIL_WORD: u32 = 0x98f8;
const CLEAR_WORD: u32 = 0x98d4;
/// Address of the routine that clears memory.
const CLEAR: u32 = 0x0837_0eb0;

/// Content of the file. What is absent keeps its original value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct NewGame {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gil: Option<u32>,
    /// Copies of each item; 0 for none.
    pub items: BTreeMap<String, u8>,
}

fn original() -> BTreeMap<u16, u8> {
    ITEMS.into_iter().collect()
}

pub fn export() -> NewGame {
    NewGame { gil: Some(GIL), items: original().into_iter().map(|(item, count)| (format!("{item:04}"), count)).collect() }
}

/// `added` are the numbers of new items.
pub fn build(edits: &NewGame, added: &BTreeSet<usize>, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
    let mut errors = Vec::new();
    let gil = edits.gil.unwrap_or(GIL);
    if gil > MOST_GIL {
        errors.push(format!("gil must be a number from 0 to {MOST_GIL}"));
    }
    let mut items = original();
    for (key, &count) in &edits.items {
        match key.parse().ok().filter(|item| ((1..=LAST_ITEM).contains(item) || added.contains(&usize::from(*item))) && format!("{item:04}") == *key) {
            Some(_) if count > MOST_COPIES => errors.push(format!("items {key} must be a number from 0 to {MOST_COPIES}")),
            Some(item) => {
                items.insert(item, count);
            }
            None => errors.push(format!(
                "items has {key:?}; items go from 0001 to {LAST_ITEM:04}, or can be new items 0601 to 0999 defined by the mod or a required mod"
            )),
        }
    }
    items.retain(|_, count| *count != 0);
    let mut segments = changed_runs(GIL_WORD, &GIL.to_le_bytes(), &gil.to_le_bytes());
    if items != original() {
        if let Err(error) = give(&items, &mut segments, out) {
            errors.push(error);
        }
    }
    if errors.is_empty() { Ok(segments) } else { Err(errors.into_iter().map(|e| format!("data/new_game.json: {e}")).collect()) }
}

/// Offsets inside the routine below.
const FINISH: u32 = 0x0c;
const WORDS: usize = 0x38;
const ENTRY: u32 = 0x50;
const LIST: u32 = 0x54;

/// The original code finds the routine that clears memory through a pointer. The new pointer leads
/// here: `hook` goes on to that routine, after it changed where the original function returns.
/// So `finish` runs last: it empties the bag and gives the items of the list instead.
const ROUTINE: [u16; WORDS / 2] = [
    // hook: the address to return to is above the five registers that the function saved.
    0x4a0d, // ldr r2, =finish
    0x9205, // str r2, [sp, #20]
    0x4a0d, // ldr r2, =CLEAR
    0x6812, // ldr r2, [r2]
    0x4710, // bx r2
    0x46c0, // nop
    // finish
    0xb410, // push {r4}
    0x480c, // ldr r0, =first place for consumables, the only items given so far
    0x2100, // mov r1, #0
    0x220e, // mov r2, #14
    0xc002, // clear: stm r0!, {r1}
    0x3a01, // sub r2, #1
    0xd1fc, // bne clear
    0x4c0a, // ldr r4, =list
    0x8820, // next: ldrh r0, [r4]
    0x2800, // cmp r0, #0
    0xd006, // beq done
    0x8861, // ldrh r1, [r4, #2]
    0x4a08, // ldr r2, =give an item
    0xf000, 0xf806, // bl call
    0x3404, // add r4, #4
    0xe7f6, // b next
    0x46c0, // nop
    0xbc10, // done: pop {r4}
    0x4806, // ldr r0, =where the function was called
    0x4700, // bx r0
    0x4710, // call: bx r2
];

fn give(items: &BTreeMap<u16, u8>, segments: &mut Vec<Segment>, out: &mut Extension) -> Result<(), String> {
    let mut bytes: Vec<u8> = ROUTINE.iter().flat_map(|code| code.to_le_bytes()).collect();
    bytes.resize(LIST as usize, 0);
    for (item, count) in items {
        bytes.extend(item.to_le_bytes());
        bytes.extend(u16::from(*count).to_le_bytes());
    }
    bytes.extend([0; 4]);
    let first = segments.len();
    let start = GUEST_ROM + out.add(segments, bytes)?;
    // Odd addresses are Thumb code.
    let words = [start + FINISH + 1, CLEAR, 0x0200_1ee4, start + LIST, 0x080c_e349, 0x0800_036d, start + 1];
    let words: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    segments[first].bytes[WORDS..WORDS + words.len()].copy_from_slice(&words);
    segments.push(Segment { offset: CLEAR_WORD, bytes: (start + ENTRY).to_le_bytes().to_vec() });
    Ok(())
}

#[cfg(test)]
#[path = "new_game_assets_tests.rs"]
mod tests;
