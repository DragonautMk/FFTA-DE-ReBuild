use super::*;
use crate::asset_pack::{encode, AssetPack};
use crate::rom_data::script_text;
use crate::rom_data::text_assets::{to_markup, Edits, Letters, Table, TextSources};
use crate::rom_data::text_catalogs::Catalog;
use crate::{Bus, Machine};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::sync::Arc;

const SP: u32 = 0x0300_7c00;
const RETURN: u32 = 0x0800_0300;

fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}
fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
/// The word that `ldr rd, [pc, #]` at `at` loads.
fn loaded(bytes: &[u8], at: usize) -> u32 {
    word(bytes, ((at + 4) & !3) + usize::from(half(bytes, at) & 0xff) * 4)
}

#[test]
fn the_readers_load_their_words() {
    let roots = [Some(0x10_0000), None];
    let root = root_reader(0x0801_68e8, &roots);
    assert_eq!((loaded(&root, 0x02), loaded(&root, 0x20)), (BASE_BYTE, 0x0801_68f1));
    assert_eq!((word(&root, 0x2c), word(&root, 0x30), root.len()), (0x0810_0000, 0, 0x34));
    let pointer = pointer_reader(0x0801_6588, &roots);
    assert_eq!([0x04, 0x24, 0x26, 0x28].map(|at| loaded(&pointer, at)), [LANGUAGE_BYTE, 0x0200_0000, 0x1f6e, 0x0801_6591]);
    assert_eq!((word(&pointer, 0x3c), word(&pointer, 0x40), pointer.len()), (0x0810_0000, 0, 0x44));
    // add rd, pc, #: the roots; how many languages.
    assert_eq!(((0x12 + 4) & !3) + usize::from(half(&root, 0x12) & 0xff) * 4, 0x2c);
    assert_eq!(((0x14 + 4) & !3) + usize::from(half(&pointer, 0x14) & 0xff) * 4, 0x3c);
    assert_eq!([half(&root, 0x0a), half(&pointer, 0x0c)], [0x2902, 0x2a02]);
}

/// Runs a reader of the ROM with the pack, the base and the new language, and gives r0.
fn run(machine: &mut Machine, reader: u32, base: u8, new: u8, argument: u32) -> u32 {
    machine.bus.write8(BASE_BYTE, base);
    machine.bus.write8(LANGUAGE_BYTE, new);
    machine.cpu.regs = std::array::from_fn(|i| 0x1100_0000 + i as u32);
    machine.cpu.regs[0] = argument;
    machine.cpu.regs[13] = SP;
    machine.cpu.regs[14] = RETURN | 1;
    machine.cpu.regs[15] = reader;
    machine.cpu.cpsr = 0xbf;
    for _ in 0..200 {
        if machine.cpu.regs[15] == RETURN {
            assert_eq!(machine.cpu.regs[13], SP);
            return machine.cpu.regs[0];
        }
        machine.step();
    }
    panic!("{reader:08x} did not return");
}

fn rom() -> Vec<u8> {
    std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap()
}
fn with_pack(rom: &[u8], segments: Vec<Segment>) -> Machine {
    let digest: [u8; 32] = Sha256::digest(rom).into();
    let mut machine = Machine::new(rom.to_vec());
    let pack = encode(digest, [0; 32], segments).unwrap();
    machine.bus.set_asset_pack(Some(Arc::new(AssetPack::decode(&pack).unwrap()))).unwrap();
    machine
}

