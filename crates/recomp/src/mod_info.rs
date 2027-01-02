//! What a mod says about itself compared with what it contains: the mod API level
//! and the areas of the game it changes. Rules for authors: docs/modding.md.
use crate::{asset_files, mod_names, mod_options};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// What mods can use in this program. It rises with every addition to the asset files or to
/// `mod.toml`; docs/modding.md lists what each level brought.
pub const MOD_API: i64 = AUTHORED_ABILITY_API;
pub const AUTHORED_ABILITY_API: i64 = 21;
pub const AUTHORED_RACE_API: i64 = 20;
pub const AUTHORED_SPRITE_API: i64 = 19;
pub const AUTHORED_PARTY_IMAGE_API: i64 = 18;
pub const AUTHORED_PORTRAIT_API: i64 = 17;
pub const AUTHORED_RECRUIT_LOADOUT_API: i64 = 16;
pub const WIDE_CHARACTER_NAMES_API: i64 = 15;
pub const LARGE_CHARACTER_CATALOG_API: i64 = 14;
pub const EXTENDED_CHARACTER_POOL_API: i64 = 13;
pub const LOGICAL_CHARACTER_API: i64 = 12;
pub const EXPANDED_CHARACTER_API: i64 = 11;
pub const AUTHORED_SPEAKER_API: i64 = 10;
pub const AUTHORED_RECRUIT_API: i64 = 9;
pub const FIFTY_CLAN_API: i64 = 8;
pub const CLAN_CAPACITY_API: i64 = 7;
/// Mods written for a lower level no longer work. It only rises when an old format is dropped.
pub const OLDEST_MOD_API: i64 = 1;

/// Cross-mod identity rules that a mod API namespace must define.
///
/// This is an inventory for API authors, not a replacement for category-specific
/// collision handling. Generic dependency resolution stays shared; only a new
/// namespace may need an entry here and category-specific rules.
pub struct ApiNamespace {
    pub id: &'static str,
    pub introduced_api: i64,
    pub declaration: &'static str,
    pub scope: &'static str,
    pub identity: &'static str,
    pub collision: &'static str,
    pub save: &'static str,
}

