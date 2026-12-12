//! `recomp assets`: export editable files from a verified dataset and build the compiled
//! pack that the game loads. Formats and rules: docs/asset_pack.md.
use crate::asset_images;
use gba_core::asset_pack::{self, AssetPack, Extension, EXTENSION_START};
use gba_core::rom_data::item_assets::{self, Item, ItemEdits};
use gba_core::rom_data::color_mode_palettes::ColorModePalettes;
use gba_core::rom_data::indexed_graphics::IndexedGraphics;
use gba_core::rom_data::items::Items;
use gba_core::rom_data::metadata14::Metadata14;
use gba_core::rom_data::metadata28::Metadata28;
use gba_core::rom_data::metadata52::Metadata52;
use gba_core::rom_data::mission_records70::Records70;
use gba_core::rom_data::obj_graphics::Graphics;
use gba_core::rom_data::obj_lists::Lists;
use gba_core::rom_data::palette_assets::{self, Palettes};
use gba_core::rom_data::portrait_assets::{self, Details, Image, Images, Portraits};
use gba_core::rom_data::record_assets::{self, RecordEdits, RecordTable, CHARACTERS, JOBS};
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
const PALETTES_FILE: &str = "data/palettes.json";
const PORTRAITS_FILE: &str = "data/portraits.json";
const PORTRAITS_FOLDER: &str = "graphics/portraits";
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

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PalettesFile {
    schema: String,
    palettes: Palettes,
}

#[derive(Serialize, Deserialize)]
struct PortraitsFile {
    schema: String,
    #[serde(flatten)]
    details: Details,
}

