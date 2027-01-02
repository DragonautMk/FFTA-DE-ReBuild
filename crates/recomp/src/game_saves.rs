//! Numbered cartridge saves. Slot 1 keeps the original, unnumbered filename.
use gba_core::{Machine, rom_data::{
    clan_fifty_save::{CARTRIDGE_BYTES, PAGED_CARTRIDGE_BYTES, FLASH_BYTES},
    clan_save_assets::{cartridge_size_matches, validate_cartridge_layout},
}};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

#[path = "game_save_titles.rs"]
mod game_save_titles;

pub const SLOT_COUNT: u8 = 99;

pub struct GameSaves {
    base: PathBuf,
    debug_directory: Option<PathBuf>,
    backup_namespace: Option<PathBuf>,
    automatic_backups: bool,
    pub current: u8,
}

impl GameSaves {
    pub fn new(selected: &Path) -> Self {
        let mut base = selected.to_owned();
        let mut current = 1;
        if let Some((stem, suffix)) = selected
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.rsplit_once("-slot-"))
        {
            if suffix.len() == 2 && suffix.bytes().all(|b| b.is_ascii_digit()) {
                if let Ok(slot @ 2..=SLOT_COUNT) = suffix.parse::<u8>() {
                    let mut name = std::ffi::OsString::from(stem);
                    if let Some(ext) = selected.extension() {
                        name.push(".");
                        name.push(ext);
                    }
                    base.set_file_name(name);
                    current = slot;
                }
            }
        }
        Self { base, current, debug_directory: None, backup_namespace: None, automatic_backups: true }
    }

    /// Keep the first cartridge save in its original location. Numbered
    /// debug saves live in a per-ROM directory under the selected asset root.
    pub fn with_debug_root(selected: &Path, rom: &[u8], root: &Path) -> Result<Self, String> {
        let mut saves = Self::new(selected);
        let legacy = Self::new(&saves.base);
        let dir = root.join("runtime/GameSaves").join(gba_core::ffta_rom::digest(rom));
        let backup_namespace = crate::save_backups::Backups::debug_namespace(root, rom);
        saves.debug_directory = Some(dir);
        saves.backup_namespace = Some(backup_namespace.clone());
        for slot in 2..=SLOT_COUNT {
            let legacy_save = legacy.path(slot)?;
            crate::save_backups::copy_save_file(&legacy_save, &saves.path(slot)?, None)?;
            crate::save_backups::Backups::with_namespace(&legacy_save, &backup_namespace)?;
        }
        Ok(saves)
    }

    pub fn base_path(&self) -> &Path { &self.base }

    /// A missing custom title means the caller should display the normal filename.
    pub fn title(&self, slot: u8) -> Result<Option<String>, String> {
        game_save_titles::title(&self.base, self.debug_directory.as_deref(), slot)
    }

    /// Empty input restores the default display name; cartridge bytes stay untouched.
    pub fn rename_title(&self, slot: u8, title: &str) -> Result<(), String> {
        game_save_titles::rename(&self.base, self.debug_directory.as_deref(), slot, title)
    }

    pub fn set_automatic_backups(&mut self, enabled: bool) { self.automatic_backups = enabled; }

    pub fn prepare_backups(&self, save: &Path) -> Result<crate::save_backups::Backups, String> {
        match &self.backup_namespace {
            Some(root) if save == self.base.as_path() => crate::save_backups::Backups::local_with_private_recovery(save, root),
            Some(root) => crate::save_backups::Backups::with_namespace(save, root),
            None => Ok(crate::save_backups::Backups::new(save)),
        }
    }

    pub fn current_backups(&self, save: &Path) -> crate::save_backups::Backups {
        match &self.backup_namespace {
            Some(_) if save == self.base.as_path() => crate::save_backups::Backups::new(save),
            Some(root) => crate::save_backups::Backups::at_namespace(save, root),
            None => crate::save_backups::Backups::new(save),
        }
    }

    pub fn path(&self, slot: u8) -> Result<PathBuf, String> {
        if !(1..=SLOT_COUNT).contains(&slot) {
            return Err("Game save slot must be between 1 and 99".into());
        }
        if slot == 1 {
            return Ok(self.base.clone());
        }
        let mut name = self
            .base
            .file_stem()
            .ok_or("Save filename is missing")?
            .to_os_string();
        name.push(format!("-slot-{slot:02}"));
        if let Some(ext) = self.base.extension() {
            name.push(".");
            name.push(ext);
        }
        Ok(match &self.debug_directory {
            Some(directory) => directory.join(name),
            None => self.base.with_file_name(name),
        })
    }

    pub fn choices(&self, expected: usize) -> Vec<menu::GameSaveSlot> {
        (1..=SLOT_COUNT)
            .map(|slot| {
                let path = self.path(slot).expect("bounded game save slot");
                let (available, status) = match read_save(&path, expected) {
                    Ok(Some(_)) => (true, "Saved".into()),
                    Ok(None) => (true, "Empty - new game".into()),
                    Err(error) => (false, error),
                };
                menu::GameSaveSlot {
                    name: path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    status,
                    available,
                    occupied: path.exists(),
                    current: self.current == slot,
                }
            })
            .collect()
    }

    /// Prepare and validate the destination before flushing the old cartridge.
    /// A missing destination gets erased memory, never the boot snapshot's save.
    pub fn switch(
        &mut self,
        machine: &mut Machine,
        boot: &[u8],
        slot: u8,
    ) -> Result<PathBuf, String> {
        let path = self.path(slot)?;
        let old_path = self.path(self.current)?;
        if super::save_backups::requires_owned(&old_path)? || super::save_backups::requires_owned(&path)? {
            return Err("This save has mod ownership; use an ownership-aware switch".into());
        }
        let old = machine
            .bus
            .save_data()
            .ok_or("This cartridge has no save memory")?;
        if path == old_path {
            return Ok(path);
        }
        std::fs::create_dir_all(parent(&path)).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(parent(&old_path)).map_err(|e| e.to_string())?;
        let target = read_save(&path, old.len())?;
        let erased = erased_save(old.len());
        let fresh = super::save_backups::prepare_boot(
            machine,
            boot,
            Some(target.as_deref().unwrap_or(&erased)),
        )?;
        let observed = if self.automatic_backups {
            self.prepare_backups(&path)?.capture_startup()?
        } else {
            read_save(&path, old.len())?
        };
        if observed != target {
            return Err("The selected save changed. Select it again.".into());
        }
        super::save_backups::write_plain(&old_path, old, true)?;
        *machine = fresh;
        self.current = slot;
        Ok(path)
    }

    /// Copy the game's cartridge memory, not a machine snapshot or unsaved play.
    pub fn copy_current(&self, machine: &Machine, slot: u8, overwrite: bool) -> Result<(), String> {
        let path = self.path(slot)?;
        if super::save_backups::requires_owned(&self.path(self.current)?)? || super::save_backups::requires_owned(&path)? {
            return Err("This save has mod ownership; use an ownership-aware copy".into());
        }
        let bytes = machine
            .bus
            .save_data()
            .ok_or("This cartridge has no save memory")?;
        std::fs::create_dir_all(parent(&path)).map_err(|e| e.to_string())?;
        if path.try_exists().map_err(|e| e.to_string())? {
            if !overwrite {
                return Err("Game save is occupied. Confirm replacement first.".into());
            }
            // Validate the existing save; protect it when automatic backups are enabled.
            if let Some(existing) = read_save(&path, bytes.len())? {
                validate_cartridge_layout(&existing, machine.bus.clan_capacity())?;
            }
            if self.automatic_backups {
                self.prepare_backups(&path)?.capture_startup()?;
            }
        }
        super::save_backups::write_plain(&path, bytes, overwrite)
    }

    /// Switch using the shared ownership journal. Replace the current session
    /// only after the destination and current progress have been validated.
    pub fn switch_owned(
        &mut self,
        machine: &mut Machine,
        boot: &[u8],
        slot: u8,
        session: &mut crate::save_mod_owners::Session,
    ) -> Result<PathBuf, String> {
        let path = self.path(slot)?;
        let old_path = self.path(self.current)?;
        if session.path() != old_path { return Err("The active save does not match its ownership session".into()); }
        if path == old_path { session.verify()?; return Ok(path); }
        if same_existing_file(&path, &old_path) { return Err("Source and destination are the same save".into()); }
        let old = machine.bus.save_data().ok_or("This cartridge has no save memory")?.to_vec();
        std::fs::create_dir_all(parent(&path)).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(parent(&old_path)).map_err(|e| e.to_string())?;
        let target = self.prepare_backups(&path)?.load_startup_owned(self.automatic_backups, session.active(), session.allow_unknown())?;
        if target.as_ref().is_some_and(|bytes| !cartridge_size_matches(old.len(), bytes.len())) { return Err("Unreadable / incompatible size".into()); }
        let erased = erased_save(old.len());
        let fresh = super::save_backups::prepare_boot(machine, boot, Some(target.as_deref().unwrap_or(&erased)))?;
        let next = crate::save_mod_owners::Session::begin(&path, target.as_deref(), session.active(), session.allow_unknown())?;
        session.write(&old)?;
        next.verify()?;
        *machine = fresh;
        *session = next;
        self.current = slot;
        Ok(path)
    }

    /// Copy the current in-memory cartridge bytes together with their known
    /// ownership, without flushing or changing the source file.
    pub fn copy_current_owned(
        &self,
        machine: &Machine,
        slot: u8,
        overwrite: bool,
        session: &crate::save_mod_owners::Session,
    ) -> Result<(), String> {
        let path = self.path(slot)?;
        let source_path = self.path(self.current)?;
        if session.path() != source_path { return Err("The active save does not match its ownership session".into()); }
        if path == source_path || same_existing_file(&path, &source_path) { return Err("Source and destination are the same save".into()); }
        let bytes = machine.bus.save_data().ok_or("This cartridge has no save memory")?;
        std::fs::create_dir_all(parent(&path)).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(parent(&source_path)).map_err(|e| e.to_string())?;
        if path.try_exists().map_err(|e| e.to_string())? && !overwrite {
            return Err("Game save is occupied. Confirm replacement first.".into());
        }
        let target = self.prepare_backups(&path)?.load_startup_owned(self.automatic_backups, session.active(), session.allow_unknown())?;
        if target.is_some() && !overwrite { return Err("Game save is occupied. Confirm replacement first.".into()); }
        if target.as_ref().is_some_and(|old| !cartridge_size_matches(bytes.len(), old.len())) { return Err("Unreadable / incompatible size".into()); }
        let source = crate::save_mod_owners::Locked::open(&source_path)?;
        let destination = crate::save_mod_owners::Locked::open(&path)?;
        destination.copy_live_from(&source, session.expected(), bytes, target.as_deref(), session.active(), session.allow_unknown())?;
        Ok(())
    }
}

