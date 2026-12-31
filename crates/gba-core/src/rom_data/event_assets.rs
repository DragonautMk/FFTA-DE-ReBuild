//! Editable story events: named commands, and their compilation into asset-pack segments.
//! Format and rules: docs/asset_pack.md; what each command does: docs/rom_data_scripts.md.
use super::script_archive::{ScriptArchive, KEY_OFFSET};
use super::script_text::{ScriptText, TopTarget};
use super::text_assets::Table;
use super::metadata14::{PagedCharacters, SPEAKER_COMMAND, SPEAKER_REQUEST};
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "ffta-events-1";
pub const FOLDER: &str = "data/events";
/// Texts of an event that has 24 lines for each mission instead of a table of its own.
pub const MISSION_LINES: &str = "mission_lines";
/// Lines of each mission, and where the lines common to all events start.
const LINES_OF_MISSION: usize = 24;
pub const COMMON_LINES: usize = 240;
/// The text bank whose table all events share.
const COMMON_BANK: usize = 62;
/// Commands that nothing follows: end, jump and the two that leave the event.
const LAST: [u8; 4] = [0x02, 0x17, 0x18, 0x19];

const SAY_ACTOR_LOOKUP: u32 = 0x12_96f8;
const SAY_PORTRAIT_CHECK: u32 = 0x12_9808;
pub(crate) const AUTHORED_SPEAKER_CODE_CHANGE: (u32, std::ops::Range<u32>) =
    (SAY_ACTOR_LOOKUP, 0x12_9580..0x12_9978);

fn find_speaker_command(
    code: &mut super::thumb_asm::Asm,
    table: u32,
    count: usize,
    found: super::thumb_asm::Label,
    missing: super::thumb_asm::Label,
) {
    use super::thumb_asm::cond;
    let search = code.label();
    let lower = code.label();
    let present = code.label();
    let absent = code.label();
    // r1 is the command pointer. Search aligned addresses in [r2, r3).
    code.code(0xb410); // push {r4}
    code.ldr_word(2, table);
    code.ldr_word(3, table + count as u32 * 4);
    code.at(search);
    code.cmp_reg(2, 3);
    code.b_if(cond::CS, absent);
    code.add3(4, 2, 3);
    code.lsr(4, 4, 3);
    code.lsl(4, 4, 2);
    code.ldr(0, 4, 0);
    code.cmp_reg(0, 1);
    code.b_if(cond::EQ, present);
    code.b_if(cond::CC, lower);
    code.copy(3, 4);
    code.b(search);
    code.at(lower);
    code.copy(2, 4);
    code.add(2, 4);
    code.b(search);
    code.at(present);
    code.code(0xbc10); // pop {r4}
    code.b(found);
    code.at(absent);
    code.code(0xbc10); // pop {r4}
    code.b(missing);
}

/// Bind individual relocated say commands to character lookup. A numeric
/// selector at any other address keeps the original actor registry semantics.
#[doc(hidden)]
pub fn build_authored_speaker_route(
    rom: &str,
    commands: &BTreeSet<u32>,
    last_speaker: u8,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    build_speaker_route(rom, commands, last_speaker, None, extension)
}

