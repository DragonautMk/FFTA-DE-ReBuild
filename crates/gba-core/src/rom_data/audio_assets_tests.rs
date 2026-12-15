use super::super::audio_directory::{Header, Player, Song};
use super::super::audio_sequences::{DriverTables, Instruction, Track};
use super::super::audio_tones::{Bank, Tone};
use super::*;

/// Song 0 repeats, song 1 ends and song 2 is a sound of a battle. Sample 0 repeats and sample 1 does not.
fn audio() -> Audio {
    let wave = |id: u16, flags, samples: Vec<i8>| PcmWave {
        id,
        source_offset: 0x1000 * (u32::from(id) + 1),
        header_type: 0,
        flags,
        frequency_word: 8000 * 1024 + 100,
        loop_start: 2,
        declared_length: samples.len() as u32,
        interpolation_endpoint: Some(5),
        samples,
        tone_ids: vec![id],
    };
    let tone = |id: u16| Tone { id, source_offset: 0x100 + 12 * u32::from(id), ctype: 0, key: 60, length: 0, pan_or_sweep: 0, word04: 0, word08: u32::from_le_bytes([255, 0, 255, 0]) };
    let song = |id: u16| Song { id, source_offset: 0x200 + 8 * u32::from(id), header_id: id, header_address: 0, player_index: u16::from(id == 2), opaque06: 0 };
    let header = |id: u16| Header { id, source_offset: 0, track_count: 1, opaque01: 0, priority: 1, reverb: 0, tone_bank_address: 0, track_addresses: vec![0] };
    let code = |id, code| Instruction { id, source_offset: 0, explicit: true, code };
    let track = |id: u16| Track { id, directory_header: id, track_index: 0, entry: u32::from(id) * 2 };
    Audio {
        directory: AudioDirectory {
            player_source_offset: 0,
            directory_source_offset: 0,
            players: vec![Player { id: 0, source_offset: 0, player_address: 0, tracks_address: 0, track_capacity: 2, opaque09: 0, priority_gate: 0 }],
            songs: (0..3).map(song).collect(),
            headers: (0..3).map(header).collect(),
            red_spring_sounds: None,
            timed_sounds: None,
        },
        tones: AudioTones {
            banks: vec![Bank { id: 0, source_address: ROM + 0x100, programs: vec![] }],
            tones: (0..2).map(tone).collect(),
            map_bytes: vec![],
            map_links: vec![],
            pcm_waves: vec![wave(0, LOOPED, vec![0, 10, 20, 30]), wave(1, 0, vec![1, 2, 3, 4])],
            cgb_waves: vec![],
            directory_aliases: vec![],
        },
        sequences: AudioSequences {
            tracks: (0..3).map(track).collect(),
            instructions: vec![
                code(0, Code::Wait { clock: 1 }),
                code(1, Code::Jump { target: 0 }),
                code(2, Code::Wait { clock: 1 }),
                code(3, Code::End),
                code(4, Code::Wait { clock: 1 }),
                code(5, Code::End),
            ],
            driver: DriverTables { clock_source_offset: 0, clocks: vec![], command_source_offset: 0, commands: vec![], extended_source_offset: 0, extended8_9: vec![] },
        },
    }
}
fn samples(id: usize, sound: Sound) -> Result<Vec<Segment>, Vec<String>> {
    audio().build(&Edits { samples: [(id, sound)].into(), ..Default::default() }, &mut Extension::default())
}
fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn samples_change_in_place_or_move() {
    let audio = audio();
    for id in 0..2 {
        assert_eq!(samples(id, audio.export_sample(id).unwrap()), Ok(vec![]));
    }
    let mut sound = audio.export_sample(0).unwrap();
    sound.channels[0][1] = -1.0;
    // An editor that drops the loop, but keeps the length.
    sound.repeat = None;
    let edited = samples(0, sound.clone()).unwrap();
    assert_eq!(edited.len(), 1);
    assert_eq!((edited[0].offset, &edited[0].bytes[16..]), (0x1000, &[0, 0x80, 20, 30, 20][..]));
    assert_eq!(edited[0].bytes[..12], audio.tones.pcm_waves[0].source_bytes()[..12]);

    sound.channels[0].extend([0.5; 4]);
    assert!(samples(0, sound.clone()).unwrap_err()[0].contains("repeats from sample 2"));
    sound.repeat = Some((4, 6));
    let moved = samples(0, sound).unwrap();
    assert_eq!((word(&moved[0].bytes, 8), word(&moved[0].bytes, 12), moved[0].bytes.len()), (4, 7, 16 + 8));
    assert_eq!((moved[1].offset, word(&moved[1].bytes, 0)), (0x104, ROM + moved[0].offset));
    // A new number stands alone until an instrument uses it.
    let new = samples(2, audio.export_sample(0).unwrap()).unwrap();
    assert_eq!((new.len(), word(&new[0].bytes, 12), &new[0].bytes[16..]), (1, 4, &[0, 10, 20, 30, 20][..]));
}

