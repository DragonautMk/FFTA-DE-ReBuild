//! Editable battles: the units that the game places in each one, and compilation of edits
//! into asset-pack segments. Format and rules: docs/asset_pack.md.
use super::ability_assets::{AbilityLists, Names, REACTION as REACTION_KIND, SUPPORT as SUPPORT_KIND};
use super::encounter_coordinates::EncounterCoordinates;
use super::encounter_headers::{self, EncounterHeaders, HEADER_BYTES, HEADER_COUNT};
use super::encounter_unit_templates::{EncounterUnitTemplates, RECORD_BYTES, SOURCE};
use super::record_assets::{bits, byte, changed_runs, flag, Edit, Field, Fields, Kind::*, Value, LAST_JOB};
use super::map_assets::Ground;
use super::metadata14;
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "ffta-battles-1";
/// New items can have numbers up to this one; the build checks that they exist.
const LAST_EQUIPMENT: u32 = 999;

/// Directions on the screen. `x` grows down to the right and `y` down to the left.
const DIRECTIONS: &[&str] = &["down_left", "up_left", "up_right", "down_right"];
/// The four units of battle 29.
const JUDGES: &[&str] = &["none", "judge_1", "judge_2", "judgemaster", "leslaie"];
/// The clans met on the world map fight where they stand, not on this map.
const ANYWHERE: usize = 147;

/// Room for units that are not the player's.
const MOST_UNITS: usize = 12;
const UNITS_LINK: usize = 0x04;
const MAP: usize = 0x02;
pub(super) const MAX_PLAYERS: Field = byte("player_units", 0x20, UpTo(8));
pub(super) const PLAYER_FACING: Field = byte("player_facing", 0x08, Names(DIRECTIONS));
pub(super) const JUDGE: Field = byte("judge", 0x21, Names(JUDGES));
pub(super) const MUSIC: Field = byte("music", 0x26, UpTo(255));
/// Read at 08013EF8, which writes the goal of the battle with entries 15 to 18 of `archives/archive_12`,
/// and by event command 6d. Only Snowball Fight has 5, which shows the words of `defeat_all`.
const OBJECTIVES: &[(u32, &str)] = &[(0, "defeat_leader"), (1, "defeat_all"), (2, "survive"), (3, "destroy_targets"), (5, "snowball")];
pub(super) const OBJECTIVE: Field = byte("objective", 0x22, Named(OBJECTIVES));
/// A list of places.
struct List {
    name: &'static str,
    slot: usize,
    /// Places in the header of its link and of its length.
    link: usize,
    count: Option<usize>,
    /// The game remembers the random places taken in 16 bits.
    allowed: std::ops::RangeInclusive<usize>,
    example: &'static str,
}
const PLAYER_PLACES: List =
    List { name: "player_places", slot: 0, link: 0x10, count: Some(0x0c), allowed: 1..=16, example: "1 to 16 places such as \"3,12 4,12\"" };
const CLAN_PLACES: List =
    List { name: "clan_places", slot: 1, link: 0x14, count: Some(0x0d), allowed: 10..=16, example: "10 to 16 places such as \"3,12 4,12\"" };
const JUDGE_PLACE: List =
    List { name: "judge_place", slot: 3, link: 0x1c, count: None, allowed: 1..=1, example: "one place such as \"3,12\"" };

pub(super) const FIELDS: &[Field] = &[
    byte("character", 0x00, UpTo(94)),
    byte("job", 0x01, UpTo(LAST_JOB)),
    byte("second_job", 0x02, UpTo(LAST_JOB)),
    byte("level", 0x03, UpTo(99)),
    byte("level_variance", 0x04, UpTo(50)),
    byte("x", X, UpTo(15)),
    byte("y", Y, UpTo(15)),
    byte("facing", 0x07, Names(DIRECTIONS)),
    bits("item_1", 0x08, 0, 16, UpTo(LAST_EQUIPMENT)),
    bits("item_2", 0x0a, 0, 16, UpTo(LAST_EQUIPMENT)),
    bits("item_3", 0x0c, 0, 16, UpTo(LAST_EQUIPMENT)),
    bits("item_4", 0x0e, 0, 16, UpTo(LAST_EQUIPMENT)),
    bits("item_5", 0x10, 0, 16, UpTo(LAST_EQUIPMENT)),
    // The game keeps one byte of it.
    byte("hidden_weapon", 0x12, Number(1)),
    flag("enemy", 0x2b, 7),
    flag("leader", 0x2b, 6),
    flag("guest", 0x2b, 5),
    byte("name_entry", 0x2c, UpTo(106)),
    byte("title_entry", 0x2d, Number(1)),
];
const X: usize = 0x05;
const Y: usize = 0x06;
/// An ordinary enemy without equipment or abilities, as strong as the clan.
const NEW_UNIT: [u8; RECORD_BYTES] = {
    let mut record = [0; RECORD_BYTES];
    (record[0], record[0x2b]) = (1, 0x80);
    record
};
const GUEST_ROM: u32 = 0x0800_0000;
const REACTION: usize = 0x28;
const SUPPORT: usize = 0x29;
const LEARNED: std::ops::Range<usize> = 0x14..0x28;

