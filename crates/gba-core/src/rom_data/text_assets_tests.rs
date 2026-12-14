use super::*;
use crate::asset_pack::{encode, AssetPack};
use crate::bus::Bus;
use crate::rom_data::text_catalogs::Catalog;
use crate::MemMap;
use sha2::{Digest, Sha256};
use std::sync::Arc;

fn glyph(index: u16) -> ProgramUnit {
    ProgramUnit::Glyph { index }
}
fn command(opcode: u8, operands: &[u8]) -> ProgramUnit {
    ProgramUnit::Command { opcode, operands: operands.to_vec() }
}

#[test]
fn markup_is_readable_and_lossless() {
    let units = [
        glyph(0xb7),
        command(0x73, &[]),
        glyph(0x1c),
        command(0x6e, &[]),
        glyph(0x0f3),
        glyph(0x0c28),
        command(0x3e, &[0x10]),
        command(0x63, &[]),
    ];
    let markup = "H è\n{g0f3}{gc28}{3e:10}{63}";
    assert_eq!(to_markup(&units), markup);
    assert_eq!(from_markup(markup, &Letters::new()).unwrap(), units);
}

#[test]
fn every_character_names_one_glyph() {
    let mut seen = std::collections::BTreeSet::new();
    for index in 0..0x400 {
        let text = letter(index);
        assert!(seen.insert(text.clone()), "{text} twice");
        assert_eq!(from_markup(&text, &Letters::new()).unwrap(), [glyph(index)]);
    }
    // The token stays valid for a glyph that has a character.
    assert_eq!(from_markup("{g02f}ç", &Letters::new()).unwrap(), [glyph(0x2f), glyph(0x2f)]);
    let added = Letters::from([('Ж', 0x123)]);
    assert_eq!(from_markup("Ж", &added).unwrap(), [glyph(0x123)]);
}

#[test]
fn bad_markup_names_the_problem() {
    for (markup, problem) in [
        ("a{63", "without a closing"),
        ("{wait}", "unknown token {wait}"),
        ("{6}", "unknown token"),
        ("{}", "unknown token"),
        ("{g12}", "unknown token"),
        ("{é}", "unknown token"),
        ("a}", "no glyph for '}'"),
        ("日", "no glyph for '日'"),
    ] {
        let error = from_markup(markup, &Letters::new()).unwrap_err();
        assert!(error.contains(problem), "{markup}: {error}");
    }
}

#[test]
fn edited_programs_keep_metadata_bits_and_choose_a_valid_encoding() {
    let original = program(0x1813, &[]);
    let compact = encode_program(&[glyph(5), command(0x8a, &[])], &original).unwrap();
    assert_eq!(compact, [0x11, 0x18, 5, 0x8a, 0xff]);
    let extended = encode_program(&from_markup("a b", &Letters::new()).unwrap(), &original).unwrap();
    assert_eq!(extended, [0x10, 0x18, 0x80, 0xca, 0x40, 0x73, 0x80, 0xcb, 0]);
    assert!(encode_program(&[command(0x3e, &[])], &original).is_err());
}

#[test]
fn table_names_are_unique_and_parse_back() {
    let names: std::collections::BTreeSet<_> = Table::all().map(Table::name).collect();
    assert_eq!(names.len(), 9 + 29 + 77);
    assert!(Table::all().all(|table| Table::from_name(&table.name()) == Some(table)));
    assert_eq!(Table::from_name("strings/other"), None);
}

/// Follow original pointers through the bus, as the game does.
struct Reader(MemMap);
impl Reader {
    fn bytes(&mut self, address: u32) -> Vec<u8> {
        (address..address + 8192).map(|a| self.0.read8(a)).collect()
    }
    fn archive_entry(&mut self, root: u32, entry: usize) -> Program {
        let address = root + u32::from(self.0.read16(root + entry as u32 * 2));
        Program::decode(&self.bytes(address), 0).unwrap().0
    }
    fn units(&mut self, sources: &TextSources, table: Table, language: usize, entry: usize) -> Vec<ProgramUnit> {
        match table {
            Table::Strings(id) => {
                let root = sources.catalogs.pointer_catalogs[id].languages[language].source_offset;
                let address = self.0.read32(GUEST_ROM + root + entry as u32 * 4);
                string_units(&Text::decode(&self.bytes(address), 0).unwrap().0).unwrap()
            }
            Table::Archive(id) => {
                let root = self.0.read32(ARCHIVE_READERS[id] + ARCHIVE_ROOT_LITERALS[language]);
                self.archive_entry(root, entry).units
            }
            Table::Dialogue(id) => {
                let source = &sources.script.languages[language];
                let base = GUEST_ROM + source.source_offset;
                let top = source.top.iter().position(
                    |t| matches!(t, TopTarget::Bank { index } if usize::from(*index) == id),
                );
                let word = match top {
                    Some(i) => base + i as u32 * 4,
                    None => {
                        let i = source.variants.bank_indices.iter().position(|&b| usize::from(b) == id);
                        GUEST_ROM + source.variants.source_offset + i.unwrap() as u32 * 4
                    }
                };
                let root = base + self.0.read32(word);
                self.archive_entry(root, entry).units
            }
        }
    }
}

