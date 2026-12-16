use super::super::{audio_directory, audio_sequences, audio_tones, instrument_assets};
use super::*;

/// A tune with a long note, a change of every kind and a part that repeats.
fn tune() -> Song {
    let note = |at, key, length| Note { at, key, velocity: 90, length };
    let melody = Part {
        controls: vec![(0, PROGRAM, 5), (0, VOLUME, 80), (0, BEND_RANGE, 12), (30, BEND, 70), (50, VOLUME, 40)],
        notes: vec![note(0, 60, 27), note(24, 60, 24), note(48, 64, 130), note(48, 67, 1)],
    };
    let bass = Part { controls: vec![(0, PROGRAM, 4), (0, VOLUME, 100), (0, 0xbf, 20)], notes: vec![note(24, 30, 96)] };
    Song { repeat: Some(24), length: 192, tempo: vec![(0, 60), (48, 43)], parts: [(0, melody), (9, bass)].into() }
}

/// Reads what the game would play, until it jumps or ends.
fn listen(segments: &[Segment], address: u32) -> Song {
    let at = |address: u32| {
        let offset = address - ROM;
        let segment = segments.iter().find(|s| (s.offset..s.offset + s.bytes.len() as u32).contains(&offset)).unwrap();
        &segment.bytes[(offset - segment.offset) as usize..]
    };
    let word = |address: u32| u32::from_le_bytes(at(address)[..4].try_into().unwrap());
    let mut song = Song::default();
    for track in 0..at(address)[0] {
        let (mut here, mut now, mut part, mut ticks) = (word(address + 8 + 4 * u32::from(track)), 0, Part::default(), HashMap::new());
        loop {
            ticks.entry(here).or_insert(now);
            let code = at(here);
            here += match code[0] {
                0x80..=0xb0 => {
                    now += WAITS[usize::from(code[0] - 0x80)] as u32;
                    1
                }
                END => break,
                JUMP => {
                    song.repeat = Some(ticks[&word(here + 1)]);
                    break;
                }
                END_TIE => {
                    let note = part.notes.iter_mut().find(|note| note.length == 0 && note.key == code[1]).unwrap();
                    note.length = now - note.at;
                    2
                }
                0xcf.. => {
                    let extra = if code[3] < 128 { code[3] } else { 0 };
                    let length = WAITS[usize::from(code[0] - TIE)] as u32 + u32::from(extra);
                    part.notes.push(Note { at: now, key: code[1], velocity: code[2], length });
                    if code[3] < 128 { 4 } else { 3 }
                }
                SET_TEMPO => {
                    song.tempo.push((now, code[1]));
                    2
                }
                command => {
                    part.controls.push((now, command, code[1]));
                    2
                }
            };
        }
        song.length = now;
        song.parts.insert(track, part);
    }
    song.tidy()
}
fn header() -> Header {
    Header { id: 0, source_offset: 0, track_count: 1, opaque01: 0, priority: 1, reverb: 168, tone_bank_address: ROM, track_addresses: vec![0] }
}
fn compile(song: &Song) -> Song {
    let (mut extension, mut segments) = (Extension::default(), Vec::new());
    let address = song.add(&header(), &mut extension, &mut segments).unwrap();
    listen(&segments, address)
}

#[test]
fn a_midi_file_keeps_the_song() {
    let song = tune();
    let file = song.to_midi();
    assert_eq!(Song::from_midi(&file), Ok(song.clone()));
    for size in 0..file.len() {
        assert!(Song::from_midi(&file[..size]).is_err());
    }
    let played = compile(&song);
    // Only the channel numbers change, and the state that comes back with the repeat.
    assert_eq!((played.repeat, played.length), (song.repeat, song.length));
    assert_eq!(played.parts[&0].notes, song.parts[&0].notes);
    assert_eq!(played.parts[&1].notes, song.parts[&9].notes);
    assert_eq!(played.tempo, [(0, 60), (24, 60), (48, 43)]);
    let again: Vec<_> = played.parts[&0].controls.iter().filter(|(at, ..)| *at == 24).collect();
    assert_eq!(again, [&(24, VOLUME, 80), &(24, BEND, 64)]);
}

