//! EUR single-element effect producers and their addressing literals.
//! Source bounds and ownership are established by scripts/stage_specs/e696.py.
use std::ops::Range;

pub(super) const PACKED_BYTES: u64 = 84;
pub(super) const SOURCES: [(Range<u32>, &str); 21] = [
    (0x0e2030..0x0e2034, "effect-group-callback-literal"),
    (0x0f8b58..0x0f8b5c, "effect-group-producer-literal"),
    (0x0f9514..0x0f9518, "effect-group-producer-literal"),
    (0x0fb82c..0x0fb830, "effect-group-producer-literal"),
    (0x0fbf94..0x0fbf98, "effect-group-producer-literal"),
    (0x0fdda4..0x0fdda8, "effect-group-producer-literal"),
    (0x0fe21c..0x0fe220, "effect-group-producer-literal"),
    (0x1018c8..0x1018cc, "effect-group-producer-literal"),
    (0x10fbe0..0x10fbe4, "effect-group-producer-literal"),
    (0x11cd80..0x11cd84, "effect-group-producer-literal"),
    (0x11d630..0x11d634, "effect-group-producer-literal"),
    (0x3a021c..0x3a0220, "effect-group-element"),
    (0x3a048c..0x3a0490, "effect-group-element"),
    (0x3a0d90..0x3a0d94, "effect-group-element"),
    (0x3a0fac..0x3a0fb0, "effect-group-element"),
    (0x3a17a4..0x3a17a8, "effect-group-element"),
    (0x3a1838..0x3a183c, "effect-group-element"),
    (0x3a27d8..0x3a27dc, "effect-group-element"),
    (0x3a729c..0x3a72a0, "effect-group-element"),
    (0x3ab294..0x3ab298, "effect-group-element"),
    (0x3ab478..0x3ab47c, "effect-group-element"),
];
