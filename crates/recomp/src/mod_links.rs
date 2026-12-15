//! Mods that come from a link: a repository on GitHub, GitLab, Codeberg or any other Git
//! service, or an archive. The link is kept, so that later versions are found without the player
//! looking for them. Nothing here runs anything from a mod: only its data files are kept.
use crate::mod_archive;
use crate::mod_info;
use crate::mod_pace::{last_answer, Failure, Host, Paced};
use crate::mods;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// In the folder of mods: where each one came from.
const LINKS: &str = "links.toml";
const PREVIOUS: &str = ".previous";
const REMOVED: &str = ".removed";
const MAX_REFERENCES_BYTES: u64 = 32 * 1024 * 1024;
const MAX_ARCHIVE_BYTES: u64 = 256 * 1024 * 1024;
/// Between two automatic checks of one mod.
const CHECK_EVERY_SECONDS: u64 = 6 * 60 * 60;
/// After a check that failed. Others go first meanwhile, so dead links do not hold them up.
const RETRY_SECONDS: u64 = 60 * 60;
/// Links of one site in one automatic check. The others wait for the next one.
const BATCH: usize = 5;

/// The parts of the network used here, so that tests need none.
pub trait Net {
    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>, Failure>;
    /// Response headers without the content.
    fn head(&self, url: &str) -> Result<String, Failure>;
}

/// The `curl` program, part of Windows 10 and later and of nearly every Linux system. It uses the
/// certificates and the proxy of the system.
pub struct Curl;

impl Curl {
    fn run(&self, url: &str, limit: u64, options: &[&str]) -> Result<Vec<u8>, Failure> {
        // A site that refuses tells in the headers how long to wait.
        let headers = tempfile::NamedTempFile::new().map_err(|e| format!("Cannot create a temporary file: {e}"))?;
        let protocols = if is_local(url) { "=http,https" } else { "=https" };
        let limit_text = limit.to_string();
        // -q comes first: the player's curl settings could add headers or passwords.
        let mut command = Command::new("curl");
        command
            .args(["-q", "--silent", "--show-error", "--fail", "--globoff", "--location", "--max-redirs", "5"])
            .args(["--proto", protocols, "--proto-redir", protocols, "--user-agent", "FFTARecomp"])
            .args(["--connect-timeout", "15", "--speed-limit", "500", "--speed-time", "30", "--max-time", "900"])
            .args(["--max-filesize", &limit_text])
            .arg("--dump-header")
            .arg(headers.path())
            .args(options)
            .args(["--url", url])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000); // No extra console window.
        }
        let mut child = command.spawn().map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "the program curl is needed to download mods, but it is not installed".to_string(),
            _ => format!("cannot start curl: {e}"),
        })?;
        let mut bytes = Vec::new();
        let read = child.stdout.take().unwrap().take(limit + 1).read_to_end(&mut bytes);
        if read.is_err() || bytes.len() as u64 > limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{url}: the download is larger than {} MiB", limit / 1024 / 1024).into());
        }
        let mut message = String::new();
        let _ = child.stderr.take().unwrap().take(4096).read_to_string(&mut message);
        if !child.wait().map_err(|e| e.to_string())?.success() {
            let message = format!("{url}: {}", message.trim().trim_start_matches("curl: "));
            let headers = std::fs::read(headers.path()).unwrap_or_default();
            return Err(Failure::from_answer(message, &String::from_utf8_lossy(&headers), now()));
        }
        Ok(bytes)
    }
}

impl Net for Curl {
    fn get(&self, url: &str, limit: u64) -> Result<Vec<u8>, Failure> {
        self.run(url, limit, &[])
    }
    fn head(&self, url: &str) -> Result<String, Failure> {
        Ok(String::from_utf8_lossy(&self.run(url, MAX_REFERENCES_BYTES, &["--head"])?).into_owned())
    }
}

/// Authors can try a link on their own computer; everything else must be encrypted.
fn is_local(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("http://") else { return false };
    let host = rest.split('/').next().unwrap_or_default();
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    name == "127.0.0.1" || name == "localhost"
}

