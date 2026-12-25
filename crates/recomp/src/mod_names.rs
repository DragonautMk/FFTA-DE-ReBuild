//! New songs, sounds and effects that a mod calls by a name of its own. The numbers they get are
//! chosen when the mods are put together, so that two mods never want the same one.
//! Rules for authors: docs/modding.md.
use crate::asset_files::Files;
use crate::mod_versions;
use crate::mod_info;
use gba_core::rom_data::{audio_assets, event_assets, instrument_assets, song_assets};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const EFFECTS_FILE: &str = "data/effects.json";
const EFFECT_FIELDS: [&str; 4] = ["target", "action", "chance", "amount"];
const INTRO: &str = "_intro";
const OVERRIDE_FOLDER: &str = "audio/overrides/";

/// Identity and dependency visibility for one selected mod layer.
pub struct Scope {
    pub id: String,
    pub api: i64,
    pub required: BTreeSet<String>,
    pub direct: BTreeSet<String>,
    /// Installation checks cannot inspect the dependency's selected files yet.
    pub defer_dependencies: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Effect,
    Song,
    Sample,
}
const KINDS: [Kind; 3] = [Kind::Effect, Kind::Song, Kind::Sample];

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::Effect => "effect",
            Kind::Song => "song",
            Kind::Sample => "sample",
        }
    }
    /// What comes before a number or a name in messages and files.
    fn place(self) -> String {
        match self {
            Kind::Effect => format!("{EFFECTS_FILE} entry "),
            Kind::Song => format!("{}/", audio_assets::SONGS_FOLDER),
            Kind::Sample => format!("{}/", audio_assets::SAMPLES_FOLDER),
        }
    }
    /// Numbers that the game does not use, the emptiest first.
    fn free(self) -> Vec<usize> {
        match self {
            // The last two rows are empty. No ability uses the others, which hold leftovers.
            Kind::Effect => vec![209, 210, 2, 12, 16, 25, 52, 71, 84, 92, 102, 109, 141, 158, 174, 179, 184],
            Kind::Song => (50..audio_assets::MUSIC).chain([1, 18, 43, 44, 46]).collect(),
            Kind::Sample => (277..10_000).collect(),
        }
    }
    /// The fields that choose one, by the file they are in.
    fn fields(file: &str) -> Option<(Kind, &'static [&'static str])> {
        match file {
            "data/abilities.json" => Some((Kind::Effect, &["effect_1", "effect_2", "effect_3", "effect_4"])),
            "data/battles.json" => Some((Kind::Song, &["music"])),
            audio_assets::INSTRUMENTS_FILE => Some((Kind::Sample, &["sample"])),
            _ if file.starts_with(event_assets::FOLDER) => Some((Kind::Song, &["song"])),
            _ => None,
        }
    }
}

/// A name cannot be taken for a number or for a file of the export.
fn is_name(text: &str) -> bool {
    text.len() <= 64 && text.starts_with(|c: char| c.is_ascii_lowercase()) && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Kind, name or number, and the rest of a file that holds one song or sample.
fn sound_file(file: &str) -> Option<(Kind, &str, &str)> {
    let kind = [Kind::Song, Kind::Sample].into_iter().find(|kind| file.starts_with(&kind.place()))?;
    let name = &file[kind.place().len()..];
    let end = name.rfind('.')?;
    let end = name[..end].strip_suffix(INTRO).filter(|_| kind == Kind::Song).map_or(end, str::len);
    Some((kind, &name[..end], &name[end..]))
}

/// A portable path naming an asset owned by a directly required mod.
fn sound_override(file: &str) -> Option<(Kind, &str, &str, &str)> {
    let rest = file.strip_prefix(OVERRIDE_FOLDER)?;
    let (id, rest) = rest.split_once('/')?;
    mod_versions::check_id(id).ok()?;
    let (kind, name) = match rest.split_once('/')? {
        ("songs", name) => (Kind::Song, name),
        ("samples", name) => (Kind::Sample, name),
        _ => return None,
    };
    if name.contains('/') { return None; }
    let end = name.rfind('.')?;
    let extension = &name[end..];
    if extension != ".wav" && !(kind == Kind::Song && extension == ".mid") { return None; }
    let stem = &name[..end];
    let local = if kind == Kind::Song { stem.strip_suffix(INTRO).unwrap_or(stem) } else { stem };
    if !is_name(local) || kind == Kind::Song && stem.ends_with(INTRO) && extension != ".wav" { return None; }
    Some((kind, id, local, &name[local.len()..]))
}

/// The author-facing area of a portable audio override path.
pub fn audio_override_area(file: &str) -> Option<&'static str> {
    match sound_override(file)?.0 {
        Kind::Song => Some("music"),
        Kind::Sample => Some("sounds"),
        Kind::Effect => None,
    }
}

/// Number or name of the song that a file is part of.
pub fn song(file: &str) -> Option<&str> {
    sound_file(file).filter(|(kind, ..)| *kind == Kind::Song).map(|(_, name, _)| name).or_else(|| {
        let (kind, id, local, _) = sound_override(file)?;
        (kind == Kind::Song).then(|| &file[OVERRIDE_FOLDER.len()..OVERRIDE_FOLDER.len() + id.len() + "/songs/".len() + local.len()])
    })
}

/// Whether a file belongs to its mod alone, whatever others call theirs.
pub fn is_own(file: &str) -> bool {
    sound_file(file).is_some_and(|(_, name, _)| is_name(name))
}
/// The same for an entry of a JSON file.
pub fn is_own_entry(file: &str, place: &str, entry: &str) -> bool {
    let instrument = file == audio_assets::INSTRUMENTS_FILE && place.ends_with(" instruments songs");
    file == EFFECTS_FILE && place.ends_with(" effects") && is_name(entry) || instrument && new_instrument(entry).is_some()
}

struct Given {
    owner: usize,
    kind: Kind,
    name: String,
    number: usize,
}

/// The number of each name, by the place of its mod.
#[derive(Default)]
pub struct Names {
    given: Vec<Given>,
    references: Vec<Reference>,
    overrides: Vec<EffectOverride>,
    audio_overrides: Vec<AudioOverride>,
}

struct AudioOverride {
    consumer: usize,
    owner: usize,
    kind: Kind,
    number: usize,
    name: String,
    file: String,
}

struct EffectOverride {
    consumer: usize,
    owner: usize,
    number: usize,
    name: String,
}

