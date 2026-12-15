use super::*;
use crate::mod_archive::tests::tar_gz;
use crate::mod_plan::{add, update};
use std::cell::RefCell;

pub(crate) const ONE: &str = "1111111111111111111111111111111111111111";
pub(crate) const TWO: &str = "2222222222222222222222222222222222222222";
pub(crate) const THREE: &str = "3333333333333333333333333333333333333333";

/// Answers by address, and what was asked.
#[derive(Default)]
pub(crate) struct Fake(RefCell<BTreeMap<String, Vec<u8>>>, RefCell<Vec<String>>);
impl Fake {
    pub(crate) fn set(&self, url: &str, bytes: Vec<u8>) {
        self.0.borrow_mut().insert(url.into(), bytes);
    }
    pub(crate) fn repository(&self, url: &str, names: &[(&str, &str)]) {
        self.set(&format!("{url}.git/info/refs?service=git-upload-pack"), list(names));
    }
}
impl Net for Fake {
    fn get(&self, url: &str, _: u64) -> Result<Vec<u8>, Failure> {
        self.1.borrow_mut().push(url.into());
        let refused = Failure::from_answer(format!("{url}: 404"), "HTTP/2 404\r\n", 0);
        self.0.borrow().get(url).cloned().ok_or(refused)
    }
    fn head(&self, url: &str) -> Result<String, Failure> {
        self.get(&format!("head {url}"), 0).map(|bytes| String::from_utf8(bytes).unwrap())
    }
}

fn list(names: &[(&str, &str)]) -> Vec<u8> {
    let line = |text: String| format!("{:04x}{text}", text.len() + 4);
    let mut result = line("# service=git-upload-pack\n".into()) + "0000";
    for (i, (commit, name)) in names.iter().enumerate() {
        let abilities = if i == 0 { "\0multi_ack symref=HEAD:refs/heads/trunk agent=git/2" } else { "" };
        result += &line(format!("{commit} {name}{abilities}\n"));
    }
    (result + "0000").into_bytes()
}

/// The automatic check, as if enough time had gone by.
fn check_later(net: &dyn Net, folder: &Path) -> Outcome {
    edit_links(folder, |links| {
        links.hosts.clear();
        links.mods.values_mut().for_each(|origin| origin.checked = 0);
    })
    .unwrap();
    check(net, folder, true).unwrap()
}

pub(crate) fn manifest(id: &str, version: &str) -> String {
    format!("id = \"{id}\"\napi = 1\nname = \"The {id}\"\nversion = \"{version}\"\ndescription = \"Test\"\n")
}

