//! Descriptions of the JSON files of a mod for editors: which fields there are, and which values.
//! They are learned from the original files, and for the record tables they come from the rules of
//! the build. An editor only advises; `recomp assets check` decides.
use crate::assets::Dataset;
use crate::{asset_files, assets, new_characters};
use gba_core::rom_data::record_assets::{self, Choice};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Hidden, so it is no part of what the mod changes.
const FOLDER: &str = ".vscode";
/// With more different words, a field is free text, such as a name.
const MOST_WORDS: usize = 64;
/// Fields whose text only helps to find an entry, or is text of the game.
const LABELS: [&str; 6] = ["name", "title", "missions", "battles", "used_by", "shows"];

/// What was seen in one place of the originals.
#[derive(Default)]
struct Shape {
    number: bool,
    flag: bool,
    words: BTreeSet<String>,
    list: Option<Box<Shape>>,
    /// Fields with a name of their own.
    fields: BTreeMap<String, Shape>,
    /// What every numbered entry has.
    entries: Option<Box<Shape>>,
    /// The commands of events have their own fields, by `do`.
    commands: BTreeMap<String, Shape>,
}

fn is_number(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit())
}

impl Shape {
    fn learn(&mut self, value: &Value) {
        match value {
            Value::Null => {}
            Value::Bool(_) => self.flag = true,
            Value::Number(_) => self.number = true,
            Value::String(word) => {
                if self.words.len() <= MOST_WORDS {
                    self.words.insert(word.clone());
                }
            }
            Value::Array(list) => {
                let shape = self.list.get_or_insert_default();
                list.iter().for_each(|value| shape.learn(value));
            }
            Value::Object(fields) => {
                if let Some(command) = fields.get("do").and_then(Value::as_str) {
                    let shape = self.commands.entry(command.into()).or_default();
                    fields.iter().filter(|(key, _)| *key != "do").for_each(|(key, value)| shape.fields.entry(key.clone()).or_default().learn(value));
                    return;
                }
                for (key, value) in fields {
                    if is_number(key) {
                        self.entries.get_or_insert_default().learn(value);
                    } else {
                        self.fields.entry(key.clone()).or_default().learn(value);
                    }
                }
            }
        }
    }

    fn schema(&self, name: &str) -> Value {
        if !self.commands.is_empty() {
            return self.command_schema();
        }
        let mut schema = Map::new();
        let mut types = BTreeSet::new();
        if self.flag {
            types.insert("boolean");
        }
        // A word can stand for many numbers, and new content has names.
        if self.number || !self.words.is_empty() {
            types.extend(["number", "string"]);
        }
        if let Some(list) = &self.list {
            types.insert("array");
            schema.insert("items".into(), list.schema(name));
        }
        if !self.fields.is_empty() || self.entries.is_some() {
            types.insert("object");
            schema.extend(self.object(&[]));
        }
        if !types.is_empty() {
            schema.insert("type".into(), json!(types));
        }
        if !self.words.is_empty() && self.words.len() <= MOST_WORDS && !LABELS.contains(&name) {
            schema.insert("examples".into(), json!(self.words));
        }
        schema.into()
    }

    /// The parts of a schema that tell the fields.
    fn object(&self, more: &[(&str, Value)]) -> Map<String, Value> {
        let mut result = Map::new();
        let mut fields: Map<String, Value> = self.fields.iter().map(|(key, shape)| (key.clone(), shape.schema(key))).collect();
        fields.extend(more.iter().map(|(key, value)| (key.to_string(), value.clone())));
        result.insert("properties".into(), fields.into());
        if let Some(entries) = &self.entries {
            result.insert("patternProperties".into(), json!({ "^[0-9]+$": entries.schema("") }));
        }
        result
    }

    fn command_schema(&self) -> Value {
        let one = |(command, shape): (&String, &Shape)| {
            let mut schema = shape.object(&[("do", json!({ "const": command }))]);
            schema.insert("required".into(), json!(["do"]));
            Value::from(schema)
        };
        let mut all: Vec<Value> = self.commands.iter().map(one).collect();
        // Labels between the commands, and commands that no original event uses.
        let known: Vec<_> = self.commands.keys().collect();
        all.push(self.object(&[("do", json!({ "type": "string", "not": { "enum": known } }))]).into());
        json!({ "type": "object", "anyOf": all })
    }
}