struct Reference {
    consumer: usize,
    owner: usize,
    kind: Kind,
    number: usize,
    name: String,
    file: String,
    pointer: String,
}

impl Names {
    pub fn has_references(&self) -> bool { !self.references.is_empty() || !self.overrides.is_empty() || !self.audio_overrides.is_empty() }

    /// Validate original audio definitions before winner selection. An active
    /// replacement may legitimately remove the owner's file afterwards.
    pub fn original_audio(&self, files: &[Files]) -> Option<(usize, Vec<String>)> {
        for entry in &self.audio_overrides {
            let supplied = files.get(entry.owner).is_some_and(|files| has_audio(files, entry.kind, entry.number));
            if !supplied {
                return Some((entry.consumer, vec![format!("{}: original {} {:?} is missing in the required mod's selected choices", entry.file, entry.kind.word(), entry.name)]));
            }
        }
        None
    }

    pub fn override_numbers(&self, consumer: usize) -> BTreeSet<usize> {
        self.overrides.iter().filter(|entry| entry.consumer == consumer).map(|entry| entry.number).collect()
    }

    fn find(&self, owner: usize, kind: Kind, name: &str) -> Option<usize> {
        self.given.iter().find(|given| (given.owner, given.kind, given.name.as_str()) == (owner, kind, name)).map(|given| given.number)
    }
    /// Put the author's names back in a message about one mod.
    pub fn explain(&self, owner: usize, text: &str) -> String {
        let mut text = text.to_string();
        for given in self.given.iter().filter(|given| given.owner == owner) {
            let place = given.kind.place();
            text = text.replace(&format!("{place}{:04}", given.number), &format!("{place}{}", given.name));
        }
        text
    }
    /// What each name became, for authors.
    pub fn list(&self, owner: usize) -> Vec<String> {
        let one = |given: &Given| format!("{} {:?} is number {:04}", given.kind.word(), given.name, given.number);
        self.given.iter().filter(|given| given.owner == owner).map(one).collect()
    }

    /// Check the selected values after winner choices have been applied.
    pub fn selected_references(&self, files: &[(String, Files)], moves: &[BTreeMap<u8, u8>]) -> Option<(usize, Vec<String>)> {
        for entry in &self.overrides {
            let key = format!("{:04}", entry.number);
            let selected = files.get(entry.consumer).and_then(|(_, files)| effects(files)).and_then(|effects| effects.get(&key).cloned())
                .is_some_and(|value| value.as_object().is_none_or(|fields| !fields.is_empty()));
            if !selected { continue; }
            let supplied = files.get(entry.owner).and_then(|(_, files)| effects(files)).is_some_and(|effects| effects.contains_key(&key));
            if !supplied {
                return Some((entry.consumer, vec![format!("data/effects.json: original effect {:?} is missing or was removed by the selected winner", entry.name)]));
            }
        }
        for reference in &self.references {
            let Some((_, consumer)) = files.get(reference.consumer) else { continue };
            let pointer = moves.get(reference.consumer).map_or_else(|| reference.pointer.clone(), |moved| moved_pointer(&reference.pointer, moved));
            let used = consumer.get(&reference.file).and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok())
                .and_then(|value| value.pointer(&pointer).and_then(Value::as_u64)) == Some(reference.number as u64);
            if !used { continue; }
            let supplied = files.get(reference.owner).is_some_and(|(_, files)| match reference.kind {
                Kind::Effect => effects(files).is_some_and(|effects| effects.contains_key(&format!("{:04}", reference.number))),
                Kind::Song | Kind::Sample => has_audio(files, reference.kind, reference.number),
            }) || (reference.kind != Kind::Effect && self.audio_overrides.iter().any(|entry| {
                entry.owner == reference.owner && entry.kind == reference.kind && entry.number == reference.number
                    && files.get(entry.consumer).is_some_and(|(_, files)| has_audio(files, entry.kind, entry.number))
            }));
            if !supplied {
                return Some((reference.consumer, vec![format!("{}: required {} {:?} is missing or was removed by the selected winner", reference.file, reference.kind.word(), reference.name)]));
            }
        }
        None
    }

    /// Samples needed while checking an individual dependent mod.
    pub fn dependency_samples(&self, consumer: usize, owner: usize) -> BTreeSet<usize> {
        self.references.iter().filter(|reference| reference.kind == Kind::Sample && reference.consumer == consumer && reference.owner == owner)
            .map(|reference| reference.number).collect()
    }
}

fn has_audio(files: &Files, kind: Kind, number: usize) -> bool {
    match kind {
        Kind::Song => ["wav", "mid"].iter().any(|extension| files.contains_key(&format!("audio/songs/{number:04}.{extension}"))),
        Kind::Sample => files.contains_key(&format!("audio/samples/{number:04}.wav")),
        Kind::Effect => false,
    }
}

fn moved_pointer(pointer: &str, moved: &BTreeMap<u8, u8>) -> String {
    let Some(rest) = pointer.strip_prefix("/instruments/songs/") else { return pointer.into() };
    let Some((key, suffix)) = rest.split_once('/') else { return pointer.into() };
    let Some(number) = new_instrument(key).and_then(|number| moved.get(&number)) else { return pointer.into() };
    format!("/instruments/songs/{number:04}/{suffix}")
}

fn effects(files: &Files) -> Option<Map<String, Value>> {
    let file: Value = serde_json::from_slice(files.get(EFFECTS_FILE)?).ok()?;
    file.get("effects")?.as_object().cloned()
}

/// Names and numbers that the files of one mod bring.
fn brought(files: &Files) -> (BTreeSet<(Kind, String)>, BTreeSet<(Kind, usize)>) {
    let effects = effects(files).unwrap_or_default();
    let sounds = files.keys().filter_map(|file| sound_file(file)).map(|(kind, name, _)| (kind, name.to_string()));
    let all = sounds.chain(effects.into_iter().map(|(name, _)| (Kind::Effect, name)));
    let (names, others): (BTreeSet<_>, BTreeSet<_>) = all.partition(|(_, name)| is_name(name));
    (names, others.into_iter().filter_map(|(kind, number)| Some((kind, number.parse().ok()?))).collect())
}

/// Give a number to everything that the mods call by a name, in their order. On an error, the
/// place of the mod and what is wrong with it.
#[cfg(test)]
pub fn number(mods: &mut [Files]) -> Result<Names, (usize, Vec<String>)> {
    number_scoped(mods, None)
}

