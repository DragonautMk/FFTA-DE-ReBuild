use super::*;
use gba_core::asset_pack::CharacterOwner;
use std::{collections::BTreeMap, fs};

fn owner(mod_id: &str, key: &str) -> CharacterOwner { CharacterOwner { mod_id: mod_id.into(), key: key.into() } }
fn item_map() -> items::Owners { BTreeMap::from([(601, "equipment".into())]) }
fn character_map() -> characters::Owners { BTreeMap::from([(95, owner("sky", "vaan"))]) }
fn known(item: &items::Owners, character: &characters::Owners) -> Ownership {
    Ownership { items: items::Ownership::Known(item.clone()), characters: characters::Ownership::Known(character.clone()) }
}
fn active<'a>(item: &'a items::Owners, character: &'a characters::Owners) -> Active<'a> {
    Active { items: Some(item), characters: Some(character) }
}

#[test]
fn one_write_records_both_namespaces_and_rejects_conflicts_atomically() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("game.sav");
    let ledger = Locked::open(&save).unwrap();
    let item = item_map();
    let character = character_map();
    assert!(ledger.write(None, b"one", active(&item, &character), false).unwrap());
    assert_eq!(ledger.inspect().unwrap(), (Some(b"one".to_vec()), Some(known(&item, &character))));
    assert!(has_record(&save).unwrap());
    let old_record = fs::read(&ledger.record).unwrap();
    let wrong_items = items::Owners::from([(601, "other".into())]);
    let wrong_character = characters::Owners::from([(95, owner("other", "vaan"))]);
    let moved_character = characters::Owners::from([(96, owner("sky", "vaan"))]);
    for (selected, reason) in [
        (active(&wrong_items, &character), "Item 0601"),
        (active(&item, &wrong_character), "Character 0095"),
        (active(&item, &moved_character), "changed from"),
        (Active { items: Some(&item), characters: None }, "Cannot verify"),
    ] {
        assert!(ledger.write(Some(b"one"), b"new", selected, true).unwrap_err().contains(reason));
        assert_eq!(fs::read(&save).unwrap(), b"one");
        assert_eq!(fs::read(&ledger.record).unwrap(), old_record);
    }
    assert!(ledger.write(Some(b"one"), b"two", active(&item, &character), false).unwrap());
}

#[test]
fn legacy_records_are_imported_only_when_both_match_the_save() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("legacy.sav");
    let item = item_map();
    let character = character_map();
    {
        let legacy = items::Locked::open(&save).unwrap();
        legacy.write(None, b"old", Some(&item), false).unwrap();
    }
    let record = items::sibling(&save, ".character-owners.json");
    let journal = serde_json::json!({"schema":1,"operation":"advance","previous":{
        "sha256": items::digest(b"old"), "ownership":{"state":"known","characters":{"95":{"mod_id":"sky","key":"vaan"}}}},"pending":null});
    fs::write(&record, serde_json::to_vec(&journal).unwrap()).unwrap();
    let ledger = Locked::open(&save).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(known(&item, &character)));
    assert!(ledger.write(Some(b"old"), b"new", active(&item, &character), false).unwrap());
    assert_eq!(ledger.inspect().unwrap().1, Some(known(&item, &character)));
    assert!(ledger.item.inspect().is_err(), "legacy record must remain untouched, even though it is now stale");
    drop(ledger);
    assert_eq!(crate::mod_progress::item_ownership_conflict(&save, Some(&item)).unwrap(), None);
    let wrong = items::Owners::from([(601, "other".into())]);
    assert!(crate::mod_progress::item_ownership_conflict(&save, Some(&wrong)).unwrap().unwrap().contains("equipment"));
}

#[test]
fn unknown_legacy_history_needs_consent_and_stays_unknown() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("legacy.sav");
    fs::write(&save, b"old").unwrap();
    let ledger = Locked::open(&save).unwrap();
    let item = item_map();
    let character = character_map();
    let selected = active(&item, &character);
    let before = ledger.inspect().unwrap().1.unwrap();
    assert!(matches!(before.items, items::Ownership::Unknown(_)));
    assert!(matches!(before.characters, characters::Ownership::Unknown(_)));
    assert!(ledger.write(Some(b"old"), b"new", selected, false).unwrap_err().contains("unknown"));
    assert!(!has_record(&save).unwrap());
    ledger.write(Some(b"old"), b"new", selected, true).unwrap();
    let after = ledger.inspect().unwrap().1.unwrap();
    assert_eq!(after.items, items::Ownership::Unknown(item));
    assert_eq!(after.characters, characters::Ownership::Unknown(character));
}

