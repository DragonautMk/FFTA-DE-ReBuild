//! `recomp assets`: export editable files from a verified dataset and build the compiled
//! pack that the game loads. Formats and rules: docs/asset_pack.md.
use gba_core::asset_pack::{self, AssetPack, EXTENSION_START};
use gba_core::rom_data::item_assets::{self, Item, ItemEdits};
use gba_core::rom_data::items::Items;
use gba_core::rom_data::script_text::ScriptText;
use gba_core::rom_data::text_assets::{Edits, Table, TextSources, LOCALES};
use gba_core::rom_data::text_catalogs::TextCatalogs;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const USAGE: &str =
    "recomp assets export <dataset> <folder> | build <dataset> <folder> <pack> | inspect <pack>";
const TEXT_SCHEMA: &str = "ffta-text-1";
const ITEMS_SCHEMA: &str = "ffta-items-1";
const ITEMS_FILE: &str = "data/items.json";
const INDEX_SCHEMA: &str = "ffta-assets-1";
const INDEX_FILE: &str = "assets.json";
const MAX_EDIT_FILE_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextFile {
    schema: String,
    locale: String,
    table: String,
    /// Four-digit entry number to markup.
    entries: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemsFile {
    schema: String,
    /// Four-digit item number to its fields.
    items: BTreeMap<String, Item>,
}

/// What an edit folder asks to change.
#[derive(Debug, Default, PartialEq)]
struct FolderEdits {
    text: Edits,
    items: ItemEdits,
}

#[derive(Serialize)]
struct Index {
    schema: &'static str,
    base_rom_sha256: String,
    dataset_sha256: String,
    tables: BTreeMap<String, usize>,
}

/// The manifest fields needed here; the full schema belongs to `rom_data`.
#[derive(Deserialize)]
struct Manifest {
    source_rom_sha256: String,
    resources: Vec<Resource>,
}
#[derive(Deserialize)]
struct Resource {
    id: String,
    path: String,
    sha256: String,
}

struct Dataset {
    rom_sha256: [u8; 32],
    sha256: [u8; 32],
    catalogs: TextCatalogs,
    script: ScriptText,
    items: Items,
}
impl Dataset {
    fn sources(&self) -> TextSources<'_> {
        TextSources { catalogs: &self.catalogs, script: &self.script }
    }
    /// English item name, and its entry in strings/names.
    fn item_name(&self, id: usize) -> Result<(String, u16), String> {
        let entry = self.items.records.get(id).ok_or("no such item")?.halfwords_00_06[0];
        let names = Table::from_name("strings/names").unwrap();
        Ok((self.sources().markup(names, 0, entry.into())?, entry))
    }
    /// Read only the resources used here, each checked against the dataset manifest.
    fn open(directory: &Path) -> Result<Self, String> {
        let path = directory.join("manifest.toml");
        let bytes = read(&path)?;
        let text = std::str::from_utf8(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let manifest: Manifest =
            toml::from_str(text).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self {
            rom_sha256: unhex(&manifest.source_rom_sha256)?,
            sha256: Sha256::digest(&bytes).into(),
            catalogs: manifest.load(directory, "text.catalogs").and_then(|value: TextCatalogs| value.validate().map(|()| value))?,
            items: manifest.load(directory, "gameplay.item-records").and_then(|value: Items| value.validate().map(|()| value))?,
            script: manifest.load(directory, "text.script-archives").and_then(|value: ScriptText| value.validate().map(|()| value))?,
        })
    }
}

