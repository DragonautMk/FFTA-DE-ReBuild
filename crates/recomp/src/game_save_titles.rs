//! Private, portable display titles for a family of cartridge saves.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs::{self, File, OpenOptions}, io::Read, path::{Path, PathBuf}};

const MAX_TITLE_CHARS: usize = 80;
const MAX_METADATA_BYTES: u64 = 128 * 1024;

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Titles {
    schema: u8,
    titles: BTreeMap<u8, String>,
}

fn validate_slot(slot: u8) -> Result<(), String> {
    if (1..=super::SLOT_COUNT).contains(&slot) { Ok(()) }
    else { Err("Game save slot must be between 1 and 99".into()) }
}

fn validate_title(title: &str) -> Result<(), String> {
    if title.chars().count() > MAX_TITLE_CHARS || title.chars().any(char::is_control) {
        return Err("Save title must be at most 80 characters without control characters".into());
    }
    Ok(())
}

/// The full base filename prevents collisions between names with different extensions.
fn paths(base: &Path, debug_directory: Option<&Path>) -> Result<(PathBuf, PathBuf), String> {
    let name = base.file_name().ok_or("Save filename is missing")?;
    let root = debug_directory.unwrap_or_else(|| super::parent(base));
    let dir = root.join("SaveTitles");
    let mut filename = name.to_os_string();
    filename.push(".json");
    let metadata = dir.join(filename);
    let mut lock_name = name.to_os_string();
    lock_name.push(".lock");
    Ok((metadata, dir.join(lock_name)))
}

fn read(path: &Path) -> Result<Titles, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.file_type().is_file() => return Err("Save title metadata is not a regular file".into()),
        Ok(_) => (),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Titles { schema: 1, ..Titles::default() }),
        Err(e) => return Err(format!("Cannot inspect save title metadata: {e}")),
    }
    let mut bytes = Vec::new();
    File::open(path).map_err(|e| format!("Cannot open save title metadata: {e}"))?
        .take(MAX_METADATA_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_METADATA_BYTES { return Err("Save title metadata is too large".into()); }
    let data: Titles = serde_json::from_slice(&bytes).map_err(|e| format!("Invalid save title metadata: {e}"))?;
    if data.schema != 1 { return Err("Unsupported save title metadata schema".into()); }
    for (&slot, title) in &data.titles {
        validate_slot(slot)?;
        validate_title(title)?;
        if title.trim().is_empty() { return Err("Save title metadata contains an empty title".into()); }
    }
    Ok(data)
}

pub(super) fn title(base: &Path, debug_directory: Option<&Path>, slot: u8) -> Result<Option<String>, String> {
    validate_slot(slot)?;
    let (path, _) = paths(base, debug_directory)?;
    Ok(read(&path)?.titles.remove(&slot))
}

pub(super) fn rename(base: &Path, debug_directory: Option<&Path>, slot: u8, title: &str) -> Result<(), String> {
    validate_slot(slot)?;
    validate_title(title)?;
    let title = title.trim();
    let (path, lock_path) = paths(base, debug_directory)?;
    let dir = path.parent().ok_or("Save title directory is missing")?;
    fs::create_dir_all(dir).map_err(|e| format!("Cannot create save title directory: {e}"))?;
    if let Ok(metadata) = fs::symlink_metadata(&lock_path) {
        if !metadata.file_type().is_file() { return Err("Save title lock is not a regular file".into()); }
    }
    let lock = OpenOptions::new().read(true).write(true).create(true).open(&lock_path)
        .map_err(|e| format!("Cannot open save title lock: {e}"))?;
    lock.try_lock().map_err(|_| "Another save title update is in progress")?;
    let mut data = read(&path)?;
    if title.is_empty() { data.titles.remove(&slot); }
    else { data.titles.insert(slot, title.into()); }
    let bytes = serde_json::to_vec_pretty(&data).map_err(|e| e.to_string())?;
    super::super::save_backups::atomic_write(&path, &bytes, true)
        .map_err(|e| format!("Cannot write save title metadata: {e}"))
}
