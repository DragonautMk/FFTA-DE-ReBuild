//! `recomp mods`: the player's mods without the game window.
use crate::mod_info::{self, MOD_API, OLDEST_MOD_API};
use crate::{mod_links, mod_plan, mods};
use std::collections::BTreeMap;
use std::path::Path;

pub const USAGE: &str = "recomp mods [list | api-contracts | new <id> | show <link or id> | add <link> | needs <id> | conflicts [id] | check | update [id] | option <id> [<option> <choice>] | prefer [<id or -> <value>] | restore <id> | remove <id> | open | profile [new <name> | use <id> | remove <id>]]";

pub fn cmd(args: &[String]) -> Result<(), String> {
    let folder = mods::home().ok_or("this system has no folder for application data; set FFTA_MODS_DIR")?;
    let arguments: Vec<&str> = args.iter().map(String::as_str).collect();
    let net = &mod_links::Curl;
    match arguments[..] {
        [] | ["list"] => list(&folder),
        ["api-contracts"] => api_contracts(),
        ["new", id] => {
            println!("Put the files you change in {}", mods::create(&folder, id)?.display());
            Ok(())
        }
        // Links have a slash, IDs do not.
        ["show", id] if !id.contains('/') => {
            let (plan, outcome) = mod_plan::prepare_updates(net, &folder, Some(id))?;
            describe(&plan);
            report("", if plan.is_empty() { "It is up to date" } else { "Install it with: recomp mods update" }, outcome)
        }
        ["show", link] => {
            mod_plan::prepare(net, &folder, link).map(|plan| describe(&plan))
        }
        ["add", link] => install(&folder, mod_plan::prepare(net, &folder, link)?),
        ["needs", id] => install(&folder, mod_plan::prepare_needs(net, &folder, id)?),
        ["conflicts"] => conflicts(&folder, None),
        ["conflicts", id] => conflicts(&folder, Some(id)),
        ["check"] => report("Update available", "No updates found", mod_links::check(net, &folder, false)?),
        ["update"] => update(net, &folder, None, "No update is known; look for them with: recomp mods check"),
        ["update", id] => update(net, &folder, Some(id), "It is up to date"),
        ["option", id] => options(&folder, id),
        ["option", id, option, choice] => mods::choose(&folder, id, option, choice).and_then(|_| options(&folder, id)),
        ["prefer"] => preferred(&folder),
        ["prefer", id, value] => mods::set_winner(&folder, value, Some(id).filter(|id| *id != "-")).and_then(|_| preferred(&folder)),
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

fn describe(plan: &mod_plan::Plan) {
    for planned in &plan.mods {
        let before = planned.before.as_ref().map(|before| format!(" instead of {before}")).unwrap_or_default();
        println!("{}{before}\n    {}", planned.new.title, planned.new.description);
        planned.notes.iter().for_each(|line| println!("      {line}"));
        if !planned.new_areas.is_empty() {
            println!("    now also changes: {}", planned.new_areas.join(", "));
        }
        if planned.changed {
            println!("    you changed the version before; it is kept, and comes back with: recomp mods restore {}", planned.new.id);
        }
    }
    plan.turned_on.iter().for_each(|label| println!("{label} is turned on"));
    plan.missing.iter().for_each(|text| println!("Not found: {text}"));
    plan.shared.iter().for_each(|(label, count)| println!("Sets {count} value(s) differently from {label}"));
}

fn update(net: &dyn mod_links::Net, folder: &Path, only: Option<&str>, nothing: &str) -> Result<(), String> {
    let (plan, mut outcome) = mod_plan::prepare_updates(net, folder, only)?;
    describe(&plan);
    outcome.titles = plan.titles();
    plan.install(folder)?;
    report("Updated", nothing, outcome)
}

fn install(folder: &Path, plan: mod_plan::Plan) -> Result<(), String> {
    describe(&plan);
    if plan.is_empty() {
        println!("There is nothing to install");
        return Ok(());
    }
    let several = plan.several();
    plan.install(folder)?;
    println!("Installed{}", if several { ". Turn on the ones you want in System > Mods" } else { "" });
    Ok(())
}

/// Every value that active mods set differently, or all mods with the one given.
fn conflicts(folder: &Path, only: Option<&str>) -> Result<(), String> {
    let found = mods::installed(folder)?;
    if let Some(id) = only.filter(|id| !found.iter().any(|found| found.id == **id)) {
        return Err(format!("there is no mod with the id {id:?}"));
    }
    let winners = mods::winners(folder)?;
    let mut any = false;
    for (at, others) in overlaps(&found) {
        for (other, values) in others.into_iter().filter(|(other, _)| *other > at) {
            let (a, b) = (&found[at], &found[other]);
            if only.map_or(a.enabled && b.enabled, |id| a.id == id || b.id == id) {
                any = true;
                println!("{} / {}", a.id, b.id);
                for value in &values {
                    let winner = winners.get(&value.place).filter(|id| [&a.id, &b.id].contains(id)).map(|id| format!("  -> {id}")).unwrap_or_default();
                    println!("    {value}{winner}");
                }
            }
        }
    }
    println!("{}", if any { "The mod that loads later wins, except where an arrow names another. They load in the order of recomp mods list, each after the ones it needs" } else { "No values set differently" });
    Ok(())
}

fn options(folder: &Path, id: &str) -> Result<(), String> {
    let found = mods::installed(folder)?.into_iter().find(|found| found.id == id).ok_or_else(|| format!("there is no mod with the id {id:?}"))?;
    if found.options.is_empty() {
        println!("{id} has no options");
    }
    for option in &found.options {
        println!("{}  {}", option.id, option.name);
        for (at, choice) in option.choices.iter().enumerate() {
            println!("  {} {}  {}", if at == option.place(&found.chosen) { "*" } else { " " }, choice.id, choice.name);
        }
    }
    Ok(())
}

fn preferred(folder: &Path) -> Result<(), String> {
    let winners = mods::winners(folder)?;
    if winners.is_empty() {
        println!("The load order decides every value. Choose a winner with: recomp mods prefer <id> \"<value>\"; recomp mods conflicts lists the values");
    }
    winners.iter().for_each(|(place, id)| println!("{place}: {id}"));
    Ok(())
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
    for held in &outcome.held {
        println!("Held back: {held}");
    }
    if outcome.waiting > 0 {
        println!("{} mod(s) left for later, to respect the limits of their sites", outcome.waiting);
    }
    if outcome.errors.is_empty() {
        if outcome.titles.is_empty() && outcome.held.is_empty() && outcome.waiting == 0 {
            println!("{nothing}");
        }
        Ok(())
    } else {
        Err(outcome.errors.join("\n"))
    }
}

/// For each mod, the others that set some of the same values, with these values: its own first.
pub fn overlaps(found: &[mods::Installed]) -> BTreeMap<usize, Vec<(usize, Vec<mod_info::Shared>)>> {
    let usable: Vec<usize> = (0..found.len()).filter(|at| found[*at].problem.is_none()).collect();
    let folders: Vec<_> = usable.iter().map(|at| found[*at].folders()).collect();
    let mut result: BTreeMap<usize, Vec<_>> = BTreeMap::new();
    for ((a, b), values) in mod_info::shared_values(&folders) {
        let swap = |value: &mod_info::Shared| mod_info::Shared { place: value.place.clone(), values: value.values.clone().map(|(a, b)| (b, a)) };
        result.entry(usable[b]).or_default().push((usable[a], values.iter().map(swap).collect()));
        result.entry(usable[a]).or_default().push((usable[b], values));
    }
    result
}

fn api_contracts() -> Result<(), String> {
    println!("Mod API namespaces (generic dependency resolution is shared)");
    for namespace in mod_info::api_namespaces() {
        println!("\n{}  API {}", namespace.id, namespace.introduced_api);
        println!("  declaration: {}", namespace.declaration);
        println!("  scope: {}", namespace.scope);
        println!("  identity: {}", namespace.identity);
        println!("  collision: {}", namespace.collision);
        println!("  save: {}", namespace.save);
    }
    Ok(())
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
        println!("    mod API {}", item.api.unwrap_or_default());
        println!("    changes: {}", item.changes().join(", "));
        for option in &item.options {
            println!("    {}: {}", option.name, option.choices[option.place(&item.chosen)].name);
        }
        if !item.requires.is_empty() {
            let needs: Vec<_> = item.requires.iter().map(|need| format!("{} {}", need.id, need.versions()).trim().to_string()).collect();
            let lacks = if mod_plan::lacks(item, &found) { format!("; get them with: recomp mods needs {}", item.id) } else { String::new() };
            println!("    needs {}{lacks}", needs.join(", "));
        }
        for (other, values) in overlaps.get(&at).into_iter().flatten() {
            println!("    sets {} value(s) differently from {}", values.len(), found[*other].id);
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