fn parent(path: &Path) -> &Path {
    path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))
}

fn same_existing_file(a: &Path, b: &Path) -> bool {
    a.canonicalize().ok().zip(b.canonicalize().ok()).is_some_and(|(a, b)| a == b)
}

fn erased_save(expected: usize) -> Vec<u8> {
    let size = if matches!(expected, CARTRIDGE_BYTES | PAGED_CARTRIDGE_BYTES) { FLASH_BYTES } else { expected };
    vec![0xff; size]
}

fn read_save(path: &Path, expected: usize) -> Result<Option<Vec<u8>>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot read save: {e}")),
    };
    let mut bytes = Vec::new();
    file.take(expected as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if !cartridge_size_matches(expected, bytes.len()) {
        return Err("Unreadable / incompatible size".into());
    }
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn owned_maps() -> (crate::save_item_owners::Owners, crate::save_character_owners::Owners) {
        (BTreeMap::from([(601, "items".into())]), BTreeMap::from([(95, gba_core::asset_pack::CharacterOwner { mod_id: "units".into(), key: "first".into() })]))
    }

    fn selected<'a>(items: &'a crate::save_item_owners::Owners, characters: &'a crate::save_character_owners::Owners) -> crate::save_mod_owners::Active<'a> {
        crate::save_mod_owners::Active { items: Some(items), characters: Some(characters), clan_capacity: gba_core::ffta_units::CLAN_SLOTS, paged_characters: false, race_binding: None, stock_race_transport: false }
    }
    fn machine() -> Machine {
        let mut rom = vec![0; 512];
        rom[256..265].copy_from_slice(b"FLASH_V12");
        super::super::make_machine(rom, None)
    }

    #[test]
    #[ignore = "requires the private exact European ROM"]
    fn fifty_member_profile_imports_switches_and_restores_cartridge_saves() {
        use gba_core::{asset_pack, ffta_rom, rom_data::clan_roster_assets};
        use std::{fs, sync::Arc};

        let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let hash = ffta_rom::EUROPE_SHA256;
        let digest = std::array::from_fn(|i| u8::from_str_radix(&hash[i * 2..i * 2 + 2], 16).unwrap());
        let patches = clan_roster_assets::build_fifty_party(hash, &mut asset_pack::Extension::default()).unwrap();
        let bytes = asset_pack::encode_with_clan_capacity(digest, [0; 32], patches, &BTreeMap::new(), &BTreeMap::new(), 50).unwrap();
        let pack = Arc::new(asset_pack::AssetPack::decode(&bytes).unwrap());
        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
        assert!(machine.bus.code_changed(0x0800_00c0));
        assert!(machine.bus.set_asset_pack(None).is_err());
        assert_eq!(machine.bus.clan_capacity(), 50);

        let temp = tempfile::tempdir().unwrap();
        let original = temp.path().join("story.sav");
        let legacy = vec![0x52; FLASH_BYTES];
        fs::write(&original, &legacy).unwrap();
        let path = crate::mods::routed_save_path(&original, "", 50, false, false);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let active = crate::save_mod_owners::Active::from_pack(Some(&pack));
        crate::save_state::copy_legacy_file_checked(&original, &path, |bytes| active.validate_layout(bytes)).unwrap();
        let mut saves = GameSaves::new(&path);
        let backups = saves.prepare_backups(&path).unwrap();
        let (bytes, session) = backups.start_game(true, Some(CARTRIDGE_BYTES), active).unwrap();
        assert!(session.is_none());
        machine.bus.load_cartridge_save(&bytes.unwrap()).unwrap();
        let boot = machine.save_state().unwrap();
        assert_eq!(machine.bus.save_data().unwrap().len(), CARTRIDGE_BYTES);
        let imported = machine.bus.save_data().unwrap().to_vec();
        assert_eq!(&imported[..FLASH_BYTES], &legacy);
        assert!(Machine::new(rom).bus.load_cartridge_save(&imported).is_err());
        assert!(saves.choices(CARTRIDGE_BYTES)[0].available);

        saves.switch(&mut machine, &boot, 2).unwrap();
        let erased = machine.bus.save_data().unwrap();
        assert!(erased[..FLASH_BYTES].iter().all(|&b| b == 0xff));
        assert_ne!(erased, imported);
        assert_eq!(fs::read(&path).unwrap(), imported);
        let generation = backups.choices(CARTRIDGE_BYTES)[0].generation.unwrap();
        saves.switch(&mut machine, &boot, 1).unwrap();
        assert_eq!(machine.bus.save_data().unwrap(), imported);
        backups.restore(generation, &mut machine, &boot).unwrap();
        assert_eq!(machine.bus.save_data().unwrap(), imported);
        assert_eq!(fs::read(&path).unwrap(), legacy);
        assert_eq!(fs::read(&original).unwrap(), legacy);

        let owned_source = temp.path().join("owned.sav");
        let prior = crate::save_mod_owners::Active { clan_capacity: 27, ..active };
        crate::save_mod_owners::Locked::open(&owned_source).unwrap().write(None, &legacy, prior, false).unwrap();
        let owned_path = crate::mods::routed_save_path(&owned_source, "", 50, false, true);
        fs::create_dir_all(owned_path.parent().unwrap()).unwrap();
        let backups = crate::save_backups::Backups::new(&owned_path);
        backups.import_owned(&owned_source, active).unwrap();
        let (payload, session) = backups.start_game(true, Some(CARTRIDGE_BYTES), active).unwrap();
        let mut session = session.unwrap();
        assert_eq!(payload.unwrap(), legacy);
        session.write(&imported).unwrap();
        let generation = backups.choices(CARTRIDGE_BYTES)[0].generation.unwrap();
        session.restore(&backups, generation, &mut machine, &boot).unwrap();
        assert_eq!(session.expected(), Some(legacy.as_slice()));
        assert_eq!(machine.bus.save_data().unwrap(), imported);
        assert_eq!(fs::read(owned_source).unwrap(), legacy);
    }

    #[test]
    fn routed_numbered_saves_preserve_primary_and_existing_private_versions() {
        let dir = tempfile::tempdir().unwrap();
        let normal = dir.path().join("normal");
        std::fs::create_dir_all(&normal).unwrap();
        let base = normal.join("ffta.sav");
        let legacy = GameSaves::new(&base);
        std::fs::write(&base, b"normal").unwrap();
        std::fs::write(legacy.path(2).unwrap(), b"legacy").unwrap();
        let legacy_backup = crate::save_backups::Backups::new(&legacy.path(2).unwrap());
        legacy_backup.capture_startup().unwrap();
        let private = dir.path().join("private/debug_saves");
        let saves = GameSaves::with_debug_root(&base, b"synthetic rom", &private).unwrap();
        assert_eq!(saves.path(1).unwrap(), base);
        assert!(saves.path(2).unwrap().starts_with(&private));
        assert_eq!(std::fs::read(saves.path(2).unwrap()).unwrap(), b"legacy");
        assert_eq!(std::fs::read(legacy.path(2).unwrap()).unwrap(), b"legacy");
        assert!(legacy_backup.has_copies());
        assert_eq!(saves.prepare_backups(&saves.path(2).unwrap()).unwrap().choices(6)[0].generation, Some(1));
        std::fs::write(saves.path(2).unwrap(), b"private edit").unwrap();
        let again = GameSaves::with_debug_root(&base, b"synthetic rom", &private).unwrap();
        assert_eq!(std::fs::read(again.path(2).unwrap()).unwrap(), b"private edit");
        assert_eq!(std::fs::read(&base).unwrap(), b"normal");
    }

    #[test]
    fn primary_backups_stay_local_while_numbered_backups_use_debug_root() {
        let dir = tempfile::tempdir().unwrap();
        let normal = dir.path().join("normal");
        std::fs::create_dir_all(&normal).unwrap();
        let base = normal.join("ffta.sav");
        std::fs::write(&base, vec![1; 65536]).unwrap();
        let private = dir.path().join("private/debug_saves");
        let namespace = crate::save_backups::Backups::debug_namespace(&private, b"synthetic rom");
        let saves = GameSaves::with_debug_root(&base, b"synthetic rom", &private).unwrap();

        saves.prepare_backups(&base).unwrap().capture_startup().unwrap();
        let local = normal.join("SaveBackups/ffta.sav");
        let copies: Vec<_> = std::fs::read_dir(&local).unwrap().map(|entry| entry.unwrap().path()).collect();
        assert_eq!(copies.len(), 1);
        assert_eq!(std::fs::read(&copies[0]).unwrap(), vec![1; 65536]);
        assert!(!namespace.join("ffta.sav").exists());
        assert_eq!(saves.current_backups(&base).choices(65536)[0].generation, Some(1));

        let numbered = saves.path(2).unwrap();
        std::fs::create_dir_all(numbered.parent().unwrap()).unwrap();
        std::fs::write(&numbered, vec![2; 65536]).unwrap();
        saves.prepare_backups(&numbered).unwrap().capture_startup().unwrap();
        assert!(namespace.join("ffta-slot-02.sav").is_dir());
        assert_eq!(saves.current_backups(&numbered).choices(65536)[0].generation, Some(1));
        assert_eq!(std::fs::read(&base).unwrap(), vec![1; 65536]);
        assert!(!namespace.join("ffta.sav").exists());
    }

    #[test]
    fn missing_primary_can_recover_old_private_backups_without_deleting_them() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        std::fs::write(&base, vec![7; 65536]).unwrap();
        let private = dir.path().join("private/debug_saves");
        let namespace = crate::save_backups::Backups::debug_namespace(&private, b"synthetic rom");
        let previous = crate::save_backups::Backups::at_namespace(&base, &namespace);
        previous.capture_startup().unwrap();
        std::fs::remove_file(&base).unwrap();

        let saves = GameSaves::with_debug_root(&base, b"synthetic rom", &private).unwrap();
        let recovered = saves.prepare_backups(&base).unwrap();
        assert!(!base.exists());
        assert_eq!(recovered.choices(65536)[0].generation, Some(1));
        assert_eq!(previous.choices(65536)[0].generation, Some(1));
        let local = dir.path().join("SaveBackups/ffta.sav");
        let copy = std::fs::read_dir(&local).unwrap().next().unwrap().unwrap().path();
        assert_eq!(std::fs::read(copy).unwrap(), vec![7; 65536]);
    }

    #[test]
    fn existing_primary_does_not_import_old_private_backups() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        let private = dir.path().join("private/debug_saves");
        let namespace = crate::save_backups::Backups::debug_namespace(&private, b"synthetic rom");
        std::fs::write(&base, vec![3; 65536]).unwrap();
        let previous = crate::save_backups::Backups::at_namespace(&base, &namespace);
        previous.capture_startup().unwrap();
        std::fs::write(&base, vec![4; 65536]).unwrap();

        let saves = GameSaves::with_debug_root(&base, b"synthetic rom", &private).unwrap();
        let local = saves.prepare_backups(&base).unwrap();
        assert!(!local.has_copies());
        local.capture_startup().unwrap();
        let local_dir = dir.path().join("SaveBackups/ffta.sav");
        let copies: Vec<_> = std::fs::read_dir(local_dir).unwrap().map(|entry| entry.unwrap().path()).collect();
        assert_eq!(copies.len(), 1);
        assert_eq!(std::fs::read(&copies[0]).unwrap(), vec![4; 65536]);
        assert_eq!(previous.choices(65536)[0].generation, Some(1));
    }

    #[test]
    fn existing_local_primary_backups_are_not_merged_with_old_private_history() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        let private = dir.path().join("private/debug_saves");
        let namespace = crate::save_backups::Backups::debug_namespace(&private, b"synthetic rom");
        std::fs::write(&base, vec![3; 65536]).unwrap();
        let previous = crate::save_backups::Backups::at_namespace(&base, &namespace);
        previous.capture_startup().unwrap();
        std::fs::write(&base, vec![4; 65536]).unwrap();
        crate::save_backups::Backups::new(&base).capture_startup().unwrap();
        std::fs::remove_file(&base).unwrap();

        let saves = GameSaves::with_debug_root(&base, b"synthetic rom", &private).unwrap();
        let local = saves.prepare_backups(&base).unwrap();
        assert_eq!(local.choices(65536)[0].generation, Some(1));
        let local_dir = dir.path().join("SaveBackups/ffta.sav");
        let copies: Vec<_> = std::fs::read_dir(local_dir).unwrap().map(|entry| entry.unwrap().path()).collect();
        assert_eq!(copies.len(), 1);
        assert_eq!(std::fs::read(&copies[0]).unwrap(), vec![4; 65536]);
        assert_eq!(previous.choices(65536)[0].generation, Some(1));
    }

    #[test]
    fn numbered_paths_reopen_without_nesting_and_move_with_the_save_directory() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("my progress.sav");
        let saves = GameSaves::new(&base);
        assert_eq!(saves.path(1).unwrap(), base);
        assert!(saves.path(0).is_err());
        assert!(saves.path(100).is_err());
        for slot in 2..=99 {
            let path = saves.path(slot).unwrap();
            assert_eq!(
                path.file_name().unwrap(),
                format!("my progress-slot-{slot:02}.sav").as_str()
            );
            let reopened = GameSaves::new(&path);
            assert_eq!(reopened.current, slot);
            assert_eq!(reopened.path(1).unwrap(), base);
            assert_eq!(reopened.path(99).unwrap(), saves.path(99).unwrap());
        }
        let moved = GameSaves::new(&dir.path().join("moved/my progress-slot-99.sav"));
        assert_eq!(
            moved.path(2).unwrap(),
            dir.path().join("moved/my progress-slot-02.sav")
        );
        let dots = GameSaves::new(&dir.path().join("my.progress-slot-09.SAV"));
        assert_eq!(dots.path(1).unwrap(), dir.path().join("my.progress.SAV"));
        assert_eq!(
            dots.path(99).unwrap(),
            dir.path().join("my.progress-slot-99.SAV")
        );
    }

    #[test]
    fn switch_flushes_only_old_save_and_cleanly_boots_selected_or_erased_memory() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        let mut saves = GameSaves::new(&base);
        let mut m = machine();
        m.bus.load_save_data(&vec![1; 65536]);
        let boot = m.save_state().unwrap(); // Contains old progress: must not leak into an empty slot.
        m.bus.load_save_data(&vec![2; 65536]);
        m.cpu.regs[4] = 123;
        let target = saves.path(99).unwrap();
        std::fs::write(&target, vec![9; 65536]).unwrap();
        assert_eq!(saves.switch(&mut m, &boot, 99).unwrap(), target);
        assert_eq!(m.cpu.regs[4], 0);
        assert_eq!(m.bus.save_data().unwrap(), vec![9; 65536]);
        assert_eq!(std::fs::read(&base).unwrap(), vec![2; 65536]);
        assert_eq!(std::fs::read(&target).unwrap(), vec![9; 65536]);
        assert!(super::super::save_backups::Backups::new(&target).has_copies());
        saves.switch(&mut m, &boot, 2).unwrap();
        assert_eq!(m.bus.save_data().unwrap(), vec![0xff; 65536]);
        assert!(!saves.path(2).unwrap().exists());
        saves.switch(&mut m, &boot, 1).unwrap();
        assert_eq!(
            std::fs::read(saves.path(2).unwrap()).unwrap(),
            vec![0xff; 65536]
        );
        assert_eq!(m.bus.save_data().unwrap(), vec![2; 65536]);
    }

    #[test]
    fn disabling_automatic_backups_keeps_save_switch_and_overwrite_working() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        let mut saves = GameSaves::new(&base);
        let mut m = machine();
        let boot = m.save_state().unwrap();
        m.bus.load_save_data(&vec![2; 65536]);
        let target = saves.path(2).unwrap();
        std::fs::write(&target, vec![9; 65536]).unwrap();
        saves.set_automatic_backups(false);
        saves.switch(&mut m, &boot, 2).unwrap();
        assert_eq!(m.bus.save_data().unwrap(), vec![9; 65536]);
        assert!(!super::super::save_backups::Backups::new(&target).has_copies());
        assert_eq!(std::fs::read(&base).unwrap(), vec![2; 65536]);
        assert!(saves.copy_current(&m, 1, false).is_err());
        saves.copy_current(&m, 1, true).unwrap();
        assert_eq!(std::fs::read(&base).unwrap(), vec![9; 65536]);
        assert!(!super::super::save_backups::Backups::new(&base).has_copies());
        saves.set_automatic_backups(true);
        saves.switch(&mut m, &boot, 1).unwrap();
        assert!(super::super::save_backups::Backups::new(&base).has_copies());
    }

    #[test]
    fn failed_switch_keeps_machine_current_slot_and_files_and_copy_requires_confirmation() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        let mut saves = GameSaves::new(&base);
        let mut m = machine();
        let boot = m.save_state().unwrap();
        m.bus.load_save_data(&vec![7; 65536]);
        let before = m.save_state().unwrap();
        let target = saves.path(99).unwrap();
        std::fs::write(&target, [1, 2, 3]).unwrap();
        let choices = saves.choices(65536);
        assert!(choices[0].current);
        assert!(choices[1].available && !choices[1].occupied);
        assert!(!choices[98].available && choices[98].occupied);
        assert!(saves.switch(&mut m, &boot, 99).is_err());
        assert_eq!(m.save_state().unwrap(), before);
        assert_eq!(saves.current, 1);
        assert!(!base.exists());
        assert_eq!(std::fs::read(&target).unwrap(), [1, 2, 3]);
        std::fs::write(&target, vec![9; 65536]).unwrap();
        assert!(saves.switch(&mut m, b"bad boot", 99).is_err());
        // A failed source write must also leave the live machine alone.
        std::fs::create_dir(&base).unwrap();
        assert!(saves.switch(&mut m, &boot, 99).is_err());
        assert_eq!(m.save_state().unwrap(), before);
        assert_eq!(saves.current, 1);
        assert_eq!(std::fs::read(&target).unwrap(), vec![9; 65536]);
        assert!(saves.copy_current(&m, 99, false).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), vec![9; 65536]);
        saves.copy_current(&m, 99, true).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), vec![7; 65536]);
        assert_eq!(m.save_state().unwrap(), before);
        assert_eq!(saves.current, 1);
        saves.copy_current(&m, 2, false).unwrap();
        assert_eq!(
            std::fs::read(saves.path(2).unwrap()).unwrap(),
            vec![7; 65536]
        );
    }

    #[test]
    fn owned_switch_flushes_source_and_loads_target_with_its_backup() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        let mut saves = GameSaves::new(&base);
        let target = saves.path(2).unwrap();
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let first = vec![1; 65536];
        let second = vec![2; 65536];
        for (path, bytes) in [(&base, &first), (&target, &second)] {
            let ledger = crate::save_mod_owners::Locked::open(path).unwrap();
            ledger.write(None, bytes, active, false).unwrap();
        }
        let mut session = crate::save_mod_owners::Session::begin(&base, Some(&first), active, false).unwrap();
        let mut m = machine();
        let boot = m.save_state().unwrap();
        m.bus.load_save_data(&vec![9; 65536]);
        assert!(saves.switch(&mut m, &boot, 2).unwrap_err().contains("ownership-aware"));
        assert_eq!(saves.switch_owned(&mut m, &boot, 2, &mut session).unwrap(), target);
        assert_eq!(std::fs::read(&base).unwrap(), vec![9; 65536]);
        assert_eq!(m.bus.save_data().unwrap(), second);
        assert_eq!(saves.current, 2);
        assert_eq!(session.path(), target);
        assert_eq!(session.expected(), Some(&vec![2; 65536][..]));
        assert!(saves.prepare_backups(&target).unwrap().has_copies());
        session.write(&vec![3; 65536]).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), vec![3; 65536]);
    }

    #[test]
    fn owned_switch_refuses_incompatible_target_without_flushing_source() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        let mut saves = GameSaves::new(&base);
        let target = saves.path(2).unwrap();
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let first = vec![1; 65536];
        let second = vec![2; 65536];
        crate::save_mod_owners::Locked::open(&base).unwrap().write(None, &first, active, false).unwrap();
        let other = BTreeMap::from([(95, gba_core::asset_pack::CharacterOwner { mod_id: "other".into(), key: "first".into() })]);
        crate::save_mod_owners::Locked::open(&target).unwrap().write(None, &second, selected(&items, &other), false).unwrap();
        let mut session = crate::save_mod_owners::Session::begin(&base, Some(&first), active, false).unwrap();
        let mut m = machine();
        let boot = m.save_state().unwrap();
        m.bus.load_save_data(&vec![9; 65536]);
        let before = m.save_state().unwrap();
        assert!(saves.switch_owned(&mut m, &boot, 2, &mut session).unwrap_err().contains("belongs"));
        assert_eq!(m.save_state().unwrap(), before);
        assert_eq!(saves.current, 1);
        assert_eq!(std::fs::read(&base).unwrap(), first);
        assert_eq!(std::fs::read(&target).unwrap(), second);
    }

    #[test]
    fn owned_copy_preserves_live_bytes_source_and_overwrite_confirmation() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        let saves = GameSaves::new(&base);
        let target = saves.path(2).unwrap();
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let first = vec![1; 65536];
        let second = vec![2; 65536];
        for (path, bytes) in [(&base, &first), (&target, &second)] {
            crate::save_mod_owners::Locked::open(path).unwrap().write(None, bytes, active, false).unwrap();
        }
        let session = crate::save_mod_owners::Session::begin(&base, Some(&first), active, false).unwrap();
        let mut m = machine();
        m.bus.load_save_data(&vec![9; 65536]);
        assert!(saves.copy_current(&m, 2, true).unwrap_err().contains("ownership-aware"));
        assert!(saves.copy_current_owned(&m, 2, false, &session).unwrap_err().contains("Confirm"));
        assert!(!saves.prepare_backups(&target).unwrap().has_copies());
        saves.copy_current_owned(&m, 2, true, &session).unwrap();
        assert_eq!(std::fs::read(&base).unwrap(), first);
        assert_eq!(std::fs::read(&target).unwrap(), vec![9; 65536]);
        assert!(saves.prepare_backups(&target).unwrap().has_copies());
        let destination = crate::save_mod_owners::Locked::open(&target).unwrap();
        let ownership = destination.inspect().unwrap().1.unwrap();
        assert_eq!(ownership.items, crate::save_item_owners::Ownership::Known(items));
        assert_eq!(ownership.characters, crate::save_character_owners::Ownership::Known(characters));
    }

    #[cfg(unix)]
    #[test]
    fn owned_slots_refuse_a_symlink_to_the_current_save() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("ffta.sav");
        let mut saves = GameSaves::new(&base);
        let target = saves.path(2).unwrap();
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let original = vec![1; 65536];
        crate::save_mod_owners::Locked::open(&base).unwrap().write(None, &original, active, false).unwrap();
        std::os::unix::fs::symlink(&base, &target).unwrap();
        let mut session = crate::save_mod_owners::Session::begin(&base, Some(&original), active, false).unwrap();
        let mut m = machine();
        let boot = m.save_state().unwrap();
        assert!(saves.switch_owned(&mut m, &boot, 2, &mut session).unwrap_err().contains("same save"));
        assert!(saves.copy_current_owned(&m, 2, true, &session).unwrap_err().contains("same save"));
        assert_eq!(std::fs::read(&base).unwrap(), original);
        assert!(!saves.prepare_backups(&target).unwrap().has_copies());
    }
}