/// One battle. Units keep their place, counted from 1.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Battle<Unit> {
    /// Label: the missions that lead here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missions: Option<String>,
    /// Number in `data/maps.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<usize>,
    /// How many units the player can bring.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_units: Option<u8>,
    /// Cells where they start, as `x,y`, filled in this order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_places: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_facing: Option<String>,
    /// Cells where the clans met here appear, in random order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clan_places: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judge: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judge_place: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<u8>,
    /// The goal shown at the start of the battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    #[serde(default = "BTreeMap::new")]
    pub units: BTreeMap<String, Unit>,
}
/// Battle number to its changes.
pub type BattleEdits = BTreeMap<usize, Battle<Edit>>;

type Place = (u8, u8);
/// What a battle has beside its units.
struct Scene {
    header: [u8; HEADER_BYTES],
    player_places: Vec<Place>,
    clan_places: Vec<Place>,
    judge_place: Vec<Place>,
}

pub struct Battles {
    records: Vec<u8>,
    /// From battle 1.
    scenes: Vec<Scene>,
    /// First record and number of units of each battle, from battle 1.
    places: Vec<(usize, usize)>,
    people: Vec<u8>,
    missions: Vec<String>,
}

impl Battles {
    /// `people` starts at character 0. `missions` holds one label for each battle, from 0.
    pub fn new(
        units: &EncounterUnitTemplates,
        headers: &EncounterHeaders,
        coordinates: &EncounterCoordinates,
        people: Vec<u8>,
        missions: Vec<String>,
    ) -> Result<Self, String> {
        let mut places = Vec::new();
        for header in &headers.headers {
            let start = header.unit_templates_pointer.wrapping_sub(GUEST_ROM + SOURCE) as usize / RECORD_BYTES;
            places.push((start, header.unit_count.into()));
            if start + usize::from(header.unit_count) > units.records.len() {
                return Err(format!("battle {} has units outside the table", header.index));
            }
        }
        let scene = |header: &encounter_headers::Header| {
            let places = |kind: List| {
                let lists = coordinates.lists.iter().filter(|list| (list.header_index, usize::from(list.slot)) == (header.index, kind.slot));
                lists.flat_map(|list| &list.points).map(|point| (point.x, point.y)).collect()
            };
            Scene {
                header: header.source_bytes(),
                player_places: places(PLAYER_PLACES),
                clan_places: places(CLAN_PLACES),
                judge_place: places(JUDGE_PLACE),
            }
        };
        Ok(Self {
            scenes: headers.headers.iter().map(scene).collect(),
            records: units.records.iter().flat_map(|r| r.source_bytes()).collect(),
            places,
            people,
            missions,
        })
    }

    /// For each map, the numbers of the battles on it.
    pub fn by_map(&self, maps: usize) -> Vec<String> {
        let mut labels = vec![Vec::new(); maps];
        for (i, scene) in self.scenes.iter().enumerate() {
            if let Some(label) = labels.get_mut(usize::from(scene.header[MAP]).wrapping_sub(1)) {
                label.push(format!("{:04}", i + 1));
            }
        }
        labels.into_iter().map(|label| label.join(", ")).collect()
    }

    /// Records of a battle, which counts from 1.
    fn units(&self, battle: usize) -> Option<std::ops::Range<usize>> {
        let (start, count) = *self.places.get(battle.checked_sub(1)?)?;
        Some(start..start + count)
    }
    /// Number of original units, with battle numbers counted from 1.
    pub fn unit_count(&self, battle: usize) -> Option<usize> {
        self.units(battle).map(|units| units.len())
    }
    /// The original job selector for a one-based battle unit.
    pub fn unit_job(&self, battle: usize, unit: usize) -> Option<u8> {
        let units = self.units(battle)?;
        let offset = unit.checked_sub(1)?;
        (offset < units.len()).then(|| self.record(units.start + offset)[1])
    }

