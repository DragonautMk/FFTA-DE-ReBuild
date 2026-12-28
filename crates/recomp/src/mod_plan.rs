//! Prepares what an installation would do before anything in the folder of mods changes: the mod
//! behind a link, the mods it needs in the versions that fit, and what the player should know.
use crate::mod_info;
use crate::mod_links::{self, download, edit_links, fingerprint, keep_changed, now, read_links, replace, Asked, Net, Origin, Outcome, Release};
use crate::mod_notes;
use crate::mod_options;
use crate::mod_pace::{Failure, Paced};
use crate::mod_versions::Need;
use crate::mods::{self, Installed, New};
use std::path::{Path, PathBuf};

/// A longer chain of needs is a mistake, or meant to fill the disk.
const MOST: usize = 20;

/// One downloaded mod that waits for the player.
pub struct Planned {
    pub new: New,
    /// Version that it replaces.
    pub before: Option<String>,
    /// What its author says about the versions since then.
    pub notes: Vec<String>,
    /// Areas of the game that the version before did not change.
    pub new_areas: Vec<&'static str>,
    /// The player changed the version that it replaces.
    pub changed: bool,
    source: PathBuf,
    target: PathBuf,
    origin: Origin,
}

/// What an installation does. Dropping it deletes the downloads.
#[derive(Default)]
pub struct Plan {
    /// The mod asked for, then the ones it needs.
    pub mods: Vec<Planned>,
    /// Labels of installed mods that are only turned on.
    pub turned_on: Vec<String>,
    /// Needs that nobody tells where to find.
    pub missing: Vec<String>,
    /// Active mods that set some of the same values, and how many.
    pub shared: Vec<(String, usize)>,
    /// A link to several mods turns on none: the player chooses.
    several: bool,
    turn_on: Vec<String>,
    /// The hidden folders that hold the new files.
    places: Vec<tempfile::TempDir>,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.mods.is_empty() && self.turned_on.is_empty()
    }
    pub fn several(&self) -> bool {
        self.several
    }
    /// The mods to install as the player knows them.
    pub fn titles(&self) -> Vec<String> {
        self.mods.iter().map(|planned| planned.new.title.clone()).collect()
    }

    /// Do it. The versions before are kept, as after any update.
    pub fn install(self, folder: &Path) -> Result<(), String> {
        // Without a list every mod is active; with one, the new mods are only those turned on here.
        mods::keep_list(folder)?;
        // The needed ones first: if something fails, what is there still works.
        for planned in self.mods.iter().rev() {
            let old = read_links(folder)?.mods.remove(&planned.new.id).unwrap_or_default();
            keep_changed(folder, &planned.new.id, &old.previous)?;
            replace(folder, &planned.new.id, &planned.source, &planned.target)?;
            edit_links(folder, |links| {
                links.mods.insert(planned.new.id.clone(), Origin { previous: old.content, ..planned.origin.clone() });
            })?;
        }
        for id in self.turn_on.iter().rev() {
            if !mods::enabled_ids(folder)?.contains(id) {
                mods::set_enabled(folder, id, true)?;
            }
        }
        Ok(())
    }
}

impl Plan {
    /// Add what another plan does, which was made knowing this one.
    fn join(&mut self, other: Plan) {
        for mut planned in other.mods {
            if let Some(at) = self.mods.iter().position(|one| one.new.id == planned.new.id) {
                let first = self.mods.remove(at);
                (planned.target, planned.before, planned.changed) = (first.target, first.before, first.changed);
            }
            self.mods.push(planned);
        }
        let add = |list: &mut Vec<String>, more: Vec<String>| more.into_iter().for_each(|text| if !list.contains(&text) { list.push(text) });
        add(&mut self.turned_on, other.turned_on);
        add(&mut self.turn_on, other.turn_on);
        add(&mut self.missing, other.missing);
        for (label, count) in other.shared {
            match self.shared.iter_mut().find(|(other, _)| *other == label) {
                Some((_, sum)) => *sum += count,
                None => self.shared.push((label, count)),
            }
        }
        self.places.extend(other.places);
    }
}

/// A mod that asks for another one, and what it asks.
pub type Wish = (String, Need);

struct Planner<'a, 'n> {
    folder: &'a Path,
    asked: &'a mut Asked<'n>,
    installed: Vec<Installed>,
    /// Mods whose needs count, also when another profile is in use.
    in_profiles: Vec<String>,
    plan: Plan,
}

/// What the mods in some profile ask of `id`. Mods in `replaced` no longer count.
pub fn wishes(installed: &[Installed], in_profiles: &[String], id: &str, replaced: &[&str]) -> Vec<Wish> {
    let counts = |found: &&Installed| in_profiles.contains(&found.id) && !replaced.contains(&found.id.as_str());
    let needs = installed.iter().filter(counts).flat_map(|found| found.requires.iter().map(|need| (found.label.clone(), need.clone())));
    needs.filter(|(_, need)| need.id == id).collect()
}

