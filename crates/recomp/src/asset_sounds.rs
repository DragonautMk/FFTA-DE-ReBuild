//! WAV files of the asset folders. Samples are exported with 8 bits, as the game holds them; any
//! ordinary WAV is accepted back.
use gba_core::rom_data::audio_assets::Sound;

/// The chunk where samplers keep the part that repeats.
const LOOPS: &[u8] = b"smpl";

pub fn encode(sound: &Sound) -> Vec<u8> {
    let channels = sound.channels.len();
    let data: Vec<u8> = (0..sound.len())
        .flat_map(|i| sound.channels.iter().map(move |c| ((c[i] * 128.0).round() + 128.0).clamp(0.0, 255.0) as u8))
        .collect();
    let mut format = Vec::new();
    format.extend([1u16, channels as u16].iter().flat_map(|v| v.to_le_bytes()));
    format.extend([sound.rate, sound.rate * channels as u32].iter().flat_map(|v| v.to_le_bytes()));
    format.extend([channels as u16, 8].iter().flat_map(|v| v.to_le_bytes()));
    let mut body = b"WAVE".to_vec();
    let mut add = |name: &[u8], bytes: &[u8]| {
        body.extend(name);
        body.extend((bytes.len() as u32).to_le_bytes());
        body.extend(bytes);
        body.extend(&[0][..bytes.len() % 2]);
    };
    add(b"fmt ", &format);
    add(b"data", &data);
    if let Some((first, last)) = sound.repeat {
        // Manufacturer, product, nanoseconds for each sample, middle C, then one loop without end.
        let words = [0, 0, 1_000_000_000 / sound.rate, 60, 0, 0, 0, 1, 0, 0, 0, first as u32, last as u32, 0, 0];
        add(LOOPS, &words.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
    }
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((body.len() as u32).to_le_bytes());
    bytes.extend(body);
    bytes
}

pub fn decode(bytes: &[u8]) -> Result<Sound, String> {
    let mut rest = match bytes.split_at_checked(12) {
        Some((head, rest)) if head.starts_with(b"RIFF") && head.ends_with(b"WAVE") => rest,
        _ => return Err("not a WAV file".into()),
    };
    let half = |bytes: &[u8], at: usize| bytes.get(at..at + 2).map(|v| u16::from_le_bytes(v.try_into().unwrap()));
    let word = |bytes: &[u8], at: usize| bytes.get(at..at + 4).map(|v| u32::from_le_bytes(v.try_into().unwrap()));
    let (mut format, mut data, mut repeat) = (None, None, None);
    while let Some((head, after)) = rest.split_at_checked(8) {
        // Some programs write a wrong length for the last chunk.
        let size = (word(head, 4).unwrap() as usize).min(after.len());
        let chunk = &after[..size];
        match &head[..4] {
            b"fmt " => format = Some(chunk),
            b"data" => data = data.or(Some(chunk)),
            LOOPS if word(chunk, 28).is_some_and(|count| count > 0) => {
                repeat = word(chunk, 44).zip(word(chunk, 48)).map(|(first, last)| (first as usize, last as usize));
            }
            _ => {}
        }
        rest = after.get(size + size % 2..).unwrap_or(&[]);
    }
    let format = format.ok_or("the WAV does not describe its samples")?;
    let data = data.ok_or("the WAV has no samples")?;
    let field = |at| half(format, at).ok_or("the WAV does not describe its samples");
    let (kind, channels, bits) = (field(0)?, usize::from(field(2)?), field(14)?);
    let rate = word(format, 4).ok_or("the WAV does not describe its samples")?;
    // The extended form keeps the kind after its other fields.
    let kind = if kind == 0xfffe { field(24)? } else { kind };
    if !(1..=2).contains(&channels) {
        return Err(format!("{channels} channels; expected one or two"));
    }
    let width = usize::from(bits) / 8;
    let read: fn(&[u8]) -> f32 = match (kind, bits) {
        (1, 8) => |v| (f32::from(v[0]) - 128.0) / 128.0,
        (1, 16) => |v| f32::from(i16::from_le_bytes([v[0], v[1]])) / 32768.0,
        (1, 24) => |v| i32::from_le_bytes([0, v[0], v[1], v[2]]) as f32 / 2_147_483_648.0,
        (1, 32) => |v| i32::from_le_bytes([v[0], v[1], v[2], v[3]]) as f32 / 2_147_483_648.0,
        (3, 32) => |v| f32::from_le_bytes([v[0], v[1], v[2], v[3]]),
        (3, 64) => |v| f64::from_le_bytes(v.try_into().unwrap()) as f32,
        _ => return Err("compressed or unusual WAV; save it as PCM with 16 bits".into()),
    };
    let mut sound = Sound { rate, channels: vec![Vec::with_capacity(data.len() / width / channels); channels], repeat };
    for frame in data.chunks_exact(width * channels) {
        for (channel, sample) in sound.channels.iter_mut().zip(frame.chunks_exact(width)) {
            let value = read(sample);
            channel.push(if value.is_finite() { value.clamp(-1.0, 1.0) } else { 0.0 });
        }
    }
    Ok(sound)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(kind: u16, bits: u16, channels: u16, data: &[u8]) -> Vec<u8> {
        let mut bytes = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0".to_vec();
        bytes.extend([kind, channels].iter().flat_map(|v| v.to_le_bytes()));
        bytes.extend([8000u32, 0].iter().flat_map(|v| v.to_le_bytes()));
        bytes.extend([0, bits].iter().flat_map(|v| v.to_le_bytes()));
        bytes.extend(b"junk\x01\0\0\0\xff\0data");
        bytes.extend((data.len() as u32).to_le_bytes());
        bytes.extend(data);
        bytes
    }

    #[test]
    fn samples_and_loops_survive_a_round_trip() {
        let values: Vec<f32> = (0..255).map(|i| (i as f32 - 128.0) / 128.0).collect();
        let mut sound = Sound { rate: 13379, channels: vec![values], repeat: Some((3, 254)) };
        assert_eq!(decode(&encode(&sound)), Ok(sound.clone()));
        sound.repeat = None;
        assert_eq!(decode(&encode(&sound)), Ok(sound));
    }

    #[test]
    fn ordinary_files_of_editors_are_read() {
        let expected = vec![vec![0.5f32], vec![-0.25]];
        for (kind, bits, data) in [
            (1, 16, [0x4000i16, -0x2000].iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>()),
            (1, 24, vec![0, 0, 0x40, 0, 0, 0xe0]),
            (3, 32, [0.5f32, -0.25].iter().flat_map(|v| v.to_le_bytes()).collect()),
        ] {
            let sound = decode(&file(kind, bits, 2, &data)).unwrap();
            assert_eq!((sound.rate, sound.channels, sound.repeat), (8000, expected.clone(), None));
        }
        assert!(decode(&file(2, 4, 1, &[0; 8])).unwrap_err().contains("PCM"));
        assert!(decode(&file(1, 16, 6, &[0; 12])).unwrap_err().contains("channels"));
        assert!(decode(b"OggS").unwrap_err().contains("not a WAV"));
    }
}
