//! Several mods at once: their descriptions, load order, and the combination of their files
//! field by field. Rules for authors: docs/modding.md.
use crate::asset_files::{self, Files};
use crate::asset_images;
use crate::assets::{self, Dataset};
use crate::mod_info;
use crate::mod_names;
use crate::mod_options::{self, Chosen, ModOption};
use crate::mod_versions::{self, Need};
use crate::mod_winners::{self, Winners};
use crate::new_characters;
use gba_core::rom_data::{audio_assets, battle_assets, instrument_assets, new_game_assets, new_item_assets::{self, NewItems}, palette_assets, record_assets, text_assets};
use gba_core::rom_data::event_assets;
use gba_core::rom_data::portrait_assets::Image;
use gba_core::rom_data::sprite_assets;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[path = "mod_character_rules.rs"]
mod character_rules;
#[path = "mod_race_rules.rs"]
mod race_rules;
pub(crate) use race_rules::FILE as RACE_PROBE_FILE;
pub(crate) use race_rules::{ACTION_TEMPLATES, LAST_AUTHORED_ABILITY_ID, PUBLIC_SCHEMA as RACE_SCHEMA, STOCK_COMBO_IDS, STOCK_REACTION_IDS, STOCK_SUPPORT_IDS};
pub(crate) use race_rules::compile_for_play as compile_race_for_play;

pub const MANIFEST: &str = "mod.toml";
/// In a folder of mods: which ones to use, in load order.
const LIST: &str = "mods.toml";
const MAX_LINES: usize = 40;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    id: String,
    /// Level of the mod API it was written for; see `mod_info::MOD_API`.
    api: i64,
    name: String,
    version: String,
    author: Option<String>,
    description: String,
    /// Game version the mod was made for. Only the European one exists today.
    game: Option<String>,
    /// Opt in to the expanded European clan and its save layout.
    clan_capacity: Option<u32>,
    /// Mods that must be present, maybe in some versions. They load first.
    #[serde(default)]
    requires: Vec<Need>,
    /// Mods that load first when they are present.
    #[serde(default)]
    after: Vec<String>,
    /// Mods, or versions of them, that cannot be used together with this one.
    #[serde(default)]
    incompatible: Vec<Need>,
    /// Areas of the game it changes; see `mod_info::AREAS`.
    #[serde(default)]
    changes: Vec<String>,
    /// Where it is published, to look for updates of a copy that was not installed from a link.
    source: Option<String>,
    /// What the player can choose.
    #[serde(default)]
    options: Vec<ModOption>,
    /// Explicit identities when existing data alone cannot identify a new asset.
    #[serde(default)]
    claims: Option<Claims>,
    /// Assets that must remain supplied by a specific mod and identity.
    #[serde(default)]
    requires_assets: Option<AssetRequirements>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Claims {
    #[serde(default)]
    rumors: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct AssetRequirements {
    #[serde(default)]
    rumors: Vec<String>,
    #[serde(default)]
    items: Vec<String>,
    #[serde(default)]
    dialogue: Vec<String>,
    #[serde(default)]
    sprite_frames: Vec<String>,
    #[serde(default)]
    battle_units: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FixedAsset { Item, Dialogue, SpriteFrame, BattleUnit }

impl FixedAsset {
    fn field(self) -> &'static str {
        match self { Self::Item => "items", Self::Dialogue => "dialogue", Self::SpriteFrame => "sprite_frames", Self::BattleUnit => "battle_units" }
    }
    fn requirements(self, assets: &AssetRequirements) -> &[String] {
        match self { Self::Item => &assets.items, Self::Dialogue => &assets.dialogue, Self::SpriteFrame => &assets.sprite_frames, Self::BattleUnit => &assets.battle_units }
    }
    fn parse(self, value: &str) -> Result<(&str, usize, usize), String> {
        let (owner, rest) = value.split_once(':').ok_or("expected an owner and ID separated by ':'")?;
        mod_versions::check_id(owner)?;
        let decimal = |text: &str, width| text.parse::<usize>().ok().filter(|n| text.len() == width && format!("{n:0width$}") == text);
        let invalid = || match self {
            Self::Item => "use mod-id:NNNN for a new item from 0601 to 0999",
            Self::Dialogue => "use mod-id:BB:NNNN for a dialogue bank and new line",
            Self::SpriteFrame => "use mod-id:SSSS:NNNN for a sprite sheet and new frame",
            Self::BattleUnit => "use mod-id:BBBB:NN for a battle and new unit",
        }.to_string();
        if self == Self::Item {
            let id = decimal(rest, 4).filter(|id| new_item_assets::NUMBERS.contains(id)).ok_or_else(invalid)?;
            return Ok((owner, id, 0));
        }
        let (first, second) = rest.split_once(':').ok_or_else(invalid)?;
        let (a, b) = match self {
            Self::Dialogue => (decimal(first, 2).filter(|n| *n < gba_core::rom_data::script_text::BANKS_PER_LANGUAGE), decimal(second, 4).filter(|n| *n < 240)),
            Self::SpriteFrame => (decimal(first, 4).filter(|n| *n < sprite_assets::COUNT), decimal(second, 4)),
            Self::BattleUnit => (decimal(first, 4).filter(|n| (1..=gba_core::rom_data::encounter_headers::HEADER_COUNT).contains(n)), decimal(second, 2).filter(|n| (1..=12).contains(n))),
            Self::Item => unreachable!(),
        };
        let (a, b) = (a.ok_or_else(invalid)?, b.ok_or_else(invalid)?);
        if self == Self::Dialogue && a == 50 && b >= 16 { return Err(invalid()); }
        Ok((owner, a, b))
    }
}

fn rumor_requirement(value: &str) -> Result<(&str, usize), String> {
    let (owner, number) = value.split_once(':').ok_or("use mod-id:NNNN")?;
    mod_versions::check_id(owner)?;
    let id = number.parse::<usize>().ok().filter(|id| format!("{id:04}") == number
        && record_assets::FREE_RUMOR_NUMBERS.contains(id)).ok_or("use a four-digit documented free rumor ID")?;
    Ok((owner, id))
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
    /// What the player chose in each mod, by its ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    options: BTreeMap<String, Chosen>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    winners: Winners,
    /// The others by ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    profiles: BTreeMap<String, Profile>,
}
impl List {
    /// Read or change the profile in use.
    fn active<T>(&mut self, action: impl FnOnce(&mut Profile) -> T) -> T {
        if let Some(profile) = self.profile.as_ref().and_then(|id| self.profiles.get_mut(id)) {
            return action(profile);
        }
        use std::mem::take;
        let mut first = Profile { name: String::new(), enabled: take(&mut self.enabled), options: take(&mut self.options), winners: take(&mut self.winners) };
        let result = action(&mut first);
        (self.enabled, self.options, self.winners) = (first.enabled, first.options, first.winners);
        result
    }
}

/// A set of mods with its own progress.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    enabled: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    options: BTreeMap<String, Chosen>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    winners: Winners,
}

