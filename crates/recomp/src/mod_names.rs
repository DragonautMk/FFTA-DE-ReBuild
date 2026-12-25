//! New songs, sounds and effects that a mod calls by a name of its own. The numbers they get are
//! chosen when the mods are put together, so that two mods never want the same one.
//! Rules for authors: docs/modding.md.
use crate::asset_files::Files;
use crate::mod_versions;
use gba_core::rom_data::{audio_assets, event_assets, instrument_assets, song_assets};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const EFFECTS_FILE: &str = "data/effects.json";
const EFFECT_FIELDS: [&str; 4] = ["target", "action", "chance", "amount"];
const INTRO: &str = "_intro";

/// Identity and dependency visibility for one selected mod layer.
pub struct Scope {
    pub id: String,
    pub api: i64,
    pub required: BTreeSet<String>,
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

/// Number or name of the song that a file is part of.
pub fn song(file: &str) -> Option<&str> {
    sound_file(file).filter(|(kind, ..)| *kind == Kind::Song).map(|(_, name, _)| name)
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
    effect_refs: Vec<EffectRef>,
}

struct EffectRef {
    consumer: usize,
    owner: usize,
    number: usize,
    name: String,
    pointer: String,
}

impl Names {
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
    pub fn selected_effects(&self, files: &[(String, Files)]) -> Option<(usize, Vec<String>)> {
        for reference in &self.effect_refs {
            let Some((_, consumer)) = files.get(reference.consumer) else { continue };
            let used = consumer.get("data/abilities.json").and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok())
                .and_then(|value| value.pointer(&reference.pointer).and_then(Value::as_u64)) == Some(reference.number as u64);
            if !used { continue; }
            let supplied = files.get(reference.owner).and_then(|(_, files)| effects(files))
                .is_some_and(|effects| effects.contains_key(&format!("{:04}", reference.number)));
            if !supplied {
                return Some((reference.consumer, vec![format!("data/abilities.json: required effect {:?} was removed by the selected winner", reference.name)]));
            }
        }
        None
    }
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
    let mut effect_refs = Vec::new();
    for (owner, files) in mods.iter_mut().enumerate() {
        let mut errors = Vec::new();
        *files = std::mem::take(files).into_iter().map(|(file, bytes)| rewrite(&names, scopes, owner, file, bytes, &mut errors, &mut effect_refs)).collect();
        if !errors.is_empty() {
            return Err((owner, errors));
        }
    }
    names.effect_refs = effect_refs;
    Ok(names)
}

fn rewrite(names: &Names, scopes: Option<&[Scope]>, owner: usize, file: String, bytes: Vec<u8>, errors: &mut Vec<String>, effect_refs: &mut Vec<EffectRef>) -> (String, Vec<u8>) {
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
            if kind == Kind::Effect && name.contains(':') {
                let Some(scope) = scopes.and_then(|scopes| scopes.get(owner)) else {
                    errors.push(format!("{file}: {field} uses a qualified effect without dependency context"));
                    return;
                };
                let Some((id, local)) = name.split_once(':').filter(|(id, local)| mod_versions::check_id(id).is_ok() && is_name(local)) else {
                    errors.push(format!("{file}: {field} has invalid effect reference {name:?}; use mod-id:effect-name"));
                    return;
                };
                if scope.api < 4 {
                    errors.push(format!("{file}: {field} uses {name:?}; qualified effects need mod API 4"));
                    return;
                }
                if id == scope.id {
                    errors.push(format!("{file}: {field} names this mod; use the local effect name {local:?}"));
                    return;
                }
                if scope.defer_dependencies {
                    if scope.required.is_empty() {
                        errors.push(format!("{file}: {field} uses {name:?} without a required mod"));
                    } else {
                        // This pass checks syntax only; active choices and dependencies are checked when compiled.
                        (*value, changed) = (209.into(), true);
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
                        effect_refs.push(EffectRef { consumer: owner, owner: target, number, name: name.into(), pointer: pointer.into() });
                        (*value, changed) = (number.into(), true);
                    }
                    _ => errors.push(format!("{file}: {field} uses {name:?}, but the required mod does not supply that effect in its selected choices")),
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
        *effects = std::mem::take(effects)
            .into_iter()
            .map(|(key, value)| match names.find(owner, Kind::Effect, &key) {
                Some(number) => {
                    // Its place may hold something else, which would show through.
                    if let Some(field) = EFFECT_FIELDS.iter().find(|field| value.get(**field).is_none()) {
                        errors.push(format!("{file}: the new effect {key:?} has no {field}"));
                    }
                    changed = true;
                    (format!("{number:04}"), value)
                }
                None => (key, value),
            })
            .collect();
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
/// choice replaces it instead. Without free numbers the later one wins, as with any value.
/// Returns what changed for each mod.
pub fn separate_instruments(mods: &mut [Files], after: impl Fn(usize, usize) -> bool) -> Vec<(usize, String)> {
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
                None if others().any(clash) => instrument_assets::FREE_IN_SONGS.into_iter().rev().find(|free| !taken.contains(free)),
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
    moved.iter().enumerate().flat_map(|(at, numbers)| numbers.iter().map(move |pair| (at, line(pair)))).collect()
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
        let lines = separate_instruments(&mut mods, |at, other| (at, other) == (3, 1));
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
    fn qualified_effects_use_the_declared_dependency_and_its_own_name() {
        let scope = |id: &str, required: &[&str], api| Scope {
            id: id.into(), api, required: required.iter().map(|id| (*id).into()).collect(), defer_dependencies: false,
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
        assert!(names.selected_effects(&selected).is_none());
        selected[0].1.remove("data/effects.json");
        assert!(names.selected_effects(&selected).unwrap().1[0].contains("removed by the selected winner"));
        // A different field with the same numeric value does not keep the
        // qualified reference alive after the player selects another winner.
        selected[2].1.insert("data/abilities.json".into(), json!({"abilities": {"0005": {"effect_2": 209}}}).to_string().into_bytes());
        assert!(names.selected_effects(&selected).is_none());
        selected[2].1.remove("data/abilities.json");
        assert!(names.selected_effects(&selected).is_none());
    }

    #[test]
    fn files_without_names_stay_as_they_are() {
        let before = files(&[("audio/songs/0011.mid", json!(1)), ("audio/songs/My Song.wav", json!(1)), ("data/battles.json", json!({"battles": {"0004": {"music": 3}}})), ("text/en/x.json", json!("music"))]);
        let mut mods = [before.clone()];
        assert!(number(&mut mods).unwrap().list(0).is_empty());
        assert_eq!(mods[0], before);
    }
}
