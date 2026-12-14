//! Names of the commands inside game texts, read in their original interpreter at 08012248,
//! and the size of a text on the screen. Format: docs/asset_pack.md.
use super::text_assets::{from_markup, to_markup, Letters, NEWLINE, SPACE};
use super::text_catalogs::ProgramUnit;

const CLEAR: u8 = 0x63;
const CHOICE: u8 = 0x53;
const INSERT: u8 = 0x25;
const ICON: u8 = 0x67;
const SKIP: u8 = 0x3e;
const BACK: u8 = 0x3c;
const PLAIN: [(&str, u8); 4] = [("wait", 0x61), ("more", 0x70), ("hold", 0x77), ("clear", CLEAR)];
const NUMBERED: [(&str, u8); 7] =
    [("pause", 0x74), ("skip", SKIP), ("back", BACK), ("color", 0x6c), ("icon", ICON), ("sound", 0x21), ("insert", INSERT)];
/// The cursor starts on the first or on the second answer.
const CHOICES: [(&str, u8); 2] = [("choice", 0x10), ("choice2", 0x11)];
/// What the routine at 0801448c makes of the commands from 80 on, which short texts use.
const COMPACT: [u8; 23] = [
    INSERT, ICON, 0x6c, 0x66, 0x66, 0, 0x74, 0x72, NEWLINE, SPACE, CLEAR, 0x78, 0x75, 0x61, 0x70, 0x62, 0x77, 0x6b, 0, BACK, SKIP, 0x79, 0x21,
];

/// Texts that the game can insert: those with a routine in the table at 08371158, and those
/// that 08013d44 lists. The others have no routine, and the game would jump to address 0.
fn can_insert(id: u8) -> bool {
    !matches!(id, 0x01 | 0x02 | 0x08 | 0x09 | 0x0b | 0x0d | 0x12 | 0x31 | 0x3c..=0x3f | 0x49 | 0x4e | 0x57..=0x7f | 0x86 | 0x8a..)
}

/// The same units with the commands that long texts use. 83 and 84 hold a further number, so they stay.
pub fn expand(units: Vec<ProgramUnit>) -> Vec<ProgramUnit> {
    let long = |opcode: u8| opcode.checked_sub(0x80).and_then(|i| COMPACT.get(usize::from(i))).copied().filter(|&c| c != 0 && c != 0x66);
    let expand = |unit| match unit {
        ProgramUnit::Command { opcode, operands } => ProgramUnit::Command { opcode: long(opcode).unwrap_or(opcode), operands },
        glyph => glyph,
    };
    units.into_iter().map(expand).collect()
}

/// The reverse, for a text that stays short. Commands without a short form stay as they are.
pub fn shorten(units: &[ProgramUnit]) -> Vec<ProgramUnit> {
    let shorten = |unit: &ProgramUnit| match unit {
        ProgramUnit::Command { opcode, operands } if *opcode != 0x66 => {
            let short = COMPACT.iter().position(|c| c == opcode);
            ProgramUnit::Command { opcode: short.map_or(*opcode, |i| 0x80 + i as u8), operands: operands.clone() }
        }
        other => other.clone(),
    };
    units.iter().map(shorten).collect()
}

