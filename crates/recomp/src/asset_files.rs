//! The files of an asset folder: names, schemas, export and reading. Format: docs/asset_pack.md.
use crate::{asset_images, asset_sounds};
use crate::assets::{hex, read, write, Dataset};
use gba_core::rom_data::ability_assets::{self, ListEdits};
use gba_core::rom_data::equipment_assets::{self, Equipment};
use gba_core::rom_data::job_requirement_assets::{self, Requirements};
use gba_core::rom_data::new_item_assets::{self, NewItems};
use gba_core::rom_data::law_assets::{self, Laws};
use gba_core::rom_data::new_game_assets::{self, NewGame};
use gba_core::rom_data::rule_assets::{self, Rules};
use gba_core::rom_data::progress_assets::{self, Progress};
use gba_core::rom_data::random_item_assets::{self, RandomItems};
use gba_core::rom_data::recruit_assets::{self, Recruits};
use gba_core::rom_data::world_map_assets::{self, WorldMap};
use gba_core::rom_data::world_map_picture_assets;
use gba_core::rom_data::status_assets::{self, StatusRules};
use gba_core::rom_data::audio_assets::{self, INSTRUMENTS_FILE, SOUNDFONT_FILE};
use gba_core::rom_data::instrument_assets::{self, Instruments};
use gba_core::rom_data::song_assets::Song;
use gba_core::rom_data::battle_assets::{self, Battle, BattleEdits};
use gba_core::rom_data::font_assets::{self, Letter, LetterEdits};
use gba_core::rom_data::interface_assets;
use gba_core::rom_data::visual_effect_assets;
use gba_core::rom_data::icon_assets::{self, Icon, IconEdits, Icons, Pictures, Set};
use gba_core::rom_data::event_assets::{self, Event, Events};
use gba_core::rom_data::item_assets::{self, Item, ItemEdits};
use gba_core::rom_data::map_assets::{self, Map, MapEdits};
use gba_core::rom_data::map_motion_assets::{self, MotionEdits, Motions, MovingLayers};
use gba_core::rom_data::map_picture_assets::{self, Layers, PaletteEdits};
use gba_core::rom_data::palette_assets::{self, Palettes};
use gba_core::rom_data::portrait_assets::{self, Details, Image, Images};
use gba_core::rom_data::record_assets::{self, Edit, RecordEdits, RecordTable};
use gba_core::rom_data::sprite_assets::{self, Actions, Animations, Sheets};
use gba_core::rom_data::new_language_assets::{self, NewLanguage, FIRST_NEW};
use gba_core::rom_data::text_assets::{Edits, Table, LOCALES};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const TEXT_SCHEMA: &str = "ffta-text-1";
/// The code of a language that a mod adds, from `text/<code>/language.json`.
fn language_code(name: &str) -> Option<&str> {
    name.strip_prefix("text/")?.strip_suffix("/language.json")
}
/// True for the files of a language that a mod adds, which have no original.
pub fn of_new_language(name: &str) -> bool {
    name.strip_prefix("text/").and_then(|rest| rest.split_once('/')).is_some_and(|(code, _)| !LOCALES.contains(&code))
}
/// The code of `text/<code>/language.png`.
fn language_picture(name: &str) -> Option<&str> {
    name.strip_prefix("text/")?.strip_suffix("/language.png")
}

fn read_language_file(code: &str, bytes: &[u8]) -> Result<NewLanguage, String> {
    let file: new_language_assets::LanguageFile = read_json(bytes)?;
    if file.schema != new_language_assets::SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, new_language_assets::SCHEMA));
    }
    if LOCALES.contains(&code) {
        return Err(format!("{code:?} is a language of the game; give a new language a code of its own"));
    }
    if !(2..=12).contains(&code.len()) || !code.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        return Err("the code of a language has 2 to 12 lowercase letters, digits or -, like pt or pt-br".into());
    }
    if file.name.trim().is_empty() {
        return Err("name is required".into());
    }
    let like = LOCALES.iter().position(|l| *l == file.like).ok_or_else(|| format!("like must be one of {}", LOCALES.join(", ")))?;
    Ok(NewLanguage { code: code.into(), name: file.name, like })
}
const ITEMS_SCHEMA: &str = "ffta-items-1";
const ITEMS_FILE: &str = "data/items.json";
const LISTS_FILE: &str = "data/ability_lists.json";
const STATUS_RULES_FILE: &str = "data/status_rules.json";
const LAWS_FILE: &str = "data/laws.json";
const PROGRESS_FILE: &str = "data/progress.json";
const NEW_ITEMS_FILE: &str = "data/new_items.json";
const NEW_GAME_FILE: &str = "data/new_game.json";
const EQUIPMENT_FILE: &str = "data/equipment.json";
const REQUIREMENTS_FILE: &str = "data/job_requirements.json";
const RULES_FILE: &str = "data/rules.json";
const RECRUITS_FILE: &str = "data/recruits.json";
const RANDOM_ITEMS_FILE: &str = "data/random_items.json";
const WORLD_MAP_FILE: &str = "data/world_map.json";
const BATTLES_FILE: &str = "data/battles.json";
const MAPS_FILE: &str = "data/maps.json";
const MAP_PALETTES_FILE: &str = "data/map_palettes.json";
const MAP_MOTIONS_FILE: &str = "data/map_animations.json";
const MAPS_FOLDER: &str = "graphics/maps";
const PALETTES_FILE: &str = "data/palettes.json";
const PORTRAITS_FILE: &str = "data/portraits.json";
const PORTRAITS_FOLDER: &str = "graphics/portraits";
pub const NEW_PORTRAITS_FOLDER: &str = "graphics/new_portraits/";
pub const PARTY_IMAGES_FOLDER: &str = "graphics/party_images/";
pub const NEW_SPRITES_FOLDER: &str = "graphics/new_sprites/";
const SPRITES_FILE: &str = "data/sprites.json";
const SPRITES_FOLDER: &str = "graphics/sprites";
const FONT_FILE: &str = "data/font.json";
const FONT_FOLDER: &str = "graphics/font";
const INDEX_SCHEMA: &str = "ffta-assets-1";
const INDEX_FILE: &str = "assets.json";
/// Files for people, accepted in the main folder of a mod and not read, beside any .md.
const NOTES: [&str; 5] = ["README.txt", "LICENSE", "LICENSE.txt", "COPYING", "preview.png"];
/// Folders of a mod's repository for its author, not read.
const AUTHOR_FOLDERS: [&str; 3] = ["docs", "tools", "source"];
const MAX_EDIT_FILE_BYTES: u64 = 16 * 1024 * 1024;
/// Recordings hold minutes of sound.
const MAX_SOUND_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextFile {
    schema: String,
    locale: String,
    table: String,
    /// Label of an archive; the build does not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    /// Four-digit entry number to markup.
    entries: BTreeMap<String, String>,
}

#[derive(Serialize)]
struct VisualEffectsFile<'a> {
    schema: &'static str,
    effects: BTreeMap<&'static str, &'a visual_effect_assets::Effect>,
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
#[serde(deny_unknown_fields)]
struct InstrumentsFile {
    schema: String,
    instruments: Instruments,
}

