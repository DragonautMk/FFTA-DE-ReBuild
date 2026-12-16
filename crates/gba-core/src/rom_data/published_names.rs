//! Guards the names that mods use. Release 1.3.0 made mod API 1 public, so a field or word keeps its
//! name and its meaning. The list is `crates/recomp/fixtures/assets/published_names.txt`.
use super::{ability_assets, battle_assets, event_assets, instrument_assets, item_assets, law_assets, map_assets, palette_assets};
use super::{record_assets, status_assets, text_assets};
use std::collections::BTreeSet;

const LIST: &str = include_str!("../../../recomp/fixtures/assets/published_names.txt");

/// One line for each field and for each word with the number it stands for.
fn current() -> Vec<String> {
    let mut lines = Vec::new();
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
    let published: BTreeSet<&str> = LIST.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).collect();
    let current: BTreeSet<&str> = current.iter().map(String::as_str).collect();
    let lost: Vec<_> = published.difference(&current).collect();
    assert!(lost.is_empty(), "mods already use these names. Keep the old name working, or give the file a new schema and a converter:\n{lost:#?}");
    let new: Vec<_> = current.difference(&published).collect();
    assert!(new.is_empty(), "new names need a higher MOD_API. Add them to published_names.txt under that level:\n{new:#?}");
}
