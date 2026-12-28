//! A small Thumb assembler for the routines that packs add: instructions, labels and a pool of words at the end.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Label(usize);

#[derive(Clone, Copy)]
enum Fix {
    /// Conditional branch with its condition.
    If(u16, Label),
    Branch(Label),
    Call(Label),
    /// `ldr rd, [pc, #]` of a word of the pool.
    Word(u16, usize),
    /// `add rd, pc, #` of a label, which must be 4-aligned.
    Address(u16, Label),
}

/// Conditions of `b<cond>`.
pub mod cond {
    pub const EQ: u16 = 0;
    pub const NE: u16 = 1;
    pub const CS: u16 = 2;
    pub const CC: u16 = 3;
    pub const HI: u16 = 8;
    pub const LS: u16 = 9;
    pub const LE: u16 = 13;
}

#[derive(Default)]
pub struct Asm {
    codes: Vec<u16>,
    fixes: Vec<(usize, Fix)>,
    places: BTreeMap<Label, usize>,
    labels: usize,
    pool: Vec<u32>,
    /// Bytes placed after the pool, at labels.
    data: Vec<(Label, Vec<u8>)>,
}

impl Asm {
    pub fn label(&mut self) -> Label {
        self.labels += 1;
        Label(self.labels)
    }
    /// Puts a label here.
    pub fn at(&mut self, label: Label) {
        self.places.insert(label, self.codes.len() * 2);
    }
    pub fn code(&mut self, code: u16) {
        self.codes.push(code);
    }
    fn fix(&mut self, fix: Fix) {
        self.fixes.push((self.codes.len(), fix));
        self.codes.push(0);
    }
    pub fn b_if(&mut self, condition: u16, to: Label) {
        self.fix(Fix::If(condition, to));
    }
    pub fn b(&mut self, to: Label) {
        self.fix(Fix::Branch(to));
    }
    /// `bl` to a label of this routine.
    pub fn bl(&mut self, to: Label) {
        self.fix(Fix::Call(to));
        self.codes.push(0);
    }
    /// `ldr rd, =word`.
    pub fn ldr_word(&mut self, rd: u16, word: u32) {
        let index = self.pool.iter().position(|w| *w == word).unwrap_or_else(|| {
            self.pool.push(word);
            self.pool.len() - 1
        });
        self.fix(Fix::Word(rd, index));
    }
    /// `add rd, pc, #` for bytes that `data` places.
    pub fn adr(&mut self, rd: u16, to: Label) {
        self.fix(Fix::Address(rd, to));
    }
    /// Bytes after the code and the pool, 4-aligned, at a new label.
    pub fn data(&mut self, bytes: Vec<u8>) -> Label {
        let label = self.label();
        self.data.push((label, bytes));
        label
    }
    pub fn mov(&mut self, rd: u16, value: u8) {
        self.code(0x2000 | rd << 8 | u16::from(value));
    }
    pub fn cmp(&mut self, rd: u16, value: u8) {
        self.code(0x2800 | rd << 8 | u16::from(value));
    }
    pub fn add(&mut self, rd: u16, value: u8) {
        self.code(0x3000 | rd << 8 | u16::from(value));
    }
    pub fn sub(&mut self, rd: u16, value: u8) {
        self.code(0x3800 | rd << 8 | u16::from(value));
    }
    /// `add rd, rn, rm`.
    pub fn add3(&mut self, rd: u16, rn: u16, rm: u16) {
        self.code(0x1800 | rm << 6 | rn << 3 | rd);
    }
    /// `sub rd, rn, rm`.
    pub fn sub3(&mut self, rd: u16, rn: u16, rm: u16) {
        self.code(0x1a00 | rm << 6 | rn << 3 | rd);
    }
    /// `add rd, rn, #0`: a copy.
    pub fn copy(&mut self, rd: u16, rn: u16) {
        self.code(0x1c00 | rn << 3 | rd);
    }
    pub fn lsl(&mut self, rd: u16, rm: u16, shift: u16) {
        self.code(rm << 3 | rd | shift << 6);
    }
    pub fn lsr(&mut self, rd: u16, rm: u16, shift: u16) {
        self.code(0x0800 | shift << 6 | rm << 3 | rd);
    }
    /// `mul rd, rm`.
    pub fn mul(&mut self, rd: u16, rm: u16) {
        self.code(0x4340 | rm << 3 | rd);
    }
    /// `tst rn, rm`.
    pub fn tst(&mut self, rn: u16, rm: u16) {
        self.code(0x4200 | rm << 3 | rn);
    }
    /// `cmp rn, rm`.
    pub fn cmp_reg(&mut self, rn: u16, rm: u16) {
        self.code(0x4280 | rm << 3 | rn);
    }
    pub fn ldr(&mut self, rd: u16, rn: u16, offset: u16) {
        self.code(0x6800 | (offset / 4) << 6 | rn << 3 | rd);
    }
    pub fn str(&mut self, rd: u16, rn: u16, offset: u16) {
        self.code(0x6000 | (offset / 4) << 6 | rn << 3 | rd);
    }
    pub fn ldrb(&mut self, rd: u16, rn: u16, offset: u16) {
        self.code(0x7800 | offset << 6 | rn << 3 | rd);
    }
    pub fn strb(&mut self, rd: u16, rn: u16, offset: u16) {
        self.code(0x7000 | offset << 6 | rn << 3 | rd);
    }
    pub fn ldrh(&mut self, rd: u16, rn: u16, offset: u16) {
        self.code(0x8800 | (offset / 2) << 6 | rn << 3 | rd);
    }
    /// `ldrb rd, [rn, rm]`.
    pub fn ldrb_reg(&mut self, rd: u16, rn: u16, rm: u16) {
        self.code(0x5c00 | rm << 6 | rn << 3 | rd);
    }
    /// `str rd, [sp, #]`.
    pub fn str_sp(&mut self, rd: u16, offset: u16) {
        self.code(0x9000 | rd << 8 | offset / 4);
    }
    /// `bx rm`, also for r8 to r15.
    pub fn bx(&mut self, rm: u16) {
        self.code(0x4700 | rm << 3);
    }
    /// `mov rd, rm` for any registers.
    pub fn mov_hi(&mut self, rd: u16, rm: u16) {
        self.code(0x4600 | (rd & 8) << 4 | rm << 3 | (rd & 7));
    }
    /// `ldr rn, =target + 1; bx rn`: a jump to Thumb code anywhere.
    pub fn jump(&mut self, rn: u16, target: u32) {
        self.ldr_word(rn, target | 1);
        self.bx(rn);
    }