#[derive(Serialize)]
struct PortraitsFile {
    schema: String,
    #[serde(flatten)]
    details: Details,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IconsFile {
    schema: String,
    /// Four-digit number.
    icons: BTreeMap<String, Icon>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FontFile {
    schema: String,
    /// Four-digit number.
    letters: BTreeMap<String, Letter>,
}

#[derive(Serialize)]
struct SpritesFile {
    schema: String,
    #[serde(flatten)]
    details: sprite_assets::Details,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnimationsFile {
    schema: String,
    /// Two-digit number.
    actions: Actions,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EventFile {
    schema: String,
    event: Event,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BattlesFile<Unit> {
    schema: String,
    /// Four-digit battle number.
    battles: BTreeMap<String, Battle<Unit>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MapsFile {
    schema: String,
    /// Four-digit number.
    maps: BTreeMap<String, Map>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MapPalettesFile {
    schema: String,
    /// Four-digit map number, then palette number.
    palettes: BTreeMap<String, Palettes>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MapMotionsFile {
    schema: String,
    /// Four-digit map number, then letter.
    maps: BTreeMap<String, Motions>,
}

#[derive(Serialize)]
struct ListsFile {
    schema: String,
    #[serde(flatten)]
    edits: ListEdits,
}

#[derive(Serialize)]
struct StatusRulesFile {
    schema: String,
    #[serde(flatten)]
    rules: StatusRules,
}

#[derive(Serialize)]
struct LawsFile {
    schema: String,
    #[serde(flatten)]
    laws: Laws,
}

/// A file whose sections are the fields of a type.
#[derive(Serialize)]
struct SectionsFile<T> {
    schema: String,
    #[serde(flatten)]
    sections: T,
}

/// What an edit folder asks to change.
#[derive(Debug, Default, PartialEq)]
pub struct FolderEdits {
    pub clan_capacity: Option<u32>,
    pub text: Edits,
    pub items: ItemEdits,
    pub new_items: NewItems,
    pub new_characters: crate::new_characters::Definitions,
    pub ability_lists: ListEdits,
    pub status_rules: StatusRules,
    pub laws: Laws,
    pub progress: Progress,
    pub new_game: NewGame,
    pub rules: Rules,
    pub equipment: Equipment,
    pub requirements: Requirements,
    pub recruits: Recruits,
    pub random_items: RandomItems,
    pub world_map: WorldMap,
    pub world_images: world_map_picture_assets::Images,
    pub battles: BattleEdits,
    pub maps: MapEdits,
    pub map_layers: Layers,
    pub map_palettes: PaletteEdits,
    pub map_motions: MotionEdits,
    pub map_moving: MovingLayers,
    pub palettes: Palettes,
    pub portraits: Details,
    pub portrait_images: Images,
    pub new_portraits: BTreeMap<String, Image>,
    pub party_images: BTreeMap<String, Image>,
    pub new_sprite_images: BTreeMap<String, Image>,
    pub new_sprite_sheets: BTreeMap<String, sprite_assets::Sheet>,
    /// By file, such as `data/item_icons.json`.
    pub icons: BTreeMap<&'static str, IconEdits>,
    /// By folder, such as `graphics/job_labels/en`.
    pub icon_pictures: BTreeMap<String, Pictures>,
    /// By file name.
    pub interface: BTreeMap<String, Image>,
    /// By file name. They can only be the originals.
    pub visual_effects: Files,
    pub font: LetterEdits,
    pub font_sheets: font_assets::Sheets,
    pub sprites: sprite_assets::Details,
    pub sprite_sheets: Sheets,
    pub animations: Animations,
    pub events: Events,
    pub audio: audio_assets::Edits,
    /// By table ID: jobs, abilities, missions, characters.
    pub records: BTreeMap<&'static str, RecordEdits>,
    /// Languages after the five of the game, in the order of their codes. Their text is at `FIRST_NEW` and after.
    pub languages: Vec<NewLanguage>,
    /// Flag and name of each new language in the chooser, by code.
    pub language_pictures: BTreeMap<String, Image>,
}

/// Content of each file, by its name inside the folder, always with `/`.
pub type Files = BTreeMap<String, Vec<u8>>;

#[derive(Serialize)]
struct Index {
    schema: &'static str,
    base_rom_sha256: String,
    dataset_sha256: String,
    tables: BTreeMap<String, usize>,
}

fn json(value: &impl Serialize) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn text_name(locale: &str, table: &str) -> String {
    format!("text/{locale}/{table}.json")
}
fn record_name(table: &RecordTable) -> String {
    format!("data/{}.json", table.id)
}

/// Every file of an export, except the index.
pub fn names(dataset: &Dataset) -> Result<Vec<String>, String> {
    let mut names = vec![ITEMS_FILE.into(), NEW_ITEMS_FILE.into(), LISTS_FILE.into(), STATUS_RULES_FILE.into(), LAWS_FILE.into(), PROGRESS_FILE.into(), NEW_GAME_FILE.into(), RULES_FILE.into(), EQUIPMENT_FILE.into(), REQUIREMENTS_FILE.into(), RECRUITS_FILE.into(), RANDOM_ITEMS_FILE.into(), WORLD_MAP_FILE.into(), BATTLES_FILE.into(), MAPS_FILE.into(), MAP_PALETTES_FILE.into(), MAP_MOTIONS_FILE.into(), PALETTES_FILE.into(), PORTRAITS_FILE.into(), SPRITES_FILE.into(), FONT_FILE.into(), INSTRUMENTS_FILE.into(), SOUNDFONT_FILE.into(), visual_effect_assets::FILE.into()];
    names.push(crate::new_characters::FILE.into());
    names.extend(icon_assets::SETS.iter().filter_map(|set| Some(set.details?.0.into())));
    names.extend(LOCALES.iter().flat_map(|l| Table::all().into_iter().map(|t| text_name(l, &t.name()))));
    names.extend(record_assets::TABLES.iter().map(|table| record_name(table)));
    names.extend((0..portrait_assets::COUNT).map(portrait_assets::image_name));
    names.extend(dataset.icons.iter().flat_map(|icons| icons.set.ids.clone().map(|id| icons.file(id))));
    names.extend(dataset.interface()?.files());
    names.extend(world_map_picture_assets::files());
    names.extend(visual_effect_assets::sheets());
    names.extend((0..font_assets::SHEETS).map(font_assets::sheet_name));
    names.extend((0..dataset.map_pictures()?.count() * 2).map(map_picture_assets::layer_name));
    names.extend(dataset.map_pictures()?.moving_layers()?.into_iter().map(map_motion_assets::picture_name));
    names.extend(dataset.sprites()?.sheets().map(sprite_assets::sheet_name));
    names.extend(dataset.sprites()?.animated().map(sprite_assets::animation_name));
    names.extend(dataset.events()?.ids().map(event_assets::file_name));
    names.extend((0..dataset.audio()?.sample_count()).map(audio_assets::sample_name));
    names.extend(dataset.audio()?.song_ids().into_iter().map(audio_assets::notes_name));
    Ok(names)
}

/// One file with its original content, and how many entries it has.
pub fn export_file(dataset: &Dataset, name: &str) -> Result<(Vec<u8>, usize), String> {
    if let Some((table, source)) =
        record_assets::TABLES.iter().zip(&dataset.records).find(|(table, _)| record_name(table) == name)
    {
        return export_records(dataset, table, source);
    }
    if let Some(id) = portrait_number(name) {
        let image = dataset.portraits.export_image(id).ok_or("no such portrait")?;
        return Ok((asset_images::encode(&image)?, 1));
    }
    if let Some((_, folder, id)) = icon_place(name) {
        let picture = icons_of(dataset, &folder).zip(id).and_then(|(icons, id)| icons.export_picture(id));
        return Ok((asset_images::encode(&picture.ok_or("no such picture")?)?, 1));
    }
    if name.starts_with(interface_assets::FOLDER) {
        let sheet = dataset.interface()?.export(name).ok_or("no such sheet")?;
        return Ok((asset_images::encode(&sheet)?, 1));
    }
    if name.starts_with(world_map_picture_assets::FOLDER) {
        let picture = dataset.world_pictures()?.export(name).ok_or("no such picture")?;
        return Ok((asset_images::encode(&picture)?, 1));
    }
    if name.starts_with(visual_effect_assets::FOLDER) {
        let sheet = dataset.visual_effects()?.image(name).ok_or("no such effect")?;
        return Ok((asset_images::encode(sheet)?, 1));
    }
    if let Some((set, schema)) = icon_details(name) {
        let icons = icons_of(dataset, set.folder).ok_or("no such file")?.export_details();
        let icons: BTreeMap<_, _> = icons.into_iter().map(|(id, icon)| (format!("{id:04}"), icon)).collect();
        let count = icons.len();
        return Ok((json(&IconsFile { schema: schema.into(), icons })?, count));
    }
    if let Some(id) = font_number(name) {
        let sheet = dataset.font()?.export_sheet(id).ok_or("no such sheet")?;
        return Ok((asset_images::encode(&sheet)?, 1));
    }
    if let Some(id) = map_picture_assets::layer_number(name) {
        return Ok((asset_images::encode(&dataset.map_pictures()?.export_layer(id)?)?, 1));
    }
    if let Some(place) = map_motion_assets::picture_place(name) {
        return Ok((asset_images::encode(&dataset.map_pictures()?.export_moving(place)?)?, 1));
    }
    if let Some(id) = song_number(name) {
        let song = dataset.audio()?.export_song(id).ok_or("no such song")?;
        return Ok((song.to_midi(), 1));
    }
    if let Some(id) = sample_number(name) {
        let sound = dataset.audio()?.export_sample(id).ok_or("no such sample")?;
        return Ok((asset_sounds::encode(&sound), 1));
    }
    if let Some(id) = sheet_number(name) {
        let sheet = dataset.sprites()?.export_sheet(id).ok_or("this sprite has no sheet")?;
        return Ok((asset_images::encode(&sheet)?, 1));
    }
    if let Some(id) = animation_number(name) {
        let actions = dataset.sprites()?.export_animations(id)?;
        return Ok((animations_text(&actions)?, actions.len()));
    }
    if let Some(id) = event_number(name) {
        let event = dataset.events()?.export(id)?;
        return Ok((event_text(&event)?, event.commands.map_or(1, |commands| commands.len())));
    }
    match name {
        visual_effect_assets::FILE => {
            let effects = dataset.visual_effects()?.effects();
            let count = effects.len();
            Ok((json(&VisualEffectsFile { schema: visual_effect_assets::SCHEMA, effects })?, count))
        }
        ITEMS_FILE => {
            let items = (1..dataset.items.records.len())
                .map(|id| {
                    let item = item_assets::export(&dataset.items.records[id], dataset.item_name(id)?.0)
                        .map_err(|e| format!("item {id:04}: {e}"))?;
                    Ok((format!("{id:04}"), item))
                })
                .collect::<Result<BTreeMap<_, _>, String>>()?;
            let count = items.len();
            Ok((json(&ItemsFile { schema: ITEMS_SCHEMA.into(), items })?, count))
        }
        LISTS_FILE => {
            let edits = dataset.ability_lists.export()?;
            let count = edits.lists.values().map(|rows| rows.len()).sum::<usize>() + edits.jobs.len() + edits.item_sets.len();
            Ok((json(&ListsFile { schema: ability_assets::SCHEMA.into(), edits })?, count))
        }
        STATUS_RULES_FILE => {
            let rules = status_assets::export(&dataset.status_rules()?);
            let count = rules.actions.len() + rules.reactions.len();
            Ok((json(&StatusRulesFile { schema: status_assets::SCHEMA.into(), rules })?, count))
        }
        LAWS_FILE => {
            let laws = dataset.export_laws()?;
            let count = laws.laws.len() + laws.calendar.len();
            Ok((json(&LawsFile { schema: law_assets::SCHEMA.into(), laws })?, count))
        }
        PROGRESS_FILE => {
            let progress = dataset.export_progress()?;
            let count = progress.clan_levels.len() + progress.skill_gifts.len() + progress.titles.len() + progress.towns.len() + progress.monster_foods.len();
            Ok((json(&SectionsFile { schema: progress_assets::SCHEMA.into(), sections: progress })?, count))
        }
        NEW_GAME_FILE => {
            let start = new_game_assets::export();
            let count = start.items.len() + 1;
            Ok((json(&SectionsFile { schema: new_game_assets::SCHEMA.into(), sections: start })?, count))
        }
        // The original has none.
        NEW_ITEMS_FILE => Ok((json(&SectionsFile { schema: new_item_assets::SCHEMA.into(), sections: NewItems::default() })?, 0)),
        crate::new_characters::FILE => Ok((json(&SectionsFile {
            schema: crate::new_characters::SCHEMA.into(), sections: crate::new_characters::File::default(),
        })?, 0)),
        REQUIREMENTS_FILE => {
            let file = dataset.export_requirements()?;
            let count = file.jobs.len();
            Ok((json(&SectionsFile { schema: job_requirement_assets::SCHEMA.into(), sections: file })?, count))
        }
        EQUIPMENT_FILE => {
            let file = SectionsFile { schema: equipment_assets::SCHEMA.into(), sections: dataset.export_equipment()? };
            Ok((json(&file)?, equipment_assets::LAST_SET))
        }
        RULES_FILE => {
            let file = SectionsFile { schema: rule_assets::SCHEMA.into(), sections: rule_assets::export() };
            Ok((json(&file)?, rule_assets::COUNT))
        }
        RANDOM_ITEMS_FILE => {
            let items = dataset.random_items()?.export();
            let count = items.lists.values().map(|list| list.len()).sum();
            Ok((json(&SectionsFile { schema: random_item_assets::SCHEMA.into(), sections: items })?, count))
        }
        WORLD_MAP_FILE => {
            let map = dataset.export_world_map()?;
            let count = map.regions.len();
            Ok((json(&SectionsFile { schema: world_map_assets::SCHEMA.into(), sections: map })?, count))
        }
        RECRUITS_FILE => {
            let recruits = dataset.export_recruits()?;
            let count = recruits.lists.values().map(|list| list.len()).sum();
            Ok((json(&SectionsFile { schema: recruit_assets::SCHEMA.into(), sections: recruits })?, count))
        }
        BATTLES_FILE => {
            let battles = dataset.battles.export(&dataset.ability_lists)?;
            let count = battles.values().map(|battle| battle.units.len()).sum();
            Ok((json(&BattlesFile { schema: battle_assets::SCHEMA.into(), battles })?, count))
        }
        MAPS_FILE => {
            let maps = dataset.maps()?.export()?;
            let count = maps.len();
            Ok((json(&MapsFile { schema: map_assets::SCHEMA.into(), maps })?, count))
        }
        MAP_MOTIONS_FILE => {
            let maps = dataset.map_pictures()?.export_motions()?;
            let count = maps.values().map(BTreeMap::len).sum();
            Ok((map_motions_text(&maps), count))
        }
        MAP_PALETTES_FILE => {
            let palettes = dataset.map_pictures()?.export_palettes()?;
            let count = palettes.values().map(BTreeMap::len).sum();
            Ok((json(&MapPalettesFile { schema: map_picture_assets::PALETTE_SCHEMA.into(), palettes })?, count))
        }
        INSTRUMENTS_FILE => {
            let instruments = dataset.audio()?.export_instruments()?;
            let count = instruments.values().map(BTreeMap::len).sum();
            Ok((json(&InstrumentsFile { schema: instrument_assets::SCHEMA.into(), instruments })?, count))
        }
        SOUNDFONT_FILE => Ok((dataset.audio()?.soundfont()?, 1)),
        PALETTES_FILE => {
            let palettes = palette_assets::export(&dataset.palettes)?;
            let count = palettes.len();
            Ok((json(&PalettesFile { schema: palette_assets::SCHEMA.into(), palettes })?, count))
        }
        PORTRAITS_FILE => {
            let details = dataset.portraits.export_details();
            let count = details.palettes.len();
            Ok((json(&PortraitsFile { schema: portrait_assets::SCHEMA.into(), details })?, count))
        }
        SPRITES_FILE => {
            let details = dataset.sprites()?.export_details();
            let count = details.sprites.len();
            Ok((json(&SpritesFile { schema: sprite_assets::SCHEMA.into(), details })?, count))
        }
        FONT_FILE => {
            let letters = dataset.font()?.export_letters();
            let letters: BTreeMap<_, _> = letters.into_iter().map(|(id, letter)| (format!("{id:04}"), letter)).collect();
            let count = letters.len();
            Ok((json(&FontFile { schema: font_assets::SCHEMA.into(), letters })?, count))
        }
        _ => {
            let (language, table) = text_place(name).ok_or_else(|| format!("{name}: no such file"))?;
            let sources = dataset.sources();
            let entries = (0..sources.entry_count(table, language))
                .map(|entry| Ok((format!("{entry:04}"), sources.markup(table, language, entry)?)))
                .collect::<Result<BTreeMap<_, _>, String>>()?;
            let (schema, locale) = (TEXT_SCHEMA.into(), LOCALES[language].into());
            let count = entries.len();
            Ok((json(&TextFile { schema, locale, table: table.name(), title: table.title().map(Into::into), entries })?, count))
        }
    }
}

/// Written by hand to keep each step of an animation on its line.
fn animations_text(actions: &Actions) -> Result<Vec<u8>, String> {
    let text = |value: &Value| serde_json::to_string(value).map_err(|e| e.to_string());
    let mut lines = Vec::new();
    for (number, action) in actions {
        let Value::Object(fields) = serde_json::to_value(action).map_err(|e| e.to_string())? else { continue };
        let fields = ["shows", "same_as", "front", "front_2", "front_3", "back", "back_2", "back_3"].iter().filter_map(|key| Some((key, fields.get(*key)?)));
        let fields = fields
            .map(|(key, value)| match value {
                Value::Array(steps) => {
                    let order = ["frame", "sheet", "at", "flip", "layer", "turn", "hide", "signal", "time"];
                    let line = |step: &Value| {
                        let fields = order.iter().filter_map(|key| Some((key, step.get(*key)?)));
                        let fields = fields.map(|(key, value)| Ok(format!("\"{key}\": {}", text(value)?))).collect::<Result<Vec<_>, String>>()?;
                        Ok(format!("        {{{}}}", fields.join(", ")))
                    };
                    let steps = steps.iter().map(line).collect::<Result<Vec<_>, String>>()?;
                    Ok(format!("      \"{key}\": [\n{}\n      ]", steps.join(",\n")))
                }
                value => Ok(format!("      \"{key}\": {}", text(value)?)),
            })
            .collect::<Result<Vec<_>, String>>()?;
        lines.push(format!("    \"{number}\": {{\n{}\n    }}", fields.join(",\n")));
    }
    let schema = sprite_assets::ANIMATIONS_SCHEMA;
    Ok(format!("{{\n  \"schema\": \"{schema}\",\n  \"actions\": {{\n{}\n  }}\n}}\n", lines.join(",\n")).into_bytes())
}

/// Written by hand to keep each animation on its line.
fn map_motions_text(maps: &BTreeMap<String, Motions>) -> Vec<u8> {
    let maps = maps.iter().map(|(map, motions)| {
        let motions = motions.iter().map(|(letter, steps)| {
            let steps = steps.iter().map(|step| format!("{{\"picture\": {}, \"time\": {}}}", step.picture, step.time));
            format!("      \"{letter}\": [{}]", steps.collect::<Vec<_>>().join(", "))
        });
        format!("    \"{map}\": {{\n{}\n    }}", motions.collect::<Vec<_>>().join(",\n"))
    });
    let maps = maps.collect::<Vec<_>>().join(",\n");
    format!("{{\n  \"schema\": \"{}\",\n  \"maps\": {{\n{maps}\n  }}\n}}\n", map_motion_assets::SCHEMA).into_bytes()
}

/// Written by hand to keep each command of an event on its line.
fn event_text(event: &Event) -> Result<Vec<u8>, String> {
    let text = |value: &Value| serde_json::to_string(value).map_err(|e| e.to_string());
    let mut fields = Vec::new();
    for (key, value) in [("missions", &event.missions), ("texts", &event.texts), ("same_as", &event.same_as)] {
        if let Some(value) = value {
            fields.push(format!("    \"{key}\": {}", text(&value.as_str().into())?));
        }
    }
    if let Some(commands) = &event.commands {
        let line = |command: &serde_json::Map<String, Value>| {
            let fields = event_assets::field_order(command).into_iter().map(|key| Ok(format!("\"{key}\": {}", text(&command[key])?)));
            Ok(format!("      {{{}}}", fields.collect::<Result<Vec<_>, String>>()?.join(", ")))
        };
        let lines = commands.iter().map(line).collect::<Result<Vec<_>, String>>()?;
        fields.push(format!("    \"commands\": [\n{}\n    ]", lines.join(",\n")));
    }
    let schema = event_assets::SCHEMA;
    Ok(format!("{{\n  \"schema\": \"{schema}\",\n  \"event\": {{\n{}\n  }}\n}}\n", fields.join(",\n")).into_bytes())
}

/// Language and table of a text file name.
fn text_place(name: &str) -> Option<(usize, Table)> {
    let (locale, table) = name.strip_prefix("text/")?.strip_suffix(".json")?.split_once('/')?;
    Some((LOCALES.iter().position(|l| *l == locale)?, Table::from_name(table)?))
}

/// Number in the name of a picture or sound, such as `graphics/portraits/0007.png`.
fn file_number(name: &str, folder: &str, file: fn(usize) -> String) -> Option<usize> {
    let id = name.strip_prefix(folder)?.strip_prefix('/')?.split_once('.')?.0.parse().ok()?;
    (file(id) == name).then_some(id)
}
fn portrait_number(name: &str) -> Option<usize> {
    file_number(name, PORTRAITS_FOLDER, portrait_assets::image_name)
}
pub fn new_portrait_reference(name: &str) -> Result<String, String> {
    named_image_reference(name, NEW_PORTRAITS_FOLDER)
}

pub fn named_image_reference(name: &str, folder: &str) -> Result<String, String> {
    named_reference(name, folder, ".png")
}

fn named_reference(name: &str, folder: &str, suffix: &str) -> Result<String, String> {
    let (owner, key) = name.strip_prefix(folder)
        .and_then(|path| path.strip_suffix(suffix))
        .and_then(|path| path.split_once('/'))
        .ok_or_else(|| format!("Expected {folder}<mod-id>/<key>{suffix}"))?;
    crate::mod_versions::check_id(owner)?;
    crate::mod_versions::check_id(key)?;
    Ok(format!("{owner}:{key}"))
}

pub fn read_new_sprite(edits: &mut FolderEdits, name: &str, bytes: &[u8], inherited: bool) -> Result<(), String> {
    if name.ends_with(".json") {
        let reference = named_reference(name, NEW_SPRITES_FOLDER, ".json")?;
        if !inherited || !edits.new_sprite_sheets.contains_key(&reference) {
            let sheet = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
            edits.new_sprite_sheets.insert(reference, sheet);
        }
    } else {
        let reference = named_image_reference(name, NEW_SPRITES_FOLDER)?;
        if !inherited || !edits.new_sprite_images.contains_key(&reference) {
            edits.new_sprite_images.insert(reference, asset_images::decode_indexed(bytes)?);
        }
    }
    Ok(())
}
fn sheet_number(name: &str) -> Option<usize> {
    file_number(name, SPRITES_FOLDER, sprite_assets::sheet_name)
}
fn animation_number(name: &str) -> Option<usize> {
    file_number(name, sprite_assets::ANIMATIONS_FOLDER, sprite_assets::animation_name)
}
fn event_number(name: &str) -> Option<usize> {
    file_number(name, event_assets::FOLDER, event_assets::file_name)
}
fn sample_number(name: &str) -> Option<usize> {
    file_number(name, audio_assets::SAMPLES_FOLDER, audio_assets::sample_name)
}
/// Number of a song whose notes a file holds.
pub fn song_number(name: &str) -> Option<usize> {
    file_number(name, audio_assets::SONGS_FOLDER, audio_assets::notes_name)
}
fn font_number(name: &str) -> Option<usize> {
    file_number(name, FONT_FOLDER, font_assets::sheet_name)
}
fn is_map_picture(name: &str) -> bool {
    map_picture_assets::layer_number(name).is_some() || map_motion_assets::picture_place(name).is_some()
}
/// Whether a picture may have more rows than the original one.
pub fn can_grow(name: &str) -> bool {
    sheet_number(name).is_some()
}
/// Width and height of the parts that different mods may draw in one picture, such as the letters of a
/// font sheet. Other pictures belong to one mod as a whole.
pub fn shared_parts(dataset: &Dataset, name: &str) -> Result<Option<(usize, usize)>, String> {
    if let Some(id) = sheet_number(name) {
        return Ok(dataset.sprites()?.frame_size(id));
    }
    if name.starts_with(interface_assets::FOLDER) {
        return Ok(Some((interface_assets::SQUARE, interface_assets::SQUARE)));
    }
    if name.starts_with(world_map_picture_assets::FOLDER) {
        return Ok(Some((world_map_picture_assets::SQUARE, world_map_picture_assets::SQUARE)));
    }
    let map = || is_map_picture(name).then_some(map_picture_assets::SQUARE);
    Ok(font_number(name).map(|_| font_assets::CELL).or_else(map).map(|side| (side, side)))
}
/// The set, folder and number of a menu picture. No number if the file name is not one.
fn icon_place(name: &str) -> Option<(&'static Set, String, Option<usize>)> {
    let (folder, file) = name.rsplit_once('/')?;
    let set = icon_assets::SETS.into_iter().find(|set| set.folders().iter().any(|other| other == folder))?;
    let digits = file.strip_suffix(".png").filter(|id| id.len() == 4 && id.bytes().all(|b| b.is_ascii_digit()));
    Some((set, folder.into(), digits.and_then(|id| id.parse().ok())))
}
/// The set described by a file, and its schema.
fn icon_details(name: &str) -> Option<(&'static Set, &'static str)> {
    icon_assets::SETS.into_iter().find_map(|set| set.details.filter(|(file, _)| *file == name).map(|(_, schema)| (set, schema)))
}
fn icons_of<'a>(dataset: &'a Dataset, folder: &str) -> Option<&'a Icons> {
    dataset.icons.iter().find(|icons| icons.folder == folder)
}

fn export_records(dataset: &Dataset, table: &RecordTable, source: &[u8]) -> Result<(Vec<u8>, usize), String> {
    let mut entries = BTreeMap::new();
    for id in (0..table.count).filter(|id| table.name_entry(source, *id).is_some()) {
        let place = |e| format!("{id:04}: {e}");
        let name = dataset.record_name(table, source, id).map_err(place)?;
        if let Some(fields) = table.export(source, id, &name).map_err(place)? {
            entries.insert(format!("{id:04}"), fields);
        }
    }
    // Written by hand to keep the schema first and the fields in table order.
    let text = format!(
        "{{\n  \"schema\": {},\n  \"{}\": {}\n}}\n",
        serde_json::json!(table.schema),
        table.id,
        String::from_utf8(json(&entries)?).unwrap().trim_end().replace('\n', "\n  ")
    );
    Ok((text.into_bytes(), entries.len()))
}

pub fn export(dataset: &Dataset, folder: &Path) -> Result<usize, String> {
    // An existing folder may hold someone's edits; never write over it.
    if folder.exists() {
        return Err(format!("{} already exists; choose a new folder", folder.display()));
    }
    let mut tables = BTreeMap::new();
    let mut total = 0;
    for name in names(dataset)? {
        let (bytes, count) = export_file(dataset, &name).map_err(|e| format!("{name}: {e}"))?;
        let path = folder.join(&name);
        let parent = path.parent().unwrap();
        fs::create_dir_all(parent).map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
        write(&path, &bytes)?;
        // Pictures count together; texts have the same entries in every language.
        let table = if portrait_number(&name).is_some() {
            PORTRAITS_FOLDER.to_string()
        } else if font_number(&name).is_some() {
            FONT_FOLDER.to_string()
        } else if name.starts_with(interface_assets::FOLDER) {
            interface_assets::FOLDER.to_string()
        } else if name.starts_with(world_map_picture_assets::FOLDER) {
            world_map_picture_assets::FOLDER.to_string()
        } else if is_map_picture(&name) {
            MAPS_FOLDER.to_string()
        } else if sheet_number(&name).is_some() {
            SPRITES_FOLDER.to_string()
        } else if animation_number(&name).is_some() {
            sprite_assets::ANIMATIONS_FOLDER.to_string()
        } else if event_number(&name).is_some() {
            event_assets::FOLDER.to_string()
        } else if sample_number(&name).is_some() {
            audio_assets::SAMPLES_FOLDER.to_string()
        } else if song_number(&name).is_some() {
            audio_assets::SONGS_FOLDER.to_string()
        } else if let Some((set, ..)) = icon_place(&name) {
            set.folder.to_string()
        } else if let Some((_, table)) = text_place(&name) {
            tables.remove(&table.name());
            table.name()
        } else {
            name.trim_end_matches(".json").to_string()
        };
        *tables.entry(table).or_insert(0) += count;
        total += count;
    }
    let index = Index {
        schema: INDEX_SCHEMA,
        base_rom_sha256: hex(&dataset.rom_sha256),
        dataset_sha256: hex(&dataset.sha256),
        tables,
    };
    write(&folder.join(INDEX_FILE), &json(&index)?)?;
    Ok(total)
}

/// Whether a file of a mod is not part of what it changes: its description, notes, the author's
/// own folders, the choices for the player, which `mod_options` adds, and hidden files.
pub fn not_content(name: &str) -> bool {
    let first = name.split('/').next().unwrap_or(name);
    let in_main_folder = first == name;
    name.split('/').any(|part| part.starts_with('.'))
        || !in_main_folder && (AUTHOR_FOLDERS.contains(&first) || first == crate::mod_options::FOLDER)
        || in_main_folder && (name == INDEX_FILE || name == crate::mods::MANIFEST || NOTES.contains(&name) || name.ends_with(".md"))
}

/// Names of the files that an asset folder changes; empty when it cannot be listed.
pub fn names_in(folder: &Path) -> Vec<String> {
    let mut paths = Vec::new();
    let _ = list_files(folder, &mut paths);
    let name = |path: &PathBuf| path.strip_prefix(folder).unwrap_or(path).iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/");
    paths.iter().map(name).filter(|name| !not_content(name)).collect()
}

/// Names of the files in a folder inside a mod, with the folder before them.
pub fn names_below(folder: &Path, inside: &str) -> Vec<String> {
    names_in(&folder.join(inside)).into_iter().map(|name| format!("{inside}/{name}")).collect()
}

/// Content of an asset folder. The index, the mod description and notes are left out.
pub fn read_folder(folder: &Path) -> Result<Files, Vec<String>> {
    let mut paths = Vec::new();
    list_files(folder, &mut paths).map_err(|e| vec![e])?;
    let mut files = Files::new();
    let mut errors = Vec::new();
    for path in paths {
        let relative = path.strip_prefix(folder).unwrap_or(&path);
        let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
        let name = parts.join("/");
        // HD pictures are read by the presenter, not built into the pack.
        if not_content(&name) || name.starts_with("hd/") || name.starts_with("wide/") {
            continue;
        }
        match read_limited(&path) {
            Ok(bytes) => {
                files.insert(name, bytes);
            }
            Err(error) => errors.push(format!("{name}: {error}")),
        }
    }
    if errors.is_empty() { Ok(files) } else { Err(errors) }
}

/// Understand every file. All of them are optional; unknown ones are errors, so a
/// misspelled name cannot be ignored silently.
pub fn parse(files: &Files) -> Result<FolderEdits, Vec<String>> {
    let mut errors = Vec::new();
    let mut edits = FolderEdits::default();
    for (name, bytes) in files {
        if let Some(code) = language_code(name) {
            match read_language_file(code, bytes) {
                Ok(language) => edits.languages.push(language),
                Err(error) => errors.push(format!("{name}: {error}")),
            }
        }
    }
    if edits.languages.len() > new_language_assets::MOST {
        errors.push(format!("at most {} new languages", new_language_assets::MOST));
    }
    let codes: Vec<String> = edits.languages.iter().map(|language| language.code.clone()).collect();
    for (name, bytes) in files.iter().filter(|(name, _)| language_code(name).is_none()) {
        let result = if let Some(code) = language_picture(name) {
            if codes.iter().any(|c| c == code) {
                asset_images::decode(bytes).map(|picture| {
                    edits.language_pictures.insert(code.into(), picture);
                })
            } else {
                Err(format!("no text/{code}/language.json declares this language"))
            }
        } else if let Some(table) = record_assets::TABLES.iter().find(|t| record_name(t) == *name) {
            read_records_file(table, bytes).map(|records| {
                edits.records.insert(table.id, records);
            })
        } else if name == crate::mods::RACE_PROBE_FILE {
            Err("race definitions require recomp assets check or build with --rom <EUR ROM>".into())
        } else if name == ITEMS_FILE {
            read_items_file(bytes).map(|items| edits.items = items)
        } else if name == LISTS_FILE {
            read_sections(bytes, ability_assets::SCHEMA).map(|lists| edits.ability_lists = lists)
        } else if name == LAWS_FILE {
            read_sections(bytes, law_assets::SCHEMA).map(|laws| edits.laws = laws)
        } else if name == PROGRESS_FILE {
            read_sections(bytes, progress_assets::SCHEMA).map(|progress| edits.progress = progress)
        } else if name == NEW_GAME_FILE {
            read_sections(bytes, new_game_assets::SCHEMA).map(|start| edits.new_game = start)
        } else if name == NEW_ITEMS_FILE {
            read_sections(bytes, new_item_assets::SCHEMA).map(|items| edits.new_items = items)
        } else if name == crate::new_characters::FILE {
            read_new_characters(bytes).map(|characters| edits.new_characters = characters)
        } else if name == REQUIREMENTS_FILE {
            read_sections(bytes, job_requirement_assets::SCHEMA).map(|requirements| edits.requirements = requirements)
        } else if name == EQUIPMENT_FILE {
            read_sections(bytes, equipment_assets::SCHEMA).map(|equipment| edits.equipment = equipment)
        } else if name == RULES_FILE {
            read_sections(bytes, rule_assets::SCHEMA).map(|rules| edits.rules = rules)
        } else if name == RANDOM_ITEMS_FILE {
            read_sections(bytes, random_item_assets::SCHEMA).map(|items| edits.random_items = items)
        } else if name == WORLD_MAP_FILE {
            read_sections(bytes, world_map_assets::SCHEMA).map(|map| edits.world_map = map)
        } else if name == RECRUITS_FILE {
            read_sections(bytes, recruit_assets::SCHEMA).map(|recruits| edits.recruits = recruits)
        } else if name == STATUS_RULES_FILE {
            read_sections(bytes, status_assets::SCHEMA).map(|rules| edits.status_rules = rules)
        } else if name == BATTLES_FILE {
            read_battles_file(bytes).map(|battles| edits.battles = battles)
        } else if name == MAPS_FILE {
            read_maps_file(bytes).map(|maps| edits.maps = maps)
        } else if name == MAP_PALETTES_FILE {
            read_map_palettes_file(bytes).map(|palettes| edits.map_palettes = palettes)
        } else if name == MAP_MOTIONS_FILE {
            read_map_motions_file(bytes).map(|motions| edits.map_motions = motions)
        } else if let Some(place) = map_motion_assets::picture_place(name) {
            asset_images::decode(bytes).map(|picture| {
                edits.map_moving.insert(place, picture);
            })
        } else if name.starts_with(MAPS_FOLDER) {
            let id = map_picture_assets::layer_number(name).ok_or("expected a name like 0001_front.png or 0001_back.png, or 0001_back_a2.png for what moves".to_string());
            id.and_then(|id| Ok((id, asset_images::decode(bytes)?))).map(|(id, layer)| {
                edits.map_layers.insert(id, layer);
            })
        } else if name == INSTRUMENTS_FILE {
            read_json(bytes).and_then(|file: InstrumentsFile| {
                if file.schema != instrument_assets::SCHEMA {
                    return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, instrument_assets::SCHEMA));
                }
                edits.audio.instruments = file.instruments;
                Ok(())
            })
        } else if name == SOUNDFONT_FILE {
            // Made for music editors.
            Ok(())
        } else if name == PALETTES_FILE {
            read_palettes_file(bytes).map(|palettes| edits.palettes = palettes)
        } else if name == PORTRAITS_FILE {
            read_sections(bytes, portrait_assets::SCHEMA).map(|details| edits.portraits = details)
        } else if name == SPRITES_FILE {
            read_sections(bytes, sprite_assets::SCHEMA).map(|details| edits.sprites = details)
        } else if name == FONT_FILE {
            read_font_file(bytes).map(|letters| edits.font = letters)
        } else if name.starts_with(FONT_FOLDER) {
            read_picture(font_number(name), "sheet", bytes).map(|(id, sheet)| {
                edits.font_sheets.insert(id, sheet);
            })
        } else if let Some((set, schema)) = icon_details(name) {
            read_icons_file(bytes, schema).map(|icons| {
                edits.icons.insert(set.details.unwrap().0, icons);
            })
        } else if let Some((set, folder, id)) = icon_place(name) {
            read_picture(id, set.what, bytes).map(|(id, picture)| {
                edits.icon_pictures.entry(folder).or_default().insert(id, picture);
            })
        } else if name.starts_with(interface_assets::FOLDER) {
            asset_images::decode(bytes).map(|sheet| {
                edits.interface.insert(name.clone(), sheet);
            })
        } else if name.starts_with(world_map_picture_assets::FOLDER) {
            asset_images::decode(bytes).map(|picture| {
                edits.world_images.insert(name.clone(), picture);
            })
        } else if name == visual_effect_assets::FILE || name.starts_with(visual_effect_assets::FOLDER) {
            edits.visual_effects.insert(name.clone(), bytes.clone());
            Ok(())
        } else if name.starts_with(SPRITES_FOLDER) {
            read_picture(sheet_number(name), "sprite", bytes).map(|(id, sheet)| {
                edits.sprite_sheets.insert(id, sheet);
            })
        } else if name.starts_with(sprite_assets::ANIMATIONS_FOLDER) {
            animation_number(name).ok_or("expected a four-digit sprite number, like 0001.json".into()).and_then(|id| {
                edits.animations.insert(id, read_animations_file(bytes)?);
                Ok(())
            })
        } else if name.starts_with(event_assets::FOLDER) {
            event_number(name).ok_or("expected a four-digit event number, like 0001.json".into()).and_then(|id| {
                edits.events.insert(id, read_event_file(bytes)?);
                Ok(())
            })
        } else if name.starts_with(audio_assets::SAMPLES_FOLDER) {
            sample_number(name).ok_or("expected a four-digit sample number, like 0001.wav, or a name for a new one, like bell.wav".into()).and_then(|id| {
                edits.audio.samples.insert(id, asset_sounds::decode(bytes)?);
                Ok(())
            })
        } else if let Some(id) = song_number(name) {
            Song::from_midi(bytes).map(|song| {
                edits.audio.songs.insert(id, song);
            })
        } else if name.starts_with(audio_assets::SONGS_FOLDER) {
            audio_assets::song_place(name).ok_or("expected a name like 0001.mid, 0001.wav or 0001_intro.wav, or my-theme.wav for a new song".into()).and_then(|(id, intro)| {
                let recording = edits.audio.recordings.entry(id).or_default();
                *(if intro { &mut recording.intro } else { &mut recording.main }) = Some(asset_sounds::decode(bytes)?);
                Ok(())
            })
        } else if name.starts_with(NEW_SPRITES_FOLDER) {
            read_new_sprite(&mut edits, name, bytes, false)
        } else if name.starts_with(NEW_PORTRAITS_FOLDER) {
            new_portrait_reference(name).and_then(|reference| {
                edits.new_portraits.insert(reference, asset_images::decode(bytes)?);
                Ok(())
            })
        } else if name.starts_with(PARTY_IMAGES_FOLDER) {
            named_image_reference(name, PARTY_IMAGES_FOLDER).and_then(|reference| {
                edits.party_images.insert(reference, asset_images::decode_party(bytes)?);
                Ok(())
            })
        } else if name.starts_with(PORTRAITS_FOLDER) {
            read_picture(portrait_number(name), "portrait", bytes).map(|(id, image)| {
                edits.portrait_images.insert(id, image);
            })
        } else {
            read_text_file(name, bytes, &codes).map(|(key, entries)| {
                edits.text.insert(key, entries);
            })
        };
        if let Err(error) = result {
            errors.push(format!("{name}: {error}"));
        }
    }
    if errors.is_empty() { Ok(edits) } else { Err(errors) }
}

fn list_files(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let error = |e| format!("Cannot list {}: {e}", folder.display());
    for entry in fs::read_dir(folder).map_err(error)? {
        let entry = entry.map_err(error)?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if entry.file_type().map_err(error)?.is_dir() {
            list_files(&entry.path(), files)?;
        } else {
            files.push(entry.path());
        }
    }
    Ok(())
}

fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    let limit = if path.extension().is_some_and(|kind| kind == "wav") { MAX_SOUND_BYTES } else { MAX_EDIT_FILE_BYTES };
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > limit {
        return Err("file is too large".into());
    }
    read(path)
}

fn read_json<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    serde_json::from_slice(bytes).map_err(|e| e.to_string())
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

fn read_records_file(table: &RecordTable, bytes: &[u8]) -> Result<RecordEdits, String> {
    let mut file: BTreeMap<String, Value> = read_json(bytes)?;
    match file.remove("schema") {
        Some(Value::String(schema)) if schema == table.schema => {}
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

fn read_items_file(bytes: &[u8]) -> Result<ItemEdits, String> {
    let file: ItemsFile = read_json(bytes)?;
    if file.schema != ITEMS_SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {ITEMS_SCHEMA:?}", file.schema));
    }
    numbered(file.items)
}

/// Content of a file whose sections stand beside the schema; unknown ones are errors.
fn read_sections<T: DeserializeOwned>(bytes: &[u8], expected: &str) -> Result<T, String> {
    let mut file: serde_json::Map<String, Value> = read_json(bytes)?;
    match file.remove("schema") {
        Some(schema) if schema == expected => serde_json::from_value(file.into()).map_err(|e| e.to_string()),
        Some(schema) => Err(format!("schema {schema} is not supported; expected {expected:?}")),
        None => Err("missing field `schema`".into()),
    }
}

fn read_battles_file(bytes: &[u8]) -> Result<BattleEdits, String> {
    let file: BattlesFile<Edit> = read_json(bytes)?;
    if file.schema != battle_assets::SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, battle_assets::SCHEMA));
    }
    numbered(file.battles)
}

pub(crate) fn read_new_characters(bytes: &[u8]) -> Result<crate::new_characters::Definitions, String> {
    read_sections::<crate::new_characters::File>(bytes, crate::new_characters::SCHEMA)?.definitions()
}

#[test]
fn published_new_character_fields_match_the_authoring_parser() {
    use crate::new_characters::{Definition, File, FIRST, SCHEMA};
    use std::collections::BTreeSet;

    fn fields<T: DeserializeOwned>(group: &str) -> impl Iterator<Item = String> {
        let error = serde_json::from_str::<T>(r#"{"?":0}"#).err()
            .expect("the authoring parser rejects unknown fields").to_string();
        let fields: Vec<_> = error.split('`').skip(3).step_by(2)
            .map(|name| format!("{group}: {name}")).collect();
        assert!(!fields.is_empty(), "{group}: {error}");
        fields.into_iter()
    }

    let expected: BTreeSet<_> = include_str!("../fixtures/assets/published_names.txt")
        .lines()
        .filter(|line| line.starts_with("new character: ") || line.starts_with("new characters file: "))
        .map(str::to_owned)
        .collect();
    let current: BTreeSet<_> = fields::<File>("new characters file")
        .chain(fields::<Definition>("new character"))
        .chain(std::iter::once("new characters file: schema".into()))
        .collect();
    assert_eq!(current, expected);

    let id = format!("{FIRST:04}");
    let bytes = serde_json::to_vec(&serde_json::json!({
        "schema": SCHEMA,
        "characters": { (id): {
            "key": "aster", "owner": "example", "template": 2, "name": "Aster", "fields": {}
        }}
    })).unwrap();
    let definitions = read_new_characters(&bytes).unwrap();
    assert_eq!(definitions[&FIRST].owner.as_deref(), Some("example"));
}

fn read_maps_file(bytes: &[u8]) -> Result<MapEdits, String> {
    let file: MapsFile = read_json(bytes)?;
    if file.schema != map_assets::SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, map_assets::SCHEMA));
    }
    numbered(file.maps)
}