pub fn number_scoped(mods: &mut [Files], scopes: Option<&[Scope]>) -> Result<Names, (usize, Vec<String>)> {
    if scopes.is_some_and(|scopes| scopes.len() != mods.len()) {
        return Err((0, vec!["invalid mod dependency context".into()]));
    }
    let found: Vec<_> = mods.iter().map(brought).collect();
    if let Some(scopes) = scopes {
        for (owner, (wanted, _)) in found.iter().enumerate() {
            for (kind, _) in wanted {
                let namespace = match kind {
                    Kind::Effect => "effect",
                    Kind::Song => "song",
                    Kind::Sample => "sample",
                };
                if let Some(contract) = mod_info::api_namespace(namespace) {
                    if scopes[owner].api < contract.introduced_api {
                        return Err((owner, vec![format!("{namespace} namespace needs mod API {} or later, but this mod declares {}", contract.introduced_api, scopes[owner].api)]));
                    }
                }
            }
        }
    }
    let taken: BTreeSet<(Kind, usize)> = found.iter().flat_map(|(_, numbers)| numbers.iter().copied()).collect();
    let mut free: BTreeMap<Kind, _> =
        KINDS.iter().map(|kind| (*kind, kind.free().into_iter().filter(|number| !taken.contains(&(*kind, *number))).collect::<Vec<_>>().into_iter())).collect();
    let mut names = Names::default();
    for (owner, (wanted, _)) in found.into_iter().enumerate() {
        for (kind, name) in wanted {
            let Some(number) = free.get_mut(&kind).and_then(Iterator::next) else {
                return Err((owner, vec![format!("the active mods have more than the {} new {}s that the game can hold; turn one off", kind.free().len(), kind.word())]));
            };
            names.given.push(Given { owner, kind, name, number });
        }
    }
    let mut references = Vec::new();
    let mut overrides = Vec::new();
    let mut audio_overrides = Vec::new();
    for (owner, files) in mods.iter_mut().enumerate() {
        let mut errors = Vec::new();
        let (_, mut reserved) = brought(files);
        reserved.extend(names.given.iter().filter(|given| given.owner == owner).map(|given| (given.kind, given.number)));
        let mut temporary = BTreeMap::new();
        let mut rewritten = Files::new();
        for (file, bytes) in std::mem::take(files) {
            let (name, bytes) = rewrite(&names, scopes, owner, file, bytes, &mut errors, &mut references, &mut overrides,
                &mut audio_overrides, &mut reserved, &mut temporary);
            if rewritten.insert(name.clone(), bytes).is_some() {
                errors.push(format!("multiple files resolve to {name}"));
            }
        }
        *files = rewritten;
        if !errors.is_empty() {
            return Err((owner, errors));
        }
    }
    names.references = references;
    names.overrides = overrides;
    names.audio_overrides = audio_overrides;
    Ok(names)
}