/// What an edit folder asks to change.
#[derive(Debug, Default, PartialEq)]
struct FolderEdits {
    text: Edits,
    items: ItemEdits,
    palettes: Palettes,
    portraits: Details,
    portrait_images: Images,
    /// By table ID: jobs, abilities, missions, characters.
    records: BTreeMap<&'static str, RecordEdits>,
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
    palettes: ColorModePalettes,
    portraits: Portraits,
    /// Source bytes of each record table, in `record_assets::TABLES` order.
    records: [Vec<u8>; 4],
}
impl Dataset {
    fn sources(&self) -> TextSources<'_> {
        TextSources { catalogs: &self.catalogs, script: &self.script }
    }
    /// English name of a record, the label shown beside its number.
    fn record_name(&self, table: &RecordTable, source: &[u8], id: usize) -> Result<String, String> {
        let entry = table.name_entry(source, id).ok_or("no such record")?;
        if table.id == CHARACTERS.id && entry == 0 {
            return Ok(String::new());
        }
        self.sources().markup(Table::from_name(table.names).unwrap(), 0, entry)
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
        let jobs: Metadata52 = manifest.load(directory, "gameplay.linked-metadata52")?;
        let abilities: Metadata28 = manifest.load(directory, "gameplay.linked-metadata28")?;
        let missions: Records70 = manifest.load(directory, "gameplay.mission-records70")?;
        jobs.validate()?;
        abilities.validate()?;
        missions.validate()?;
        let catalogs: TextCatalogs = manifest.load(directory, "text.catalogs")?;
        catalogs.validate()?;
        let script: ScriptText = manifest.load(directory, "text.script-archives")?;
        script.validate()?;
        let graphics: Graphics = manifest.load(directory, "graphics.obj-custom-banks")?;
        let lists: Lists = manifest.load(directory, "graphics.obj-static-lists")?;
        let indexed: IndexedGraphics = manifest.load(directory, "graphics.indexed-archives")?;
        let characters: Metadata14 = manifest.load(directory, "gameplay.linked-metadata14")?;
        characters.validate()?;
        let portraits = {
            let sources = TextSources { catalogs: &catalogs, script: &script };
            let english = |table: &str, entry| sources.markup(Table::from_name(table).unwrap(), 0, entry);
            let jobs = jobs.source_bytes();
            Portraits::new(
                &graphics,
                &lists,
                &indexed,
                &jobs,
                &characters,
                |id| match JOBS.name_entry(&jobs, id) {
                    Some(entry) => english(JOBS.names, entry),
                    None => Ok("-".into()),
                },
                |entry| english("strings/story_names", entry),
            )?
        };
        let mut people = vec![0; characters.first_id as usize * CHARACTERS.record_bytes];
        people.extend(characters.records.iter().flat_map(|r| r.source_bytes()));
        Ok(Self {
            records: [jobs.source_bytes(), abilities.source_bytes(), missions.source_bytes(), people],
            rom_sha256: unhex(&manifest.source_rom_sha256)?,
            sha256: Sha256::digest(&bytes).into(),
            catalogs,
            portraits,
            items: manifest.load(directory, "gameplay.item-records").and_then(|value: Items| value.validate().map(|()| value))?,
            palettes: manifest.load(directory, "graphics.color-mode-palettes").and_then(|value: ColorModePalettes| value.validate().map(|()| value))?,
            script,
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
    let palettes = palette_assets::export(&dataset.palettes)?;
    count += palettes.len();
    tables.insert("data/palettes".into(), palettes.len());
    write(
        &folder.join(PALETTES_FILE),
        &json(&PalettesFile { schema: palette_assets::SCHEMA.into(), palettes })?,
    )?;
    let details = dataset.portraits.export_details();
    count += details.palettes.len();
    tables.insert("data/portraits".into(), details.palettes.len());
    write(
        &folder.join(PORTRAITS_FILE),
        &json(&PortraitsFile { schema: portrait_assets::SCHEMA.into(), details })?,
    )?;
    fs::create_dir_all(folder.join(PORTRAITS_FOLDER))
        .map_err(|e| format!("Cannot create {}: {e}", folder.join(PORTRAITS_FOLDER).display()))?;
    let images = dataset.portraits.export_images();
    count += images.len();
    tables.insert(PORTRAITS_FOLDER.into(), images.len());
    for (id, image) in &images {
        write(&folder.join(portrait_assets::image_name(*id)), &asset_images::encode(image)?)?;
    }
    for (table, source) in record_assets::TABLES.iter().zip(&dataset.records) {
        let mut entries = BTreeMap::new();
        for id in (0..table.count).filter(|id| table.name_entry(source, *id).is_some()) {
            let place = |e| format!("{} {id:04}: {e}", table.id);
            let name = dataset.record_name(table, source, id).map_err(place)?;
            if let Some(fields) = table.export(source, id, &name).map_err(place)? {
                entries.insert(format!("{id:04}"), fields);
            }
        }
        count += entries.len();
        tables.insert(format!("data/{}", table.id), entries.len());
        let value = serde_json::json!(table.schema);
        // Written by hand to keep the schema first and the fields in table order.
        let text = format!(
            "{{\n  \"schema\": {value},\n  \"{}\": {}\n}}\n",
            table.id,
            String::from_utf8(json(&entries)?).unwrap().trim_end().replace('\n', "\n  ")
        );
        write(&folder.join(record_path(table)), text.as_bytes())?;
    }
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

fn record_path(table: &RecordTable) -> PathBuf {
    Path::new("data").join(format!("{}.json", table.id))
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
        let records = record_assets::TABLES.iter().find(|t| relative == record_path(t));
        let result = if let Some(table) = records {
            read_records_file(table, &path).map(|records| {
                edits.records.insert(table.id, records);
            })
        } else if relative == Path::new(ITEMS_FILE) {
            read_items_file(&path).map(|items| edits.items = items)
        } else if relative == Path::new(PALETTES_FILE) {
            read_palettes_file(&path).map(|palettes| edits.palettes = palettes)
        } else if relative == Path::new(PORTRAITS_FILE) {
            read_portraits_file(&path).map(|details| edits.portraits = details)
        } else if relative.starts_with(PORTRAITS_FOLDER) {
            read_portrait_image(relative, &path).map(|(id, image)| {
                edits.portrait_images.insert(id, image);
            })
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

fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > MAX_EDIT_FILE_BYTES {
        return Err("file is too large".into());
    }
    read(path)
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    serde_json::from_slice(&read_limited(path)?).map_err(|e| e.to_string())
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

fn read_records_file(table: &RecordTable, path: &Path) -> Result<RecordEdits, String> {
    let mut file: BTreeMap<String, serde_json::Value> = read_json(path)?;
    match file.remove("schema") {
        Some(serde_json::Value::String(schema)) if schema == table.schema => {}
        Some(schema) => {
            return Err(format!("schema {schema} is not supported; expected {:?}", table.schema))
        }
        None => return Err("missing field `schema`".into()),
    }
    let records = file.remove(table.id).ok_or_else(|| format!("missing field `{}`", table.id))?;
    if let Some(field) = file.keys().next() {
        return Err(format!("unknown field `{field}`"));
    }
    numbered(serde_json::from_value(records).map_err(|e| e.to_string())?)
}

fn read_items_file(path: &Path) -> Result<ItemEdits, String> {
    let file: ItemsFile = read_json(path)?;
    if file.schema != ITEMS_SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {ITEMS_SCHEMA:?}", file.schema));
    }
    numbered(file.items)
}

fn read_palettes_file(path: &Path) -> Result<Palettes, String> {
    let file: PalettesFile = read_json(path)?;
    if file.schema != palette_assets::SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, palette_assets::SCHEMA));
    }
    Ok(file.palettes)
}

fn read_portraits_file(path: &Path) -> Result<Details, String> {
    let file: PortraitsFile = read_json(path)?;
    if file.schema != portrait_assets::SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, portrait_assets::SCHEMA));
    }
    Ok(file.details)
}

fn read_portrait_image(relative: &Path, path: &Path) -> Result<(usize, Image), String> {
    let id = path.file_stem().and_then(|stem| stem.to_str()?.parse().ok());
    let id = id
        .filter(|id| relative == Path::new(&portrait_assets::image_name(*id)))
        .ok_or("expected a four-digit portrait number, like 0000.png")?;
    Ok((id, asset_images::decode(&read_limited(path)?)?))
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
    let mut extension = Extension::default();
    let mut parts = vec![
        dataset.sources().build(&edits.text, &mut extension),
        item_assets::build(&dataset.items, &edits.items, |id| dataset.item_name(id)),
        palette_assets::build(&dataset.palettes, &edits.palettes),
        dataset.portraits.build(&edits.portrait_images, &edits.portraits, &mut extension),
    ];
    for (table, source) in record_assets::TABLES.iter().zip(&dataset.records) {
        if let Some(edits) = edits.records.get(table.id) {
            parts.push(table.build(source, edits, |id| dataset.record_name(table, source, id)));
        }
    }
    // Every family reports its problems before the build stops.
    let (mut segments, mut errors) = (Vec::new(), Vec::new());
    for part in parts {
        match part {
            Ok(part) => segments.extend(part),
            Err(part) => errors.extend(part),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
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
