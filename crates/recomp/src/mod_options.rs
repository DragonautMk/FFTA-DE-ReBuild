//! What a mod lets the player choose, such as a difficulty. Each choice is a folder of asset files
//! that go on top of the ones of the mod. Rules for authors: docs/modding.md.
use crate::asset_files::{self, Files};
use crate::{mod_names, mod_versions};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "options";
/// More would not fit a menu.
const MOST: usize = 16;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    pub name: String,
}

/// The first choice is the one used until the player changes it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModOption {
    pub id: String,
    pub name: String,
    pub choices: Vec<Choice>,
}

/// The choice for each option, by their IDs. An unknown one counts as the first: the mod may have changed.
pub type Chosen = BTreeMap<String, String>;

impl ModOption {
    /// Place of the choice in use.
    pub fn place(&self, chosen: &Chosen) -> usize {
        let id = chosen.get(&self.id);
        self.choices.iter().position(|choice| Some(&choice.id) == id).unwrap_or(0)
    }
}

pub fn check(options: &[ModOption]) -> Result<(), String> {
    let ids = |what: &str, found: Vec<(&String, &String)>| {
        let mut seen = BTreeSet::new();
        for (id, name) in &found {
            mod_versions::check_id(id).map_err(|error| format!("{what}: {id:?}: {error}"))?;
            if name.trim().is_empty() || name.chars().count() > 40 {
                return Err(format!("{what}: {id:?} needs a name of 1 to 40 characters"));
            }
            if !seen.insert(*id) {
                return Err(format!("{what}: {id:?} is there twice"));
            }
        }
        if found.len() > MOST { Err(format!("{what}: there can be {MOST}")) } else { Ok(()) }
    };
    ids("options", options.iter().map(|option| (&option.id, &option.name)).collect())?;
    for option in options {
        ids(&format!("choices of the option {}", option.id), option.choices.iter().map(|choice| (&choice.id, &choice.name)).collect())?;
        if option.choices.len() < 2 {
            return Err(format!("the option {} needs at least two choices", option.id));
        }
    }
    Ok(())
}

/// The folder of the mod, then those of the choices in use, in the order of the description. A
/// choice without a folder changes nothing.
pub fn folders(folder: &Path, options: &[ModOption], chosen: &Chosen) -> Vec<PathBuf> {
    let choice = |option: &ModOption| folder.join(FOLDER).join(&option.id).join(&option.choices[option.place(chosen)].id);
    std::iter::once(folder.to_path_buf()).chain(options.iter().map(choice).filter(|folder| folder.is_dir())).collect()
}

/// Every set of choices worth a check: the first ones, then each other choice alone.
pub fn variants(options: &[ModOption]) -> Vec<Chosen> {
    let others = options.iter().flat_map(|option| option.choices[1..].iter().map(|choice| Chosen::from([(option.id.clone(), choice.id.clone())])));
    std::iter::once(Chosen::new()).chain(others).collect()
}

/// For messages about one set of choices.
pub fn explain(chosen: &Chosen) -> String {
    chosen.iter().map(|(option, choice)| format!("{option} = {choice}")).collect::<Vec<_>>().join(", ")
}

/// Names of the files that the mod can change with any choice.
pub fn names(folder: &Path) -> Vec<String> {
    let mut names = asset_files::names_in(folder);
    for choice in subfolders(&folder.join(FOLDER)).iter().flat_map(|option| subfolders(option)) {
        names.extend(asset_files::names_in(&choice));
    }
    names
}

