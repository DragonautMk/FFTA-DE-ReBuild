//! `recomp mods`: the player's mods without the game window.
use crate::mod_info::{self, MOD_API, OLDEST_MOD_API};
use crate::{mod_links, mods};
use std::collections::BTreeMap;
use std::path::Path;

pub const USAGE: &str = "recomp mods [list | add <link> | check | update [id] | restore <id> | remove <id> | open | profile [new <name> | use <id> | remove <id>]]";

pub fn cmd(args: &[String]) -> Result<(), String> {
    let folder = mods::home().ok_or("this system has no folder for application data; set FFTA_MODS_DIR")?;
    let arguments: Vec<&str> = args.iter().map(String::as_str).collect();
    let net = &mod_links::Curl;
    match arguments[..] {
        [] | ["list"] => list(&folder),
        ["add", link] => {
            let titles = mod_links::add(net, &folder, link)?;
            for title in &titles {
                println!("Installed: {title}");
            }
            if titles.len() > 1 {
                println!("Turn on the ones you want in System > Mods");
            }
            Ok(())
        }
        ["check"] => report("Update available", "No updates found", mod_links::check(net, &folder, false)?),
        ["update"] => report("Updated", "No update is known; look for them with: recomp mods check", mod_links::update(net, &folder, None)?),
        ["update", id] => report("Updated", "It is up to date", mod_links::update(net, &folder, Some(id))?),
        ["restore", id] => {
            println!("Brought back: {}", mod_links::restore(&folder, id)?);
            Ok(())
        }
        ["remove", id] => {
            println!("Removed; its folder is now {}", mod_links::remove(&folder, id)?.display());
            Ok(())
        }
        ["profile"] => profiles(&folder),
        ["profile", "new", name] => mods::add_profile(&folder, Some(name)).and_then(|_| profiles(&folder)),
        // The first profile has no ID of its own.
        ["profile", "use", id] => mods::use_profile(&folder, if id == "default" { "" } else { id }).and_then(|_| profiles(&folder)),
        ["profile", "remove", id] => mods::remove_profile(&folder, id).and_then(|_| profiles(&folder)),
        ["open"] => mod_links::open_folder(&folder),
        _ => Err(format!("usage: {USAGE}")),
    }
}

fn profiles(folder: &Path) -> Result<(), String> {
    let (found, active) = mods::profiles(folder)?;
    for (at, (id, name)) in found.iter().enumerate() {
        let (id, name) = if id.is_empty() { ("default", "Default") } else { (id.as_str(), name.as_str()) };
        println!("{} {id}  {name}", if at == active { "*" } else { " " });
    }
    Ok(())
}

fn report(done: &str, nothing: &str, outcome: mod_links::Outcome) -> Result<(), String> {
    for title in &outcome.titles {
        println!("{done}: {title}");
    }
    if outcome.waiting > 0 {
        println!("{} mod(s) left for later, to respect the limits of their sites", outcome.waiting);
    }
    if outcome.errors.is_empty() {
        if outcome.titles.is_empty() && outcome.waiting == 0 {
            println!("{nothing}");
        }
        Ok(())
    } else {
        Err(outcome.errors.join("\n"))
    }
}

/// For each mod, the others that set some of the same values, with how many.
pub fn overlaps(found: &[mods::Installed]) -> BTreeMap<usize, Vec<(usize, usize)>> {
    let usable: Vec<usize> = (0..found.len()).filter(|at| found[*at].problem.is_none()).collect();
    let folders: Vec<&Path> = usable.iter().map(|at| found[*at].folder.as_path()).collect();
    let mut result: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
    for ((a, b), count) in mod_info::shared_values(&folders) {
        result.entry(usable[a]).or_default().push((usable[b], count));
        result.entry(usable[b]).or_default().push((usable[a], count));
    }
    result
}

fn list(folder: &Path) -> Result<(), String> {
    println!("Mod API {MOD_API} (mods from level {OLDEST_MOD_API} work)\nMods folder: {}", folder.display());
    let found = mods::installed(folder)?;
    let links = mod_links::shown(folder)?;
    let overlaps = overlaps(&found);
    for (at, item) in found.iter().enumerate() {
        println!("\n[{}] {}  {}", if item.enabled { "on" } else { "off" }, item.id, item.label);
        if let Some(problem) = &item.problem {
            println!("    cannot be used: {problem}");
            continue;
        }
        if !item.description.is_empty() {
            println!("    {}", item.description);
        }
        println!("    mod API {}", item.api.map_or("not declared".into(), |api| api.to_string()));
        println!("    changes: {}", item.changes().join(", "));
        for (other, count) in overlaps.get(&at).into_iter().flatten() {
            println!("    sets {count} value(s) differently from {}", found[*other].id);
        }
        if let Some(shown) = links.get(&item.id) {
            println!("    from {}", shown.link);
            if let Some(label) = &shown.available {
                println!("    update available: {label}");
            }
        }
    }
    Ok(())
}
