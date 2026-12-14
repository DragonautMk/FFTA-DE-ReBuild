use super::super::bg_alternate_palettes::{Palette as Alternate, BASE_KEYS};
use super::super::bg_graphics::Graphic;
use super::super::bg_packet_data::Program;
use super::super::bg_packets::{Patch, Patches, PlanePatches};
use super::super::bg_palettes::Palette as Base;
use super::super::bg_transfers::{Control, Frame, Link, Tiles};
use super::*;

const RED: u16 = 31;
const BLUE: u16 = 31 << 10;
const GREEN: u16 = 31 << 5;

/// Two maps with the same tiles: 1 moves, 2 is red and 3 is blue. Map 1 also starts from the layers of map 0.
fn pictures() -> Pictures {
    let tiles = [0x1111_1111u32, 0x1111_1111, 0x2222_2222].map(|row| [row; 8]);
    let words = [[0; 8], tiles[0], tiles[1], tiles[2]].concat();
    let graphic = Graphic { relative_source: 0, destination_offset: 0, words, encoded_source: vec![] };
    let program = |parent_descriptor, values: &[u32]| Program {
        relative_source: 0,
        parent_descriptor,
        encoded_source: vec![],
        packet_body: vec![],
        writes: Writes::Paired(PlanePatches {
            header: 0,
            dictionary_offset: None,
            referenced_extent: 0,
            payload: Patches { packets: vec![Patch { byte_offset: 0x2000, values: values.to_vec() }], consumed: 0 },
        }),
    };
    let mut bank = [0; 16];
    (bank[1], bank[2]) = (RED, BLUE);
    let mut banks = [[0; 16]; 8];
    banks[0] = bank;
    let alternate = Alternate { banks, encoded_source: vec![] };
    Pictures {
        graphics: Graphics { descriptor_graphics: vec![0, 0], graphics: vec![graphic] },
        planes: Family { descriptor_programs: vec![0, 1], programs: vec![program(None, &[0x0002_0001, 0x0003]), program(Some(0), &[])] },
        bases: Bases { entries: vec![Base { banks: vec![bank], encoded_source: vec![] }; 2] },
        alternates: Alternates {
            descriptor_keys: vec![5, 255],
            relative_sources: [vec![], vec![]],
            catalogs: [vec![alternate.clone(); BASE_KEYS], vec![alternate; BASE_KEYS]],
        },
        transfers: Transfers {
            descriptor_links: vec![[Some(Link { control: 0, tiles: 0, destination: VRAM + 32 }), None, None, None, None]; 2],
            variant_sources: vec![None; 2],
            controls: vec![Control {
                relative_source: 0,
                transfer_bytes: 32,
                header_byte3: 0,
                frames: vec![Frame { duration_ticks: 8, source_tile: 0 }, Frame { duration_ticks: 8, source_tile: 1 }],
            }],
            tiles: vec![Tiles { relative_source: 0, words: [[0x1111_1111; 8], [0x2222_2222; 8]].concat() }],
        },
    }
}
/// Fill a square of the back of map 0 with one color.
fn fill(image: &mut Image, square: usize, color: u16) {
    let number = image.colors.iter().position(|c| *c == rgb(color)).unwrap_or_else(|| {
        image.colors.push(rgb(color));
        image.colors.len() - 1
    });
    (0..64).for_each(|i| image.pixels[i / 8 * SIZE + square * 8 + i % 8] = number as u8);
}
fn build(layers: Layers, palettes: &PaletteEdits) -> Result<Vec<Segment>, String> {
    move_(layers, MovingLayers::new(), MotionEdits::new(), palettes)
}
fn move_(layers: Layers, moving: MovingLayers, motions: MotionEdits, palettes: &PaletteEdits) -> Result<Vec<Segment>, String> {
    pictures().build(&layers, &moving, &motions, palettes, &mut Extension::default()).map_err(|e| e.join("\n"))
}
fn steps(map: usize, letter: &str, steps: &[(usize, u16)]) -> MotionEdits {
    let steps = steps.iter().map(|&(picture, time)| Step { picture, time }).collect();
    MotionEdits::from([(map, Motions::from([(letter.to_string(), steps)]))])
}
/// Data that a link of a map points to.
fn linked(segments: &[Segment], map: u32, field: u32) -> &[u8] {
    let link = segments.iter().find(|s| s.offset == ROOT + map * 88 + field).unwrap();
    let at = u32::from_le_bytes(link.bytes[..].try_into().unwrap()) + ROOT;
    &segments.iter().find(|s| s.offset == at).unwrap().bytes
}
fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

