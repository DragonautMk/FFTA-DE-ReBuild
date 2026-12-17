//! Reads the 64 KiB cartridge save of the game, USA or Europe. It never writes one.
//!
//! The memory has 16 sectors of 4 KiB used in turn. A record takes four of them, and its first sector starts with
//! a header: signature, a number that grows at each save, CRC-32, kind and the list of its sectors. An older
//! record of the same kind can remain in the memory, so the newest intact one counts.

use serde::Serialize;

pub const SAVE_SIZE: usize = 64 * 1024;
const SECTOR: usize = 4096;
const SIGNATURE: &[u8] = b"FFTEX000";
/// Both are copies of the start of the game's work memory.
pub const PROGRESS_SIZE: usize = 0x2fc4;
const BATTLE_SIZE: usize = 0x3ca8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    File1,
    File2,
    /// The save made during a battle. It also holds the progress of the clan.
    Battle,
}

#[derive(Clone)]
pub struct Record {
    pub kind: Kind,
    pub number: u32,
    pub data: Vec<u8>,
}

pub fn u16_at(data: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([data[at], data[at + 1]])
}

pub fn u32_at(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |c, _| (c >> 1) ^ (0xedb8_8320 & (c & 1).wrapping_neg()))
    })
}

fn record(save: &[u8], sector: usize) -> Option<Record> {
    let header = &save[sector * SECTOR..][..SECTOR];
    if !header.starts_with(SIGNATURE) {
        return None;
    }
    let (kind, size) = match header[0x10] {
        0 => (Kind::File1, PROGRESS_SIZE),
        1 => (Kind::File2, PROGRESS_SIZE),
        2 => (Kind::Battle, BATTLE_SIZE),
        _ => return None,
    };
    let mut data = Vec::with_capacity(4 * SECTOR);
    for &part in &header[0x12..0x16] {
        data.extend_from_slice(save.get(usize::from(part) * SECTOR..)?.get(..SECTOR)?);
    }
    data.truncate(size);
    if !data.starts_with(SIGNATURE) {
        return None;
    }
    // The game computes the CRC with itself and the list of sectors still empty.
    let expected = u32_at(&data, 0x0c);
    let mut checked = data.clone();
    checked[0x0c..0x10].fill(0);
    checked[0x12..0x17].fill(0);
    (crc32(&checked) == expected).then(|| Record { kind, number: u32_at(&data, 8), data })
}

/// The newest intact record of each kind, in the order of [`Kind`].
pub fn read(save: &[u8]) -> Result<Vec<Record>, String> {
    if save.len() != SAVE_SIZE {
        return Err(format!("A cartridge save has {SAVE_SIZE} bytes, this file has {}", save.len()));
    }
    let mut found: Vec<Record> = Vec::new();
    for candidate in (0..16).filter_map(|sector| record(save, sector)) {
        match found.iter_mut().find(|r| r.kind == candidate.kind) {
            Some(old) if old.number < candidate.number => *old = candidate,
            Some(_) => {}
            None => found.push(candidate),
        }
    }
    found.sort_by_key(|r| r.kind);
    if found.is_empty() {
        return Err("No intact Final Fantasy Tactics Advance save in this file".into());
    }
    Ok(found)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Builds a save from scratch: no game data and no personal progress in the tests.
    pub fn write(save: &mut [u8], kind: u8, number: u32, sectors: [u8; 4], body: &[u8]) {
        let mut data = body.to_vec();
        data[..8].copy_from_slice(SIGNATURE);
        data[8..12].copy_from_slice(&number.to_le_bytes());
        data[0x0c..0x17].fill(0);
        data[0x10] = kind;
        let crc = crc32(&data);
        data[0x0c..0x10].copy_from_slice(&crc.to_le_bytes());
        data[0x12..0x16].copy_from_slice(&sectors);
        for (part, &sector) in data.chunks(SECTOR).zip(&sectors) {
            save[usize::from(sector) * SECTOR..][..part.len()].copy_from_slice(part);
        }
    }

    #[test]
    fn the_newest_intact_record_counts() {
        let mut save = vec![0xff; SAVE_SIZE];
        let mut body = vec![0; PROGRESS_SIZE];
        body[0x100] = 1;
        write(&mut save, 0, 7, [4, 3, 2, 1], &body);
        body[0x100] = 2;
        write(&mut save, 0, 8, [0, 15, 14, 13], &body);
        body[0x100] = 3;
        write(&mut save, 1, 3, [12, 11, 10, 9], &body);
        let found = read(&save).unwrap();
        assert_eq!(found.iter().map(|r| (r.kind, r.number, r.data[0x100])).collect::<Vec<_>>(),
            [(Kind::File1, 8, 2), (Kind::File2, 3, 3)]);
        // A damaged newest record leaves the older one.
        save[15 * SECTOR + 5] ^= 1;
        assert_eq!(read(&save).unwrap()[0].number, 7);
    }

    #[test]
    fn other_files_are_refused() {
        assert!(read(&[0; 100]).is_err());
        assert!(read(&vec![0xff; SAVE_SIZE]).is_err());
        // A list of sectors outside the memory.
        let mut save = vec![0; SAVE_SIZE];
        save[..8].copy_from_slice(SIGNATURE);
        save[0x12] = 200;
        assert!(read(&save).is_err());
    }

    #[test]
    fn the_crc_is_the_usual_one() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }
}
