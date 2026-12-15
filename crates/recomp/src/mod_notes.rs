//! What an update brings, in the words of its author: the part of `CHANGELOG.md` about the
//! versions after the installed one. It comes with the download, so every site works the same.
use crate::mod_versions::compare;
use std::cmp::Ordering;
use std::io::Read;
use std::path::Path;

pub const FILE: &str = "CHANGELOG.md";
const MAX_BYTES: u64 = 256 * 1024;
const MAX_LINES: usize = 30;
const MAX_LINE: usize = 200;

/// The notes after `before` up to `version`, one fact for each line.
pub fn read(folder: &Path, before: &str, version: &str) -> Vec<String> {
    let mut bytes = Vec::new();
    let Ok(file) = std::fs::File::open(folder.join(FILE)) else { return Vec::new() };
    let _ = file.take(MAX_BYTES).read_to_end(&mut bytes);
    select(&String::from_utf8_lossy(&bytes), before, version)
}

fn select(text: &str, before: &str, version: &str) -> Vec<String> {
    let newer = |found: &str| compare(found, before) == Some(Ordering::Greater) && matches!(compare(found, version), Some(Ordering::Less | Ordering::Equal));
    let mut lines = Vec::new();
    // Level of the heading with the version, and whether its part counts.
    let mut part = None;
    for line in text.lines() {
        let line: String = line.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        let level = line.bytes().take_while(|b| *b == b'#').count();
        if level > 0 {
            let words = line.split(|c: char| c.is_whitespace() || "[]():,".contains(c));
            let found = words.filter(|word| !word.is_empty()).find(|word| compare(word, word).is_some());
            match (found, part) {
                (Some(found), _) => part = Some((level, newer(found))),
                (None, Some((above, _))) if level <= above => part = None,
                _ => {}
            }
        }
        let words = line[level..].trim();
        if !words.is_empty() && part.is_some_and(|(_, counts)| counts) {
            if lines.len() == MAX_LINES {
                lines.push("...".into());
                break;
            }
            let short: String = words.chars().take(MAX_LINE).collect();
            lines.push(if short.len() < words.len() { short + "..." } else { short });
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_new_versions_are_told() {
        let text = "# Changelog\nAbout\n## Unreleased\n- not yet\n## [v1.2.0] - 2026-12-15\n\n### Added\n- Hats\n## 1.1\n- Colors\u{7}\n## 1.0\n- First\n## Thanks\n- all";
        assert_eq!(select(text, "1.0", "1.2"), ["[v1.2.0] - 2026-12-15", "Added", "- Hats", "1.1", "- Colors"]);
        assert_eq!(select(text, "1.1", "1.1"), [""; 0]);
        assert_eq!(select(text, "0.9", "1.0"), ["1.0", "- First"]);
        let long = format!("# 2\n{}", "- line\n".repeat(100));
        assert_eq!((select(&long, "1", "2").len(), select(&long, "1", "2")[30].as_str()), (31, "..."));
    }
}
