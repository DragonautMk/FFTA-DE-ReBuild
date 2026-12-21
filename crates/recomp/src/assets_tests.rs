use super::*;
use crate::asset_files::*;
use gba_core::rom_data::item_assets::Item;
use gba_core::rom_data::text_assets::{Edits, LOCALES};
use std::collections::BTreeMap;

fn read_edits(folder: &Path) -> Result<FolderEdits, Vec<String>> {
    parse(&read_folder(folder)?)
}

fn folder_with(files: &[(&str, &str)]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    for (path, content) in files {
        let path = folder.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    folder
}

const NAMES: &str = r#"{"schema":"ffta-text-1","locale":"it","table":"strings/names","entries":{"0007":"Spada"}}"#;

#[test]
fn sparse_folders_are_read_and_the_index_is_ignored() {
    let folder = folder_with(&[("assets.json", "{}"), ("README.md", "Hi"), ("mod.toml", ""), ("text/it/strings/names.json", NAMES)]);
    let expected = BTreeMap::from([(7, "Spada".to_string())]);
    assert_eq!(
        read_edits(folder.path()).unwrap(),
        FolderEdits { text: Edits::from([((Table::Strings(1), 3), expected)]), ..Default::default() }
    );
    assert_eq!(read_edits(tempfile::tempdir().unwrap().path()).unwrap(), FolderEdits::default());
}

#[test]
fn every_bad_file_is_reported_with_its_path() {
    let folder = folder_with(&[
        ("notes.txt", "hello"),
        ("text/it/strings/places.json", NAMES),
        ("text/it/strings/names.json", &NAMES.replace("0007", "7")),
        ("text/en/strings/names.json", &NAMES.replace("ffta-text-1", "ffta-text-9")),
        ("text/fr/strings/names.json", &NAMES.replace("\"it\"", "\"xx\"")),
        ("text/de/strings/names.json", &NAMES.replace("entries", "entrys")),
    ]);
    let errors = read_edits(folder.path()).unwrap_err().join("\n").replace('\\', "/");
    for expected in [
        "notes.txt: expected",
        "places.json: expected at text/it/strings/names.json",
        "it/strings/names.json: entry key \"7\"",
        "en/strings/names.json: schema \"ffta-text-9\"",
        "fr/strings/names.json: unknown locale \"xx\"",
        "de/strings/names.json: unknown field `entrys`",
    ] {
        assert!(errors.contains(expected), "{expected} not in:\n{errors}");
    }
}

#[test]
fn new_languages_are_read_in_the_order_of_their_codes() {
    let language = |name: &str, like: &str| format!(r#"{{"schema":"ffta-language-1","name":"{name}","like":"{like}"}}"#);
    let text = |locale: &str| NAMES.replace("\"it\"", &format!("\"{locale}\""));
    let folder = folder_with(&[
        ("text/pt/language.json", &language("Português", "es")),
        ("text/ca/language.json", &language("Català", "en")),
        ("text/pt/strings/names.json", &text("pt")),
        ("text/ca/strings/names.json", &text("ca")),
    ]);
    let edits = read_edits(folder.path()).unwrap();
    let codes: Vec<_> = edits.languages.iter().map(|l| (l.code.as_str(), l.name.as_str(), l.like)).collect();
    assert_eq!(codes, [("ca", "Català", 0), ("pt", "Português", 4)]);
    let spada = BTreeMap::from([(7, "Spada".to_string())]);
    assert_eq!(edits.text, Edits::from([((Table::Strings(1), 5), spada.clone()), ((Table::Strings(1), 6), spada)]));

    let folder = folder_with(&[
        ("text/it/language.json", &language("Italiano", "en")),
        ("text/x/language.json", &language("X", "en")),
        ("text/gl/language.json", &language("Galego", "pt")),
        ("text/eu/language.json", &language("", "en")),
        ("text/oc/strings/names.json", &text("oc")),
    ]);
    let errors = read_edits(folder.path()).unwrap_err().join("\n").replace('\\', "/");
    for expected in [
        "text/it/language.json: \"it\" is a language of the game",
        "text/x/language.json: the code of a language has 2 to 12",
        "text/gl/language.json: like must be one of en, fr, de, it, es",
        "text/eu/language.json: name is required",
        "text/oc/strings/names.json: unknown locale \"oc\"; a new one needs text/oc/language.json",
    ] {
        assert!(errors.contains(expected), "{expected} not in:\n{errors}");
    }
}

/// Published formats stay readable. This folder is frozen: when `ffta-text-2` appears, add
/// a folder for it and convert this one, do not edit it.
#[test]
fn version_1_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-text-1");
    let edits = read_edits(&folder).unwrap().text;
    let entry = |name: &str, locale: &str, entry: usize| {
        let language = LOCALES.iter().position(|l| *l == locale).unwrap();
        edits[&(Table::from_name(name).unwrap(), language)][&entry].as_str()
    };
    assert_eq!(edits.len(), 11);
    assert_eq!(entry("strings/menu_labels", "it", 8), "Prova menù");
    assert_eq!(entry("strings/place_names", "es", 1), "Sample");
    assert_eq!(entry("archives/archive_28", "it", 0), "Riga uno\nriga due{61}{63}");
    assert_eq!(entry("dialogue/bank_76", "it", 0), "{g0fb}Testo{3e:10}{63}");
}

/// Frozen like the text sample: every field of `ffta-items-1`, then a sparse edit.
#[test]
fn version_1_item_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-items-1");
    let items = read_edits(&folder).unwrap().items;
    assert_eq!(items[&1].kind.as_deref(), Some("sword"));
    assert_eq!(items[&1].flags.as_ref().unwrap().len(), 8);
    assert_eq!(items[&1].r#move, Some(-1));
    assert_eq!(items[&1].effects.as_ref().unwrap()[2], "halve_fire");
    assert_eq!(items[&362], Item { buy_price: Some(60), ..Default::default() });
}

/// Frozen like the others.
#[test]
fn version_1_palette_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-palettes-1");
    let palettes = read_edits(&folder).unwrap().palettes;
    let blue = &palettes["units/blue"];
    assert_eq!(blue.all.as_ref().unwrap()[1], "#0800f7");
    assert_eq!(blue.tv.as_ref().unwrap()[1], "#0850f7");
    assert_eq!(palettes["special/exodus"].lcd_b.as_ref().unwrap().len(), 16);
    let folder = folder_with(&[("data/palettes.json", r#"{"schema":"ffta-palettes-9","palettes":{}}"#)]);
    assert!(read_edits(folder.path()).unwrap_err()[0].contains("expected \"ffta-palettes-1\""));
}

/// Frozen like the others. The picture was drawn for this test.
#[test]
fn version_1_portrait_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-portraits-1");
    let edits = read_edits(&folder).unwrap();
    assert_eq!(edits.portraits.portraits["0007"].palettes, ["0014", "0015"]);
    assert_eq!(edits.portraits.palettes["0001"].all.as_ref().unwrap().len(), 48);
    let image = &edits.portrait_images[&7];
    assert_eq!((image.width, image.height, image.colors.len()), (64, 104, 3));
    assert_eq!((image.pixels[0], image.pixels[50 * 64 + 20]), (0, 1));
    for (path, expected) in [
        ("data/portraits.json", "expected \"ffta-portraits-1\""),
        ("graphics/portraits/7.png", "four-digit portrait number"),
        ("graphics/portraits/0007.png", "not a readable PNG"),
    ] {
        let folder = folder_with(&[(path, r#"{"schema":"ffta-portraits-9"}"#)]);
        let error = read_edits(folder.path()).unwrap_err().remove(0);
        assert!(error.contains(expected), "{error}");
    }
}

/// Frozen like the others.
#[test]
fn version_1_item_icon_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-item-icons-1");
    let edits = read_edits(&folder).unwrap();
    let icons = &edits.icons["data/item_icons.json"];
    assert_eq!((icons[&1].name.as_deref(), icons[&1].palette.as_deref()), (Some("Sample"), Some("red")));
    assert_eq!(icons[&2], Default::default());
    let picture = &edits.icon_pictures["graphics/item_icons"][&1];
    assert_eq!((picture.width, picture.height, picture.pixels[2 * 16 + 3]), (16, 16, 1));
    let folder = folder_with(&[("data/item_icons.json", r#"{"schema":"ffta-item-icons-9","icons":{}}"#), ("graphics/item_icons/1.png", "")]);
    let errors = read_edits(folder.path()).unwrap_err().join("\n");
    assert!(errors.contains("expected \"ffta-item-icons-1\"") && errors.contains("four-digit item number"), "{errors}");
}

/// Frozen like the others. Job labels and menu units are pictures only.
#[test]
fn version_1_interface_icon_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-interface-icons-1");
    let edits = read_edits(&folder).unwrap();
    assert_eq!(edits.icons["data/interface_icons.json"][&0].palette.as_deref(), Some("green"));
    let size = |folder: &str, id: usize| (edits.icon_pictures[folder][&id].width, edits.icon_pictures[folder][&id].height);
    assert_eq!(size("graphics/interface_icons", 0), (16, 16));
    assert_eq!(size("graphics/job_labels/en", 2), (32, 16));
    assert_eq!(size("graphics/menu_units", 53), (32, 40));
    let folder = folder_with(&[("graphics/job_labels/en/2.png", ""), ("graphics/job_labels/0002.png", "")]);
    let errors = read_edits(folder.path()).unwrap_err().join("\n");
    assert!(errors.contains("four-digit job number") && errors.contains("graphics/job_labels/0002.png"), "{errors}");
}

/// Frozen like the others.
#[test]
fn version_1_font_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-font-1");
    let edits = read_edits(&folder).unwrap();
    assert_eq!((edits.font[&291].text.as_deref(), edits.font[&291].width), (Some("Ж"), Some(10)));
    assert_eq!((edits.font[&177].text.as_deref(), edits.font[&177].width), (None, Some(7)));
    let sheet = &edits.font_sheets[&1];
    assert_eq!((sheet.width, sheet.height, sheet.pixels[36 * 256 + 51]), (256, 256, 3));
    let folder = folder_with(&[("data/font.json", r#"{"schema":"ffta-font-9","letters":{}}"#), ("graphics/font/1.png", "")]);
    let errors = read_edits(folder.path()).unwrap_err().join("\n");
    assert!(errors.contains("expected \"ffta-font-1\"") && errors.contains("four-digit sheet number"), "{errors}");
}

/// Frozen like the others.
#[test]
fn version_1_sprite_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-sprites-1");
    let edits = read_edits(&folder).unwrap();
    let info = &edits.sprites.sprites;
    assert_eq!((info["0000"].origin, info["0000"].shared_frames.as_slice()), (Some([8, 8]), [1].as_slice()));
    assert_eq!((&info["0001"].borrows["0000"], info["0002"].same_as.as_deref()), (&vec![1], Some("0000")));
    let sheet = &edits.sprite_sheets[&0];
    assert_eq!((sheet.width, sheet.height, sheet.pixels[2 * 32 + 3], sheet.pixels[16]), (32, 8, 1, 2));
    for (path, expected) in [
        ("data/sprites.json", "expected \"ffta-sprites-1\""),
        ("graphics/sprites/7.png", "four-digit sprite number"),
        ("graphics/sprites/0007.png", "not a readable PNG"),
    ] {
        let folder = folder_with(&[(path, r#"{"schema":"ffta-sprites-9"}"#)]);
        let error = read_edits(folder.path()).unwrap_err().remove(0);
        assert!(error.contains(expected), "{error}");
    }
}

/// Frozen like the others.
#[test]
fn version_1_animation_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-animations-1");
    let edits = read_edits(&folder).unwrap();
    let actions = &edits.animations[&15];
    let front = actions["12"].front.as_ref().unwrap();
    assert_eq!((front[0].frame, front[0].at, front[0].time), (Some(3), Some([0, 8]), 6));
    assert_eq!((front[1].sheet.as_deref(), front[1].flip.as_deref(), front[1].layer), (Some("0016"), Some("xy"), Some(-1)));
    assert_eq!((front[2].at, front[3].signal, front[4].turn.as_deref(), front[5].hide), (Some([1, 7]), Some(0), Some("x"), Some(true)));
    assert_eq!((actions["13"].same_as.as_deref(), actions["13"].shows.as_deref()), (Some("12"), Some("walking")));
    assert!(actions["12"].back.is_some() && actions["12"].front_2.is_some() && actions["12"].back_3.is_some());
    for (path, text, expected) in [
        ("data/animations/0015.json", r#"{"schema":"ffta-animations-9","actions":{}}"#, "expected \"ffta-animations-1\""),
        ("data/animations/15.json", "{}", "four-digit sprite number"),
        ("data/animations/0015.json", r#"{"schema":"ffta-animations-1","actions":{"00":{"front":[{"duration":1}]}}}"#, "unknown field `duration`"),
    ] {
        let error = read_edits(folder_with(&[(path, text)]).path()).unwrap_err().remove(0);
        assert!(error.contains(expected), "{error}");
    }
}

/// Frozen like the others: every command once.
#[test]
fn version_1_event_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-events-1");
    let edits = read_edits(&folder).unwrap();
    let event = &edits.events[&1];
    assert_eq!((event.texts.as_deref(), event.commands.as_ref().unwrap().len()), (Some("dialogue/bank_01"), 117));
    assert_eq!(edits.events[&2].same_as.as_deref(), Some("0001"));
    for (path, text, expected) in [
        ("data/events/0001.json", r#"{"schema":"ffta-events-9","event":{}}"#, "expected \"ffta-events-1\""),
        ("data/events/1.json", "{}", "four-digit event number"),
        ("data/events/0001.json", r#"{"schema":"ffta-events-1","event":{"lines":[]}}"#, "unknown field `lines`"),
    ] {
        let error = read_edits(folder_with(&[(path, text)]).path()).unwrap_err().remove(0);
        assert!(error.contains(expected), "{error}");
    }
}

/// Frozen like the others: every kind of instrument, then one field.
#[test]
fn version_1_instrument_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-instruments-1");
    let instruments = read_edits(&folder).unwrap().audio.instruments;
    let songs = &instruments["songs"];
    assert_eq!((songs["0002"].sample, songs["0002"].fixed_pitch, songs["0002"].decay), (Some(5), Some(true), Some(243)));
    assert_eq!((songs["0010"].notes.as_ref().unwrap().len(), songs["0112"].wave.as_ref().unwrap().len()), (2, 32));
    assert!(songs["0102"].square.is_some() && songs["0102"].generator == Some(2) && songs["0018"].noise.is_some());
    assert_eq!((instruments["sounds_1"]["0001"].release, instruments["sounds_1"]["0001"].sample), (Some(9), None));
    for (text, expected) in [
        (r#"{"schema":"ffta-instruments-9","instruments":{}}"#, "expected \"ffta-instruments-1\""),
        (r#"{"schema":"ffta-instruments-1","instruments":{"songs":{"0002":{"volume":1}}}}"#, "unknown field `volume`"),
    ] {
        let error = read_edits(folder_with(&[("data/instruments.json", text)]).path()).unwrap_err().remove(0);
        assert!(error.contains(expected), "{error}");
    }
}

/// Frozen like the others: every field once, then a sparse edit.
#[test]
fn version_1_battle_mod_still_loads() {
    use gba_core::rom_data::record_assets::Value;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-battles-1");
    let battles = read_edits(&folder).unwrap().battles;
    let unit = &battles[&1].units["01"];
    assert_eq!(unit.len(), 23);
    assert_eq!((battles[&1].map, battles[&1].judge.as_deref()), (Some(68), Some("judge_1")));
    assert_eq!(unit["hidden_weapon"], Value::Number(46));
    assert_eq!(unit["abilities"], Value::List(vec!["First Aid".into(), "Cure #33".into()]));
    assert_eq!(battles[&442].units["02"].len(), 1);
    let folder = folder_with(&[("data/battles.json", r#"{"schema":"ffta-battles-9","battles":{}}"#)]);
    assert!(read_edits(folder.path()).unwrap_err()[0].contains("expected \"ffta-battles-1\""));
}

/// Frozen like the others: every kind of ground.
#[test]
fn version_1_map_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-maps-1");
    let maps = read_edits(&folder).unwrap().maps;
    assert_eq!((maps[&0].ground["00"].as_str(), maps[&161].heights.len()), (".#~%^oO---------", 1));
    let folder = folder_with(&[("data/maps.json", r#"{"schema":"ffta-maps-9","maps":{}}"#)]);
    assert!(read_edits(folder.path()).unwrap_err()[0].contains("expected \"ffta-maps-1\""));
    assert_eq!(maps[&0].front["16,8"], "3,0,9");
}

/// Frozen like the others, with a picture of a map.
#[test]
fn version_1_map_palette_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-map-palettes-1");
    let edits = read_edits(&folder).unwrap();
    assert_eq!(edits.map_palettes[&68]["4"].lcd_a.as_ref().unwrap().len(), 16);
    let front = &edits.map_layers[&136];
    assert_eq!((front.width, front.pixels[16 * 512 + 8], front.pixels[17 * 512 + 15]), (512, 1, 2));
    let folder = folder_with(&[("data/map_palettes.json", r#"{"schema":"ffta-maps-1","palettes":{}}"#), ("graphics/maps/0068.png", "")]);
    let errors = read_edits(folder.path()).unwrap_err().join("\n");
    assert!(errors.contains("expected \"ffta-map-palettes-1\"") && errors.contains("like 0001_front.png or 0001_back.png"), "{errors}");
}

/// Frozen like the others, with one picture of something that moves.
#[test]
fn version_1_map_animation_mod_still_loads() {
    use gba_core::rom_data::map_motion_assets::Step;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-map-animations-1");
    let edits = read_edits(&folder).unwrap();
    assert_eq!(edits.map_motions[&68]["a"], [Step { picture: 1, time: 30 }, Step { picture: 2, time: 10 }]);
    assert!(edits.map_motions[&40]["c"].is_empty());
    let picture = &edits.map_moving[&(137, 0, 2)];
    assert_eq!((picture.width, picture.pixels[16 * 512 + 8], picture.pixels[17 * 512 + 15]), (512, 1, 2));
    let wrong = r#"{"schema":"ffta-map-animations-9","maps":{}}"#;
    let folder = folder_with(&[("data/map_animations.json", wrong), ("graphics/maps/0068_back_a1.png", "")]);
    let errors = read_edits(folder.path()).unwrap_err().join("\n");
    assert!(errors.contains("expected \"ffta-map-animations-1\"") && errors.contains("0001_back_a2.png for what moves"), "{errors}");
}

/// Frozen like the others: every field, and each way to write what is exchanged.
#[test]
fn version_1_clan_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-clans-1");
    let clans = read_edits(&folder).unwrap().records["clans"].clone();
    assert_eq!((clans.len(), clans[&36].len()), (2, 20));
    assert_eq!(clans[&36]["gives"], Value::Text("law_card_174".into()));
    assert_eq!(clans[&39]["asks_for"], Value::Number(375));
    let source = vec![1; CLANS.count * CLANS.record_bytes];
    assert_eq!(CLANS.build(&source, &clans, |_| Ok("Clan".into())).err(), None);
    let folder = folder_with(&[("data/clans.json", r#"{"schema":"ffta-clans-9","clans":{}}"#)]);
    assert!(read_edits(folder.path()).unwrap_err()[0].contains("expected \"ffta-clans-1\""));
}

/// Frozen like the others.
#[test]
fn version_1_ability_list_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-ability-lists-1");
    let edits = read_edits(&folder).unwrap().ability_lists;
    let row = &edits.lists["human"]["02"];
    assert_eq!((row.ability.as_deref(), row.ap_cost), (Some("Firaga"), Some(300)));
    assert_eq!((edits.jobs["0002"].first, edits.jobs["0002"].last), (Some(1), Some(12)));
    assert_eq!(edits.item_sets["0001"].teaches.as_ref().unwrap()[0].job, 2);
    assert_eq!(edits.item_sets["0224"].teaches.as_deref(), Some(&[][..]));
    for (content, expected) in [
        (r#"{"schema":"ffta-ability-lists-9"}"#, "expected \"ffta-ability-lists-1\""),
        (r#"{"schema":"ffta-ability-lists-1","races":{}}"#, "unknown field `races`"),
    ] {
        let folder = folder_with(&[("data/ability_lists.json", content)]);
        let error = read_edits(folder.path()).unwrap_err().remove(0);
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn version_1_recruit_rules_and_new_game_mods_still_load() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets");
    let start = read_edits(&fixtures.join("ffta-new-game-1")).unwrap().new_game;
    assert_eq!((start.gil, start.items["0001"]), (Some(800), 3));
    let added = read_edits(&fixtures.join("ffta-new-items-1")).unwrap().new_items;
    let fang = &added.items["0601"];
    assert_eq!((&fang.like[..], &fang.name[..], fang.values.attack), ("0001", "Wolf Fang", Some(40)));
    assert_eq!((fang.translations["it"].name.as_deref(), fang.description.is_some()), (Some("Zanna di lupo"), true));
    let equipment = read_edits(&fixtures.join("ffta-equipment-1")).unwrap().equipment;
    assert_eq!((equipment.sets["01"].types["gun"], equipment.sets["01"].types["sword"]), (true, false));
    let jobs = read_edits(&fixtures.join("ffta-job-requirements-1")).unwrap().requirements.jobs;
    let paladin = jobs["0003"].requires.as_ref().unwrap();
    assert_eq!((paladin["0002"], paladin["0005"], jobs["0004"].requires.as_ref().unwrap().len()), (1, 2, 0));
    let rules = read_edits(&fixtures.join("ffta-rules-1")).unwrap().rules;
    assert_eq!((rules.mission_gil, rules.mission_ap, rules.experience, rules.enemy_experience), (Some(150), Some(200), Some(0), Some(50)));
    assert_eq!((rules.hit_bonus, rules.enemy_hit_bonus, rules.critical_bonus), (Some(0), Some(5), Some(20)));
    assert_eq!((rules.enemy_critical_bonus, rules.enemy_level), (Some(-10), Some(3)));
    assert_eq!((rules.damage, rules.enemy_damage, rules.turn_mp, rules.enemy_turn_mp), (Some(110), Some(90), Some(10), Some(0)));
    assert_eq!((rules.judge_points, rules.enemy_judge_points), (Some(300), Some(20)));
    assert_eq!((rules.healing, rules.enemy_healing, rules.regen, rules.enemy_regen), (Some(150), Some(50), Some(200), Some(0)));
    assert_eq!((rules.fall_damage, rules.enemy_fall_damage), (Some(0), Some(250)));
    assert_eq!((rules.poison, rules.enemy_poison, rules.turn_cost, rules.enemy_turn_cost), (Some(0), Some(300), Some(400), Some(600)));
    assert_eq!((rules.move_cost, rules.enemy_move_cost), (Some(0), Some(100)));
    assert_eq!((rules.action_cost, rules.enemy_action_cost), (Some(250), Some(350)));
    let recruits = read_edits(&fixtures.join("ffta-recruits-1")).unwrap().recruits;
    let first = &recruits.lists["human"]["01"];
    assert_eq!((first.chance, first.level, first.job, first.character.as_deref()), (Some(20), Some(-1), Some(3), Some("none")));
    assert_eq!((first.name.as_deref(), first.abilities.as_deref()), (Some("Soldier"), Some(&["First Aid".to_string()][..])));
    assert_eq!(recruits.lists["advanced_jobs"]["26"].character.as_deref(), Some("ritz"));
}

/// Frozen like the others: every field and every table.
#[test]
fn version_1_progress_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-progress-1");
    let progress = read_edits(&folder).unwrap().progress;
    assert_eq!((progress.clan_levels["02"].shop_discount, progress.clan_levels["99"].skills["track"]), (Some(5), 2));
    assert_eq!((progress.skill_gifts["62"].item, progress.titles["07"].battles, progress.monster_foods["0362"].up_to), (Some(375), Some(40), Some(40)));
    assert_eq!((progress.towns["cyril"].more_items["01"], progress.towns["baguba_port"].cheaper.as_deref()), (73, Some(&[][..])));
    assert_eq!(progress.dispatch_chances["worst"], 60);
    for (content, expected) in [
        (r#"{"schema":"ffta-progress-9"}"#, "expected \"ffta-progress-1\""),
        (r#"{"schema":"ffta-progress-1","towns":{"cyril":{"price":1}}}"#, "unknown field `price`"),
    ] {
        let folder = folder_with(&[("data/progress.json", content)]);
        let error = read_edits(folder.path()).unwrap_err().remove(0);
        assert!(error.contains(expected), "{error}");
    }
}

/// Frozen like the others: every field once, and each kind of value.
/// Frozen like the others: a language that a mod adds, with its picture and some text.
#[test]
fn version_1_language_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-language-1");
    let edits = read_edits(&folder).unwrap();
    let language = &edits.languages[0];
    assert_eq!((edits.languages.len(), language.code.as_str(), language.name.as_str(), language.like), (1, "pt", "Sample", 4));
    let picture = &edits.language_pictures["pt"];
    assert_eq!((picture.width, picture.height), (48, 32));
    let folder = folder_with(&[("text/pt/language.json", r#"{"schema":"ffta-language-9","name":"x","like":"es"}"#)]);
    let error = read_edits(folder.path()).unwrap_err().join("\n");
    assert!(error.contains("expected \"ffta-language-1\""), "{error}");
}

#[test]
fn version_1_law_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-laws-1");
    let laws = read_edits(&folder).unwrap().laws;
    assert_eq!(laws.laws["0020"].what.as_ref().unwrap(), &["item", "steal"]);
    assert_eq!((laws.laws["0056"].amount, laws.laws["0083"].forbids.as_deref()), (Some(150), Some("nothing")));
    assert_eq!(laws.calendar["1"]["01"], 37);
    for (content, expected) in [
        (r#"{"schema":"ffta-laws-9"}"#, "expected \"ffta-laws-1\""),
        (r#"{"schema":"ffta-laws-1","laws":{"0001":{"kind":1}}}"#, "unknown field `kind`"),
    ] {
        let folder = folder_with(&[("data/laws.json", content)]);
        let error = read_edits(folder.path()).unwrap_err().remove(0);
        assert!(error.contains(expected), "{error}");
    }
}

/// Frozen like the others.
#[test]
fn version_1_status_rules_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-status-rules-1");
    let rules = read_edits(&folder).unwrap().status_rules;
    assert_eq!(rules.actions["damage"].stopped_by.as_ref().unwrap()[2], "protect");
    assert_eq!(rules.actions["poison"].removes.as_ref().unwrap().len(), 3);
    assert_eq!(rules.reactions["counter"].stopped_by.as_deref(), Some(&[][..]));
    for (content, expected) in [
        (r#"{"schema":"ffta-status-rules-9"}"#, "expected \"ffta-status-rules-1\""),
        (r#"{"schema":"ffta-status-rules-1","supports":{}}"#, "unknown field `supports`"),
    ] {
        let folder = folder_with(&[("data/status_rules.json", content)]);
        let error = read_edits(folder.path()).unwrap_err().remove(0);
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn bad_item_files_are_reported() {
    for (content, expected) in [
        (r#"{"schema":"ffta-items-9","items":{}}"#, "items.json: schema \"ffta-items-9\""),
        (r#"{"schema":"ffta-items-1","items":{"1":{}}}"#, "entry key \"1\""),
        (r#"{"schema":"ffta-items-1","items":{"0001":{"price":1}}}"#, "unknown field `price`"),
    ] {
        let folder = folder_with(&[("data/items.json", content)]);
        let errors = read_edits(folder.path()).unwrap_err().join("\n");
        assert!(errors.contains(expected), "{expected} not in:\n{errors}");
    }
}

/// Frozen samples of the record tables: every field of version 1, then a sparse edit.
#[test]
fn version_1_record_mods_still_load() {
    use gba_core::rom_data::record_assets::{TABLES, Value};
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets");
    for (table, count, sparse, field, value) in [
        (TABLES[0], 41, 2, "move", 5),
        (TABLES[1], 35, 1, "mp_cost", 1),
        (TABLES[2], 70, 3, "reward_gil", 800),
        (TABLES[3], 14, 2, "portrait", 0),
        (TABLES[4], 9, 2, "battle", 177),
        (TABLES[6], 5, 209, "chance", 5),
        (TABLES[7], 7, 10, "told_from", 772),
        (TABLES[8], 15, 2, "attack", 12),
    ] {
        let edits = read_edits(&fixtures.join(table.schema)).unwrap().records;
        let edits = &edits[table.id];
        assert_eq!(edits[&5].len(), count, "{}", table.id);
        assert_eq!(edits[&sparse][field], Value::Number(value));
        // Every field is still known and its value still accepted.
        let mut source = vec![0; table.record_bytes * table.count];
        for (i, record) in source.chunks_exact_mut(table.record_bytes).enumerate() {
            record.fill(if i % 2 == 0 { 0 } else { 1 });
        }
        let errors = table.build(&source, edits, |_| Ok("Sample".into())).err().unwrap_or_default();
        assert!(errors.iter().all(|e| e.contains("must be one of")), "{errors:?}");
    }
}

#[test]
fn version_1_random_item_and_world_map_mods_still_load() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets");
    let items = read_edits(&fixtures.join("ffta-random-items-1")).unwrap().random_items;
    assert_eq!((items.lists["random_1"]["01"], items.lists["random_mythril"]["20"]), (4, 375));
    assert_eq!(items.clan_battles, Some(vec![9, 375]));
    let map = read_edits(&fixtures.join("ffta-world-map-1")).unwrap().world_map;
    let region = &map.regions["02"];
    assert_eq!((region.name.as_deref(), region.kind.as_deref(), region.clan_weight), (Some("Sample"), Some("jagd"), Some(0)));
    assert_eq!(map.regions["03"].place, Some(14));
    assert_eq!((map.clan_chances["0"], map.four_alike["town"], map.three_alike["town"]), (100, 1, 2));
    assert_eq!((map.two_alike["town"], map.two_and_two["town_forest"], map.other_treasures["21"]), (3, 376, 5));
    assert_eq!(map.places["11"].position, Some([18, 16]));
    assert_eq!((map.roads["16"].path.as_deref(), map.roads["19"].between), (Some("190,150 152,136"), Some([0, 0])));
    assert_eq!(map.palettes["1"].all.as_ref().unwrap().len(), 16);
}

#[test]
fn bad_record_files_are_reported() {
    for (content, expected) in [
        (r#"{"schema":"ffta-jobs-9","jobs":{}}"#, "schema \"ffta-jobs-9\""),
        (r#"{"jobs":{}}"#, "missing field `schema`"),
        (r#"{"schema":"ffta-jobs-1","job":{}}"#, "missing field `jobs`"),
        (r#"{"schema":"ffta-jobs-1","jobs":{},"x":1}"#, "unknown field `x`"),
        (r#"{"schema":"ffta-jobs-1","jobs":{"2":{}}}"#, "entry key \"2\""),
    ] {
        let folder = folder_with(&[("data/jobs.json", content)]);
        let errors = read_edits(folder.path()).unwrap_err().join("\n");
        assert!(errors.contains(expected), "{expected} not in:\n{errors}");
    }
}
