//! Editable text: markup for the EUR text families, and compilation of edited entries into
//! asset-pack segments. Format and rules: docs/asset_pack.md.
use super::script_text::{self, ScriptText, TopTarget};
use super::text_catalogs::{Program, ProgramUnit, TextCatalogs, ARCHIVE_READERS};
use super::text_commands::{self, Size};
use super::new_language_assets::{self, NewLanguage, Roots, FIRST_NEW};
use super::text_short::{self, Encoding, Text};
use crate::asset_pack::{Extension, Segment};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// Locale codes of original language IDs 0–4.
pub const LOCALES: [&str; 5] = ["en", "fr", "de", "it", "es"];
/// Names of the nine pointer-string tables, in reader order.
pub const STRING_TABLES: [&str; 9] = [
    "menu_labels",
    "names",
    "story_names",
    "first_names",
    "misc_labels",
    "mission_names",
    "clan_adjectives",
    "clan_names",
    "place_names",
];
/// Distance from each archive reader to the Thumb literal with its root, per language.
const ARCHIVE_ROOT_LITERALS: [u32; 5] = [84, 72, 48, 56, 64];
/// The dialogue table whose lines every event can show.
const COMMON_LINES: usize = 50;
const GUEST_ROM: u32 = 0x0800_0000;
/// The table with the names of items and jobs, and the words with its address for each language.
pub const NAMES: usize = 1;
const NAME_WORDS: [&[u32]; 5] = [
    &[0x1_6644, 0x4_5ca0, 0x4_5d30, 0x4_bd94, 0x4_d970, 0x39_7da8],
    &[0x1_6634, 0x39_7dac],
    &[0x1_661c, 0x39_7db0],
    &[0x1_6624, 0x39_7db4],
    &[0x1_662c, 0x39_7db8],
];
/// Story-name roots used by the selector and the clan language switch.
pub const STORY_NAMES: usize = 2;
const STORY_NAME_WORDS: [&[u32]; 5] = [
    &[0x1_66a4, 0x0c_d8d0],
    &[0x1_6694, 0x0c_d8c8],
    &[0x1_667c, 0x0c_d8b0],
    &[0x1_6684, 0x0c_d8b8],
    &[0x1_668c, 0x0c_d8c0],
];
/// Compare sites and the function ranges that must see the expanded bound.
pub(crate) const STORY_NAME_SEARCHES: [(u32, std::ops::Range<u32>); 3] = [
    (0x0c_d884, 0x0c_d820..0x0c_d938),
    (0x0c_db96, 0x0c_db54..0x0c_dba4),
    (0x0c_dc02, 0x0c_dba4..0x0c_dc10),
];

