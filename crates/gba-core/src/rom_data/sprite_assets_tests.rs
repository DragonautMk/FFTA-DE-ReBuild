use super::*;

const RED: u16 = 31;
const BLUE: u16 = 31 << 10;

fn put(area: &mut [u8], start: u32, at: u32, bytes: &[u8]) {
    let at = (at - start) as usize;
    area[at..at + bytes.len()].copy_from_slice(bytes);
}

/// Sprite 0 has two pictures of 16x8 and 8x8 pixels. Sprite 1 shows the second one and one of
/// its own. The others repeat sprite 0.
fn source() -> Source {
    let mut areas = AREAS.map(|(start, end)| vec![0; (end - start) as usize]);
    for id in 0..COUNT as u32 {
        let root = if id == 1 { INDEX + 24 } else { INDEX };
        put(&mut areas[0], INDEX, DIRECTORY + id * 4, &(GUEST_ROM + root).to_le_bytes());
    }
    put(&mut areas[0], INDEX, INDEX, &(GUEST_ROM + SEQUENCES).to_le_bytes());
    put(&mut areas[0], INDEX, INDEX + 36, &(GUEST_ROM + SEQUENCES + 0x100).to_le_bytes());
    let mut put = |at: u32, bytes: &[u8]| put(&mut areas[1], PIXEL_BASE, at, bytes);
    // Two lists: a wide piece at -8,-8 and a small one at 0,-8.
    put(OBJECT_BASE, &[1, 0, 0xf8, 0x40, 0xf8, 0x01, 0, 0]);
    put(OBJECT_BASE + 8, &[1, 0, 0xf8, 0, 0, 0, 0, 0]);
    let step = |pixels: u32, list: u32, command: u8| {
        let mut bytes = [pixels.to_le_bytes(), list.to_le_bytes()].concat();
        bytes.extend([4, command]);
        bytes.resize(20, 0);
        bytes
    };
    // The last step is a command, whose words are no addresses.
    put(SEQUENCES, &[vec![4, 0, 0, 0], step(0, 0, 1), step(64, 8, 1), step(0, 0, 1), step(9999, 7, 8)].concat());
    put(SEQUENCES + 0x100, &[vec![2, 0, 0, 0], step(64, 8, 1), step(96, 8, 1)].concat());
    put(PIXEL_BASE, &[0x21]);
    put(PIXEL_BASE + 64, &[0x03]);
    Source::new(AREAS.iter().zip(areas).map(|((start, _), bytes)| (*start, bytes))).unwrap()
}
fn sprites() -> Sprites {
    let user = |sprite, name: &str, palette: &str| User { sprite, name: name.into(), palette: palette.into() };
    let users = [user(0, "Soldier", "b"), user(0, "Soldier", "a"), user(5, "Sword", "a")];
    let mut colors = [0; COLORS];
    (colors[1], colors[2], colors[3]) = (RED, BLUE, RED);
    Sprites::new(&source(), &users, vec![("a".into(), [0; COLORS]), ("b".into(), colors)]).unwrap()
}
fn build(id: usize, sheet: Image) -> Result<Vec<Segment>, Vec<String>> {
    sprites().build(&Sheets::from([(id, sheet)]), &Details::default())
}

#[test]
fn frames_become_sheets_with_one_owner_each() {
    let sprites = sprites();
    assert_eq!(sprites.sheets().collect::<Vec<_>>(), [0, 1]);
    let sheet = sprites.export_sheet(0).unwrap();
    assert_eq!((sheet.width, sheet.height, sheet.colors.len()), (32, 8, 17));
    assert_eq!(sheet.pixels[..3], [1, 2, 0]);
    // The second frame uses the right half of its place.
    assert_eq!(sheet.pixels[23..26], [OUTSIDE, 3, 0]);
    let details = sprites.export_details().sprites;
    let soldier = &details["0000"];
    assert_eq!((&soldier.used_by, soldier.palette.as_deref()), (&vec!["Soldier".to_string()], Some("b")));
    assert_eq!((soldier.frames, soldier.frame_size, soldier.origin), (Some(2), Some([16, 8]), Some([8, 8])));
    assert_eq!(soldier.shared_frames, [1]);
    assert_eq!((details["0001"].frames, &details["0001"].borrows["0000"]), (Some(1), &vec![1]));
    assert_eq!(details["0005"].same_as.as_deref(), Some("0000"));
}

#[test]
fn only_changed_frames_are_written() {
    let sheet = sprites().export_sheet(0).unwrap();
    assert!(build(0, sheet.clone()).unwrap().is_empty());
    let mut edited = sheet.clone();
    edited.pixels[25] = 2;
    let segments = build(0, edited.clone()).unwrap();
    assert_eq!((segments.len(), segments[0].offset, segments[0].bytes[0]), (1, PIXEL_BASE + 64, 0x23));
    // The same picture with other numbers, as a true color editor gives it back: red is kept as
    // color 3 where it was, and the blue pixel is found.
    let swap = |v: u8| [0, 2, 1, 2][usize::from(v.min(3))];
    let mut other = edited.clone();
    other.colors = vec![[0; 3], [0, 0, 255], [255, 0, 0], OUTSIDE_COLOR];
    other.pixels.iter_mut().for_each(|v| *v = if *v == OUTSIDE { 3 } else { swap(*v) });
    assert_eq!(build(0, other).unwrap(), segments);
    // The area color counts as transparent inside the area.
    edited.pixels[24] = OUTSIDE;
    assert_eq!(build(0, edited).unwrap()[0].bytes[0], 0x20);
}

#[test]
fn mistakes_name_the_sheet_and_the_frame() {
    let sheet = sprites().export_sheet(0).unwrap();
    let error = |id, change: &dyn Fn(&mut Image)| {
        let mut sheet = sheet.clone();
        change(&mut sheet);
        build(id, sheet).unwrap_err().join("\n")
    };
    assert!(error(0, &|s| s.pixels[17] = 1).contains("0000.png: 1 frame(s) have pixels outside their area"));
    assert!(error(0, &|s| s.pixels[17] = 1).contains("the first is frame 1 (row 0, column 1"));
    assert!(error(0, &|s| s.width = 8).contains("must stay 32x8, not 8x8"));
    assert!(error(5, &|_| {}).contains("its frames are in 0000"));
    assert!(error(248, &|_| {}).contains("go from 0000 to 0247"));
    let green = error(0, &|s| s.colors[1] = [0, 255, 0]);
    assert!(green.contains("palette b: 1 color(s) are not in the palette; the most used is #00ff00, on 1 pixel(s)"), "{green}");
    let mut details = sprites().export_details();
    assert!(sprites().build(&Sheets::new(), &details).unwrap().is_empty());
    details.sprites.get_mut("0001").unwrap().frames = Some(9);
    assert!(sprites().build(&Sheets::new(), &details).unwrap_err()[0].contains("sprite 0001: this file only describes"));
    assert!(Source::new([]).is_err());
}

#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn original_sprites_round_trip() {
    let rom = std::fs::read(std::env::var("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let source = Source::new([(0, rom)]).unwrap();
    let sprites = Sprites::new(&source, &[], vec![("a".into(), [0; COLORS])]).unwrap();
    assert_eq!(sprites.sprites.iter().map(|s| s.frames.len()).sum::<usize>(), 5262);
    assert_eq!(sprites.sheets().count(), 242);
    let sheets = sprites.sheets().map(|id| (id, sprites.export_sheet(id).unwrap())).collect();
    assert!(sprites.build(&sheets, &sprites.export_details()).unwrap().is_empty());
}
