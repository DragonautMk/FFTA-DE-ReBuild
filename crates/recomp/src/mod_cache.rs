//! Compiled mods kept between starts, so the extracted data is only read when something changed.
use crate::asset_files;
use crate::assets::{hex, write};
use crate::mods::Resolved;
use gba_core::asset_pack::AssetPack;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Packs to keep; a player changes between few sets of mods.
const KEEP: usize = 8;

/// The place of one set of mods, for one program and one cartridge.
pub struct Entry {
    folder: PathBuf,
    key: String,
}

impl Entry {
    /// `None` when the mods or the program cannot be read; compiling them tells why.
    pub fn new(root: &Path, program: &[u8], rom: &[u8], mods: &Resolved) -> Option<Self> {
        let mut hash = Sha256::new();
        let mut add = |bytes: &[u8]| {
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(bytes);
        };
        add(program);
        add(&Sha256::digest(rom));
        // Order, descriptions and the mods already left out.
        add(format!("{mods:?}").as_bytes());
        for layer in &mods.layers {
            for (name, bytes) in asset_files::read_folder(&layer.folder).ok()? {
                add(name.as_bytes());
                add(&bytes);
            }
            add(b"end");
        }
        Some(Self { folder: root.join("mods"), key: hex(&hash.finalize()) })
    }

    fn file(&self, kind: &str) -> PathBuf {
        self.folder.join(format!("{}.{kind}", self.key))
    }

    /// The pack and the report of when it was compiled.
    pub fn load(&self) -> Option<(AssetPack, String)> {
        let pack = AssetPack::decode(&fs::read(self.file("pack")).ok()?).ok()?;
        let report = fs::read_to_string(self.file("txt")).ok()?;
        // Keeps the sets in use away from the cleanup.
        let _ = fs::File::options().append(true).open(self.file("pack")).and_then(|f| f.set_modified(SystemTime::now()));
        Some((pack, report))
    }

    pub fn store(&self, pack: &[u8], report: &str) -> Result<(), String> {
        fs::create_dir_all(&self.folder).map_err(|e| format!("Cannot create {}: {e}", self.folder.display()))?;
        // The pack comes last: without it the entry does not count.
        for (kind, bytes) in [("txt", report.as_bytes()), ("pack", pack)] {
            let temporary = self.folder.join(format!("{}.{kind}.{}", self.key, std::process::id()));
            write(&temporary, bytes)?;
            fs::rename(&temporary, self.file(kind)).map_err(|e| format!("Cannot write {}: {e}", self.file(kind).display()))?;
        }
        self.clean();
        Ok(())
    }

    /// Delete the packs used longest ago. Only files with a name made here are touched.
    fn clean(&self) {
        let mut packs: Vec<(SystemTime, PathBuf)> = fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                let key = path.file_stem().and_then(|name| name.to_str()).unwrap_or_default();
                path.extension().is_some_and(|e| e == "pack") && key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit())
            })
            .filter_map(|path| Some((fs::metadata(&path).ok()?.modified().ok()?, path)))
            .collect();
        packs.sort();
        for (_, path) in packs.iter().rev().skip(KEEP) {
            let _ = fs::remove_file(path);
            let _ = fs::remove_file(path.with_extension("txt"));
        }
    }
}

/// Identity of the running program: another build may compile the same files differently.
pub fn program() -> Option<Vec<u8>> {
    let path = std::env::current_exe().ok()?;
    let data = fs::metadata(&path).ok()?;
    let changed = data.modified().ok()?.duration_since(SystemTime::UNIX_EPOCH).ok()?;
    Some(format!("{} {} {}", env!("CARGO_PKG_VERSION"), data.len(), changed.as_nanos()).into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mods;
    use gba_core::asset_pack::encode;

    #[test]
    fn a_set_is_found_again_until_something_changes() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("sample");
        let file = folder.join("data/jobs.json");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let set = |content: &str, program: &[u8], rom: &[u8]| {
            fs::write(&file, content).unwrap();
            let mods = mods::resolve(&[folder.clone()]).unwrap();
            Entry::new(root.path(), program, rom, &mods).unwrap()
        };
        let first = set("{}", b"1", b"rom");
        assert!(first.load().is_none());
        let pack = encode([1; 32], [2; 32], vec![]).unwrap();
        first.store(&pack, "Mod 1\n").unwrap();
        let (found, report) = set("{}", b"1", b"rom").load().unwrap();
        assert_eq!((found.dataset_sha256(), report.as_str()), (&[2; 32], "Mod 1\n"));
        for other in [set("{ }", b"1", b"rom"), set("{}", b"2", b"rom"), set("{}", b"1", b"mor")] {
            assert!(other.load().is_none());
        }
        // A damaged pack is compiled again.
        fs::write(first.file("pack"), b"no").unwrap();
        assert!(first.load().is_none());
        first.store(&pack, "").unwrap();
        let foreign = first.folder.join("notes.pack");
        fs::write(&foreign, b"mine").unwrap();
        for i in 0..KEEP + 2 {
            set(&" ".repeat(i + 1), b"1", b"rom").store(&pack, "").unwrap();
        }
        assert!(foreign.exists() && first.load().is_none());
        assert_eq!(fs::read_dir(&first.folder).unwrap().count(), KEEP * 2 + 1);
    }
}