/// Extend the story-name searches that serialize and relocalize a name pointer.
fn extend_story_name_searches(last: usize, out: &mut Output<'_>) -> Result<(), String> {
    use super::thumb_asm::{Asm, cond};

    // The high bit of the serialized index distinguishes story names.
    if last >= 0x8000 {
        return Err("Story name index exceeds the tagged save field".into());
    }
    if let Ok(last) = u8::try_from(last) {
        for ((offset, _), compare_high) in STORY_NAME_SEARCHES.into_iter().zip([0x2c, 0x2c, 0x2d]) {
            out.segments.push(Segment { offset, bytes: vec![last, compare_high] });
        }
        return Ok(());
    }

    // Each redirect covers the old comparison so translated callers use the
    // existing interpretation boundary. The incoming flags are live at the
    // locale branch, and the index field stays in the original loop register.
    for (offset, register, matched, repeat, exhausted) in [
        (0x0c_d880, 4, Some(0x0c_d858), 0x0c_d876, 0x0c_d888),
        (0x0c_db90, 4, Some(0x0c_db6a), 0x0c_db88, 0x0c_db9a),
        (0x0c_dc00, 5, None, 0x0c_dbd8, 0x0c_dc08),
    ] {
        let mut code = Asm::default();
        if let Some(matched) = matched {
            if offset == 0x0c_db90 {
                code.cmp_reg(0, 1);
            }
            let unmatched = code.label();
            code.b_if(cond::NE, unmatched);
            code.jump(3, GUEST_ROM + matched);
            code.at(unmatched);
        }
        code.add(register, 1);
        code.ldr_word(3, last as u32);
        code.cmp_reg(register, 3);
        let done = code.label();
        code.b_if(cond::HI, done);
        code.jump(3, GUEST_ROM + repeat);
        code.at(done);
        if matched.is_none() {
            code.mov(0, 0);
        }
        code.jump(3, GUEST_ROM + exhausted);
        let entry = out.relocate(code.finish()?)?;
        let mut redirect = Asm::default();
        redirect.jump(3, GUEST_ROM + entry);
        out.segments.push(Segment { offset, bytes: redirect.finish()? });
    }
    Ok(())
}
/// The table with the names of abilities, and the words with its address for each language.
pub const MENU_LABELS: usize = 0;
const MENU_LABEL_WORDS: [&[u32]; 5] = [
    &[0x1_65e4, 0x3_ef04, 0x39_54d8, 0x39_54f4, 0x39_5510, 0x39_552c, 0x39_7dbc],
    &[0x1_65d4, 0x39_7dc0],
    &[0x1_65bc, 0x39_7dc4],
    &[0x1_65c4, 0x39_7dc8],
    &[0x1_65cc, 0x39_7dcc],
];
/// The words with the address of a string table that can grow.
pub(crate) fn table_words(id: usize, language: usize) -> Option<&'static [u32]> {
    match id {
        NAMES => NAME_WORDS.get(language).copied(),
        MENU_LABELS => MENU_LABEL_WORDS.get(language).copied(),
        STORY_NAMES => STORY_NAME_WORDS.get(language).copied(),
        _ => None,
    }
}
/// How many entries a table gets after the original ones.
pub type More = BTreeMap<Table, usize>;
pub(super) const SPACE: u8 = 0x73;
pub(super) const NEWLINE: u8 = 0x6e;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Table {
    Strings(usize),
    Archive(usize),
    Dialogue(usize),
}
impl Table {
    pub fn all() -> impl Iterator<Item = Self> {
        (0..STRING_TABLES.len())
            .map(Self::Strings)
            .chain((0..ARCHIVE_READERS.len()).map(Self::Archive))
            .chain((0..script_text::BANKS_PER_LANGUAGE).map(Self::Dialogue))
    }
    /// Stable name, also the file path inside a locale folder.
    pub fn name(self) -> String {
        match self {
            Self::Strings(id) => format!("strings/{}", STRING_TABLES[id]),
            Self::Archive(id) => format!("archives/archive_{id:02}"),
            Self::Dialogue(id) => format!("dialogue/bank_{id:02}"),
        }
    }
    /// What an archive holds, as a label beside its stable number.
    pub fn title(self) -> Option<&'static str> {
        match self {
            Self::Archive(id) => ARCHIVE_TITLES.get(id).copied(),
            _ => None,
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        Self::all().find(|table| table.name() == name)
    }
}

/// Titles of the archives, from what their English entries say.
pub const ARCHIVE_TITLES: [&str; 29] = [
    "Tutorial and new commands",
    "Questions and notices of the menus",
    "Clan meetings: you cannot pay",
    "Clan meetings: you pay",
    "Clan meetings: your answers",
    "Clan meetings: what the clan asks",
    "Shops",
    "Clans",
    "Notices on the map and in battle",
    "Reports of dispatched members",
    "Farewells of members who leave",
    "Mission sheet",
    "Mission goals and dispatch days",
    "News and rumors of the pub",
    "Shop and trade talk",
    "Mission texts, first part",
    "Mission texts, second part",
    "Notices of abilities in battle",
    "Help of the options",
    "Help of the menus",
    "Abilities",
    "Commands",
    "Places",
    "Combos",
    "Items",
    "Monsters and jobs",
    "Laws",
    "Mission items",
    "Goods not yet appraised",
];

const _: () = assert!(ARCHIVE_TITLES.len() == ARCHIVE_READERS.len());

/// More characters of the font than `glyph_char` names, each checked on its shape.
const MORE_LETTERS: [(u16, char); 50] = [
    (0x00, 'Ç'), (0x02, 'À'), (0x04, 'Â'), (0x06, 'È'), (0x08, 'Ê'),
    (0x09, 'Ë'), (0x0a, 'Ì'), (0x0b, 'Í'), (0x0c, 'Î'), (0x0d, 'Ï'),
    (0x0e, 'Ñ'), (0x0f, 'Ò'), (0x11, 'Ô'), (0x13, 'Ù'), (0x15, 'Û'),
    (0x2d, '°'), (0x2e, '—'), (0x2f, 'ç'), (0xed, '·'), (0xef, '_'),
    (0xf1, '/'), (0xf2, '~'), (0xf5, '„'), (0xf6, '"'), (0xfb, '['),
    (0xfc, ']'), (0xfd, '+'), (0xff, '±'), (0x100, '×'), (0x101, '='),
    (0x102, '<'), (0x103, '>'), (0x104, '∞'), (0x105, '♂'), (0x106, '♀'),
    (0x107, '%'), (0x108, '&'), (0x109, '*'), (0x10d, '▲'), (0x10e, '▼'),
    (0x10f, '◀'), (0x110, '▶'), (0x111, '○'), (0x112, '△'), (0x113, '□'),
    (0x114, '■'), (0x115, '♪'), (0x116, ';'), (0x117, '◎'), (0x1e6, '™'),
];