fn build_speaker_route(
    rom: &str, commands: &BTreeSet<u32>, last_speaker: u8, registry: Option<u32>,
    extension: &mut Extension,
) -> Result<Vec<Segment>, String> {
    use super::{clan_save_assets::call, thumb_asm::{cond, Asm}};
    use crate::asset_pack::{EXTENSION_START, GUEST_END};
    const ROM: u32 = 0x0800_0000;
    if commands.is_empty() {
        return Ok(Vec::new());
    }
    if rom != crate::ffta_rom::EUROPE_SHA256 {
        return Err("Authored event speakers require the exact European ROM".into());
    }
    if commands.iter().any(|address| !(ROM + EXTENSION_START..ROM + GUEST_END - 3).contains(address)) {
        return Err("An authored speaker command is outside the relocated event area".into());
    }

    let mut segments = Vec::new();
    let addresses = commands.iter().copied().chain([0]).flat_map(u32::to_le_bytes).collect();
    let table = ROM + extension.add(&mut segments, addresses)?;
    let mut code = Asm::default();
    let stock = code.label();
    let scan = code.label();
    let authored = code.label();
    let finish = code.label();
    let branch = code.label();
    code.mov_hi(1, 8);
    code.ldr(1, 1, 4);
    code.ldr_word(2, ROM + EXTENSION_START);
    code.cmp_reg(1, 2);
    code.b_if(cond::CC, stock);
    if registry.is_some() {
        find_speaker_command(&mut code, table, commands.len(), authored, stock);
    } else {
        code.ldr_word(2, table);
        code.at(scan);
        code.ldr(0, 2, 0);
        code.cmp(0, 0);
        code.b_if(cond::EQ, stock);
        code.cmp_reg(0, 1);
        code.b_if(cond::EQ, authored);
        code.add(2, 4);
        code.b(scan);
    }
    code.at(authored);
    if let Some(registry) = registry {
        let fixed = code.label();
        code.ldr_word(2, SPEAKER_COMMAND);
        code.str(1, 2, 0);
        code.ldr_word(1, SPEAKER_REQUEST);
        code.ldr_word(0, registry);
        code.str(0, 1, 0);
        code.ldr(0, 2, 0);
        code.cmp(0, 0);
        code.b_if(cond::EQ, fixed);
        code.copy(5, 0);
        code.cmp(0, u8::MAX);
        code.b_if(cond::NE, fixed);
        code.mov(0, 0);
        code.b(finish);
        code.at(fixed);
    }
    code.copy(0, 5);
    call(&mut code, branch, 0x080c_bd25);
    code.b(finish);
    code.at(stock);
    code.copy(0, 5);
    call(&mut code, branch, 0x0812_909d);
    code.at(finish);
    code.copy(6, 0);
    code.jump(3, 0x0812_9700);
    code.at(branch);
    code.bx(3);

    let entry = ROM + extension.add(&mut segments, code.finish()?)?;
    let mut redirect = Asm::default();
    redirect.jump(3, entry);
    segments.push(Segment { offset: SAY_ACTOR_LOOKUP, bytes: redirect.finish()? });
    use super::metadata14::{FIRST_ID, LAST_AUTHORED_ID, LAST_BYTE_NAME_ID, LAST_DIRECT_AUTHORED_ID, PORTRAIT_SELECTOR_LAST_ID};
    if last_speaker > PORTRAIT_SELECTOR_LAST_ID {
        // The original check has already subtracted 2 from r5 into r0.
        // A high numeric actor still follows the original no-portrait path.
        let last = if last_speaker > LAST_BYTE_NAME_ID {
            LAST_AUTHORED_ID
        } else if last_speaker > LAST_DIRECT_AUTHORED_ID {
            LAST_BYTE_NAME_ID
        } else {
            LAST_DIRECT_AUTHORED_ID
        };
        let mut code = Asm::default();
        let portrait = code.label();
        let no_portrait = code.label();
        let scan = code.label();
        code.lsl(0, 0, 24);
        code.lsr(0, 0, 24);
        code.cmp(0, PORTRAIT_SELECTOR_LAST_ID - FIRST_ID);
        code.b_if(cond::LS, portrait);
        code.cmp(0, last - FIRST_ID);
        code.b_if(cond::HI, no_portrait);
        code.mov_hi(1, 8);
        code.ldr(1, 1, 4);
        if registry.is_some() {
            find_speaker_command(&mut code, table, commands.len(), portrait, no_portrait);
        } else {
            code.ldr_word(2, table);
            code.at(scan);
            code.ldr(0, 2, 0);
            code.cmp(0, 0);
            code.b_if(cond::EQ, no_portrait);
            code.cmp_reg(0, 1);
            code.b_if(cond::EQ, portrait);
            code.add(2, 4);
            code.b(scan);
        }
        code.at(no_portrait);
        code.jump(0, ROM + 0x12_9810);
        code.at(portrait);
        code.jump(0, ROM + 0x12_9834);

        let entry = ROM + extension.add(&mut segments, code.finish()?)?;
        let mut redirect = Asm::default();
        redirect.jump(1, entry);
        segments.push(Segment { offset: SAY_PORTRAIT_CHECK, bytes: redirect.finish()? });
    }
    Ok(segments)
}

