use super::*;

#[test]
fn versioned_session_exposes_debug_artifacts_but_ignores_rom_and_binaries() {
    let temp=tempfile::tempdir().unwrap();
    let root=temp.path().join("private");fs::create_dir(&root).unwrap();
    assert!(std::process::Command::new("git").arg("init").arg("-q").arg(&root).status().unwrap().success());
    let session=root.join("session");fs::create_dir(&session).unwrap();
    fs::write(session.join(".gitignore"),session_ignore(true)).unwrap();
    for name in ["seed.ffstate","recording.json","ffta.gba","gba_bios.bin","recomp.exe"] {
        fs::write(session.join(name),b"synthetic").unwrap();
    }
    fs::create_dir_all(session.join("Data/dataset")).unwrap();
    fs::write(session.join("Data/dataset/manifest.toml"),b"synthetic").unwrap();
    for directory in [session.join(".debug-artifacts-lease"), session.join("Data/config/.debug-artifacts-lease")] {
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("owner.json"),b"synthetic lease").unwrap();
    }
    let status=std::process::Command::new("git").args(["-C",root.to_str().unwrap(),"status","--porcelain","--untracked-files=all"]).output().unwrap();
    assert!(status.status.success());let status=String::from_utf8(status.stdout).unwrap();
    assert!(status.contains("session/seed.ffstate"));
    assert!(status.contains("session/recording.json"));
    assert!(!status.contains("ffta.gba"));
    assert!(!status.contains("gba_bios.bin"));
    assert!(!status.contains("recomp.exe"));
    assert!(!status.contains("Data/dataset"));
    assert!(!status.contains(".debug-artifacts-lease"));
}

struct Fixture { dir: tempfile::TempDir, rom: Vec<u8>, save: Vec<u8>, state: Vec<u8>, executable: PathBuf }
impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut rom = vec![0; 0x200]; rom[3] = 0xea; rom[0x100..0x106].copy_from_slice(b"SRAM_V");
        let save = vec![7; 65536];
        let mut machine = crate::make_machine(rom.clone(), None);
        machine.bus.load_save_data(&save); machine.bus.frames = 17; machine.bus.clock = 100;
        let state = machine.save_state().unwrap();
        let executable = dir.path().join("original runtime");
        for (p, b) in [(dir.path().join("original.gba"), rom.as_slice()), (dir.path().join("original.sav"), save.as_slice()),
            (dir.path().join("original.ffstate"), state.as_slice()), (executable.clone(), b"public executable fixture".as_slice())] {
            fs::write(p, b).unwrap();
        }
        Self { dir, rom, save, state, executable }
    }
    fn source(&self) -> Source<'_> {
        let mut av = input_config::AvConfig::default(); av.debug_game_save_slot = 99;
        Source { rom: &self.rom, bios: None, save: Some(&self.save), state: Some(&self.state),
            av, input: input_config::InputConfig::default(), interp: true, dataset: None, executable: &self.executable, cheat_favorites: None, pack: None }
    }
    fn root(&self) -> PathBuf { self.dir.path().join("isolated case") }
    fn originals(&self) -> Vec<Vec<u8>> {
        ["original.gba", "original.sav", "original.ffstate", "original runtime"].iter().map(|p| fs::read(self.dir.path().join(p)).unwrap()).collect()
    }
}

