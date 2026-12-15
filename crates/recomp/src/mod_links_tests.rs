use super::*;
use crate::mod_archive::tests::tar_gz;
use std::cell::RefCell;

const ONE: &str = "1111111111111111111111111111111111111111";
const TWO: &str = "2222222222222222222222222222222222222222";
const THREE: &str = "3333333333333333333333333333333333333333";

/// Answers by address.
#[derive(Default)]
struct Fake(RefCell<BTreeMap<String, Vec<u8>>>);
impl Fake {
    fn set(&self, url: &str, bytes: Vec<u8>) {
        self.0.borrow_mut().insert(url.into(), bytes);
    }
    fn repository(&self, url: &str, names: &[(&str, &str)]) {
        self.set(&format!("{url}.git/info/refs?service=git-upload-pack"), list(names));
    }
}
impl Net for Fake {
    fn get(&self, url: &str, _: u64) -> Result<Vec<u8>, String> {
        self.0.borrow().get(url).cloned().ok_or(format!("{url}: 404"))
    }
    fn head(&self, url: &str) -> Result<String, String> {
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

fn manifest(id: &str, version: &str) -> String {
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
    let link = |text: &str| latest(&net, &parse(text).unwrap());
    net.repository("https://github.com/a/b", &[(ONE, "HEAD"), (ONE, "refs/heads/trunk"), (TWO, "refs/heads/trunk/new"), (TWO, "refs/heads/side")]);
    let release = link("https://github.com/a/b").unwrap();
    assert_eq!((release.label.as_str(), release.revision.as_str(), release.tag), ("trunk 11111111", ONE, None));
    assert_eq!(release.archives, [format!("https://github.com/a/b/archive/{ONE}.tar.gz")]);
    let named = link("https://github.com/a/b/tree/trunk/new/mods").unwrap();
    assert_eq!((named.revision.as_str(), named.path.as_str()), (TWO, "mods"));
    assert!(link("https://github.com/a/b/tree/absent").unwrap_err().contains("no branch or tag"));
    net.repository(
        "https://github.com/a/b",
        &[(ONE, "HEAD"), (ONE, "refs/tags/v1.9"), (TWO, "refs/tags/v1.10"), (THREE, "refs/tags/v1.10^{}"), (ONE, "refs/tags/v2.0-beta")],
    );
    let release = link("https://github.com/a/b").unwrap();
    assert_eq!((release.label.as_str(), release.revision.as_str()), ("v1.10", THREE));
    assert!(link("https://github.com/a/absent").unwrap_err().contains("no public repository"));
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
    assert!(add(&net, &folder, url).unwrap_err().contains("already installed"));
    assert!(mods::active(&folder).unwrap());
    assert!(!check_is_due(&folder) || read_links(&folder).unwrap().checked == 0);
    assert_eq!(check(&net, &folder, false).unwrap(), Outcome::default());
    assert!(!check_is_due(&folder));

    net.repository(url, &[(TWO, "HEAD"), (ONE, "refs/tags/v1.0"), (TWO, "refs/tags/v1.1")]);
    assert_eq!(check(&net, &folder, false).unwrap().titles, ["The faces 1.0 -> v1.1"]);
    assert_eq!(shown(&folder).unwrap()["faces"].available.as_deref(), Some("v1.1"));
    // A version that this game cannot use leaves the current one in place.
    version(TWO, &[("b/mod.toml", b"id = \"faces\"\napi = 99\nfuture = 1\n")]);
    let outcome = update(&net, &folder, None).unwrap();
    assert!(outcome.titles.is_empty() && outcome.errors[0].contains("needs mod API 99"), "{outcome:?}");
    assert!(std::fs::read_to_string(folder.join("faces/mod.toml")).unwrap().contains("1.0"));
    version(TWO, &[("b/mod.toml", manifest("faces", "1.1").as_bytes())]);
    assert_eq!(update(&net, &folder, None).unwrap().titles, ["The faces 1.1"]);
    assert_eq!(update(&net, &folder, None).unwrap(), Outcome::default());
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
    assert_eq!(check(&net, &folder, false).unwrap(), Outcome::default());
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
    assert!(add(&net, folder.path(), &format!("{url}/tree/trunk/mods/two")).unwrap_err().contains("already a mod"));
    net.set(&archive, tar_gz(&[("s/README.md", b"x"), ("s/data/items.json", b"{}")]));
    assert!(add(&net, folder.path(), url).unwrap_err().contains("not a mod for this game"));
    net.set(&archive, tar_gz(&[("s/mod.toml", b"id = \"old\"")]));
    assert!(add(&net, folder.path(), url).unwrap_err().contains("does not say which mod API"));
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
    net.set(&head, b"HTTP/2 302\r\netag: \"moved\"\r\n\r\nHTTP/2 200\r\nETag: \"a\"\r\nLast-Modified: today\r\n".to_vec());
    net.set(url, tar_gz(&[("mod.toml", manifest("file", "1").as_bytes())]));
    add(&net, folder.path(), url).unwrap();
    assert_eq!(check(&net, folder.path(), false).unwrap(), Outcome::default());
    net.set(&head, b"HTTP/2 200\r\nETag: \"b\"\r\nLast-Modified: tomorrow\r\n".to_vec());
    assert_eq!(check(&net, folder.path(), false).unwrap().titles, ["The file 1 -> tomorrow"]);

    // Put there by hand: asked only on request.
    let by_hand = folder.path().join("hand");
    std::fs::create_dir(&by_hand).unwrap();
    std::fs::write(by_hand.join(mods::MANIFEST), manifest("hand", "1.0") + "source = \"https://github.com/a/hand\"\n").unwrap();
    net.repository("https://github.com/a/hand", &[(ONE, "HEAD"), (ONE, "refs/tags/v1.1")]);
    assert_eq!(check(&net, folder.path(), false).unwrap().titles.len(), 1);
    assert_eq!(check(&net, folder.path(), true).unwrap().titles, ["The file 1 -> tomorrow", "The hand 1.0 -> v1.1"]);
}
