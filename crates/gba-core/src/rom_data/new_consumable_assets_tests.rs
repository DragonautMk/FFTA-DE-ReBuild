use super::*;
use crate::rom_data::text_assets;
use serde_json::json;

/// Abilities that hold their number in the name, and the rows of the original.
fn sources() -> Sources {
    let mut abilities = vec![0; RECORD_COUNT * RECORD_BYTES];
    for (id, record) in abilities.chunks_exact_mut(RECORD_BYTES).enumerate() {
        record[..2].copy_from_slice(&(id as u16).to_le_bytes());
        record[0x0b] = 40;
    }
    let row_abilities = [251u16, 252, 253, 254, 255, 256, 257, 258, 259, 263, 260, 261, 264, 262, 265];
    let rows = row_abilities.iter().flat_map(|ability| [0, 0, 0, 0].into_iter().chain(ability.to_le_bytes()).chain([1, 0])).collect();
    Sources { abilities, rows }
}

fn code(routine: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([routine[at], routine[at + 1]])
}

#[test]
fn the_lookup_reads_its_own_table() {
    let routine = lookup(251, &[362, 363]);
    let word = |at: usize| u32::from_le_bytes(routine[at..at + 4].try_into().unwrap());
    let load = |at: usize| ((at + 4) & !3) + usize::from(code(&routine, at) & 0xff) * 4;
    assert_eq!([word(load(4)), word(load(8))], [251, 2]);
    assert_eq!(load(0x10), LOOKUP_ITEMS);
    assert_eq!(routine[LOOKUP_ITEMS..], [0x6a, 0x01, 0x6b, 0x01]);
    // bcs leads to `mov r0, #0`.
    assert_eq!(code(&routine, 0x0c + 4 + usize::from(code(&routine, 0x0c) & 0xff) * 2), 0x2000);
}

#[test]
fn a_new_consumable_has_its_ability_and_row() {
    let edit: Edit = serde_json::from_value(json!({"power": 90})).unwrap();
    let consumables = [Consumable { item: 601, like: 375, label: 767, help: 2003, ability: &edit }];
    let mut out = Extension::default();
    let segments = build(&consumables, &sources(), 0x0900_0000, &[], &mut out).unwrap();
    let at = |offset: u32| segments.iter().find(|segment| segment.offset == offset).unwrap();
    let table = u32::from_le_bytes(at(ABILITY_WORDS[0]).bytes[..].try_into().unwrap()) - GUEST_ROM;
    let record = &at(table).bytes[RECORD_COUNT * RECORD_BYTES..];
    // Phoenix Tail, ability 256, with the name of the new item.
    assert_eq!((record.len(), &record[..2], record[0x0b]), (RECORD_BYTES, &767u16.to_le_bytes()[..], 90));
    let rows = u32::from_le_bytes(at(bank_zero::POINTER_OFFSET).bytes[..].try_into().unwrap()) - GUEST_ROM;
    assert_eq!(at(rows).bytes[16 * 8..], [0xff, 0x02, 0xd3, 0x07, 0x5b, 0x01, 1, 0]);
    assert_eq!((&at(ITEM_ROWS_LAST).bytes[..], &at(MENU_LAST_ROW).bytes[..]), (&[16][..], &[16, 0x2e][..]));
    assert!(ABILITY_WORDS.iter().all(|offset| segments.iter().any(|segment| segment.offset == *offset)));
}

#[test]
fn the_shop_routine_repeats_what_it_replaces() {
    let routine = shop_kind(601, 0x0900_1000);
    let word = |at: usize| u32::from_le_bytes(routine[at..at + 4].try_into().unwrap());
    let load = |at: usize| ((at + 4) & !3) + usize::from(code(&routine, at) & 0xff) * 4;
    assert_eq!([word(load(4)), word(load(0x0a)), word(load(0x22))], [601, 0x0900_1000, SHOP_KIND_BACK + 1]);
    let branch = |at: usize| at + 4 + usize::from(code(&routine, at) & 0xff) * 2;
    assert_eq!([branch(0x08), branch(0x14)], [0x1a, 0x1a]);
}

#[test]
fn the_sell_list_counts_all_places() {
    let start = sell_list_start();
    assert_eq!(start.len(), 14);
    assert_eq!(((code(&start, 0) & 0xff) << 1) + (code(&start, 4) & 7), 375);
    assert_eq!([code(&start, 6), code(&start, 8), code(&start, 10)], [0x9000, 0x2001, 0x2100]);
}

#[test]
fn mistakes_are_reported() {
    let edit: Edit = serde_json::from_value(json!({"name": "x", "power": 999})).unwrap();
    let consumables = [Consumable { item: 601, like: 2, label: 767, help: 2000, ability: &edit }, Consumable { item: 602, like: 362, label: 768, help: 2001, ability: &edit }];
    let errors = build(&consumables, &sources(), 0x0900_0000, &[], &mut Extension::default()).unwrap_err().join("\n");
    for expected in ["item 0002 is not a consumable", "ability the ability has the name of the item", "ability power"] {
        assert!(errors.contains(expected), "{expected} not in:\n{errors}");
    }
}