#[test]
fn both_legacy_locks_are_held_and_stale_or_malformed_records_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("game.sav");
    let ledger = Locked::open(&save).unwrap();
    assert!(items::Locked::open(&save).is_err());
    assert!(characters::Locked::open(&save).is_err());
    assert!(Locked::open(&save).is_err());
    let item = item_map();
    let character = character_map();
    ledger.write(None, b"old", active(&item, &character), false).unwrap();
    assert!(ledger.write(Some(b"bad"), b"new", active(&item, &character), false).unwrap_err().contains("changed"));
    fs::write(&save, b"bad").unwrap();
    assert!(ledger.inspect().unwrap_err().contains("does not match"));
    fs::write(&ledger.record, b"broken").unwrap();
    assert!(ledger.inspect().is_err());
}

#[test]
fn interrupted_write_recovers_matching_bytes_for_both_namespaces() {
    let folder = tempfile::tempdir().unwrap();
    let ledger = Locked::open(&folder.path().join("game.sav")).unwrap();
    let before = known(&item_map(), &character_map());
    let mut expanded_items = item_map();
    expanded_items.insert(602, "equipment".into());
    let mut expanded_characters = character_map();
    expanded_characters.insert(96, owner("sky", "penelo"));
    let after = known(&expanded_items, &expanded_characters);
    let staged = Journal { schema: SCHEMA, operation: Operation::Advance,
        previous: Some(Entry { sha256: items::digest(b"old"), ownership: before.clone() }),
        pending: Some(Entry { sha256: items::digest(b"new"), ownership: after.clone() }) };
    fs::write(&ledger.save, b"old").unwrap();
    put_journal(&ledger.record, &staged).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(before));
    fs::write(&ledger.save, b"new").unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(after));
}

#[test]
fn advancing_never_promotes_unknown_or_drops_either_namespace() {
    let folder = tempfile::tempdir().unwrap();
    let ledger = Locked::open(&folder.path().join("game.sav")).unwrap();
    let item = item_map();
    let character = character_map();
    let before = Ownership { items: items::Ownership::Unknown(item.clone()), characters: characters::Ownership::Unknown(character.clone()) };
    for after in [
        known(&item, &character),
        Ownership { items: items::Ownership::Unknown(items::Owners::new()), characters: characters::Ownership::Unknown(character.clone()) },
        Ownership { items: items::Ownership::Unknown(item.clone()), characters: characters::Ownership::Unknown(characters::Owners::new()) },
    ] {
        put_journal(&ledger.record, &Journal { schema: SCHEMA, operation: Operation::Advance,
            previous: Some(Entry { sha256: items::digest(b"old"), ownership: before.clone() }),
            pending: Some(Entry { sha256: items::digest(b"new"), ownership: after }) }).unwrap();
        assert!(read_journal(&ledger.record).unwrap_err().contains("transition"));
    }
}

#[test]
fn copies_bind_both_namespaces_and_refuse_equal_bytes_with_different_histories() {
    let folder = tempfile::tempdir().unwrap();
    let source = Locked::open(&folder.path().join("source.sav")).unwrap();
    let target = Locked::open(&folder.path().join("target.sav")).unwrap();
    let item = item_map();
    let character = character_map();
    source.write(None, b"src", active(&item, &character), false).unwrap();
    let other_item = items::Owners::from([(602, "other".into())]);
    let other_character = characters::Owners::from([(96, owner("other", "unit"))]);
    target.write(None, b"dst", active(&other_item, &other_character), false).unwrap();
    target.copy_from(&source, Some(b"dst"), active(&item, &character), false).unwrap();
    assert_eq!(target.inspect().unwrap(), (Some(b"src".to_vec()), Some(known(&item, &character))));
    let other = Locked::open(&folder.path().join("other.sav")).unwrap();
    other.write(None, b"src", active(&other_item, &other_character), false).unwrap();
    let before = fs::read(&target.record).unwrap();
    assert!(target.copy_from(&other, Some(b"src"), active(&other_item, &other_character), false).unwrap_err().contains("Identical"));
    assert_eq!(fs::read(&target.record).unwrap(), before);
}

