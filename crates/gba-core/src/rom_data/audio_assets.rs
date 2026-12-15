//! Sounds in editable form: the samples of the instruments, the notes of the songs, and recordings
//! that take the place of songs. Format: docs/asset_pack.md.
use super::audio_directory::AudioDirectory;
use super::audio_sequences::{AudioSequences, Code};
use super::audio_tones::{AudioTones, PcmWave};
use super::instrument_assets::{self, Instruments, Set};
use super::song_assets::{self, Song, Songs, WAITS};
use super::soundfont;
use crate::asset_pack::{Extension, Segment};
use std::collections::BTreeMap;

pub const SAMPLES_FOLDER: &str = "audio/samples";
pub const SONGS_FOLDER: &str = "audio/songs";
const ROM: u32 = 0x0800_0000;
/// The game mixes this many samples for each frame, so a sound can only start at their multiples.
const FRAME: usize = 264;
/// Samples in a second, from the length of a frame.
const RATE: f64 = FRAME as f64 * 16_777_216.0 / 280_896.0;
/// A recording is cut into notes of at least this many frames. The game forgets the notes that
/// play when it stops the music, and the next one is where the music comes back.
const NOTE_FRAMES: usize = 240;
/// Instruments in a bank.
const PROGRAMS: usize = 128;
/// Frames written after the end of a note, which the next one replaces in time.
const MARGIN: usize = 1;
const LOOPED: u16 = 0x4000;

/// A sound as its file holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    /// Samples in a second.
    pub rate: u32,
    /// Values from -1 to 1. One list for each channel, all with the same length.
    pub channels: Vec<Vec<f32>>,
    /// First and last sample of the part that repeats.
    pub repeat: Option<(usize, usize)>,
}
impl Sound {
    pub fn len(&self) -> usize {
        self.channels.first().map_or(0, Vec::len)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn mono(&self) -> Vec<f32> {
        let count = self.channels.len() as f32;
        (0..self.len()).map(|i| self.channels.iter().map(|c| c[i]).sum::<f32>() / count).collect()
    }
    fn check(&self) -> Result<(), String> {
        let length = self.len();
        if !(1..=2).contains(&self.channels.len()) || self.channels.iter().any(|c| c.len() != length) {
            return Err("expected one or two channels".into());
        }
        if length < 2 {
            return Err("the sound is empty".into());
        }
        if !(1000..=192_000).contains(&self.rate) {
            return Err(format!("{} samples in a second; expected 1000 to 192000", self.rate));
        }
        match self.repeat {
            Some((first, last)) if first >= last || last >= length => Err("the part that repeats is outside the sound".into()),
            _ => Ok(()),
        }
    }
}

/// Songs below this number are music, the others sounds.
pub const MUSIC: usize = 100;

/// Sample number to its new sound.
pub type Samples = BTreeMap<usize, Sound>;
/// A recording, and what plays once before it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording {
    pub intro: Option<Sound>,
    pub main: Option<Sound>,
}
/// Song number to its recording.
pub type Recordings = BTreeMap<usize, Recording>;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edits {
    pub samples: Samples,
    pub instruments: Instruments,
    pub songs: Songs,
    pub recordings: Recordings,
}
impl Edits {
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty() && self.instruments.is_empty() && self.songs.is_empty() && self.recordings.is_empty()
    }
}

pub fn sample_name(id: usize) -> String {
    format!("{SAMPLES_FOLDER}/{id:04}.wav")
}
/// Every instrument for a music editor. The build does not read it.
pub const SOUNDFONT_FILE: &str = "audio/instruments.sf2";
pub const INSTRUMENTS_FILE: &str = "data/instruments.json";
pub fn notes_name(id: usize) -> String {
    format!("{SONGS_FOLDER}/{id:04}.mid")
}
/// Song number of a recording, and whether it is the part before.
pub fn song_place(name: &str) -> Option<(usize, bool)> {
    let stem = name.strip_prefix(SONGS_FOLDER)?.strip_prefix('/')?.strip_suffix(".wav")?;
    let (digits, intro) = stem.strip_suffix("_intro").map_or((stem, false), |digits| (digits, true));
    let id = digits.parse().ok().filter(|id| format!("{id:04}") == digits)?;
    Some((id, intro))
}

