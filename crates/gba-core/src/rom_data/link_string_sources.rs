//! EUR link protocol string sources and original reader literals.
//! Source bounds and ownership are established by scripts/stage_specs/e693.py.
use std::ops::Range;

pub(super) const PACKED_BYTES: u64 = 308;
pub(super) const SOURCES: [(Range<u32>, &str); 12] = [
    (0x0c94c4..0x0c94cc, "link-string-literal"),
    (0x0c9b74..0x0c9b7c, "link-string-literal"),
    (0x0c9b84..0x0c9b8c, "link-string-literal"),
    (0x0c9ba0..0x0c9ba8, "link-string-literal"),
    (0x0c9e3c..0x0c9e44, "link-string-literal"),
    (0x0c9e5c..0x0c9e64, "link-string-literal"),
    (0x0ca3f0..0x0ca3f8, "link-string-literal"),
    (0x0ca42c..0x0ca434, "link-string-literal"),
    (0x0caa18..0x0caa20, "link-string-literal"),
    (0x0caf60..0x0caf68, "link-string-literal"),
    (0x147e98..0x147ea0, "link-strlen-literal"),
    (0x14d3a4..0x14d480, "link-string-aligned"),
];
