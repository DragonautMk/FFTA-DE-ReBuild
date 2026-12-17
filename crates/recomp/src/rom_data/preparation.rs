//! Managed resource storage. Immutable generations and a small atomic commit
//! file keep interrupted preparation separate from the last published dataset.
use super::*;
use std::{fs::TryLockError, time::Duration};

const ACTIVE: &str = "current";
const GENERATION_PREFIX: &str = "generation-";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Checking,
    Waiting,
    Repairing,
    Extracting,
    Validating,
    Publishing,
    Ready,
}

impl Stage {
    pub fn label(self) -> &'static str {
        match self {
            Self::Checking => "Checking game data",
            Self::Waiting => "Waiting for game data preparation",
            Self::Repairing => "Repairing game data",
            Self::Extracting => "Preparing game data",
            Self::Validating => "Verifying game data",
            Self::Publishing => "Finishing game data preparation",
            Self::Ready => "Game data ready",
        }
    }

    pub fn percent(self) -> u8 {
        match self {
            Self::Checking | Self::Waiting | Self::Repairing => 0,
            Self::Extracting => 20,
            Self::Validating => 70,
            Self::Publishing => 90,
            Self::Ready => 100,
        }
    }
}

pub struct Prepared {
    pub directory: PathBuf,
    pub dimensions: ObjDimensions,
    pub action: &'static str,
    dataset: Dataset,
}

/// A prepared dataset together with the extraction that verified it, so that
/// attaching neither reads the files nor decodes the cartridge again. The fields are
/// private and only set after that check, so attaching does not repeat it.
pub struct Startup {
    prepared: Prepared,
    source: Extraction,
}

impl Startup {
    pub fn directory(&self) -> &Path {
        &self.prepared.directory
    }

    /// Whether the files on disk were already right.
    pub fn reused(&self) -> bool {
        self.prepared.action == "reused"
    }

    pub fn attach(self, machine: &mut gba_core::Machine) -> Result<PathBuf, String> {
        attach_extracted(machine, &self.source, &self.prepared.dataset)?;
        // Coverage builds count every read at its resource family.
        if !cfg!(feature = "rom-data-read-audit") {
            machine.bus.cache_rom_reads();
        }
        let Prepared { directory, dataset, .. } = self.prepared;
        // Freeing millions of small values takes half a second the game need not wait for.
        std::thread::spawn(move || drop((dataset, self.source)));
        Ok(directory)
    }
}

pub fn console_progress(status: bool) -> impl FnMut(Stage) -> Result<(), String> {
    let mut previous = None;
    move |stage| {
        if previous != Some(stage) {
            eprintln!("resources: {}", stage.label());
            if status {
                println!("STATUS building {} {}", stage.percent(), stage.label());
            }
            previous = Some(stage);
        }
        Ok(())
    }
}

fn resolve_root(
    explicit: Option<PathBuf>,
    portable: Option<PathBuf>,
    installed: Option<PathBuf>,
) -> Result<PathBuf, String> {
    if let Some(root) = explicit {
        return Ok(root);
    }
    if let Some(root) = portable {
        return Ok(root.join("Data").join("resources"));
    }
    installed
        .map(|root| root.join("FFTARecomp").join("resources"))
        .ok_or_else(|| "Cannot locate application storage for game data".into())
}

pub fn storage_root() -> Result<PathBuf, String> {
    resolve_root(
        std::env::var_os("FFTA_RESOURCES_DIR").map(PathBuf::from),
        input_config::storage::portable_root(),
        dirs::data_local_dir(),
    )
}

fn revision_directory(root: &Path, source: &Extraction) -> Result<PathBuf, String> {
    let manifest = &source.manifest;
    revision_path(root, &manifest.source_rom_sha256, manifest.schema, manifest.extractor_revision, manifest.decoder_revision)
}

fn revision_path(root: &Path, hash: &str, schema: u32, extractor: u32, decoder: u32) -> Result<PathBuf, String> {
    if hash.len() != 64
        || !hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("Invalid source identity for resource storage".into());
    }
    Ok(root
        .join(hash)
        .join(format!("v{schema}"))
        .join(format!("e{extractor}-d{decoder}")))
}

fn ensure_directory(path: &Path) -> Result<(), String> {
    match fs::create_dir(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_dir()) {
                Ok(())
            } else {
                Err(format!(
                    "Game data location is not a regular directory: {}",
                    path.display()
                ))
            }
        }
        Err(e) => Err(format!(
            "Cannot create game data directory {}: {e}",
            path.display()
        )),
    }
}

/// The dataset published for this cartridge by the current program, without checking its
/// files against the cartridge again. The reader must check each file against the manifest.
pub fn published_directory(rom: &[u8]) -> Result<PathBuf, String> {
    let hash = gba_core::ffta_rom::digest(rom);
    active_directory(&revision_path(&storage_root()?, &hash, gba_core::rom_data::SCHEMA, gba_core::rom_data::EXTRACTOR_REV, gba_core::rom_data::DECODER_REV)?)
}

fn active_directory(revision: &Path) -> Result<PathBuf, String> {
    let bytes = read_bounded(&revision.join(ACTIVE), 80)?;
    if bytes.len() > 80 {
        return Err("Game data generation name is too long".into());
    }
    let name = std::str::from_utf8(&bytes)
        .map_err(|_| "Invalid game data generation name")?
        .trim_end_matches('\n');
    if !name.starts_with(GENERATION_PREFIX)
        || name.len() <= GENERATION_PREFIX.len()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("Invalid game data generation name".into());
    }
    Ok(revision.join(name))
}

fn active_dataset(revision: &Path, source: &Extraction) -> Result<Prepared, String> {
    let directory = active_directory(revision)?;
    let dataset = verify_dataset(&directory, source)?;
    Ok(Prepared {
        directory,
        dimensions: dataset.dimensions.clone(),
        dataset,
        action: "reused",
    })
}