fn read_map_palettes_file(bytes: &[u8]) -> Result<PaletteEdits, String> {
    let file: MapPalettesFile = read_json(bytes)?;
    if file.schema != map_picture_assets::PALETTE_SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, map_picture_assets::PALETTE_SCHEMA));
    }
    numbered(file.palettes)
}

fn read_map_motions_file(bytes: &[u8]) -> Result<MotionEdits, String> {
    let file: MapMotionsFile = read_json(bytes)?;
    if file.schema != map_motion_assets::SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, map_motion_assets::SCHEMA));
    }
    numbered(file.maps)
}

fn read_palettes_file(bytes: &[u8]) -> Result<Palettes, String> {
    let file: PalettesFile = read_json(bytes)?;
    if file.schema != palette_assets::SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, palette_assets::SCHEMA));
    }
    Ok(file.palettes)
}

fn read_icons_file(bytes: &[u8], schema: &str) -> Result<IconEdits, String> {
    let file: IconsFile = read_json(bytes)?;
    if file.schema != schema {
        return Err(format!("schema {:?} is not supported; expected {schema:?}", file.schema));
    }
    numbered(file.icons)
}

fn read_font_file(bytes: &[u8]) -> Result<LetterEdits, String> {
    let file: FontFile = read_json(bytes)?;
    if file.schema != font_assets::SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {:?}", file.schema, font_assets::SCHEMA));
    }
    numbered(file.letters)
}

