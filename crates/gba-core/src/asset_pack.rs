//! Compiled asset pack: one indexed binary of guest-ROM byte ranges that the memory bus
//! serves ahead of the decoded dataset and the cartridge image. Layout and rules:
//! docs/asset_pack.md.
use crate::ffta_units::CLAN_SLOTS;
use crate::rom_data::{clan_fifty_save, clan_roster_assets, clan_save_assets::{CLAN_CAPACITY, NEXT_CLAN_CAPACITY}, metadata14};
use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};

pub const MAGIC: &[u8; 8] = b"FFTAPACK";
pub const VERSION: u32 = 1;
/// Adds item ownership metadata; version 1 remains readable.
pub const OWNERS_VERSION: u32 = 2;
/// Adds stable character identity metadata; versions 1 and 2 remain readable.
pub const CHARACTER_OWNERS_VERSION: u32 = 3;
/// Uses the expanded clan workspace and save layout with both ownership maps.
pub const CLAN_CAPACITY_VERSION: u32 = 4;
/// Binds the 50-member runtime patches and cartridge extension.
pub const FIFTY_CLAN_VERSION: u32 = 5;
const RACE_PROBE_VERSION: u32 = 6;
const FIFTY_RACE_VERSION: u32 = 7;
const STOCK_RACE_VERSION: u32 = 8;
/// Guest ROM offset where relocated data starts. The cartridge ends here; the bus decodes
/// up to [`GUEST_END`].
pub const EXTENSION_START: u32 = 0x0100_0000;
pub const GUEST_END: u32 = 0x0200_0000;
pub const MAX_PACK_BYTES: usize = 64 * 1024 * 1024;
const HEADER: usize = 8 + 4 + 32 + 32 + 4 + 4;
const OWNERS_HEADER: usize = HEADER + 4;
const MAX_OWNERS_BYTES: usize = 64 * 1024;
const SEGMENT: usize = 12;
const DIGEST: usize = 32;
const PAGE_SHIFT: u32 = 12;
const PAGE_WORDS: usize = (GUEST_END >> PAGE_SHIFT) as usize / 64;

/// Bytes to place at a guest ROM offset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub offset: u32,
    pub bytes: Vec<u8>,
}

/// Hands out places after the cartridge for data that no longer fits its original one.
#[derive(Debug)]
pub struct Extension {
    next: u32,
}
impl Default for Extension {
    fn default() -> Self {
        Self { next: EXTENSION_START }
    }
}
impl Extension {
    /// The ROM offset that the next `add` gives.
    pub fn next(&self) -> u32 {
        self.next
    }
    /// Append a segment with `bytes` and give its ROM offset.
    pub fn add(&mut self, segments: &mut Vec<Segment>, bytes: Vec<u8>) -> Result<u32, String> {
        let offset = self.next;
        let end = offset as usize + bytes.len();
        if end > GUEST_END as usize {
            return Err("the 16 MiB extension area is full".into());
        }
        self.next = (end as u32).next_multiple_of(4);
        segments.push(Segment { offset, bytes });
        Ok(offset)
    }
}

/// Translated code looks for changes only where it comes from a call or goes to one. A change that
/// it would not see from there has here, after its place, the function to interpret instead.
const INTERPRETED: [(u32, std::ops::Range<u32>); 15] = [
    (0x1_627e, 0x1_5e9c..0x1_6414),
    (0x1_a710, 0x1_a6bc..0x1_a740),
    (0x3_b85c, 0x3_b750..0x3_bb54),
    (0x3_c0ca, 0x3_bb54..0x3_c290),
    (0x4_0852, 0x4_00d4..0x4_13f0),
    (0x4_779c, 0x4_7670..0x4_789c),
    (0x4_7e06, 0x4_7bc0..0x4_7fa4),
    // The last row that the Item command shows, see `new_consumable_assets`.
    (0x2_7e46, 0x2_7d80..0x2_7f1c),
    // Consumables in the lists of a shop, likewise.
    (0x0c_f862, 0x0c_f820..0x0c_f98e),
    // 080D0258 lists all places of the bag for selling, from item 1, for new consumables.
    (0x0d_026a, 0x0d_0258..0x0d_02ca),
    // The language chooser with new languages, see `new_language_assets`.
    (0x13_ff3c, 0x13_fecc..0x14_01b8),
    // Loading a save, the menu of the saves, a new game and the options keep the new language too.
    (0x13_f5a2, 0x13_f588..0x13_f6a0),
    (0x13_eb0e, 0x13_dd74..0x13_eee4),
    (0x00_97fc, 0x00_97f0..0x00_9914),
    (0x13_aad6, 0x13_a6b4..0x13_acfc),
];