fn rewrite(names: &Names, scopes: Option<&[Scope]>, owner: usize, file: String, bytes: Vec<u8>, errors: &mut Vec<String>, references: &mut Vec<Reference>, overrides: &mut Vec<EffectOverride>, audio_overrides: &mut Vec<AudioOverride>, reserved: &mut BTreeSet<(Kind, usize)>, temporary: &mut BTreeMap<(Kind, String, String), usize>) -> (String, Vec<u8>) {
    if file.starts_with(OVERRIDE_FOLDER) {
        let resolved = (|| -> Result<(Kind, Option<usize>, usize, String, String), String> {
            let (kind, id, local, suffix) = sound_override(&file).ok_or("invalid audio override path; use audio/overrides/mod-id/songs/name.wav or samples/name.wav")?;
            let scope = scopes.and_then(|scopes| scopes.get(owner)).ok_or("audio override has no dependency context")?;
            if scope.api < 4 { return Err("audio overrides need mod API 4".into()); }
            if id == scope.id { return Err("an audio override must name another mod".into()); }
            if !scope.direct.contains(id) { return Err(format!("audio override requires {id:?} directly in requires")); }
            let qualified = format!("{id}:{local}");
            if scope.defer_dependencies {
                let key = (kind, id.to_string(), local.to_string());
                let number = match temporary.get(&key) {
                    Some(number) => *number,
                    None => {
                        let number = kind.free().into_iter().find(|number| !reserved.contains(&(kind, *number)))
                            .ok_or_else(|| format!("too many {} entries to validate the override", kind.word()))?;
                        reserved.insert((kind, number));
                        temporary.insert(key, number);
                        number
                    }
                };
                return Ok((kind, None, number, suffix.into(), qualified));
            }
            let target = scopes.and_then(|scopes| scopes.iter().position(|other| other.id == id)).ok_or("required audio owner is missing")?;
            let number = names.find(target, kind, local).ok_or_else(|| format!("the required mod does not supply {} {qualified:?} in its selected choices", kind.word()))?;
            Ok((kind, Some(target), number, suffix.into(), qualified))
        })();
        return match resolved {
            Ok((kind, target, number, suffix, qualified)) => {
                if let Some(target) = target {
                    audio_overrides.push(AudioOverride { consumer: owner, owner: target, kind, number, name: qualified, file: file.clone() });
                }
                (format!("{}{number:04}{suffix}", kind.place()), bytes)
            }
            Err(error) => { errors.push(format!("{file}: {error}")); (file, bytes) }
        };
    }
    if let Some((kind, name, rest)) = sound_file(&file) {
        let number = names.find(owner, kind, name);
        return (number.map_or(file.clone(), |number| format!("{}{number:04}{rest}", kind.place())), bytes);
    }
    let fields = Kind::fields(&file);
    if fields.is_none() && file != EFFECTS_FILE {
        return (file, bytes);
    }
    // One that is not JSON gets its message when it is read for real.
    let Ok(mut content) = serde_json::from_slice::<Value>(&bytes) else { return (file, bytes) };
    let mut changed = false;
    if let Some((kind, fields)) = fields {
        let mut replace = |field: &str, value: &mut Value, pointer: &str| {
            let Some(name) = value.as_str() else { return };
            if name.contains(':') {
                let Some(scope) = scopes.and_then(|scopes| scopes.get(owner)) else {
                    errors.push(format!("{file}: {field} uses a qualified {} without dependency context", kind.word()));
                    return;
                };
                let Some((id, local)) = name.split_once(':').filter(|(id, local)| mod_versions::check_id(id).is_ok() && is_name(local)) else {
                    errors.push(format!("{file}: {field} has invalid {} reference {name:?}; use mod-id:name", kind.word()));
                    return;
                };
                if scope.api < 4 {
                    errors.push(format!("{file}: {field} uses {name:?}; qualified {}s need mod API 4", kind.word()));
                    return;
                }
                if id == scope.id {
                    errors.push(format!("{file}: {field} names this mod; use the local {} name {local:?}", kind.word()));
                    return;
                }
                if scope.defer_dependencies {
                    if scope.required.is_empty() {
                        errors.push(format!("{file}: {field} uses {name:?} without a required mod"));
                    } else {
                        // This pass checks syntax only; active choices and dependencies are checked when compiled.
                        (*value, changed) = (kind.free()[0].into(), true);
                    }
                    return;
                }
                if !scope.required.contains(id) {
                    errors.push(format!("{file}: {field} uses {name:?}, but {id:?} is not a required dependency"));
                    return;
                }
                let target = scopes.and_then(|scopes| scopes.iter().position(|other| other.id == id));
                let number = target.and_then(|at| names.find(at, kind, local));
                match (target, number) {
                    (Some(target), Some(number)) => {
                        references.push(Reference { consumer: owner, owner: target, kind, number, name: name.into(), file: file.clone(), pointer: pointer.into() });
                        (*value, changed) = (number.into(), true);
                    }
                    _ => errors.push(format!("{file}: {field} uses {name:?}, but the required mod does not supply that {} in its selected choices", kind.word())),
                }
                return;
            }
            match names.find(owner, kind, name) {
                Some(number) => (*value, changed) = (number.into(), true),
                None => errors.push(format!("{file}: {field} is {name:?}, but this mod has no {} with that name", kind.word())),
            }
        };
        visit_paths(&mut content, fields, "", &mut replace);
    } else if let Some(effects) = content.get_mut("effects").and_then(Value::as_object_mut) {
        let before = std::mem::take(effects);
        // Installation has no dependency contents. Use a distinct temporary
        // valid number for each override and check actual targets at compile time.
        let mut reserved: BTreeSet<usize> = before.keys().filter_map(|key| key.parse().ok()).collect();
        reserved.extend(names.given.iter().filter(|given| given.owner == owner && given.kind == Kind::Effect).map(|given| given.number));
        for (key, value) in before {
            let rewritten = if key.contains(':') {
                let resolved = (|| -> Result<(Option<usize>, usize), String> {
                    let scope = scopes.and_then(|scopes| scopes.get(owner)).ok_or("qualified override has no dependency context")?;
                    let (id, local) = key.split_once(':').filter(|(id, local)| mod_versions::check_id(id).is_ok() && is_name(local))
                        .ok_or("invalid effect override; use mod-id:effect-name")?;
                    if scope.api < 4 { return Err("qualified effect overrides need mod API 4".into()); }
                    if id == scope.id { return Err("an effect override must name another mod".into()); }
                    if !scope.direct.contains(id) { return Err(format!("effect override requires {id:?} directly in requires")); }
                    if scope.defer_dependencies {
                        return (2..=210).find(|number| !reserved.contains(number)).map(|number| (None, number))
                            .ok_or_else(|| "too many effect entries to validate the override".into());
                    }
                    let target = scopes.and_then(|scopes| scopes.iter().position(|other| other.id == id)).ok_or("required effect owner is missing")?;
                    let number = names.find(target, Kind::Effect, local).ok_or_else(|| format!("the required mod does not supply effect {key:?} in its selected choices"))?;
                    Ok((Some(target), number))
                })();
                match resolved {
                    Ok((target, number)) => {
                        reserved.insert(number);
                        if let Some(target) = target { overrides.push(EffectOverride { consumer: owner, owner: target, number, name: key.clone() }); }
                        changed = true;
                        format!("{number:04}")
                    }
                    Err(error) => { errors.push(format!("{file}: effect {key:?}: {error}")); key.clone() }
                }
            } else { match names.find(owner, Kind::Effect, &key) {
                Some(number) => {
                    // Its place may hold something else, which would show through.
                    if let Some(field) = EFFECT_FIELDS.iter().find(|field| value.get(**field).is_none()) {
                        errors.push(format!("{file}: the new effect {key:?} has no {field}"));
                    }
                    changed = true;
                    format!("{number:04}")
                }
                None => key.clone(),
            }};
            if effects.insert(rewritten.clone(), value).is_some() {
                errors.push(format!("{file}: multiple entries resolve to effect {rewritten}"));
            }
        }
    }
    let bytes = if changed { content.to_string().into_bytes() } else { bytes };
    (file, bytes)
}

/// Number of an instrument for songs that the game does not have.
fn new_instrument(key: &str) -> Option<u8> {
    key.parse().ok().filter(|number| instrument_assets::FREE_IN_SONGS.contains(number) && format!("{number:04}") == key)
}

/// New instruments for songs that one mod brings.
fn new_instruments(files: &Files) -> BTreeMap<u8, Value> {
    let file = files.get(audio_assets::INSTRUMENTS_FILE).and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok());
    let set = file.as_ref().and_then(|file| file["instruments"]["songs"].as_object());
    set.into_iter().flatten().filter_map(|(key, value)| Some((new_instrument(key)?, value.clone()))).collect()
}