fn subfolders(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path());
    entries.filter(|path| path.is_dir() && !name_of(path).starts_with('.')).collect()
}
fn name_of(folder: &Path) -> String {
    folder.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// The files of the mod with the given choices.
pub fn read(folder: &Path, options: &[ModOption], chosen: &Chosen) -> Result<Files, Vec<String>> {
    // A misspelled folder would otherwise be ignored in silence.
    let mut errors = Vec::new();
    for place in subfolders(&folder.join(FOLDER)) {
        let name = name_of(&place);
        match options.iter().find(|option| option.id == name) {
            None => errors.push(format!("{FOLDER}/{name}: {} has no option {name:?}", crate::mods::MANIFEST)),
            Some(option) => errors.extend(subfolders(&place).iter().map(|choice| name_of(choice)).filter(|name| !option.choices.iter().any(|choice| choice.id == *name)).map(|choice| format!("{FOLDER}/{name}/{choice}: the option has no choice {choice:?}"))),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut result = Files::new();
    for (at, place) in folders(folder, options, chosen).into_iter().enumerate() {
        let files = asset_files::read_folder(&place)?;
        if at == 0 {
            result = files;
            continue;
        }
        // A song comes whole from one place: its notes do not mix with another recording.
        let songs: BTreeSet<String> = files.keys().filter_map(|name| mod_names::song(name)).map(String::from).collect();
        result.retain(|name, _| !mod_names::song(name).is_some_and(|song| songs.contains(song)));
        for (name, bytes) in files {
            let bytes = match result.get(&name) {
                Some(below) if name.ends_with(".json") => together(below, &bytes).unwrap_or(bytes),
                _ => bytes,
            };
            result.insert(name, bytes);
        }
    }
    Ok(result)
}

fn together(below: &[u8], above: &[u8]) -> Option<Vec<u8>> {
    let mut value: Value = serde_json::from_slice(below).ok()?;
    overlay(&mut value, serde_json::from_slice(above).ok()?);
    Some(value.to_string().into_bytes())
}

/// Put the fields of `above` over those of `below`, one by one.
pub fn overlay(below: &mut Value, above: Value) {
    match (below, above) {
        (Value::Object(below), Value::Object(above)) => {
            for (key, value) in above {
                match below.get_mut(&key) {
                    Some(old) => overlay(old, value),
                    None => {
                        below.insert(key, value);
                    }
                }
            }
        }
        (below, above) => *below = above,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::fs;

    pub(crate) const LEVEL: &str = "\n[[options]]\nid = \"level\"\nname = \"Level\"\nchoices = [{ id = \"easy\", name = \"Easy\" }, { id = \"hard\", name = \"Hard\" }]\n";

    fn level() -> Vec<ModOption> {
        #[derive(Deserialize)]
        struct All {
            options: Vec<ModOption>,
        }
        toml::from_str::<All>(LEVEL).unwrap().options
    }

    #[test]
    fn a_choice_goes_on_top_of_the_mod() {
        let folder = tempfile::tempdir().unwrap();
        let put = |name: &str, text: &str| {
            let path = folder.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        put("data/items.json", r#"{"items":{"0001":{"a":1,"b":2}}}"#);
        put("audio/songs/theme.mid", "notes");
        put("options/level/hard/data/items.json", r#"{"items":{"0001":{"b":3},"0002":{"a":4}}}"#);
        put("options/level/hard/audio/songs/theme.wav", "sound");
        let hard = Chosen::from([("level".into(), "hard".into())]);
        let base = read(folder.path(), &level(), &Chosen::new()).unwrap();
        assert_eq!(base.keys().collect::<Vec<_>>(), ["audio/songs/theme.mid", "data/items.json"]);
        let files = read(folder.path(), &level(), &hard).unwrap();
        assert_eq!(files.keys().collect::<Vec<_>>(), ["audio/songs/theme.wav", "data/items.json"]);
        let items: Value = serde_json::from_slice(&files["data/items.json"]).unwrap();
        assert_eq!(items, serde_json::json!({ "items": { "0001": { "a": 1, "b": 3 }, "0002": { "a": 4 } } }));
        // A choice that is gone counts as the first.
        assert_eq!(read(folder.path(), &level(), &Chosen::from([("level".into(), "gone".into())])).unwrap(), base);
        put("options/level/hrad/data/items.json", "{}");
        put("options/colour/x.json", "{}");
        assert_eq!(read(folder.path(), &level(), &hard).unwrap_err().len(), 2);
    }

    #[test]
    fn options_need_ids_names_and_choices() {
        assert_eq!((check(&level()), variants(&level()).len()), (Ok(()), 2));
        let mut twice = level();
        twice.extend(level());
        assert!(check(&twice).unwrap_err().contains("is there twice"));
        let mut one = level();
        one[0].choices.pop();
        assert!(check(&one).unwrap_err().contains("at least two choices"));
        one[0].name = " ".into();
        assert!(check(&one).unwrap_err().contains("needs a name"));
    }

    #[test]
    fn a_choice_replaces_a_portable_song_override_as_one_unit() {
        let folder = tempfile::tempdir().unwrap();
        let put = |name: &str, text: &str| {
            let path = folder.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        put("audio/overrides/base/songs/theme.wav", "base");
        put("audio/overrides/base/songs/theme_intro.wav", "intro");
        put("audio/overrides/other/songs/theme.wav", "other");
        put("options/level/hard/audio/overrides/base/songs/theme.mid", "replacement");
        let hard = Chosen::from([("level".into(), "hard".into())]);
        let files = read(folder.path(), &level(), &hard).unwrap();
        assert_eq!(files.keys().collect::<Vec<_>>(), ["audio/overrides/base/songs/theme.mid", "audio/overrides/other/songs/theme.wav"]);
    }
}
