//! Compiled asset pack: one indexed binary of guest-ROM byte ranges that the memory bus
//! serves ahead of the decoded dataset and the cartridge image. Layout and rules:
//! docs/asset_pack.md.
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};

pub const MAGIC: &[u8; 8] = b"FFTAPACK";
pub const VERSION: u32 = 1;
/// Guest ROM offset where relocated data starts. The cartridge ends here; the bus decodes
/// up to [`GUEST_END`].
pub const EXTENSION_START: u32 = 0x0100_0000;
pub const GUEST_END: u32 = 0x0200_0000;
pub const MAX_PACK_BYTES: usize = 64 * 1024 * 1024;
const HEADER: usize = 8 + 4 + 32 + 32 + 4 + 4;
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
    rom_sha256: [u8; 32],
    dataset_sha256: [u8; 32],
    id: String,
    content_sha256: [u8; 32],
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
    mut segments: Vec<Segment>,
) -> Result<Vec<u8>, String> {
    segments.sort_by_key(|s| s.offset);
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&rom_sha256);
    out.extend_from_slice(&dataset_sha256);
    out.extend_from_slice(&(segments.len() as u32).to_le_bytes());
    let total: usize = segments.iter().map(|s| s.bytes.len()).sum();
    let size = HEADER + segments.len() * SEGMENT + total + DIGEST;
    if size > MAX_PACK_BYTES {
        return Err(format!("Asset pack would take {size} bytes; the limit is {MAX_PACK_BYTES}"));
    }
    out.extend_from_slice(&(total as u32).to_le_bytes());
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
        if word(8) != VERSION {
            return Err(format!("Asset pack version {} is not supported; rebuild it", word(8)));
        }
        let body = &data[..data.len() - DIGEST];
        let digest = Sha256::digest(body);
        if digest[..] != data[body.len()..] {
            return Err("Asset pack is damaged (checksum mismatch)".into());
        }
        let (count, total) = (word(76) as usize, word(80) as usize);
        let payload_at = count
            .checked_mul(SEGMENT)
            .and_then(|n| n.checked_add(HEADER))
            .filter(|&at| at.checked_add(total) == Some(body.len()))
            .ok_or("Asset pack length does not match its segment table")?;
        let mut pages = Box::new([0u64; PAGE_WORDS]);
        let mut spans = Vec::with_capacity(count);
        let (mut next_offset, mut next_start) = (0u32, 0u32);
        for i in 0..count {
            let at = HEADER + i * SEGMENT;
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
        let changes = |at: u32| spans.iter().any(|span| (span.offset..span.offset + span.length).contains(&at));
        let interpreted = INTERPRETED.into_iter().filter(|(at, _)| changes(*at)).map(|(_, function)| function).collect();
        Ok(Self {
            interpreted,
            rom_sha256: data[12..44].try_into().unwrap(),
            dataset_sha256: data[44..76].try_into().unwrap(),
            id: digest.iter().map(|b| format!("{b:02x}")).collect(),
            content_sha256: Sha256::digest(&body[HEADER..]).into(),
            spans,
            payload: body[payload_at..].to_vec(),
            pages,
            bytes_read: AtomicU64::new(0),
        })
    }

    /// The file this pack was read from.
    pub fn file(&self) -> Result<Vec<u8>, String> {
        let segments = self.segments().map(|(offset, bytes)| Segment { offset, bytes: bytes.to_vec() });
        encode(self.rom_sha256, self.dataset_sha256, segments.collect())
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
    /// active pack. Guest RAM can point at relocated assets, so a snapshot is only valid
    /// where those bytes exist. A pack without changes counts as no pack, and dataset or
    /// tool revisions that build the same bytes keep the same identity.
    pub(crate) fn snapshot_identity(&self) -> [u8; 32] {
        let rom = Sha256::digest(&self.rom);
        match &self.asset_pack {
            Some(pack) if !pack.spans.is_empty() => {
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
        self.asset_pack = pack;
        Ok(())
    }
    pub fn asset_pack(&self) -> Option<&std::sync::Arc<AssetPack>> {
        self.asset_pack.as_ref()
    }
    /// True when the pack replaces the code at this guest address, or brings its own there.
    /// A translation of the original code does not have it, so it must be interpreted.
    #[inline]
    pub fn code_changed(&self, address: u32) -> bool {
        let at = address & 0x01ff_ffff;
        self.asset_pack.as_ref().is_some_and(|pack| address >> 25 == 4 && (pack.covers(at as usize) || pack.interpreted.iter().any(|function| function.contains(&at))))
    }
    #[inline]
    pub(crate) fn packed(&self, index: usize, length: usize) -> bool {
        self.asset_pack.as_ref().is_some_and(|pack| pack.touches(index, length))
    }
}

#[cfg(test)]
#[path = "asset_pack_tests.rs"]
mod tests;
