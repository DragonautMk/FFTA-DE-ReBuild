//! Guards the names that mods use. Release 1.3.0 made mod API 1 public, so a field or word keeps its
//! name and its meaning. The list is `crates/recomp/fixtures/assets/published_names.txt`.
use super::{ability_assets, battle_assets, event_assets, instrument_assets, item_assets, law_assets, map_assets, palette_assets};
use super::{font_assets, icon_assets, map_motion_assets, portrait_assets, sprite_assets};
use super::{equipment_assets, job_requirement_assets, new_game_assets, new_item_assets, new_language_assets, progress_assets, random_item_assets, record_assets, recruit_assets, rule_assets, status_assets, text_assets, world_map_assets, world_map_route_assets};
use serde::de::DeserializeOwned;
use std::collections::BTreeSet;

const LIST: &str = include_str!("../../../recomp/fixtures/assets/published_names.txt");

/// The fields or words that a type reads. The error for an unknown one lists them all.
fn known<T: DeserializeOwned>(group: &str, json: &str) -> Vec<String> {
    let error = serde_json::from_str::<T>(json).err().expect("nothing has this name").to_string();
    let names: Vec<_> = error.split('`').skip(3).step_by(2).map(|name| format!("{group}: {name}")).collect();
    assert!(!names.is_empty(), "{group}: {error}");
    names
}
/// The fields of the files that are not record tables.
fn structures() -> Vec<String> {
    fn fields<T: DeserializeOwned>(group: &str) -> Vec<String> {
        known::<T>(group, r#"{"?":0}"#)
    }
    [
        fields::<item_assets::Item>("item"),
        fields::<law_assets::Laws>("laws file"),
        fields::<law_assets::Law>("law"),
        fields::<progress_assets::Progress>("progress file"),
        fields::<progress_assets::Level>("clan level"),
        fields::<progress_assets::Gift>("skill gift"),
        fields::<progress_assets::Title>("clan title"),
        fields::<progress_assets::Town>("town"),
        fields::<progress_assets::Food>("monster food"),
        fields::<new_game_assets::NewGame>("new game file"),
        fields::<equipment_assets::Equipment>("equipment file"),
        fields::<equipment_assets::Set>("equipment set"),
        fields::<new_item_assets::NewItems>("new items file"),
        fields::<new_item_assets::NewItem>("new item"),
        fields::<new_item_assets::Words>("new item translation"),
        fields::<new_language_assets::LanguageFile>("language file"),
        fields::<job_requirement_assets::Requirements>("job requirements file"),
        fields::<job_requirement_assets::Job>("job requirements"),
        fields::<rule_assets::Rules>("rules file"),
        fields::<recruit_assets::Recruits>("recruits file"),
        fields::<recruit_assets::Candidate>("recruit"),
        fields::<random_item_assets::RandomItems>("random items file"),
        fields::<world_map_assets::WorldMap>("world map file"),
        fields::<world_map_assets::Region>("region"),
        fields::<world_map_route_assets::Place>("world map place"),
        fields::<world_map_route_assets::Road>("world map road"),
        fields::<status_assets::StatusRules>("status rules file"),
        fields::<status_assets::Rule>("status rule"),
        fields::<ability_assets::ListEdits>("ability lists file"),
        fields::<ability_assets::RowEdit>("ability row"),
        fields::<ability_assets::JobEdit>("ability job"),
        fields::<ability_assets::SetEdit>("ability set"),
        fields::<ability_assets::Lesson>("ability lesson"),
        fields::<event_assets::Event>("event file"),
        fields::<battle_assets::Battle<record_assets::Edit>>("battle"),
        fields::<map_assets::Map>("map"),
        fields::<map_motion_assets::Step>("map animation step"),
        fields::<palette_assets::Palette>("palette"),
        fields::<portrait_assets::Details>("portraits file"),
        fields::<portrait_assets::Usage>("portrait"),
        fields::<icon_assets::Icon>("icon"),
        fields::<font_assets::Letter>("letter"),
        fields::<sprite_assets::Details>("sprites file"),
        fields::<sprite_assets::Info>("sprite"),
        fields::<instrument_assets::Instrument>("instrument"),
        fields::<instrument_assets::Zone>("instrument zone"),
        known::<instrument_assets::Square>("square wave", r#""?""#),
        known::<instrument_assets::Noise>("noise", r#""?""#),
    ]
    .concat()
}

/// One line for each field and for each word with the number it stands for.
fn current() -> Vec<String> {
    let mut lines = structures();
    let mut words = |group: &str, words: &mut dyn Iterator<Item = (u32, &str)>| {
        lines.extend(words.map(|(code, word)| format!("{group} {word} = {code}")));
    };
    fn counted(list: &'static [&'static str]) -> impl Iterator<Item = (u32, &'static str)> {
        list.iter().enumerate().map(|(i, word)| (i as u32, *word))
    }
    for (group, list) in [
        ("races", &ability_assets::RACES[..]),
        ("ability_kinds", &ability_assets::KINDS),
        ("instrument_sets", &instrument_assets::SETS),
        ("instrument_kinds", &instrument_assets::KINDS),
        ("item_types", &item_assets::TYPES),
        ("elements", &item_assets::ELEMENTS),
        ("item_places", &item_assets::PLACES),
        ("item_flags", &item_assets::FLAGS),
        ("item_effects", &item_assets::EFFECTS),
        ("item_attack_palettes", &item_assets::ATTACK_PALETTES),
        ("law_commands", &law_assets::COMMANDS),
        ("clan_skills", &progress_assets::SKILLS),
        ("towns", &progress_assets::TOWNS),
        ("monsters", &progress_assets::MONSTERS),
        ("mission_fits", &progress_assets::FITS),
        ("region_kinds", &world_map_assets::KINDS),
        ("statuses", &status_assets::STATUSES),
        ("reactions", &status_assets::REACTIONS),
        ("text_locales", &text_assets::LOCALES),
        ("text_strings", &text_assets::STRING_TABLES),
        ("text_archives", &text_assets::ARCHIVE_TITLES),
    ] {
        words(group, &mut counted(list));
    }
    words("law_forbids", &mut law_assets::check_words());
    words("law_red_card", &mut law_assets::RED_CARDS.iter().map(|card| (card.0.into(), card.1)));
    words("palettes", &mut palette_assets::names());
    words("window_places", &mut event_assets::PLACES.iter().map(|place| (place.0.into(), place.1)));
    lines.extend(map_assets::KINDS.iter().map(|(letter, kind)| format!("ground {letter} = {kind}")));
    let commands = event_assets::COMMANDS.iter().enumerate();
    lines.extend(commands.map(|(code, (name, arguments))| format!("event {name} = {code:02x} {arguments}").trim_end().to_string()));

    let header = [battle_assets::MAX_PLAYERS, battle_assets::PLAYER_FACING, battle_assets::JUDGE, battle_assets::MUSIC, battle_assets::OBJECTIVE];
    let tables = record_assets::TABLES.iter().map(|table| (table.id, table.fields()));
    for (group, fields) in tables.chain([("battles", &header[..]), ("battle_units", battle_assets::FIELDS)]) {
        for field in fields {
            let (place, words) = field.published();
            lines.push(format!("{group}.{} = {place}", field.name));
            lines.extend(words.into_iter().map(|(code, word)| format!("{group}.{} {word} = {code}", field.name)));
        }
    }
    lines
}

#[test]
fn published_names_keep_their_meaning() {
    let current = current();
    if std::env::var_os("FFTA_WRITE_NAMES").is_some() {
        std::fs::write(std::env::var_os("FFTA_WRITE_NAMES").unwrap(), current.join("\n") + "\n").unwrap();
    }
    // recomp validates these groups against its own authoring parser.
    let published: BTreeSet<&str> = LIST.lines()
        .filter(|line| !line.is_empty() && !line.starts_with(['#', '[']))
        .filter(|line| !line.starts_with("new character: ") && !line.starts_with("new characters file: "))
        .collect();
    let current: BTreeSet<&str> = current.iter().map(String::as_str).collect();
    let lost: Vec<_> = published.difference(&current).collect();
    assert!(lost.is_empty(), "mods already use these names. Keep the old name working, or give the file a new schema and a converter:\n{lost:#?}");
    let new: Vec<_> = current.difference(&published).collect();
    assert!(new.is_empty(), "new names need a higher MOD_API. Add them to published_names.txt under that level:\n{new:#?}");
}
