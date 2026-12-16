//! The notes of the songs as MIDI files. Format: docs/asset_pack.md.
use super::audio_directory::{AudioDirectory, Header};
use super::audio_sequences::{AudioSequences, Code};
use super::instrument_assets::Ranges;
use crate::asset_pack::{Extension, Segment};
use std::collections::{BTreeMap, HashMap};

const ROM: u32 = 0x0800_0000;
/// Ticks of the game in a quarter note.
const BEAT: u32 = 24;
/// Microseconds of a quarter note, times the tempo of the game. The game counts two beats in a minute for each step.
const TEMPO: u32 = 30_000_000;
/// Lengths a wait or a note can have, in ticks. The game holds the same list.
pub(super) const WAITS: [usize; 49] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 28, 30, 32, 36, 40,
    42, 44, 48, 52, 54, 56, 60, 64, 66, 68, 72, 76, 78, 80, 84, 88, 90, 92, 96,
];
/// A note can be this much longer than one of the lengths.
const EXTRA: usize = 3;

const END: u8 = 0xb1;
const JUMP: u8 = 0xb2;
const SET_TEMPO: u8 = 0xbb;
const TRANSPOSE: u8 = 0xbc;
const PROGRAM: u8 = 0xbd;
const VOLUME: u8 = 0xbe;
const BEND: u8 = 0xc0;
const BEND_RANGE: u8 = 0xc1;
const END_TIE: u8 = 0xce;
const TIE: u8 = 0xcf;
/// MIDI controller, command of the game, and the value that a track starts with.
const CONTROLS: [(u8, u8, u8); 8] = [
    (1, 0xc4, 0),
    (7, VOLUME, 100),
    (10, 0xbf, 64),
    (21, 0xc2, 22),
    (22, 0xc5, 0),
    (24, 0xc8, 64),
    (26, 0xc3, 0),
    (33, 0xba, 0),
];
const EXPRESSION: u8 = 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Note {
    pub at: u32,
    pub key: u8,
    pub velocity: u8,
    pub length: u32,
}
/// What one channel plays.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    /// Tick, command of the game and value.
    pub controls: Vec<(u32, u8, u8)>,
    pub notes: Vec<Note>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Song {
    /// First tick of the part that repeats, when the file says it. It ends with the song.
    pub repeat: Option<u32>,
    pub length: u32,
    pub tempo: Vec<(u32, u8)>,
    pub parts: BTreeMap<u8, Part>,
}
/// Song number to its notes.
pub type Songs = BTreeMap<usize, Song>;

impl Song {
    fn tidy(mut self) -> Self {
        let end = if self.repeat.is_some() { self.length } else { u32::MAX };
        self.tempo.retain(|(at, _)| *at < end);
        self.tempo.sort_by_key(|(at, _)| *at);
        for part in self.parts.values_mut() {
            part.controls.retain(|(at, ..)| *at < end);
            part.controls.sort_by_key(|(at, ..)| *at);
            part.notes.retain(|note| note.at < end);
            part.notes.sort();
        }
        self.parts.retain(|_, part| !part.notes.is_empty());
        self
    }

    pub fn to_midi(&self) -> Vec<u8> {
        let mut first = vec![];
        for (at, tempo) in &self.tempo {
            let time = (TEMPO + u32::from(*tempo) / 2) / u32::from(*tempo);
            first.push((*at, 0, [&[0xff, 0x51, 3][..], &time.to_be_bytes()[1..]].concat()));
        }
        if let Some(start) = self.repeat {
            first.push((start, 0, b"\xff\x06\x01[".to_vec()));
            first.push((self.length, 0, b"\xff\x06\x01]".to_vec()));
        }
        let mut chunks = vec![chunk(first, self.length)];
        for (channel, part) in &self.parts {
            let name = format!("Part {}", channel + 1);
            let mut events = vec![(0, 0, [&[0xff, 3, name.len() as u8][..], name.as_bytes()].concat())];
            for (at, command, value) in &part.controls {
                let control = |number: u8, value: u8| vec![0xb0 | channel, number, value];
                let bytes = match *command {
                    PROGRAM => vec![0xc0 | channel, *value],
                    BEND => vec![0xe0 | channel, 0, *value],
                    // The standard way to set the range of the pitch wheel.
                    BEND_RANGE => {
                        events.push((*at, 2, control(101, 0)));
                        events.push((*at, 2, control(100, 0)));
                        control(6, *value)
                    }
                    command => control(CONTROLS.iter().find(|c| c.1 == command).unwrap().0, *value),
                };
                events.push((*at, 2, bytes));
            }
            for note in &part.notes {
                events.push((note.at, 3, vec![0x90 | channel, note.key, note.velocity]));
                events.push((note.at + note.length, 1, vec![0x80 | channel, note.key, 0]));
            }
            chunks.push(chunk(events, self.length));
        }
        let mut file = b"MThd\0\0\0\x06\0\x01".to_vec();
        file.extend((chunks.len() as u16).to_be_bytes());
        file.extend((BEAT as u16).to_be_bytes());
        file.extend(chunks.concat());
        file
    }

