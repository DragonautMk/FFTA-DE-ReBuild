//! EUR checks behind the job, ability, mission and glyph names taken from the USA
//! decompilation reference. The ROM-gated test reads the user's EUR ROM through the
//! authenticated catalogs; each assertion is a value distribution or a cross-catalog
//! relation that the name implies.
use super::{metadata28, metadata52, mission_records70};
use std::collections::{BTreeMap, BTreeSet};

fn unique(names: &[&str]) -> bool {
    names.iter().collect::<BTreeSet<_>>().len() == names.len()
}

#[test]
fn name_tables_are_complete_and_unique() {
    assert!(unique(&metadata52::PROPERTY_NAMES));
    assert!(unique(&metadata28::SELECTOR_NAMES));
    assert!(unique(&mission_records70::SELECTOR_NAMES));
    assert_eq!(metadata52::property_index("base_hp"), Some(23));
    assert_eq!(metadata52::PROPERTY_FIELDS[23], (23, 0, 8)); // +0x17
    assert_eq!(metadata52::PROPERTY_FIELDS[37], (46, 0, 8)); // ability_list_start at +0x2e
    assert_eq!(metadata28::SELECTOR_NAMES[11 + 8], "flag_double_cast");
}

fn counts<T: Ord>(values: impl Iterator<Item = T>) -> BTreeMap<T, usize> {
    let mut out = BTreeMap::new();
    for v in values {
        *out.entry(v).or_insert(0) += 1;
    }
    out
}

