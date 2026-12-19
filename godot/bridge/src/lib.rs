//! What Godot can ask to `ffta-engine`. Saves cross as JSON text, so scripts read them with Godot's own parser.

use ffta_engine::{
    battle::{Battle, Event},
    battle_checkpoint::{content_identity, BattleCheckpoint},
    cartridge,
    content::Content,
    mind::{Plan, FIGHT},
    roster::{Cast, Person},
    rules::Tables,
    save::Save,
    stock::used_by,
    turns::Done,
};
use godot::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::path::Path;

struct Bridge;

#[gdextension]
unsafe impl ExtensionLibrary for Bridge {}

fn answer(result: Result<Value, String>) -> GString {
    let value = result.unwrap_or_else(|error| json!({ "error": error }));
    GString::from(&value.to_string())
}

/// Every answer is a JSON object. One with `error` says what went wrong, in English.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
struct FftaSaves {}

#[godot_api]
impl FftaSaves {
    /// The saves inside a cartridge file, already converted but not stored: `{"saves": [...]}`.
    #[func]
    fn read_cartridge(file: GString, assets: GString, locale: GString) -> GString {
        answer((|| {
            let file = file.to_string();
            let bytes = std::fs::read(&file).map_err(|e| format!("{file}: {e}"))?;
            let content = Content::read(Path::new(&assets.to_string()), &locale.to_string())?;
            let name = Path::new(&file).file_name().unwrap_or_default().to_string_lossy().into_owned();
            let saves: Vec<_> =
                cartridge::read(&bytes)?.iter().map(|r| Save::import(r, &name, &content)).collect();
            Ok(json!({ "saves": saves }))
        })())
    }

    /// Stores a save of this version, checked first. The previous file stays as `.bak`.
    #[func]
    fn store(json: GString, file: GString) -> GString {
        answer(
            Save::from_json(json.to_string().as_bytes())
                .and_then(|save| save.store(Path::new(&file.to_string())))
                .map(|()| json!({})),
        )
    }

    /// `{"save": {...}}`
    #[func]
    fn load(file: GString) -> GString {
        answer(Save::load(Path::new(&file.to_string())).map(|save| json!({ "save": save })))
    }
}

/// Only the moving unit changes when it walks. Preserve its previous cell and facing until a later action or turn.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoveUndo {
    unit: usize,
    from: (i32, i32),
    facing: u8,
    acted: bool,
}

impl MoveUndo {
    fn valid(self, battle: &Battle, turn: Option<usize>, done: Done) -> bool {
        let Some(unit) = battle.units.get(self.unit) else { return false };
        turn == Some(self.unit) && done.moved && done.acted == self.acted && !unit.gone && self.facing <= 3
            && unit.cell != self.from && battle.field.height(self.from).is_some() && battle.unit_at(self.from).is_none()
    }
}

/// A battle from its start to its end. Every answer is a JSON object, as with `FftaSaves`. Those that change something
/// also have `events`, what happened in order, and `state`, what is true after them.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
struct FftaBattle {
    battle: Battle,
    people: Vec<Person>,
    /// Whose turn it is, and what it did.
    turn: Option<usize>,
    done: Done,
    /// A move can be undone until something else changes the battle or the turn ends.
    move_undo: Option<MoveUndo>,
    /// What the computer decided, until it is carried out.
    plan: Option<Plan>,
    assets: String,
    entry: String,
    content: String,
}

impl FftaBattle {
    fn state(&self, events: &[Event]) -> Value {
        let units = self.battle.units.iter().zip(&self.people).enumerate().map(|(i, (u, who))| {
            json!({
                "name": who.name, "character": who.character, "clan": who.clan, "job": u.job, "level": u.level,
                "experience": u.experience, "hp": u.hp, "max_hp": u.max_hp, "mp": u.mp, "max_mp": u.max_mp,
                "cell": u.cell, "facing": u.facing, "enemy": u.enemy, "guest": u.guest, "neutral": u.neutral,
                "leader": u.leader, "goal": u.goal, "statuses": u.statuses.names(), "charge": u.charge,
                "weapons": u.weapons(&self.battle.tables), "condition": u.condition(), "spot": self.battle.stands(i),
                "gone": u.gone,
            })
        });
        json!({ "events": events, "state": {
            "units": units.collect::<Vec<_>>(), "turn": self.turn, "moved": self.done.moved, "acted": self.done.acted,
            "can_undo_move": self.move_undo.is_some_and(|saved| saved.valid(&self.battle, self.turn, self.done)),
            "won": self.battle.winner(), "computer": self.turn.is_some_and(|unit| self.battle.decides_for(unit)),
        }})
    }