/// MIDI files can only name an instrument by its number. Where two mods chose the same new one,
/// the later mod gets another, in its songs too. One that loads `after` the other by its own
/// choice replaces it instead. If no number remains, reject the later mod
/// before rewriting any file. Returns what changed for each mod.
pub fn separate_instruments(mods: &mut [Files], after: impl Fn(usize, usize) -> bool) -> Result<(Vec<(usize, String)>, Vec<BTreeMap<u8, u8>>), (usize, usize, Vec<String>)> {
    let found: Vec<_> = mods.iter().map(new_instruments).collect();
    let mut taken: BTreeSet<u8> = found.iter().flat_map(|new| new.keys().copied()).collect();
    let mut moved: Vec<BTreeMap<u8, u8>> = Vec::new();
    for (at, new) in found.iter().enumerate() {
        let mut numbers = BTreeMap::new();
        for (number, value) in new {
            let others = || (0..at).filter(|other| found[*other].contains_key(number));
            let followed = others().filter(|other| after(at, *other)).last();
            // An instrument made of others can sound different with the same text.
            let clash = |other: usize| !moved[other].contains_key(number) && (found[other][number] != *value || value.get("notes").is_some());
            let other = match followed {
                Some(followed) => moved[followed].get(number).copied(),
                None if others().any(clash) => {
                    let conflicting = others().find(|&other| clash(other)).unwrap();
                    let free = instrument_assets::FREE_IN_SONGS.into_iter().rev().find(|free| !taken.contains(free));
                    if free.is_none() {
                        return Err((at, conflicting, vec![format!("data/instruments.json songs {number:04}: no free instrument number remains to keep this new instrument separate. Disable another mod with new song instruments, or declare an intentional override with requires or after.")]));
                    }
                    free
                }
                None => None,
            };
            if let Some(other) = other {
                taken.insert(other);
                numbers.insert(*number, other);
            }
        }
        moved.push(numbers);
    }
    for (files, numbers) in mods.iter_mut().zip(&moved).filter(|(_, numbers)| !numbers.is_empty()) {
        for (name, bytes) in files.iter_mut() {
            // The sounds play other sets.
            let plays = |song: &str| song.parse().is_ok_and(|song: usize| song < audio_assets::MUSIC);
            if name == audio_assets::INSTRUMENTS_FILE {
                *bytes = move_instruments(bytes, numbers);
            } else if name.ends_with(".mid") && song(name).is_some_and(plays) {
                *bytes = song_assets::change_programs(bytes, numbers);
            }
        }
    }
    let line = |(old, new): (&u8, &u8)| format!("instrument {old:04} is number {new:04}, because another mod has {old:04}");
    let lines = moved.iter().enumerate().flat_map(|(at, numbers)| numbers.iter().map(move |pair| (at, line(pair)))).collect();
    Ok((lines, moved))
}

fn move_instruments(bytes: &[u8], numbers: &BTreeMap<u8, u8>) -> Vec<u8> {
    let Ok(mut file) = serde_json::from_slice::<Value>(bytes) else { return bytes.to_vec() };
    if let Some(set) = file["instruments"]["songs"].as_object_mut() {
        let place = |key: String| new_instrument(&key).and_then(|number| numbers.get(&number)).map_or(key, |number| format!("{number:04}"));
        *set = std::mem::take(set).into_iter().map(|(key, value)| (place(key), value)).collect();
        for value in set.values_mut() {
            visit(value, &["instrument"], &mut |_, value| {
                if let Some(number) = value.as_u64().and_then(|number| numbers.get(&u8::try_from(number).ok()?)) {
                    *value = (*number).into();
                }
            });
        }
    }
    file.to_string().into_bytes()
}

fn visit(value: &mut Value, fields: &[&str], act: &mut impl FnMut(&str, &mut Value)) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                if fields.contains(&key.as_str()) {
                    act(key, value);
                }
                visit(value, fields, act);
            }
        }
        Value::Array(list) => list.iter_mut().for_each(|value| visit(value, fields, act)),
        _ => {}
    }
}