/// One folder of asset files in the load order.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    manifest: Manifest,
    pub folder: PathBuf,
    /// A folder named on its own must work; one mod of a collection can be left out.
    required: bool,
    chosen: Chosen,
}
impl Layer {
    /// Its files with the player's choices.
    pub fn read(&self) -> Result<Files, Vec<String>> {
        mod_options::read(&self.folder, &self.manifest.options, &self.chosen)
    }
    pub fn title(&self) -> String {
        match self.manifest.name.is_empty() {
            false => format!("{} ({})", self.manifest.id, self.label()),
            true => self.label(),
        }
    }
    pub fn used(&self) -> crate::mod_progress::Used {
        crate::mod_progress::Used { id: self.manifest.id.clone(), version: self.manifest.version.clone(), label: self.label() }
    }
    /// The same without the ID, for players. A folder without a description only has its name.
    fn label(&self) -> String {
        if self.manifest.name.is_empty() {
            return self.manifest.id.clone();
        }
        let author = self.manifest.author.as_ref().map(|a| format!(" by {a}")).unwrap_or_default();
        format!("{} {}{author}", self.manifest.name, self.manifest.version)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resolved {
    pub layers: Vec<Layer>,
    /// Title of each mod left out, and why.
    pub skipped: Vec<(String, Vec<String>)>,
    winners: Winners,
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
    /// The numbers that new content with a name got.
    names: Vec<String>,
    /// The original defining mod for each accepted new item number.
    pub item_owners: BTreeMap<usize, String>,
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
        for line in &self.names {
            text += &format!("New in {line}\n");
        }
        for (number, owner) in &self.item_owners {
            text += &format!("New item {number:04}: owner {owner}\n");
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
        let api = api.ok_or_else(|| format!("{}: it does not say which mod API it uses; this game has api = {}", path.display(), mod_info::MOD_API))?;
        if let Some(problem) = mod_info::api_problem(api) {
            return Err(format!("{}: {problem}", path.display()));
        }
        let manifest: Manifest = toml_file(&path)?;
        if manifest.game.as_deref().is_some_and(|game| game != "eur") {
            return Err(format!("{}: game must be \"eur\"", path.display()));
        }
        check_manifest(&manifest).map_err(|error| format!("{}: {error}", path.display()))?;
        manifest
    } else {
        Manifest { id: folder_name(folder), ..Default::default() }
    };
    Ok(Layer { manifest, folder: folder.to_path_buf(), required, chosen: Chosen::new() })
}

fn check_manifest(manifest: &Manifest) -> Result<(), String> {
    mod_versions::check_id(&manifest.id)?;
    let fields = [("name", &manifest.name), ("version", &manifest.version), ("description", &manifest.description)];
    if let Some((field, _)) = fields.into_iter().find(|(_, text)| text.trim().is_empty()) {
        return Err(format!("{field} is empty"));
    }
    mod_versions::check_version(&manifest.version).map_err(|error| format!("version: {error}"))?;
    if let Some(capacity) = manifest.clan_capacity {
        if manifest.api < mod_info::CLAN_CAPACITY_API {
            return Err(format!("clan_capacity needs api = {} or later", mod_info::CLAN_CAPACITY_API));
        }
        use gba_core::rom_data::clan_save_assets::{CLAN_CAPACITY, NEXT_CLAN_CAPACITY};
        if capacity == NEXT_CLAN_CAPACITY && manifest.api < mod_info::FIFTY_CLAN_API {
            return Err(format!("clan_capacity = 50 needs api = {} or later", mod_info::FIFTY_CLAN_API));
        }
        if !matches!(capacity, CLAN_CAPACITY | NEXT_CLAN_CAPACITY) {
            return Err(format!("Unsupported clan_capacity {capacity}. Use 50 for new clan profiles."));
        }
    }
    for id in &manifest.after {
        mod_versions::check_id(id).map_err(|error| format!("after: {id:?}: {error}"))?;
    }
    let named = manifest.requires.iter().chain(&manifest.incompatible).map(|need| &need.id).chain(&manifest.after);
    if named.into_iter().any(|id| *id == manifest.id) {
        return Err("it names itself in requires, after or incompatible".into());
    }
    if let Some(link) = manifest.source.as_ref().filter(|link| !crate::mod_links::is_link(link)) {
        return Err(format!("source: {link:?} is not a link to a mod"));
    }
    if let Some(claims) = &manifest.claims {
        if manifest.api < 5 { return Err("claims needs api = 5 or later".into()); }
        if manifest.api < mod_info::api_namespace("rumor").map_or(mod_info::MOD_API, |namespace| namespace.introduced_api) {
            return Err("claims.rumors namespace is newer than the mod API".into());
        }
        let mut seen = BTreeSet::new();
        for &number in &claims.rumors {
            if !record_assets::FREE_RUMOR_NUMBERS.contains(&number) {
                return Err(format!("claims.rumors: {number:04} is not a documented free rumor ID"));
            }
            if !seen.insert(number) { return Err(format!("claims.rumors: {number:04} is listed twice")); }
        }
    }
    if let Some(assets) = &manifest.requires_assets {
        if manifest.api < 5 { return Err("requires_assets needs api = 5 or later".into()); }
        for (namespace, values) in [
            ("rumor", assets.rumors.as_slice()),
            ("new-item", assets.items.as_slice()),
            ("dialogue-line", assets.dialogue.as_slice()),
            ("sprite-frame", assets.sprite_frames.as_slice()),
            ("battle-unit", assets.battle_units.as_slice()),
        ] {
            if !values.is_empty() {
                let introduced = mod_info::api_namespace(namespace).map_or(mod_info::MOD_API, |contract| contract.introduced_api);
                if manifest.api < introduced {
                    return Err(format!("requires_assets {namespace} namespace needs mod API {introduced} or later"));
                }
            }
        }
        let mut seen = BTreeSet::new();
        for value in &assets.rumors {
            let (owner, number) = rumor_requirement(value).map_err(|error| format!("requires_assets.rumors: {value:?}: {error}"))?;
            if owner == manifest.id { return Err("requires_assets.rumors cannot name its own mod".into()); }
            if !seen.insert((owner, number)) { return Err(format!("requires_assets.rumors: {value:?} is listed twice")); }
        }
        for kind in [FixedAsset::Item, FixedAsset::Dialogue, FixedAsset::SpriteFrame, FixedAsset::BattleUnit] {
            let mut seen = BTreeSet::new();
            for value in kind.requirements(assets) {
                let (owner, first, second) = kind.parse(value).map_err(|error| format!("requires_assets.{}: {value:?}: {error}", kind.field()))?;
                if owner == manifest.id { return Err(format!("requires_assets.{} cannot name its own mod", kind.field())); }
                if !seen.insert((owner, first, second)) { return Err(format!("requires_assets.{}: {value:?} is listed twice", kind.field())); }
            }
        }
    }
    mod_options::check(&manifest.options)?;
    mod_info::check_areas(&manifest.changes)
}

/// What a folder about to be installed says about itself.
pub struct New {
    pub id: String,
    pub title: String,
    pub version: String,
    pub description: String,
    pub requires: Vec<Need>,
    pub options: Vec<ModOption>,
    pub expanded_clan: bool,
}

/// Look at a folder about to be installed. Its files must be understood. The values are checked with the game data at the next start.
pub fn check_new(folder: &Path) -> Result<New, String> {
    let layer = layer(folder, true)?;
    for chosen in mod_options::variants(&layer.manifest.options) {
        check_choices(&layer, &chosen, |_| Ok(())).map_err(|reasons| reasons.join("\n  "))?;
    }
    let title = layer.label();
    let Manifest { id, version, description, requires, options, clan_capacity, .. } = layer.manifest;
    Ok(New { id, title, version, description, requires, options, expanded_clan: clan_capacity.is_some() })
}

/// Understand the files of one mod with some choices, then do `more` with them.
fn check_choices(layer: &Layer, chosen: &Chosen, more: impl FnOnce(&asset_files::FolderEdits) -> Result<(), Vec<String>>) -> Result<(), Vec<String>> {
    let read = || {
        let mut files = [mod_options::read(&layer.folder, &layer.manifest.options, chosen)?];
        if let Some(bytes) = files[0].remove(RACE_PROBE_FILE) {
            race_rules::check_install(&bytes, &layer.manifest)
                .map_err(|error| vec![format!("{RACE_PROBE_FILE}: {error}")])?;
        }
        let scope = mod_names::Scope {
            id: layer.manifest.id.clone(), api: layer.manifest.api,
            required: layer.manifest.requires.iter().map(|need| need.id.clone()).collect(),
            direct: layer.manifest.requires.iter().map(|need| need.id.clone()).collect(),
            defer_dependencies: true,
        };
        let names = mod_names::number_scoped(&mut files, Some(&[scope])).map_err(|(_, reasons)| reasons)?;
        let result = asset_files::parse(&files[0]).and_then(|edits| {
            character_rules::check_api(&layer.manifest, &edits)?;
            more(&edits)
        });
        result.map_err(|reasons| reasons.iter().map(|reason| names.explain(0, reason)).collect::<Vec<_>>())
    };
    let about = |reason: String| if chosen.is_empty() { reason } else { format!("with {}: {reason}", mod_options::explain(chosen)) };
    read().map_err(|reasons| reasons.into_iter().map(about).collect())
}

/// What is wrong with the choices that are not in use, for authors. The others are compiled anyway.
pub fn check_options(mods: &Resolved, compile: impl Fn(Resolved) -> Result<Compiled, String>) -> Vec<String> {
    let mut problems = Vec::new();
    for (at, layer) in mods.layers.iter().enumerate() {
        for chosen in &mod_options::variants(&layer.manifest.options)[1..] {
            let mut selected = mods.clone();
            selected.layers[at].chosen = chosen.clone();
            let context = format!("{} with {}", layer.title(), mod_options::explain(chosen));
            match compile(selected) {
                Err(reason) => problems.push(format!("{context}: {reason}")),
                Ok(result) => {
                    for (title, reasons) in result.skipped.iter().filter(|(title, _)| !mods.skipped.iter().any(|(old, _)| old == title)) {
                        problems.push(format!("{context}: {title}: {}", reasons.join("; ")));
                    }
                }
            }
        }
    }
    problems
}

/// Start a mod: a folder with its description, turned on. Returns the folder.
pub fn create(folder: &Path, id: &str) -> Result<PathBuf, String> {
    mod_versions::check_id(id)?;
    let place = folder.join(id);
    if place.exists() || folder.is_dir() && find(folder)?.layers.contains_key(id) {
        return Err(format!("there is already a mod with the id {id:?}"));
    }
    let words = id.replace(['-', '_'], " ");
    let name = words[..1].to_uppercase() + &words[1..];
    let text = format!(
        r##"# Every field is explained in docs/modding.md.
id = "{id}" # Other mods name yours with it, so it never changes.
api = {api}
name = "{name}"
version = "0.1"
description = "Say here what the mod changes"
# author = "You"
# changes = ["items"]
# source = "https://github.com/you/{id}"
# requires = ["other-mod = 1.2"]
"##,
        api = mod_info::MOD_API
    );
    let error = |e: std::io::Error| format!("Cannot create {}: {e}", place.display());
    std::fs::create_dir_all(&place).map_err(error)?;
    std::fs::write(place.join(MANIFEST), text).map_err(error)?;
    set_enabled(folder, id, true)?;
    Ok(place)
}

/// What an author should correct in the description of a mod.
fn manifest_warnings(layer: &Layer) -> Vec<String> {
    if !layer.folder.join(MANIFEST).exists() {
        return Vec::new();
    }
    let manifest = &layer.manifest;
    let mut warnings = Vec::new();
    let names = mod_options::names(&layer.folder);
    if let Some((file, level)) = mod_info::later_file(manifest.api, names.iter()) {
        warnings.push(format!("{MANIFEST}: {file} needs api = {level}; an older game would not say that it must be updated"));
    }
    let mut found = mod_info::areas(names.iter());
    if manifest.clan_capacity.is_some() {
        found.insert("clans");
    }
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
    let set = profile_in_use(folder)?;
    for (id, layer) in &mut layers {
        layer.chosen = set.as_ref().and_then(|set| set.options.get(id)).cloned().unwrap_or_default();
    }
    let winners = set.as_ref().map(|set| set.winners.clone()).unwrap_or_default();
    let mut found = Resolved { layers: Vec::new(), skipped: broken, winners };
    if let Some(enabled) = set.map(|set| set.enabled) {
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
    pub requires: Vec<Need>,
    pub options: Vec<ModOption>,
    pub chosen: Chosen,
    pub(crate) expanded_clan: bool,
}
impl Installed {
    /// Where its files are, with those of the player's choices.
    pub fn folders(&self) -> Vec<PathBuf> {
        mod_options::folders(&self.folder, &self.options, &self.chosen)
    }
    /// Areas of the game that its files change.
    pub fn changes(&self) -> Vec<&'static str> {
        let mut areas = mod_info::areas(mod_options::names(&self.folder).iter());
        if self.expanded_clan {
            areas.insert("clans");
        }
        areas.into_iter().collect()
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
    let set = profile_in_use(folder)?;
    let chosen = |id: &String| set.as_ref().and_then(|set| set.options.get(id)).cloned().unwrap_or_default();
    let list = set.as_ref().map(|set| &set.enabled);
    let enabled = |id: &String| list.is_none_or(|ids| ids.contains(id));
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
        requires: Vec::new(),
        options: Vec::new(),
        chosen: Chosen::new(),
        expanded_clan: false,
    };
    let mut mods: Vec<_> = found
        .layers
        .into_values()
        .map(|layer| Installed {
            enabled: enabled(&layer.manifest.id),
            chosen: chosen(&layer.manifest.id),
            expanded_clan: layer.manifest.clan_capacity.is_some(),
            title: layer.title(),
            label: layer.label(),
            description: layer.manifest.description,
            id: layer.manifest.id,
            problem: None,
            folder: layer.folder,
            version: layer.manifest.version,
            api: Some(layer.manifest.api),
            source: layer.manifest.source,
            requires: layer.manifest.requires,
            options: layer.manifest.options,
        })
        .chain(found.broken.into_iter().map(|(name, reasons)| problem(name, reasons)))
        .collect();
    let place = |id: &String| list.into_iter().flatten().position(|other| other == id);
    mods.sort_by_cached_key(|found| (!found.enabled, place(&found.id), found.id.clone()));
    Ok(mods)
}

/// The profile in use, or `None` without a list: then every mod is active.
fn profile_in_use(folder: &Path) -> Result<Option<Profile>, String> {
    let list = folder.join(LIST);
    if !list.exists() {
        return Ok(None);
    }
    Ok(Some(toml_file::<List>(&list)?.active(std::mem::take)))
}

fn enabled(folder: &Path) -> Result<Option<Vec<String>>, String> {
    Ok(profile_in_use(folder)?.map(|set| set.enabled))
}

/// Choose one of the things that a mod offers, for the profile in use.
pub fn choose(folder: &Path, id: &str, option: &str, choice: &str) -> Result<(), String> {
    let found = installed(folder)?.into_iter().find(|found| found.id == id).ok_or_else(|| format!("there is no mod with the id {id:?}"))?;
    let known = found.options.iter().find(|one| one.id == option).ok_or_else(|| format!("{id} has no option {option:?}"))?;
    if !known.choices.iter().any(|one| one.id == choice) {
        let choices: Vec<_> = known.choices.iter().map(|one| one.id.as_str()).collect();
        return Err(format!("{option} has no choice {choice:?}; there are {}", choices.join(", ")));
    }
    edit_list(folder, |list| {
        list.active(|set| set.options.entry(id.into()).or_default().insert(option.into(), choice.into()));
    })
}

/// The values for which the player chose the mod that wins.
pub fn winners(folder: &Path) -> Result<Winners, String> {
    Ok(profile_in_use(folder)?.map(|set| set.winners).unwrap_or_default())
}

/// Let one mod win a value whatever the order, or `None` to go back to the order.
pub fn set_winner(folder: &Path, place: &str, id: Option<&str>) -> Result<(), String> {
    if let Some(id) = id.filter(|id| !installed(folder).is_ok_and(|found| found.iter().any(|found| found.id == *id))) {
        return Err(format!("there is no mod with the id {id:?}"));
    }
    edit_list(folder, |list| {
        list.active(|set| match id {
            Some(id) => set.winners.insert(place.into(), id.into()),
            None => set.winners.remove(place),
        });
    })
}

/// The mods that the next start will try to use.
pub fn enabled_ids(folder: &Path) -> Result<Vec<String>, String> {
    Ok(installed(folder)?.into_iter().filter(|found| found.enabled).map(|found| found.id).collect())
}

/// The mods that some profile uses.
pub fn in_profiles(folder: &Path) -> Result<Vec<String>, String> {
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    if !has_list(folder) {
        return chosen(folder);
    }
    let list: List = toml_file(&folder.join(LIST))?;
    Ok(list.profiles.into_values().flat_map(|profile| profile.enabled).chain(list.enabled).collect())
}

/// Write down which mods are active, if nobody did yet.
pub fn keep_list(folder: &Path) -> Result<(), String> {
    if has_list(folder) {
        return Ok(());
    }
    std::fs::create_dir_all(folder).map_err(|e| format!("Cannot create {}: {e}", folder.display()))?;
    edit_list(folder, |_| ())
}

/// Whether the player chose mods already. Until then all of them are active.
fn has_list(folder: &Path) -> bool {
    folder.join(LIST).exists()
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
        for winners in list.profiles.values_mut().map(|profile| &mut profile.winners).chain([&mut list.winners]) {
            winners.retain(|_, winner| winner != id);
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
    edit_list(folder, |list| list.active(|set| set.enabled = ids.to_vec()))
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
    edit_list(folder, |list| {
        let set = list.active(|set| set.clone());
        list.profiles.insert(id.clone(), Profile { name, ..set });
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
pub const CHARACTER_SAVE_DIRECTORY: &str = "CharacterModSaves";
const EXPANDED_CLAN_SAVE_DIRECTORY: &str = "ExpandedClanSaves";
const FIFTY_CLAN_SAVE_DIRECTORY: &str = "ExpandedClan50Saves";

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

/// Character packs need a fresh ownership history. Keep one save family per
/// profile so content updates and load order changes use the same journal.
pub fn character_save_path(original: &Path, profile: &str) -> PathBuf {
    let modded = save_path(original, profile);
    original.with_file_name(CHARACTER_SAVE_DIRECTORY).join(modded.file_name().unwrap_or_default())
}

fn clan_save_family(save: &Path) -> Option<(&Path, u32)> {
    use gba_core::rom_data::clan_save_assets::{CLAN_CAPACITY, NEXT_CLAN_CAPACITY};
    save.ancestors().skip(1).find_map(|ancestor| {
        let name = ancestor.file_name()?;
        if name == EXPANDED_CLAN_SAVE_DIRECTORY {
            Some((ancestor, CLAN_CAPACITY))
        } else if name == FIFTY_CLAN_SAVE_DIRECTORY {
            Some((ancestor, NEXT_CLAN_CAPACITY))
        } else {
            None
        }
    })
}

pub fn save_clan_capacity(save: &Path) -> Option<u32> {
    clan_save_family(save).map(|(_, capacity)| capacity)
}

pub fn routed_save_path(
    original: &Path,
    profile: &str,
    capacity: u32,
    has_characters: bool,
    already_owned: bool,
) -> PathBuf {
    use gba_core::ffta_units::CLAN_SLOTS;
    use gba_core::rom_data::clan_save_assets::NEXT_CLAN_CAPACITY;
    let family = clan_save_family(original);
    if family.is_some_and(|(_, source)| source == capacity) || (already_owned && capacity == CLAN_SLOTS) {
        return original.to_path_buf();
    }
    if capacity == CLAN_SLOTS {
        return if has_characters { character_save_path(original, profile) } else { save_path(original, profile) };
    }
    let (root, filename) = if capacity == NEXT_CLAN_CAPACITY {
        let source_folder = family.map(|(folder, _)| folder).or_else(|| {
            original.parent().filter(|folder| folder.file_name().is_some_and(|name| name == CHARACTER_SAVE_DIRECTORY))
        });
        match source_folder {
            Some(folder) => (folder.with_file_name(FIFTY_CLAN_SAVE_DIRECTORY), original.to_path_buf()),
            None => {
                let source = crate::game_saves::GameSaves::new(original);
                let filename = crate::game_saves::GameSaves::new(&save_path(source.base_path(), profile))
                    .path(source.current).expect("the selected slot path");
                (original.with_file_name(FIFTY_CLAN_SAVE_DIRECTORY), filename)
            }
        }
    } else {
        (original.with_file_name(EXPANDED_CLAN_SAVE_DIRECTORY), save_path(original, profile))
    };
    let filename = filename.file_name().unwrap_or_default();
    if has_characters || already_owned {
        root.join(CHARACTER_SAVE_DIRECTORY).join(filename)
    } else {
        root.join(filename)
    }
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
                found.winners.extend(more.winners);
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

pub fn check_race_probe(folders: &[PathBuf], rom: &[u8], dataset: Option<&Dataset>) -> Result<String, String> {
    race_rules::check(&resolve(folders)?, rom, dataset)
}

pub fn build_race_probe(folders: &[PathBuf], rom: &[u8], dataset: Option<&Dataset>) -> Result<Vec<u8>, String> {
    race_rules::build(&resolve(folders)?, rom, dataset)
}

pub fn compile_for_author(dataset: &Dataset, mods: Resolved, rom: Option<&[u8]>) -> Result<Compiled, String> {
    if race_rules::selected(&mods) {
        let rom = rom.ok_or("Race mods require recomp assets check or build with --rom <EUR ROM>")?;
        return race_rules::compile_for_author(&mods, rom, dataset);
    }
    compile(dataset, mods)
}

const RACE_SAVE_DIRECTORY: &str = "RaceProbeSaves";

pub fn race_save_path(original: &Path, binding: Option<&[u8; 32]>, profile: &str, capacity: u32) -> Result<Option<PathBuf>, String> {
    use gba_core::{ffta_units::CLAN_SLOTS, rom_data::clan_save_assets::NEXT_CLAN_CAPACITY};
    let family = original.ancestors().skip(1).find(|path| path.file_name().is_some_and(|name| name == RACE_SAVE_DIRECTORY));
    let Some(binding) = binding else {
        return if family.is_some() {
            Err("Select the matching race asset pack to open this campaign save".into())
        } else {
            Ok(None)
        };
    };
    let identity = crate::assets::hex(binding);
    if let Some(family) = family {
        if save_clan_capacity(original).unwrap_or(CLAN_SLOTS) == capacity
            && original.parent().is_some_and(|parent| parent.parent() == Some(family) && parent.file_name().is_some_and(|name| name == identity.as_str()))
        {
            return Ok(Some(original.to_path_buf()));
        }
        return Err("This campaign save belongs to a different race asset pack".into());
    }
    if capacity == NEXT_CLAN_CAPACITY {
        let routed = routed_save_path(original, profile, capacity, false, false);
        let (root, _) = clan_save_family(&routed).ok_or("Missing 50-member save directory")?;
        return Ok(Some(root.join(RACE_SAVE_DIRECTORY).join(identity)
            .join(routed.file_name().ok_or("Missing campaign save filename")?)));
    }
    let source = crate::game_saves::GameSaves::new(original);
    let base = save_path(source.base_path(), profile);
    let result = original.with_file_name(RACE_SAVE_DIRECTORY).join(identity).join(base.file_name().ok_or("Missing campaign save filename")?);
    crate::game_saves::GameSaves::new(&result).path(source.current).map(Some)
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
        for at in 0..found.layers.len() {
            let manifest = &found.layers[at].manifest;
            let version = |id: &String| found.layers.iter().find(|layer| layer.manifest.id == *id).map(|layer| layer.manifest.version.as_str());
            let missing = manifest.requires.iter().find_map(|need| match version(&need.id) {
                None => Some(format!("needs the mod {need}, which is not active")),
                Some(version) => (!need.fits(version)).then(|| format!("needs the mod {need}, but it is {version}")),
            });
            let reason = missing.or_else(|| {
                let other = manifest.incompatible.iter().find(|other| version(&other.id).is_some_and(|version| other.fits(version)));
                other.map(|other| format!("cannot be used together with {other}"))
            });
            if let Some(reason) = reason {
                leave_out(&mut found, at, reason)?;
                continue 'check;
            }
        }
        break;
    }
    let mut waiting = std::mem::take(&mut found.layers);
    while !waiting.is_empty() {
        let blocked = |layer: &Layer| {
            let mut first = layer.manifest.requires.iter().map(|need| &need.id).chain(&layer.manifest.after);
            first.any(|id| waiting.iter().any(|other| other.manifest.id == *id))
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

fn namespace_contract(manifest: &Manifest, namespace: &str) -> Result<(), Vec<String>> {
    let contract = mod_info::api_namespace(namespace).ok_or_else(|| vec![format!("mod API namespace {namespace:?} is not registered")])?;
    // Direct resolver unit tests construct manifests without an on-disk API.
    // Real manifests always have API >= OLDEST_MOD_API; do not let the
    // category resolver silently accept an API below the namespace contract.
    if manifest.api != 0 && manifest.api < contract.introduced_api {
        return Err(vec![format!("{namespace} namespace needs mod API {} or later, but this mod declares {}", contract.introduced_api, manifest.api)]);
    }
    Ok(())
}

fn claim_font_slots<'a>(
    owners: &mut BTreeMap<usize, &'a str>,
    manifest: &'a Manifest,
    letters: &gba_core::rom_data::font_assets::LetterEdits,
) -> Result<(), Vec<String>> {
    namespace_contract(manifest, "font-slot")?;
    let mut errors = Vec::new();
    for &slot in letters.keys() {
        if let Some(owner) = owners.get(&slot) {
            if !manifest.requires.iter().any(|need| need.id == *owner) {
                errors.push(format!("data/font.json letter {slot:04}: {:?} and {owner:?} both define this font slot. Use a different slot, or require {owner:?} to edit it.", manifest.id));
            }
        }
    }
    if !errors.is_empty() { return Err(errors); }
    for &slot in letters.keys() {
        owners.entry(slot).or_insert(&manifest.id);
    }
    Ok(())
}

fn hd_namespace_contract(layer: &Layer) -> Result<(), Vec<String>> {
    if mod_options::names(&layer.folder).iter().any(|name| name.starts_with("hd/") || name.starts_with("wide/")) {
        namespace_contract(&layer.manifest, "hd-texture-square")?;
    }
    Ok(())
}

fn animation_namespace_contract(layer: &Layer) -> Result<(), Vec<String>> {
    if mod_options::names(&layer.folder).iter().any(|name| name.starts_with("data/animations/")) {
        namespace_contract(&layer.manifest, "animation-action")?;
    }
    Ok(())
}

fn event_namespace_contract(layer: &Layer) -> Result<(), Vec<String>> {
    if mod_options::names(&layer.folder).iter().any(|name| name.starts_with("data/events/")) {
        namespace_contract(&layer.manifest, "event-task")?;
    }
    Ok(())
}

fn new_language_codes(files: &Files) -> BTreeSet<String> {
    files.keys().filter_map(|name| {
        if !asset_files::of_new_language(name) { return None; }
        name.strip_prefix("text/").and_then(|rest| rest.split_once('/').map(|(code, _)| code))
    }).map(str::to_string).collect()
}

fn claim_new_languages<'a>(
    owners: &mut BTreeMap<String, &'a str>,
    manifest: &'a Manifest,
    files: &Files,
) -> Result<(), Vec<String>> {
    let codes = new_language_codes(files);
    if codes.is_empty() {
        return Ok(());
    }
    namespace_contract(manifest, "new-language")?;
    let mut errors = Vec::new();
    for code in &codes {
        if let Some(owner) = owners.get(code) {
            if !manifest.requires.iter().any(|need| need.id == *owner) {
                errors.push(format!("new language {code:?}: {:?} and {owner:?} both define this locale code. Use a different code, or require {owner:?} to edit it.", manifest.id));
            }
        }
    }
    if !errors.is_empty() { return Err(errors); }
    for code in codes {
        owners.entry(code).or_insert(&manifest.id);
    }
    Ok(())
}

/// New item numbers are stored in saves. Keep the first definition as the owner
/// and allow another mod to edit its fields only through a declared dependency.
fn claim_new_items<'a>(
    owners: &mut BTreeMap<usize, &'a str>,
    manifest: &'a Manifest,
    items: &NewItems,
) -> Result<(), Vec<String>> {
    let numbers = items.numbers();
    if numbers.is_empty() {
        return Ok(());
    }
    namespace_contract(manifest, "new-item")?;
    let mut errors = Vec::new();
    for (number, owner) in numbers.iter().filter_map(|number| owners.get(number).map(|owner| (number, owner))) {
        if !manifest.requires.iter().any(|need| need.id == *owner) {
            errors.push(format!("data/new_items.json item {number:04}: {:?} and {owner:?} both define this ID. Use a different ID for a new item, or require {owner:?} to edit its item.", manifest.id));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    for number in numbers {
        owners.entry(number).or_insert(&manifest.id);
    }
    Ok(())
}

/// A new unit number belongs to its first valid mod within one battle.
fn claim_new_battle_units<'a>(
    owners: &mut BTreeMap<(usize, usize), &'a str>,
    manifest: &'a Manifest,
    battles: &battle_assets::BattleEdits,
    original_count: impl Fn(usize) -> Option<usize>,
) -> Result<(), Vec<String>> {
    namespace_contract(manifest, "battle-unit")?;
    let mut entries = BTreeSet::new();
    for (&battle, edit) in battles {
        let Some(count) = original_count(battle) else { continue };
        entries.extend(edit.units.keys().filter_map(|key| {
            let number = key.parse::<usize>().ok()?;
            (number > count && format!("{number:02}") == *key).then_some((battle, number))
        }));
    }
    let errors: Vec<_> = entries.iter().filter_map(|&(battle, unit)| {
        let owner = owners.get(&(battle, unit))?;
        (!manifest.requires.iter().any(|need| need.id == *owner)).then(|| format!(
            "data/battles.json battle {battle:04} unit {unit:02}: {:?} and {owner:?} both define this new unit ID. Use a different unit number, or require {owner:?} to edit it.", manifest.id
        ))
    }).collect();
    if !errors.is_empty() { return Err(errors); }
    for entry in entries { owners.entry(entry).or_insert(&manifest.id); }
    Ok(())
}

/// New frame numbers are local to a sprite sheet; original frames still use
/// ordinary pixel-level merging. The exported sheet's last color marks pixels
/// outside the original drawing, unless it also occurs in the real palette.
fn new_sprite_frames(sheet: &Image, original: &Image, frame: (usize, usize), count: usize) -> BTreeSet<usize> {
    let columns = sheet.width / frame.0;
    let colors: Vec<_> = original.colors.iter().map(|rgb| palette_assets::nearest(*rgb)).collect();
    let outside = colors.last().copied();
    let mut found = BTreeSet::new();
    for (at, &pixel) in sheet.pixels.iter().enumerate().filter(|(_, pixel)| **pixel != 0) {
        let Some(color) = sheet.colors.get(usize::from(pixel)).map(|rgb| palette_assets::nearest(*rgb)) else { continue };
        if Some(color) == outside && !colors.get(1..colors.len().saturating_sub(1)).is_some_and(|palette| palette.contains(&color)) { continue; }
        let number = at / sheet.width / frame.1 * columns + at % sheet.width / frame.0;
        if number >= count { found.insert(number); }
    }
    found
}

fn claim_new_sprite_frames<'a>(
    owners: &mut BTreeMap<(usize, usize), &'a str>,
    manifest: &'a Manifest,
    entries: &BTreeSet<(usize, usize)>,
) -> Result<(), Vec<String>> {
    namespace_contract(manifest, "sprite-frame")?;
    let errors: Vec<_> = entries.iter().filter_map(|&(sheet, frame)| {
        let owner = owners.get(&(sheet, frame))?;
        (!manifest.requires.iter().any(|need| need.id == *owner)).then(|| format!(
            "graphics/sprites/{sheet:04}.png frame {frame:04}: {:?} and {owner:?} both define this new frame ID. Use a different frame, or require {owner:?} to edit it.", manifest.id
        ))
    }).collect();
    if !errors.is_empty() { return Err(errors); }
    for &entry in entries { owners.entry(entry).or_insert(&manifest.id); }
    Ok(())
}

const SOUND_INSTRUMENT_SETS: [&str; 3] = ["sounds_1", "sounds_2", "sounds_3"];

/// Fixed sound-instrument IDs belong to one mod within each sound set.
fn claim_new_sound_instruments<'a>(
    owners: &mut BTreeMap<(String, String), &'a str>,
    manifest: &'a Manifest,
    instruments: &instrument_assets::Instruments,
    original: &instrument_assets::Instruments,
) -> Result<(), Vec<String>> {
    namespace_contract(manifest, "instrument")?;
    let mut entries = BTreeSet::new();
    for set in SOUND_INSTRUMENT_SETS {
        for key in instruments.get(set).into_iter().flat_map(|entries| entries.keys()) {
            if !original.get(set).is_some_and(|entries| entries.contains_key(key)) {
                entries.insert((set.to_string(), key.clone()));
            }
        }
    }
    let errors: Vec<_> = entries.iter().filter_map(|(set, key)| {
        let owner = owners.get(&(set.clone(), key.clone()))?;
        let follows = manifest.requires.iter().any(|need| need.id == *owner) || manifest.after.iter().any(|id| id.as_str() == *owner);
        (!follows).then(|| format!("data/instruments.json {set} {key}: {:?} and {owner:?} both define this new instrument ID. Use a different number or declare an intentional override with requires or after.", manifest.id))
    }).collect();
    if !errors.is_empty() { return Err(errors); }
    for entry in entries { owners.entry(entry).or_insert(&manifest.id); }
    Ok(())
}

/// Overlay the fields that a dependent changes, using the same single-kind
/// rule as the final instrument merger.
fn overlay_instrument(base: &mut instrument_assets::Instrument, edit: &instrument_assets::Instrument) {
    if edit.sample.is_some() || edit.square.is_some() || edit.wave.is_some() || edit.noise.is_some() || edit.notes.is_some() {
        base.sample = None; base.square = None; base.wave = None; base.noise = None; base.notes = None;
    }
    macro_rules! field { ($($field:ident),+) => { $(if edit.$field.is_some() { base.$field = edit.$field.clone(); })+ }; }
    field!(sample, fixed_pitch, square, generator, wave, noise, notes, attack, decay, sustain, release);
}

/// A new dialogue line has one identity across languages, scoped to its bank.
/// Existing lines retain the ordinary merge rules. A later translation or edit
/// of a new line must directly require its original author.
fn claim_new_dialogue<'a>(
    owners: &mut BTreeMap<(usize, usize), &'a str>,
    manifest: &'a Manifest,
    text: &text_assets::Edits,
    original_count: impl Fn(usize) -> usize,
) -> Result<(), Vec<String>> {
    namespace_contract(manifest, "dialogue-line")?;
    let mut entries = BTreeSet::new();
    for (&(table, _language), lines) in text {
        if let text_assets::Table::Dialogue(bank) = table {
            let first_new = original_count(bank);
            entries.extend(lines.keys().filter(|&&line| line >= first_new).map(|&line| (bank, line)));
        }
    }
    let errors: Vec<_> = entries.iter().filter_map(|&(bank, line)| {
        let owner = owners.get(&(bank, line))?;
        (!manifest.requires.iter().any(|need| need.id == *owner)).then(|| format!(
            "dialogue/bank_{bank:02} line {line:04}: {:?} and {owner:?} both define this ID. Use a different line for new dialogue, or require {owner:?} to edit its line.", manifest.id
        ))
    }).collect();
    if !errors.is_empty() { return Err(errors); }
    for entry in entries { owners.entry(entry).or_insert(&manifest.id); }
    Ok(())
}

/// A free rumor can be defined by its changed record or formerly dummy body.
/// Its title is an existing shared string, so only an explicit claim can
/// identify a title-only definition without claiming ordinary base-game edits.
fn changed_rumors(
    edits: &asset_files::FolderEdits,
    title_ids: &BTreeSet<usize>,
    original_records: &Value,
    mut original_text: impl FnMut(text_assets::Table, usize, usize) -> Result<String, String>,
) -> Result<BTreeSet<usize>, Vec<String>> {
    let mut changed = BTreeSet::new();
    if let Some(records) = edits.records.get("rumors") {
        for (&number, fields) in records {
            if !record_assets::FREE_RUMOR_NUMBERS.contains(&number) { continue; }
            let original = original_records.get("rumors").and_then(|rows| rows.get(format!("{number:04}")));
            if fields.iter().filter(|(key, _)| key.as_str() != "name").any(|(key, value)| {
                serde_json::to_value(value).ok().as_ref() != original.and_then(|row| row.get(key))
            }) { changed.insert(number); }
        }
    }
    let titles = text_assets::Table::from_name("strings/misc_labels").expect("published text table");
    for (&(table, language), entries) in &edits.text {
        if table != text_assets::Table::Archive(13) && table != titles { continue; }
        let base = if language < text_assets::LOCALES.len() { language } else {
            edits.languages.get(language - text_assets::LOCALES.len()).ok_or_else(|| vec!["new language is missing its base".into()])?.like
        };
        for (&entry, text) in entries {
            let Some(number) = (if table == titles { entry.checked_sub(1) } else { Some(entry) }) else { continue };
            if !record_assets::FREE_RUMOR_NUMBERS.contains(&number) || table == titles && !title_ids.contains(&number) { continue; }
            let original = original_text(table, base, entry).map_err(|error| vec![format!("{} entry {entry:04}: {error}", table.name())])?;
            if !text_assets::same_text(text, &original) { changed.insert(number); }
        }
    }
    Ok(changed)
}

fn claim_new_rumors<'a>(
    owners: &mut BTreeMap<usize, &'a str>,
    manifest: &'a Manifest,
    edits: &asset_files::FolderEdits,
    original_records: &Value,
    original_text: impl FnMut(text_assets::Table, usize, usize) -> Result<String, String>,
) -> Result<(), Vec<String>> {
    let explicit: BTreeSet<_> = manifest.claims.iter().flat_map(|claims| claims.rumors.iter().copied()).collect();
    let mut entries = changed_rumors(edits, &explicit, original_records, original_text)?;
    entries.extend(explicit);
    if entries.is_empty() {
        return Ok(());
    }
    namespace_contract(manifest, "rumor")?;
    let errors: Vec<_> = entries.iter().filter_map(|number| {
        let owner = owners.get(number)?;
        (!manifest.requires.iter().any(|need| need.id == *owner)).then(|| format!(
            "rumor {number:04}: {:?} and {owner:?} both claim this new rumor ID. Use a different free ID, or require {owner:?} to edit it.", manifest.id
        ))
    }).collect();
    if !errors.is_empty() { return Err(errors); }
    for number in entries { owners.entry(number).or_insert(&manifest.id); }
    Ok(())
}

/// The dependency graph is already sorted and checked by `sort`.
fn dependency_layers(mods: &Resolved, at: usize) -> BTreeSet<usize> {
    let mut needed = BTreeSet::new();
    let mut pending = vec![at];
    while let Some(index) = pending.pop() {
        for need in &mods.layers[index].manifest.requires {
            if let Some(other) = mods.layers.iter().position(|layer| layer.manifest.id == need.id) {
                if needed.insert(other) {
                    pending.push(other);
                }
            }
        }
    }
    needed
}

fn has_asset_requirements(mods: &Resolved, kind: FixedAsset) -> bool {
    mods.layers.iter().any(|layer| layer.manifest.requires_assets.as_ref().is_some_and(|assets| !kind.requirements(assets).is_empty()))
}

/// A requirement is checked even when no active mod owns the number: a
/// dependency update must not turn a removed asset into an untracked reference.
fn check_asset_requirements<'a>(
    mods: &Resolved,
    kind: FixedAsset,
    owner_of: impl Fn(usize, usize) -> Option<&'a str>,
    present: impl Fn(usize, usize) -> bool,
) -> Option<(usize, Vec<String>)> {
    for (at, layer) in mods.layers.iter().enumerate() {
        for value in layer.manifest.requires_assets.iter().flat_map(|assets| kind.requirements(assets)) {
            let (wanted, first, second) = match kind.parse(value) {
                Ok(parts) => parts,
                Err(error) => return Some((at, vec![format!("requires_assets.{} {value:?}: {error}", kind.field())])),
            };
            let required = dependency_layers(mods, at).iter().any(|&other| mods.layers[other].manifest.id == wanted);
            let actual = owner_of(first, second);
            let reason = if !required { Some(format!("mod {wanted:?} is not a required dependency")) }
                else if actual != Some(wanted) { Some(match actual {
                    Some(owner) => format!("is owned by {owner:?}, not {wanted:?}"),
                    None => format!("is not supplied by {wanted:?}"),
                }) } else if !present(first, second) { Some(format!("from {wanted:?} is missing from the selected files")) } else { None };
            if let Some(reason) = reason {
                return Some((at, vec![format!("requires_assets.{} {value:?}: {reason}", kind.field())]));
            }
        }
    }
    None
}

/// Include the items supplied by required mods when checking a mod's references.
fn dependency_items(
    mods: &Resolved,
    contents: &[Files],
    at: usize,
    edits: &mut asset_files::FolderEdits,
) -> Result<(), Vec<String>> {
    fn overlay(target: &mut Value, value: &Value) {
        match (target.as_object_mut(), value.as_object()) {
            (Some(target), Some(value)) => for (key, value) in value {
                overlay(target.entry(key.clone()).or_insert(Value::Null), value);
            },
            _ => *target = value.clone(),
        }
    }
    let mut items = Value::Object(Map::new());
    for other in dependency_layers(mods, at).into_iter().chain(std::iter::once(at)) {
        // The individual files were parsed before this point. Preserve their
        // actual fields: deserializing a partial item supplies empty defaults.
        let Some(bytes) = contents[other].get("data/new_items.json") else { continue };
        let value: Value = serde_json::from_slice(bytes).map_err(|error| vec![format!("data/new_items.json: {error}")])?;
        if let Some(value) = value.get("items") { overlay(&mut items, value); }
    }
    edits.new_items = serde_json::from_value(serde_json::json!({"items":items})).map_err(|error| vec![format!("data/new_items.json: {error}")])?;
    Ok(())
}

/// New units must be contiguous. A dependent can add the next unit or edit a
/// required mod's unit using just the fields it changes.
fn dependency_battle_units(
    mods: &Resolved,
    contents: &[Files],
    at: usize,
    edits: &mut asset_files::FolderEdits,
    original_count: impl Fn(usize) -> Option<usize>,
) -> Result<(), Vec<String>> {
    if edits.battles.is_empty() { return Ok(()); }
    let needed = dependency_layers(mods, at);
    if needed.is_empty() { return Ok(()); }
    let mut inherited = battle_assets::BattleEdits::new();
    for other in needed {
        for (battle, edit) in asset_files::parse(&contents[other])?.battles {
            let Some(count) = original_count(battle) else { continue };
            if !edits.battles.get(&battle).is_some_and(|own| own.units.keys().any(|key| key.parse::<usize>().is_ok_and(|number| number > count))) { continue; }
            for (key, unit) in edit.units {
                if key.parse::<usize>().is_ok_and(|number| number > count) {
                    inherited.entry(battle).or_default().units.entry(key).or_default().extend(unit);
                }
            }
        }
    }
    for (battle, inherited) in inherited {
        let own = &mut edits.battles.get_mut(&battle).expect("only edited battles inherit units").units;
        for (key, mut unit) in inherited.units {
            if let Some(fields) = own.remove(&key) { unit.extend(fields); }
            own.insert(key, unit);
        }
    }
    Ok(())
}

/// Validate a dependent's new sound instruments and their split-note targets
/// with the new instruments in its requirements. A direct `after` retains the
/// published ability to replace that mod's same-numbered instrument.
fn dependency_sound_instruments(
    mods: &Resolved,
    contents: &[Files],
    at: usize,
    original: &instrument_assets::Instruments,
    edits: &mut asset_files::FolderEdits,
) -> Result<(), Vec<String>> {
    let needed = dependency_layers(mods, at);
    let mut inherited = instrument_assets::Instruments::new();
    let mut samples = BTreeMap::new();
    for other in 0..at {
        let required = needed.contains(&other);
        let ordered = mods.layers[at].manifest.after.contains(&mods.layers[other].manifest.id);
        if !required && !ordered { continue; }
        let dependency = asset_files::parse(&contents[other])?;
        let mut ordered_samples = BTreeSet::new();
        for set in SOUND_INSTRUMENT_SETS {
            for (key, value) in dependency.audio.instruments.get(set).into_iter().flatten() {
                let new = !original.get(set).is_some_and(|entries| entries.contains_key(key));
                let own = edits.audio.instruments.get(set).is_some_and(|entries| entries.contains_key(key));
                if new && (required || own) {
                    ordered_samples.extend(value.sample);
                    overlay_instrument(inherited.entry(set.into()).or_default().entry(key.clone()).or_default(), value);
                }
            }
        }
        samples.extend(dependency.audio.samples.into_iter().filter(|(number, _)| required || ordered_samples.contains(number)));
    }
    for set in SOUND_INSTRUMENT_SETS {
        let own = edits.audio.instruments.remove(set).unwrap_or_default();
        let mut combined = inherited.remove(set).unwrap_or_default();
        for (key, value) in own {
            overlay_instrument(combined.entry(key).or_default(), &value);
        }
        if !combined.is_empty() { edits.audio.instruments.insert(set.into(), combined); }
    }
    let needed_samples: BTreeSet<_> = edits.audio.instruments.iter().filter(|(set, _)| SOUND_INSTRUMENT_SETS.contains(&set.as_str()))
        .flat_map(|(_, entries)| entries.values().filter_map(|instrument| instrument.sample)).collect();
    for number in needed_samples {
        if let Some(sample) = samples.remove(&number) { edits.audio.samples.entry(number).or_insert(sample); }
    }
    Ok(())
}

/// A dependent event may use new dialogue supplied by required mods. Supply
/// only new original-locale lines for the individual build; the final build
/// still merges each mod's own files in the usual order.
fn dependency_dialogue(
    dataset: &Dataset,
    mods: &Resolved,
    contents: &[Files],
    at: usize,
    edits: &mut asset_files::FolderEdits,
) -> Result<(), Vec<String>> {
    if edits.events.is_empty() { return Ok(()); }
    let mut supplied = text_assets::Edits::new();
    for other in dependency_layers(mods, at) {
        for ((table, language), lines) in asset_files::parse(&contents[other])?.text {
            let text_assets::Table::Dialogue(_) = table else { continue };
            if language >= text_assets::LOCALES.len() { continue; }
            let first = dataset.sources().entry_count(table, 0);
            // This pack is only a validation scratch result. Placeholders give
            // events the dependency's line count without requiring its font or
            // other assets to be compiled again as part of this mod.
            supplied.entry((table, language)).or_default().extend(lines.into_keys().filter(|line| *line >= first).map(|line| (line, "A".to_string())));
        }
    }
    for (key, lines) in std::mem::take(&mut edits.text) {
        supplied.entry(key).or_default().extend(lines);
    }
    edits.text = supplied;
    Ok(())
}

fn animation_parts(action: &sprite_assets::Action) -> [(&'static str, &Option<Vec<sprite_assets::Step>>); 6] {
    [("front", &action.front), ("front_2", &action.front_2), ("front_3", &action.front_3),
     ("back", &action.back), ("back_2", &action.back_2), ("back_3", &action.back_3)]
}

/// A dependent animation is validated with the required mods' selected
/// animations and sheets, using the same frame-level merger as the final pack.
fn dependency_sprite_animations(
    dataset: &Dataset,
    mods: &Resolved,
    contents: &[Files],
    at: usize,
    edits: &mut asset_files::FolderEdits,
) -> Result<(), Vec<String>> {
    if edits.animations.is_empty() { return Ok(()); }
    let needed = dependency_layers(mods, at);
    if needed.is_empty() { return Ok(()); }
    let animations: BTreeSet<_> = edits.animations.keys().map(|id| sprite_assets::animation_name(*id)).collect();
    let project = |names: &BTreeSet<String>| -> Vec<(String, Files)> {
        needed.iter().copied().chain(std::iter::once(at)).map(|index| {
            let files = contents[index].iter().filter(|(name, _)| names.contains(*name)).map(|(name, bytes)| (name.clone(), bytes.clone())).collect();
            (mods.layers[index].manifest.id.clone(), files)
        }).collect()
    };
    let merge = |layers| merge_with_details(layers, |name| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes),
        |name| asset_files::shared_parts(dataset, name), &BTreeMap::new()).map(|(files, _)| files).map_err(|error| vec![error]);
    let combined = asset_files::parse(&merge(project(&animations))?)?;
    edits.animations = combined.animations;
    let mut sheets = BTreeSet::new();
    for (&id, actions) in &edits.animations {
        for action in actions.values() {
            for (_, steps) in animation_parts(action) {
                for step in steps.iter().flatten().filter(|step| step.frame.is_some()) {
                    if let Some(sheet) = step.sheet.as_ref().and_then(|sheet| sheet.parse::<usize>().ok()).or(Some(id).filter(|_| step.sheet.is_none())) {
                        sheets.insert(sprite_assets::sheet_name(sheet));
                    }
                }
            }
        }
    }
    // Keep own sheets that are not referenced by an animation as well.
    sheets.extend(edits.sprite_sheets.keys().map(|id| sprite_assets::sheet_name(*id)));
    let combined = asset_files::parse(&merge(project(&sheets))?)?;
    edits.sprite_sheets = combined.sprite_sheets;
    Ok(())
}

/// A dependent instrument must be checked with the samples it actually names.
fn dependency_samples(
    mods: &Resolved,
    contents: &[Files],
    at: usize,
    names: &mod_names::Names,
    edits: &mut asset_files::FolderEdits,
) -> Result<(), Vec<String>> {
    for other in dependency_layers(mods, at) {
        let wanted = names.dependency_samples(at, other);
        if wanted.is_empty() { continue; }
        let dependency = asset_files::parse(&contents[other])?;
        for id in wanted {
            let sample = dependency.audio.samples.get(&id).ok_or_else(|| vec![format!("required sample {id:04} is missing")])?;
            edits.audio.samples.entry(id).or_insert_with(|| sample.clone());
        }
    }
    Ok(())
}

/// Check the actual selected event fields and selected dialogue providers, not
/// just the highest line number in a table. Winner choices cannot silently
/// redirect a reference to an unrelated mod's line.
fn selected_dialogue_references(
    dataset: &Dataset,
    mods: &Resolved,
    contents: &[Files],
    owners: &BTreeMap<(usize, usize), &str>,
) -> Result<Option<(usize, Vec<String>)>, String> {
    let relevant = |name: &str| {
        name.starts_with("data/events/") || name.strip_prefix("text/").and_then(|rest| rest.split_once('/'))
            .is_some_and(|(locale, rest)| text_assets::LOCALES.contains(&locale) && rest.starts_with("dialogue/"))
    };
    let mut selected: Vec<_> = mods.layers.iter().zip(contents).map(|(layer, files)| {
        (layer.manifest.id.clone(), files.iter().filter(|(name, _)| relevant(name)).map(|(name, bytes)| (name.clone(), bytes.clone())).collect::<Files>())
    }).collect();
    mod_winners::settle(&mut selected, &mods.winners);
    let mut present = BTreeSet::new();
    for (_, files) in &selected {
        for (_, bytes) in files.iter().filter(|(name, _)| name.starts_with("text/")) {
            let Ok(value) = serde_json::from_slice::<Value>(bytes) else { continue };
            let Some(text_assets::Table::Dialogue(bank)) = value.get("table").and_then(Value::as_str).and_then(text_assets::Table::from_name) else { continue };
            let Some(entries) = value.get("entries").and_then(Value::as_object) else { continue };
            for key in entries.keys() {
                if let Ok(line) = key.parse::<usize>() { present.insert((bank, line)); }
            }
        }
    }
    if let Some(error) = check_asset_requirements(mods, FixedAsset::Dialogue,
        |bank, line| owners.get(&(bank, line)).copied(), |bank, line| present.contains(&(bank, line))) {
        return Ok(Some(error));
    }
    let events: Vec<(String, Files)> = selected.into_iter().map(|(id, files)| {
        (id, files.into_iter().filter(|(name, _)| name.starts_with("data/events/")).collect())
    }).collect();
    if events.iter().all(|(_, files)| files.is_empty()) { return Ok(None); }
    let (files, merger) = merge_with_details(events, |name| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes), |_| Ok(None), &BTreeMap::new())?;
    let edits = asset_files::parse(&files).map_err(|errors| errors.join("\n  "))?;
    let references = dataset.events()?.dialogue_references(&edits.events).map_err(|errors| errors.join("\n  "))?;
    for reference in references {
        let table = text_assets::Table::Dialogue(reference.bank);
        if reference.line < dataset.sources().entry_count(table, 0) { continue; }
        // A mod redirecting an event to a different bank or program owns that
        // new use. Otherwise it comes from the author of the shared commands.
        let redirects = [
            format!("{} event same_as", event_assets::file_name(reference.event)),
            format!("{} event texts", event_assets::file_name(reference.event)),
        ];
        let mut authors: Vec<_> = redirects.iter().filter_map(|field| merger.owners.get(field)).collect();
        if authors.is_empty() {
            authors.extend(merger.owners.get(&format!("{} event commands", event_assets::file_name(reference.source))));
        }
        let consumers: BTreeSet<_> = authors.into_iter()
            .filter_map(|id| mods.layers.iter().position(|layer| layer.manifest.id == *id)).collect();
        if consumers.is_empty() {
            return Err(format!("{}: cannot determine the author of command {}", event_assets::file_name(reference.event), reference.command));
        }
        for at in consumers {
            let name = &mods.layers[at].manifest.id;
            let owner = owners.get(&(reference.bank, reference.line)).copied();
            let allowed = owner.is_some_and(|owner| owner == name.as_str() || dependency_layers(mods, at).iter().any(|&other| mods.layers[other].manifest.id == owner));
            if !allowed || !present.contains(&(reference.bank, reference.line)) {
                let why = match (owner, allowed) {
                    (Some(owner), false) => format!("is owned by {owner:?}, which {name:?} does not require"),
                    (Some(owner), true) => format!("from {owner:?} is missing from the selected files"),
                    (None, _) => "is not supplied by an active mod".into(),
                };
                return Ok(Some((at, vec![format!("{} command {}: dialogue/bank_{:02} line {:04} {why}", event_assets::file_name(reference.event), reference.command, reference.bank, reference.line)])));
            }
        }
    }
    Ok(None)
}

/// A custom language's explicit original entry can mask a changed base entry
/// once another edit causes that table to have a separate language root.
fn selected_custom_rumor_conflicts(
    dataset: &Dataset,
    mods: &Resolved,
    selected: &[(String, Files)],
    owners: &BTreeMap<usize, String>,
) -> Result<Option<(usize, Vec<String>)>, String> {
    let text_file = |name: &str| name.starts_with("text/") && (name.ends_with("/language.json")
        || name.ends_with("/archives/archive_13.json") || name.ends_with("/strings/misc_labels.json"));
    if !selected.iter().any(|(_, files)| files.keys().any(|name| asset_files::of_new_language(name) && text_file(name) && !name.ends_with("/language.json"))) {
        return Ok(None);
    }
    let layers = selected.iter().map(|(id, files)| {
        (id.clone(), files.iter().filter(|(name, _)| text_file(name)).map(|(name, bytes)| (name.clone(), bytes.clone())).collect::<Files>())
    }).collect();
    let (files, merger) = merge_with_details(layers, |name| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes), |_| Ok(None), &BTreeMap::new())?;
    let edits = asset_files::parse(&files).map_err(|errors| errors.join("\n  "))?;
    let titles = text_assets::Table::from_name("strings/misc_labels").expect("published text table");
    let authorizes = |id: &str, owner: &str| id == owner || mods.layers.iter().find(|layer| layer.manifest.id == id)
        .is_some_and(|layer| layer.manifest.requires.iter().any(|need| need.id == owner));
    for (index, language) in edits.languages.iter().enumerate() {
        let custom = text_assets::LOCALES.len() + index;
        for table in [text_assets::Table::Archive(13), titles] {
            let Some(own) = edits.text.get(&(table, custom)) else { continue };
            let Some(base) = edits.text.get(&(table, language.like)) else { continue };
            let mut effective = base.clone();
            effective.extend(own.clone());
            // Without changed entries the custom reader falls back to the
            // base reader, so an original entry does not hide a base edit.
            let has_root = effective.iter().any(|(&entry, text)| dataset.sources().markup(table, language.like, entry)
                .map_or(true, |original| !text_assets::same_text(text, &original)));
            if !has_root { continue; }
            for (&number, owner) in owners {
                let entry = if table == titles { number + 1 } else { number };
                let Some(custom_text) = own.get(&entry) else { continue };
                let Some(base_text) = base.get(&entry) else { continue };
                let original = dataset.sources().markup(table, language.like, entry)?;
                if text_assets::same_text(base_text, &original) || text_assets::same_text(custom_text, base_text) || text_assets::same_text(base_text, custom_text) { continue; }
                let base_path = format!("text/{}/{}.json entries {entry:04}", text_assets::LOCALES[language.like], table.name());
                if table == titles && !merger.owners.get(&base_path).is_some_and(|id| authorizes(id, owner)) { continue; }
                let path = format!("text/{}/{}.json entries {entry:04}", language.code, table.name());
                let Some(author) = merger.owners.get(&path) else { continue };
                if authorizes(author, owner) { continue; }
                let Some(at) = mods.layers.iter().position(|layer| layer.manifest.id == *author) else { continue };
                return Ok(Some((at, vec![format!("{path}: this entry hides selected rumor {number:04} from {owner:?}; remove it or require {owner:?} to edit that rumor")])));
            }
        }
    }
    Ok(None)
}

