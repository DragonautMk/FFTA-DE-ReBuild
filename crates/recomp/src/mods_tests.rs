use super::*;
use std::fs;

/// Folders with the given files; returns their parent.
fn folders(files: &[(&str, &str)]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    for (path, content) in files {
        let path = folder.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        // The fields that every mod has, unless the test writes them.
        let mut content = content.to_string();
        if path.ends_with(MANIFEST) && content.starts_with("id") {
            for (field, value) in [("api", "1"), ("name", "\"Mod\""), ("version", "\"1\""), ("description", "\"Test\"")] {
                if !content.contains(&format!("{field} = ")) {
                    content += &format!("\n{field} = {value}");
                }
            }
        }
        fs::write(path, content).unwrap();
    }
    folder
}
fn order(found: &Resolved) -> Vec<&str> {
    found.layers.iter().map(|layer| layer.manifest.id.as_str()).collect()
}
fn reasons(found: &Resolved) -> String {
    found.skipped.iter().map(|(title, reasons)| format!("{title}: {}\n", reasons.join("; "))).collect()
}

#[test]
fn clan_capacity_requires_api_seven_and_uses_its_own_save_family() {
    let folder = folders(&[
        ("expanded/mod.toml", "id = \"expanded\"\napi = 7\nclan_capacity = 27\nchanges = [\"clans\"]"),
        ("old/mod.toml", "id = \"old\"\napi = 6\nclan_capacity = 27"),
        ("other/mod.toml", "id = \"other\"\napi = 7\nclan_capacity = 30"),
    ]);
    assert!(check_new(&folder.path().join("expanded")).is_ok());
    assert!(layer(&folder.path().join("old"), true).unwrap_err().contains("api = 7"));
    let error = layer(&folder.path().join("other"), true).unwrap_err();
    assert!(error.contains("Unsupported clan_capacity 30") && error.contains("Use 50"));
    let found = installed(folder.path()).unwrap();
    assert_eq!(found.iter().find(|mod_| mod_.id == "expanded").unwrap().changes(), ["clans"]);

    let original = folder.path().join("story.sav");
    let expanded = routed_save_path(&original, "test", 27, false, false);
    let authored = routed_save_path(&original, "test", 27, true, false);
    assert_eq!(expanded, folder.path().join("ExpandedClanSaves/story-mods-test.sav"));
    assert_eq!(authored, folder.path().join("ExpandedClanSaves/CharacterModSaves/story-mods-test.sav"));
    assert_eq!(routed_save_path(&original, "test", 24, false, false), save_path(&original, "test"));
    assert_eq!(routed_save_path(&original, "test", 24, true, false), character_save_path(&original, "test"));
    assert_eq!(save_clan_capacity(&expanded), Some(27));
    assert_eq!(routed_save_path(&expanded, "other", 27, false, false), expanded);
}

#[test]
fn fifty_member_save_routing_preserves_profile_and_slot() {
    let root = Path::new("saves");
    let stock = root.join("story-slot-03.sav");
    let legacy = root.join("ExpandedClanSaves/story-mods-test-slot-03.sav");
    let fifty = root.join("ExpandedClan50Saves/story-mods-test-slot-03.sav");
    assert_eq!(routed_save_path(&stock, "test", 50, false, false), fifty);
    assert_eq!(routed_save_path(&legacy, "other", 50, false, false), fifty);
    assert_eq!(routed_save_path(&fifty, "other", 50, false, false), fifty);
    let owned_stock = root.join("CharacterModSaves/story-mods-test-slot-03.sav");
    let owned_fifty = root.join("ExpandedClan50Saves/CharacterModSaves/story-mods-test-slot-03.sav");
    assert_eq!(routed_save_path(&owned_stock, "other", 50, true, true), owned_fifty);
    assert_eq!(save_clan_capacity(&stock), None);
    assert_eq!(save_clan_capacity(&legacy), Some(27));
    assert_eq!(save_clan_capacity(&fifty), Some(50));
}

#[test]
#[ignore = "requires the private exact EUR ROM and matching extracted dataset"]
fn clan_capacity_compiles_once_and_follows_active_dependencies() {
    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    let base = "id = \"expanded\"\napi = 7\nclan_capacity = 27";
    let folder = folders(&[
        ("expanded/mod.toml", base),
        ("second/mod.toml", "id = \"second\"\napi = 7\nclan_capacity = 27"),
        ("dependent/mod.toml", "id = \"dependent\"\napi = 1\nrequires = [\"expanded = 1\"]"),
    ]);
    let compile_folders = |paths: &[PathBuf]| {
        let compiled = compile(&dataset, resolve(paths).unwrap()).unwrap();
        gba_core::asset_pack::AssetPack::decode(&compiled.pack).unwrap()
    };
    let one = compile_folders(&[folder.path().join("expanded")]);
    let both = compile_folders(&[folder.path().into()]);
    assert_eq!(one.clan_capacity(), 27);
    assert_eq!(one.id(), both.id());
    assert_eq!(one.file().unwrap(), both.file().unwrap());
    let mut machine = gba_core::Machine::new(fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap());
    machine.bus.set_asset_pack(Some(std::sync::Arc::new(one))).unwrap();
    let expanded_state = machine.save_state().unwrap();
    let start = gba_core::rom_data::clan_save_assets::OVERFLOW;
    use gba_core::Bus;
    machine.bus.write8(start, 0x7d);
    assert_ne!(machine.bus.read8(0x0200_1940), 0x7d);

    set_enabled(folder.path(), "expanded", false).unwrap();
    set_enabled(folder.path(), "second", false).unwrap();
    let resolved = resolve(&[folder.path().into()]).unwrap();
    assert!(resolved.layers.is_empty());
    assert!(reasons(&resolved).contains("expanded"));
    let stock = compile_folders(&[folder.path().into()]);
    assert_eq!(stock.clan_capacity(), 24);
    machine.bus.set_asset_pack(Some(std::sync::Arc::new(stock))).unwrap();
    assert!(machine.load_state(&expanded_state).is_err());
}

#[test]
#[ignore = "requires the private exact EUR dataset"]
fn fifty_member_manifest_compiles_and_rejects_mixed_capacities() {
    let path = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
    let dataset = Dataset::open(Path::new(&path)).unwrap();
    let folder = folders(&[
        ("old/mod.toml", "id = \"old\"\napi = 7\nclan_capacity = 27"),
        ("wrong-api/mod.toml", "id = \"wrong-api\"\napi = 7\nclan_capacity = 50"),
        ("first/mod.toml", "id = \"first\"\nname = \"First\"\napi = 8\nclan_capacity = 50"),
        ("second/mod.toml", "id = \"second\"\napi = 8\nclan_capacity = 50\nrequires = [\"first = 1\"]"),
    ]);
    let compile_folders = |names: &[&str]| {
        let paths: Vec<_> = names.iter().map(|name| folder.path().join(name)).collect();
        resolve(&paths).and_then(|resolved| compile(&dataset, resolved))
    };
    assert!(check_new(&folder.path().join("wrong-api")).err().unwrap().contains("api = 8"));
    let first = compile_folders(&["first"]).unwrap().pack;
    assert_eq!(gba_core::asset_pack::AssetPack::decode(&first).unwrap().clan_capacity(), 50);
    assert_eq!(compile_folders(&["second", "first"]).unwrap().pack, first);
    assert!(compile_folders(&["second"]).err().unwrap().contains("needs the mod"));
    let error = compile_folders(&["first", "old"]).err().unwrap();
    assert!(error.contains("First") && error.contains("50") && error.contains("27"), "{error}");

    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/mods/clan-expansion-50");
    let sample = compile(&dataset, resolve(&[example]).unwrap()).unwrap();
    assert_eq!(sample.pack, first);
}

