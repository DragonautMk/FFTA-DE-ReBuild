//! `recomp assets`: export editable files from a verified dataset and build the compiled
//! pack that the game loads. Formats and rules: docs/asset_pack.md.
use crate::asset_files::{self, FolderEdits};
use crate::{mod_cache, mods, rom_data};
use gba_core::asset_pack::{self, AssetPack, Extension, EXTENSION_START};
use gba_core::rom_data::item_assets;
use gba_core::rom_data::ability_assets::{AbilityLists, Names};
use gba_core::rom_data::battle_assets::Battles;
use gba_core::rom_data::color_mode_palettes::ColorModePalettes;
use gba_core::rom_data::conditional_descriptor_banks::DescriptorBanks;
use gba_core::rom_data::encounter_headers::EncounterHeaders;
use gba_core::rom_data::encounter_unit_templates::EncounterUnitTemplates;
use gba_core::rom_data::event_records12::EventRecords12;
use gba_core::rom_data::indexed_graphics::IndexedGraphics;
use gba_core::rom_data::item_links::Links;
use gba_core::rom_data::items::Items;
use gba_core::rom_data::metadata14::Metadata14;
use gba_core::rom_data::metadata28::Metadata28;
use gba_core::rom_data::metadata52::Metadata52;
use gba_core::rom_data::mission_records70::Records70;
use gba_core::rom_data::obj_graphics::Graphics;
use gba_core::rom_data::obj_lists::Lists;
use gba_core::rom_data::palette_assets;
use gba_core::rom_data::portrait_assets::Portraits;
use gba_core::rom_data::record_assets::{self, RecordTable, Value, ABILITIES, CHARACTERS, JOBS, MISSIONS};
use gba_core::rom_data::script_text::ScriptText;
use gba_core::rom_data::text_assets::{Table, TextSources};
use gba_core::rom_data::text_catalogs::TextCatalogs;
use serde::{de::DeserializeOwned, Deserialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const USAGE: &str =
    "recomp assets export <dataset> <folder> | build <dataset> <folder>... <pack> | check <dataset> <folder>... | inspect <pack>";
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

pub struct Dataset {
    pub rom_sha256: [u8; 32],
    pub sha256: [u8; 32],
    catalogs: TextCatalogs,
    script: ScriptText,
    pub items: Items,
    pub palettes: ColorModePalettes,
    pub portraits: Portraits,
    pub ability_lists: AbilityLists,
    pub battles: Battles,
    /// Source bytes of each record table, in `record_assets::TABLES` order.
    pub records: [Vec<u8>; 4],
}
impl Dataset {
    pub fn sources(&self) -> TextSources<'_> {
        TextSources { catalogs: &self.catalogs, script: &self.script }
    }
    /// English name of a record, the label shown beside its number.
    pub fn record_name(&self, table: &RecordTable, source: &[u8], id: usize) -> Result<String, String> {
        let entry = table.name_entry(source, id).ok_or("no such record")?;
        if table.id == CHARACTERS.id && entry == 0 {
            return Ok(String::new());
        }
        self.sources().markup(Table::from_name(table.names).unwrap(), 0, entry)
    }
    /// English item name, and its entry in strings/names.
    pub fn item_name(&self, id: usize) -> Result<(String, u16), String> {
        let entry = self.items.records.get(id).ok_or("no such item")?.halfwords_00_06[0];
        let names = Table::from_name("strings/names").unwrap();
        Ok((self.sources().markup(names, 0, entry.into())?, entry))
    }
    /// Read only the resources used here, each checked against the dataset manifest.
    pub fn open(directory: &Path) -> Result<Self, String> {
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
        let items: Items = manifest.load(directory, "gameplay.item-records")?;
        items.validate()?;
        let (ability_lists, battles) = {
            let sources = TextSources { catalogs: &catalogs, script: &script };
            let english = |table: &str, entry| sources.markup(Table::from_name(table).unwrap(), 0, entry);
            let jobs = jobs.source_bytes();
            let job_names = (0..JOBS.count)
                .map(|id| JOBS.name_entry(&jobs, id).map_or(Ok(String::new()), |entry| english(JOBS.names, entry)))
                .collect::<Result<_, _>>()?;
            let units: EncounterUnitTemplates = manifest.load(directory, "gameplay.encounter-unit-templates")?;
            let headers: EncounterHeaders = manifest.load(directory, "gameplay.encounter-headers")?;
            let events: EventRecords12 = manifest.load(directory, "gameplay.event-records12")?;
            let banks: DescriptorBanks = manifest.load(directory, "gameplay.conditional-descriptor-banks")?;
            units.validate()?;
            headers.validate()?;
            events.validate()?;
            banks.validate()?;
            let labels = mission_labels(&missions.source_bytes(), &events, headers.headers.len(), english)?;
            let links: Links = manifest.load(directory, "gameplay.item-links")?;
            links.validate()?;
            let mut set_items = vec![String::new(); links.records.len()];
            for item in items.records.iter().skip(1) {
                let name = english("strings/names", item.halfwords_00_06[0].into())?;
                if let Some(label) = item.byte(item_assets::ABILITY_SET).and_then(|set| set_items.get_mut(usize::from(set))) {
                    label.push_str(if label.is_empty() { "" } else { ", " });
                    label.push_str(&name);
                }
            }
            let ability_name = |entry| english("strings/menu_labels", entry);
            (
                AbilityLists::new(&banks, jobs, job_names, &links, set_items, ability_name)?,
                Battles::new(&units, &headers, people.clone(), labels)?,
            )
        };
        Ok(Self {
            records: [jobs.source_bytes(), abilities.source_bytes(), missions.source_bytes(), people],
            rom_sha256: unhex(&manifest.source_rom_sha256)?,
            sha256: Sha256::digest(&bytes).into(),
            catalogs,
            portraits,
            ability_lists,
            battles,
            items,
            palettes: manifest.load(directory, "graphics.color-mode-palettes").and_then(|value: ColorModePalettes| value.validate().map(|()| value))?,
            script,
        })
    }
}

