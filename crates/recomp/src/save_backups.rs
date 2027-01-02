//! Two automatic startup copies of the selected cartridge save, kept as raw .sav files.
use crate::save_mod_owners::{self, Active, Locked, Session};
use gba_core::{Machine, rom_data::{
    clan_fifty_save::{CARTRIDGE_BYTES, PAGED_CARTRIDGE_BYTES},
    clan_save_assets::{NEXT_CLAN_CAPACITY, cartridge_size_matches, validate_cartridge_layout},
}};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};
const MAX_BYTES: usize = 128 * 1024;

pub struct Backups {
    source: PathBuf,
    directory: PathBuf,
}
struct Entry {
    generation: u64,
    digest: String,
    path: PathBuf,
    owned: bool,
}
pub struct Choice {
    pub generation: Option<u64>,
    pub status: String,
}

fn backup_name(name: &str) -> Option<(u64, &str, bool)> {
    let (stem, owned) = if let Some(stem) = name.strip_prefix("backup-") {
        (stem, false)
    } else {
        (name.strip_prefix("owned-")?, true)
    };
    let (number, digest) = stem.strip_suffix(".sav")?.split_once('-')?;
    if number.len() != 20 || digest.len() != 64
        || !digest.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    Some((number.parse().ok()?, digest, owned))
}

pub(super) fn requires_owned(save: &Path) -> Result<bool, String> {
    let has_ownership = |path: &Path| -> Result<bool, String> {
        Ok(path.ancestors().skip(1).any(|p| p.file_name().is_some_and(|name| name == crate::mods::CHARACTER_SAVE_DIRECTORY))
            || save_mod_owners::has_record(path)?
            || save_mod_owners::sidecar_exists(path, ".character-owners.json")?)
    };
    if has_ownership(save)? { return Ok(true); }
    // Through a link the sidecars live next to the real save.
    match save.canonicalize() {
        Ok(target) => has_ownership(&target),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // A new save may be addressed through a link to its directory.
            let Some(name) = save.file_name() else { return Ok(false); };
            let parent = save.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
            match parent.canonicalize() {
                Ok(parent) => has_ownership(&parent.join(name)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
                Err(e) => Err(format!("Cannot resolve cartridge save directory: {e}")),
            }
        }
        Err(e) => Err(format!("Cannot resolve cartridge save path: {e}")),
    }
}

impl Backups {
    pub fn new(save: &Path) -> Self {
        let parent = save
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Self {
            source: save.to_owned(),
            directory: parent
                .join("SaveBackups")
                .join(save.file_name().unwrap_or_default()),
        }
    }

    pub fn debug_namespace(root: &Path, rom: &[u8]) -> PathBuf {
        root.join("runtime/SaveBackups").join(gba_core::ffta_rom::digest(rom))
    }

    /// Inspect a routed backup directory without creating or copying files.
    pub fn at_namespace(save: &Path, namespace: &Path) -> Self {
        Self { source: save.to_owned(), directory: namespace.join(save.file_name().unwrap_or_default()) }
    }

    /// Preserve old backup files and copy recognized entries without replacement.
    pub fn with_namespace(save: &Path, namespace: &Path) -> Result<Self, String> {
        let legacy = Self::new(save);
        let routed = Self::at_namespace(save, namespace);
        if legacy.directory != routed.directory {
            for entry in legacy.entries()? {
                Self::copy_entry(&entry, &routed.directory)?;
            }
        }
        Ok(routed)
    }

    /// Keep primary-save backups local. If the primary is missing and only
    /// backups from the earlier private routing exist, copy those back to the
    /// local backup directory without replacing or deleting either source.
    pub fn local_with_private_recovery(save: &Path, namespace: &Path) -> Result<Self, String> {
        let local = Self::new(save);
        let exists = save.try_exists().map_err(|e| format!("Cannot inspect cartridge save: {e}"))?;
        if !exists && local.entries()?.is_empty() {
            let previous = Self::at_namespace(save, namespace);
            for entry in previous.entries()? {
                Self::copy_entry(&entry, &local.directory)?;
            }
        }
        Ok(local)
    }

    fn copy_entry(entry: &Entry, directory: &Path) -> Result<(), String> {
        let target = directory.join(entry.path.file_name().ok_or("Backup filename is missing")?);
        if entry.owned && !save_mod_owners::has_record(&entry.path)? {
            return Err("Owned backup is missing its ownership record".into());
        }
        copy_save_file(&entry.path, &target, Some(&entry.digest))
    }

