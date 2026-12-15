//! Several mods at once: their descriptions, load order, and the combination of their files
//! field by field. Rules for authors: docs/modding.md.
use crate::asset_files::{self, Files};
use crate::asset_images;
use crate::assets::{self, Dataset};
use crate::mod_info;
use gba_core::rom_data::{audio_assets, instrument_assets};
use gba_core::rom_data::event_assets;
use gba_core::rom_data::portrait_assets::Image;
use gba_core::rom_data::sprite_assets;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const MANIFEST: &str = "mod.toml";
/// In a folder of mods: which ones to use, in load order.
const LIST: &str = "mods.toml";
const MAX_LINES: usize = 40;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    id: String,
    /// Level of the mod API it was written for; see `mod_info::MOD_API`.
    api: Option<i64>,
    name: Option<String>,
    version: Option<String>,
    author: Option<String>,
    description: Option<String>,
    /// Game version the mod was made for. Only the European one exists today.
    game: Option<String>,
    /// Mods that must be present. They load first.
    #[serde(default)]
    requires: Vec<String>,
    /// Mods that load first when they are present.
    #[serde(default)]
    after: Vec<String>,
    /// Mods that cannot be used together with this one.
    #[serde(default)]
    incompatible: Vec<String>,
    /// Areas of the game it changes; see `mod_info::AREAS`.
    #[serde(default)]
    changes: Vec<String>,
    /// Where it is published, to look for updates of a copy that was not installed from a link.
    source: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    /// The profile in use; none means the first one, which every list has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    profile: Option<String>,
    /// Mods of the first profile.
    #[serde(default)]
    enabled: Vec<String>,
    /// The others by ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    profiles: BTreeMap<String, Profile>,
}
impl List {
    /// The mods of the profile in use.
    fn active(&mut self) -> &mut Vec<String> {
        match self.profile.as_ref().and_then(|id| self.profiles.get_mut(id)) {
            Some(profile) => &mut profile.enabled,
            None => &mut self.enabled,
        }
    }
}

/// A set of mods with its own progress.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    enabled: Vec<String>,
}

