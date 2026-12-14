use super::*;
use std::collections::HashSet;

const SAMPLE: &str = "\
# A comment.
en/panel packed 1000 2000,2004
  0-1/2,. 3 4
  : 5000 0-2
signs plain 3000 64
  0-1
  : 5000 0 1
";
const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];

/// Every tile has color 1 in its first pixel; the palette has red and blue.
fn sample() -> Interface {
    let tiles: Vec<u8> = (0..5 * TILE_BYTES).map(|i| u8::from(i % TILE_BYTES == 0)).collect();
    let bank = Graphic::decode(&compress(&tiles), 0x1000).unwrap();
    let byte = |at: u32| match at {
        0x3000..0x3040 => Some(u8::from(at % 32 == 0)),
        0x5002 => Some(31),
        0x5005 => Some(31 << 2),
        0x5000..0x5020 => Some(0),
        _ => None,
    };
    Interface::from_layouts(SAMPLE, [&bank].into_iter(), byte).unwrap()
}
fn build(file: &str, picture: Image) -> Result<Vec<Segment>, String> {
    sample().build(&BTreeMap::from([(file.into(), picture)]), &mut Extension::default()).map_err(|errors| errors.join("\n"))
}

#[test]
fn pieces_stand_in_rows_and_come_back() {
    let interface = sample();
    assert_eq!(interface.files().collect::<Vec<_>>(), ["graphics/interface/en/panel.png", "graphics/interface/signs.png"]);
    let panel = interface.export("graphics/interface/en/panel.png").unwrap();
    assert_eq!((panel.width, panel.height, panel.colors[1], panel.colors[16]), (256, 16, RED, [17; 3]));
    // A square is left after the first piece; the single ones stand together, in grey.
    let drawn: Vec<_> = (0..panel.pixels.len()).filter(|&at| panel.pixels[at] != 0).map(|at| (at % 256 / 8, at / 256 / 8, panel.pixels[at])).collect();
    assert_eq!(drawn, [(0, 0, 1), (1, 0, 1), (3, 0, 16), (4, 0, 16), (0, 1, 1)]);
    for file in interface.files() {
        assert_eq!(build(&file, interface.export(&file).unwrap()), Ok(vec![]));
    }
}

#[test]
fn an_edit_moves_packed_data_and_replaces_plain_data() {
    let file = "graphics/interface/en/panel.png";
    let mut panel = sample().export(file).unwrap();
    // Blue in the tile below, by a new color number as editors make.
    panel.colors.push(BLUE);
    panel.pixels[8 * 256 + 3] = panel.colors.len() as u8 - 1;
    let segments = build(file, panel.clone()).unwrap();
    let moved = Graphic::decode(&segments[0].bytes, 0x1000).unwrap();
    assert_eq!(moved.words[16], 0x2001);
    let pointer = (0x0800_0000 + segments[0].offset).to_le_bytes().to_vec();
    assert_eq!(segments[1..], [0x2000, 0x2004].map(|offset| Segment { offset, bytes: pointer.clone() }));

    // Outside the pieces, and a color that the greys do not have.
    panel.pixels[2 * 8] = 1;
    panel.pixels[3 * 8 + 1] = 1;
    let error = build(file, panel).unwrap_err();
    assert!(error.contains("square at 24,0: 1 color(s)") && error.contains("1 pixel(s) are outside the pieces, the first at 16,0"), "{error}");

    let file = "graphics/interface/signs.png";
    let mut signs = sample().export(file).unwrap();
    signs.pixels[8] = 2;
    let mut bytes = vec![0; 32];
    bytes[0] = 2;
    assert_eq!(build(file, signs.clone()), Ok(vec![Segment { offset: 0x3020, bytes }]));
    assert!(build("graphics/interface/sign.png", signs.clone()).unwrap_err().contains("no such sheet"));
    signs.height = 16;
    assert!(build(file, signs).unwrap_err().contains("must be 256x8, not 256x16"));
}

/// Each tile is in one piece, and pointers belong to one sheet.
#[test]
fn the_layouts_are_consistent() {
    let (mut names, mut pointers) = (HashSet::new(), HashSet::new());
    for sheet in parse(LAYOUTS).unwrap() {
        let mut tiles = HashSet::new();
        assert!(sheet.places().0.into_iter().all(|(x, _, tile)| x < WIDE && tiles.insert(tile)), "{}", sheet.name);
        assert!(sheet.palettes.keys().all(|tile| tiles.contains(tile)), "{}", sheet.name);
        assert!(sheet.palettes.values().collect::<HashSet<_>>().len() <= 16, "{}", sheet.name);
        if let Source::Packed(_, offsets) = &sheet.source {
            assert!(offsets.iter().all(|offset| offset % 4 == 0 && pointers.insert(*offset)), "{}", sheet.name);
        }
        assert!(names.insert(sheet.name));
    }
}

#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn the_layouts_fit_the_original() {
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let mut banks = Vec::new();
    for sheet in parse(LAYOUTS).unwrap() {
        let Source::Packed(offset, pointers) = &sheet.source else { continue };
        banks.push(Graphic::decode(&rom[*offset as usize..], *offset).unwrap());
        // No other word of the game points to the data.
        let word = (0x0800_0000 + offset).to_le_bytes();
        let found: Vec<u32> = (0..rom.len() as u32).step_by(4).filter(|&at| rom[at as usize..at as usize + 4] == word).collect();
        assert_eq!(found, *pointers, "{}", sheet.name);
    }
    let interface = Interface::new(banks.iter(), |at| rom.get(at as usize).copied()).unwrap();
    for file in interface.files() {
        let pictures = BTreeMap::from([(file.clone(), interface.export(&file).unwrap())]);
        assert_eq!(interface.build(&pictures, &mut Extension::default()), Ok(vec![]), "{file}");
    }
}
