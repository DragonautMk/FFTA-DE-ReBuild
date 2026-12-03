//! European tiered draw rows read by the original item-list builder at 0cf994.
//!
//! Seven 58-byte rows, selected by the live byte at 02001f6a, whose only
//! producers store 0..6 (a story-flag cascade at 0372ec and a constant 6 at
//! 12fdb4). Per draw the builder reads column rand(20), 20+rand(20),
//! 40+rand(5) or 45, retrying on zero; columns 46..57 are zero padding in
//! every row. The bank lies between the item-effect parameters and the White
//! Flowers rows, so both neighbours keep their own owners.
use std::ops::Range;

pub(super) const PACKED_BYTES: u64 = 422;

pub(super) const SOURCES: [(Range<u32>, &str); 5] = [
    (0x0cfa24..0x0cfa28, "table-bank-reader-literal"),
    (0x0cfa60..0x0cfa64, "table-bank-reader-literal"),
    (0x0cfaa0..0x0cfaa4, "table-bank-reader-literal"),
    (0x0cfaf8..0x0cfafc, "table-bank-reader-literal"),
    (0x6e87fe..0x6e8994, "tiered-draw-rows"),
];