fn sync_directory(path: &Path) -> Result<(), String> {
    // Windows has no portable std API for flushing directory metadata. File
    // contents are synced on both targets, with atomic replacement below.
    #[cfg(unix)]
    fs::File::open(path)
        .and_then(|f| f.sync_all())
        .map_err(|e| format!("Cannot sync game data directory {}: {e}", path.display()))?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

pub fn prepare(
    root: &Path,
    source: &mut Extraction,
    notify: &mut impl FnMut(Stage) -> Result<(), String>,
) -> Result<Prepared, String> {
    prepare_with_writer(root, source, notify, &mut write_synced)
}

fn prepare_with_writer(
    root: &Path,
    source: &mut Extraction,
    notify: &mut impl FnMut(Stage) -> Result<(), String>,
    write: &mut impl FnMut(&Path, &[u8]) -> Result<(), String>,
) -> Result<Prepared, String> {
    notify(Stage::Checking)?;
    let revision = revision_directory(root, source)?;
    // Every managed path component must be an actual directory. An explicit
    // resource root may have normal system symlinks among its ancestors.
    fs::create_dir_all(root)
        .map_err(|e| format!("Cannot create game data root {}: {e}", root.display()))?;
    if !fs::symlink_metadata(root).is_ok_and(|m| m.file_type().is_dir()) {
        return Err("Game data root must be a regular directory".into());
    }
    let schema = revision.parent().unwrap();
    let image = schema.parent().unwrap();
    ensure_directory(image)?;
    ensure_directory(schema)?;
    ensure_directory(&revision)?;
    if let Ok(ready) = active_dataset(&revision, source) {
        notify(Stage::Ready)?;
        return Ok(ready);
    }

    let lock_path = revision.join("prepare.lock");
    match fs::symlink_metadata(&lock_path) {
        Ok(m) if !m.file_type().is_file() => {
            return Err("Game data preparation lock is not a regular file".into())
        }
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("Cannot inspect game data lock: {e}"))
        }
        _ => {}
    }
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|e| format!("Cannot open game data preparation lock: {e}"))?;
    loop {
        match lock.try_lock() {
            Ok(()) => break,
            Err(TryLockError::WouldBlock) => {
                notify(Stage::Waiting)?;
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(TryLockError::Error(e)) => {
                return Err(format!("Cannot lock game data preparation: {e}"))
            }
        }
    }
    // The lock is released by the OS on normal return, cancellation or process
    // death. Never remove the lock file: replacing its inode breaks exclusion.
    let invalid_reason = match active_dataset(&revision, source) {
        Ok(ready) => {
            notify(Stage::Ready)?;
            return Ok(ready);
        }
        Err(error) => error,
    };
    let repairing = fs::symlink_metadata(revision.join(ACTIVE)).is_ok();
    if repairing {
        notify(Stage::Repairing)?;
        eprintln!("resources: regenerating invalid game data ({invalid_reason})");
    }
    notify(Stage::Extracting)?;
    let generation = tempfile::Builder::new()
        .prefix(GENERATION_PREFIX)
        .tempdir_in(&revision)
        .map_err(|e| format!("Cannot stage game data: {e}"))?;
    write_dataset(generation.path(), source, write)?;
    notify(Stage::Validating)?;
    let dataset = verify_dataset(generation.path(), source)?;
    sync_directory(generation.path())?;
    notify(Stage::Publishing)?;
    let name = generation
        .path()
        .file_name()
        .unwrap()
        .to_str()
        .ok_or("Invalid generated directory name")?
        .to_owned();
    // A killed process can leave an unreferenced generation. Only the validated
    // current file selects a dataset; partial/orphan generations are ignored.
    let directory = generation.keep();
    let mut pointer = tempfile::NamedTempFile::new_in(&revision)
        .map_err(|e| format!("Cannot stage game data selection: {e}"))?;
    pointer
        .write_all(format!("{name}\n").as_bytes())
        .and_then(|_| pointer.as_file().sync_all())
        .map_err(|e| format!("Cannot finish game data selection: {e}"))?;
    sync_directory(&revision)?;
    pointer
        .persist(revision.join(ACTIVE))
        .map_err(|e| format!("Cannot publish game data selection: {}", e.error))?;
    sync_directory(&revision)?;
    notify(Stage::Ready)?;
    Ok(Prepared {
        directory,
        dimensions: dataset.dimensions.clone(),
        dataset,
        action: if repairing { "repaired" } else { "created" },
    })
}

/// The same conditions as `prepare` for using a dataset that is already there.
fn is_current(root: &Path, directory: &Path, source: &Extraction, dataset: &Dataset) -> bool {
    let Ok(revision) = revision_directory(root, source) else { return false };
    let regular = |path: &Path| fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_dir());
    directory.parent() == Some(&revision)
        && revision.ancestors().take(4).all(regular)
        && source.validate_files(dataset.files()).is_ok()
}

/// The caller opts in until the direct-consumer/equivalence gates are complete.
/// This runs after source verification and before any cartridge save writes.
pub fn prepare_startup(rom: &[u8], status: bool) -> Result<Startup, String> {
    let root = storage_root()?;
    let mut notify = console_progress(status);
    notify(Stage::Checking)?;
    // Both take seconds and neither needs the other until the final comparison.
    let (source, published) = std::thread::scope(|scope| {
        let published = scope.spawn(|| {
            let directory = published_directory(rom)?;
            Ok::<_, String>((read_dataset(&directory)?, directory))
        });
        (Extraction::from_rom(rom), published.join())
    });
    let mut source = source?;
    let prepared = match published {
        Ok(Ok((dataset, directory))) if is_current(&root, &directory, &source, &dataset) => {
            notify(Stage::Ready)?;
            Prepared { directory, dimensions: dataset.dimensions.clone(), dataset, action: "reused" }
        }
        // Missing, damaged or being replaced: the locked path decides what to do.
        _ => prepare(&root, &mut source, &mut notify)?,
    };
    eprintln!(
        "resources: {} {} from {} ({} dimensions, {} background descriptors, {} base palettes, {} alternate palettes, {} packet programs verified)",
        prepared.action,
        source.manifest.coverage.join(","),
        prepared.directory.display(),
        prepared.dimensions.entries.len(),
        source.background.as_ref().map_or(0, |bg| bg.entries.len()),
        source.palettes.as_ref().map_or(0, |catalog| catalog.decoded.entries.len()),
        source.alternate_palettes.as_ref().map_or(0, |catalog| catalog.sources.len()),
        source.packet_programs.as_ref().map_or(0, |catalog| catalog.sources.len())
    );
    Ok(Startup { prepared, source })
}