#[test]
fn links_of_many_services_are_understood() {
    let repository = |link: &str| match parse(link).unwrap() {
        Link::Repository { url, follow: Follow::Latest } => (url, String::new()),
        Link::Repository { url, follow: Follow::Named(name) } => (url, name),
        Link::Archive { url } => (url, "archive".into()),
    };
    for (link, url, name) in [
        ("https://github.com/a/b", "https://github.com/a/b", ""),
        (" github.com/a/b.git/ ", "https://github.com/a/b", ""),
        ("git@gitlab.com:group/sub/b.git", "https://gitlab.com/group/sub/b", ""),
        ("https://github.com/a/b/releases/latest", "https://github.com/a/b", ""),
        ("https://github.com/a/b/releases/tag/v1.2", "https://github.com/a/b", "v1.2"),
        ("https://github.com/a/b/tree/main/mods/x?tab=readme", "https://github.com/a/b", "main/mods/x"),
        ("https://gitlab.com/group/sub/b/-/tree/main/x", "https://gitlab.com/group/sub/b", "main/x"),
        ("https://codeberg.org/a/b/src/branch/main", "https://codeberg.org/a/b", "main"),
        ("https://git.example.org/a/b/src/tag/v1", "https://git.example.org/a/b", "v1"),
        ("https://example.org/files/mod.ZIP?x=1", "https://example.org/files/mod.ZIP?x=1", "archive"),
        ("http://127.0.0.1:8000/a/b", "http://127.0.0.1:8000/a/b", ""),
    ] {
        assert_eq!(repository(link), (url.into(), name.into()), "{link}");
    }
    for bad in [
        "", "hello", "http://github.com/a/b", "file:///etc/passwd", "https://me:secret@github.com/a/b", "https://github.com/a", "--output=x",
        "https://github.com/a/../b", "https://github.com/a/b/issues/3", "https://github.com/a/b c", "http://127.0.0.1.evil.org/a/b",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_highest_version_tag_is_preferred_to_the_branch() {
    let net = Fake::default();
    let link = |text: &str| Asked::new(&net).release(text, &[]);
    net.repository("https://github.com/a/b", &[(ONE, "HEAD"), (ONE, "refs/heads/trunk"), (TWO, "refs/heads/trunk/new"), (TWO, "refs/heads/side")]);
    let release = link("https://github.com/a/b").unwrap();
    assert_eq!((release.label.as_str(), release.revision.as_str(), release.tag), ("trunk 11111111", ONE, None));
    assert_eq!(release.archives, [format!("https://github.com/a/b/archive/{ONE}.tar.gz")]);
    let named = link("https://github.com/a/b/tree/trunk/new/mods").unwrap();
    assert_eq!((named.revision.as_str(), named.path.as_str()), (TWO, "mods"));
    assert!(link("https://github.com/a/b/tree/absent").unwrap_err().to_string().contains("no branch or tag"));
    net.repository(
        "https://github.com/a/b",
        &[(ONE, "HEAD"), (ONE, "refs/tags/v1.9"), (TWO, "refs/tags/v1.10"), (THREE, "refs/tags/v1.10^{}"), (ONE, "refs/tags/v2.0-beta")],
    );
    let release = link("https://github.com/a/b").unwrap();
    assert_eq!((release.label.as_str(), release.revision.as_str()), ("v1.10", THREE));
    assert!(link("https://github.com/a/absent").unwrap_err().to_string().contains("no public repository"));
    assert!(references(b"<html>").is_err() && references(b"0004").is_err() && references(b"fffff").is_err());
}

#[test]
fn a_mod_is_added_checked_updated_and_restored() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("mods");
    let net = Fake::default();
    let url = "https://codeberg.org/a/b";
    let version = |commit: &str, files: &[(&str, &[u8])]| net.set(&format!("{url}/archive/{commit}.tar.gz"), tar_gz(files));
    net.repository(url, &[(ONE, "HEAD"), (ONE, "refs/tags/v1.0")]);
    version(ONE, &[("b/mod.toml", manifest("faces", "1.0").as_bytes()), ("b/README.md", b"x"), ("b/run.exe", b"x")]);
    assert_eq!(add(&net, &folder, url).unwrap(), ["The faces 1.0"]);
    assert!(folder.join("faces/README.md").is_file() && !folder.join("faces/run.exe").exists());
    assert!(add(&net, &folder, url).unwrap_err().to_string().contains("already installed"));
    assert!(mods::active(&folder).unwrap());
    // Just installed, so there is nothing to ask yet.
    assert!(!check_is_due(&folder));
    assert_eq!(check_later(&net, &folder), Outcome::default());
    assert!(!check_is_due(&folder));

    net.repository(url, &[(TWO, "HEAD"), (ONE, "refs/tags/v1.0"), (TWO, "refs/tags/v1.1")]);
    assert_eq!(check_later(&net, &folder).titles, ["The faces 1.0 -> v1.1"]);
    assert_eq!(shown(&folder).unwrap()["faces"].available.as_deref(), Some("v1.1"));
    // A version that this game cannot use leaves the current one in place.
    version(TWO, &[("b/mod.toml", b"id = \"faces\"\napi = 99\nfuture = 1\n")]);
    let outcome = update(&net, &folder, None).unwrap();
    assert!(outcome.titles.is_empty() && outcome.errors[0].contains("needs mod API 99"), "{outcome:?}");
    assert!(std::fs::read_to_string(folder.join("faces/mod.toml")).unwrap().contains("1.0"));
    version(TWO, &[("b/mod.toml", manifest("faces", "1.1").as_bytes())]);
    assert_eq!(update(&net, &folder, None).unwrap().titles, ["The faces 1.1"]);
    let asked = net.1.borrow().len();
    assert_eq!(update(&net, &folder, None).unwrap(), Outcome::default());
    assert_eq!(net.1.borrow().len(), asked, "nothing is asked without a known update");
    assert!(!folder.join("faces/README.md").exists());
    assert_eq!(shown(&folder).unwrap()["faces"].available, None);
    assert_eq!(restore(&folder, "faces").unwrap(), "The faces 1.0");
    assert_eq!(restore(&folder, "faces").unwrap(), "The faces 1.1");
    assert!(restore(&folder, "../mods").is_err());
    // Hidden folders are not mods, and no download is left behind.
    assert_eq!(mods::installed(&folder).unwrap().len(), 1);
    let left = std::fs::read_dir(&folder).unwrap().flatten().filter(|entry| entry.file_name().to_string_lossy().starts_with(".incoming")).count();
    assert_eq!(left, 0);
    // A tag that was taken back does not offer the old version.
    net.repository(url, &[(ONE, "HEAD"), (ONE, "refs/tags/v1.0")]);
    assert_eq!(check_later(&net, &folder), Outcome::default());
    set_automatic(&folder, false).unwrap();
    assert!(!automatic(&folder) && shown(&folder).unwrap().contains_key("faces"));
}

#[test]
fn a_repository_can_hold_several_mods_and_must_hold_one() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    let url = "https://github.com/a/set";
    let archive = format!("{url}/archive/{ONE}.tar.gz");
    net.repository(url, &[(ONE, "HEAD"), (ONE, "refs/heads/trunk")]);
    net.set(&archive, tar_gz(&[("s/README.md", b"x"), ("s/mods/one/mod.toml", manifest("one", "1").as_bytes()), ("s/mods/two/mod.toml", manifest("two", "1").as_bytes())]));
    assert_eq!(add(&net, folder.path(), url).unwrap().len(), 2);
    assert!(!mods::active(folder.path()).unwrap());
    assert!(add(&net, folder.path(), &format!("{url}/tree/trunk/mods/two")).unwrap_err().to_string().contains("already a mod"));
    net.set(&archive, tar_gz(&[("s/README.md", b"x"), ("s/data/items.json", b"{}")]));
    assert!(add(&net, folder.path(), url).unwrap_err().to_string().contains("not a mod for this game"));
    net.set(&archive, tar_gz(&[("s/mod.toml", b"id = \"old\"")]));
    assert!(add(&net, folder.path(), url).unwrap_err().to_string().contains("does not say which mod API"));
    net.set(&archive, tar_gz(&[("s/mod.toml", manifest("bad", "1").as_bytes()), ("s/data/item.json", b"{}")]));
    let error = add(&net, folder.path(), url).unwrap_err();
    assert!(error.contains("item.json") && !folder.path().join("bad").exists(), "{error}");
}

