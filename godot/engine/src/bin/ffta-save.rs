//! `ffta-save FILE.sav [ASSETS [FOLDER]]`: shows what a cartridge save holds and converts it. Reads the save only.

use ffta_engine::{cartridge, content::Content, save::Save};
use std::path::Path;

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(file) = args.first().map(Path::new) else {
        return Err("usage: ffta-save FILE.sav [EXPORTED-ASSETS [OUTPUT-FOLDER]]".into());
    };
    let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let content = args.get(1).map_or_else(|| Ok(Content::default()), |a| Content::read(Path::new(a), "en"))?;
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    for record in cartridge::read(&bytes)? {
        let save = Save::import(&record, &name, &content);
        println!(
            "{}: clan {}, {} units, {} gil, {}:{:02}",
            save.imported_from.slot, save.clan.name, save.units.len(), save.clan.gil,
            save.play_time.hours, save.play_time.minutes
        );
        for unit in &save.units {
            println!("  {:2} {} {} {}", unit.place, unit.name, unit.job.name, unit.level);
        }
        if let Some(folder) = args.get(2) {
            let stem = file.file_stem().unwrap_or_default().to_string_lossy();
            let path = Path::new(folder).join(format!("{stem}-{}.json", save.imported_from.slot));
            if path.exists() {
                return Err(format!("{} already exists", path.display()));
            }
            save.store(&path)?;
            println!("  -> {}", path.display());
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
