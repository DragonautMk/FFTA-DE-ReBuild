//! Reads the .zip and .tar.gz files that mods are downloaded as. The content is not trusted: only
//! plain files with the kinds and names that mods use are kept, and sizes are limited.
use flate2::read::{DeflateDecoder, MultiGzDecoder};
use std::collections::BTreeMap;
use std::io::Read;

const MAX_FILES: usize = 50_000;
const MAX_TOTAL_BYTES: u64 = 512 * 1024 * 1024;
const KINDS: [&str; 8] = [".json", ".png", ".wav", ".mid", ".sf2", ".toml", ".md", ".txt"];

type Content = BTreeMap<String, Vec<u8>>;

/// The files that matter to mods, without the folder that archives of repositories put around
/// everything. Names are relative and safe to write on every system.
pub fn unpack(bytes: &[u8]) -> Result<Content, String> {
    unpack_within(bytes, MAX_TOTAL_BYTES)
}

fn unpack_within(bytes: &[u8], limit: u64) -> Result<Content, String> {
    let files = if bytes.starts_with(b"PK") {
        zip(bytes, limit)?
    } else if bytes.starts_with(&[0x1f, 0x8b]) {
        // Skipped files count too: they also have to be read.
        tar(MultiGzDecoder::new(bytes).take(limit + limit / 4 + 1024 * 1024), limit)?
    } else {
        return Err("it is not a .zip or .tar.gz file".into());
    };
    let first = |name: &String| name.split_once('/').map(|(first, _)| first.to_string());
    let outer = files.keys().next().and_then(first);
    let outer = outer.filter(|outer| files.keys().all(|name| first(name).as_ref() == Some(outer)));
    // A folder that is already part of a mod stays.
    let outer = outer.map(|outer| format!("{outer}/")).unwrap_or_default();
    Ok(files.into_iter().map(|(name, bytes)| (name[outer.len()..].to_string(), bytes)).collect())
}

/// The name to keep, or `None` for a file that mods have no use for.
fn keep(name: &[u8]) -> Option<String> {
    let name = std::str::from_utf8(name).ok()?;
    let name = name.strip_prefix("./").unwrap_or(name);
    let safe = |part: &str| {
        let stem = part.split('.').next().unwrap_or_default().to_ascii_uppercase();
        let device = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT"));
        !part.is_empty() && !device && !part.starts_with('.') && !part.ends_with(['.', ' ']) && part.chars().all(|c| c.is_ascii_alphanumeric() || "._- +()".contains(c))
    };
    let kind = KINDS.iter().any(|kind| name.ends_with(kind)) || ["LICENSE", "COPYING"].iter().any(|note| name == *note || name.ends_with(&format!("/{note}")));
    (name.len() <= 200 && kind && name.split('/').all(safe)).then(|| name.to_string())
}

#[derive(Default)]
struct Kept {
    files: Content,
    total: u64,
}
impl Kept {
    fn add(&mut self, name: String, source: &mut dyn Read, size: u64, limit: u64) -> Result<(), String> {
        self.total = self.total.saturating_add(size);
        if self.total > limit || self.files.len() >= MAX_FILES {
            return Err("its content is too large".into());
        }
        let mut bytes = Vec::new();
        source.take(size + 1).read_to_end(&mut bytes).map_err(|e| format!("{name}: {e}"))?;
        if bytes.len() as u64 != size {
            return Err(format!("{name} is damaged"));
        }
        self.files.insert(name, bytes);
        Ok(())
    }
}

fn octal(field: &[u8]) -> Result<u64, String> {
    let text = std::str::from_utf8(field).map_err(|_| "the archive is damaged")?.trim_matches(['\0', ' ']);
    if text.is_empty() { Ok(0) } else { u64::from_str_radix(text, 8).map_err(|_| "the archive is damaged".into()) }
}

