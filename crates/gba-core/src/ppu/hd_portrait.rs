//! Read the active EUR dialogue portrait and match its submitted OBJ pieces.
use super::OBJ_SIZES;
use crate::mem::MemMap;
use crate::rom_data::portrait_assets::{HEIGHT, WIDTH};

#[derive(Clone, Copy, Default)]
pub(super) struct Piece {
    attrs: [u16; 3],
    x: usize,
    y: usize,
}

pub(super) struct Portrait {
    id: u8,
    pieces: [Piece; 8],
    count: usize,
}

impl Portrait {
    pub(super) fn read(mem: &MemMap) -> Option<Self> {
        if mem.hd_portrait_ids.is_empty() {
            return None;
        }
        let window_at = word(&mem.ewram, 0x918c)?;
        let window = ewram(mem, window_at, 0x758)?;
        let flags = half(window, 0x3a)?;
        if window[8] <= 1 || flags & 0x100 == 0 {
            return None;
        }

        let selector = word(window, 0x2c)?;
        let id = if flags & 0x80 == 0 {
            (selector >> 8) as u8
        } else {
            // Special actor portraits use the character table. The bias
            // literal also follows the relocated authored-character table.
            let actor = ewram(mem, selector, 5)?;
            let character = actor[4];
            if character <= 1 {
                return None;
            }
            let table = u32::from_le_bytes(cart(mem, 0x080c_f1ec)?);
            cart::<1>(mem, table.checked_add(u32::from(character) * 14 + 11)?)?[0]
        };
        if !mem
            .hd_portrait_ids
            .get(usize::from(id))
            .copied()
            .unwrap_or(false)
        {
            return None;
        }

        let list = word(window, 0x754)?;
        let count = usize::from(u16::from_le_bytes(cart(mem, list)?));
        let tile = u16::try_from(word(window, 0x30)? / 32).ok()?;
        let origin_x = i32::from(half(window, 0x3c)? as i16);
        let origin_y = i32::from(half(window, 0x3e)? as i16);
        let flip = half(window, 0x0c)? & 0x10 == 0;
        let mut pieces = [Piece::default(); 8];
        for (index, piece) in pieces.get_mut(..count)?.iter_mut().enumerate() {
            let bytes = cart::<6>(mem, list + 2 + index as u32 * 6)?;
            let a0 = half(&bytes, 0)?;
            let a1 = half(&bytes, 2)?;
            let a2 = half(&bytes, 4)?;
            let &(w, h) = OBJ_SIZES
                .get(usize::from(a0 >> 14))?
                .get(usize::from(a1 >> 14))?;
            if a0 & 0x3f00 != 0x2000 || a1 & 0x3e00 != 0 {
                return None;
            }
            let dx = i32::from(((a1 << 7) as i16) >> 7);
            let dy = i32::from(a0 as i8);
            let x = WIDTH as i32 + dx;
            let y = HEIGHT as i32 + dy;
            if x < 0 || y < 0 || x + w > WIDTH as i32 || y + h > HEIGHT as i32 {
                return None;
            }
            let screen_x = origin_x + if flip { -dx - w } else { dx };
            *piece = Piece {
                attrs: [
                    a0 & 0xff00 | ((origin_y + dy) & 255) as u16,
                    a1 & 0xc000 | (u16::from(flip) << 12) | (screen_x & 511) as u16,
                    (tile + (a2 & 1023)) & 1023,
                ],
                x: x as usize,
                y: y as usize,
            };
        }
        Some(Self { id, pieces, count })
    }

    pub(super) fn piece(&self, mut attrs: [u16; 3]) -> Option<(u8, Piece)> {
        attrs[2] &= 1023;
        self.pieces[..self.count]
            .iter()
            .find(|piece| piece.attrs == attrs)
            .copied()
            .map(|piece| (self.id, piece))
    }
}

impl Piece {
    pub(super) fn source(self, id: u8, u: usize, v: usize, flip: bool) -> u32 {
        crate::hd::portrait_source(id, self.x + u, self.y + v, flip)
    }
}

fn ewram(mem: &MemMap, address: u32, length: usize) -> Option<&[u8]> {
    let at = address.checked_sub(0x0200_0000)? as usize;
    mem.ewram.get(at..at.checked_add(length)?)
}

fn half(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn cart<const N: usize>(mem: &MemMap, address: u32) -> Option<[u8; N]> {
    let start = address.checked_sub(0x0800_0000)? as usize;
    let mut bytes = [0; N];
    for (offset, slot) in bytes.iter_mut().enumerate() {
        let at = start + offset;
        *slot = mem
            .asset_pack()
            .and_then(|pack| pack.byte(at))
            .or_else(|| mem.rom.get(at).copied())?;
    }
    Some(bytes)
}
