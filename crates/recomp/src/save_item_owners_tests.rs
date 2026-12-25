use super::*;
use std::fs;

fn owner(number: usize, id: &str) -> Owners {
    Owners::from([(number, id.to_string())])
}

#[test]
fn new_save_retains_removed_ids_and_refuses_a_different_owner() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("game.sav");
    let ledger = Locked::open(&save).unwrap();
    let a = owner(601, "sword");
    assert!(ledger.write(None, b"one", Some(&a), false).unwrap());
    assert_eq!(ledger.inspect().unwrap(), (Some(b"one".to_vec()), Some(Ownership::Known(a.clone()))));
    // Removal cannot free an ID: an old backup can still contain that item.
    assert!(ledger.write(Some(b"one"), b"two", Some(&Owners::new()), false).unwrap());
    let record = fs::read(&ledger.record).unwrap();
    let error = ledger.write(Some(b"two"), b"new", Some(&owner(601, "other")), false).unwrap_err();
    assert!(error.contains("sword") && error.contains("other"));
    assert_eq!(fs::read(&save).unwrap(), b"two");
    assert_eq!(fs::read(&ledger.record).unwrap(), record);
    assert!(ledger.write(Some(b"two"), b"old", Some(&a), false).unwrap());
}

#[test]
fn legacy_and_unknown_pack_require_consent_and_keep_reservations() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("legacy.sav");
    fs::write(&save, b"old").unwrap();
    let ledger = Locked::open(&save).unwrap();
    let a = owner(601, "sword");
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Unknown(Owners::new())));
    assert!(ledger.write(Some(b"old"), b"new", Some(&a), false).unwrap_err().contains("unknown"));
    assert_eq!(fs::read(&save).unwrap(), b"old");
    assert!(!ledger.record.exists());
    ledger.write(Some(b"old"), b"new", Some(&a), true).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Unknown(a.clone())));
    assert!(ledger.write(Some(b"new"), b"bad", Some(&owner(601, "other")), true).unwrap_err().contains("sword"));
    ledger.write(Some(b"new"), b"end", Some(&a), true).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Unknown(a)));
}

#[test]
fn unknown_pack_taints_known_history_without_forgetting_owners() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("game.sav");
    let ledger = Locked::open(&save).unwrap();
    let a = owner(601, "sword");
    ledger.write(None, b"one", Some(&a), false).unwrap();
    assert!(ledger.write(Some(b"one"), b"two", None, false).unwrap_err().contains("unknown"));
    ledger.write(Some(b"one"), b"two", None, true).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Unknown(a)));
    assert!(ledger.write(Some(b"two"), b"end", Some(&owner(601, "other")), true).is_err());
}

#[test]
fn interrupted_publication_recovers_the_matching_generation() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("game.sav");
    let ledger = Locked::open(&save).unwrap();
    let a = Ownership::Known(owner(601, "sword"));
    let mut expanded = owner(601, "sword");
    expanded.insert(602, "shield".into());
    let b = Ownership::Known(expanded);
    let staged = Journal {
        schema: SCHEMA,
        operation: Operation::Advance,
        previous: Some(Entry { sha256: digest(b"old"), ownership: a.clone() }),
        pending: Some(Entry { sha256: digest(b"new"), ownership: b.clone() }),
    };
    fs::write(&save, b"old").unwrap();
    put_journal(&ledger.record, &staged).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(a));
    fs::write(&save, b"new").unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(b));
    fs::write(&save, b"bad").unwrap();
    assert!(ledger.inspect().unwrap_err().contains("does not match"));
}

#[test]
fn malformed_stale_and_concurrent_inputs_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join("game.sav");
    let ledger = Locked::open(&save).unwrap();
    assert!(Locked::open(&save).is_err());
    let a = owner(601, "sword");
    ledger.write(None, b"old", Some(&a), false).unwrap();
    assert!(ledger.write(Some(b"bad"), b"new", Some(&a), false).unwrap_err().contains("changed"));
    assert!(ledger.write(Some(b"old"), b"long", Some(&a), false).unwrap_err().contains("size"));
    assert!(ledger.write(Some(b"old"), b"new", Some(&owner(600, "bad")), false).is_err());
    assert!(compare(&Ownership::Known(a.clone()), Some(&owner(601, "con"))).is_err());
    assert!(compare(&Ownership::Unknown(owner(600, "bad")), Some(&a)).is_err());
    assert_eq!(fs::read(&save).unwrap(), b"old");
    fs::write(&ledger.record, br#"{"schema":1,"operation":"advance","previous":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","ownership":{"state":"known","items":{"601":"a","601":"b"}}},"pending":null}"#).unwrap();
    assert!(ledger.inspect().unwrap_err().contains("duplicate item number"));
    fs::write(&ledger.record, b"broken").unwrap();
    assert!(ledger.inspect().is_err());
    fs::remove_file(&ledger.record).unwrap();
    assert_eq!(ledger.inspect().unwrap().1, Some(Ownership::Unknown(Owners::new())));
    fs::write(&save, vec![1; MAX_SAVE + 1]).unwrap();
    assert!(ledger.inspect().is_err());
}

#[test]
fn copying_uses_source_provenance_and_rejects_ambiguous_equal_bytes() {
    let folder = tempfile::tempdir().unwrap();
    let source = Locked::open(&folder.path().join("source.sav")).unwrap();
    let target = Locked::open(&folder.path().join("target.sav")).unwrap();
    let a = owner(601, "sword");
    let b = owner(602, "shield");
    source.write(None, b"src", Some(&a), false).unwrap();
    target.write(None, b"dst", Some(&b), false).unwrap();
    target.copy_from(&source, Some(b"dst"), Some(&a), false).unwrap();
    assert_eq!(target.inspect().unwrap(), (Some(b"src".to_vec()), Some(Ownership::Known(a.clone()))));
    assert_eq!(source.inspect().unwrap().1, Some(Ownership::Known(a)));
    // Same raw bytes can encode different identity histories; a crash could
    // otherwise make the pre-write bytes look like the copied provenance.
    let other = Locked::open(&folder.path().join("other.sav")).unwrap();
    other.write(None, b"src", Some(&b), false).unwrap();
    let before = fs::read(&target.record).unwrap();
    assert!(target.copy_from(&other, Some(b"src"), Some(&b), false).unwrap_err().contains("Identical"));
    assert_eq!(fs::read(&target.record).unwrap(), before);
    assert_eq!(fs::read(&target.save).unwrap(), b"src");
}

#[test]
fn copying_unknown_or_interrupted_replacement_never_guesses_identity() {
    let folder = tempfile::tempdir().unwrap();
    let source_path = folder.path().join("source.sav");
    fs::write(&source_path, b"src").unwrap();
    let source = Locked::open(&source_path).unwrap();
    let target = Locked::open(&folder.path().join("target.sav")).unwrap();
    let a = owner(601, "sword");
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
