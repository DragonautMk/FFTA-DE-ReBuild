//! A SoundFont with the instruments of the game, so that a music editor plays the songs as they are.
//! It is only an approximation: envelopes and simple waves follow the closest thing that the format has.
use super::audio_assets::Sound;
use super::instrument_assets::{Instrument, Set, Square};
use std::collections::BTreeMap;

/// Frames in a second.
const FRAMES: f64 = 16_777_216.0 / 280_896.0;
/// Samples in a second of an instrument that keeps its pitch.
const FIXED_RATE: u32 = 15_768;
/// Middle C, as the simple waves play it.
const MIDDLE_C: f64 = 261.626;
/// Simple waves against samples.
const WAVE_LEVEL: f32 = 0.3;
/// Silence that the format wants after each sample.
const GAP: usize = 46;
/// Bank that channel 10 uses.
const DRUMS: u16 = 128;

fn time(seconds: f64) -> i16 {
    if seconds < 0.001 { -12_000 } else { (1200.0 * seconds.log2()).round().clamp(-12_000.0, 8_000.0) as i16 }
}
/// Attack, decay, sustain and release as the format counts them.
fn envelope(instrument: &Instrument) -> [(u16, i16); 4] {
    let [attack, decay, sustain, release] = [instrument.attack, instrument.decay, instrument.sustain, instrument.release].map(|v| f64::from(v.unwrap_or(0)));
    let (times, level) = if instrument.sample.is_some() {
        // Each frame keeps some 256ths of the level. The format counts the time to lose 100 decibels.
        let fall = |keep: f64| if keep == 0.0 { 0.0 } else { 100_000f64.ln() / (256.0 / keep).ln() / FRAMES };
        ([255.0 / attack.max(1.0) / FRAMES, fall(decay), fall(release)], sustain / 255.0)
    } else {
        ([attack, decay, release].map(|step| step * 15.0 / 60.0), sustain / 15.0)
    };
    let quiet = if level > 0.0 { (-200.0 * level.log10()).round().min(1000.0) as i16 } else { 1000 };
    // An attack of one frame is as good as none.
    let attack = if times[0] < 0.02 { 0.0 } else { times[0] };
    [(34, time(attack)), (36, time(times[1])), (37, quiet), (38, time(times[2]))]
}
/// One turn of a simple wave, again and again.
fn simple_wave(instrument: &Instrument) -> Option<Sound> {
    let (steps, pitch): (Vec<f32>, f64) = if let Some(square) = instrument.square {
        let high = match square {
            Square::Eighth => 4,
            Square::Quarter => 8,
            Square::Half => 16,
            Square::ThreeQuarters => 24,
        };
        ((0..32).map(|i| if i < high { 1.0 } else { -1.0 }).collect(), MIDDLE_C)
    } else {
        // These sound an octave lower.
        (instrument.wave.as_ref()?.iter().map(|step| f32::from(*step) / 7.5 - 1.0).collect(), MIDDLE_C / 2.0)
    };
    let (fine, turns) = (4, 8);
    let samples: Vec<f32> = (0..turns * 32 * fine).map(|i| steps[i / fine % 32] * WAVE_LEVEL).collect();
    let last = samples.len() - 1;
    Some(Sound { rate: (pitch * (32 * fine) as f64).round() as u32, channels: vec![samples], repeat: Some((32 * fine, last)) })
}

fn name(text: &str) -> [u8; 20] {
    let mut bytes = [0; 20];
    bytes[..text.len()].copy_from_slice(text.as_bytes());
    bytes
}
fn chunk(id: &[u8; 4], mut data: Vec<u8>) -> Vec<u8> {
    data.resize(data.len().next_multiple_of(2), 0);
    [&id[..], &(data.len() as u32).to_le_bytes(), &data].concat()
}
fn list(id: &[u8; 4], chunks: &[Vec<u8>]) -> Vec<u8> {
    chunk(b"LIST", [&id[..], &chunks.concat()].concat())
}

#[derive(Default)]
struct Samples {
    data: Vec<u8>,
    headers: Vec<u8>,
    count: u16,
}
impl Samples {
    fn add(&mut self, label: &str, sound: &Sound) -> u16 {
        let start = (self.data.len() / 2) as u32;
        self.data.extend(sound.channels[0].iter().flat_map(|s| ((s * 32768.0) as i16).to_le_bytes()));
        let end = (self.data.len() / 2) as u32;
        self.data.resize(self.data.len() + 2 * GAP, 0);
        let (first, last) = sound.repeat.map_or((start, end), |(first, last)| (start + first as u32, start + last as u32 + 1));
        self.headers.extend(name(label));
        for word in [start, end, first, last, sound.rate] {
            self.headers.extend(word.to_le_bytes());
        }
        // Played as it is at middle C. One channel.
        self.headers.extend([60, 0, 0, 0, 1, 0]);
        self.count += 1;
        self.count - 1
    }
}