impl Manifest {
    fn load<T: DeserializeOwned>(&self, directory: &Path, id: &str) -> Result<T, String> {
        let resource = self
            .resources
            .iter()
            .find(|r| r.id == id)
            .ok_or_else(|| format!("The dataset has no {id}; extract the European ROM again"))?;
        let path = directory.join(&resource.path);
        let bytes = read(&path)?;
        if hex(&Sha256::digest(&bytes)) != resource.sha256 {
            return Err(format!("{} does not match the dataset manifest", path.display()));
        }
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
    }
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))
}
fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn unhex(text: &str) -> Result<[u8; 32], String> {
    let bytes: Option<Vec<u8>> = (0..32)
        .map(|i| text.get(i * 2..i * 2 + 2).and_then(|v| u8::from_str_radix(v, 16).ok()))
        .collect();
    bytes
        .filter(|_| text.len() == 64)
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| format!("Invalid SHA-256 {text:?}"))
}
fn json(value: &impl Serialize) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn export(dataset: &Dataset, folder: &Path) -> Result<usize, String> {
    // An existing folder may hold someone's edits; never write over it.
    if folder.exists() {
        return Err(format!("{} already exists; choose a new folder", folder.display()));
    }
    let sources = dataset.sources();
    let mut tables = BTreeMap::new();
    let mut count = 0;
    for (language, locale) in LOCALES.iter().enumerate() {
        for table in Table::all() {
            let entries = (0..sources.entry_count(table, language))
                .map(|entry| Ok((format!("{entry:04}"), sources.markup(table, language, entry)?)))
                .collect::<Result<BTreeMap<_, _>, String>>()
                .map_err(|e| format!("{locale}/{}: {e}", table.name()))?;
            count += entries.len();
            tables.insert(table.name(), entries.len());
            let path = text_path(folder, locale, table);
            let parent = path.parent().unwrap();
            fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
            write(
                &path,
                &json(&TextFile {
                    schema: TEXT_SCHEMA.into(),
                    locale: (*locale).into(),
                    table: table.name(),
                    entries,
                })?,
            )?;
        }
    }
    let items = (1..dataset.items.records.len())
        .map(|id| {
            let item = item_assets::export(&dataset.items.records[id], dataset.item_name(id)?.0)
                .map_err(|e| format!("item {id:04}: {e}"))?;
            Ok((format!("{id:04}"), item))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    count += items.len();
    tables.insert("data/items".into(), items.len());
    fs::create_dir_all(folder.join("data"))
        .map_err(|e| format!("Cannot create {}: {e}", folder.join("data").display()))?;
    write(&folder.join(ITEMS_FILE), &json(&ItemsFile { schema: ITEMS_SCHEMA.into(), items })?)?;
    write(
        &folder.join(INDEX_FILE),
        &json(&Index {
            schema: INDEX_SCHEMA,
            base_rom_sha256: hex(&dataset.rom_sha256),
            dataset_sha256: hex(&dataset.sha256),
            tables,
        })?,
    )?;
    Ok(count)
}

fn text_path(folder: &Path, locale: &str, table: Table) -> PathBuf {
    folder.join("text").join(locale).join(format!("{}.json", table.name()))
}

/// Collect every file in an edit folder. Files are optional; unknown ones are errors,
/// so a misspelled name cannot be ignored silently.
fn read_edits(folder: &Path) -> Result<FolderEdits, Vec<String>> {
    let mut files = Vec::new();
    let mut errors = Vec::new();
    list_files(folder, &mut files).map_err(|e| vec![e])?;
    files.sort();
    let mut edits = FolderEdits::default();
    for path in files {
        let relative = path.strip_prefix(folder).unwrap_or(&path);
        if relative == Path::new(INDEX_FILE) {
            continue;
        }
        let result = if relative == Path::new(ITEMS_FILE) {
            read_items_file(&path).map(|items| edits.items = items)
        } else {
            read_text_file(folder, &path).map(|(key, entries)| {
                edits.text.insert(key, entries);
            })
        };
        if let Err(error) = result {
            errors.push(format!("{}: {error}", relative.display()));
        }
    }
    if errors.is_empty() { Ok(edits) } else { Err(errors) }
}

fn list_files(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let error = |e| format!("Cannot list {}: {e}", folder.display());
    for entry in fs::read_dir(folder).map_err(error)? {
        let entry = entry.map_err(error)?;
        if entry.file_type().map_err(error)?.is_dir() {
            list_files(&entry.path(), files)?;
        } else {
            files.push(entry.path());
        }
    }
    Ok(())
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > MAX_EDIT_FILE_BYTES {
        return Err("file is too large".into());
    }
    serde_json::from_slice(&read(path)?).map_err(|e| e.to_string())
}

fn numbered<T>(entries: BTreeMap<String, T>) -> Result<BTreeMap<usize, T>, String> {
    entries
        .into_iter()
        .map(|(key, value)| match key.parse::<usize>() {
            Ok(entry) if format!("{entry:04}") == key => Ok((entry, value)),
            _ => Err(format!("entry key {key:?} is not a four-digit number")),
        })
        .collect()
}

fn read_items_file(path: &Path) -> Result<ItemEdits, String> {
    let file: ItemsFile = read_json(path)?;
    if file.schema != ITEMS_SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {ITEMS_SCHEMA:?}", file.schema));
    }
    numbered(file.items)
}

#[allow(clippy::type_complexity)]
fn read_text_file(
    folder: &Path,
    path: &Path,
) -> Result<((Table, usize), BTreeMap<usize, String>), String> {
    let file: TextFile = read_json(path)?;
    if file.schema != TEXT_SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {TEXT_SCHEMA:?}", file.schema));
    }
    let language = LOCALES
        .iter()
        .position(|l| *l == file.locale)
        .ok_or_else(|| format!("unknown locale {:?}", file.locale))?;
    let table = Table::from_name(&file.table).ok_or_else(|| format!("unknown table {:?}", file.table))?;
    if text_path(folder, &file.locale, table) != path {
        return Err(format!("expected at text/{}/{}.json", file.locale, file.table));
    }
    Ok(((table, language), numbered(file.entries)?))
}