/// Which version of a repository to use.
#[derive(Clone, Debug, PartialEq)]
enum Follow {
    /// The highest version tag, or the main branch when there is none.
    Latest,
    /// Branch or tag, then maybe a folder; only the list of references can tell them apart.
    Named(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Link {
    Repository { url: String, follow: Follow },
    Archive { url: String },
}

/// Sites where a repository is always an author and a name.
const TWO_NAMES: [&str; 5] = ["github.com", "www.github.com", "codeberg.org", "gitea.com", "bitbucket.org"];
const FORM: &str = "expected the address of a repository, such as https://github.com/author/mod, or of a .zip or .tar.gz file";

fn parse(text: &str) -> Result<Link, String> {
    let text = text.trim();
    let error = |why: &str| Err(format!("{:?} is not a link to a mod: {why}", text.chars().take(120).collect::<String>()));
    if text.is_empty() || text.len() > 1000 || !text.chars().all(|c| c.is_ascii_graphic()) || text.contains(['"', '\'', '\\', '<', '>', '`', '{', '}']) {
        return error(FORM);
    }
    let full = if let Some((host, path)) = text.strip_prefix("git@").and_then(|rest| rest.split_once(':')) {
        format!("https://{host}/{path}")
    } else if text.contains("://") {
        text.to_string()
    } else {
        format!("https://{text}")
    };
    if !full.starts_with("https://") && !is_local(&full) {
        return error("it must start with https://");
    }
    let (scheme, rest) = full.split_once("://").unwrap();
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if host.contains('@') {
        return error("it contains a user name or password, which would be saved");
    }
    if !is_local(&full) && !host.contains('.') {
        return error(FORM);
    }
    let clean = path.split(['?', '#']).next().unwrap_or_default();
    if [".zip", ".tar.gz", ".tgz"].iter().any(|end| clean.to_ascii_lowercase().ends_with(end)) {
        return Ok(Link::Archive { url: full });
    }
    let parts: Vec<&str> = clean.split('/').filter(|part| !part.is_empty()).collect();
    if parts.iter().any(|part| *part == "." || *part == "..") {
        return error(FORM);
    }
    // Where the repository ends and the page inside it begins.
    let two_names = TWO_NAMES.contains(&host);
    let page = |part: &&str| ["-", "tree", "src", "releases", "tags", "branch", "blob", "commit", "commits"].contains(part);
    let end = if two_names { parts.len().min(2) } else { parts.iter().skip(2).position(|part| page(&part)).map_or(parts.len(), |at| at + 2) };
    if end < 2 {
        return error(FORM);
    }
    let name = parts[..end].join("/");
    let url = format!("{scheme}://{host}/{}", name.strip_suffix(".git").unwrap_or(&name));
    let rest = parts[end..].strip_prefix(&["-"]).unwrap_or(&parts[end..]);
    let follow = match rest {
        [] | ["releases"] | ["releases", "latest"] | ["tags"] => Follow::Latest,
        ["releases", "tag", name @ ..] | ["src", "branch" | "tag", name @ ..] | ["tree" | "src", name @ ..] | ["releases", name @ ..] if !name.is_empty() => {
            Follow::Named(name.join("/"))
        }
        _ => return error("use the link of the repository, a branch, a release or a folder in it"),
    };
    Ok(Link::Repository { url, follow })
}

/// Whether a text could be the link of a mod, before asking the network.
pub fn is_link(text: &str) -> bool {
    parse(text).is_ok()
}

/// Branches and tags of a repository with the commits they point to.
#[derive(Debug, Default, PartialEq)]
struct References {
    head: Option<String>,
    main: Option<String>,
    branches: BTreeMap<String, String>,
    tags: BTreeMap<String, String>,
}

/// The list that every Git service gives over HTTPS before a download.
fn references(bytes: &[u8]) -> Result<References, String> {
    let mut found = References::default();
    let mut rest = bytes;
    let mut service = false;
    while rest.len() >= 4 {
        let length = std::str::from_utf8(&rest[..4]).ok().and_then(|text| usize::from_str_radix(text, 16).ok()).ok_or("the answer is not from a Git service")?;
        if length == 0 {
            rest = &rest[4..];
            continue;
        }
        if length < 4 || length > rest.len() {
            return Err("the answer of the Git service is damaged".into());
        }
        let line = String::from_utf8_lossy(&rest[4..length]).into_owned();
        rest = &rest[length..];
        let line = line.trim_end_matches('\n');
        if line.starts_with("# service=") {
            service = true;
            continue;
        }
        let (line, abilities) = line.split_once('\0').unwrap_or((line, ""));
        if let Some(main) = abilities.split(' ').find_map(|ability| ability.strip_prefix("symref=HEAD:refs/heads/")) {
            found.main = Some(main.into());
        }
        let Some((commit, name)) = line.split_once(' ') else { continue };
        if !matches!(commit.len(), 40 | 64) || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("the answer of the Git service is damaged".into());
        }
        if name == "HEAD" {
            found.head = Some(commit.into());
        } else if let Some(name) = name.strip_prefix("refs/heads/") {
            found.branches.insert(name.into(), commit.into());
        } else if let Some(name) = name.strip_prefix("refs/tags/") {
            // A signed tag has its own number; the line with ^{} gives the commit and comes after.
            found.tags.insert(name.strip_suffix("^{}").unwrap_or(name).into(), commit.into());
        }
    }
    if service { Ok(found) } else { Err("the answer is not from a Git service".into()) }
}

/// One version that can be downloaded.
#[derive(Clone, Debug, PartialEq)]
struct Release {
    /// For people: a tag, or a branch with its commit.
    label: String,
    /// The tag, when there is one to compare.
    tag: Option<String>,
    /// Commit, or the mark a server gives to a file. Another one means other content.
    revision: String,
    /// Addresses to try, since services differ.
    archives: Vec<String>,
    /// Folder named by the link.
    path: String,
}

fn latest(net: &dyn Net, link: &Link) -> Result<Release, Failure> {
    match link {
        Link::Archive { url } => {
            let headers = net.head(url)?;
            let last = last_answer(&headers);
            let value = |name: &str| {
                let field = |line: &str| line.split_once(':').filter(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.trim().to_string());
                last.lines().find_map(field)
            };
            let date = value("last-modified");
            let mark = value("etag").or(date.clone()).or(value("content-length")).unwrap_or_default();
            let label = date.unwrap_or_else(|| "file".into());
            Ok(Release { label, tag: None, revision: mark, archives: vec![url.clone()], path: String::new() })
        }
        Link::Repository { url, follow } => {
            let ask = |end: &str| net.get(&format!("{url}{end}/info/refs?service=git-upload-pack"), MAX_REFERENCES_BYTES).and_then(|bytes| Ok(references(&bytes)?));
            // Some services only know one of the two names. A second question is only worth it there.
            let known = TWO_NAMES.contains(&site(url).as_str());
            let found = ask(".git").or_else(|first| if known || !first.answered || first.wait.is_some() { Err(first) } else { ask("").map_err(|_| first) });
            let found = found.map_err(|e| e.within(|text| format!("no public repository answers at {url} ({text})")))?;
            let branch = |name: &str, commit: &String| format!("{name} {}", &commit[..8]);
            let (label, tag, revision, path) = match follow {
                Follow::Latest => {
                    let versions = found.tags.iter().filter(|(tag, _)| mod_info::compare(tag, tag).is_some());
                    let highest = versions.max_by(|(a, _), (b, _)| mod_info::compare(a, b).unwrap_or(Ordering::Equal));
                    match highest {
                        Some((tag, commit)) => (tag.clone(), Some(tag.clone()), commit.clone(), String::new()),
                        None => {
                            let commit = found.head.ok_or("the repository is empty")?;
                            (branch(found.main.as_deref().unwrap_or("main"), &commit), None, commit, String::new())
                        }
                    }
                }
                Follow::Named(text) => {
                    // Names of branches can contain slashes, so the longest one that fits counts.
                    let fits = |name: &&String| text.strip_prefix(name.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
                    let tag = found.tags.iter().filter(|(name, _)| fits(name)).max_by_key(|(name, _)| name.len());
                    let head = found.branches.iter().filter(|(name, _)| fits(name)).max_by_key(|(name, _)| name.len());
                    let path = |name: &String| text[name.len()..].trim_matches('/').to_string();
                    match (head, tag) {
                        (Some((name, commit)), _) => (branch(name, commit), None, commit.clone(), path(name)),
                        (None, Some((name, commit))) => (name.clone(), Some(name.clone()), commit.clone(), path(name)),
                        (None, None) => return Err(format!("{url} has no branch or tag for {text:?}").into()),
                    }
                }
            };
            let name = url.rsplit('/').next().unwrap_or("mod");
            let gitlab = format!("{url}/-/archive/{revision}/{name}-{revision}.tar.gz");
            let common = format!("{url}/archive/{revision}.tar.gz");
            let bitbucket = format!("{url}/get/{revision}.tar.gz");
            let archives = if url.contains("gitlab") {
                vec![gitlab, common]
            } else if url.contains("bitbucket") {
                vec![bitbucket]
            } else if url.contains("://github.com/") {
                vec![common]
            } else {
                vec![common, gitlab, bitbucket]
            };
            Ok(Release { label, tag, revision, archives, path })
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Origin {
    /// As the player gave it.
    link: String,
    /// Folder of the mod in the repository or archive.
    #[serde(default)]
    path: String,
    /// What is installed.
    label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tag: Option<String>,
    revision: String,
    /// When its site may be asked again, in seconds since 1970, is `CHECK_EVERY_SECONDS` later.
    #[serde(default)]
    checked: u64,
    /// Later version found by the last check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    available: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Links {
    /// Look for updates when the game starts.
    #[serde(default = "yes")]
    automatic: bool,
    #[serde(default)]
    mods: BTreeMap<String, Origin>,
    /// What each site was asked lately. It is kept, so that restarts do not start from zero.
    #[serde(default)]
    hosts: BTreeMap<String, Host>,
}
fn yes() -> bool {
    true
}
impl Default for Links {
    fn default() -> Self {
        Self { automatic: true, mods: BTreeMap::new(), hosts: BTreeMap::new() }
    }
}

fn read_links(folder: &Path) -> Result<Links, String> {
    let path = folder.join(LINKS);
    if !path.exists() {
        return Ok(Links::default());
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Change the saved links. A check in the background and the menu can both do it.
fn edit_links(folder: &Path, change: impl FnOnce(&mut Links)) -> Result<(), String> {
    static WRITING: Mutex<()> = Mutex::new(());
    let _guard = WRITING.lock().unwrap_or_else(|error| error.into_inner());
    let mut links = read_links(folder)?;
    change(&mut links);
    let text = toml::to_string(&links).map_err(|e| e.to_string())?;
    create(folder)?;
    crate::save_backups::atomic_write(&folder.join(LINKS), text.as_bytes(), true)
}

fn create(folder: &Path) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("Cannot create {}: {e}", folder.display()))
}

/// What the list of mods shows about the origin of one.
pub struct Shown {
    pub link: String,
    pub available: Option<String>,
}

pub fn shown(folder: &Path) -> Result<BTreeMap<String, Shown>, String> {
    let show = |(id, origin): (String, Origin)| (id, Shown { link: origin.link, available: origin.available });
    Ok(read_links(folder)?.mods.into_iter().map(show).collect())
}

pub fn automatic(folder: &Path) -> bool {
    read_links(folder).is_ok_and(|links| links.automatic)
}

pub fn set_automatic(folder: &Path, on: bool) -> Result<(), String> {
    edit_links(folder, |links| links.automatic = on)
}

pub(crate) fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

/// Change what is known about one site.
pub(crate) fn edit_host<T>(folder: &Path, name: &str, change: impl FnOnce(&mut Host) -> T) -> Result<T, String> {
    let mut result = None;
    edit_links(folder, |links| {
        // Only the sites asked lately matter.
        links.hosts.retain(|other, host| other == name || host.matters(now()));
        result = Some(change(links.hosts.entry(name.into()).or_default()));
    })?;
    result.ok_or_else(|| "the links were not saved".into())
}

/// The site of a link, whose limits count for all its mods.
pub(crate) fn site(link: &str) -> String {
    let url = match parse(link) {
        Ok(Link::Repository { url, .. } | Link::Archive { url }) => url,
        Err(_) => link.into(),
    };
    let rest = url.split_once("://").map_or(url.as_str(), |(_, rest)| rest);
    let host = rest.split('/').next().unwrap_or_default().to_ascii_lowercase();
    host.strip_prefix("www.").unwrap_or(&host).into()
}

/// The mods to ask about now: the ones not asked for longest first, a few for each site.
fn batch(links: &Links, now: u64) -> Vec<String> {
    let mut due: Vec<_> = links.mods.iter().filter(|(_, origin)| now.abs_diff(origin.checked) >= CHECK_EVERY_SECONDS).collect();
    due.sort_by_key(|(_, origin)| origin.checked);
    let mut sites: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    let mut chosen = Vec::new();
    for (id, origin) in due {
        let name = site(&origin.link);
        if links.hosts.get(&name).is_some_and(|host| host.wait(&name, true, now).is_some()) {
            continue;
        }
        // Mods of one repository need a single question.
        let asked = sites.entry(name).or_default();
        if asked.len() < BATCH || asked.contains(origin.link.as_str()) {
            asked.insert(&origin.link);
            chosen.push(id.clone());
        }
    }
    chosen
}

/// Whether some mod should be asked about now, unless the player turned that off.
pub fn check_is_due(folder: &Path) -> bool {
    folder.join(LINKS).is_file() && read_links(folder).is_ok_and(|links| links.automatic && !batch(&links, now()).is_empty())
}

/// Download one version into a new hidden folder. Returns it with the folders of the mods in it.
fn download(net: &dyn Net, folder: &Path, release: &Release) -> Result<(tempfile::TempDir, Vec<String>), Failure> {
    let mut error = Failure::from("there is nothing to download");
    let files = release.archives.iter().find_map(|url| {
        let found = net.get(url, MAX_ARCHIVE_BYTES).and_then(|bytes| Ok(mod_archive::unpack(&bytes).map_err(|e| format!("{url}: {e}"))?));
        found.map_err(|e| error = e).ok()
    });
    let files = files.ok_or(error)?;
    create(folder)?;
    let place = tempfile::Builder::new().prefix(".incoming-").tempdir_in(folder).map_err(|e| format!("Cannot create a folder in {}: {e}", folder.display()))?;
    let inside = |path: &str| release.path.is_empty() || path == release.path || path.starts_with(&format!("{}/", release.path));
    // At most two folders deep, as in `mods/name/mod.toml`.
    let base = if release.path.is_empty() { 0 } else { release.path.split('/').count() };
    let mut found: Vec<String> = files
        .keys()
        .filter_map(|name| if name == mods::MANIFEST { Some("") } else { name.strip_suffix(mods::MANIFEST)?.strip_suffix('/') })
        .filter(|path| inside(path) && path.split('/').filter(|part| !part.is_empty()).count() <= base + 2)
        .map(String::from)
        .collect();
    // A mod that contains others is one mod.
    if let Some(whole) = found.iter().find(|path| **path == release.path).cloned() {
        found = vec![whole];
    }
    if found.is_empty() {
        return Err(format!("there is no {} in it, so it is not a mod for this game", mods::MANIFEST).into());
    }
    for (name, bytes) in &files {
        let path = place.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).and_then(|_| std::fs::write(&path, bytes)).map_err(|e| format!("Cannot write {}: {e}", path.display()))?;
    }
    Ok((place, found))
}

/// Put a downloaded mod in its place. The version before is kept in a hidden folder.
fn replace(folder: &Path, id: &str, new: &Path, target: &Path) -> Result<(), String> {
    let error = |e: std::io::Error| format!("Cannot replace {}: {e}", target.display());
    let before = folder.join(PREVIOUS).join(id);
    let existed = target.exists();
    if existed {
        create(before.parent().unwrap())?;
        if before.exists() {
            std::fs::remove_dir_all(&before).map_err(error)?;
        }
        std::fs::rename(target, &before).map_err(error)?;
    }
    std::fs::rename(new, target).map_err(|e| {
        if existed {
            let _ = std::fs::rename(&before, target);
        }
        error(e)
    })
}

fn place_of(folder: &Path, id: &str) -> Result<Option<PathBuf>, String> {
    let found = mods::installed(folder)?.into_iter().find(|found| found.id == id && found.problem.is_none());
    Ok(found.map(|found| found.folder))
}

/// Add the mods behind a link and keep it. A single one is turned on; from a set, the player
/// chooses. Returns their titles.
pub fn add(net: &dyn Net, folder: &Path, text: &str) -> Result<Vec<String>, String> {
    let text = text.trim();
    let net = &Paced { net, folder, automatic: false };
    let release = latest(net, &parse(text)?)?;
    let (place, paths) = download(net, folder, &release)?;
    let links = read_links(folder)?;
    let mut ready: Vec<(String, String, String)> = Vec::new();
    for path in &paths {
        let (id, title) = mods::check_new(&place.path().join(path)).map_err(|e| if paths.len() > 1 { format!("{path}: {e}") } else { e }.replace(&*place.path().to_string_lossy(), ""))?;
        if links.mods.get(&id).is_some_and(|origin| origin.link == text) && place_of(folder, &id)?.is_some() {
            return Err(format!("{title} is already installed from this link; check for updates instead"));
        }
        if place_of(folder, &id)?.is_some() || folder.join(&id).exists() {
            return Err(format!("there is already a mod with the id {id:?}; remove its folder first"));
        }
        if ready.iter().any(|(_, other, _)| *other == id) {
            return Err(format!("two mods in it have the id {id:?}"));
        }
        ready.push((path.clone(), id, title));
    }
    let alone = ready.len() == 1;
    let mut titles = Vec::new();
    for (path, id, title) in ready {
        replace(folder, &id, &place.path().join(&path), &folder.join(&id))?;
        let origin = Origin { link: text.into(), path, label: release.label.clone(), tag: release.tag.clone(), revision: release.revision.clone(), checked: now(), available: None };
        edit_links(folder, |links| {
            links.mods.insert(id.clone(), origin);
        })?;
        mods::set_enabled(folder, &id, alone)?;
        titles.push(title);
    }
    Ok(titles)
}

/// What a check or an update did.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    /// Titles with a later version, or that were updated.
    pub titles: Vec<String>,
    pub errors: Vec<String>,
    /// Mods left for later, because their site was asked enough for now.
    pub waiting: usize,
}
impl Outcome {
    fn failed(&mut self, label: &str, failure: Failure) {
        match failure.wait {
            Some(_) => self.waiting += 1,
            None => self.errors.push(format!("{label}: {failure}")),
        }
    }
}

/// The later version, if there is one. A tag that went back is not an update.
fn later(origin: &Origin, release: &Release) -> bool {
    let back = origin.tag.as_ref().zip(release.tag.as_ref()).is_some_and(|(old, new)| mod_info::compare(new, old) == Some(Ordering::Less));
    !release.revision.is_empty() && release.revision != origin.revision && !back
}

/// Ask each link once, even when several mods share it.
struct Asked<'a> {
    net: &'a dyn Net,
    answers: BTreeMap<String, Result<Release, Failure>>,
    /// Sites that cannot be reached now; the next link would only wait for the same.
    silent: BTreeMap<String, Failure>,
}
impl Asked<'_> {
    fn release(&mut self, link: &str) -> Result<Release, Failure> {
        if let Some(answer) = self.answers.get(link) {
            return answer.clone();
        }
        let name = site(link);
        if let Some(failure) = self.silent.get(&name) {
            return Err(failure.clone());
        }
        let answer = parse(link).map_err(|e| Failure { answered: true, ..e.into() }).and_then(|link| latest(self.net, &link));
        if let Err(failure) = answer.as_ref().map_err(Clone::clone).map(|_| ()) {
            if !failure.answered && failure.wait.is_none() {
                self.silent.insert(name, failure);
            }
        }
        self.answers.insert(link.into(), answer.clone());
        answer
    }
}

/// Look for later versions and remember them. `automatic` takes the next few mods that are due,
/// and leaves part of what each site allows to the player. On request it takes all of them, as
/// far as the sites allow, and also the mods put in the folder by hand that name where they are
/// published: that asks an address the player never chose.
pub fn check(net: &dyn Net, folder: &Path, automatic: bool) -> Result<Outcome, String> {
    let links = read_links(folder)?;
    let net = &Paced { net, folder, automatic };
    let mut asked = Asked { net, answers: BTreeMap::new(), silent: BTreeMap::new() };
    let mut outcome = Outcome::default();
    let chosen = automatic.then(|| batch(&links, now()));
    let mut found = mods::installed(folder)?;
    if let Some(ids) = &chosen {
        // One whose folder is gone must not stay first in the queue.
        let missing: Vec<_> = ids.iter().filter(|id| !found.iter().any(|found| found.id == **id)).collect();
        edit_links(folder, |links| missing.iter().for_each(|id| if let Some(origin) = links.mods.get_mut(*id) { origin.checked = now() }))?;
        found.retain(|found| ids.contains(&found.id));
    }
    // If a site stops answering halfway, the next request goes on from there.
    found.sort_by_key(|found| links.mods.get(&found.id).map_or(u64::MAX, |origin| origin.checked));
    for found in found {
        let (result, saved) = match (links.mods.get(&found.id), &found.source) {
            (Some(origin), _) => (asked.release(&origin.link).map(|release| later(origin, &release).then_some(release.label)), true),
            (None, Some(source)) if !automatic && found.problem.is_none() => {
                let newer = |tag: &String| mod_info::compare(tag, &found.version) == Some(Ordering::Greater);
                (asked.release(source).map(|release| release.tag.filter(newer)), false)
            }
            _ => continue,
        };
        // Saved one by one, so that closing the game keeps what was asked.
        if saved && !result.as_ref().is_err_and(|failure| failure.wait.is_some()) {
            edit_links(folder, |links| {
                let Some(origin) = links.mods.get_mut(&found.id) else { return };
                match &result {
                    Ok(label) => (origin.checked, origin.available) = (now(), label.clone()),
                    Err(_) => origin.checked = now().saturating_sub(CHECK_EVERY_SECONDS - RETRY_SECONDS),
                }
            })?;
        }
        match result {
            Ok(Some(label)) => outcome.titles.push(format!("{} -> {label}", found.label)),
            Ok(None) => {}
            Err(failure) => outcome.failed(&found.label, failure),
        }
    }
    Ok(outcome)
}

/// Install the later versions that a check found, or look at the one mod with this ID. Nothing
/// else is asked. One that fails keeps its current version.
pub fn update(net: &dyn Net, folder: &Path, only: Option<&str>) -> Result<Outcome, String> {
    let links = read_links(folder)?;
    let net = &Paced { net, folder, automatic: false };
    let mut asked = Asked { net, answers: BTreeMap::new(), silent: BTreeMap::new() };
    let mut outcome = Outcome::default();
    for found in mods::installed(folder)? {
        let Some(origin) = links.mods.get(&found.id).filter(|origin| only.map_or(origin.available.is_some(), |id| id == found.id)) else { continue };
        let mut install = || -> Result<Option<String>, Failure> {
            let release = asked.release(&origin.link)?;
            if !later(origin, &release) {
                edit_links(folder, |links| if let Some(origin) = links.mods.get_mut(&found.id) { origin.available = None })?;
                return Ok(None);
            }
            let (place, _) = download(net, folder, &release)?;
            let new = place.path().join(&origin.path);
            let (id, title) = mods::check_new(&new).map_err(|e| e.replace(&*place.path().to_string_lossy(), ""))?;
            if id != found.id {
                return Err(format!("the new version has another id, {id:?}").into());
            }
            replace(folder, &id, &new, &found.folder)?;
            edit_links(folder, |links| {
                if let Some(origin) = links.mods.get_mut(&id) {
                    (origin.label, origin.tag, origin.revision) = (release.label, release.tag, release.revision);
                    (origin.checked, origin.available) = (now(), None);
                }
            })?;
            Ok(Some(title))
        };
        match install() {
            Ok(title) => outcome.titles.extend(title),
            Err(failure) => outcome.failed(&found.label, failure),
        }
    }
    if let Some(id) = only.filter(|id| !links.mods.contains_key(*id)) {
        return Err(format!("no mod with the id {id:?} came from a link"));
    }
    Ok(outcome)
}

/// Take a mod out of the list. Its folder is kept hidden, so that a mistake can be undone by hand.
pub fn remove(folder: &Path, id: &str) -> Result<PathBuf, String> {
    let found = mods::installed(folder)?.into_iter().find(|found| found.id == id).ok_or_else(|| format!("there is no mod with the id {id:?}"))?;
    let name = found.folder.file_name().ok_or("the mod has no folder of its own")?;
    let aside = folder.join(REMOVED).join(name);
    let error = |e: std::io::Error| format!("Cannot remove {}: {e}", found.folder.display());
    create(&folder.join(REMOVED))?;
    if aside.exists() {
        std::fs::remove_dir_all(&aside).map_err(error)?;
    }
    std::fs::rename(&found.folder, &aside).map_err(error)?;
    mods::forget(folder, id)?;
    if read_links(folder)?.mods.contains_key(id) {
        edit_links(folder, |links| {
            links.mods.remove(id);
        })?;
    }
    Ok(aside)
}

/// Whether `restore` can bring back an earlier version.
pub fn has_previous(folder: &Path, id: &str) -> bool {
    folder.join(PREVIOUS).join(id).join(mods::MANIFEST).is_file()
}

/// Exchange a mod with the version before its last update. Doing it twice changes nothing.
pub fn restore(folder: &Path, id: &str) -> Result<String, String> {
    let before = folder.join(PREVIOUS).join(id);
    // The name comes from the command line: it must be a mod kept there, not another folder.
    let (found, title) = mods::check_new(&before).map_err(|_| format!("there is no earlier version of {id:?}"))?;
    if found != id {
        return Err(format!("there is no earlier version of {id:?}"));
    }
    let target = place_of(folder, id)?.unwrap_or_else(|| folder.join(id));
    let aside = folder.join(PREVIOUS).join(format!(".{id}"));
    std::fs::rename(&before, &aside).map_err(|e| format!("Cannot move {}: {e}", before.display()))?;
    if let Err(error) = replace(folder, id, &aside, &target) {
        let _ = std::fs::rename(&aside, &before);
        return Err(error);
    }
    Ok(title)
}

/// Show the folder in the file manager of the system, after creating it if needed.
pub fn open_folder(folder: &Path) -> Result<(), String> {
    create(folder)?;
    let program = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let folder = std::path::absolute(folder).map_err(|e| e.to_string())?;
    let mut child = Command::new(program)
        .arg(&folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Cannot open {} with {program}: {e}", folder.display()))?;
    // Some file managers stay open under this process.
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
#[path = "mod_links_tests.rs"]
mod tests;