/// A new rumor reserves the event that the game sets when it is read. Check
/// only new uses of an active reservation; unclaimed numbers keep their
/// existing generic story-flag meaning.
fn selected_rumor_references(
    dataset: &Dataset,
    mods: &Resolved,
    contents: &[Files],
    owners: &BTreeMap<usize, &str>,
    original_records: &Value,
) -> Result<Option<(usize, Vec<String>)>, String> {
    let custom_text = contents.iter().any(|files| files.keys().any(|name| asset_files::of_new_language(name)
        && (name.ends_with("/archives/archive_13.json") || name.ends_with("/strings/misc_labels.json"))));
    let explicit = mods.layers.iter().any(|layer| layer.manifest.requires_assets.as_ref().is_some_and(|assets| !assets.rumors.is_empty()));
    if owners.is_empty() && !custom_text && !explicit { return Ok(None); }
    let relevant = |name: &str| {
        matches!(name, "data/rumors.json" | "data/missions.json" | "data/clans.json")
            || name.starts_with("data/events/")
            || name.starts_with("text/") && (name.ends_with("/language.json")
                || name.ends_with("/archives/archive_13.json") || name.ends_with("/strings/misc_labels.json"))
    };
    let mut selected: Vec<_> = mods.layers.iter().zip(contents).map(|(layer, files)| {
        (layer.manifest.id.clone(), files.iter().filter(|(name, _)| relevant(name)).map(|(name, bytes)| (name.clone(), bytes.clone())).collect::<Files>())
    }).collect();
    mod_winners::settle(&mut selected, &mods.winners);
    // New-language text uses the selected declaration's original base. The
    // same code can appear in more than one mod and the last selected one wins.
    let mut languages = Files::new();
    for (_, files) in &selected {
        for (name, bytes) in files.iter().filter(|(name, _)| name.starts_with("text/") && name.ends_with("/language.json")) {
            languages.insert(name.clone(), bytes.clone());
        }
    }
    let mut owners: BTreeMap<usize, String> = owners.iter().map(|(&number, &owner)| (number, owner.to_string())).collect();
    let mut present = BTreeSet::new();
    for (at, (_, files)) in selected.iter().enumerate() {
        let mut projection: Files = files.iter().filter(|(name, _)| *name == "data/rumors.json"
            || name.starts_with("text/") && (name.ends_with("/archives/archive_13.json") || name.ends_with("/strings/misc_labels.json")))
            .map(|(name, bytes)| (name.clone(), bytes.clone())).collect();
        if projection.is_empty() { continue; }
        projection.extend(languages.clone());
        let edits = asset_files::parse(&projection).map_err(|errors| errors.join("\n  "))?;
        let author = &mods.layers[at].manifest;
        // A winning language declaration can change a custom file's base.
        // Reclassify its selected edits against that effective base.
        let explicit: BTreeSet<_> = author.claims.iter().flat_map(|claims| claims.rumors.iter().copied()).collect();
        let changes = changed_rumors(&edits, &explicit, original_records, |table, language, entry| dataset.sources().markup(table, language, entry))
            .map_err(|errors| errors.join("\n  "))?;
        for number in changes {
            if let Some(owner) = owners.get(&number) {
                if *owner != author.id && !author.requires.iter().any(|need| need.id == *owner) {
                    return Ok(Some((at, vec![format!("rumor {number:04}: {:?} and {owner:?} both claim this new rumor ID after selecting the language base", author.id)])));
                }
            } else {
                owners.insert(number, author.id.clone());
            }
        }
        let titles: BTreeSet<_> = owners.iter().filter(|(_, owner)| **owner == author.id || author.requires.iter().any(|need| need.id == **owner))
            .map(|(&number, _)| number).collect();
        present.extend(changed_rumors(&edits, &titles, original_records, |table, language, entry| dataset.sources().markup(table, language, entry))
            .map_err(|errors| errors.join("\n  "))?);
    }
    if let Some(error) = selected_custom_rumor_conflicts(dataset, mods, &selected, &owners)? { return Ok(Some(error)); }
    for (at, layer) in mods.layers.iter().enumerate() {
        for value in layer.manifest.requires_assets.iter().flat_map(|assets| &assets.rumors) {
            let (wanted, number) = rumor_requirement(value).map_err(|error| format!("requires_assets.rumors: {value:?}: {error}"))?;
            let required = dependency_layers(mods, at).iter().any(|&other| mods.layers[other].manifest.id == wanted);
            let actual = owners.get(&number).map(String::as_str);
            let reason = if !required { Some(format!("mod {wanted:?} is not a required dependency")) }
                else if actual != Some(wanted) { Some(match actual {
                    Some(owner) => format!("is owned by {owner:?}, not {wanted:?}"),
                    None => format!("is not supplied by {wanted:?}"),
                }) } else if !present.contains(&number) { Some(format!("from {wanted:?} is missing from the selected files")) } else { None };
            if let Some(reason) = reason {
                return Ok(Some((at, vec![format!("requires_assets.rumors {value:?}: rumor {number:04} {reason}")])));
            }
        }
    }
    let data: Vec<_> = selected.into_iter().map(|(id, files)| {
        (id, files.into_iter().filter(|(name, _)| matches!(name.as_str(), "data/rumors.json" | "data/missions.json" | "data/clans.json") || name.starts_with("data/events/")).collect::<Files>())
    }).collect();
    if data.iter().all(|(_, files)| files.is_empty()) { return Ok(None); }
    let (files, merger) = merge_with_details(data, |name| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes), |_| Ok(None), &BTreeMap::new())?;
    let edits = asset_files::parse(&files).map_err(|errors| errors.join("\n  "))?;
    let check = |at: usize, flag: usize, place: String| -> Option<(usize, Vec<String>)> {
        let number = flag.checked_sub(1281)?;
        let owner = owners.get(&number)?;
        let author = &mods.layers[at].manifest.id;
        let allowed = owner == author || dependency_layers(mods, at).iter().any(|&other| mods.layers[other].manifest.id == *owner);
        if allowed && present.contains(&number) { return None; }
        let why = if !allowed { format!("belongs to {owner:?}, which {author:?} does not require") }
            else { format!("from {owner:?} is missing from the selected files") };
        Some((at, vec![format!("{place}: flag {flag} of new rumor {number:04} {why}")]))
    };
    for (table, fields) in [
        ("missions", &["condition_1", "condition_2", "condition_3", "on_success_1", "on_success_2", "on_failure_1", "on_failure_2"][..]),
        ("rumors", &["told_from", "told_until"][..]),
        ("clans", &["on_peace"][..]),
    ] {
        for (&number, row) in edits.records.get(table).into_iter().flatten() {
            for field in fields {
                let Some(record_assets::Value::Number(flag)) = row.get(*field) else { continue };
                let Ok(flag) = usize::try_from(*flag) else { continue };
                let place = format!("data/{table}.json {table} {number:04} {field}");
                let Some(at) = merger.owners.get(&place).and_then(|id| mods.layers.iter().position(|layer| layer.manifest.id == *id)) else { continue };
                if let Some(error) = check(at, flag, place) { return Ok(Some(error)); }
            }
        }
    }
    if !edits.events.is_empty() {
        for reference in dataset.events()?.flag_references(&edits.events).map_err(|errors| errors.join("\n  "))? {
            if !reference.flag.checked_sub(1281).is_some_and(|number| owners.contains_key(&number)) { continue; }
            let redirect = format!("{} event same_as", event_assets::file_name(reference.event));
            let commands = format!("{} event commands", event_assets::file_name(reference.source));
            let author = merger.owners.get(&redirect).or_else(|| merger.owners.get(&commands));
            let Some(at) = author.and_then(|id| mods.layers.iter().position(|layer| layer.manifest.id == *id)) else {
                return Err(format!("{}: cannot determine the author of command {}", event_assets::file_name(reference.event), reference.command));
            };
            if let Some(error) = check(at, reference.flag, format!("{} command {}", event_assets::file_name(reference.event), reference.command)) { return Ok(Some(error)); }
        }
    }
    Ok(None)
}