#[cfg(test)]
mod title_tests {
    use super::*;

    #[test]
    fn titles_are_portable_and_never_change_saves_or_backups() {
        let parent = tempfile::tempdir().unwrap();
        let folder = parent.path().join("portable");
        std::fs::create_dir(&folder).unwrap();
        let base = folder.join("my.progress.sav");
        let saves = GameSaves::new(&base);
        let slot99 = saves.path(99).unwrap();
        std::fs::write(&base, b"base save").unwrap();
        std::fs::write(&slot99, b"slot save").unwrap();
        let backups = folder.join("SaveBackups/my.progress.sav");
        std::fs::create_dir_all(&backups).unwrap();
        std::fs::write(backups.join("backup"), b"backup bytes").unwrap();
        assert_eq!(saves.title(1).unwrap(), None);
        assert!(!folder.join("SaveTitles").exists());
        saves.rename_title(1, "  Étoile 🐺  ").unwrap();
        saves.rename_title(99, "Before battle").unwrap();
        assert_eq!(saves.title(1).unwrap().as_deref(), Some("Étoile 🐺"));
        assert_eq!(saves.title(99).unwrap().as_deref(), Some("Before battle"));
        assert_eq!(std::fs::read(&base).unwrap(), b"base save");
        assert_eq!(std::fs::read(&slot99).unwrap(), b"slot save");
        assert_eq!(std::fs::read(backups.join("backup")).unwrap(), b"backup bytes");
        let moved = parent.path().join("moved");
        std::fs::rename(folder, &moved).unwrap();
        let reopened = GameSaves::new(&moved.join("my.progress-slot-99.sav"));
        assert_eq!(reopened.title(1).unwrap().as_deref(), Some("Étoile 🐺"));
        assert_eq!(reopened.title(99).unwrap().as_deref(), Some("Before battle"));
        reopened.rename_title(99, " ").unwrap();
        assert_eq!(reopened.title(99).unwrap(), None);
        assert_eq!(reopened.title(1).unwrap().as_deref(), Some("Étoile 🐺"));
    }