#[test]
#[ignore = "requires user-owned EUR ROM via FFTA_TEST_ROM"]
fn reference_field_names_agree_with_eur_data() {
    let rom = std::fs::read(std::env::var("FFTA_TEST_ROM").unwrap()).unwrap();
    let jobs = metadata52::Catalog::from_rom(&rom).unwrap().decoded;
    let abilities = metadata28::Catalog::from_rom(&rom).unwrap().decoded;
    let missions = mission_records70::Catalog::from_rom(&rom).unwrap().decoded;
    let job = |row: usize, name: &str| {
        let r = &jobs.records[row];
        r.packed_property(metadata52::property_index(name).unwrap()).unwrap()
    };
    let rows = 0..metadata52::RECORD_COUNT;

    // redirect_marker: 112 direct rows, four caller-redirected rows.
    let ff: Vec<_> = rows.clone().filter(|&i| job(i, "redirect_marker") == 255).collect();
    assert_eq!(ff, [80, 81, 82, 85]);
    assert_eq!(rows.clone().filter(|&i| job(i, "redirect_marker") == 0).count(), 112);
    // unit_kind: placeholder, playable or monster.
    assert_eq!(counts(rows.clone().map(|i| job(i, "unit_kind"))), BTreeMap::from([(0, 7), (1, 63), (2, 46)]));
    // resistance slots hold affinity codes 0..=3; slots 1 and 2 coincide in retail data.
    for i in rows.clone() {
        for slot in 0..8 {
            assert!(job(i, &format!("resistance_slot_{slot}")) <= 3);
        }
        assert_eq!(job(i, "resistance_slot_1"), job(i, "resistance_slot_2"));
    }
    // innate_element uses the ability element codes 0..=8.
    assert!(rows.clone().all(|i| job(i, "innate_element") <= 8));
    // Unexposed +0x27 repeats growth_resistance (+0x26) in every row.
    assert!(jobs.records.iter().all(|r| r.byte(0x27) == r.byte(0x26)));
    // Twenty jobs set the compact morph-family bit.
    assert_eq!(rows.clone().filter(|&i| job(i, "morph_family_flags") & 1 == 1).count(), 20);
    // Each race's ability lists are consecutive, non-empty index ranges starting at 1.
    let mut by_race: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
    for i in rows.clone().filter(|&i| job(i, "ability_list_start") != 0) {
        let range = (job(i, "ability_list_start"), job(i, "ability_list_end"));
        assert!(range.0 <= range.1);
        by_race.entry(job(i, "race")).or_default().push(range);
    }
    for race in 1..=5 {
        let mut lists = by_race[&race].clone();
        lists.sort();
        assert_eq!(lists[0].0, 1);
        assert!(lists.windows(2).all(|w| w[1].0 == w[0].1 + 1), "race {race}");
    }

    let ability = |row: u32, name: &str| {
        let selector = metadata28::SELECTOR_NAMES.iter().position(|&n| n == name).unwrap() as u32;
        abilities.lookup(row, selector).unwrap().value()
    };
    let rows = 0..metadata28::RECORD_COUNT as u32;
    assert!(rows.clone().all(|i| ability(i, "element") <= 8));
    assert!(rows.clone().all(|i| ability(i, "weapon_required") <= 3));
    assert!(rows.clone().all(|i| ability(i, "targeting_mode") <= 7));
    assert_eq!(
        counts(rows.clone().map(|i| ability(i, "horizontal_area"))).into_keys().collect::<Vec<_>>(),
        [0, 1, 2, 4, 5, 13, 64, 128]
    );
    for (bit, set) in [(1, 0), (2, 0), (3, 0), (4, 0), (5, 236), (8, 92), (14, 246), (20, 327)] {
        assert_eq!(rows.clone().filter(|&i| ability(i, metadata28::SELECTOR_NAMES[11 + bit]) == 1).count(), set);
    }
    assert!(abilities.records.iter().all(|r| r.opaque1b == 0)); // padding
    assert_eq!(counts(abilities.records.iter().map(|r| r.field19)), BTreeMap::from([(0, 60), (1, 185), (2, 97), (3, 5)]));
    // The one EUR change from the USA table: ability 289 gains AI condition 13, as 224 and 225 have.
    let condition13: Vec<_> = abilities.records.iter().filter(|r| r.field18 == 13).map(|r| r.index).collect();
    assert_eq!(condition13, [224, 225, 289]);

    let mission = |row: u32, name: &str| {
        let selector = mission_records70::SELECTOR_NAMES.iter().position(|&n| n == name).unwrap() as u32;
        missions.query(row, selector).unwrap()
    };
    let rows = 0..mission_records70::RECORD_COUNT as u32;
    assert!(rows.clone().all(|i| mission(i, "index") == i));
    // Required items are quest items: ids past the 376-row combat item table.
    let required: Vec<_> = rows.clone().flat_map(|i| [mission(i, "required_item_1"), mission(i, "required_item_2")]).collect();
    assert!(required.iter().all(|&id| id == 0 || id >= 376));
    assert_eq!(rows.clone().filter(|&i| mission(i, "required_item_1") + mission(i, "required_item_2") != 0).count(), 92);
    assert!(rows.clone().all(|i| mission(i, "dispatch_excluded_item") == 0));
    assert!(rows.clone().all(|i| mission(i, "required_skill") <= 8));
    assert!(rows.clone().all(|i| mission(i, "clear_condition") <= 4));
    assert!(rows.clone().all(|i| mission(i, "hide_card_reward_2") == 0));
}

#[test]
fn glyph_char_covers_digits_letters_and_accents() {
    use super::text_short::{glyph_char, Encoding, Text, Unit};
    assert_eq!((glyph_char(0xa6), glyph_char(0xaf)), (Some('0'), Some('9')));
    assert_eq!((glyph_char(0xb0), glyph_char(0xc9)), (Some('A'), Some('Z')));
    assert_eq!((glyph_char(0xca), glyph_char(0xe3)), (Some('a'), Some('z')));
    assert_eq!((glyph_char(0x1b), glyph_char(0x24)), (Some('ä'), Some('ñ')));
    assert_eq!((glyph_char(0xa5), glyph_char(0xe4), glyph_char(0x0a), glyph_char(0x80b0)), (None, None, None, None));
    let text = Text {
        source_offset: 0,
        encoding: Encoding::Extended,
        units: vec![Unit::Glyph { index: 0xb0 }, Unit::ControlByte { value: 0x40 }, Unit::Glyph { index: 0x17 }, Unit::Glyph { index: 0xe4 }],
    };
    assert_eq!(text.readable(), "A{40}ß{g0e4}");
}

