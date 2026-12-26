use super::*;
use std::fs;

fn owner(mod_id: &str, key: &str) -> CharacterOwner {
    CharacterOwner { mod_id: mod_id.into(), key: key.into() }
}
fn owners(number: usize, mod_id: &str, key: &str) -> Owners {
    Owners::from([(number, owner(mod_id, key))])
}

#[test]
fn saved_ids_resist_removal_reassignment_and_renumbering() {
    let folder = tempfile::tempdir().unwrap();
    let ledger = Locked::open(&folder.path().join("game.sav")).unwrap();
    let first = owners(95, "sky-pirates", "vaan");
    assert!(ledger.write(None, b"one", Some(&first), false).unwrap());
    let mut both = first.clone();
    both.insert(96, owner("sky-pirates", "penelo"));
    assert!(ledger.write(Some(b"one"), b"two", Some(&both), false).unwrap());
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Known(both.clone())));
    let before = fs::read(&ledger.record).unwrap();
    for (active, word) in [
        (first, "missing"),
        (Owners::from([(95, owner("other", "vaan")), (96, owner("sky-pirates", "penelo"))]), "belongs"),
        (Owners::from([(96, owner("sky-pirates", "penelo")), (97, owner("sky-pirates", "vaan"))]), "changed"),
    ] {
        let error = ledger.write(Some(b"two"), b"new", Some(&active), false).unwrap_err();
        assert!(error.contains(word), "{error}");
        assert_eq!(fs::read(&ledger.save).unwrap(), b"two");
        assert_eq!(fs::read(&ledger.record).unwrap(), before);
    }
    assert!(ledger.write(Some(b"two"), b"end", Some(&both), false).unwrap());
    assert!(ledger.write(Some(b"end"), b"new", None, true).unwrap_err().contains("Cannot verify"));
    assert_eq!(fs::read(&ledger.save).unwrap(), b"end");
}

#[test]
fn legacy_provenance_requires_consent_and_never_becomes_known() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("legacy.sav");
    fs::write(&save, b"old").unwrap();
    let ledger = Locked::open(&save).unwrap();
    let a = owners(95, "mod", "first");
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Unknown(Owners::new())));
    assert!(ledger.write(Some(b"old"), b"new", Some(&a), false).unwrap_err().contains("unknown"));
    assert_eq!(fs::read(&save).unwrap(), b"old");
    assert!(!ledger.record.exists());
    ledger.write(Some(b"old"), b"new", Some(&a), true).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Unknown(a.clone())));
    assert!(ledger.write(Some(b"new"), b"end", Some(&Owners::new()), true).unwrap_err().contains("missing"));
    ledger.write(Some(b"new"), b"end", Some(&a), true).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Unknown(a)));
}

#[test]
fn pack_metadata_is_checked_by_identity_not_order() {
    use gba_core::asset_pack::{self, AssetPack, Segment};
    let a = Owners::from([(96, owner("mod-b", "second")), (95, owner("mod-a", "first"))]);
    let packed = asset_pack::encode_with_character_owners([1; 32], [2; 32], vec![Segment { offset: 1, bytes: vec![3] }], &BTreeMap::new(), &a).unwrap();
    let pack = AssetPack::decode(&packed).unwrap();
    assert_eq!(compare(&Ownership::Known(a.clone()), pack.character_owners()).unwrap(), Compatibility::Known(a.clone()));
    let old = AssetPack::decode(&asset_pack::encode([1; 32], [2; 32], vec![]).unwrap()).unwrap();
    assert_eq!(compare(&Ownership::Known(a.clone()), old.character_owners()).unwrap(), Compatibility::Unknown(a));
}

#[test]
fn interrupted_publication_recovers_the_matching_generation() {
    let folder = tempfile::tempdir().unwrap();
    let ledger = Locked::open(&folder.path().join("game.sav")).unwrap();
    let a = Ownership::Known(owners(95, "mod", "first"));
    let mut expanded = owners(95, "mod", "first");
    expanded.insert(96, owner("mod", "second"));
    let b = Ownership::Known(expanded);
    let staged = Journal { schema: SCHEMA, operation: Operation::Advance,
        previous: Some(Entry { sha256: digest(b"old"), ownership: a.clone() }),
        pending: Some(Entry { sha256: digest(b"new"), ownership: b.clone() }),
    };
    fs::write(&ledger.save, b"old").unwrap();
    put_journal(&ledger.record, &staged).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(a));
    fs::write(&ledger.save, b"new").unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(b));
    fs::write(&ledger.save, b"bad").unwrap();
    assert!(ledger.inspect().unwrap_err().contains("does not match"));
}

