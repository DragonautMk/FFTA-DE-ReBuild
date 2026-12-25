use super::*;
use super::super::script_archive::{Bank, EventKey, Instruction, Program, Slot, Target, ARCHIVE_OFFSET};
use super::super::{script_archive, script_text};
use serde_json::json;

const FIRST: u32 = ARCHIVE_OFFSET + 64;

/// Events 1 and 2 have the same commands, event 3 others. Key 0 leads nowhere.
fn archive() -> ScriptArchive {
    let program = |ordinal, source_offset, commands: &[&[u8]]| {
        let mut at = source_offset;
        let instructions = commands.iter().map(|bytes| {
            at += bytes.len() as u32;
            Instruction { source_offset: at - bytes.len() as u32, command: bytes[0], parameters: bytes[1..].to_vec(), effect_selector: None }
        });
        Program { ordinal, source_offset, instructions: instructions.collect() }
    };
    let key = |id, script_bank, script_index| EventKey { id, script_bank, script_index, text_bank: 1, byte3_raw: 0 };
    let slot = |index, ordinal| Slot { index, target: Target::Program { ordinal } };
    ScriptArchive {
        archive_offset: ARCHIVE_OFFSET,
        key_offset: KEY_OFFSET,
        keys: vec![key(0, 0, 0), key(1, 1, 0), key(2, 1, 1), key(3, 1, 2)],
        banks: vec![Bank { ordinal: 1, source_offset: ARCHIVE_OFFSET + 4, slots: vec![slot(0, 0), slot(1, 0), slot(2, 1)] }],
        programs: vec![
            program(0, FIRST, &[&[0x15, 30], &[0x0f, 3, 2, 0xa4], &[0x65, 0x4d, 2, 0xf5, 0xff], &[0x41, 2, 0x12, 0], &[0x17, 5]]),
            program(1, FIRST + 40, &[&[0x02]]),
        ],
        padding: vec![],
    }
}
fn sources(archive: &ScriptArchive) -> EventSources<'_> {
    let texts = (0..62).map(|bank| (bank != 61).then_some(bank)).chain([Some(50)]).collect();
    EventSources { archive, texts, missions: BTreeMap::from([(1, vec!["Herb Picking".into()])]) }
}
fn event(value: Value) -> Event {
    serde_json::from_value(value).unwrap()
}
fn build(edits: Events) -> Result<Vec<Segment>, Vec<String>> {
    sources(&archive()).build(&edits, |_| 10, &mut Extension::default())
}
fn one(id: usize, value: Value) -> Result<Vec<Segment>, Vec<String>> {
    build(Events::from([(id, event(value))]))
}

#[test]
fn every_command_has_its_own_name_and_fields() {
    let names: BTreeSet<_> = COMMANDS.iter().map(|(name, _)| name).collect();
    assert_eq!(names.len(), COMMANDS.len());
    for opcode in 0..COMMANDS.len() {
        let names: Vec<_> = fields(opcode).flat_map(|field| [Some(field.name), field.high]).flatten().collect();
        assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), names.len(), "{}", COMMANDS[opcode].0);
        // The check of lines looks at the first field alone.
        assert!(fields(opcode).skip(1).all(|field| !matches!(field.kind, Kind::Text | Kind::Ask)));
    }
}

/// Names and fields are part of the format: a mod made today must keep its meaning.
#[test]
fn the_frozen_mod_compiles_to_the_same_commands() {
    let text = include_str!("../../../recomp/fixtures/assets/ffta-events-1/data/events/0001.json");
    let file: Value = serde_json::from_str(text).unwrap();
    let bytes = encode(&event(file["event"].clone()).commands.unwrap()).unwrap();
    let opcodes: Vec<_> = starts(&bytes).into_iter().map(|at| bytes[at]).collect();
    assert_eq!(opcodes, (0..115).filter(|opcode| *opcode != 2).chain([2]).collect::<Vec<_>>());
    let place = starts(&bytes)[0x1e];
    assert_eq!(bytes[place..place + 6], [0x1f, 1, 0x94, 1, 0x11, 1]);
}