/// Check newly selected animation steps against the original frame owner and
/// the sheets that remain after winner choices.
fn selected_sprite_references(
    dataset: &Dataset,
    mods: &Resolved,
    contents: &[Files],
    owners: &BTreeMap<(usize, usize), &str>,
) -> Result<Option<(usize, Vec<String>)>, String> {
    if owners.is_empty() && !has_asset_requirements(mods, FixedAsset::SpriteFrame) { return Ok(None); }
    let relevant = |name: &str| name.starts_with("graphics/sprites/") || name.starts_with("data/animations/");
    let mut selected: Vec<_> = mods.layers.iter().zip(contents).map(|(layer, files)| {
        (layer.manifest.id.clone(), files.iter().filter(|(name, _)| relevant(name)).map(|(name, bytes)| (name.clone(), bytes.clone())).collect::<Files>())
    }).collect();
    mod_winners::settle(&mut selected, &mods.winners);
    let sprites = dataset.sprites()?;
    let details = sprites.export_details();
    let mut present = BTreeSet::new();
    for (_, files) in &selected {
        let sheets: Files = files.iter().filter(|(name, _)| name.starts_with("graphics/sprites/"))
            .map(|(name, bytes)| (name.clone(), bytes.clone())).collect();
        for (sheet, image) in asset_files::parse(&sheets).map_err(|errors| errors.join("\n  "))?.sprite_sheets {
            let original = sprites.export_sheet(sheet).ok_or_else(|| format!("graphics/sprites/{sheet:04}.png: no original sheet"))?;
            let frame = sprites.frame_size(sheet).ok_or_else(|| format!("graphics/sprites/{sheet:04}.png: no frame size"))?;
            let count = details.sprites.get(&format!("{sheet:04}")).and_then(|info| info.frames).ok_or_else(|| format!("graphics/sprites/{sheet:04}.png: no original frame count"))?;
            present.extend(new_sprite_frames(&image, &original, frame, count).into_iter().map(|number| (sheet, number)));
        }
    }
    if let Some(error) = check_asset_requirements(mods, FixedAsset::SpriteFrame,
        |sheet, frame| owners.get(&(sheet, frame)).copied(), |sheet, frame| present.contains(&(sheet, frame))) {
        return Ok(Some(error));
    }
    let animations: Vec<_> = selected.into_iter().map(|(id, files)| {
        (id, files.into_iter().filter(|(name, _)| name.starts_with("data/animations/")).collect::<Files>())
    }).collect();
    if animations.iter().all(|(_, files)| files.is_empty()) { return Ok(None); }
    let (files, merger) = merge_with_details(animations, |name| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes),
        |name| asset_files::shared_parts(dataset, name), &BTreeMap::new())?;
    let edits = asset_files::parse(&files).map_err(|errors| errors.join("\n  "))?;
    let check = |at: usize, id: usize, action: &str, part: &str, step: &sprite_assets::Step| -> Option<(usize, Vec<String>)> {
        let frame = step.frame?;
        let sheet = match &step.sheet { Some(name) => name.parse::<usize>().ok()?, None => id };
        let count = details.sprites.get(&format!("{sheet:04}")).and_then(|info| info.frames).unwrap_or(0);
        if frame < count { return None; }
        let author = &mods.layers[at].manifest.id;
        let owner = owners.get(&(sheet, frame)).copied();
        let allowed = owner.is_some_and(|owner| owner == author.as_str() || dependency_layers(mods, at).iter().any(|&other| mods.layers[other].manifest.id == owner));
        if allowed && present.contains(&(sheet, frame)) { return None; }
        let why = match (owner, allowed) {
            (Some(owner), false) => format!("is owned by {owner:?}, which {author:?} does not require"),
            (Some(owner), true) => format!("from {owner:?} is missing from the selected sheets"),
            (None, _) => "is not supplied by an active mod".into(),
        };
        Some((at, vec![format!("{} action {action} {part}: sheet {sheet:04} frame {frame:04} {why}", sprite_assets::animation_name(id))]))
    };
    for (&id, actions) in &edits.animations {
        let original = sprites.export_animations(id)?;
        for (name, action) in actions {
            for (part, steps) in animation_parts(action) {
                let Some(steps) = steps else { continue };
                let place = format!("{} actions {name} {part}", sprite_assets::animation_name(id));
                let Some(at) = merger.owners.get(&place).and_then(|author| mods.layers.iter().position(|layer| layer.manifest.id == *author)) else { continue };
                for step in steps {
                    if let Some(error) = check(at, id, name, part, step) { return Ok(Some(error)); }
                }
            }
            let Some(mut target) = action.same_as.as_deref() else { continue };
            let place = format!("{} actions {name} same_as", sprite_assets::animation_name(id));
            let Some(at) = merger.owners.get(&place).and_then(|author| mods.layers.iter().position(|layer| layer.manifest.id == *author)) else { continue };
            let mut seen = BTreeSet::new();
            while seen.insert(target.to_string()) {
                let Some(next) = actions.get(target).or_else(|| original.get(target)) else { break };
                if let Some(other) = next.same_as.as_deref() { target = other; continue; }
                for (part, steps) in animation_parts(next) {
                    for step in steps.iter().flatten() {
                        if let Some(error) = check(at, id, name, part, step) { return Ok(Some(error)); }
                    }
                }
                break;
            }
        }
    }
    Ok(None)
}

