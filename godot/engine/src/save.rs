//! The save of the Godot version: one readable JSON file for each game, and the import of a cartridge save.
//!
//! What is understood has a name. The whole original record also stays in the file, so a later version can read
//! more of it without a new import, and nothing is lost meanwhile.

use crate::cartridge::{u16_at, u32_at, Kind, Record, PROGRESS_SIZE};
use crate::content::Content;
use crate::text;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

pub const SCHEMA: &str = "ffta-godot-save-1";

const UNITS: (usize, usize, usize) = (0x80, 0x108, 24);
const ITEMS: (usize, usize) = (0x1940, 375);
const LEADER: usize = 0x1f1c;
const GIL: usize = 0x1f64;
const BATTLES: usize = 0x1f6c;
const FLAGS: usize = 0x1f70;
const CLEARED_FLAG: usize = 0x2ff;
const CLAN_NAME: usize = 0x21a0;
const CLAN: usize = 0x21b4;
const BOARD: (usize, usize) = (0x21c8, 64);
const MISSION_ITEMS: (usize, usize) = (0x2b08, 64);
const LAW_CARDS: std::ops::Range<usize> = 0x2e64..0x2e78;
const MONTH: usize = 0x2fba;
const PLAY_TIME: usize = 0x2fbc;

pub const SKILLS: [&str; 8] = ["combat", "magic", "smithing", "craft", "appraise", "gather", "negotiate", "track"];