/// Every reader starts with the code that the routines repeat, and gives the base without a new language, or a new
/// language without that table.
#[test]
#[ignore = "requires the private EUR ROM (FFTA_STATE_TEST_ROM)"]
fn the_readers_of_the_rom_go_on_with_the_base() {
    let rom = rom();
    for reader in POINTER_READERS {
        let at = (reader - GUEST_ROM) as usize;
        assert_eq!([half(&rom, at), half(&rom, at + 2), half(&rom, at + 8), half(&rom, at + 10)], [0xb500, 0x1c01, 0x1880, 0x7800], "{reader:08x}");
        assert_eq!([loaded(&rom, at + 4), loaded(&rom, at + 6)], [0x0200_0000, 0x1f6e]);
        assert_eq!(half(&rom, at + 4) >> 8, 0x48);
        assert_eq!(half(&rom, at + 6) >> 8, 0x4a);
    }
    for reader in ARCHIVE_READERS.into_iter().chain([DIALOGUE_READER]) {
        let at = (reader - GUEST_ROM) as usize;
        assert_eq!([half(&rom, at), half(&rom, at + 6), half(&rom, at + 8)], [0xb500, 0x1840, 0x7800], "{reader:08x}");
        assert_eq!([loaded(&rom, at + 2), loaded(&rom, at + 4)], [0x0200_0000, 0x1f6e]);
        assert_eq!([half(&rom, at + 2) >> 8, half(&rom, at + 4) >> 8], [0x48, 0x49]);
    }

    let mut first = Roots::default();
    first.strings[1] = Some(0x0120_0000);
    first.archives[5] = Some(0x0130_0000);
    first.dialogue = Some(0x0140_0000);
    let languages = [first, Roots::default()];
    let mut extension = Extension::default();
    let mut segments = readers(&languages, &mut extension).unwrap();
    // A table of strings for the first new language.
    segments.push(Segment { offset: 0x0120_0000, bytes: [0x0812_3400u32, 0x0812_3404].into_iter().flat_map(u32::to_le_bytes).collect() });
    let original = Machine::new(rom.clone());
    let mut machine = with_pack(&rom, segments);
    let mut plain = original;
    for base in 0..5 {
        for (reader, argument) in POINTER_READERS.iter().map(|&r| (r, 1)).chain(ARCHIVE_READERS.iter().chain([&DIALOGUE_READER]).map(|&r| (r, 0))) {
            let expected = run(&mut plain, reader, base, 0, argument);
            // 3 is a language that the mods do not have.
            for new in 0..4 {
                let got = run(&mut machine, reader, base, new, argument);
                let own = match (new, reader) {
                    (1, r) if r == POINTER_READERS[1] => Some(0x0812_3404),
                    (1, r) if r == ARCHIVE_READERS[5] => Some(0x0930_0000),
                    (1, DIALOGUE_READER) => Some(0x0940_0000),
                    _ => None,
                };
                assert_eq!(got, own.unwrap_or(expected), "{reader:08x} base {base} new {new}");
            }
        }
    }
}

/// Text of a new language: its own entries, those of its base elsewhere, and the edits of the base too.
#[test]
#[ignore = "requires the private EUR ROM (FFTA_STATE_TEST_ROM)"]
fn a_new_language_has_its_text_and_that_of_its_base() {
    let rom = rom();
    let catalogs = Catalog::from_rom(&rom).unwrap().decoded;
    let script = script_text::Catalog::from_rom(&rom).unwrap().decoded;
    let sources = TextSources { catalogs: &catalogs, script: &script };
    let letters = Letters::new();
    let names = Table::Strings(1);
    let (archive, bank) = (Table::Archive(6), Table::Dialogue(3));
    let edits = Edits::from([
        ((names, FIRST_NEW), BTreeMap::from([(10, "Pocao".to_string())])),
        ((names, 3), BTreeMap::from([(11, "Pozione nuova".to_string())])),
        ((archive, FIRST_NEW), BTreeMap::from([(2, "Ajuda".to_string())])),
        ((bank, FIRST_NEW), BTreeMap::from([(4, "Ola".to_string())])),
    ]);
    let languages = [NewLanguage { code: "pt".into(), name: "Portugues".into(), like: 3 }];
    let segments = sources.build_more(&edits, &BTreeMap::new(), &languages, &letters, &mut Extension::default()).unwrap();
    let mut machine = with_pack(&rom, segments);
    let read_string = |machine: &mut Machine, entry: u32, new: u8| {
        let at = run(machine, POINTER_READERS[1], 3, new, entry);
        (0..32).map(|i| machine.bus.read8(at + i)).collect::<Vec<u8>>()
    };
    let encoded = |entry: usize, markup: &str| sources.encoded_string(1, 3, entry, markup, &letters);
    for (entry, new, markup) in [(10, 1, "Pocao"), (11, 1, "Pozione nuova"), (11, 0, "Pozione nuova")] {
        let bytes = encoded(entry, markup);
        assert_eq!(read_string(&mut machine, entry as u32, new)[..bytes.len()], bytes[..], "{entry} {new}");
    }
    let base = sources.units(names, 3, 12).unwrap();
    let bytes = encoded(12, &to_markup(&base));
    assert_eq!(read_string(&mut machine, 12, 1)[..bytes.len()], bytes[..]);
    // The archive and the dialogue bank have their roots, the others those of the base.
    let archive_root = run(&mut machine, ARCHIVE_READERS[6], 3, 1, 0);
    assert!(archive_root >= 0x0900_0000);
    assert_eq!(run(&mut machine, ARCHIVE_READERS[7], 3, 1, 0), run(&mut machine, ARCHIVE_READERS[7], 3, 0, 0));
    let root = run(&mut machine, DIALOGUE_READER, 3, 1, 0);
    let base_root = run(&mut machine, DIALOGUE_READER, 3, 0, 0);
    let top = |machine: &mut Machine, root: u32, i: u32| root.wrapping_add(machine.bus.read32(root + i * 4));
    let language = &script.languages[3];
    for (i, target) in language.top.iter().enumerate() {
        let (new, old) = (top(&mut machine, root, i as u32), top(&mut machine, base_root, i as u32));
        match target {
            script_text::TopTarget::Bank { index } if usize::from(*index) == 3 => assert!(new >= 0x0900_0000),
            script_text::TopTarget::Bank { .. } => assert_eq!(new, old),
            script_text::TopTarget::Variants {} => {
                for v in (0..26).filter(|&v| language.variants.bank_indices[v as usize] != 3) {
                    assert_eq!(top(&mut machine, root, (new - root) / 4 + v), top(&mut machine, base_root, (old - base_root) / 4 + v));
                }
            }
        }
    }
}

