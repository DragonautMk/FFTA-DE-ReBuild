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
    assert_eq!(profile.race.owner.mod_id, "library");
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
    let report = super::super::check_race_probe(&[addon.clone(), base.clone()], &rom).unwrap();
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
    let addon = write_mod(
        root.path(),
        "classes",
        "requires = [\"library\"]\n",
        job("0116", "scout", 2, None),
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
    let active = crate::save_mod_owners::Active::from_pack(Some(&pack));
    let original = root.path().join("campaign-slot-02.sav");
    let selected = super::super::race_save_path(&original, active.race_binding.as_ref(), "demo")
        .unwrap()
        .unwrap();
    assert_ne!(selected, original);
    assert!(selected
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .ends_with("-slot-02"));
    assert_eq!(
        super::super::race_save_path(&selected, Some(&binding), "").unwrap(),
        Some(selected.clone())
    );
    assert!(super::super::race_save_path(&selected, None, "").is_err());
    assert!(super::super::race_save_path(&selected, Some(&[0; 32]), "").is_err());

    let mut save = vec![0xff; 0x10000];
    save[0xca8..0xcb0].copy_from_slice(b"FFRACE02");
    save[0xcb0..0xcd0].copy_from_slice(&binding);
    assert!(active.validate_layout(&save).is_ok());
    save[0xcb0] ^= 1;
    assert!(active.validate_layout(&save).is_err());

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
    let starter = serde_json::json!({"starter":{"job":"classes:scout","level":4}});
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
        serde_json::json!({"recruit":{"list":list,"candidate":candidate,"job":"classes:scout"}})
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