/// One folder of asset files in the load order.
#[derive(Debug, PartialEq)]
pub struct Layer {
    manifest: Manifest,
    pub folder: PathBuf,
    /// A folder named on its own must work; one mod of a collection can be left out.
    required: bool,
}
impl Layer {
    pub fn title(&self) -> String {
        match self.manifest.name {
            Some(_) => format!("{} ({})", self.manifest.id, self.label()),
            None => self.label(),
        }
    }
    pub fn used(&self) -> crate::mod_progress::Used {
        crate::mod_progress::Used { id: self.manifest.id.clone(), version: self.manifest.version.clone().unwrap_or_default(), label: self.label() }
    }
    /// The same without the ID, for players.
    fn label(&self) -> String {
        let version = self.manifest.version.as_ref().map(|v| format!(" {v}")).unwrap_or_default();
        let author = self.manifest.author.as_ref().map(|a| format!(" by {a}")).unwrap_or_default();
        format!("{}{version}{author}", self.manifest.name.as_ref().unwrap_or(&self.manifest.id))
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Resolved {
    pub layers: Vec<Layer>,
    /// Title of each mod left out, and why.
    pub skipped: Vec<(String, Vec<String>)>,
}

#[derive(Debug, Default)]
pub struct Compiled {
    /// By mod: what can be built but may look wrong in the game.
    pub warnings: Vec<(String, Vec<String>)>,
    pub pack: Vec<u8>,
    used: Vec<String>,
    pub skipped: Vec<(String, Vec<String>)>,
    /// Values that two mods change differently. The later mod wins.
    conflicts: Vec<String>,
}
impl Compiled {
    pub fn warning_list(&self) -> String {
        let part = |(title, warnings): &(String, Vec<String>)| format!("{} warning(s) in {title}:\n  {}\n", warnings.len(), warnings.join("\n  "));
        self.warnings.iter().map(part).collect()
    }

    pub fn report(&self) -> String {
        let mut text = String::new();
        if self.used.len() > 1 || !self.skipped.is_empty() {
            for (i, title) in self.used.iter().enumerate() {
                text += &format!("Mod {}: {title}\n", i + 1);
            }
        }
        for (title, reasons) in &self.skipped {
            text += &format!("Mod skipped: {title}\n  {}\n", reasons.join("\n  "));
        }
        if !self.conflicts.is_empty() {
            text += &format!("{} value(s) changed by more than one mod; the later mod wins:\n", self.conflicts.len());
            for conflict in self.conflicts.iter().take(MAX_LINES) {
                text += &format!("  {conflict}\n");
            }
            if self.conflicts.len() > MAX_LINES {
                text += &format!("  and {} more\n", self.conflicts.len() - MAX_LINES);
            }
        }
        text
    }
}

fn toml_file<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = assets::read(path)?;
    let text = std::str::from_utf8(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    toml::from_str(text).map_err(|e| format!("{}: {e}", path.display()))
}

fn folder_name(folder: &Path) -> String {
    let name = folder.canonicalize().unwrap_or_else(|_| folder.to_path_buf());
    name.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| "mod".into())
}

fn layer(folder: &Path, required: bool) -> Result<Layer, String> {
    let path = folder.join(MANIFEST);
    let manifest = if path.exists() {
        // The level comes first: a newer mod may have fields that this program does not know.
        let api = toml_file::<toml::Table>(&path)?.get("api").and_then(|api| api.as_integer());
        if let Some(problem) = api.and_then(mod_info::api_problem) {
            return Err(format!("{}: {problem}", path.display()));
        }
        let manifest: Manifest = toml_file(&path)?;
        let valid = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_';
        if manifest.id.is_empty() || !manifest.id.chars().all(valid) {
            return Err(format!("{}: id may contain only a-z, 0-9, - and _", path.display()));
        }
        if manifest.game.as_deref().is_some_and(|game| game != "eur") {
            return Err(format!("{}: game must be \"eur\"", path.display()));
        }
        check_manifest(&manifest).map_err(|error| format!("{}: {error}", path.display()))?;
        manifest
    } else {
        Manifest { id: folder_name(folder), ..Default::default() }
    };
    Ok(Layer { manifest, folder: folder.to_path_buf(), required })
}

fn check_manifest(manifest: &Manifest) -> Result<(), String> {
    // Mods from before the levels may lack these.
    if manifest.api.is_some() {
        let fields = [("name", &manifest.name), ("version", &manifest.version), ("description", &manifest.description)];
        let missing = |text: &Option<String>| text.as_ref().is_none_or(|text| text.trim().is_empty());
        if let Some((field, _)) = fields.into_iter().find(|(_, text)| missing(text)) {
            return Err(format!("{field} is missing"));
        }
    }
    for text in &manifest.requires {
        if let (id, Some(version)) = mod_info::requirement(text) {
            if mod_info::compare(version, version).is_none() {
                return Err(format!("requires: {version:?} is not a version like 1.2, for the mod {id:?}"));
            }
        }
    }
    mod_info::check_areas(&manifest.changes)
}

/// A folder about to be installed: its ID and title. It must declare its API level, and its
/// files must be understood. The values are checked with the game data at the next start.
pub fn check_new(folder: &Path) -> Result<(String, String), String> {
    let layer = layer(folder, true)?;
    if layer.manifest.api.is_none() {
        return Err(format!("{MANIFEST} does not say which mod API it uses"));
    }
    asset_files::read_folder(folder).and_then(|files| asset_files::parse(&files)).map_err(|reasons| reasons.join("\n  "))?;
    Ok((layer.manifest.id.clone(), layer.label()))
}

/// What an author should correct in the description of a mod.
fn manifest_warnings(layer: &Layer, files: &Files) -> Vec<String> {
    if !layer.folder.join(MANIFEST).exists() {
        return Vec::new();
    }
    let manifest = &layer.manifest;
    let mut warnings = Vec::new();
    if manifest.api.is_none() {
        warnings.push(format!("{MANIFEST} does not say which mod API it uses; this game has api = {}", mod_info::MOD_API));
    }
    let found = mod_info::areas(files.keys());
    if !manifest.changes.is_empty() && found != manifest.changes.iter().map(String::as_str).collect() {
        let found: Vec<_> = found.into_iter().collect();
        warnings.push(format!("{MANIFEST}: changes says {}, but the files change {}", manifest.changes.join(", "), found.join(", ")));
    }
    warnings
}

/// The mods in a folder by ID, and the folders that cannot be used, with the reasons.
#[derive(Default)]
struct Found {
    layers: BTreeMap<String, Layer>,
    broken: Vec<(String, Vec<String>)>,
}

fn find(folder: &Path) -> Result<Found, String> {
    let error = |e| format!("Cannot list {}: {e}", folder.display());
    let mut folders = BTreeMap::new();
    for entry in std::fs::read_dir(folder).map_err(error)? {
        let path = entry.map_err(error)?.path();
        // Hidden folders hold downloads in progress and earlier versions.
        let hidden = path.file_name().is_some_and(|name| name.to_string_lossy().starts_with('.'));
        if !hidden && path.join(MANIFEST).is_file() {
            folders.insert(folder_name(&path), path);
        }
    }
    let mut found = Found::default();
    for (name, path) in folders {
        match layer(&path, false) {
            Ok(layer) if found.layers.contains_key(&layer.manifest.id) => {
                let reason = format!("another folder already has the id {:?}", layer.manifest.id);
                found.broken.push((name, vec![reason]));
            }
            Ok(layer) => {
                found.layers.insert(layer.manifest.id.clone(), layer);
            }
            Err(error) => found.broken.push((name, vec![error])),
        }
    }
    Ok(found)
}

/// Mods in a folder of mods, or `None` if it is a mod itself.
fn collection(folder: &Path) -> Result<Option<Resolved>, String> {
    if folder.join(MANIFEST).exists() {
        return Ok(None);
    }
    let Found { mut layers, broken } = find(folder)?;
    let list = folder.join(LIST);
    if layers.is_empty() && broken.is_empty() && !list.exists() {
        return Ok(None);
    }
    let mut found = Resolved { layers: Vec::new(), skipped: broken };
    if let Some(enabled) = enabled(folder)? {
        // A broken mod that the player turned off is not worth a message.
        found.skipped.retain(|(name, _)| enabled.contains(name));
        for id in enabled {
            match layers.remove(&id) {
                Some(layer) => found.layers.push(layer),
                None if found.skipped.iter().any(|(name, _)| *name == id) => {}
                None => found.skipped.push((id, vec![format!("listed in {LIST}, but no folder has this id")])),
            }
        }
    } else {
        found.layers.extend(layers.into_values());
    }
    Ok(Some(found))
}

/// The player's folder of mods, used when the command line names none. It may not exist.
pub fn home() -> Option<PathBuf> {
    std::env::var_os("FFTA_MODS_DIR")
        .map(PathBuf::from)
        .or_else(|| input_config::storage::portable_root().map(|root| root.join("mods")))
        .or_else(|| dirs::data_local_dir().map(|root| root.join("FFTARecomp").join("mods")))
}

/// One mod as the menu shows it.
#[derive(Debug, PartialEq)]
pub struct Installed {
    pub id: String,
    /// As reports call it.
    pub title: String,
    pub label: String,
    pub description: String,
    pub enabled: bool,
    /// Why it cannot be used.
    pub problem: Option<String>,
    pub folder: PathBuf,
    pub version: String,
    pub api: Option<i64>,
    /// The link in its own description.
    pub source: Option<String>,
}
impl Installed {
    /// Areas of the game that its files change.
    pub fn changes(&self) -> Vec<&'static str> {
        mod_info::areas(asset_files::names_in(&self.folder).iter()).into_iter().collect()
    }
}