/// Check the item definitions and the existing item-reference formats after
/// winner choices. A complete authorized replacement retains the first owner.
/// Winners can remove the fields or predecessor of a new unit after the
/// individual mods were checked. Attribute the incomplete unit to its author.
fn selected_battle_units(
    dataset: &Dataset,
    mods: &Resolved,
    contents: &[Files],
    owners: &BTreeMap<(usize, usize), &str>,
) -> Result<Option<(usize, Vec<String>)>, String> {
    if owners.is_empty() && !has_asset_requirements(mods, FixedAsset::BattleUnit) { return Ok(None); }
    let mut selected: Vec<_> = mods.layers.iter().zip(contents).map(|(layer, files)| {
        (layer.manifest.id.clone(), files.get("data/battles.json")
            .map(|bytes| Files::from([("data/battles.json".into(), bytes.clone())])).unwrap_or_default())
    }).collect();
    mod_winners::settle(&mut selected, &mods.winners);
    let (files, merger) = merge_with_details(selected, |name| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes),
        |_| Ok(None), &BTreeMap::new())?;
    let edits = asset_files::parse(&files).map_err(|errors| errors.join("\n  "))?;
    let mut present = BTreeSet::new();
    for (battle, edit) in edits.battles {
        let Some(count) = dataset.battles.unit_count(battle) else { continue };
        let mut next = count + 1;
        for (key, unit) in edit.units.iter().filter(|(key, _)| key.parse::<usize>().is_ok_and(|number| number > count)) {
            let Ok(number) = key.parse::<usize>() else { continue };
            let place = format!("data/battles.json battles {battle:04} units {key} ");
            let at = merger.owners.iter().filter(|(path, _)| path.starts_with(&place))
                .filter_map(|(_, id)| mods.layers.iter().position(|layer| layer.manifest.id == *id)).max();
            let Some(at) = at else { continue };
            if number != next {
                return Ok(Some((at, vec![format!("data/battles.json battle {battle:04} unit {key}: required preceding new unit {next:02} is missing from the selected files")])));
            }
            if let Some(field) = ["job", "x", "y"].into_iter().find(|field| !unit.contains_key(*field)) {
                return Ok(Some((at, vec![format!("data/battles.json battle {battle:04} unit {key}: {field} is missing after the selected winner removed its original definition")])));
            }
            present.insert((battle, number));
            next += 1;
        }
    }
    if let Some(error) = check_asset_requirements(mods, FixedAsset::BattleUnit,
        |battle, unit| owners.get(&(battle, unit)).copied(), |battle, unit| present.contains(&(battle, unit))) {
        return Ok(Some(error));
    }
    Ok(None)
}

