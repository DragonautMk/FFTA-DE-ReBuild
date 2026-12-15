//! Versions of mods, and what one mod asks of another. Rules for authors: docs/modding.md.
use serde::Deserialize;
use std::cmp::Ordering;
use std::fmt;

const MAX_ID: usize = 64;
const MAX_PARTS: usize = 4;

/// `1.2` or `v1.2.0`. Anything else, such as a preview, is not a version that can be compared.
fn numbers(version: &str) -> Option<Vec<u64>> {
    let text = version.strip_prefix('v').unwrap_or(version);
    let number = |part: &str| part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse().ok()).flatten();
    let mut numbers = text.split('.').map(number).collect::<Option<Vec<u64>>>()?;
    while numbers.last() == Some(&0) {
        numbers.pop();
    }
    Some(numbers)
}

pub fn compare(a: &str, b: &str) -> Option<Ordering> {
    Some(numbers(a)?.cmp(&numbers(b)?))
}

/// The version of a mod is only numbers, so that others can name it exactly.
pub fn check_version(version: &str) -> Result<(), String> {
    if numbers(version).is_none() || version.starts_with('v') || version.split('.').count() > MAX_PARTS {
        return Err(format!("{version:?} is not a version; write one to {MAX_PARTS} numbers with dots, like 1.2"));
    }
    Ok(())
}

fn in_id(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_'
}

/// IDs become names of folders on every system, and cannot change later.
pub fn check_id(id: &str) -> Result<(), String> {
    if id.is_empty() || !id.chars().all(in_id) {
        return Err("id may contain only a-z, 0-9, - and _".into());
    }
    if id.len() > MAX_ID || id.starts_with(['-', '_']) {
        return Err(format!("id must begin with a letter or a digit and have at most {MAX_ID} characters"));
    }
    let device = |name: &str| id.strip_prefix(name).is_some_and(|rest| rest.len() == 1 && rest.bytes().all(|b| b.is_ascii_digit()));
    if ["con", "prn", "aux", "nul", "default"].contains(&id) || device("com") || device("lpt") {
        return Err(format!("id cannot be {id:?}, which has another meaning"));
    }
    Ok(())
}

/// Longer signs first, since `>=` begins with `>`.
const SIGNS: [(&str, fn(Ordering) -> bool); 5] =
    [(">=", Ordering::is_ge), ("<=", Ordering::is_le), ("=", Ordering::is_eq), (">", Ordering::is_gt), ("<", Ordering::is_lt)];

/// Another mod, and maybe its versions: `other`, `other = 1.2` or `other >= 1.2, < 2`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(try_from = "Written")]
pub struct Need {
    pub id: String,
    /// Places in `SIGNS`, with a version for each. All must be true.
    conditions: Vec<(usize, String)>,
    /// Where to find it.
    pub source: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WithSource {
    #[serde(rename = "mod")]
    need: String,
    source: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged, expecting = "expected \"other-mod = 1.2\" or { mod = \"other-mod = 1.2\", source = \"https://...\" }")]
enum Written {
    Short(String),
    Long(WithSource),
}

impl TryFrom<Written> for Need {
    type Error = String;
    fn try_from(written: Written) -> Result<Self, String> {
        let (text, source) = match written {
            Written::Short(text) => (text, None),
            Written::Long(long) => (long.need, long.source),
        };
        let mut need = Need::parse(&text)?;
        if let Some(link) = source.as_ref().filter(|link| !crate::mod_links::is_link(link)) {
            return Err(format!("{link:?} is not a link to a mod"));
        }
        need.source = source;
        Ok(need)
    }
}