/// Characters that a mod adds to the font, with their glyphs.
pub type Letters = BTreeMap<char, u16>;

/// Editing source for one table and locale: entry index to markup.
pub type Edits = BTreeMap<(Table, usize), BTreeMap<usize, String>>;

pub fn to_markup(units: &[ProgramUnit]) -> String {
    let mut out = String::new();
    for unit in units {
        match unit {
            ProgramUnit::Glyph { index } => out.push_str(&letter(*index)),
            ProgramUnit::Command { opcode: SPACE, operands } if operands.is_empty() => out.push(' '),
            ProgramUnit::Command { opcode: NEWLINE, operands } if operands.is_empty() => {
                out.push('\n')
            }
            ProgramUnit::Command { opcode, operands } => {
                if let Some(name) = text_commands::name(*opcode, operands) {
                    write!(out, "{{{name}}}").unwrap();
                    continue;
                }
                write!(out, "{{{opcode:02x}").unwrap();
                for operand in operands {
                    write!(out, ":{operand:02x}").unwrap();
                }
                out.push('}');
            }
        }
    }
    out
}

/// Whether a label is the same text, also when an earlier export wrote its commands as numbers.
pub fn same_text(label: &str, original: &str) -> bool {
    label == original || from_markup(label, &Letters::new()).is_ok_and(|units| to_markup(&units) == original)
}

/// How markup writes one glyph.
pub fn letter(index: u16) -> String {
    let more = || MORE_LETTERS.iter().find(|(id, _)| *id == index).map(|(_, c)| *c);
    text_short::glyph_char(index).or_else(more).map_or_else(|| format!("{{g{index:03x}}}"), String::from)
}

pub fn from_markup(markup: &str, letters: &Letters) -> Result<Vec<ProgramUnit>, String> {
    let mut units = Vec::new();
    let mut rest = markup;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        let command = |opcode| ProgramUnit::Command { opcode, operands: Vec::new() };
        units.push(match c {
            ' ' => command(SPACE),
            '\n' => command(NEWLINE),
            '{' => {
                let end = rest.find('}').ok_or("'{' without a closing '}'")?;
                let token = &rest[..end];
                rest = &rest[end + 1..];
                if let Some(command) = text_commands::parse(token, letters) {
                    let (opcode, operands) = command?;
                    units.push(ProgramUnit::Command { opcode, operands });
                    continue;
                }
                let bad = || format!("unknown token {{{token}}}");
                let hex = |text: &str, digits: usize| -> Result<u16, String> {
                    (text.len() == digits && text.bytes().all(|b| b.is_ascii_hexdigit()))
                        .then(|| u16::from_str_radix(text, 16).ok())
                        .flatten()
                        .ok_or_else(bad)
                };
                if let Some(glyph) = token.strip_prefix('g') {
                    if !(3..=4).contains(&glyph.len()) {
                        return Err(bad());
                    }
                    ProgramUnit::Glyph { index: hex(glyph, glyph.len())? }
                } else {
                    let mut bytes = token.split(':').map(|part| hex(part, 2).map(|v| v as u8));
                    let opcode = bytes.next().ok_or_else(bad)??;
                    ProgramUnit::Command { opcode, operands: bytes.collect::<Result<_, _>>()? }
                }
            }
            c => ProgramUnit::Glyph {
                index: glyph_index(c)
                    .or_else(|| letters.get(&c).copied())
                    .ok_or_else(|| format!("the game font has no glyph for {c:?}"))?,
            },
        });
    }
    Ok(text_commands::expand(units))
}

pub fn glyph_index(c: char) -> Option<u16> {
    // The glyphs of `glyph_char` all lie below 0x100.
    let more = || MORE_LETTERS.iter().find(|(_, other)| *other == c).map(|(id, _)| *id);
    (0..0x100).find(|&index| text_short::glyph_char(index) == Some(c)).or_else(more)
}

/// Pointer strings use the same extended commands as archive programs.
fn string_units(text: &Text) -> Result<Vec<ProgramUnit>, String> {
    if text.encoding == Encoding::Compact {
        return Ok(text
            .units
            .iter()
            .filter_map(|unit| match *unit {
                text_short::Unit::Glyph { index } => Some(ProgramUnit::Glyph { index }),
                text_short::Unit::ControlByte { .. } => None,
            })
            .collect());
    }
    let mut bytes = vec![0, 0];
    bytes.extend(text.source_bytes()?);
    let (program, used) = Program::decode(&bytes, 0)?;
    (used == bytes.len())
        .then_some(program.units)
        .ok_or_else(|| "String ends inside a command".into())
}