fn selected_item_references(
    dataset: &Dataset,
    mods: &Resolved,
    contents: &[Files],
    owners: &BTreeMap<usize, &str>,
) -> Result<Option<(usize, Vec<String>)>, String> {
    if owners.is_empty() && !has_asset_requirements(mods, FixedAsset::Item) { return Ok(None); }
    let relevant = |name: &str| matches!(name,
        "data/new_items.json" | "data/new_game.json" | "data/battles.json" | "data/missions.json"
        | "data/random_items.json" | "data/progress.json" | "data/world_map.json")
        || name.starts_with("graphics/item_icons/");
    let mut selected: Vec<_> = mods.layers.iter().zip(contents).map(|(layer, files)| {
        (layer.manifest.id.clone(), files.iter().filter(|(name, _)| relevant(name)).map(|(name, bytes)| (name.clone(), bytes.clone())).collect::<Files>())
    }).collect();
    mod_winners::settle(&mut selected, &mods.winners);
    let items: Vec<_> = selected.iter().map(|(id, files)| {
        (id.clone(), files.get("data/new_items.json").map(|bytes| Files::from([("data/new_items.json".into(), bytes.clone())])).unwrap_or_default())
    }).collect();
    let (files, merger) = merge_with_details(items, |name| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes), |_| Ok(None), &BTreeMap::new())?;
    let definitions = asset_files::parse(&files).map_err(|errors| errors.join("\n  "))?.new_items;
    for (key, item) in &definitions.items {
        if !item.name.trim().is_empty() && !item.like.trim().is_empty() { continue; }
        let place = format!("data/new_items.json items {key} ");
        let at = merger.owners.iter().filter(|(path, _)| path.starts_with(&place))
            .filter_map(|(_, id)| mods.layers.iter().position(|layer| layer.manifest.id == *id)).max();
        if let Some(at) = at {
            return Ok(Some((at, vec![format!("data/new_items.json item {key}: the original new item was removed by the selected winner")])));
        }
    }
    if let Some(error) = check_asset_requirements(mods, FixedAsset::Item,
        |number, _| owners.get(&number).copied(), |number, _| definitions.numbers().contains(&number)) {
        return Ok(Some(error));
    }
    for (at, (_, files)) in selected.iter().enumerate() {
        let mut edits = asset_files::parse(files).map_err(|errors| errors.join("\n  "))?;
        let needed = dependency_layers(mods, at);
        edits.new_items.items = definitions.items.iter().filter(|(key, _)| {
            let Some(owner) = key.parse::<usize>().ok().and_then(|id| owners.get(&id)).copied() else { return false };
            owner == mods.layers[at].manifest.id.as_str() || needed.iter().any(|&other| mods.layers[other].manifest.id == owner)
        }).map(|(key, item)| (key.clone(), item.clone())).collect();
        let mut errors = assets::unknown_items(&edits).err().unwrap_or_default();
        let mut extension = gba_core::asset_pack::Extension::default();
        if let Err(found) = new_game_assets::build(&edits.new_game, &edits.new_items.numbers(), &mut extension) { errors.extend(found); }
        for id in edits.icon_pictures.get("graphics/item_icons").into_iter().flat_map(|pictures| pictures.keys()) {
            if new_item_assets::NUMBERS.contains(id) && !edits.new_items.numbers().contains(id) {
                errors.push(format!("graphics/item_icons/{id:04}.png: the new item is missing from this mod or its selected required mods"));
            }
        }
        if !errors.is_empty() { return Ok(Some((at, errors))); }
    }
    Ok(None)
}