    /// The unit whose turn it is, when it may still do this.
    fn active(&self, done: bool) -> Result<usize, String> {
        match self.turn {
            Some(unit) if !done && self.battle.winner().is_none() => Ok(unit),
            Some(_) => Err("The unit already did this in its turn.".into()),
            None => Err("No unit has a turn.".into()),
        }
    }

    /// The active unit, one of its abilities, what it throws and a cell, when it may use it there now.
    fn casting(&self, ability: i32, item: i32, to: Vector2i) -> Result<(usize, u16, u16, (i32, i32)), String> {
        let unit = self.active(self.done.acted)?;
        let (id, to) = (u16::try_from(ability).unwrap_or(0), (to.x, to.y));
        if !self.battle.units[unit].abilities.iter().flatten().any(|&known| known == id) || !self.battle.can_cast(unit, id) {
            return Err("The unit cannot use this ability.".into());
        }
        if !self.battle.casts_at(unit, id, to) {
            return Err("The ability does not reach that cell.".into());
        }
        let item = u16::try_from(item).unwrap_or(0);
        if self.battle.tables.abilities.get(&id).is_some_and(|a| a.throw) && !self.battle.missiles().contains(&item) {
            return Err("The clan does not have that to throw.".into());
        }
        Ok((unit, id, item, to))
    }
}

#[godot_api]
impl FftaBattle {
    /// Sets up an entry of `data/battles.json` with a save. `chosen` are the places in the clan of the units that take
    /// part, in the order of the starting cells.
    #[func]
    fn start(&mut self, assets: GString, entry: GString, save: GString, chosen: PackedInt32Array, seed: i64) -> GString {
        answer((|| {
            let folder = assets.to_string();
            let folder = Path::new(&folder);
            let save = Save::from_json(save.to_string().as_bytes())?;
            let chosen: Vec<usize> = chosen.as_slice().iter().map(|&place| place.max(0) as usize).collect();
            let entry = entry.to_string();
            let content = content_identity(folder, &entry)?;
            let tables = Tables::read(folder)?;
            let (battle, people) = Cast::read(folder)?.start(&entry, tables, &save, &chosen, seed as u32)?;
            if content_identity(folder, &entry)? != content {
                return Err("Battle content changed while loading.".into());
            }
            (self.battle, self.people, self.turn, self.done, self.plan, self.move_undo) =
                (battle, people, None, Done::default(), None, None);
            (self.assets, self.entry, self.content) = (folder.to_string_lossy().into_owned(), entry, content);
            Ok(self.state(&[]))
        })())
    }

    /// Returns a checkpoint after the current action has settled.
    #[func]
    fn checkpoint(&self) -> GString {
        answer((|| {
            let current = content_identity(Path::new(&self.assets), &self.entry)?;
            if current != self.content {
                return Err("Battle content changed since the battle started.".into());
            }
            let state = BattleCheckpoint::capture(&self.battle, self.turn, self.done, &current)?;
            Ok(json!({ "checkpoint": state, "people": self.people, "move_undo": self.move_undo }))
        })())
    }

    /// Loads a checkpoint into a battle started for the same encounter and content.
    #[func]
    fn restore_checkpoint(&mut self, json_text: GString) -> GString {
        answer((|| {
            let current = content_identity(Path::new(&self.assets), &self.entry)?;
            if current != self.content {
                return Err("Battle content changed since the battle started.".into());
            }
            let mut value: Value = serde_json::from_str(&json_text.to_string()).map_err(|e| e.to_string())?;
            ffta_engine::save::whole_numbers(&mut value);
            let state = BattleCheckpoint::from_json(&value["checkpoint"].to_string(), &current)?;
            let people: Vec<Person> = serde_json::from_value(value["people"].clone()).map_err(|e| e.to_string())?;
            if people.len() != state.unit_count() {
                return Err("Battle checkpoint has an invalid roster.".into());
            }
            let move_undo: Option<MoveUndo> = serde_json::from_value(value.get("move_undo").cloned().unwrap_or(Value::Null))
                .map_err(|error| format!("Invalid movement undo: {error}"))?;
            let mut battle = self.battle.clone();
            let (turn, done) = state.restore(&mut battle, &current)?;
            if move_undo.is_some_and(|saved| !saved.valid(&battle, turn, done)) {
                return Err("Battle checkpoint has invalid movement undo.".into());
            }
            (self.battle, self.people, self.turn, self.done, self.plan, self.move_undo) =
                (battle, people, turn, done, None, move_undo);
            Ok(self.state(&[]))
        })())
    }

