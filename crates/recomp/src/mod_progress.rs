//! Protects progress made with mods: remembers which mods a cartridge save was played with,
//! copies it before it is used without one of them, and leaves the mods out once after a start
//! that did not finish.
use crate::mods;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Beside the startup copies, which only go back two starts.
const COPIES: &str = "before-mod-changes";
const KEEP: usize = 10;
/// In the folder of mods, while the game starts with them.
const STARTING: &str = ".starting";
/// A game that gets this far is taken as started.
const START: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Used {
    pub id: String,
    #[serde(default)]
    pub version: String,
    /// For people.
    #[serde(default)]
    pub label: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Record {
    #[serde(default)]
    mods: Vec<Used>,
}

fn record_path(save: &Path) -> PathBuf {
    save.with_extension("mods.toml")
}

/// The mods of the last game with this save; none when nothing is known.
fn last(save: &Path) -> Vec<Used> {
    let text = std::fs::read_to_string(record_path(save)).unwrap_or_default();
    toml::from_str::<Record>(&text).unwrap_or_default().mods
}

/// Mods this progress was made with that are not among `ids`.
pub fn missing(save: &Path, ids: &[String]) -> Vec<String> {
    if !save.is_file() {
        return Vec::new();
    }
    last(save).into_iter().filter(|used| !ids.contains(&used.id)).map(|used| used.label).collect()
}

/// Read-only startup check: report whether the selected pack conflicts with
/// the item ownership proven for this cartridge save. Unknown provenance is
/// not promoted or assigned; save lifecycle integration and confirmation UI
/// remain separate.
pub fn item_ownership_conflict(save: &Path, active: Option<&crate::save_item_owners::Owners>) -> Result<Option<String>, String> {
    let ownership = if crate::save_mod_owners::has_record(save)? {
        crate::save_mod_owners::Locked::open(save)?.inspect()?.1.map(|ownership| ownership.items)
    } else {
        crate::save_item_owners::Locked::open(save)?.inspect()?.1
    };
    let Some(ownership) = ownership else { return Ok(None); };
    Ok(match crate::save_item_owners::compare(&ownership, active)? {
        crate::save_item_owners::Compatibility::Conflict { number, saved, active } =>
            Some(format!("Item {number:04} belongs to {saved:?} in this save, but the active pack assigns it to {active:?}")),
        crate::save_item_owners::Compatibility::Known(_) | crate::save_item_owners::Compatibility::Unknown(_) => None,
    })
}

/// Read-only startup diagnostic across existing numbered cartridge saves.
/// Missing slots are not inspected and unknown/unrecorded provenance remains
/// neutral, as in `item_ownership_conflict`.
pub fn item_ownership_slot_conflicts(
    saves: &crate::game_saves::GameSaves,
    active: &crate::save_item_owners::Owners,
) -> Result<Vec<(u8, String)>, String> {
    let mut conflicts = Vec::new();
    for slot in 1..=crate::game_saves::SLOT_COUNT {
        let save = saves.path(slot)?;
        if !save.is_file() {
            continue;
        }
        if let Some(conflict) = item_ownership_conflict(&save, Some(active))? {
            conflicts.push((slot, conflict));
        }
    }
    Ok(conflicts)
}

/// Record the selected mods after validating the save. Preserve a copy if a
/// mod is gone or has another version, and return the missing mods.
pub fn begin(save: &Path, used: &[Used]) -> Result<Vec<String>, String> {
    let before = last(save);
    let changed = before.iter().any(|old| !used.iter().any(|new| (&new.id, &new.version) == (&old.id, &old.version)));
    let ids: Vec<String> = used.iter().map(|used| used.id.clone()).collect();
    let gone = missing(save, &ids);
    if changed && save.is_file() {
        copy(save, SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs()))?;
    }
    // Only after the copy, so that a failure is tried again.
    if before != used {
        let text = toml::to_string(&Record { mods: used.to_vec() }).map_err(|e| e.to_string())?;
        crate::save_backups::atomic_write(&record_path(save), text.as_bytes(), true)?;
    }
    Ok(gone)
}

fn copy(save: &Path, time: u64) -> Result<(), String> {
    let folder = save.with_file_name("SaveBackups").join(COPIES);
    let error = |e: std::io::Error| format!("Cannot copy {} to {}: {e}", save.display(), folder.display());
    std::fs::create_dir_all(&folder).map_err(error)?;
    let stem = save.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    // Ten digits until the year 2286, so that names sort by time.
    let mut time = time;
    let path = loop {
        let candidate = folder.join(format!("{stem}.{time:010}.sav"));
        if !candidate.try_exists().map_err(error)? { break candidate; }
        time = time.checked_add(1).ok_or("Mod backup sequence exhausted")?;
    };
    crate::save_backups::copy_save_file(save, &path, None)?;
    let mine = |name: &str| name.strip_prefix(&format!("{stem}.")).and_then(|rest| rest.strip_suffix(".sav")).is_some_and(|time| time.len() == 10 && time.bytes().all(|b| b.is_ascii_digit()));
    let mut copies: Vec<PathBuf> = std::fs::read_dir(&folder).map_err(error)?.flatten().filter(|entry| mine(&entry.file_name().to_string_lossy())).map(|entry| entry.path()).collect();
    copies.sort();
    for old in copies.iter().rev().skip(KEEP) {
        let _ = crate::save_backups::retire_save_copy(old, false);
    }
    Ok(())
}

