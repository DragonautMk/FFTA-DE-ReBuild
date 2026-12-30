use super::super::custom_lz;
use super::*;

fn images(portraits: &Portraits) -> Images {
    (0..COUNT).map(|id| (id, portraits.export_image(id).unwrap())).collect()
}

/// A picture with the given rectangles (in squares of 8x8) painted with one color.
fn painted(areas: &[(usize, usize, usize, usize)], value: u8) -> Vec<u8> {
    let mut pixels = vec![0; WIDTH * HEIGHT];
    for &(x, y, columns, rows) in areas {
        for (row, column) in (y * 8..(y + rows) * 8).flat_map(|r| (x * 8..(x + columns) * 8).map(move |c| (r, c))) {
            pixels[row * WIDTH + column] = value;
        }
    }
    pixels
}

/// Two invented portraits: a full 32x32 square and the same beside an 8x16 strip.
fn sample() -> Portraits {
    let portrait = |pieces: Vec<Piece>, palettes: Vec<usize>| {
        let tiles: usize = pieces.iter().map(|p| p.tiles().0 * p.tiles().1).sum();
        Portrait {
            tiles: vec![FIRST_COLOR + 1; tiles * TILE_BYTES],
            list: list(&pieces),
            pieces,
            palettes,
            used_by: vec!["Sample".into()],
        }
    };
    let square = Piece { x: 32, y: 72, shape: 0, size: 2 };
    let mut portraits = vec![portrait(vec![square], vec![0, 1])];
    let strip = Piece { x: 24, y: 88, shape: 2, size: 0 };
    portraits.extend((1..COUNT).map(|_| portrait(vec![square, strip], vec![2])));
    let colors: [u16; COLORS] = std::array::from_fn(|i| i as u16);
    Portraits {
        directory: 0x1000,
        tile_sources: vec![0x1100; COUNT],
        portraits,
        archives: [0x2000, 0x3000, 0x4000],
        palettes: std::array::from_fn(|_| vec![colors; 3]),
    }
}
fn build(id: usize, image: Image) -> Result<Vec<Segment>, Vec<String>> {
    sample().build(&Images::from([(id, image)]), &Details::default(), &mut Extension::default())
}

#[test]
fn an_unedited_export_builds_nothing() {
    let sample = sample();
    let built = sample.build(&images(&sample), &sample.export_details(), &mut Extension::default());
    assert_eq!(built, Ok(vec![]));
}

#[test]
fn a_repainted_pixel_keeps_the_pieces_and_palettes() {
    let mut image = images(&sample()).remove(&1).unwrap();
    image.pixels[103 * WIDTH + 63] = 5;
    let segments = build(1, image).unwrap();
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].offset, 0x0100_0000);
    let tiles = custom_lz::decode(&segments[0].bytes, 4096, 8192).unwrap().bytes;
    assert_eq!((tiles.len(), tiles[16 * 64 - 1]), (18 * 64, FIRST_COLOR + 5));
    assert_eq!(segments[1], word(0x1004 + 4, 0x0100_0000 - 0x1004));
}

#[test]
fn new_colors_reach_every_palette_of_the_portrait() {
    let mut image = images(&sample()).remove(&0).unwrap();
    image.colors[9] = [0, 255, 0];
    image.pixels[103 * WIDTH + 63] = 9;
    let segments = build(0, image).unwrap();
    // The picture, its address, and two palettes in three modes, each with its address.
    assert_eq!(segments.len(), 2 + 12);
    for pair in segments[2..].chunks(2) {
        assert_eq!((pair[0].bytes[0], pair[0].bytes.len()), (0xdf, 97));
        // The green pixel took number 2, the first one left free.
        assert_eq!(pair[0].bytes[5..7], [0xe0, 3]);
    }
    assert_eq!(segments[13], Segment { offset: 0x400c, bytes: (segments[12].offset - 0x4000).to_be_bytes().into() });
}

#[test]
fn a_larger_shape_moves_the_piece_lists() {
    let pixels = painted(&[(0, 5, 8, 8)], 1);
    let mut image = images(&sample()).remove(&0).unwrap();
    image.pixels = pixels;
    let segments = build(0, image).unwrap();
    let lists = &segments[2].bytes;
    assert_eq!(lists[..8], [4, 0, 103, 0, 0x9c, 1, 0, 0]);
    // One 64x64 piece, 64 pixels up and left from the corner.
    assert_eq!(lists[4 + 0x19c..][..8], [1, 0, 0xc0, 0x20, 0xc0, 0xc1, 0, 0]);
    assert_eq!(segments[3..], LIST_LITERALS.map(|at| word(at, GUEST_ROM + segments[2].offset)));
}

