//! EUR branch-selected timed-sound records and source literals.
//! Source bounds and ownership are established by scripts/stage_specs/e699.py.
use std::ops::Range;

pub(super) const PACKED_BYTES: u64 = 108;
pub(super) const SOURCES: [(Range<u32>, &str); 14] = [
    (0x0e263c..0x0e2640, "timed-sound-literal"),
    (0x0f68e0..0x0f68e4, "timed-sound-literal"),
    (0x0f8b7c..0x0f8b80, "timed-sound-literal"),
    (0x0f8b8c..0x0f8b90, "timed-sound-literal"),
    (0x0fe098..0x0fe09c, "timed-sound-literal"),
    (0x10fdf4..0x10fdf8, "timed-sound-literal"),
    (0x110084..0x110088, "timed-sound-literal"),
    (0x39a5e0..0x39a5e8, "timed-sound-records"),
    (0x39d888..0x39d898, "timed-sound-records"),
    (0x39f8b8..0x39f8c0, "timed-sound-records"),
    (0x3a0228..0x3a0240, "timed-sound-records"),
    (0x3a17b0..0x3a17b8, "timed-sound-records"),
    (0x3a7390..0x3a7398, "timed-sound-records"),
    (0x3a74ac..0x3a74b4, "timed-sound-records"),
];