#[test]
#[ignore = "requires the private EUR ROM (FFTA_STATE_TEST_ROM)"]
fn every_eur_text_round_trips_and_edits_resolve_through_original_pointers() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let catalogs = Catalog::from_rom(&rom).unwrap().decoded;
    let script = script_text::Catalog::from_rom(&rom).unwrap().decoded;
    let sources = TextSources { catalogs: &catalogs, script: &script };
    let (mut same, mut edits, mut count) = (Edits::new(), Edits::new(), 0);
    for table in Table::all() {
        for language in 0..LOCALES.len() {
            for entry in 0..sources.entry_count(table, language) {
                let markup = sources.markup(table, language, entry).unwrap();
                assert_eq!(
                    from_markup(&markup, &Letters::new()).unwrap(),
                    sources.units(table, language, entry).unwrap()
                );
                same.entry((table, language)).or_default().insert(entry, markup);
                count += 1;
            }
            let last = sources.entry_count(table, language) - 1;
            edits.entry((table, language)).or_default().insert(last, "A b".into());
        }
    }
    assert_eq!(count, 16_100 + 17_035 + 41_010);
    assert!(sources.build(&same, &Letters::new(), &mut Extension::default()).unwrap().is_empty());

    let segments = sources.build(&edits, &Letters::new(), &mut Extension::default()).unwrap();
    let digest: [u8; 32] = Sha256::digest(&rom).into();
    let pack = encode(digest, [0; 32], segments).unwrap();
    let mut bus = MemMap::new(rom);
    bus.set_asset_pack(Some(Arc::new(AssetPack::decode(&pack).unwrap()))).unwrap();
    let mut reader = Reader(bus);
    for &(table, language) in edits.keys() {
        let last = sources.entry_count(table, language) - 1;
        assert_eq!(to_markup(&reader.units(&sources, table, language, last)), "A b");
        for entry in [0, last / 2, last - 1] {
            assert_eq!(
                reader.units(&sources, table, language, entry),
                sources.units(table, language, entry).unwrap(),
                "{} {language} {entry}",
                table.name()
            );
        }
    }

    // A new line, in all languages even if only one has it, and a free number before it.
    let table = Table::Dialogue(1);
    let added = Edits::from([((table, 3), BTreeMap::from([(97, "Nuovo".into())])), ((table, 2), BTreeMap::from([(97, "Neu".into())]))]);
    assert_eq!((sources.entry_count(table, 0), sources.line_count(&added, 1), sources.line_count(&added, 2)), (95, 98, 25));
    let segments = sources.build(&added, &Letters::new(), &mut Extension::default()).unwrap();
    let pack = encode(digest, [0; 32], segments).unwrap();
    reader.0.set_asset_pack(Some(Arc::new(AssetPack::decode(&pack).unwrap()))).unwrap();
    for (language, text) in ["Neu", "Neu", "Neu", "Nuovo", "Neu"].into_iter().enumerate() {
        assert_eq!(to_markup(&reader.units(&sources, table, language, 97)), text);
        let first = sources.units(table, language, 0).unwrap();
        assert_eq!((reader.units(&sources, table, language, 0), reader.units(&sources, table, language, 95)), (first.clone(), first));
        assert_eq!(reader.units(&sources, table, language, 94), sources.units(table, language, 94).unwrap());
    }
    let far = Edits::from([((table, 0), BTreeMap::from([(240, "a".into())]))]);
    assert!(sources.build(&far, &Letters::new(), &mut Extension::default()).unwrap_err()[0].contains("entry 0240: no such entry"));

    let long = "x".repeat(5000);
    let bad = BTreeMap::from([(0, long), (9999, "a".into()), (1, "{xx}".into())]);
    let errors = sources.build(&Edits::from([((Table::Strings(1), 3), bad)]), &Letters::new(), &mut Extension::default()).unwrap_err();
    assert_eq!(errors.len(), 3);
    assert!(errors[0].starts_with("it/strings/names entry 0000: text takes 10000 bytes"));
    assert!(errors[1].contains("entry 0001: unknown token"));
    assert!(errors[2].contains("entry 9999: no such entry"));
}