fn encode_string(units: &[ProgramUnit], original: Encoding) -> Result<Vec<u8>, String> {
    if original == Encoding::Compact {
        let compact: Option<Vec<u8>> = units
            .iter()
            .map(|unit| match unit {
                ProgramUnit::Glyph { index: index @ 0..=254 } => Some(*index as u8 + 1),
                _ => None,
            })
            .collect();
        if let Some(glyphs) = compact {
            return Ok([&[1], glyphs.as_slice(), &[0]].concat());
        }
    }
    Ok(program(0, units).program_bytes()?)
}

fn program(header: u16, units: &[ProgramUnit]) -> Program {
    Program { source_offset: 0, header, units: units.to_vec(), decoded_padding: Vec::new(), encoded: None }
}

/// Edited programs are stored uncompressed. A compact program stays compact while its new
/// content allows it; all other header bits are kept.
fn encode_program(units: &[ProgramUnit], original: &Program) -> Result<Vec<u8>, String> {
    let header = original.header & !2;
    if header & 1 != 0 {
        let short = program(header, &text_commands::shorten(units));
        if short.program_bytes().is_ok() {
            return short.source_bytes();
        }
    }
    program(header & !1, units).source_bytes()
}

/// Bytes the original reader expands the units to; the basis of the length limits.
fn expanded_length(units: &[ProgramUnit]) -> usize {
    units
        .iter()
        .map(|unit| match unit {
            ProgramUnit::Glyph { .. } => 2,
            ProgramUnit::Command { operands, .. } => 2 + operands.len(),
        })
        .sum()
}

/// Menu labels have places of many sizes, so each one is compared with its own translations.
fn is_label(table: Table) -> bool {
    matches!(table, Table::Strings(id) if matches!(STRING_TABLES[id], "menu_labels" | "misc_labels"))
}
/// Titles of the rumors in `strings/misc_labels`, which the pub shows in one list.
const RUMOR_TITLES: std::ops::Range<usize> = 1..92;
fn is_rumor(table: Table, entry: usize) -> bool {
    matches!(table, Table::Strings(id) if STRING_TABLES[id] == "misc_labels") && RUMOR_TITLES.contains(&entry)
}

