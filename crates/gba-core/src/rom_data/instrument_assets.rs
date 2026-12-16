//! The instruments that songs and sounds play. Format: docs/asset_pack.md.
use super::audio_tones::{AudioTones, Tone};
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-instruments-1";
const ROM: u32 = 0x0800_0000;
const BYTES: u32 = 12;
/// Numbers of the set `songs` that the game does not have, without 0: a channel that names no instrument plays it.
pub const FREE_IN_SONGS: [u8; 42] = [
    1, 11, 18, 19, 28, 29, 37, 38, 39, 42, 47, 56, 57, 58, 59, 62, 68, 69, 75, 76, 77, 78, 79, 80, 81, 88, 89, 90, 91, 98, 99, 100, 101, 103, 104, 106,
    107, 108, 109, 110, 111, 116,
];
/// What the game plays when an instrument is not a sample at its own pitch.
const FIXED: u8 = 8;
const SPLIT: u8 = 0x40;
/// Names of the sets in the order of the cartridge.
pub(super) const SETS: [&str; 4] = ["songs", "sounds_1", "sounds_2", "sounds_3"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Square {
    #[serde(rename = "12.5%")]
    Eighth,
    #[serde(rename = "25%")]
    Quarter,
    #[serde(rename = "50%")]
    Half,
    #[serde(rename = "75%")]
    ThreeQuarters,
}
const SQUARES: [Square; 4] = [Square::Eighth, Square::Quarter, Square::Half, Square::ThreeQuarters];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Noise {
    Hiss,
    Buzz,
}
/// Notes that another instrument of the set plays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub from: u8,
    pub to: u8,
    pub instrument: u8,
}

/// What a file says of an instrument. The rest stays as it is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instrument {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixed_pitch: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub square: Option<Square>,
    /// Which of the two square generators plays it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generator: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wave: Option<Vec<u8>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise: Option<Noise>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<Vec<Zone>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decay: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sustain: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release: Option<u8>,
}
/// Fields that say what an instrument is made of. It has one of them.
pub const KINDS: [&str; 5] = ["sample", "square", "wave", "noise", "notes"];
impl Instrument {
    fn kinds(&self) -> [bool; 5] {
        [self.sample.is_some(), self.square.is_some(), self.wave.is_some(), self.noise.is_some(), self.notes.is_some()]
    }
    fn kind(&self) -> Option<usize> {
        self.kinds().iter().position(|is| *is)
    }
    fn envelope(&self) -> [Option<u8>; 4] {
        [self.attack, self.decay, self.sustain, self.release]
    }
    /// This change on top of the original.
    fn over(&self, original: Option<&Self>) -> Result<Self, String> {
        if self.kinds().iter().filter(|is| **is).count() > 1 {
            return Err(format!("needs only one of {}", KINDS.join(", ")));
        }
        let kind = self.kind().or(original.and_then(Self::kind)).ok_or(format!("a new instrument needs one of {}", KINDS.join(", ")))?;
        // Another kind of instrument counts time in another way.
        let alike = |kind: usize| if kind == 4 { 2 } else { usize::from(kind > 0) };
        let before = original.filter(|original| original.kind().map(alike) == Some(alike(kind))).cloned().unwrap_or_default();
        let only = |wanted: usize| kind == wanted;
        let mut new = Self {
            sample: self.sample.or(before.sample),
            fixed_pitch: self.fixed_pitch.or(before.fixed_pitch),
            square: self.square.or(before.square.filter(|_| only(1))),
            generator: self.generator.or(before.generator),
            wave: self.wave.clone().or(before.wave.clone().filter(|_| only(2))),
            noise: self.noise.or(before.noise.filter(|_| only(3))),
            notes: self.notes.clone().or(before.notes.clone()),
            attack: self.attack.or(before.attack),
            decay: self.decay.or(before.decay),
            sustain: self.sustain.or(before.sustain),
            release: self.release.or(before.release),
        };
        let unused = [
            ("fixed_pitch", self.fixed_pitch.is_some() && !only(0)),
            ("generator", self.generator.is_some() && !only(1)),
            ("attack, decay, sustain and release", self.envelope().iter().any(Option::is_some) && only(4)),
        ];
        if let Some((field, _)) = unused.iter().find(|(_, unused)| *unused) {
            return Err(format!("{field} has no use with {}", KINDS[kind]));
        }
        if only(0) {
            new.fixed_pitch = new.fixed_pitch.filter(|fixed| *fixed);
        }
        new.generator = if only(1) { new.generator.or(Some(1)) } else { None };
        if new.generator.is_some_and(|number| !(1..=2).contains(&number)) {
            return Err("generator is 1 or 2".into());
        }
        if kind < 4 {
            // A note that starts at once and lasts as long as it is held.
            let (usual, limits) = if only(0) { ([255, 0, 255, 0], [255; 4]) } else { ([0, 0, 15, 0], [7, 7, 15, 7]) };
            let fields = [&mut new.attack, &mut new.decay, &mut new.sustain, &mut new.release];
            for (i, field) in fields.into_iter().enumerate() {
                let value = *field.get_or_insert(usual[i]);
                if value > limits[i] {
                    return Err(format!("{} is {value}; expected 0 to {}", ["attack", "decay", "sustain", "release"][i], limits[i]));
                }
            }
        }
        if let Some(wave) = &new.wave {
            if wave.len() != 32 || wave.iter().any(|step| *step > 15) {
                return Err("wave needs 32 steps from 0 to 15".into());
            }
        }
        if let Some(zones) = &new.notes {
            if zones.is_empty() || zones.iter().any(|zone| zone.from > zone.to || zone.to > 127) || zones.windows(2).any(|pair| pair[0].to >= pair[1].from) {
                return Err("notes needs parts in order, from a note to a higher one, up to 127".into());
            }
        }
        Ok(new)
    }
}
/// By set and number, such as `songs` and `0010`.
pub type Instruments = BTreeMap<String, BTreeMap<String, Instrument>>;
/// Lowest and highest note of each instrument.
pub type Ranges = BTreeMap<u8, (u8, u8)>;