/// Validate the actual merged sound-instrument definitions and their split
/// note references after winners have removed losing fields.
fn selected_sound_instruments(
    dataset: &Dataset,
    mods: &Resolved,
    contents: &[Files],
    owners: &BTreeMap<(String, String), &str>,
    original: &instrument_assets::Instruments,
) -> Result<Option<(usize, Vec<String>)>, String> {
    let mut selected: Vec<_> = mods.layers.iter().zip(contents).map(|(layer, files)| {
        (layer.manifest.id.clone(), files.get(audio_assets::INSTRUMENTS_FILE)
            .map(|bytes| Files::from([(audio_assets::INSTRUMENTS_FILE.into(), bytes.clone())])).unwrap_or_default())
    }).collect();
    mod_winners::settle(&mut selected, &mods.winners);
    let (files, merger) = merge_with_details(selected, |name| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes), |_| Ok(None), &BTreeMap::new())?;
    let edits = asset_files::parse(&files).map_err(|errors| errors.join("\n  "))?;
    let instruments = &edits.audio.instruments;
    for set in SOUND_INSTRUMENT_SETS {
        let Some(entries) = instruments.get(set) else { continue };
        for (key, instrument) in entries {
            let place = format!("{} instruments {set} {key}", audio_assets::INSTRUMENTS_FILE);
            let new = !original.get(set).is_some_and(|entries| entries.contains_key(key));
            let kind = instrument.sample.is_some() || instrument.square.is_some() || instrument.wave.is_some()
                || instrument.noise.is_some() || instrument.notes.is_some();
            if new && !kind {
                let at = merger.owners.iter().filter(|(path, _)| path.starts_with(&format!("{place} ")))
                    .filter_map(|(_, id)| mods.layers.iter().position(|layer| layer.manifest.id == *id)).max();
                if let Some(at) = at {
                    return Ok(Some((at, vec![format!("data/instruments.json {set} {key}: the original new instrument was removed by the selected winner")])));
                }
            }
            let Some(notes) = instrument.notes.as_ref() else { continue };
            let Some(author) = merger.owners.get(&format!("{place} notes")) else { continue };
            let Some(at) = mods.layers.iter().position(|layer| layer.manifest.id == *author) else { continue };
            for zone in notes {
                let target = format!("{:04}", zone.instrument);
                if original.get(set).is_some_and(|entries| entries.contains_key(&target)) { continue; }
                let owner = owners.get(&(set.to_string(), target.clone())).copied();
                let allowed = owner.is_some_and(|owner| owner == author.as_str() || dependency_layers(mods, at).iter().any(|&other| mods.layers[other].manifest.id == owner));
                let supplied = entries.get(&target).is_some_and(|target| target.sample.is_some() || target.square.is_some()
                    || target.wave.is_some() || target.noise.is_some() || target.notes.is_some());
                if !allowed || !supplied {
                    let why = match (owner, allowed) {
                        (Some(owner), false) => format!("is owned by {owner:?}, which {author:?} does not require"),
                        (Some(owner), true) => format!("from {owner:?} is missing from the selected files"),
                        (None, _) => "is not supplied by an active mod".into(),
                    };
                    return Ok(Some((at, vec![format!("data/instruments.json {set} {key}: note instrument {target} {why}")])));
                }
            }
        }
    }
    Ok(None)
}

/// Build one pack from all the mods. A mod with mistakes is left out, with the reasons,
/// unless it was given on its own.
pub fn compile(dataset: &Dataset, mods: Resolved) -> Result<Compiled, String> {
    compile_with_extension(dataset, mods, &mut Default::default(), false, None)
}