    fn record(&self, at: usize) -> &[u8] {
        &self.records[at * RECORD_BYTES..(at + 1) * RECORD_BYTES]
    }
    /// A character keeps the race of their own base job.
    fn race(&self, lists: &AbilityLists, record: &[u8]) -> u8 {
        lists.race(match record[0] {
            0 | 1 => record[1],
            id => self.people[usize::from(id) * metadata14::RECORD_BYTES + 1],
        })
    }
    fn learned(&self, lists: &AbilityLists, record: &[u8]) -> Result<Vec<String>, String> {
        let bits = &record[LEARNED];
        let race = self.race(lists, record);
        (0..bits.len() * 8)
            .filter(|i| bits[i / 8] >> (i % 8) & 1 != 0)
            .map(|i| lists.label(race, record[1], i + 1, None))
            .collect()
    }
    fn chosen(&self, lists: &AbilityLists, record: &[u8], at: usize, kind: u8) -> Result<String, String> {
        match record[at] {
            0 => Ok("none".into()),
            row => lists.label(self.race(lists, record), record[1], row.into(), Some(kind)),
        }
    }

    pub fn export(&self, lists: &AbilityLists) -> Result<BTreeMap<String, Battle<Fields>>, String> {
        let battle = |id: usize| {
            let units = self.units(id).ok_or("no such battle")?.enumerate().map(|(i, at)| {
                let record = self.record(at);
                let mut unit = vec![("name", Value::Text(unit_name(lists, record)))];
                for field in FIELDS {
                    unit.push((field.name, field.read(record)?));
                }
                unit.push(("reaction", Value::Text(self.chosen(lists, record, REACTION, REACTION_KIND)?)));
                unit.push(("support", Value::Text(self.chosen(lists, record, SUPPORT, SUPPORT_KIND)?)));
                unit.push(("abilities", Value::List(self.learned(lists, record)?)));
                Ok((format!("{:02}", i + 1), Fields(unit)))
            });
            let units = units.collect::<Result<_, String>>()?;
            let missions = self.missions.get(id).filter(|label| !label.is_empty()).cloned();
            let Scene { header, player_places, clan_places, judge_place } = &self.scenes[id - 1];
            let text = |field: Field| match field.read(header)? {
                Value::Text(text) => Ok::<_, String>(Some(text)),
                _ => Ok(None),
            };
            let list = |places: &[Place]| (!places.is_empty()).then(|| write_places(places));
            Ok(Battle {
                missions,
                map: Some(usize::from(header[MAP]) - 1),
                player_units: Some(header[0x20]),
                player_places: list(player_places),
                player_facing: text(PLAYER_FACING)?,
                clan_places: list(clan_places),
                judge: text(JUDGE)?,
                judge_place: list(judge_place),
                music: Some(header[0x26]),
                objective: text(OBJECTIVE)?,
                units,
            })
        };
        (1..=HEADER_COUNT)
            .map(|id| Ok((format!("{id:04}"), battle(id).map_err(|e: String| format!("{id:04}: {e}"))?)))
            .collect()
    }

    /// Names mean the abilities of the edited lists, or the original ones in the same place.
    /// Places are checked on the edited `ground`.
    pub fn build(
        &self,
        names: &Names,
        ground: &Ground,
        edits: &BattleEdits,
        characters: &BTreeMap<String, AddedCharacter>,
        out: &mut Extension,
    ) -> Result<Vec<Segment>, Vec<String>> {
        self.build_with_paged_characters(names, ground, edits, characters, &BTreeMap::new(), out)
            .map(|built| built.segments)
    }