/// Name and arguments of each command, by its number. An argument is a byte unless its kind says
/// otherwise: `s` signed byte, `h` 16 bits, `i` signed 16 bits, `to` label, `cell` map cell,
/// `text` line, `place` of a window, `a/b` two values in one byte, the low one first.
pub(super) const COMMANDS: [(&str, &str); 115] = [
    ("start", "task label:to"),
    ("run", "label:to"),
    ("end", ""),
    ("wait_task", "task"),
    ("wait_tasks", ""),
    ("command_05", ""),
    ("fade", "kind time light"),
    ("fade_again", ""),
    ("blend_on", ""),
    ("blend_off", ""),
    ("command_0a", "unit value"),
    ("mosaic", "from to time"),
    ("load_scene", "scene"),
    ("finish_scene", ""),
    ("text_layers", "on"),
    ("say", "text:text unit place:place"),
    ("set_text_time", "time:h"),
    ("show_text", "text:text"),
    ("ask", "text/kind:ask"),
    ("command_13", ""),
    ("command_14", "value"),
    ("wait", "time"),
    ("wait_long", "time:h"),
    ("leave", "how"),
    ("change_state", "state"),
    ("jump", "label:to"),
    ("set_flag", "flag:h value"),
    ("set_counter", "counter:h value"),
    ("queue_event", "event:h"),
    ("set_scene", "scene"),
    ("command_1e", "value"),
    ("place_unit", "unit cell:cell facing side/mode job"),
    ("move_to_cell", "unit cell:cell facing visible"),
    ("place_at_start", "unit place"),
    ("remove_unit", "unit"),
    ("hide_unit", "unit"),
    ("show_unit", "unit"),
    ("turn", "unit facing value"),
    ("turn_to", "unit other"),
    ("act", "unit action:h value"),
    ("stand", "unit"),
    ("set_facing", "unit facing"),
    ("restore_unit", "unit"),
    ("tint_unit", "unit from to time"),
    ("restore_tint", "unit value time"),
    ("set_status", "unit status on"),
    ("shift_unit", "unit x:i y:i height:i"),
    ("set_unit_cell", "unit x:s y:s"),
    ("unit_depth", "unit kind value"),
    ("start_action", "unit action:h value"),
    ("restore_palette", "unit"),
    ("command_33", "value_1 value_2 value_3 value_4 value_5 value_6 value_7 value_8"),
    ("choose_unit", "who place"),
    ("keep_unit", "place unit"),
    ("wait_unit", "unit"),
    ("command_37", "unit"),
    ("raise_unit", "unit height:i by_time time:h"),
    ("slide_unit", "unit x:i y:i by_time time:h"),
    ("slide_to_cell", "unit x:s y:s by_time time:h"),
    ("command_3b", "value_1 value_2 value_3 value_4 value_5 value_6 value_7"),
    ("command_3c", "value_1 value_2 value_3 value_4 value_5"),
    ("jump_unit", "unit x:i y:i kind by_time time:h"),
    ("jump_to_cell", "unit x:s y:s kind by_time time:h"),
    ("set_path", "from:cell to:cell path"),
    ("set_path_from_unit", "unit cell:cell path"),
    ("walk", "unit path/pace value"),
    ("walk_paths", "unit first/last value"),
    ("join_paths", "path/other result"),
    ("walk_ready_path", "unit path value pace/kind"),
    ("load_path", "ready_path:h path"),
    ("camera_to_unit", "unit kind time"),
    ("camera_to", "x:i y:i kind time"),
    ("command_48", "value"),
    ("battle_screen", "on"),
    ("command_4a", ""),
    ("play_song", "song"),
    ("play_sound", "sound:h player"),
    ("fade_song", "volume time:h players"),
    ("command_4e", ""),
    ("command_4f", "value on"),
    ("command_50", "value"),
    ("command_51", ""),
    ("command_52", ""),
    ("start_scene", "event:h"),
    ("command_54", "value"),
    ("command_55", "value_1 value_2 value_3 value_4"),
    ("command_56", ""),
    ("command_57", ""),
    ("command_58", ""),
    ("aim_effect", "unit"),
    ("start_effect", "effect"),
    ("wait_effect", ""),
    ("command_5c", "value:h"),
    ("command_5d", "value_1 value_2"),
    ("command_5e", ""),
    ("command_5f", "value"),
    ("command_60", ""),
    ("command_61", ""),
    ("command_62", "value_1:h value_2:h value_3:h value_4:h"),
    ("command_63", ""),
    ("if_unit", "unit label:to"),
    ("if_flag", "flag:h label:to"),
    ("if_unit_flag", "unit value label:to"),
    ("if_more_than", "value label:to"),
    ("if_kind", "kind label:to"),
    ("if_mission_bit_1", "label:to"),
    ("if_no_mission_bit_2", "label:to"),
    ("command_6b", ""),
    ("if_unit_able", "unit label:to"),
    ("if_defeat_leader", "label:to"),
    ("if_answer", "label:to"),
    ("if_health_above", "unit health label:to"),
    ("if_all_out", "label:to"),
    ("command_71", "label:to"),
    ("if_language", "language label:to"),
];

/// Where the window of a line stands, as the commands write it.
pub(super) const PLACES: [(u8, &str); 5] = [(0x80, "top_left"), (0x82, "top_right"), (0x90, "bottom_left"), (0x92, "bottom_right"), (0xa4, "auto")];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Byte,
    SignedByte,
    Half,
    SignedHalf,
    Label,
    Cell,
    Text,
    /// A line up to 127; the high bit is the kind of question.
    Ask,
    Place,
}
impl Kind {
    fn size(self) -> usize {
        match self {
            Self::Half | Self::SignedHalf | Self::Label => 2,
            _ => 1,
        }
    }
    /// Bits of the first of two values in one byte.
    fn low_bits(self) -> u32 {
        if self == Self::Ask { 7 } else { 4 }
    }
}

/// Names of one argument: two of them share a byte.
struct Field {
    name: &'static str,
    high: Option<&'static str>,
    kind: Kind,
}
fn fields(opcode: usize) -> impl Iterator<Item = Field> {
    COMMANDS[opcode].1.split_whitespace().map(|field| {
        let (name, kind) = field.split_once(':').unwrap_or((field, ""));
        let kind = match kind {
            "s" => Kind::SignedByte,
            "h" => Kind::Half,
            "i" => Kind::SignedHalf,
            "to" => Kind::Label,
            "cell" => Kind::Cell,
            "text" => Kind::Text,
            "ask" => Kind::Ask,
            "place" => Kind::Place,
            _ => Kind::Byte,
        };
        match name.split_once('/') {
            Some((low, high)) => Field { name: low, high: Some(high), kind },
            None => Field { name, high: None, kind },
        }
    })
}