#[test]
fn archives_and_published_sources_are_followed() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    let url = "https://example.org/zip.tar.gz";
    let head = format!("head {url}");
    net.set(&head, b"HTTP/2 302\r\netag: \"moved\"\r\n\r\nHTTP/2 200\r\nETag: \"a\"\r\nLast-Modified: today\r\nServer: BaseHTTP/0.6\r\n".to_vec());
    net.set(url, tar_gz(&[("mod.toml", manifest("file", "1").as_bytes())]));
    add(&net, folder.path(), url).unwrap();
    assert_eq!(check_later(&net, folder.path()), Outcome::default());
    net.set(&head, b"HTTP/2 200\r\nETag: \"b\"\r\nLast-Modified: tomorrow\r\n".to_vec());
    assert_eq!(check_later(&net, folder.path()).titles, ["The file 1 -> tomorrow"]);

    // Put there by hand: asked only on request.
    let by_hand = folder.path().join("hand");
    std::fs::create_dir(&by_hand).unwrap();
    std::fs::write(by_hand.join(mods::MANIFEST), manifest("hand", "1.0") + "source = \"https://github.com/a/hand\"\n").unwrap();
    net.repository("https://github.com/a/hand", &[(ONE, "HEAD"), (ONE, "refs/tags/v1.1")]);
    assert_eq!(check_later(&net, folder.path()).titles.len(), 1);
    assert_eq!(check(&net, folder.path(), false).unwrap().titles, ["The file 1 -> tomorrow", "The hand 1.0 -> v1.1"]);
}

/// Mods of many repositories, all due: `site` and how many on it.
fn many(folder: &Path, net: &Fake, sites: &[(&str, usize)]) {
    let mut origins = BTreeMap::new();
    for (site, count) in sites {
        for i in 0..*count {
            let id = format!("{}-{i:02}", site.replace('.', "-"));
            std::fs::create_dir_all(folder.join(&id)).unwrap();
            std::fs::write(folder.join(&id).join(mods::MANIFEST), manifest(&id, "1.0")).unwrap();
            let link = format!("https://{site}/a/{id}");
            net.repository(&link, &[(ONE, "HEAD"), (TWO, "refs/tags/v2.0")]);
            origins.insert(id, Origin { link, label: "v1.0".into(), tag: Some("v1.0".into()), revision: ONE.into(), checked: i as u64, ..Default::default() });
        }
    }
    edit_links(folder, |links| links.mods = origins).unwrap();
}

