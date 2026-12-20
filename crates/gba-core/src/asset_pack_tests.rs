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
