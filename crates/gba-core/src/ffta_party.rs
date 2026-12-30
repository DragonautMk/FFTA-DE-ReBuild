//! Member count in the expanded European Party grid.
use crate::mem::{extra, extra_y, render_width, MemMap};

pub(crate) const COUNTER_REQUEST: u32 = 0x0240_83f0;
const LEFT: usize = 160;
const POSITION_LEFT: usize = 65;
const GLYPHS: [[u8; 5]; 12] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 2, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
    [1, 1, 2, 4, 4],
    [5, 7, 5, 7, 5],
];

#[derive(Clone, Copy)]
pub(crate) struct Count {
    frame: u64,
    members: u8,
    capacity: u8,
    selected: u8,
}

pub(crate) fn update(bus: &mut MemMap, value: u32) {
    let members = value as u8;
    let capacity = (value >> 8) as u8;
    if u32::from(capacity) == crate::rom_data::clan_save_assets::workspace_capacity(bus)
        && members <= capacity
    {
        bus.party_count = Some(Count {
            frame: bus.frames, members, capacity, selected: (value >> 16) as u8,
        });
    }
}

// Party can move the command strip to the bottom as the roster scrolls.
// Check the flat strip and its edges, without assuming palette colors.
fn command_strip(frame: &[u16]) -> Option<usize> {
    let band = |row: usize| &frame[row * 240 + LEFT..row * 240 + LEFT + 19];
    [0, 152].into_iter().find(|&top| {
        let upper = band(top)[0];
        let body = band(top + 1)[0];
        let lower = band(top + 7)[0];
        upper != body && lower != body
            && band(top).iter().all(|&pixel| pixel == upper)
            && band(top + 7).iter().all(|&pixel| pixel == lower)
            && (top + 1..=top + 5).all(|row| band(row).iter().all(|&pixel| pixel == body))
    })
}

pub(crate) fn draw(bus: &mut MemMap) {
    let Some(count) = bus.party_count.filter(|count| count.frame == bus.frames) else { return };
    if bus.io[0] & 0x80 != 0 {
        return;
    }
    let Some(top) = command_strip(&bus.framebuffer) else { return };
    let digits = [count.members / 10, count.members % 10, 10, count.capacity / 10, count.capacity % 10];
    draw_glyphs(bus, top, LEFT, &digits[usize::from(count.members < 10)..]);
    if count.selected < count.members {
        let ordinal = count.selected + 1;
        if ordinal < 10 {
            draw_glyphs(bus, top, POSITION_LEFT, &[11, ordinal]);
        } else {
            draw_glyphs(bus, top, POSITION_LEFT, &[11, ordinal / 10, ordinal % 10]);
        }
    }
}

fn draw_glyphs(bus: &mut MemMap, top: usize, left: usize, glyphs: &[u8]) {
    let stride = render_width();
    let wide_top = top + if crate::ppu::ffta_zoom_rows_ready(bus) { extra_y() } else { 0 };
    let wide_left = left + extra();
    for (index, &glyph) in glyphs.iter().enumerate() {
        for (row, bits) in GLYPHS[usize::from(glyph)].into_iter().enumerate() {
            for x in 0..3 {
                if bits & (4 >> x) == 0 {
                    continue;
                }
                let column = index * 4 + x;
                bus.framebuffer[(top + row + 1) * 240 + left + column] = 0x1ce4;
                let at = (wide_top + row + 1) * stride + wide_left + column;
                bus.wide_framebuffer[at] = 0x1ce4;
                if !bus.hd_sources.is_empty() {
                    bus.hd_sources[at] = 0;
                    bus.hd_below[at] = 0;
                    bus.hd_effects[at] = 0;
                }
            }
        }
    }
}
