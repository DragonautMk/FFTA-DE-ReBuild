use super::*;
use crate::mod_archive::tests::tar_gz;
use crate::mod_links::check;
use crate::mod_links::tests::{manifest, Fake, ONE, THREE, TWO};
use std::fs;

/// A repository with these releases: tag, commit, and lines to add to the description.
fn publish(net: &Fake, id: &str, releases: &[(&str, &str, &str)]) {
    let url = format!("https://github.com/a/{id}");
    let tags: Vec<_> = releases.iter().map(|(version, commit, _)| (*commit, format!("refs/tags/v{version}"))).collect();
    let mut names = vec![(releases[0].1, "HEAD")];
    names.extend(tags.iter().map(|(commit, name)| (*commit, name.as_str())));
    net.repository(&url, &names);
    for (version, commit, more) in releases {
        net.set(&format!("{url}/archive/{commit}.tar.gz"), tar_gz(&[("x/mod.toml", (manifest(id, version) + more).as_bytes())]));
    }
}
fn needs(text: &str) -> String {
    let id = text.split(' ').next().unwrap();
    format!("requires = [{{ mod = \"{text}\", source = \"https://github.com/a/{id}\" }}]\n")
}
fn state(folder: &Path) -> Vec<String> {
    mods::installed(folder).unwrap().iter().map(|found| format!("{} {}{}", found.id, found.version, if found.enabled { "+" } else { "-" })).collect()
}
fn by_hand(folder: &Path, id: &str, version: &str, more: &str) {
    fs::create_dir_all(folder.join(id)).unwrap();
    fs::write(folder.join(id).join(mods::MANIFEST), manifest(id, version) + more).unwrap();
}

#[test]
fn a_mod_brings_the_exact_version_it_needs() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    publish(&net, "hats", &[("1.0", ONE, &needs("heads = 1.2"))]);
    publish(&net, "heads", &[("1.1", ONE, ""), ("1.2", TWO, &needs("bodies >= 2")), ("1.3", THREE, "")]);
    publish(&net, "bodies", &[("2.5", ONE, "")]);
    let plan = prepare(&net, folder.path(), "https://github.com/a/hats").unwrap();
    assert_eq!(plan.titles(), ["The hats 1.0", "The heads 1.2", "The bodies 2.5"]);
    assert!(state(folder.path()).is_empty(), "looking installs nothing");
    plan.install(folder.path()).unwrap();
    // In the list too, what a mod needs comes before it.
    assert_eq!(state(folder.path()), ["bodies 2.5+", "heads 1.2+", "hats 1.0+"]);
    // What needs another mod loads after it, so every one is in use.
    assert!(mods::resolve(&[folder.path().into()]).unwrap().skipped.is_empty());

    // The later version of heads stays out until hats accepts it.
    let outcome = check(&net, folder.path(), false).unwrap();
    assert_eq!((outcome.titles.len(), outcome.held.clone()), (0, vec!["The heads 1.2 -> v1.3 (The hats 1.0 needs \"heads\" = 1.2)".to_string()]));
    assert_eq!(update(&net, folder.path(), Some("heads")).unwrap().held, outcome.held);
    publish(&net, "hats", &[("1.0", ONE, &needs("heads = 1.2")), ("1.1", TWO, &needs("heads = 1.3"))]);
    assert_eq!(check(&net, folder.path(), false).unwrap().titles, ["The hats 1.0 -> v1.1"]);
    assert_eq!(update(&net, folder.path(), None).unwrap().titles, ["The hats 1.1", "The heads 1.3"]);
    assert!(mods::resolve(&[folder.path().into()]).unwrap().skipped.is_empty());
    let left = fs::read_dir(folder.path()).unwrap().flatten().filter(|entry| entry.file_name().to_string_lossy().starts_with(".incoming")).count();
    assert_eq!(left, 0);
}

#[test]
fn needs_that_cannot_be_met_are_explained() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    let link = |id: &str| format!("https://github.com/a/{id}");
    publish(&net, "heads", &[("1.1", ONE, ""), ("1.2", TWO, "")]);
    publish(&net, "hats", &[("1", ONE, &needs("heads = 1.2"))]);
    publish(&net, "old", &[("1", ONE, &needs("heads < 1.2"))]);
    publish(&net, "gone", &[("1", ONE, &needs("heads = 1.5"))]);
    publish(&net, "plain", &[("1", ONE, "requires = [\"elsewhere = 3\"]\n")]);
    add(&net, folder.path(), &link("hats")).unwrap();
    // Two mods that want different versions of a third cannot both have their way.
    let error = prepare(&net, folder.path(), &link("old")).err().unwrap();
    assert!(error.contains("The hats 1 needs \"heads\" = 1.2, The old 1 needs \"heads\" < 1.2"), "{error}");
    let error = prepare(&net, folder.path(), &link("gone")).err().unwrap();
    assert!(error.contains("no release at https://github.com/a/heads fits"), "{error}");
    // Nobody tells where this one is, so the player gets to know before choosing.
    let plan = prepare(&net, folder.path(), &link("plain")).unwrap();
    assert_eq!(plan.missing, ["The plain 1 needs the mod \"elsewhere\" = 3"]);
    drop(plan);
    by_hand(folder.path(), "elsewhere", "2", "");
    let plan = prepare(&net, folder.path(), &link("plain")).unwrap();
    assert_eq!(plan.missing, ["The plain 1 needs the mod \"elsewhere\" = 3, but the one in the folder is 2"]);
    // A release must be what its name says.
    net.set("https://github.com/a/plain/archive/1111111111111111111111111111111111111111.tar.gz", tar_gz(&[("x/mod.toml", manifest("plain", "1.1").as_bytes())]));
    assert!(prepare(&net, folder.path(), &link("plain")).err().unwrap().contains("called v1, but its mod.toml says version 1.1"));
}