#[test]
fn malformed_stale_duplicate_and_concurrent_inputs_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    let ledger = Locked::open(&folder.path().join("game.sav")).unwrap();
    assert!(Locked::open(&ledger.save).is_err());
    let a = owners(95, "mod", "first");
    ledger.write(None, b"old", Some(&a), false).unwrap();
    assert!(ledger.write(Some(b"bad"), b"new", Some(&a), false).unwrap_err().contains("changed"));
    assert!(ledger.write(Some(b"old"), b"long", Some(&a), false).unwrap_err().contains("size"));
    assert!(compare(&Ownership::Known(a.clone()), Some(&owners(129, "mod", "first"))).is_err());
    assert!(compare(&Ownership::Known(a.clone()), Some(&Owners::from([(95, owner("mod", "first")), (96, owner("mod", "first"))]))).is_err());
    assert!(compare(&Ownership::Known(a.clone()), Some(&owners(95, "con", "first"))).is_err());
    assert_eq!(fs::read(&ledger.save).unwrap(), b"old");
    fs::write(&ledger.record, br#"{"schema":1,"operation":"advance","previous":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","ownership":{"state":"known","characters":{"95":{"mod_id":"m","key":"a"},"95":{"mod_id":"m","key":"b"}}}},"pending":null}"#).unwrap();
    assert!(ledger.inspect().unwrap_err().contains("duplicate character number"));
    fs::write(&ledger.record, b"broken").unwrap();
    assert!(ledger.inspect().is_err());
    fs::remove_file(&ledger.record).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Unknown(Owners::new())));
    fs::write(&ledger.save, vec![1; MAX_SAVE + 1]).unwrap();
    assert!(ledger.inspect().is_err());
}

#[test]
fn copying_uses_source_provenance_and_rejects_ambiguous_equal_bytes() {
    let folder = tempfile::tempdir().unwrap();
    let source = Locked::open(&folder.path().join("source.sav")).unwrap();
    let target = Locked::open(&folder.path().join("target.sav")).unwrap();
    let a = owners(95, "mod-a", "first");
    let b = owners(96, "mod-b", "second");
    source.write(None, b"src", Some(&a), false).unwrap();
    target.write(None, b"dst", Some(&b), false).unwrap();
    target.copy_from(&source, Some(b"dst"), Some(&a), false).unwrap();
    assert_eq!(target.inspect().unwrap(), (Some(b"src".to_vec()), Some(Ownership::Known(a.clone()))));
    assert_eq!(source.inspect().unwrap().1, Some(Ownership::Known(a)));
    let other = Locked::open(&folder.path().join("other.sav")).unwrap();
    other.write(None, b"src", Some(&b), false).unwrap();
    let before = fs::read(&target.record).unwrap();
    assert!(target.copy_from(&other, Some(b"src"), Some(&b), false).unwrap_err().contains("Identical"));
    assert_eq!(fs::read(&target.record).unwrap(), before);
    assert_eq!(fs::read(&target.save).unwrap(), b"src");
}

#[test]
fn copying_legacy_data_and_interrupted_replacement_preserves_provenance() {
    let folder = tempfile::tempdir().unwrap();
    let source_path = folder.path().join("source.sav");
    fs::write(&source_path, b"src").unwrap();
    let source = Locked::open(&source_path).unwrap();
    let target = Locked::open(&folder.path().join("target.sav")).unwrap();
    let a = owners(95, "mod", "first");
    target.write(None, b"dst", Some(&a), false).unwrap();
    assert!(target.copy_from(&source, Some(b"dst"), Some(&a), false).unwrap_err().contains("unknown"));
    target.copy_from(&source, Some(b"dst"), Some(&a), true).unwrap();
    assert_eq!(target.inspect().unwrap().1, Some(Ownership::Unknown(a.clone())));
    let known = Ownership::Known(a.clone());
    let staged = Journal { schema: SCHEMA, operation: Operation::Replace,
        previous: Some(Entry { sha256: digest(b"src"), ownership: Ownership::Unknown(a) }),
        pending: Some(Entry { sha256: digest(b"new"), ownership: known.clone() }),
    };
    put_journal(&target.record, &staged).unwrap();
    assert!(matches!(target.inspect().unwrap().1, Some(Ownership::Unknown(_))));
    fs::write(&target.save, b"new").unwrap();
    assert_eq!(target.inspect().unwrap().1, Some(known));
}

#[test]
fn journal_never_discards_reservations_or_promotes_unknown_history() {
    let folder = tempfile::tempdir().unwrap();
    let ledger = Locked::open(&folder.path().join("game.sav")).unwrap();
    let a = owners(95, "mod", "first");
    let old = Entry { sha256: digest(b"old"), ownership: Ownership::Unknown(a.clone()) };
    for next in [Ownership::Known(a), Ownership::Unknown(Owners::new())] {
        let journal = Journal { schema: SCHEMA, operation: Operation::Advance,
            previous: Some(old.clone()), pending: Some(Entry { sha256: digest(b"new"), ownership: next }) };
        put_journal(&ledger.record, &journal).unwrap();
        assert!(read_journal(&ledger.record).unwrap_err().contains("transition"));
    }
}