/// The order in which a file writes the fields of a command.
pub fn field_order(command: &Map<String, Value>) -> Vec<&str> {
    let opcode = command.get("do").and_then(Value::as_str).and_then(number);
    let Some(opcode) = opcode else { return command.keys().map(String::as_str).collect() };
    let names = fields(opcode).flat_map(|field| [Some(field.name), field.high]).flatten();
    std::iter::once("do").chain(names).collect()
}
/// Earlier names, still accepted.
const RENAMED: [(&str, &str); 1] = [("if_no_mission_value", "if_defeat_leader")];
fn number(name: &str) -> Option<usize> {
    let name = RENAMED.iter().find(|(old, _)| *old == name).map_or(name, |(_, new)| new);
    COMMANDS.iter().position(|(other, _)| *other == name)
}

/// One event, as its file describes it. A mod may leave out what it does not change.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// The missions with this event, only to find it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missions: Option<String>,
    /// Table of its lines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texts: Option<String>,
    /// Another event with the same commands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub same_as: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commands: Option<Vec<Map<String, Value>>>,
}
/// By event number.
pub type Events = BTreeMap<usize, Event>;

pub fn speaker_references(events: &Events) -> impl Iterator<Item = (usize, usize, &str)> {
    events.iter().flat_map(|(&event, edit)| {
        edit.commands.iter().flatten().enumerate().filter_map(move |(index, command)| {
            Some((event, index, speaker_reference(command)?))
        })
    })
}

fn speaker_reference(command: &Map<String, Value>) -> Option<&str> {
    (command.get("do")?.as_str()? == "say")
        .then(|| command.get("unit")?.as_str())?.filter(|value| value.contains(':'))
}

pub fn file_name(id: usize) -> String {
    format!("{FOLDER}/{id:04}.json")
}

pub struct EventSources<'a> {
    archive: &'a ScriptArchive,
    /// Number of each text bank's table; none for the lines of missions.
    texts: Vec<Option<usize>>,
    /// Names of the missions that start with an event, by that event.
    missions: BTreeMap<usize, Vec<String>>,
}

/// A newly introduced use of a dialogue line in the selected events.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogueReference {
    pub event: usize,
    pub source: usize,
    pub command: usize,
    pub bank: usize,
    pub line: usize,
}

/// A newly introduced read or write of a story flag in selected event commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagReference {
    pub event: usize,
    pub source: usize,
    pub command: usize,
    pub flag: usize,
}

fn flag_uses(commands: &[Map<String, Value>]) -> impl Iterator<Item = (usize, &str, usize)> {
    commands.iter().enumerate().filter_map(|(index, command)| {
        let kind = command.get("do")?.as_str()?;
        if !matches!(kind, "set_flag" | "if_flag") { return None; }
        Some((index, kind, usize::try_from(command.get("flag")?.as_u64()?).ok()?))
    })
}

impl<'a> EventSources<'a> {
    pub fn new(archive: &'a ScriptArchive, script: &ScriptText, missions: BTreeMap<usize, Vec<String>>) -> Result<Self, String> {
        let language = script.languages.first().ok_or("no event texts")?;
        let texts = language.top.iter().map(|target| match target {
            TopTarget::Bank { index } => Some(usize::from(*index)),
            TopTarget::Variants {} => None,
        });
        Ok(Self { archive, texts: texts.collect(), missions })
    }