fn byte(value: f32) -> u8 {
    (value * 128.0).round().clamp(-128.0, 127.0) as i8 as u8
}
fn wave(flags: u16, frequency: u32, loop_start: usize, length: usize, samples: impl Iterator<Item = u8>) -> Vec<u8> {
    let mut bytes = vec![0, 0];
    bytes.extend(flags.to_le_bytes());
    for word in [frequency, loop_start as u32, length as u32] {
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend(samples);
    bytes
}

pub struct Audio {
    directory: AudioDirectory,
    tones: AudioTones,
    sequences: AudioSequences,
}
impl Audio {
    pub fn new(directory: AudioDirectory, tones: AudioTones, sequences: AudioSequences) -> Result<Self, String> {
        directory.validate()?;
        tones.validate()?;
        // The game must know the waits that recordings use.
        if sequences.driver.clocks.iter().map(|clock| usize::from(*clock)).ne(WAITS) {
            return Err("unexpected music clocks".into());
        }
        Ok(Self { directory, tones, sequences })
    }
    pub fn sample_count(&self) -> usize {
        self.tones.pcm_waves.len()
    }
    /// Songs that can be exported as notes.
    pub fn song_ids(&self) -> Vec<usize> {
        (0..self.directory.songs.len()).filter(|id| self.export_song(*id).is_some()).collect()
    }
    pub fn export_song(&self, id: usize) -> Option<Song> {
        song_assets::read(&self.directory, &self.sequences, id)
    }
    pub fn export_instruments(&self) -> Result<Instruments, String> {
        let name = |(id, instrument)| (format!("{id:04}"), instrument);
        Ok(self.sets()?.into_iter().map(|set| (set.name.to_string(), set.instruments.into_iter().map(name).collect())).collect())
    }
    pub fn soundfont(&self) -> Result<Vec<u8>, String> {
        Ok(soundfont::write(&self.sets()?, |id| self.export_sample(id)))
    }
    fn sets(&self) -> Result<Vec<Set>, String> {
        instrument_assets::read(&self.tones)
    }
    pub fn export_sample(&self, id: usize) -> Option<Sound> {
        let wave = self.tones.pcm_waves.get(id)?;
        Some(Sound {
            rate: rate(wave),
            channels: vec![wave.samples.iter().map(|s| f32::from(*s) / 128.0).collect()],
            repeat: (wave.flags & LOOPED != 0).then(|| (wave.loop_start as usize, wave.samples.len() - 1)),
        })
    }
    /// True when a song repeats instead of ending. Music in a free number has no original to follow, and
    /// repeats like nearly all music of the game.
    fn repeats(&self, id: usize, header: u16) -> bool {
        if id < MUSIC && !self.sequences.tracks.iter().any(|track| track.directory_header == header) {
            return true;
        }
        self.sequences.tracks.iter().filter(|track| track.directory_header == header).any(|track| {
            let rest = self.sequences.instructions.iter().skip(track.entry as usize);
            rest.map(|i| &i.code).find(|code| matches!(code, Code::End | Code::Jump { .. })).is_some_and(|code| *code != Code::End)
        })
    }

    pub fn build(&self, edits: &Edits, extension: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        let mut moved = BTreeMap::new();
        for (id, sound) in &edits.samples {
            match self.build_sample(*id, sound, extension, &mut segments) {
                Ok(place) => moved.extend(place.map(|place| (*id, place))),
                Err(error) => errors.push(format!("{}: {error}", sample_name(*id))),
            }
        }
        let mut sets = self.sets().map_err(|error| vec![error])?;
        let mut places: BTreeMap<_, _> = self.tones.pcm_waves.iter().enumerate().map(|(id, wave)| (id, ROM + wave.source_offset)).collect();
        places.extend(&moved);
        for name in edits.instruments.keys().filter(|name| sets.iter().all(|set| set.name != **name)) {
            errors.push(format!("{INSTRUMENTS_FILE}: no set {name:?}; there are {}", sets.iter().map(|set| set.name).collect::<Vec<_>>().join(", ")));
        }
        for set in &mut sets {
            let problems = set.build(edits.instruments.get(set.name), &places, &moved, (&mut *extension, &mut segments));
            errors.extend(problems.into_iter().map(|error| format!("{INSTRUMENTS_FILE}: {} {error}", set.name)));
        }
        for (id, song) in &edits.songs {
            // As the file would be read, so that an unchanged one changes nothing.
            let original = self.export_song(*id).and_then(|original| Song::from_midi(&original.to_midi()).ok());
            if original.as_ref() == Some(song) {
                continue;
            }
            let built = match edits.recordings.contains_key(id) {
                true => Err("there is also a recording of this song; keep one of the two".into()),
                false => self.build_song(*id, song, &sets, extension, &mut segments),
            };
            if let Err(error) = built {
                errors.push(format!("{}: {error}", notes_name(*id)));
            }
        }
        for (id, recording) in &edits.recordings {
            if let Err(error) = self.build_recording(*id, recording, extension, &mut segments) {
                errors.push(format!("{SONGS_FOLDER}/{id:04}.wav: {error}"));
            }
        }
        if errors.is_empty() { Ok(segments) } else { Err(errors) }
    }

    /// Returns the address of the sample if it is not the original one.
    fn build_sample(&self, id: usize, sound: &Sound, extension: &mut Extension, segments: &mut Vec<Segment>) -> Result<Option<u32>, String> {
        sound.check()?;
        let Some(original) = self.tones.pcm_waves.get(id) else {
            // A new number, for the instruments that a mod changes.
            let mut samples: Vec<u8> = sound.mono().into_iter().map(byte).collect();
            let (first, last) = sound.repeat.unwrap_or((0, samples.len() - 1));
            samples.truncate(last + 1);
            samples.push(samples[if sound.repeat.is_some() { first } else { last }]);
            let flags = if sound.repeat.is_some() { LOOPED } else { 0 };
            let bytes = wave(flags, sound.rate * 1024, first, last + 1, samples.into_iter());
            return Ok(Some(ROM + extension.add(segments, bytes)?));
        };
        let mut samples: Vec<u8> = sound.mono().into_iter().map(byte).collect();
        let looped = original.flags & LOOPED != 0;
        let start = match sound.repeat {
            Some((first, last)) => {
                samples.truncate(last + 1);
                Some(first)
            }
            // Many editors drop the loop.
            None if looped && samples.len() == original.samples.len() => Some(original.loop_start as usize),
            None if looped => {
                return Err(format!(
                    "the original repeats from sample {}, and this file does not say what to repeat; mark the loop in an editor that saves it, or keep the length of {} samples",
                    original.loop_start,
                    original.samples.len()
                ))
            }
            None => None,
        };
        let frequency = if sound.rate == rate(original) { original.frequency_word } else { sound.rate * 1024 };
        let flags = if start.is_some() { original.flags | LOOPED } else { original.flags & !LOOPED };
        let length = samples.len();
        // A sample that plays once keeps its unused loop start, so that an unchanged file changes nothing.
        let first = start.unwrap_or((original.loop_start as usize).min(length));
        // The game reads one sample more to smooth the last one.
        let after = match original.interpolation_endpoint {
            Some(after) if samples.iter().copied().eq(original.samples.iter().map(|s| *s as u8)) => after as u8,
            _ => samples[start.unwrap_or(length - 1)],
        };
        let room = original.source_bytes();
        let mut bytes = wave(flags, frequency, first, length, samples.into_iter().chain([after]));
        bytes[..2].copy_from_slice(&original.header_type.to_le_bytes());
        if bytes.starts_with(&room) {
            return Ok(None);
        }
        if bytes.len() <= room.len() {
            segments.push(Segment { offset: original.source_offset, bytes });
            return Ok(None);
        }
        Ok(Some(ROM + extension.add(segments, bytes)?))
    }

    fn build_song(&self, id: usize, song: &Song, sets: &[Set], extension: &mut Extension, segments: &mut Vec<Segment>) -> Result<(), String> {
        let place = self.directory.songs.get(id).ok_or("no such song")?;
        let header = |id| self.directory.header(id).filter(|header| !header.track_addresses.is_empty());
        // A free number gets the instruments and the echo of the first song.
        let header = header(place.header_id).or_else(|| header(self.directory.songs[0].header_id)).ok_or("no such song")?;
        let capacity = self.directory.players.get(usize::from(place.player_index)).ok_or("no such song")?.track_capacity;
        let set = sets.iter().find(|set| set.address == header.tone_bank_address).ok_or("no instruments")?;
        song.check(&set.ranges(), capacity.into())?;
        // Many editors drop the marks.
        let whole = song.repeat.is_none() && self.repeats(id, place.header_id);
        let song = Song { repeat: if whole { Some(0) } else { song.repeat }, ..song.clone() };
        let address = song.add(header, extension, segments)?;
        segments.push(Segment { offset: place.source_offset, bytes: address.to_le_bytes().to_vec() });
        Ok(())
    }

    fn build_recording(&self, id: usize, recording: &Recording, extension: &mut Extension, segments: &mut Vec<Segment>) -> Result<(), String> {
        let song = self.directory.songs.get(id).ok_or("no such song")?;
        let header = self.directory.header(song.header_id).ok_or("no such song")?;
        let main = recording.main.as_ref().ok_or("the part that plays after the intro is missing")?;
        for sound in recording.intro.iter().chain([main]) {
            sound.check()?;
        }
        let repeats = recording.intro.is_some() || self.repeats(id, header.id);
        let (channels, start) = mix(recording.intro.as_ref(), main, repeats)?;
        let frames = channels[0].len() / FRAME;

        // First frame of each note. The part that repeats starts with one.
        let parts = [Some(0..start.unwrap_or(frames)), start.map(|start| start..frames)];
        let notes = |length: usize| {
            parts.iter().flatten().flat_map(|part| part.clone().step_by(length).map(|at| at..part.end.min(at + length))).collect::<Vec<_>>()
        };
        let mut length = NOTE_FRAMES;
        while notes(length).len() * channels.len() > PROGRAMS {
            length += NOTE_FRAMES / 4;
        }
        let notes = notes(length);

        // Quiet recordings use the whole range of a sample, and the volume makes them quiet again.
        let peak = channels.iter().flatten().fold(0f32, |peak, s| peak.max(s.abs())).clamp(1.0 / 128.0, 1.0);
        let volume = (127.0 * peak).ceil();
        let gain = 127.0 / volume;

        let mut tones = Vec::new();
        for samples in &channels {
            for note in &notes {
                // What follows the last note is what plays next: the part that repeats, or silence.
                let after = (note.end..note.end + MARGIN).map(|frame| match start {
                    Some(start) if frame >= frames => Some(start + (frame - frames) % (frames - start)),
                    _ => (frame < frames).then_some(frame),
                });
                let frame = |frame: Option<usize>| {
                    (0..FRAME).map(move |i| frame.map_or(0, |frame| byte(samples[frame * FRAME + i] * gain)))
                };
                let data = note.clone().map(Some).chain(after).flat_map(frame).chain([0]);
                let length = (note.len() + MARGIN) * FRAME;
                let place = ROM + extension.add(segments, wave(0, RATE.round() as u32 * 1024, 0, length, data))?;
                // Played at the rate of the mixer, at once, and cut at once.
                tones.extend([8, 60, 0, 0]);
                tones.extend(place.to_le_bytes());
                tones.extend([255, 0, 255, 0]);
            }
        }
        let bank = ROM + extension.add(segments, tones)?;
        let mut tracks = Vec::new();
        // One track for each side, also when they play the same: a single one is quieter than the
        // music of the game. The game itself plays the average of the sides.
        for (side, pan) in [(0, 0), (1, 127)] {
            let channel = side.min(channels.len() - 1);
            // Music must not lose its only notes to the sounds of a battle.
            let priority = if song.player_index == 0 { 255 } else { 0 };
            // One tick for each frame.
            let mut bytes = vec![0xbc, 0, 0xbb, 75, 0xba, priority, 0xbe, volume as u8, 0xbf, pan];
            let mut back = None;
            for (number, note) in notes.iter().enumerate() {
                if start == Some(note.start) {
                    back = Some(bytes.len() as u32);
                }
                bytes.extend([0xbd, (channel * notes.len() + number) as u8, 0xcf, 60, 127]);
                let mut ticks = note.len();
                while ticks > 0 {
                    let wait = WAITS.iter().rposition(|wait| *wait <= ticks).unwrap();
                    bytes.push(0x80 + wait as u8);
                    ticks -= WAITS[wait];
                }
                bytes.extend([0xce, 60]);
            }
            let jump = back.map(|back| (bytes.len() + 1, back));
            match jump {
                Some(_) => bytes.extend([0xb2, 0, 0, 0, 0]),
                None => bytes.push(0xb1),
            }
            let place = ROM + extension.add(segments, bytes)?;
            if let Some((at, back)) = jump {
                segments.last_mut().unwrap().bytes[at..at + 4].copy_from_slice(&(place + back).to_le_bytes());
            }
            tracks.push(place);
        }
        // Music turns off the echo of the song before; other sounds leave it alone.
        let echo = if song.player_index == 0 { 0x80 } else { header.reverb };
        let mut bytes = vec![tracks.len() as u8, 0, header.priority, echo];
        bytes.extend(bank.to_le_bytes());
        bytes.extend(tracks.iter().flat_map(|track| track.to_le_bytes()));
        let place = ROM + extension.add(segments, bytes)?;
        segments.push(Segment { offset: song.source_offset, bytes: place.to_le_bytes().to_vec() });
        Ok(())
    }
}

fn rate(wave: &PcmWave) -> u32 {
    (f64::from(wave.frequency_word) / 1024.0).round() as u32
}

/// The whole recording at the rate of the game, in whole frames, and the frame where it starts again.
fn mix(intro: Option<&Sound>, main: &Sound, repeats: bool) -> Result<(Vec<Vec<f32>>, Option<usize>), String> {
    let before = intro.map_or(0, Sound::len);
    if intro.is_some_and(|intro| intro.rate != main.rate) {
        return Err("the intro has another sample rate".into());
    }
    let repeat = main.repeat.or(repeats.then(|| (0, main.len() - 1)));
    let end = before + repeat.map_or(main.len(), |(_, last)| last + 1);
    let start = repeat.map(|(first, _)| before + first);
    let count = intro.iter().map(|intro| intro.channels.len()).chain([main.channels.len()]).max().unwrap();
    let mut step = f64::from(main.rate) / RATE;
    // Whole frames: the part that repeats changes its speed a little, and silence fills the rest.
    let mut body = 0;
    if let Some(start) = start {
        let frames = ((end - start) as f64 / step / FRAME as f64).round().max(1.0);
        if (end - start) as f64 / step < (FRAME * 30) as f64 {
            return Err("the part that repeats is shorter than half a second".into());
        }
        step = (end - start) as f64 / (frames * FRAME as f64);
        body = frames as usize;
    }
    let first = (start.unwrap_or(end) as f64 / step).ceil() as usize;
    let first_frames = first.div_ceil(FRAME);
    // With a start, silence goes before, so that the start falls on a frame.
    let silence = if start.is_some() { (first_frames * FRAME) as f64 - start.unwrap() as f64 / step } else { 0.0 };
    let length = (first_frames + body) * FRAME;
    let filter = Filter::new(step);
    let mut channels: Vec<Vec<f32>> = (0..count)
        .map(|channel| {
            let part = |sound: &Sound, at: usize| sound.channels[channel.min(sound.channels.len() - 1)][at];
            let source = |at: isize| {
                let mut at = usize::try_from(at).ok()?;
                if at >= end {
                    at = start? + (at - end) % (end - start?);
                }
                Some(match intro {
                    Some(intro) if at < before => part(intro, at),
                    _ => part(main, at - before),
                })
            };
            (0..length).map(|i| filter.at((i as f64 - silence) * step, &source)).collect()
        })
        .collect();
    // Two equal channels would take twice the space.
    if count == 2 && channels[0].iter().zip(&channels[1]).all(|(a, b)| (a - b).abs() < 1.0 / 512.0) {
        channels.pop();
    }
    Ok((channels, start.map(|_| first_frames)))
}

/// Changes the rate of a sound, leaving out what the new rate cannot hold.
struct Filter {
    /// Half of a windowed sinc.
    table: Vec<f32>,
    /// Part of the source range that is kept.
    cutoff: f64,
}
impl Filter {
    const CROSSINGS: usize = 24;
    const STEPS: usize = 256;
    fn new(step: f64) -> Self {
        let size = Self::CROSSINGS * Self::STEPS;
        let table = (0..=size + 1).map(|i| {
            let x = std::f64::consts::PI * i as f64 / Self::STEPS as f64;
            let sinc = if i == 0 { 1.0 } else { x.sin() / x };
            let window = (std::f64::consts::FRAC_PI_2 * i as f64 / size as f64).cos().powi(2);
            if i >= size { 0.0 } else { (sinc * window) as f32 }
        });
        Self { table: table.collect(), cutoff: if step > 1.0 { 0.96 / step } else { 1.0 } }
    }
    fn at(&self, position: f64, source: &impl Fn(isize) -> Option<f32>) -> f32 {
        let reach = Self::CROSSINGS as f64 / self.cutoff;
        let mut sum = 0.0;
        for at in (position - reach).ceil() as isize..=(position + reach).floor() as isize {
            let Some(value) = source(at) else { continue };
            let place = (at as f64 - position).abs() * self.cutoff * Self::STEPS as f64;
            let (index, rest) = (place as usize, place.fract() as f32);
            sum += value * (self.table[index] + (self.table[index + 1] - self.table[index]) * rest);
        }
        sum * self.cutoff as f32
    }
}

#[cfg(test)]
#[path = "audio_assets_tests.rs"]
mod tests;
