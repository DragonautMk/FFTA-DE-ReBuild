use super::super::{audio_assets::Audio, audio_directory, audio_sequences, audio_tones};
use super::*;

fn word(bytes: &[u8]) -> usize {
    u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize
}
/// Content of a chunk inside a list.
fn find<'a>(mut bytes: &'a [u8], id: &[u8; 4]) -> Option<&'a [u8]> {
    while bytes.len() >= 8 {
        let (data, rest) = bytes[8..].split_at(word(&bytes[4..]));
        if &bytes[..4] == id {
            return Some(data);
        }
        if matches!(&bytes[..4], b"RIFF" | b"LIST") {
            if let Some(found) = find(&data[4..], id) {
                return Some(found);
            }
        }
        bytes = rest;
    }
    None
}

#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn the_soundfont_has_every_eur_instrument() {
    let rom = std::fs::read(std::env::var("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let directory = audio_directory::Catalog::from_rom(&rom).unwrap().decoded;
    let sequences = audio_sequences::Catalog::from_rom(&rom).unwrap().decoded;
    let tones = audio_tones::Catalog::from_rom(&rom).unwrap().decoded;
    let count = tones.tones.len();
    let file = Audio::new(directory, tones, sequences).unwrap().soundfont().unwrap();
    assert_eq!(word(&file[4..]) + 8, file.len());
    let size = |id, entry: usize| {
        let data = find(&file, id).unwrap();
        assert_eq!(data.len() % entry, 0);
        data.len() / entry
    };
    // The 74 instruments of the songs are there twice, for channel 10.
    assert_eq!((size(b"phdr", 38), size(b"inst", 22)), (count + 74 + 1, count + 1));
    // Every place in the lists is inside the next list.
    let last = |id, entry: usize, at: usize| {
        let data = find(&file, id).unwrap();
        usize::from(u16::from_le_bytes(data[data.len() - entry + at..][..2].try_into().unwrap()))
    };
    assert_eq!((last(b"phdr", 38, 24), last(b"inst", 22, 20)), (size(b"pbag", 4) - 1, size(b"ibag", 4) - 1));
    assert_eq!((last(b"ibag", 4, 0), last(b"ibag", 4, 2)), (size(b"igen", 4) - 1, size(b"imod", 10) - 1));
    // 277 samples and the simple waves, all inside the data.
    let samples = find(&file, b"smpl").unwrap().len() / 2;
    let headers = find(&file, b"shdr").unwrap();
    assert!(headers.len() / 46 > 280);
    for header in headers.chunks(46).take(headers.len() / 46 - 1) {
        let [start, end, first, last] = [20, 24, 28, 32].map(|at| word(&header[at..]));
        assert!(start <= first && first < last && last <= end && end + GAP <= samples);
    }
}
