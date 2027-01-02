use super::*;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn write_mod(root: &Path, id: &str, extra_manifest: &str, sections: serde_json::Value) -> PathBuf {
    let path = root.join(id);
    fs::create_dir_all(path.join("data")).unwrap();
    fs::write(
        path.join("mod.toml"),
        format!("id = {id:?}\napi = 19\nname = {id:?}\nversion = \"1.1\"\ndescription = \"Draft race fixture\"\n{extra_manifest}"),
    )
    .unwrap();
    if let serde_json::Value::Object(mut sections) = sections {
        sections.insert("schema".into(), SCHEMA.into());
        fs::write(path.join(FILE), serde_json::to_vec(&sections).unwrap()).unwrap();
    }
    path
}

fn race() -> serde_json::Value {
    serde_json::json!({"races":{"0024":{"key":"tern","data":{"template":1}}}})
}

fn job(slot: &str, key: &str, template: u8, owner: Option<&str>) -> serde_json::Value {
    serde_json::json!({"jobs":{(slot):{
        "key":key, "owner":owner, "data":{"race":"library:tern","template":template}
    }}})
}

fn resolve(paths: &[PathBuf]) -> Result<Profile, String> {
    Profile::resolve(&super::super::resolve(paths)?)
}

#[test]
fn draft_races_resolve_transitive_dependencies_and_preserve_owners_on_override() {
    let root = tempfile::tempdir().unwrap();
    let base = write_mod(root.path(), "library", "", race());
    let first = write_mod(
        root.path(),
        "classes",
        "requires = [\"library >= 1.0\"]\n",
        job("0116", "scout", 2, None),
    );
    let second = write_mod(
        root.path(),
        "extension",
        "requires = [\"classes\"]\n",
        job("0117", "guard", 4, None),
    );
    let patch = write_mod(
        root.path(),
        "balance",
        "requires = [\"classes\"]\n",
        job("0116", "scout", 4, Some("classes")),
    );
    let profile = resolve(&[second, patch, base, first]).unwrap();
    assert_eq!(profile.races[&24].owner.mod_id, "library");
    assert_eq!(profile.jobs[&116].owner.mod_id, "classes");
    assert_eq!(profile.jobs[&116].owner.key, "scout");
    assert_eq!(profile.jobs[&116].data.template, 4);
    assert_eq!(profile.jobs[&117].owner.mod_id, "extension");
    assert!(profile.owners().is_ok());
}

#[test]
fn draft_races_reject_unscoped_missing_and_colliding_definitions() {
    let root = tempfile::tempdir().unwrap();
    let base = write_mod(root.path(), "library", "", race());
    let visible = write_mod(
        root.path(),
        "classes",
        "requires = [\"library\"]\n",
        job("0116", "scout", 2, None),
    );
    let unordered = write_mod(
        root.path(),
        "unscoped",
        "after = [\"library\"]\n",
        job("0116", "scout", 2, None),
    );
    assert!(resolve(&[base.clone(), unordered])
        .err()
        .unwrap()
        .contains("required mod"));
    assert!(resolve(&[visible.clone()])
        .err()
        .unwrap()
        .contains("not active"));
    let newer = write_mod(
        root.path(),
        "newer",
        "requires = [\"library >= 2.0\"]\n",
        job("0116", "scout", 2, None),
    );
    assert!(resolve(&[base.clone(), newer])
        .err()
        .unwrap()
        .contains("but it is"));
    let collision = write_mod(
        root.path(),
        "collision",
        "requires = [\"library\"]\n",
        job("0116", "other", 2, None),
    );
    let error = resolve(&[base.clone(), visible.clone(), collision])
        .err()
        .unwrap();
    assert!(error.contains("both claim this ID") && error.contains("classes"));
    let other_race = write_mod(root.path(), "other-race", "", race());
    assert!(resolve(&[base.clone(), other_race])
        .err()
        .unwrap()
        .contains("race 0024"));
    let wrong_key = write_mod(
        root.path(),
        "wrong-key",
        "requires = [\"classes\"]\n",
        job("0116", "removed", 2, Some("classes")),
    );
    assert!(resolve(&[base.clone(), visible.clone(), wrong_key])
        .err()
        .unwrap()
        .contains("do not define key"));
    let indirect = write_mod(
        root.path(),
        "bridge",
        "requires = [\"classes\"]\n",
        serde_json::Value::Null,
    );
    let unauthorized = write_mod(
        root.path(),
        "patch",
        "requires = [\"bridge\"]\n",
        job("0116", "scout", 2, Some("classes")),
    );
    assert!(resolve(&[base, visible, indirect, unauthorized])
        .err()
        .unwrap()
        .contains("direct dependency"));
}

#[test]
fn draft_races_reject_exhausted_race_and_job_slots() {
    let root = tempfile::tempdir().unwrap();
    let mut base_definition = race();
    base_definition["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    let base = write_mod(root.path(), "library", "", base_definition);
    let second = write_mod(
        root.path(),
        "river",
        "",
        serde_json::json!({
            "races": {"0025":{"key":"brook","data":{"template":2}}},
            "jobs": {"0117":{"key":"guard","data":{"race":"river:brook","template":13}}}
        }),
    );
    assert!(resolve(&[base.clone(), second.clone()]).unwrap().owners().is_ok());

    let third = write_mod(
        root.path(),
        "third",
        "",
        serde_json::json!({"races":{"0026":{"key":"third","data":{"template":1}}}}),
    );
    let error = resolve(&[base.clone(), second.clone(), third])
        .err()
        .unwrap();
    assert!(error.contains("race") && error.contains("0026"), "{error}");

    let overflow = write_mod(
        root.path(),
        "overflow",
        "requires = [\"library\"]\n",
        serde_json::json!({
            "jobs":{"0128":{"key":"overflow","data":{"race":"library:tern","template":2}}}
        }),
    );
    let error = resolve(&[base, overflow]).err().unwrap();
    assert!(error.contains("job") && error.contains("0128"), "{error}");
}

#[test]
fn public_race_api_check_install_requires_api_20() {
    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    let folder = write_mod(root.path(), "library", "", definition.clone());
    definition["schema"] = PUBLIC_SCHEMA.into();
    fs::write(folder.join(FILE), definition.to_string()).unwrap();
    let install = || super::super::check_new(&folder);
    assert!(install().err().unwrap().contains("needs mod API 20"));

    let manifest = folder.join("mod.toml");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest)
            .unwrap()
            .replace("api = 19", "api = 20"),
    )
    .unwrap();
    assert!(install().is_ok());
}