pub const API_NAMESPACES: &[ApiNamespace] = &[
    ApiNamespace { id: "mod", introduced_api: 1, declaration: "mod.toml id", scope: "global active set", identity: "mod id", collision: "duplicate active ids refused", save: "profiles and mod history" },
    ApiNamespace { id: "new-item", introduced_api: 2, declaration: "data/new_items.json key", scope: "global item number", identity: "number", collision: "fixed ID; independent claims collide", save: "cartridge item number; ownership unknown in legacy saves" },
    ApiNamespace { id: "new-character", introduced_api: 6, declaration: "data/new_characters.json entry", scope: "global story character number", identity: "mod id + stable key", collision: "fixed ID; overrides require the owner", save: "separate profile and byte-bound ownership journal" },
    ApiNamespace { id: "authored-speaker", introduced_api: AUTHORED_SPEAKER_API, declaration: "data/events/*.json say unit = mod-id:key", scope: "selected event command", identity: "referenced character owner and stable key", collision: "existing event merge rules; character definition must be selected and scoped to dependencies", save: "event command and character remain pack-dependent" },
    ApiNamespace { id: "authored-recruit", introduced_api: AUTHORED_RECRUIT_API, declaration: "data/recruits.json character = mod-id:key", scope: "candidate list and row", identity: "referenced character owner and stable key", collision: "existing candidate merge rules; definition must be selected and scoped to dependencies", save: "existing character ownership journal" },
    ApiNamespace { id: "authored-recruit-loadout", introduced_api: AUTHORED_RECRUIT_LOADOUT_API, declaration: "data/recruits.json equipment and abilities for character = mod-id:key", scope: "candidate list and row", identity: "selected candidate and referenced character", collision: "existing candidate merge and dependency rules", save: "ordinary equipment and learned ability fields" },
    ApiNamespace { id: "authored-portrait", introduced_api: AUTHORED_PORTRAIT_API, declaration: "graphics/new_portraits/<mod-id>/<key>.png and qualified character portrait fields", scope: "mod-local portrait", identity: "owner mod ID and key", collision: "owner folder and selected dependencies", save: "resolved from the active pack's character definition" },
    ApiNamespace { id: "authored-party-image", introduced_api: AUTHORED_PARTY_IMAGE_API, declaration: "graphics/party_images/<mod-id>/<key>.png and qualified character party_image fields", scope: "mod-local Party image", identity: "owner mod ID and key", collision: "owner folder and selected dependencies", save: "resolved from the active pack's character definition" },
    ApiNamespace { id: "authored-sprite", introduced_api: AUTHORED_SPRITE_API, declaration: "graphics/new_sprites/<mod-id>/<key>.png and .json, and qualified character sprite fields", scope: "mod-local animation sheets", identity: "owner mod ID and key", collision: "owner folder and selected dependencies", save: "resolved from the active pack's character definition" },
    ApiNamespace { id: "authored-race", introduced_api: AUTHORED_RACE_API, declaration: "data/new_races.json races and race_edits", scope: "selected EUR race profile", identity: "added slots 0024–0025 and mod ID plus stable key; stock edits target rows", collision: "independent slot claims collide; overrides preserve the original owner and template bank", save: "separate campaign binding for added race IDs; stock-only edits add no IDs" },
    ApiNamespace { id: "authored-job", introduced_api: AUTHORED_RACE_API, declaration: "data/new_races.json jobs and qualified job references", scope: "selected EUR race profile", identity: "slots 0116–0127 and mod ID plus stable key", collision: "independent slot claims collide; references require the owner and overrides preserve the race", save: "separate campaign binding includes job owners, slots and races" },
    ApiNamespace { id: "authored-ability", introduced_api: AUTHORED_ABILITY_API, declaration: "data/new_races.json abilities and ability_links", scope: "selected EUR added race profile", identity: "actions 0512–0527, reactions 0528–0543, supports 0544–0559, combos 0560–0592, and mod ID plus stable key", collision: "independent claims collide; links require the owner and a lesson of the same kind", save: "added-race campaign binding includes ability owners, slots and lesson links" },
    ApiNamespace { id: "clan-capacity", introduced_api: CLAN_CAPACITY_API, declaration: "mod.toml clan_capacity = 50 (API 8)", scope: "active profile", identity: "roster capacity", collision: "identical requests share one layout; mixed capacities are rejected", save: "separate save family and per-slot layout marker" },
    ApiNamespace { id: "song", introduced_api: 1, declaration: "named audio/songs file", scope: "mod-local name", identity: "qualified mod id + name", collision: "local names merge; runtime number may allocate", save: "unverified; pack-dependent" },
    ApiNamespace { id: "sample", introduced_api: 1, declaration: "named audio/samples file", scope: "mod-local name", identity: "qualified mod id + name", collision: "local names merge; runtime number may allocate", save: "unverified; pack-dependent" },
    ApiNamespace { id: "effect", introduced_api: 1, declaration: "named data/effects.json entry", scope: "mod-local name", identity: "qualified mod id + name", collision: "local names merge; runtime number may allocate", save: "unverified; pack-dependent" },
    ApiNamespace { id: "instrument", introduced_api: 1, declaration: "data/instruments.json set entry", scope: "instrument set", identity: "set + number/name", collision: "fixed sound-set claims collide; allocations follow published rules", save: "unverified for remaining references" },
    ApiNamespace { id: "dialogue-line", introduced_api: 1, declaration: "text/<locale>/dialogue/bank_NN.json entry", scope: "bank, shared across locales", identity: "bank + line", collision: "fixed ID; independent claims collide", save: "unverified" },
    ApiNamespace { id: "sprite-frame", introduced_api: 1, declaration: "graphics/sprites/NNNN.png frame", scope: "sprite sheet/grid", identity: "sheet + frame", collision: "fixed frame; independent claims collide", save: "unverified; state pack-dependent" },
    ApiNamespace { id: "animation-action", introduced_api: 1, declaration: "data/animations/NNNN.json action", scope: "sprite action table", identity: "sprite + action", collision: "existing merge rules", save: "unverified" },
    ApiNamespace { id: "battle-unit", introduced_api: 1, declaration: "data/battles.json battle unit", scope: "one battle", identity: "battle + unit number", collision: "fixed unit; independent claims collide", save: "battle/snapshot state; cartridge persistence unverified" },
    ApiNamespace { id: "new-language", introduced_api: 3, declaration: "text/<code>/language.json", scope: "global locale code", identity: "locale code", collision: "locale code; changing selected set can change number", save: "numeric locale selection" },
    ApiNamespace { id: "font-slot", introduced_api: 1, declaration: "font data/graphics slot", scope: "font", identity: "font slot", collision: "existing merge rules", save: "unverified" },
    ApiNamespace { id: "rumor", introduced_api: 2, declaration: "data/rumors.json record", scope: "global rumor table", identity: "record/body/title scope", collision: "fixed/free slot claims; API 5 explicit title claims", save: "read event persisted; ownership not protected" },
    ApiNamespace { id: "event-task", introduced_api: 1, declaration: "event command label/task", scope: "one event", identity: "event + label/task", collision: "local to event", save: "running event state needs audit" },
    ApiNamespace { id: "hd-texture-square", introduced_api: 3, declaration: "hd/ picture path", scope: "original 8x8 color square/palette", identity: "game picture + tile + palette", collision: "later mod wins matching square", save: "pack-dependent" },
];