    /// Position of the event's entry in the archive, and the original program it names.
    fn slot(&self, id: usize) -> Option<(u32, u32, usize)> {
        let key = self.archive.keys.get(id)?;
        let bank = self.archive.banks.get(usize::from(key.script_bank.checked_sub(1)?))?;
        let offset = self.archive.target_offset(&bank.slots.get(usize::from(key.script_index))?.target)?;
        let program = self.archive.programs.iter().position(|program| program.source_offset == offset)?;
        Some((bank.source_offset, bank.source_offset + u32::from(key.script_index) * 4, program))
    }
    /// The numbers of the events. A few keys lead to no commands.
    pub fn ids(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.archive.keys.len()).filter(|id| self.slot(*id).is_some())
    }
    fn texts_name(&self, bank: usize) -> Option<String> {
        Some(self.texts.get(bank)?.map_or(MISSION_LINES.into(), |table| Table::Dialogue(table).name()))
    }
    fn program_bytes(&self, program: usize) -> Vec<u8> {
        let instructions = &self.archive.programs[program].instructions;
        instructions.iter().flat_map(|i| std::iter::once(i.command).chain(i.parameters.iter().copied())).collect()
    }
    /// The events of one story scene follow each other in one bank.
    fn mission_label(&self, id: usize) -> Option<String> {
        let bank = self.archive.keys[id].script_bank;
        let names: BTreeSet<_> = self.missions.iter().filter(|(first, _)| self.archive.keys.get(**first).is_some_and(|key| key.script_bank == bank)).flat_map(|(_, names)| names).collect();
        match names.len() {
            0 => None,
            1..=3 => Some(names.into_iter().cloned().collect::<Vec<_>>().join(", ")),
            many => Some(format!("{many} missions")),
        }
    }

    pub fn export(&self, id: usize) -> Result<Event, String> {
        let (.., program) = self.slot(id).ok_or("no such event")?;
        let first = self.ids().find(|other| self.slot(*other).is_some_and(|slot| slot.2 == program)).filter(|first| *first != id);
        Ok(Event {
            missions: self.mission_label(id),
            texts: self.texts_name(self.archive.keys[id].text_bank.into()),
            same_as: first.map(|first| format!("{first:04}")),
            commands: if first.is_some() { None } else { Some(decode(&self.program_bytes(program))?) },
        })
    }

    /// Resolve new line uses after event edits have been merged. Shared original
    /// programs and `same_as` follow the same source-selection rule as `build`.
    /// Original uses remain untouched, including historical out-of-range lines.
    pub fn dialogue_references(&self, edits: &Events) -> Result<Vec<DialogueReference>, Vec<String>> {
        let mut found = Vec::new();
        for id in self.ids() {
            let (_, _, program) = self.slot(id).unwrap();
            let original_bank = usize::from(self.archive.keys[id].text_bank);
            let bank = if let Some(name) = edits.get(&id).and_then(|event| event.texts.as_ref()).filter(|name| self.texts_name(original_bank).as_ref() != Some(*name)) {
                (0..self.texts.len()).rev().find(|&bank| self.texts_name(bank).as_ref() == Some(name))
                    .ok_or_else(|| vec![format!("{}: texts {name:?} is not a table that events can use", file_name(id))])?
            } else { original_bank };
            let other = edits.get(&id).and_then(|event| event.same_as.as_ref()).map(|name| {
                name.parse::<usize>().ok().filter(|other| *other != id && self.slot(*other).is_some() && format!("{other:04}") == *name)
                    .ok_or_else(|| vec![format!("{}: same_as {name:?} is not another event", file_name(id))])
            }).transpose()?;
            if other.is_some_and(|other| edits.get(&other).is_some_and(|event| event.same_as.is_some())) {
                return Err(vec![format!("{}: same_as repeats another event itself", file_name(id))]);
            }
            let first = self.ids().find(|other| self.slot(*other).is_some_and(|slot| slot.2 == program)).unwrap();
            let source = other.unwrap_or(if edits.get(&id).is_some_and(|event| event.commands.is_some()) { id } else { first });
            let source_program = self.slot(source).unwrap().2;
            let commands = match edits.get(&source).and_then(|event| event.commands.as_ref()) {
                Some(commands) => encode_with_speakers(commands, |_| Some((0, None))).map(|(bytes, _)| bytes).map_err(|errors| errors.into_iter().map(|error| format!("{}: {error}", file_name(source))).collect::<Vec<_>>())?,
                None => self.program_bytes(source_program),
            };
            let table_line = |bank: usize, line: usize| {
                if line >= COMMON_LINES {
                    self.texts.get(COMMON_BANK).copied().flatten().map(|table| (table, line - COMMON_LINES))
                } else {
                    self.texts.get(bank).copied().flatten().map(|table| (table, line))
                }
            };
            let original = self.program_bytes(program);
            let before: BTreeSet<_> = shown_lines(&original).filter_map(|(_, line)| table_line(original_bank, line)).collect();
            for (command, line) in shown_lines(&commands) {
                if let Some((bank, line)) = table_line(bank, line).filter(|pair| !before.contains(pair)) {
                    found.push(DialogueReference { event: id, source, command, bank, line });
                }
            }
        }
        Ok(found)
    }

    /// Resolve newly introduced flag uses through shared commands and
    /// `same_as`. Keep each event's original flag uses as historical uses.
    pub fn flag_references(&self, edits: &Events) -> Result<Vec<FlagReference>, Vec<String>> {
        let mut found = Vec::new();
        for id in self.ids() {
            let (_, _, program) = self.slot(id).unwrap();
            let other = edits.get(&id).and_then(|event| event.same_as.as_ref()).map(|name| {
                name.parse::<usize>().ok().filter(|other| *other != id && self.slot(*other).is_some() && format!("{other:04}") == *name)
                    .ok_or_else(|| vec![format!("{}: same_as {name:?} is not another event", file_name(id))])
            }).transpose()?;
            if other.is_some_and(|other| edits.get(&other).is_some_and(|event| event.same_as.is_some())) {
                return Err(vec![format!("{}: same_as repeats another event itself", file_name(id))]);
            }
            let first = self.ids().find(|other| self.slot(*other).is_some_and(|slot| slot.2 == program)).unwrap();
            let source = other.unwrap_or(if edits.get(&id).is_some_and(|event| event.commands.is_some()) { id } else { first });
            let source_program = self.slot(source).unwrap().2;
            let before = decode(&self.program_bytes(program)).map_err(|error| vec![format!("{}: {error}", file_name(id))])?;
            let before: BTreeSet<_> = flag_uses(&before).map(|(_, kind, flag)| (kind.to_string(), flag)).collect();
            let commands = match edits.get(&source).and_then(|event| event.commands.as_ref()) {
                Some(commands) => commands.clone(),
                None => decode(&self.program_bytes(source_program)).map_err(|error| vec![format!("{}: {error}", file_name(source))])?,
            };
            for (command, kind, flag) in flag_uses(&commands) {
                if !before.contains(&(kind.to_string(), flag)) {
                    found.push(FlagReference { event: id, source, command, flag });
                }
            }
        }
        Ok(found)
    }

    /// Compile edited events. `lines` counts the entries of a dialogue table, new ones included.
    pub fn build(&self, edits: &Events, lines: impl Fn(usize) -> usize, extension: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        self.build_with_speakers(edits, lines, extension, "", &BTreeMap::new())
    }

    pub fn build_with_speakers(
        &self, edits: &Events, lines: impl Fn(usize) -> usize, extension: &mut Extension,
        rom: &str, speakers: &BTreeMap<String, u8>,
    ) -> Result<Vec<Segment>, Vec<String>> {
        self.build_with_paged_speakers(edits, lines, extension, rom, speakers, None)
    }

    pub fn build_with_paged_speakers(
        &self, edits: &Events, lines: impl Fn(usize) -> usize, extension: &mut Extension,
        rom: &str, speakers: &BTreeMap<String, u8>,
        paging: Option<(&PagedCharacters, &BTreeMap<String, u16>)>,
    ) -> Result<Vec<Segment>, Vec<String>> {
        let (mut segments, mut errors) = (Vec::new(), Vec::new());
        let mut own = BTreeMap::new();
        let mut follows: BTreeMap<usize, usize> = BTreeMap::new();
        for (&id, event) in edits {
            let before = errors.len();
            let mut report = |error: String| errors.push(format!("{}: {error}", file_name(id)));
            let Some((.., program)) = self.slot(id) else {
                report(format!("no such event; they go up to {:04}", self.archive.keys.len() - 1));
                continue;
            };
            if event.missions.is_some() && event.missions != self.mission_label(id) {
                report("missions is only a label".into());
            }
            let mut bank = usize::from(self.archive.keys[id].text_bank);
            if let Some(name) = event.texts.as_ref().filter(|name| self.texts_name(bank).as_ref() != Some(*name)) {
                match (0..self.texts.len()).rev().find(|bank| self.texts_name(*bank).as_ref() == Some(name)) {
                    Some(new) => {
                        bank = new;
                        segments.push(Segment { offset: KEY_OFFSET + id as u32 * 4 + 2, bytes: vec![new as u8] });
                    }
                    None => report(format!("texts {name:?} is not a table that events can use")),
                }
            }
            match (&event.same_as, &event.commands) {
                (Some(_), Some(_)) => report("use either same_as or commands".into()),
                (Some(name), None) => match name.parse().ok().filter(|other| *other != id && self.slot(*other).is_some() && format!("{other:04}") == *name) {
                    // An original repetition needs no change.
                    Some(other) if edits.contains_key(&other) || self.slot(other).is_some_and(|slot| slot.2 != program) => {
                        follows.insert(id, other);
                    }
                    Some(_) => {}
                    None => report(format!("same_as {name:?} is not another event")),
                },
                (None, Some(commands)) => {
                    match encode_with_speakers(commands, |reference| {
                        speakers.get(reference).copied().map(|slot| (slot, None)).or_else(|| {
                            paging?.1.get(reference).copied().map(|id| (u8::MAX, Some(id)))
                        })
                    }) {
                        Ok((bytes, registered)) => {
                            let table = self.texts[bank];
                            let original = self.program_bytes(program);
                            // Some original events, 0178 and others after it, show lines that the game no longer has.
                            let known: BTreeSet<_> = shown_lines(&original).map(|(_, line)| line).collect();
                            for (command, line) in shown_lines(&bytes).filter(|(_, line)| !known.contains(line)) {
                                let exists = match table {
                                    _ if line >= COMMON_LINES => line - COMMON_LINES < self.texts[COMMON_BANK].map_or(0, &lines),
                                    Some(table) => line < lines(table),
                                    None => line < LINES_OF_MISSION,
                                };
                                if !exists {
                                    report(format!("command {command}: the texts of this event have no line {line}"));
                                }
                            }
                            if bytes != original || !registered.is_empty() {
                                own.insert(id, (bytes, registered));
                            }
                        }
                        Err(found) => found.into_iter().for_each(&mut report),
                    }
                }
                (None, None) => {}
            }
            if errors.len() > before {
                own.remove(&id);
            }
        }
        for (&id, &other) in &follows {
            if follows.contains_key(&other) {
                errors.push(format!("{}: same_as {other:04} repeats another event itself", file_name(id)));
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        // Who repeats an event gets its new commands too, unless it has others.
        let mut places = BTreeMap::new();
        let mut registered_commands = BTreeSet::new();
        let mut logical_commands = BTreeMap::new();
        for id in self.ids() {
            let (bank, slot, program) = self.slot(id).unwrap();
            let other = follows.get(&id).copied();
            let first = self.ids().find(|other| self.slot(*other).is_some_and(|slot| slot.2 == program)).unwrap();
            let commands = |of: usize| edits.get(&of).is_some_and(|event| event.commands.is_some());
            let source = other.unwrap_or(if commands(id) { id } else { first });
            let place = if let Some(program) = own.get(&source) {
                let (bytes, registered) = program;
                let place = match places.get(program) {
                    Some(place) => *place,
                    None => extension.add(&mut segments, bytes.clone()).map_err(|e| vec![e])?,
                };
                places.insert(program.clone(), place);
                for &(offset, logical) in registered {
                    let address = 0x0800_0000 + place + offset;
                    registered_commands.insert(address);
                    if let Some(id) = logical {
                        logical_commands.insert(address, id);
                    }
                }
                place
            } else {
                self.archive.programs[self.slot(source).unwrap().2].source_offset
            };
            if place != self.archive.programs[program].source_offset {
                // The game adds the offsets of the archive, of the bank and of the event.
                segments.push(Segment { offset: slot, bytes: place.wrapping_sub(bank).to_le_bytes().into() });
            }
        }
        let registry = if let Some((table, _)) = paging.filter(|_| !logical_commands.is_empty()) {
            Some(table.build_pointer_registry(&logical_commands, extension, &mut segments).map_err(|error| vec![error])?)
        } else {
            None
        };
        let last_speaker = if registry.is_some() {
            super::metadata14::LAST_AUTHORED_ID
        } else {
            speakers.values().copied().max().unwrap_or(0)
        };
        segments.extend(build_speaker_route(rom, &registered_commands, last_speaker, registry, extension).map_err(|error| vec![error])?);
        Ok(segments)
    }
}

/// Lines that the commands show, each with the number of its command.
fn shown_lines(bytes: &[u8]) -> impl Iterator<Item = (usize, usize)> + '_ {
    starts(bytes).into_iter().enumerate().filter_map(|(index, at)| {
        let line = match fields(bytes[at].into()).next()?.kind {
            Kind::Text => bytes[at + 1],
            Kind::Ask => bytes[at + 1] & 127,
            _ => return None,
        };
        Some((index + 1, line.into()))
    })
}