    /// Ends the turn of the active unit, which then looks to `facing`, and goes on to the next one. Judges only stand
    /// there: how they move is not known to the rules yet.
    #[func]
    fn next_turn(&mut self, facing: i32) -> GString {
        if let Some(unit) = self.turn.take() {
            self.battle.units[unit].facing = facing.clamp(0, 3) as u8;
            self.battle.end_turn(unit, self.done);
        }
        (self.done, self.plan, self.move_undo) = (Done::default(), None, None);
        let mut events = Vec::new();
        while self.battle.winner().is_none() {
            let (turn, now) = self.battle.next_turn();
            events.extend(now);
            let Some(unit) = turn else { break };
            if !self.battle.units[unit].neutral {
                self.turn = turn;
                break;
            }
            self.battle.end_turn(unit, Done::default());
        }
        answer(Ok(self.state(&events)))
    }

    /// `{"moves": {"x,y": [[x, y], ...]}, "aims": [{"cell", "target", "chance", "damage"}], "abilities": [{"id", "name",
    /// "cost", "usable", "cells", "second", "item", "count"}]}`: where the active unit can go, with the way there, whom it can fight from
    /// where it is and which abilities it has. `second` marks those of its second job.
    #[func]
    fn choices(&self) -> GString {
        answer(Ok(match self.turn {
            Some(unit) if self.battle.winner().is_none() => {
                let moves = if self.done.moved { Vec::new() } else { self.battle.moves(unit) };
                let moves: Map<_, _> = moves.into_iter().map(|((x, y), way)| (format!("{x},{y}"), json!(way))).collect();
                let aims = if self.done.acted { Vec::new() } else { self.battle.aims(unit) };
                let aims = aims.into_iter().filter_map(|cell| {
                    let known = self.battle.forecast(unit, cell)?;
                    Some(json!({ "cell": cell, "target": known.target, "chance": known.chance, "damage": known.damage }))
                });
                let lists = if self.done.acted { [&[][..]; 2] } else { self.battle.units[unit].abilities.each_ref().map(|l| &l[..]) };
                let abilities = lists.into_iter().enumerate().flat_map(|(list, ids)| ids.iter().map(move |&id| (list, id)));
                let abilities = abilities.flat_map(|(list, id)| {
                    let Some(ability) = self.battle.tables.abilities.get(&id) else { return Vec::new() };
                    let usable = self.battle.can_cast(unit, id);
                    let cells = if usable { self.battle.cast_cells(unit, id) } else { Vec::new() };
                    let row = |name: &str, item: u16, count: Option<u8>| {
                        json!({
                            "id": id, "name": name, "second": list == 1, "cost": self.battle.cost(unit, id),
                            "usable": usable, "cells": cells, "item": item, "count": count,
                        })
                    };
                    let free = |item| self.battle.stock.free(item);
                    if ability.throw && usable {
                        let item = |id| &self.battle.tables.items[id].name;
                        let all = self.battle.missiles();
                        return all.iter().map(|i| row(&format!("{}: {}", ability.name, item(i)), *i, Some(free(*i)))).collect();
                    }
                    // What the clan has run out of is not in the list (`08027D80`).
                    match used_by(id).filter(|_| self.battle.units[unit].in_clan()).map(free) {
                        Some(0) => Vec::new(),
                        count => vec![row(&ability.name, 0, count)],
                    }
                });
                json!({ "moves": moves, "aims": aims.collect::<Vec<_>>(), "abilities": abilities.collect::<Vec<_>>() })
            }
            _ => json!({ "moves": {}, "aims": [], "abilities": [] }),
        }))
    }

    /// Moves the active unit. The answer also has `walk`, every picture of the way there. `step` is the step of the
    /// unit's action that is on the screen now.
    #[func]
    fn go(&mut self, to: Vector2i, step: i32) -> GString {
        answer(self.active(self.done.moved).and_then(|unit| {
            let to = (to.x, to.y);
            let way = self.battle.moves(unit).into_iter().find(|m| m.0 == to).map(|m| m.1).unwrap_or_default();
            if way.is_empty() {
                return Err("The unit cannot go there.".into());
            }
            let walk = self.battle.walk(unit, self.people[unit].character, &way, step.clamp(0, 255) as u8);
            let moving = &self.battle.units[unit];
            let previous = MoveUndo { unit, from: moving.cell, facing: moving.facing, acted: self.done.acted };
            self.battle.go(unit, to);
            self.done.moved = true;
            self.move_undo = Some(previous);
            let mut state = self.state(&[]);
            state["walk"] = json!(walk);
            Ok(state)
        }))
    }

    /// Cancels the most recent movement without reverting any earlier action or advancing the random generator.
    #[func]
    fn cancel_move(&mut self) -> GString {
        answer((|| {
            let saved = self.move_undo.filter(|saved| saved.valid(&self.battle, self.turn, self.done))
                .ok_or("There is no movement to cancel.")?;
            self.battle.units[saved.unit].cell = saved.from;
            self.battle.units[saved.unit].facing = saved.facing;
            self.done.moved = false;
            self.plan = None;
            self.move_undo = None;
            Ok(self.state(&[]))
        })())
    }