/// Why a mod that was turned on is not in use, from the report of its compilation.
pub fn skipped(report: &str, title: &str) -> Option<String> {
    let mut lines = report.lines().skip_while(|line| line.strip_prefix("Mod skipped: ") != Some(title));
    lines.next()?;
    Some(lines.take_while(|line| line.starts_with("  ")).map(str::trim).collect::<Vec<_>>().join("; "))
}

/// Every mod in a folder of mods: the active ones in the order of the list, then the others by ID.
pub fn installed(folder: &Path) -> Result<Vec<Installed>, String> {
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let found = find(folder)?;
    let list = enabled(folder)?;
    let enabled = |id: &String| list.as_ref().is_none_or(|ids| ids.contains(id));
    let problem = |id: String, reasons: Vec<String>| Installed {
        enabled: enabled(&id),
        title: id.clone(),
        label: id.clone(),
        folder: folder.join(&id),
        id,
        description: String::new(),
        problem: Some(reasons.join("; ")),
        version: String::new(),
        api: None,
        source: None,
    };
    let mut mods: Vec<_> = found
        .layers
        .into_values()
        .map(|layer| Installed {
            enabled: enabled(&layer.manifest.id),
            title: layer.title(),
            label: layer.label(),
            description: layer.manifest.description.unwrap_or_default(),
            id: layer.manifest.id,
            problem: None,
            folder: layer.folder,
            version: layer.manifest.version.unwrap_or_default(),
            api: layer.manifest.api,
            source: layer.manifest.source,
        })
        .chain(found.broken.into_iter().map(|(name, reasons)| problem(name, reasons)))
        .collect();
    let place = |id: &String| list.iter().flatten().position(|other| other == id);
    mods.sort_by_cached_key(|found| (!found.enabled, place(&found.id), found.id.clone()));
    Ok(mods)
}