#[test]
fn names_and_originals() {
    assert_eq!((layer_name(136), layer_number("graphics/maps/0068_back.png")), ("graphics/maps/0068_front.png".into(), Some(137)));
    assert_eq!((layer_number("graphics/maps/68_back.png"), layer_number("graphics/maps/0068.png")), (None, None));
    let back = pictures().export_layer(1).unwrap();
    assert_eq!(back.colors, [[0; 3], rgb(RED), rgb(BLUE), rgb(0)]);
    assert_eq!([0, 8, 16, 24].map(|x| back.pixels[x]), [1, 1, 2, 0]);
    let layers = (0..4).map(|id| (id, pictures().export_layer(id).unwrap())).collect();
    assert_eq!(pictures().moving_layers().unwrap(), [(1, 0, 2), (3, 0, 2)]);
    assert_eq!([0, 8].map(|x| pictures().export_moving((1, 0, 2)).unwrap().pixels[x]), [2, 1]);
    let moving = pictures().moving_layers().unwrap().into_iter().map(|place| (place, pictures().export_moving(place).unwrap())).collect();
    let motions = pictures().export_motions().unwrap().into_values().enumerate().collect();
    assert_eq!(motions, MotionEdits::from_iter([steps(0, "a", &[(1, 8), (2, 8)]), steps(1, "a", &[(1, 8), (2, 8)])].into_iter().flatten()));
    let palettes = pictures().export_palettes().unwrap().into_values().enumerate().collect();
    assert_eq!(move_(layers, moving, motions, &palettes), Ok(vec![]));
}

#[test]
fn a_drawn_map_leaves_the_others_alone() {
    let mut back = pictures().export_layer(1).unwrap();
    fill(&mut back, 2, RED);
    fill(&mut back, 3, GREEN);
    back.pixels[24] = 0;
    let segments = build(Layers::from([(1, back)]), &PaletteEdits::new()).unwrap();
    let find = |offset: u32| {
        let link = segments.iter().find(|s| s.offset == offset).unwrap();
        let at = u32::from_le_bytes(link.bytes[..].try_into().unwrap()) + 0x7662a8;
        &segments.iter().find(|s| s.offset == at).unwrap().bytes
    };
    // Tile 2 is red already; green takes tile 3, which nothing uses any more, and a new palette.
    let squares = find(0x7662a8 + 4);
    assert_eq!((squares.len(), [0, 2, 4, 6].map(|at| half(squares, 4 + 0x2000 + at))), (0x4004, [1, 2, 2, 0x1003]));
    let tiles = find(0x7662a8);
    assert_eq!((half(tiles, 1), tiles[4 + 32 * 3]), (32 * 4, 0x10));
    let colors = find(0x7662a8 + 12);
    assert_eq!((half(colors, 1), half(colors, 4 + 32 + 2)), (64, GREEN));
    // Map 1 keeps its look.
    assert_eq!(half(find(0x7662a8 + 88 + 4), 4 + 0x2000 + 4), 3);
    assert!(!segments.iter().any(|s| s.offset == 0x7662a8 + 88));
    // Green is in the tables of LCD B and TV too, at palette 5.
    for literal in [0x1b594, 0x1b684, 0x1b574, 0x1b668] {
        let address = u32::from_le_bytes(segments.iter().find(|s| s.offset == literal).unwrap().bytes[..].try_into().unwrap());
        let table = &segments.iter().find(|s| s.offset == address - GUEST_ROM).unwrap().bytes;
        let (block, _) = Alternate::decode(&table[half(table, 10).into()..]).unwrap();
        assert_eq!((block.banks[0][1], block.banks[1][1]), (RED, GREEN));
        assert_eq!(Alternate::decode(&table[half(table, 12).into()..]).unwrap().0.banks[1][1], 0);
    }
}