    /// Decides for the active unit, whoever it is: `{"ability", "aim", "to", "facing", "again"}`. First it goes to `to`
    /// with `go`, then `carry_out` uses the ability. With `again` it does that where it is and thinks once more.
    #[func]
    fn think(&mut self) -> GString {
        answer(self.active(self.done.moved && self.done.acted).map(|unit| {
            let plan = self.battle.think(unit, self.done);
            self.plan = Some(plan);
            json!(plan)
        }))
    }

    /// Uses the ability, or the Fight command, of what `think` decided.
    #[func]
    fn carry_out(&mut self) -> GString {
        answer(self.active(self.done.acted).and_then(|unit| {
            let (id, to) = self.plan.take().and_then(|plan| Some((plan.ability?, plan.aim))).ok_or("Nothing was decided.")?;
            let mut events = if id == FIGHT { self.battle.fight(unit, to) } else { self.battle.cast(unit, id, 0, to) };
            events.extend(self.battle.settle(&events));
            self.done.acted = true;
            self.move_undo = None;
            Ok(self.state(&events))
        }))
    }

    /// `{"walk": [...]}`: every picture of a push that a `strike` told about. `facing` is where the unit looks.
    #[func]
    fn pushed(&self, unit: i32, from: Vector2i, to: Vector2i, facing: i32, hurt: bool) -> GString {
        let unit = unit.max(0) as usize;
        answer(if unit < self.battle.units.len() {
            let facing = facing.clamp(0, 3) as u8;
            Ok(json!({ "walk": self.battle.pushed(unit, (from.x, from.y), (to.x, to.y), facing, hurt) }))
        } else {
            Err("There is no such unit.".into())
        })
    }

    #[func]
    fn fight(&mut self, to: Vector2i) -> GString {
        answer(self.active(self.done.acted).and_then(|unit| {
            let to = (to.x, to.y);
            if !self.battle.aims(unit).contains(&to) {
                return Err("The weapon does not reach anybody there.".into());
            }
            let mut events = self.battle.fight(unit, to);
            events.extend(self.battle.settle(&events));
            self.done.acted = true;
            self.move_undo = None;
            Ok(self.state(&events))
        }))
    }
    /// `{"cells": [[x, y], ...], "targets": [{"target", "chance", "pool", "amount"}]}`: what an ability aimed at a cell
    /// would cover, and whom it would reach. `item` is what it throws, 0 for other abilities.
    #[func]
    fn preview(&self, ability: i32, item: i32, to: Vector2i) -> GString {
        answer(self.casting(ability, item, to).map(|(unit, id, item, to)| {
            json!({ "cells": self.battle.area(unit, id, to), "targets": self.battle.cast_forecast(unit, id, item, to) })
        }))
    }

    #[func]
    fn cast(&mut self, ability: i32, item: i32, to: Vector2i) -> GString {
        answer(self.casting(ability, item, to).and_then(|(unit, id, item, to)| {
            if self.battle.cast_forecast(unit, id, item, to).is_empty() {
                return Err("The ability does not reach anybody there.".into());
            }
            let mut events = self.battle.cast(unit, id, item, to);
            events.extend(self.battle.settle(&events));
            self.done.acted = true;
            self.move_undo = None;
            Ok(self.state(&events))
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ffta_engine::{field::Field, rules::{Tables, Unit}};

    #[test]
    fn movement_undo_requires_the_same_turn_and_action_state_and_an_empty_origin() {
        let field = Field::from_json(r#"{"heights":{"00":"0 0 0"},"ground":{"00":"..."}}"#).unwrap();
        let mut battle = Battle::new(field, Tables::default());
        battle.units.push(Unit { cell: (1, 0), hp: 10, ..Unit::default() });
        let undo = MoveUndo { unit: 0, from: (0, 0), facing: 2, acted: true };
        let done = Done { moved: true, acted: true };
        assert!(undo.valid(&battle, Some(0), done));
        assert!(!undo.valid(&battle, None, done));
        assert!(!undo.valid(&battle, Some(0), Done { moved: true, acted: false }));
        assert!(!undo.valid(&battle, Some(0), Done { moved: false, acted: true }));
        assert!(!MoveUndo { from: (9, 0), ..undo }.valid(&battle, Some(0), done));
        assert!(!MoveUndo { facing: 4, ..undo }.valid(&battle, Some(0), done));
        battle.units.push(Unit { cell: (0, 0), hp: 10, ..Unit::default() });
        assert!(!undo.valid(&battle, Some(0), done));
    }
}