/// Content of the list, or `None` without one: then every mod is active.
fn enabled(folder: &Path) -> Result<Option<Vec<String>>, String> {
    let list = folder.join(LIST);
    if !list.exists() {
        return Ok(None);
    }
    Ok(Some(std::mem::take(toml_file::<List>(&list)?.active())))
}

/// The mods that the next start will try to use.
pub fn enabled_ids(folder: &Path) -> Result<Vec<String>, String> {
    Ok(installed(folder)?.into_iter().filter(|found| found.enabled).map(|found| found.id).collect())
}

/// Whether a folder of mods asks for any mod, even a broken one that needs a message.
pub fn active(folder: &Path) -> Result<bool, String> {
    Ok(installed(folder)?.iter().any(|found| found.enabled))
}

/// Turn one mod on or off in the list. The others keep their order, and a new one goes last.
pub fn set_enabled(folder: &Path, id: &str, on: bool) -> Result<(), String> {
    let mut ids = chosen(folder)?;
    ids.retain(|other| other != id);
    if on {
        ids.push(id.into());
    }
    write_list(folder, &ids)
}

/// Take a mod out of every profile.
pub fn forget(folder: &Path, id: &str) -> Result<(), String> {
    if !folder.join(LIST).exists() {
        return Ok(());
    }
    edit_list(folder, |list| {
        for ids in list.profiles.values_mut().map(|profile| &mut profile.enabled).chain([&mut list.enabled]) {
            ids.retain(|other| other != id);
        }
    })
}

/// Exchange an active mod with the one that loads before or after it.
pub fn move_mod(folder: &Path, id: &str, later: bool) -> Result<(), String> {
    let active: Vec<_> = installed(folder)?.into_iter().filter(|found| found.enabled).map(|found| found.id).collect();
    let mut ids = chosen(folder)?;
    let Some(at) = active.iter().position(|other| other == id) else { return Ok(()) };
    let other = if later { active.get(at + 1) } else { at.checked_sub(1).map(|at| &active[at]) };
    // The list can also name mods that are not in the folder now; they stay where they are.
    let place = |id: &str| ids.iter().position(|other| other == id);
    if let Some((here, there)) = place(id).zip(other.and_then(|other| place(other))) {
        ids.swap(here, there);
    }
    write_list(folder, &ids)
}

/// Active mods in the order of the list. Without one, all that work, by ID.
fn chosen(folder: &Path) -> Result<Vec<String>, String> {
    Ok(match enabled(folder)? {
        Some(ids) => ids,
        None => find(folder)?.layers.into_keys().collect(),
    })
}

fn write_list(folder: &Path, ids: &[String]) -> Result<(), String> {
    edit_list(folder, |list| *list.active() = ids.to_vec())
}

fn edit_list(folder: &Path, change: impl FnOnce(&mut List)) -> Result<(), String> {
    let path = folder.join(LIST);
    let mut list = if path.exists() { toml_file(&path)? } else { List { enabled: chosen(folder)?, ..Default::default() } };
    change(&mut list);
    let text = toml::to_string(&list).map_err(|e| e.to_string())?;
    crate::save_backups::atomic_write(&path, text.as_bytes(), true)
}

/// More would not fit a list that is read at a glance.
const MAX_PROFILES: usize = 16;

/// The profiles as ID and name, with the place of the one in use. The first has no ID.
pub fn profiles(folder: &Path) -> Result<(Vec<(String, String)>, usize), String> {
    let path = folder.join(LIST);
    let list: List = if path.exists() { toml_file(&path)? } else { List::default() };
    let mut found = vec![(String::new(), String::new())];
    found.extend(list.profiles.into_iter().map(|(id, profile)| (id, profile.name)));
    let active = list.profile.and_then(|id| found.iter().position(|(other, _)| *other == id)).unwrap_or(0);
    Ok((found, active))
}

/// ID of the profile in use; empty for the first one.
pub fn profile(folder: &Path) -> Result<String, String> {
    let (mut found, active) = profiles(folder)?;
    Ok(found.swap_remove(active).0)
}

pub fn use_profile(folder: &Path, id: &str) -> Result<(), String> {
    if !profiles(folder)?.0.iter().any(|(other, _)| other == id) {
        return Err(format!("there is no profile with the id {id:?}"));
    }
    edit_list(folder, |list| list.profile = Some(id.to_string()).filter(|id| !id.is_empty()))
}

