use super::*;

/// A small stand-in: tile 1 is a corner of color 1, tile 2 is full of color 2, and the land starts with them.
fn pictures() -> Pictures {
    let mut tiles = vec![0; TILES * TILE_BYTES];
    tiles[TILE_BYTES] = 1;
    tiles[2 * TILE_BYTES..3 * TILE_BYTES].fill(0x22);
    let mut land = vec![0; LAYER_SQUARES * 2];
    land[..4].copy_from_slice(&[1, 0, 2, 0x10]);
    // Palette 0 has reds, 1 greens, 2 blues, from 1 to 15 in each.
    let byte = |at: u32| {
        let start = PALETTES.into_iter().find(|start| (*start..start + 96).contains(&at)).unwrap();
        let i = (at - start) / 2;
        Some((((i % 16 * 2) << (i / 16 * 5)) as u16).to_le_bytes()[(at - start) as usize % 2])
    };
    Pictures::new([&tiles, &vec![0; LAYER_SQUARES * 2], &land], byte).unwrap()
}
fn land() -> String {
    format!("{FOLDER}land.png")
}
fn build(edit: impl Fn(&mut Image)) -> Result<Vec<Segment>, String> {
    let pictures = pictures();
    let mut image = pictures.export(&land()).unwrap();
    edit(&mut image);
    pictures.build(&BTreeMap::from([(land(), image)]), &BTreeMap::new(), &mut Extension::default()).map_err(|errors| errors.join("\n"))
}
fn color(image: &mut Image, rgb: [u8; 3]) -> u8 {
    image.colors.push(rgb);
    image.colors.len() as u8 - 1
}
/// What the game would unpack from a block.
fn unpacked(segment: &Segment) -> Vec<u8> {
    super::super::lz77::decode(&segment.bytes, 0x8000).unwrap().bytes
}

#[test]
fn unedited_pictures_change_nothing() {
    let pictures = pictures();
    let images: Images = files().map(|file| (file.clone(), pictures.export(&file).unwrap())).collect();
    let size = |name: &str| (images[&format!("{FOLDER}{name}.png")].width, images[&format!("{FOLDER}{name}.png")].height);
    assert_eq!((size("land"), size("relief"), size("bervenia_palace"), size("ambervale")), ((240, 352), (240, 352), (80, 24), (32, 32)));
    assert_eq!(pictures.build(&images, &pictures.export_palettes(), &mut Extension::default()).unwrap(), []);
}
#[test]
fn a_drawn_square_gets_a_free_tile_and_a_palette() {
    // The mirror of tile 1 needs no tile; a green square needs one, with palette 1.
    let segments = build(|image| {
        image.pixels[2 * SQUARE + 7] = image.pixels[0];
        let green = color(image, [0, 33, 0]);
        image.pixels[3 * SQUARE] = green;
    })
    .unwrap();
    let words: Vec<u32> = segments.iter().filter(|s| s.offset < 0x100_0000).map(|s| s.offset).collect();
    assert_eq!(words, [0x39dcc, 0x39ddc]);
    let blocks: Vec<_> = segments.iter().filter(|s| s.offset >= 0x100_0000).map(unpacked).collect();
    let land: Vec<u16> = blocks[1][..8].chunks(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
    // The tiles of the parts of the story stay, so the first free one is 3.
    assert_eq!(land, [1, 0x1002, 1 | FLIP_X, 0x1003]);
    assert_eq!((blocks[0].len(), blocks[0][3 * TILE_BYTES]), (TILES * TILE_BYTES, 2));
}
#[test]
fn a_palette_changes_one_color_in_one_mode() {
    let pictures = pictures();
    let mut palettes = pictures.export_palettes();
    palettes.get_mut("1").unwrap().tv.as_mut().unwrap()[15] = "#ffffff".into();
    let segments = pictures.build(&BTreeMap::new(), &palettes, &mut Extension::default()).unwrap();
    assert_eq!(segments, [Segment { offset: PALETTES[2] + 62, bytes: vec![0xff, 0x7f] }]);
    // The export still has the old green, which gets the new one.
    let mut image = pictures.export(&land()).unwrap();
    image.pixels[3 * SQUARE] = image.pixels[SQUARE];
    palettes.get_mut("1").unwrap().lcd_a.as_mut().unwrap()[2] = "#ffffff".into();
    let segments = pictures.build(&BTreeMap::from([(land(), image)]), &palettes, &mut Extension::default()).unwrap();
    let blocks: Vec<_> = segments.iter().filter(|s| s.offset >= 0x100_0000).map(unpacked).collect();
    assert_eq!((blocks[0][3 * TILE_BYTES], &blocks[1][6..8]), (2, &[3, 0x10][..]));
    palettes.insert("3".into(), Palette::default());
    assert!(pictures.build(&BTreeMap::new(), &palettes, &mut Extension::default()).unwrap_err()[0].contains("from 0 to 2"));
}
#[test]
fn impossible_pictures_are_reported() {
    let mixed = build(|image| {
        let (red, green) = (color(image, [255, 0, 0]), color(image, [0, 255, 0]));
        image.pixels[..2].copy_from_slice(&[red, green]);
    });
    assert!(mixed.unwrap_err().contains("1 squares of 8x8 pixels have colors that are not together in one of the 3 palettes, the first at 0,0"));
    assert!(build(|image| image.height -= 8).unwrap_err().contains("must have 240x352 pixels, not 240x344"));
    // Every square different.
    let crowded = build(|image| {
        let red = color(image, [66, 0, 0]);
        for at in 0..1000 {
            let start = at / WIDE * SQUARE * image.width + at % WIDE * SQUARE;
            for bit in (0..10).filter(|bit| at >> bit & 1 != 0) {
                image.pixels[start + bit / 8 * image.width + bit % 8] = red;
            }
        }
    });
    assert!(crowded.unwrap_err().contains("but there is room for"));
    let unknown = pictures().build(&BTreeMap::from([(format!("{FOLDER}sea.png"), Image { width: 0, height: 0, colors: vec![], pixels: vec![] })]), &BTreeMap::new(), &mut Extension::default());
    assert!(unknown.unwrap_err()[0].contains("no such picture"));
}
#[test]
#[ignore = "requires an EUR ROM named by FFTA_STATE_TEST_ROM"]
fn the_parts_of_the_story_match_the_original() {
    let rom = std::fs::read(std::env::var("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    for patch in &PATCHES {
        let bytes: Vec<u8> = patch.squares.iter().flat_map(|square| square.to_le_bytes()).collect();
        assert_eq!(rom[patch.source as usize..][..bytes.len()], bytes, "{}", patch.name);
    }
}