/// A number of the game data. The name is a label for people and is never read back.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ref {
    pub id: u16,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Save {
    pub schema: String,
    pub imported_from: Source,
    pub clan: Clan,
    pub calendar: Calendar,
    pub play_time: PlayTime,
    pub units: Vec<Unit>,
    pub items: Vec<Stock>,
    pub mission_items: Vec<MissionItem>,
    pub law_cards: Vec<u8>,
    pub missions: Missions,
    /// The cartridge record, base64.
    pub original: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub file: String,
    pub slot: String,
    /// The counter that the game raises at each save.
    pub save_number: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clan {
    pub name: String,
    pub leader: String,
    pub gil: u32,
    pub battles: u16,
    pub level: Level,
    pub skills: BTreeMap<String, Level>,
    pub title: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Level {
    pub level: u8,
    pub points: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Calendar {
    pub month: u8,
    pub day: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayTime {
    pub hours: u16,
    pub minutes: u8,
    pub seconds: u8,
}

/// Where the name of a unit comes from. A player can only name the leader.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NameKind {
    Common,
    Story,
    Player,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    /// Place in the clan, from 0 to 23.
    pub place: usize,
    pub name: String,
    pub name_kind: NameKind,
    pub name_entry: u16,
    /// Entry of `data/characters.json`; 1 is nobody in particular.
    pub character: u8,
    pub job: Ref,
    pub base_job: Ref,
    pub second_job: Ref,
    pub race: String,
    pub level: u8,
    pub experience: u8,
    pub hp: u16,
    pub max_hp: u16,
    pub mp: u16,
    pub max_mp: u16,
    pub attack: u16,
    pub defense: u16,
    pub magic_power: u16,
    pub magic_resistance: u16,
    pub speed: u16,
    pub judge_points: u16,
    /// Away on a mission of its own.
    pub away: bool,
    pub equipment: Vec<Ref>,
    /// Rows of the ability list of the race; 0 is none.
    pub reaction: Ref,
    pub support: Ref,
    pub combo: Ref,
    pub abilities: Vec<Ability>,
    pub defeated: u8,
    pub defeats: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ability {
    pub row: u16,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub mastered: bool,
    pub ap: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stock {
    pub item: Ref,
    /// All those that the clan owns, also the equipped ones.
    pub count: u8,
    pub equipped: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MissionItem {
    /// Entry of `data/mission_items.json`.
    pub item: u8,
    /// Mission that has it reserved; 0 is none.
    pub mission: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Missions {
    pub cleared: Vec<Ref>,
    pub board: Vec<BoardEntry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoardEntry {
    pub mission: Ref,
    /// 0 to 3, as in the original. The meaning of each is not settled.
    pub state: u8,
    /// Days left; none means no limit.
    pub days: Option<u8>,
}

fn named(id: u16, names: &BTreeMap<u16, String>) -> Ref {
    let name = if id == 0 { String::new() } else { names.get(&id).cloned().unwrap_or_default() };
    Ref { id, name }
}

fn unit(place: usize, bytes: &[u8], leader: &str, content: &Content) -> Option<Unit> {
    if bytes[4] == 0 {
        return None;
    }
    let half = |at: usize| u16_at(bytes, at);
    let name_entry = half(0);
    let (name_kind, name) = match bytes[0x106] {
        2 => (NameKind::Player, leader.to_owned()),
        1 => (NameKind::Story, content.story_names.get(&name_entry).cloned().unwrap_or_default()),
        _ => (NameKind::Common, content.common_names.get(&name_entry).cloned().unwrap_or_default()),
    };
    let job = u16::from(bytes[7]);
    let race = content.races.get(&job).cloned().unwrap_or_default();
    let none = BTreeMap::new();
    let rows = content.abilities.get(&race).unwrap_or(&none);
    let length = usize::from(bytes[0x34]).min(0xd0 - 0x40);
    Some(Unit {
        place,
        name,
        name_kind,
        name_entry,
        character: bytes[4],
        job: named(job, &content.jobs),
        base_job: named(u16::from(bytes[5]), &content.jobs),
        second_job: named(u16::from(bytes[8]), &content.jobs),
        level: bytes[9],
        experience: bytes[0x0a],
        hp: half(0x18),
        max_hp: half(0x1a),
        mp: half(0x1c),
        max_mp: half(0x1e),
        attack: half(0x20),
        defense: half(0x22),
        magic_power: half(0x24),
        magic_resistance: half(0x26),
        speed: half(0xd2),
        judge_points: half(0xd6),
        away: half(0x28) & 4 != 0,
        equipment: (0..5).map(|i| named(half(0x2a + 2 * i), &content.items)).filter(|i| i.id != 0).collect(),
        reaction: named(u16::from(bytes[0x3a]), rows),
        support: named(u16::from(bytes[0x3b]), rows),
        combo: named(u16::from(bytes[0x3c]), rows),
        abilities: (1..length)
            .filter(|&row| bytes[0x40 + row] != 0)
            .map(|row| {
                let value = bytes[0x40 + row];
                let Ref { id, name } = named(row as u16, rows);
                Ability { row: id, name, mastered: value & 0x80 != 0, ap: u16::from(value & 0x7f) * 10 }
            })
            .collect(),
        defeated: bytes[0xf1],
        defeats: bytes[0xf2],
        race,
    })
}

/// Godot writes every number of a JSON text as `19.0`. A save has only whole ones.
pub fn whole_numbers(value: &mut Value) {
    match value {
        Value::Array(list) => list.iter_mut().for_each(whole_numbers),
        Value::Object(fields) => fields.values_mut().for_each(whole_numbers),
        Value::Number(number) if number.is_f64() => {
            if let Some(whole) = number.as_f64().filter(|n| n.fract() == 0.0 && n.abs() < 9e15) {
                *value = Value::from(whole as i64);
            }
        }
        _ => {}
    }
}

impl Save {
    /// Converts a record. `file` is only a label, so pass a bare file name and not a path.
    pub fn import(record: &Record, file: &str, content: &Content) -> Self {
        let data = &record.data[..PROGRESS_SIZE];
        let leader = text::decode(&data[LEADER..LEADER + 20]);
        let level = |at: usize| Level { level: data[at], points: data[at + 1] };
        let flag = |id: usize| data[FLAGS + id / 8] >> (id % 8) & 1 != 0;
        let (start, size, count) = UNITS;
        Self {
            schema: SCHEMA.into(),
            imported_from: Source {
                file: file.into(),
                slot: match record.kind {
                    Kind::File1 => "file_1",
                    Kind::File2 => "file_2",
                    Kind::Battle => "battle",
                }
                .into(),
                save_number: record.number,
            },
            units: (0..count)
                .filter_map(|i| unit(i, &data[start + i * size..][..size], &leader, content))
                .collect(),
            clan: Clan {
                name: text::decode(&data[CLAN_NAME..CLAN]),
                leader,
                gil: u32_at(data, GIL),
                battles: u16_at(data, BATTLES),
                level: level(CLAN),
                skills: SKILLS.iter().enumerate().map(|(i, s)| ((*s).into(), level(CLAN + 2 + 2 * i))).collect(),
                title: data[CLAN + 18],
            },
            calendar: Calendar { month: data[MONTH], day: data[MONTH + 1] },
            play_time: PlayTime {
                hours: u16_at(data, PLAY_TIME),
                minutes: data[PLAY_TIME + 2],
                seconds: data[PLAY_TIME + 3],
            },
            items: (0..ITEMS.1)
                .map(|i| &data[ITEMS.0 + 4 * i..][..4])
                .filter(|e| u16_at(e, 0) != 0)
                .map(|e| Stock { item: named(u16_at(e, 0), &content.items), count: e[2], equipped: e[3] })
                .collect(),
            mission_items: (0..MISSION_ITEMS.1)
                .map(|i| &data[MISSION_ITEMS.0 + 4 * i..][..4])
                .filter(|e| e[0] != 0)
                .map(|e| MissionItem { item: e[0], mission: u16_at(e, 2) })
                .collect(),
            law_cards: data[LAW_CARDS].iter().copied().filter(|&c| c != 0).collect(),
            missions: Missions {
                cleared: (1..512).filter(|&m| flag(CLEARED_FLAG + m)).map(|m| named(m as u16, &content.missions)).collect(),
                board: (0..BOARD.1)
                    .map(|i| &data[BOARD.0 + 16 * i..][..16])
                    .filter(|e| u16_at(e, 0) & 0x3ff != 0)
                    .map(|e| BoardEntry {
                        mission: named(u16_at(e, 0) & 0x3ff, &content.missions),
                        state: e[2] >> 2 & 7,
                        days: (e[3] != 0xff).then_some(e[3]),
                    })
                    .collect(),
            },
            original: STANDARD.encode(data),
        }
    }

    pub fn from_json(bytes: &[u8]) -> Result<Self, String> {
        let mut value: Value = serde_json::from_slice(bytes).map_err(|e| format!("Not a save of this version: {e}"))?;
        match value.get("schema").and_then(Value::as_str) {
            Some(SCHEMA) => {}
            Some(other) => {
                return Err(format!("This save has the format \"{other}\" and this version reads \"{SCHEMA}\""));
            }
            None => return Err("Not a save of this version: it names no format".into()),
        }
        whole_numbers(&mut value);
        serde_json::from_value(value).map_err(|e| e.to_string())
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a save is plain data")
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&bytes).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Replaces the file in one step and keeps the previous one beside it, with `.bak` added.
    pub fn store(&self, path: &Path) -> Result<(), String> {
        let beside = |ending: &str| {
            let mut name = path.as_os_str().to_owned();
            name.push(ending);
            std::path::PathBuf::from(name)
        };
        let error = |e: std::io::Error| format!("{}: {e}", path.display());
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(error)?;
        }
        let new = beside(".new");
        let mut file = fs::File::create(&new).map_err(error)?;
        file.write_all(self.to_json().as_bytes()).and_then(|()| file.sync_all()).map_err(error)?;
        drop(file);
        if path.exists() {
            fs::copy(path, beside(".bak")).map_err(error)?;
        }
        fs::rename(&new, path).map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cartridge;

    fn content() -> Content {
        let names = |entries: &[(u16, &str)]| entries.iter().map(|&(k, v)| (k, v.to_owned())).collect();
        Content {
            jobs: names(&[(2, "Squire")]),
            items: names(&[(5, "Test Blade")]),
            common_names: names(&[(3, "Common")]),
            story_names: names(&[(3, "Story")]),
            races: names(&[(2, "human")]),
            abilities: [("human".to_owned(), names(&[(1, "Wave"), (2, "Guard")]))].into(),
            ..Default::default()
        }
    }

    fn record() -> Record {
        let mut data = vec![0; PROGRESS_SIZE];
        data[LEADER..LEADER + 6].copy_from_slice(&[0x80, 0xb0, 0x80, 0xcb, 0, 0]);
        data[CLAN_NAME..CLAN_NAME + 2].copy_from_slice(&[0x80, 0xb1]);
        data[GIL..GIL + 4].copy_from_slice(&5000u32.to_le_bytes());
        data[CLAN..CLAN + 4].copy_from_slice(&[4, 40, 7, 9]);
        data[CLAN + 16..CLAN + 19].copy_from_slice(&[42, 1, 5]);
        data[MONTH..MONTH + 6].copy_from_slice(&[2, 9, 0xe7, 3, 59, 58]);
        data[ITEMS.0..ITEMS.0 + 4].copy_from_slice(&[5, 0, 3, 1]);
        let flag = CLEARED_FLAG + 30;
        data[FLAGS + flag / 8] |= 1 << (flag % 8);
        data[BOARD.0..BOARD.0 + 4].copy_from_slice(&[0x80, 0x01 | 0x40, 2 << 2, 0xff]);
        for (i, kind) in [2u8, 1, 0].into_iter().enumerate() {
            let unit = &mut data[UNITS.0 + i * UNITS.1..][..UNITS.1];
            unit[0] = 3;
            unit[4..10].copy_from_slice(&[1, 2, 1, 2, 0, 12]);
            unit[0x1a] = 50;
            unit[0x2a] = 5;
            unit[0x34] = 3;
            unit[0x3a] = 2;
            unit[0x40 + 1] = 0x8a;
            unit[0x40 + 2] = 0x05;
            unit[0x106] = kind;
        }
        data[UNITS.0 + 0x28] = 4;
        let mut save = vec![0xff; cartridge::SAVE_SIZE];
        cartridge::tests::write(&mut save, 1, 12, [0, 1, 2, 3], &data);
        cartridge::read(&save).unwrap().remove(0)
    }

    #[test]
    fn a_cartridge_save_becomes_readable() {
        let save = Save::import(&record(), "x.sav", &content());
        assert_eq!((save.clan.name.as_str(), save.clan.leader.as_str(), save.clan.gil), ("B", "Ab", 5000));
        assert_eq!((save.clan.level.level, save.clan.skills["combat"].points, save.clan.skills["track"].level), (4, 9, 42));
        assert_eq!(save.clan.title, 5);
        assert_eq!((save.calendar.month, save.calendar.day, save.play_time.hours), (2, 9, 999));
        let units: Vec<_> = save.units.iter().map(|u| (u.name.as_str(), u.name_kind, u.away)).collect();
        assert_eq!(units, [("Ab", NameKind::Player, true), ("Story", NameKind::Story, false), ("Common", NameKind::Common, false)]);
        let first = &save.units[0];
        assert_eq!((first.job.name.as_str(), first.race.as_str(), first.level, first.max_hp), ("Squire", "human", 12, 50));
        assert_eq!((first.equipment[0].name.as_str(), first.reaction.name.as_str()), ("Test Blade", "Guard"));
        let abilities: Vec<_> = first.abilities.iter().map(|a| (a.name.as_str(), a.mastered, a.ap)).collect();
        assert_eq!(abilities, [("Wave", true, 100), ("Guard", false, 50)]);
        assert_eq!((save.items[0].count, save.items[0].equipped), (3, 1));
        assert_eq!(save.missions.cleared[0].id, 30);
        assert_eq!((save.missions.board[0].mission.id, save.missions.board[0].state, save.missions.board[0].days), (0x180, 2, None));
    }

    #[test]
    fn nothing_of_the_original_is_lost() {
        let record = record();
        let save = Save::import(&record, "x.sav", &Content::default());
        assert_eq!(STANDARD.decode(&save.original).unwrap(), record.data);
        assert_eq!(Save::from_json(save.to_json().as_bytes()).unwrap(), save);
    }

    #[test]
    fn storing_keeps_the_previous_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("saves/one.json");
        let mut save = Save::import(&record(), "x.sav", &content());
        save.store(&path).unwrap();
        save.clan.gil = 1;
        save.store(&path).unwrap();
        assert_eq!(Save::load(&path).unwrap().clan.gil, 1);
        assert_eq!(Save::load(&folder.path().join("saves/one.json.bak")).unwrap().clan.gil, 5000);
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 2);
    }

    #[test]
    fn other_formats_are_named_in_the_error() {
        assert!(Save::from_json(b"{\"schema\":\"ffta-godot-save-9\"}").unwrap_err().contains("save-9"));
        assert!(Save::from_json(b"hello").is_err());
        assert!(Save::from_json(b"{}").is_err());
    }

    #[test]
    fn numbers_written_by_godot_are_accepted() {
        let save = Save::import(&record(), "x.sav", &content());
        let text = save.to_json().replace("\"gil\": 5000", "\"gil\": 5000.0").replace("\"day\": 9", "\"day\": 9.0");
        assert!(text.contains("5000.0"));
        assert_eq!(Save::from_json(text.as_bytes()).unwrap(), save);
        assert!(Save::from_json(text.replace("5000.0", "5000.5").as_bytes()).is_err());
    }
}