    #[test]
    fn corrupt_metadata_and_invalid_titles_fail_without_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let saves = GameSaves::new(&dir.path().join("ffta.sav"));
        assert!(saves.rename_title(0, "x").is_err());
        assert!(saves.rename_title(100, "x").is_err());
        assert!(saves.rename_title(1, &"x".repeat(81)).is_err());
        assert!(saves.rename_title(1, "line\nbreak").is_err());
        assert!(!dir.path().join("SaveTitles").exists());
        saves.rename_title(1, &"é".repeat(80)).unwrap();
        let path = dir.path().join("SaveTitles/ffta.sav.json");
        for bad in ["{broken", "{\"schema\":2,\"titles\":{}}", "{\"schema\":1,\"titles\":{\"0\":\"bad\"}}"] {
            std::fs::write(&path, bad).unwrap();
            assert!(saves.title(1).is_err());
            assert!(saves.rename_title(2, "new").is_err());
            assert_eq!(std::fs::read_to_string(&path).unwrap(), bad);
        }
    }

    #[test]
    fn distinct_filenames_debug_roots_and_concurrent_writers_are_isolated() {
        let dir = tempfile::tempdir().unwrap();
        let a = GameSaves::new(&dir.path().join("ffta.sav"));
        let b = GameSaves::new(&dir.path().join("ffta.backup.sav"));
        a.rename_title(1, "First").unwrap();
        b.rename_title(1, "Second").unwrap();
        assert_eq!(a.title(1).unwrap().as_deref(), Some("First"));
        assert_eq!(b.title(1).unwrap().as_deref(), Some("Second"));
        let private = dir.path().join("private");
        let mut debug = GameSaves::new(&dir.path().join("ffta.sav"));
        debug.debug_directory = Some(private.clone());
        debug.rename_title(1, "Private").unwrap();
        assert_eq!(a.title(1).unwrap().as_deref(), Some("First"));
        assert_eq!(debug.title(1).unwrap().as_deref(), Some("Private"));
        let lock = std::fs::OpenOptions::new().read(true).write(true)
            .open(private.join("SaveTitles/ffta.sav.lock")).unwrap();
        lock.try_lock().unwrap();
        assert!(debug.rename_title(2, "Busy").is_err());
        assert_eq!(debug.title(1).unwrap().as_deref(), Some("Private"));
    }
}