    pub fn from_midi(bytes: &[u8]) -> Result<Self, String> {
        let mut file = Reader(bytes);
        if file.take(4)? != b"MThd" {
            return Err("not a MIDI file".into());
        }
        let size = file.number(4)?;
        let mut header = Reader(file.take(size)?);
        let (format, count, division) = (header.number(2)?, header.number(2)?, header.number(2)? as u32);
        if format > 1 {
            return Err("holds separate songs; save it as type 0 or 1".into());
        }
        if division == 0 || division & 0x8000 != 0 {
            return Err("counts time in film frames; save it with ticks for each quarter note".into());
        }
        let tick = |at: u64| u32::try_from((at * u64::from(BEAT) + u64::from(division) / 2) / u64::from(division)).map_err(|_| "too long");
        let mut events = Vec::new();
        let mut tracks = 0;
        while tracks < count {
            let kind = file.take(4).map_err(|_| "a track is missing")?;
            let size = file.number(4)?;
            let data = file.take(size)?;
            // Other chunks are notes of an editor.
            if kind == b"MTrk" {
                read_track(data, &mut events, &mut Vec::new())?;
                tracks += 1;
            }
        }
        // Tracks of one channel play together.
        events.sort_by_key(|(at, _)| *at);
        let mut song = Song::default();
        let mut end = None;
        let mut states: BTreeMap<u8, State> = BTreeMap::new();
        for (time, event) in events {
            let at = tick(time)?;
            song.length = song.length.max(at);
            match event {
                Event::End => {}
                Event::Tempo(time) => {
                    let tempo = (TEMPO + time / 2).checked_div(time).unwrap_or(0);
                    let beats = 60_000_000 / time.max(1);
                    let tempo = u8::try_from(tempo).ok().filter(|t| *t > 0).ok_or(format!("{beats} beats in a minute; expected 2 to 510"))?;
                    song.tempo.push((at, tempo));
                }
                Event::Marker(true) => song.repeat = song.repeat.or(Some(at)),
                Event::Marker(false) => end = end.or(Some(at)),
                Event::Channel(status, a, b) => {
                    let channel = status & 15;
                    let part = song.parts.entry(channel).or_default();
                    let state = states.entry(channel).or_default();
                    match status & 0xf0 {
                        0x90 if b > 0 => {
                            state.playing.push((a, part.notes.len()));
                            part.notes.push(Note { at, key: a, velocity: b, length: 0 });
                        }
                        // The first of two equal notes ends first.
                        0x80 | 0x90 => {
                            if let Some(place) = state.playing.iter().position(|(key, _)| *key == a) {
                                let note = &mut part.notes[state.playing.remove(place).1];
                                note.length = (at - note.at).max(1);
                            }
                        }
                        0xb0 => state.control(at, a, b, part),
                        0xc0 => part.controls.push((at, PROGRAM, a)),
                        0xe0 => part.controls.push((at, BEND, b)),
                        _ => {}
                    }
                }
            }
        }
        for (channel, state) in states {
            let part = song.parts.get_mut(&channel).unwrap();
            for (_, note) in state.playing {
                part.notes[note].length = (song.length - part.notes[note].at).max(1);
            }
        }
        if let Some(end) = end {
            let start = song.repeat.unwrap_or(0);
            if end <= start {
                return Err("the mark ] comes before [".into());
            }
            (song.repeat, song.length) = (Some(start), end);
        }
        if song.repeat.is_some_and(|start| start >= song.length) {
            return Err("nothing follows the mark [".into());
        }
        Ok(song.tidy())
    }