/// A file of one track with 96 ticks for each quarter note.
fn file(events: &[u8]) -> Vec<u8> {
    let track = [events, &[0, 0xff, 0x2f, 0]].concat();
    [&b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk"[..], &(track.len() as u32).to_be_bytes(), &track].concat()
}

#[test]
fn programs_change_in_place() {
    // Two with a running status, one after a long message with the same byte, and a note with the same number.
    let events = |a, b, c| file(&[0, 0xc0, a, 5, b, 0, 0x90, 80, 80, 48, 80, 0, 0, 0xf0, 2, 0xc0, 80, 0, 0xc1, c]);
    assert_eq!(change_programs(&events(80, 3, 81), &BTreeMap::from([(80, 81), (81, 11)])), events(81, 3, 11));
    assert_eq!(change_programs(b"RIFF", &BTreeMap::from([(80, 81)])), b"RIFF");
}

#[test]
fn files_of_other_editors_are_read() {
    // Running status, a note that ends with no speed, two volumes that multiply, and unknown controllers.
    let song = Song::from_midi(&file(&[
        0, 0xb0, 7, 100, 0, 11, 64, 0, 91, 40, 0, 0xc0, 5, 0, 0x90, 60, 100, 48, 60, 0, 0, 0xff, 6, 9, b'l', b'o', b'o', b'p', b'S', b't', b'a', b'r', b't',
        0, 0x91, 40, 9, 96, 0x81, 40, 0,
    ]))
    .unwrap();
    assert_eq!(song.parts[&0].controls, [(0, VOLUME, 100), (0, VOLUME, 50), (0, PROGRAM, 5)]);
    assert_eq!(song.parts[&0].notes, [Note { at: 0, key: 60, velocity: 100, length: 12 }]);
    assert_eq!(song.parts[&1].notes, [Note { at: 12, key: 40, velocity: 9, length: 24 }]);
    assert_eq!((song.repeat, song.length), (Some(12), 36));
    // Without a volume or a tempo, the usual ones of MIDI.
    let played = compile(&song);
    assert_eq!((played.tempo[0], &played.parts[&1].controls[..2]), ((0, 60), &[(0, VOLUME, 100), (0, PROGRAM, 0)][..]));

    let error = |events: &[u8]| Song::from_midi(&file(events)).unwrap_err();
    assert!(error(&[0, 0xff, 6, 1, b']']).contains("before ["));
    assert!(error(&[0, 0xff, 6, 1, b'[']).contains("nothing follows"));
    assert!(error(&[0, 0xff, 0x51, 3, 0, 0, 9]).contains("beats in a minute"));
    assert!(Song::from_midi(b"RIFF").unwrap_err().contains("not a MIDI"));
}

#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn every_eur_song_plays_the_same_from_its_midi_file() {
    let rom = std::fs::read(std::env::var("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let directory = audio_directory::Catalog::from_rom(&rom).unwrap().decoded;
    let sequences = audio_sequences::Catalog::from_rom(&rom).unwrap().decoded;
    let sets = instrument_assets::read(&audio_tones::Catalog::from_rom(&rom).unwrap().decoded).unwrap();
    assert_eq!(sequences.driver.clocks.iter().map(|clock| usize::from(*clock)).collect::<Vec<_>>(), WAITS);
    let mut songs = 0;
    for id in 0..directory.songs.len() {
        let Some(song) = read(&directory, &sequences, id) else {
            let empty = directory.header(directory.songs[id].header_id).unwrap().track_addresses.is_empty();
            assert!(empty || directory.songs[id].player_index > 0, "song {id}");
            continue;
        };
        songs += 1;
        assert_eq!(Song::from_midi(&song.to_midi()), Ok(song.clone()), "song {id}");
        let bank = directory.header(directory.songs[id].header_id).unwrap().tone_bank_address;
        song.check(&sets.iter().find(|set| set.address == bank).unwrap().ranges(), 16).unwrap();
        let played = compile(&song);
        assert_eq!((played.repeat, played.length), (song.repeat, song.length), "song {id}");
        // The original may start a note again before the part that repeats ends.
        for (part, original) in played.parts.values().zip(song.parts.values()) {
            assert_eq!(part.notes, original.notes, "song {id}");
        }
    }
    assert_eq!(songs, 45);
    let free: Vec<u8> = (1..sets[0].size).filter(|number| !sets[0].instruments.contains_key(number)).collect();
    assert_eq!(free, super::super::instrument_assets::FREE_IN_SONGS);
}