/// The instruments of a set, by number.
#[derive(Debug)]
pub struct Set {
    pub name: &'static str,
    /// Address of number 0.
    pub address: u32,
    /// Numbers that fit before the next data.
    pub size: u8,
    pub instruments: BTreeMap<u8, Instrument>,
}

pub fn read(tones: &AudioTones) -> Result<Vec<Set>, String> {
    let mut starts: Vec<u32> = tones.banks.iter().map(|bank| bank.source_address).collect();
    starts.sort();
    if starts.len() > SETS.len() {
        return Err("unexpected sets of instruments".into());
    }
    let maps = tones.map_bytes.iter().map(|byte| byte.source_offset + ROM).min();
    let set = |(i, address): (usize, &u32)| {
        let next = starts.get(i + 1).copied().or(maps).unwrap_or(u32::MAX);
        let size = ((next - address) / BYTES).min(128) as u8;
        let number = |tone: &Tone| (tone.source_offset + ROM).checked_sub(*address).map(|at| at / BYTES).filter(|n| *n < size.into()).map(|n| n as u8);
        let mut instruments = BTreeMap::new();
        for tone in &tones.tones {
            if let Some(id) = number(tone) {
                instruments.insert(id, export(tones, tone, number).ok_or(format!("unexpected instrument {id}"))?);
            }
        }
        Ok(Set { name: SETS[i], address: *address, size, instruments })
    };
    starts.iter().enumerate().map(set).collect()
}

fn export(tones: &AudioTones, tone: &Tone, number: impl Fn(&Tone) -> Option<u8>) -> Option<Instrument> {
    let mut new = Instrument::default();
    match tone.ctype {
        SPLIT => {
            let mut zones: Vec<Zone> = Vec::new();
            for link in tones.map_links.iter().filter(|link| link.parent_tone == tone.id) {
                let instrument = number(tones.tone(link.tone)?)?;
                match zones.last_mut().filter(|zone| zone.instrument == instrument) {
                    Some(zone) => zone.to = link.key,
                    None => zones.push(Zone { from: link.key, to: link.key, instrument }),
                }
            }
            new.notes = Some(zones);
            return Some(new);
        }
        0 | FIXED => {
            new.sample = Some(tones.pcm_waves.iter().position(|wave| wave.tone_ids.contains(&tone.id))?);
            new.fixed_pitch = (tone.ctype == FIXED).then_some(true);
        }
        1 | 2 => {
            new.square = Some(*SQUARES.get(tone.word04 as usize)?);
            new.generator = Some(tone.ctype);
        }
        3 => new.wave = Some(tones.cgb_waves.iter().find(|wave| wave.tone_ids.contains(&tone.id))?.amplitudes.to_vec()),
        _ => return None,
    }
    let [attack, decay, sustain, release] = tone.word08.to_le_bytes().map(Some);
    (new.attack, new.decay, new.sustain, new.release) = (attack, decay, sustain, release);
    Some(new)
}