/// The mods that a start really uses, from the folder and the report of their compilation.
pub fn in_use(folder: &Path, report: &str) -> Vec<Used> {
    let found = mods::resolve(&[folder.into()]).unwrap_or_default();
    found.layers.iter().filter(|layer| mods::skipped(report, &layer.title()).is_none()).map(mods::Layer::used).collect()
}

/// Exists while the game starts with mods. A start that ends in order removes it.
pub struct Start {
    path: PathBuf,
    /// Locked, so that a second game can tell a start in progress from one that failed.
    file: Option<File>,
    since: Instant,
}

impl Start {
    /// `Err` says that the last start with mods did not finish. The next one tries them again.
    pub fn new(folder: &Path) -> Result<Self, ()> {
        let path = folder.join(STARTING);
        let mut start = Self { path, file: None, since: Instant::now() };
        if let Ok(old) = File::options().write(true).open(&start.path) {
            return match old.try_lock() {
                Ok(()) => {
                    drop(old);
                    let _ = std::fs::remove_file(&start.path);
                    Err(())
                }
                // Another game is starting now, and the file is its own.
                Err(_) => Ok(start),
            };
        }
        // Without this file the game starts as usual; it only cannot tell a failure later.
        start.file = File::create(&start.path).ok().filter(|file| file.try_lock().is_ok());
        Ok(start)
    }

    pub fn finished(&self) -> bool {
        self.since.elapsed() >= START
    }
}

impl Drop for Start {
    fn drop(&mut self) {
        if let Some(file) = self.file.take().filter(|_| !std::thread::panicking()) {
            drop(file);
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn used(id: &str, version: &str) -> Used {
        Used { id: id.into(), version: version.into(), label: format!("The {id}") }
    }
    fn copies(folder: &Path) -> Vec<Vec<u8>> {
        let mut paths: Vec<_> = std::fs::read_dir(folder.join("SaveBackups").join(COPIES)).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
        paths.sort();
        paths.iter().map(|path| std::fs::read(path).unwrap()).collect()
    }

    #[test]
    fn a_save_is_copied_before_it_loses_a_mod() {
        let folder = tempfile::tempdir().unwrap();
        let save = folder.path().join("ffta-mods.sav");
        // The first start has no save yet, and adding a mod harms nothing.
        assert_eq!(begin(&save, &[used("a", "1")]), Ok(vec![]));
        std::fs::write(&save, b"one").unwrap();
        assert_eq!(begin(&save, &[used("a", "1"), used("b", "1")]), Ok(vec![]));
        assert!(copies(folder.path()).is_empty());
        assert_eq!(missing(&save, &["b".into()]), ["The a"]);
        assert_eq!(begin(&save, &[used("b", "1")]), Ok(vec!["The a".to_string()]));
        assert_eq!(copies(folder.path()), [b"one"]);
        // Said once; the next start has nothing new.
        assert_eq!(begin(&save, &[used("b", "1")]), Ok(vec![]));
        assert_eq!(copies(folder.path()).len(), 1);
        std::fs::remove_dir_all(folder.path().join("SaveBackups")).unwrap();
        assert_eq!(begin(&save, &[used("b", "2")]), Ok(vec![]));
        assert_eq!(copies(folder.path()).len(), 1);
        // A record that cannot be read must not stop the game.
        std::fs::write(record_path(&save), "mods = 3").unwrap();
        assert_eq!(begin(&save, &[used("b", "2")]), Ok(vec![]));
        assert_eq!(std::fs::read(&save).unwrap(), b"one");
    }

    #[test]
    fn startup_item_ownership_reports_an_active_pack_conflict() {
        use sha2::{Digest, Sha256};
        let folder = tempfile::tempdir().unwrap();
        let save = folder.path().join("ffta-mods.sav");
        std::fs::write(&save, b"save").unwrap();
        let sha = Sha256::digest(std::fs::read(&save).unwrap())
            .iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        let name = save.file_name().unwrap().to_os_string();
        let mut record_name = name.clone();
        record_name.push(".item-owners.json");
        let record = save.with_file_name(record_name);
        std::fs::write(&record, serde_json::to_vec(&serde_json::json!({
            "schema": 1,
            "operation": "advance",
            "previous": null,
            "pending": {
                "sha256": sha,
                "ownership": {"state": "known", "items": {"601": "base"}}
            }
        })).unwrap()).unwrap();

        let active = crate::save_item_owners::Owners::from([ (601, "other".into()) ]);
        let conflict = item_ownership_conflict(&save, Some(&active)).unwrap().unwrap();
        assert!(conflict.contains("Item 0601"));
        assert!(conflict.contains("base"));
        assert!(conflict.contains("other"));
    }

    #[test]
    fn startup_item_ownership_does_not_report_unknown_or_unrecorded_saves() {
        use sha2::{Digest, Sha256};
        let folder = tempfile::tempdir().unwrap();
        let save = folder.path().join("ffta-mods.sav");
        std::fs::write(&save, b"save").unwrap();
        let active = crate::save_item_owners::Owners::from([(601, "other".into())]);

        assert_eq!(item_ownership_conflict(&save, Some(&active)).unwrap(), None);

        let record_name = save.file_name().unwrap().to_string_lossy().into_owned() + ".item-owners.json";
        let record = save.with_file_name(record_name);
        let sha = Sha256::digest(std::fs::read(&save).unwrap())
            .iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        std::fs::write(&record, serde_json::to_vec(&serde_json::json!({
            "schema": 1,
            "operation": "advance",
            "previous": null,
            "pending": {
                "sha256": sha,
                "ownership": {"state": "unknown", "items": {}}
            }
        })).unwrap()).unwrap();

        assert_eq!(item_ownership_conflict(&save, Some(&active)).unwrap(), None);
    }

    #[test]
    fn startup_item_ownership_reports_conflicts_for_existing_slots_only() {
        use sha2::{Digest, Sha256};
        let folder = tempfile::tempdir().unwrap();
        let base = folder.path().join("ffta-mods.sav");
        std::fs::write(&base, b"slot 1").unwrap();
        let slot2 = folder.path().join("ffta-mods-slot-02.sav");
        std::fs::write(&slot2, b"slot 2").unwrap();
        let sha = Sha256::digest(std::fs::read(&slot2).unwrap())
            .iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        let mut record_name = slot2.file_name().unwrap().to_os_string();
        record_name.push(".item-owners.json");
        std::fs::write(slot2.with_file_name(record_name), serde_json::to_vec(&serde_json::json!({
            "schema": 1,
            "operation": "advance",
            "previous": null,
            "pending": {
                "sha256": sha,
                "ownership": {"state": "known", "items": {"601": "base"}}
            }
        })).unwrap()).unwrap();

        let saves = crate::game_saves::GameSaves::new(&base);
        let active = crate::save_item_owners::Owners::from([(601, "other".into())]);
        let conflicts = item_ownership_slot_conflicts(&saves, &active).unwrap();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].0, 2);
        assert!(conflicts[0].1.contains("Item 0601"));
    }