#[test]
fn events_read_as_named_commands_with_labels() {
    let archive = archive();
    let sources = sources(&archive);
    assert_eq!(sources.ids().collect::<Vec<_>>(), [1, 2, 3]);
    let first = sources.export(1).unwrap();
    let expected = event(json!({
        "missions": "Herb Picking",
        "texts": "dialogue/bank_01",
        "commands": [
            {"label": "1"},
            {"do": "wait", "time": 30},
            {"do": "say", "text": 3, "unit": 2, "place": "auto"},
            {"do": "if_flag", "flag": 589, "label": "1"},
            {"do": "walk", "unit": 2, "path": 2, "pace": 1, "value": 0},
            {"do": "leave", "how": 5}
        ]
    }));
    assert_eq!(first, expected);
    assert_eq!(field_order(&first.commands.unwrap()[4]), ["do", "unit", "path", "pace", "value"]);
    let second = sources.export(2).unwrap();
    assert_eq!((second.same_as.as_deref(), second.commands), (Some("0001"), None));
    let all: Events = sources.ids().map(|id| (id, sources.export(id).unwrap())).collect();
    assert_eq!(build(all), Ok(vec![]));
}

#[test]
fn mod_flag_uses_follow_shared_commands_and_explicit_repeats() {
    let archive = archive();
    let sources = sources(&archive);
    assert!(sources.flag_references(&Events::new()).unwrap().is_empty());
    let edits = Events::from([
        (1, event(json!({"commands":[{"do":"if_flag","flag":589,"label":"out"},{"do":"set_flag","flag":589,"value":1},{"do":"set_flag","flag":1291,"value":1},{"label":"out"},{"do":"end"}]}))),
        (3, event(json!({"same_as":"0001"}))),
    ]);
    let references = sources.flag_references(&edits).unwrap();
    let flags = |event| references.iter().filter(|reference| reference.event == event).map(|reference| reference.flag).collect::<Vec<_>>();
    // The existing read is historical, while a new write of the same flag is not.
    assert_eq!(flags(1), [589, 1291]);
    assert_eq!(flags(2), [589, 1291]); // shared original program follows event 1
    assert_eq!(flags(3), [589, 589, 1291]); // a different event repeats it
    assert!(references.iter().all(|reference| reference.source == 1));
}

#[test]
fn a_changed_event_moves_and_its_repetitions_follow() {
    let commands = json!([{"do": "ask", "text": 4, "kind": 1}, {"do": "jump", "label": "out"}, {"do": "wait", "time": 1}, {"label": "out"}, {"do": "end"}]);
    let place = |id: u32, to: u32| Segment { offset: ARCHIVE_OFFSET + 4 + (id - 1) * 4, bytes: (to - ARCHIVE_OFFSET - 4).to_le_bytes().into() };
    let segments = one(1, json!({"commands": commands})).unwrap();
    assert_eq!(segments[0], Segment { offset: 0x100_0000, bytes: vec![0x12, 0x84, 0x19, 2, 0, 0x15, 1, 2] });
    assert_eq!(segments[1..], [place(1, 0x100_0000), place(2, 0x100_0000)]);
    // The repetition alone, or an event that now repeats another one.
    assert_eq!(one(2, json!({"commands": commands})).unwrap()[1..], [place(2, 0x100_0000)]);
    assert_eq!(one(3, json!({"same_as": "0001"})).unwrap(), [place(3, FIRST)]);
    let both = Events::from([(1, event(json!({"commands": commands}))), (3, event(json!({"same_as": "0001"})))]);
    assert_eq!(build(both).unwrap()[1..], [place(1, 0x100_0000), place(2, 0x100_0000), place(3, 0x100_0000)]);
    let texts = one(3, json!({"texts": "mission_lines"})).unwrap();
    assert_eq!(texts, [Segment { offset: KEY_OFFSET + 14, bytes: vec![61] }]);
}