impl Need {
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim();
        let (id, rest) = text.split_at(text.find(|c| !in_id(c)).unwrap_or(text.len()));
        check_id(id).map_err(|error| format!("{text:?}: {error}"))?;
        let mut conditions = Vec::new();
        for part in rest.split(',').map(str::trim).filter(|_| !rest.trim().is_empty()) {
            let sign = SIGNS.iter().position(|(sign, _)| part.starts_with(sign));
            let sign = sign.ok_or_else(|| format!("{text:?}: expected =, >=, >, <= or < before a version, like {id} = 1.2"))?;
            let version = part[SIGNS[sign].0.len()..].trim();
            check_version(version).map_err(|error| format!("{text:?}: {error}"))?;
            conditions.push((sign, version.to_string()));
        }
        Ok(Self { id: id.into(), conditions, source: None })
    }

    /// Whether a version of that mod will do. One that cannot be compared only does without conditions.
    pub fn fits(&self, version: &str) -> bool {
        self.conditions.iter().all(|(sign, other)| compare(version, other).is_some_and(SIGNS[*sign].1))
    }

    /// The versions as the author wrote them, empty when any will do.
    pub fn versions(&self) -> String {
        let one = |(sign, version): &(usize, String)| format!("{} {version}", SIGNS[*sign].0);
        self.conditions.iter().map(one).collect::<Vec<_>>().join(", ")
    }
}

impl fmt::Display for Need {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self.id)?;
        if self.conditions.is_empty() { Ok(()) } else { write!(f, " {}", self.versions()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        assert_eq!(compare("v1.10", "1.9.3"), Some(Ordering::Greater));
        assert_eq!(compare("1.0", "v1"), Some(Ordering::Equal));
        assert_eq!((compare("1.0-beta", "1.0"), compare("", "1"), compare("+1", "1")), (None, None, None));
        for (version, good) in [("1", true), ("1.2.3.4", true), ("v1", false), ("1.", false), ("1.0-beta", false), ("1.2.3.4.5", false)] {
            assert_eq!(check_version(version).is_ok(), good, "{version}");
        }
    }

    #[test]
    fn a_need_names_one_version_or_a_range() {
        let fits = |text: &str, version: &str| Need::parse(text).unwrap().fits(version);
        assert!(fits("other", "1") && fits("other", "unknown"));
        assert!(fits("other = 1.2", "1.2.0") && !fits("other = 1.2", "1.2.1") && !fits("other = 1.2", "unknown"));
        assert!(fits("other >= 1.2, < 2", "1.10") && !fits("other >= 1.2, < 2", "2.0") && !fits("other>1.2", "1.2") && fits("other<=1.2", "1.2"));
        assert_eq!(Need::parse(" other>=1.2,<2 ").unwrap().to_string(), "\"other\" >= 1.2, < 2");
        for bad in ["", "Other", "other 1.2", "other == 1.2", "other = v1.2", "other = 1.2,", "other >= 1.x", "= 1.2"] {
            assert!(Need::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_need_can_tell_where_to_find_the_mod() {
        #[derive(Deserialize)]
        struct File {
            requires: Vec<Need>,
        }
        let read = |text: &str| toml::from_str::<File>(&format!("requires = [{text}]")).map(|file| file.requires).map_err(|e| e.to_string());
        let found = read("\"a\", { mod = \"b = 1.2\", source = \"https://github.com/a/b\" }").unwrap();
        assert_eq!((found[0].source.as_deref(), found[1].source.as_deref(), found[1].versions().as_str()), (None, Some("https://github.com/a/b"), "= 1.2"));
        assert!(read("{ mod = \"b\", source = \"nowhere\" }").unwrap_err().contains("not a link"));
        assert!(read("{ id = \"b\" }").unwrap_err().contains("other-mod = 1.2"));
        assert!(read("\"b 1.2\"").unwrap_err().contains("b = 1.2"));
    }

    #[test]
    fn ids_can_be_folders_everywhere() {
        for (id, good) in [("round-faces", true), ("3d_hats", true), ("", false), ("Faces", false), ("-a", false), ("con", false), ("com1", false), ("com10", true), ("default", false)] {
            assert_eq!(check_id(id).is_ok(), good, "{id}");
        }
        assert!(check_id(&"a".repeat(65)).is_err());
    }
}