fn length(opcode: usize) -> usize {
    1 + fields(opcode).map(|field| field.kind.size()).sum::<usize>()
}
/// Where each command starts, in bytes that are known to be whole.
fn starts(bytes: &[u8]) -> Vec<usize> {
    let mut at = 0;
    std::iter::from_fn(|| {
        let start = at;
        at += length((*bytes.get(at)?).into());
        Some(start)
    })
    .collect()
}

fn decode(bytes: &[u8]) -> Result<Vec<Map<String, Value>>, String> {
    let mut commands = Vec::new();
    let mut targets: BTreeSet<usize> = BTreeSet::new();
    let mut at = 0;
    while at < bytes.len() {
        let opcode = usize::from(bytes[at]);
        let size = COMMANDS.get(opcode).map(|_| length(opcode)).filter(|size| at + size <= bytes.len()).ok_or("unknown event command")?;
        let mut place = at + 1;
        let mut command = Map::from_iter([("do".to_string(), COMMANDS[opcode].0.into())]);
        let mut target = None;
        for field in fields(opcode) {
            let low = bytes[place];
            let half = || u16::from_le_bytes([low, bytes[place + 1]]);
            let value: Value = match field.kind {
                _ if field.high.is_some() => (low & ((1 << field.kind.low_bits()) - 1)).into(),
                Kind::Byte | Kind::Text | Kind::Ask => low.into(),
                Kind::SignedByte => (low as i8).into(),
                Kind::Half => half().into(),
                Kind::Place => PLACES.iter().find(|(number, _)| *number == low).map_or(low.into(), |(_, name)| (*name).into()),
                Kind::SignedHalf => (half() as i16).into(),
                Kind::Cell => format!("{},{}", low & 15, low >> 4).into(),
                Kind::Label => {
                    let to = (at + size).checked_add_signed((half() as i16).into()).ok_or("a jump leaves its event")?;
                    targets.insert(to);
                    target = Some((field.name, to));
                    Value::Null
                }
            };
            command.insert(field.name.into(), value);
            if let Some(high) = field.high {
                command.insert(high.into(), (low >> field.kind.low_bits()).into());
            }
            place += field.kind.size();
        }
        commands.push((at, command, target));
        at += size;
    }
    let labels: BTreeMap<usize, String> = targets.into_iter().enumerate().map(|(i, at)| (at, (i + 1).to_string())).collect();
    let mut found = 0;
    let mut result = Vec::new();
    for (at, mut command, target) in commands {
        if let Some(label) = labels.get(&at) {
            found += 1;
            result.push(Map::from_iter([("label".to_string(), label.clone().into())]));
        }
        if let Some((name, to)) = target {
            command.insert(name.into(), labels[&to].clone().into());
        }
        result.push(command);
    }
    if found != labels.len() { Err("a jump leads between two commands".into()) } else { Ok(result) }
}