    fn entries(&self) -> Result<Vec<Entry>, String> {
        let items = match std::fs::read_dir(&self.directory) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.to_string()),
        };
        let mut entries = Vec::new();
        for item in items {
            let item = item.map_err(|e| e.to_string())?;
            if !item.file_type().map_err(|e| e.to_string())?.is_file() {
                continue;
            }
            let name = item.file_name();
            let Some(name) = name.to_str() else { continue };
            let Some((generation, digest, owned)) = backup_name(name) else { continue };
            entries.push(Entry {
                generation,
                digest: digest.to_string(),
                path: item.path(),
                owned,
            });
        }
        entries.sort_by(|a, b| b.generation.cmp(&a.generation).then(b.path.cmp(&a.path)));
        Ok(entries)
    }

    pub fn has_copies(&self) -> bool {
        self.entries().is_ok_and(|entries| !entries.is_empty())
    }

    /// Load the cartridge save even when automatic copies are disabled.
    pub fn load_startup(&self, automatic_backups: bool) -> Result<Option<Vec<u8>>, String> {
        if requires_owned(&self.source)? {
            return Err("This save has mod ownership; use an ownership-aware load".into());
        }
        if automatic_backups {
            return self.capture_startup();
        }
        match read(&self.source) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("Cannot read cartridge save: {e}")),
        }
    }

    /// Capture exactly the bytes that will be loaded at startup, before gameplay or autosave.
    pub fn capture_startup(&self) -> Result<Option<Vec<u8>>, String> {
        let Some(bytes) = self.load_startup(false)? else { return Ok(None) };
        self.capture_plain_bytes(&bytes)?;
        Ok(Some(bytes))
    }

    fn capture_plain_bytes(&self, bytes: &[u8]) -> Result<(), String> {
        let generation = self.next_generation()?;
        let digest = hash(bytes);
        std::fs::create_dir_all(&self.directory).map_err(|e| e.to_string())?;
        let path = self
            .directory
            .join(format!("backup-{generation:020}-{digest}.sav"));
        atomic_write(&path, bytes, false)?;
        // Publish the complete new copy first. Failed writes never delete old backups.
        for old in self.entries()?.into_iter().skip(2) {
            retire_save_copy(&old.path, old.owned)?;
        }
        Ok(())
    }

    /// Reserve a number above both complete backups and orphaned ownership
    /// records left by an interrupted owned backup publication.
    fn next_generation(&self) -> Result<u64, String> {
        let entries = match std::fs::read_dir(&self.directory) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(1),
            Err(e) => return Err(e.to_string()),
        };
        let mut last = 0u64;
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            if !entry.file_type().map_err(|e| e.to_string())?.is_file() { continue; }
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let base = [".mod-owners.json", ".item-owners.json", ".character-owners.json"]
                .into_iter().find_map(|suffix| name.strip_suffix(suffix)).unwrap_or(name);
            if let Some((generation, _, _)) = backup_name(base) { last = last.max(generation); }
        }
        last.checked_add(1).ok_or_else(|| "Backup sequence exhausted".into())
    }

    /// Validate the selected save before starting the game. Every subsequent
    /// write uses the same ownership maps and the validated file preimage.
    pub fn start_game(
        &self,
        automatic_backups: bool,
        save_size: Option<usize>,
        active: Active<'_>,
    ) -> Result<(Option<Vec<u8>>, Option<Session>), String> {
        if !active.has_characters() && !requires_owned(&self.source)? {
            let bytes = self.load_startup(false)?;
            if let Some(bytes) = &bytes {
                active.validate_layout(bytes)?;
                if automatic_backups {
                    self.capture_plain_bytes(bytes)?;
                }
            }
            return Ok((bytes, None));
        }
        let save_size = save_size.ok_or("This cartridge has no save memory for character mods")?;
        let data = self.read_owned(automatic_backups, Some(save_size), active, false)?;
        let session = Session::begin(&self.source, data.as_deref(), active, false)?;
        Ok((data, Some(session)))
    }

    pub fn load_startup_owned(
        &self,
        automatic_backups: bool,
        active: crate::save_mod_owners::Active<'_>,
        allow_unknown: bool,
    ) -> Result<Option<Vec<u8>>, String> {
        self.read_owned(automatic_backups, None, active, allow_unknown)
    }

    /// Seed a separate profile with the original bytes and their exact provenance.
    pub fn import_owned(&self, source: &Path, active: Active<'_>) -> Result<(), String> {
        let source = Locked::open(source)?;
        let (bytes, ownership) = source.inspect()?;
        let Some(bytes) = bytes else { return Ok(()); };
        active.validate_layout(&bytes)?;
        save_mod_owners::compatible(&ownership.ok_or("Save ownership is missing")?, active, false)?;
        Locked::open(&self.source)?.archive_from(&source, &bytes)
    }

    pub fn import_character_save(&self, source: &Path, active: Active<'_>, rom: &[u8]) -> Result<(), String> {
        if !active.has_characters() {
            return Err("Enable a mod that adds characters before importing a character profile save".into());
        }
        let owned = requires_owned(source)?;
        let has_item_record = save_mod_owners::sidecar_exists(source, ".item-owners.json")?;
        let source = Locked::open(source)?;
        let (bytes, ownership) = source.inspect()?;
        let bytes = bytes.ok_or("The source cartridge save does not exist")?;
        active.validate_layout(&bytes)?;
        let destination = Locked::open(&self.source)?;
        if destination.inspect()?.0.is_some() || !self.entries()?.is_empty() {
            return Err("The character profile slot already contains a save or backups. Choose an empty slot.".into());
        }
        if owned || has_item_record {
            save_mod_owners::compatible(&ownership.ok_or("Save ownership is missing")?, active, false)?;
            return destination.archive_from(&source, &bytes);
        }
        if active.paged_characters && active.clan_capacity == gba_core::rom_data::clan_save_assets::CLAN_CAPACITY {
            gba_core::verify_legacy_save_import(rom, &bytes, active.clan_capacity)?;
        } else {
            gba_core::verify_stock_save_import(rom, &bytes)?;
        }
        destination.write(None, &bytes, active, false)?;
        Ok(())
    }

    #[cfg(test)]
    pub fn capture_owned(&self, active: crate::save_mod_owners::Active<'_>, allow_unknown: bool) -> Result<Option<Vec<u8>>, String> {
        self.read_owned(true, None, active, allow_unknown)
    }

    fn read_owned(&self, automatic_backups: bool, save_size: Option<usize>, active: Active<'_>, allow_unknown: bool) -> Result<Option<Vec<u8>>, String> {
        let source = Locked::open(&self.source)?;
        let (bytes, ownership) = source.inspect()?;
        let Some(bytes) = bytes else { return Ok(None); };
        active.validate_layout(&bytes)?;
        let ownership = ownership.ok_or("Save ownership is missing")?;
        if save_size.is_some_and(|size| !cartridge_size_matches(size, bytes.len())) {
            return Err("Cartridge save has an incompatible size".into());
        }
        save_mod_owners::compatible(&ownership, active, allow_unknown)?;
        if !automatic_backups { return Ok(Some(bytes)); }
        std::fs::create_dir_all(&self.directory).map_err(|e| e.to_string())?;
        let generation = self.next_generation()?;
        let path = self.directory.join(format!("owned-{generation:020}-{}.sav", hash(&bytes)));
        Locked::open(&path)?.archive_from(&source, &bytes)?;
        // Publish the new copy before retiring old copies. Lock files remain
        // so future openers cannot accidentally lock a replacement inode.
        for old in self.entries()?.into_iter().skip(2) {
            retire_save_copy(&old.path, old.owned)?;
        }
        Ok(Some(bytes))
    }

    pub fn source(&self) -> &Path { &self.source }

    fn verified(&self, entry: &Entry, expected: usize) -> Result<Vec<u8>, String> {
        let bytes = read(&entry.path).map_err(|e| e.to_string())?;
        if !cartridge_size_matches(expected, bytes.len()) || hash(&bytes) != entry.digest {
            return Err("Backup is damaged or has an incompatible size".into());
        }
        if bytes.len() == PAGED_CARTRIDGE_BYTES {
            use gba_core::rom_data::clan_fifty_save::{FiftySave, FLASH_BYTES};
            FiftySave::decode(&bytes[FLASH_BYTES..])?;
        } else if matches!(expected, CARTRIDGE_BYTES | PAGED_CARTRIDGE_BYTES) {
            validate_cartridge_layout(&bytes, NEXT_CLAN_CAPACITY)?;
        }
        Ok(bytes)
    }

    pub fn choices(&self, expected: usize) -> [Choice; 2] {
        match self.entries() {
            Err(error) => std::array::from_fn(|_| Choice {
                generation: None,
                status: format!("Unavailable: {error}"),
            }),
            Ok(entries) => std::array::from_fn(|i| match entries.get(i) {
                None => Choice {
                    generation: None,
                    status: "Empty".into(),
                },
                Some(e) => match self.verified(e, expected) {
                    Ok(bytes) => {
                        let valid = if e.owned || requires_owned(&e.path).unwrap_or(true) {
                            crate::save_mod_owners::has_record(&e.path).unwrap_or(false)
                                && crate::save_mod_owners::Locked::open(&e.path).and_then(|ledger| ledger.inspect())
                                    .is_ok_and(|(saved, ownership)| saved.as_deref() == Some(bytes.as_slice()) && ownership.is_some())
                        } else { true };
                        if valid {
                            Choice { generation: Some(e.generation), status: "Ready".into() }
                        } else {
                            Choice { generation: None, status: "Damaged / incompatible".into() }
                        }
                    },
                    Err(_) => Choice {
                        generation: None,
                        status: "Damaged / incompatible".into(),
                    },
                },
            }),
        }
    }

    /// Prepare a clean boot before touching the current file or machine. Restore does not rotate copies.
    pub fn restore(
        &self,
        generation: u64,
        machine: &mut Machine,
        boot: &[u8],
    ) -> Result<(), String> {
        if requires_owned(&self.source)? {
            return Err("This save has mod ownership; use an ownership-aware restore".into());
        }
        let expected = machine
            .bus
            .save_data()
            .ok_or("This cartridge has no save memory")?
            .len();
        let entries = self.entries()?;
        let matches: Vec<_> = entries
            .iter()
            .take(2)
            .filter(|e| e.generation == generation)
            .collect();
        if matches.len() != 1 {
            return Err("The selected backup is no longer available".into());
        }
        if matches[0].owned || requires_owned(&matches[0].path)? {
            return Err("This backup has mod ownership; use an ownership-aware restore".into());
        }
        let bytes = self.verified(matches[0], expected)?;
        let fresh = prepare_boot(machine, boot, Some(&bytes))?;
        write_plain(&self.source, &bytes, true)?;
        *machine = fresh;
        Ok(())
    }

    /// Restore a backup and its identity maps together after preparing a boot.
    /// `expected` is the current save preimage last observed by the caller.
    pub fn restore_owned(
        &self,
        generation: u64,
        machine: &mut Machine,
        boot: &[u8],
        expected: Option<&[u8]>,
        active: crate::save_mod_owners::Active<'_>,
        allow_unknown: bool,
    ) -> Result<Vec<u8>, String> {
        let length = machine.bus.save_data().ok_or("This cartridge has no save memory")?.len();
        let entries = self.entries()?;
        let matches: Vec<_> = entries.iter().take(2).filter(|entry| entry.generation == generation).collect();
        if matches.len() != 1 { return Err("The selected backup is no longer available".into()); }
        if matches[0].owned && !save_mod_owners::has_record(&matches[0].path)? {
            return Err("Owned backup is missing its ownership record".into());
        }
        let bytes = self.verified(matches[0], length)?;
        let source = crate::save_mod_owners::Locked::open(&matches[0].path)?;
        if source.inspect()?.0.as_deref() != Some(bytes.as_slice()) { return Err("The backup changed. Select it again.".into()); }
        let destination = crate::save_mod_owners::Locked::open(&self.source)?;
        let fresh = prepare_boot(machine, boot, Some(&bytes))?;
        destination.copy_from_checked(&source, Some(&bytes), expected, active, allow_unknown)?;
        *machine = fresh;
        Ok(bytes)
    }
}