#[test]
fn an_installed_mod_gets_what_it_lacks() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    publish(&net, "heads", &[("1.2", TWO, "")]);
    by_hand(folder.path(), "hats", "1", "requires = [\"bodies\", { mod = \"heads = 1.2\", source = \"https://github.com/a/heads\" }]\n");
    by_hand(folder.path(), "bodies", "1", "");
    mods::set_enabled(folder.path(), "bodies", false).unwrap();
    let installed = mods::installed(folder.path()).unwrap();
    assert!(lacks(installed.iter().find(|found| found.id == "hats").unwrap(), &installed));
    let plan = prepare_needs(&net, folder.path(), "hats").unwrap();
    assert_eq!((plan.titles(), plan.turned_on.clone()), (vec!["The heads 1.2".to_string()], vec!["The bodies 1".to_string()]));
    plan.install(folder.path()).unwrap();
    let installed = mods::installed(folder.path()).unwrap();
    assert!(installed.iter().all(|found| found.enabled && !lacks(found, &installed)));
    assert!(prepare_needs(&net, folder.path(), "hats").unwrap().is_empty());
}

#[test]
fn values_shared_with_active_mods_are_counted_before_installing() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    let items = |price: u32| format!("{{\"schema\":\"ffta-items-1\",\"items\":{{\"0001\":{{\"buy_price\":{price}}}}}}}");
    by_hand(folder.path(), "cheap", "1", "");
    fs::create_dir(folder.path().join("cheap/data")).unwrap();
    fs::write(folder.path().join("cheap/data/items.json"), items(10)).unwrap();
    publish(&net, "dear", &[("1", ONE, "")]);
    let archive = format!("https://github.com/a/dear/archive/{ONE}.tar.gz");
    net.set(&archive, tar_gz(&[("x/mod.toml", manifest("dear", "1").as_bytes()), ("x/data/items.json", items(90).as_bytes())]));
    assert_eq!(prepare(&net, folder.path(), "https://github.com/a/dear").unwrap().shared, [("The cheap 1".to_string(), 1)]);
}

#[test]
fn an_update_tells_its_news_and_keeps_changes_of_the_player() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    let link = "https://github.com/a/hats";
    let items = |price: u32| format!("{{\"schema\":\"ffta-items-1\",\"items\":{{\"0001\":{{\"buy_price\":{price}}}}}}}");
    let release = |version: &str, commit: &str, more: &[(&str, &[u8])]| {
        publish(&net, "hats", &[(version, commit, "")]);
        let description = manifest("hats", version);
        let mut files = vec![("x/mod.toml", description.as_bytes())];
        files.extend(more);
        net.set(&format!("{link}/archive/{commit}.tar.gz"), tar_gz(&files));
    };
    release("1", ONE, &[]);
    add(&net, folder.path(), link).unwrap();
    let notes: &[u8] = b"# 2\n- Cheap hats\n# 1\n- First";
    release("2", TWO, &[("x/CHANGELOG.md", notes), ("x/data/items.json", items(10).as_bytes())]);
    let (plan, _) = prepare_updates(&net, folder.path(), Some("hats")).unwrap();
    let planned = &plan.mods[0];
    assert_eq!((planned.notes.join("/"), planned.new_areas.clone(), planned.changed), ("2/- Cheap hats".into(), vec!["items"], false));
    plan.install(folder.path()).unwrap();

    // The player edits version 2. It can come back, and the update after that keeps it too.
    let price = |place: &str| fs::read_to_string(folder.path().join(place).join("data/items.json")).unwrap_or_default();
    fs::write(folder.path().join("hats/data/items.json"), items(77)).unwrap();
    release("3", THREE, &[("x/data/items.json", items(30).as_bytes())]);
    let (plan, _) = prepare_updates(&net, folder.path(), Some("hats")).unwrap();
    assert!(plan.mods[0].changed);
    plan.install(folder.path()).unwrap();
    assert_eq!((price("hats"), price(".previous/hats")), (items(30), items(77)));
    mod_links::restore(folder.path(), "hats").unwrap();
    mod_links::restore(folder.path(), "hats").unwrap();
    release("4", ONE, &[("x/data/items.json", items(40).as_bytes())]);
    update(&net, folder.path(), Some("hats")).unwrap();
    assert_eq!((price("hats"), price(".previous/hats"), price(".changed/hats-2")), (items(40), items(30), items(77)));
    release("5", TWO, &[]);
    update(&net, folder.path(), Some("hats")).unwrap();
    assert_eq!(fs::read_dir(folder.path().join(".changed")).unwrap().count(), 1, "versions without changes are not kept");
}