fn record_schema(fields: impl IntoIterator<Item = (&'static str, Choice)>) -> Value {
    let mut properties = Map::new();
    for (name, choice) in fields {
        let mut any = Vec::new();
        if choice.flag {
            any.push(json!({ "type": "boolean" }));
        }
        if let Some((low, high, step)) = choice.numbers {
            any.push(json!({ "type": "integer", "minimum": low, "maximum": high, "multipleOf": step }));
        }
        if !choice.codes.is_empty() {
            any.push(json!({ "enum": choice.codes }));
        }
        if !choice.words.is_empty() {
            any.push(json!({ "enum": choice.words }));
        }
        if choice.other_words {
            any.push(json!({ "type": "string" }));
        }
        properties.insert(name.into(), if any.len() == 1 { any.remove(0) } else { json!({ "anyOf": any }) });
    }
    json!({ "type": "object", "properties": properties, "additionalProperties": false })
}

/// The exact rules of one record table.
fn table_schema(id: &str, fields: Vec<(&'static str, Choice)>) -> Value {
    let entry = record_schema(fields);
    let key = if id == "effects" { "^[a-z0-9_-]+$" } else { "^[0-9]{4}$" };
    json!({ "type": "object", "patternProperties": { key: entry }, "additionalProperties": false })
}

fn new_character_schema(source: &[u8]) -> Value {
    let key = json!({ "type": "string", "pattern": "^[a-z0-9][a-z0-9_-]{0,63}$" });
    let choices = record_assets::CHARACTERS.choices(source).into_iter()
        .filter(|(name, _)| !matches!(*name, "name" | "name_entry"));
    let mut fields = record_schema(choices);
    let portrait = fields["properties"]["portrait"].take();
    fields["properties"]["portrait"] = json!({"anyOf": [portrait, {
        "type": "string",
        "pattern": "^[a-z0-9][a-z0-9_-]{0,63}:[a-z0-9][a-z0-9_-]{0,63}$"
    }]});
    fields["properties"]["party_image"] = json!({
        "type": "string",
        "pattern": "^[a-z0-9][a-z0-9_-]{0,63}:[a-z0-9][a-z0-9_-]{0,63}$"
    });
    for field in new_characters::SPRITE_FIELDS {
        let stock = fields["properties"][field].take();
        fields["properties"][field] = json!({"anyOf": [stock, {
            "type": "string",
            "pattern": "^[a-z0-9][a-z0-9_-]{0,63}:[a-z0-9][a-z0-9_-]{0,63}$"
        }]});
    }
    json!({
        "type": "object",
        "properties": {
            "schema": { "const": new_characters::SCHEMA },
            "characters": {
                "type": "object",
                "propertyNames": { "pattern": "^(009[5-9]|0[1-9][0-9]{2}|[1-9][0-9]{3}|100[0-8][0-9]|1009[0-3])$" },
                "additionalProperties": {
                    "type": "object",
                    "properties": {
                        "key": key,
                        "owner": key,
                        "template": { "type": "integer", "minimum": 2, "maximum": new_characters::FIRST - 1 },
                        "name": { "type": "string", "minLength": 1 },
                        "fields": fields,
                    },
                    "required": ["key", "template", "name"],
                    "additionalProperties": false
                }
            }
        }
    })
}

fn new_race_schema(jobs: &[u8]) -> Value {
    use gba_core::rom_data::{conditional_descriptor_banks, items, metadata28, metadata52, race_assets};
    let integer = |min, max| json!({"type": "integer", "minimum": min, "maximum": max});
    let stock_race = integer(1, 5);
    let max_lesson = *conditional_descriptor_banks::BANK_COUNTS[..5].iter().max().unwrap() - 1;
    let stock_jobs: Vec<_> = jobs.chunks_exact(metadata52::RECORD_BYTES).enumerate()
        .filter(|(_, row)| (1..=5).contains(&row[4]) && row[5] == 0 && row[6] == 1)
        .map(|(id, _)| id)
        .collect();
    let rows = |values: Value| json!({
        "type": "object", "propertyNames": {"pattern": "^[0-9]{4}$"}, "additionalProperties": values
    });
    let mut race_fields = json!({
        "ability_ap": rows(json!({"type": "integer", "minimum": 0, "maximum": 1270, "multipleOf": 10})),
        "ability_assignments": rows(json!({
            "type": "object",
            "properties": {"race": stock_race, "row": integer(1, max_lesson)},
            "required": ["race", "row"],
            "additionalProperties": false
        }))
    });
    let definition = |slots: Vec<String>, properties: &Value, required: &[&str]| json!({
        "type": "object",
        "propertyNames": {"enum": slots},
        "additionalProperties": {
            "type": "object",
            "required": ["key", "data"],
            "additionalProperties": false,
            "properties": {
                "key": {"$ref": "#/definitions/key"},
                "owner": {"anyOf": [{"$ref": "#/definitions/key"}, {"type": "null"}]},
                "data": {"type": "object", "properties": properties, "required": required, "additionalProperties": false}
            }
        }
    });
    let slot_keys = |range: std::ops::RangeInclusive<usize>| range.map(|id| format!("{id:04}")).collect();
    let race_edits = definition(slot_keys(1..=5), &race_fields, &[]);
    let qualified = json!({"$ref": "#/definitions/qualified"});
    race_fields["ability_links"] = rows(qualified.clone());
    race_fields["template"] = stock_race;
    let race_fields = definition(
        slot_keys(usize::from(race_assets::FIRST_ADDED_RACE)..=usize::from(race_assets::LAST_ADDED_RACE)),
        &race_fields,
        &["template"],
    );
    let templates: Vec<_> = crate::mods::ACTION_TEMPLATES.iter()
        .map(|template| json!({"const": template.id, "title": template.name}))
        .collect();
    let mut ability_fields = definition(
        slot_keys(usize::from(metadata28::FIRST_AUTHORED_ABILITY_ID)..=usize::from(crate::mods::LAST_AUTHORED_ABILITY_ID)),
        &json!({
            "kind": {"enum": ["action", "reaction", "support", "combo"]},
            "template": {"type": "integer"},
            "name": {"type": "string", "minLength": 1},
            "mp_cost": {"anyOf": [integer(0, 99), {"type": "null"}]},
            "power": {"anyOf": [integer(0, 255), {"type": "null"}]}
        }),
        &["template", "name"],
    );
    let reactions = crate::mods::STOCK_REACTION_IDS;
    let combos = crate::mods::STOCK_COMBO_IDS;
    ability_fields["additionalProperties"]["properties"]["data"]["oneOf"] = json!([
        {
            "required": ["mp_cost"],
            "properties": {
                "kind": {"const": "action"},
                "template": {"oneOf": templates},
                "mp_cost": integer(0, 99)
            }
        },
        {
            "required": ["kind"],
            "properties": {
                "kind": {"const": "reaction"},
                "template": integer(usize::from(*reactions.start()), usize::from(*reactions.end())),
                "mp_cost": {"type": "null"},
                "power": {"type": "null"}
            }
        },
        {
            "required": ["kind"],
            "properties": {
                "kind": {"const": "support"},
                "template": {"enum": crate::mods::STOCK_SUPPORT_IDS},
                "mp_cost": {"type": "null"},
                "power": {"type": "null"}
            }
        },
        {
            "required": ["kind"],
            "properties": {
                "kind": {"const": "combo"},
                "template": integer(usize::from(*combos.start()), usize::from(*combos.end())),
                "mp_cost": {"type": "null"},
                "power": {"type": "null"}
            }
        }
    ]);
    let optional = |field: Value| json!({"anyOf": [field, {"type": "null"}]});
    let job_fields = definition(slot_keys(metadata52::RECORD_COUNT..=127), &json!({
        "race": qualified,
        "template": {"enum": stock_jobs},
        "name": optional(json!({"type": "string", "minLength": 1, "pattern": "^[^{}\\u0000-\\u001f\\u007f]+$"})),
        "first_ability": optional(integer(1, max_lesson)),
        "last_ability": optional(integer(1, max_lesson)),
        "sprite": optional(qualified.clone()),
        "alternate_sprite": optional(qualified.clone()),
        "portrait": optional(qualified.clone()),
        "party_image": optional(qualified.clone()),
        "requires": {
            "type": "object", "maxProperties": 2,
            "propertyNames": qualified,
            "additionalProperties": integer(1, 255)
        }
    }), &["race", "template"]);
    let mut loadout = json!({
        "job": qualified,
        "equipment": {"type": "array", "minItems": 5, "maxItems": 5, "items": integer(0, items::RECORD_COUNT - 1)},
        "abilities": {"type": "array", "uniqueItems": true, "items": integer(1, max_lesson)}
    });
    loadout["level"] = integer(1, 99);
    let starter = json!({"type": "object", "properties": loadout, "required": ["job", "level"], "additionalProperties": false});
    loadout.as_object_mut().unwrap().remove("level");
    loadout["list"] = json!({"type": "string", "minLength": 1, "examples": ["basic_jobs", "human"]});
    loadout["candidate"] = json!({"type": "integer", "minimum": 1});
    let recruit = json!({
        "type": "object", "properties": loadout, "required": ["job", "list", "candidate"], "additionalProperties": false
    });
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "FFTARecomp EUR races and classes",
        "type": "object",
        "required": ["schema"],
        "additionalProperties": false,
        "definitions": {
            "key": {"type": "string", "pattern": "^[a-z0-9][a-z0-9_-]{0,63}$"},
            "qualified": {"type": "string", "pattern": "^[a-z0-9][a-z0-9_-]{0,63}:[a-z0-9][a-z0-9_-]{0,63}$"}
        },
        "properties": {
            "schema": {"const": crate::mods::RACE_SCHEMA},
            "races": race_fields,
            "abilities": ability_fields,
            "race_edits": race_edits,
            "jobs": job_fields,
            "starter": optional(starter),
            "recruit": optional(recruit)
        },
        "anyOf": [
            {"required": ["abilities"], "properties": {"abilities": {"minProperties": 1}}},
            {"required": ["races"], "properties": {"races": {"minProperties": 1}}},
            {"required": ["race_edits"], "properties": {"race_edits": {"minProperties": 1}}},
            {"required": ["jobs"], "properties": {"jobs": {"minProperties": 1}}},
            {"required": ["starter"], "properties": {"starter": {"type": "object"}}},
            {"required": ["recruit"], "properties": {"recruit": {"type": "object"}}}
        ]
    })
}