/// The words, rows and switches that a build replaces.
#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn the_original_rom_has_these_words_and_switches() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let word = |at: u32| u32::from_le_bytes(rom[at as usize..][..4].try_into().unwrap());
    let half = |at: u32| u16::from_le_bytes(rom[at as usize..][..2].try_into().unwrap());
    let found: Vec<u32> = (0..0x15_0000).step_by(4).filter(|at| word(*at) == GUEST_ROM + SOURCE).collect();
    assert_eq!(found, ABILITY_WORDS);
    assert_eq!(word(bank_zero::POINTER_OFFSET), GUEST_ROM + bank_zero::BANK_ROOT);
    assert_eq!((rom[ITEM_ROWS_LAST as usize - 1], rom[ITEM_ROWS_LAST as usize]), (1, 15));
    // The value of a case: `mov r0, #n; lsl r0, r0, #1` or `ldr r0, =n`.
    let case = |at: u32| match half(at) >> 8 {
        0x20 => u32::from(half(at) & 0xff) << 1,
        0x48 => word((at + 4 & !3) + u32::from(half(at) & 0xff) * 4),
        other => panic!("{other:x} at {at:x}"),
    };
    // Rows 1 to 14, with the cases from 080CEDEC.
    let rows: Vec<u32> = (0..14).map(|row| case(word(0xc_edec + row * 4) - GUEST_ROM)).collect();
    assert_eq!(rows, ROW_ITEMS[..14].iter().map(|item| u32::from(*item)).collect::<Vec<_>>());
    // Abilities 251 to 264, with the cases from 08137894.
    let abilities: Vec<u32> = (0..14).map(|ability| case(word(0x13_7894 + ability * 4) - GUEST_ROM)).collect();
    let row_abilities = (1..15).map(|row| half(bank_zero::RECORD_OFFSET + row * 8 - 8 + 4));
    for (row, ability) in row_abilities.enumerate() {
        assert_eq!(abilities[usize::from(ability) - FIRST_ITEM_ABILITY], u32::from(ROW_ITEMS[row]));
    }
    assert_eq!([ROW_TO_ITEM, ABILITY_TO_ITEM].map(half), [0xb500; 2]);
    assert_eq!(half(MENU_LAST_ROW), 0x2e0e);
    // `cmp r0, #5; beq`, and the four instructions that the routine repeats.
    assert_eq!((half(SHOP_CONSUMABLES_BRANCH - 2), half(SHOP_CONSUMABLES_BRANCH)), (0x2805, 0xd005));
    assert_eq!([0, 2, 4, 6].map(|at| half(SHOP_KIND + at)), [0xb530, 0x0400, 0x0c04, 0x1c25]);
    assert_eq!(SHOP_KIND_BACK - GUEST_ROM, SHOP_KIND + 8);
    // 080D0258 takes 362 for list 5, and the bag has its consumables right after 361 places.
    assert_eq!((half(SELL_LIST), half(SELL_LIST + 0x12), half(SELL_LIST + 0x1a), half(SELL_LIST + 0x1c)), (0xb5f0, 0x2905, 0x20b5, 0x0040));
    // The places of the bag: 361 from 02001940, then 14 for the consumables.
    assert_eq!((word(0xc_ec84), word(0xc_ec88), word(0xc_ec8c), word(0xc_ec90)), (0x0200_1940, 361, 375, 361 * 4));
    // From the choice of 1 or 362 to the call, with how many at [sp]; and 080CEC58 skips a null pointer.
    let original: Vec<u16> = (0..9).map(|at| half(SELL_LIST_START + at * 2)).collect();
    assert_eq!(original, [0x2905, 0xd001, 0x2001, 0xe001, 0x20b5, 0x0040, 0x4669, 0xf7fe, 0xfcee]);
    assert_eq!([half(SELL_LIST + 8), half(SELL_LIST + 0x2a)], [0xb081, 0x9800]);
    assert_eq!([half(0xc_ec74), half(0xc_ec76), half(0xc_ec78)], [0x2c00, 0xd000, 0x6023]);
    // The check that the routine adds to: 362 to 375.
    assert_eq!((word(SHOP_KIND + 0x80), half(SHOP_KIND + 0x78)), (-362i32 as u32, 0x280d));
    assert_eq!(half(ROW_TO_ITEM + 6), 0x3801);
    assert_eq!((half(ABILITY_TO_ITEM + 6), half(ABILITY_TO_ITEM + 8)), (0x38fb, 0x280d));
    // The words with the names of abilities.
    for language in 0..5 {
        let words = text_assets::table_words(text_assets::MENU_LABELS, language).unwrap();
        let root = word(words[0]);
        let found: Vec<u32> = (0..rom.len() as u32 - 3).step_by(4).filter(|at| word(*at) == root).collect();
        assert_eq!(found, words);
    }
}