/// The name of a command and its values, without braces.
pub fn name(opcode: u8, operands: &[u8]) -> Option<String> {
    let find = |names: &[(&'static str, u8)], code| names.iter().find(|(_, c)| *c == code).map(|(name, _)| *name);
    match operands {
        [] => find(&PLAIN, opcode).map(String::from),
        [value] => find(&NUMBERED, opcode).map(|name| format!("{name}:{value}")),
        [start, rest @ ..] if opcode == CHOICE => {
            let name = find(&CHOICES, *start)?;
            let mut answers = rest.strip_suffix(&[0])?.split(|&b| b == 0).map(answer_text);
            let token = format!("{name}:{}|{}", answers.next()??, answers.next()??);
            // Only what reads back as the same bytes.
            (answers.next().is_none() && matches!(parse(&token, &Letters::new()), Some(Ok((_, bytes))) if bytes == operands)).then_some(token)
        }
        _ => None,
    }
}

fn answer_text(bytes: &[u8]) -> Option<String> {
    let unit = |pair: &[u8]| match *pair {
        [0x40, SPACE] => Some(ProgramUnit::Command { opcode: SPACE, operands: Vec::new() }),
        [high, low] if high >= 0x80 => Some(ProgramUnit::Glyph { index: u16::from(high & 0x7f) << 8 | u16::from(low) }),
        _ => None,
    };
    let text = to_markup(&bytes.chunks(2).map(unit).collect::<Option<Vec<_>>>()?);
    (!text.contains(['{', '}', '|'])).then_some(text)
}

fn answer_bytes(text: &str, letters: &Letters) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for unit in from_markup(text, letters)? {
        match unit {
            ProgramUnit::Glyph { index } if index & 0xff != 0 => out.extend([0x80 | (index >> 8) as u8, index as u8]),
            ProgramUnit::Command { opcode: SPACE, .. } => out.extend([0x40, SPACE]),
            // A zero byte ends an answer.
            _ => return Err(format!("an answer cannot contain {:?}", to_markup(&[unit]))),
        }
    }
    if out.is_empty() { Err("an answer is empty".into()) } else { Ok(out) }
}

/// A token written with a name: command and operand bytes. `None` if no command has this name.
pub fn parse(token: &str, letters: &Letters) -> Option<Result<(u8, Vec<u8>), String>> {
    let (name, value) = token.split_once(':').map_or((token, None), |(name, value)| (name, Some(value)));
    let find = |names: &[(&str, u8)]| names.iter().find(|(n, _)| *n == name).map(|(_, code)| *code);
    if let Some(opcode) = find(&PLAIN) {
        return Some(if value.is_none() { Ok((opcode, Vec::new())) } else { Err(format!("{{{name}}} takes no value")) });
    }
    if let Some(opcode) = find(&NUMBERED) {
        let digits = value.filter(|v| v.bytes().all(|b| b.is_ascii_digit())).and_then(|v| v.parse().ok());
        return Some(digits.ok_or_else(|| format!("{{{token}}}: write {{{name}:N}} with N from 0 to 255")).map(|n: u8| (opcode, vec![n])));
    }
    let start = find(&CHOICES)?;
    let Some((first, second)) = value.and_then(|v| v.split_once('|')) else {
        return Some(Err(format!("{{{token}}}: write {{{name}:first answer|second answer}}")));
    };
    let answers = || Ok::<_, String>((answer_bytes(first, letters)?, answer_bytes(second, letters)?));
    let bytes = answers().map(|(a, b)| [&[start], a.as_slice(), &[0], b.as_slice(), &[0]].concat());
    Some(bytes.map(|bytes| (CHOICE, bytes)).map_err(|e| format!("{{{token}}}: {e}")))
}

pub fn check(units: &[ProgramUnit]) -> Result<(), String> {
    for unit in units {
        if let ProgramUnit::Command { opcode: INSERT, operands } = unit {
            if let Some(id) = operands.first().filter(|id| !can_insert(**id)) {
                return Err(format!("the game has no text {id} to insert"));
            }
        }
    }
    Ok(())
}

/// Size of a text: the widest line in pixels, and the lines of the longest page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    pub width: usize,
    pub lines: usize,
}
impl Size {
    pub fn max(self, other: Self) -> Self {
        Self { width: self.width.max(other.width), lines: self.lines.max(other.lines) }
    }
}

/// Inserted texts and answers do not count, because their width is not known here.
pub fn size(units: &[ProgramUnit], width: &dyn Fn(u16) -> usize) -> Size {
    let (mut size, mut lines, mut x) = (Size::default(), 1, 0usize);
    for unit in units {
        match unit {
            ProgramUnit::Glyph { index } => x += width(*index),
            ProgramUnit::Command { opcode, operands } => {
                let value = operands.first().copied().unwrap_or(0);
                match *opcode {
                    SPACE => x += 6,
                    SKIP => x += usize::from(value),
                    BACK => x = x.saturating_sub(value.into()),
                    ICON => x += if (0x8f..=0x92).contains(&value) { 24 } else { 16 },
                    NEWLINE => (lines, x) = (lines + 1, 0),
                    CLEAR => (lines, x) = (1, 0),
                    _ => {}
                }
            }
        }
        size = size.max(Size { width: x, lines });
    }
    size
}

/// The commands after the last letter of a text that say how it ends.
pub fn ending(units: &[ProgramUnit]) -> &[ProgramUnit] {
    let ends = |unit: &&ProgramUnit| matches!(unit, ProgramUnit::Command { opcode: 0x61 | 0x70 | 0x74 | 0x77 | CLEAR, .. });
    let count = units.iter().rev().take_while(ends).count();
    &units[units.len() - count..]
}