pub fn api_namespaces() -> &'static [ApiNamespace] {
    API_NAMESPACES
}

pub fn api_namespace(id: &str) -> Option<&'static ApiNamespace> {
    API_NAMESPACES.iter().find(|namespace| namespace.id == id)
}

/// Files and folders that came after level 1, with the level that brought them.
const LATER_FILES: [(&str, i64); 15] = [
    ("data/equipment.json", 2),
    ("data/job_requirements.json", 2),
    ("data/mission_items.json", 2),
    ("data/new_game.json", 2),
    ("data/new_items.json", 2),
    ("data/progress.json", 2),
    ("data/random_items.json", 2),
    ("data/recruits.json", 2),
    ("data/rules.json", 2),
    ("data/rumors.json", 2),
    ("data/world_map.json", 2),
    ("graphics/world_map/", 2),
    ("hd/", 3),
    ("wide/", 3),
    (crate::new_characters::FILE, 6),
];

/// The files of a language that a mod adds, `text/<code>/` of a code that is not one of the five.
const NEW_LANGUAGES: (&str, i64) = ("text/<new language>/", 3);

/// A file that needs a higher level than the mod declares, for its author.
pub fn later_file<'a>(api: i64, mut files: impl Iterator<Item = &'a String>) -> Option<(&'static str, i64)> {
    let needs = |name: &String| {
        let found = LATER_FILES.into_iter().find(|(file, _)| file == name || file.ends_with('/') && name.starts_with(file));
        found.or_else(|| asset_files::of_new_language(name).then_some(NEW_LANGUAGES)).filter(|(_, level)| *level > api)
    };
    files.find_map(needs)
}

/// Why a mod written for this level cannot be used here.
pub fn api_problem(api: i64) -> Option<String> {
    if api > MOD_API {
        Some(format!("it needs mod API {api}, but this game has {MOD_API}; update the game"))
    } else if api < OLDEST_MOD_API {
        Some(format!("it was made for mod API {api}, but this game supports {OLDEST_MOD_API} to {MOD_API}; it needs an update"))
    } else {
        None
    }
}

/// Areas a mod can name in `changes`, and the files that belong to each.
const AREAS: [(&str, &[&str]); 26] = [
    ("abilities", &["data/abilities.json", "data/ability_lists.json", "data/effects.json"]),
    ("battles", &["data/battles.json"]),
    ("characters", &["data/characters.json", crate::new_characters::FILE]),
    ("clans", &["data/clans.json"]),
    ("events", &["data/events/", "data/scenes.json"]),
    ("font", &["data/font.json", "graphics/font/"]),
    ("hd_pictures", &["hd/", "wide/"]),
    ("interface", &["data/interface_icons.json", "graphics/"]),
    ("items", &["data/items.json", "data/new_items.json", "data/mission_items.json", "data/random_items.json", "data/item_icons.json", "graphics/item_icons/"]),
    ("jobs", &["data/jobs.json", "data/equipment.json", "data/job_requirements.json", "graphics/job_labels/"]),
    ("laws", &["data/laws.json"]),
    ("maps", &["data/maps.json", "data/map_palettes.json", "data/map_animations.json", "graphics/maps/"]),
    ("missions", &["data/missions.json"]),
    ("music", &["audio/songs/"]),
    ("portraits", &["data/portraits.json", "graphics/portraits/", crate::asset_files::NEW_PORTRAITS_FOLDER, crate::asset_files::PARTY_IMAGES_FOLDER]),
    ("progress", &["data/progress.json", "data/new_game.json"]),
    ("races", &[crate::mods::RACE_PROBE_FILE]),
    ("recruits", &["data/recruits.json"]),
    ("rules", &["data/rules.json"]),
    ("rumors", &["data/rumors.json"]),
    ("sounds", &["audio/samples/", "data/instruments.json"]),
    ("sprites", &["data/sprites.json", "data/animations/", "graphics/sprites/", "graphics/menu_units/", crate::asset_files::NEW_SPRITES_FOLDER]),
    ("status", &["data/status_rules.json", "graphics/status_signs/"]),
    ("texts", &["text/"]),
    ("unit_colors", &["data/palettes.json"]),
    ("world_map", &["data/world_map.json", "graphics/world_map/"]),
];