/// A new profile with the mods that are active now. It becomes the one in use. Without a name it
/// gets a number. Returns its ID, which is part of the name of its save.
pub fn add_profile(folder: &Path, name: Option<&str>) -> Result<String, String> {
    let (found, _) = profiles(folder)?;
    if found.len() >= MAX_PROFILES {
        return Err(format!("there can be {MAX_PROFILES} profiles"));
    }
    let free = |id: &String| !found.iter().any(|(other, _)| other == id);
    let (id, name) = match name.map(str::trim) {
        None => (2..).map(|number| (format!("profile-{number}"), format!("Profile {number}"))).find(|(id, _)| free(id)).unwrap(),
        Some(name) => {
            let words = name.to_lowercase().replace(|c: char| !c.is_ascii_alphanumeric(), " ");
            let id = words.split_whitespace().collect::<Vec<_>>().join("-");
            if id.is_empty() || name.chars().count() > 40 {
                return Err("a profile needs a name of 1 to 40 characters, with letters a-z or digits".into());
            }
            if !free(&id) {
                return Err(format!("there is already a profile with the id {id:?}"));
            }
            // The numbered saves of the debug tools end like this.
            if id.starts_with("slot-") {
                return Err("the name of a profile cannot begin with \"slot\"".into());
            }
            (id, name.to_string())
        }
    };
    std::fs::create_dir_all(folder).map_err(|e| format!("Cannot create {}: {e}", folder.display()))?;
    let enabled = chosen(folder)?;
    edit_list(folder, |list| {
        list.profiles.insert(id.clone(), Profile { name, enabled });
        list.profile = Some(id.clone());
    })?;
    Ok(id)
}

/// Forget a profile. Its save stays, and a new profile with the same name finds it.
pub fn remove_profile(folder: &Path, id: &str) -> Result<(), String> {
    if id.is_empty() || !profiles(folder)?.0.iter().any(|(other, _)| other == id) {
        return Err(format!("there is no profile with the id {id:?} to remove"));
    }
    edit_list(folder, |list| {
        list.profiles.remove(id);
        list.profile = list.profile.take().filter(|other| other != id);
    })
}

const SAVE_SUFFIX: &str = "-mods";

/// Cartridge save of a game with mods, beside the original one, which mods never write. Each
/// profile has its own.
pub fn save_path(original: &Path, profile: &str) -> PathBuf {
    let stem = original.file_stem().unwrap_or_default().to_string_lossy();
    let mut stem = stem.into_owned();
    if !stem.ends_with(SAVE_SUFFIX) {
        stem += SAVE_SUFFIX;
    }
    if !profile.is_empty() {
        stem += &format!("-{profile}");
    }
    let extension = original.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    original.with_file_name(format!("{stem}{extension}"))
}

/// Whether a save is the one of a game with mods, made beside `original`.
pub fn is_save_of(save: &Path, original: &Path) -> bool {
    let stem = |path: &Path| path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let rest = stem(save).strip_prefix(&(stem(original) + SAVE_SUFFIX)).map(str::to_string);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
}

/// Find the mods behind the given folders and put them in load order.
pub fn resolve(folders: &[PathBuf]) -> Result<Resolved, String> {
    let mut found = Resolved::default();
    for folder in folders {
        if !folder.is_dir() {
            return Err(format!("{}: only folders can be combined; use one pack alone", folder.display()));
        }
        match collection(folder)? {
            Some(more) => {
                found.layers.extend(more.layers);
                found.skipped.extend(more.skipped);
            }
            None => found.layers.push(layer(folder, true)?),
        }
    }
    let mut seen = BTreeSet::new();
    if let Some(twice) = found.layers.iter().find(|layer| !seen.insert(layer.manifest.id.clone())) {
        return Err(format!("the mod {:?} is given twice", twice.manifest.id));
    }
    sort(found)
}

fn leave_out(found: &mut Resolved, at: usize, reason: String) -> Result<(), String> {
    let layer = found.layers.remove(at);
    if layer.required {
        return Err(format!("{}: {reason}", layer.title()));
    }
    found.skipped.push((layer.title(), vec![reason]));
    Ok(())
}