fn visit_paths(value: &mut Value, fields: &[&str], path: &str, act: &mut impl FnMut(&str, &mut Value, &str)) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                let part = key.replace('~', "~0").replace('/', "~1");
                let next = format!("{path}/{part}");
                if fields.contains(&key.as_str()) { act(key, value, &next); }
                visit_paths(value, fields, &next, act);
            }
        }
        Value::Array(values) => {
            for (index, value) in values.iter_mut().enumerate() {
                visit_paths(value, fields, &format!("{path}/{index}"), act);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn files(content: &[(&str, Value)]) -> Files {
        content.iter().map(|(name, value)| (name.to_string(), value.to_string().into_bytes())).collect()
    }
    fn read(files: &Files, name: &str) -> Value {
        serde_json::from_slice(&files[name]).unwrap()
    }
    fn effect() -> Value {
        json!({"target": "user", "action": "poison", "chance": "always", "amount": "none"})
    }

    #[test]
    fn two_mods_with_the_same_names_get_their_own_numbers() {
        let one = || {
            files(&[
                ("audio/songs/theme.wav", json!(1)),
                ("audio/songs/theme_intro.wav", json!(2)),
                ("audio/samples/bell.wav", json!(3)),
                ("data/effects.json", json!({"schema": "e", "effects": {"venom": effect(), "0063": {"amount": "none"}}})),
                ("data/abilities.json", json!({"abilities": {"0005": {"effect_1": "venom", "effect_2": 1, "name": "venom"}}})),
                ("data/battles.json", json!({"battles": {"0004": {"music": "theme"}}})),
                ("data/events/0001.json", json!({"event": {"commands": [{"do": "play_song", "song": "theme"}]}})),
                ("data/instruments.json", json!({"instruments": {"songs": {"0011": {"sample": "bell"}}}})),
            ])
        };
        // A number that one of them uses is not given to a name.
        let mut second = one();
        second.insert("audio/songs/0050.mid".into(), vec![]);
        let mut mods = [one(), second];
        let names = number(&mut mods).unwrap();
        for (at, song, sample, effect) in [(0, 51, 277, 209), (1, 52, 278, 210)] {
            let files = &mods[at];
            assert!(files.contains_key(&format!("audio/songs/00{song}.wav")) && files.contains_key(&format!("audio/songs/00{song}_intro.wav")));
            assert!(files.contains_key(&format!("audio/samples/0{sample}.wav")) && !files.keys().any(|name| is_own(name)));
            let effects = read(files, "data/effects.json");
            assert_eq!((&effects["effects"][format!("0{effect}")]["action"], &effects["effects"]["0063"]["amount"]), (&json!("poison"), &json!("none")));
            assert_eq!(read(files, "data/abilities.json")["abilities"]["0005"], json!({"effect_1": effect, "effect_2": 1, "name": "venom"}));
            assert_eq!(read(files, "data/battles.json")["battles"]["0004"]["music"], song);
            assert_eq!(read(files, "data/events/0001.json")["event"]["commands"][0]["song"], song);
            assert_eq!(read(files, "data/instruments.json")["instruments"]["songs"]["0011"]["sample"], sample);
        }
        assert_eq!(names.list(1), ["effect \"venom\" is number 0210", "song \"theme\" is number 0052", "sample \"bell\" is number 0278"]);
        assert_eq!(names.explain(1, "audio/songs/0052.wav: no"), "audio/songs/theme.wav: no");
        assert_eq!(names.explain(0, "audio/songs/0052.wav: no"), "audio/songs/0052.wav: no");
    }

    #[test]
    fn the_same_new_instrument_number_is_moved_in_the_later_mod() {
        let midi = |program: u8| [&b"MThd\0\0\0\x06\0\0\0\x01\0\x18MTrk\0\0\0\x07\0\xc0"[..], &[program, 0, 0xff, 0x2f, 0]].concat();
        let one = |sample: u32| {
            let set = json!({"0005": {"attack": 1}, "0080": {"sample": sample}, "0081": {"notes": [{"from": 0, "to": 59, "instrument": 80}, {"from": 60, "to": 127, "instrument": 5}]}});
            let mut files = files(&[("data/instruments.json", json!({"instruments": {"songs": set, "sounds_1": {"0080": {"sample": sample}}}}))]);
            files.extend([("audio/songs/0050.mid".to_string(), midi(80)), ("audio/songs/0100.mid".to_string(), midi(80))]);
            files
        };
        // The third is the same as the first where it can be, and the fourth replaces what the second has.
        let mut mods = [one(1), one(2), one(1), one(3)];
        let (lines, _) = separate_instruments(&mut mods, |at, other| (at, other) == (3, 1)).unwrap();
        assert_eq!(mods[0], one(1));
        let set = |at: usize| read(&mods[at], "data/instruments.json")["instruments"]["songs"].clone();
        for (at, sample) in [(1, 2), (3, 3)] {
            assert_eq!((&set(at)["0116"]["sample"], &set(at)["0111"]["notes"][0]["instrument"], &set(at)["0111"]["notes"][1]["instrument"]), (&json!(sample), &json!(116), &json!(5)));
            assert_eq!((&mods[at]["audio/songs/0050.mid"], &mods[at]["audio/songs/0100.mid"]), (&midi(116), &midi(80)));
            assert_eq!(read(&mods[at], "data/instruments.json")["instruments"]["sounds_1"]["0080"]["sample"], sample);
            assert!(set(at).get("0080").is_none() && set(at)["0005"]["attack"] == 1);
        }
        assert_eq!((&set(2)["0080"]["sample"], &set(2)["0110"]["notes"][0]["instrument"], &mods[2]["audio/songs/0050.mid"]), (&json!(1), &json!(80), &midi(80)));
        assert_eq!((lines.len(), lines[0].1.as_str()), (5, "instrument 0080 is number 0116, because another mod has 0080"));
        // Only new ones of the songs belong to their mod.
        let own = |set: &str, entry| is_own_entry("data/instruments.json", &format!("data/instruments.json instruments {set}"), entry);
        assert!(own("songs", "0080") && !own("songs", "0005") && !own("songs", "0000") && !own("sounds_1", "0080"));
    }

    #[test]
    fn exhausted_instrument_numbers_reject_the_conflict_without_mutation() {
        let all: Map<String, Value> = instrument_assets::FREE_IN_SONGS.into_iter()
            .map(|number| (format!("{number:04}"), json!({"sample": 0}))).collect();
        let instruments = |entries: Value| files(&[("data/instruments.json", json!({"instruments": {"songs": entries}}))]);
        let base = instruments(json!(all));
        let collision = instruments(json!({"0080": {"sample": 1}}));
        let mut mods = [base.clone(), collision.clone()];
        let before = mods.clone();
        let (at, conflicting, errors) = separate_instruments(&mut mods, |_, _| false).unwrap_err();
        assert_eq!((at, conflicting), (1, 0));
        assert!(errors[0].contains("songs 0080") && errors[0].contains("no free instrument number"));
        assert_eq!(mods, before);

        // Existing intentional overrides and equal legacy definitions remain
        // usable when every position is taken.
        separate_instruments(&mut mods, |at, other| (at, other) == (1, 0)).unwrap();
        let mut identical = [base, instruments(json!({"0080": {"sample": 0}}))];
        assert!(separate_instruments(&mut identical, |_, _| false).unwrap().0.is_empty());
    }

    #[test]
    fn wrong_names_are_explained() {
        let problem = |content: &[(&str, Value)]| number(&mut [Files::new(), files(content)]).map(|_| ()).unwrap_err();
        let (owner, reasons) = problem(&[("data/battles.json", json!({"battles": {"0004": {"music": "them"}}}))]);
        assert_eq!((owner, reasons), (1, vec!["data/battles.json: music is \"them\", but this mod has no song with that name".to_string()]));
        let (_, reasons) = problem(&[("data/effects.json", json!({"effects": {"venom": {"target": "user"}}}))]);
        assert!(reasons[0].contains("new effect \"venom\" has no action"));
        let many: Map<String, Value> = (0..18).map(|i| (format!("e{i}"), effect())).collect();
        assert!(problem(&[("data/effects.json", json!({"effects": many}))]).1[0].contains("more than the 17 new effects"));
    }

    #[test]
    fn allocated_names_check_their_namespace_api() {
        let mut mods = [files(&[("data/effects.json", json!({"effects": {"venom": effect()}}))])];
        let scopes = [Scope {
            id: "low".into(), api: 0, required: BTreeSet::new(),
            direct: BTreeSet::new(), defer_dependencies: false,
        }];
        let error = match number_scoped(&mut mods, Some(&scopes)) {
            Err(error) => error,
            Ok(_) => panic!("low API namespace was accepted"),
        };
        assert_eq!(error.1, ["effect namespace needs mod API 1 or later, but this mod declares 0"]);
    }

    #[test]
    fn qualified_effects_use_the_declared_dependency_and_its_own_name() {
        let scope = |id: &str, required: &[&str], api| Scope {
            id: id.into(), api, required: required.iter().map(|id| (*id).into()).collect(),
            direct: required.iter().map(|id| (*id).into()).collect(), defer_dependencies: false,
        };
        let effect_file = |name: &str| files(&[("data/effects.json", json!({"effects": {(name): effect()}}))]);
        let ability = |name: &str| files(&[("data/abilities.json", json!({"abilities": {"0005": {"effect_1": name}}}))]);
        let scopes = [scope("base", &[], 3), scope("other", &[], 3), scope("user", &["base"], 4)];
        let mut mods = [effect_file("venom"), effect_file("venom"), ability("base:venom")];
        number_scoped(&mut mods, Some(&scopes)).unwrap();
        assert_eq!(read(&mods[2], "data/abilities.json")["abilities"]["0005"]["effect_1"], 209);
        assert!(read(&mods[1], "data/effects.json")["effects"].get("0210").is_some());

        let problem = |reference: &str, api, required: &[&str]| {
            let mut mods = [effect_file("venom"), effect_file("venom"), ability(reference)];
            let scopes = [scope("base", &[], 3), scope("other", &[], 3), scope("user", required, api)];
            number_scoped(&mut mods, Some(&scopes)).err().unwrap().1.join(" ")
        };
        assert!(problem("base:venom", 3, &["base"]).contains("API 4"));
        assert!(problem("other:venom", 4, &["base"]).contains("not a required dependency"));
        assert!(problem("base:missing", 4, &["base"]).contains("does not supply"));
        assert!(problem("base:BAD", 4, &["base"]).contains("invalid effect reference"));
        assert!(problem("user:venom", 4, &["base"]).contains("local effect name"));
        assert!(problem("venom", 4, &["base"]).contains("this mod has no effect"));

        let mut mods = [effect_file("venom"), effect_file("venom"), ability("base:venom")];
        let names = number_scoped(&mut mods, Some(&scopes)).unwrap();
        let mut selected: Vec<_> = ["base", "other", "user"].into_iter().zip(mods).map(|(id, files)| (id.to_string(), files)).collect();
        assert!(names.selected_references(&selected, &[]).is_none());
        selected[0].1.remove("data/effects.json");
        assert!(names.selected_references(&selected, &[]).unwrap().1[0].contains("removed by the selected winner"));
        // A different field with the same numeric value does not keep the
        // qualified reference alive after the player selects another winner.
        selected[2].1.insert("data/abilities.json".into(), json!({"abilities": {"0005": {"effect_2": 209}}}).to_string().into_bytes());
        assert!(names.selected_references(&selected, &[]).is_none());
        selected[2].1.remove("data/abilities.json");
        assert!(names.selected_references(&selected, &[]).is_none());
    }

    #[test]
    fn qualified_effect_overrides_require_the_original_owner_directly() {
        let scope = |id: &str, required: &[&str], direct: &[&str], api| Scope {
            id: id.into(), api, required: required.iter().map(|id| (*id).into()).collect(),
            direct: direct.iter().map(|id| (*id).into()).collect(), defer_dependencies: false,
        };
        let base = || files(&[("data/effects.json", json!({"effects": {"venom": effect()}}))]);
        let patch = |name: &str| files(&[("data/effects.json", json!({"effects": {(name): {"action": "damage"}}}))]);
        let scopes = [scope("base", &[], &[], 3), scope("patch", &["base"], &["base"], 4)];
        let mut mods = [base(), patch("base:venom")];
        let names = number_scoped(&mut mods, Some(&scopes)).unwrap();
        assert_eq!(names.override_numbers(1), BTreeSet::from([209]));
        assert_eq!(read(&mods[1], "data/effects.json")["effects"]["0209"], json!({"action": "damage"}));
        let mut selected: Vec<_> = ["base", "patch"].into_iter().zip(mods).map(|(id, files)| (id.to_string(), files)).collect();
        assert!(names.selected_references(&selected, &[]).is_none());
        selected[0].1.remove("data/effects.json");
        assert!(names.selected_references(&selected, &[]).unwrap().1[0].contains("original effect"));
        selected[1].1.insert("data/effects.json".into(), json!({"effects": {"0209": {}}}).to_string().into_bytes());
        assert!(names.selected_references(&selected, &[]).is_none());
        selected[1].1.remove("data/effects.json");
        assert!(names.selected_references(&selected, &[]).is_none());

        let problem = |reference: &str, api, required: &[&str], direct: &[&str]| {
            let mut mods = [base(), patch(reference)];
            let scopes = [scope("base", &[], &[], 3), scope("patch", required, direct, api)];
            number_scoped(&mut mods, Some(&scopes)).err().unwrap().1.join(" ")
        };
        assert!(problem("base:venom", 3, &["base"], &["base"]).contains("API 4"));
        assert!(problem("base:venom", 4, &["base"], &[]).contains("directly"));
        assert!(problem("base:missing", 4, &["base"], &["base"]).contains("does not supply"));
        assert!(problem("base:BAD", 4, &["base"], &["base"]).contains("invalid effect override"));
        assert!(problem("patch:venom", 4, &["base"], &["base"]).contains("another mod"));
    }

    #[test]
    fn qualified_audio_references_keep_owner_and_follow_instrument_moves() {
        let scope = |id: &str, required: &[&str], api| Scope {
            id: id.into(), api, required: required.iter().map(|id| (*id).into()).collect(),
            direct: required.iter().map(|id| (*id).into()).collect(), defer_dependencies: false,
        };
        let sources = || files(&[("audio/songs/theme.wav", json!(1)), ("audio/samples/beep.wav", json!(2))]);
        let instruments = |sample: Value| files(&[("data/instruments.json", json!({"instruments": {"songs": {"0080": {"sample": sample}}}}))]);
        let mut user = instruments(json!("base:beep"));
        user.extend(files(&[("data/battles.json", json!({"battles": {"0004": {"music": "base:theme"}}})),
            ("data/events/0001.json", json!({"event": {"commands": [{"do": "play_song", "song": "base:theme"}]}}))]));
        let mut competing = instruments(json!(7));
        competing.extend(sources());
        let scopes = [scope("base", &[], 3), scope("other", &[], 3), scope("user", &["base"], 4)];
        let mut mods = [sources(), competing, user];
        let names = number_scoped(&mut mods, Some(&scopes)).unwrap();
        assert_eq!(names.dependency_samples(2, 0), BTreeSet::from([277]));
        assert_eq!(read(&mods[2], "data/battles.json")["battles"]["0004"]["music"], 50);
        assert_eq!(read(&mods[2], "data/events/0001.json")["event"]["commands"][0]["song"], 50);
        let (_, moves) = separate_instruments(&mut mods, |_, _| false).unwrap();
        let moved = moves[2][&80];
        assert_eq!(read(&mods[2], "data/instruments.json")["instruments"]["songs"][format!("{moved:04}")]["sample"], 277);
        let mut selected: Vec<_> = ["base", "other", "user"].into_iter().zip(mods).map(|(id, files)| (id.to_string(), files)).collect();
        assert!(names.selected_references(&selected, &moves).is_none());
        selected[0].1.remove("audio/samples/0277.wav");
        assert!(names.selected_references(&selected, &moves).unwrap().1[0].contains("required sample"));
        selected[2].1.remove("data/instruments.json");
        assert!(names.selected_references(&selected, &moves).is_none());
        selected[0].1.remove("audio/songs/0050.wav");
        assert!(names.selected_references(&selected, &moves).unwrap().1[0].contains("required song"));

        let problem = |reference: &str, api, required: &[&str], sample| {
            let mut consumer = if sample { instruments(json!(reference)) } else {
                files(&[("data/battles.json", json!({"battles": {"0004": {"music": reference}}}))])
            };
            let mut mods = [sources(), std::mem::take(&mut consumer)];
            let scopes = [scope("base", &[], 3), scope("user", required, api)];
            number_scoped(&mut mods, Some(&scopes)).err().unwrap().1.join(" ")
        };
        assert!(problem("base:theme", 3, &["base"], false).contains("API 4"));
        assert!(problem("base:beep", 3, &["base"], true).contains("API 4"));
        assert!(problem("base:theme", 4, &[], false).contains("not a required dependency"));
        assert!(problem("base:missing", 4, &["base"], true).contains("does not supply that sample"));
        assert!(problem("base:missing", 4, &["base"], false).contains("does not supply that song"));
    }

    #[test]
    fn portable_audio_overrides_require_the_original_owner() {
        let scope = |id: &str, required: &[&str], direct: &[&str], api| Scope {
            id: id.into(), api, required: required.iter().map(|id| (*id).into()).collect(),
            direct: direct.iter().map(|id| (*id).into()).collect(), defer_dependencies: false,
        };
        let source = || files(&[("audio/songs/theme.wav", json!(1)), ("audio/samples/beep.wav", json!(2))]);
        let patch = |path: &str| files(&[(path, json!(3))]);
        let scopes = [scope("base", &[], &[], 3), scope("patch", &["base"], &["base"], 4)];
        let mut mods = [source(), patch("audio/overrides/base/songs/theme.wav")];
        let names = number_scoped(&mut mods, Some(&scopes)).unwrap();
        assert!(mods[1].contains_key("audio/songs/0050.wav"));
        assert!(names.original_audio(&mods).is_none());
        assert_eq!(names.list(0), ["song \"theme\" is number 0050", "sample \"beep\" is number 0277"]);
        assert!(names.list(1).is_empty());
        let mut missing = mods.clone();
        missing[0].remove("audio/songs/0050.wav");
        assert!(names.original_audio(&missing).unwrap().1[0].contains("original song"));

        let problem = |path: &str, api, required: &[&str], direct: &[&str]| {
            let mut mods = [source(), patch(path)];
            let scopes = [scope("base", &[], &[], 3), scope("patch", required, direct, api)];
            number_scoped(&mut mods, Some(&scopes)).err().unwrap().1.join(" ")
        };
        assert!(problem("audio/overrides/base/samples/beep.wav", 3, &["base"], &["base"]).contains("API 4"));
        assert!(problem("audio/overrides/base/songs/theme.wav", 4, &["base"], &[]).contains("directly"));
        assert!(problem("audio/overrides/base/songs/missing.wav", 4, &["base"], &["base"]).contains("does not supply song"));
        assert!(problem("audio/overrides/base/songs/theme_intro.mid", 4, &["base"], &["base"]).contains("invalid audio override path"));
        assert!(problem("audio/overrides/patch/samples/beep.wav", 4, &["base"], &["base"]).contains("another mod"));

        assert_eq!(song("audio/overrides/base/songs/theme.wav"), Some("base/songs/theme"));
        assert_eq!(song("audio/overrides/base/songs/theme_intro.wav"), Some("base/songs/theme"));
        assert_eq!(audio_override_area("audio/overrides/base/samples/beep.wav"), Some("sounds"));
        assert_eq!(audio_override_area("audio/overrides/base/songs/theme.mid"), Some("music"));
    }

    #[test]
    fn references_survive_only_selected_authorized_audio_overrides() {
        let scope = |id: &str, required: &[&str]| Scope {
            id: id.into(), api: 4, required: required.iter().map(|id| (*id).into()).collect(),
            direct: required.iter().map(|id| (*id).into()).collect(), defer_dependencies: false,
        };
        let source = files(&[("audio/songs/theme.wav", json!(1))]);
        let patch = files(&[("audio/overrides/base/songs/theme.wav", json!(2))]);
        let user = files(&[("data/battles.json", json!({"battles": {"0004": {"music": "base:theme"}}}))]);
        let scopes = [scope("base", &[]), scope("patch", &["base"]), scope("user", &["base"])];
        let mut mods = [source, patch, user];
        let names = number_scoped(&mut mods, Some(&scopes)).unwrap();
        assert!(names.original_audio(&mods).is_none());
        let mut selected: Vec<_> = ["base", "patch", "user"].into_iter().zip(mods).map(|(id, files)| (id.to_string(), files)).collect();
        selected[0].1.remove("audio/songs/0050.wav");
        assert!(names.selected_references(&selected, &[]).is_none());
        selected[1].1.remove("audio/songs/0050.wav");
        assert!(names.selected_references(&selected, &[]).unwrap().1[0].contains("required song"));
    }

    #[test]
    fn installation_checks_allocate_temporary_audio_ids_without_collisions() {
        let scope = Scope { id: "patch".into(), api: 4, required: BTreeSet::from(["base".into()]),
            direct: BTreeSet::from(["base".into()]), defer_dependencies: true };
        let mut mods = [files(&[
            ("audio/songs/0050.wav", json!(1)),
            ("audio/overrides/base/songs/theme.wav", json!(2)),
            ("audio/overrides/base/songs/theme_intro.wav", json!(3)),
            ("audio/overrides/base/songs/other.mid", json!(4)),
            ("audio/overrides/base/samples/beep.wav", json!(5)),
        ])];
        number_scoped(&mut mods, Some(&[scope])).unwrap();
        assert!(mods[0].contains_key("audio/songs/0050.wav"));
        assert!(mods[0].contains_key("audio/songs/0051.mid"));
        assert!(mods[0].contains_key("audio/songs/0052.wav"));
        assert!(mods[0].contains_key("audio/songs/0052_intro.wav"));
        assert!(mods[0].contains_key("audio/samples/0277.wav"));
    }

    #[test]
    fn files_without_names_stay_as_they_are() {
        let before = files(&[("audio/songs/0011.mid", json!(1)), ("audio/songs/My Song.wav", json!(1)), ("data/battles.json", json!({"battles": {"0004": {"music": 3}}})), ("text/en/x.json", json!("music"))]);
        let mut mods = [before.clone()];
        assert!(number(&mut mods).unwrap().list(0).is_empty());
        assert_eq!(mods[0], before);
    }
}
