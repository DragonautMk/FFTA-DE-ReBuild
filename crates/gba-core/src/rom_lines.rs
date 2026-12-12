//! Flat copy of the cartridge as the decoded dataset serves it.
//!
//! The dataset resolves each read through a long list of resource families.
//! The result never changes while a dataset is attached, so each 64-byte line
//! is resolved once, on its first read, and copied from here afterwards.
//! Usage counters and the read audit see only that first read: diagnostic
//! builds leave this off.
const LINE: usize = 64;

pub(crate) struct RomLines {
    ready: Vec<u64>,
    bytes: Vec<u8>,
}

impl RomLines {
    pub(crate) fn new(rom_len: usize) -> Self {
        let lines = rom_len / LINE;
        Self { ready: vec![0; lines.div_ceil(64)], bytes: vec![0; lines * LINE] }
    }

    /// `None` when the read crosses a line or lies outside the image.
    #[inline]
    pub(crate) fn read<const N: usize>(
        &mut self,
        index: usize,
        resolve: impl Fn(usize) -> [u8; 4],
    ) -> Option<[u8; N]> {
        if index % LINE + N > LINE || index + N > self.bytes.len() {
            return None;
        }
        let line = index / LINE;
        if self.ready[line / 64] >> (line % 64) & 1 == 0 {
            let start = line * LINE;
            for (word, out) in self.bytes[start..start + LINE].chunks_exact_mut(4).enumerate() {
                out.copy_from_slice(&resolve(start + word * 4));
            }
            self.ready[line / 64] |= 1 << (line % 64);
        }
        self.bytes[index..index + N].try_into().ok()
    }
}

impl crate::MemMap {
    /// Serve ROM reads from a flat copy of the attached dataset.
    pub fn cache_rom_reads(&mut self) {
        self.rom_lines = Some(Box::new(RomLines::new(self.rom.len())));
    }

    pub fn stop_caching_rom_reads(&mut self) {
        self.rom_lines = None;
    }

    pub fn caches_rom_reads(&self) -> bool {
        self.rom_lines.is_some()
    }

    #[inline]
    pub(crate) fn rom_line<const N: usize>(&mut self, index: usize) -> Option<[u8; N]> {
        let mut lines = self.rom_lines.take()?;
        let bytes = lines.read(index, |at| {
            let original = || self.rom[at..at + 4].try_into().unwrap();
            if !self.resource_page(at) {
                return original();
            }
            self.rom_resources
                .as_ref()
                .and_then(|resources| resources.guest_read::<4>(at, &self.rom))
                .unwrap_or_else(original)
        });
        self.rom_lines = Some(lines);
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn lines_resolve_once_and_refuse_crossing_reads() {
        let calls = Cell::new(0);
        let source: Vec<u8> = (0..=255).collect();
        let resolve = |at: usize| {
            calls.set(calls.get() + 1);
            source[at..at + 4].try_into().unwrap()
        };
        let mut lines = RomLines::new(256);
        assert_eq!(lines.read::<4>(64, resolve), Some([64, 65, 66, 67]));
        assert_eq!(lines.read::<1>(127, resolve), Some([127]));
        assert_eq!(lines.read::<2>(91, resolve), Some([91, 92]));
        assert_eq!(calls.get(), 16);
        assert_eq!(lines.read::<2>(127, resolve), None);
        assert_eq!(lines.read::<4>(254, resolve), None);
        assert_eq!(lines.read::<1>(256, resolve), None);
        assert_eq!(calls.get(), 16);
    }
}