fn tar(mut source: impl Read, limit: u64) -> Result<Content, String> {
    const LONG_NAME_BYTES: u64 = 64 * 1024;
    let mut kept = Kept::default();
    // A name too long for the header comes in an entry before its file.
    let mut long_name: Option<Vec<u8>> = None;
    loop {
        let mut header = [0; 512];
        match source.read_exact(&mut header) {
            Ok(()) => {}
            Err(error) => return Err(format!("the archive ends early or is too large: {error}")),
        }
        if header.iter().all(|byte| *byte == 0) {
            return Ok(kept.files);
        }
        let sum: u64 = header.iter().enumerate().map(|(i, byte)| if (148..156).contains(&i) { 32 } else { u64::from(*byte) }).sum();
        if octal(&header[148..156])? != sum {
            return Err("the archive is damaged".into());
        }
        let size = octal(&header[124..136])?;
        let padding = (512 - size % 512) % 512;
        let text = |field: &[u8]| field.split(|byte| *byte == 0).next().unwrap_or_default().to_vec();
        let mut skip = size;
        match header[156] {
            b'x' | b'L' if size <= LONG_NAME_BYTES => {
                let mut bytes = vec![0; size as usize];
                source.read_exact(&mut bytes).map_err(|e| e.to_string())?;
                long_name = if header[156] == b'L' { Some(text(&bytes)) } else { pax_path(&bytes).or(long_name) };
                skip = 0;
            }
            b'0' | 0 => {
                let name = long_name.take().unwrap_or_else(|| {
                    let (name, prefix) = (text(&header[..100]), text(&header[345..500]));
                    if prefix.is_empty() || &header[257..262] != b"ustar" { name } else { [prefix, name].join(&b'/') }
                });
                if let Some(name) = keep(&name) {
                    kept.add(name, &mut source.by_ref().take(size), size, limit)?;
                    skip = 0;
                }
            }
            // Folders come with their files; links and devices are never made.
            b'g' => {}
            _ => long_name = None,
        }
        let skip = skip.checked_add(padding).ok_or("the archive is damaged")?;
        let skipped = std::io::copy(&mut source.by_ref().take(skip), &mut std::io::sink()).map_err(|e| e.to_string())?;
        if skipped != skip {
            return Err("the archive ends early or is too large".into());
        }
    }
}

/// `path` among records like `30 path=long/name\n`.
fn pax_path(mut bytes: &[u8]) -> Option<Vec<u8>> {
    let mut found = None;
    while let Some(space) = bytes.iter().position(|byte| *byte == b' ') {
        let length: usize = std::str::from_utf8(&bytes[..space]).ok()?.parse().ok()?;
        let record = bytes.get(space + 1..length.checked_sub(1)?)?;
        if let Some(path) = record.strip_prefix(b"path=") {
            found = Some(path.to_vec());
        }
        bytes = &bytes[length..];
    }
    found
}