/// Check relations, then order the mods: as given, but each after the ones it names.
fn sort(mut found: Resolved) -> Result<Resolved, String> {
    // Leaving one out can break another, so start again after each.
    'check: loop {
        let ids: Vec<String> = found.layers.iter().map(|layer| layer.manifest.id.clone()).collect();
        for at in 0..ids.len() {
            let manifest = &found.layers[at].manifest;
            let missing = manifest.requires.iter().find_map(|text| {
                let (id, least) = mod_info::requirement(text);
                let Some(other) = found.layers.iter().find(|layer| layer.manifest.id == id) else {
                    return Some(format!("needs the mod {id:?}, which is not active"));
                };
                let (least, version) = (least?, other.manifest.version.as_deref().unwrap_or("without a version"));
                let enough = mod_info::compare(version, least).is_some_and(|order| order.is_ge());
                (!enough).then(|| format!("needs the mod {id:?} {least} or later, but it is {version}"))
            });
            if let Some(reason) = missing {
                leave_out(&mut found, at, reason)?;
                continue 'check;
            }
            if let Some(id) = manifest.incompatible.iter().find(|id| ids.contains(id)) {
                let reason = format!("cannot be used together with {id:?}");
                leave_out(&mut found, at, reason)?;
                continue 'check;
            }
        }
        break;
    }
    let mut waiting = std::mem::take(&mut found.layers);
    while !waiting.is_empty() {
        let blocked = |layer: &Layer| {
            let mut first = layer.manifest.requires.iter().map(|text| mod_info::requirement(text).0).chain(layer.manifest.after.iter().map(String::as_str));
            first.any(|id| id != layer.manifest.id && waiting.iter().any(|other| other.manifest.id == id))
        };
        match waiting.iter().position(|layer| !blocked(layer)) {
            Some(next) => found.layers.push(waiting.remove(next)),
            None => {
                let ids: Vec<_> = waiting.iter().map(|layer| layer.manifest.id.as_str()).collect();
                return Err(format!("these mods each ask to load after the other: {}", ids.join(", ")));
            }
        }
    }
    Ok(found)
}

/// Build one pack from all the mods. A mod with mistakes is left out, with the reasons,
/// unless it was given on its own.
pub fn compile(dataset: &Dataset, mut mods: Resolved) -> Result<Compiled, String> {
    let mut warnings = Vec::new();
    let mut files = loop {
        let mut contents = Vec::new();
        warnings.clear();
        let mut broken = None;
        for (at, layer) in mods.layers.iter().enumerate() {
            // Alone first, so that a mistake is reported with the name of its mod.
            let checked = asset_files::read_folder(&layer.folder).and_then(|files| {
                let edits = asset_files::parse(&files)?;
                assets::build(dataset, &edits)?;
                let mut found = manifest_warnings(layer, &files);
                found.extend(assets::warnings(dataset, &edits));
                if !found.is_empty() {
                    warnings.push((layer.title(), found));
                }
                Ok(files)
            });
            match checked {
                Ok(files) => contents.push((layer.manifest.id.clone(), files)),
                Err(reasons) if layer.required => {
                    let lines = reasons.join("\n  ");
                    return Err(format!("{}: {} problem(s):\n  {lines}", layer.folder.display(), reasons.len()));
                }
                Err(reasons) => {
                    broken = Some((at, reasons));
                    break;
                }
            }
        }
        let Some((at, reasons)) = broken else { break contents };
        let title = mods.layers.remove(at).title();
        mods.skipped.push((title, reasons));
        // Others may have needed it.
        mods = sort(mods)?;
    };
    let mut result = Compiled {
        used: mods.layers.iter().map(Layer::title).collect(),
        skipped: mods.skipped,
        warnings,
        ..Default::default()
    };
    let files = if files.len() == 1 {
        files.remove(0).1
    } else {
        let original = |name: &str| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes);
        let (files, conflicts) = merge(files, original, |name| asset_files::shared_parts(dataset, name))?;
        result.conflicts = conflicts;
        files
    };
    result.pack = asset_files::parse(&files)
        .and_then(|edits| assets::build(dataset, &edits))
        .map_err(|reasons| format!("the mods do not work together:\n  {}", reasons.join("\n  ")))?;
    Ok(result)
}

/// Conflicts listed one by one for each picture.
const LISTED_PARTS: usize = 4;

/// The value of each changed field, and the mod it comes from.
#[derive(Default)]
struct Merger {
    owners: BTreeMap<String, String>,
    conflicts: Vec<String>,
}