#[test]
fn palettes_recolor_without_drawing() {
    let mut colors = palette_assets::texts(&pictures().bases.entries[0].banks[0]);
    colors[2] = "#00ff00".into();
    let edit = Palette { lcd_a: Some(colors), ..Default::default() };
    let edits = |key: &str| PaletteEdits::from([(0, BTreeMap::from([(key.to_string(), edit.clone())]))]);
    let segments = build(Layers::new(), &edits("0")).unwrap();
    assert_eq!((segments.len(), segments[0].bytes.len(), half(&segments[0].bytes, 8)), (2, 36, GREEN));
    assert!(build(Layers::new(), &edits("1")).unwrap_err().contains("map 0000 palette 1: this map has 0 to 0"));
}

#[test]
fn limits_are_explained() {
    let original = pictures().export_layer(1).unwrap();
    let refuse = |image: Image| build(Layers::from([(1, image)]), &PaletteEdits::new()).unwrap_err();
    assert!(refuse(original.part(0, 0, (256, 256))).contains("must have 512x512 pixels, not 256x256"));
    let many = |count: u16, start: usize, image: &mut Image| {
        (0..count).for_each(|i| {
            image.colors.push(rgb(i * 33 + 64));
            image.pixels[start + usize::from(i % 8) + usize::from(i / 8) * SIZE] = image.colors.len() as u8 - 1;
        });
    };
    let mut image = original.clone();
    many(16, 40, &mut image);
    assert!(refuse(image).contains("1 squares of 8x8 pixels have more than 15 colors, the first at 40,0"));
    // Every palette full: five new ones, and the 13 free places of the first.
    let mut full = original.clone();
    let wide = |i: usize| (i % 6 * 6 | i / 6 % 6 * 6 << 5 | i / 36 * 6 << 10) as u16;
    for i in 0..5 * 15 + 13 {
        full.colors.push(rgb(wide(i + 6)));
        full.pixels[(i / 15 + 4) * 8 + i % 15 % 8 + i % 15 / 8 * SIZE] = full.colors.len() as u8 - 1;
    }
    let with = |color: u16| {
        let mut image = full.clone();
        fill(&mut image, 20, color);
        image
    };
    // A close color stands for one without a place.
    assert!(build(Layers::from([(1, with(wide(6) + 3))]), &PaletteEdits::new()).is_ok());
    let error = refuse(with(31 | 31 << 5 | 31 << 10));
    assert!(error.contains("0000_back.png: too many new colors: the map has 6 palettes of 15"), "{error}");
    assert!(error.contains("1 squares find no place, the first at"), "{error}");
    let mut image = original;
    for square in 0..700 {
        for bit in (0..10).filter(|bit| square >> bit & 1 != 0) {
            image.pixels[(square / 64 + 2) * 8 * SIZE + square % 64 * 8 + bit % 8 + bit / 8 * SIZE] = 1;
        }
    }
    let error = refuse(image);
    assert!(error.contains("699 new squares of 8x8 pixels, but there is room for 635"), "{error}");
}

#[test]
fn names_of_moving_pictures() {
    assert_eq!(motion::picture_name((137, 1, 12)), "graphics/maps/0068_back_b12.png");
    assert_eq!(motion::picture_place("graphics/maps/0068_back_b12.png"), Some((137, 1, 12)));
    for wrong in ["0068_back_b1", "0068_back_b02", "0068_back_d2", "0068_b2", "0068_back_a65", "0068_back"] {
        assert_eq!(motion::picture_place(&format!("graphics/maps/{wrong}.png")), None, "{wrong}");
    }
}

