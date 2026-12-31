//! Run the bundled Advance 2 data reader on a local Nintendo DS ROM.
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

macro_rules! reader_files {
    ($($name:literal),+ $(,)?) => {
        &[$(($name, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/ffta2/", $name)))),+]
    };
}

const READER: &[(&str, &[u8])] = reader_files![
    "read.py",
    "ffta2/__init__.py",
    "ffta2/abilities.py",
    "ffta2/ability_terms.json",
    "ffta2/auction.py",
    "ffta2/battles.py",
    "ffta2/bazaar.py",
    "ffta2/characters.py",
    "ffta2/clan.py",
    "ffta2/event_opcodes.json",
    "ffta2/events.py",
    "ffta2/faces.py",
    "ffta2/fields.json",
    "ffta2/items.py",
    "ffta2/jobs.py",
    "ffta2/laws.py",
    "ffta2/maps.py",
    "ffta2/missions.py",
    "ffta2/notices.py",
    "ffta2/opcodes.json",
    "ffta2/png.py",
    "ffta2/quest_links.py",
    "ffta2/records.py",
    "ffta2/rom.py",
    "ffta2/sheet.py",
    "ffta2/statuses.py",
    "ffta2/text.py",
    "ffta2/units.py",
    "ffta2/worldmap.py",
];

fn python() -> Result<Command, String> {
    #[cfg(windows)]
    let candidates: &[(&str, &[&str])] = &[("py", &["-3"]), ("python", &[])];
    #[cfg(not(windows))]
    let candidates: &[(&str, &[&str])] = &[("python3", &[])];

    let command = |program: &str, args: &[&str]| {
        let mut command = Command::new(program);
        command
            .args(args)
            .args(["-I", "-B", "-X", "utf8"])
            .stdin(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        command
    };
    for &(program, args) in candidates {
        let ok = command(program, args)
            .args(["-c", "import sys; sys.exit(sys.version_info.major != 3)"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if ok {
            return Ok(command(program, args));
        }
    }
    Err(
        "Python 3 is required to extract Advance 2 data. Install it and make it available on PATH."
            .into(),
    )
}

pub fn extract(rom: &Path, destination: &Path) -> Result<PathBuf, String> {
    let mut header = [0; 16];
    File::open(rom)
        .and_then(|mut file| file.read_exact(&mut header))
        .map_err(|error| format!("Cannot read the Advance 2 ROM: {error}"))?;
    if &header[12..15] != b"A6F" || !header[15].is_ascii_uppercase() {
        return Err("Choose a Final Fantasy Tactics A2 Nintendo DS ROM (.nds).".into());
    }
    let mut python = python()?;
    let tools = tempfile::tempdir()
        .map_err(|error| format!("Cannot stage the Advance 2 reader: {error}"))?;
    fs::create_dir(tools.path().join("ffta2"))
        .map_err(|error| format!("Cannot stage the Advance 2 reader: {error}"))?;
    for &(name, bytes) in READER {
        fs::write(tools.path().join(name), bytes)
            .map_err(|error| format!("Cannot stage the Advance 2 reader: {error}"))?;
    }

    let output = tempfile::Builder::new()
        .prefix("ffta2-data-")
        .tempdir_in(destination)
        .map_err(|error| format!("Cannot create the extraction folder: {error}"))?;
    let result = python
        .arg(tools.path().join("read.py"))
        .arg("--out")
        .arg(output.path())
        .arg("--")
        .arg(rom)
        .stdout(Stdio::null())
        .output()
        .map_err(|error| format!("Cannot start the Advance 2 reader: {error}"))?;
    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        let detail = stderr
            .lines()
            .rev()
            .map(str::trim)
            .find(|line| !line.is_empty());
        return Err(match detail {
            Some(line) => format!(
                "Advance 2 extraction failed: {}",
                line.chars().take(240).collect::<String>()
            ),
            None => format!("Advance 2 extraction failed ({})", result.status),
        });
    }
    if !output.path().join("rom.json").is_file() {
        return Err("The Advance 2 reader did not produce its dataset manifest.".into());
    }
    Ok(output.keep())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_other_roms_before_creating_output() {
        let directory = tempfile::tempdir().unwrap();
        let rom = directory.path().join("other.nds");
        fs::write(&rom, [0; 16]).unwrap();

        let error = extract(&rom, directory.path()).unwrap_err();
        assert!(error.contains("Final Fantasy Tactics A2"));
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}