fn area(name: &str) -> Option<&'static str> {
    if let Some(area) = mod_names::audio_override_area(name) { return Some(area); }
    // The longest match: the interface has every picture that nobody else names.
    let length = |prefixes: &[&str]| prefixes.iter().filter(|prefix| name.starts_with(**prefix)).map(|prefix| prefix.len()).max();
    AREAS.iter().filter_map(|(area, prefixes)| Some((length(prefixes)?, *area))).max().map(|(_, area)| area)
}

pub fn areas<'a>(files: impl Iterator<Item = &'a String>) -> BTreeSet<&'static str> {
    files.filter_map(|name| area(name)).collect()
}

/// A misspelled area would hide a conflict.
pub fn check_areas(changes: &[String]) -> Result<(), String> {
    match changes.iter().find(|name| !AREAS.iter().any(|(area, _)| area == name)) {
        Some(name) => {
            let known: Vec<_> = AREAS.iter().map(|(area, _)| *area).collect();
            Err(format!("changes: {name:?} is not an area; choose from {}", known.join(", ")))
        }
        None => Ok(()),
    }
}

/// Larger shared files count as one value, so that opening the menu stays quick.
const MAX_COMPARED_BYTES: u64 = 1024 * 1024;
/// Longer values, such as texts, are cut in a list.
const MAX_VALUE: usize = 40;

/// A value that two mods set differently.
#[derive(Clone, Debug, PartialEq)]
pub struct Shared {
    /// File, then the names that lead to the value.
    pub place: String,
    /// What each mod sets, when it can be read.
    pub values: Option<(String, String)>,
}
impl std::fmt::Display for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.values {
            Some((a, b)) => write!(f, "{}: {a} / {b}", self.place),
            None => f.write_str(&self.place),
        }
    }
}

/// The values that each pair of mods sets differently, by their places in the list. Each mod is
/// its folder and those of the player's choices, the later on top. The original data is not looked
/// at, so an untouched value in a whole exported file can count too.
pub fn shared_values(mods: &[Vec<PathBuf>]) -> BTreeMap<(usize, usize), Vec<Shared>> {
    let files = |folders: &Vec<PathBuf>| {
        let mut files: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
        for folder in folders {
            for name in asset_files::names_in(folder) {
                let path = folder.join(&name);
                files.entry(name).or_default().push(path);
            }
        }
        files
    };
    let files: Vec<_> = mods.iter().map(files).collect();
    let mut shared = BTreeMap::new();
    for a in 0..mods.len() {
        for b in a + 1..mods.len() {
            let mut found = Vec::new();
            for (name, first) in files[a].iter().filter(|(name, _)| {
                name.as_str() != crate::mods::RACE_PROBE_FILE && !mod_names::is_own(name)
            }) {
                if let Some(second) = files[b].get(name) {
                    differences(name, first, second, &mut found);
                }
            }
            if !found.is_empty() {
                shared.insert((a, b), found);
            }
        }
    }
    shared
}

fn differences(name: &str, a: &[PathBuf], b: &[PathBuf], found: &mut Vec<Shared>) {
    let whole = || Shared { place: name.into(), values: None };
    let small = |path: &PathBuf| std::fs::metadata(path).is_ok_and(|data| data.len() <= MAX_COMPARED_BYTES);
    if !a.iter().chain(b).all(small) {
        return found.push(whole());
    }
    let last = |paths: &[PathBuf]| paths.last().and_then(|path| std::fs::read(path).ok());
    let (Some(a_bytes), Some(b_bytes)) = (last(a), last(b)) else { return };
    let json = |paths: &[PathBuf]| {
        let mut values = paths.iter().map(|path| serde_json::from_slice::<Value>(&std::fs::read(path).ok()?).ok());
        let mut value = values.next()??;
        for above in values {
            mod_options::overlay(&mut value, above?);
        }
        Some(value)
    };
    match json(a).zip(json(b)) {
        Some((a, b)) => different_values(name, name, &a, &b, found),
        None if a_bytes != b_bytes => found.push(whole()),
        None => {}
    }
}