/// Play a recording as the game would, for some frames.
fn play(segments: &[Segment], song: u32, frames: usize) -> Vec<Vec<u8>> {
    let at = |address: u32| {
        let offset = address - ROM;
        let segment = segments.iter().find(|s| (s.offset..s.offset + s.bytes.len() as u32).contains(&offset)).unwrap();
        &segment.bytes[(offset - segment.offset) as usize..]
    };
    let header = at(word(at(ROM + 0x200 + 8 * song), 0));
    let bank = word(header, 4);
    (0..usize::from(header[0]))
        .map(|track| {
            let mut here = word(header, 8 + 4 * track);
            let (mut out, mut program, mut note) = (Vec::new(), 0, None);
            while out.len() < frames * FRAME {
                let code = at(here);
                here += match code[0] {
                    0xb1 => break,
                    0xb2 => {
                        here = word(code, 1);
                        continue;
                    }
                    0xbd => {
                        program = u32::from(code[1]);
                        2
                    }
                    0xcf => {
                        note = Some((word(at(bank + 12 * program), 4), 0));
                        3
                    }
                    0xce => {
                        note = None;
                        2
                    }
                    0x80..=0xb0 => {
                        let (wave, done) = note.as_mut().unwrap();
                        let length = WAITS[usize::from(code[0] - 0x80)] * FRAME;
                        out.extend(&at(*wave)[16 + *done..][..length]);
                        *done += length;
                        1
                    }
                    _ => 2,
                };
            }
            out
        })
        .collect()
}
fn tone(rate: u32, seconds: f64, pitch: f64) -> Vec<f32> {
    (0..(f64::from(rate) * seconds) as usize).map(|i| (i as f64 / f64::from(rate) * pitch * std::f64::consts::TAU).sin() as f32 * 0.5).collect()
}
fn record(song: usize, recording: Recording) -> Result<Vec<Segment>, Vec<String>> {
    audio().build(&Edits { recordings: [(song, recording)].into(), ..Default::default() }, &mut Extension::default())
}

#[test]
fn a_recording_repeats_without_a_gap() {
    // Ten seconds hold a whole number of waves, so the sound has no jump where it starts again.
    let main = Sound { rate: 44100, channels: vec![tone(44100, 10.0, 200.0)], repeat: None };
    let intro = Sound { rate: 44100, channels: vec![vec![0.0; 44100]], repeat: None };
    let built = record(0, Recording { intro: Some(intro), main: Some(main.clone()) }).unwrap();
    let out = &play(&built, 0, 60 * 25)[0];
    assert!(out.len() / FRAME >= 1500);
    let samples: Vec<i32> = out.iter().map(|b| i32::from(*b as i8)).collect();
    // The intro is silent. A wave of 200 Hz moves at most ten steps from one sample to the next.
    assert!(samples[..15000].iter().all(|s| *s == 0));
    assert!(samples.windows(2).all(|pair| (pair[0] - pair[1]).abs() <= 11));
    // A quiet recording uses the whole range, and the volume brings it back.
    assert!(samples.iter().max() >= Some(&125));
    let track = built.iter().find(|s| s.bytes.starts_with(&[0xbc])).unwrap();
    assert_eq!(track.bytes[..10], [0xbc, 0, 0xbb, 75, 0xba, 255, 0xbe, 64, 0xbf, 0]);

    let short = Sound { rate: 44100, channels: vec![vec![0.0; 1000]], repeat: None };
    assert!(record(0, Recording { intro: None, main: Some(short.clone()) }).unwrap_err()[0].contains("half a second"));
    assert!(record(0, Recording { intro: Some(short), main: None }).unwrap_err()[0].contains("missing"));
}

#[test]
fn other_recordings_end_and_equal_channels_become_one() {
    let sound = Sound { rate: 22050, channels: vec![tone(22050, 1.0, 300.0); 2], repeat: None };
    let recording = |sound: &Sound| Recording { intro: None, main: Some(sound.clone()) };
    let built = record(1, recording(&sound)).unwrap();
    let out = play(&built, 1, 1000);
    assert!(out[0].len() / FRAME == 60 && out[0] == out[1]);
    let size = |segments: &[Segment]| segments.iter().map(|s| s.bytes.len()).sum::<usize>();
    let one = size(&built);
    let mut sound = sound;
    sound.channels[1] = tone(22050, 1.0, 500.0);
    let built = record(2, recording(&sound)).unwrap();
    let out = play(&built, 2, 1000);
    assert!(out[0] != out[1] && size(&built) > one * 19 / 10);
    // Sounds of a battle keep their place among the others.
    let track = built.iter().find(|s| s.bytes.starts_with(&[0xbc])).unwrap();
    assert_eq!(track.bytes[4..10], [0xba, 0, 0xbe, track.bytes[7], 0xbf, 0]);
    assert!((64..67).contains(&track.bytes[7]));
}

