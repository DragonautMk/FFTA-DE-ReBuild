//! The text encoding of names in a cartridge save: big-endian pairs `80|high, glyph` for a letter and
//! `40, 73` for a space, ended by a zero.

/// Glyphs 0 to 48.
const ACCENTS: &str = "Ç¿ÀÁÂÄÈÉÊËÌÍÎÏÑÒÓÔÖÙÚÛÜßàáâäèéêëìíîïñòóôöùúûü°—ç¡";
/// Glyphs from 0xA6. `\0` is a glyph without a known character.
const FIRST: u16 = 0xa6;
const LETTERS: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz.\0\0\0\0\0?!,·:_\0/~\0'„\"()\0\0[]+-±×=<>∞♂♀%&*";

fn glyph(number: u16) -> Option<char> {
    let found = if number >= FIRST {
        LETTERS.chars().nth((number - FIRST) as usize)
    } else {
        ACCENTS.chars().nth(number as usize)
    };
    found.filter(|&c| c != '\0')
}

/// Reads up to the end mark. Unknown glyphs stay visible as `{g123}`, the form used by asset files.
pub fn decode(bytes: &[u8]) -> String {
    let mut text = String::new();
    for pair in bytes.chunks_exact(2) {
        match (pair[0], pair[1]) {
            (0, _) => break,
            (0x40, 0x73) => text.push(' '),
            (high, low) if high & 0x80 != 0 => {
                let number = u16::from(high & 0x7f) << 8 | u16::from(low);
                match glyph(number) {
                    Some(c) => text.push(c),
                    None => text.push_str(&format!("{{g{number:03x}}}")),
                }
            }
            (high, low) => text.push_str(&format!("{{{high:02x}:{low:02x}}}")),
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_read_up_to_the_end_mark() {
        let name = [0x80, 0xbc, 0x80, 0xca, 0x80, 0xdb, 0x80, 0xcc, 0x80, 0xd1, 0x80, 0xce, 0, 0, 0x80, 0xb0];
        assert_eq!(decode(&name), "Marche");
        assert_eq!(decode(&[0x80, 0xb0, 0x40, 0x73, 0x80, 0x1d, 0x80, 0x2c]), "A éü");
        assert_eq!(decode(&[0x80, 0x50]), "{g050}");
        assert_eq!(decode(&[0, 0]), "");
    }
}