/// For each battle, from 0, the names of the missions whose event leads to it.
fn mission_labels(
    missions: &[u8],
    events: &EventRecords12,
    battles: usize,
    english: impl Fn(&str, usize) -> Result<String, String>,
) -> Result<Vec<String>, String> {
    let mut labels = vec![String::new(); battles + 1];
    for (id, mission) in missions.chunks_exact(MISSIONS.record_bytes).enumerate() {
        let (Some(entry), Some(event)) =
            (MISSIONS.name_entry(missions, id), events.records.get(usize::from(mission[0x45])))
        else {
            continue;
        };
        // Battle 0 is none.
        if let Some(label) = labels.get_mut(usize::from(event.primary02)).filter(|_| event.primary02 != 0) {
            let name = english(MISSIONS.names, entry)?;
            if !label.is_empty() {
                label.push_str(", ");
            }
            label.push_str(&name);
        }
    }
    Ok(labels)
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

pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))
}
pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}
pub fn hex(bytes: &[u8]) -> String {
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
pub fn load(path: &Path) -> Result<Arc<AssetPack>, String> {
    AssetPack::decode(&read(path)?)
        .map(Arc::new)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Compile edits. Every family reports its problems before the build stops.
pub fn build(dataset: &Dataset, edits: &FolderEdits) -> Result<Vec<u8>, Vec<String>> {
    let mut extension = Extension::default();
    let mut parts = vec![
        dataset.sources().build(&edits.text, &mut extension),
        item_assets::build(&dataset.items, &edits.items, |id| dataset.item_name(id)),
        palette_assets::build(&dataset.palettes, &edits.palettes),
        dataset.portraits.build(&edits.portrait_images, &edits.portraits, &mut extension),
    ];
    // The AP cost of an ability is used where the race lists repeat it.
    let costs = edits.records.get(ABILITIES.id).into_iter().flatten().filter_map(|(id, edit)| match edit.get("ap_cost") {
        Some(Value::Number(cost)) if ABILITIES.changes(&dataset.records[1], *id, "ap_cost", *cost) => Some((*id, (*cost / 10) as u8)),
        _ => None,
    });
    let original = &dataset.ability_lists;
    match original.build(&edits.ability_lists, &costs.collect()) {
        Ok((edited, segments)) => {
            parts.push(Ok(segments));
            parts.push(dataset.battles.build(&Names { original, edited: &edited }, &edits.battles));
        }
        Err(errors) => {
            parts.push(Err(errors));
            parts.push(dataset.battles.build(&Names { original, edited: original }, &edits.battles));
        }
    }
    for (table, source) in record_assets::TABLES.iter().zip(&dataset.records) {
        if let Some(edits) = edits.records.get(table.id) {
            parts.push(table.build(source, edits, |id| dataset.record_name(table, source, id)));
        }
    }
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

/// Attach what `--assets` names: one built pack, or folders of editable files. Folders are the
/// form to distribute; a pack only fits one game version. They are compiled from the extracted
/// data when something changed, and otherwise taken from the previous start.
pub fn attach(
    machine: &mut gba_core::Machine,
    paths: &[PathBuf],
    dataset: Option<&Path>,
    status: bool,
) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let pack = if paths.iter().any(|path| path.is_dir()) {
        let mods = mods::resolve(paths)?;
        let entry = match (rom_data::storage_root(), mod_cache::program()) {
            (Ok(root), Some(program)) => mod_cache::Entry::new(&root, &program, &machine.bus.rom, &mods),
            _ => None,
        };
        let (pack, report) = match entry.as_ref().and_then(|entry| entry.load()) {
            Some(found) => found,
            None => {
                let prepared;
                let directory = match dataset {
                    Some(directory) => directory,
                    None => {
                        prepared = rom_data::prepare_startup(&machine.bus.rom, status)?;
                        prepared.directory()
                    }
                };
                let result = mods::compile(&Dataset::open(directory)?, mods)?;
                let report = result.report();
                // The game can start without it; the next start compiles again.
                if let Some(Err(error)) = entry.map(|entry| entry.store(&result.pack, &report)) {
                    eprintln!("Compiled mods were not kept: {error}");
                }
                (AssetPack::decode(&result.pack)?, report)
            }
        };
        print!("{report}");
        Arc::new(pack)
    } else if let [path] = paths {
        load(path)?
    } else {
        return Err("Only folders can be combined; use one pack alone".into());
    };
    println!("ASSET_PACK id={} segments={}", pack.id(), pack.segments().len());
    machine.bus.set_asset_pack(Some(pack))
}

pub fn report_usage(machine: &gba_core::Machine) {
    if let Some(pack) = machine.bus.asset_pack() {
        println!("ASSET_PACK_USE id={} bytes_read={}", pack.id(), pack.bytes_read());
    }
}

fn compile(dataset: &str, folders: &[&str]) -> Result<mods::Compiled, String> {
    let folders: Vec<PathBuf> = folders.iter().map(PathBuf::from).collect();
    if let Some(file) = folders.iter().find(|path| !path.is_dir()) {
        return Err(format!("{} is not a folder", file.display()));
    }
    mods::compile(&Dataset::open(Path::new(dataset))?, mods::resolve(&folders)?)
}

pub fn cmd(args: &[String]) -> Result<(), String> {
    let arguments: Vec<&str> = args.iter().map(String::as_str).collect();
    match arguments[..] {
        ["export", dataset, folder] => {
            let count = asset_files::export(&Dataset::open(Path::new(dataset))?, Path::new(folder))?;
            println!("Exported {count} entries to {folder}");
        }
        ["build", dataset, ref folders @ .., output] if !folders.is_empty() => {
            let result = compile(dataset, folders)?;
            print!("{}", result.report());
            // Written beside the target and renamed, so a failure keeps the last working pack.
            let temporary = PathBuf::from(format!("{output}.partial"));
            write(&temporary, &result.pack)?;
            fs::rename(&temporary, output).map_err(|e| format!("Cannot write {output}: {e}"))?;
            let pack = AssetPack::decode(&result.pack)?;
            println!("Built {output}: {} segments, id {}", pack.segments().len(), pack.id());
        }
        ["check", dataset, ref folders @ ..] if !folders.is_empty() => {
            let result = compile(dataset, folders)?;
            print!("{}", result.report());
            if !result.skipped.is_empty() {
                return Err(format!("{} mod(s) would be skipped", result.skipped.len()));
            }
            println!("No problems found");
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
