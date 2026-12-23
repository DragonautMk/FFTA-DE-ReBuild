//! EUR compact OBJ producer descriptors and source literals.
//! Source bounds and ownership are established by scripts/stage_specs/e681_current.py.
use std::ops::Range;

pub(super) const PACKED_BYTES: u64 = 204;
pub(super) const SOURCES: [(Range<u32>, &str); 7] = [
    (0x0f3a28..0x0f3a2c, "residual-obj-reader-literals"),
    (0x1118ec..0x1118f0, "residual-obj-reader-literals"),
    (0x14d908..0x14d90c, "residual-obj-pointer-directories"),
    (0x39ebdc..0x39ebf4, "residual-obj-descriptors"),
    (0x3a33b0..0x3a33e0, "residual-obj-descriptors"),
    (0x3a6d6c..0x3a6d9c, "residual-obj-descriptors"),
    (0x3a7850..0x3a7898, "residual-obj-descriptors"),
];