#[derive(Clone, Copy, Debug)]
struct Span {
    offset: u32,
    length: u32,
    start: u32,
}

#[derive(Debug)]
pub struct AssetPack {
    race_binding: Option<[u8; 32]>,
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    id: String,
    content_sha256: [u8; 32],
    item_owners: Option<BTreeMap<usize, String>>,
    character_owners: Option<BTreeMap<usize, CharacterOwner>>,
    clan_capacity: u32,
    ownership_version: Option<u32>,
    ownership_bytes: Option<Vec<u8>>,
    spans: Vec<Span>,
    payload: Vec<u8>,
    pages: Box<[u64; PAGE_WORDS]>,
    /// Functions of `INTERPRETED` that this pack changes.
    interpreted: Vec<std::ops::Range<u32>>,
    bytes_read: AtomicU64,
}

/// Encode segments. Their order does not matter: the same set always gives the same file.
pub fn encode(
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    segments: Vec<Segment>,
) -> Result<Vec<u8>, String> {
    encode_inner(rom_sha256, dataset_sha256, segments, None)
}

/// A complete map, including an empty one, distinguishes known ownership from a legacy pack.
pub fn encode_with_item_owners(
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    segments: Vec<Segment>,
    owners: &BTreeMap<usize, String>,
) -> Result<Vec<u8>, String> {
    encode_inner(rom_sha256, dataset_sha256, segments, Some(owners))
}

/// A persistent mod identity: the owning mod and its stable local key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModAssetOwner {
    pub mod_id: String,
    pub key: String,
}
pub use ModAssetOwner as CharacterOwner;

pub fn encode_race_probe(
    rom_sha256: [u8; 32],
    segments: Vec<Segment>,
    owners: &crate::rom_data::race_assets::RaceOwners,
) -> Result<Vec<u8>, String> {
    encode_raw(rom_sha256, [0; 32], segments, Some((RACE_PROBE_VERSION, &owners.fingerprint())))
}

pub fn encode_stock_race(
    rom_sha256: [u8; 32],
    segments: Vec<Segment>,
    owners: &crate::rom_data::race_assets::RaceOwners,
) -> Result<Vec<u8>, String> {
    encode_raw(rom_sha256, [0; 32], segments, Some((STOCK_RACE_VERSION, &owners.fingerprint())))
}

/// Encode both ownership maps. This records identities only; callers must
/// enforce mod dependencies and cartridge-save compatibility separately.
pub fn encode_with_character_owners(
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    segments: Vec<Segment>,
    items: &BTreeMap<usize, String>,
    characters: &BTreeMap<usize, CharacterOwner>,
) -> Result<Vec<u8>, String> {
    encode_with_roster_layout(rom_sha256, dataset_sha256, segments, items, characters, false)
}

pub fn encode_with_roster_layout(
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    segments: Vec<Segment>,
    items: &BTreeMap<usize, String>,
    characters: &BTreeMap<usize, CharacterOwner>,
    expanded: bool,
) -> Result<Vec<u8>, String> {
    let capacity = if expanded { CLAN_CAPACITY } else { CLAN_SLOTS };
    encode_with_clan_capacity(rom_sha256, dataset_sha256, segments, items, characters, capacity)
}

pub fn encode_with_clan_capacity(
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    segments: Vec<Segment>,
    items: &BTreeMap<usize, String>,
    characters: &BTreeMap<usize, CharacterOwner>,
    capacity: u32,
) -> Result<Vec<u8>, String> {
    encode_clan_pack(rom_sha256, dataset_sha256, segments, items, characters, capacity, None)
}

pub fn encode_fifty_race(
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    segments: Vec<Segment>,
    items: &BTreeMap<usize, String>,
    characters: &BTreeMap<usize, CharacterOwner>,
    owners: &crate::rom_data::race_assets::RaceOwners,
) -> Result<Vec<u8>, String> {
    encode_clan_pack(rom_sha256, dataset_sha256, segments, items, characters, NEXT_CLAN_CAPACITY, Some(owners.fingerprint()))
}