fn zip(bytes: &[u8], limit: u64) -> Result<Content, String> {
    const DAMAGED: &str = "the archive is damaged";
    let number = |at: usize, size: usize| -> Result<usize, String> {
        let field = at.checked_add(size).and_then(|end| bytes.get(at..end)).ok_or(DAMAGED)?;
        Ok(field.iter().rev().fold(0, |value, byte| value << 8 | usize::from(*byte)))
    };
    // The list of files is at the end, before a comment of up to 64 KiB.
    let last = bytes.len().checked_sub(22).ok_or(DAMAGED)?;
    let end = (last.saturating_sub(0xffff)..=last).rev().find(|at| bytes[*at..].starts_with(b"PK\x05\x06")).ok_or(DAMAGED)?;
    let (count, mut at) = (number(end + 10, 2)?, number(end + 16, 4)?);
    if count == 0xffff || at == 0xffff_ffff {
        return Err("this kind of .zip file is not supported; use .tar.gz".into());
    }
    let mut kept = Kept::default();
    for _ in 0..count {
        if number(at, 4)? != 0x0201_4b50 {
            return Err(DAMAGED.into());
        }
        let (flags, method, crc) = (number(at + 8, 2)?, number(at + 10, 2)?, number(at + 16, 4)?);
        let (packed, size, length) = (number(at + 20, 4)?, number(at + 24, 4)?, number(at + 28, 2)?);
        let (extra, comment, mode, local) = (number(at + 30, 2)?, number(at + 32, 2)?, number(at + 40, 2)?, number(at + 42, 4)?);
        let name = bytes.get(at + 46..at + 46 + length).ok_or(DAMAGED)?;
        at += 46 + length + extra + comment;
        // The upper half of the attributes is the Unix mode, where links have their own type.
        let link = mode & 0o170000 == 0o120000;
        let Some(name) = keep(name).filter(|_| !link) else { continue };
        if flags & 1 != 0 {
            return Err("the archive has a password".into());
        }
        if number(local, 4)? != 0x0403_4b50 {
            return Err(DAMAGED.into());
        }
        let start = local + 30 + number(local + 26, 2)? + number(local + 28, 2)?;
        let data = bytes.get(start..start + packed).ok_or(DAMAGED)?;
        match method {
            0 => kept.add(name.clone(), &mut &data[..], size as u64, limit)?,
            8 => kept.add(name.clone(), &mut DeflateDecoder::new(data), size as u64, limit)?,
            _ => return Err(format!("{name} is compressed in a way that is not supported")),
        }
        let mut sum = flate2::Crc::new();
        sum.update(&kept.files[&name]);
        if sum.sum() as usize != crc {
            return Err(format!("{name} is damaged"));
        }
    }
    Ok(kept.files)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::asset_files;
    use std::io::Write;

    /// A .tar.gz with plain files.
    pub fn tar_gz(files: &[(&str, &[u8])]) -> Vec<u8> {
        pack(&files.iter().map(|(name, bytes)| (*name, b'0', *bytes)).collect::<Vec<_>>())
    }

    fn pack(files: &[(&str, u8, &[u8])]) -> Vec<u8> {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        for (name, kind, bytes) in files {
            let mut header = [0u8; 512];
            header[..name.len()].copy_from_slice(name.as_bytes());
            header[124..135].copy_from_slice(format!("{:011o}", bytes.len()).as_bytes());
            header[156] = *kind;
            header[257..262].copy_from_slice(b"ustar");
            header[148..156].fill(b' ');
            let sum: u32 = header.iter().map(|byte| u32::from(*byte)).sum();
            header[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
            gz.write_all(&header).unwrap();
            gz.write_all(bytes).unwrap();
            gz.write_all(&vec![0; (512 - bytes.len() % 512) % 512]).unwrap();
        }
        gz.write_all(&[0; 1024]).unwrap();
        gz.finish().unwrap()
    }

    #[test]
    fn only_safe_data_files_are_kept() {
        let bytes = pack(&[
            ("pax_global_header", b'g', b"52 comment=0123456789012345678901234567890123456789\n"),
            ("repo-1/", b'5', b""),
            ("repo-1/mod.toml", b'0', b"id"),
            ("repo-1/run.sh", b'0', b"no"),
            ("repo-1/.github/x.json", b'0', b"no"),
            ("repo-1/../../up.json", b'0', b"no"),
            ("/root.json", b'0', b"no"),
            ("repo-1/data/nul.json", b'0', b"no"),
            ("repo-1/data/link.json", b'2', b""),
            ("x", b'x', b"35 path=repo-1/data/long name.json\n"),
            ("repo-1/cut", b'0', b"yes"),
        ]);
        let files = unpack(&bytes).unwrap();
        assert_eq!(files.keys().collect::<Vec<_>>(), ["data/long name.json", "mod.toml"]);
        assert_eq!(files["data/long name.json"], b"yes");
        assert!(files.keys().all(|name| name == "mod.toml" || !asset_files::not_content(name)));
    }

    #[test]
    fn large_and_damaged_archives_are_refused() {
        let bytes = tar_gz(&[("a/big.json", &[b' '; 4096])]);
        assert!(unpack_within(&bytes, 4095).unwrap_err().contains("too large"));
        assert!(unpack(&bytes[..bytes.len() / 2]).is_err());
        assert!(unpack(b"<html>").unwrap_err().contains("not a .zip"));
        assert!(unpack(b"PK\x03\x04").is_err());
    }

    #[test]
    fn zip_files_are_read() {
        // Made with Python's zipfile: a stored file, a compressed one and a symbolic link.
        let files = unpack(include_bytes!("../tests/fixtures/mod_archive.zip")).unwrap();
        assert_eq!(files.keys().collect::<Vec<_>>(), ["data/items.json", "mod.toml"]);
        assert_eq!(files["mod.toml"], b"id = \"zipped\"\n");
        assert_eq!(files["data/items.json"], [b"{}".as_slice(), &[b' '; 500]].concat());
        let mut bytes = include_bytes!("../tests/fixtures/mod_archive.zip").to_vec();
        let at = bytes.windows(7).position(|part| part == b"\"zipped").unwrap();
        bytes[at] = b'Z';
        assert!(unpack(&bytes).unwrap_err().contains("is damaged"));
    }
}