    /// The bytes; `Err` when a label is missing or out of reach.
    pub fn finish(mut self) -> Result<Vec<u8>, String> {
        if self.codes.len() % 2 == 1 {
            self.code(0x46c0);
        }
        let pool_at = self.codes.len() * 2;
        let mut data_at = pool_at + self.pool.len() * 4;
        let mut tail = Vec::new();
        for (label, bytes) in std::mem::take(&mut self.data) {
            self.places.insert(label, data_at);
            data_at += bytes.len().next_multiple_of(4);
            tail.extend(&bytes);
            tail.resize(tail.len().next_multiple_of(4), 0);
        }
        let place = |label: &Label| self.places.get(label).copied().ok_or("a label has no place");
        for &(index, fix) in &self.fixes {
            let here = index * 2;
            let pc = here + 4;
            let code = match fix {
                Fix::If(condition, to) => {
                    let offset = place(&to)? as isize - pc as isize;
                    if !(-256..=254).contains(&offset) {
                        return Err("a conditional branch is too far".into());
                    }
                    0xd000 | condition << 8 | ((offset / 2) as u16 & 0xff)
                }
                Fix::Branch(to) => {
                    let offset = place(&to)? as isize - pc as isize;
                    if !(-2048..=2046).contains(&offset) {
                        return Err("a branch is too far".into());
                    }
                    0xe000 | ((offset / 2) as u16 & 0x7ff)
                }
                Fix::Call(to) => {
                    let offset = (place(&to)? as isize - pc as isize) as u32;
                    self.codes[index + 1] = 0xf800 | ((offset >> 1) & 0x7ff) as u16;
                    0xf000 | ((offset >> 12) & 0x7ff) as u16
                }
                Fix::Word(rd, word) => 0x4800 | rd << 8 | ((pool_at + word * 4 - (pc & !3)) / 4) as u16,
                Fix::Address(rd, to) => {
                    let to = place(&to)?;
                    let distance = to.checked_sub(pc & !3).filter(|d| d % 4 == 0 && *d < 1024).ok_or("data out of reach")?;
                    0xa000 | rd << 8 | (distance / 4) as u16
                }
            };
            self.codes[index] = code;
        }
        let mut bytes: Vec<u8> = self.codes.iter().flat_map(|c| c.to_le_bytes()).collect();
        bytes.extend(self.pool.iter().flat_map(|w| w.to_le_bytes()));
        bytes.extend(tail);
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_branches_and_words_are_placed() {
        let mut asm = Asm::default();
        let (back, end) = (asm.label(), asm.label());
        asm.at(back);
        asm.ldr_word(0, 0x0200_1f6e);
        asm.b_if(cond::EQ, end);
        asm.b(back);
        asm.bl(end);
        let data = asm.data(vec![1, 2, 3]);
        asm.adr(2, data);
        asm.at(end);
        asm.ldr_word(1, 0x0200_1f6e);
        asm.bx(14);
        let bytes = asm.finish().unwrap();
        let half = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        // ldr r0 at 0: the pool after 8 halfwords; beq to 0x0c; b back to 0; bl to 0x0c; add r2, pc to the data.
        assert_eq!([half(0), half(2), half(4), half(6), half(8), half(10), half(12), half(14)], [0x4803, 0xd003, 0xe7fc, 0xf000, 0xf801, 0xa202, 0x4900, 0x4770]);
        assert_eq!(&bytes[16..24], [0x6e, 0x1f, 0x00, 0x02, 1, 2, 3, 0]);
    }
}