fn encode_clan_pack(
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    segments: Vec<Segment>,
    items: &BTreeMap<usize, String>,
    characters: &BTreeMap<usize, CharacterOwner>,
    capacity: u32,
    race_binding: Option<[u8; 32]>,
) -> Result<Vec<u8>, String> {
    let (version, schema, clan_capacity) = match (capacity, race_binding) {
        (CLAN_SLOTS, None) => (CHARACTER_OWNERS_VERSION, 2, None),
        (CLAN_CAPACITY, None) => (CLAN_CAPACITY_VERSION, 2, None),
        (NEXT_CLAN_CAPACITY, None) => (FIFTY_CLAN_VERSION, 3, Some(capacity)),
        (NEXT_CLAN_CAPACITY, Some(_)) => (FIFTY_RACE_VERSION, 4, Some(capacity)),
        _ => return Err(format!("Unsupported clan capacity {capacity}")),
    };
    let items: Vec<_> = items.iter().map(|(number, owner)| (*number, owner.clone())).collect();
    let characters: Vec<_> = characters.iter().map(|(number, owner)| (*number, owner.clone())).collect();
    validate_owners(&items)?;
    validate_character_owners(&characters)?;
    let metadata = serde_json::to_vec(&CharacterOwnership { schema, items, characters, clan_capacity, race_binding }).map_err(|e| e.to_string())?;
    encode_raw(rom_sha256, dataset_sha256, segments, Some((version, &metadata)))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ownership {
    schema: u32,
    items: Vec<(usize, String)>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CharacterOwnership {
    schema: u32,
    items: Vec<(usize, String)>,
    characters: Vec<(usize, CharacterOwner)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clan_capacity: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    race_binding: Option<[u8; 32]>,
}

pub(crate) fn valid_owner_name(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64
        && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
        && !id.starts_with(['-', '_'])
}

fn validate_owners(owners: &[(usize, String)]) -> Result<(), String> {
    let mut previous = 600;
    for (number, id) in owners {
        if *number <= previous || *number > 999 || !valid_owner_name(id) {
            return Err("Asset pack has invalid item ownership".into());
        }
        previous = *number;
    }
    Ok(())
}

fn validate_character_owners(owners: &[(usize, CharacterOwner)]) -> Result<(), String> {
    use crate::rom_data::metadata14::{FIRST_AUTHORED_ID, LAST_AUTHORED_ID};
    let mut previous = usize::from(FIRST_AUTHORED_ID) - 1;
    let mut identities = BTreeSet::new();
    for (number, identity) in owners {
        if *number <= previous || *number > usize::from(LAST_AUTHORED_ID)
            || !valid_owner_name(&identity.mod_id) || !valid_owner_name(&identity.key) || !identities.insert(identity) {
            return Err("Asset pack has invalid character ownership".into());
        }
        previous = *number;
    }
    Ok(())
}

fn encode_inner(
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    segments: Vec<Segment>,
    owners: Option<&BTreeMap<usize, String>>,
) -> Result<Vec<u8>, String> {
    let metadata = owners.map(|owners| {
        let items: Vec<_> = owners.iter().map(|(number, owner)| (*number, owner.clone())).collect();
        validate_owners(&items)?;
        serde_json::to_vec(&Ownership { schema: 1, items }).map_err(|e| e.to_string())
    }).transpose()?;
    encode_raw(rom_sha256, dataset_sha256, segments, metadata.as_deref().map(|bytes| (OWNERS_VERSION, bytes)))
}

fn encode_raw(
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    mut segments: Vec<Segment>,
    metadata: Option<(u32, &[u8])>,
) -> Result<Vec<u8>, String> {
    if metadata.is_some_and(|(_, bytes)| bytes.len() > MAX_OWNERS_BYTES) {
        return Err("Asset pack ownership metadata exceeds the size limit".into());
    }
    segments.sort_by_key(|s| s.offset);
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&metadata.map_or(VERSION, |(version, _)| version).to_le_bytes());
    out.extend_from_slice(&rom_sha256);
    out.extend_from_slice(&dataset_sha256);
    out.extend_from_slice(&(segments.len() as u32).to_le_bytes());
    let total: usize = segments.iter().map(|s| s.bytes.len()).sum();
    let size = HEADER + segments.len() * SEGMENT + total + DIGEST + metadata.map_or(0, |(_, bytes)| 4 + bytes.len());
    if size > MAX_PACK_BYTES {
        return Err(format!("Asset pack would take {size} bytes; the limit is {MAX_PACK_BYTES}"));
    }
    out.extend_from_slice(&(total as u32).to_le_bytes());
    if let Some((_, bytes)) = metadata {
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    }
    let mut start = 0u32;
    for segment in &segments {
        for value in [segment.offset, segment.bytes.len() as u32, start] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        start += segment.bytes.len() as u32;
    }
    for segment in &segments {
        out.extend_from_slice(&segment.bytes);
    }
    if let Some((_, bytes)) = metadata {
        out.extend_from_slice(bytes);
    }
    let digest = Sha256::digest(&out);
    out.extend_from_slice(&digest);
    // The reader owns the structural rules, so a built pack is always loadable.
    AssetPack::decode(&out)?;
    Ok(out)
}

impl AssetPack {
    pub fn decode(data: &[u8]) -> Result<Self, String> {
        if data.len() < HEADER + DIGEST || &data[..8] != MAGIC {
            return Err("Not an FFTARecomp asset pack".into());
        }
        if data.len() > MAX_PACK_BYTES {
            return Err("Asset pack exceeds the size limit".into());
        }
        let word = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
        let version = word(8);
        if !matches!(version, VERSION | OWNERS_VERSION | CHARACTER_OWNERS_VERSION | CLAN_CAPACITY_VERSION
            | FIFTY_CLAN_VERSION | RACE_PROBE_VERSION | FIFTY_RACE_VERSION | STOCK_RACE_VERSION)
        {
            return Err(format!("Asset pack version {version} is not supported; rebuild it"));
        }
        let body = &data[..data.len() - DIGEST];
        let digest = Sha256::digest(body);
        if digest[..] != data[body.len()..] {
            return Err("Asset pack is damaged (checksum mismatch)".into());
        }
        let (count, total) = (word(76) as usize, word(80) as usize);
        let (header, metadata_len) = if version != VERSION {
            if body.len() < OWNERS_HEADER { return Err("Asset pack metadata length is missing".into()); }
            (OWNERS_HEADER, word(84) as usize)
        } else { (HEADER, 0) };
        if metadata_len > MAX_OWNERS_BYTES { return Err("Asset pack ownership metadata exceeds the size limit".into()); }
        let payload_at = count
            .checked_mul(SEGMENT)
            .and_then(|n| n.checked_add(header))
            .filter(|&at| at.checked_add(total).and_then(|end| end.checked_add(metadata_len)) == Some(body.len()))
            .ok_or("Asset pack length does not match its segment table")?;
        let payload_end = payload_at + total;
        let mut race_binding = if matches!(version, RACE_PROBE_VERSION | STOCK_RACE_VERSION) {
            Some(body[payload_end..].try_into().map_err(|_| "Invalid race pack binding length")?)
        } else {
            None
        };
        let (item_owners, character_owners) = match version {
            OWNERS_VERSION => {
                let metadata: Ownership = serde_json::from_slice(&body[payload_end..]).map_err(|e| format!("Invalid asset pack item ownership: {e}"))?;
                if metadata.schema != 1 { return Err(format!("Unsupported asset pack item ownership schema {}", metadata.schema)); }
                validate_owners(&metadata.items)?;
                (Some(metadata.items.into_iter().collect::<BTreeMap<_, _>>()), None)
            }
            CHARACTER_OWNERS_VERSION | CLAN_CAPACITY_VERSION | FIFTY_CLAN_VERSION | FIFTY_RACE_VERSION => {
                let metadata: CharacterOwnership = serde_json::from_slice(&body[payload_end..]).map_err(|e| format!("Invalid asset pack character ownership: {e}"))?;
                let expected = match version {
                    FIFTY_RACE_VERSION => (4, Some(NEXT_CLAN_CAPACITY)),
                    FIFTY_CLAN_VERSION => (3, Some(NEXT_CLAN_CAPACITY)),
                    _ => (2, None),
                };
                if (metadata.schema, metadata.clan_capacity) != expected {
                    return Err("Asset pack ownership schema or clan capacity does not match its version".into());
                }
                validate_owners(&metadata.items)?;
                validate_character_owners(&metadata.characters)?;
                if (version == FIFTY_RACE_VERSION) != metadata.race_binding.is_some()
                    || metadata.race_binding == Some([0; 32])
                {
                    return Err("Invalid clan pack race binding".into());
                }
                race_binding = metadata.race_binding;
                (Some(metadata.items.into_iter().collect()), Some(metadata.characters.into_iter().collect::<BTreeMap<_, _>>()))
            }
            _ => (None, None),
        };
        let mut pages = Box::new([0u64; PAGE_WORDS]);
        let mut spans = Vec::with_capacity(count);
        let (mut next_offset, mut next_start) = (0u32, 0u32);
        for i in 0..count {
            let at = header + i * SEGMENT;
            let span = Span { offset: word(at), length: word(at + 4), start: word(at + 8) };
            let end = span.offset.checked_add(span.length).filter(|&end| end <= GUEST_END);
            let (Some(end), true, true, true) = (
                end,
                span.length != 0,
                span.offset >= next_offset,
                span.start == next_start,
            ) else {
                return Err(format!("Asset pack segment {i} is empty, out of order or out of range"));
            };
            for page in span.offset >> PAGE_SHIFT..=(end - 1) >> PAGE_SHIFT {
                pages[page as usize / 64] |= 1 << (page % 64);
            }
            next_offset = end;
            next_start = span.start.checked_add(span.length).ok_or("Asset pack payload overflow")?;
            spans.push(span);
        }
        if next_start as usize != total {
            return Err("Asset pack payload does not match its segments".into());
        }
        let rom_sha256: [u8; 32] = data[12..44].try_into().unwrap();
        let clan_capacity = match version {
            CLAN_CAPACITY_VERSION => CLAN_CAPACITY,
            FIFTY_CLAN_VERSION | FIFTY_RACE_VERSION => NEXT_CLAN_CAPACITY,
            _ => CLAN_SLOTS,
        };
        // A state may contain item IDs even if the same guest bytes are supplied by
        // another mod. Include semantic ownership, not its JSON formatting.
        let mut content = Sha256::new();
        content.update(&body[header..payload_end]);
        if version == CLAN_CAPACITY_VERSION {
            content.update(b"\0FFTAPACK-EXPANDED-CLAN-v1\0");
        }
        if clan_capacity == NEXT_CLAN_CAPACITY {
            content.update(b"\0FFTAPACK-50-MEMBER-CLAN-v1\0");
        }
        if let Some(binding) = race_binding {
            content.update(b"\0FFTAPACK-RACE-PROBE-v1\0");
            content.update(binding);
        }
        if let Some(owners) = item_owners.as_ref().filter(|owners| !owners.is_empty()) {
            content.update(b"\0FFTAPACK-ITEM-OWNERS-v1\0");
            for (number, owner) in owners {
                content.update((*number as u16).to_le_bytes());
                content.update([owner.len() as u8]);
                content.update(owner.as_bytes());
            }
        }
        if let Some(owners) = character_owners.as_ref().filter(|owners| !owners.is_empty()) {
            content.update(b"\0FFTAPACK-CHARACTER-OWNERS-v1\0");
            for (number, identity) in owners {
                content.update([*number as u8]);
                for part in [&identity.mod_id, &identity.key] {
                    content.update([part.len() as u8]);
                    content.update(part.as_bytes());
                }
            }
        }
        let changes = |at: u32| spans.iter().any(|span| (span.offset..span.offset + span.length).contains(&at));
        let interpreted = INTERPRETED.into_iter()
            .chain(crate::rom_data::text_assets::STORY_NAME_SEARCHES)
            .chain([crate::rom_data::metadata14::WIDE_NAME_CODE_CHANGE])
            .chain(crate::rom_data::metadata14::ENCOUNTER_CODE_CHANGES)
            .chain(crate::rom_data::clan_save_assets::CODE_CHANGES)
            .chain(crate::rom_data::clan_fifty_hooks::CODE_CHANGES)
            .chain(crate::rom_data::clan_roster_assets::CODE_CHANGES)
            .chain([
                crate::rom_data::clan_roster_assets::PARTY_IMAGE_CODE_CHANGE,
                crate::rom_data::clan_roster_assets::PARTY_SPRITE_CODE_CHANGE,
            ])
            .chain([crate::rom_data::recruit_assets::AUTHORED_CODE_CHANGE, crate::rom_data::recruit_assets::LIST_CODE_CHANGE, crate::rom_data::recruit_assets::RACE_LOADOUT_CODE_CHANGE])
            .chain([crate::rom_data::event_assets::AUTHORED_SPEAKER_CODE_CHANGE])
            .chain(crate::rom_data::race_assets::CODE_CHANGES)
            .chain([crate::rom_data::metadata28::AUTHORED_PROPERTY_CODE_CHANGE])
            .chain(crate::rom_data::metadata28::AUTHORED_DIRECT_CODE_CHANGES)
            .chain(crate::rom_data::race_save_probe::CODE_CHANGES)
            .filter(|(at, _)| changes(*at))
            .map(|(_, function)| function)
            .collect();
        let pack = Self {
            race_binding,
            interpreted,
            rom_sha256,
            dataset_sha256: data[44..76].try_into().unwrap(),
            id: digest.iter().map(|b| format!("{b:02x}")).collect(),
            content_sha256: content.finalize().into(),
            item_owners,
            character_owners,
            clan_capacity,
            ownership_version: (version != VERSION).then_some(version),
            ownership_bytes: (version != VERSION).then(|| body[payload_end..].to_vec()),
            spans,
            payload: body[payload_at..payload_end].to_vec(),
            pages,
            bytes_read: AtomicU64::new(0),
        };
        if let Some(binding) = race_binding.filter(|_| clan_capacity == CLAN_SLOTS) {
            use crate::rom_data::{clan_save_assets::WRITE_CALL, race_save_probe};
            let slot = (WRITE_CALL - 0x0800_0000) as usize;
            let target = u32::from_le_bytes(std::array::from_fn(|i| pack.byte(slot + 4 + i).unwrap_or(0)));
            let start = target.checked_sub(0x0800_0001)
                .filter(|offset| (EXTENSION_START..GUEST_END).contains(offset) && offset % 4 == 0)
                .ok_or("Race asset pack has no valid Flash writer")?;
            let rom = rom_sha256.iter().map(|b| format!("{b:02x}")).collect::<String>();
            for expected in race_save_probe::build_with_binding(
                &rom, binding, &mut Extension { next: start }, version == STOCK_RACE_VERSION,
            )? {
                if expected.bytes.iter().enumerate().any(|(i, &byte)| pack.byte(expected.offset as usize + i) != Some(byte)) {
                    return Err(format!("Race asset pack has a mismatched save patch at {:06X}", expected.offset));
                }
            }
        }
        if clan_capacity != CLAN_SLOTS {
            let rom = rom_sha256.iter().map(|b| format!("{b:02x}")).collect::<String>();
            let mut extension = Extension::default();
            let required = if clan_capacity == NEXT_CLAN_CAPACITY {
                clan_roster_assets::build_fifty_party_with_discovery(&rom, &mut extension, race_binding.is_some())?
            } else if pack.uses_paged_characters() {
                clan_roster_assets::build_paged_twenty_seven(&rom, &mut extension)?
            } else {
                clan_roster_assets::build(&rom, &mut extension)?
            };
            for segment in required {
                let expected = pack.spans.binary_search_by_key(&segment.offset, |span| span.offset)
                    .ok().map(|at| pack.spans[at])
                    .filter(|span| span.length as usize == segment.bytes.len());
                if expected.is_none_or(|span| {
                    let start = payload_at + span.start as usize;
                    body[start..start + span.length as usize] != segment.bytes
                }) {
                    return Err(format!("Expanded clan pack is missing its runtime patch at {:06X}", segment.offset));
                }
            }
        }
        Ok(pack)
    }

    /// The file this pack was read from.
    pub fn file(&self) -> Result<Vec<u8>, String> {
        let segments = self.segments().map(|(offset, bytes)| Segment { offset, bytes: bytes.to_vec() });
        self.file_with_segments(segments.collect())
    }

    /// Encode replacement segments under the same ROM, dataset and ownership metadata.
    pub fn file_with_segments(&self, segments: Vec<Segment>) -> Result<Vec<u8>, String> {
        encode_raw(self.rom_sha256, self.dataset_sha256, segments, self.ownership_version.zip(self.ownership_bytes.as_deref()))
    }

    /// `None` means the pack predates ownership records; an empty map is known empty.
    pub fn item_owners(&self) -> Option<&BTreeMap<usize, String>> { self.item_owners.as_ref() }

    /// `None` means this pack predates character ownership records.
    pub fn character_owners(&self) -> Option<&BTreeMap<usize, CharacterOwner>> { self.character_owners.as_ref() }

    pub fn uses_paged_characters(&self) -> bool { metadata14::uses_paged_workspace(self) }

    pub fn race_binding(&self) -> Option<&[u8; 32]> { self.race_binding.as_ref() }

    pub fn uses_stock_race_transport(&self) -> bool {
        self.ownership_version == Some(STOCK_RACE_VERSION)
    }

    pub(crate) fn content_identity(&self) -> [u8; 32] { self.content_sha256 }

    pub fn clan_capacity(&self) -> u32 {
        self.clan_capacity
    }

    /// SHA-256 of the whole pack; identifies the file in logs and caches.
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn rom_sha256(&self) -> &[u8; 32] {
        &self.rom_sha256
    }
    pub fn dataset_sha256(&self) -> &[u8; 32] {
        &self.dataset_sha256
    }
    pub fn payload_bytes(&self) -> usize {
        self.payload.len()
    }
    /// Guest bytes served so far, for diagnostics.
    pub fn bytes_read(&self) -> u64 {
        self.bytes_read.load(Ordering::Relaxed)
    }
    pub fn segments(&self) -> impl ExactSizeIterator<Item = (u32, &[u8])> {
        self.spans.iter().map(|s| {
            (s.offset, &self.payload[s.start as usize..(s.start + s.length) as usize])
        })
    }

    /// True when an access at `index` may meet pack data. Accesses take at most four bytes,
    /// so checking both end pages is exact enough to keep unrelated reads fast.
    #[inline]
    pub fn touches(&self, index: usize, length: usize) -> bool {
        let page = |at: usize| {
            let page = at >> PAGE_SHIFT;
            self.pages.get(page / 64).is_some_and(|word| word >> (page % 64) & 1 != 0)
        };
        page(index) || page(index + length - 1)
    }

    /// True where the pack has its own byte.
    pub fn covers(&self, index: usize) -> bool {
        let at = self.spans.partition_point(|s| s.offset as usize <= index);
        self.touches(index, 1) && at > 0 && index < (self.spans[at - 1].offset + self.spans[at - 1].length) as usize
    }

    /// One pack byte, or None where the pack leaves the base data in place.
    #[inline]
    pub fn byte(&self, index: usize) -> Option<u8> {
        let at = self.spans.partition_point(|s| s.offset as usize <= index).checked_sub(1)?;
        let span = self.spans[at];
        let inside = index - span.offset as usize;
        if inside >= span.length as usize {
            return None;
        }
        self.bytes_read.fetch_add(1, Ordering::Relaxed);
        Some(self.payload[span.start as usize + inside])
    }
}

impl crate::MemMap {
    /// What a snapshot of this machine depends on: the ROM, plus the bytes served by an
    /// active pack. Guest RAM can point at relocated assets, and saved item IDs need the
    /// same owners. A pack without segments or owners counts as no pack; dataset or
    /// tool revisions with the same bytes and owners keep the same identity.
    pub(crate) fn snapshot_identity(&self) -> [u8; 32] {
        let rom = Sha256::digest(&self.rom);
        match &self.asset_pack {
            Some(pack) if !pack.spans.is_empty() || pack.clan_capacity() != CLAN_SLOTS || pack.item_owners.as_ref().is_some_and(|owners| !owners.is_empty()) || pack.character_owners.as_ref().is_some_and(|owners| !owners.is_empty()) => {
                Sha256::new().chain_update(rom).chain_update(pack.content_sha256).finalize().into()
            }
            _ => rom.into(),
        }
    }

    /// Attach or remove a pack. The cartridge image and machine identity do not change, so
    /// callers must keep snapshots of packed and unpacked sessions apart.
    pub fn set_asset_pack(
        &mut self,
        pack: Option<std::sync::Arc<AssetPack>>,
    ) -> Result<(), String> {
        if let Some(pack) = &pack {
            if pack.rom_sha256()[..] != Sha256::digest(&self.rom)[..] {
                return Err("This asset pack was built for a different ROM".into());
            }
            if self.rom.len() > EXTENSION_START as usize
                && pack.spans.last().is_some_and(|s| s.offset + s.length > EXTENSION_START)
            {
                return Err("This ROM leaves no room for relocated assets".into());
            }
        }
        let paged = crate::rom_data::clan_save_assets::has_character_workspace(self.ewram.len());
        let race = pack.as_ref().is_some_and(|pack| pack.race_binding().is_some());
        let previous_race = self.asset_pack.as_ref().is_some_and(|pack| pack.race_binding().is_some());
        let capacity = pack.as_ref().map_or(CLAN_SLOTS, |pack| pack.clan_capacity());
        if previous_race {
            if self.asset_pack.as_ref().map(|pack| pack.content_sha256) != pack.as_ref().map(|pack| pack.content_sha256) {
                return Err("Restart the game to change a race asset pack".into());
            }
            self.asset_pack = pack;
            return Ok(());
        }
        if race {
            if self.frames != 0 || self.clock != 0 || self.clan_capacity() != CLAN_SLOTS {
                return Err("Start a fresh EUR game to attach a race asset pack".into());
            }
            if capacity == CLAN_SLOTS {
                crate::rom_data::race_assets::prepare_job_discovery_probe(self)?;
                self.asset_pack = pack;
                return Ok(());
            }
        }
        if paged && self.asset_pack.as_ref().map(|pack| pack.content_sha256) != pack.as_ref().map(|pack| pack.content_sha256) {
            return Err("Restart the game to change a paged character asset pack".into());
        }
        let seed = if paged {
            None
        } else {
            pack.as_ref().map(|pack| metadata14::workspace_seed(pack, &self.rom)).transpose()?.flatten()
        };
        let previous = self.clan_capacity();
        if capacity != previous {
            if self.frames != 0 || previous == NEXT_CLAN_CAPACITY {
                return Err("Restart the game to change the clan capacity".into());
            }
            match capacity {
                NEXT_CLAN_CAPACITY => clan_fifty_save::prepare_cartridge(self)?,
                CLAN_CAPACITY => crate::rom_data::clan_save_assets::prepare_workspace(self)?,
                _ => self.ewram.truncate(crate::mem::STOCK_EWRAM_BYTES),
            }
        }
        if race {
            crate::rom_data::clan_save_assets::prepare_fifty_race_workspace(self);
        }
        if let Some(seed) = seed {
            if !clan_fifty_save::is_prepared(self) {
                clan_fifty_save::prepare_paged_cartridge(self, capacity)?;
            } else {
                clan_fifty_save::enable_paged_cartridge(self)?;
            }
            self.ewram.extend(seed);
        }
        self.asset_pack = pack;
        Ok(())
    }
    pub fn expanded_clan(&self) -> bool {
        self.clan_capacity() != CLAN_SLOTS
    }
    pub fn clan_capacity(&self) -> u32 {
        self.asset_pack.as_ref().map_or(CLAN_SLOTS, |pack| pack.clan_capacity())
    }
    pub fn asset_pack(&self) -> Option<&std::sync::Arc<AssetPack>> {
        self.asset_pack.as_ref()
    }
    /// True when the pack replaces the code at this guest address, or brings its own there.
    /// A translation of the original code does not have it, so it must be interpreted.
    #[inline]
    pub fn code_changed(&self, address: u32) -> bool {
        let at = address & 0x01ff_ffff;
        self.asset_pack.as_ref().is_some_and(|pack| {
            address >> 25 == 4
                // The full second-tier patch does not have a verified translated-code boundary map.
                && (pack.clan_capacity() == NEXT_CLAN_CAPACITY || pack.covers(at as usize)
                    || pack.interpreted.iter().any(|function| function.contains(&at)))
        })
    }
    #[inline]
    pub(crate) fn packed(&self, index: usize, length: usize) -> bool {
        self.asset_pack.as_ref().is_some_and(|pack| pack.touches(index, length))
    }
}

#[cfg(test)]
#[path = "asset_pack_tests.rs"]
mod tests;