#[test]
fn impossible_pictures_are_refused() {
    let base = images(&sample()).remove(&0).unwrap();
    let error = |id, image| build(id, image).unwrap_err().remove(0);
    assert!(error(103, base.clone()).contains("portraits go from 0000 to 0102"));
    let small = Image { width: 32, height: 32, ..base.clone() };
    assert!(error(0, small).contains("must stay 64x104, not 32x32"));
    let full = Image { pixels: vec![1; WIDTH * HEIGHT], ..base.clone() };
    assert!(error(0, full).contains("covers 104 squares"));
    let mut many = base;
    let square = painted(&[(4, 9, 4, 4)], 1);
    many.pixels = square.iter().enumerate().map(|(i, v)| v * (1 + (i % 48) as u8)).collect();
    many.colors = (0..=48u32).map(|i| [(i % 32 * 255 / 31) as u8, (i / 32 * 200) as u8, 99]).collect();
    assert!(error(0, many).contains("has 48 colors; the limit is 47"));
}

#[test]
fn any_compact_shape_is_cut_within_the_limits() {
    for areas in [
        vec![(0, 0, 1, 1)],
        vec![(1, 5, 7, 8)],
        vec![(2, 1, 5, 12)],
        vec![(0, 0, 2, 5), (3, 2, 5, 9), (7, 11, 1, 2)],
        vec![],
    ] {
        let pixels = painted(&areas, 7);
        let pieces = cut(&pixels).unwrap();
        assert!(covers(&pieces, &pixels) && pieces.len() <= MAX_PIECES, "{areas:?}");
        let tiles: usize = pieces.iter().map(|p| p.tiles().0 * p.tiles().1).sum();
        assert!((1..=MAX_TILES).contains(&tiles));
    }
    let dots: Vec<_> = (0..52).map(|i| (i % 4 * 2 + i / 4 % 2, i / 4, 1, 1)).collect();
    assert!(cut(&painted(&dots, 7)).unwrap_err().contains("more than 8 rectangles"));
}

#[test]
fn compressed_pictures_decode_to_themselves() {
    let bytes: Vec<u8> = (0..4096u32).map(|i| if i % 97 < 40 { 0 } else { (i % 47) as u8 }).collect();
    for bytes in [bytes, vec![0; 64], vec![9; 130], vec![0, 1, 0, 0, 2, 0]] {
        assert_eq!(custom_lz::decode(&compress(&bytes), 8192, 16384).unwrap().bytes, bytes);
    }
}

#[test]
fn palette_edits_win_and_labels_are_checked() {
    let sample = sample();
    let mut colors = sample.export_details().palettes["0001"].lcd_a.clone().unwrap();
    colors[2] = "#00ff00".into();
    let palette = Palette { tv: Some(colors), ..Default::default() };
    let details = Details { palettes: Palettes::from([("0001".into(), palette)]), ..Default::default() };
    let segments = sample.build(&Images::new(), &details, &mut Extension::default()).unwrap();
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[1].offset, 0x4000 + 8 + 4);
    let bad = Details {
        portraits: [("0000".into(), Usage { used_by: vec![], palettes: vec![] })].into(),
        palettes: Palettes::from([("3".into(), Palette::default())]),
    };
    let errors = sample.build(&Images::new(), &bad, &mut Extension::default()).unwrap_err();
    assert!(errors[0].contains("only shows who uses the picture"));
    assert!(errors[1].contains("they go from 0000 to 0002"));
}

#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn original_portraits_round_trip_and_can_be_cut_again() {
    use super::super::{indexed_graphics, metadata14, metadata52, obj_graphics, obj_lists};
    let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let portraits = Portraits::new(
        &obj_graphics::Catalog::from_rom(&rom).unwrap().decoded,
        &obj_lists::Catalog::from_rom(&rom).unwrap().decoded,
        &indexed_graphics::Catalog::from_rom(&rom).unwrap().decoded,
        &metadata52::Catalog::from_rom(&rom).unwrap().decoded.source_bytes(),
        &metadata14::Catalog::from_rom(&rom).unwrap().decoded,
        |id| Ok(format!("job {id}")),
        |entry| Ok(format!("person {entry}")),
    )
    .unwrap();
    let (images, details) = (images(&portraits), portraits.export_details());
    assert_eq!((images.len(), details.palettes.len()), (COUNT, 165));
    assert_eq!(portraits.build(&images, &details, &mut Extension::default()), Ok(vec![]));
    // Every palette belongs to one portrait, so new colors cannot leak into another one.
    let mut palettes: Vec<_> = portraits.portraits.iter().flat_map(|p| &p.palettes).collect();
    palettes.sort();
    assert!(palettes.windows(2).all(|pair| pair[0] != pair[1]));
    let unused: Vec<_> = (0..165).filter(|id| !palettes.contains(&id)).collect();
    // No person or job names these two.
    assert_eq!(unused, [132usize, 136]);
    let mut failed = Vec::new();
    for (id, image) in images {
        let portrait = &portraits.portraits[id];
        assert_eq!(list(&portrait.pieces), portrait.list);
        let mirrored: Vec<u8> = image.pixels.chunks(WIDTH).flat_map(|row| row.iter().rev().copied()).collect();
        for pixels in [image.pixels, mirrored] {
            match cut(&pixels) {
                Ok(pieces) => assert!(covers(&pieces, &pixels)),
                Err(_) => failed.push(id),
            }
        }
    }
    // Two originals fill the memory only because a piece is off the 8x8 grid. Edits inside
    // their shape still keep those pieces.
    assert_eq!(failed, [27, 27, 33, 33]);
}