/// The wishes in words, for a message.
pub fn explain(wishes: &[Wish]) -> String {
    wishes.iter().map(|(title, need)| format!("{title} needs {need}")).collect::<Vec<_>>().join(", ")
}

impl<'a, 'n> Planner<'a, 'n> {
    fn new(folder: &'a Path, asked: &'a mut Asked<'n>) -> Result<Self, String> {
        Ok(Self { folder, asked, installed: mods::installed(folder)?, in_profiles: mods::in_profiles(folder)?, plan: Plan::default() })
    }

    /// Go on from what the folder will hold after another plan.
    fn after(mut self, plan: &Plan) -> Self {
        for planned in &plan.mods {
            let new = &planned.new;
            let on = plan.turn_on.contains(&new.id);
            if on {
                self.in_profiles.push(new.id.clone());
            }
            let at = self.installed.iter().position(|found| found.id == new.id);
            let enabled = on || at.is_some_and(|at| self.installed[at].enabled);
            let found = Installed {
                id: new.id.clone(),
                title: new.title.clone(),
                label: new.title.clone(),
                description: new.description.clone(),
                enabled,
                problem: None,
                folder: planned.source.clone(),
                version: new.version.clone(),
                api: None,
                source: None,
                requires: new.requires.clone(),
                options: new.options.clone(),
                chosen: at.map(|at| self.installed[at].chosen.clone()).unwrap_or_default(),
                expanded_clan: new.expanded_clan,
            };
            match at {
                Some(at) => self.installed[at] = found,
                None => self.installed.push(found),
            }
        }
        for found in self.installed.iter_mut().filter(|found| plan.turn_on.contains(&found.id)) {
            found.enabled = true;
        }
        self
    }

    /// Download what a link holds and look at it.
    fn fetch(&mut self, link: &str, release: &Release) -> Result<Vec<(New, PathBuf, Origin)>, Failure> {
        let (place, paths) = download(self.asked.net, self.folder, release)?;
        let mut found = Vec::new();
        for path in &paths {
            let source = place.path().join(path);
            let clean = |error: String| error.replace(&*place.path().to_string_lossy(), "");
            let new = mods::check_new(&source).map_err(|error| if paths.len() > 1 { format!("{path}: {}", clean(error)) } else { clean(error) })?;
            // Others name exact versions, so the two must agree.
            if let Some(tag) = release.tag.as_ref().filter(|_| paths.len() == 1) {
                if crate::mod_versions::compare(tag, &new.version).is_some_and(|order| order.is_ne()) {
                    return Err(format!("the release is called {tag}, but its {} says version {}; its author has to correct one of them", mods::MANIFEST, new.version).into());
                }
            }
            let origin = Origin {
                link: link.into(),
                path: path.clone(),
                label: release.label.clone(),
                tag: release.tag.clone(),
                revision: release.revision.clone(),
                checked: now(),
                available: None,
                content: fingerprint(&source),
                previous: String::new(),
            };
            found.push((new, source, origin));
        }
        self.plan.places.push(place);
        Ok(found)
    }

    fn add(&mut self, (new, source, origin): (New, PathBuf, Origin)) {
        let old = self.installed.iter().find(|found| found.id == new.id && found.problem.is_none());
        let target = old.map_or_else(|| self.folder.join(&new.id), |old| old.folder.clone());
        let changed = old.is_some_and(|old| read_links(self.folder).is_ok_and(|links| links.mods.get(&new.id).is_some_and(|origin| origin.is_changed(&old.folder))));
        let notes = old.map(|old| mod_notes::read(&source, &old.version, &new.version)).unwrap_or_default();
        let areas = |folder: &Path| mod_info::areas(mod_options::names(folder).iter());
        let new_areas = old.map(|old| areas(&source).difference(&areas(&old.folder)).copied().collect()).unwrap_or_default();
        self.plan.mods.push(Planned { before: old.map(|old| old.version.clone()), notes, new_areas, changed, new, source, target, origin });
    }

    /// Everything that the planned and installed mods ask of one mod.
    fn wishes(&self, id: &str) -> Vec<Wish> {
        let replaced: Vec<&str> = self.plan.mods.iter().map(|planned| planned.new.id.as_str()).collect();
        let mut found = wishes(&self.installed, &self.in_profiles, id, &replaced);
        let planned = self.plan.mods.iter().flat_map(|planned| planned.new.requires.iter().map(|need| (planned.new.title.clone(), need.clone())));
        found.extend(planned.filter(|(_, need)| need.id == id));
        found
    }

