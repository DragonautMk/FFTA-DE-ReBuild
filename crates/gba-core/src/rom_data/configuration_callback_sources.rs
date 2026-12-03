//! European configuration records, selector bytes and callback pointers.
//!
//! The first 14 bytes of the first physical slot and the following OBJ list
//! retain their existing owners. Original guest indices remain unbounded.
use std::ops::Range;

pub(super) const PACKED_BYTES: u64 = 426;

pub(super) const SOURCES: [(Range<u32>, &str); 10] = [
    (0x05fb64..0x05fb68, "configuration-reader-literal"),
    (0x061e38..0x061e3c, "configuration-reader-literal"),
    (0x061eb4..0x061eb8, "configuration-reader-literal"),
    (0x061ee0..0x061ee4, "configuration-reader-literal"),
    (0x061f94..0x061f98, "configuration-reader-literal"),
    (0x063ab0..0x063ab4, "configuration-reader-literal"),
    (0x063ea4..0x063ea8, "configuration-reader-literal"),
    (0x3976f6..0x397768, "configuration-record-bytes"),
    (0x397768..0x397770, "configuration-selector-bytes"),
    (0x397770..0x397884, "configuration-callback-table"),
];