#[test]
#[ignore = "requires the EUR dataset and checked-out catalog mods"]
fn clan_expansion_compiles_with_each_catalog_mod() {
    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    let root = PathBuf::from(std::env::var_os("FFTA_CATALOG_TEST_MODS").unwrap());
    let clan = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/mods/clan-expansion-50");
    let mut failures = Vec::new();
    let ids = ["kdargel-a2-adventurers-rest", "mythril-clans", "napulitano", "no-laws", "perfect-world", "useful-treasures"];
    for id in ids {
        let result = resolve(&[clan.clone(), root.join(id)]).and_then(|resolved| compile(&dataset, resolved));
        match result {
            Ok(compiled) if compiled.conflicts.is_empty() && compiled.skipped.is_empty() => println!("{id}: PASS"),
            Ok(compiled) => failures.push(format!("{id}: {}", compiled.report())),
            Err(error) => failures.push(format!("{id}: {error}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));

    let paths: Vec<_> = ids.iter().map(|id| root.join(id)).collect();
    let combined = |paths: &[PathBuf]| {
        let compiled = compile(&dataset, resolve(paths).unwrap()).unwrap();
        assert!(compiled.skipped.is_empty(), "{}", compiled.report());
        compiled.conflicts
    };
    let baseline = combined(&paths);
    let with_clan: Vec<_> = std::iter::once(clan).chain(paths).collect();
    let expanded = combined(&with_clan);
    println!("Existing conflicts with all catalog mods: {baseline:?}");
    println!("Conflicts with clan expansion: {expanded:?}");
    assert_eq!(expanded, baseline);
}

#[test]
fn a_collection_is_ordered_by_its_relations() {
    let folder = folders(&[
        ("a/mod.toml", "id = \"a\"\nafter = [\"c\", \"absent\"]"),
        ("b/mod.toml", "id = \"b\"\nname = \"Second\"\nversion = \"1.2\"\nauthor = \"Someone\""),
        ("c/mod.toml", "id = \"c\"\nrequires = [\"b\"]"),
        ("notes/readme.md", "not a mod"),
    ]);
    let found = resolve(&[folder.path().into()]).unwrap();
    assert_eq!((order(&found), found.skipped.len()), (vec!["b", "c", "a"], 0));
    assert_eq!(found.layers[0].title(), "b (Second 1.2 by Someone)");
}

#[test]
fn the_list_chooses_mods_and_their_order() {
    let folder = folders(&[
        ("mods.toml", "enabled = [\"c\", \"a\", \"gone\"]"),
        ("a/mod.toml", "id = \"a\""),
        ("b/mod.toml", "broken ="),
        ("c/mod.toml", "id = \"c\""),
    ]);
    let found = resolve(&[folder.path().into()]).unwrap();
    assert_eq!(order(&found), ["c", "a"]);
    assert_eq!(reasons(&found), "gone: listed in mods.toml, but no folder has this id\n");
}

#[test]
fn unusable_mods_take_their_dependents_with_them() {
    let folder = folders(&[
        ("a/mod.toml", "id = \"a\"\nrequires = [\"b\"]"),
        ("b/mod.toml", "id = \"b\"\nrequires = [\"missing\"]"),
        ("c/mod.toml", "id = \"C!\""),
        ("d/mod.toml", "id = \"d\"\ngame = \"usa\""),
        ("e/mod.toml", "id = \"e\"\nincompatible = [\"f\"]"),
        ("f/mod.toml", "id = \"f\""),
        ("g/mod.toml", "id = \"f\""),
    ]);
    let found = resolve(&[folder.path().into()]).unwrap();
    assert_eq!(order(&found), ["f"]);
    for expected in [
        "b (Mod 1): needs the mod \"missing\"",
        "a (Mod 1): needs the mod \"b\"",
        "id may contain only a-z",
        "game must be \"eur\"",
        "e (Mod 1): cannot be used together with \"f\"",
        "g: another folder already has the id \"f\"",
    ] {
        assert!(reasons(&found).contains(expected), "{expected} not in:\n{}", reasons(&found));
    }
    let single = folder.path().join("b");
    assert!(resolve(&[single]).unwrap_err().contains("needs the mod \"missing\""));
}

#[test]
fn circles_and_repeated_mods_are_refused() {
    let folder = folders(&[
        ("a/mod.toml", "id = \"a\"\nafter = [\"b\"]"),
        ("b/mod.toml", "id = \"b\"\nafter = [\"a\"]"),
        ("plain/data/items.json", "{}"),
    ]);
    assert!(resolve(&[folder.path().into()]).unwrap_err().contains("a, b"));
    let plain = folder.path().join("plain");
    assert_eq!(order(&resolve(&[plain.clone()]).unwrap()), ["plain"]);
    assert!(resolve(&[plain.clone(), plain]).unwrap_err().contains("given twice"));
}

#[test]
fn new_item_ids_keep_their_owner_through_patches_and_collisions() {
    let manifest = |id: &str| Manifest { id: id.into(), ..Default::default() };
    let base = manifest("base");
    let patch = Manifest { requires: vec![Need::parse("base").unwrap()], ..manifest("patch") };
    let other = Manifest { after: vec!["base".into()], ..manifest("other") };
    let items = |json| serde_json::from_value::<NewItems>(json).unwrap();
    let one = items(serde_json::json!({"items": {"0601": {"name": "Sword"}}}));
    let two = items(serde_json::json!({"items": {"0601": {"values": {"attack": 9}}, "0602": {"name": "Shield"}}}));
    let mut owners = BTreeMap::new();
    claim_new_items(&mut owners, &base, &one).unwrap();
    // Load order alone does not permit a second claim, even with identical content.
    let errors = claim_new_items(&mut owners, &other, &one).unwrap_err();
    assert!(errors[0].contains(r#"item 0601: "other" and "base""#));
    assert!(claim_new_items(&mut owners, &other, &two).is_err());
    assert!(!owners.contains_key(&602));
    claim_new_items(&mut owners, &patch, &two).unwrap();
    assert_eq!(owners, BTreeMap::from([(601, "base"), (602, "patch")]));
}

#[test]
fn rumor_claims_respect_original_text_and_shared_title_slots() {
    use text_assets::Table;
    let titles = Table::from_name("strings/misc_labels").unwrap();
    let manifest = |id: &str| Manifest { id: id.into(), ..Default::default() };
    let base = manifest("base");
    let other = manifest("other");
    let patch = Manifest { requires: vec![Need::parse("base").unwrap()], ..manifest("patch") };
    let original = serde_json::json!({"rumors":{"0010":{"name":"Famfrit","told":false,"town":"any"}}});
    let text = |table, _, _| Ok(if table == titles { "Famfrit" } else { "dummy{wait}{clear}" }.to_string());
    let mut same = asset_files::FolderEdits::default();
    same.records.insert("rumors", BTreeMap::from([(10, BTreeMap::from([("told".into(), record_assets::Value::Flag(false))]))]));
    same.text.insert((Table::Archive(13), 0), BTreeMap::from([(10, "dummy{wait}{clear}".into())]));
    // The title is shared base-game text and does not alone declare a rumor.
    same.text.insert((titles, 0), BTreeMap::from([(11, "A different original label".into())]));
    let mut owners = BTreeMap::new();
    claim_new_rumors(&mut owners, &base, &same, &original, text).unwrap();
    assert!(owners.is_empty());
    same.text.get_mut(&(Table::Archive(13), 0)).unwrap().insert(10, "New rumor{wait}{clear}".into());
    claim_new_rumors(&mut owners, &base, &same, &original, text).unwrap();
    let mut title_only = asset_files::FolderEdits::default();
    title_only.text.insert((titles, 0), BTreeMap::from([(11, "Title".into())]));
    let explicit = Manifest { claims: Some(Claims { rumors: vec![10] }), ..other.clone() };
    let error = claim_new_rumors(&mut owners, &explicit, &title_only, &original, text).unwrap_err();
    assert!(error[0].contains(r#"rumor 0010: "other" and "base""#));
    let explicit_patch = Manifest { claims: explicit.claims.clone(), ..patch };
    claim_new_rumors(&mut owners, &explicit_patch, &title_only, &original, text).unwrap();
    assert_eq!(owners[&10], "base");
    // The first locale of a custom language starts from its declared base.
    let mut custom = asset_files::FolderEdits::default();
    custom.languages.push(gba_core::rom_data::new_language_assets::NewLanguage { code: "pt".into(), name: "Portuguese".into(), like: 0 });
    custom.text.insert((Table::Archive(13), text_assets::LOCALES.len()), BTreeMap::from([(14, "dummy{wait}{clear}".into())]));
    claim_new_rumors(&mut owners, &other, &custom, &original, text).unwrap();
    assert!(!owners.contains_key(&14));
    custom.text.get_mut(&(Table::Archive(13), text_assets::LOCALES.len())).unwrap().insert(14, "New text{wait}{clear}".into());
    claim_new_rumors(&mut owners, &other, &custom, &original, text).unwrap();
    assert_eq!(owners[&14], "other");
}

#[test]
fn explicit_rumor_claims_require_the_new_api_and_valid_unique_ids() {
    let text = |id, api, rumors| format!("id = \"{id}\"\napi = {api}\nname = \"Mod\"\nversion = \"1\"\ndescription = \"Test\"\n[claims]\nrumors = [{rumors}]");
    let folder = folders(&[
        ("old/mod.toml", &text("old", 4, "10")),
        ("unknown/mod.toml", &text("unknown", 5, "11")),
        ("duplicate/mod.toml", &text("duplicate", 5, "10, 10")),
        ("valid/mod.toml", &text("valid", 5, "10, 14")),
    ]);
    assert!(layer(&folder.path().join("old"), true).unwrap_err().contains("needs api = 5"));
    assert!(layer(&folder.path().join("unknown"), true).unwrap_err().contains("not a documented free rumor ID"));
    assert!(layer(&folder.path().join("duplicate"), true).unwrap_err().contains("listed twice"));
    assert_eq!(layer(&folder.path().join("valid"), true).unwrap().manifest.claims.unwrap().rumors, [10, 14]);
}

#[test]
fn explicit_rumor_requirements_validate_the_owner_and_number() {
    assert_eq!(rumor_requirement("base-mod:0010"), Ok(("base-mod", 10)));
    for bad in ["base:10", "base:0011", "base:0010:extra", "Bad:0010", ":0010"] {
        assert!(rumor_requirement(bad).is_err(), "{bad}");
    }
    let text = |id, api, list| format!("id = \"{id}\"\napi = {api}\nname = \"Mod\"\nversion = \"1\"\ndescription = \"Test\"\n[requires_assets]\nrumors = [{list}]");
    let folder = folders(&[
        ("old/mod.toml", &text("old", 4, "\"base:0010\"")),
        ("self/mod.toml", &text("self", 5, "\"self:0010\"")),
        ("duplicate/mod.toml", &text("duplicate", 5, "\"base:0010\", \"base:0010\"")),
        ("valid/mod.toml", &text("valid", 5, "\"base:0010\"")),
    ]);
    assert!(layer(&folder.path().join("old"), true).unwrap_err().contains("needs api = 5"));
    assert!(layer(&folder.path().join("self"), true).unwrap_err().contains("own mod"));
    assert!(layer(&folder.path().join("duplicate"), true).unwrap_err().contains("listed twice"));
    assert_eq!(layer(&folder.path().join("valid"), true).unwrap().manifest.requires_assets.unwrap().rumors, ["base:0010"]);
}

#[test]
fn fixed_asset_requirements_preserve_scoped_id_and_owner() {
    let cases = [
        (FixedAsset::Item, "base:0601", (601, 0), "base:0600"),
        (FixedAsset::Dialogue, "base:01:0095", (1, 95), "base:01:240"),
        (FixedAsset::SpriteFrame, "base:0001:0044", (1, 44), "base:1:0044"),
        (FixedAsset::BattleUnit, "base:0003:03", (3, 3), "base:0003:13"),
    ];
    for (kind, valid, (first, second), invalid) in cases {
        assert_eq!(kind.parse(valid), Ok(("base", first, second)));
        assert!(kind.parse(invalid).is_err(), "{invalid}");
    }
    assert!(FixedAsset::Dialogue.parse("base:50:0016").is_err());
    assert!(FixedAsset::Item.parse("bad-id!:0601").is_err());
    let folder = folders(&[
        ("base/mod.toml", "id = \"base\""),
        ("middle/mod.toml", "id = \"middle\"\nrequires = [\"base\"]"),
        ("user/mod.toml", "id = \"user\"\napi = 5\nname = \"Mod\"\nversion = \"1\"\ndescription = \"Test\"\nrequires = [\"middle\"]\n[requires_assets]\nitems = [\"base:0601\"]\nname = \"bad\""),
    ]);
    // Unknown nested keys must be diagnosed, not silently ignored.
    assert!(layer(&folder.path().join("user"), true).unwrap_err().contains("unknown field"));
}

#[test]
fn new_battle_units_are_owned_per_battle_and_require_direct_overrides() {
    let manifest = |id: &str| Manifest { id: id.into(), ..Default::default() };
    let base = manifest("base");
    let other = Manifest { after: vec!["base".into()], ..manifest("other") };
    let indirect = Manifest { requires: vec![Need::parse("middle").unwrap()], ..manifest("indirect") };
    let patch = Manifest { requires: vec![Need::parse("base").unwrap()], ..manifest("patch") };
    let battles = |value| serde_json::from_value::<battle_assets::BattleEdits>(value).unwrap();
    let first = battles(serde_json::json!({"1":{"units":{"02":{"x":1},"03":{"job":0}}}}));
    let conflict = battles(serde_json::json!({"1":{"units":{"03":{"y":1}}},"2":{"units":{"03":{"job":0}}}}));
    let mut owners = BTreeMap::new();
    claim_new_battle_units(&mut owners, &base, &first, |_| Some(2)).unwrap();
    let error = claim_new_battle_units(&mut owners, &other, &conflict, |_| Some(2)).unwrap_err();
    assert!(error[0].contains(r#"battle 0001 unit 03: "other" and "base""#));
    assert!(!owners.contains_key(&(2, 3))); // no partial claims after a collision
    assert!(claim_new_battle_units(&mut owners, &indirect, &conflict, |_| Some(2)).is_err());
    claim_new_battle_units(&mut owners, &patch, &conflict, |_| Some(2)).unwrap();
    assert_eq!(owners, BTreeMap::from([((1, 3), "base"), ((2, 3), "patch")]));
}

#[test]
fn battle_units_inherit_only_required_new_units_and_keep_partial_changes() {
    let data = |units: Value| serde_json::json!({"schema":"ffta-battles-1","battles":{"0001":{"units":units}}}).to_string();
    let folder = folders(&[
        ("base/mod.toml", "id = \"base\""),
        ("base/data/battles.json", &data(serde_json::json!({"01":{"x":9},"03":{"job":0,"x":1,"y":2}}))),
        ("middle/mod.toml", "id = \"middle\"\nrequires = [\"base\"]"),
        ("middle/data/battles.json", &data(serde_json::json!({"03":{"x":3}}))),
        ("other/mod.toml", "id = \"other\""),
        ("other/data/battles.json", &data(serde_json::json!({"04":{"job":0,"x":7,"y":8}}))),
        ("user/mod.toml", "id = \"user\"\nrequires = [\"middle\"]\nafter = [\"other\"]"),
        ("user/data/battles.json", &data(serde_json::json!({"03":{"y":4},"05":{"job":0,"x":5,"y":6}}))),
    ]);
    let mods = resolve(&[folder.path().into()]).unwrap();
    let contents: Vec<_> = mods.layers.iter().map(|layer| layer.read().unwrap()).collect();
    let at = mods.layers.iter().position(|layer| layer.manifest.id == "user").unwrap();
    let mut edits = asset_files::parse(&contents[at]).unwrap();
    dependency_battle_units(&mods, &contents, at, &mut edits, |_| Some(2)).unwrap();
    let units = &edits.battles[&1].units;
    assert_eq!(serde_json::to_value(&units["03"]).unwrap(), serde_json::json!({"job":0,"x":3,"y":4}));
    assert!(units.contains_key("05") && !units.contains_key("01") && !units.contains_key("04"));
}

#[test]
fn new_sprite_frames_are_scoped_by_sheet_and_preserve_original_edits() {
    let image = |pixels| Image { width: 4, height: 2, colors: vec![[0,0,0], [248,0,0], [96,0,96]], pixels };
    // Two 2x1 frames per row: 0 is original, 1..3 are new.
    let original = image(vec![1,0,0,0, 0,0,0,0]);
    let edited = image(vec![1,1,1,0, 2,0,0,1]);
    let frames = new_sprite_frames(&edited, &original, (2,1), 1);
    assert_eq!(frames, BTreeSet::from([1, 3])); // purple outside is not a drawing
    let manifest = |id: &str| Manifest { id: id.into(), ..Default::default() };
    let base = manifest("base");
    let other = Manifest { after: vec!["base".into()], ..manifest("other") };
    let patch = Manifest { requires: vec![Need::parse("base").unwrap()], ..manifest("patch") };
    let mut owners = BTreeMap::new();
    claim_new_sprite_frames(&mut owners, &base, &BTreeSet::from([(1,1), (1,3)])).unwrap();
    let errors = claim_new_sprite_frames(&mut owners, &other, &BTreeSet::from([(1,1), (2,1)])).unwrap_err();
    assert!(errors[0].contains(r#"graphics/sprites/0001.png frame 0001: "other" and "base""#));
    assert!(!owners.contains_key(&(2,1)));
    claim_new_sprite_frames(&mut owners, &patch, &BTreeSet::from([(1,1), (2,1)])).unwrap();
    assert_eq!((owners[&(1,1)], owners[&(2,1)]), ("base", "patch"));
}

#[test]
fn new_sound_instrument_ids_are_owned_per_set_even_when_equal() {
    let manifest = |id: &str| Manifest { id: id.into(), ..Default::default() };
    let base = manifest("base");
    let other = manifest("other");
    let patch = Manifest { requires: vec![Need::parse("base").unwrap()], ..manifest("patch") };
    let ordered = Manifest { after: vec!["base".into()], ..manifest("ordered") };
    let instruments = |value| serde_json::from_value::<instrument_assets::Instruments>(value).unwrap();
    let original = instruments(serde_json::json!({"sounds_1": {"0000":{"sample":0}}}));
    let first = instruments(serde_json::json!({"sounds_1":{"0000":{"attack":2},"0019":{"sample":0}}}));
    let conflict = instruments(serde_json::json!({"sounds_1":{"0019":{"sample":0}},"sounds_2":{"0019":{"sample":0}}}));
    let mut owners = BTreeMap::new();
    claim_new_sound_instruments(&mut owners, &base, &first, &original).unwrap();
    let error = claim_new_sound_instruments(&mut owners, &other, &conflict, &original).unwrap_err();
    assert!(error[0].contains(r#"sounds_1 0019: "other" and "base""#));
    assert!(!owners.contains_key(&("sounds_2".into(), "0019".into())));
    claim_new_sound_instruments(&mut owners, &patch, &conflict, &original).unwrap();
    claim_new_sound_instruments(&mut owners, &ordered, &first, &original).unwrap();
    assert_eq!(owners[&(String::from("sounds_1"), String::from("0019"))], "base");
    assert_eq!(owners[&(String::from("sounds_2"), String::from("0019"))], "patch");
    assert!(!owners.contains_key(&("sounds_1".into(), "0000".into())));
}

#[test]
fn sound_instrument_dependencies_supply_new_entries_without_unrelated_ones() {
    let data = |entries: Value| serde_json::json!({"schema":"ffta-instruments-1","instruments":{"sounds_1":entries}}).to_string();
    let folder = folders(&[
        ("base/mod.toml", "id = \"base\""),
        ("base/data/instruments.json", &data(serde_json::json!({"0019":{"sample":0},"0025":{"sample":1}}))),
        ("middle/mod.toml", "id = \"middle\"\nrequires = [\"base\"]"),
        ("middle/data/instruments.json", &data(serde_json::json!({"0019":{"attack":20}}))),
        ("other/mod.toml", "id = \"other\""),
        ("other/data/instruments.json", &data(serde_json::json!({"0027":{"sample":2}}))),
        ("user/mod.toml", "id = \"user\"\nrequires = [\"middle\"]\nafter = [\"other\"]"),
        ("user/data/instruments.json", &data(serde_json::json!({"0057":{"notes":[{"from":0,"to":127,"instrument":19}]}}))),
    ]);
    let mods = resolve(&[folder.path().into()]).unwrap();
    let contents: Vec<_> = mods.layers.iter().map(|layer| layer.read().unwrap()).collect();
    let at = mods.layers.iter().position(|layer| layer.manifest.id == "user").unwrap();
    let mut edits = asset_files::parse(&contents[at]).unwrap();
    dependency_sound_instruments(&mods, &contents, at, &instrument_assets::Instruments::new(), &mut edits).unwrap();
    let sounds = &edits.audio.instruments["sounds_1"];
    assert_eq!((sounds["0019"].sample, sounds["0019"].attack), (Some(0), Some(20)));
    assert!(sounds.contains_key("0025") && sounds.contains_key("0057") && !sounds.contains_key("0027"));
    let mut replacement = sounds["0019"].clone();
    let edit: instrument_assets::Instrument = serde_json::from_value(serde_json::json!({"square":"25%"})).unwrap();
    overlay_instrument(&mut replacement, &edit);
    assert!(replacement.sample.is_none() && replacement.square.is_some());
}

#[test]
fn new_dialogue_ids_are_scoped_by_bank_and_owned_across_languages() {
    use text_assets::Table::Dialogue;
    let manifest = |id: &str| Manifest { id: id.into(), ..Default::default() };
    let base = manifest("base");
    let translation = Manifest { requires: vec![Need::parse("base").unwrap()], ..manifest("translation") };
    let other = Manifest { after: vec!["base".into()], ..manifest("other") };
    let indirect = Manifest { requires: vec![Need::parse("translation").unwrap()], ..manifest("indirect") };
    let lines = |pairs: &[((usize, usize), &[(usize, &str)])]| -> text_assets::Edits {
        pairs.iter().map(|((bank, language), entries)| {
            ((Dialogue(*bank), *language), entries.iter().map(|(line, text)| (*line, text.to_string())).collect())
        }).collect()
    };
    let count = |bank| if bank == 1 { 100 } else { 80 };
    let mut owners = BTreeMap::new();
    let original_and_new = lines(&[((1, 0), &[(99, "original"), (100, "new")]), ((1, 1), &[(100, "nouveau")])]);
    claim_new_dialogue(&mut owners, &base, &original_and_new, count).unwrap();
    assert_eq!(owners, BTreeMap::from([((1, 100), "base")]));

    // Same line in another locale is still the same identity; even identical
    // content or an ordering-only relationship does not authorize a claim.
    let conflicting = lines(&[((1, 2), &[(100, "new")]), ((2, 0), &[(100, "independent")])]);
    let error = claim_new_dialogue(&mut owners, &other, &conflicting, count).unwrap_err();
    assert!(error[0].contains(r#"dialogue/bank_01 line 0100: "other" and "base""#));
    assert!(!owners.contains_key(&(2, 100))); // no partial claim on failure
    assert!(claim_new_dialogue(&mut owners, &indirect, &conflicting, count).is_err());
    claim_new_dialogue(&mut owners, &translation, &conflicting, count).unwrap();
    assert_eq!(owners[&(1, 100)], "base");
    assert_eq!(owners[&(2, 100)], "translation");

    // Any mod can edit an original line, and the same number in another bank
    // is a different identity.
    let separate = lines(&[((1, 0), &[(99, "original edit")]), ((3, 0), &[(100, "separate")])]);
    claim_new_dialogue(&mut owners, &other, &separate, count).unwrap();
    assert_eq!(owners[&(3, 100)], "other");
}

#[test]
fn item_references_see_only_required_mods_and_their_dependencies() {
    let json = |number: &str| format!(r#"{{"schema":"ffta-new-items-1","items":{{"{number}":{{"like":"0001","name":"Test"}}}}}}"#);
    let folder = folders(&[
        ("base/mod.toml", "id = \"base\""),
        ("base/data/new_items.json", &json("0601")),
        ("middle/mod.toml", "id = \"middle\"\nrequires = [\"base\"]"),
        ("other/mod.toml", "id = \"other\""),
        ("other/data/new_items.json", &json("0602")),
        ("user/mod.toml", "id = \"user\"\nrequires = [\"middle\"]\nafter = [\"other\"]"),
        ("user/data/new_items.json", &json("0603")),
    ]);
    let mods = resolve(&[folder.path().into()]).unwrap();
    let contents: Vec<_> = mods.layers.iter().map(|layer| layer.read().unwrap()).collect();
    let at = mods.layers.iter().position(|layer| layer.manifest.id == "user").unwrap();
    let mut edits = asset_files::parse(&contents[at]).unwrap();
    dependency_items(&mods, &contents, at, &mut edits).unwrap();
    assert_eq!(edits.new_items.numbers(), BTreeSet::from([601, 603]));
}

#[test]
fn partial_item_overrides_keep_the_required_mods_fields() {
    let data = |value: Value| serde_json::json!({"schema":"ffta-new-items-1","items":{"0601":value}}).to_string();
    let folder = folders(&[
        ("base/mod.toml", "id = \"base\""),
        ("base/data/new_items.json", &data(serde_json::json!({"like":"0001","name":"Example","values":{"attack":40,"defense":1}}))),
        ("patch/mod.toml", "id = \"patch\"\nrequires = [\"base\"]"),
        ("patch/data/new_items.json", &data(serde_json::json!({"values":{"defense":3}}))),
    ]);
    let mods = resolve(&[folder.path().into()]).unwrap();
    let contents: Vec<_> = mods.layers.iter().map(|layer| layer.read().unwrap()).collect();
    let at = mods.layers.iter().position(|layer| layer.manifest.id == "patch").unwrap();
    let mut edits = asset_files::parse(&contents[at]).unwrap();
    dependency_items(&mods, &contents, at, &mut edits).unwrap();
    let item = &edits.new_items.items["0601"];
    assert_eq!((item.like.as_str(), item.name.as_str(), item.values.attack, item.values.defense), ("0001", "Example", Some(40), Some(3)));

    // Explicitly empty is an edit, not an absent field to fill silently.
    let mut altered = contents.clone();
    altered[at].insert("data/new_items.json".into(), data(serde_json::json!({"name":""})).into_bytes());
    let mut edits = asset_files::parse(&altered[at]).unwrap();
    dependency_items(&mods, &altered, at, &mut edits).unwrap();
    assert!(edits.new_items.items["0601"].name.is_empty());
}

#[test]
fn qualified_effect_install_check_defers_dependency_contents() {
    let ability = r#"{"schema":"ffta-abilities-1","abilities":{"0005":{"effect_1":"base:venom"}}}"#;
    let folder = folders(&[
        ("user/mod.toml", "id = \"user\"\napi = 4\nrequires = [\"base\"]"),
        ("user/data/abilities.json", ability),
        ("old/mod.toml", "id = \"old\"\napi = 3\nrequires = [\"base\"]"),
        ("old/data/abilities.json", ability),
        ("unrelated/mod.toml", "id = \"unrelated\"\napi = 4"),
        ("unrelated/data/abilities.json", ability),
    ]);
    assert!(check_new(&folder.path().join("user")).is_ok());
    assert!(check_new(&folder.path().join("old")).err().unwrap().contains("API 4"));
    assert!(check_new(&folder.path().join("unrelated")).err().unwrap().contains("without a required mod"));
}

#[test]
fn qualified_effect_override_install_check_requires_the_direct_owner() {
    let effects = r#"{"schema":"ffta-effects-1","effects":{"0002":{"action":"damage"},"base:venom":{"action":"poison"},"base:frost":{"target":"user"}}}"#;
    let folder = folders(&[
        ("patch/mod.toml", "id = \"patch\"\napi = 4\nrequires = [\"base\"]"),
        ("patch/data/effects.json", effects),
        ("old/mod.toml", "id = \"old\"\napi = 3\nrequires = [\"base\"]"),
        ("old/data/effects.json", effects),
        ("indirect/mod.toml", "id = \"indirect\"\napi = 4\nrequires = [\"middle\"]"),
        ("indirect/data/effects.json", effects),
    ]);
    assert!(check_new(&folder.path().join("patch")).is_ok());
    assert!(check_new(&folder.path().join("old")).err().unwrap().contains("API 4"));
    assert!(check_new(&folder.path().join("indirect")).err().unwrap().contains("directly"));
}

#[test]
fn a_qualified_effect_override_can_restore_a_base_value() {
    let original = r#"{"schema":"s","effects":{"0209":{"action":"poison","chance":"hit"}}}"#;
    let base = r#"{"schema":"s","effects":{"0209":{"action":"damage","chance":"always"}}}"#;
    let patch = r#"{"schema":"s","effects":{"0209":{"action":"poison"}}}"#;
    let mods = vec![
        ("base".to_string(), Files::from([("data/effects.json".into(), base.as_bytes().to_vec())])),
        ("patch".to_string(), Files::from([("data/effects.json".into(), patch.as_bytes().to_vec())])),
    ];
    let explicit = BTreeMap::from([("patch".to_string(), BTreeSet::from([209]))]);
    let (result, _) = merge_with_overrides(mods, |_| Ok(original.as_bytes().to_vec()), |_| Ok(None), &explicit).unwrap();
    let effects: Value = serde_json::from_slice(&result["data/effects.json"]).unwrap();
    assert_eq!(effects["effects"]["0209"], serde_json::json!({"action":"poison","chance":"always"}));
}

const ORIGINAL: &str = r#"{"schema":"s","items":{"0001":{"price":10,"attack":1},"0002":{"price":20}}}"#;
fn combine(original: &str, name: &str, mods: &[(&str, &str)]) -> (Option<Value>, Vec<String>) {
    let mods = mods
        .iter()
        .map(|(id, content)| (id.to_string(), Files::from([(name.to_string(), content.as_bytes().to_vec())])))
        .collect();
    let (files, conflicts) = merge(mods, |_| Ok(original.as_bytes().to_vec()), |_| Ok(None)).unwrap();
    (files.get(name).map(|bytes| serde_json::from_slice(bytes).unwrap()), conflicts)
}

#[test]
fn mods_combine_field_by_field() {
    // The second mod contains the whole export and changes one value.
    let whole = ORIGINAL.replace("\"attack\":1", "\"attack\":9");
    let (merged, conflicts) = combine(
        ORIGINAL,
        "data/items.json",
        &[("one", r#"{"schema":"s","items":{"0001":{"price":11}}}"#), ("two", &whole)],
    );
    assert_eq!(merged.unwrap(), serde_json::json!({"schema":"s","items":{"0001":{"price":11,"attack":9}}}));
    assert!(conflicts.is_empty());
    assert_eq!(combine(ORIGINAL, "data/items.json", &[("one", ORIGINAL), ("two", ORIGINAL)]).0, None);
}

#[test]
fn the_later_mod_wins_and_the_conflict_is_reported() {
    let price = |value| format!(r#"{{"schema":"s","items":{{"0001":{{"price":{value}}}}}}}"#);
    let mods = [("one", price(11)), ("two", price(12)), ("three", price(12))];
    let mods: Vec<_> = mods.iter().map(|(id, text)| (*id, text.as_str())).collect();
    let (merged, conflicts) = combine(ORIGINAL, "data/items.json", &mods);
    assert_eq!(merged.unwrap()["items"]["0001"]["price"], 12);
    assert_eq!(conflicts, ["data/items.json items 0001 price: two replaces one"]);
}

#[test]
fn palettes_combine_color_by_color() {
    let palette = |mode: &str, at: usize, color: &str| {
        let mut colors = vec!["#000000"; 16];
        colors[at] = color;
        serde_json::json!({"schema":"p","palettes":{"blue":{mode:colors}}}).to_string()
    };
    let original = palette("tv", 1, "#000000");
    let mods = [("one", palette("tv", 1, "#111111")), ("two", palette("tv", 2, "#222222"))];
    let both: Vec<_> = mods.iter().map(|(id, text)| (*id, text.as_str())).collect();
    let (merged, conflicts) = combine(&original, "data/palettes.json", &both);
    let tv = merged.unwrap()["palettes"]["blue"]["tv"].clone();
    assert_eq!((&tv[1], &tv[2], conflicts.len()), (&"#111111".into(), &"#222222".into(), 0));
    // A later `all` replaces what an earlier mod did to single modes.
    let all = palette("all", 3, "#333333");
    let (merged, conflicts) = combine(&original, "data/palettes.json", &[both[0], ("two", &all)]);
    let blue = merged.unwrap()["palettes"]["blue"].clone();
    assert!(blue.get("tv").is_none() && blue["all"][3] == "#333333");
    assert_eq!(conflicts, ["data/palettes.json palettes blue tv: two replaces one"]);
}

#[test]
fn the_menu_turns_mods_on_and_off() {
    let folder = folders(&[
        ("a/mod.toml", "id = \"a\"\nname = \"First\"\ndescription = \"Does things.\""),
        ("b/mod.toml", "id = \"b\""),
        ("c/mod.toml", "broken ="),
    ]);
    let path = folder.path();
    let state = || installed(path).unwrap().iter().map(|m| format!("{}{}", m.id, if m.enabled { "+" } else { "-" })).collect::<String>();
    // Without a list everything is active.
    assert_eq!(state(), "a+b+c+");
    let mods = installed(path).unwrap();
    let first = &mods[0];
    assert_eq!((first.title.as_str(), first.label.as_str(), first.description.as_str(), &first.problem), ("a (First 1)", "First 1", "Does things.", &None));
    assert!(mods[2].problem.as_ref().unwrap().contains("mod.toml"));
    set_enabled(path, "a", false).unwrap();
    assert_eq!(state(), "b+a-c-");
    set_enabled(path, "a", true).unwrap();
    assert_eq!(state(), "b+a+c-");
    assert_eq!(order(&resolve(&[path.into()]).unwrap()), ["b", "a"]);
    move_mod(path, "a", false).unwrap();
    assert_eq!((state().as_str(), order(&resolve(&[path.into()]).unwrap())), ("a+b+c-", vec!["a", "b"]));
    // The first cannot go further, and one that is off has no place.
    move_mod(path, "a", false).unwrap();
    move_mod(path, "c", true).unwrap();
    assert_eq!(state(), "a+b+c-");
    move_mod(path, "a", true).unwrap();
    assert_eq!(state(), "b+a+c-");
    set_enabled(path, "b", false).unwrap();
    set_enabled(path, "a", false).unwrap();
    assert_eq!((state().as_str(), resolve(&[path.into()]).unwrap().layers.len()), ("a-b-c-", 0));
    assert_eq!(installed(&path.join("absent")).unwrap(), []);
}

#[test]
fn the_report_tells_why_a_mod_is_not_in_use() {
    let skipped = vec![("a (First)".to_string(), vec!["one".to_string(), "two".to_string()]), ("b".into(), vec!["three".into()])];
    let report = Compiled { skipped, ..Default::default() }.report();
    assert_eq!(super::skipped(&report, "a (First)").as_deref(), Some("one; two"));
    assert_eq!((super::skipped(&report, "b").as_deref(), super::skipped(&report, "c")), (Some("three"), None));
}

#[test]
fn the_report_lists_item_owners_in_numeric_order() {
    let result = Compiled {
        item_owners: BTreeMap::from([(602, "patch".into()), (601, "base".into())]),
        ..Default::default()
    };
    assert_eq!(result.report(), "New item 0601: owner base\nNew item 0602: owner patch\n");
}

#[test]
fn a_game_with_mods_has_its_own_save() {
    let save = |name: &str| save_path(Path::new(name), "");
    assert_eq!(save("saves/ffta.sav"), Path::new("saves/ffta-mods.sav"));
    assert_eq!(save("ffta-slot-02.sav"), Path::new("ffta-slot-02-mods.sav"));
    assert_eq!(save("ffta-mods.sav"), Path::new("ffta-mods.sav"));
}

#[test]
fn mods_draw_different_letters_of_one_sheet() {
    let name = "graphics/font/0001.png";
    let plain = Image { width: 256, height: 256, colors: vec![[0; 3], [248; 3], [32; 3]], pixels: vec![0; 256 * 256] };
    let drawn = |places: &[usize], number| {
        let mut image = plain.clone();
        places.iter().for_each(|at| image.pixels[*at] = number);
        image
    };
    let combine = |mods: [(&str, Image); 2]| {
        let mods = mods.map(|(id, image)| (id.to_string(), Files::from([(name.into(), asset_images::encode(&image).unwrap())])));
        let (files, conflicts) = merge(mods.into(), |_| asset_images::encode(&plain), |_| Ok(Some((16, 8)))).unwrap();
        (asset_images::decode(&files[name]).unwrap(), conflicts)
    };
    // The second one lists its colors in another order.
    let mut second = drawn(&[20], 1);
    second.colors.swap(1, 2);
    let (merged, conflicts) = combine([("one", drawn(&[0, 40], 1)), ("two", second.clone())]);
    assert!(conflicts.is_empty());
    let mut expected = drawn(&[0, 40], 1);
    expected.pixels[20] = 2;
    assert!(merged.looks_like(&expected));

    let (merged, conflicts) = combine([("one", drawn(&[0, 17], 1)), ("two", second)]);
    assert_eq!(conflicts, [format!("{name} row 0 column 1: two replaces one")]);
    assert_eq!((merged.pixels[0], merged.pixels[17]), (1, 0));

    // A part is 16 pixels wide and 8 high. Only the first conflicts are listed.
    let many: Vec<usize> = (0..7).map(|row| row * 8 * 256).collect();
    let (_, conflicts) = combine([("one", drawn(&many, 1)), ("two", drawn(&many, 2))]);
    assert_eq!((conflicts.len(), conflicts[3].as_str()), (5, "graphics/font/0001.png row 3 column 0: two replaces one"));
    assert_eq!(conflicts[4], format!("{name}: two replaces 3 more parts"));
}

#[test]
fn mods_add_frames_and_steps_to_one_sprite() {
    let name = "graphics/sprites/0001.png";
    let plain = Image { width: 8, height: 4, colors: vec![[0; 3], [248; 3], [32; 3]], pixels: vec![0; 32] };
    let drawn = |height, at: usize, number| {
        let mut image = plain.clone();
        image.grow(height);
        image.pixels[at] = number;
        image
    };
    // The first mod draws in the third row, the second in an original frame and the second row.
    let mut second = drawn(8, 4, 2);
    second.pixels[32] = 1;
    let mods = [("one", drawn(12, 64, 1)), ("two", second)];
    let mods = mods.map(|(id, image)| (id.to_string(), Files::from([(name.into(), asset_images::encode(&image).unwrap())])));
    let (files, conflicts) = merge(mods.into(), |_| asset_images::encode(&plain), |_| Ok(Some((4, 4)))).unwrap();
    let merged = asset_images::decode(&files[name]).unwrap();
    assert!(conflicts.is_empty());
    assert_eq!((merged.height, merged.pixels[4], merged.pixels[32], merged.pixels[64]), (12, 2, 1, 1));

    let name = "data/animations/0001.json";
    let original = r#"{"schema":"s","actions":{"00":{"front":[{"time":1}]},"01":{"same_as":"00"}}}"#;
    let own = r#"{"schema":"s","actions":{"01":{"front":[{"time":2}]}}}"#;
    let same = r#"{"schema":"s","actions":{"01":{"same_as":"02"}}}"#;
    let (merged, conflicts) = combine(original, name, &[("one", same), ("two", own)]);
    assert_eq!(merged.unwrap()["actions"], serde_json::json!({"01":{"front":[{"time":2}]}}));
    assert_eq!(conflicts, ["data/animations/0001.json actions 01 front: two replaces one"]);
    let (merged, _) = combine(original, name, &[("one", own), ("two", same)]);
    assert_eq!(merged.unwrap()["actions"], serde_json::json!({"01":{"same_as":"02"}}));

    let name = "data/events/0002.json";
    let original = r#"{"schema":"s","event":{"texts":"a","same_as":"0001"}}"#;
    let own = r#"{"schema":"s","event":{"texts":"b","commands":[{"do":"end"}]}}"#;
    let same = r#"{"schema":"s","event":{"texts":"a","same_as":"0003"}}"#;
    let (merged, conflicts) = combine(original, name, &[("one", own), ("two", same)]);
    assert_eq!(merged.unwrap()["event"], serde_json::json!({"texts":"b","same_as":"0003"}));
    assert_eq!(conflicts, ["data/events/0002.json event same_as: two replaces one"]);
}

#[test]
fn files_of_one_song_do_not_mix() {
    let mods = vec![
        ("first".to_string(), Files::from([("audio/songs/0011.wav".into(), vec![1]), ("audio/songs/0011_intro.wav".into(), vec![2])])),
        ("second".to_string(), Files::from([("audio/songs/0011.wav".into(), vec![3]), ("audio/samples/0001.wav".into(), vec![4])])),
    ];
    let (files, conflicts) = merge(mods, |_| Ok(vec![4]), |_| Ok(None)).unwrap();
    assert_eq!(files, Files::from([("audio/songs/0011.wav".into(), vec![3])]));
    assert_eq!(conflicts, ["audio/songs/0011: second replaces first"]);

    // Notes take the place of a recording, unless they are the original ones.
    let notes = |bytes| ("notes".to_string(), Files::from([("audio/songs/0011.mid".into(), vec![bytes])]));
    let recording = ("recording".to_string(), Files::from([("audio/songs/0011.wav".into(), vec![3])]));
    let merge = |mods| merge(mods, |_| Ok(vec![4]), |_| Ok(None)).unwrap();
    assert_eq!(merge(vec![recording.clone(), notes(4)]), (recording.1.clone(), vec![]));
    let (files, conflicts) = merge(vec![recording, notes(5)]);
    assert_eq!((files, conflicts), (notes(5).1, vec!["audio/songs/0011: notes replaces recording".to_string()]));
}

#[test]
fn new_languages_of_several_mods_have_no_original() {
    let language = |name: &str| format!(r#"{{"schema":"ffta-language-1","name":"{name}","like":"es"}}"#).into_bytes();
    let names = |entries: &str| format!(r#"{{"schema":"ffta-text-1","locale":"pt","table":"strings/names","entries":{entries}}}"#).into_bytes();
    let mods = vec![
        ("one".to_string(), Files::from([
            ("text/pt/language.json".into(), language("Portugues")),
            ("text/pt/language.png".into(), vec![1]),
            ("text/pt/strings/names.json".into(), names(r#"{"0485":"Pocao"}"#)),
        ])),
        ("two".to_string(), Files::from([
            ("text/eo/language.json".into(), language("Esperanto")),
            ("text/pt/strings/names.json".into(), names(r#"{"0490":"Antidoto"}"#)),
        ])),
    ];
    let (files, conflicts) = merge(mods, |name| Err(format!("{name} has no original")), |_| Ok(None)).unwrap();
    assert_eq!(conflicts, Vec::<String>::new());
    assert_eq!((files["text/pt/language.json"].clone(), files["text/pt/language.png"].clone()), (language("Portugues"), vec![1]));
    assert_eq!(files["text/eo/language.json"], language("Esperanto"));
    let text: serde_json::Value = serde_json::from_slice(&files["text/pt/strings/names.json"]).unwrap();
    assert_eq!((&text["locale"], &text["entries"]), (&"pt".into(), &serde_json::json!({"0485":"Pocao","0490":"Antidoto"})));
}

#[test]
fn an_instrument_keeps_one_kind_of_sound() {
    let name = "data/instruments.json";
    let original = r#"{"schema":"s","instruments":{"songs":{"0002":{"sample":0,"attack":255}}}}"#;
    let wave = r#"{"schema":"s","instruments":{"songs":{"0002":{"square":"50%","attack":1}}}}"#;
    let other = r#"{"schema":"s","instruments":{"songs":{"0002":{"sample":5}}}}"#;
    let (merged, conflicts) = combine(original, name, &[("one", other), ("two", wave)]);
    assert_eq!(merged.unwrap()["instruments"]["songs"]["0002"], serde_json::json!({"square":"50%","attack":1}));
    assert_eq!(conflicts, ["data/instruments.json instruments songs 0002 square: two replaces one"]);
}

#[test]
fn new_samples_have_no_original_and_the_soundfont_is_left_out() {
    let files = Files::from([("audio/samples/0300.wav".into(), vec![4]), (audio_assets::SOUNDFONT_FILE.into(), vec![5])]);
    let (files, conflicts) = merge(vec![("one".into(), files)], |_| Err("no such sample".into()), |_| Ok(None)).unwrap();
    assert_eq!((files, conflicts), (Files::from([("audio/samples/0300.wav".into(), vec![4])]), vec![]));
}

#[test]
fn the_api_level_is_checked_before_the_other_fields() {
    let folder = folders(&[
        ("a/mod.toml", "id = \"a\"\napi = 99\nfield_of_the_future = 1"),
        ("b/mod.toml", "id = \"b\"\ndescription = \" \""),
        ("c/mod.toml", "id = \"c\"\napi = 1\nname = \"C\"\nversion = \"1.2\"\ndescription = \"Fine\"\nchanges = [\"items\"]"),
        ("d/mod.toml", "id = \"d\"\nrequires = [\"c >= 1.10\"]"),
        ("e/mod.toml", "id = \"e\"\nrequires = [\"c >= 1.2.0\"]"),
        ("f/mod.toml", "id = \"f\"\nchanges = [\"everything\"]"),
        ("g/mod.toml", "id = \"g\"\nrequires = [\"c = 1.2\"]\nincompatible = [\"c > 1.2\"]"),
        ("h/mod.toml", "id = \"h\"\nincompatible = [\"c < 2\"]"),
        ("i/mod.toml", "id = \"i\"\nversion = \"1.0-beta\""),
        ("j/mod.toml", "id = \"j\"\nafter = [\"j\"]"),
        ("k/mod.toml", "# id\nid = \"k\"\nname = \"K\""),
        (".previous/c/mod.toml", "id = \"c\""),
    ]);
    let found = resolve(&[folder.path().into()]).unwrap();
    assert_eq!(order(&found), ["c", "e", "g"]);
    for expected in [
        &format!("it needs mod API 99, but this game has {}; update the game", mod_info::MOD_API),
        "description is empty",
        "d (Mod 1): needs the mod \"c\" >= 1.10, but it is 1.2",
        "h (Mod 1): cannot be used together with \"c\" < 2",
        "\"1.0-beta\" is not a version",
        "it names itself",
        &format!("does not say which mod API it uses; this game has api = {}", mod_info::MOD_API),
        "\"everything\" is not an area",
    ] {
        assert!(reasons(&found).contains(expected), "{expected}: {}", reasons(&found));
    }
}

#[test]
fn api_namespace_manifest_fields_require_their_contract() {
    let folder = folders(&[
        ("claims/mod.toml", "id = \"claims\"\napi = 5\nname = \"Claims\"\nversion = \"1\"\ndescription = \"Test\"\n[claims]\nrumors = []"),
        ("low-claims/mod.toml", "id = \"low-claims\"\napi = 4\nname = \"Low claims\"\nversion = \"1\"\ndescription = \"Test\"\n[claims]\nrumors = []"),
        ("assets/mod.toml", "id = \"assets\"\napi = 5\nname = \"Assets\"\nversion = \"1\"\ndescription = \"Test\"\n[requires_assets]\nitems = [\"base:0601\"]"),
        ("low-assets/mod.toml", "id = \"low-assets\"\napi = 4\nname = \"Low assets\"\nversion = \"1\"\ndescription = \"Test\"\n[requires_assets]\nitems = [\"base:0601\"]"),
    ]);

    check_manifest(&toml_file::<Manifest>(&folder.path().join("claims/mod.toml")).unwrap()).unwrap();
    check_manifest(&toml_file::<Manifest>(&folder.path().join("assets/mod.toml")).unwrap()).unwrap();
    assert_eq!(check_manifest(&toml_file::<Manifest>(&folder.path().join("low-claims/mod.toml")).unwrap()), Err("claims needs api = 5 or later".into()));
    assert_eq!(check_manifest(&toml_file::<Manifest>(&folder.path().join("low-assets/mod.toml")).unwrap()), Err("requires_assets needs api = 5 or later".into()));
}

#[test]
fn category_resolvers_use_namespace_contracts() {
    let items = serde_json::from_value::<NewItems>(serde_json::json!({"items": {"0601": {"name": "Sword"}}})).unwrap();
    let low_item = Manifest { id: "low-item".into(), api: 1, ..Default::default() };
    let error = claim_new_items(&mut BTreeMap::new(), &low_item, &items).unwrap_err();
    assert_eq!(error, ["new-item namespace needs mod API 2 or later, but this mod declares 1"]);

    let rumor = Manifest { id: "low-rumor".into(), api: 1, ..Default::default() };
    assert!(namespace_contract(&rumor, "rumor").is_err());

    let language = Manifest { id: "low-language".into(), api: 2, ..Default::default() };
    assert_eq!(namespace_contract(&language, "new-language"), Err(vec![String::from("new-language namespace needs mod API 3 or later, but this mod declares 2")]));

    let mod_manifest = Manifest { id: "mod-id".into(), api: 1, ..Default::default() };
    assert_eq!(namespace_contract(&mod_manifest, "mod"), Ok(()));
}

#[test]
fn hd_namespace_requires_api_3() {
    let folder = folders(&[
        ("hd/mod.toml", "id = \"hd\"\napi = 2\nname = \"HD\"\nversion = \"1\"\ndescription = \"Test\"\n"),
        ("hd/hd/graphics/portraits/0001.png", "png"),
    ]);
    let layer = layer(&folder.path().join("hd"), true).unwrap();
    assert_eq!(hd_namespace_contract(&layer), Err(vec![String::from("hd-texture-square namespace needs mod API 3 or later, but this mod declares 2")]));
}

#[test]
fn animation_namespace_requires_api_1() {
    let folder = folders(&[
        ("animations/mod.toml", "id = \"animations\"\napi = 1\nname = \"Animations\"\nversion = \"1\"\ndescription = \"Test\"\n"),
        ("animations/data/animations/0001.json", "{}"),
    ]);
    let layer = layer(&folder.path().join("animations"), true).unwrap();
    assert_eq!(animation_namespace_contract(&layer), Ok(()));
}

#[test]
fn event_namespace_is_linked_to_its_registered_contract() {
    let folder = folders(&[
        ("events/mod.toml", "id = \"events\"\napi = 1\nname = \"Events\"\nversion = \"1\"\ndescription = \"Test\"\n"),
        ("events/data/events/0001.json", "{}"),
    ]);
    let layer = layer(&folder.path().join("events"), true).unwrap();
    assert_eq!(event_namespace_contract(&layer), Ok(()));
}

#[test]
fn font_slots_have_one_owner_and_required_overrides() {
    use gba_core::rom_data::font_assets::{Letter, LetterEdits};
    let manifest = |id: &str| Manifest { id: id.into(), api: 1, ..Default::default() };
    let base = manifest("base");
    let patch = Manifest { api: 1, requires: vec![Need::parse("base").unwrap()], ..manifest("patch") };
    let other = manifest("other");
    let letters = LetterEdits::from([(291, Letter { text: Some("Ж".into()), width: Some(10) })]);

    let mut owners = BTreeMap::new();
    claim_font_slots(&mut owners, &base, &letters).unwrap();
    assert!(claim_font_slots(&mut owners, &other, &letters).unwrap_err()[0].contains(r#"letter 0291: "other" and "base""#));
    claim_font_slots(&mut owners, &patch, &letters).unwrap();
    assert_eq!(owners, BTreeMap::from([(291, "base")]));
}

#[test]
fn new_language_codes_have_one_owner_and_required_overrides() {
    let manifest = |id: &str| Manifest { id: id.into(), api: 3, ..Default::default() };
    let base = manifest("base");
    let patch = Manifest { api: 3, requires: vec![Need::parse("base").unwrap()], ..manifest("patch") };
    let other = manifest("other");
    let files = |code: &str| Files::from([(format!("text/{code}/language.json"), vec![1])]);

    let mut owners = BTreeMap::new();
    claim_new_languages(&mut owners, &base, &files("pt")).unwrap();
    assert_eq!(claim_new_languages(&mut owners, &other, &files("pt")).unwrap_err()[0],
        r#"new language "pt": "other" and "base" both define this locale code. Use a different code, or require "base" to edit it."#);
    claim_new_languages(&mut owners, &patch, &files("pt")).unwrap();
    assert_eq!(owners, BTreeMap::from([("pt".into(), "base")]));
}

#[test]
fn legacy_mod_without_new_namespaces_has_no_new_api_requirement() {
    let legacy = Manifest { id: "legacy".into(), api: 1, ..Default::default() };
    claim_new_languages(&mut BTreeMap::new(), &legacy, &Files::new()).unwrap();
    claim_new_items(&mut BTreeMap::new(), &legacy, &NewItems::default()).unwrap();
    claim_new_rumors(
        &mut BTreeMap::new(), &legacy, &asset_files::FolderEdits::default(), &Value::Null,
        |_, _, _| Ok(String::new()),
    ).unwrap();
    let languages = Files::from([("text/pt/language.json".into(), Vec::new())]);
    assert!(claim_new_languages(&mut BTreeMap::new(), &legacy, &languages).is_err());
}

#[test]
fn authors_are_told_when_the_description_does_not_match() {
    let folder = folders(&[
        ("a/mod.toml", "id = \"a\"\nchanges = [\"items\"]"),
        ("a/data/jobs.json", "{}"),
        ("a/.git/config", "x"),
        ("a/docs/plan.json", "x"),
    ]);
    let layer = layer(&folder.path().join("a"), true).unwrap();
    let files = asset_files::read_folder(&layer.folder).unwrap();
    assert_eq!(files.keys().collect::<Vec<_>>(), ["data/jobs.json"]);
    let warnings = manifest_warnings(&layer);
    assert!(warnings.len() == 1 && warnings[0].contains("changes says items, but the files change jobs"), "{warnings:?}");
}

#[test]
fn each_profile_has_its_own_mods_and_save() {
    let folder = folders(&[("a/mod.toml", "id = \"a\""), ("b/mod.toml", "id = \"b\"")]);
    let folder = folder.path();
    assert_eq!((profiles(folder).unwrap().1, profile(folder).unwrap()), (0, String::new()));
    set_enabled(folder, "b", false).unwrap();
    // A new one starts with the mods in use, then goes its own way.
    assert_eq!(add_profile(folder, Some("Hard  Mode!")).unwrap(), "hard-mode");
    assert_eq!(enabled_ids(folder).unwrap(), ["a"]);
    set_enabled(folder, "b", true).unwrap();
    set_enabled(folder, "a", false).unwrap();
    assert_eq!(order(&resolve(&[folder.into()]).unwrap()), ["b"]);
    assert_eq!(add_profile(folder, None).unwrap(), "profile-2");
    use_profile(folder, "").unwrap();
    assert_eq!(enabled_ids(folder).unwrap(), ["a"]);
    use_profile(folder, "hard-mode").unwrap();
    assert_eq!(enabled_ids(folder).unwrap(), ["b"]);
    for (result, reason) in [
        (add_profile(folder, Some("hard mode")).map(|_| ()), "already a profile"),
        (add_profile(folder, Some("???")).map(|_| ()), "needs a name"),
        (add_profile(folder, Some("Slot 2")).map(|_| ()), "cannot begin"),
        (use_profile(folder, "absent"), "no profile"),
        (remove_profile(folder, ""), "no profile"),
    ] {
        assert!(result.unwrap_err().contains(reason), "{reason}");
    }
    remove_profile(folder, "hard-mode").unwrap();
    assert_eq!((profile(folder).unwrap(), enabled_ids(folder).unwrap()), (String::new(), vec!["a".to_string()]));

    let name = |original: &str, profile: &str| save_path(Path::new(original), profile).to_string_lossy().into_owned();
    assert_eq!((name("ffta.sav", "").as_str(), name("ffta.sav", "hard-mode").as_str()), ("ffta-mods.sav", "ffta-mods-hard-mode.sav"));
    assert_eq!((name("ffta-mods.sav", "").as_str(), name("ffta-mods.sav", "x").as_str()), ("ffta-mods.sav", "ffta-mods-x.sav"));
    let made = |save: &str| is_save_of(Path::new(save), Path::new("ffta.sav"));
    assert_eq!([made("ffta-mods.sav"), made("ffta-mods-x.sav"), made("ffta-modsy.sav"), made("ffta.sav")], [true, true, false, false]);
}

#[test]
fn a_new_mod_is_ready_to_fill() {
    let folder = tempfile::tempdir().unwrap();
    let mods = folder.path().join("mods");
    let place = create(&mods, "round-faces").unwrap();
    assert_eq!(check_new(&place).unwrap().title, "Round faces 0.1");
    assert_eq!(enabled_ids(&mods).unwrap(), ["round-faces"]);
    assert!(create(&mods, "round-faces").is_err() && create(&mods, "../x").is_err());
}

#[test]
fn choices_and_winners_belong_to_the_profile() {
    let level = mod_options::tests::LEVEL;
    let hats = format!("id = \"hats\"\napi = 1\nname = \"Mod\"\nversion = \"1\"\ndescription = \"Test\"{level}");
    let folder = folders(&[
        ("hats/mod.toml", &hats),
        ("hats/options/level/hard/data/items.json", r#"{"schema":"ffta-items-1","items":{"0001":{"buy_price":5}}}"#),
        ("heads/mod.toml", "id = \"heads\""),
        ("heads/data/items.json", r#"{"schema":"ffta-items-1","items":{"0001":{"buy_price":7}}}"#),
    ]);
    let folder = folder.path();
    let now = || installed(folder).unwrap().into_iter().find(|found| found.id == "hats").unwrap();
    assert_eq!((now().options[0].place(&now().chosen), now().folders().len(), now().changes()), (0, 1, vec!["items"]));
    assert!(choose(folder, "hats", "level", "gone").unwrap_err().contains("there are easy, hard"));
    choose(folder, "hats", "level", "hard").unwrap();
    assert_eq!((now().options[0].place(&now().chosen), now().folders().len()), (1, 2));
    // The choice also counts for what the mods share.
    let found = installed(folder).unwrap();
    let shared = mod_info::shared_values(&[found[0].folders(), found[1].folders()]);
    let place = shared[&(0, 1)][0].place.clone();
    assert_eq!(place, "data/items.json items 0001 buy_price");
    set_winner(folder, &place, Some("hats")).unwrap();
    assert!(set_winner(folder, &place, Some("gone")).is_err());
    // A new profile starts with the same, then each has its own.
    add_profile(folder, None).unwrap();
    assert_eq!(winners(folder).unwrap()[&place], "hats");
    set_winner(folder, &place, None).unwrap();
    choose(folder, "hats", "level", "easy").unwrap();
    use_profile(folder, "").unwrap();
    let found = resolve(&[folder.into()]).unwrap();
    assert_eq!((found.winners.len(), found.layers[0].read().unwrap().len()), (1, 1));
    forget(folder, "hats").unwrap();
    assert!(winners(folder).unwrap().is_empty());
    // Every choice is looked at before a mod is installed.
    check_new(&folder.join("hats")).unwrap();
    fs::write(folder.join("hats/options/level/hard/data/items.json"), "{").unwrap();
    let error = check_new(&folder.join("hats")).err().unwrap();
    assert!(error.contains("with level = hard: data/items.json"), "{error}");
}

/// Frozen with release 1.3.0. A later level gets its own sample, and this one keeps loading.
#[test]
fn version_1_description_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/mods/api-1");
    let manifest = layer(&folder, true).unwrap().manifest;
    assert_eq!((manifest.api, manifest.requires.len(), manifest.incompatible.len()), (1, 3, 2));
    assert_eq!((manifest.changes.len(), manifest.options[0].choices.len()), (19, 2));
    assert_eq!(manifest.requires[2].source.as_deref(), Some("https://example.com/someone/red-shoes"));
}

#[test]
fn version_2_description_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/mods/api-2");
    let manifest = layer(&folder, true).unwrap().manifest;
    assert_eq!((manifest.api, manifest.changes), (2, ["progress", "recruits", "rumors", "world_map"].map(String::from).to_vec()));
}

/// An older game would only say that it does not know the file.
#[test]
fn a_file_of_a_later_level_needs_that_level() {
    let names = ["data/items.json".to_string(), "data/progress.json".to_string()];
    assert_eq!(mod_info::later_file(1, names.iter()), Some(("data/progress.json", 2)));
    assert_eq!((mod_info::later_file(2, names.iter()), mod_info::later_file(1, names[..1].iter())), (None, None));
    let language = ["text/it/strings/names.json".to_string(), "text/nap/language.json".to_string()];
    assert_eq!(mod_info::later_file(2, language.iter()), Some(("text/<new language>/", 3)));
    assert_eq!((mod_info::later_file(3, language.iter()), mod_info::later_file(1, language[..1].iter())), (None, None));
    let characters = [new_characters::FILE.to_owned()];
    assert_eq!(mod_info::later_file(5, characters.iter()), Some((new_characters::FILE, 6)));
    assert_eq!(mod_info::later_file(6, characters.iter()), None);
}

#[test]
fn character_claims_keep_the_owning_mod_and_stable_key() {
    let author = Manifest { id: "author".into(), api: 6, ..Default::default() };
    let other = Manifest { id: "other".into(), api: 6, ..Default::default() };
    let edit = new_characters::Definition {
        key: "aster".into(), owner: None, template: 2, name: "Aster".into(), fields: Default::default(),
    };
    let mut owners = new_characters::Owners::new();
    character_rules::claim(&mut owners, &author, &BTreeMap::from([(95, edit.clone())])).unwrap();
    assert!(character_rules::claim(&mut owners, &other, &BTreeMap::from([(95, edit.clone())])).unwrap_err()[0].contains("both claim"));
    assert!(character_rules::claim(&mut owners, &author, &BTreeMap::from([(96, edit.clone())])).unwrap_err()[0].contains("already occupies"));
    let overlay = new_characters::Definition { owner: Some("author".into()), name: "Aster II".into(), ..edit };
    let overlay = BTreeMap::from([(95, overlay)]);
    assert!(character_rules::claim(&mut owners, &other, &overlay).unwrap_err()[0].contains("direct dependency"));
    let dependent = Manifest { requires: vec![Need::parse("author").unwrap()], ..other };
    assert!(character_rules::claim(&mut Default::default(), &dependent, &overlay).unwrap_err()[0].contains("do not define"));
    character_rules::claim(&mut owners, &dependent, &overlay).unwrap();
    assert_eq!(owners[&95].mod_id, "author");
    assert_eq!(owners[&95].key, "aster");
}

#[test]
fn character_declarations_and_references_require_the_new_api() {
    let old = folders(&[
        ("mod.toml", "id = \"old\"\napi = 5"),
        ("data/battles.json", r#"{"schema":"ffta-battles-1","battles":{"0001":{"units":{"01":{"character":"owner:aster"}}}}}"#),
    ]);
    assert!(check_new(old.path()).err().unwrap().contains("needs mod API 6"));
    for (id, name) in [("0094", "Aster"), ("10094", "Aster"), ("010000", "Aster"), ("0095", "{bad}")] {
        let bytes = serde_json::json!({
            "schema": new_characters::SCHEMA,
            "characters": { (id): { "key": "aster", "template": 2, "name": name } }
        });
        assert!(asset_files::read_new_characters(&serde_json::to_vec(&bytes).unwrap()).is_err());
    }
    for (id, required) in [("0189", 11), ("0190", 12), ("9999", 12), ("10000", 14), ("10093", 14)] {
        let payload = serde_json::json!({
            "schema": new_characters::SCHEMA,
            "characters": { (id): { "key": "aster", "template": 2, "name": "Aster" } }
        }).to_string();
        for api in [required - 1, required] {
            let manifest = format!("id = \"expanded\"\napi = {api}");
            let folder = folders(&[("mod.toml", &manifest), (new_characters::FILE, &payload)]);
            let result = check_new(folder.path());
            if api == required {
                assert!(result.is_ok(), "{:?}", result.err());
            } else {
                let expected = format!("{id}: this character ID needs mod API {required}");
                assert!(result.err().unwrap().contains(&expected));
            }
        }
    }
}

#[test]
fn large_character_catalog_accepts_9999_definitions() {
    use gba_core::rom_data::record_assets::Value::Text;
    let characters: serde_json::Map<String, Value> = (95..=10093).map(|id| {
        (format!("{id:04}"), serde_json::json!({"key": format!("unit-{id}"), "template": 2, "name": "Test"}))
    }).collect();
    let file = serde_json::json!({"schema": new_characters::SCHEMA, "characters": characters});
    let bytes = serde_json::to_vec(&file).unwrap();
    let mut edits = asset_files::FolderEdits {
        new_characters: asset_files::read_new_characters(&bytes).unwrap(),
        ..Default::default()
    };
    let author = Manifest { id: "catalog".into(), api: 14, ..Default::default() };
    assert_eq!(edits.new_characters.len(), 9999);
    character_rules::check_api(&author, &edits).unwrap();
    let mut owners = new_characters::Owners::new();
    character_rules::claim(&mut owners, &author, &edits.new_characters).unwrap();
    edits.battles.entry(1).or_default().units.insert(
        "01".into(),
        BTreeMap::from([("character".into(), Text("catalog:unit-10093".into()))]),
    );
    let slots = new_characters::link(&edits, &owners, 14).unwrap();
    assert_eq!(slots.len(), 96);
    assert_eq!(slots[&10093], 243);
    assert_eq!(new_characters::linked_owners(&owners, &slots)[&243].key, "unit-10093");
}

#[test]
fn logical_character_catalog_links_only_selected_references() {
    use gba_core::rom_data::record_assets::Value::Text;
    let mut edits = asset_files::FolderEdits::default();
    let author = Manifest { id: "catalog".into(), api: 12, ..Default::default() };
    let mut owners = new_characters::Owners::new();
    for id in (190..=9999).chain([189]) {
        let entry = new_characters::Definition {
            key: format!("unit-{id}"), owner: None, template: 2, name: "Test".into(), fields: Default::default(),
        };
        edits.new_characters.insert(id, entry);
    }
    character_rules::claim(&mut owners, &author, &edits.new_characters).unwrap();
    assert_eq!(owners.len(), 9811);
    let reference = |id| BTreeMap::from([("character".into(), Text(format!("catalog:unit-{id}")))]);
    edits.battles.entry(1).or_default().units.insert("01".into(), reference(9999));
    assert_eq!(new_characters::link(&edits, &owners, 12).unwrap(), BTreeMap::from([(189, 189), (9999, 188)]));
    let unrelated = Manifest { id: "unrelated".into(), ..author };
    let entry = edits.new_characters[&9999].clone();
    assert!(character_rules::claim(&mut owners, &unrelated, &BTreeMap::from([(9999, entry)]))
        .unwrap_err()[0].contains("both claim"));
    for id in 190..=283 {
        edits.battles.entry(id).or_default().units.insert("01".into(), reference(id));
    }
    let legacy_limit = new_characters::link(&edits, &owners, 12).unwrap_err();
    assert!(legacy_limit[0].contains("95 additional characters. API 13"));
    let expanded = new_characters::link(&edits, &owners, 13).unwrap();
    assert_eq!(expanded[&9999], 243);
    for id in 284..=336 {
        edits.battles.entry(id).or_default().units.insert("01".into(), reference(id));
    }
    let full = new_characters::link(&edits, &owners, 13).unwrap();
    assert_eq!(full.len(), 149);
    assert_eq!(full[&9999], 190);
    assert_eq!(new_characters::link(&edits, &owners, 15).unwrap(), full);
    edits.battles.entry(337).or_default().units.insert("01".into(), reference(337));
    assert!(new_characters::link(&edits, &owners, 14).unwrap_err()[0].contains("149 additional characters"));
    let wide = new_characters::link(&edits, &owners, 15).unwrap();
    assert_eq!(wide[&9999], 254);
    for id in 338..=347 {
        edits.battles.entry(id).or_default().units.insert("01".into(), reference(id));
    }
    let wide = new_characters::link(&edits, &owners, 15).unwrap();
    assert_eq!(wide.len(), 160);
    assert_eq!(wide[&9999], 244);
    edits.battles.entry(348).or_default().units.insert("01".into(), reference(348));
    assert!(new_characters::link(&edits, &owners, 15).unwrap_err()[0].contains("160 additional characters"));
}

const AUTHORED_SPEAKER: &str = r#"{"schema":"ffta-events-1","event":{"commands":[{"do":"say","text":0,"unit":"owner:aster","place":"top_left"},{"do":"end"}]}}"#;

#[test]
#[ignore = "requires the private exact EUR dataset"]
fn qualified_event_speakers_compile_without_aliasing_numeric_commands() {
    use gba_core::{asset_pack::AssetPack, rom_data::event_assets};
    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    let events = dataset.events().unwrap();
    let ids: Vec<_> = events.ids().filter(|&id| {
        events.export(id).is_ok_and(|event| event.commands.is_some_and(|commands| {
            commands.iter().any(|command| command.get("do").and_then(Value::as_str) == Some("say")
                && command.get("text").and_then(Value::as_u64) == Some(0))
        }))
    }).take(2).collect();
    assert_eq!(ids.len(), 2);

    let qualified = format!("offer/{}", event_assets::file_name(ids[0]));
    let numeric = format!("offer/{}", event_assets::file_name(ids[1]));
    let numeric_text = AUTHORED_SPEAKER.replace(r#""owner:aster""#, "189");
    let folder = folders(&[
        ("owner/mod.toml", "id = \"owner\"\napi = 12"),
        ("owner/data/new_characters.json", r#"{"schema":"ffta-new-characters-1","characters":{"9999":{"key":"aster","template":2,"name":"Aster"}}}"#),
        ("offer/mod.toml", "id = \"offer\"\napi = 10\nrequires = [\"owner\"]"),
        (&qualified, AUTHORED_SPEAKER),
        (&numeric, &numeric_text),
    ]);
    let paths = [folder.path().join("offer"), folder.path().join("owner")];
    let compiled = compile(&dataset, resolve(&paths).unwrap()).unwrap();
    let pack = AssetPack::decode(&compiled.pack).unwrap();
    let programs: Vec<_> = pack.segments()
        .filter(|(offset, bytes)| *offset >= gba_core::asset_pack::EXTENSION_START && *bytes == [15, 0, 189, 128, 2])
        .map(|(offset, _)| offset).collect();
    assert_eq!(programs.len(), 2);
    assert!(pack.covers(0x12_96f8));

    fs::write(folder.path().join("offer/mod.toml"), "id = \"offer\"\napi = 9\nname = \"Offer\"\nversion = \"1\"\ndescription = \"Test\"").unwrap();
    assert!(check_new(&paths[0]).err().unwrap().contains("needs mod API 10"));
    fs::write(folder.path().join("offer/mod.toml"), "id = \"offer\"\napi = 10\nname = \"Offer\"\nversion = \"1\"\ndescription = \"Test\"").unwrap();
    assert!(compile(&dataset, resolve(&paths).unwrap()).err().unwrap().contains("selected mod-id:key"));
}

const AUTHORED_RECRUIT: &str = r#"{"schema":"ffta-recruits-1","lists":{"quin":{"01":{"character":"owner:aster","chance":100}}}}"#;

#[test]
fn qualified_recruits_require_api_nine() {
    for api in [8, 9] {
        let manifest = format!("id = \"offer\"\napi = {api}");
        let folder = folders(&[("mod.toml", &manifest), ("data/recruits.json", AUTHORED_RECRUIT)]);
        let result = check_new(folder.path());
        if api == 8 {
            assert!(result.err().unwrap().contains("needs mod API 9"));
        } else {
            assert!(result.is_ok());
        }
    }
}

#[test]
#[ignore = "requires the private exact EUR dataset"]
fn qualified_recruits_compile_only_with_selected_dependency_characters() {
    use gba_core::{asset_pack::AssetPack, rom_data::recruit_assets};
    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    let folder = folders(&[
        ("owner/mod.toml", "id = \"owner\"\napi = 11"),
        ("owner/data/new_characters.json", r#"{"schema":"ffta-new-characters-1","characters":{"0189":{"key":"aster","template":2,"name":"Aster"}}}"#),
        ("offer/mod.toml", "id = \"offer\"\napi = 9\nrequires = [\"owner\"]"),
        ("offer/data/recruits.json", AUTHORED_RECRUIT),
        ("unrelated/mod.toml", "id = \"unrelated\"\napi = 9"),
        ("unrelated/data/recruits.json", AUTHORED_RECRUIT),
    ]);
    let compile_folders = |names: &[&str]| {
        let paths: Vec<_> = names.iter().map(|name| folder.path().join(name)).collect();
        resolve(&paths).and_then(|resolved| compile(&dataset, resolved))
    };
    let compiled = compile_folders(&["offer", "owner"]).unwrap();
    let pack = AssetPack::decode(&compiled.pack).unwrap();
    assert_eq!(pack.character_owners().unwrap()[&189].key, "aster");
    assert_eq!(pack.byte(recruit_assets::SOURCE as usize + 146 * 12 + 2), Some(254));
    assert!(pack.covers(0x0d_5fd4));
    let owner_manifest = folder.path().join("owner/mod.toml");
    let manifest = fs::read_to_string(&owner_manifest).unwrap().replace("api = 11", "api = 13");
    fs::write(owner_manifest, manifest).unwrap();
    let upgraded = compile_folders(&["offer", "owner"]).unwrap();
    assert_eq!(compiled.pack, upgraded.pack);
    assert!(compile_folders(&["offer"]).err().unwrap().contains("needs the mod"));
    assert!(compile_folders(&["owner", "unrelated"]).err().unwrap().contains("selected mod-id:key"));
}

#[test]
#[ignore = "requires the private EUR ROM, dataset and dispatch fixture"]
fn qualified_recruit_joins_after_a_mission_replay() {
    use gba_core::{Bus, Machine, asset_pack::AssetPack, ffta_units::{CLAN_SLOTS, CLAN_UNITS, SLOT_STRIDE}, rom_data::event_assets};
    use std::sync::Arc;

    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let fixture = fs::read(std::env::var_os("FFTA_CLAN_DISPATCH_STATE").unwrap()).unwrap();
    let characters: serde_json::Map<String, Value> = (95..=189).map(|id| {
        (format!("{id:04}"), serde_json::json!({"key": format!("fixed-{id}"), "template": 2, "name": format!("Fixed {id}")}))
    }).chain((190..=243).map(|id| {
        (format!("{id:04}"), serde_json::json!({"key": format!("speaker-{id}"), "template": 2, "name": format!("Speaker {id}")}))
    })).chain([("9999".into(), serde_json::json!({"key": "aster", "template": 2, "name": "Aster"}))]).collect();
    let file = serde_json::json!({"schema": new_characters::SCHEMA, "characters": characters}).to_string();
    let mut commands: Vec<_> = (190..=243).map(|id| serde_json::json!({
        "do": "say", "text": 0, "unit": format!("owner:speaker-{id}"), "place": "top_left"
    })).collect();
    commands.push(serde_json::json!({"do": "end"}));
    let event = serde_json::json!({"schema": event_assets::SCHEMA, "event": {"commands": commands}}).to_string();
    let event_file = event_assets::file_name(1);
    let folder = folders(&[
        ("mod.toml", "id = \"owner\"\napi = 12"),
        ("data/new_characters.json", &file),
        ("data/recruits.json", AUTHORED_RECRUIT),
        ("data/missions.json", r#"{"schema":"ffta-missions-1","missions":{"0182":{"recruit":"quin"}}}"#),
        (&event_file, &event),
    ]);
    let compile_test = || compile(&dataset, resolve(&[folder.path().into()]).unwrap());
    assert!(compile_test().unwrap_err().contains("API 13 enables the expanded pool"));
    let manifest = folder.path().join("mod.toml");
    let enabled = fs::read_to_string(&manifest).unwrap().replace("api = 12", "api = 13");
    fs::write(&manifest, &enabled).unwrap();
    assert!(compile_test().unwrap_err().contains("API 15 enables the widened pool"));
    let enabled = enabled.replace("api = 13", "api = 15");
    fs::write(&manifest, &enabled).unwrap();
    let row = &dataset.records[3][2 * 14..3 * 14];
    let ability_row = dataset.ability_lists.row(dataset.ability_lists.race(row[1]), row[2], "First Aid", None).unwrap();
    let recruits = folder.path().join("data/recruits.json");
    let mut loadout: Value = serde_json::from_str(AUTHORED_RECRUIT).unwrap();
    loadout["lists"]["quin"]["01"]["equipment"] = serde_json::json!([1, 0, 0, 0, 0]);
    loadout["lists"]["quin"]["01"]["abilities"] = serde_json::json!(["First Aid"]);
    fs::write(recruits, serde_json::to_vec(&loadout).unwrap()).unwrap();
    assert!(check_new(folder.path()).err().unwrap().contains("needs mod API 16"));
    fs::write(manifest, enabled.replace("api = 15", "api = 16")).unwrap();
    let compiled = compile_test().unwrap();
    let pack = Arc::new(AssetPack::decode(&compiled.pack).unwrap());
    assert_eq!(pack.character_owners().unwrap()[&254].key, "aster");

    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &fixture).unwrap();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    let returning = CLAN_UNITS + 2 * SLOT_STRIDE;
    assert_eq!(machine.bus.read16(returning + 0x16), 182);
    assert_ne!(machine.bus.read16(returning + 0x28) & 4, 0);
    let recruit = |machine: &mut Machine| {
        (0..CLAN_SLOTS).map(|slot| CLAN_UNITS + slot * SLOT_STRIDE)
            .find(|&unit| machine.bus.read8(unit + 4) == 254)
    };
    assert!(recruit(&mut machine).is_none());
    machine.bus.write8(returning + 0x40 + 47, 6);
    let input = |machine: &mut Machine, key: u16, frames| {
        machine.bus.keys = 0x3ff ^ key;
        for _ in 0..frames {
            machine.run_frame(1_000_000);
            assert!(machine.bus.frame_ready);
        }
    };
    for (key, frames) in [(0, 30), (0x10, 22), (0, 3), (0x40, 8), (0, 5)] {
        input(&mut machine, key, frames);
    }
    for pause in [1300].into_iter().chain([230; 10]) {
        input(&mut machine, 1, 3);
        input(&mut machine, 0, pause);
        if recruit(&mut machine).is_some() { break; }
    }
    let unit = recruit(&mut machine).expect("the accepted authored recruit must enter the clan");
    assert_eq!(machine.bus.read16(returning + 0x16), 0);
    let name = machine.bus.read32(unit);
    assert!(name >= 0x0900_0000, "the recruit must receive the relocated name");
    assert!((0..5).any(|slot| machine.bus.read16(unit + 0x2a + 2 * slot) == 1));
    assert_ne!(machine.bus.read8(unit + 0x40 + ability_row as u32) & 0x80, 0);
}

#[test]
#[ignore = "requires the private exact EUR ROM and matching extracted dataset"]
fn paged_recruit_acceptance_refusal_and_dismissal_release_the_right_slot() {
    use gba_core::{Bus, Machine, asset_pack::AssetPack, ffta_units::{CLAN_SLOTS, CLAN_UNITS, OTHER_UNITS, SLOT_STRIDE}};
    use gba_core::rom_data::{encounter_headers, metadata14};
    use std::sync::Arc;

    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let fixture = fs::read(std::env::var_os("FFTA_CLAN_DISPATCH_STATE").unwrap()).unwrap();
    let characters: serde_json::Map<String, Value> = (95..190).chain(300..365).chain([9999])
        .map(|id| (format!("{id:04}"), serde_json::json!({"key": format!("unit-{id}"), "template": 2, "name": format!("Unit {id}")})))
        .collect();
    let encounters: Vec<_> = (1..=encounter_headers::HEADER_COUNT)
        .filter(|&id| id != 28 && dataset.battles.unit_count(id).is_some_and(|count| count > 0))
        .take(65).zip(300..365).collect();
    assert_eq!(encounters.len(), 65);
    let battles: serde_json::Map<String, Value> = encounters.iter().map(|(battle, id)| {
        (format!("{battle:04}"), serde_json::json!({"units": {"01": {
            "character": format!("owner:unit-{id}"), "abilities": [], "reaction": "none", "support": "none"
        }}}))
    }).collect();
    let file = serde_json::json!({"schema": new_characters::SCHEMA, "characters": characters}).to_string();
    let battles = serde_json::json!({"schema": gba_core::rom_data::battle_assets::SCHEMA, "battles": battles}).to_string();
    let candidates: serde_json::Map<String, Value> = [("01".into(), serde_json::json!({"chance": 0}))]
        .into_iter()
        .chain((2..9999).map(|row| (format!("{row:02}"), serde_json::json!({
            "character": "owner:unit-300", "chance": 0
        }))))
        .chain([("9999".into(), serde_json::json!({
            "character": "owner:unit-9999", "chance": 100,
            "equipment": [1, 0, 0, 0, 0], "abilities": ["First Aid"]
        }))])
        .collect();
    let recruits = serde_json::json!({"schema":"ffta-recruits-1", "lists":{"quin":candidates}}).to_string();
    let folder = folders(&[
        ("mod.toml", r#"id = "owner"
api = 19"#),
        ("data/new_characters.json", &file),
        ("data/battles.json", &battles),
        ("data/recruits.json", &recruits),
        ("data/missions.json", r#"{"schema":"ffta-missions-1","missions":{"0182":{"recruit":"quin"}}}"#),
    ]);
    let compiled = compile(&dataset, resolve(&[folder.path().into()]).unwrap()).unwrap();
    let pack = Arc::new(AssetPack::decode(&compiled.pack).unwrap());
    assert!(pack.uses_paged_characters());
    assert!(pack.covers(0x0d_5fa4));
    assert!(!pack.character_owners().unwrap().values().any(|owner| owner.key == "unit-9999"));
    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &fixture).unwrap();
    // Install the new cartridge workspace on the isolated stock replay fixture.
    let [frames, clock] = [machine.bus.frames, machine.bus.clock];
    machine.bus.frames = 0;
    machine.bus.clock = 0;
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    machine.bus.frames = frames;
    machine.bus.clock = clock;

    let returning = CLAN_UNITS + 2 * SLOT_STRIDE;
    assert_eq!(machine.bus.read16(returning + 0x16), 182);
    machine.bus.write8(returning + 0x40 + 47, 6);
    let recruit = |machine: &mut Machine| {
        (0..CLAN_SLOTS).map(|row| CLAN_UNITS + row * SLOT_STRIDE)
            .find(|&unit| machine.bus.read8(unit + 4) > metadata14::LAST_DIRECT_AUTHORED_ID)
    };
    assert!(recruit(&mut machine).is_none());
    let input = |machine: &mut Machine, key: u16, frames| {
        machine.bus.keys = 0x3ff ^ key;
        for _ in 0..frames {
            machine.run_frame(1_000_000);
            assert!(machine.bus.frame_ready);
        }
    };
    for (key, frames) in [(0, 30), (0x10, 22), (0, 3), (0x40, 8), (0, 5)] {
        input(&mut machine, key, frames);
    }
    let run_to = |machine: &mut Machine, from, to, regs: &[(usize, u32)]| {
        machine.cpu.cpsr = 0xbf;
        machine.cpu.regs[13] = 0x0300_7c00;
        machine.cpu.regs[15] = from;
        for &(reg, value) in regs {
            machine.cpu.regs[reg] = value;
        }
        for _ in 0..350_000 {
            machine.bus.frame_ready = false;
            machine.step();
            if machine.cpu.regs[15] == to {
                return;
            }
        }
        panic!("run from {from:08x} did not reach {to:08x}");
    };
    let header = 0x0800_0000 + encounter_headers::INDEX_ORIGIN
        + encounters[0].0 as u32 * encounter_headers::HEADER_BYTES as u32;
    let descriptor = machine.bus.read32(header + 4);

    for pause in [1300].into_iter().chain([230; 6]) {
        input(&mut machine, 1, 3);
        input(&mut machine, 0, pause);
    }
    let offered_slot = machine.bus.read8(OTHER_UNITS + 4);
    let offered_name = machine.bus.read32(OTHER_UNITS);
    assert!(offered_slot > metadata14::LAST_DIRECT_AUTHORED_ID);
    assert!(offered_name >= 0x0900_0000);
    assert!(recruit(&mut machine).is_none());
    let offer = machine.save_state().unwrap();

    // Choose No in the original horizontal Yes / No prompt.
    for (key, frames) in [(0x10, 4), (0, 40), (1, 4), (0, 176)] {
        input(&mut machine, key, frames);
    }
    assert!(recruit(&mut machine).is_none(), "a refused unit must stay out of the roster");
    assert_eq!(machine.bus.read8(OTHER_UNITS + 4), 0);
    run_to(&mut machine, 0x0812_8740, 0x0812_8748, &[(5, OTHER_UNITS), (1, descriptor)]);
    assert_eq!(machine.bus.read8(OTHER_UNITS + 4), offered_slot, "refusal must make the slot immediately reusable");
    assert_ne!(machine.bus.read32(OTHER_UNITS), offered_name);

    // From the same prompt, accept with its original default Yes selection.
    machine.load_state(&offer).unwrap();
    input(&mut machine, 1, 3);
    input(&mut machine, 0, 230);
    let unit = recruit(&mut machine).expect("the accepted paged recruit must enter the clan");
    let slot = machine.bus.read8(unit + 4);
    let name = machine.bus.read32(unit);
    assert_eq!(slot, offered_slot);
    assert_eq!(name, offered_name);
    assert!(name >= 0x0900_0000, "the recruit must receive the relocated name");
    assert!((0..5).any(|at| machine.bus.read16(unit + 0x2a + 2 * at) == 1));
    let row = &dataset.records[3][2 * 14..3 * 14];
    let ability = dataset.ability_lists.row(dataset.ability_lists.race(row[1]), row[2], "First Aid", None).unwrap();
    assert_ne!(machine.bus.read8(unit + 0x40 + ability as u32) & 0x80, 0);

    run_to(&mut machine, 0x0806_424c, 0x0806_4258, &[(4, 0x0837_0eb0), (7, unit)]);
    assert_eq!(machine.bus.read8(unit + 4), 0);
    run_to(&mut machine, 0x0812_8740, 0x0812_8748, &[(5, OTHER_UNITS), (1, descriptor)]);
    assert_eq!(machine.bus.read8(OTHER_UNITS + 4), slot);
    assert_ne!(machine.bus.read32(OTHER_UNITS), name);
    println!("Mission 182 reused slot {slot} after refusal and after acceptance followed by dismissal");
}

#[test]
#[ignore = "requires the private exact EUR ROM and matching extracted dataset"]
fn authored_characters_compile_and_keep_names_through_guest_save_encoding() {
    use gba_core::{Bus, Machine, asset_pack::AssetPack, rom_data::{encounter_headers, encounter_unit_templates}};
    use std::sync::Arc;

    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    assert_eq!(gba_core::ffta_rom::digest(&rom), gba_core::ffta_rom::EUROPE_SHA256);
    // The original new-game routine takes its starting clan from battle 28.
    let encounter = 28;
    let original_count = dataset.battles.unit_count(encounter).unwrap();
    let ground = dataset.maps().unwrap().edit(&Default::default()).unwrap();
    let mut places = (0..16).flat_map(|y| (0..16).map(move |x| (x, y)))
        .filter(|&(x, y)| ground.holds(0, x, y));
    let (ax, ay) = places.next().unwrap();
    let (bx, by) = places.next().unwrap();
    let battle = serde_json::json!({
        "schema": battle_assets::SCHEMA,
        "battles": { (format!("{encounter:04}")): { "units": {
            (format!("{:02}", original_count + 1)): {"character":"a:aster", "job":0, "enemy":false, "x":ax, "y":ay},
            (format!("{:02}", original_count + 2)): {"character":"b:briar", "job":0, "enemy":false, "x":bx, "y":by}
        }}}
    }).to_string();
    let b_options = format!(
        "id = \"b\"\napi = 14\nname = \"Briar\"\nversion = \"1\"\ndescription = \"Character variants\"{}",
        mod_options::tests::LEVEL,
    );
    let folder = folders(&[
        ("a/mod.toml", "id = \"a\"\napi = 6"),
        ("a/data/new_characters.json", r#"{"schema":"ffta-new-characters-1","characters":{"0095":{"key":"aster","template":2,"name":"Aster"}}}"#),
        ("b/mod.toml", &b_options),
        ("b/options/level/easy/data/new_characters.json", r#"{"schema":"ffta-new-characters-1","characters":{"0190":{"key":"unused","template":3,"name":"Unused"},"10093":{"key":"briar","template":3,"name":"Briar"}}}"#),
        ("scene/mod.toml", "id = \"scene\"\napi = 6\nrequires = [\"a\", \"b\"]"),
        ("scene/data/battles.json", &battle),
        ("edit/mod.toml", "id = \"edit\"\napi = 14\nrequires = [\"b\"]"),
        ("edit/data/new_characters.json", r#"{"schema":"ffta-new-characters-1","characters":{"10093":{"key":"briar","owner":"b","template":3,"name":"Briar II"}}}"#),
    ]);
    let paths = |ids: &[&str]| ids.iter().map(|id| folder.path().join(id)).collect::<Vec<_>>();
    let resolved = resolve(&paths(&["scene", "edit", "b", "a"])).unwrap();
    let result = compile(&dataset, resolved.clone()).unwrap();
    assert!(result.names.iter().any(|name| name == "b: character briar = 10093 (runtime slot 0189)"));
    let pack = Arc::new(AssetPack::decode(&result.pack).unwrap());
    assert_eq!(pack.character_owners().unwrap(), &BTreeMap::from([
        (95, gba_core::asset_pack::CharacterOwner { mod_id: "a".into(), key: "aster".into() }),
        (189, gba_core::asset_pack::CharacterOwner { mod_id: "b".into(), key: "briar".into() }),
    ]));
    let reordered = compile(&dataset, resolve(&paths(&["a", "edit", "b", "scene"])).unwrap()).unwrap();
    assert_eq!(AssetPack::decode(&reordered.pack).unwrap().character_owners(), pack.character_owners());
    let mut option_disabled = resolved.clone();
    option_disabled.layers.retain(|layer| layer.manifest.id != "edit");
    option_disabled.layers.iter_mut().find(|layer| layer.manifest.id == "b").unwrap()
        .chosen.insert("level".into(), "hard".into());
    assert!(compile(&dataset, option_disabled).unwrap_err().contains("b:briar"));
    let mut missing = resolved;
    missing.winners.insert(new_characters::FILE.into(), "a".into());
    assert!(compile(&dataset, missing).unwrap_err().contains("was removed"));
    fs::write(folder.path().join("scene/mod.toml"),
        "id = \"scene\"\napi = 6\nname = \"Scene\"\nversion = \"1\"\ndescription = \"Scene\"\nrequires = [\"a\"]\nafter = [\"b\"]\n").unwrap();
    let unauthorized = resolve(&paths(&["scene", "b", "a"])).unwrap();
    assert!(compile(&dataset, unauthorized).unwrap_err().contains("b:briar"));

    let mut machine = Machine::new(rom);
    fn call(machine: &mut Machine, address: u32, args: [u32; 3]) -> u32 {
        machine.cpu.regs[..3].copy_from_slice(&args);
        machine.cpu.regs[13] = 0x03007c00;
        machine.cpu.regs[14] = 0x08000301;
        machine.cpu.regs[15] = address;
        machine.cpu.cpsr = 0xbf;
        for _ in 0..750_000 {
            machine.bus.frame_ready = false;
            machine.step();
            if machine.cpu.regs[15] == 0x08000300 {
                assert_eq!(machine.cpu.regs[13], 0x03007c00);
                return machine.cpu.regs[0];
            }
        }
        panic!("guest call {address:08x} stopped at {:08x}", machine.cpu.regs[15]);
    }
    let header = 0x0800_0000 + encounter_headers::SOURCE + ((encounter - 1) * encounter_headers::HEADER_BYTES) as u32;
    let stride = encounter_unit_templates::RECORD_BYTES as u32;
    let originals = machine.bus.read32(header + 4);
    let original_ids: Vec<_> = (0..original_count).map(|slot| machine.bus.read8(originals + slot as u32 * stride)).collect();
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    assert_eq!(usize::from(machine.bus.read8(header)), original_count + 2);
    let units = machine.bus.read32(header + 4);
    assert_eq!(machine.bus.read8(units + original_count as u32 * stride), 95);
    assert_eq!(machine.bus.read8(units + (original_count + 1) as u32 * stride), 189);

    // Boot far enough to install the game's own copied IWRAM routines.
    for _ in 0..10 {
        if machine.bus.read16(0x0300_5ee8) != 0 { break; }
        machine.run_frame(1_000_000);
    }
    assert_ne!(machine.bus.read16(0x0300_5ee8), 0);
    machine.bus.write16(0x0400_0208, 0);
    call(&mut machine, 0x0800_97f0, [0, 0, 0]);

    use gba_core::ffta_units::{CLAN_UNITS, SLOT_STRIDE};
    for (slot, &id) in original_ids.iter().enumerate() {
        assert_eq!(machine.bus.read8(CLAN_UNITS + slot as u32 * SLOT_STRIDE + 4), id);
    }
    const SERIALIZED: u32 = 0x0202_7000;
    let mut previous = 0;
    for (slot, (id, entry)) in [(95, 107), (189, 201)].into_iter().enumerate() {
        let clan_unit = CLAN_UNITS + (original_count + slot) as u32 * SLOT_STRIDE;
        machine.bus.write8(0x0200_1f6e, 0);
        let name = call(&mut machine, 0x0801_6648, [entry, 0, 0]);
        assert!(name >= 0x0900_0000);
        assert_ne!(name, previous);
        previous = name;
        assert_eq!(machine.bus.read8(clan_unit + 4), id);
        assert_eq!(machine.bus.read32(clan_unit), name);
        assert_eq!(call(&mut machine, 0x080c_db54, [clan_unit, 0, 0]), entry);
        let saved_name = call(&mut machine, 0x080c_dba4, [clan_unit, 0, 0]);
        assert_eq!(saved_name, entry | 0x8000);
        machine.bus.write32(SERIALIZED, saved_name);
        let mut current = 0;
        for locale in 0u8..5 {
            machine.bus.write8(0x0200_1f6e, locale);
            let localized = call(&mut machine, 0x0801_6648, [entry, 0, 0]);
            assert_eq!(call(&mut machine, 0x080c_dc40, [SERIALIZED, 0, 0]), localized);
            machine.bus.write8(0x0200_1f6e, current);
            call(&mut machine, 0x080c_d820, [locale.into(), 0, 0]);
            assert_eq!(machine.bus.read32(clan_unit), localized);
            machine.bus.write8(0x0200_1f6e, locale);
            machine.bus.write32(clan_unit, entry);
            assert_eq!(call(&mut machine, 0x080c_dc10, [clan_unit, 0, 0]), localized);
            machine.bus.write32(clan_unit, localized);
            current = locale;
        }
    }
}

/// `published_names.txt` has one part for each level, so new names cannot come without a new level.
#[test]
fn published_names_reach_the_current_level() {
    let levels = include_str!("../fixtures/assets/published_names.txt").lines().filter_map(|line| line.strip_prefix("# Mod API "));
    let levels: Vec<i64> = levels.map(|line| line.split(',').next().unwrap().parse().unwrap()).collect();
    assert_eq!(levels, (1..=mod_info::MOD_API).collect::<Vec<_>>());
}

/// Lines in brackets of the published names are the fields of `mod.toml`.
#[test]
fn published_fields_of_the_description_stay() {
    fn fields<T: serde::de::DeserializeOwned>(group: &str) -> Vec<String> {
        let error = toml::from_str::<T>("unknown = 0").err().expect("no such field").message().to_string();
        error.split('`').skip(3).step_by(2).map(|name| format!("[{group}] {name}")).collect()
    }
    let mut current = [fields::<Manifest>("mod.toml"), fields::<ModOption>("option"), fields::<mod_options::Choice>("choice"), fields::<Claims>("claims"), fields::<AssetRequirements>("requires_assets")].concat();
    let mut published: Vec<_> = include_str!("../fixtures/assets/published_names.txt").lines().filter(|line| line.starts_with('[')).map(String::from).collect();
    // New groups are recorded under the API level that introduced them.
    current.sort();
    published.sort();
    assert_eq!(current, published, "see the rules in docs/asset_pack.md");
}