    /// Commands of the game for one channel, and the place to jump back to.
    fn track(&self, part: &Part, with_tempo: bool) -> (Vec<u8>, Option<usize>) {
        let mut controls = part.controls.clone();
        // The game starts a track silent.
        for (command, value) in [(PROGRAM, 0), (VOLUME, 100)] {
            if !controls.iter().any(|(at, c, _)| *at == 0 && *c == command) {
                controls.insert(0, (0, command, value));
            }
        }
        if with_tempo {
            if self.tempo.first().is_none_or(|(at, _)| *at > 0) {
                controls.push((0, SET_TEMPO, 60));
            }
            controls.extend(self.tempo.iter().map(|(at, value)| (*at, SET_TEMPO, *value)));
        }
        controls.sort_by_key(|(at, ..)| *at);

        // What happens at each tick: the end of long notes, then controls, then new notes.
        let mut steps: BTreeMap<u32, [Vec<u8>; 3]> = BTreeMap::new();
        let last = if self.repeat.is_some() { self.length } else { u32::MAX };
        if let Some(start) = self.repeat {
            // The song starts again as it was the first time.
            let value = |command: u8, before: u32| controls.iter().rev().find(|(at, c, _)| *c == command && *at < before).map(|(.., value)| *value);
            let mut commands: Vec<u8> = controls.iter().map(|(_, command, _)| *command).collect();
            commands.sort();
            commands.dedup();
            let again = &mut steps.entry(start).or_default()[1];
            for command in commands {
                let first = value(command, start).or_else(|| match command {
                    BEND => Some(64),
                    BEND_RANGE => Some(2),
                    _ => CONTROLS.iter().find(|c| c.1 == command).map(|c| c.2),
                });
                if let Some(first) = first.filter(|first| value(command, u32::MAX) != Some(*first)) {
                    again.extend([command, first]);
                }
            }
        }
        for (at, command, value) in &controls {
            steps.entry(*at).or_default()[1].extend([*command, *value]);
        }
        for note in &part.notes {
            let play = &mut steps.entry(note.at).or_default()[2];
            let length = note.length as usize;
            let clock = WAITS.iter().rposition(|wait| *wait <= length).unwrap();
            let extra = length - WAITS[clock];
            if extra <= EXTRA {
                play.extend([TIE + clock as u8, note.key, note.velocity]);
                play.extend((extra > 0).then_some(extra as u8));
            } else {
                play.extend([TIE, note.key, note.velocity]);
                steps.entry((note.at + note.length).min(last)).or_default()[0].extend([END_TIE, note.key]);
            }
        }
        steps.entry(self.length).or_default();

        let (mut bytes, mut now, mut back) = (Vec::new(), 0, None);
        for (at, step) in steps {
            while now < at {
                let wait = WAITS.iter().rposition(|wait| *wait <= (at - now) as usize).unwrap();
                bytes.push(0x80 + wait as u8);
                now += WAITS[wait] as u32;
            }
            if self.repeat == Some(at) {
                back = Some(bytes.len());
            }
            bytes.extend(step.concat());
        }
        if back.is_some() {
            bytes.extend([JUMP, 0, 0, 0, 0]);
        } else {
            bytes.push(END);
        }
        (bytes, back)
    }

    /// Add the song to the extension. Returns its address.
    pub(super) fn add(&self, header: &Header, extension: &mut Extension, segments: &mut Vec<Segment>) -> Result<u32, String> {
        let mut tracks = Vec::new();
        for (number, part) in self.parts.values().enumerate() {
            let (bytes, back) = self.track(part, number == 0);
            let end = bytes.len();
            let place = ROM + extension.add(segments, bytes)?;
            if let Some(back) = back {
                segments.last_mut().unwrap().bytes[end - 4..].copy_from_slice(&(place + back as u32).to_le_bytes());
            }
            tracks.push(place);
        }
        let mut bytes = vec![tracks.len() as u8, 0, header.priority, header.reverb];
        bytes.extend(header.tone_bank_address.to_le_bytes());
        bytes.extend(tracks.iter().flat_map(|track| track.to_le_bytes()));
        Ok(ROM + extension.add(segments, bytes)?)
    }

    /// Every instrument must exist and know the notes.
    pub(super) fn check(&self, instruments: &Ranges, capacity: usize) -> Result<(), String> {
        if self.parts.is_empty() {
            return Err("there are no notes".into());
        }
        if self.parts.len() > capacity {
            return Err(format!("{} channels with notes; this song can have {capacity}", self.parts.len()));
        }
        for (channel, part) in &self.parts {
            let channel = channel + 1;
            if let Some((.., value)) = part.controls.iter().find(|(_, command, value)| *command == 0xc5 && *value > 2) {
                return Err(format!("channel {channel}: controller 22 is {value}; expected 0 to 2"));
            }
            let mut controls = part.controls.iter().filter(|(_, command, _)| *command == PROGRAM).peekable();
            let mut program = 0;
            for note in &part.notes {
                while let Some((.., value)) = controls.next_if(|(at, ..)| *at <= note.at) {
                    program = *value;
                }
                let place = || format!("channel {channel}, beat {}", note.at / BEAT + 1);
                let Some((low, high)) = instruments.get(&program) else {
                    let known: Vec<_> = instruments.keys().map(u8::to_string).collect();
                    return Err(format!("{}: no instrument {program}; there are {}", place(), known.join(", ")));
                };
                if !(low..=high).contains(&&note.key) {
                    return Err(format!("{}: instrument {program} plays notes {low} to {high}, not {}", place(), note.key));
                }
            }
        }
        Ok(())
    }
}