fn merge(
    mods: Vec<(String, Files)>,
    original: impl Fn(&str) -> Result<Vec<u8>, String>,
    parts: impl Fn(&str) -> Result<Option<(usize, usize)>, String>,
) -> Result<(Files, Vec<String>), String> {
    let mut merger = Merger::default();
    let mut merged: BTreeMap<String, Value> = BTreeMap::new();
    let mut result = Files::new();
    for (id, files) in mods {
        for (name, bytes) in files {
            // Notes, recording and intro of a song come from the same mod.
            let song = |name: &str| audio_assets::song_place(name).map(|(song, _)| song).or(asset_files::song_number(name));
            if let Some(number) = song(&name) {
                // A free number has no original.
                if name.ends_with(".mid") && original(&name).is_ok_and(|original| original == bytes) {
                    continue;
                }
                let place = format!("{}/{number:04}", audio_assets::SONGS_FOLDER);
                if merger.owners.get(&place) != Some(&id) {
                    let old = |name: &String| song(name) == Some(number);
                    merger.claim(&place, &id, Some(false));
                    result.retain(|name, _| !old(name));
                }
                result.insert(name, bytes);
                continue;
            }
            if name == audio_assets::SOUNDFONT_FILE {
                continue;
            }
            if name.ends_with(".wav") {
                // A new number has no original.
                if !original(&name).is_ok_and(|original| original == bytes) {
                    merger.claim(&name, &id, result.get(&name).map(|old| *old == bytes));
                    result.insert(name, bytes);
                }
                continue;
            }
            let original = original(&name)?;
            if name.ends_with(".png") {
                let mut picture = asset_images::decode(&bytes)?;
                let mut untouched = asset_images::decode(&original)?;
                // A sprite sheet with new frames has more rows; compare them with empty ones.
                let grown = asset_files::can_grow(&name) && picture.width == untouched.width && picture.height >= untouched.height;
                if grown {
                    let old = result.get(&name).map_or(Ok(0), |old| asset_images::decode(old).map(|old| old.height))?;
                    untouched.grow(picture.height.max(old));
                    picture.grow(untouched.height);
                }
                if let Some(size) = parts(&name)?.filter(|_| (picture.width, picture.height) == (untouched.width, untouched.height)) {
                    let mut target = result.get(&name).map_or(Ok(untouched.clone()), |old| asset_images::decode(old))?;
                    target.grow(untouched.height);
                    if merger.parts(&mut target, &picture, &untouched, size, (&name, &id)) {
                        result.insert(name, asset_images::encode(&target)?);
                    }
                } else if !picture.looks_like(&untouched) {
                    let same = |old: &Vec<u8>| asset_images::decode(old).is_ok_and(|old| old.looks_like(&picture));
                    merger.claim(&name, &id, result.get(&name).map(same));
                    result.insert(name, bytes);
                }
                continue;
            }
            let parse = |bytes: &[u8]| serde_json::from_slice::<Value>(bytes).map_err(|e| format!("{name}: {e}"));
            let (edit, original) = (parse(&bytes)?, parse(&original)?);
            let target = merged.entry(name.clone()).or_insert_with(|| Value::Object(Map::new()));
            merger.add(target, &edit, Some(&original), &name, &id);
            // The header equals the original one, which `add` leaves out.
            for (key, value) in edit.as_object().into_iter().flatten().filter(|(_, v)| !v.is_object()) {
                target[key] = value.clone();
            }
        }
    }
    for (name, value) in merged {
        // A file with nothing new is left with its header alone.
        if value.as_object().is_some_and(|fields| fields.values().any(Value::is_object)) {
            result.insert(name, value.to_string().into_bytes());
        }
    }
    Ok((result, merger.conflicts))
}

impl Merger {
    /// Record that `id` sets the value at `path`; `same` compares it with the one already there.
    fn claim(&mut self, path: &str, id: &str, same: Option<bool>) {
        let before = self.owners.insert(path.into(), id.into());
        if let (Some(before), Some(false)) = (before, same) {
            self.conflicts.push(format!("{path}: {id} replaces {before}"));
        }
    }

    /// Copy into `target` the parts that `edit` changes. Returns whether there was any.
    fn parts(&mut self, target: &mut Image, edit: &Image, original: &Image, size: (usize, usize), (name, id): (&str, &str)) -> bool {
        let mut any = false;
        let before = self.conflicts.len();
        for (row, y) in (0..edit.height).step_by(size.1).enumerate() {
            for (column, x) in (0..edit.width).step_by(size.0).enumerate() {
                let (new, old) = (edit.part(x, y, size), target.part(x, y, size));
                let original = original.part(x, y, size);
                if new.looks_like(&original) {
                    continue;
                }
                let same = (!old.looks_like(&original)).then(|| old.looks_like(&new));
                self.claim(&format!("{name} row {row} column {column}"), id, same);
                target.draw(x, y, &new);
                any = true;
            }
        }
        // Two drawings of one map can meet in thousands of squares.
        let more = (self.conflicts.len() - before).saturating_sub(LISTED_PARTS);
        if more != 0 {
            self.conflicts.truncate(before + LISTED_PARTS);
            self.conflicts.push(format!("{name}: {id} replaces {more} more parts"));
        }
        any
    }

