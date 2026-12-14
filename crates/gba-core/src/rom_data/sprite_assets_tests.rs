use super::*;
use crate::asset_pack::EXTENSION_START;

const RED: u16 = 31;
const BLUE: u16 = 31 << 10;

/// Pointers of sprite 1.
const OTHER: u32 = DIRECTORY - 24;

fn put(area: &mut [u8], start: u32, at: u32, bytes: &[u8]) {
    let at = (at - start) as usize;
    area[at..at + bytes.len()].copy_from_slice(bytes);
}

/// Sprite 0 has two pictures of 16x8 and 8x8 pixels. Sprite 1 shows the second one and one of
/// its own. The others repeat sprite 0.
fn source() -> Source {
    let mut areas = AREAS.map(|(start, end)| vec![0; (end - start) as usize]);
    for id in 0..COUNT as u32 {
        let root = if id == 1 { OTHER } else { INDEX };
        put(&mut areas[0], INDEX, DIRECTORY + id * 4, &(GUEST_ROM + root).to_le_bytes());
    }
    put(&mut areas[0], INDEX, INDEX, &(GUEST_ROM + SEQUENCES).to_le_bytes());
    put(&mut areas[0], INDEX, INDEX + 24, &(GUEST_ROM + SEQUENCES).to_le_bytes());
    put(&mut areas[0], INDEX, OTHER, &(GUEST_ROM + SEQUENCES + 0x100).to_le_bytes());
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
    let user = |sprite, name: &str, palette: &str| User { sprite, name: name.into(), palette: palette.into(), weapon: name == "Sword" };
    let users = [user(0, "Soldier", "b"), user(0, "Soldier", "a"), user(5, "Sword", "a")];
    let mut colors = [0; COLORS];
    (colors[1], colors[2], colors[3]) = (RED, BLUE, RED);
    Sprites::new(&source(), &users, vec![("a".into(), [0; COLORS]), ("b".into(), colors)]).unwrap()
}
fn build(id: usize, sheet: Image) -> Result<Vec<Segment>, Vec<String>> {
    sprites().build(&Sheets::from([(id, sheet)]), &Details::default(), &Animations::new(), &mut Extension::default())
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
    assert!(error(0, &|s| s.width = 8).contains("must stay 32x8, or have more rows of 8 pixels; it is 8x8"));
    assert!(error(5, &|_| {}).contains("its frames are in 0000"));
    assert!(error(248, &|_| {}).contains("go from 0000 to 0247"));
    let green = error(0, &|s| s.colors[1] = [0, 255, 0]);
    assert!(green.contains("palette b: 1 color(s) are not in the palette; the most used is #00ff00, on 1 pixel(s)"), "{green}");
    let mut details = sprites().export_details();
    assert!(sprites().build(&Sheets::new(), &details, &Animations::new(), &mut Extension::default()).unwrap().is_empty());
    details.sprites.get_mut("0001").unwrap().frames = Some(9);
    assert!(sprites().build(&Sheets::new(), &details, &Animations::new(), &mut Extension::default()).unwrap_err()[0].contains("sprite 0001: this file only describes"));
    assert!(Source::new([]).is_err());
}

fn animate(edits: &str) -> Result<Vec<Segment>, Vec<String>> {
    let edits = Animations::from([(0, serde_json::from_str(edits).unwrap())]);
    sprites().build(&Sheets::new(), &Details::default(), &edits, &mut Extension::default())
}