#[test]
fn load_undo_restart_backup_autosave_and_exit_targets_stay_in_the_copy() {
    let f = Fixture::new(); let originals = f.originals();
    let root = create(&f.root(), f.source()).unwrap();
    let session = open(&root).unwrap();
    let save = root.join("Data/saves/ffta.sav");
    let mut machine = crate::make_machine(fs::read(session.rom()).unwrap(), None);
    let boot = machine.save_state().unwrap();
    let backups = crate::save_backups::Backups::new(&save);
    machine.bus.load_save_data(&backups.capture_startup().unwrap().unwrap());
    crate::save_state::load(&mut machine, &session.state().unwrap()).unwrap();
    assert_eq!(machine.bus.frames, 17);
    let mut slots = crate::save_state::Slots::new(&save, &machine.bus.rom);
    slots.set_extended(true);
    let preview = vec![[0,0,0,255]; 240*160];
    slots.save(&machine, 99, &preview, false).unwrap();
    assert!(slots.path(99).unwrap().is_file());
    slots.undo(&mut machine).unwrap(); assert!(!slots.path(99).unwrap().exists());
    machine.bus.frames = 23;
    slots.load(&mut machine, 1).unwrap(); assert_eq!(machine.bus.frames, 17);
    slots.undo(&mut machine).unwrap(); assert_eq!(machine.bus.frames, 23);
    machine.bus.load_save_data(&vec![9;65536]);
    crate::save_backups::restart(&mut machine, &boot, &save).unwrap();
    assert_eq!(fs::read(&save).unwrap(), vec![9;65536]);
    assert_eq!(machine.bus.frames, 0);
    // Same writer as periodic autosave/final teardown, with the session-selected path.
    crate::write_sav(save.to_str().unwrap(), machine.bus.save_data().unwrap()).unwrap();
    session.result(&Ok(())); assert!(root.join("last-result.json").is_file());
    assert_eq!(f.originals(), originals);
    assert_eq!(input_config::AvConfig::parse(&fs::read_to_string(root.join("Data/config/av.cfg")).unwrap()).debug_game_save_slot,1);
    assert_eq!(read_manifest(&root).unwrap().label, "isolated case");
}

#[test]
fn debug_copy_preserves_cheat_ancestry_in_its_seed_and_slot() {
    let f = Fixture::new();
    let mut machine = crate::make_machine(f.rom.clone(), None);
    machine.load_state(&f.state).unwrap();
    let mut history = crate::cheat_provenance::History::default();
    history.record("maintained", serde_json::json!([{"id":"synthetic"}]), 17, 100, 1);
    let tagged = crate::save_state::encode(&machine, &vec![[0, 0, 0, 255]; 240 * 160], &history).unwrap();
    let mut source = f.source(); source.state = Some(&tagged);
    let root = create(&f.root(), source).unwrap();
    let session = open(&root).unwrap();
    assert_eq!(fs::read(session.state().unwrap()).unwrap(), tagged);
    let mut restored = crate::make_machine(f.rom.clone(), None);
    let loaded = crate::save_state::load_with_history(&mut restored, &session.state().unwrap()).unwrap();
    assert_eq!(loaded.events, history.events);
    assert_eq!(serde_json::to_value(&loaded.exact).unwrap(),serde_json::to_value(&history.exact).unwrap());
    assert_eq!(restored.bus.frames, 17);
    let mut slots = crate::save_state::Slots::new(&root.join("Data/saves/ffta.sav"), &f.rom);
    let loaded = slots.load_with_history(&mut restored, 1).unwrap();
    assert_eq!(loaded.events, history.events);
    assert_eq!(serde_json::to_value(&loaded.exact).unwrap(),serde_json::to_value(&history.exact).unwrap());
}

#[test]
fn move_and_reopen_preserve_relative_inputs_and_exclusive_session_ownership() {
    let f = Fixture::new(); let root = create(&f.root(), f.source()).unwrap();
    let active = open(&root).unwrap(); assert!(open(&root).is_err());
    drop(active); drop(open(&root).unwrap());
    let moved = f.dir.path().join("moved case with spaces"); fs::rename(&root, &moved).unwrap();
    let session = open(&moved).unwrap();
    assert_eq!(fs::read(session.rom()).unwrap(),f.rom);
    assert_eq!(fs::read(session.state().unwrap()).unwrap(),f.state);
    let text = fs::read_to_string(moved.join(MANIFEST)).unwrap();
    assert!(!text.contains(&root.to_string_lossy().replace('\\',"\\\\")));
    assert!(!root.exists());
}

