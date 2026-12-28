use super::*;
use crate::bus::Bus;
use crate::MemMap;
use std::sync::Arc;

fn segment(offset: u32, bytes: &[u8]) -> Segment {
    Segment { offset, bytes: bytes.to_vec() }
}

fn rom() -> Vec<u8> {
    (0..0x4000u32).map(|i| (i * 7) as u8).collect()
}

#[test]
fn encoding_is_order_independent_and_round_trips() {
    let (a, b) = (segment(0x10, &[1, 2, 3]), segment(EXTENSION_START, &[9]));
    let one = encode([1; 32], [2; 32], vec![a.clone(), b.clone()]).unwrap();
    assert_eq!(one, encode([1; 32], [2; 32], vec![b, a]).unwrap());
    let pack = AssetPack::decode(&one).unwrap();
    let found: Vec<_> = pack.segments().map(|(o, b)| (o, b.to_vec())).collect();
    assert_eq!(found, [(0x10, vec![1, 2, 3]), (EXTENSION_START, vec![9])]);
    assert_eq!((pack.rom_sha256(), pack.dataset_sha256()), (&[1; 32], &[2; 32]));
    assert_eq!(AssetPack::decode(&encode([0; 32], [0; 32], vec![]).unwrap()).unwrap().payload_bytes(), 0);
}