#[test]
fn animations_name_pictures_and_follow_each_other() {
    let sprites = sprites();
    let actions = sprites.export_animations(0).unwrap();
    let front = actions["00"].front.as_ref().unwrap();
    assert_eq!((front.len(), front[1].frame, front[1].time, front[1].at), (4, Some(1), 4, Some([0, 0])));
    assert_eq!((front[3].signal, front[3].frame), (Some(0), None));
    assert_eq!(actions["00"].shows.as_deref(), Some("standing"));
    assert_eq!((actions["01"].same_as.as_deref(), &actions["01"].front), (Some("00"), &None));
    // Sprite 1 borrows the second picture of sprite 0.
    let other = sprites.export_animations(1).unwrap();
    let front = other["00"].front.as_ref().unwrap();
    assert_eq!((front[0].frame, front[0].sheet.as_deref(), front[1].sheet.as_deref()), (Some(1), Some("0000"), None));
    let whole = Animations::from([(0, actions), (1, other)]);
    assert!(sprites.build(&Sheets::new(), &Details::default(), &whole, &mut Extension::default()).unwrap().is_empty());

    // The steps get a new place, and the action that repeats them follows.
    let segments = animate(r#"{"00":{"front":[{"frame":1,"at":[-2,8],"flip":"x","layer":-1,"time":9},{"at":[1,8],"time":2},{"signal":0,"time":1},{"turn":"x","time":1},{"hide":true,"time":3}]}}"#).unwrap();
    assert_eq!(segments.iter().map(|s| s.offset).collect::<Vec<_>>(), [EXTENSION_START, INDEX, INDEX + 24]);
    assert_eq!(segments[1].bytes, (GUEST_ROM + EXTENSION_START).to_le_bytes());
    let bytes = &segments[0].bytes;
    assert_eq!(bytes[..24], [5, 0, 0, 0, 64, 0, 0, 0, 8, 0, 0, 0, 9, 1, 0, 255, 254, 255, 8, 0, 0, 1, 0, 0]);
    assert_eq!([bytes[33], bytes[53], bytes[73], bytes[93]], [2, 8, 3, 6]);
    // With steps of its own it does not follow.
    let own = r#"{"00":{"front":[{"frame":1,"time":9},{"signal":0,"time":1}]},"01":{"front":[{"frame":0,"time":4},{"signal":0,"time":7}]}}"#;
    assert_eq!(animate(own).unwrap().len(), 4);
    // An action that the sprite did not have.
    let new = animate(r#"{"02":{"back":[{"frame":0,"time":4}]},"03":{"same_as":"00"}}"#).unwrap();
    assert_eq!(new.iter().map(|s| s.offset).filter(|at| *at < EXTENSION_START).collect::<Vec<_>>(), [INDEX + 60, INDEX + 72]);

    let error = |edits| animate(edits).unwrap_err().join("\n");
    assert!(error(r#"{"00":{"front":[{"frame":0,"time":4}]}}"#).contains("data/animations/0000.json: action 00 front: the step with `signal` 0 is missing"));
    assert!(error(r#"{"02":{"front":[{"frame":2,"time":4}]}}"#).contains("step 1: frame 2 is not on sheet 0000, which has 2"));
    assert!(error(r#"{"02":{"front":[{"frame":0,"hide":true,"time":4}]}}"#).contains("a step has one of"));
    assert!(error(r#"{"02":{"front":[{"frame":0}]}}"#).contains("`time` goes from 1"));
    assert!(error(r#"{"02":{"front":[]}}"#).contains("at least one step"));
    assert!(error(r#"{"02":{"same_as":"03"},"03":{"same_as":"02"}}"#).contains("goes round in a circle"));
    assert!(error(r#"{"2":{}}"#).contains("has actions from \"00\""));
    assert!(error(r#"{"00":{"shows":"flying"}}"#).contains("`shows` only describes"));
}

#[test]
fn drawings_can_grow_and_increase() {
    let sprites = sprites();
    // Frame 1 gets a pixel outside its area, at its left end: both sprites show the new drawing.
    let mut sheet = sprites.export_sheet(0).unwrap();
    sheet.pixels[16] = 1;
    let segments = build(0, sheet.clone()).unwrap();
    let list = List::decode(0, &segments[0].bytes).unwrap();
    assert_eq!((list.objects.len(), list.objects[0].x, list.objects[0].y, list.objects[0].shape), (1, -8, -8, 1));
    assert_eq!((segments[1].bytes.len(), segments[1].bytes[0], segments[1].bytes[32]), (64, 1, 3));
    let place = segments[1].offset - PIXEL_BASE;
    assert_eq!(segments[2..].iter().map(|s| s.offset).collect::<Vec<_>>(), [SEQUENCES, SEQUENCES + 0x100]);
    assert_eq!(segments[2].bytes[24..28], place.to_le_bytes());
    assert_eq!(segments[3].bytes[4..8], place.to_le_bytes());

    // A second row gives pictures 2 and 3.
    let mut sheet = sprites.export_sheet(0).unwrap();
    sheet.height = 16;
    sheet.pixels.resize(32 * 16, 0);
    sheet.pixels[32 * 8 + 16 + 5] = 2;
    let edits = Animations::from([(0, serde_json::from_str(r#"{"02":{"front":[{"frame":3,"time":4}]}}"#).unwrap())]);
    let segments = sprites.build(&Sheets::from([(0, sheet)]), &Details::default(), &edits, &mut Extension::default()).unwrap();
    assert_eq!((segments.len(), segments[3].offset), (4, INDEX + 48));
    assert_eq!(segments[2].bytes[4..8], (segments[1].offset - PIXEL_BASE).to_le_bytes());

    // Pieces cover exactly what is drawn.
    let dots: Vec<_> = (0..40).flat_map(|i| [(i - 20, i / 2 - 30, 1 + (i % 15) as u8), (3, i - 38, 7)]).collect();
    let (list, tiles) = animations::pack(&dots, 24).unwrap();
    let mut shown = BTreeMap::new();
    let mut tile = 0;
    for piece in &list.objects {
        let (columns, rows) = SIZES[usize::from(piece.shape)][usize::from(piece.size)];
        assert_eq!(usize::from(piece.tile), tile);
        for i in 0..columns * rows * 64 {
            let color = tiles[tile * 32 + i / 2] >> (i % 2 * 4) & 15;
            let at = (i32::from(piece.x) + (i / 64 % columns * 8 + i % 8) as i32, i32::from(piece.y) + (i / 64 / columns * 8 + i % 64 / 8) as i32);
            if color != 0 {
                assert!(shown.insert(at, color).is_none());
            }
        }
        tile += columns * rows;
    }
    let expected: BTreeMap<_, _> = dots.iter().map(|(x, y, _)| ((*x, *y), 0)).collect();
    assert!(shown.keys().eq(expected.keys()));
    assert!(animations::pack(&dots, 8).unwrap_err().contains("there is room for 8"));
}

#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn original_sprites_round_trip() {
    let rom = std::fs::read(std::env::var("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let source = Source::new([(0, rom)]).unwrap();
    let sprites = Sprites::new(&source, &[], vec![("a".into(), [0; COLORS])]).unwrap();
    assert_eq!(sprites.sprites.iter().map(|s| s.frames.len()).sum::<usize>(), 5262);
    assert_eq!(sprites.sheets().count(), 242);
    let animations: Animations = sprites.animated().map(|id| (id, sprites.export_animations(id).unwrap())).collect();
    assert_eq!((animations.len(), animations.values().map(BTreeMap::len).sum::<usize>()), (245, 3070));
    // Every drawing also fits when it is divided anew.
    for sprite in sprites.sprites.iter().filter(|sprite| !sprite.frames.is_empty()) {
        for frame in sprite.frames.iter().step_by(25) {
            let dots: BTreeMap<_, _> = frame.places.iter().enumerate().map(|(i, place)| (*place, frame.color(i))).filter(|(_, color)| *color != 0).collect();
            let dots: Vec<_> = dots.into_iter().map(|((x, y), color)| (x, y, color)).collect();
            animations::pack(&dots, sprite.room).unwrap();
        }
    }
    let sheets = sprites.sheets().map(|id| (id, sprites.export_sheet(id).unwrap())).collect();
    assert!(sprites.build(&sheets, &sprites.export_details(), &animations, &mut Extension::default()).unwrap().is_empty());
}