/// Font slot pixel: 4bpp 8x8 tiles, tiles 0/1 the left column (top/bottom), 2/3 the right.
fn glyph_pixel(rom: &[u8], index: u16, x: usize, y: usize) -> u8 {
    use super::text_short::{GLYPH_BYTES, GLYPH_ROOT};
    let tile = (x / 8) * 2 + y / 8;
    let byte = rom[GLYPH_ROOT as usize + usize::from(index) * GLYPH_BYTES + tile * 32 + (y % 8) * 4 + (x % 8) / 2];
    (byte >> (4 * (x & 1))) & 15
}

/// Solid (value 3) pixel columns of each row in `rows`, shifted by `dx`.
fn solid_rows(rom: &[u8], index: u16, rows: std::ops::Range<usize>, dx: i32) -> Vec<BTreeSet<i32>> {
    rows.map(|y| (0..16).filter(|&x| glyph_pixel(rom, index, x, y) == 3).map(|x| x as i32 + dx).collect())
        .collect()
}

/// Shape of the solid mark above `top`: one row of separate dots is a diaeresis; two rows of
/// two dots with the lower row one column left is a tilde; a single top run over a split row is
/// a circumflex; otherwise the stroke leans right (acute) or left (grave) going up.
fn mark(rom: &[u8], index: u16, top: usize) -> &'static str {
    let rows: Vec<_> = solid_rows(rom, index, 0..top, 0).into_iter().filter(|r| !r.is_empty()).collect();
    let split = |r: &BTreeSet<i32>| r.iter().zip(r.iter().skip(1)).any(|(a, b)| b - a > 1);
    match rows.as_slice() {
        [one] if split(one) => "diaeresis",
        [t, b] if t.len() == 2 && b.iter().map(|x| x + 1).collect::<BTreeSet<_>>() == *t => "tilde",
        [t, .., b] if !split(t) && split(b) => "circumflex",
        [t, .., b] if t.first() > b.first() => "acute",
        [t, .., b] if t.first() < b.first() => "grave",
        _ => "other",
    }
}

/// First and last pixel rows of a glyph's left 8-pixel tile column.
fn glyph_rows(rom: &[u8], index: u16) -> (usize, usize) {
    let rows: Vec<_> = (0..16).filter(|&y| (0..8).any(|x| glyph_pixel(rom, index, x, y) != 0)).collect();
    (rows[0], *rows.last().unwrap())
}

#[test]
#[ignore = "requires user-owned EUR ROM via FFTA_TEST_ROM"]
fn glyph_chars_agree_with_font_metrics_and_names() {
    use super::text_short::{glyph_char, Text};
    use super::text_catalogs::{POINTER_COUNTS, POINTER_ROOTS};
    let rom = std::fs::read(std::env::var("FFTA_TEST_ROM").unwrap()).unwrap();
    assert_eq!(crate::ffta_rom::digest(&rom), crate::ffta_rom::EUROPE_SHA256);
    // Typography: capitals and digits span rows 3..=12 (Q's tail 13); lowercase letters start at
    // the x-height (row 5) unless they have an ascender or a dot, and descenders reach row 14.
    for index in 0xa6..=0xe3u16 {
        let c = glyph_char(index).unwrap();
        let (top, bottom) = glyph_rows(&rom, index);
        let expected_top = if c.is_ascii_lowercase() && !"bdfhijklt".contains(c) { 5 } else { 3 };
        let expected_bottom = match c {
            'g' | 'j' | 'p' | 'q' | 'y' => 14,
            'Q' => 13,
            _ => 12,
        };
        assert_eq!((top, bottom), (expected_top, expected_bottom), "glyph {index:#x} {c}");
    }
    // Names through the field names (DREF-05) and the shared text index space (DREF-07).
    let text = |selector: usize, language: usize, id: u32| {
        assert!((id as usize) < POINTER_COUNTS[selector]);
        let slot = (POINTER_ROOTS[selector][language] + 4 * id) as usize;
        let pointer = u32::from_le_bytes(rom[slot..slot + 4].try_into().unwrap()) as usize - 0x08000000;
        Text::decode(&rom[pointer..], pointer as u32).unwrap().0.readable()
    };
    let jobs = metadata52::Catalog::from_rom(&rom).unwrap().decoded;
    let name = metadata52::property_index("name_text_id").unwrap();
    let soldier = jobs.records[2].packed_property(name).unwrap();
    let names: Vec<_> = (0..5).map(|language| text(1, language, soldier)).collect();
    assert_eq!(names, ["Soldier", "Soldat", "Soldat", "Soldato", "Soldado"]);
    let abilities = metadata28::Catalog::from_rom(&rom).unwrap().decoded;
    let ability = |row: u32| text(0, 0, abilities.lookup(row, 0).unwrap().value());
    assert_eq!((ability(1), ability(289)), ("Cure".into(), "Munch".into()));
    assert_eq!(text(5, 0, 3), "Herb{40}{73}Picking");
}

