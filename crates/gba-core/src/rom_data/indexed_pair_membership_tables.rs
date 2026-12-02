//! European membership, weighted, and byte-indexed pair tables.
use std::ops::Range;

pub(super) const PACKED_BYTES: u64 = 488;

// The remaining 168 indexed pairs belong to gameplay.linked-records4.
pub(super) const SOURCES: [(Range<u32>, &str); 13] = [
    (0x131190..0x131194, "table-bank-reader-literal"),
    (0x13119c..0x1311a0, "table-bank-reader-literal"),
    (0x1311a8..0x1311ac, "table-bank-reader-literal"),
    (0x1311b4..0x1311b8, "table-bank-reader-literal"),
    (0x1311c0..0x1311c4, "table-bank-reader-literal"),
    (0x131418..0x13141c, "table-bank-reader-literal"),
    (0x131470..0x131474, "table-bank-reader-literal"),
    (0x1315ec..0x1315f0, "table-bank-reader-literal"),
    (0x13169c..0x1316a0, "table-bank-reader-literal"),
    (0x131710..0x131714, "table-bank-reader-literal"),
    (0x132c18..0x132c1c, "table-bank-reader-literal"),
    (0x132e30..0x132e34, "table-bank-reader-literal"),
    (0x3ad480..0x3ad638, "table-bank-values"),
];