/// The notes of an original song. None for sounds, and for songs whose parts do not repeat together.
pub fn read(directory: &AudioDirectory, sequences: &AudioSequences, id: usize) -> Option<Song> {
    let song = directory.songs.get(id)?;
    if song.player_index != 0 {
        return None;
    }
    let mut result = Song::default();
    let mut times = Vec::new();
    for track in sequences.tracks.iter().filter(|track| track.directory_header == song.header_id) {
        let (part, time) = read_part(sequences, track.entry, &mut result.tempo)?;
        // One part of song 38 has no instrument, so the game plays nothing.
        if part.controls.iter().any(|(_, command, _)| *command == PROGRAM) {
            result.parts.insert(track.track_index, part);
        }
        times.push(time);
    }
    let (length, repeat) = *times.first()?;
    if times.iter().any(|time| *time != (length, repeat)) {
        return None;
    }
    (result.length, result.repeat) = (length, repeat);
    Some(result.tidy())
}

type Time = (u32, Option<u32>);
fn read_part(sequences: &AudioSequences, entry: u32, tempo: &mut Vec<(u32, u8)>) -> Option<(Part, Time)> {
    let mut part = Part::default();
    let (mut here, mut at, mut stack) = (entry, 0, Vec::new());
    let (mut last_key, mut last_velocity) = (0, 0);
    let mut seen = HashMap::new();
    let clock = |clock: u8| WAITS.get(usize::from(clock)).map(|wait| *wait as u32);
    loop {
        let instruction = sequences.instruction(here)?;
        seen.entry((here, stack.clone())).or_insert(at);
        let next = here + 1;
        here = next;
        match instruction.code {
            Code::Wait { clock: wait } => at += clock(wait)?,
            Code::End => return Some((part, (at, None))),
            Code::Jump { target } => {
                if let Some(start) = seen.get(&(target, stack.clone())) {
                    return Some((part, (at, Some(*start))));
                }
                here = target;
            }
            Code::Pattern { target } => {
                if stack.len() == 3 {
                    return None;
                }
                stack.push(next);
                here = target;
            }
            Code::Return => here = stack.pop().unwrap_or(next),
            Code::Parameter { command: SET_TEMPO, value } => tempo.push((at, value)),
            Code::Parameter { command: TRANSPOSE, value: 0 } => {}
            Code::Parameter { command, value } => {
                let known = [PROGRAM, BEND, BEND_RANGE].contains(&command) || CONTROLS.iter().any(|c| c.1 == command);
                if !known || value > 127 {
                    return None;
                }
                part.controls.push((at, command, value));
            }
            Code::Extended { .. } => return None,
            Code::Note { clock: length, key, velocity, extension } => {
                last_key = key.unwrap_or(last_key);
                last_velocity = velocity.unwrap_or(last_velocity);
                // Zero until the note ends.
                let length = clock(length)? + u32::from(extension.unwrap_or(0));
                part.notes.push(Note { at, key: last_key, velocity: last_velocity, length });
            }
            Code::EndTie { key } => {
                last_key = key.unwrap_or(last_key);
                let note = part.notes.iter_mut().find(|note| note.length == 0 && note.key == last_key)?;
                note.length = at - note.at;
            }
        }
    }
}