/// Progress from source decoding, size calculation and managed publication.
#[derive(Clone, Debug)]
pub enum MenuProgress {
    Decoding,
    Estimating,
    Estimated(u64),
    Stage(Stage),
}

/// Prepare the current ROM without touching any existing generation until the
/// managed publisher has validated the replacement. The estimate counts the
/// exact logical bytes of the encoded files; allocation overhead is separate.
pub fn prepare_for_menu(
    rom: &[u8],
    mut notify: impl FnMut(MenuProgress) -> Result<(), String>,
) -> Result<Prepared, String> {
    notify(MenuProgress::Decoding)?;
    let mut source = Extraction::from_rom(rom)?;
    notify(MenuProgress::Estimating)?;
    let mut bytes = 0u64;
    write_dataset_inner(Path::new(""), &mut source, &mut |_, data| {
        bytes = bytes.checked_add(data.len() as u64).ok_or("Game data size overflow")?;
        Ok(())
    }, false)?;
    notify(MenuProgress::Estimated(bytes))?;
    let root = storage_root()?;
    let mut previous = None;
    prepare(&root, &mut source, &mut |stage| {
        if previous != Some(stage) {
            previous = Some(stage);
            notify(MenuProgress::Stage(stage))?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Extraction {
        let mut source = super::super::tests::fixture();
        source.manifest.source_rom_sha256 = "0".repeat(64);
        source
    }

    /// Every byte of the image, at each bus width, from the flat copy and from
    /// the resource families it replaces.
    #[test]
    #[ignore = "requires FFTA_STATE_TEST_ROM and a prepared FFTA_RESOURCES_DIR"]
    fn flat_rom_reads_match_the_dataset() {
        use gba_core::bus::Bus;
        let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let startup = prepare_startup(&rom, false).unwrap();
        let mut direct = crate::make_machine(rom.clone(), None);
        startup.attach(&mut direct).unwrap();
        let mut flat = crate::make_machine(rom.clone(), None);
        flat.bus.set_rom_resources(direct.bus.rom_resources().cloned()).unwrap();
        flat.bus.cache_rom_reads();
        direct.bus.stop_caching_rom_reads();
        assert!(flat.bus.caches_rom_reads() && !direct.bus.caches_rom_reads());
        for address in (0x0800_0000..0x0800_0000 + rom.len() as u32).step_by(4) {
            let word = direct.bus.read32(address);
            assert_eq!(flat.bus.read32(address), word, "word {address:08x}");
            for half in [0, 2] {
                let expected = (word >> (half * 8)) as u16;
                assert_eq!(direct.bus.read16(address + half), expected, "half {address:08x}");
                assert_eq!(flat.bus.read16(address + half), expected, "half {address:08x}");
            }
            for byte in 0..4 {
                let expected = (word >> (byte * 8)) as u8;
                assert_eq!(direct.bus.read8(address + byte), expected, "byte {address:08x}");
                assert_eq!(flat.bus.read8(address + byte), expected, "byte {address:08x}");
            }
        }
    }

    fn generation_count(dir: &Path) -> usize {
        fs::read_dir(dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| {
                e.file_name()
                    .to_str()
                    .is_some_and(|s| s.starts_with(GENERATION_PREFIX))
            })
            .count()
    }

    #[cfg(feature = "rom-data-read-audit")]
    #[test]
    #[ignore = "requires the exact EUR ROM and authenticated E302 and E461 inputs"]
    fn european_indexed_tilemap_controls_persist_and_verify() {
        use crate::rom_data::tilemap_stream_bank_tests::{check_indexed_controls, SlotEvidence};
        use gba_core::{ffta_rom::digest, Machine};
        use std::collections::{BTreeMap, BTreeSet};

        let input = |name: &str| PathBuf::from(std::env::var_os(name).unwrap());
        let rom_path = input("FFTA_STATE_TEST_ROM");
        let rom = fs::read(&rom_path).unwrap();
        let predecessor = input("FFTA_TILEMAP_SLOT1_DATASET");
        let prior: Manifest = parse(
            &fs::read(predecessor.join(MANIFEST_FILE)).unwrap(),
            "E302 manifest",
        )
        .unwrap();
        assert_eq!(
            (prior.extractor_revision, prior.decoder_revision),
            (302, 301)
        );
        let old_files: BTreeMap<_, _> = prior
            .resources
            .iter()
            .map(|resource| (resource.path.as_str(), resource.sha256.as_str()))
            .collect();
        assert_eq!(old_files.len(), 149);
        let groups: BTreeMap<String, Vec<SlotEvidence>> =
            serde_json::from_slice(&fs::read(input("FFTA_TILEMAP_INDEXED_GROUPS")).unwrap())
                .unwrap();
        let root = tempfile::tempdir_in(input("FFTA_TILEMAP_INDEXED_WORK")).unwrap();
        let mut source = Extraction::from_rom(&rom).unwrap();
        let mut linked = 0;
        let mut written = Vec::new();
        let prepared = prepare_with_writer(
            root.path(),
            &mut source,
            &mut |_| Ok(()),
            &mut |path, bytes| {
                let name = path.file_name().and_then(|name| name.to_str()).unwrap();
                if let Some(&hash) = old_files.get(name) {
                    if digest(bytes) != hash {
                        return Err(format!("Prepared file differs from its E302 input: {name}"));
                    }
                    fs::hard_link(predecessor.join(name), path)
                        .map_err(|error| format!("Cannot link E302 resource {name}: {error}"))?;
                    linked += 1;
                    return Ok(());
                }
                if !matches!(name, MANIFEST_FILE | INDEXED_TILEMAP_CONTROLS_FILE) {
                    return Err(format!("Unexpected new E303 file: {name}"));
                }
                write_synced(path, bytes)?;
                written.push(name.to_owned());
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(prepared.action, "created");
        assert_eq!(linked, 149);
        assert_eq!(written, [INDEXED_TILEMAP_CONTROLS_FILE, MANIFEST_FILE]);
        let manifest_path = prepared.directory.join(MANIFEST_FILE);
        let manifest_bytes = fs::read(&manifest_path).unwrap();
        let published: Manifest = parse(&manifest_bytes, "E303 manifest").unwrap();
        assert_eq!(
            (published.extractor_revision, published.decoder_revision),
            (303, 302)
        );
        let (resource, previous) = published.resources.split_last().unwrap();
        assert_eq!(previous, &prior.resources);
        assert_eq!(resource.id, INDEXED_TILEMAP_CONTROLS_ID);
        assert_eq!(resource.sources.len(), 12);
        let spans: BTreeSet<_> = resource
            .sources
            .iter()
            .map(|span| {
                let end = span.offset + span.length;
                assert_eq!(
                    span.sha256,
                    digest(&rom[span.offset as usize..end as usize])
                );
                (span.offset, end)
            })
            .collect();
        let expected: BTreeSet<_> = ["39bcbc", "3a1c58"]
            .into_iter()
            .flat_map(|name| groups[name].iter())
            .flat_map(SlotEvidence::control_ranges)
            .map(|span| (span.start, span.end))
            .collect();
        assert_eq!(spans, expected);

        let reused =
            prepare_with_writer(root.path(), &mut source, &mut |_| Ok(()), &mut |path, _| {
                Err(format!("Reuse attempted to write {}", path.display()))
            })
            .unwrap();
        assert_eq!(reused.action, "reused");
        assert_eq!(reused.directory, prepared.directory);
        assert_eq!(generation_count(prepared.directory.parent().unwrap()), 1);
        drop(source);

        let mut raw = Machine::new(rom.clone());
        let mut managed = Machine::new(rom.clone());
        for directory in [&predecessor, &prepared.directory] {
            super::super::cmd(&[
                "verify".into(),
                rom_path.to_str().unwrap().into(),
                directory.to_str().unwrap().into(),
            ])
            .unwrap();
            attach_from_directory(&mut managed, directory).unwrap();
            assert_eq!(
                check_indexed_controls(&rom, &prior, &groups, &mut raw, &mut managed),
                [48, 48, 0],
            );
        }
        let active = managed.bus.rom_resources().unwrap().clone();
        let controls_path = prepared.directory.join(INDEXED_TILEMAP_CONTROLS_FILE);
        let controls_bytes = fs::read(&controls_path).unwrap();
        let mut controls: serde_json::Value = serde_json::from_slice(&controls_bytes).unwrap();
        let parameter = &mut controls["slots"][0]["descriptor"]["parameter8"];
        *parameter = serde_json::json!(parameter.as_u64().unwrap() ^ 1);
        let edited_bytes = serde_json::to_vec_pretty(&controls).unwrap();
        let mut edited: Manifest = published.clone();
        edited.resources.last_mut().unwrap().sha256 = digest(&edited_bytes);
        fs::write(&controls_path, edited_bytes).unwrap();
        fs::write(&manifest_path, toml::to_string_pretty(&edited).unwrap()).unwrap();
        assert_eq!(
            attach_from_directory(&mut managed, &prepared.directory).unwrap_err(),
            "Decoded indexed tilemap controls differ from authenticated source",
        );
        fs::write(&controls_path, controls_bytes).unwrap();
        edited.resources.pop();
        edited.coverage.pop();
        fs::write(&manifest_path, toml::to_string_pretty(&edited).unwrap()).unwrap();
        assert_eq!(
            attach_from_directory(&mut managed, &prepared.directory).unwrap_err(),
            "Missing or unexpected indexed tilemap controls",
        );
        assert!(std::sync::Arc::ptr_eq(
            &active,
            managed.bus.rom_resources().unwrap()
        ));
        fs::write(&manifest_path, &manifest_bytes).unwrap();
        root.close().unwrap();

        let result = serde_json::json!({
            "status": "PASS",
            "revision": [303, 302],
            "indexed_slots": groups.values().map(Vec::len).sum::<usize>(),
            "published_control_bytes": resource.sources.iter().map(|span| span.length).sum::<u32>(),
            "retained_control_bytes": 192,
            "linked_e302_files": linked,
            "written": written,
            "published_manifest_sha256": digest(&manifest_bytes),
            "reused_generation": true,
            "e302_verify_and_attach": true,
            "e303_verify_and_attach": true,
            "coherent_edit_rejected": true,
            "missing_claim_rejected": true,
            "previous_owner_preserved_on_error": true,
        });
        fs::write(
            input("FFTA_TILEMAP_INDEXED_RESULT"),
            serde_json::to_vec_pretty(&result).unwrap(),
        )
        .unwrap();
    }

    #[test]
    #[ignore = "requires the exact EUR ROM and protected E301 and E468 evidence"]
    fn european_tilemap_metadata_publishes_and_reuses_verified_files() {
        use gba_core::ffta_rom::digest;
        use std::collections::BTreeMap;

        let input = |name: &str| {
            PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("Missing {name}")))
        };
        let rom_path = input("FFTA_TILEMAP_PUBLICATION_ROM");
        let predecessor = input("FFTA_TILEMAP_PUBLICATION_E301");
        let reference = fs::read(input("FFTA_TILEMAP_PUBLICATION_E468")).unwrap();
        let work = input("FFTA_TILEMAP_PUBLICATION_WORK");
        let root = tempfile::Builder::new()
            .prefix("tilemap-publication-")
            .tempdir_in(&work)
            .unwrap();

        let old: Manifest = parse(
            &fs::read(predecessor.join(MANIFEST_FILE)).unwrap(),
            "E301 manifest",
        )
        .unwrap();
        assert_eq!((old.extractor_revision, old.decoder_revision), (301, 300));
        let old_files: BTreeMap<_, _> = old
            .resources
            .iter()
            .map(|resource| (resource.path.as_str(), resource.sha256.as_str()))
            .collect();
        assert_eq!(old_files.len(), 148);

        let rom = fs::read(&rom_path).unwrap();
        let reference_manifest = parse(&reference, "E468 manifest").unwrap();
        let mut source = Extraction::from_rom_for_manifest(&rom, &reference_manifest).unwrap();
        let mut stages = Vec::new();
        let mut linked = 0;
        let mut written = Vec::new();
        let prepared = prepare_with_writer(
            root.path(),
            &mut source,
            &mut |stage| {
                stages.push(stage);
                Ok(())
            },
            &mut |path, bytes| {
                let name = path.file_name().and_then(|name| name.to_str()).unwrap();
                if let Some(&sha) = old_files.get(name) {
                    if digest(bytes) != sha {
                        return Err(format!("Prepared file differs from the E301 input: {name}"));
                    }
                    fs::hard_link(predecessor.join(name), path)
                        .map_err(|error| format!("Cannot link E301 resource {name}: {error}"))?;
                    linked += 1;
                    return Ok(());
                }
                if !matches!(name, MANIFEST_FILE | TILEMAP_TRANSFER_DIRECTORY_FILE) {
                    return Err(format!("Unexpected additional file in E302: {name}"));
                }
                write_synced(path, bytes)?;
                written.push(name.to_owned());
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(prepared.action, "created");
        assert_eq!(
            stages,
            [
                Stage::Checking,
                Stage::Extracting,
                Stage::Validating,
                Stage::Publishing,
                Stage::Ready,
            ],
        );
        assert_eq!(linked, old_files.len());
        assert_eq!(written, [TILEMAP_TRANSFER_DIRECTORY_FILE, MANIFEST_FILE]);

        let revision = prepared.directory.parent().unwrap();
        assert_eq!(revision.file_name().unwrap(), "e302-d301");
        let pointer = fs::read(revision.join(ACTIVE)).unwrap();
        let name = prepared.directory.file_name().unwrap().to_str().unwrap();
        assert_eq!(pointer, format!("{name}\n").as_bytes());
        assert_eq!(generation_count(revision), 1);
        let manifest = fs::read(prepared.directory.join(MANIFEST_FILE)).unwrap();
        assert!(manifest == reference, "Published manifest differs from E468");
        assert!(prepared.directory.join(TILEMAP_TRANSFER_DIRECTORY_FILE).is_file());

        let mut reuse_stages = Vec::new();
        let reused = prepare_with_writer(
            root.path(),
            &mut source,
            &mut |stage| {
                reuse_stages.push(stage);
                Ok(())
            },
            &mut |path, _| Err(format!("Reuse attempted to write {}", path.display())),
        )
        .unwrap();
        assert_eq!(reused.action, "reused");
        assert_eq!(reused.directory, prepared.directory);
        assert_eq!(reuse_stages, [Stage::Checking, Stage::Ready]);
        assert_eq!(fs::read(revision.join(ACTIVE)).unwrap(), pointer);
        assert_eq!(generation_count(revision), 1);
        assert!(fs::read(prepared.directory.join(MANIFEST_FILE)).unwrap() == manifest);
        drop(source);
        super::super::cmd(&[
            "verify".into(),
            rom_path.to_str().unwrap().into(),
            prepared.directory.to_str().unwrap().into(),
        ])
        .unwrap();
        root.close().unwrap();

        let result = serde_json::json!({
            "status": "PASS",
            "revision": [302, 301],
            "linked_E301_files": linked,
            "written": written,
            "expected_manifest_sha256": digest(&reference),
            "published_manifest_sha256": digest(&manifest),
            "active_generations": 1,
            "reused_without_writing": true,
            "cli_verify": true,
        });
        fs::write(
            work.join("publication-result.json"),
            serde_json::to_vec_pretty(&result).unwrap(),
        )
        .unwrap();
    }

    #[test]
    #[ignore = "requires a protected supported ROM and isolated FFTA_RESOURCES_DIR"]
    fn menu_real_rom_estimate_and_reuse() {
        let rom = fs::read(std::env::var_os("FFTA_MENU_TEST_ROM").expect("protected ROM path")).unwrap();
        assert!(std::env::var_os("FFTA_RESOURCES_DIR").is_some());
        let mut events = Vec::new();
        let first = prepare_for_menu(&rom, |event| { events.push(event); Ok(()) }).unwrap();
        let estimate = events.iter().find_map(|event| match event { MenuProgress::Estimated(bytes) => Some(*bytes), _ => None }).unwrap();
        let bytes: u64 = fs::read_dir(&first.directory).unwrap().map(|entry| entry.unwrap().metadata().unwrap().len()).sum();
        assert_eq!(estimate, bytes);
        assert!(matches!(events.first(), Some(MenuProgress::Decoding)));
        assert!(matches!(events.last(), Some(MenuProgress::Stage(Stage::Ready))));
        let again = prepare_for_menu(&rom, |_| Ok(())).unwrap();
        assert_eq!(again.action, "reused");
        assert_eq!(first.directory, again.directory);
    }

    #[test]
    fn estimated_encoded_size_matches_published_files() {
        let temp = tempfile::tempdir().unwrap();
        let mut source = fixture();
        let mut estimated = 0u64;
        write_dataset_inner(Path::new(""), &mut source, &mut |_, data| {
            estimated += data.len() as u64;
            Ok(())
        }, false).unwrap();
        let result = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        let actual: u64 = fs::read_dir(&result.directory).unwrap().map(|entry| {
            entry.unwrap().metadata().unwrap().len()
        }).sum();
        assert!(estimated > 0);
        assert_eq!(estimated, actual);
        let reused = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        assert_eq!(reused.action, "reused");
    }

    #[test]
    fn first_preparation_reuses_verified_files_and_repairs_corruption() {
        let temp = tempfile::tempdir().unwrap();
        let mut source = fixture();
        let first = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        assert_eq!(first.action, "created");
        assert_eq!(first.dimensions, source.dimensions);
        let revision = revision_directory(temp.path(), &source).unwrap();
        let pointer = fs::read(revision.join(ACTIVE)).unwrap();
        let data = fs::read(first.directory.join(OBJ_DIMENSIONS_FILE)).unwrap();
        let mut stages = Vec::new();
        let reused = prepare_with_writer(
            temp.path(),
            &mut source,
            &mut |stage| {
                stages.push(stage);
                Ok(())
            },
            &mut |_, _| panic!("reuse must not extract"),
        )
        .unwrap();
        assert_eq!(stages, [Stage::Checking, Stage::Ready]);
        assert_eq!(reused.directory, first.directory);
        assert_eq!(reused.action, "reused");
        assert_eq!(generation_count(&revision), 1);
        assert_eq!(pointer, fs::read(revision.join(ACTIVE)).unwrap());
        fs::write(first.directory.join(OBJ_DIMENSIONS_FILE), b"corrupt").unwrap();
        let repaired = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        assert_eq!(repaired.action, "repaired");
        assert_ne!(repaired.directory, first.directory);
        assert_eq!(
            fs::read(repaired.directory.join(OBJ_DIMENSIONS_FILE)).unwrap(),
            data
        );
        assert_eq!(
            fs::read(first.directory.join(OBJ_DIMENSIONS_FILE)).unwrap(),
            b"corrupt"
        );
        fs::remove_file(repaired.directory.join(MANIFEST_FILE)).unwrap();
        let repaired_missing = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        assert_eq!(repaired_missing.action, "repaired");
        verify(&repaired_missing.directory, &source).unwrap();
    }

    #[test]
    fn background_repair_and_partial_write_keep_committed_generation() {
        let temp = tempfile::tempdir().unwrap();
        let original = fixture();
        let mut source = fixture();
        let first = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        let revision = revision_directory(temp.path(), &source).unwrap();
        let pointer = fs::read(revision.join(ACTIVE)).unwrap();
        let bg = fs::read(first.directory.join(BG_DESCRIPTORS_FILE)).unwrap();
        let mut updated = fixture();
        updated.manifest.resources[1].format = "synthetic-updated-bg".into();
        let error = prepare_with_writer(
            temp.path(),
            &mut updated,
            &mut |_| Ok(()),
            &mut |path, bytes| {
                if path.file_name().unwrap() == BG_DESCRIPTORS_FILE {
                    fs::write(path, b"partial-background").unwrap();
                    return Err("simulated background storage failure".into());
                }
                write_synced(path, bytes)
            },
        )
        .err()
        .unwrap();
        assert!(error.contains("background storage failure"));
        assert_eq!(fs::read(revision.join(ACTIVE)).unwrap(), pointer);
        assert_eq!(
            fs::read(first.directory.join(BG_DESCRIPTORS_FILE)).unwrap(),
            bg
        );
        verify(&first.directory, &original).unwrap();
        fs::remove_file(first.directory.join(BG_DESCRIPTORS_FILE)).unwrap();
        let repaired = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        assert_eq!(repaired.action, "repaired");
        assert_ne!(repaired.directory, first.directory);
        assert_eq!(
            fs::read(repaired.directory.join(BG_DESCRIPTORS_FILE)).unwrap(),
            bg
        );
        assert!(!first.directory.join(BG_DESCRIPTORS_FILE).exists());
    }

    fn check_partial_resource_write_and_repair(name: &str, index: usize) {
        let temp = tempfile::tempdir().unwrap();
        let make_source = || if name == BG_MAIN_GRAPHICS_FILE {
            super::super::bg_graphics_managed_tests::fixture()
        } else if name == BG_TRANSFER_PROGRAMS_FILE {
            super::super::bg_transfer_managed_tests::fixture()
        } else if name == TEXT_CATALOGS_FILE {
            super::super::text_catalog_managed_tests::fixture()
        } else if name == SHORT_TEXTS_FILE {
            super::super::text_short_managed_tests::fixture()
        } else { fixture() };
        let mut source = make_source();
        let first = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        let revision = revision_directory(temp.path(), &source).unwrap();
        let pointer = fs::read(revision.join(ACTIVE)).unwrap();
        let resource = fs::read(first.directory.join(name)).unwrap();
        let mut updated = make_source();
        updated.manifest.resources[index].format = "synthetic-updated-resource".into();
        let error = prepare_with_writer(
            temp.path(),
            &mut updated,
            &mut |_| Ok(()),
            &mut |path, bytes| {
                if path.file_name().unwrap() == name {
                    fs::write(path, b"partial-resource").unwrap();
                    return Err("simulated resource storage failure".into());
                }
                write_synced(path, bytes)
            },
        )
        .err()
        .unwrap();
        assert!(error.contains("resource storage failure"));
        assert_eq!(fs::read(revision.join(ACTIVE)).unwrap(), pointer);
        assert_eq!(
            fs::read(first.directory.join(name)).unwrap(),
            resource
        );
        verify(&first.directory, &source).unwrap();
        fs::remove_file(first.directory.join(name)).unwrap();
        let repaired = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        assert_eq!(repaired.action, "repaired");
        assert_ne!(repaired.directory, first.directory);
        assert!(!first.directory.join(name).exists());
        assert_eq!(
            fs::read(repaired.directory.join(name)).unwrap(),
            resource
        );
        verify(&repaired.directory, &source).unwrap();
    }

    #[test]
    fn palette_partial_write_and_missing_repair_keep_prior_generation() {
        for (name, index) in [(BG_BASE_PALETTES_FILE, 2), (BG_ALTERNATE_PALETTES_FILE, 3)] {
            check_partial_resource_write_and_repair(name, index);
        }
    }

    #[test]
    fn packet_partial_write_and_missing_repair_keep_prior_generation() {
        check_partial_resource_write_and_repair(BG_PACKET_PROGRAMS_FILE, 4);
    }

    #[test]
    fn graphics_partial_write_and_missing_repair_keep_prior_generation() {
        check_partial_resource_write_and_repair(BG_MAIN_GRAPHICS_FILE, 5);
    }

    #[test]
    fn transfer_partial_write_and_missing_repair_keep_prior_generation() {
        check_partial_resource_write_and_repair(BG_TRANSFER_PROGRAMS_FILE, 6);
    }

    #[test]
    fn short_text_partial_write_and_missing_repair_keep_prior_generation() {
        check_partial_resource_write_and_repair(SHORT_TEXTS_FILE, 7);
    }

    #[test]
    fn text_catalog_partial_write_and_missing_repair_keep_prior_generation() {
        check_partial_resource_write_and_repair(TEXT_CATALOGS_FILE, 8);
    }

    #[test]
    fn cancellation_and_write_failure_preserve_published_generation() {
        let temp = tempfile::tempdir().unwrap();
        let mut source = fixture();
        let first = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        let revision = revision_directory(temp.path(), &source).unwrap();
        let pointer = fs::read(revision.join(ACTIVE)).unwrap();
        // Simulate a decoder expecting an updated contract at the same path.
        // Its old generation must survive every failure before publication.
        source.manifest.resources[0].format = "synthetic-updated-format".into();
        for stop in [
            Stage::Checking,
            Stage::Extracting,
            Stage::Validating,
            Stage::Publishing,
        ] {
            let result = prepare(temp.path(), &mut source, &mut |stage| {
                if stage == stop {
                    Err("Preparation cancelled".into())
                } else {
                    Ok(())
                }
            });
            assert!(result.err().unwrap().contains("cancelled"));
            assert_eq!(fs::read(revision.join(ACTIVE)).unwrap(), pointer);
            assert_eq!(generation_count(&revision), 1);
            assert!(first.directory.is_dir());
        }
        let mut writes = 0;
        let error = prepare_with_writer(
            temp.path(),
            &mut source,
            &mut |_| Ok(()),
            &mut |path, bytes| {
                writes += 1;
                if writes == 2 {
                    Err("Simulated storage full while writing manifest".into())
                } else {
                    write_synced(path, bytes)
                }
            },
        )
        .err()
        .unwrap();
        assert!(error.contains("storage full"));
        assert_eq!(fs::read(revision.join(ACTIVE)).unwrap(), pointer);
        assert_eq!(generation_count(&revision), 1);
        let original = fixture();
        verify(&first.directory, &original).unwrap();
    }

    #[test]
    fn region_and_decoder_versions_have_separate_generations() {
        let temp = tempfile::tempdir().unwrap();
        let mut source = fixture();
        let old = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        source.manifest.decoder_revision += 1;
        let revised = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        assert_eq!(revised.action, "created");
        assert_ne!(old.directory, revised.directory);
        source.manifest.source_rom_sha256 = "1".repeat(64);
        let other = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        assert_ne!(other.directory, revised.directory);
        assert!(old.directory.exists());
        assert!(revised.directory.exists());
        source.manifest.source_rom_sha256 = "../escape".into();
        assert!(prepare(temp.path(), &mut source, &mut |_| Ok(())).is_err());
    }

    #[test]
    fn incomplete_generations_and_bad_current_paths_are_not_reused() {
        let temp = tempfile::tempdir().unwrap();
        let mut source = fixture();
        let first = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        let revision = revision_directory(temp.path(), &source).unwrap();
        let partial = revision.join("generation-interrupted");
        fs::create_dir(&partial).unwrap();
        fs::write(partial.join(OBJ_DIMENSIONS_FILE), b"partial").unwrap();
        fs::write(revision.join(ACTIVE), b"generation-interrupted\n").unwrap();
        let repaired = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        assert_ne!(repaired.directory, partial);
        assert_eq!(repaired.action, "repaired");
        verify(&first.directory, &source).unwrap();
        for name in [
            "../outside",
            "/absolute",
            "generation-/escape",
            "generation-..",
            "generation-x\ntrailer",
            "",
        ] {
            fs::write(revision.join(ACTIVE), name).unwrap();
            assert!(active_dataset(&revision, &source).is_err());
        }
        let repaired = prepare(temp.path(), &mut source, &mut |_| Ok(())).unwrap();
        verify(&repaired.directory, &source).unwrap();
    }

    #[test]
    fn simultaneous_preparation_publishes_once_and_lock_wait_is_cancellable() {
        let temp = tempfile::tempdir().unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(4));
        let workers: Vec<_> = (0..4)
            .map(|_| {
                let root = temp.path().to_owned();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    prepare(&root, &mut fixture(), &mut |_| Ok(())).unwrap()
                })
            })
            .collect();
        let results: Vec<_> = workers.into_iter().map(|w| w.join().unwrap()).collect();
        assert_eq!(results.iter().filter(|r| r.action == "created").count(), 1);
        assert!(results.iter().all(|r| r.directory == results[0].directory));
        let mut source = fixture();
        let revision = revision_directory(temp.path(), &source).unwrap();
        assert_eq!(generation_count(&revision), 1);
        let lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(revision.join("prepare.lock"))
            .unwrap();
        lock.lock().unwrap();
        fs::remove_file(revision.join(ACTIVE)).unwrap();
        let error = prepare(temp.path(), &mut source, &mut |stage| {
            if stage == Stage::Waiting {
                Err("Cancelled while waiting".into())
            } else {
                Ok(())
            }
        })
        .err()
        .unwrap();
        assert!(error.contains("Cancelled"));
        drop(lock);
        assert_eq!(
            prepare(temp.path(), &mut source, &mut |_| Ok(()))
                .unwrap()
                .action,
            "created"
        );
    }

    #[test]
    fn portable_relocation_installed_override_and_private_data_separation() {
        let temp = tempfile::tempdir().unwrap();
        let portable = temp.path().join("portable folder");
        let installed = temp.path().join("installed");
        fs::create_dir(&portable).unwrap();
        let root = resolve_root(None, Some(portable.clone()), Some(installed.clone())).unwrap();
        assert_eq!(root, portable.join("Data/resources"));
        let mut source = fixture();
        let prepared = prepare(&root, &mut source, &mut |_| Ok(())).unwrap();
        let relative = prepared
            .directory
            .strip_prefix(&portable)
            .unwrap()
            .to_owned();
        for name in ["mods/custom.txt", "saves/ffta.sav", "cache/native"] {
            let path = portable.join("Data").join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"user data").unwrap();
        }
        let moved = temp.path().join("moved folder");
        fs::rename(&portable, &moved).unwrap();
        let moved_root = resolve_root(None, Some(moved.clone()), Some(installed.clone())).unwrap();
        let ready = prepare_with_writer(&moved_root, &mut source, &mut |_| Ok(()), &mut |_, _| {
            panic!("move must reuse")
        })
        .unwrap();
        assert_eq!(ready.directory, moved.join(relative));
        fs::remove_file(ready.directory.join(OBJ_DIMENSIONS_FILE)).unwrap();
        prepare(&moved_root, &mut source, &mut |_| Ok(())).unwrap();
        for name in ["mods/custom.txt", "saves/ffta.sav", "cache/native"] {
            assert_eq!(
                fs::read(moved.join("Data").join(name)).unwrap(),
                b"user data"
            );
        }
        assert!(!installed.exists());
        assert_eq!(
            resolve_root(None, None, Some(installed.clone())).unwrap(),
            installed.join("FFTARecomp/resources")
        );
        let explicit = temp.path().join("explicit");
        assert_eq!(
            resolve_root(Some(explicit.clone()), Some(moved), None).unwrap(),
            explicit
        );
        assert!(resolve_root(None, None, None).is_err());
    }

    #[test]
    fn filesystem_errors_are_loud_and_do_not_touch_other_roots() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("blocked");
        fs::write(&root, b"keep").unwrap();
        assert!(prepare(&root, &mut fixture(), &mut |_| Ok(())).is_err());
        assert_eq!(fs::read(&root).unwrap(), b"keep");
        let mut source = fixture();
        let other = temp.path().join("other");
        let ready = prepare(&other, &mut source, &mut |_| Ok(())).unwrap();
        let revision = revision_directory(&other, &source).unwrap();
        fs::remove_file(revision.join(ACTIVE)).unwrap();
        fs::create_dir(revision.join(ACTIVE)).unwrap();
        assert!(prepare(&other, &mut source, &mut |_| Ok(())).is_err());
        verify(&ready.directory, &source).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn managed_symlinks_cannot_redirect_preparation() {
        let temp = tempfile::tempdir().unwrap();
        let outside = temp.path().join("outside");
        fs::create_dir(&outside).unwrap();
        let alias = temp.path().join("alias");
        std::os::unix::fs::symlink(&outside, &alias).unwrap();
        assert!(prepare(&alias, &mut fixture(), &mut |_| Ok(())).is_err());
        assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
        let root = temp.path().join("root");
        fs::create_dir(&root).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("0".repeat(64))).unwrap();
        assert!(prepare(&root, &mut fixture(), &mut |_| Ok(())).is_err());
        assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
    }

    #[test]
    fn killed_preparation_processes_preserve_commit_and_release_lock() {
        use std::{
            process::{Command, Stdio},
            time::Instant,
        };
        for point in ["partial-file", "before-commit", "after-commit"] {
            let temp = tempfile::tempdir().unwrap();
            let original = fixture();
            let first = prepare(temp.path(), &mut fixture(), &mut |_| Ok(())).unwrap();
            let revision = revision_directory(temp.path(), &original).unwrap();
            let pointer = fs::read(revision.join(ACTIVE)).unwrap();
            let signal = temp.path().join("child-ready");
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "rom_data::preparation::tests::interruption_child",
                    "--ignored",
                    "--nocapture",
                ])
                .env("FFTA_PREPARATION_CHILD_ROOT", temp.path())
                .env("FFTA_PREPARATION_CHILD_POINT", point)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(15);
            let reached = loop {
                if signal.is_file() {
                    break true;
                }
                if child.try_wait().unwrap().is_some() || Instant::now() > deadline {
                    break false;
                }
                std::thread::sleep(Duration::from_millis(10));
            };
            let _ = child.kill();
            child.wait().unwrap();
            assert!(reached, "child failed to reach {point}");
            verify(&first.directory, &original).unwrap();
            let mut updated = fixture();
            updated.manifest.resources[0].format = "synthetic-updated-format".into();
            let ready = if point == "after-commit" {
                assert_ne!(pointer, fs::read(revision.join(ACTIVE)).unwrap());
                let ready =
                    prepare_with_writer(temp.path(), &mut updated, &mut |_| Ok(()), &mut |_, _| {
                        panic!("committed generation must be reused")
                    })
                    .unwrap();
                assert_eq!(ready.action, "reused");
                ready
            } else {
                assert_eq!(pointer, fs::read(revision.join(ACTIVE)).unwrap());
                // This must reacquire the dead process's lock and ignore any
                // partly written or complete-but-unpublished generation.
                let ready = prepare(temp.path(), &mut updated, &mut |_| Ok(())).unwrap();
                assert_eq!(ready.action, "repaired");
                ready
            };
            verify(&ready.directory, &updated).unwrap();
        }
    }

    #[test]
    #[ignore = "subprocess helper, invoked only by killed_preparation_processes_preserve_commit_and_release_lock"]
    fn interruption_child() {
        let root = PathBuf::from(
            std::env::var_os("FFTA_PREPARATION_CHILD_ROOT").expect("subprocess root"),
        );
        let point = std::env::var("FFTA_PREPARATION_CHILD_POINT").expect("subprocess point");
        let pause = || {
            fs::write(root.join("child-ready"), b"ready").unwrap();
            loop {
                std::thread::park();
            }
        };
        let mut source = fixture();
        source.manifest.resources[0].format = "synthetic-updated-format".into();
        let mut first_write = true;
        prepare_with_writer(
            &root,
            &mut source,
            &mut |stage| {
                if (point == "before-commit" && stage == Stage::Publishing)
                    || (point == "after-commit" && stage == Stage::Ready)
                {
                    pause();
                }
                Ok(())
            },
            &mut |path, bytes| {
                write_synced(path, bytes)?;
                if first_write && point == "partial-file" {
                    pause();
                }
                first_write = false;
                Ok(())
            },
        )
        .unwrap();
        panic!("child should have been killed at a preparation boundary");
    }
}