fn compile_with_extension(
    dataset: &Dataset,
    mut mods: Resolved,
    extension: &mut gba_core::asset_pack::Extension,
    race_profile: bool,
    fifty_race: Option<&gba_core::rom_data::race_assets::RaceOwners>,
) -> Result<Compiled, String> {
    let mut warnings = Vec::new();
    let mut names;
    let mut original_sound_instruments: Option<instrument_assets::Instruments> = None;
    let mut original_rumors: Option<Value> = None;
    let (mut files, item_owners, mut character_owners) = loop {
        warnings.clear();
        names = mod_names::Names::default();
        let mut contents = Vec::new();
        let mut broken = None;
        for (at, layer) in mods.layers.iter().enumerate() {
            if let Err(error) = hd_namespace_contract(layer) {
                broken = Some((at, error));
                break;
            }
            if let Err(error) = animation_namespace_contract(layer) {
                broken = Some((at, error));
                break;
            }
            if let Err(error) = event_namespace_contract(layer) {
                broken = Some((at, error));
                break;
            }
            match layer.read() {
                Ok(mut files) => {
                    if race_profile {
                        files.retain(|name, _| race_rules::shared_file(name));
                    }
                    if files.keys().any(|name| asset_files::of_new_language(name)) {
                        if let Err(error) = namespace_contract(&layer.manifest, "new-language") {
                            broken = Some((at, error));
                            break;
                        }
                    }
                    contents.push(files)
                },
                Err(reasons) => {
                    broken = Some((at, reasons));
                    break;
                }
            }
        }
        if broken.is_none() {
            let mut language_owners = BTreeMap::new();
            for (at, files) in contents.iter().enumerate() {
                if let Err(errors) = claim_new_languages(&mut language_owners, &mods.layers[at].manifest, files) {
                    broken = Some((at, errors));
                    break;
                }
            }
        }
        if broken.is_none() {
            let scopes: Vec<_> = mods.layers.iter().enumerate().map(|(at, layer)| mod_names::Scope {
                id: layer.manifest.id.clone(), api: layer.manifest.api,
                required: dependency_layers(&mods, at).into_iter().map(|other| mods.layers[other].manifest.id.clone()).collect(),
                direct: layer.manifest.requires.iter().map(|need| need.id.clone()).collect(),
                defer_dependencies: false,
            }).collect();
            match mod_names::number_scoped(&mut contents, Some(&scopes)) {
                Ok(given) => names = given,
                Err(error) => broken = Some(error),
            }
        }
        if broken.is_none() {
            broken = names.original_audio(&contents);
        }
        if broken.is_none() && original_rumors.is_none() && contents.iter().any(|files| files.contains_key("data/rumors.json")) {
            let (bytes, _) = asset_files::export_file(dataset, "data/rumors.json")?;
            original_rumors = Some(serde_json::from_slice(&bytes).map_err(|error| format!("original data/rumors.json: {error}"))?);
        }
        let empty_rumors = Value::Null;
        let original_rumors = original_rumors.as_ref().unwrap_or(&empty_rumors);
        let mut allocation_error = None;
        if broken.is_none() {
            // Model instrument moves and winners using JSON plus audio filenames;
            // audio payloads are not needed to determine selected references.
            let mut projected: Vec<Files> = contents.iter().map(|files| files.iter().filter_map(|(name, bytes)| {
                if matches!(name.as_str(), "data/abilities.json" | "data/effects.json" | "data/battles.json" | "data/instruments.json") || name.starts_with("data/events/") {
                    Some((name.clone(), bytes.clone()))
                } else if name.starts_with("audio/songs/") || name.starts_with("audio/samples/") {
                    Some((name.clone(), Vec::new()))
                } else { None }
            }).collect()).collect();
            let follows = |at: usize, other: usize| {
                let (Manifest { requires, after, .. }, id) = (&mods.layers[at].manifest, &mods.layers[other].manifest.id);
                requires.iter().map(|need| &need.id).chain(after).any(|other| other == id)
            };
            match mod_names::separate_instruments(&mut projected, follows) {
                Ok((_, moves)) if names.has_references() => {
                    let mut selected: Vec<_> = mods.layers.iter().map(|layer| layer.manifest.id.clone()).zip(projected).collect();
                    mod_winners::settle(&mut selected, &mods.winners);
                    broken = names.selected_references(&selected, &moves);
                }
                Ok(_) => {}
                Err((at, other, mut reasons)) => {
                    reasons.push(format!("Conflicting mods: {:?} and {:?}.", mods.layers[at].manifest.id, mods.layers[other].manifest.id));
                    allocation_error = Some((at, reasons));
                }
            }
        }
        let mut item_owners = BTreeMap::new();
        let mut character_owners = new_characters::Owners::new();
        let mut dialogue_owners = BTreeMap::new();
        let mut sound_owners = BTreeMap::new();
        let mut font_owners = BTreeMap::new();
        let mut sprite_owners = BTreeMap::new();
        let mut battle_unit_owners = BTreeMap::new();
        let mut rumor_owners = BTreeMap::new();
        for (at, layer) in mods.layers.iter().enumerate() {
            if broken.is_some() {
                break;
            }
            // Alone first, so that a mistake is reported with the name of its mod.
            let mut check = || {
                let mut edits = asset_files::parse(&contents[at])?;
                edits.clan_capacity = layer.manifest.clan_capacity;
                character_rules::check_api(&layer.manifest, &edits)?;
                let own_items = edits.new_items.clone();
                let own_text = edits.text.clone();
                let own_instruments = edits.audio.instruments.clone();
                let own_sprite_sheets = edits.sprite_sheets.clone();
                let has_sounds = SOUND_INSTRUMENT_SETS.iter().any(|set| own_instruments.contains_key(*set))
                    || edits.audio.songs.keys().any(|number| *number >= audio_assets::MUSIC);
                if has_sounds && original_sound_instruments.is_none() {
                    original_sound_instruments = Some(dataset.audio().and_then(|audio| audio.export_instruments()).map_err(|error| vec![error])?);
                }
                // Claim fixed IDs before validating a partial edit in isolation:
                // independent definitions still collide when they set different fields.
                claim_new_items(&mut item_owners, &layer.manifest, &own_items)?;
                character_rules::claim(&mut character_owners, &layer.manifest, &edits.new_characters)?;
                claim_font_slots(&mut font_owners, &layer.manifest, &edits.font)?;
                claim_new_battle_units(&mut battle_unit_owners, &layer.manifest, &edits.battles, |battle| dataset.battles.unit_count(battle))?;
                if let Some(original) = original_sound_instruments.as_ref().filter(|_| has_sounds) {
                    claim_new_sound_instruments(&mut sound_owners, &layer.manifest, &own_instruments, original)?;
                }
                claim_new_dialogue(&mut dialogue_owners, &layer.manifest, &own_text, |bank| {
                    dataset.sources().entry_count(text_assets::Table::Dialogue(bank), 0)
                })?;
                claim_new_rumors(&mut rumor_owners, &layer.manifest, &edits, original_rumors, |table, language, entry| dataset.sources().markup(table, language, entry))?;
                dependency_items(&mods, &contents, at, &mut edits)?;
                dependency_battle_units(&mods, &contents, at, &mut edits, |battle| dataset.battles.unit_count(battle))?;
                dependency_samples(&mods, &contents, at, &names, &mut edits)?;
                dependency_dialogue(dataset, &mods, &contents, at, &mut edits)?;
                if has_sounds {
                    dependency_sound_instruments(&mods, &contents, at, original_sound_instruments.as_ref().unwrap(), &mut edits)?;
                }
                dependency_sprite_animations(dataset, &mods, &contents, at, &mut edits)?;
                let scoped_characters = character_rules::inherit(&mods, &contents, at, &character_owners, &mut edits)?;
                let link = new_characters::link_profile(&edits, &scoped_characters, mod_info::MOD_API)?;
                assets::build(dataset, &edits, &scoped_characters, &link)?;
                if !own_sprite_sheets.is_empty() {
                    let sprites = dataset.sprites().map_err(|error| vec![error])?;
                    let details = sprites.export_details();
                    let mut frames = BTreeSet::new();
                    for (&sheet, image) in &own_sprite_sheets {
                        let original = sprites.export_sheet(sheet).ok_or_else(|| vec![format!("graphics/sprites/{sheet:04}.png: no original sheet")])?;
                        let frame = sprites.frame_size(sheet).ok_or_else(|| vec![format!("graphics/sprites/{sheet:04}.png: no frame size")])?;
                        let count = details.sprites.get(&format!("{sheet:04}")).and_then(|info| info.frames).ok_or_else(|| vec![format!("graphics/sprites/{sheet:04}.png: no original frame count")])?;
                        frames.extend(new_sprite_frames(image, &original, frame, count).into_iter().map(|number| (sheet, number)));
                    }
                    claim_new_sprite_frames(&mut sprite_owners, &layer.manifest, &frames)?;
                }
                let mut found = manifest_warnings(layer);
                found.extend(assets::warnings(dataset, &edits));
                Ok(found)
            };
            let explained = |texts: Vec<String>| texts.iter().map(|text| names.explain(at, text)).collect::<Vec<_>>();
            match check() {
                Ok(found) if found.is_empty() => {}
                Ok(found) => warnings.push((layer.title(), explained(found))),
                Err(reasons) => broken = Some((at, explained(reasons))),
            }
        }
        // Validate every layer before resolving exhaustion: a broken later
        // layer may otherwise reserve a number that a valid one could use.
        if broken.is_none() { broken = allocation_error; }
        if broken.is_none() {
            broken = selected_item_references(dataset, &mods, &contents, &item_owners)?;
        }
        if broken.is_none() {
            broken = selected_battle_units(dataset, &mods, &contents, &battle_unit_owners)?;
        }
        if broken.is_none() {
            broken = character_rules::selected(dataset, &mods, &contents, &character_owners)?;
        }
        if broken.is_none() {
            if let Some(original) = original_sound_instruments.as_ref() {
                broken = selected_sound_instruments(dataset, &mods, &contents, &sound_owners, original)?;
            }
        }
        if broken.is_none() {
            broken = selected_dialogue_references(dataset, &mods, &contents, &dialogue_owners)?;
        }
        if broken.is_none() {
            broken = selected_rumor_references(dataset, &mods, &contents, &rumor_owners, original_rumors)?;
        }
        if broken.is_none() {
            broken = selected_sprite_references(dataset, &mods, &contents, &sprite_owners)?;
        }
        let Some((at, reasons)) = broken else {
            let owners = item_owners.into_iter().map(|(number, owner)| (number, owner.to_string())).collect();
            break (mods.layers.iter().map(|layer| layer.manifest.id.clone()).zip(contents).collect::<Vec<_>>(), owners, character_owners);
        };
        if mods.layers[at].required {
            let lines = reasons.join("\n  ");
            return Err(format!("{}: {} problem(s):\n  {lines}", mods.layers[at].folder.display(), reasons.len()));
        }
        let title = mods.layers.remove(at).title();
        mods.skipped.push((title, reasons));
        // Others may have needed it.
        mods = sort(mods)?;
    };
    let follows = |at: usize, other: usize| {
        let (Manifest { requires, after, .. }, id) = (&mods.layers[at].manifest, &mods.layers[other].manifest.id);
        requires.iter().map(|need| &need.id).chain(after).any(|other| other == id)
    };
    let mut contents: Vec<_> = files.iter_mut().map(|(_, files)| std::mem::take(files)).collect();
    let (moved, _) = mod_names::separate_instruments(&mut contents, follows)
        .map_err(|(at, other, reasons)| format!("{}: {} Conflicting mods: {:?} and {:?}.", mods.layers[at].title(), reasons.join("; "), mods.layers[at].manifest.id, mods.layers[other].manifest.id))?;
    files.iter_mut().zip(contents).for_each(|((_, files), content)| *files = content);
    let numbers = |at: usize| names.list(at).into_iter().chain(moved.iter().filter(move |(owner, _)| *owner == at).map(|(_, line)| line.clone()));
    let mut result = Compiled {
        used: mods.layers.iter().map(Layer::title).collect(),
        skipped: mods.skipped,
        warnings,
        item_owners,
        names: mods.layers.iter().enumerate().flat_map(|(at, layer)| numbers(at).map(move |line| format!("{}: {line}", layer.manifest.id))).collect(),
        ..Default::default()
    };
    let explicit_effects: BTreeMap<String, BTreeSet<usize>> = mods.layers.iter().enumerate()
        .map(|(at, layer)| (layer.manifest.id.clone(), names.override_numbers(at))).collect();
    mod_winners::settle(&mut files, &mods.winners);
    let files = if files.len() == 1 {
        files.remove(0).1
    } else {
        let original = |name: &str| asset_files::export_file(dataset, name).map(|(bytes, _)| bytes);
        let (files, conflicts) = merge_with_overrides(files, original, |name| asset_files::shared_parts(dataset, name), &explicit_effects)?;
        result.conflicts = conflicts;
        files
    };
    let explain = |reasons: Vec<String>| format!("the mods do not work together:\n  {}", reasons.join("\n  "));
    let mut edits = asset_files::parse(&files).map_err(&explain)?;
    let mut claims = mods.layers.iter().filter_map(|layer| layer.manifest.clan_capacity.map(|capacity| (layer, capacity)));
    if let Some((first, capacity)) = claims.next() {
        if let Some((other, other_capacity)) = claims.find(|&(_, other_capacity)| other_capacity != capacity) {
            return Err(format!("{} requests a {capacity}-member clan, but {} requests {other_capacity}. Enable only one clan capacity.", first.title(), other.title()));
        }
        edits.clan_capacity = Some(capacity);
    }
    // A selected winner may remove a whole file or entry after claims were checked.
    let present = edits.new_items.numbers();
    result.item_owners.retain(|number, _| present.contains(number));
    character_owners.retain(|number, _| edits.new_characters.contains_key(number));
    let api = mods.layers.iter().map(|layer| layer.manifest.api).max().unwrap_or_default();
    let link = new_characters::link_profile(&edits, &character_owners, api).map_err(&explain)?;
    result.names.extend(link.fixed.iter().filter_map(|(&id, &slot)| {
        let owner = character_owners.get(&id)?;
        let guest = if id > new_characters::LAST_DIRECT { format!(" (runtime slot {slot:04})") } else { String::new() };
        Some(format!("{}: character {} = {id:04}{guest}", owner.mod_id, owner.key))
    }));
    result.names.extend(link.paged_names.keys().filter_map(|&id| {
        let owner = character_owners.get(&id)?;
        Some(format!("{}: character {} = {id:04} (temporary encounter slot)", owner.mod_id, owner.key))
    }));
    let segments = assets::build_segments(dataset, &edits, &character_owners, &link, extension, fifty_race.is_some()).map_err(explain)?;
    let character_owners = new_characters::linked_owners(&character_owners, &link.fixed);
    result.pack = if let Some(race) = fifty_race {
        gba_core::asset_pack::encode_fifty_race(
            dataset.rom_sha256, dataset.sha256, segments, &result.item_owners, &character_owners, race,
        )?
    } else if character_owners.is_empty() && link.paged_names.is_empty() && edits.clan_capacity.is_none() {
        gba_core::asset_pack::encode_with_item_owners(dataset.rom_sha256, dataset.sha256, segments, &result.item_owners)?
    } else {
        gba_core::asset_pack::encode_with_clan_capacity(
            dataset.rom_sha256, dataset.sha256, segments, &result.item_owners, &character_owners,
            edits.clan_capacity.unwrap_or(gba_core::ffta_units::CLAN_SLOTS),
        )?
    };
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

#[cfg(test)]
fn merge(
    mods: Vec<(String, Files)>,
    original: impl Fn(&str) -> Result<Vec<u8>, String>,
    parts: impl Fn(&str) -> Result<Option<(usize, usize)>, String>,
) -> Result<(Files, Vec<String>), String> {
    merge_with_overrides(mods, original, parts, &BTreeMap::new())
}

fn merge_with_overrides(
    mods: Vec<(String, Files)>,
    original: impl Fn(&str) -> Result<Vec<u8>, String>,
    parts: impl Fn(&str) -> Result<Option<(usize, usize)>, String>,
    explicit_effects: &BTreeMap<String, BTreeSet<usize>>,
) -> Result<(Files, Vec<String>), String> {
    let (files, merger) = merge_with_details(mods, original, parts, explicit_effects)?;
    Ok((files, merger.conflicts))
}

fn merge_with_details(
    mods: Vec<(String, Files)>,
    original: impl Fn(&str) -> Result<Vec<u8>, String>,
    parts: impl Fn(&str) -> Result<Option<(usize, usize)>, String>,
    explicit_effects: &BTreeMap<String, BTreeSet<usize>>,
) -> Result<(Files, Merger), String> {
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
            if [asset_files::NEW_PORTRAITS_FOLDER, asset_files::PARTY_IMAGES_FOLDER, asset_files::NEW_SPRITES_FOLDER]
                .iter().any(|folder| name.starts_with(folder))
            {
                merger.claim(&name, &id, result.get(&name).map(|old| *old == bytes));
                result.insert(name, bytes);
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
            // A new language has no original: its name and picture come whole, its text entry by entry.
            let new_language = asset_files::of_new_language(&name);
            if new_language && !name.ends_with(".json") || name.ends_with("/language.json") {
                merger.claim(&name, &id, result.get(&name).map(|old| *old == bytes));
                result.insert(name, bytes);
                continue;
            }
            let original = if new_language { b"{}".to_vec() } else { original(&name)? };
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
            let (edit, mut original) = (parse(&bytes)?, parse(&original)?);
            if name == "data/effects.json" {
                if let Some(effects) = original.get_mut("effects").and_then(Value::as_object_mut) {
                    for number in explicit_effects.get(&id).into_iter().flatten() {
                        // The override is intentional even if a field equals the
                        // base game's value at this otherwise unused slot.
                        effects.remove(&format!("{number:04}"));
                    }
                }
            }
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
    Ok((result, merger))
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