fn build(dataset: &Dataset, folder: &Path) -> Result<Vec<u8>, Vec<String>> {
    let edits = read_edits(folder)?;
    let text = dataset.sources().build(&edits.text);
    let items = item_assets::build(&dataset.items, &edits.items, |id| dataset.item_name(id));
    let segments = match (text, items) {
        (Ok(text), Ok(items)) => [text, items].concat(),
        (text, items) => {
            return Err([text.err(), items.err()].into_iter().flatten().flatten().collect())
        }
    };
    asset_pack::encode(dataset.rom_sha256, dataset.sha256, segments).map_err(|e| vec![e])
}

fn build_folder(dataset: &Path, folder: &Path) -> Result<Vec<u8>, String> {
    build(&Dataset::open(dataset)?, folder).map_err(|errors| {
        format!("{}: {} problem(s):\n  {}", folder.display(), errors.len(), errors.join("\n  "))
    })
}

pub fn load(path: &Path) -> Result<Arc<AssetPack>, String> {
    AssetPack::decode(&read(path)?)
        .map(Arc::new)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Attach what `--assets` names: a built pack, or a folder of editable files compiled from
/// `dataset` now. Folders are the form to distribute; a pack only fits one game version.
pub fn attach(
    machine: &mut gba_core::Machine,
    path: &Path,
    dataset: Option<&Path>,
) -> Result<(), String> {
    let pack = if path.is_dir() {
        let dataset = dataset.ok_or("An asset folder needs the extracted game data")?;
        Arc::new(AssetPack::decode(&build_folder(dataset, path)?)?)
    } else {
        load(path)?
    };
    println!("ASSET_PACK id={} segments={}", pack.id(), pack.segments().len());
    machine.bus.set_asset_pack(Some(pack)).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn report_usage(machine: &gba_core::Machine) {
    if let Some(pack) = machine.bus.asset_pack() {
        println!("ASSET_PACK_USE id={} bytes_read={}", pack.id(), pack.bytes_read());
    }
}

pub fn cmd(args: &[String]) -> Result<(), String> {
    let arguments: Vec<&str> = args.iter().map(String::as_str).collect();
    match arguments[..] {
        ["export", dataset, folder] => {
            let count = export(&Dataset::open(Path::new(dataset))?, Path::new(folder))?;
            println!("Exported {count} entries to {folder}");
        }
        ["build", dataset, folder, output] => {
            let pack = build_folder(Path::new(dataset), Path::new(folder))?;
            // Written beside the target and renamed, so a failure keeps the last working pack.
            let temporary = PathBuf::from(format!("{output}.partial"));
            write(&temporary, &pack)?;
            fs::rename(&temporary, output).map_err(|e| format!("Cannot write {output}: {e}"))?;
            let pack = AssetPack::decode(&pack)?;
            println!("Built {output}: {} segments, id {}", pack.segments().len(), pack.id());
        }
        ["inspect", path] => {
            let pack = load(Path::new(path))?;
            println!("id              {}", pack.id());
            println!("base ROM        {}", hex(pack.rom_sha256()));
            println!("dataset         {}", hex(pack.dataset_sha256()));
            println!("payload bytes   {}", pack.payload_bytes());
            for (offset, bytes) in pack.segments() {
                let area = if offset >= EXTENSION_START { "added" } else { "replaced" };
                println!("{offset:08x}  {:>7} bytes  {area}", bytes.len());
            }
        }
        _ => return Err(format!("usage: {USAGE}")),
    }
    Ok(())
}

#[cfg(test)]
#[path = "assets_tests.rs"]
mod tests;