pub struct TextSources<'a> {
    pub catalogs: &'a TextCatalogs,
    pub script: &'a ScriptText,
}
impl TextSources<'_> {
    fn programs(&self, table: Table, language: usize) -> Option<&[Program]> {
        match table {
            Table::Strings(_) => None,
            Table::Archive(id) => {
                Some(&self.catalogs.archive_catalogs.get(id)?.languages.get(language)?.programs)
            }
            Table::Dialogue(id) => {
                Some(&self.script.languages.get(language)?.banks.get(id)?.programs)
            }
        }
    }
    fn string(&self, id: usize, language: usize, entry: usize) -> Option<&Text> {
        let index = *self.catalogs.pointer_catalogs.get(id)?.languages.get(language)?.entries.get(entry)?;
        self.catalogs.strings.get(usize::from(index))
    }
    pub fn entry_count(&self, table: Table, language: usize) -> usize {
        match table {
            Table::Strings(id) => self
                .catalogs
                .pointer_catalogs
                .get(id)
                .and_then(|c| c.languages.get(language))
                .map_or(0, |l| l.entries.len()),
            _ => self.programs(table, language).map_or(0, <[_]>::len),
        }
    }
    /// Lines that a table can have. In dialogue the numbers from 240 stand for the common ones.
    fn line_limit(&self, table: Table, more: &More) -> usize {
        match table {
            Table::Dialogue(COMMON_LINES) => 16,
            Table::Dialogue(_) => 240,
            _ => more.get(&table).map_or(0, |more| self.entry_count(table, 0) + more),
        }
    }
    /// Lines that edits add after the original ones, in any language.
    fn added_lines(&self, edits: &Edits, table: Table, more: &More) -> BTreeSet<usize> {
        let of = |language| edits.get(&(table, language)).into_iter().flat_map(BTreeMap::keys).copied();
        (0..LOCALES.len()).flat_map(of).filter(|entry| (self.entry_count(table, 0)..self.line_limit(table, more)).contains(entry)).collect()
    }
    /// Entries of a dialogue table once the edits are made.
    pub fn line_count(&self, edits: &Edits, table: usize) -> usize {
        let table = Table::Dialogue(table);
        self.added_lines(edits, table, &More::new()).last().map_or_else(|| self.entry_count(table, 0), |last| last + 1)
    }
    pub fn units(&self, table: Table, language: usize, entry: usize) -> Result<Vec<ProgramUnit>, String> {
        match table {
            Table::Strings(id) => string_units(self.string(id, language, entry).ok_or("no such entry")?),
            _ => {
                let program = self.programs(table, language).and_then(|p| p.get(entry)).ok_or("no such entry")?;
                Ok(text_commands::expand(program.units.clone()))
            }
        }
    }
    pub fn markup(&self, table: Table, language: usize, entry: usize) -> Result<String, String> {
        Ok(to_markup(&self.units(table, language, entry)?))
    }
    /// Longest original entry, in expanded bytes, over the five languages. The game expands
    /// text into fixed RAM buffers, so this is the size known to fit. Dialogue banks share
    /// one reader and buffer; other tables are limited by their own longest entry.
    pub fn capacity(&self, table: Table) -> usize {
        Table::all()
            .filter(|&t| t == table || matches!((t, table), (Table::Dialogue(_), Table::Dialogue(_))))
            .flat_map(|t| (0..LOCALES.len()).map(move |l| (t, l)))
            .flat_map(|(t, l)| (0..self.entry_count(t, l)).map(move |e| (t, l, e)))
            .filter_map(|(t, l, e)| self.units(t, l, e).ok())
            .map(|units| expanded_length(&units))
            .max()
            .unwrap_or(0)
    }

    /// Size of the original texts that share the place of an entry on the screen: all languages
    /// of a label, all titles of rumors, the whole table for the others, all dialogue tables together.
    fn original_size(&self, table: Table, entry: usize, width: &dyn Fn(u16) -> usize) -> Size {
        let dialogue = matches!(table, Table::Dialogue(_));
        Table::all()
            .filter(|&t| t == table || dialogue && matches!(t, Table::Dialogue(_)))
            .flat_map(|t| (0..LOCALES.len()).map(move |l| (t, l)))
            .flat_map(|(t, l)| {
                let entries = match is_label(t) {
                    true if is_rumor(t, entry) => RUMOR_TITLES,
                    true => entry..entry + 1,
                    false => 0..self.entry_count(t, l),
                };
                entries.filter_map(move |e| self.units(t, l, e).ok())
            })
            .fold(Size::default(), |size, units| size.max(text_commands::size(&units, width)))
    }

    /// What the game would accept but may show badly. Entries that do not build are left out.
    pub fn warnings(&self, edits: &Edits, letters: &Letters, width: &dyn Fn(u16) -> usize) -> Vec<String> {
        let mut warnings = Vec::new();
        let mut sizes = BTreeMap::new();
        for (&(table, language), entries) in edits.iter().filter(|((_, language), _)| *language < FIRST_NEW) {
            for (&entry, markup) in entries {
                let Ok(units) = from_markup(markup, letters) else { continue };
                let original = self.units(table, language, entry).ok();
                if original.as_ref() == Some(&units) {
                    continue;
                }
                let mut warn = |text| warnings.push(format!("{}/{} entry {entry:04}: {text}", LOCALES[language], table.name()));
                let key = match table {
                    Table::Dialogue(_) => (Table::Dialogue(0), 0),
                    _ if is_rumor(table, entry) => (table, RUMOR_TITLES.start),
                    _ if is_label(table) => (table, entry),
                    _ => (table, 0),
                };
                let known = *sizes.entry(key).or_insert_with(|| self.original_size(table, entry, width));
                let size = text_commands::size(&units, width);
                let same = if is_label(table) && !is_rumor(table, entry) { "this label in any language" } else { "the original texts of this kind" };
                if size.width > known.width {
                    warn(format!("a line is {} pixels wide; {same} reach {}, so its end may be cut", size.width, known.width));
                }
                if size.lines > known.lines {
                    warn(format!("{} lines without {{clear}}; {same} have at most {}", size.lines, known.lines));
                }
                // A new line of dialogue has no original to compare with.
                let ending = text_commands::ending(&units);
                if let Some(expected) = original.as_deref().map(text_commands::ending) {
                    let opcode = |unit: &ProgramUnit| match unit {
                        ProgramUnit::Command { opcode, .. } => Some(*opcode),
                        ProgramUnit::Glyph { .. } => None,
                    };
                    if !ending.iter().map(opcode).eq(expected.iter().map(opcode)) {
                        let show = |units: &[ProgramUnit]| if units.is_empty() { "no command".into() } else { to_markup(units) };
                        warn(format!("ends with {}; the original with {}", show(ending), show(expected)));
                    }
                }
            }
        }
        warnings
    }

    /// Compile edited entries. Entries equal to the original are ignored. Every problem is
    /// reported, each with its table, locale and entry.
    pub fn build(&self, edits: &Edits, letters: &Letters, extension: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        self.build_more(edits, &More::new(), &[], letters, extension)
    }

    /// The same, where some tables have more entries than in the original, and with the languages that mods add:
    /// their edits are at `FIRST_NEW` and after.
    pub fn build_more(
        &self,
        edits: &Edits,
        more: &More,
        languages: &[NewLanguage],
        letters: &Letters,
        extension: &mut Extension,
    ) -> Result<Vec<Segment>, Vec<String>> {
        let mut errors = Vec::new();
        let mut out = Output { segments: Vec::new(), extension, added_story_names: BTreeMap::new() };
        let mut capacities = BTreeMap::new();
        // A new line appears in every language; where it is not translated, the first one counts.
        let mut edits = Cow::Borrowed(edits);
        let tables: BTreeSet<Table> = edits.keys().map(|(table, _)| *table).collect();
        for table in tables {
            for entry in self.added_lines(&edits, table, more) {
                let line = (0..LOCALES.len()).find_map(|language| edits.get(&(table, language))?.get(&entry).cloned());
                for (language, line) in (0..LOCALES.len()).zip(std::iter::repeat(line)) {
                    edits.to_mut().entry((table, language)).or_default().entry(entry).or_insert_with(|| line.unwrap_or_default());
                }
            }
        }
        for (&(table, language), entries) in edits.iter().filter(|((_, language), _)| *language < FIRST_NEW) {
            let place = format!("{}/{}", LOCALES[language], table.name());
            let changed = self.changed(table, language, &place, entries, more, letters, &mut capacities, &mut errors);
            if !changed.is_empty() {
                if let Err(error) = self.build_table(table, language, &changed, &mut out) {
                    errors.push(format!("{place}: {error}"));
                }
            }
        }
        let mut roots = Vec::new();
        for (k, language) in languages.iter().enumerate() {
            roots.push(self.build_language(&edits, FIRST_NEW + k, language, more, letters, &mut capacities, &mut out, &mut errors));
        }
        if roots.iter().any(|roots| *roots != Roots::default()) {
            match new_language_assets::readers(&roots, out.extension) {
                Ok(segments) => out.segments.extend(segments),
                Err(error) => errors.push(error),
            }
        }
        if errors.is_empty() { Ok(out.segments) } else { Err(errors) }
    }

    /// The entries of a table that differ from those of `language`, ready to encode.
    #[allow(clippy::too_many_arguments)]
    fn changed(
        &self,
        table: Table,
        language: usize,
        place: &str,
        entries: &BTreeMap<usize, String>,
        more: &More,
        letters: &Letters,
        capacities: &mut BTreeMap<Table, usize>,
        errors: &mut Vec<String>,
    ) -> BTreeMap<usize, Vec<ProgramUnit>> {
        // Dialogue banks share one reader and buffer.
        let key = if matches!(table, Table::Dialogue(_)) { Table::Dialogue(0) } else { table };
        let capacity = *capacities.entry(key).or_insert_with(|| self.capacity(table));
        let mut changed = BTreeMap::new();
        for (&entry, markup) in entries {
            let added = entry >= self.entry_count(table, language) && entry < self.line_limit(table, more);
            let original = if added { Ok(None) } else { self.units(table, language, entry).map(Some) };
            let units = original.and_then(|original| {
                let units = from_markup(markup, letters)?;
                if Some(&units) == original.as_ref() {
                    return Ok(None);
                }
                text_commands::check(&units)?;
                let length = expanded_length(&units);
                if length > capacity {
                    return Err(format!("text takes {length} bytes; the longest original entry takes {capacity}"));
                }
                Ok(Some(units))
            });
            match units {
                Ok(Some(units)) => {
                    changed.insert(entry, units);
                }
                Ok(None) => {}
                Err(error) => errors.push(format!("{place} entry {entry:04}: {error}")),
            }
        }
        changed
    }

    /// The tables of a new language at `index` that differ from its base: the edits of the base, then its own.
    #[allow(clippy::too_many_arguments)]
    fn build_language(
        &self,
        edits: &Edits,
        index: usize,
        language: &NewLanguage,
        more: &More,
        letters: &Letters,
        capacities: &mut BTreeMap<Table, usize>,
        out: &mut Output<'_>,
        errors: &mut Vec<String>,
    ) -> Roots {
        let base = language.like;
        let mut roots = Roots::default();
        let mut banks = BTreeMap::new();
        let tables: BTreeSet<Table> = edits.keys().filter(|(_, l)| *l == base || *l == index).map(|(table, _)| *table).collect();
        for table in tables {
            let place = format!("{}/{}", language.code, table.name());
            let mut entries = edits.get(&(table, base)).cloned().unwrap_or_default();
            entries.extend(edits.get(&(table, index)).into_iter().flatten().map(|(entry, text)| (*entry, text.clone())));
            let changed = self.changed(table, base, &place, &entries, more, letters, capacities, errors);
            if changed.is_empty() {
                continue;
            }
            let built = match table {
                Table::Strings(id) => self.string_table(id, base, &changed, out).map(|root| roots.strings[id] = Some(root)),
                Table::Archive(id) => self.archive(table, base, &changed).and_then(|bytes| out.relocate(bytes)).map(|root| roots.archives[id] = Some(root)),
                Table::Dialogue(id) => self.archive(table, base, &changed).and_then(|bytes| out.relocate(bytes)).map(|root| {
                    banks.insert(id, root);
                }),
            };
            if let Err(error) = built {
                errors.push(format!("{place}: {error}"));
            }
        }
        if !banks.is_empty() {
            roots.dialogue = Some(self.dialogue_root(base, &banks, out).unwrap_or_else(|error| {
                errors.push(format!("{}/dialogue: {error}", language.code));
                0
            }));
        }
        roots
    }

    /// The bytes that a build writes for a string.
    #[cfg(test)]
    pub(crate) fn encoded_string(&self, id: usize, language: usize, entry: usize, markup: &str, letters: &Letters) -> Vec<u8> {
        let encoding = self.string(id, language, entry).map_or(Encoding::Extended, |text| text.encoding);
        encode_string(&from_markup(markup, letters).unwrap(), encoding).unwrap()
    }

    /// A whole table of strings of `language` with the changed entries, and more entries if they need them.
    fn string_table(&self, id: usize, language: usize, changed: &BTreeMap<usize, Vec<ProgramUnit>>, out: &mut Output<'_>) -> Result<u32, String> {
        let count = self.entry_count(Table::Strings(id), language);
        let last = changed.keys().last().map_or(0, |last| last + 1).max(count);
        let mut pointers = Vec::new();
        for entry in 0..last {
            let pointer = match changed.get(&entry) {
                Some(units) => {
                    let encoding = self.string(id, language, entry).map_or(Encoding::Extended, |text| text.encoding);
                    out.string(id, entry, units, encoding)?
                }
                None => GUEST_ROM + self.string(id, language, entry.min(count - 1)).ok_or("no such entry")?.source_offset,
            };
            pointers.extend(pointer.to_le_bytes());
        }
        out.relocate(pointers)
    }

    /// The top index and the variants of the dialogue of a new language, relative to its new root, for the banks of
    /// `language` and those in `banks`.
    fn dialogue_root(&self, language: usize, banks: &BTreeMap<usize, u32>, out: &mut Output<'_>) -> Result<u32, String> {
        let source = self.script.languages.get(language).ok_or("no such language")?;
        let root = out.extension.next();
        let bank = |index: usize| -> Result<u32, String> {
            let at = banks.get(&index).copied().or_else(|| Some(source.banks.get(index)?.source_offset)).ok_or("no such bank")?;
            Ok(at.wrapping_sub(root))
        };
        let variants = source.top.len() as u32 * 4;
        let mut words = Vec::new();
        for target in &source.top {
            words.push(match target {
                TopTarget::Bank { index } => bank(usize::from(*index))?,
                TopTarget::Variants {} => variants,
            });
        }
        for &index in &source.variants.bank_indices {
            words.push(bank(usize::from(index))?);
        }
        let at = out.relocate(words.into_iter().flat_map(u32::to_le_bytes).collect())?;
        assert_eq!(at, root);
        Ok(root)
    }

    fn build_table(
        &self,
        table: Table,
        language: usize,
        changed: &BTreeMap<usize, Vec<ProgramUnit>>,
        out: &mut Output<'_>,
    ) -> Result<(), String> {
        match table {
            Table::Strings(id) => {
                let root = self.catalogs.pointer_catalogs[id].languages[language].source_offset;
                let count = self.entry_count(table, language);
                let grows = changed.keys().last().is_some_and(|last| *last >= count);
                let mut places = BTreeMap::new();
                for (&entry, units) in changed {
                    let encoding = self.string(id, language, entry).map_or(Encoding::Extended, |text| text.encoding);
                    places.insert(entry, out.string(id, entry, units, encoding)?);
                }
                if grows {
                    let words = table_words(id, language).ok_or("no such entry")?;
                    let pointer = |entry: usize| places.get(&entry).copied().or_else(|| Some(GUEST_ROM + self.string(id, language, entry.min(count - 1))?.source_offset));
                    let pointers: Option<Vec<u32>> = (0..=*changed.keys().last().unwrap()).map(pointer).collect();
                    let moved = out.relocate(pointers.ok_or("no such entry")?.into_iter().flat_map(u32::to_le_bytes).collect())?;
                    words.iter().for_each(|&offset| out.word(offset, GUEST_ROM + moved));
                    if id == STORY_NAMES && language == 0 {
                        extend_story_name_searches(*changed.keys().last().unwrap(), out)?;
                    }
                } else {
                    places.into_iter().for_each(|(entry, place)| out.word(root + entry as u32 * 4, place));
                }
            }
            Table::Archive(id) => {
                let moved = out.relocate(self.archive(table, language, changed)?)?;
                let literal = ARCHIVE_READERS[id] - GUEST_ROM + ARCHIVE_ROOT_LITERALS[language];
                out.word(literal, GUEST_ROM + moved);
            }
            Table::Dialogue(id) => {
                let moved = out.relocate(self.archive(table, language, changed)?)?;
                let source = &self.script.languages[language];
                let relative = moved - source.source_offset;
                for (i, target) in source.top.iter().enumerate() {
                    if matches!(target, TopTarget::Bank { index } if usize::from(*index) == id) {
                        out.word(source.source_offset + i as u32 * 4, relative);
                    }
                }
                for (i, &bank) in source.variants.bank_indices.iter().enumerate() {
                    if usize::from(bank) == id {
                        out.word(source.variants.source_offset + i as u32 * 4, relative);
                    }
                }
            }
        }
        Ok(())
    }

    /// Rebuild a 16-bit-indexed archive: offsets, a final FFFF, then aligned programs.
    fn archive(
        &self,
        table: Table,
        language: usize,
        changed: &BTreeMap<usize, Vec<ProgramUnit>>,
    ) -> Result<Vec<u8>, String> {
        let programs = self.programs(table, language).ok_or("no such table")?;
        let mut index = Vec::new();
        let mut body = Vec::new();
        let count = changed.keys().last().map_or(0, |last| last + 1).max(programs.len());
        let start = (count + 1) * 2;
        for entry in 0..count {
            // Numbers left free between new lines show the first line.
            let original = programs.get(entry).or(programs.first()).ok_or("empty table")?;
            while (start + body.len()) % 4 != 0 {
                body.push(0);
            }
            // The index must begin with its own length, so the first program cannot be padded.
            if entry == 0 {
                body.clear();
            }
            let offset = u16::try_from(start + body.len())
                .ok()
                .filter(|&v| v != 0xffff)
                .ok_or("the table would exceed 64 KiB; shorten some entries")?;
            index.extend_from_slice(&offset.to_le_bytes());
            body.extend(match changed.get(&entry) {
                Some(units) => encode_program(units, original)
                    .map_err(|e| format!("entry {entry:04}: {e}"))?,
                None => original.source_bytes()?,
            });
        }
        index.extend_from_slice(&0xffffu16.to_le_bytes());
        index.extend(body);
        Ok(index)
    }
}