/// Copy a save into an empty location, keeping any recorded provenance.
pub fn copy_save_file(source: &Path, target: &Path, expected_digest: Option<&str>) -> Result<(), String> {
    match std::fs::symlink_metadata(source) {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("Cannot inspect the source save: {e}")),
    }
    if !requires_owned(source)? {
        if requires_owned(target)? {
            return Err("The copy destination has a save ownership record".into());
        }
        return crate::save_state::copy_legacy_file(source, target);
    }
    // Keep an existing target and its history, just like legacy routing.
    match std::fs::symlink_metadata(target) {
        Ok(metadata) if metadata.is_file() => return Ok(()),
        Ok(_) => return Err("Backup destination is not a regular file".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Cannot inspect backup destination: {e}")),
    }
    let source = Locked::open(source)?;
    let bytes = source.inspect()?.0.ok_or("The source save is missing")?;
    if expected_digest.is_some_and(|digest| digest != hash(&bytes)) {
        return Err("The source backup does not match its saved checksum".into());
    }
    std::fs::create_dir_all(target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")))
        .map_err(|e| e.to_string())?;
    Locked::open(target)?.archive_from(&source, &bytes)
}

/// Retire the copy and its records while keeping the lock inode in place.
pub fn retire_save_copy(path: &Path, owned: bool) -> Result<(), String> {
    if !owned && !requires_owned(path)? {
        return std::fs::remove_file(path).map_err(|e| format!("Cannot retire old backup: {e}"));
    }
    let _locked = Locked::open(path)?;
    std::fs::remove_file(path).map_err(|e| format!("Cannot retire old backup: {e}"))?;
    for suffix in [".mod-owners.json", ".item-owners.json", ".character-owners.json"] {
        let record = crate::save_item_owners::sibling(path, suffix);
        match std::fs::remove_file(record) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("Cannot retire old backup ownership: {e}")),
        }
    }
    Ok(())
}