pub fn write(sets: &[Set], sample: impl Fn(usize) -> Option<Sound>) -> Vec<u8> {
    let mut samples = Samples::default();
    // Sample and whether it keeps its pitch, or place of a simple wave.
    let mut known: BTreeMap<(usize, bool), (u16, bool)> = BTreeMap::new();
    let (mut presets, mut preset_bags, mut preset_gens) = (Vec::new(), Vec::new(), Vec::new());
    let (mut instruments, mut bags, mut gens, mut mods) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut programs, mut count) = (Vec::new(), 0u16);
    let bag = |gens: &Vec<u8>, mods: &Vec<u8>| [((gens.len() / 4) as u16).to_le_bytes(), ((mods.len() / 10) as u16).to_le_bytes()].concat();
    for (bank, set) in sets.iter().enumerate() {
        for (id, instrument) in &set.instruments {
            let label = format!("{} {id}", set.name);
            let mut zones = Vec::new();
            let parts = instrument.notes.as_ref().map_or(vec![(0, 127, *id)], |parts| parts.iter().map(|part| (part.from, part.to, part.instrument)).collect());
            for (from, to, id) in parts {
                let Some(part) = set.instruments.get(&id) else { continue };
                let fixed = part.fixed_pitch == Some(true);
                let place = part.sample.map_or((usize::MAX - bank * 128 - usize::from(id), false), |sample| (sample, fixed));
                let found = known.get(&place).copied().or_else(|| {
                    let mut sound = part.sample.map_or_else(|| simple_wave(part), &sample)?;
                    if fixed {
                        sound.rate = FIXED_RATE;
                    }
                    let label = part.sample.map_or(format!("wave {id}"), |sample| format!("sample {sample}"));
                    let found = (samples.add(&label, &sound), sound.repeat.is_some());
                    known.insert(place, found);
                    Some(found)
                });
                if let Some((number, repeats)) = found {
                    zones.push((from, to, part, number, repeats));
                }
            }
            if zones.is_empty() {
                continue;
            }
            instruments.extend(name(&label));
            instruments.extend(((bags.len() / 4) as u16).to_le_bytes());
            for (from, to, part, number, repeats) in zones {
                bags.extend(bag(&gens, &mods));
                let mut generator = |id: u16, value: [u8; 2]| {
                    gens.extend(id.to_le_bytes());
                    gens.extend(value);
                };
                generator(43, [from, to]);
                for (id, value) in envelope(part) {
                    generator(id, value.to_le_bytes());
                }
                generator(54, [u8::from(repeats), 0]);
                generator(56, [if part.fixed_pitch == Some(true) { 0 } else { 100 }, 0]);
                generator(53, number.to_le_bytes());
                // Speed, volume and expression change the level in a straight line, as in the game.
                for source in [0x0502u16, 0x0587, 0x058b] {
                    for word in [source, 48, 480, 0, 0] {
                        mods.extend(word.to_le_bytes());
                    }
                }
            }
            programs.push((bank as u16, *id, label, count));
            count += 1;
        }
    }
    // Editors look for drums on channel 10. In the game it is like the others.
    let drums: Vec<_> = programs.iter().filter(|program| program.0 == 0).cloned().map(|(_, id, label, number)| (DRUMS, id, label, number)).collect();
    for (bank, id, label, number) in programs.into_iter().chain(drums) {
        presets.extend(name(&label));
        for word in [u16::from(id), bank, (preset_bags.len() / 4) as u16] {
            presets.extend(word.to_le_bytes());
        }
        presets.extend([0; 12]);
        preset_bags.extend(bag(&preset_gens, &Vec::new()));
        preset_gens.extend(41u16.to_le_bytes());
        preset_gens.extend(number.to_le_bytes());
    }
    // Every list ends with one more entry.
    presets.extend(name("EOP"));
    presets.extend([0; 4]);
    presets.extend(((preset_bags.len() / 4) as u16).to_le_bytes());
    presets.extend([0; 12]);
    preset_bags.extend(bag(&preset_gens, &Vec::new()));
    preset_gens.extend([0; 4]);
    instruments.extend(name("EOI"));
    instruments.extend(((bags.len() / 4) as u16).to_le_bytes());
    bags.extend(bag(&gens, &mods));
    gens.extend([0; 4]);
    mods.extend([0; 10]);
    samples.headers.extend(name("EOS"));
    samples.headers.extend([0; 26]);

    let info = list(b"INFO", &[chunk(b"ifil", vec![2, 0, 1, 0]), chunk(b"isng", b"EMU8000\0".to_vec()), chunk(b"INAM", b"Game instruments\0\0".to_vec())]);
    let data = list(b"sdta", &[chunk(b"smpl", samples.data)]);
    let lists = [
        (b"phdr", presets), (b"pbag", preset_bags), (b"pmod", vec![0; 10]), (b"pgen", preset_gens),
        (b"inst", instruments), (b"ibag", bags), (b"imod", mods), (b"igen", gens), (b"shdr", samples.headers),
    ];
    let lists = list(b"pdta", &lists.map(|(id, data)| chunk(id, data)));
    chunk(b"RIFF", [&b"sfbk"[..], &info, &data, &lists].concat())
}

#[cfg(test)]
#[path = "soundfont_tests.rs"]
mod tests;