#[test]
fn fifty_member_pack_requires_the_complete_european_patch() {
    let hash = crate::ffta_rom::EUROPE_SHA256;
    let rom = std::array::from_fn(|i| u8::from_str_radix(&hash[i * 2..i * 2 + 2], 16).unwrap());
    let mut segments = clan_roster_assets::build_fifty_party(hash, &mut Extension::default()).unwrap();
    let items = BTreeMap::new();
    let characters = BTreeMap::new();
    let encode = |segments| encode_with_clan_capacity(rom, [0; 32], segments, &items, &characters, NEXT_CLAN_CAPACITY);
    let bytes = encode(segments.clone()).unwrap();
    let pack = AssetPack::decode(&bytes).unwrap();
    assert_eq!(pack.clan_capacity(), 50);
    assert_eq!(pack.file().unwrap(), bytes);
    assert!(encode_raw(rom, [0; 32], segments.clone(), Some((FIFTY_CLAN_VERSION,
        br#"{"schema":3,"items":[],"characters":[],"clan_capacity":27}"#))).is_err());
    let stock = AssetPack::decode(&encode_with_character_owners(rom, [0; 32], segments.clone(), &items, &characters).unwrap()).unwrap();
    assert_ne!(pack.content_sha256, stock.content_sha256);
    segments.pop();
    assert!(encode(segments).unwrap_err().contains("missing its runtime patch"));
}

#[test]
fn ownership_round_trips_and_protects_snapshot_identity() {
    let segments = vec![segment(EXTENSION_START, &[1, 2, 3])];
    let rom_hash = Sha256::digest(rom()).into();
    let v1 = encode(rom_hash, [2; 32], segments.clone()).unwrap();
    let owners = BTreeMap::from([(601, "sword-mod".to_string()), (999, "armour".to_string())]);
    let v2 = encode_with_item_owners(rom_hash, [2; 32], segments, &owners).unwrap();
    let old = AssetPack::decode(&v1).unwrap();
    let new = AssetPack::decode(&v2).unwrap();
    assert_eq!(old.item_owners(), None);
    assert_eq!(new.item_owners(), Some(&owners));
    assert_eq!(new.file().unwrap(), v2);
    assert_eq!(old.file().unwrap(), v1);
    assert_ne!(old.content_sha256, new.content_sha256);
    assert_eq!(old.byte(EXTENSION_START as usize), new.byte(EXTENSION_START as usize));
    let mut before = crate::Machine::new(rom());
    before.bus.set_asset_pack(Some(Arc::new(old))).unwrap();
    let state = before.save_state().unwrap();
    let mut after = crate::Machine::new(rom());
    after.bus.set_asset_pack(Some(Arc::new(new))).unwrap();
    assert!(after.load_state(&state).unwrap_err().contains("other modified assets"));
    let owned_state = after.save_state().unwrap();
    let differently_formatted = encode_raw(rom_hash, [2; 32], vec![segment(EXTENSION_START, &[1, 2, 3])],
        Some((OWNERS_VERSION, br#"{ "items": [[601,"sword-mod"], [999,"armour"]], "schema": 1 }"#))).unwrap();
    let mut same = crate::Machine::new(rom());
    same.bus.set_asset_pack(Some(Arc::new(AssetPack::decode(&differently_formatted).unwrap()))).unwrap();
    same.load_state(&owned_state).unwrap();
    let different = BTreeMap::from([(601, "another-mod".to_string()), (999, "armour".to_string())]);
    let changed = encode_with_item_owners(rom_hash, [2; 32], vec![segment(EXTENSION_START, &[1, 2, 3])], &different).unwrap();
    let mut incompatible = crate::Machine::new(rom());
    incompatible.bus.set_asset_pack(Some(Arc::new(AssetPack::decode(&changed).unwrap()))).unwrap();
    assert!(incompatible.load_state(&owned_state).unwrap_err().contains("other modified assets"));
    let no_items = encode_with_item_owners(rom_hash, [2; 32], vec![segment(EXTENSION_START, &[1, 2, 3])], &BTreeMap::new()).unwrap();
    let mut unchanged = crate::Machine::new(rom());
    unchanged.bus.set_asset_pack(Some(Arc::new(AssetPack::decode(&no_items).unwrap()))).unwrap();
    unchanged.load_state(&state).unwrap();
    let empty = encode_with_item_owners(rom_hash, [2; 32], vec![], &BTreeMap::new()).unwrap();
    assert_eq!(AssetPack::decode(&empty).unwrap().item_owners(), Some(&BTreeMap::new()));
    let alternative = encode_raw(rom_hash, [2; 32], vec![], Some((OWNERS_VERSION, br#"{ "items": [ [ 601, "sword-mod" ] ], "schema": 1 }"#))).unwrap();
    assert_eq!(AssetPack::decode(&alternative).unwrap().file().unwrap(), alternative);
}

#[test]
fn ownership_rejects_bad_schema_order_bounds_and_length() {
    let owners = BTreeMap::from([(601, "owner".to_string())]);
    let data = encode_with_item_owners([0; 32], [0; 32], vec![], &owners).unwrap();
    let invalid = |metadata: &[u8]| {
        let mut bad = data[..OWNERS_HEADER].to_vec();
        bad[84..88].copy_from_slice(&(metadata.len() as u32).to_le_bytes());
        bad.extend_from_slice(metadata);
        let digest = Sha256::digest(&bad);
        bad.extend_from_slice(&digest);
        AssetPack::decode(&bad).unwrap_err()
    };
    for metadata in [
        &br#"{"schema":2,"items":[]}"#[..],
        &br#"{"schema":1,"items":[[601,"a"],[601,"b"]]}"#[..],
        &br#"{"schema":1,"items":[[600,"a"]]}"#[..],
        &br#"{"schema":1,"items":[[601,"bad/id"]]}"#[..],
        &br#"{"schema":1,"items":[],"unknown":true}"#[..],
        &br#"not json"#[..],
    ] {
        assert!(invalid(metadata).contains("ownership"));
    }
    assert!(encode_with_item_owners([0; 32], [0; 32], vec![], &BTreeMap::from([(1000, "owner".into())])).is_err());
    let mut truncated = data.clone();
    truncated[84..88].copy_from_slice(&(MAX_OWNERS_BYTES as u32 + 1).to_le_bytes());
    let end = truncated.len() - DIGEST;
    let digest = Sha256::digest(&truncated[..end]);
    truncated[end..].copy_from_slice(&digest);
    assert!(AssetPack::decode(&truncated).unwrap_err().contains("size limit"));
}

#[test]
fn character_ownership_round_trips_and_protects_snapshots() {
    let rom_hash = Sha256::digest(rom()).into();
    let segments = vec![segment(EXTENSION_START, &[1, 2, 3])];
    let items = BTreeMap::from([(601, "items".to_string())]);
    let identity = |mod_id: &str, key: &str| CharacterOwner { mod_id: mod_id.into(), key: key.into() };
    let characters = BTreeMap::from([(95, identity("sky-pirates", "vaan")), (96, identity("sky-pirates", "penelo"))]);
    let bytes = encode_with_character_owners(rom_hash, [2; 32], segments.clone(), &items, &characters).unwrap();
    let pack = AssetPack::decode(&bytes).unwrap();
    assert_eq!(pack.item_owners(), Some(&items));
    assert_eq!(pack.character_owners(), Some(&characters));
    assert_eq!(pack.file().unwrap(), bytes);
    let old = AssetPack::decode(&encode_with_item_owners(rom_hash, [2; 32], segments.clone(), &items).unwrap()).unwrap();
    assert_eq!(old.character_owners(), None);
    let empty = AssetPack::decode(&encode_with_character_owners(rom_hash, [2; 32], segments.clone(), &items, &BTreeMap::new()).unwrap()).unwrap();
    assert_eq!(empty.character_owners(), Some(&BTreeMap::new()));
    assert_eq!(old.content_sha256, empty.content_sha256);
    let mut machine = crate::Machine::new(rom());
    machine.bus.set_asset_pack(Some(Arc::new(pack))).unwrap();
    let state = machine.save_state().unwrap();
    for changed in [
        BTreeMap::from([(95, identity("other-mod", "vaan")), (96, identity("sky-pirates", "penelo"))]),
        BTreeMap::from([(95, identity("sky-pirates", "different")), (96, identity("sky-pirates", "penelo"))]),
        BTreeMap::new(),
    ] {
        let changed = encode_with_character_owners(rom_hash, [2; 32], segments.clone(), &items, &changed).unwrap();
        let mut other = crate::Machine::new(rom());
        other.bus.set_asset_pack(Some(Arc::new(AssetPack::decode(&changed).unwrap()))).unwrap();
        assert!(other.load_state(&state).unwrap_err().contains("other modified assets"));
    }
    // Ownership alone matters even when no guest bytes differ.
    let only_owner = encode_with_character_owners(rom_hash, [2; 32], vec![], &BTreeMap::new(), &characters).unwrap();
    let mut owner_machine = crate::Machine::new(rom());
    owner_machine.bus.set_asset_pack(Some(Arc::new(AssetPack::decode(&only_owner).unwrap()))).unwrap();
    let state = owner_machine.save_state().unwrap();
    assert!(crate::Machine::new(rom()).load_state(&state).is_err());
}

#[test]
fn character_ownership_rejects_invalid_identities_and_malformed_metadata() {
    let owner = |mod_id: &str, key: &str| CharacterOwner { mod_id: mod_id.into(), key: key.into() };
    for characters in [
        BTreeMap::from([(94, owner("mod", "vaan"))]),
        BTreeMap::from([(129, owner("mod", "vaan"))]),
        BTreeMap::from([(95, owner("bad/id", "vaan"))]),
        BTreeMap::from([(95, owner("mod", ""))]),
        BTreeMap::from([(95, owner("mod", "vaan")), (96, owner("mod", "vaan"))]),
    ] {
        assert!(encode_with_character_owners([0; 32], [0; 32], vec![], &BTreeMap::new(), &characters).is_err());
    }
    for metadata in [
        &br#"{"schema":1,"items":[],"characters":[]}"#[..],
        &br#"{"schema":2,"items":[],"characters":[[95,{"mod_id":"m","key":"a"}],[95,{"mod_id":"n","key":"b"}]]}"#[..],
        &br#"{"schema":2,"items":[],"characters":[[95,{"mod_id":"m","key":"a","extra":1}]]}"#[..],
        &br#"{"schema":2,"items":[],"characters":[],"extra":1}"#[..],
    ] {
        assert!(encode_raw([0; 32], [0; 32], vec![], Some((CHARACTER_OWNERS_VERSION, metadata))).is_err());
    }
}

#[test]
fn bad_packs_are_refused() {
    let error = |segments| encode([0; 32], [0; 32], segments).unwrap_err();
    assert!(error(vec![segment(0, &[1, 2]), segment(1, &[3])]).contains("out of order"));
    assert!(error(vec![segment(GUEST_END - 1, &[1, 2])]).contains("out of range"));
    assert!(error(vec![segment(4, &[])]).contains("empty"));
    let good = encode([0; 32], [0; 32], vec![segment(0, &[1, 2])]).unwrap();
    assert!(AssetPack::decode(&good[..good.len() - 1]).unwrap_err().contains("checksum"));
    assert!(AssetPack::decode(b"nothing").unwrap_err().contains("Not an"));
    let mut version = good.clone();
    version[8] = 99;
    assert!(AssetPack::decode(&version).unwrap_err().contains("version 99"));
    for at in HEADER..good.len() {
        let mut changed = good.clone();
        changed[at] ^= 1;
        assert!(AssetPack::decode(&changed).is_err());
    }
}

#[test]
fn bus_serves_pack_bytes_over_the_cartridge_and_past_its_end() {
    let rom = rom();
    let mut bus = MemMap::new(rom.clone());
    let digest: [u8; 32] = Sha256::digest(&rom).into();
    let data = encode(
        digest,
        [0; 32],
        vec![segment(0x1001, &[0xa1, 0xa2]), segment(EXTENSION_START, &[1, 2, 3, 4, 5])],
    )
    .unwrap();
    bus.set_asset_pack(Some(Arc::new(AssetPack::decode(&data).unwrap()))).unwrap();
    // Reads that straddle a segment keep the neighbouring cartridge bytes.
    let mixed = u32::from_le_bytes([rom[0x1000], 0xa1, 0xa2, rom[0x1003]]);
    for mirror in [0x0800_0000u32, 0x0a00_0000, 0x0c00_0000] {
        assert_eq!(bus.read32(mirror + 0x1000), mixed);
        assert_eq!(bus.read16(mirror + 0x1002), (mixed >> 16) as u16);
        assert_eq!(bus.read8(mirror + 0x1001), 0xa1);
        assert_eq!(bus.read8(mirror + 0x1003), rom[0x1003]);
        assert_eq!(bus.read32(mirror + EXTENSION_START), 0x0403_0201);
        assert_eq!(bus.read8(mirror + EXTENSION_START + 4), 5);
    }
    assert_eq!(bus.asset_pack().unwrap().bytes_read(), 3 * (2 + 1 + 1 + 4 + 1));
    bus.set_asset_pack(None).unwrap();
    assert_eq!(bus.read32(0x0800_1000), u32::from_le_bytes(rom[0x1000..0x1004].try_into().unwrap()));
    let foreign = encode([7; 32], [0; 32], vec![]).unwrap();
    let foreign = Arc::new(AssetPack::decode(&foreign).unwrap());
    assert!(bus.set_asset_pack(Some(foreign)).unwrap_err().contains("different ROM"));
}

#[test]
fn snapshots_are_tied_to_the_assets_they_were_made_with() {
    let machine = |segments: Option<Vec<Segment>>, dataset: u8| {
        let mut machine = crate::Machine::new(rom());
        if let Some(segments) = segments {
            let data = encode(Sha256::digest(rom()).into(), [dataset; 32], segments).unwrap();
            let pack = Arc::new(AssetPack::decode(&data).unwrap());
            machine.bus.set_asset_pack(Some(pack)).unwrap();
        }
        machine
    };
    let edit = |byte| Some(vec![segment(EXTENSION_START, &[byte])]);
    let plain = machine(None, 0).save_state().unwrap();
    let edited = machine(edit(1), 0).save_state().unwrap();

    // Without changes the state file is the same as before packs existed.
    assert_eq!(plain[12..44], Sha256::digest(rom())[..]);
    assert_eq!(machine(Some(vec![]), 0).save_state().unwrap(), plain);
    // A plain state loads anywhere; an edited one only with the same bytes.
    for target in [None, edit(1), edit(2)] {
        machine(target, 0).load_state(&plain).unwrap();
    }
    let mut same = machine(edit(1), 9);
    same.load_state(&edited).unwrap();
    assert_eq!(same.bus.read8(0x0800_0000 + EXTENSION_START), 1, "the pack stays attached");
    for target in [None, Some(vec![]), edit(2)] {
        let error = machine(target, 0).load_state(&edited).unwrap_err();
        assert!(error.contains("other modified assets"), "{error}");
    }
}

#[test]
fn a_change_that_translated_code_would_miss_changes_its_function() {
    let mut machine = MemMap::new(rom());
    let (at, function) = INTERPRETED[1].clone();
    let mut changed = |offset: u32| {
        let pack = encode(Sha256::digest(rom()).into(), [0; 32], vec![segment(offset, &[1, 2])]).unwrap();
        machine.set_asset_pack(Some(Arc::new(AssetPack::decode(&pack).unwrap()))).unwrap();
        [function.start, at, function.end - 2, function.end, 0].map(|place| machine.code_changed(0x0800_0001 + place))
    };
    assert_eq!(changed(at), [true, true, true, false, false]);
    assert_eq!(changed(0), [false, false, false, false, true]);
}