    /// Copy into `target` what `edit` changes from the original. Values equal to the original
    /// are not changes: a mod may contain whole exported files.
    fn add(&mut self, target: &mut Value, edit: &Value, original: Option<&Value>, path: &str, id: &str) {
        let Some(fields) = edit.as_object() else { return };
        // In a palette, `all` covers the color modes that an earlier mod set one by one.
        if fields.get("all").is_some_and(Value::is_array) {
            for mode in ["lcd_a", "lcd_b", "tv"].iter().filter(|mode| !fields.contains_key(**mode)) {
                if target.as_object_mut().unwrap().remove(*mode).is_some() {
                    // The owners are known color by color; one of them is enough here.
                    let path = format!("{path} {mode}");
                    let before = self.owners.iter().find(|(key, _)| key.starts_with(&path)).map(|(_, id)| id.clone());
                    self.owners.retain(|key, _| !key.starts_with(&path));
                    self.owners.extend(before.map(|before| (path.clone(), before)));
                    self.claim(&path, id, Some(false));
                }
            }
        }
        for (key, value) in fields {
            let (path, original) = (format!("{path} {key}"), original.and_then(|o| o.get(key)));
            if value.is_object() {
                let mut below = target.get(key).cloned().unwrap_or_else(|| Value::Object(Map::new()));
                self.add(&mut below, value, original, &path, id);
                if below.as_object().is_some_and(|fields| !fields.is_empty()) {
                    target[key] = below;
                }
            } else if let Some(colors) = palette_change(target.get(key), value, original) {
                // Two mods may change different colors of one palette.
                for (i, color) in colors {
                    let current = target.get(key).unwrap_or(original.unwrap())[i].clone();
                    let changed = current != original.unwrap()[i];
                    self.claim(&format!("{path} color {i}"), id, changed.then_some(current == color));
                    if target.get(key).is_none() {
                        target[key] = original.unwrap().clone();
                    }
                    target[key][i] = color;
                }
            } else if Some(value) != original {
                self.claim(&path, id, target.get(key).map(|old| old == value));
                target[key] = value.clone();
                // An action or an event repeats another one or has its own content; the later mod decides.
                let repeats = path.starts_with(sprite_assets::ANIMATIONS_FOLDER) || path.starts_with(event_assets::FOLDER);
                // An instrument is made of one kind of sound.
                let kinds = instrument_assets::KINDS;
                let replaces = path.starts_with(audio_assets::INSTRUMENTS_FILE) && kinds.contains(&key.as_str());
                if replaces || repeats && (key == "same_as" || value.is_array()) {
                    let fields = target.as_object_mut().unwrap();
                    let rival = |other: &str| match replaces {
                        true => kinds.contains(&other) && other != key,
                        false => !["shows", "texts", "missions"].contains(&other) && (other == "same_as") != (key == "same_as"),
                    };
                    let rivals: Vec<_> = fields.keys().filter(|other| rival(other)).cloned().collect();
                    for other in rivals {
                        fields.remove(&other);
                        let place = path.strip_suffix(key.as_str()).unwrap_or(&path);
                        if let Some(before) = self.owners.remove(&format!("{place}{other}")).filter(|before| before != id) {
                            self.conflicts.push(format!("{path}: {id} replaces {before}"));
                        }
                    }
                }
            }
        }
    }
}

/// The colors that differ from the original, when a value is a palette with one.
fn palette_change(target: Option<&Value>, edit: &Value, original: Option<&Value>) -> Option<Vec<(usize, Value)>> {
    let (colors, original) = (edit.as_array()?, original?.as_array()?);
    // Lists of ability names are as long, but their places mean nothing.
    let palette = colors.len() >= 16
        && colors.len() == original.len()
        && colors.iter().chain(original).all(|color| color.as_str().is_some_and(|text| text.starts_with('#') || text == "transparent"));
    if !palette || target.is_some_and(|t| t.as_array().is_none_or(|t| t.len() != colors.len())) {
        return None;
    }
    let changed = colors.iter().zip(original).enumerate().filter(|(_, (new, old))| new != old);
    Some(changed.map(|(i, (new, _))| (i, new.clone())).collect())
}

#[cfg(test)]
#[path = "mods_tests.rs"]
mod tests;
