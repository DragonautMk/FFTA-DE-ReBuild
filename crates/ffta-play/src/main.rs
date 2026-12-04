#![cfg_attr(windows, windows_subsystem = "windows")]
use std::{
    env,
    ffi::OsString,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
};
#[cfg(windows)]
use std::os::windows::process::CommandExt;

fn fail(dir: &PathBuf, msg: &str) {
    let _ = fs::write(dir.join("play-error.log"), msg);
    rfd::MessageDialog::new().set_title("FFTA DE-ReBuild")
        .set_description(msg).set_level(rfd::MessageLevel::Error).show();
}

fn copy_supported_rom(source: &Path, directory: &Path) -> io::Result<()> {
    const MAX_GBA_ROM_BYTES: u64 = 32 * 1024 * 1024;
    let mut bytes = Vec::new();
    fs::File::open(source)?
        .take(MAX_GBA_ROM_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_GBA_ROM_BYTES || gba_core::ffta_rom::version(&bytes).is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Choose an unmodified Final Fantasy Tactics Advance USA or Europe ROM (.gba).",
        ));
    }

    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(&bytes)?;
    file.as_file().sync_all()?;
    // Never overwrite a file that appeared while the picker was open.
    file.persist_noclobber(directory.join("ffta.gba"))
        .map_err(|error| error.error)?;
    Ok(())
}

fn prepare_rom(mut args: impl Iterator<Item = OsString>) -> i32 {
    let Some(source) = args.next().filter(|_| args.next().is_none()) else {
        eprintln!("Usage: FFTARecomp --prepare-rom <ROM.gba>");
        return 2;
    };
    let Some(directory) = input_config::storage::portable_root() else {
        eprintln!("ROM preparation requires portable.txt beside the launcher.");
        return 1;
    };

    let destination = directory.join("ffta.gba");
    if destination.is_file() {
        return 0;
    }
    let source = Path::new(&source);
    // The setup protocol must let Quiver ask for another file after a bad selection.
    match copy_supported_rom(source, &directory) {
        Ok(()) => 0,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists && destination.is_file() => 0,
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            eprintln!("wrong-input ffta-rom {error}");
            1
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound && !source.exists() => {
            eprintln!("wrong-input ffta-rom The selected ROM is no longer available.");
            1
        }
        Err(error) => {
            eprintln!("Cannot prepare the ROM: {error}");
            1
        }
    }
}

fn main() {
    let mut args = env::args_os().skip(1);
    if args.next().is_some_and(|arg| arg == "--prepare-rom") {
        std::process::exit(prepare_rom(args));
    }

    let exe_dir = env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let recomp = exe_dir.join(if cfg!(windows){"recomp.exe"}else{"recomp"});
    let toolchain = exe_dir.join("toolchain").join("bin");

    let local = dirs::data_local_dir().unwrap_or_else(||PathBuf::from("."))
        .join("FFTARecomp").join("ffta.gba");
    let portable = input_config::storage::portable_root().is_some();
    let bundled_rom = exe_dir.join("ffta.gba");
    let rom = if bundled_rom.is_file() || portable { bundled_rom } else { local };

    if !recomp.exists() { return fail(&exe_dir, &format!("Missing executable: {}", recomp.display())); }
    while portable && !rom.is_file() {
        let Some(selected) = rfd::FileDialog::new()
            .set_title("Choose your FFTA ROM (copied into the portable folder)")
            .add_filter("Game Boy Advance ROM", &["gba"]).pick_file() else { return; };
        match copy_supported_rom(&selected, &exe_dir) {
            Ok(()) => break,
            Err(error) if error.kind() == io::ErrorKind::InvalidData => fail(&exe_dir, &error.to_string()),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && rom.is_file() => break,
            Err(error) => return fail(&exe_dir, &format!("Cannot copy ROM: {error}")),
        }
    }
    if !rom.is_file() { return fail(&exe_dir, &format!("Missing ROM: {}", rom.display())); }

    let mut command=Command::new(&recomp);
    command.arg("play");
    if exe_dir.join("gamedb.sqlite").is_file(){command.arg("--gamedb").arg(exe_dir.join("gamedb.sqlite"));}
    command.arg(&rom).current_dir(&exe_dir).env("RECOMP_JOBS","2");
    #[cfg(any(target_os = "linux", windows))]
    command.env("FFTA_FRAME_PACING", env::var_os("FFTA_FRAME_PACING").unwrap_or_else(|| "clock".into()));
    let old=env::var_os("PATH").unwrap_or_default();let mut paths=vec![toolchain];
    paths.extend(env::split_paths(&old));if let Ok(path)=env::join_paths(paths){command.env("PATH",path);}
    #[cfg(windows)] command.creation_flags(0x0800_0000);
    let r=command.output();

    #[cfg(target_os = "linux")]
    if let Ok(output) = &r {
        let log = format!(
            "recomp exit: {}\n--- stderr ---\n{}\n--- stdout ---\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout),
        );
        let _ = fs::write(exe_dir.join("play.log"), log);
    }

    match r {
        Err(e) => fail(&exe_dir, &format!("Could not launch recomp: {e}")),
        Ok(o) if !o.status.success() => fail(
            &exe_dir,
            &format!(
                "recomp exited with {}\n--- stderr ---\n{}\n--- stdout ---\n{}",
                o.status,
                String::from_utf8_lossy(&o.stderr),
                String::from_utf8_lossy(&o.stdout)
            ),
        ),
        Ok(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_selection_can_be_retried_without_leaving_a_rom() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("invalid.gba");
        let destination = directory.path().join("ffta.gba");
        fs::write(&source, b"not a ROM").unwrap();

        let error = copy_supported_rom(&source, directory.path()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(!destination.exists());
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    #[ignore = "requires user-owned ROMs via FFTA_TEST_ROM_USA and FFTA_TEST_ROM_EUR"]
    fn supported_selections_copy_exact_bytes_and_never_replace_an_existing_rom() {
        for variable in ["FFTA_TEST_ROM_USA", "FFTA_TEST_ROM_EUR"] {
            let source = PathBuf::from(env::var_os(variable).expect("ROM path is required"));
            let directory = tempfile::tempdir().unwrap();
            let destination = directory.path().join("ffta.gba");
            copy_supported_rom(&source, directory.path()).unwrap();
            assert_eq!(fs::read(&destination).unwrap(), fs::read(&source).unwrap());

            fs::write(&destination, b"existing copy").unwrap();
            let error = copy_supported_rom(&source, directory.path()).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read(&destination).unwrap(), b"existing copy");
            assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
        }
    }
}