    /// Add what the given mods need, and what those need in turn.
    fn complete(&mut self, mut waiting: Vec<Wish>) -> Result<(), Failure> {
        let mut seen = Vec::new();
        while let Some((title, need)) = waiting.pop() {
            if let Some(planned) = self.plan.mods.iter().find(|planned| planned.new.id == need.id) {
                if !need.fits(&planned.new.version) {
                    return Err(format!("{title} needs the mod {need}, but this would install {}", planned.new.title).into());
                }
                continue;
            }
            let found = self.installed.iter().find(|found| found.id == need.id && found.problem.is_none());
            if let Some(found) = found.filter(|found| need.fits(&found.version)) {
                if !seen.contains(&need.id) {
                    seen.push(need.id.clone());
                    waiting.extend(found.requires.iter().map(|need| (found.label.clone(), need.clone())));
                    if !found.enabled {
                        self.plan.turned_on.push(found.label.clone());
                        self.plan.turn_on.push(found.id.clone());
                    }
                }
                continue;
            }
            // Where this mod says, or where the installed version came from.
            let saved = read_links(self.folder)?.mods.get(&need.id).map(|origin| origin.link.clone());
            let by_hand = found.is_some() && saved.is_none();
            let Some(link) = need.source.clone().or(saved).filter(|_| !by_hand) else {
                let now = found.map(|found| format!(", but the one in the folder is {}", found.version)).unwrap_or_default();
                let text = format!("{title} needs the mod {need}{now}");
                if !self.plan.missing.contains(&text) {
                    self.plan.missing.push(text);
                }
                continue;
            };
            if self.plan.mods.len() >= MOST {
                return Err(format!("it needs more than {MOST} other mods").into());
            }
            let wishes = self.wishes(&need.id);
            let about = |text: String| format!("{title} needs the mod {need}: {text}");
            let release = self.asked.release(&link, &wishes).map_err(|failure| failure.within(about))?;
            let found = self.fetch(&link, &release).map_err(|failure| failure.within(about))?;
            let brought = found.into_iter().find(|(new, ..)| new.id == need.id).ok_or_else(|| about(format!("{link} holds another mod")))?;
            if let Some((title, need)) = wishes.iter().find(|(_, need)| !need.fits(&brought.0.version)) {
                return Err(format!("{title} needs the mod {need}, but {link} has {}", brought.0.version).into());
            }
            waiting.extend(brought.0.requires.iter().map(|need| (brought.0.title.clone(), need.clone())));
            self.plan.turn_on.push(need.id.clone());
            self.add(brought);
        }
        Ok(())
    }

    /// Compare the new mods with the active ones that stay.
    fn finish(mut self) -> Plan {
        let staying: Vec<_> = self.installed.iter().filter(|found| found.enabled && found.problem.is_none()).collect();
        let staying: Vec<_> = staying.into_iter().filter(|found| !self.plan.mods.iter().any(|planned| planned.new.id == found.id)).collect();
        for found in staying {
            let count = |planned: &Planned| {
                let chosen = self.installed.iter().find(|found| found.id == planned.new.id).map(|found| found.chosen.clone()).unwrap_or_default();
                let folders = mod_options::folders(&planned.source, &planned.new.options, &chosen);
                mod_info::shared_values(&[folders, found.folders()]).values().map(Vec::len).sum::<usize>()
            };
            let count = self.plan.mods.iter().map(count).sum();
            if count > 0 {
                self.plan.shared.push((found.label.clone(), count));
            }
        }
        self.plan
    }
}

/// Look at the mods behind a link. Nothing is installed yet.
pub fn prepare(net: &dyn Net, folder: &Path, text: &str) -> Result<Plan, String> {
    let text = text.trim();
    let net = &Paced { net, folder, automatic: false };
    let mut asked = Asked::new(net);
    let mut planner = Planner::new(folder, &mut asked)?;
    let release = planner.asked.release(text, &[])?;
    let links = read_links(folder)?;
    let found = planner.fetch(text, &release)?;
    planner.plan.several = found.len() > 1;
    let mut needs = Vec::new();
    for (new, source, origin) in found {
        let there = planner.installed.iter().any(|found| found.id == new.id && found.problem.is_none());
        if there && links.mods.get(&new.id).is_some_and(|origin| origin.link == text) {
            return Err(format!("{} is already installed from this link; check for updates instead", new.title));
        }
        if there || folder.join(&new.id).exists() {
            return Err(format!("there is already a mod with the id {:?}; remove its folder first", new.id));
        }
        if planner.plan.mods.iter().any(|planned| planned.new.id == new.id) {
            return Err(format!("two mods in it have the id {:?}", new.id));
        }
        needs.extend(new.requires.iter().map(|need| (new.title.clone(), need.clone())));
        if !planner.plan.several {
            planner.plan.turn_on.push(new.id.clone());
        }
        planner.add((new, source, origin));
    }
    if !planner.plan.several {
        planner.complete(needs)?;
    }
    Ok(planner.finish())
}