    /// Compile descriptors and record the logical character at each relocated
    /// descriptor address that needs a runtime binding.
    pub fn build_with_paged_characters(
        &self,
        names: &Names,
        ground: &Ground,
        edits: &BattleEdits,
        characters: &BTreeMap<String, AddedCharacter>,
        paged: &BTreeMap<String, PagedOpponent>,
        out: &mut Extension,
    ) -> Result<CompiledBattles, Vec<String>> {
        let mut segments = Vec::new();
        let mut descriptors = BTreeMap::new();
        let mut errors = Vec::new();
        for (&id, battle) in edits {
            let place = format!("data/battles.json battle {id:04}");
            let Some(units) = self.units(id) else {
                errors.push(format!("{place}: the game has no such battle"));
                continue;
            };
            if battle.missions.as_ref().is_some_and(|label| Some(label) != self.missions.get(id)) {
                errors.push(format!("{place}: missions is only a label; `scene` in data/missions.json and `battle` in data/scenes.json choose the battle"));
            }
            let (map, mut header) = match self.build_scene(id, battle, ground, &mut segments, out) {
                Ok(scene) => scene,
                Err(problems) => {
                    errors.extend(problems.into_iter().map(|e| format!("{place}: {e}")));
                    continue;
                }
            };
            let moved = map != usize::from(self.scenes[id - 1].header[MAP]) - 1;
            for (i, at) in units.clone().enumerate().filter(|(i, _)| moved && !battle.units.contains_key(&format!("{:02}", i + 1))) {
                let stands = (self.record(at)[X], self.record(at)[Y]);
                if !holds(ground, map, stands) {
                    errors.push(format!("{place} unit {:02}: {}", i + 1, no_room(map, stands)));
                }
            }
            let mut added = BTreeMap::new();
            let mut in_place = Vec::new();
            let mut logical = BTreeMap::new();
            for (key, unit) in &battle.units {
                let place = format!("{place} unit {key}");
                let number = key.parse::<usize>().ok().filter(|n| format!("{n:02}") == *key && (1..=MOST_UNITS.max(units.len())).contains(n));
                let Some(number) = number else {
                    errors.push(format!("{place}: this battle has units 01 to {:02}; new ones can go to {MOST_UNITS}", units.len()));
                    continue;
                };
                let new = number > units.len();
                let original = if new { &NEW_UNIT[..] } else { self.record(units.start + number - 1) };
                if let Some(missing) = ["job", "x", "y"].iter().find(|field| new && !unit.contains_key(**field)) {
                    errors.push(format!("{place}: a new unit needs {missing}"));
                    continue;
                }
                let reference = match unit.get("character") {
                    Some(Value::Text(reference)) => Some(reference),
                    _ => None,
                };
                let paged = reference.and_then(|reference| paged.get(reference));
                let placeholder = paged.map(|person| AddedCharacter { id: 1, base_job: person.base_job, job: person.job });
                let character = placeholder.as_ref().or_else(|| reference.and_then(|reference| characters.get(reference)));
                match self.edit(names, original, unit, character) {
                    Ok(record) if (moved || new || record[X..=Y] != original[X..=Y]) && !holds(ground, map, (record[X], record[Y])) => {
                        errors.push(format!("{place}: {}", no_room(map, (record[X], record[Y]))));
                    }
                    Ok(record) => {
                        if new {
                            added.insert(number, record);
                        } else {
                            let at = SOURCE + ((units.start + number - 1) * RECORD_BYTES) as u32;
                            in_place.extend(changed_runs(at, original, &record));
                        }
                        if let Some(person) = paged {
                            logical.insert(number, person.logical_id);
                        }
                    }
                    Err(problems) => errors.extend(problems.into_iter().map(|e| format!("{place}: {e}"))),
                }
            }
            let paged_list = !logical.is_empty();
            if !paged_list {
                segments.append(&mut in_place);
            }
            if !added.is_empty() || paged_list {
                let all = units.len() + added.len();
                if !added.keys().copied().eq(units.len() + 1..=all) {
                    errors.push(format!("{place}: new units must follow the others without gaps, from {:02}", units.len() + 1));
                    continue;
                }
                // The whole list moves, so it takes the changes made in place with it.
                let start = SOURCE + (units.start * RECORD_BYTES) as u32;
                let mut records = self.records[units.start * RECORD_BYTES..units.end * RECORD_BYTES].to_vec();
                let changes = if paged_list { &in_place } else { &segments };
                for segment in changes {
                    let at = segment.offset.wrapping_sub(start) as usize;
                    if let Some(part) = records.get_mut(at..at.saturating_add(segment.bytes.len())) {
                        part.copy_from_slice(&segment.bytes);
                    }
                }
                records.extend(added.into_values().flatten());
                match out.add(&mut segments, records) {
                    Ok(moved) => {
                        let pointer = GUEST_ROM + moved;
                        header[UNITS_LINK..UNITS_LINK + 4].copy_from_slice(&pointer.to_le_bytes());
                        descriptors.extend(logical.into_iter().map(|(number, id)| {
                            (pointer + ((number - 1) * RECORD_BYTES) as u32, id)
                        }));
                    }
                    Err(error) => errors.push(format!("{place}: {error}")),
                }
                header[0] = all as u8;
            }
            let start = encounter_headers::SOURCE + ((id - 1) * HEADER_BYTES) as u32;
            segments.extend(changed_runs(start, &self.scenes[id - 1].header, &header));
        }
        if errors.is_empty() { Ok(CompiledBattles { segments, descriptors }) } else { Err(errors) }
    }