#[test]
fn bad_snapshot_save_or_existing_destination_preserves_all_originals() {
    let f = Fixture::new(); let originals = f.originals();
    let mut source=f.source();source.state=Some(b"broken state");
    assert!(create(&f.root(),source).is_err());assert!(!f.root().exists());
    let mut source=f.source();source.save=Some(b"wrong size");
    assert!(create(&f.root(),source).is_err());assert!(!f.root().exists());
    fs::create_dir(f.root()).unwrap();fs::write(f.root().join("keep"),b"keep").unwrap();
    assert!(create(&f.root(),f.source()).is_err());
    assert_eq!(fs::read(f.root().join("keep")).unwrap(),b"keep");assert_eq!(f.originals(),originals);
}

#[test]
fn source_changes_do_not_retarget_the_session_and_seed_tampering_is_detected() {
    let f=Fixture::new();let root=create(&f.root(),f.source()).unwrap();
    fs::write(f.dir.path().join("original.gba"),b"new original file").unwrap();
    assert_eq!(fs::read(root.join("ffta.gba")).unwrap(),f.rom);
    assert!(read_manifest(&root).is_ok());
    fs::write(root.join("seed.ffstate"),b"changed seed").unwrap();
    assert!(read_manifest(&root).unwrap_err().contains("input changed"));
    assert_eq!(fs::read(f.dir.path().join("original.ffstate")).unwrap(),f.state);
}

#[test]
fn local_cheat_catalog_is_copied_pinned_and_moves_with_the_session() {
    let f = Fixture::new();
    let source_dir = f.dir.path().join("cheats");
    fs::create_dir(&source_dir).unwrap();
    let source_catalog = source_dir.join("catalogo.json");
    let catalog = serde_json::to_vec(&serde_json::json!({"schema": 1, "entries": [{
        "id": "CH-0001", "format": "codebreaker", "region": "EUR",
        "section": "Synthetic", "title": "Example", "status": "unverified",
        "codes": [], "notes": [], "aliases": [], "provenance": []
    }]})).unwrap();
    fs::write(&source_catalog, &catalog).unwrap();
    let root = create(&f.root(), f.source()).unwrap();
    let saved = root.join("cheats/catalogo.json");
    assert_eq!(fs::read(&saved).unwrap(), catalog);
    assert_eq!(read_manifest(&root).unwrap().pins["cheats/catalogo.json"], gba_core::ffta_rom::digest(&catalog));
    fs::write(&source_catalog, b"changed original").unwrap();
    let moved = f.dir.path().join("moved case");
    fs::rename(&root, &moved).unwrap();
    assert!(open(&moved).is_ok());
    assert_eq!(fs::read(moved.join("cheats/catalogo.json")).unwrap(), catalog);
    fs::write(moved.join("cheats/catalogo.json"), b"changed copy").unwrap();
    assert!(read_manifest(&moved).unwrap_err().contains("input changed"));
}

#[test]
fn interpreter_session_copies_favorites_only_for_the_matching_catalog() {
    let f=Fixture::new();let source_dir=f.dir.path().join("cheats");fs::create_dir(&source_dir).unwrap();
    let catalog=serde_json::to_vec(&serde_json::json!({"schema":1,"entries":[]})).unwrap();
    fs::write(source_dir.join("catalogo.json"),&catalog).unwrap();
    let hash=gba_core::ffta_rom::digest(&catalog);
    let bytes=serde_json::to_vec(&serde_json::json!({"schema":1,"catalog_sha256":hash,"favorites":["CH-0001"]})).unwrap();
    let mut source=f.source();source.cheat_favorites=Some(&bytes);
    let root=create(&f.root(),source).unwrap();
    let path=root.join(format!("Data/config/cheat-favorites/{hash}.json"));
    assert_eq!(fs::read(&path).unwrap(),bytes);
    assert!(!read_manifest(&root).unwrap().pins.contains_key(&format!("Data/config/cheat-favorites/{hash}.json")));
    fs::write(&path,b"updated private preference").unwrap();assert!(read_manifest(&root).is_ok());
    let wrong=serde_json::to_vec(&serde_json::json!({"schema":1,"catalog_sha256":"a".repeat(64),"favorites":[]})).unwrap();
    let destination=f.dir.path().join("mismatch");let mut source=f.source();source.cheat_favorites=Some(&wrong);
    assert!(create(&destination,source).is_err());assert!(!destination.exists());
}