struct Output<'a> {
    segments: Vec<Segment>,
    extension: &'a mut Extension,
    added_story_names: BTreeMap<(usize, Vec<u8>), u32>,
}
impl Output<'_> {
    fn string(&mut self, table: usize, entry: usize, units: &[ProgramUnit], encoding: Encoding) -> Result<u32, String> {
        let bytes = encode_string(units, encoding).map_err(|error| format!("entry {entry:04}: {error}"))?;
        if table != STORY_NAMES || entry < text_short::ENTRY_COUNT {
            return self.relocate(bytes).map(|offset| GUEST_ROM + offset);
        }
        // The game identifies a unit's story name by its address. Share a
        // generated entry between locale tables, including custom locales,
        // while keeping distinct entries with identical spellings separate.
        let key = (entry, bytes);
        if let Some(&address) = self.added_story_names.get(&key) {
            return Ok(address);
        }
        let address = GUEST_ROM + self.relocate(key.1.clone())?;
        self.added_story_names.insert(key, address);
        Ok(address)
    }

    fn relocate(&mut self, bytes: Vec<u8>) -> Result<u32, String> {
        self.extension.add(&mut self.segments, bytes)
    }
    fn word(&mut self, offset: u32, value: u32) {
        self.segments.push(Segment { offset, bytes: value.to_le_bytes().to_vec() });
    }
}

#[cfg(test)]
#[path = "text_assets_tests.rs"]
mod tests;
