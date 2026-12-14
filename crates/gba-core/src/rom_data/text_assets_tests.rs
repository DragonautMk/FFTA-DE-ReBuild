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
    let markup = "H è\n{g0f3}{gc28}{skip:16}{clear}";
    assert_eq!(to_markup(&units), markup);
    assert_eq!(from_markup(markup, &Letters::new()).unwrap(), units);
}

#[test]
fn commands_have_names_and_bytes_stay_valid() {
    let none = Letters::new();
    for (named, bytes) in [
        ("{wait}{clear}", "{61}{63}"),
        ("{more}{hold}{pause:40}", "{70}{77}{74:28}"),
        ("{skip:4}{back:1}{color:3}{icon:129}{sound:2}{insert:3}", "{3e:04}{3c:01}{6c:03}{67:81}{21:02}{25:03}"),
        ("{choice:YES/|NO}", "{53:10:80:c8:80:b4:80:c2:80:f1:00:80:bd:80:be:00}"),
        ("{choice2:A B|C}", "{53:11:80:b0:40:73:80:b1:00:80:b2:00}"),
        // Commands of short texts are the same commands.
        ("a\nb c{insert:28}{hold}{clear}", "a{88}b{89}c{80:1c}{90}{8a}"),
    ] {
        let units = from_markup(bytes, &none).unwrap();
        assert_eq!(to_markup(&units), named);
        assert_eq!(from_markup(named, &none).unwrap(), units);
    }
    assert!(same_text("Meeting{3e:03}Doned", "Meeting{skip:3}Doned") && !same_text("Meeting Doned", "Meeting{skip:3}Doned"));
    // Without a name, or with bytes that a name would lose.
    for raw in ["{78}", "{66:01:02}", "{53:20:80:c8:00:80:bd:00}", "{53:10:40:6e:00:80:bd:00}", "{53:10:80:c8:00:00}"] {
        assert_eq!(to_markup(&from_markup(raw, &none).unwrap()), raw);
    }
    assert!(text_commands::check(&from_markup("{insert:3}{insert:135}", &none).unwrap()).is_ok());
    assert_eq!(text_commands::check(&from_markup("{insert:1}", &none).unwrap()).unwrap_err(), "the game has no text 1 to insert");
}

#[test]
fn sizes_count_pixels_and_lines_of_a_page() {
    let size = |markup| text_commands::size(&from_markup(markup, &Letters::new()).unwrap(), &|_| 8);
    assert_eq!(size("ab c\nd{wait}"), Size { width: 30, lines: 2 });
    assert_eq!(size("a\nb{more}{clear}c\nd\ne{skip:20}{back:3}"), Size { width: 28, lines: 3 });
    assert_eq!(size("{icon:0}{icon:143}{insert:3}"), Size { width: 40, lines: 1 });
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
        ("{stop}", "unknown token {stop}"),
        ("{wait:3}", "{wait} takes no value"),
        ("{pause}", "write {pause:N}"),
        ("{pause:+3}", "write {pause:N}"),
        ("{pause:256}", "N from 0 to 255"),
        ("{choice:Yes}", "write {choice:first answer|second answer}"),
        ("{choice:Yes|}", "an answer is empty"),
        ("{choice:Ç|No}", "an answer cannot contain \"Ç\""),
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
    let compact = encode_program(&[glyph(5), command(0x63, &[])], &original).unwrap();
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
        let mut program = Program::decode(&self.bytes(address), 0).unwrap().0;
        program.units = text_commands::expand(program.units);
        program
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
    let font = crate::rom_data::fonts::Catalog::from_rom(&rom).unwrap().decoded;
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

    // Every original text inserts only what exists, and the widest lines are as wide as their boxes.
    for (&(table, language), entries) in &same {
        for &entry in entries.keys() {
            text_commands::check(&sources.units(table, language, entry).unwrap()).unwrap();
        }
    }
    let widths: BTreeMap<u16, usize> = font.glyphs.iter().map(|g| (g.index, g.width.into())).collect();
    let width = |glyph: u16| widths.get(&glyph).copied().unwrap_or(0);
    let known = |name: &str, entry| sources.original_size(Table::from_name(name).unwrap(), entry, &width);
    assert_eq!(known("dialogue/bank_03", 0), Size { width: 152, lines: 3 });
    assert_eq!(known("archives/archive_20", 0), Size { width: 192, lines: 2 });
    assert_eq!(known("strings/names", 0), Size { width: 88, lines: 1 });
    let warned = Edits::from([((table, 1), BTreeMap::from([(0, format!("{}\na\nb\nc", "m".repeat(40))), (1, sources.markup(table, 1, 1).unwrap())]))]);
    let warnings = sources.warnings(&warned, &Letters::new(), &width);
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    assert!(warnings[0].starts_with("fr/dialogue/bank_01 entry 0000: a line is ") && warnings[0].contains("reach 152"));
    assert!(warnings[1].contains("4 lines without {clear}"));
    assert!(warnings[2].contains("ends with no command; the original with {"), "{}", warnings[2]);

    let long = "x".repeat(5000);
    let bad = BTreeMap::from([(0, long), (9999, "a".into()), (1, "{xx}".into())]);
    let errors = sources.build(&Edits::from([((Table::Strings(1), 3), bad)]), &Letters::new(), &mut Extension::default()).unwrap_err();
    assert_eq!(errors.len(), 3);
    assert!(errors[0].starts_with("it/strings/names entry 0000: text takes 10000 bytes"));
    assert!(errors[1].contains("entry 0001: unknown token"));
    assert!(errors[2].contains("entry 9999: no such entry"));
}