/// Files with the same form share one description.
fn group(name: &str) -> Option<(String, String)> {
    let stem = name.strip_suffix(".json")?;
    for folder in ["data/events", "data/animations", "text"] {
        if stem.starts_with(&format!("{folder}/")) {
            return Some((folder.rsplit('/').next().unwrap().into(), format!("**/{folder}/**/*.json")));
        }
    }
    let short = stem.strip_prefix("data/").filter(|short| !short.contains('/'))?;
    Some((short.into(), format!("**/{name}")))
}

/// Write the descriptions into the folder of a mod, with the settings that make VS Code use them.
/// Returns the folder they are in.
pub fn write(dataset: &Dataset, folder: &Path) -> Result<PathBuf, String> {
    if !folder.is_dir() {
        return Err(format!("{} is not a folder", folder.display()));
    }
    let mut shapes: BTreeMap<String, (String, Shape)> = BTreeMap::new();
    let mut language = None;
    for name in asset_files::names(dataset)? {
        let Some((short, files)) = group(&name) else { continue };
        // Every language has the same form, so one is enough.
        if let Some(of) = name.strip_prefix("text/").and_then(|rest| rest.split('/').next()) {
            if language.get_or_insert_with(|| of.to_string()) != of {
                continue;
            }
        }
        let (bytes, _) = asset_files::export_file(dataset, &name).map_err(|e| format!("{name}: {e}"))?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|e| format!("{name}: {e}"))?;
        shapes.entry(short).or_insert_with(|| (files, Shape::default())).1.learn(&value);
    }
    let place = folder.join(FOLDER).join("schemas");
    fs::create_dir_all(&place).map_err(|e| format!("Cannot create {}: {e}", place.display()))?;
    let mut associations = Vec::new();
    for (short, (files, shape)) in shapes {
        let is_new_characters = short == "new_characters";
        let mut schema = if is_new_characters { new_character_schema(&dataset.records[3]) } else { shape.schema("") };
        let table = record_assets::TABLES.iter().zip(&dataset.records).find(|(table, _)| table.id == short);
        if let Some((table, source)) = table {
            schema["properties"][&short] = table_schema(&short, table.choices(source));
        }
        schema["$schema"] = json!("http://json-schema.org/draft-07/schema#");
        schema["additionalProperties"] = json!(false);
        schema["required"] = if is_new_characters { json!(["schema", "characters"]) } else { json!(["schema"]) };
        assets::write(&place.join(format!("{short}.json")), schema.to_string().as_bytes())?;
        associations.push(json!({ "fileMatch": [files], "url": format!("./{FOLDER}/schemas/{short}.json") }));
    }
    if assets::hex(&dataset.rom_sha256) == gba_core::ffta_rom::EUROPE_SHA256 {
        let schema = new_race_schema(&dataset.records[0]);
        assets::write(&place.join("new_races.json"), schema.to_string().as_bytes())?;
        associations.push(json!({
            "fileMatch": [format!("**/{}", crate::mods::RACE_PROBE_FILE)],
            "url": format!("./{FOLDER}/schemas/new_races.json")
        }));
    }
    // Settings the author already has are theirs to change.
    let settings = folder.join(FOLDER).join("settings.json");
    if !settings.exists() {
        let text = serde_json::to_string_pretty(&json!({ "json.schemas": associations })).map_err(|e| e.to_string())?;
        assets::write(&settings, text.as_bytes())?;
    }
    Ok(place)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_learned_from_the_files() {
        let mut shape = Shape::default();
        shape.learn(&json!({ "schema": "s", "units": { "0001": { "name": "Cid", "kind": "boss", "level": 3 }, "0002": { "kind": "guest", "hidden": true } } }));
        let schema = shape.schema("");
        let unit = &schema["properties"]["units"]["patternProperties"]["^[0-9]+$"];
        assert_eq!(unit["properties"]["kind"]["examples"], json!(["boss", "guest"]));
        assert_eq!((&unit["properties"]["hidden"]["type"], &unit["properties"]["name"]["examples"]), (&json!(["boolean"]), &Value::Null));
    }

    #[test]
    fn each_command_has_its_own_fields() {
        let mut shape = Shape::default();
        shape.learn(&json!([{ "label": "1" }, { "do": "wait", "time": 3 }, { "do": "say", "text": 1 }]));
        let commands = &shape.schema("")["items"]["anyOf"];
        assert_eq!(commands[0]["properties"].as_object().unwrap().keys().collect::<Vec<_>>(), ["do", "text"]);
        assert_eq!((commands.as_array().unwrap().len(), commands[2]["properties"]["label"].is_object()), (3, true));
    }

    #[test]
    fn exact_rules_come_from_the_table() {
        let choice = Choice { numbers: Some((0, 800, 200)), words: vec!["random".into()], ..Default::default() };
        let schema = table_schema("missions", vec![("reward", choice)]);
        let reward = &schema["patternProperties"]["^[0-9]{4}$"]["properties"]["reward"]["anyOf"];
        assert_eq!((&reward[0]["multipleOf"], &reward[1]["enum"][0]), (&json!(200), &json!("random")));
        assert_eq!(group("data/events/0001.json").unwrap(), ("events".into(), "**/data/events/**/*.json".into()));
        assert!(group("audio/songs/0001.mid").is_none());
    }

    #[test]
    #[ignore = "requires an authenticated EUR dataset"]
    fn exports_race_and_ability_editor_schema() {
        let dataset = std::env::var("FFTA_CHARACTER_DATASET").unwrap();
        let folder = tempfile::tempdir().unwrap();
        super::assets::cmd(&[
            "schemas".into(),
            dataset,
            folder.path().to_str().unwrap().into(),
        ]).unwrap();
        let settings = std::fs::read(folder.path().join(".vscode/settings.json")).unwrap();
        let settings: Value = serde_json::from_slice(&settings).unwrap();
        assert!(settings["json.schemas"].as_array().unwrap().contains(&json!({
            "fileMatch": ["**/data/new_races.json"], "url": "./.vscode/schemas/new_races.json"
        })));
        let bytes = std::fs::read(folder.path().join(".vscode/schemas/new_races.json")).unwrap();
        let schema: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(schema["properties"]["schema"]["const"], crate::mods::RACE_SCHEMA);
        assert_eq!(schema["properties"]["races"]["propertyNames"]["enum"], json!(["0024", "0025"]));
        assert_eq!(schema["properties"]["abilities"]["propertyNames"]["enum"][0], "0512");
        let variants = &schema["properties"]["abilities"]["additionalProperties"]["properties"]["data"]["oneOf"];
        assert_eq!(
            variants[0]["properties"]["template"]["oneOf"],
            json!([
                {"const": 1, "title": "Cure"},
                {"const": 8, "title": "Shell"},
                {"const": 9, "title": "Protect"},
                {"const": 25, "title": "Firaga"}
            ])
        );
        assert_eq!(variants[1]["properties"]["kind"]["const"], "reaction");
        assert_eq!(variants[2]["properties"]["kind"]["const"], "support");
        assert_eq!(variants[2]["properties"]["template"]["enum"], json!(crate::mods::STOCK_SUPPORT_IDS));
        assert_eq!(variants[3]["properties"]["kind"]["const"], "combo");
        assert_eq!(variants[3]["properties"]["template"], json!({
            "type": "integer", "minimum": 1, "maximum": 33
        }));
        assert_eq!(variants[1]["properties"]["template"], json!({
            "type": "integer", "minimum": 1, "maximum": 15
        }));
        assert_eq!(
            schema["properties"]["races"]["additionalProperties"]["properties"]["data"]
                ["properties"]["ability_links"]["additionalProperties"]["$ref"],
            "#/definitions/qualified"
        );

        if let Some(work) = std::env::var_os("FFTA_VALIDATION_WORK") {
            std::fs::write(Path::new(&work).join("new_races-schema.json"), bytes).unwrap();
        }
    }
}
