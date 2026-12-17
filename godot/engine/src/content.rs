//! Names of jobs, items and people, read from the asset files that `recomp assets export` writes.
//! They only make saves and screens readable: a save refers to everything by number.

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Default)]
pub struct Content {
    pub jobs: BTreeMap<u16, String>,
    pub items: BTreeMap<u16, String>,
    pub missions: BTreeMap<u16, String>,
    pub common_names: BTreeMap<u16, String>,
    pub story_names: BTreeMap<u16, String>,
    /// Race of a job, such as `human`.
    pub races: BTreeMap<u16, String>,
    /// Rows of the ability list of each race.
    pub abilities: BTreeMap<String, BTreeMap<u16, String>>,
}

fn table(folder: &Path, file: &str, part: &str) -> Result<serde_json::Map<String, Value>, String> {
    let path = folder.join(file);
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut value: Value = serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    match value.get_mut(part).map(Value::take) {
        Some(Value::Object(entries)) => Ok(entries),
        _ => Err(format!("{}: no \"{part}\"", path.display())),
    }
}

fn texts(entries: serde_json::Map<String, Value>, field: Option<&str>) -> BTreeMap<u16, String> {
    entries
        .into_iter()
        .filter_map(|(key, value)| {
            let text = field.map_or(Some(&value), |f| value.get(f))?.as_str()?;
            Some((key.parse().ok()?, text.to_owned()))
        })
        .collect()
}

impl Content {
    /// Reads an export. `locale` is a folder of `text`, such as `en`.
    pub fn read(folder: &Path, locale: &str) -> Result<Self, String> {
        let strings = |name: &str| {
            table(folder, &format!("text/{locale}/strings/{name}.json"), "entries").map(|t| texts(t, None))
        };
        let lists = table(folder, "data/ability_lists.json", "lists")?;
        Ok(Self {
            jobs: texts(table(folder, "data/jobs.json", "jobs")?, Some("name")),
            items: texts(table(folder, "data/items.json", "items")?, Some("name")),
            missions: texts(table(folder, "data/missions.json", "missions")?, Some("name")),
            common_names: strings("first_names")?,
            story_names: strings("story_names")?,
            races: texts(table(folder, "data/ability_lists.json", "jobs")?, Some("race")),
            abilities: lists
                .into_iter()
                .filter_map(|(race, rows)| match rows {
                    Value::Object(rows) => Some((race, texts(rows, Some("ability")))),
                    _ => None,
                })
                .collect(),
        })
    }
}