#[test]
fn many_mods_are_looked_up_in_turns_for_each_site() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    many(folder.path(), &net, &[("github.com", 40), ("codeberg.org", 12), ("git.example.org", 1)]);
    let asked = |site: &str| net.1.borrow().iter().filter(|url| url.contains(site)).count();
    let step = || (check(&net, folder.path(), true).unwrap().titles.len(), asked("github.com"), asked("codeberg.org"), asked("example.org"));
    assert_eq!(step(), (11, 5, 5, 1));
    // The oldest go first, and the next turn goes on from there.
    assert!(net.1.borrow().iter().any(|url| url.contains("github-com-04")) && !net.1.borrow().iter().any(|url| url.contains("github-com-05")));
    assert_eq!(step(), (10, 10, 10, 1));
    // Codeberg had its half of the hour; the player keeps the rest.
    assert_eq!(step(), (5, 15, 10, 1));
    assert_eq!(step(), (0, 15, 10, 1));
    assert!(!check_is_due(folder.path()));
    // On request everything is asked until the hour is full, and what was found stays.
    let outcome = check(&net, folder.path(), false).unwrap();
    assert_eq!((asked("github.com"), asked("codeberg.org"), outcome.errors.len()), (30, 20, 0));
    assert_eq!(outcome.waiting, 53 - outcome.titles.len());
    assert_eq!(shown(folder.path()).unwrap().values().filter(|shown| shown.available.is_some()).count(), 30 + 12 + 1);
    // Updates wait too, instead of failing.
    let outcome = update(&net, folder.path(), Some("github-com-00")).unwrap();
    assert_eq!(outcome, Outcome { waiting: 1, ..Default::default() });
    assert!(add(&net, folder.path(), "https://github.com/a/new").unwrap_err().contains("github.com was asked enough for now"));
}

/// Refuses everything on one site, or cannot reach it.
struct Refusing<'a>(&'a Fake, &'a str, Failure);
impl Net for Refusing<'_> {
    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>, Failure> {
        if !url.contains(self.1) {
            return self.0.get(url, limit);
        }
        self.0.1.borrow_mut().push(url.into());
        Err(self.2.clone())
    }
    fn head(&self, _: &str) -> Result<String, Failure> {
        unreachable!()
    }
}

#[test]
fn a_site_that_refuses_does_not_stop_the_others() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    let sites = [("github.com", 4), ("codeberg.org", 3)];
    let asked = || net.1.borrow().iter().filter(|url| url.contains("github.com")).count();
    many(folder.path(), &net, &sites);
    let refusing = Refusing(&net, "github.com", Failure::from_answer("429".into(), "HTTP/2 429\r\nretry-after: 1200\r\n", 0));
    let outcome = check(&refusing, folder.path(), true).unwrap();
    assert_eq!((outcome.titles.len(), outcome.waiting, outcome.errors.len(), asked()), (3, 4, 0, 1));
    // The wait outlives the program, and the mods keep their place in the queue.
    assert!(!check_is_due(folder.path()));
    assert_eq!(read_links(folder.path()).unwrap().mods["github-com-00"].checked, 0);
    assert_eq!(check(&net, folder.path(), false).unwrap().waiting, 4);

    // Without a connection one question is enough to know.
    edit_links(folder.path(), |links| links.hosts.clear()).unwrap();
    net.1.borrow_mut().clear();
    let offline = Refusing(&net, "github.com", "no connection".into());
    assert_eq!((check(&offline, folder.path(), true).unwrap().errors.len(), asked()), (4, 1));
    // They go to the end of the queue for an hour, not for a whole turn.
    let checked = read_links(folder.path()).unwrap().mods["github-com-00"].checked;
    assert!(!check_is_due(folder.path()) && now() - checked >= CHECK_EVERY_SECONDS - RETRY_SECONDS);
}

#[test]
fn a_removed_mod_leaves_every_list_but_not_the_disk() {
    let folder = tempfile::tempdir().unwrap();
    let net = Fake::default();
    many(folder.path(), &net, &[("github.com", 2)]);
    mods::add_profile(folder.path(), None).unwrap();
    let aside = remove(folder.path(), "github-com-00").unwrap();
    assert!(aside.join(mods::MANIFEST).is_file());
    assert!(!shown(folder.path()).unwrap().contains_key("github-com-00"));
    for profile in ["profile-2", ""] {
        mods::use_profile(folder.path(), profile).unwrap();
        assert_eq!(mods::enabled_ids(folder.path()).unwrap(), ["github-com-01"]);
    }
    assert!(remove(folder.path(), "github-com-00").is_err() && !has_previous(folder.path(), "github-com-01"));
}