#[test]
fn new_music_repeats() {
    let mut audio = audio();
    audio.sequences.tracks.retain(|track| track.directory_header != 1);
    let sound = Sound { rate: 22050, channels: vec![tone(22050, 1.0, 300.0)], repeat: None };
    let recordings = [(1, Recording { intro: None, main: Some(sound) })].into();
    let built = audio.build(&Edits { recordings, ..Default::default() }, &mut Extension::default()).unwrap();
    assert!(play(&built, 1, 1000)[0].len() / FRAME >= 900);
}

#[test]
fn new_rates_keep_low_sounds_and_drop_high_ones() {
    let level = |pitch| {
        let main = Sound { rate: 48000, channels: vec![tone(48000, 1.0, pitch)], repeat: None };
        let (channels, _) = mix(None, &main, false).unwrap();
        channels[0][2000..12000].iter().fold(0f32, |peak, s| peak.max(s.abs()))
    };
    assert!((level(1000.0) - 0.5).abs() < 0.01);
    assert!(level(10000.0) < 0.002);
}

#[test]
fn names_of_recordings_have_four_digits() {
    assert_eq!(song_place("audio/songs/0011.wav"), Some((11, false)));
    assert_eq!(song_place("audio/songs/0011_intro.wav"), Some((11, true)));
    assert_eq!(song_place("audio/songs/11.wav"), None);
}

#[test]
fn instruments_change_and_new_ones_play_new_samples() {
    let audio = audio();
    let original = audio.export_instruments().unwrap();
    assert_eq!(serde_json::to_string(&original["songs"]["0001"]).unwrap(), r#"{"sample":1,"attack":255,"decay":0,"sustain":255,"release":0}"#);
    let build = |text: &str, samples: Samples| {
        let instruments: Instruments = [("songs".to_string(), serde_json::from_str(text).unwrap())].into();
        audio.build(&Edits { samples, instruments, ..Default::default() }, &mut Extension::default())
    };
    assert_eq!(build(&serde_json::to_string(&original["songs"]).unwrap(), Samples::new()), Ok(vec![]));

    // One field, a moved sample and a new number.
    let new = Sound { rate: 8000, channels: vec![vec![0.5; 10]], repeat: None };
    let built = build(r#"{"0000":{"release":9},"0003":{"sample":7,"fixed_pitch":true}}"#, [(1, new.clone()), (7, new)].into()).unwrap();
    let at = |offset| &built.iter().find(|s| s.offset == offset).unwrap().bytes;
    let places: Vec<_> = built[..2].iter().map(|s| (ROM + s.offset).to_le_bytes()).collect();
    assert_eq!(at(0x100)[..], [&[0, 60, 0, 0][..], &(ROM + 0x1000).to_le_bytes(), &[255, 0, 255, 9]].concat());
    assert_eq!(at(0x10c + 4)[..], places[0]);
    assert_eq!(at(0x100 + 36)[..], [&[8, 60, 0, 0][..], &places[1], &[255, 0, 255, 0]].concat());

    // Simple waves, and an instrument made of others.
    let wave = (0..32).map(|i| (i % 16).to_string()).collect::<Vec<_>>().join(",");
    let text = format!(r#"{{"0000":{{"square":"50%","attack":2}},"0004":{{"wave":[{wave}]}},"0005":{{"noise":"buzz"}},"0006":{{"notes":[{{"from":20,"to":40,"instrument":1}},{{"from":50,"to":60,"instrument":4}}]}}}}"#);
    let built = build(&text, Samples::new()).unwrap();
    let at = |offset| &built.iter().find(|s| s.offset == offset).unwrap().bytes;
    assert_eq!(at(0x100)[..], [1, 60, 0, 0, 2, 0, 0, 0, 2, 0, 15, 0]);
    assert_eq!(at(0x100 + 60)[..], [4, 60, 0, 0, 1, 0, 0, 0, 0, 0, 15, 0]);
    let split = at(0x100 + 72);
    assert_eq!((split[0], word(split, 4)), (0x40, ROM + 0x100));
    let keys = at(word(split, 8) - ROM);
    assert_eq!((keys.len(), [0, 20, 44, 46, 60, 127].map(|key| keys[key])), (128, [1, 1, 1, 4, 4, 4]));

    let error = |text: &str| build(text, Samples::new()).unwrap_err().join("; ");
    assert!(error(r#"{"0000":{"sample":1,"square":"25%"}}"#).contains("needs only one of"));
    assert!(error(r#"{"0009":{"attack":1}}"#).contains("0009: a new instrument needs one of"));
    assert!(error(r#"{"0000":{"sample":9}}"#).contains("no sample 0009"));
    assert!(error(r#"{"0000":{"square":"25%","attack":8}}"#).contains("attack is 8; expected 0 to 7"));
    assert!(error(r#"{"0000":{"wave":[1]}}"#).contains("32 steps"));
    assert!(error(r#"{"0000":{"notes":[{"from":9,"to":5,"instrument":1}]}}"#).contains("parts in order"));
    assert!(error(r#"{"0000":{"notes":[{"from":1,"to":5,"instrument":0}]}}"#).contains("itself made of others"));
    assert!(error(r#"{"0200":{"sample":1}}"#).contains("expected 0000 to 0127"));
}