    /// Everything but the units. Returns the map and the new header.
    fn build_scene(
        &self,
        id: usize,
        edit: &Battle<Edit>,
        ground: &Ground,
        segments: &mut Vec<Segment>,
        out: &mut Extension,
    ) -> Result<(usize, [u8; HEADER_BYTES]), Vec<String>> {
        let scene = &self.scenes[id - 1];
        let (mut header, mut errors) = (scene.header, Vec::new());
        let original = usize::from(header[MAP]) - 1;
        let map = edit.map.unwrap_or(original);
        if map >= ground.maps() {
            return Err(vec![format!("map must be from 0 to {}", ground.maps() - 1)]);
        }
        header[MAP] = map as u8 + 1;
        let number = |value: &Option<u8>| value.map(|n| Value::Number(n.into()));
        let text = |value: &Option<String>| value.clone().map(Value::Text);
        for (field, value) in [
            (MAX_PLAYERS, number(&edit.player_units)),
            (PLAYER_FACING, text(&edit.player_facing)),
            (JUDGE, text(&edit.judge)),
            (MUSIC, number(&edit.music)),
            (OBJECTIVE, text(&edit.objective)),
        ] {
            match value.map(|value| field.parse(&value, &BTreeSet::new)) {
                Some(Ok(raw)) => field.set(&mut header, raw),
                Some(Err(error)) => errors.push(format!("{} {error}", field.name)),
                None => {}
            }
        }
        let mut lists = Vec::new();
        for (list, old, new) in [
            (PLAYER_PLACES, &scene.player_places, &edit.player_places),
            (JUDGE_PLACE, &scene.judge_place, &edit.judge_place),
            (CLAN_PLACES, &scene.clan_places, &edit.clan_places),
        ] {
            let name = list.name;
            let places = match new.as_deref().map(read_places) {
                None => old.clone(),
                Some(Some(places)) if list.allowed.contains(&places.len()) => places,
                Some(_) => {
                    errors.push(format!("{name} must be {}", list.example));
                    continue;
                }
            };
            let changed = places != *old;
            if changed || map != original {
                let unfit = places.iter().find(|place| !holds(ground, map, **place));
                errors.extend(unfit.map(|place| format!("{name}: {}", no_room(map, *place))));
            }
            if changed && (1..places.len()).any(|i| places[..i].contains(&places[i])) {
                errors.push(format!("{name}: a place is there twice"));
            }
            lists.push((list, places, changed));
        }
        if let [(_, players, changed), (_, judge, _), _] = &lists[..] {
            // With every place taken, the game would read on after the list.
            if (*changed || header[0x20] != scene.header[0x20]) && players.len() < header[0x20].into() && !players.is_empty() {
                errors.push(format!("player_places needs a place for each of the {} units", header[0x20]));
            }
            if header[0x21] != scene.header[0x21] && header[0x21] != 0 && judge.is_empty() {
                errors.push("this battle has no place for a judge; give judge_place too".into());
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        for (list, places, _) in lists.into_iter().filter(|(_, _, changed)| *changed) {
            let bytes = places.iter().flat_map(|(x, y)| [*x, *y]).collect();
            let moved = out.add(segments, bytes).map_err(|e| vec![e])?;
            header[list.link..list.link + 4].copy_from_slice(&(GUEST_ROM + moved).to_le_bytes());
            if let Some(count) = list.count {
                header[count] = places.len() as u8;
            }
        }
        Ok((map, header))
    }

    /// The changed record of one unit.
    fn edit(
        &self,
        names: &Names,
        original: &[u8],
        edit: &Edit,
        character: Option<&AddedCharacter>,
    ) -> Result<Vec<u8>, Vec<String>> {
        let lists = names.original;
        let mut errors = Vec::new();
        let mut record = original.to_vec();
        let mut added_character = None;
        for (key, value) in edit {
            match key.as_str() {
                "abilities" | "reaction" | "support" => {}
                "name" if *value == Value::Text(unit_name(lists, original)) => {}
                "name" => errors.push("name is only a label; use job, name_entry or title_entry".into()),
                "character" if *value == Value::Number(0) => {
                    errors.push("character must be 1 for an ordinary unit, or a character from 2".into())
                }
                "character" if let Value::Text(reference) = value => {
                    if let Some(character) = character {
                        record[0] = character.id;
                        added_character = Some(character);
                    } else {
                        errors.push(format!("character {reference:?} has no selected definition"));
                    }
                }
                _ => match FIELDS.iter().find(|field| field.name == key) {
                    Some(field) => match field.parse(value, &BTreeSet::new) {
                        Ok(raw) => field.set(&mut record, raw),
                        Err(error) => errors.push(format!("{key} {error}")),
                    },
                    None => errors.push(format!("unknown field {key:?}")),
                },
            }
        }
        // The three values below count rows in the list of the unit's race.
        let (race, job) = match added_character {
            Some(character) => (lists.race(character.base_job), if record[1] == 0 { character.job } else { record[1] }),
            None => (self.race(lists, &record), record[1]),
        };
        let moved = race != self.race(lists, original);
        for (key, at, kind) in [("reaction", REACTION, REACTION_KIND), ("support", SUPPORT, SUPPORT_KIND)] {
            match edit.get(key) {
                Some(value) if self.chosen(lists, original, at, kind).is_ok_and(|old| Value::Text(old) == *value) && !moved => {}
                Some(Value::Text(name)) if name == "none" => record[at] = 0,
                Some(Value::Text(name)) => match names.row(race, job, name, Some(kind)) {
                    Some(row) => record[at] = row as u8,
                    None => errors.push(format!("{key} {name:?} is not a {key} ability of this unit's race")),
                },
                Some(_) => errors.push(format!("{key} must be an ability name or \"none\"")),
                None if moved && original[at] != 0 => {
                    errors.push(format!("the new job belongs to another race; choose its {key} too, or \"none\""))
                }
                None => {}
            }
        }
        match edit.get("abilities") {
            Some(Value::List(list)) if moved || self.learned(lists, original).is_ok_and(|old| old != *list) => {
                record[LEARNED].fill(0);
                for name in list {
                    match names.row(race, job, name, None) {
                        // The game reads them with a number of its own for every race, within these bytes.
                        Some(row) if row <= LEARNED.len() * 8 => {
                            record[LEARNED.start + (row - 1) / 8] |= 1 << ((row - 1) % 8)
                        }
                        _ => errors.push(format!("{name:?} is not an ability of this unit's race")),
                    }
                }
            }
            Some(Value::List(_)) => {}
            Some(_) => errors.push("abilities must be a list of ability names".into()),
            None if moved && original[LEARNED].iter().any(|b| *b != 0) => {
                errors.push("the new job belongs to another race; give its abilities too".into())
            }
            None => {}
        }
        if errors.is_empty() { Ok(record) } else { Err(errors) }
    }
}

/// One verified authored reference and the jobs needed to check learned abilities.
pub struct AddedCharacter {
    pub id: u8,
    pub base_job: u8,
    pub job: u8,
}

pub struct PagedOpponent {
    pub logical_id: u16,
    pub base_job: u8,
    pub job: u8,
}

pub struct CompiledBattles {
    pub segments: Vec<Segment>,
    pub descriptors: BTreeMap<u32, u16>,
}

fn holds(ground: &Ground, map: usize, (x, y): Place) -> bool {
    map == ANYWHERE || ground.holds(map, x.into(), y.into())
}
fn no_room(map: usize, (x, y): Place) -> String {
    format!("map {map:04} has no free ground at x {x}, y {y}")
}
fn write_places(places: &[Place]) -> String {
    places.iter().map(|(x, y)| format!("{x},{y}")).collect::<Vec<_>>().join(" ")
}
fn read_places(text: &str) -> Option<Vec<Place>> {
    let place = |text: &str| {
        let (x, y) = text.split_once(',')?;
        Some((x.parse().ok()?, y.parse().ok()?))
    };
    text.split_whitespace().map(place).collect()
}

fn unit_name(lists: &AbilityLists, record: &[u8]) -> String {
    lists.job_names.get(usize::from(record[1])).cloned().unwrap_or_default()
}

#[cfg(test)]
#[path = "battle_assets_tests.rs"]
mod tests;
