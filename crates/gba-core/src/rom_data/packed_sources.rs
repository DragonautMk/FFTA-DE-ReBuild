//! Declarative registry of raw packed-source resources.
//!
//! A packed-source resource is a list of original ROM spans copied verbatim
//! into one `.bin` file, with each span's offset, length, SHA-256 and role in
//! the manifest. At runtime the bytes are served back to the guest at their
//! original addresses. Extraction, verification, dataset I/O, size budgets,
//! runtime attachment and guest reads are all driven by this table, so a new
//! table of this kind needs only its `SOURCES` module and one entry here.
//!
//! The entries must stay in manifest order: the extraction emits them after
//! every other resource of the current schema, in this order, so existing
//! datasets keep byte-identical manifests.
use std::ops::Range;

use super::{
    flash_and_division_tables, indexed_pair_membership_tables, menu_selection_banks,
    queued_matrix_sources, FIRAGA_COPIED_MATRICES_ID, RECORDS4_ID,
};

/// One raw packed-source resource.
#[derive(Debug, PartialEq, Eq)]
pub struct PackedSourceSpec {
    pub id: &'static str,
    pub file: &'static str,
    pub format: &'static str,
    /// Human-readable name used in error messages.
    pub label: &'static str,
    /// Input guard for the dataset file; equals the packed source length.
    pub max_file_bytes: u64,
    pub sources: &'static [(Range<u32>, &'static str)],
    pub dependencies: &'static [&'static str],
    /// The resource is emitted for every (extractor, decoder) revision above this one.
    pub after_revision: (u32, u32),
}

impl PackedSourceSpec {
    pub fn present_at(&self, revision: (u32, u32)) -> bool {
        revision > self.after_revision
    }
}

pub const QUEUED_MATRIX_SOURCES: PackedSourceSpec = PackedSourceSpec {
    id: super::QUEUED_MATRIX_SOURCES_ID,
    file: super::QUEUED_MATRIX_SOURCES_FILE,
    format: super::QUEUED_MATRIX_SOURCES_FORMAT,
    label: "Queued matrix sources",
    max_file_bytes: super::MAX_QUEUED_MATRIX_SOURCES_FILE_BYTES,
    sources: &queued_matrix_sources::SOURCES,
    dependencies: &[FIRAGA_COPIED_MATRICES_ID],
    after_revision: super::PRE_QUEUED_MATRIX_SOURCES_REVISION,
};

pub const MENU_SELECTION_BANKS: PackedSourceSpec = PackedSourceSpec {
    id: super::MENU_SELECTION_BANKS_ID,
    file: super::MENU_SELECTION_BANKS_FILE,
    format: super::MENU_SELECTION_BANKS_FORMAT,
    label: "Menu selection bank",
    max_file_bytes: super::MAX_MENU_SELECTION_BANKS_FILE_BYTES,
    sources: &menu_selection_banks::SOURCES,
    dependencies: &[],
    after_revision: super::PRE_MENU_SELECTION_BANKS_REVISION,
};

pub const FLASH_AND_DIVISION_TABLES: PackedSourceSpec = PackedSourceSpec {
    id: super::FLASH_AND_DIVISION_TABLES_ID,
    file: super::FLASH_AND_DIVISION_TABLES_FILE,
    format: super::FLASH_AND_DIVISION_TABLES_FORMAT,
    label: "Flash and division tables",
    max_file_bytes: super::MAX_FLASH_AND_DIVISION_TABLES_FILE_BYTES,
    sources: &flash_and_division_tables::SOURCES,
    dependencies: &[],
    after_revision: super::PRE_FLASH_AND_DIVISION_TABLES_REVISION,
};

pub const INDEXED_PAIR_MEMBERSHIP_TABLES: PackedSourceSpec = PackedSourceSpec {
    id: super::INDEXED_PAIR_MEMBERSHIP_TABLES_ID,
    file: super::INDEXED_PAIR_MEMBERSHIP_TABLES_FILE,
    format: super::INDEXED_PAIR_MEMBERSHIP_TABLES_FORMAT,
    label: "Indexed pair and membership tables",
    max_file_bytes: super::MAX_INDEXED_PAIR_MEMBERSHIP_TABLES_FILE_BYTES,
    sources: &indexed_pair_membership_tables::SOURCES,
    dependencies: &[RECORDS4_ID],
    after_revision: super::PRE_INDEXED_PAIR_MEMBERSHIP_TABLES_REVISION,
};