enum Event {
    Channel(u8, u8, u8),
    Tempo(u32),
    /// Start or end of the part that repeats.
    Marker(bool),
    End,
}
#[derive(Default)]
struct State {
    /// Key and place in the list of notes.
    playing: Vec<(u8, usize)>,
    /// Number of the setting that controller 6 changes.
    setting: [Option<u8>; 2],
    volume: Option<u8>,
    expression: Option<u8>,
}
impl State {
    fn control(&mut self, at: u32, number: u8, value: u8, part: &mut Part) {
        match number {
            101 => self.setting[0] = Some(value),
            100 => self.setting[1] = Some(value),
            // These choose settings of another kind.
            98 | 99 => self.setting = [None; 2],
            6 if self.setting == [Some(0); 2] => part.controls.push((at, BEND_RANGE, value)),
            20 => part.controls.push((at, BEND_RANGE, value)),
            7 | EXPRESSION => {
                *(if number == 7 { &mut self.volume } else { &mut self.expression }) = Some(value);
                let (volume, expression) = (u32::from(self.volume.unwrap_or(100)), u32::from(self.expression.unwrap_or(127)));
                part.controls.push((at, VOLUME, ((volume * expression + 63) / 127) as u8));
            }
            _ => part.controls.extend(CONTROLS.iter().find(|c| c.0 == number).map(|c| (at, c.1, value))),
        }
    }
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        let (taken, rest) = self.0.split_at_checked(count).ok_or("the file is cut short")?;
        self.0 = rest;
        Ok(taken)
    }
    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn number(&mut self, bytes: usize) -> Result<usize, String> {
        Ok(self.take(bytes)?.iter().fold(0, |number, byte| number << 8 | usize::from(*byte)))
    }
    fn variable(&mut self) -> Result<usize, String> {
        let mut number = 0;
        for _ in 0..4 {
            let byte = self.byte()?;
            number = number << 7 | usize::from(byte & 127);
            if byte < 128 {
                return Ok(number);
            }
        }
        Err("a length is damaged".into())
    }
}

/// The same MIDI file with other instruments. One that cannot be read stays as it is.
pub fn change_programs(bytes: &[u8], numbers: &BTreeMap<u8, u8>) -> Vec<u8> {
    let mut changed = bytes.to_vec();
    let mut file = Reader(bytes);
    let mut chunk = || Ok::<_, String>((file.take(4)?, file.number(4)?)).and_then(|(kind, size)| Ok((kind, bytes.len() - file.0.len(), file.take(size)?)));
    while let Ok((kind, start, data)) = chunk() {
        let mut places = Vec::new();
        if kind == b"MTrk" && read_track(data, &mut Vec::new(), &mut places).is_ok() {
            for place in places {
                let program = &mut changed[start + place];
                *program = numbers.get(program).copied().unwrap_or(*program);
            }
        }
    }
    changed
}

/// Add the events of a track, and the places of its program numbers.
fn read_track(data: &[u8], events: &mut Vec<(u64, Event)>, programs: &mut Vec<usize>) -> Result<(), String> {
    let size = data.len();
    let mut data = Reader(data);
    let (mut at, mut running) = (0, 0);
    while !data.0.is_empty() {
        at += data.variable()? as u64;
        let first = data.0.first().copied().ok_or("the file is cut short")?;
        let status = if first >= 128 { data.byte()? } else { running };
        match status {
            0xff => {
                let kind = data.byte()?;
                let size = data.variable()?;
                let text = data.take(size)?;
                match kind {
                    0x2f => {
                        events.push((at, Event::End));
                        return Ok(());
                    }
                    0x51 if text.len() == 3 => events.push((at, Event::Tempo(Reader(text).number(3)? as u32))),
                    // Text, lyric, marker or cue, as the editor likes.
                    1 | 5..=7 => match text.trim_ascii() {
                        b"[" | b"loopStart" => events.push((at, Event::Marker(true))),
                        b"]" | b"loopEnd" => events.push((at, Event::Marker(false))),
                        _ => {}
                    },
                    _ => {}
                }
            }
            0xf0 | 0xf7 => {
                let size = data.variable()?;
                data.take(size)?;
            }
            0x80..=0xef => {
                running = status;
                let a = data.byte()?;
                if status & 0xf0 == 0xc0 {
                    programs.push(size - data.0.len() - 1);
                }
                let b = if matches!(status & 0xf0, 0xc0 | 0xd0) { 0 } else { data.byte()? };
                if a | b > 127 {
                    return Err("a note or a controller is damaged".into());
                }
                events.push((at, Event::Channel(status, a, b)));
            }
            _ => return Err("a track is damaged".into()),
        }
    }
    Ok(())
}

/// A track from its tick, rank inside the tick, and bytes.
fn chunk(mut events: Vec<(u32, u8, Vec<u8>)>, length: u32) -> Vec<u8> {
    events.sort_by_key(|(at, rank, _)| (*at, *rank));
    let end = events.last().map_or(length, |(at, ..)| length.max(*at));
    events.push((end, 4, vec![0xff, 0x2f, 0]));
    let (mut data, mut now) = (Vec::new(), 0);
    for (at, _, bytes) in events {
        let wait = at - now;
        now = at;
        data.extend((1..4).rev().filter(|n| wait >> (7 * n) > 0).map(|n| (wait >> (7 * n)) as u8 | 128));
        data.push(wait as u8 & 127);
        data.extend(bytes);
    }
    [&b"MTrk"[..], &(data.len() as u32).to_be_bytes(), &data].concat()
}

#[cfg(test)]
#[path = "song_assets_tests.rs"]
mod tests;