fn different_values(file: &str, place: &str, a: &Value, b: &Value, found: &mut Vec<Shared>) {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            for (key, a) in a {
                if let Some(b) = b.get(key).filter(|_| !mod_names::is_own_entry(file, place, key)) {
                    different_values(file, &format!("{place} {key}"), a, b, found);
                }
            }
        }
        _ if a != b => {
            let short = |value: &Value| {
                let text = value.to_string();
                if text.chars().count() <= MAX_VALUE { text } else { text.chars().take(MAX_VALUE).chain("...".chars()).collect() }
            };
            found.push(Shared { place: place.into(), values: Some((short(a), short(b))) });
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_come_from_the_files() {
        let files = ["data/abilities.json", "graphics/maps/0001_front.png", "graphics/window_titles/0001.png", "text/en/x.json", "README.md"].map(String::from);
        assert_eq!(areas(files.iter()).into_iter().collect::<Vec<_>>(), ["abilities", "interface", "maps", "texts"]);
        assert!(check_areas(&["abilities".into()]).is_ok());
        assert!(check_areas(&["abilitys".into()]).unwrap_err().contains("\"abilitys\" is not an area"));
        let overrides = ["audio/overrides/base/songs/theme.wav".to_string(), "audio/overrides/base/samples/beep.wav".to_string()];
        assert_eq!(areas(overrides.iter()).into_iter().collect::<Vec<_>>(), ["music", "sounds"]);
    }

    #[test]
    fn another_level_is_explained() {
        assert!(api_problem(MOD_API).is_none());
        assert!(api_problem(MOD_API + 1).unwrap().contains("update the game"));
        assert!(api_problem(OLDEST_MOD_API - 1).is_some());
    }

    #[test]
    fn api_namespace_inventory_is_unique_and_supported() {
        let mut ids = BTreeSet::new();
        for namespace in api_namespaces() {
            assert!(namespace.introduced_api >= OLDEST_MOD_API);
            assert!(namespace.introduced_api <= MOD_API, "{} needs an unsupported API", namespace.id);
            assert!(ids.insert(namespace.id), "duplicate namespace {}", namespace.id);
        }
        assert_eq!(ids, BTreeSet::from([
            "mod", "new-item", "new-character", "clan-capacity", "authored-recruit", "authored-recruit-loadout", "authored-portrait", "authored-party-image", "authored-sprite", "authored-speaker", "song", "sample", "effect", "instrument",
            "dialogue-line", "sprite-frame", "animation-action", "battle-unit",
            "new-language", "font-slot", "rumor", "event-task", "hd-texture-square", "authored-race", "authored-job", "authored-ability",
        ]));
        assert_eq!(api_namespace("new-item").unwrap().introduced_api, 2);
        assert_eq!(api_namespace("rumor").unwrap().introduced_api, 2);
        assert!(api_namespace("unknown").is_none());
    }

    #[test]
    fn only_values_set_by_both_mods_count() {
        let value = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        let a = value(r#"{"schema":"x","items":{"0001":{"price":1,"attack":2},"0002":{"price":3}}}"#);
        let b = value(r#"{"schema":"x","items":{"0001":{"price":9,"defense":2},"0002":{"price":3}}}"#);
        let list = |file: &str, a: &Value, b: &Value| {
            let mut found = Vec::new();
            different_values(file, file, a, b, &mut found);
            found.iter().map(Shared::to_string).collect::<Vec<_>>()
        };
        assert_eq!(list("data/items.json", &a, &b), ["data/items.json items 0001 price: 1 / 9"]);
        // New effects with the same name are two effects.
        let effects = |chance: &str| value(&format!(r#"{{"effects":{{"venom":{{"chance":"{chance}"}},"0063":{{"chance":"{chance}"}}}}}}"#));
        assert_eq!(list("data/effects.json", &effects("hit"), &effects("always")), [r#"data/effects.json effects 0063 chance: "hit" / "always""#]);
    }
}
