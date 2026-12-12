use super::*;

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
    let folder = folder_with(&[("assets.json", "{}"), ("text/it/strings/names.json", NAMES)]);
    let expected = BTreeMap::from([(7, "Spada".to_string())]);
    assert_eq!(
        read_edits(folder.path()).unwrap(),
        Edits::from([((Table::Strings(1), 3), expected)])
    );
    assert!(read_edits(tempfile::tempdir().unwrap().path()).unwrap().is_empty());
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

/// Published formats stay readable. This folder is frozen: when `ffta-text-2` appears, add
/// a folder for it and convert this one, do not edit it.
#[test]
fn version_1_mod_still_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assets/ffta-text-1");
    let edits = read_edits(&folder).unwrap();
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