#[test]
fn references_follow_selected_banks_shared_commands_and_common_lines() {
    let archive = archive();
    let sources = sources(&archive);
    assert!(sources.dialogue_references(&Events::new()).unwrap().is_empty());
    let edits = Events::from([
        (1, event(json!({"commands": [
            {"do":"show_text", "text":11},
            {"do":"ask", "text":5, "kind":0},
            {"do":"show_text", "text":249}, {"do":"end"}
        ]}))),
        (3, event(json!({"texts":"mission_lines", "same_as":"0001"}))),
    ]);
    let found = sources.dialogue_references(&edits).unwrap();
    let triples: Vec<_> = found.iter().map(|r| (r.event, r.source, r.bank, r.line)).collect();
    assert_eq!(triples, [
        (1, 1, 1, 11), (1, 1, 1, 5), (1, 1, 50, 9),
        (2, 1, 1, 11), (2, 1, 1, 5), (2, 1, 50, 9),
        (3, 1, 50, 9),
    ]);
    let bank_change = Events::from([(1, event(json!({"texts":"dialogue/bank_02"})))]);
    let found = sources.dialogue_references(&bank_change).unwrap();
    assert_eq!(found.iter().map(|r| (r.event, r.bank, r.line)).collect::<Vec<_>>(), [(1, 2, 3)]);
}

#[test]
fn mistakes_name_the_event_and_the_command() {
    let errors = |commands: Value| one(1, json!({"commands": commands})).unwrap_err().join("\n");
    let end = json!({"do": "end"});
    for (command, problem) in [
        (json!({"do": "dance"}), "command 1: there is no command \"dance\""),
        (json!({"do": "wait"}), "wait needs time"),
        (json!({"do": "wait", "time": 256}), "time goes from 0 to 255"),
        (json!({"do": "wait", "time": 1, "unit": 2}), "wait has no unit; it has: time"),
        (json!({"do": "jump", "label": "x"}), "there is no label \"x\""),
        (json!({"do": "place_unit", "unit": 1, "cell": "16,1", "facing": 0, "side": 0, "mode": 2, "job": 0}), "cell is a cell of the map"),
        (json!({"do": "walk", "unit": 1, "path": 16, "pace": 0, "value": 0}), "path goes from 0 to 15"),
        (json!({"do": "ask", "text": 4, "kind": 2}), "kind goes from 0 to 1"),
        (json!({"do": "show_text", "text": 10}), "command 1: the texts of this event have no line 10"),
        (json!({"do": "say", "text": 1, "unit": 1, "place": "left"}), "place is one of: top_left, top_right, bottom_left, bottom_right, auto"),
        (json!({"unit": 1}), "it needs \"do\""),
    ] {
        let found = errors(json!([command, end]));
        assert!(found.starts_with("data/events/0001.json: ") && found.contains(problem), "{found}");
    }
    assert!(errors(json!([{"do": "wait", "time": 1}])).contains("the last command must be one of: end, leave, change_state, jump"));
    assert!(errors(json!([end, {"label": "1"}])).contains("the last command"));
    assert!(errors(json!([{"label": "1"}, {"label": "1"}, end])).contains("two labels"));
    assert!(one(0, json!({})).unwrap_err()[0].contains("no such event"));
    assert!(one(1, json!({"missions": "Other"})).unwrap_err()[0].contains("only a label"));
    assert!(one(1, json!({"same_as": "0001"})).unwrap_err()[0].contains("not another event"));
    assert!(one(1, json!({"texts": "dialogue/bank_70"})).unwrap_err()[0].contains("not a table"));
}

#[test]
#[ignore = "requires FFTA_STATE_TEST_ROM"]
fn original_events_round_trip() {
    let rom = std::fs::read(std::env::var("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
    let archive = script_archive::Catalog::from_rom(&rom).unwrap().decoded;
    let script = script_text::Catalog::from_rom(&rom).unwrap().decoded;
    let commands = super::super::script_commands::Catalog::from_rom(&rom).unwrap().decoded.commands;
    assert!(commands.iter().enumerate().all(|(opcode, command)| usize::from(command.advance) == length(opcode)));
    let sources = EventSources::new(&archive, &script, BTreeMap::new()).unwrap();
    let events: Events = sources.ids().map(|id| (id, sources.export(id).unwrap())).collect();
    let lines = |table: usize| script.languages[0].banks[table].programs.len();
    assert_eq!(sources.build(&events, lines, &mut Extension::default()), Ok(vec![]));
    assert_eq!((events.len(), events.values().filter(|event| event.same_as.is_some()).count()), (226, 19));
}