/// Whether some need of this mod is not met by the active ones.
pub fn lacks(found: &Installed, installed: &[Installed]) -> bool {
    let met = |need: &Need| installed.iter().any(|other| other.id == need.id && other.enabled && other.problem.is_none() && need.fits(&other.version));
    !found.requires.iter().all(met)
}

/// Look for what an installed mod needs.
pub fn prepare_needs(net: &dyn Net, folder: &Path, id: &str) -> Result<Plan, String> {
    let net = &Paced { net, folder, automatic: false };
    let mut asked = Asked::new(net);
    let mut planner = Planner::new(folder, &mut asked)?;
    let found = planner.installed.iter().find(|found| found.id == id).ok_or_else(|| format!("there is no mod with the id {id:?}"))?;
    let needs = found.requires.iter().map(|need| (found.label.clone(), need.clone())).collect();
    // The mod itself first, so that what it needs is turned on with it.
    if !found.enabled {
        let (label, id) = (found.label.clone(), found.id.clone());
        planner.plan.turned_on.push(label);
        planner.plan.turn_on.push(id);
    }
    planner.complete(needs)?;
    Ok(planner.finish())
}

/// Install the mods behind a link, with what they need. Returns their titles.
#[cfg(test)]
pub fn add(net: &dyn Net, folder: &Path, text: &str) -> Result<Vec<String>, String> {
    let plan = prepare(net, folder, text)?;
    let titles = plan.titles();
    plan.install(folder)?;
    Ok(titles)
}

/// Do at once what the player otherwise sees first.
#[cfg(test)]
pub fn update(net: &dyn Net, folder: &Path, only: Option<&str>) -> Result<Outcome, String> {
    let (plan, mut outcome) = prepare_updates(net, folder, only)?;
    outcome.titles = plan.titles();
    plan.install(folder)?;
    Ok(outcome)
}

/// Download the later versions that a check found, or look at the one mod with this ID. Nothing
/// else is asked. The outcome has the ones that fail or have to wait, which keep their version.
pub fn prepare_updates(net: &dyn Net, folder: &Path, only: Option<&str>) -> Result<(Plan, Outcome), String> {
    let links = read_links(folder)?;
    if let Some(id) = only.filter(|id| !links.mods.contains_key(*id)) {
        return Err(format!("no mod with the id {id:?} came from a link"));
    }
    let net = &Paced { net, folder, automatic: false };
    let (mut whole, mut outcome) = (Plan::default(), Outcome::default());
    let wanted = |found: &Installed| links.mods.get(&found.id).is_some_and(|origin| only.map_or(origin.available.is_some(), |id| id == found.id));
    let mut asked = Asked::new(net);
    for found in mods::installed(folder)?.into_iter().filter(wanted) {
        // Another update may bring it already.
        if whole.mods.iter().any(|planned| planned.new.id == found.id) {
            continue;
        }
        let planner = Planner::new(folder, &mut asked)?.after(&whole);
        match plan_update(planner, &found, &links.mods[&found.id], &mut outcome.held) {
            Ok(Some(plan)) => whole.join(plan),
            Ok(None) => edit_links(folder, |links| if let Some(origin) = links.mods.get_mut(&found.id) { origin.available = None })?,
            Err(failure) => outcome.failed(&found.label, failure),
        }
    }
    Ok((whole, outcome))
}

/// The update of one mod with what its new version needs, or `None` without a later one.
fn plan_update(mut planner: Planner, found: &Installed, origin: &Origin, held: &mut Vec<String>) -> Result<Option<Plan>, Failure> {
    let wishes = wishes(&planner.installed, &planner.in_profiles, &found.id, &[]);
    let Some(release) = mod_links::later_release(planner.asked, found, origin, &wishes, held)? else { return Ok(None) };
    let brought = planner.fetch(&origin.link, &release)?.into_iter().find(|(.., new)| new.path == origin.path);
    let brought = brought.ok_or_else(|| format!("the new version has no mod in {:?}", origin.path))?;
    if brought.0.id != found.id {
        return Err(format!("the new version has another id, {:?}", brought.0.id).into());
    }
    if let Some((title, need)) = wishes.iter().find(|(_, need)| !need.fits(&brought.0.version)) {
        return Err(format!("{title} needs the mod {need}, not {}", brought.0.version).into());
    }
    let needs = brought.0.requires.iter().map(|need| (brought.0.title.clone(), need.clone())).collect();
    planner.add(brought);
    // A mod that is off does not turn on others.
    if found.enabled {
        planner.complete(needs)?;
    }
    Ok(Some(planner.finish()))
}

#[cfg(test)]
#[path = "mod_plan_tests.rs"]
mod tests;