#[test]
fn draft_races_follow_selected_mod_choices() {
    let root = tempfile::tempdir().unwrap();
    let base = write_mod(
        root.path(),
        "library",
        crate::mod_options::tests::LEVEL,
        serde_json::Value::Null,
    );
    let definition = base.join("options/level/easy").join(FILE);
    fs::create_dir_all(definition.parent().unwrap()).unwrap();
    let mut selected = race();
    selected["schema"] = SCHEMA.into();
    fs::write(definition, serde_json::to_vec(&selected).unwrap()).unwrap();
    let addon = write_mod(
        root.path(),
        "classes",
        "requires = [\"library\"]\n",
        job("0116", "scout", 2, None),
    );
    let mut mods = super::super::resolve(&[base, addon]).unwrap();
    assert!(Profile::resolve(&mods).unwrap().owners().is_ok());
    mods.layers[0].chosen.insert("level".into(), "hard".into());
    let error = Profile::resolve(&mods).err().unwrap();
    assert!(error.contains("library:tern") && error.contains("selected definition"));
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn draft_race_mods_compile_an_owned_eur_probe() {
    let root = tempfile::tempdir().unwrap();
    let base = write_mod(root.path(), "library", "", race());
    let addon = write_mod(
        root.path(),
        "classes",
        "requires = [\"library\"]\n",
        job("0116", "scout", 2, None),
    );
    let path = std::env::var_os("FFTA_STATE_TEST_ROM").expect("Set FFTA_STATE_TEST_ROM");
    let rom = fs::read(&path).unwrap();
    let report = super::super::check_race_probe(&[addon.clone(), base.clone()], &rom, None).unwrap();
    assert!(report.contains("Race 0024 library:tern"));
    assert!(report.contains("Job 0116 classes:scout"));
    let resolved = super::super::resolve(&[addon.clone(), base.clone()]).unwrap();
    let files = resolved.layers[0].read().unwrap();
    assert!(crate::asset_files::parse(&files)
        .err()
        .unwrap()
        .iter()
        .any(|error| error.contains("check-race-probe")));
    crate::assets::cmd(&[
        "check-race-probe".into(),
        path.into_string().unwrap(),
        addon.into_os_string().into_string().unwrap(),
        base.into_os_string().into_string().unwrap(),
    ])
    .unwrap();
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn authored_job_prerequisites_link_into_the_eur_table() {
    use gba_core::{Bus, Machine};
    let root = tempfile::tempdir().unwrap();
    let base = write_mod(root.path(), "library", "", race());
    let first = write_mod(
        root.path(),
        "classes",
        "requires = [\"library\"]\n",
        job("0116", "scout", 2, None),
    );
    let mut definition = job("0117", "guard", 4, None);
    definition["jobs"]["0117"]["data"]["requires"] = serde_json::json!({"classes:scout":1});
    let second = write_mod(
        root.path(),
        "addon",
        "requires = [\"classes\"]\n",
        definition.clone(),
    );
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let paths = [base, first.clone(), second.clone()];
    let profile = resolve(&paths).unwrap();
    assert_eq!(profile.requirements[&117], BTreeMap::from([(116, 1)]));
    let pack = AssetPack::decode(&profile.build(&rom).unwrap()).unwrap();
    let mut machine = Machine::new(rom.clone());
    machine
        .bus
        .set_asset_pack(Some(std::sync::Arc::new(pack)))
        .unwrap();
    let job_table = machine.bus.read32(0x080cbef0);
    let req_table = machine.bus.read32(0x080cc470);
    let index = machine.bus.read8(job_table + 117 * 52 + 0x30);
    assert_eq!(machine.bus.read32(req_table + u32::from(index) * 4), 0x174);
    assert_eq!(machine.bus.read32(0x0806434c), req_table);
    for offset in 0..80 {
        assert_eq!(
            machine.bus.read8(req_table + offset),
            rom[0x6e6bf4 + offset as usize]
        );
    }

    let rows = conditional_descriptor_banks::Catalog::from_rom(&rom)
        .unwrap()
        .decoded;
    let row = (1..=11)
        .find(|&row| {
            let record = &rows.banks[0].records[row];
            record.kind == 1 && record.byte7 > 0
        })
        .unwrap();
    let cost = rows.banks[0].records[row].byte7;
    let unit = 0x02030000;
    let output = unit + 0x200;
    let stack = 0x03007d00;
    machine.bus.write8(unit + 6, race_assets::FIRST_ADDED_RACE);
    for (ap, expected, first) in [(0, 1, 116), (cost, 2, 117)] {
        machine.bus.write8(unit + 0x40 + row as u32, ap);
        for offset in (0..0x28).step_by(4) {
            machine.bus.write32(stack + offset, 0);
        }
        machine.cpu.regs = [0; 16];
        machine.cpu.regs[9] = output;
        machine.cpu.regs[10] = unit;
        machine.cpu.regs[13] = stack;
        machine.cpu.regs[15] = 0x080cc3cc;
        machine.cpu.cpsr = 0xbf;
        for _ in 0..8192 {
            if machine.cpu.regs[15] == 0x080cc56a {
                break;
            }
            machine.step();
        }
        assert_eq!(machine.cpu.regs[15], 0x080cc56a);
        assert_eq!(machine.cpu.regs[0], expected);
        assert_eq!(machine.bus.read8(output), first | 0x80);
    }

    definition["jobs"]["0117"]["data"]["requires"] = serde_json::json!({"classes:scout":255});
    write_mod(
        root.path(),
        "addon",
        "requires = [\"classes\"]\n",
        definition,
    );
    assert!(resolve(&paths)
        .unwrap()
        .build(&rom)
        .unwrap_err()
        .contains("255 mastered"));

    let mut cycle = job("0116", "scout", 2, None);
    cycle["jobs"]["0116"]["data"]["requires"] = serde_json::json!({"classes:guard":1});
    let mut guard = job("0117", "guard", 4, None);
    guard["jobs"]["0117"]["data"]["requires"] = serde_json::json!({"classes:scout":1});
    cycle["jobs"]["0117"] = guard["jobs"]["0117"].take();
    write_mod(root.path(), "classes", "requires = [\"library\"]\n", cycle);
    assert!(resolve(&paths[..2])
        .err()
        .unwrap()
        .contains("cyclic job prerequisites"));
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn desktop_attaches_race_pack_and_routes_its_campaign() {
    use gba_core::{Bus, Machine};
    let root = tempfile::tempdir().unwrap();
    let base = write_mod(root.path(), "library", "", race());
    let mut classes = job("0116", "scout", 2, None);
    classes["jobs"]["0117"] = job("0117", "ranger", 2, None)["jobs"]["0117"].clone();
    classes["jobs"]["0117"]["data"]["requires"] = serde_json::json!({"classes:scout":1});
    let addon = write_mod(
        root.path(),
        "classes",
        "requires = [\"library\"]\n",
        classes.clone(),
    );
    let rom_path = std::env::var("FFTA_STATE_TEST_ROM").unwrap();
    let output = root.path().join("race.pack");
    let args = [
        "build-race-probe",
        &rom_path,
        addon.to_str().unwrap(),
        base.to_str().unwrap(),
        output.to_str().unwrap(),
    ]
    .map(str::to_owned);
    crate::assets::cmd(&args).unwrap();
    let bytes = fs::read(&output).unwrap();
    assert!(crate::assets::cmd(&args).is_err());
    assert_eq!(fs::read(&output).unwrap(), bytes);

    let pack = AssetPack::decode(&bytes).unwrap();
    let binding = *pack.race_binding().unwrap();
    assert_eq!(
        AssetPack::decode(&pack.file().unwrap())
            .unwrap()
            .race_binding(),
        Some(&binding)
    );
    let wrong = race_assets::RaceOwners::new(
        ModAssetOwner {
            mod_id: "other".into(),
            key: "tern".into(),
        },
        [(
            116,
            ModAssetOwner {
                mod_id: "classes".into(),
                key: "scout".into(),
            },
        )]
        .into(),
    )
    .unwrap();
    let segments = pack
        .segments()
        .map(|(offset, bytes)| asset_pack::Segment {
            offset,
            bytes: bytes.to_vec(),
        })
        .collect();
    assert!(asset_pack::encode_race_probe(*pack.rom_sha256(), segments, &wrong).is_err());

    let mut machine = Machine::new(fs::read(&rom_path).unwrap());
    crate::assets::attach(&mut machine, &[output], None, false).unwrap();
    assert_eq!(
        machine.bus.asset_pack().unwrap().race_binding(),
        Some(&binding)
    );
    assert!(machine.bus.set_asset_pack(None).is_err());
    let paths = [addon, base];
    let mut from_folders = Machine::new(fs::read(&rom_path).unwrap());
    let report = crate::assets::attach(&mut from_folders, &paths, None, false).unwrap();
    assert!(report.contains("library: race tern = 0024"));
    let attached = from_folders.bus.asset_pack().unwrap();
    assert!(attached.uses_stock_race_transport());
    assert!(!pack.uses_stock_race_transport());
    assert_ne!(attached.id(), pack.id());
    let production_id = attached.id().to_owned();
    assert_eq!(attached.race_binding(), Some(&binding));

    fs::write(paths[0].join("data/new_items.json"), b"{}").unwrap();
    let mut mixed = Machine::new(fs::read(&rom_path).unwrap());
    let error = crate::assets::attach(&mut mixed, &paths, None, false).unwrap_err();
    assert!(error.contains("classes") && error.contains("data/new_items.json"));
    assert!(mixed.bus.asset_pack().is_none());
    fs::remove_file(paths[0].join("data/new_items.json")).unwrap();

    let disabled = write_mod(root.path(), "disabled", "", serde_json::Value::Null);
    fs::create_dir_all(disabled.join("data")).unwrap();
    fs::write(disabled.join("data/jobs.json"), b"{}").unwrap();
    fs::write(root.path().join("mods.toml"), "enabled = [\"classes\", \"library\"]\n").unwrap();
    let collection = [root.path().to_owned()];
    let mut selected_folders = Machine::new(fs::read(&rom_path).unwrap());
    crate::assets::attach(&mut selected_folders, &collection, None, false).unwrap();
    assert_eq!(selected_folders.bus.asset_pack().unwrap().id(), production_id);
    if let Some(dataset) = std::env::var_os("FFTA_CHARACTER_DATASET") {
        let mut named = classes;
        named["jobs"]["0116"]["data"]["name"] = "Dune Scout".into();
        write_mod(root.path(), "classes", "requires = [\"library\"]\n", named);
        let mut renamed = Machine::new(fs::read(&rom_path).unwrap());
        crate::assets::attach(&mut renamed, &collection, Some(Path::new(&dataset)), false).unwrap();
        assert_eq!(renamed.bus.asset_pack().unwrap().race_binding(), Some(&binding));
        assert_eq!(crate::job_unlock_notice::job_name(&mut renamed.bus, 116).as_deref(), Some("Dune Scout"));

        let balance = write_mod(root.path(), "balance", "", serde_json::Value::Null);
        fs::create_dir_all(balance.join("data")).unwrap();
        fs::write(balance.join("data/jobs.json"), br#"{"schema":"ffta-jobs-1","jobs":{"0002":{"move":6}}}"#).unwrap();
        fs::write(balance.join("data/job_requirements.json"), br#"{"schema":"ffta-job-requirements-1","jobs":{"0003":{"requires":{"0002":1}}}}"#).unwrap();
        fs::write(balance.join("data/items.json"), br#"{"schema":"ffta-items-1","items":{"0001":{"buy_price":1234}}}"#).unwrap();
        let labels = balance.join("text/en/strings");
        fs::create_dir_all(&labels).unwrap();
        fs::write(labels.join("menu_labels.json"), br#"{"schema":"ffta-text-1","locale":"en","table":"strings/menu_labels","entries":{"0008":"Cross here"}}"#).unwrap();
        fs::write(root.path().join("mods.toml"), "enabled = [\"balance\", \"classes\", \"library\"]\n").unwrap();
        let mut combined = Machine::new(fs::read(&rom_path).unwrap());
        crate::assets::attach(&mut combined, &collection, Some(Path::new(&dataset)), false).unwrap();
        assert_eq!(combined.bus.asset_pack().unwrap().race_binding(), Some(&binding));
        assert_eq!(crate::job_unlock_notice::job_name(&mut combined.bus, 116).as_deref(), Some("Dune Scout"));
        let jobs = combined.bus.read32(0x080c_bef0);
        assert_eq!(combined.bus.read8(jobs + 2 * 52 + 0x28), 6);
        let item = 0x0800_0000 + gba_core::rom_data::items::SOURCE_OFFSET + 32;
        assert_eq!(combined.bus.read16(item + 4), 1234);
        let labels = combined.bus.read32(0x0801_65e4);
        let label = combined.bus.read32(labels + 8 * 4);
        let mut bytes = vec![0, 0];
        bytes.extend((0..32).map(|offset| combined.bus.read8(label + offset)));
        let expected = text_assets::from_markup("Cross here", &Default::default()).unwrap();
        let observed = gba_core::rom_data::text_catalogs::Program::decode(&bytes, 0).unwrap().0;
        assert_eq!(observed.units, expected);

        let requirements = combined.bus.read32(0x080c_c470);
        assert_eq!(requirements, combined.bus.read32(0x0806_434c));
        let stock_row = combined.bus.read8(jobs + 3 * 52 + 0x30);
        let added_row = combined.bus.read8(jobs + 117 * 52 + 0x30);
        assert_ne!(stock_row, added_row);
        assert_eq!(combined.bus.read16(requirements + u32::from(stock_row) * 4), 0x0102);
        assert_eq!(combined.bus.read16(requirements + u32::from(added_row) * 4), 0x0174);

        boot_campaign(&mut combined);
        const UNIT: u32 = 0x0203_0000;
        const LIST: u32 = 0x0203_0200;
        for (race, job, unlocked, flag) in [(1, 2, 3, 6), (24, 116, 117, 0x8000 + 117)] {
            call_campaign(&mut combined, 0x080c_cecc, [flag, 0, 0]);
            for (offset, value) in [(4, 1), (5, job), (6, race), (7, job), (0x41, 0)] {
                combined.bus.write8(UNIT + offset, value);
            }
            let list_has = |machine: &mut Machine| {
                let count = call_campaign(machine, 0x080c_c37c, [UNIT, LIST, 0]);
                (0..count).any(|i| machine.bus.read8(LIST + i) & 0x7f == unlocked)
            };
            assert!(!list_has(&mut combined));
            let lesson = call_campaign(&mut combined, 0x080d_0ed4, [u32::from(race), 1, 0]);
            let cost = combined.bus.read8(lesson + 7);
            combined.bus.write8(UNIT + 0x41, cost | 0x80);
            assert!(list_has(&mut combined));
        }
    }
    let active = crate::save_mod_owners::Active::from_pack(Some(&pack));
    let original = root.path().join("campaign-slot-02.sav");
    let selected = super::super::race_save_path(&original, active.race_binding.as_ref(), "demo", active.clan_capacity)
        .unwrap()
        .unwrap();
    assert_ne!(selected, original);
    assert!(selected
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .ends_with("-slot-02"));
    assert_eq!(
        super::super::race_save_path(&selected, Some(&binding), "", active.clan_capacity).unwrap(),
        Some(selected.clone())
    );
    assert!(super::super::race_save_path(&selected, None, "", active.clan_capacity).is_err());
    assert!(super::super::race_save_path(&selected, Some(&[0; 32]), "", active.clan_capacity).is_err());

    let mut save = vec![0xff; 0x10000];
    save[0xca8..0xcb0].copy_from_slice(b"FFRACE02");
    save[0xcb0..0xcd0].copy_from_slice(&binding);
    assert!(active.validate_layout(&save).is_ok());
    save[0xcb0] ^= 1;
    assert!(active.validate_layout(&save).is_err());
    let production = crate::save_mod_owners::Active::from_pack(selected_folders.bus.asset_pack().map(|pack| pack.as_ref()));
    let mut save = vec![0xff; 0x10000];
    save[0xfc0..0xfc8].copy_from_slice(b"FFRACE02");
    save[0xfc8..0xfe8].copy_from_slice(&binding);
    assert!(production.validate_layout(&save).is_ok());
    assert!(active.validate_layout(&save).is_err());
    save[0xfc8] ^= 1;
    assert!(production.validate_layout(&save).is_err());
    save[0xfc7] = b'1';
    assert!(production.validate_layout(&save).is_err());

    // The workspace is mapped by attachment, independent from its stock mirror.
    machine.bus.write8(0x0240f010, 0x55);
    assert_eq!(machine.bus.read8(0x0240f010), 0x55);
    assert_ne!(machine.bus.read8(0x0200f010), 0x55);
}

fn boot_campaign(machine: &mut gba_core::Machine) {
    use gba_core::Bus;
    for _ in 0..120 {
        machine.run_frame(1_000_000);
        assert!(machine.bus.frame_ready);
    }
    machine.bus.write16(0x04000208, 0);
}

fn call_campaign(machine: &mut gba_core::Machine, address: u32, args: [u32; 3]) -> u32 {
    const STACK: u32 = 0x03007d00;
    const RETURN: u32 = 0x08000300;
    machine.cpu.regs[..3].copy_from_slice(&args);
    machine.cpu.regs[13] = STACK;
    machine.cpu.regs[14] = RETURN | 1;
    machine.cpu.cpsr = 0xbf;
    run_campaign_to(machine, address, RETURN);
    assert_eq!(machine.cpu.regs[13], STACK);
    machine.cpu.regs[0]
}

fn run_campaign_to(machine: &mut gba_core::Machine, address: u32, stop: u32) {
    machine.cpu.regs[15] = address;
    for _ in 0..16_000_000 {
        if machine.cpu.regs[15] == stop {
            return;
        }
        machine.step();
    }
    panic!(
        "Guest call {address:08x} stopped at {:08x}",
        machine.cpu.regs[15]
    );
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn new_game_creates_and_saves_the_added_race_starter() {
    use gba_core::{
        ffta_units::{CLAN_UNITS, SLOT_STRIDE},
        Bus, Machine,
    };
    let root = tempfile::tempdir().unwrap();
    let base = write_mod(root.path(), "library", "", race());
    let classes = write_mod(
        root.path(),
        "classes",
        "requires = [\"library\"]\n",
        job("0116", "scout", 2, None),
    );
    let starter = serde_json::json!({"starter":{"job":"classes:scout","level":4,"equipment":[1,0,0,0,0],"abilities":[1,2]}});
    let add = write_mod(
        root.path(),
        "starter",
        "requires = [\"classes\"]\n",
        starter.clone(),
    );
    let unscoped = write_mod(
        root.path(),
        "unscoped",
        "after = [\"classes\"]\n",
        starter.clone(),
    );
    assert!(resolve(&[base.clone(), classes.clone(), unscoped])
        .err()
        .unwrap()
        .contains("required mod"));
    let duplicate = write_mod(
        root.path(),
        "duplicate",
        "requires = [\"classes\"]\n",
        starter,
    );
    assert!(
        resolve(&[base.clone(), classes.clone(), add.clone(), duplicate])
            .err()
            .unwrap()
            .contains("already declared")
    );

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let profile = resolve(&[add, classes, base]).unwrap();
    let pack = std::sync::Arc::new(AssetPack::decode(&profile.build(&rom).unwrap()).unwrap());
    let mut stock = Machine::new(rom.clone());
    let mut expanded = Machine::new(rom.clone());
    expanded.bus.set_asset_pack(Some(pack.clone())).unwrap();

    for machine in [&mut stock, &mut expanded] {
        boot_campaign(machine);
        machine.bus.write8(0x02001f6e, 0);
        call_campaign(machine, 0x080097f0, [0; 3]);
    }
    for offset in 0..6 * SLOT_STRIDE {
        assert_eq!(
            expanded.bus.read8(CLAN_UNITS + offset),
            stock.bus.read8(CLAN_UNITS + offset),
            "Stock clan byte {offset:#x}"
        );
    }

    let unit = CLAN_UNITS + 6 * SLOT_STRIDE;
    let check = |machine: &mut Machine| {
        let facts: Vec<_> = (4..=9)
            .map(|offset| machine.bus.read8(unit + offset))
            .collect();
        assert_eq!(facts, [1, 116, 24, 116, 0, 4]);
        assert_eq!(machine.bus.read8(unit + 0x34), 142);
        assert!((0..5).any(|at| machine.bus.read16(unit + 0x2a + 2 * at) == 1));
        assert_ne!(machine.bus.read8(unit + 0x41) & 0x80, 0);
        assert_ne!(machine.bus.read8(unit + 0x42) & 0x80, 0);
        let name = machine.bus.read32(unit);
        assert_ne!(name, 0);
        assert_eq!(machine.bus.read8(unit + SLOT_STRIDE + 4), 0);
    };
    assert_eq!(stock.bus.read8(unit + 4), 0);
    check(&mut expanded);
    assert_eq!(call_campaign(&mut expanded, 0x0813f1d0, [0, 0x02000000, 0]), 1);
    let flash = expanded.bus.save_data().unwrap().to_vec();

    let mut reopened = Machine::new(rom);
    reopened.bus.set_asset_pack(Some(pack)).unwrap();
    reopened.bus.load_cartridge_save(&flash).unwrap();
    boot_campaign(&mut reopened);
    assert_eq!(call_campaign(&mut reopened, 0x0813f588, [0, 0x02000000, 0]), 1);
    check(&mut reopened);
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn saved_campaign_draws_accepts_and_keeps_added_race_recruit() {
    use gba_core::{
        ffta_units::{CLAN_UNITS, SLOT_STRIDE},
        Bus, Machine,
    };
    const GAME: u32 = 0x0200_0000;
    const OFFER: u32 = 0x0202_e000;
    const CONTEXT: u32 = 0x0202_c000;
    const MEMBER: u32 = CLAN_UNITS + 6 * SLOT_STRIDE;

    let root = tempfile::tempdir().unwrap();
    let base = write_mod(root.path(), "library", "", race());
    let classes = write_mod(
        root.path(),
        "classes",
        "requires = [\"library\"]\n",
        job("0116", "scout", 2, None),
    );
    let definition = |list, candidate| {
        serde_json::json!({"recruit":{"list":list,"candidate":candidate,"job":"classes:scout","equipment":[2,0,0,0,0],"abilities":[1,3]}})
    };
    let unscoped = write_mod(
        root.path(),
        "unscoped",
        "after = [\"classes\"]\n",
        definition("human", 1),
    );
    assert!(resolve(&[base.clone(), classes.clone(), unscoped])
        .err().unwrap().contains("required mod"));

    let add = write_mod(
        root.path(),
        "recruit",
        "requires = [\"classes\"]\n",
        definition("human", 1),
    );
    let duplicate = write_mod(
        root.path(),
        "duplicate",
        "requires = [\"classes\"]\n",
        definition("human", 2),
    );
    assert!(resolve(&[base.clone(), classes.clone(), add.clone(), duplicate])
        .err().unwrap().contains("already declared"));

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    for (list, candidate, error) in [
        ("other", 1, "unknown recruit list"),
        ("human", 0, "choose an existing candidate"),
        ("human", 12, "choose an existing candidate"),
        ("ezel", 1, "choose a generic candidate"),
    ] {
        let invalid = write_mod(
            root.path(),
            "invalid",
            "requires = [\"classes\"]\n",
            definition(list, candidate),
        );
        let profile = resolve(&[base.clone(), classes.clone(), invalid]).unwrap();
        assert!(profile.build(&rom).err().unwrap().contains(error));
    }
    for (field, value, error) in [
        ("equipment", serde_json::json!([375, 0, 0, 0, 0]), "not equippable"),
        ("abilities", serde_json::json!([1, 1]), "repeated"),
        ("abilities", serde_json::json!([0]), "does not exist"),
        ("abilities", serde_json::json!([142]), "does not exist"),
    ] {
        let mut data = definition("human", 1);
        data["recruit"][field] = value;
        let invalid = write_mod(
            root.path(),
            "invalid-loadout",
            r#"requires = ["classes"]"#,
            data,
        );
        let profile = resolve(&[base.clone(), classes.clone(), invalid]).unwrap();
        assert!(profile.build(&rom).err().unwrap().contains(error));
    }
    let profile = resolve(&[base, classes, add]).unwrap();
    let pack = std::sync::Arc::new(AssetPack::decode(&profile.build(&rom).unwrap()).unwrap());
    let start = || {
        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
        machine
    };
    let mut machine = start();
    boot_campaign(&mut machine);
    machine.bus.write8(0x0200_1f6e, 0);
    call_campaign(&mut machine, 0x0800_97f0, [0; 3]);
    assert_eq!(machine.bus.read8(MEMBER + 4), 0);
    assert_eq!(call_campaign(&mut machine, 0x0813_f1d0, [0, GAME, 0]), 1);
    let load = |flash: &[u8]| {
        let mut reopened = start();
        reopened.bus.load_cartridge_save(flash).unwrap();
        boot_campaign(&mut reopened);
        assert_eq!(call_campaign(&mut reopened, 0x0813_f588, [0, GAME, 0]), 1);
        reopened
    };
    let mut machine = load(machine.bus.save_data().unwrap());
    let roster = |machine: &mut Machine| -> Vec<u8> {
        (0..6 * SLOT_STRIDE).map(|offset| machine.bus.read8(CLAN_UNITS + offset)).collect()
    };
    let original = roster(&mut machine);
    assert_eq!(machine.bus.read8(MEMBER + 4), 0);
    let offered = (0..256).any(|_| {
        // Mission 28 selects the human list in the unmodified EUR mission table.
        call_campaign(&mut machine, 0x080d_5f3c, [28, OFFER, 0]) == 1
            && machine.bus.read8(OFFER + 5) == 116
    });
    assert!(offered, "The original mission draw never offered job 116");
    assert_eq!(machine.bus.read8(OFFER + 6), 24);
    assert_ne!(machine.bus.read32(OFFER), 0);
    assert!((0..5).any(|at| machine.bus.read16(OFFER + 0x2a + 2 * at) == 2));
    assert_ne!(machine.bus.read8(OFFER + 0x41) & 0x80, 0);
    assert_ne!(machine.bus.read8(OFFER + 0x43) & 0x80, 0);

    // Recreate the accept handler's menu context and its previously found free slot.
    machine.bus.write32(0x0200_2c78, MEMBER);
    machine.bus.write32(0x0300_2818, CONTEXT);
    machine.bus.write32(CONTEXT + 0x1d10, OFFER);
    run_campaign_to(&mut machine, 0x0808_3232, 0x0808_3300);
    assert_eq!(machine.bus.read8(CONTEXT + 0x43c), 24);
    assert_eq!(roster(&mut machine), original);
    let member = |machine: &mut Machine| -> Vec<u8> {
        (0..SLOT_STRIDE).map(|offset| machine.bus.read8(MEMBER + offset)).collect()
    };
    let accepted = member(&mut machine);
    assert_eq!(&accepted[4..8], [1, 116, 24, 116]);
    assert_eq!(machine.bus.read8(MEMBER + SLOT_STRIDE + 4), 0);
    assert_eq!(call_campaign(&mut machine, 0x0813_f1d0, [0, GAME, 0]), 1);
    let mut restored = load(machine.bus.save_data().unwrap());
    assert_eq!(member(&mut restored), accepted);
    assert_eq!(roster(&mut restored), original);
    println!("EUR mission 28 drew job 116 of race 24 into the seventh clan slot after Flash reload");
}

#[test]
#[ignore = "requires the private EUR ROM and mission 182 dispatch fixture"]
fn mission_182_recruit_prompt_accepts_or_refuses_added_race() {
    use gba_core::{
        ffta_units::{CLAN_UNITS, OTHER_UNITS, SLOT_STRIDE},
        Bus, Machine,
    };
    const SLOT_SEVEN: u32 = CLAN_UNITS + 6 * SLOT_STRIDE;

    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    // Mission 182 falls back to basic_jobs. This fixture draws candidate 14.
    definition["recruit"] =
        serde_json::json!({"list":"basic_jobs","candidate":14,"job":"library:scout","equipment":[1,0,0,0,0],"abilities":[1]});
    let folder = write_mod(root.path(), "library", "", definition);
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let checkpoint = fs::read(std::env::var_os("FFTA_CLAN_DISPATCH_STATE").unwrap()).unwrap();
    let bytes = super::build(&super::super::resolve(&[folder]).unwrap(), &rom, None).unwrap();
    let pack = std::sync::Arc::new(AssetPack::decode(&bytes).unwrap());

    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &checkpoint).unwrap();
    let (frames, clock) = (machine.bus.frames, machine.bus.clock);
    // Attach the draft profile on the borrowed checkpoint in this test only.
    machine.bus.frames = 0;
    machine.bus.clock = 0;
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    machine.bus.frames = frames;
    machine.bus.clock = clock;

    let returning = CLAN_UNITS + 2 * SLOT_STRIDE;
    assert_eq!(machine.bus.read16(returning + 0x16), 182);
    assert_ne!(machine.bus.read16(returning + 0x28) & 4, 0);
    // Use the successful dispatch outcome from the established mission replay.
    machine.bus.write8(returning + 0x40 + 47, 6);
    let input = |machine: &mut Machine, steps: &[(u16, usize)]| {
        for &(key, frames) in steps {
            machine.bus.keys = 0x3ff ^ key;
            for _ in 0..frames {
                machine.run_frame(1_000_000);
                assert!(machine.bus.frame_ready);
            }
        }
    };
    input(&mut machine, &[(0, 30), (0x10, 22), (0, 3), (0x40, 8), (0, 5)]);
    for pause in [1300].into_iter().chain([230; 6]) {
        input(&mut machine, &[(1, 3), (0, pause)]);
    }
    assert_eq!(machine.bus.read8(SLOT_SEVEN + 4), 0);
    assert_eq!(machine.bus.read8(OTHER_UNITS + 5), 116);
    assert_eq!(machine.bus.read8(OTHER_UNITS + 6), 24);
    let name = machine.bus.read32(OTHER_UNITS);
    assert_ne!(name, 0);
    let prompt = machine.save_state().unwrap();

    // Select No, then restore the same prompt and confirm the default Yes.
    input(&mut machine, &[(0x10, 4), (0, 40), (1, 4), (0, 176)]);
    assert_eq!(machine.bus.read8(OTHER_UNITS + 4), 0);
    assert_eq!(machine.bus.read8(SLOT_SEVEN + 4), 0);

    machine.load_state(&prompt).unwrap();
    input(&mut machine, &[(1, 3), (0, 230)]);
    assert_eq!(machine.bus.read16(returning + 0x16), 0);
    assert_eq!(machine.bus.read32(SLOT_SEVEN), name);
    assert_eq!(machine.bus.read8(SLOT_SEVEN + 4), 1);
    assert_eq!(machine.bus.read8(SLOT_SEVEN + 5), 116);
    assert_eq!(machine.bus.read8(SLOT_SEVEN + 6), 24);
    assert!((0..5).any(|at| machine.bus.read16(SLOT_SEVEN + 0x2a + 2 * at) == 1));
    assert_ne!(machine.bus.read8(SLOT_SEVEN + 0x41) & 0x80, 0);

    input(&mut machine, &[(0, 30), (8, 3), (0, 90), (1, 3), (0, 150)]);
    let party = machine.bus.read32(0x0300_2818);
    assert!((0x0200_0000..0x0204_0000).contains(&party));
    assert_eq!(machine.bus.read8(party + 0x095c), 7);
    assert!((0..7).any(|position| machine.bus.read8(party + 0x09be + position) == 6));
    println!("Mission 182 refused and accepted race 24/job 116 with original controls. Party listed member seven.");
}

#[test]
#[ignore = "requires the private EUR ROM, dataset and F09 ally Fight forecast"]
fn added_race_executes_fight_from_the_original_forecast() {
    use gba_core::{rom_data::sprite_assets, Bus, Machine};

    const ACTOR: u32 = 0x0202_25f4;
    const UNIT: u32 = 0x0200_04a0;
    const BODY: u32 = 0x0202_04dc;
    const TARGET: u32 = 0x0200_0398;
    const TEMPLATE_JOB: u8 = 34;
    const TEMPLATE_RACE: u8 = 4;
    const ADDED_JOB: u8 = 116;
    const ADDED_RACE: u8 = 24;
    const FIGHT_SPRITE: u32 = 32;

    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["races"]["0024"]["data"]["template"] = TEMPLATE_RACE.into();
    definition["jobs"] = job("0116", "fighter", TEMPLATE_JOB, None)["jobs"].clone();
    let folder = write_mod(root.path(), "library", "", definition);
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let forecast = fs::read(std::env::var_os("FFTA_FIGHT_STATE").unwrap()).unwrap();
    let bytes = super::build(&super::super::resolve(&[folder]).unwrap(), &rom, None).unwrap();
    let pack = std::sync::Arc::new(AssetPack::decode(&bytes).unwrap());

    let fight = |active: Option<&std::sync::Arc<AssetPack>>, sheet: u32| {
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &forecast).unwrap();
        assert_eq!(machine.bus.frames, 8668);
        assert_eq!(machine.bus.read32(ACTOR), UNIT);
        assert_eq!(machine.bus.read32(ACTOR + 0x44), BODY);
        assert_eq!(machine.bus.read8(UNIT + 6), TEMPLATE_RACE);
        assert_eq!(machine.bus.read8(UNIT + 7), TEMPLATE_JOB);
        assert_eq!(machine.bus.read16(TARGET + 0x18), 37);
        if let Some(active) = active {
            // The borrowed forecast already has an actor and a selected target.
            // Keep the encounter, stats and equipment as in the stock control.
            let (frames, clock) = (machine.bus.frames, machine.bus.clock);
            machine.bus.frames = 0;
            machine.bus.clock = 0;
            machine.bus.set_asset_pack(Some(active.clone())).unwrap();
            machine.bus.frames = frames;
            machine.bus.clock = clock;
            machine.bus.write8(UNIT + 5, ADDED_JOB);
            machine.bus.write8(UNIT + 6, ADDED_RACE);
            machine.bus.write8(UNIT + 7, ADDED_JOB);
            // The forecast starts after deployment. Install the selected
            // sheet in the existing actor before the action changes its pose.
            machine.bus.write16(ACTOR + 0x34, sheet as u16);
        }

        let mut damage = None;
        let mut animation = None;
        let mut signals = Vec::new();
        let mut named_tile_uploaded = false;
        for frame in 0..180 {
            machine.bus.keys = if frame < 4 || (48..52).contains(&frame) {
                0x3fe // Confirm the forecast and then the original Do it prompt.
            } else {
                0x3ff
            };
            machine.bus.frame_ready = false;
            for _ in 0..1_000_000 {
                let regs = machine.cpu.regs;
                match regs[15] {
                    0x0802_2174 if regs[4] == BODY && regs[1] / 4 == 21 => {
                        assert_eq!(regs[0], sheet);
                        animation = Some(frame);
                    }
                    0x0802_23f8 if animation.is_some() && regs[5] == BODY => {
                        signals.push((frame, regs[0] & 0x7f));
                    }
                    _ => {}
                }
                machine.step();
                if machine.bus.frame_ready {
                    break;
                }
            }
            assert!(machine.bus.frame_ready);
            if sheet != FIGHT_SPRITE && animation.is_some() {
                named_tile_uploaded |= machine.bus.vram[0x10000..0x18000]
                    .chunks_exact(32).any(|tile| tile == [0x11; 32]);
            }
            let hp = machine.bus.read16(TARGET + 0x18);
            if damage.is_none() && hp != 37 {
                damage = Some((frame, hp));
            }
        }
        if sheet == FIGHT_SPRITE {
            assert_eq!(machine.bus.read16(TARGET + 0x18), 4);
        } else {
            assert!(named_tile_uploaded, "Fight must upload the added class tile");
            assert!(machine.bus.read16(TARGET + 0x18) < 37);
        }
        if active.is_some() {
            assert_eq!(machine.bus.read8(UNIT + 6), ADDED_RACE);
            assert_eq!(machine.bus.read8(UNIT + 7), ADDED_JOB);
        }
        let damage = damage.expect("Fight must write target HP");
        let animation = animation.expect("Fight must select its body animation");
        assert_eq!(
            signals.iter().map(|&(_, signal)| signal).collect::<Vec<_>>(),
            [2, 1, 0, 3],
        );
        (damage, animation, signals)
    };
    assert_eq!(fight(Some(&pack), FIGHT_SPRITE), fight(None, FIGHT_SPRITE));
    let mut named = race();
    named["races"]["0024"]["data"]["template"] = TEMPLATE_RACE.into();
    named["jobs"] = job("0116", "fighter", TEMPLATE_JOB, None)["jobs"].clone();
    let (_, named_pack) = compile_class_art_fixture_with(named);
    let sheet = sprite_assets::COUNT as u32;
    fight(Some(&named_pack), sheet);
    println!("Fight on added race 24/job 116 requested named sheet {sheet}, uploaded its tile and emitted four signals");
    println!("Race 24, job 116 matched the stock Fight damage and animation timing");
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn two_draft_races_keep_separate_job_lists_and_save_together() {
    use gba_core::{ffta_units::{CLAN_UNITS, SLOT_STRIDE}, Bus, Machine};
    const STARTER: u32 = CLAN_UNITS + 6 * SLOT_STRIDE;
    const RECRUIT: u32 = STARTER + SLOT_STRIDE;
    const OFFER: u32 = 0x0202_e000;
    const CONTEXT: u32 = 0x0202_c000;
    const OUTPUT: u32 = 0x0203_0200;

    let root = tempfile::tempdir().unwrap();
    let mut first = race();
    first["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    first["starter"] = serde_json::json!({"job":"library:scout","level":4});
    let library = write_mod(root.path(), "library", "", first);
    let mut second = serde_json::json!({
        "races": {"0025":{"key":"brook","data":{"template":2}}},
        "jobs": {"0117":{"key":"guard","data":{"race":"river:brook","template":13}}},
        "recruit": {"job":"river:guard","list":"human","candidate":1}
    });
    let river = write_mod(root.path(), "river", "", second.clone());
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let compile = |paths: &[PathBuf]| {
        std::sync::Arc::new(AssetPack::decode(&resolve(paths).unwrap().build(&rom).unwrap()).unwrap())
    };
    let single = compile(std::slice::from_ref(&library));
    assert_eq!(
        crate::assets::hex(single.race_binding().unwrap()),
        "a02f2c5427c32ff5ff2315d879bb4b7e6e30604368b40e756036458747da46a6",
    );
    let both = compile(&[river.clone(), library.clone()]);
    assert_ne!(both.race_binding(), single.race_binding());
    assert_eq!(both.race_binding(), compile(&[library.clone(), river.clone()]).race_binding());

    second["jobs"]["0117"]["data"]["requires"] = serde_json::json!({"library:scout":1});
    write_mod(root.path(), "river", "requires = [\"library\"]\n", second);
    assert!(resolve(&[library, river]).err().unwrap().contains("same race"));

    let start = |pack| {
        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(Some(pack)).unwrap();
        machine
    };
    let mut machine = start(both.clone());
    boot_campaign(&mut machine);
    machine.bus.write8(0x0200_1f6e, 0);
    call_campaign(&mut machine, 0x0800_97f0, [0; 3]);
    assert!((0..256).any(|_| {
        call_campaign(&mut machine, 0x080d_5f3c, [28, OFFER, 0]) == 1
            && machine.bus.read8(OFFER + 5) == 117
    }));
    machine.bus.write32(0x0200_2c78, RECRUIT);
    machine.bus.write32(0x0300_2818, CONTEXT);
    machine.bus.write32(CONTEXT + 0x1d10, OFFER);
    run_campaign_to(&mut machine, 0x0808_3232, 0x0808_3300);

    let inspect = |machine: &mut Machine| {
        for (unit, job, race, count) in [(STARTER, 116u8, 24, 142), (RECRUIT, 117, 25, 77)] {
            assert_eq!(machine.bus.read8(unit + 5), job);
            assert_eq!(machine.bus.read8(unit + 6), race);
            assert_eq!(machine.bus.read8(unit + 0x34), count);
            assert_eq!(call_campaign(machine, 0x080c_c37c, [unit, OUTPUT, 0]), 1);
            assert_eq!(machine.bus.read8(OUTPUT) & 0x7f, job);
            assert_eq!(machine.bus.read8(OUTPUT + 1), 0);
            let stock = u32::from(race - 23);
            let bank = call_campaign(machine, 0x080d_0ed4, [u32::from(race), 1, 0]);
            let original = call_campaign(machine, 0x080d_0ed4, [stock, 1, 0]);
            assert_ne!(bank, original);
            assert_eq!(machine.bus.read32(bank), machine.bus.read32(original));
        }
    };
    inspect(&mut machine);
    assert_eq!(call_campaign(&mut machine, 0x0813_f1d0, [0, 0x0200_0000, 0]), 1);
    let flash = machine.bus.save_data().unwrap().to_vec();
    assert!(start(single).bus.load_cartridge_save(&flash).is_err());
    let mut reopened = start(both);
    reopened.bus.load_cartridge_save(&flash).unwrap();
    boot_campaign(&mut reopened);
    assert_eq!(call_campaign(&mut reopened, 0x0813_f588, [0, 0x0200_0000, 0]), 1);
    inspect(&mut reopened);
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn stock_and_added_races_use_independent_authored_mastery_costs() {
    use gba_core::{Bus, Machine};
    const UNIT: u32 = 0x0203_0000;
    const AP: u32 = UNIT + 0x41;

    let root = tempfile::tempdir().unwrap();
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let tune = |cost| {
        serde_json::json!({"race_edits":{"0001":{"key":"human-ap","data":{"ability_ap":{"0001":cost}}}}})
    };
    let stock = write_mod(root.path(), "balance", "", tune(120));
    let competing = write_mod(root.path(), "competing", "", tune(130));
    assert!(resolve(&[stock.clone(), competing]).err().unwrap().contains("both claim"));
    let mut invalid = tune(123);
    let broken = write_mod(root.path(), "broken", "", invalid.clone());
    assert!(resolve(&[broken.clone()]).unwrap().build(&rom).err().unwrap().contains("multiple of 10"));
    invalid["race_edits"]["0001"]["data"]["ability_ap"] = serde_json::json!({"0000":100});
    write_mod(root.path(), "broken", "", invalid);
    assert!(resolve(&[broken]).unwrap().build(&rom).err().unwrap().contains("ability row"));

    let mut added = race();
    added["races"]["0024"]["data"]["ability_ap"] = serde_json::json!({"0001":40});
    added["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    let library = write_mod(root.path(), "library", "", added);
    let compile = |paths: &[PathBuf]| {
        std::sync::Arc::new(AssetPack::decode(&resolve(paths).unwrap().build(&rom).unwrap()).unwrap())
    };
    let stock_pack = compile(std::slice::from_ref(&stock));
    assert!(stock_pack.race_binding().is_none());
    assert_eq!(stock_pack.segments().collect::<Vec<_>>(), [(0x6df5c3, &[12][..])]);
    let both = compile(&[stock, library.clone()]);
    assert_eq!(both.race_binding(), compile(&[library]).race_binding());

    let start = |pack| {
        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(pack).unwrap();
        machine
    };
    let mut control = start(None);
    let mut stock_edit = start(Some(stock_pack));
    let mut combined = start(Some(both));
    let award = |machine: &mut Machine, race, before: u8| {
        const STACK: u32 = 0x0300_7d00;
        const RESULTS: u32 = 0x0203_1000;
        machine.bus.write8(UNIT + 6, race);
        machine.bus.write8(AP, before);
        let award = machine.bus.read32(0x0804_b01c);
        machine.bus.write8(award, 1);
        let result = machine.bus.read32(0x0804_b020);
        machine.bus.write32(result, RESULTS);
        machine.bus.write32(STACK + 0x5c, 0);
        machine.cpu.regs = [0; 16];
        machine.cpu.regs[4] = u32::from(before);
        machine.cpu.regs[6] = 1;
        machine.cpu.regs[7] = AP;
        machine.cpu.regs[8] = UNIT;
        machine.cpu.regs[13] = STACK;
        machine.cpu.cpsr = 0xbf;
        run_campaign_to(machine, 0x0804_af26, 0x0804_af8a);
        machine.bus.read8(AP)
    };
    assert_eq!(award(&mut control, 1, 9), 0x80 | 10);
    for machine in [&mut stock_edit, &mut combined] {
        assert_eq!(award(machine, 1, 9), 10);
        assert_eq!(award(machine, 1, 11), 0x80 | 12);
    }
    assert_eq!(award(&mut combined, 24, 2), 3);
    assert_eq!(award(&mut combined, 24, 3), 0x80 | 4);
}

const TEST_PORTRAIT_COLOR: u16 = 0x10be;

fn compile_class_art_fixture() -> (Vec<u8>, std::sync::Arc<AssetPack>) {
    compile_class_art_fixture_with(race())
}

fn compile_class_art_fixture_with(mut data: serde_json::Value) -> (Vec<u8>, std::sync::Arc<AssetPack>) {
    use gba_core::rom_data::portrait_assets;
    use serde_json::json;

    let root = tempfile::tempdir().unwrap();
    let art = write_mod(root.path(), "art", "", serde_json::Value::Null);
    let sprite = art.join("graphics/new_sprites/art");
    fs::create_dir_all(&sprite).unwrap();
    let animated = |signals: &[u8]| {
        let steps: Vec<_> = std::iter::once(json!({"frame":0,"time":8}))
            .chain(signals.iter().map(|signal| json!({"signal":signal,"time":1}))).collect();
        json!({"front":steps,"back":steps})
    };
    let mut actions = serde_json::Map::new();
    actions.insert("00".into(), animated(&[]));
    actions.insert("02".into(), animated(&[2]));
    actions.insert("12".into(), animated(&[2, 1, 0, 3]));
    actions.insert("26".into(), animated(&[2, 0, 3]));
    for action in ["01", "03", "05", "17", "18"] {
        actions.insert(action.into(), json!({"same_as":"00"}));
    }
    for action in [13, 14, 15, 20, 21, 22, 23, 24, 25, 29, 30, 31] {
        actions.insert(format!("{action:02}"), json!({"same_as":"12"}));
    }
    for action in ["27", "28"] {
        actions.insert(action.into(), json!({"same_as":"26"}));
    }
    let sheet = json!({"frame_size":[8,8],"origin":[0,0],"actions":actions}).to_string();
    for (name, pixel) in [("land", 1), ("water", 2)] {
        let image = portrait_assets::Image {
            width: 8,
            height: 8,
            colors: vec![[0, 0, 0], [255, 0, 0], [0, 0, 255]],
            pixels: vec![pixel; 64],
        };
        fs::write(sprite.join(format!("{name}.png")), crate::asset_images::encode(&image).unwrap()).unwrap();
        fs::write(sprite.join(format!("{name}.json")), &sheet).unwrap();
    }
    let portrait = art.join("graphics/new_portraits/art");
    fs::create_dir_all(&portrait).unwrap();
    let mut image = portrait_assets::Image {
        width: portrait_assets::WIDTH,
        height: portrait_assets::HEIGHT,
        colors: vec![[0, 0, 0], [248, 40, 32]],
        pixels: vec![0; portrait_assets::WIDTH * portrait_assets::HEIGHT],
    };
    for row in image.pixels.chunks_exact_mut(portrait_assets::WIDTH).skip(32).take(64) {
        row[24..40].fill(1);
    }
    fs::write(portrait.join("face.png"), crate::asset_images::encode(&image).unwrap()).unwrap();

    if data["jobs"]["0116"].is_null() {
        data["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    }
    let starter_job = format!("library:{}", data["jobs"]["0116"]["key"].as_str().unwrap());
    let style = &mut data["jobs"]["0116"]["data"];
    style["sprite"] = "art:land".into();
    style["alternate_sprite"] = "art:water".into();
    style["portrait"] = "art:face".into();
    data["starter"] = json!({"job":starter_job,"level":4});
    let job = write_mod(root.path(), "library", "after = [\"art\"]\n", data.clone());
    assert!(resolve(&[art.clone(), job]).err().unwrap().contains("required mod"));
    let job = write_mod(root.path(), "library", "requires = [\"art\"]\n", data);
    let paths = [art, job];
    let profile = resolve(&paths).unwrap();
    let rom_path = std::env::var("FFTA_STATE_TEST_ROM").unwrap();
    let dataset_path = std::env::var("FFTA_CHARACTER_DATASET").unwrap();
    let rom = fs::read(&rom_path).unwrap();
    assert!(profile.build(&rom).err().unwrap().contains("--dataset"));
    let output = root.path().join("race.pack");
    let mut args = vec!["build-race-probe".to_string(), rom_path, "--dataset".into(), dataset_path];
    args.extend(paths.iter().map(|path| path.to_str().unwrap().to_string()));
    args.push(output.to_str().unwrap().to_string());
    crate::assets::cmd(&args).unwrap();
    let pack = std::sync::Arc::new(AssetPack::decode(&fs::read(output).unwrap()).unwrap());
    (rom, pack)
}

#[test]
#[ignore = "requires authenticated EUR ROM and dataset via FFTA_STATE_TEST_ROM and FFTA_CHARACTER_DATASET"]
fn additional_job_uses_named_sprites_and_portrait_through_guest_readers() {
    use gba_core::{rom_data::{portrait_assets, sprite_assets, unit_obj_initial_pose::PIXEL_BASE}, Bus, Machine};

    const UNIT: u32 = 0x0203_0000;
    const BUFFER: u32 = 0x0202_e000;

    let (rom, pack) = compile_class_art_fixture();
    let mut stock = Machine::new(rom.clone());
    let original_sprite = call_campaign(&mut stock, 0x0802_2174, [0; 3]);
    let mut machine = Machine::new(rom);
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    boot_campaign(&mut machine);
    assert_eq!(call_campaign(&mut machine, 0x0802_2174, [0; 3]), original_sprite);

    machine.bus.write8(UNIT + 4, 1);
    machine.bus.write8(UNIT + 5, 116);
    machine.bus.write8(UNIT + 6, 24);
    machine.bus.write8(UNIT + 7, 116);
    for (getter, index, tile) in [(0x0802_33a8, 0, 0x11), (0x0802_33d8, 1, 0x22)] {
        let sheet = call_campaign(&mut machine, getter, [UNIT, BUFFER, 0]);
        assert_eq!(sheet, sprite_assets::COUNT as u32 + index);
        let action = call_campaign(&mut machine, 0x0802_2174, [sheet, 0, 0]);
        let sequence = machine.bus.read32(action);
        let pixels = 0x0800_0000 + PIXEL_BASE + machine.bus.read32(sequence + 4);
        assert!((0..32).all(|offset| machine.bus.read8(pixels + offset) == tile));
    }
    let palette = call_campaign(&mut machine, 0x080c_f1f0, [UNIT, 1, 0]);
    assert_eq!(palette, portrait_assets::PALETTE_COUNT as u32);
    for offset in 0..4096 {
        machine.bus.write8(BUFFER + offset, 0);
    }
    call_campaign(&mut machine, 0x080c_f298, [BUFFER, UNIT, 0]);
    assert_eq!((0..4096).filter(|&offset| machine.bus.read8(BUFFER + offset) == 97).count(), 1024);
    call_campaign(&mut machine, 0x080c_f304, [BUFFER, palette, 0]);
    assert!((0..48).any(|color| machine.bus.read16(BUFFER + 2 * color) == TEST_PORTRAIT_COLOR));
}

#[test]
#[ignore = "requires the private EUR ROM, dataset, Giza and Party checkpoints"]
fn added_job_art_appears_in_deployment_and_unit_details() {
    use gba_core::{
        ffta_units::{CLAN_UNITS, SLOT_STRIDE},
        rom_data::sprite_assets,
        Bus, Machine,
    };

    const MEMBER: u32 = CLAN_UNITS + 6 * SLOT_STRIDE;
    const SHEET: u32 = sprite_assets::COUNT as u32;
    let (rom, pack) = compile_class_art_fixture();
    let mut origin = Machine::new(rom.clone());
    origin.bus.set_asset_pack(Some(pack.clone())).unwrap();
    boot_campaign(&mut origin);
    origin.bus.write8(0x0200_1f6e, 0);
    call_campaign(&mut origin, 0x0800_97f0, [0; 3]);
    let unit: Vec<_> = (0..SLOT_STRIDE).map(|i| origin.bus.read8(MEMBER + i)).collect();
    assert_eq!(&unit[4..8], [1, 116, 24, 116]);

    let load = |name, destination| {
        let checkpoint = fs::read(std::env::var_os(name).unwrap()).unwrap();
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &checkpoint).unwrap();
        // Install the pack and its genuine starter on a borrowed test checkpoint.
        let (frames, clock) = (machine.bus.frames, machine.bus.clock);
        machine.bus.frames = 0;
        machine.bus.clock = 0;
        machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
        machine.bus.frames = frames;
        machine.bus.clock = clock;
        for (i, &byte) in unit.iter().enumerate() {
            machine.bus.write8(destination + i as u32, byte);
        }
        machine.bus.write8(0x0200_20e4, 0x80);
        machine
    };
    let mut battle = load("FFTA_CLAN_DEPLOYMENT_STATE", MEMBER);
    let inputs = [
        (1, 200), (1, 180), (1, 130), (1, 130), (2, 100), (4, 120), (2, 80),
        (0x20, 55), (1, 55), (1, 65),
    ];
    let mut confirmed = false;
    let mut actor = None;
    let mut requested_sheet = false;
    let mut uploaded = false;
    'deployment: for (key, release) in inputs {
        for (held, frames) in [(key, 3), (0, release)] {
            battle.bus.keys = 0x3ff ^ held;
            for _ in 0..frames {
                battle.bus.frame_ready = false;
                for _ in 0..1_000_000 {
                    let regs = battle.cpu.regs;
                    match regs[15] {
                        0x080b_d0c4 if regs[1] == MEMBER => confirmed = true,
                        0x0809_b824 if confirmed && battle.bus.read32(regs[5]) == MEMBER => {
                            assert_eq!(regs[0], SHEET);
                            actor = Some(regs[5]);
                        }
                        0x0802_2174 if actor.is_some() && regs[0] == SHEET => {
                            requested_sheet = true;
                        }
                        _ => {}
                    }
                    battle.step();
                    if battle.bus.frame_ready {
                        break;
                    }
                }
                assert!(battle.bus.frame_ready);
                if requested_sheet && battle.bus.vram[0x10000..0x18000]
                    .chunks_exact(32).any(|tile| tile == [0x11; 32])
                {
                    uploaded = true;
                    break 'deployment;
                }
            }
        }
    }
    assert!(confirmed && requested_sheet && uploaded, "deployment must upload the selected custom sheet");

    let mut party = load("FFTA_RACE_MENU_STATE", CLAN_UNITS);
    let mut requested_portrait = false;
    let mut calls = BTreeSet::new();
    let mut painted = false;
    'details: for (key, frames) in [(0, 30), (8, 3), (0, 90), (1, 3), (0, 150), (1, 3), (0, 150)] {
        party.bus.keys = 0x3ff ^ key;
        for _ in 0..frames {
            party.bus.frame_ready = false;
            for _ in 0..1_000_000 {
                let regs = party.cpu.regs;
                if matches!(regs[15], 0x080c_f1f0 | 0x080c_f238 | 0x080c_f27c | 0x080c_f298 | 0x080c_f2e4 | 0x080c_f304 | 0x080c_f358 | 0x080c_f398) {
                    calls.insert((regs[15], regs[0], regs[1]));
                }
                requested_portrait |= match regs[15] {
                    0x080c_f238 => regs[0] == CLAN_UNITS,
                    0x080c_f298 => regs[1] == CLAN_UNITS,
                    _ => false,
                };
                party.step();
                if party.bus.frame_ready {
                    break;
                }
            }
            assert!(party.bus.frame_ready);
            if requested_portrait && party.bus.framebuffer.iter()
                .filter(|&&pixel| pixel == TEST_PORTRAIT_COLOR).count() >= 32
            {
                painted = true;
                break 'details;
            }
        }
    }
    if !painted {
        for (pc, r0, r1) in calls {
            println!("portrait {pc:08x} r0 {r0:08x} r1 {r1:08x}");
        }
        if let Some(directory) = std::env::var_os("FFTA_VALIDATION_WORK") {
            let mut image = b"P6\n240 160\n255\n".to_vec();
            for pixel in &party.bus.framebuffer {
                image.extend([0,5,10].map(|shift| (((pixel >> shift) & 31) * 255 / 31) as u8));
            }
            fs::write(Path::new(&directory).join("party.ppm"), image).unwrap();
        }
    }
    assert!(requested_portrait && painted, "the unit menu must render the custom portrait");
}

#[test]
#[ignore = "requires private EUR ROM and Party checkpoint"]
fn party_image_follows_the_added_active_job() {
    use gba_core::{ffta_units::CLAN_UNITS, rom_data::portrait_assets::Image, Bus, Machine};

    const OBJ: usize = 0x11000;
    const IMAGE_BYTES: usize = 640;

    let root = tempfile::tempdir().unwrap();
    let art = write_mod(root.path(), "art", "", serde_json::Value::Null);
    let graphics = art.join("graphics/party_images/art");
    fs::create_dir_all(&graphics).unwrap();
    for (name, pixel) in [("scout", 2), ("guard", 3)] {
        let image = Image { width: 32, height: 40, colors: vec![[0, 0, 0]; 4], pixels: vec![pixel; 32 * 40] };
        fs::write(graphics.join(format!("{name}.png")), crate::asset_images::encode(&image).unwrap()).unwrap();
    }
    let mut data = race();
    data["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    data["jobs"]["0117"] = job("0117", "guard", 4, None)["jobs"]["0117"].clone();
    data["jobs"]["0116"]["data"]["party_image"] = "art:scout".into();
    data["jobs"]["0117"]["data"]["party_image"] = "art:guard".into();
    let library = write_mod(root.path(), "library", "after = [\"art\"]\n", data.clone());
    assert!(resolve(&[art.clone(), library]).err().unwrap().contains("required mod"));
    let library = write_mod(root.path(), "library", "requires = [\"art\"]\n", data);

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let checkpoint = fs::read(std::env::var_os("FFTA_RACE_MENU_STATE").unwrap()).unwrap();
    let bytes = resolve(&[art, library]).unwrap().build(&rom).unwrap();
    let pack = std::sync::Arc::new(AssetPack::decode(&bytes).unwrap());
    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &checkpoint).unwrap();
    let (frames, clock) = (machine.bus.frames, machine.bus.clock);
    machine.bus.frames = 0;
    machine.bus.clock = 0;
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    machine.bus.frames = frames;
    machine.bus.clock = clock;
    machine.bus.write8(CLAN_UNITS + 6, 24);
    machine.bus.write8(CLAN_UNITS + 7, 116);
    machine.bus.write8(CLAN_UNITS + 0x34, 142);

    let input = |machine: &mut Machine, key, wait| {
        for (held, frames) in [(key, 3), (0, wait)] {
            machine.bus.keys = 0x3ff ^ held;
            for _ in 0..frames {
                machine.run_frame(1_000_000);
                assert!(machine.bus.frame_ready);
            }
        }
    };
    for (key, wait) in [(0, 27), (8, 90), (1, 150)] {
        input(&mut machine, key, wait);
    }
    assert_eq!(machine.bus.vram[OBJ..OBJ + IMAGE_BYTES], [0x22; IMAGE_BYTES]);

    for (key, wait) in [(1, 80), (0x80, 40), (0x80, 40), (1, 100), (0x20, 45), (1, 90)] {
        input(&mut machine, key, wait);
    }
    assert_eq!(machine.bus.read8(CLAN_UNITS + 7), 117);
    machine.bus.vram[OBJ..OBJ + IMAGE_BYTES].fill(0);
    call_campaign(&mut machine, 0x0808_a920, [0; 3]);
    assert_eq!(machine.bus.vram[OBJ..OBJ + IMAGE_BYTES], [0x33; IMAGE_BYTES]);
}

#[test]
#[ignore = "requires an authenticated EUR ROM via FFTA_STATE_TEST_ROM"]
fn stock_and_added_races_use_independent_ability_assignments() {
    use gba_core::{Bus, Machine};
    use serde_json::json;

    const UNIT: u32 = 0x0203_0000;
    const DESCRIPTOR: u32 = 0x080d_0ed4;
    const REACTION: u32 = 0x080d_0f28;

    let root = tempfile::tempdir().unwrap();
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let banks = conditional_descriptor_banks::Catalog::from_rom(&rom).unwrap().decoded;

    let mut definition = json!({
        "race_edits": {"0001": {"key":"human-lessons", "data": {
            "ability_assignments": {"0020":{"race":2,"row":20}}
        }}}
    });
    let stock = write_mod(root.path(), "balance", "", definition.clone());
    definition["race_edits"]["0001"]["data"]["ability_assignments"]["0020"]["row"] = 1.into();
    let invalid = write_mod(root.path(), "invalid", "", definition);
    assert!(resolve(&[invalid]).unwrap().build(&rom).err().unwrap().contains("same ability kind"));

    let mut added = race();
    added["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    added["races"]["0024"]["data"]["ability_assignments"] = json!({
        "0001":{"race":2,"row":12}
    });
    added["races"]["0024"]["data"]["ability_ap"] = json!({"0001":70});
    let library = write_mod(root.path(), "library", "", added);
    let compile = |paths: &[PathBuf]| {
        std::sync::Arc::new(AssetPack::decode(&resolve(paths).unwrap().build(&rom).unwrap()).unwrap())
    };
    let stock_edit = compile(std::slice::from_ref(&stock));
    assert!(stock_edit.race_binding().is_none());
    let combined = compile(&[stock, library.clone()]);
    assert_eq!(combined.race_binding(), compile(&[library]).race_binding());

    let inspect = |pack, race, wanted_reaction, wanted_action: &[u8]| {
        let mut machine = Machine::new(rom.clone());
        machine.bus.set_asset_pack(pack).unwrap();
        machine.bus.write8(UNIT + 6, race);
        machine.bus.write8(UNIT + 0x3a, 20);
        assert_eq!(call_campaign(&mut machine, REACTION, [UNIT, 0, 0]), wanted_reaction);
        let row = call_campaign(&mut machine, DESCRIPTOR, [u32::from(race), 1, 0]);
        let descriptor: Vec<_> = (0..8).map(|offset| machine.bus.read8(row + offset)).collect();
        assert_eq!(descriptor, wanted_action);
        let reaction = call_campaign(&mut machine, DESCRIPTOR, [u32::from(race), 20, 0]);
        assert_eq!(machine.bus.read8(reaction + 6), 2);
        assert_eq!(machine.bus.read8(reaction + 7), banks.banks[0].records[20].byte7);
    };
    let original = banks.banks[0].records[1].bytes();
    let mut replacement = banks.banks[1].records[12].bytes();
    replacement[7] = 7;

    inspect(None, 1, 5, &original);
    inspect(Some(stock_edit), 1, 12, &original);
    inspect(Some(combined.clone()), 1, 12, &original);
    inspect(Some(combined), 24, 5, &replacement);
}

#[test]
#[ignore = "requires an authenticated EUR ROM, dataset and the original F09 Action state"]
fn added_class_casts_its_assigned_cure_through_the_original_action_menu() {
    use serde_json::json;

    const LESSON: u8 = 65;
    let mut definition = race();
    definition["races"]["0024"]["data"] = json!({
        "template": 4,
        "ability_assignments": {"0065": {"race": 1, "row": 58}}
    });
    let mut jobs = job("0116", "healer", 34, None);
    jobs["jobs"]["0116"]["data"]["first_ability"] = LESSON.into();
    jobs["jobs"]["0116"]["data"]["last_ability"] = LESSON.into();
    definition["jobs"] = jobs["jobs"].take();
    let (rom, pack) = compile_class_art_fixture_with(definition);
    replay_cure_lesson(rom, pack, 1, 6, None);
}

fn write_ability_mod(root: &Path, id: &str, requires: &str, mut data: serde_json::Value) -> PathBuf {
    let path = write_mod(root, id, requires, serde_json::Value::Null);
    data["schema"] = PUBLIC_SCHEMA.into();
    fs::write(path.join(FILE), data.to_string()).unwrap();
    let manifest = path.join("mod.toml");
    let source = fs::read_to_string(&manifest).unwrap();
    fs::write(manifest, source.replace("api = 19", "api = 21")).unwrap();
    path
}

#[test]
fn authored_ability_links_require_api_and_the_defining_dependency() {
    use serde_json::json;

    let root = tempfile::tempdir().unwrap();
    let action = json!({"abilities":{"0512":{"key":"field-cure","data":{
        "template":1,"name":"Field Cure","mp_cost":3
    }}}});
    let spells = write_ability_mod(root.path(), "spells", "", action.clone());
    let mut definition = race();
    definition["races"]["0024"]["data"]["ability_links"] = json!({"0065":"spells:field-cure"});
    definition["jobs"] = job("0116", "healer", 2, None)["jobs"].clone();
    let library = write_ability_mod(root.path(), "library", "after = [\"spells\"]\n", definition.clone());
    assert!(resolve(&[spells.clone(), library]).err().unwrap().contains("required mod"));

    let library = write_ability_mod(root.path(), "library", "requires = [\"spells\"]\n", definition.clone());
    let resolved = resolve(&[library.clone(), spells.clone()]).unwrap();
    assert_eq!(resolved.ability_links[&(24, 65)], 512);
    assert_eq!(resolved.abilities[&512].owner.mod_id, "spells");
    let mut old = super::super::Manifest::default();
    old.api = 20;
    assert!(check_install(&fs::read(spells.join(FILE)).unwrap(), &old)
        .unwrap_err().contains("needs mod API 21"));
    assert!(check_install(&fs::read(library.join(FILE)).unwrap(), &old)
        .unwrap_err().contains("needs mod API 21"));

    definition["races"]["0024"]["data"]["ability_assignments"] = json!({"0065":{"race":1,"row":58}});
    let library = write_ability_mod(root.path(), "library", "requires = [\"spells\"]\n", definition);
    assert!(resolve(&[library, spells]).err().unwrap().contains("either a stock assignment or an authored link"));
}

#[test]
#[ignore = "requires an authenticated EUR ROM, dataset and original F09 Action state"]
fn authored_ability_id_casts_through_the_original_action_menu() {
    use gba_core::Machine;
    use serde_json::json;

    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["races"]["0024"]["data"] = json!({
        "template": 4,
        "ability_ap": {"0065": 40},
        "ability_links": {"0065": "library:field-cure"}
    });
    let mut jobs = job("0116", "healer", 34, None);
    jobs["jobs"]["0116"]["data"]["first_ability"] = 65.into();
    jobs["jobs"]["0116"]["data"]["last_ability"] = 65.into();
    definition["jobs"] = jobs["jobs"].take();
    definition["abilities"] = json!({"0512":{"key":"field-cure","data":{
        "template":1,"name":"Field Cure","mp_cost":3
    }}});

    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset_path = PathBuf::from(std::env::var_os("FFTA_CHARACTER_DATASET").unwrap());
    let dataset = Dataset::open(&dataset_path).unwrap();
    let name = dataset.sources().entry_count(text_assets::Table::Strings(text_assets::NAMES), 0) as u16;
    let compile = |definition| {
        let folder = write_ability_mod(root.path(), "library", "", definition);
        let mut machine = Machine::new(rom.clone());
        crate::assets::attach(&mut machine, &[folder], Some(&dataset_path), false).unwrap();
        machine.bus.asset_pack().unwrap().clone()
    };
    let pack = compile(definition.clone());
    assert!(pack.uses_stock_race_transport());
    definition["abilities"]["0512"]["data"]["mp_cost"] = 4.into();
    let balanced = compile(definition.clone());
    assert_eq!(pack.race_binding(), balanced.race_binding());
    assert_ne!(pack.id(), balanced.id());
    definition["races"]["0024"]["data"]["ability_links"] = json!({});
    assert_ne!(pack.race_binding(), compile(definition).race_binding());
    replay_cure_lesson(rom, pack, u32::from(metadata28::FIRST_AUTHORED_ABILITY_ID), 3, Some(name));
}

#[test]
#[ignore = "requires an authenticated EUR ROM, dataset and the E464 Action checkpoint"]
fn authored_white_magic_casts_through_the_original_action_menu() {
    use gba_core::{Bus, Machine};
    use serde_json::json;

    const ACTOR: u32 = 0x0202_25f4;
    const ADDED_RACE: u8 = 24;
    const ADDED_JOB: u8 = 116;
    const FIRST_ID: u16 = metadata28::FIRST_AUTHORED_ABILITY_ID;

    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["races"]["0024"]["data"] = json!({
        "template": 4,
        "ability_links": {"0040": "library:field-shell", "0041": "library:field-protect"}
    });
    definition["jobs"] = job("0116", "white-mage", 34, None)["jobs"].clone();
    definition["jobs"]["0116"]["data"]["first_ability"] = 40.into();
    definition["jobs"]["0116"]["data"]["last_ability"] = 41.into();
    definition["abilities"] = json!({
        "0512":{"key":"field-shell","data":{"template":8,"name":"Field Shell","mp_cost":14}},
        "0513":{"key":"field-protect","data":{"template":9,"name":"Field Protect","mp_cost":18}}
    });
    definition["races"]["0024"]["data"]["ability_links"]["0042"] = "library:efficient-casting".into();
    for (offset, template) in std::iter::once(10)
        .chain(STOCK_SUPPORT_IDS.into_iter().filter(|&id| id != 10)).enumerate()
    {
        definition["abilities"][format!("{:04}", usize::from(FIRST_AUTHORED_SUPPORT_ID) + offset)] = json!({
            "key": if template == 10 { "efficient-casting".into() } else { format!("support-{template}") },
            "data":{"kind":"support","template":template,"name":"Efficient Casting"}
        });
    }
    let folder = write_ability_mod(root.path(), "library", "", definition);
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset_path = PathBuf::from(std::env::var_os("FFTA_CHARACTER_DATASET").unwrap());
    let dataset = Dataset::open(&dataset_path).unwrap();
    let first_name = dataset.sources().entry_count(text_assets::Table::Strings(text_assets::NAMES), 0) as u16;
    let support_name = first_name + 2;
    let checkpoint = fs::read(std::env::var_os("FFTA_WANDA_ACTION").unwrap()).unwrap();
    let mut desktop = Machine::new(rom.clone());
    crate::assets::attach(&mut desktop, &[folder], Some(&dataset_path), false).unwrap();
    let pack = desktop.bus.asset_pack().unwrap().clone();
    assert!(pack.uses_stock_race_transport());
    let lesson = call_campaign(&mut desktop, 0x080d_0ed4, [24, 42, 0]);
    assert_eq!(desktop.bus.read16(lesson), support_name);
    assert_eq!(desktop.bus.read16(lesson + 2), 229);
    assert_eq!(desktop.bus.read16(lesson + 4), 10);
    assert_eq!(desktop.bus.read8(lesson + 6), 3);
    for (offset, template, task_entry, support_row, expected_mp) in [
        (0, 8, 0x0839_97f0, 52, 7),
        (0, 8, 0x0839_97f0, 42, 7),
        (0, 8, 0x0839_97f0, 0, 14),
        (1, 9, 0x0839_97f8, 52, 9),
    ] {
        let ability = FIRST_ID + offset;
        let name = first_name + offset;
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &checkpoint).unwrap();
        assert_eq!(machine.bus.frames, 7529);
        let unit = machine.bus.read32(ACTOR);
        assert_eq!(machine.bus.read8(unit + 6), 4);
        for row in [40, 41] {
            assert_ne!(machine.bus.read8(unit + 0x40 + row) & 0x80, 0);
        }
        let mp = machine.bus.read16(unit + 0x1c);
        // The EUR live-status byte stores Shell and Protect in bits 0 and 1.
        let status_mask = 1u8 << offset;
        let duration_address = unit + 0xdd + u32::from(offset);
        assert_eq!(machine.bus.read8(unit + 0xeb) & status_mask, 0);
        assert_eq!(machine.bus.read8(duration_address), 0);
        let (frames, clock) = (machine.bus.frames, machine.bus.clock);
        machine.bus.frames = 0;
        machine.bus.clock = 0;
        machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
        machine.bus.frames = frames;
        machine.bus.clock = clock;
        machine.bus.write8(unit + 5, ADDED_JOB);
        machine.bus.write8(unit + 6, ADDED_RACE);
        machine.bus.write8(unit + 7, ADDED_JOB);
        machine.bus.write8(unit + 0x3b, support_row);
        if support_row == 42 {
            machine.bus.write8(unit + 0x40 + 42, 0x80);
        }

        let mut reads_name = false;
        let mut forecasts = BTreeSet::new();
        let mut authored_dispatch = false;
        let mut effect = false;
        let mut status_duration = 0;
        let mut reads_support = false;
        let mut play = |machine: &mut Machine, steps: &[(u16, u32)]| {
            for &(keys, count) in steps {
                machine.bus.keys = keys;
                for _ in 0..count {
                    machine.bus.frame_ready = false;
                    for _ in 0..1_000_000 {
                        let r = machine.cpu.regs;
                        reads_support |= r[15] == 0x080d_0f60 && r[0] == unit;
                        reads_name |= r[15] == 0x0801_6588 && r[0] == u32::from(name);
                        if r[15] == 0x0813_1820 && r[0] == unit && r[1] == unit {
                            forecasts.insert(r[2]);
                        }
                        authored_dispatch |= r[15] == 0x080d_07a4 && r[0] == u32::from(ability) && r[1] == 32;
                        effect |= r[15] == 0x080d_7062 && r[0] == task_entry;
                        machine.step();
                        if machine.bus.frame_ready {
                            break;
                        }
                    }
                    assert!(machine.bus.frame_ready);
                    if machine.bus.read8(unit + 0xeb) & status_mask != 0 {
                        status_duration = status_duration.max(machine.bus.read8(duration_address));
                    }
                }
            }
        };
        // Open the added class's command, then navigate to Shell or Protect.
        play(&mut machine, &[(0x37f, 8), (0x3ff, 8), (0x3fe, 8), (0x3ff, 40)]);
        if offset != 0 {
            play(&mut machine, &[(0x37f, 8), (0x3ff, 8)]);
        }
        play(&mut machine, &[(0x3fe, 8), (0x3ff, 40), (0x3fe, 8), (0x3ff, 40)]);
        assert_eq!(machine.bus.read16(unit + 0x1c), mp);
        play(&mut machine, &[(0x3fe, 8), (0x3ff, 24), (0x3fe, 8), (0x3ff, 400)]);
        let after = machine.bus.read16(unit + 0x1c);
        println!("Template {template}: ability {ability}, forecasts {forecasts:?}, name={reads_name}, dispatch={authored_dispatch}, effect={effect}, status duration={status_duration}, support row={support_row}, MP {mp}->{after}");
        assert!(reads_name && forecasts.contains(&u32::from(ability)) && authored_dispatch && effect);
        assert!(reads_support);
        assert_eq!(mp.checked_sub(after), Some(expected_mp));
        assert_eq!(status_duration, 3, "the original effect must apply its three-turn status");
    }
}

#[test]
#[ignore = "requires an authenticated EUR ROM, dataset and E130 Montblanc checkpoint"]
fn authored_firaga_power_changes_damage_through_the_original_action_menu() {
    use gba_core::{Bus, Machine};
    use serde_json::json;

    const ACTOR: u32 = 0x0202_28c4;
    const STIN: u32 = 0x0200_32dc;
    const TARGET_HP: u16 = 300;
    const STOCK_FIRAGA: u16 = 25;
    const ADDED_RACE: u8 = 24;
    const ADDED_JOB: u8 = 116;
    const ID: u16 = metadata28::FIRST_AUTHORED_ABILITY_ID;
    const FIRAGA_TASK: u32 = 0x0839_9878;

    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["races"]["0024"]["data"] = json!({
        "template": 5,
        "ability_links": {"0068": "library:field-firaga"}
    });
    definition["jobs"] = job("0116", "black-mage", 42, None)["jobs"].clone();
    definition["abilities"] = json!({
        "0512":{"key":"field-firaga","data":{"template":25,"name":"Field Firaga","mp_cost":12}}
    });
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset_path = PathBuf::from(std::env::var_os("FFTA_CHARACTER_DATASET").unwrap());
    let checkpoint = fs::read(std::env::var_os("FFTA_MONTBLANC_ACTION").unwrap()).unwrap();
    let dataset = Dataset::open(&dataset_path).unwrap();
    let name = dataset.sources().entry_count(text_assets::Table::Strings(text_assets::NAMES), 0) as u16;
    let compile = |definition| {
        let folder = write_ability_mod(root.path(), "library", "", definition);
        let mut desktop = Machine::new(rom.clone());
        crate::assets::attach(&mut desktop, &[folder], Some(&dataset_path), false).unwrap();
        desktop.bus.asset_pack().unwrap().clone()
    };
    let default = compile(definition.clone());
    definition["abilities"]["0512"]["data"]["power"] = 20.into();
    let tuned = compile(definition);
    assert_eq!(default.race_binding(), tuned.race_binding());
    assert_ne!(default.id(), tuned.id());

    let replay = |pack: Option<_>, ability: u16, expected_power, cost| {
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &checkpoint).unwrap();
        assert_eq!(machine.bus.frames, 23022);
        let unit = machine.bus.read32(ACTOR);
        assert_eq!(unit, 0x0200_0188, "Montblanc must be the acting unit");
        assert_eq!(machine.bus.read8(unit + 7), 42);
        let mp = machine.bus.read16(unit + 0x1c);
        assert_eq!(machine.bus.read16(STIN + 0x18), 194);
        // Keep the original setup and target, with enough HP to avoid clamping damage at zero.
        machine.bus.write16(STIN + 0x18, TARGET_HP);
        machine.bus.write16(STIN + 0x1a, TARGET_HP);
        if let Some(pack) = pack {
            let (frames, clock) = (machine.bus.frames, machine.bus.clock);
            machine.bus.frames = 0;
            machine.bus.clock = 0;
            machine.bus.set_asset_pack(Some(pack)).unwrap();
            machine.bus.frames = frames;
            machine.bus.clock = clock;
            machine.bus.write8(unit + 5, ADDED_JOB);
            machine.bus.write8(unit + 6, ADDED_RACE);
            machine.bus.write8(unit + 7, ADDED_JOB);
        }
        let mut name_read = false;
        let mut effect = false;
        let mut power_read = false;
        let mut forecasts_stin = false;
        let mut play = |machine: &mut Machine, steps: &[(u16, u32)], forecast: bool| {
            for &(keys, count) in steps {
                machine.bus.keys = keys;
                for _ in 0..count {
                    machine.bus.frame_ready = false;
                    for _ in 0..1_000_000 {
                        let r = machine.cpu.regs;
                        name_read |= r[15] == 0x0801_6588 && r[0] == u32::from(name);
                        effect |= r[15] == 0x080d_7062 && r[0] == FIRAGA_TASK;
                        power_read |= r[15] == 0x080d_07a4 && r[0] == u32::from(ability) && r[1] == 33;
                        forecasts_stin |= forecast && r[15] == 0x0813_1820
                            && r[0] == unit && r[1] == STIN && r[2] == u32::from(ability);
                        machine.step();
                        if machine.bus.frame_ready {
                            break;
                        }
                    }
                    assert!(machine.bus.frame_ready);
                }
            }
        };
        // Open Action, select Black Magic, and choose its third learned spell.
        play(&mut machine, &[
            (0x3fe, 6), (0x3ff, 30), (0x37f, 6), (0x3ff, 30),
            (0x3fe, 6), (0x3ff, 30), (0x37f, 6), (0x3ff, 30),
            (0x37f, 6), (0x3ff, 30), (0x3fe, 6), (0x3ff, 120),
        ], false);
        // Select Stin, preview, confirm the target, and accept the Do it prompt.
        play(&mut machine, &[
            (0x3bf, 6), (0x3ff, 30), (0x3bf, 6), (0x3ff, 30),
            (0x3df, 6), (0x3ff, 30),
        ], false);
        play(&mut machine, &[(0x3fe, 6), (0x3ff, 120)], true);
        assert_eq!(machine.bus.read16(unit + 0x1c), mp);
        play(&mut machine, &[(0x3fe, 6), (0x3ff, 120), (0x3fe, 6), (0x3ff, 600)], true);

        let after = machine.bus.read16(unit + 0x1c);
        let hp = machine.bus.read16(STIN + 0x18);
        println!("Firaga {ability}, power {expected_power}, MP {mp}->{after}, task={effect}, forecast={forecasts_stin}, power lookup={power_read}, target HP={TARGET_HP}->{hp}");
        assert!(ability == STOCK_FIRAGA || name_read);
        assert!(effect && power_read && forecasts_stin);
        assert_eq!(mp.checked_sub(after), Some(cost));
        assert!((1..TARGET_HP).contains(&hp), "Firaga must deal damage without depleting the target's HP");
        TARGET_HP - hp
    };

    let original = replay(None, STOCK_FIRAGA, 50, 24);
    let cloned = replay(Some(default), ID, 50, 12);
    let weaker = replay(Some(tuned), ID, 20, 12);
    assert_eq!(original, cloned);
    assert!(weaker < original);
}

#[test]
#[ignore = "requires an authenticated EUR ROM, dataset and E130 Stin target checkpoint"]
fn authored_damage_to_mp_uses_the_original_reaction_on_an_incoming_hit() {
    use gba_core::{Bus, Machine};
    use serde_json::json;

    const STIN: u32 = 0x0200_32dc;
    const STATE_HP: u16 = 300;
    const DAMAGE_TO_MP: u8 = 13;
    const ORIGINAL_ROW: u8 = 114;
    const AUTHORED_ROW: u8 = 55;
    const ADDED_RACE: u8 = 24;
    const ADDED_JOB: u8 = 116;

    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["races"]["0024"]["data"] = json!({
        "template": 1,
        "ability_ap": {"0055": 70},
        "ability_links": {"0055": "library:mana-ward"}
    });
    definition["jobs"] = job("0116", "ward-ninja", 6, None)["jobs"].clone();
    definition["abilities"] = json!({});
    definition["abilities"]["0528"] = json!({
        "key":"mana-ward","data":{"kind":"reaction","template":13,"name":"Mana Ward"}
    });
    let other_reactions = STOCK_REACTION_IDS.filter(|&id| id != u16::from(DAMAGE_TO_MP));
    for (offset, template) in other_reactions.enumerate() {
        definition["abilities"][format!("{:04}", FIRST_AUTHORED_REACTION_ID as usize + 1 + offset)] = json!({
            "key":format!("reaction-{template}"),
            "data":{"kind":"reaction","template":template,"name":"Test Reaction"}
        });
    }
    let folder = write_ability_mod(root.path(), "library", "", definition.clone());
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset_path = PathBuf::from(std::env::var_os("FFTA_CHARACTER_DATASET").unwrap());
    let dataset = Dataset::open(&dataset_path).unwrap();
    let name = dataset.sources().entry_count(text_assets::Table::Strings(text_assets::NAMES), 0) as u16;
    let checkpoint = fs::read(std::env::var_os("FFTA_STIN_TARGET").unwrap()).unwrap();
    let mut desktop = Machine::new(rom.clone());
    crate::assets::attach(&mut desktop, &[folder], Some(&dataset_path), false).unwrap();
    let pack = desktop.bus.asset_pack().unwrap().clone();
    let lesson = call_campaign(&mut desktop, 0x080d_0ed4, [u32::from(ADDED_RACE), u32::from(AUTHORED_ROW), 0]);
    assert_eq!(desktop.bus.read16(lesson), name);
    assert_eq!(desktop.bus.read16(lesson + 2), 105);
    assert_eq!(desktop.bus.read16(lesson + 4), u16::from(DAMAGE_TO_MP));
    assert_eq!(desktop.bus.read8(lesson + 6), 2);
    assert_eq!(desktop.bus.read8(lesson + 7), 7);

    let mut mixed = definition.clone();
    mixed["abilities"]["0512"] = json!({
        "key":"field-cure","data":{"template":1,"name":"Field Cure","mp_cost":3}
    });
    let mixed_folder = write_ability_mod(root.path(), "library", "", mixed);
    let mut mixed_desktop = Machine::new(rom.clone());
    crate::assets::attach(&mut mixed_desktop, &[mixed_folder], Some(&dataset_path), false).unwrap();
    let action_id = u32::from(metadata28::FIRST_AUTHORED_ABILITY_ID);
    assert_eq!(call_campaign(&mut mixed_desktop, 0x080d_07a4, [action_id, 2, 0]), 3);
    let mixed_row = call_campaign(
        &mut mixed_desktop, 0x080d_0ed4, [u32::from(ADDED_RACE), u32::from(AUTHORED_ROW), 0],
    );
    assert_eq!(mixed_desktop.bus.read16(mixed_row), name + 1);
    assert_eq!(mixed_desktop.bus.read16(mixed_row + 4), u16::from(DAMAGE_TO_MP));

    definition["races"]["0024"]["data"]["ability_links"] = json!({"0001": "library:mana-ward"});
    let invalid = write_ability_mod(root.path(), "library", "", definition);
    let mut invalid_desktop = Machine::new(rom.clone());
    let error = crate::assets::attach(&mut invalid_desktop, &[invalid], Some(&dataset_path), false).unwrap_err();
    assert!(error.contains("requires a reaction lesson"), "{error}");

    let replay = |row: u8, authored: bool| {
        let mut machine = Machine::new(rom.clone());
        crate::save_state::load_bytes(&mut machine, &checkpoint).unwrap();
        assert_eq!(machine.bus.frames, 23436);
        assert_eq!(machine.bus.read8(STIN + 6), 1);
        assert_eq!(machine.bus.read16(STIN + 0x18), 194);
        if authored {
            let (frames, clock) = (machine.bus.frames, machine.bus.clock);
            machine.bus.frames = 0;
            machine.bus.clock = 0;
            machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
            machine.bus.frames = frames;
            machine.bus.clock = clock;
            machine.bus.write8(STIN + 5, ADDED_JOB);
            machine.bus.write8(STIN + 6, ADDED_RACE);
            machine.bus.write8(STIN + 7, ADDED_JOB);
            machine.bus.write8(STIN + 0x40 + u32::from(row), 0x87);
        }
        // Give each target the same HP and MP so neither resource clips the hit.
        for offset in [0x18, 0x1a, 0x1c, 0x1e] {
            machine.bus.write16(STIN + offset, STATE_HP);
        }
        machine.bus.write8(STIN + 0x3a, row);
        let mut routed = false;
        for (keys, count) in [(0x3fe, 6), (0x3ff, 120), (0x3fe, 6), (0x3ff, 120), (0x3fe, 6), (0x3ff, 600)] {
            machine.bus.keys = keys;
            for _ in 0..count {
                machine.bus.frame_ready = false;
                for _ in 0..1_000_000 {
                    let r = machine.cpu.regs;
                    if r[15] == 0x080a_67ee {
                        routed |= machine.bus.read32(r[13] + 780) == u32::from(DAMAGE_TO_MP);
                    }
                    machine.step();
                    if machine.bus.frame_ready {
                        break;
                    }
                }
                assert!(machine.bus.frame_ready);
            }
        }
        let hp = machine.bus.read16(STIN + 0x18);
        let mp = machine.bus.read16(STIN + 0x1c);
        println!("Reaction lesson {row}, authored={authored}, original dispatch={routed}, HP {STATE_HP}->{hp}, MP {STATE_HP}->{mp}");
        (hp, mp, routed)
    };
    let (hp, mp, routed) = replay(0, false);
    assert!((1..STATE_HP).contains(&hp));
    assert_eq!(mp, STATE_HP);
    assert!(!routed);
    let stock = replay(ORIGINAL_ROW, false);
    assert_eq!(stock.0, STATE_HP);
    assert!((1..STATE_HP).contains(&stock.1));
    assert!(stock.2);
    assert_eq!(replay(AUTHORED_ROW, true), stock);
}

#[test]
#[ignore = "requires authenticated EUR ROM, dataset and final battle state"]
fn authored_combo_preserves_the_original_lesson_and_battle_dispatch() {
    use gba_core::{Bus, Machine};
    use serde_json::json;

    const ACTOR: u32 = 0x0202_25f4;
    const MONTBLANC: u32 = 0x0200_0188;
    const RACE: u8 = 24;
    const JOB: u8 = 116;
    const ROW: u8 = 77;
    const TEMPLATE: u16 = 9;
    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["races"]["0024"]["data"] = json!({
        "template": 5,
        "ability_ap": {"0077": 70},
        "ability_links": {"0077": "library:arcane-link"}
    });
    definition["jobs"] = job("0116", "link-mage", 42, None)["jobs"].clone();
    definition["abilities"] = json!({});
    for template in STOCK_COMBO_IDS {
        let slot = FIRST_AUTHORED_COMBO_ID + template - 1;
        definition["abilities"][format!("{slot:04}")] = json!({
            "key": if template == TEMPLATE { "arcane-link".into() } else { format!("combo-{template}") },
            "data":{"kind":"combo","template":template,"name":"Arcane Link"}
        });
    }
    let folder = write_ability_mod(root.path(), "library", "", definition);
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset_path = PathBuf::from(std::env::var_os("FFTA_CHARACTER_DATASET").unwrap());
    let dataset = Dataset::open(&dataset_path).unwrap();
    let name = dataset.sources().entry_count(text_assets::Table::Strings(text_assets::NAMES), 0) as u16;
    let mut desktop = Machine::new(rom.clone());
    crate::assets::attach(&mut desktop, &[folder], Some(&dataset_path), false).unwrap();
    let pack = desktop.bus.asset_pack().unwrap().clone();
    let lesson = call_campaign(&mut desktop, 0x080d_0ed4, [u32::from(RACE), u32::from(ROW), 0]);
    assert_eq!(desktop.bus.read16(lesson), name + TEMPLATE - 1);
    assert_eq!(desktop.bus.read16(lesson + 2), 483);
    assert_eq!(desktop.bus.read16(lesson + 4), TEMPLATE);
    assert_eq!(desktop.bus.read8(lesson + 6), 5);
    assert_eq!(desktop.bus.read8(lesson + 7), 7);

    let checkpoint = fs::read(std::env::var_os("FFTA_COMBO_STATE").unwrap()).unwrap();
    for direction in [0x37f, 0x3df, 0x3ef] {
        let mut seen = Vec::new();
        for authored in [false, true] {
            let mut machine = Machine::new(rom.clone());
            crate::save_state::load_bytes(&mut machine, &checkpoint).unwrap();
            assert_eq!(machine.bus.read32(ACTOR), MONTBLANC);
            assert_eq!(machine.bus.read8(MONTBLANC + 0x3c), ROW);
            if authored {
                let (frames, clock) = (machine.bus.frames, machine.bus.clock);
                machine.bus.frames = 0;
                machine.bus.clock = 0;
                machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
                machine.bus.frames = frames;
                machine.bus.clock = clock;
                machine.bus.write8(MONTBLANC + 5, JOB);
                machine.bus.write8(MONTBLANC + 6, RACE);
                machine.bus.write8(MONTBLANC + 7, JOB);
            }
            let mut trace = Vec::new();
            let mut keys = 0x3ff;
            let mut changes = [
                (20, 0x37f), (26, 0x3ff), (60, 0x3fe), (66, 0x3ff),
                (110, 0x37f), (116, 0x3ff), (130, 0x37f), (136, 0x3ff),
                (150, 0x37f), (156, 0x3ff), (200, 0x3fe), (206, 0x3ff),
                (260, direction), (266, 0x3ff), (320, 0x3fe), (326, 0x3ff),
                (400, 0x3fe), (406, 0x3ff), (480, 0x3fe), (486, 0x3ff),
                (560, 0x3fe), (566, 0x3ff),
            ].into_iter().peekable();
            for frame in 0..700 {
                if changes.peek().is_some_and(|&(at, _)| at == frame) {
                    keys = changes.next().unwrap().1;
                }
                machine.bus.keys = keys;
                machine.bus.frame_ready = false;
                for _ in 0..1_000_000 {
                    let r = machine.cpu.regs;
                    if matches!(r[15], 0x0802_a230 | 0x0813_779c | 0x0813_77b4 | 0x080d_0f14 | 0x080d_0ed4 | 0x080a_5928)
                        && trace.len() < 40 && !trace.iter().any(|&(at, pc, _)| at == frame && pc == r[15])
                    {
                        trace.push((frame, r[15], [r[0],r[1],r[2],r[14]]));
                    }
                    machine.step();
                    if machine.bus.frame_ready {
                        break;
                    }
                }
                assert!(machine.bus.frame_ready);
            }
            let jp = machine.bus.read8(MONTBLANC + 0xd6);
            println!("{direction:x} authored={authored} JP={jp} events={trace:x?}");
            seen.push((jp, trace.iter().any(|event| event.1 == 0x0802_a230),
                trace.iter().any(|event| event.1 == 0x0813_779c)));
        }
        assert_eq!(seen[0], seen[1]);
    }
}

#[test]
#[ignore = "requires an authenticated EUR ROM, dataset and the E465 Wanda previews"]
fn added_class_uses_named_casting_pose_for_shell_and_protect() {
    use gba_core::{rom_data::sprite_assets, Bus, Machine};

    const ACTOR: u32 = 0x0202_25f4;
    const POSE: u32 = 0x0809_acf8;
    const CAST_REQUEST: u32 = 0x3c;
    const CAST_BODY_ANIMATION: u16 = 0x3d;
    const STOCK_SHEET: u16 = 29;
    const NAMED_SHEET: u16 = sprite_assets::COUNT as u16;
    const RACE: u8 = 24;
    const JOB: u8 = 116;

    let mut definition = race();
    definition["races"]["0024"]["data"]["template"] = 4.into();
    definition["jobs"] = job("0116", "white-mage", 34, None)["jobs"].clone();
    let (rom, pack) = compile_class_art_fixture_with(definition);
    for (name, env, start, task_entry) in [
        ("Shell", "FFTA_WANDA_SHELL", 7737, 0x0839_97f0),
        ("Protect", "FFTA_WANDA_PROTECT", 7753, 0x0839_97f8),
    ] {
        let checkpoint = fs::read(std::env::var_os(env).unwrap()).unwrap();
        let mut observed = Vec::new();
        for sheet in [STOCK_SHEET, NAMED_SHEET] {
            let named = sheet == NAMED_SHEET;
            let mut machine = Machine::new(rom.clone());
            crate::save_state::load_bytes(&mut machine, &checkpoint).unwrap();
            assert_eq!(machine.bus.frames, start);
            assert_eq!(machine.bus.read16(ACTOR + 0x34), STOCK_SHEET);
            let unit = machine.bus.read32(ACTOR);
            assert_eq!(machine.bus.read8(unit + 6), 4);
            let mp = machine.bus.read16(unit + 0x1c);
            if named {
                // Deployment already ran. Substitute the added class and its cached sheet
                // without resetting the actor or its active animation.
                let (frames, clock) = (machine.bus.frames, machine.bus.clock);
                machine.bus.frames = 0;
                machine.bus.clock = 0;
                machine.bus.set_asset_pack(Some(pack.clone())).unwrap();
                machine.bus.frames = frames;
                machine.bus.clock = clock;
                machine.bus.write8(unit + 5, JOB);
                machine.bus.write8(unit + 6, RACE);
                machine.bus.write8(unit + 7, JOB);
                machine.bus.write16(ACTOR + 0x34, sheet);
                machine.bus.vram[0x10000..0x18000].fill(0);
            }
            let mut requested_at = None;
            let mut casting_body = false;
            let mut uploaded = false;
            let mut effect = false;
            // Use the ordinary E476 dual confirmation on the retained E465 preview.
            for frame in 0..440 {
                machine.bus.keys = if frame < 8 || (32..40).contains(&frame) { 0x3fe } else { 0x3ff };
                machine.bus.frame_ready = false;
                for _ in 0..1_000_000 {
                    let r = machine.cpu.regs;
                    if r[15] == POSE && r[0] == ACTOR && r[1] == CAST_REQUEST {
                        requested_at.get_or_insert(frame);
                    }
                    effect |= r[15] == 0x080d_7062 && r[0] == task_entry;
                    machine.step();
                    if machine.bus.frame_ready {
                        break;
                    }
                }
                assert!(machine.bus.frame_ready);
                let body = machine.bus.read32(ACTOR + 0x44);
                if requested_at.is_some() && (0x0200_0000..0x0204_0000).contains(&body)
                    && machine.bus.read16(body + 8) == CAST_BODY_ANIMATION
                {
                    casting_body |= machine.bus.read16(body + 6) == sheet;
                    if named && casting_body {
                        uploaded |= machine.bus.vram[0x10000..0x18000]
                            .chunks_exact(32).any(|tile| tile == [0x11; 32]);
                    }
                }
            }
            assert!(casting_body && effect, "{name} must use sheet {sheet} and reach its original effect");
            assert_eq!(machine.bus.read16(unit + 0x1c), mp - 3);
            assert!(!named || uploaded, "{name} must upload the named casting tile");
            observed.push(requested_at.unwrap());
        }
        assert_eq!(observed[0], observed[1], "{name} changed the initial cast pose timing");
        println!("{name} used named casting sheet {NAMED_SHEET} at frame {} and spent 3 MP", start + observed[1]);
    }
}

fn replay_cure_lesson(
    rom: Vec<u8>,
    pack: std::sync::Arc<AssetPack>,
    ability: u32,
    mp_cost: u16,
    name: Option<u16>,
) {
    use gba_core::{Bus, Machine};

    const ACTOR: u32 = 0x0202_25f4;
    const UNIT: u32 = 0x0200_04a0;
    const NEARBY_ALLY: u32 = 0x0200_0398;
    const RACE: u8 = 24;
    const JOB: u8 = 116;
    const LESSON: u8 = 65;
    let action = fs::read(std::env::var_os("FFTA_CLASS_ACTION_STATE").unwrap()).unwrap();
    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &action).unwrap();
    assert_eq!(machine.bus.frames, 8561);
    assert_eq!(machine.bus.read32(ACTOR), UNIT);
    assert_eq!(machine.bus.read8(UNIT + 6), 4);
    assert_eq!(machine.bus.read8(UNIT + 7), 34);

    // Keep the original encounter and Action menu. Prepare the guest actor as
    // a member of the added class with a mastered lesson and room to heal.
    let (frames, clock) = (machine.bus.frames, machine.bus.clock);
    machine.bus.frames = 0;
    machine.bus.clock = 0;
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    machine.bus.frames = frames;
    machine.bus.clock = clock;
    machine.bus.write8(UNIT + 5, JOB);
    machine.bus.write8(UNIT + 6, RACE);
    machine.bus.write8(UNIT + 7, JOB);
    machine.bus.write8(UNIT + 0x40 + u32::from(LESSON), 0x80);
    machine.bus.write16(UNIT + 0x18, 10);
    machine.bus.write16(NEARBY_ALLY + 0x18, 10);
    let initial_mp = machine.bus.read16(UNIT + 0x1c);
    let mut reads_authored_lesson = false;
    let mut forecasts_cure_on_self = false;
    let mut reads_authored_name = false;
    let mut play = |machine: &mut Machine, key: u16, frames| {
        machine.bus.keys = 0x3ff ^ key;
        for _ in 0..frames {
            machine.bus.frame_ready = false;
            for _ in 0..1_000_000 {
                let r = machine.cpu.regs;
                reads_authored_lesson |=
                    r[15] == 0x080d_0ed4 && r[0] == u32::from(RACE) && r[1] == u32::from(LESSON);
                forecasts_cure_on_self |=
                    r[15] == 0x0813_1820 && r[0] == UNIT && r[1] == UNIT && r[2] == ability;
                reads_authored_name |= r[15] == 0x0801_6588
                    && name.is_some_and(|name| r[0] == u32::from(name));
                machine.step();
                if machine.bus.frame_ready {
                    break;
                }
            }
            assert!(machine.bus.frame_ready);
        }
    };
    for (key, frames) in [
        (0, 2),
        (0x80, 3), (0, 12), // Select the class command below Fight.
        (1, 3), (0, 25), // Open the class command.
        (1, 3), (0, 25), // Select Cure.
        (1, 3), (0, 25), // Select the caster's tile and open the forecast.
        (1, 3), (0, 60), // Open the Do it prompt.
    ] {
        play(&mut machine, key, frames);
    }
    assert_eq!(machine.bus.read16(UNIT + 0x18), 10);
    assert_eq!(machine.bus.read16(NEARBY_ALLY + 0x18), 10);
    assert_eq!(machine.bus.read16(UNIT + 0x1c), initial_mp);

    play(&mut machine, 1, 3);
    play(&mut machine, 0, 180);
    assert!(reads_authored_lesson);
    assert!(forecasts_cure_on_self);
    let healer_hp = machine.bus.read16(UNIT + 0x18);
    let ally_hp = machine.bus.read16(NEARBY_ALLY + 0x18);
    assert!(healer_hp > 10 && ally_hp > 10);
    assert_eq!(machine.bus.read16(UNIT + 0x1c), initial_mp - mp_cost);
    assert!(name.is_none() || reads_authored_name, "The original text reader must receive the authored name");
    assert_eq!(machine.bus.read8(UNIT + 6), RACE);
    assert_eq!(machine.bus.read8(UNIT + 7), JOB);
    println!("Race {RACE}, job {JOB} cast ability {ability} for {mp_cost} MP through the original Action menu");
}

#[test]
#[ignore = "requires the private EUR ROM, dataset and Giza water Move checkpoint"]
fn added_job_uses_its_alternate_sheet_when_moving_into_water() {
    use gba_core::{ffta_units::CLAN_UNITS, rom_data::sprite_assets, Bus, Machine};

    const ACTOR: u32 = 0x0202_2684;
    const ACTIVE_JOB: u32 = CLAN_UNITS + 7;
    const RACE: u32 = CLAN_UNITS + 6;
    const TERRAIN: u32 = 0x0200_7f10;
    const ALTERNATE_SHEET: u32 = sprite_assets::COUNT as u32 + 1;

    let (rom, pack) = compile_class_art_fixture();
    let checkpoint = fs::read(std::env::var_os("FFTA_GIZA_WATER_MOVE_STATE").unwrap()).unwrap();
    let mut machine = Machine::new(rom);
    crate::save_state::load_bytes(&mut machine, &checkpoint).unwrap();
    assert_eq!(machine.bus.frames, 22649);
    assert_eq!(machine.bus.read32(ACTOR), CLAN_UNITS);
    assert_eq!(machine.bus.read8(ACTIVE_JOB), 5);
    assert_eq!(machine.bus.read8(RACE), 1);
    let stride = u32::from(machine.bus.read8(TERRAIN + 8));
    let cells = machine.bus.read32(TERRAIN + 4);
    assert_eq!(machine.bus.read8(cells + 2 * (5 + 7 * stride) + 1) & 2, 2);
    let body = machine.bus.read32(ACTOR + 0x44);

    // Keep the selected destination, terrain, and live movement state. Only
    // substitute a generic added-race unit identity before pressing A. The
    // story identity would keep using its own sprite record.
    let (frames, clock) = (machine.bus.frames, machine.bus.clock);
    machine.bus.frames = 0;
    machine.bus.clock = 0;
    machine.bus.set_asset_pack(Some(pack)).unwrap();
    machine.bus.frames = frames;
    machine.bus.clock = clock;
    machine.bus.write8(CLAN_UNITS + 4, 1);
    machine.bus.write8(CLAN_UNITS + 5, 116);
    machine.bus.write8(RACE, 24);
    machine.bus.write8(ACTIVE_JOB, 116);

    let alternate_tile_uploaded = |machine: &Machine| {
        machine.bus.vram[0x10000..0x18000]
            .chunks_exact(32)
            .any(|tile| tile == [0x22; 32])
    };
    assert!(!alternate_tile_uploaded(&machine));
    let mut selected = false;
    let mut move_animation = false;
    let mut idle_animation = false;
    let mut uploaded = false;
    for frame in 0..110 {
        machine.bus.keys = if frame < 3 { 0x3fe } else { 0x3ff };
        machine.bus.frame_ready = false;
        for _ in 0..1_000_000 {
            let r = machine.cpu.regs;
            match r[15] {
                0x0809_b80c if r[5] == ACTOR => {
                    assert_eq!(r[0], ALTERNATE_SHEET);
                    selected = true;
                }
                0x0802_2174 if selected && r[4] == body && r[0] == ALTERNATE_SHEET => {
                    move_animation |= r[1] / 4 == 1;
                    idle_animation |= r[1] / 4 == 0;
                }
                _ => {}
            }
            machine.step();
            if machine.bus.frame_ready {
                break;
            }
        }
        assert!(machine.bus.frame_ready);
        uploaded |= move_animation && alternate_tile_uploaded(&machine);
        if idle_animation && uploaded {
            break;
        }
    }
    assert!(selected && move_animation && idle_animation && uploaded);
    assert_eq!(u32::from(machine.bus.read16(ACTOR + 0x34)), ALTERNATE_SHEET);
    assert_eq!(machine.bus.read8(RACE), 24);
    assert_eq!(machine.bus.read8(ACTIVE_JOB), 116);
    println!("Race 24, job 116 selected and uploaded its alternate sheet in water");
}

#[test]
#[ignore = "requires the private EUR ROM, dataset and Party checkpoint"]
fn added_job_name_resolves_in_every_builtin_locale_and_the_party_menu() {
    use gba_core::{ffta_units::CLAN_UNITS, rom_data::text_catalogs::Program, Bus, Machine};

    const NAME_READER: u32 = 0x0801_65e8;
    const JOB_PROPERTY: u32 = 0x080c_bec8;
    const NAME: &str = "Dune Scout";
    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    definition["jobs"]["0116"]["data"]["name"] = "{newline}".into();
    let invalid = write_mod(root.path(), "invalid", "", definition.clone());
    assert!(resolve(&[invalid]).err().unwrap().contains("nonempty plain text"));

    definition["jobs"]["0116"]["data"]["name"] = NAME.into();
    let library = resolve(&[write_mod(root.path(), "library", "", definition)]).unwrap();
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
    assert!(library.build(&rom).err().unwrap().contains("--dataset"));
    let bytes = library.build_with_dataset(&rom, Some(&dataset)).unwrap();
    let pack = std::sync::Arc::new(AssetPack::decode(&bytes).unwrap());

    let mut stock = Machine::new(rom.clone());
    boot_campaign(&mut stock);
    let mut authored = Machine::new(rom.clone());
    authored.bus.set_asset_pack(Some(pack.clone())).unwrap();
    boot_campaign(&mut authored);
    let name_index = call_campaign(&mut authored, JOB_PROPERTY, [116, 116, 0]);
    let first = dataset.sources().entry_count(text_assets::Table::Strings(text_assets::NAMES), 0);
    assert_eq!(name_index, first as u32);
    let template_name = call_campaign(&mut stock, JOB_PROPERTY, [2, 2, 0]);
    assert_ne!(name_index, template_name);
    let expected = text_assets::from_markup(NAME, &Default::default()).unwrap();
    for locale in 0..text_assets::LOCALES.len() as u8 {
        stock.bus.write8(0x0200_1f6e, locale);
        authored.bus.write8(0x0200_1f6e, locale);
        assert_eq!(
            call_campaign(&mut authored, NAME_READER, [template_name, 0, 0]),
            call_campaign(&mut stock, NAME_READER, [template_name, 0, 0]),
        );
        let pointer = call_campaign(&mut authored, NAME_READER, [name_index, 0, 0]);
        let mut program = vec![0, 0];
        program.extend((0..40).map(|offset| authored.bus.read8(pointer + offset)));
        assert_eq!(Program::decode(&program, 0).unwrap().0.units, expected);
    }

    let checkpoint = fs::read(std::env::var_os("FFTA_RACE_MENU_STATE").unwrap()).unwrap();
    let mut party = Machine::new(rom);
    crate::save_state::load_bytes(&mut party, &checkpoint).unwrap();
    let (frames, clock) = (party.bus.frames, party.bus.clock);
    party.bus.frames = 0;
    party.bus.clock = 0;
    party.bus.set_asset_pack(Some(pack)).unwrap();
    party.bus.frames = frames;
    party.bus.clock = clock;
    for (offset, value) in [(4, 1), (5, 116), (6, 24), (7, 116)] {
        party.bus.write8(CLAN_UNITS + offset, value);
    }
    let mut read_name = false;
    'menu: for (key, frames) in [(0, 30), (8, 3), (0, 90), (1, 3), (0, 150), (1, 3), (0, 150)] {
        party.bus.keys = 0x3ff ^ key;
        for _ in 0..frames {
            party.bus.frame_ready = false;
            for _ in 0..1_000_000 {
                let r = party.cpu.regs;
                if r[15] == NAME_READER && r[0] == name_index {
                    read_name = true;
                    break 'menu;
                }
                party.step();
                if party.bus.frame_ready {
                    break;
                }
            }
            assert!(party.bus.frame_ready);
        }
    }
    assert!(read_name, "Party must request the added job name");
    let mut notices = crate::job_unlock_notice::Notices::default();
    assert_eq!(crate::job_unlock_notice::job_name(&mut party.bus, 116).as_deref(), Some(NAME));
    let window = (640, 480);
    notices.update(&mut party.bus);
    assert!(notices.frame(window, 1.).is_none());
    // Inject the same halfword emitted by the separately tested AP hook.
    party.bus.write16(0x0240_f000, 1 << (116 - 112));
    notices.update(&mut party.bus);
    let expected_notice = menu::notice::Notice::new("Class unlocked", NAME);
    let frame = notices.frame(window, 1.).unwrap();
    assert_eq!(frame.pixels, expected_notice.frame(window, 1.).unwrap().pixels);
    let [x, y, width, height] = frame.layout.clip;
    assert!(x + width <= window.0 as f32 && y + height <= window.1 as f32);
    assert!(frame.sample(x + 1., y + 1.).is_some());
    let start = std::time::Instant::now();
    for step in 0..12 {
        notices.presented(start + std::time::Duration::from_millis(step * 250));
    }
    assert!(notices.frame(window, 1.).is_some());
    notices.presented(start + std::time::Duration::from_secs(3));
    assert!(notices.frame(window, 1.).is_none());
    println!("Party read the job 116 name, with the same authored text in all five built-in locales");
}

#[test]
#[ignore = "requires an authenticated EUR ROM and dataset"]
fn desktop_combines_ordinary_and_race_ability_lists_by_field() {
    use gba_core::{Bus, Machine};
    use serde_json::json;

    let root = tempfile::tempdir().unwrap();
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
    let stock = write_mod(root.path(), "ordinary", "", serde_json::Value::Null);
    fs::create_dir_all(stock.join("data")).unwrap();
    let mut definition = json!({
        "race_edits":{"0001":{"key":"lessons","data":{
            "ability_assignments":{"0002":{"race":1,"row":58}}
        }}}
    });
    let race = write_mod(root.path(), "balance", "", definition.clone());
    let lists = stock.join("data/ability_lists.json");
    let attach = || {
        let mut machine = Machine::new(rom.clone());
        crate::assets::attach(&mut machine, &[stock.clone(), race.clone()], Some(Path::new(&dataset)), false)?;
        Ok::<_, String>(machine)
    };
    let write = |mut edits: serde_json::Value| {
        edits["schema"] = "ffta-ability-lists-1".into();
        fs::write(&lists, serde_json::to_vec(&edits).unwrap()).unwrap();
    };

    for ordinary in [
        json!({"ap_cost":130}),
        json!({"ability":"Cure","ap_cost":130}),
    ] {
        write(json!({"lists":{"human":{"02":ordinary}}}));
        let mut machine = attach().unwrap();
        let row = call_campaign(&mut machine, 0x080d_0ed4, [1, 2, 0]);
        assert_eq!(machine.bus.read16(row + 4), 1);
        assert_eq!(machine.bus.read8(row + 7), 13);
    }

    write(json!({"lists":{"human":{"02":{"ability":"Firaga","ap_cost":130}}}}));
    let error = attach().err().unwrap();
    assert!(error.contains("race 0001 ability row 0002: ability assignment conflicts"));

    write(json!({"item_sets":{"0004":{"teaches":[{"job":2,"ability":"Powerbreak"}]}}}));
    let error = attach().err().unwrap();
    assert!(error.contains("row 0002: assignment changes a lesson taught by an edited item set"));

    definition["race_edits"]["0001"]["data"]["ability_ap"] = json!({"0002":140});
    write_mod(root.path(), "balance", "", definition);
    write(json!({"lists":{"human":{"02":{"ap_cost":130}}}}));
    let error = attach().err().unwrap();
    assert!(error.contains("race 0001 ability row 0002: AP cost conflicts"));
}

#[test]
#[ignore = "requires an authenticated EUR ROM and dataset"]
fn public_race_api_checks_and_builds_the_same_profile_as_desktop() {
    use gba_core::{Machine, asset_pack::AssetPack};
    use serde_json::json;

    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    definition["jobs"]["0116"]["data"]["name"] = "Dune Scout".into();
    let folder = write_mod(root.path(), "library", crate::mod_options::tests::LEVEL, definition.clone());
    definition["schema"] = PUBLIC_SCHEMA.into();
    fs::write(folder.join(FILE), definition.to_string()).unwrap();
    let manifest = folder.join("mod.toml");
    let install = || super::super::check_new(&folder);
    assert!(install().err().unwrap().contains("needs mod API 20"));
    fs::write(&manifest, fs::read_to_string(&manifest).unwrap().replace("api = 19", "api = 20")).unwrap();
    assert!(install().is_ok());

    let rom = std::env::var("FFTA_STATE_TEST_ROM").unwrap();
    let dataset = std::env::var("FFTA_CHARACTER_DATASET").unwrap();
    let folder_arg = folder.to_str().unwrap();
    let check = ["check", "--rom", &rom, &dataset, folder_arg].map(str::to_owned);
    assert!(crate::assets::cmd(&["check", &dataset, folder_arg].map(str::to_owned))
        .unwrap_err().contains("--rom"));

    let picked = folder.join("options/level/hard").join(FILE);
    fs::create_dir_all(picked.parent().unwrap()).unwrap();
    fs::write(&picked, json!({"jobs":{"0116":{"data":{"race":"missing:race"}}}}).to_string()).unwrap();
    assert!(crate::assets::cmd(&check).unwrap_err().contains("with level = hard"));
    fs::remove_file(picked).unwrap();
    crate::assets::cmd(&check).unwrap();

    let output = root.path().join("public.pack");
    crate::assets::cmd(
        &["build", "--rom", &rom, &dataset, folder_arg, output.to_str().unwrap()].map(str::to_owned),
    ).unwrap();
    let pack = AssetPack::decode(&fs::read(output).unwrap()).unwrap();
    let mut desktop = Machine::new(fs::read(rom).unwrap());
    crate::assets::attach(&mut desktop, &[folder], Some(Path::new(&dataset)), false).unwrap();
    let attached = desktop.bus.asset_pack().unwrap();
    assert!(attached.uses_stock_race_transport());
    assert_eq!(pack.id(), attached.id());
    assert_eq!(pack.race_binding(), attached.race_binding());
}

#[test]
#[ignore = "requires an authenticated EUR ROM and dataset"]
fn stock_race_edits_keep_the_expanded_clan_save_layout() {
    use gba_core::{Bus, Machine};
    use serde_json::json;

    let root = tempfile::tempdir().unwrap();
    let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let dataset = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
    let balance = write_mod(root.path(), "balance", "", json!({
        "race_edits":{"0001":{"key":"lessons","data":{"ability_ap":{"0001":130}}}}
    }));
    let added = race();
    let library = write_mod(root.path(), "library", "", added);
    for capacity in [27, 50] {
        let clan = write_mod(root.path(), "clan", &format!("clan_capacity = {capacity}"), serde_json::Value::Null);
        let mut machine = Machine::new(rom.clone());
        crate::assets::attach(&mut machine, &[balance.clone(), clan.clone()], Some(Path::new(&dataset)), false).unwrap();
        let pack = machine.bus.asset_pack().unwrap();
        assert_eq!(pack.clan_capacity(), capacity);
        assert!(pack.race_binding().is_none());
        let active = crate::save_mod_owners::Active::from_pack(Some(pack));
        let save = machine.bus.save_data().unwrap().to_vec();
        assert!(active.validate_layout(&save).is_ok());
        if capacity == 50 {
            assert_eq!(save.len(), gba_core::rom_data::clan_fifty_save::CARTRIDGE_BYTES);
        }
        let stock_edit = call_campaign(&mut machine, 0x080d_0ed4, [1, 1, 0]);
        assert_eq!(machine.bus.read8(stock_edit + 7), 13);
        machine.bus.load_cartridge_save(&save).unwrap();

        if capacity == 27 {
            let mut incompatible = Machine::new(rom.clone());
            let error = crate::assets::attach(&mut incompatible, &[library.clone(), clan], Some(Path::new(&dataset)), false).unwrap_err();
            assert!(error.contains("added race IDs support the stock clan or Clan Expansion 50"));
            assert!(incompatible.bus.asset_pack().is_none());
        }
    }
}

#[test]
#[ignore = "requires an authenticated EUR ROM and dataset"]
fn desktop_fifty_member_race_campaign_keeps_an_earned_class_unlock() {
    replay_fifty_member_race_save(false);
}

#[test]
#[ignore = "requires an authenticated EUR ROM and dataset"]
fn desktop_fifty_member_race_campaign_keeps_authored_action_mastery() {
    replay_fifty_member_race_save(true);
}

fn replay_fifty_member_race_save(authored_action: bool) {
    use gba_core::{Bus, Machine, ffta_units::{CLAN_UNITS, SLOT_STRIDE},
        rom_data::clan_fifty_save::CARTRIDGE_BYTES};
    use serde_json::json;

    const GAME: u32 = 0x0200_0000;
    const UNIT: u32 = CLAN_UNITS + 6 * SLOT_STRIDE;
    const STACK: u32 = 0x0300_7d00;
    const RESULTS: u32 = 0x0203_1000;
    const CAPACITY: u32 = NEXT_CLAN_CAPACITY;
    let key = u32::from(race_assets::JOB_DISCOVERY_KEY_BASE) + 117;
    let root = tempfile::tempdir().unwrap();
    let mut definition = race();
    definition["races"]["0024"]["data"]["ability_ap"] = json!({"0001":40});
    definition["jobs"] = job("0116", "scout", 2, None)["jobs"].clone();
    definition["jobs"]["0116"]["data"]["first_ability"] = 1.into();
    definition["jobs"]["0116"]["data"]["last_ability"] = 1.into();
    definition["jobs"]["0117"] = job("0117", "ranger", 2, None)["jobs"]["0117"].clone();
    definition["jobs"]["0117"]["data"]["requires"] = json!({"library:scout":1});
    definition["starter"] = json!({"job":"library:scout","level":4});
    let library = if authored_action {
        definition["abilities"] = json!({"0512":{"key":"field-cure","data":{
            "template":1,"name":"Field Cure","mp_cost":3
        }}});
        definition["races"]["0024"]["data"]["ability_links"] = json!({"0001":"library:field-cure"});
        write_ability_mod(root.path(), "library", "", definition.clone())
    } else {
        let path = write_mod(root.path(), "library", "", definition.clone());
        definition["schema"] = PUBLIC_SCHEMA.into();
        fs::write(path.join(FILE), definition.to_string()).unwrap();
        let manifest = path.join("mod.toml");
        fs::write(&manifest, fs::read_to_string(&manifest).unwrap().replace("api = 19", "api = 20")).unwrap();
        path
    };
    let clan = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/mods/clan-expansion-50");
    let rom_path = std::env::var("FFTA_STATE_TEST_ROM").unwrap();
    let rom = fs::read(&rom_path).unwrap();
    let dataset_path = std::env::var("FFTA_CHARACTER_DATASET").unwrap();
    let output = root.path().join("combined.pack");
    crate::assets::cmd(&[
        "build", "--rom", &rom_path, &dataset_path, library.to_str().unwrap(),
        clan.to_str().unwrap(), output.to_str().unwrap(),
    ].map(str::to_owned)).unwrap();
    let authored = AssetPack::decode(&fs::read(output).unwrap()).unwrap();
    let mut machine = Machine::new(rom.clone());
    crate::assets::attach(&mut machine, &[library.clone(), clan.clone()], Some(Path::new(&dataset_path)), false).unwrap();
    let installed = machine.bus.asset_pack().unwrap().clone();
    assert_eq!(authored.id(), installed.id());
    assert_eq!(installed.clan_capacity(), CAPACITY);
    let binding = installed.race_binding().unwrap();
    let original = root.path().join("campaign-slot-02.sav");
    let route = super::super::race_save_path;
    let save_path = route(&original, Some(binding), "demo", CAPACITY).unwrap().unwrap();
    let stock = route(&original, Some(binding), "demo", 24).unwrap().unwrap();
    assert_eq!(save_path.strip_prefix(root.path()).unwrap(),
        PathBuf::from("ExpandedClan50Saves/RaceProbeSaves").join(assets::hex(binding)).join("campaign-mods-demo-slot-02.sav"));
    assert_eq!(route(&save_path, Some(binding), "", CAPACITY).unwrap(), Some(save_path.clone()));
    assert_eq!(route(&save_path, Some(binding), "", 24).is_err(), true);
    assert!(route(&stock, Some(binding), "", CAPACITY).is_err());
    assert!(route(&save_path, Some(&[42; 32]), "", CAPACITY).is_err());

    boot_campaign(&mut machine);
    machine.bus.write8(0x0200_1f6e, 0);
    call_campaign(&mut machine, 0x0800_97f0, [0; 3]);
    assert_eq!(machine.bus.read8(UNIT + 6), 24);
    assert_eq!(call_campaign(&mut machine, 0x080c_ce98, [key, 0, 0]), 0);

    let ability = UNIT + 0x41;
    machine.bus.write8(ability, 3);
    let reward_context = machine.bus.read32(0x0804_b020);
    machine.bus.write32(reward_context, RESULTS);
    let award = machine.bus.read32(0x0804_b01c);
    machine.bus.write8(award, 1);
    for offset in (0..0x6c).step_by(4) {
        machine.bus.write32(STACK + offset, 0);
    }
    machine.bus.write32(STACK + 0x58, 1);
    machine.bus.write32(STACK + 0x60, 1);
    machine.bus.write32(STACK + 0x68, 5);
    machine.cpu.regs = [0; 16];
    for (register, value) in [(4, 3), (6, 1), (7, ability), (8, UNIT), (13, STACK)] {
        machine.cpu.regs[register] = value;
    }
    machine.cpu.cpsr = 0xbf;
    run_campaign_to(&mut machine, 0x0804_af26, 0x0804_afb2);
    assert_eq!(machine.bus.read8(ability), 0x84);
    assert_eq!(race_assets::take_job_unlocks(&mut machine.bus).collect::<Vec<_>>(), [117]);
    if !authored_action {
        // Exercise the discovery flag independently of the lesson's mastery.
        machine.bus.write8(ability, 0);
    }
    machine.bus.write16(0x0400_0208, 1);
    assert_eq!(call_campaign(&mut machine, 0x0813_f1d0, [1, GAME, 0]), 1);
    let bytes = machine.bus.save_data().unwrap();
    assert_eq!(bytes.len(), CARTRIDGE_BYTES);
    let active = crate::save_mod_owners::Active::from_pack(Some(&installed));
    active.validate_layout(bytes).unwrap();
    assert!(crate::save_mod_owners::Active { race_binding: None, ..active }.validate_layout(bytes).is_err());
    assert!(crate::save_mod_owners::Active { race_binding: Some([42; 32]), ..active }.validate_layout(bytes).is_err());
    fs::create_dir_all(save_path.parent().unwrap()).unwrap();
    crate::save_backups::write_plain(&save_path, bytes, false).unwrap();
    let backups = crate::save_backups::Backups::new(&save_path);
    let (bytes, _) = backups.start_game(true, Some(CARTRIDGE_BYTES), active).unwrap();
    let mut reopened = Machine::new(rom);
    if authored_action {
        definition["abilities"]["0512"]["data"]["mp_cost"] = 4.into();
        write_ability_mod(root.path(), "library", "", definition);
        crate::assets::attach(&mut reopened, &[library, clan], Some(Path::new(&dataset_path)), false).unwrap();
        let revised = reopened.bus.asset_pack().unwrap();
        assert_eq!(revised.race_binding(), Some(binding));
        assert_ne!(revised.id(), installed.id());
    } else {
        reopened.bus.set_asset_pack(Some(installed.clone())).unwrap();
    }
    reopened.bus.load_cartridge_save(&bytes.unwrap()).unwrap();
    boot_campaign(&mut reopened);
    assert_eq!(call_campaign(&mut reopened, 0x0813_f588, [1, GAME, 0]), 1);
    assert_eq!(reopened.bus.read8(ability), if authored_action { 0x84 } else { 0 });
    assert_eq!(reopened.bus.read8(UNIT + 6), 24);
    if authored_action {
        let id = u32::from(metadata28::FIRST_AUTHORED_ABILITY_ID);
        let row = call_campaign(&mut reopened, 0x080d_0ed4, [24, 1, 0]);
        assert_eq!(u32::from(reopened.bus.read16(row + 4)), id);
        assert_eq!(call_campaign(&mut reopened, 0x080d_07a4, [id, 2, 0]), 4);
        println!("Clan Expansion 50 reloaded mastery for ability {id} with the revised MP cost");
    }
    assert_eq!(call_campaign(&mut reopened, 0x080c_ce98, [key, 0, 0]), 1);
}