#[cfg(test)]
fn encode(commands: &[Map<String, Value>]) -> Result<Vec<u8>, Vec<String>> {
    encode_with_speakers(commands, |_| None).map(|(bytes, _)| bytes)
}

fn encode_with_speakers(
    commands: &[Map<String, Value>], resolve: impl Fn(&str) -> Option<(u8, Option<u16>)>,
) -> Result<(Vec<u8>, Vec<(u32, Option<u16>)>), Vec<String>> {
    let mut registered = Vec::new();
    let mut errors = Vec::new();
    let mut bytes = Vec::new();
    let mut labels: BTreeMap<&str, usize> = BTreeMap::new();
    let mut jumps = Vec::new();
    let mut last = None;
    for (index, command) in commands.iter().enumerate() {
        let mut report = |error: String| errors.push(format!("command {}: {error}", command_number(commands, index)));
        if let Some(label) = command.get("label").filter(|_| !command.contains_key("do")) {
            match label.as_str().filter(|label| !label.is_empty()) {
                Some(_) if command.len() > 1 => report("a label stands alone, before its command".into()),
                Some(label) if labels.insert(label, bytes.len()).is_some() => report(format!("there are two labels {label:?}")),
                Some(_) => {}
                None => report("a label is a text, like \"1\"".into()),
            }
            continue;
        }
        let Some(name) = command.get("do").and_then(Value::as_str) else {
            report("it needs \"do\" with the name of the command, or \"label\"".into());
            continue;
        };
        let Some(opcode) = number(name) else {
            report(format!("there is no command {name:?}"));
            continue;
        };
        last = Some(opcode as u8);
        let end = bytes.len() + length(opcode);
        let known: Vec<&str> = field_order(command);
        for unknown in command.keys().filter(|key| !known.contains(&key.as_str())) {
            report(format!("{name} has no {unknown}; it has: {}", known[1..].join(", ")));
        }
        let command_offset = bytes.len() as u32;
        bytes.push(opcode as u8);
        for field in fields(opcode) {
            let place = bytes.len();
            bytes.resize(place + field.kind.size(), 0);
            let Some(value) = command.get(field.name) else {
                report(format!("{name} needs {}", field.name));
                continue;
            };
            if let Some(reference) = speaker_reference(command).filter(|_| field.name == "unit") {
                match resolve(reference) {
                    Some((slot, logical)) => {
                        bytes[place] = slot;
                        registered.push((command_offset, logical));
                    }
                    None => report(format!("speaker {reference:?} needs a selected mod-id:key definition")),
                }
                continue;
            }
            if field.kind == Kind::Label {
                match value.as_str() {
                    Some(label) => jumps.push((index, place, end, label)),
                    None => report(format!("{} is the text of a label, like \"1\"", field.name)),
                }
                continue;
            }
            if field.kind == Kind::Cell {
                let cell = value.as_str().and_then(|text| text.split_once(','));
                let cell = cell.and_then(|(x, y)| Some((x.trim().parse::<u8>().ok()?, y.trim().parse::<u8>().ok()?)));
                match cell.filter(|(x, y)| *x < 16 && *y < 16) {
                    Some((x, y)) => bytes[place] = x | y << 4,
                    None => report(format!("{} is a cell of the map, like \"4,9\"", field.name)),
                }
                continue;
            }
            if let Some(name) = value.as_str().filter(|_| field.kind == Kind::Place) {
                match PLACES.iter().find(|(_, other)| *other == name) {
                    Some((number, _)) => bytes[place] = *number,
                    None => report(format!("{} is one of: {}", field.name, PLACES.map(|(_, name)| name).join(", "))),
                }
                continue;
            }
            let range = match field.kind {
                Kind::Ask => 0..=127,
                Kind::Byte if field.high.is_some() => 0..=15,
                Kind::SignedByte => -128..=127,
                Kind::Half => 0..=65535,
                Kind::SignedHalf => -32768..=32767,
                _ => 0..=255,
            };
            let mut read = |name: &str, value: &Value, range: std::ops::RangeInclusive<i64>| match value.as_i64().filter(|value| range.contains(value)) {
                Some(value) => value as u16,
                None => {
                    report(format!("{name} goes from {} to {}", range.start(), range.end()));
                    0
                }
            };
            let mut value = read(field.name, value, range);
            if let Some(high) = field.high {
                match command.get(high) {
                    Some(other) => {
                        let bits = field.kind.low_bits();
                        value |= read(high, other, 0..=(1 << (8 - bits)) - 1) << bits;
                    }
                    None => report(format!("{name} needs {high}")),
                }
            }
            let size = field.kind.size();
            bytes[place..place + size].copy_from_slice(&value.to_le_bytes()[..size]);
        }
    }
    for (index, place, end, label) in jumps {
        let Some(&to) = labels.get(label) else {
            errors.push(format!("command {}: there is no label {label:?}", command_number(commands, index)));
            continue;
        };
        if let Ok(distance) = i16::try_from(to as i64 - end as i64) {
            bytes[place..place + 2].copy_from_slice(&distance.to_le_bytes());
        }
    }
    // The game keeps the place in the event as a signed number of 16 bits.
    if bytes.len() > 0x7fff {
        errors.push(format!("the commands take {} bytes; an event has room for {}", bytes.len(), 0x7fff));
    }
    if last.is_none_or(|last| !LAST.contains(&last)) || labels.values().any(|at| *at == bytes.len()) {
        let names: Vec<_> = LAST.iter().map(|opcode| COMMANDS[usize::from(*opcode)].0).collect();
        errors.push(format!("the last command must be one of: {}", names.join(", ")));
    }
    if errors.is_empty() { Ok((bytes, registered)) } else { Err(errors) }
}
/// A command's number for who reads the file: labels do not count.
fn command_number(commands: &[Map<String, Value>], index: usize) -> usize {
    1 + commands[..index].iter().filter(|command| command.contains_key("do")).count()
}

#[cfg(test)]
#[path = "event_assets_tests.rs"]
mod tests;