#[test]
#[ignore = "requires user-owned EUR ROM via FFTA_TEST_ROM"]
fn accented_glyphs_agree_with_font_and_languages() {
    use super::text_catalogs::Catalog;
    use super::text_short::{glyph_char, Unit, ACCENTED_GLYPHS};
    let rom = std::fs::read(std::env::var("FFTA_TEST_ROM").unwrap()).unwrap();
    let text = Catalog::from_rom(&rom).unwrap().decoded;
    // Glyph uses per EUR language (0 English, 1 French, 2 German, 3 Italian, 4 Spanish).
    let mut uses: BTreeMap<u16, [usize; 5]> = BTreeMap::new();
    for catalog in &text.pointer_catalogs {
        for (language, table) in catalog.languages.iter().enumerate() {
            for &entry in &table.entries {
                for unit in &text.strings[usize::from(entry)].units {
                    if let Unit::Glyph { index } = *unit {
                        uses.entry(index).or_default()[language] += 1;
                    }
                }
            }
        }
    }
    let letter = |c: char| (0xb0..=0xe3u16).find(|&id| glyph_char(id) == Some(c)).unwrap();
    for &(index, c) in &ACCENTED_GLYPHS {
        let used = uses.get(&index).copied().unwrap_or_default();
        let languages: Vec<_> = (0..5).filter(|&l| used[l] > 0).collect();
        let (base, accent, spelling): (char, &str, &[usize]) = match c {
            'ß' => ('ß', "", &[2]),
            'Ä' | 'Ö' | 'Ü' | 'ä' | 'ö' | 'ü' => (c, "diaeresis", &[2]),
            'ë' | 'ï' => (c, "diaeresis", &[1]),
            'â' | 'ê' | 'î' | 'ô' | 'û' => (c, "circumflex", &[1]),
            'à' | 'è' | 'ù' => (c, "grave", &[1, 3]),
            'ì' | 'ò' => (c, "grave", &[3]),
            'é' => (c, "acute", &[1, 3, 4]),
            'Á' | 'É' | 'Ó' | 'Ú' | 'á' | 'í' | 'ó' | 'ú' => (c, "acute", &[4]),
            'ñ' => (c, "tilde", &[4]),
            _ => panic!("no spelling rule for {c}"),
        };
        assert!(!languages.is_empty() && languages.iter().all(|l| spelling.contains(l)), "{c}: {used:?}");
        if base == 'ß' {
            continue; // no base letter; its German-only use is the check
        }
        let plain = match base {
            'Á' | 'Ä' => 'A',
            'É' => 'E',
            'Ó' | 'Ö' => 'O',
            'Ú' | 'Ü' => 'U',
            'à' | 'á' | 'â' | 'ä' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            _ => 'u',
        };
        let body = solid_rows(&rom, index, 7..13, 0);
        assert!((-1..=1).any(|dx| solid_rows(&rom, letter(plain), 7..13, dx) == body), "{c}: body differs from {plain}");
        let top = if plain.is_ascii_lowercase() { 5 } else { 3 };
        assert_eq!(mark(&rom, index, top), accent, "{c}");
    }
}