#[test]
fn checked_copy_rejects_a_stale_source_before_publishing() {
    let folder = tempfile::tempdir().unwrap();
    let source = Locked::open(&folder.path().join("source.sav")).unwrap();
    let target = Locked::open(&folder.path().join("target.sav")).unwrap();
    let item = item_map();
    let character = character_map();
    source.write(None, b"src", active(&item, &character), false).unwrap();
    assert!(target.copy_from_checked(&source, Some(b"old"), None, active(&item, &character), false).unwrap_err().contains("source save changed"));
    assert_eq!(target.inspect().unwrap(), (None, None));
}

#[test]
fn session_tracks_preimages_and_refuses_external_save_changes() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("game.sav");
    let item = item_map();
    let character = character_map();
    let mut session = Session::begin(&save, None, active(&item, &character), false).unwrap();
    session.write(b"old").unwrap();
    assert_eq!(session.expected(), Some(&b"old"[..]));
    session.verify().unwrap();
    fs::write(&save, b"new").unwrap();
    assert!(session.write(b"end").unwrap_err().contains("does not match"));
    assert_eq!(fs::read(&save).unwrap(), b"new");
    assert_eq!(session.expected(), Some(&b"old"[..]));
}

#[test]
fn live_copy_uses_current_memory_without_writing_the_source() {
    let folder = tempfile::tempdir().unwrap();
    let source = Locked::open(&folder.path().join("source.sav")).unwrap();
    let target = Locked::open(&folder.path().join("target.sav")).unwrap();
    let item = item_map();
    let character = character_map();
    source.write(None, b"old", active(&item, &character), false).unwrap();
    target.copy_live_from(&source, Some(b"old"), b"new", None, active(&item, &character), false).unwrap();
    assert_eq!(source.inspect().unwrap().0, Some(b"old".to_vec()));
    assert_eq!(target.inspect().unwrap(), (Some(b"new".to_vec()), Some(known(&item, &character))));
    assert!(target.copy_live_from(&source, Some(b"bad"), b"new", Some(b"new"), active(&item, &character), false).unwrap_err().contains("source save changed"));
}

#[test]
fn active_maps_come_from_the_selected_pack() {
    use gba_core::asset_pack::{self, AssetPack};
    let item = item_map();
    let character = character_map();
    let bytes = asset_pack::encode_with_character_owners([1; 32], [2; 32], vec![], &item, &character).unwrap();
    let pack = AssetPack::decode(&bytes).unwrap();
    let selected = Active::from_pack(Some(&pack));
    assert_eq!(selected.items, Some(&item));
    assert_eq!(selected.characters, Some(&character));
    let legacy = AssetPack::decode(&asset_pack::encode([1; 32], [2; 32], vec![]).unwrap()).unwrap();
    let selected = Active::from_pack(Some(&legacy));
    assert!(selected.items.is_none() && selected.characters.is_none());
}

#[test]
fn gameplay_refuses_only_packs_with_character_owners_until_save_integration() {
    use gba_core::asset_pack::{self, AssetPack};
    assert!(require_gameplay_save_support(None).is_ok());
    let legacy = AssetPack::decode(&asset_pack::encode([1; 32], [2; 32], vec![]).unwrap()).unwrap();
    assert!(require_gameplay_save_support(Some(&legacy)).is_ok());
    let item = item_map();
    let empty = AssetPack::decode(&asset_pack::encode_with_character_owners([1; 32], [2; 32], vec![], &item, &characters::Owners::new()).unwrap()).unwrap();
    assert!(require_gameplay_save_support(Some(&empty)).is_ok());
    let characters = character_map();
    let pack = AssetPack::decode(&asset_pack::encode_with_character_owners([1; 32], [2; 32], vec![], &item, &characters).unwrap()).unwrap();
    assert!(require_gameplay_save_support(Some(&pack)).unwrap_err().contains("not fully integrated"));
}