pub fn write_plain(path: &Path, bytes: &[u8], replace: bool) -> Result<(), String> {
    let _lock = save_mod_owners::lock_save(path)?;
    if requires_owned(path)? {
        return Err("This save has mod ownership. Open it with its mod profile.".into());
    }
    atomic_write(path, bytes, replace)
}

/// Reboot with the current cartridge memory, matching a save-and-relaunch.
/// Validate the boot and publish the save before replacing the live machine.
/// This does not rotate startup backups or touch state-slot files.
pub fn restart(machine: &mut Machine, boot: &[u8], save: &Path) -> Result<(), String> {
    if requires_owned(save)? {
        return Err("This save has mod ownership; use an ownership-aware restart".into());
    }
    let bytes = machine.bus.save_data().map(<[u8]>::to_vec);
    let fresh = prepare_boot(machine, boot, bytes.as_deref())?;
    if let Some(bytes) = &bytes {
        write_plain(save, bytes, true)?;
    }
    *machine = fresh;
    Ok(())
}

pub(super) fn prepare_boot(machine: &Machine, boot: &[u8], save: Option<&[u8]>) -> Result<Machine, String> {
    let bios = machine.bus.real_bios.then_some(machine.bus.bios.as_slice());
    let mut fresh = super::make_machine(machine.bus.rom.clone(), bios);
    fresh.bus.set_rom_resources(machine.bus.rom_resources().cloned())?;
    fresh.bus.set_asset_pack(machine.bus.asset_pack().cloned())?;
    if machine.bus.caches_rom_reads() { fresh.bus.cache_rom_reads(); }
    fresh.load_state(boot)?;
    if let Some(bytes) = save { fresh.bus.load_cartridge_save(bytes)?; }
    Ok(fresh)
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Save exceeds 128 KiB",
        ));
    }
    Ok(bytes)
}
pub(super) fn atomic_write(path: &Path, bytes: &[u8], replace: bool) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    file.write_all(bytes).map_err(|e| e.to_string())?;
    file.as_file().sync_all().map_err(|e| e.to_string())?;
    if replace {
        file.persist(path)
    } else {
        file.persist_noclobber(path)
    }
    .map_err(|e| e.error.to_string())?;
    Ok(())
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
    fn stock_startup_refuses_an_expanded_cartridge_before_rotating_backups() {
        let folder = tempfile::tempdir().unwrap();
        let save = folder.path().join("renamed.sav");
        let backups = Backups::new(&save);
        let mut bytes = vec![0; 65536];
        bytes[0xffc0..0xffc8].copy_from_slice(b"FFTA27\r\n");
        std::fs::write(&save, &bytes).unwrap();
        let disabled = Active::from_pack(None);
        for automatic in [false, true] {
            let failure = backups.start_game(automatic, Some(65536), disabled).err().unwrap();
            assert!(failure.contains("27-member"));
            assert!(!backups.has_copies());
            assert_eq!(std::fs::read(&save).unwrap(), bytes);
        }
        let enabled = Active { clan_capacity: gba_core::rom_data::clan_save_assets::CLAN_CAPACITY, ..disabled };
        assert_eq!(backups.start_game(true, Some(65536), enabled).unwrap().0, Some(bytes));
        assert!(backups.has_copies());
    }

    #[test]
    fn routed_backups_keep_normal_save_and_copy_existing_backups() {
        let dir = tempfile::tempdir().unwrap();
        let normal = dir.path().join("normal");
        std::fs::create_dir_all(&normal).unwrap();
        let save = normal.join("ffta.sav");
        std::fs::write(&save, vec![1; 65536]).unwrap();
        let legacy = Backups::new(&save);
        legacy.capture_startup().unwrap();
        let root = dir.path().join("private/debug_saves");
        let namespace = Backups::debug_namespace(&root, b"synthetic");
        let routed = Backups::with_namespace(&save, &namespace).unwrap();
        assert!(legacy.has_copies());
        assert!(routed.has_copies());
        assert!(routed.directory.starts_with(&root));
        assert_eq!(std::fs::read(&save).unwrap(), vec![1; 65536]);
        std::fs::remove_file(&save).unwrap();
        assert!(Backups::at_namespace(&save, &namespace).has_copies());
    }

    #[test]
    fn disabled_automatic_backup_loads_save_and_preserves_existing_copies() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("progress.sav");
        let backups = Backups::new(&path);
        assert!(backups.load_startup(false).unwrap().is_none());
        std::fs::write(&path, vec![1; 65536]).unwrap();
        assert_eq!(backups.load_startup(false).unwrap().unwrap(), vec![1; 65536]);
        assert!(!backups.directory.exists());
        backups.load_startup(true).unwrap();
        let original = backups.entries().unwrap();
        assert_eq!(original.len(), 1);
        std::fs::write(&path, vec![2; 65536]).unwrap();
        assert_eq!(backups.load_startup(false).unwrap().unwrap(), vec![2; 65536]);
        assert_eq!(backups.entries().unwrap().len(), 1);
        assert_eq!(read(&original[0].path).unwrap(), vec![1; 65536]);
        std::fs::write(&path, vec![0; MAX_BYTES + 1]).unwrap();
        assert!(backups.load_startup(false).is_err());
        assert_eq!(backups.entries().unwrap().len(), 1);
    }

    #[test]
    fn startup_keeps_two_exact_raw_copies_and_never_changes_source() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("progress.sav");
        let backups = Backups::new(&path);
        assert!(backups.capture_startup().unwrap().is_none());
        assert!(!backups.directory.exists());
        for value in [1, 2, 3] {
            let bytes = vec![value; 65536];
            std::fs::write(&path, &bytes).unwrap();
            assert_eq!(backups.capture_startup().unwrap().unwrap(), bytes);
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
        }
        let entries = backups.entries().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(read(&entries[0].path).unwrap(), vec![3; 65536]);
        assert_eq!(read(&entries[1].path).unwrap(), vec![2; 65536]);
        assert_eq!(std::fs::read_dir(&backups.directory).unwrap().count(), 2);
        let other = Backups::new(&dir.path().join("other.sav"));
        assert_ne!(backups.directory, other.directory);
    }

    #[test]
    fn restart_preserves_current_cartridge_memory_and_existing_backups() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sav");
        let backups = Backups::new(&path);
        let mut m = machine();
        m.bus.load_save_data(&vec![1;65536]);
        let boot = m.save_state().unwrap();
        std::fs::write(&path,vec![1;65536]).unwrap();
        backups.capture_startup().unwrap();
        let copies: Vec<_> = backups.entries().unwrap().into_iter().map(|e| (e.path.clone(),read(&e.path).unwrap())).collect();
        m.cpu.regs[4] = 99;
        m.bus.ewram[10] = 7;
        m.bus.load_save_data(&vec![9;65536]);
        m.bus.tick(12345);
        restart(&mut m,&boot,&path).unwrap();
        assert_eq!(m.cpu.regs[4],0);
        assert_eq!(m.bus.ewram[10],0);
        assert_eq!(m.bus.clock,0);
        assert_eq!(m.bus.save_data().unwrap(),vec![9;65536]);
        assert_eq!(std::fs::read(&path).unwrap(),vec![9;65536]);
        assert_eq!(backups.entries().unwrap().len(),copies.len());
        for (p,bytes) in copies { assert_eq!(read(&p).unwrap(),bytes); }
    }

    #[test]
    #[ignore = "requires FFTA_STATE_TEST_ROM and an existing FFTA_STATE_TEST_DATASET with OBJ/BG/palettes"]
    fn restart_and_backup_retain_loaded_resources_after_files_disappear() {
        use std::sync::Arc;
        let dir = tempfile::tempdir().unwrap();
        let dataset = dir.path().join("resources");
        std::fs::create_dir(&dataset).unwrap();
        let source = std::path::PathBuf::from(std::env::var_os("FFTA_STATE_TEST_DATASET").unwrap());
        for name in ["manifest.toml", "obj-dimensions.toml", "bg-descriptors.json", "bg-base-palettes.json", "bg-alternate-palettes.json", "bg-packet-programs.json"] {
            std::fs::copy(source.join(name), dataset.join(name)).unwrap();
        }
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let mut m = super::super::make_machine(rom, None);
        let boot = m.save_state().unwrap();
        super::super::rom_data::attach_from_directory(&mut m, &dataset).unwrap();
        let resources = m.bus.rom_resources().unwrap().clone();
        assert!(resources.background_file_sha256().is_some());
        assert!(resources.palette_file_sha256().is_some());
        let counts = (resources.stats(), resources.background_stats(), resources.palette_stats());
        std::fs::remove_dir_all(&dataset).unwrap();
        let path = dir.path().join("test.sav");
        let length = m.bus.save_data().unwrap().len();
        std::fs::write(&path, vec![7; length]).unwrap();
        let backups = Backups::new(&path);
        backups.capture_startup().unwrap();
        let generation = backups.choices(length)[0].generation.unwrap();
        m.cpu.regs[4] = 99;
        m.bus.load_save_data(&vec![9; length]);
        restart(&mut m, &boot, &path).unwrap();
        assert_eq!(m.cpu.regs[4], 0);
        assert_eq!(m.bus.save_data().unwrap(), vec![9; length]);
        assert_eq!(std::fs::read(&path).unwrap(), vec![9; length]);
        assert!(Arc::ptr_eq(m.bus.rom_resources().unwrap(), &resources));
        assert_eq!((resources.stats(), resources.background_stats(), resources.palette_stats()), counts);
        backups.restore(generation, &mut m, &boot).unwrap();
        assert_eq!(m.bus.save_data().unwrap(), vec![7; length]);
        assert!(Arc::ptr_eq(m.bus.rom_resources().unwrap(), &resources));
        assert_eq!((resources.stats(), resources.background_stats(), resources.palette_stats()), counts);
    }

    #[test]
    fn restart_failure_leaves_the_live_machine_and_save_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sav");
        let mut m = machine();
        let boot = m.save_state().unwrap();
        m.cpu.regs[4] = 99;
        m.bus.load_save_data(&vec![9;65536]);
        let before = m.save_state().unwrap();
        std::fs::write(&path,vec![3;65536]).unwrap();
        assert!(restart(&mut m,b"bad boot",&path).is_err());
        assert_eq!(m.save_state().unwrap(),before);
        assert_eq!(std::fs::read(&path).unwrap(),vec![3;65536]);
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(restart(&mut m,&boot,&path).is_err());
        assert!(path.is_dir());
        assert_eq!(m.save_state().unwrap(),before);
    }

    #[test]
    fn restore_reboots_machine_and_survives_autosave_without_rotating_copies() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sav");
        let backups = Backups::new(&path);
        let mut m = machine();
        let boot = m.save_state().unwrap();
        for value in [1, 2] {
            std::fs::write(&path, vec![value; 65536]).unwrap();
            backups.capture_startup().unwrap();
        }
        let choices = backups.choices(65536);
        let older = choices[1].generation.unwrap();
        m.cpu.regs[4] = 999;
        m.bus.ewram[10] = 99;
        m.bus.tick(12345);
        m.bus.load_save_data(&vec![9; 65536]);
        backups.restore(older, &mut m, &boot).unwrap();
        assert_eq!(m.cpu.regs[4], 0);
        assert_eq!(m.bus.ewram[10], 0);
        assert_eq!(m.bus.clock, 0);
        assert_eq!(m.bus.save_data().unwrap(), vec![1; 65536]);
        assert_eq!(std::fs::read(&path).unwrap(), vec![1; 65536]);
        super::super::write_sav(path.to_str().unwrap(), m.bus.save_data().unwrap()).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), vec![1; 65536]);
        assert_eq!(backups.choices(65536)[1].generation, Some(older));
        assert_eq!(backups.entries().unwrap().len(), 2);
    }

    #[test]
    fn bad_or_missing_backup_and_boot_leave_file_and_machine_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sav");
        let backups = Backups::new(&path);
        let mut m = machine();
        let boot = m.save_state().unwrap();
        let original = m.save_state().unwrap();
        std::fs::write(&path, vec![7; 65536]).unwrap();
        backups.capture_startup().unwrap();
        let entry = backups.entries().unwrap().remove(0);
        let valid = read(&entry.path).unwrap();
        std::fs::write(&entry.path, vec![8; 65536]).unwrap();
        assert!(backups.choices(65536)[0].generation.is_none());
        assert!(backups.restore(entry.generation, &mut m, &boot).is_err());
        assert_eq!(m.save_state().unwrap(), original);
        assert_eq!(std::fs::read(&path).unwrap(), valid);
        std::fs::write(&entry.path, &valid).unwrap();
        assert!(backups
            .restore(entry.generation, &mut m, b"bad boot")
            .is_err());
        assert_eq!(m.save_state().unwrap(), original);
        assert_eq!(std::fs::read(&path).unwrap(), valid);
        std::fs::remove_file(&entry.path).unwrap();
        assert!(backups.restore(entry.generation, &mut m, &boot).is_err());
        assert_eq!(m.save_state().unwrap(), original);
    }

    #[test]
    fn restore_handles_missing_primary_and_failed_publish_without_mutating_machine() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sav");
        let backups = Backups::new(&path);
        let mut m = machine();
        let boot = m.save_state().unwrap();
        std::fs::write(&path, vec![7; 65536]).unwrap();
        backups.capture_startup().unwrap();
        let id = backups.choices(65536)[0].generation.unwrap();
        m.cpu.regs[4] = 99;
        let current = m.save_state().unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap(); // Existing directory blocks atomic publication.
        assert!(backups.restore(id, &mut m, &boot).is_err());
        assert!(path.is_dir());
        assert_eq!(m.save_state().unwrap(), current);
        assert_eq!(backups.entries().unwrap().len(), 1);
        std::fs::remove_dir(&path).unwrap(); // Primary save is now missing.
        backups.restore(id, &mut m, &boot).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), vec![7; 65536]);
        assert_eq!(m.cpu.regs[4], 0);
        assert_eq!(m.bus.save_data().unwrap(), vec![7; 65536]);
    }

    #[test]
    fn failed_capture_does_not_prune_existing_copies_or_unrelated_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sav");
        let backups = Backups::new(&path);
        for value in [1, 2] {
            std::fs::write(&path, vec![value; 65536]).unwrap();
            backups.capture_startup().unwrap();
        }
        let names: Vec<_> = backups
            .entries()
            .unwrap()
            .into_iter()
            .map(|e| e.path)
            .collect();
        let unrelated = backups.directory.join("personal.sav");
        std::fs::write(&unrelated, b"keep").unwrap();
        std::fs::write(&path, vec![0; MAX_BYTES + 1]).unwrap();
        assert!(backups.capture_startup().is_err());
        assert!(names.iter().all(|p| p.exists()));
        assert_eq!(std::fs::read(unrelated).unwrap(), b"keep");
    }

    #[test]
    fn owned_backup_and_restore_preserve_both_identity_maps() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let backups = Backups::new(&path);
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let one = vec![1; 65536];
        let two = vec![2; 65536];
        {
            let save = crate::save_mod_owners::Locked::open(&path).unwrap();
            save.write(None, &one, active, false).unwrap();
        }
        assert_eq!(backups.load_startup_owned(true, active, false).unwrap(), Some(one.clone()));
        let older = backups.entries().unwrap().remove(0);
        assert!(older.owned);
        let backup = crate::save_mod_owners::Locked::open(&older.path).unwrap();
        let ownership = backup.inspect().unwrap().1.unwrap();
        assert_eq!(ownership.items, crate::save_item_owners::Ownership::Known(items.clone()));
        assert_eq!(ownership.characters, crate::save_character_owners::Ownership::Known(characters.clone()));
        drop(backup);
        {
            let save = crate::save_mod_owners::Locked::open(&path).unwrap();
            save.write(Some(&one), &two, active, false).unwrap();
        }
        backups.capture_owned(active, false).unwrap();
        let mut m = machine();
        let boot = m.save_state().unwrap();
        m.bus.load_save_data(&vec![9; 65536]);
        m.cpu.regs[4] = 99;
        assert!(backups.load_startup(false).unwrap_err().contains("ownership-aware"));
        assert!(backups.capture_startup().unwrap_err().contains("ownership-aware"));
        assert!(backups.restore(older.generation, &mut m, &boot).unwrap_err().contains("ownership-aware"));
        assert!(restart(&mut m, &boot, &path).unwrap_err().contains("ownership-aware"));
        assert_eq!(backups.restore_owned(older.generation, &mut m, &boot, Some(&two), active, false).unwrap(), one);
        assert_eq!(m.cpu.regs[4], 0);
        assert_eq!(m.bus.save_data().unwrap(), vec![1; 65536]);
        let save = crate::save_mod_owners::Locked::open(&path).unwrap();
        assert_eq!(save.inspect().unwrap().1, Some(ownership));
    }

    #[test]
    fn owned_backup_refuses_conflicts_unknown_history_and_stale_restore() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let backups = Backups::new(&path);
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let one = vec![1; 65536];
        std::fs::write(&path, &one).unwrap();
        assert!(backups.capture_owned(active, false).unwrap_err().contains("unknown"));
        assert!(backups.entries().unwrap().is_empty());
        backups.capture_owned(active, true).unwrap();
        let generation = backups.entries().unwrap()[0].generation;
        let mut m = machine();
        let boot = m.save_state().unwrap();
        let before = m.save_state().unwrap();
        assert!(backups.restore_owned(generation, &mut m, &boot, Some(&one), active, false).unwrap_err().contains("unknown"));
        assert_eq!(m.save_state().unwrap(), before);
        assert_eq!(std::fs::read(&path).unwrap(), one);
        assert!(backups.restore_owned(generation, &mut m, &boot, Some(&vec![3; 65536]), active, true).unwrap_err().contains("changed"));
        assert_eq!(m.save_state().unwrap(), before);
        assert_eq!(std::fs::read(&path).unwrap(), one);
        // Backing up unrecorded bytes keeps unknown provenance. Write once
        // under the selected mods so the next backup has a real reservation.
        let two = vec![2; 65536];
        Locked::open(&path).unwrap().write(Some(&one), &two, active, true).unwrap();
        backups.capture_owned(active, true).unwrap();
        let generation = backups.entries().unwrap()[0].generation;
        let wrong = BTreeMap::from([(95, gba_core::asset_pack::CharacterOwner { mod_id: "other".into(), key: "first".into() })]);
        assert!(backups.restore_owned(generation, &mut m, &boot, Some(&two), selected(&items, &wrong), true).unwrap_err().contains("belongs"));
        assert_eq!(m.save_state().unwrap(), before);
    }

    #[test]
    fn owned_backup_retention_keeps_metadata_and_skips_orphan_generations() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let backups = Backups::new(&path);
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let mut previous = vec![1; 65536];
        {
            let save = crate::save_mod_owners::Locked::open(&path).unwrap();
            save.write(None, &previous, active, false).unwrap();
        }
        backups.capture_owned(active, false).unwrap();
        let old = backups.entries().unwrap().remove(0);
        for value in [2, 3] {
            let next = vec![value; 65536];
            let save = crate::save_mod_owners::Locked::open(&path).unwrap();
            save.write(Some(&previous), &next, active, false).unwrap();
            drop(save);
            backups.capture_owned(active, false).unwrap();
            previous = next;
        }
        assert_eq!(backups.entries().unwrap().len(), 2);
        assert!(!old.path.exists());
        assert!(!crate::save_mod_owners::has_record(&old.path).unwrap());
        for entry in backups.entries().unwrap() {
            let copy = crate::save_mod_owners::Locked::open(&entry.path).unwrap();
            assert!(copy.inspect().unwrap().1.is_some());
        }
        let orphan = backups.directory.join(format!("owned-{:020}-{}.sav.mod-owners.json", 100, "a".repeat(64)));
        std::fs::write(&orphan, b"interrupted").unwrap();
        backups.capture_owned(active, false).unwrap();
        assert_eq!(backups.entries().unwrap()[0].generation, 101);
        assert_eq!(std::fs::read(orphan).unwrap(), b"interrupted");
    }

    #[test]
    fn owned_backup_routing_copies_metadata_without_replacing_existing_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let original = Backups::new(&path);
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        {
            let save = crate::save_mod_owners::Locked::open(&path).unwrap();
            save.write(None, &vec![7; 65536], active, false).unwrap();
        }
        original.capture_owned(active, false).unwrap();
        let entry = original.entries().unwrap().remove(0);
        let namespace = dir.path().join("routed");
        let routed = Backups::with_namespace(&path, &namespace).unwrap();
        let copied = routed.entries().unwrap().remove(0);
        assert_eq!(read(&copied.path).unwrap(), read(&entry.path).unwrap());
        let saved = crate::save_mod_owners::Locked::open(&copied.path).unwrap();
        assert!(saved.inspect().unwrap().1.is_some());
        drop(saved);
        let occupied = dir.path().join("occupied");
        let target = Backups::at_namespace(&path, &occupied);
        std::fs::create_dir_all(&target.directory).unwrap();
        let target_file = target.directory.join(entry.path.file_name().unwrap());
        std::fs::write(&target_file, b"keep").unwrap();
        Backups::with_namespace(&path, &occupied).unwrap();
        assert_eq!(std::fs::read(&target_file).unwrap(), b"keep");
        assert!(!crate::save_mod_owners::has_record(&target_file).unwrap());
    }

    #[test]
    fn owned_backup_with_missing_or_damaged_metadata_cannot_be_restored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let backups = Backups::new(&path);
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let one = vec![1; 65536];
        {
            let save = crate::save_mod_owners::Locked::open(&path).unwrap();
            save.write(None, &one, active, false).unwrap();
        }
        backups.capture_owned(active, false).unwrap();
        let entry = backups.entries().unwrap().remove(0);
        let record = crate::save_item_owners::sibling(&entry.path, ".mod-owners.json");
        std::fs::write(&record, b"damaged").unwrap();
        assert!(backups.choices(65536)[0].generation.is_none());
        let mut m = machine();
        let boot = m.save_state().unwrap();
        let before = m.save_state().unwrap();
        assert!(backups.restore_owned(entry.generation, &mut m, &boot, Some(&one), active, false).is_err());
        assert_eq!(m.save_state().unwrap(), before);
        assert_eq!(std::fs::read(&path).unwrap(), one);
        std::fs::remove_file(record).unwrap();
        assert!(backups.choices(65536)[0].generation.is_none());
        assert!(backups.restore_owned(entry.generation, &mut m, &boot, Some(&one), active, false).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), one);
    }

    #[test]
    fn legacy_character_journal_also_blocks_raw_backup_and_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let backups = Backups::new(&path);
        let (_, characters) = owned_maps();
        {
            let save = crate::save_character_owners::Locked::open(&path).unwrap();
            save.write(None, &vec![1; 65536], Some(&characters), false).unwrap();
        }
        assert!(backups.load_startup(false).unwrap_err().contains("ownership-aware"));
        assert!(backups.capture_startup().unwrap_err().contains("ownership-aware"));
        let mut m = machine();
        let boot = m.save_state().unwrap();
        assert!(restart(&mut m, &boot, &path).unwrap_err().contains("ownership-aware"));
        assert_eq!(std::fs::read(&path).unwrap(), vec![1; 65536]);
    }

    #[test]
    fn game_start_reopens_an_owned_save_and_preserves_backup_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let backups = Backups::new(&path);
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let one = vec![1; 65536];
        let two = vec![2; 65536];
        let mut m = machine();
        let boot = m.save_state().unwrap();
        let (bytes, session) = backups.start_game(true, Some(one.len()), active).unwrap();
        assert_eq!(bytes, None);
        let mut session = session.unwrap();
        session.write(&one).unwrap();

        let mut updated = characters.clone();
        updated.insert(96, gba_core::asset_pack::CharacterOwner { mod_id: "another".into(), key: "second".into() });
        let next_active = selected(&items, &updated);
        let (bytes, session) = backups.start_game(true, Some(one.len()), next_active).unwrap();
        assert_eq!(bytes.as_deref(), Some(one.as_slice()));
        let mut session = session.unwrap();
        let backup = backups.entries().unwrap().remove(0);
        let archived = Locked::open(&backup.path).unwrap().inspect().unwrap().1.unwrap();
        assert_eq!(archived.characters, crate::save_character_owners::Ownership::Known(characters.clone()));

        m.cpu.regs[4] = 99;
        m.bus.load_save_data(&two);
        session.restart(&mut m, &boot).unwrap();
        assert_eq!(m.cpu.regs[4], 0);
        assert_eq!(m.bus.save_data().unwrap(), two);
        assert_eq!(session.expected(), Some(two.as_slice()));
        assert!(write_plain(&path, &one, true).is_err());
        assert!(backups.start_game(false, Some(one.len()), active).err().unwrap().contains("missing"));

        session.restore(&backups, backup.generation, &mut m, &boot).unwrap();
        assert_eq!(session.expected(), Some(one.as_slice()));
        assert_eq!(m.bus.save_data().unwrap(), one);
        session.write(&two).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), two);
    }

    #[test]
    fn game_start_refuses_unrecorded_bytes_and_remains_compatible_with_ordinary_saves() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let backups = Backups::new(&path);
        let bytes = vec![1; 65536];
        std::fs::write(&path, &bytes).unwrap();
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        assert!(backups.start_game(true, Some(bytes.len()), active).err().unwrap().contains("unknown"));
        assert!(!backups.has_copies());
        let (actual, session) = backups.start_game(false, Some(bytes.len()), Active::from_pack(None)).unwrap();
        assert_eq!(actual, Some(bytes));
        assert!(session.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn an_owned_save_cannot_be_opened_or_replaced_through_a_file_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.sav");
        let alias = dir.path().join("alias.sav");
        let (items, characters) = owned_maps();
        let active = selected(&items, &characters);
        let bytes = vec![1; 65536];
        Locked::open(&path).unwrap().write(None, &bytes, active, false).unwrap();
        std::os::unix::fs::symlink(&path, &alias).unwrap();
        assert!(Backups::new(&alias).start_game(false, Some(bytes.len()), Active::from_pack(None)).is_err());
        assert!(write_plain(&alias, &vec![2; 65536], true).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert!(std::fs::symlink_metadata(&alias).unwrap().is_symlink());
    }

    #[cfg(unix)]
    #[test]
    fn a_new_save_via_a_character_directory_alias_is_guarded() {
        let dir = tempfile::tempdir().unwrap();
        let owned = dir.path().join(crate::mods::CHARACTER_SAVE_DIRECTORY);
        std::fs::create_dir(&owned).unwrap();
        let alias = dir.path().join("linked");
        std::os::unix::fs::symlink(&owned, &alias).unwrap();
        let save = alias.join("new.sav");
        assert!(requires_owned(&save).unwrap());
        assert!(write_plain(&save, &vec![0; 65536], false).is_err());
        assert!(!save.exists());
    }
}