#[test]
fn invalid_local_cheat_catalog_refuses_session_before_creating_destination() {
    let f = Fixture::new();
    let source_dir = f.dir.path().join("cheats");
    fs::create_dir(&source_dir).unwrap();
    let catalog = source_dir.join("catalogo.json");
    fs::write(&catalog, b"not a catalog").unwrap();
    assert!(create(&f.root(), f.source()).is_err());
    assert!(!f.root().exists());
    assert_eq!(fs::read(catalog).unwrap(), b"not a catalog");
}

#[test]
fn linked_mutable_save_and_manifest_path_escape_are_rejected_before_launch() {
    let f=Fixture::new();let root=create(&f.root(),f.source()).unwrap();
    let save=root.join("Data/saves/ffta.sav");fs::remove_file(&save).unwrap();
    fs::hard_link(f.dir.path().join("original.sav"),&save).unwrap();
    assert!(read_manifest(&root).unwrap_err().contains("unshared"));
    fs::remove_file(save).unwrap();
    let mut manifest=read_manifest(&root).unwrap();
    manifest.pins.insert("../original.sav".into(),gba_core::ffta_rom::digest(&f.save));
    fs::write(root.join(MANIFEST),serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert!(read_manifest(&root).unwrap_err().contains("relative"));
    assert_eq!(fs::read(f.dir.path().join("original.sav")).unwrap(),f.save);
}

#[test]
fn child_environment_scrubs_inherited_project_paths_and_preserves_host_environment() {
    let mut command=Command::new("fixture");
    let names=["FFTA_SAVE_PATH","GBA_RECOMP_BIOS","RECOMP_RECORD_INPUT","ffta_resources_dir","PATH","DISPLAY"];
    scrub(&mut command,names.iter().map(std::ffi::OsString::from));
    let removed=command.get_envs().filter(|(_,v)|v.is_none()).map(|(n,_)|n.to_string_lossy().into_owned()).collect::<Vec<_>>();
    for key in &names[..4] { assert!(removed.iter().any(|n|n.eq_ignore_ascii_case(key))); }
    assert!(!removed.iter().any(|n|n=="PATH"||n=="DISPLAY"));
}

#[test]
fn a_copy_of_a_game_with_mods_has_the_same_mods() {
    use gba_core::asset_pack::{encode, AssetPack, Segment};
    let f = Fixture::new();
    let mut machine = crate::make_machine(f.rom.clone(), None);
    let rom: [u8; 32] = sha2::Digest::finalize(<sha2::Sha256 as sha2::Digest>::new_with_prefix(&f.rom)).into();
    let file = encode(rom, [1; 32], vec![Segment { offset: 0x180, bytes: vec![1, 2] }, Segment { offset: 0x0100_0000, bytes: vec![3] }]).unwrap();
    let pack = std::sync::Arc::new(AssetPack::decode(&file).unwrap());
    machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
    let state = machine.save_state().unwrap();
    // Without its mods the state does not fit.
    let mut source = f.source(); source.state = Some(&state);
    assert!(create(&f.dir.path().join("refused"), source).unwrap_err().contains("modified assets"));
    let mut source = f.source(); source.state = Some(&state); source.pack = Some(&pack);
    let root = create(&f.root(), source).unwrap();
    assert_eq!(fs::read(open(&root).unwrap().pack().unwrap()).unwrap(), file);
    let mut copy = crate::make_machine(f.rom.clone(), None);
    assert_eq!(attach_pack(&root, &mut copy).unwrap().as_deref(), Some(pack.id()));
    crate::save_state::load(&mut copy, &root.join("seed.ffstate")).unwrap();
}