fn read_animations_file(bytes: &[u8]) -> Result<Actions, String> {
    let file: AnimationsFile = read_json(bytes)?;
    let expected = sprite_assets::ANIMATIONS_SCHEMA;
    if file.schema != expected {
        return Err(format!("schema {:?} is not supported; expected {expected:?}", file.schema));
    }
    Ok(file.actions)
}

fn read_event_file(bytes: &[u8]) -> Result<Event, String> {
    let file: EventFile = read_json(bytes)?;
    let expected = event_assets::SCHEMA;
    if file.schema != expected {
        return Err(format!("schema {:?} is not supported; expected {expected:?}", file.schema));
    }
    Ok(file.event)
}

fn read_picture(number: Option<usize>, what: &str, bytes: &[u8]) -> Result<(usize, Image), String> {
    let id = number.ok_or_else(|| format!("expected a four-digit {what} number, like 0001.png"))?;
    Ok((id, asset_images::decode(bytes)?))
}

#[allow(clippy::type_complexity)]
fn read_text_file(
    name: &str,
    bytes: &[u8],
    codes: &[String],
) -> Result<((Table, usize), BTreeMap<usize, String>), String> {
    let file: TextFile = read_json(bytes)?;
    if file.schema != TEXT_SCHEMA {
        return Err(format!("schema {:?} is not supported; expected {TEXT_SCHEMA:?}", file.schema));
    }
    let language = LOCALES
        .iter()
        .position(|l| *l == file.locale)
        .or_else(|| Some(FIRST_NEW + codes.iter().position(|code| *code == file.locale)?))
        .ok_or_else(|| format!("unknown locale {:?}; a new one needs text/{}/language.json", file.locale, file.locale))?;
    let table = Table::from_name(&file.table).ok_or_else(|| format!("unknown table {:?}", file.table))?;
    let place = text_name(&file.locale, &file.table);
    if place != name {
        return Err(format!("expected at {place}"));
    }
    Ok(((table, language), numbered(file.entries)?))
}