impl Set {
    /// Write the changed instruments. `samples` has the address of each sample, and `moved` says which are new.
    pub(super) fn build(
        &mut self,
        edits: Option<&BTreeMap<String, Instrument>>,
        samples: &BTreeMap<usize, u32>,
        moved: &BTreeMap<usize, u32>,
        (extension, segments): (&mut Extension, &mut Vec<Segment>),
    ) -> Vec<String> {
        let (mut errors, mut changed) = (Vec::new(), Vec::new());
        for (key, edit) in edits.into_iter().flatten() {
            let Some(id) = key.parse().ok().filter(|id: &u8| format!("{id:04}") == *key && *id < self.size) else {
                errors.push(format!("{key}: expected 0000 to {:04}", self.size - 1));
                continue;
            };
            match edit.over(self.instruments.get(&id)) {
                Err(error) => errors.push(format!("{key}: {error}")),
                Ok(new) if self.instruments.get(&id) == Some(&new) => {}
                Ok(new) => {
                    self.instruments.insert(id, new);
                    changed.push(id);
                }
            }
        }
        for (id, instrument) in &self.instruments {
            let own = changed.contains(id);
            if !own && !instrument.sample.is_some_and(|sample| moved.contains_key(&sample)) {
                continue;
            }
            let place = self.address - ROM + BYTES * u32::from(*id);
            match self.compile(instrument, samples, (&mut *extension, &mut *segments)) {
                Err(error) => errors.push(format!("{id:04}: {error}")),
                Ok(bytes) if own => segments.push(Segment { offset: place, bytes: bytes.to_vec() }),
                Ok(bytes) => segments.push(Segment { offset: place + 4, bytes: bytes[4..8].to_vec() }),
            }
        }
        errors
    }

    fn compile(&self, instrument: &Instrument, samples: &BTreeMap<usize, u32>, (extension, segments): (&mut Extension, &mut Vec<Segment>)) -> Result<[u8; 12], String> {
        let mut envelope = [0; 4];
        for (byte, value) in envelope.iter_mut().zip(instrument.envelope()) {
            *byte = value.unwrap_or(0);
        }
        let (kind, data) = if let Some(sample) = instrument.sample {
            let place = samples.get(&sample).ok_or(format!("no sample {sample:04}; a new one needs its file in audio/samples"))?;
            (if instrument.fixed_pitch == Some(true) { FIXED } else { 0 }, *place)
        } else if let Some(square) = instrument.square {
            (instrument.generator.unwrap_or(1), square as u32)
        } else if let Some(wave) = &instrument.wave {
            let bytes = wave.chunks(2).map(|pair| pair[0] << 4 | pair[1]).collect();
            (3, ROM + extension.add(segments, bytes)?)
        } else if let Some(noise) = instrument.noise {
            (4, noise as u32)
        } else {
            let zones = instrument.notes.as_ref().ok_or("empty")?;
            for zone in zones {
                match self.instruments.get(&zone.instrument) {
                    None => return Err(format!("notes: no instrument {}", zone.instrument)),
                    Some(other) if other.notes.is_some() => return Err(format!("notes: instrument {} is itself made of others", zone.instrument)),
                    _ => {}
                }
            }
            // A note between two parts belongs to the nearest.
            let far = |zone: &&Zone, key: u8| zone.from.saturating_sub(key).max(key.saturating_sub(zone.to));
            let keys = (0..128).map(|key| zones.iter().min_by_key(|zone| far(zone, key)).unwrap().instrument).collect();
            let keys = ROM + extension.add(segments, keys)?;
            envelope = keys.to_le_bytes();
            (SPLIT, self.address)
        };
        let mut bytes = [kind, 60, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        bytes[4..8].copy_from_slice(&data.to_le_bytes());
        bytes[8..].copy_from_slice(&envelope);
        Ok(bytes)
    }

    pub(super) fn ranges(&self) -> Ranges {
        let range = |instrument: &Instrument| instrument.notes.as_ref().map_or((0, 127), |zones| (zones[0].from, zones[zones.len() - 1].to));
        self.instruments.iter().map(|(id, instrument)| (*id, range(instrument))).collect()
    }
}