    #[test]
    fn only_the_latest_copies_of_one_save_are_kept() {
        let folder = tempfile::tempdir().unwrap();
        let (save, other) = (folder.path().join("a.sav"), folder.path().join("a.b.sav"));
        std::fs::write(&other, b"other").unwrap();
        copy(&other, 1).unwrap();
        for time in 0..KEEP as u64 + 3 {
            std::fs::write(&save, [time as u8]).unwrap();
            copy(&save, time).unwrap();
        }
        let found = copies(folder.path());
        assert_eq!((found.len(), found.contains(&b"other".to_vec()), found.contains(&vec![2]), found.contains(&vec![3])), (KEEP + 1, true, false, true));
    }

    #[test]
    fn a_mod_update_copies_the_owned_save_with_its_record() {
        use crate::save_mod_owners::{Active, Locked};
        let folder = tempfile::tempdir().unwrap();
        let save = folder.path().join("ffta-mods.sav");
        let items = crate::save_item_owners::Owners::new();
        let characters = crate::save_character_owners::Owners::from([(95, gba_core::asset_pack::CharacterOwner {
            mod_id: "a".into(),
            key: "first".into(),
        })]);
        let active = Active { items: Some(&items), characters: Some(&characters), clan_capacity: gba_core::ffta_units::CLAN_SLOTS, paged_characters: false, race_binding: None, stock_race_transport: false };
        begin(&save, &[used("a", "1")]).unwrap();
        Locked::open(&save).unwrap().write(None, b"one", active, false).unwrap();
        begin(&save, &[used("a", "2")]).unwrap();
        let backup = std::fs::read_dir(folder.path().join("SaveBackups").join(COPIES)).unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.extension().is_some_and(|ext| ext == "sav"))
            .unwrap();
        let expected = Locked::open(&save).unwrap().inspect().unwrap();
        assert_eq!(Locked::open(&backup).unwrap().inspect().unwrap(), expected);
    }

    #[test]
    fn a_start_that_did_not_finish_is_noticed_once() {
        let folder = tempfile::tempdir().unwrap();
        let marker = folder.path().join(STARTING);
        let start = Start::new(folder.path()).unwrap_or_else(|_| panic!("nothing failed yet"));
        assert!(marker.exists() && !start.finished());
        // A second game at the same moment is no failure, and leaves the file alone.
        drop(Start::new(folder.path()).unwrap_or_else(|_| panic!("the first one is still starting")));
        assert!(marker.exists());
        drop(start);
        assert!(!marker.exists());
        // What a killed program leaves: the file without its lock.
        std::fs::write(&marker, b"").unwrap();
        assert!(Start::new(folder.path()).is_err());
        assert!(Start::new(folder.path()).is_ok());
    }
}