/// All packed-source resources, in manifest order.
pub static PACKED_SOURCE_RESOURCES: [&PackedSourceSpec; 4] = [
    &QUEUED_MATRIX_SOURCES,
    &MENU_SELECTION_BANKS,
    &FLASH_AND_DIVISION_TABLES,
    &INDEXED_PAIR_MEMBERSHIP_TABLES,
];

/// An empty set, for callers without packed-source files.
pub static NO_PACKED_SOURCES: PackedSourceFiles = PackedSourceFiles::new();

/// Packed-source bytes keyed by resource ID, in registry order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackedSourceFiles(Vec<(&'static PackedSourceSpec, Vec<u8>)>);

impl PackedSourceFiles {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Insert in registry order; replaces an existing entry for the same spec.
    pub fn insert(&mut self, spec: &'static PackedSourceSpec, bytes: Vec<u8>) {
        if let Some(entry) = self.0.iter_mut().find(|(item, _)| item.id == spec.id) {
            entry.1 = bytes;
            return;
        }
        let rank = |id: &str| PACKED_SOURCE_RESOURCES.iter().position(|item| item.id == id);
        let at = self.0.iter().position(|(item, _)| rank(item.id) > rank(spec.id)).unwrap_or(self.0.len());
        self.0.insert(at, (spec, bytes));
    }

    pub fn get(&self, id: &str) -> Option<&[u8]> {
        self.0.iter().find(|(spec, _)| spec.id == id).map(|(_, bytes)| bytes.as_slice())
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Vec<u8>> {
        self.0.iter_mut().find(|(spec, _)| spec.id == id).map(|(_, bytes)| bytes)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'static PackedSourceSpec, &[u8])> + '_ {
        self.0.iter().map(|(spec, bytes)| (*spec, bytes.as_slice()))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn total_bytes(&self) -> usize {
        self.0.iter().fold(0usize, |total, (_, bytes)| total.saturating_add(bytes.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_is_unique_ordered_and_guards_match_sources() {
        let mut previous = (0, 0);
        for (index, spec) in PACKED_SOURCE_RESOURCES.iter().enumerate() {
            assert!(spec.after_revision > previous, "{} is out of revision order", spec.id);
            previous = spec.after_revision;
            assert!(PACKED_SOURCE_RESOURCES[..index].iter().all(|other| other.id != spec.id && other.file != spec.file));
            let length: u64 = spec.sources.iter().map(|(range, _)| u64::from(range.end - range.start)).sum();
            assert_eq!(length, spec.max_file_bytes, "{} guard differs from its sources", spec.id);
            assert!(spec.sources.windows(2).all(|pair| pair[0].0.end <= pair[1].0.start), "{} spans overlap", spec.id);
        }
    }

    #[test]
    fn files_keep_registry_order() {
        let mut files = PackedSourceFiles::new();
        files.insert(&FLASH_AND_DIVISION_TABLES, vec![3]);
        files.insert(&QUEUED_MATRIX_SOURCES, vec![1]);
        files.insert(&INDEXED_PAIR_MEMBERSHIP_TABLES, vec![4]);
        files.insert(&MENU_SELECTION_BANKS, vec![2]);
        files.insert(&QUEUED_MATRIX_SOURCES, vec![1, 1]);
        let order: Vec<_> = files.iter().map(|(spec, bytes)| (spec.id, bytes.len())).collect();
        assert_eq!(order, [
            (QUEUED_MATRIX_SOURCES.id, 2),
            (MENU_SELECTION_BANKS.id, 1),
            (FLASH_AND_DIVISION_TABLES.id, 1),
            (INDEXED_PAIR_MEMBERSHIP_TABLES.id, 1),
        ]);
        assert_eq!(files.total_bytes(), 5);
        assert_eq!(files.get(MENU_SELECTION_BANKS.id), Some(&[2][..]));
    }
}