#[test]
fn the_chooser_assembles_and_takes_its_tiles() {
    let routine = chooser(&[0, 4], 0x0900_1000, 2 * LANGUAGE_TILES * 32).unwrap();
    // The bases of the new languages are the last bytes.
    assert_eq!(&routine[routine.len() - 4..], [0, 4, 0, 0]);
    let words: Vec<u32> = (0..routine.len() / 4).map(|i| word(&routine, i * 4)).collect();
    for expected in [0x0900_1000, (2 * LANGUAGE_TILES * 32 / 4) as u32, 0x0601_1280, LANGUAGE_BYTE, CHOOSER_COMMIT | 1, CHOOSER_DONE | 1, DRAW | 1] {
        assert!(words.contains(&expected), "{expected:08x}");
    }
    assert!(chooser(&[0; MOST_IN_CHOOSER + 1], 0, 0).is_err());
    let picture = Image { width: 48, height: 32, colors: vec![[0; 3]], pixels: vec![0; 48 * 32] };
    assert_eq!(language_tiles(&picture, &[[0; 16]; 4]).unwrap(), vec![0; LANGUAGE_TILES * 32]);
    let wide = Image { width: 40, ..picture };
    assert!(language_tiles(&wide, &[[0; 16]; 4]).unwrap_err()[0].contains("must be 48x32"));
}

/// The places that the chooser and the saves change or go to.
#[test]
#[ignore = "requires the private EUR ROM (FFTA_STATE_TEST_ROM)"]
fn the_chooser_and_the_saves_are_where_they_were() {
    let rom = rom();
    let at = |offset: u32| half(&rom, (offset & 0x01ff_ffff) as usize);
    // ldrb r5, [r1, #2]; adds r0, r5, #0 then the call; movs r0, #0 at the end.
    assert_eq!([at(CHOOSER_STATE), at(CHOOSER_COMMIT), at(CHOOSER_DONE)], [0x788d, 0x1c28, 0x2000]);
    // strb r5 to 020021A0 - 0x232; the keys; down and up.
    assert_eq!([at(0x13_ff64), at(0x13_ff3e) >> 8, at(0x13_ff8a), at(0x13_ffa8)], [0x7025, 0x4a, 0x2080, 0x2040]);
    assert_eq!(word(&rom, 0x13_ff7c), KEYS);
    // The groups: flag and name lists, quill.
    assert_eq!([word(&rom, 0x14_0184), word(&rom, 0x14_0188), word(&rom, 0x14_018c)], [QUILL, FLAG, NAME]);
    // The calls: sound and drawing at their entries, and the division, which starts with cmp r1, #0.
    for function in [PLAY_SOUND, DRAW] {
        assert_eq!(at(function) & 0xff00, 0xb500, "{function:08x}");
    }
    assert_eq!(at(DIVIDE), 0x2900);
    for (offset, byte) in KEEP_LANGUAGE {
        assert_eq!(at(offset), byte, "{offset:x}");
    }
    // Each takes 02000000 + 0x1F6E from literals.
    for cell in [0x13_f688, 0x13_eb38, 0x13_ebe0, 0x00_98cc, 0x13_ab1c] {
        assert_eq!([word(&rom, cell), word(&rom, cell + 4)], [0x0200_0000, 0x1f6e], "{cell:x}");
    }
}