#[test]
fn squares_start_to_move() {
    // Square 1 was still and now has two more colors; square 0 goes on between red and blue.
    let mut second = pictures().export_moving((1, 0, 2)).unwrap();
    fill(&mut second, 1, GREEN);
    let moving = MovingLayers::from([((1, 0, 2), second.clone())]);
    let segments = move_(Layers::new(), moving.clone(), steps(0, "a", &[(1, 4), (2, 5), (1, 6)]), &PaletteEdits::new()).unwrap();
    assert_eq!(linked(&segments, 0, 0x14), [64, 0, 3, 0, 4, 0, 0, 0, 5, 0, 2, 0, 6, 0, 0, 0]);
    let tiles = linked(&segments, 0, 0x18);
    // Both moving squares are red at first, so only their second pictures tell them apart.
    assert_eq!((tiles.len(), [0, 32, 64, 96].map(|at| tiles[at])), (128, [0x11, 0x11, 0x33, 0x22]));
    let squares = linked(&segments, 0, 4);
    assert_eq!([0, 2, 4, 6].map(|at| half(squares, 4 + 0x2000 + at)), [2, 1, 3, 0]);
    let destination = segments.iter().find(|s| s.offset == ROOT + 0x1c).unwrap();
    assert_eq!(destination.bytes, (VRAM + 32).to_le_bytes());
    assert!(!segments.iter().any(|s| (ROOT + 88 + 0x14..ROOT + 88 + 0x20).contains(&s.offset)));

    // A second animation takes a free link, and cannot move the squares of the first.
    let other = |square| {
        let mut image = pictures().export_layer(1).unwrap();
        fill(&mut image, square, BLUE);
        move_(Layers::new(), MovingLayers::from([((1, 1, 2), image)]), steps(0, "b", &[(1, 9), (2, 9)]), &PaletteEdits::new())
    };
    let segments = other(1).unwrap();
    assert_eq!(linked(&segments, 0, 0x20)[..4], [32, 0, 2, 0]);
    assert_eq!(linked(&segments, 0, 0x14)[..4], [32, 0, 2, 0]);
    assert!(other(0).unwrap_err().contains("0000_back.png: 1 squares of 8x8 pixels move in two animations, the first at 0,0"));
}

#[test]
fn squares_stop_moving() {
    // Drawn over in the picture of the map, with the other ones as they were.
    let mut back = pictures().export_layer(1).unwrap();
    fill(&mut back, 0, BLUE);
    let same = MovingLayers::from([((1, 0, 2), pictures().export_moving((1, 0, 2)).unwrap())]);
    let alone = build(Layers::from([(1, back.clone())]), &PaletteEdits::new()).unwrap();
    assert_eq!(half(linked(&alone, 0, 4), 4 + 0x2000), 3);
    assert_eq!(move_(Layers::from([(1, back)]), same, MotionEdits::new(), &PaletteEdits::new()), Ok(alone));
    // Without steps the whole animation goes away.
    let segments = move_(Layers::new(), MovingLayers::new(), steps(1, "a", &[]), &PaletteEdits::new()).unwrap();
    for field in [0x14, 0x18, 0x1c] {
        assert_eq!(segments.iter().find(|s| s.offset == ROOT + 88 + field).unwrap().bytes, [0; 4]);
    }
    assert_eq!([0, 2, 4].map(|at| half(linked(&segments, 1, 4), 4 + 0x2000 + at)), [1, 1, 2]);
}

#[test]
fn wrong_motions_are_explained() {
    let refuse = |moving: MovingLayers, motions| move_(Layers::new(), moving, motions, &PaletteEdits::new()).unwrap_err();
    let none = MovingLayers::new;
    assert!(refuse(none(), steps(0, "d", &[])).contains("animations are called a, b, c"));
    assert!(refuse(none(), steps(0, "a", &[(1, 0)])).contains("each step has a time"));
    let missing = refuse(none(), steps(0, "a", &[(1, 8), (3, 8)]));
    assert!(missing.contains("picture 3 needs graphics/maps/0000_front_a3.png or graphics/maps/0000_back_a3.png"), "{missing}");
    let unused = MovingLayers::from([((1, 1, 2), pictures().export_layer(1).unwrap())]);
    assert!(refuse(unused, MotionEdits::new()).contains("0000_back_b2.png: no step of map 0000 b"));
    // 33 different squares take two copies.
    let mut image = pictures().export_moving((1, 0, 2)).unwrap();
    for square in 0..33 {
        (0..6).filter(|bit| (square + 1) >> bit & 1 != 0).for_each(|bit| image.pixels[8 * SIZE + square * 8 + bit] = 1);
    }
    let error = refuse(MovingLayers::from([((1, 0, 2), image)]), steps(0, "a", &[(1, 1), (2, 8)]));
    assert!(error.contains("map 0000 a: moves 34 different squares of 8x8 pixels, so every step needs a time of 2 or more"), "{error}");
}
