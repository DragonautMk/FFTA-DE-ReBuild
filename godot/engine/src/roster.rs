//! Who takes part in a battle: the units that `data/battles.json` describes, the judge, and those of the save.
//!
//! Compared with the original by `tools/compare_roster.py`.

use crate::stock::{Count, Stock, ITEMS_JOB, USES};
use crate::ability::named;
use crate::battle::Battle;
use crate::field::{Cell, Field};
use crate::rules::{part, towards, Random, Reaction, Support, Tables, Unit, RACES};
use crate::save::{self, Save};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::Path;

/// The battle that holds the judges instead of real enemies, and the judge of each battle by its name there.
const JUDGES: &str = "0029";
const JUDGE_NAMES: [&str; 4] = ["judge_1", "judge_2", "judgemaster", "leslaie"];
/// People who take part for nobody.
const NEUTRAL: std::ops::RangeInclusive<u64> = 20..=23;
/// Jobs of the undead.
const UNDEAD: [u16; 2] = [68, 69];
/// Whom to defeat when the battle asks for certain ones only: the towers and the like.
const TARGETS: [std::ops::RangeInclusive<u64>; 3] = [30..=31, 57..=70, 82..=84];
/// Units of a clan, and what a unit without a level of its own can differ from their average.
pub const CLAN: usize = 24;
/// Llednar, whom nothing hurts in the battles of missions 22 and 26.
const LLEDNAR: u64 = 13;
const UNHURT: [&str; 2] = ["0054", "0058"];
const DIRECTIONS: [&str; 4] = ["down_left", "up_left", "up_right", "down_right"];

/// How a unit of a battle looks and is called, in the order of `Battle::units`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    /// Entry of `data/characters.json`; 1 is nobody in particular.
    pub character: u64,
    /// Place in the clan, for the units of the save.
    pub clan: Option<usize>,
}

/// The exported data that only the start of a battle needs.
pub struct Cast {
    characters: Map<String, Value>,
    battles: Map<String, Value>,
    maps: Map<String, Value>,
    /// Abilities of each race, by row.
    lists: Map<String, Value>,
    /// The race of each job and which rows of the list it teaches.
    lessons: Map<String, Value>,
}

fn number(value: &Value, key: &str) -> u64 {
    value[key].as_u64().unwrap_or(0)
}

/// Where each place of a list such as `6,5 7,5` is.
fn places(value: &Value) -> Vec<Cell> {
    let cell = |text: &str| {
        let (x, y) = text.split_once(',')?;
        Some((x.parse().ok()?, y.parse().ok()?))
    };
    value.as_str().unwrap_or_default().split_whitespace().filter_map(cell).collect()
}

fn half(random: &mut Random, size: i32) -> i32 {
    let mut draw = || random.next() % (size + 1);
    (draw() + draw() - draw() - draw()) / 2
}

/// Level of a unit that the battle leaves open: the average of the clan.
pub fn average_level(levels: impl IntoIterator<Item = i32>) -> i32 {
    let (count, sum) = levels.into_iter().fold((0, 0), |(n, sum), level| (n + 1, sum + level));
    if count == 0 { 1 } else { (sum / count).max(1) }
}

impl Cast {
    pub fn read(folder: &Path) -> Result<Self, String> {
        Ok(Self {
            characters: part(folder, "characters.json", "characters")?,
            battles: part(folder, "battles.json", "battles")?,
            maps: part(folder, "maps.json", "maps")?,
            lists: part(folder, "ability_lists.json", "lists")?,
            lessons: part(folder, "ability_lists.json", "jobs")?,
        })
    }

    pub fn battle(&self, battle: &str) -> Option<&Value> {
        self.battles.get(battle)
    }

    /// The abilities that a unit can use of those that a job teaches, in the order of the list (`080D08B4`).
    fn usable(&self, job: u16, tables: &Tables, knows: impl Fn(usize, &str) -> bool) -> Vec<u16> {
        if job == ITEMS_JOB {
            // Nobody learns these.
            return USES.iter().map(|row| row.0).collect();
        }
        let lesson = &self.lessons.get(&format!("{job:04}")).unwrap_or(&Value::Null);
        let rows = number(lesson, "first") as usize..=number(lesson, "last") as usize;
        let list = lesson["race"].as_str().and_then(|race| self.lists.get(race));
        let Some(list) = list.filter(|_| *rows.start() > 0) else { return Vec::new() };
        rows.filter_map(|row| {
            let entry = &list[format!("{row:02}")];
            let name = entry["ability"].as_str()?;
            let acts = matches!(entry["kind"].as_str(), Some("action" | "monster_action"));
            (acts && knows(row, name)).then(|| named(&tables.abilities, name))?
        })
        .collect()
    }

    /// Those of its job and of its second job, unless it is the same.
    fn commands(&self, jobs: [u16; 2], tables: &Tables, knows: impl Fn(usize, &str) -> bool) -> [Vec<u16>; 2] {
        let second = if jobs[0] == jobs[1] { 0 } else { jobs[1] };
        [jobs[0], second].map(|job| self.usable(job, tables, &knows))
    }

    /// A unit of a battle as it starts. Every value of its job differs a little from one unit to the next, and the
    /// levels are gained one by one.
    pub fn unit(&self, given: &Value, average: i32, tables: &Tables, random: &mut Random) -> Unit {
        let id = number(given, "character");
        let job = number(given, "job") as u16;
        let mut unit = Unit { base_job: job, job, level: 1, bound_to: 0xff, ..Unit::default() };
        if id != 1 {
            let who = self.characters.get(&format!("{id:04}")).unwrap_or(&Value::Null);
            unit.base_job = number(who, "base_job") as u16;
            if job == 0 {
                unit.job = number(who, "job") as u16;
            }
        }
        unit.race = unit.values(tables).map_or(0, |job| job.race);
        unit.neutral = NEUTRAL.contains(&id);
        let flag = |key: &str| given[key].as_bool().unwrap_or(false);
        (unit.enemy, unit.leader, unit.guest) = (flag("enemy"), flag("leader"), flag("guest"));
        unit.undead = UNDEAD.contains(&unit.job);
        unit.items = std::array::from_fn(|i| number(given, &format!("item_{}", i + 1)) as u16);
        let skill = |key: &str| given[key].as_str().unwrap_or_default();
        unit.reaction = Reaction::named(skill("reaction"));
        unit.support = Support::named(skill("support"));
        unit.cell = (number(given, "x") as i32, number(given, "y") as i32);
        unit.facing = DIRECTIONS.iter().position(|d| *d == skill("facing")).unwrap_or(0) as u8;

        let base = unit.values(tables).map_or([0; 7], |job| job.base);
        unit.affinities = unit.values(tables).map(|job| job.affinities).unwrap_or_default();
        let mut vary = |value: i32| {
            if unit.neutral { value } else { value + value / 20 - half(random, 2 * (value / 20)) }
        };
        let filled = |value: i32| if value == 0 { 10 } else { value };
        unit.max_hp = filled(vary(base[0]));
        unit.max_mp = filled(vary(base[1]));
        unit.attack = vary(base[3]);
        unit.defense = vary(base[4]);
        unit.magic_power = vary(base[5]);
        unit.magic_resistance = vary(base[6]);
        unit.speed = vary(base[2]);
        let level = if unit.neutral {
            10
        } else {
            let mut level = number(given, "level") as i32;
            if level == 0 {
                level = (average + random.next() % 3 - 1).max(1);
            }
            let variance = number(given, "level_variance") as i32;
            if variance != 0 {
                level += random.next() % (variance + 1);
            }
            level
        };
        while unit.level < level && unit.level_up(tables, random) {}
        (unit.hp, unit.mp) = (unit.max_hp, unit.max_mp);
        let known: Vec<&str> = given["abilities"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let jobs = [unit.job, number(given, "second_job") as u16];
        unit.abilities = self.commands(jobs, tables, |_, name| known.contains(&name));
        unit
    }

    /// Sets up a battle of `data/battles.json` with these units of the save, in the order of the places. A battle
    /// takes as many as it has places for.
    pub fn start(
        &self,
        key: &str,
        tables: Tables,
        save: &Save,
        chosen: &[usize],
        seed: u32,
    ) -> Result<(Battle, Vec<Person>), String> {
        let given = self.battle(key).ok_or_else(|| format!("no battle {key}"))?;
        let map = format!("{:04}", number(given, "map"));
        let field = Field::from_json(&self.maps.get(&map).ok_or_else(|| format!("no map {map}"))?.to_string())?;
        let mut battle = Battle::new(field, tables);
        let mut people = Vec::new();
        let mut random = Random(seed);
        let average = average_level(save.units.iter().map(|u| u.level.into()));
        let name = |of: &Value| of["name"].as_str().unwrap_or_default().to_owned();
        let objective = given["objective"].as_str().unwrap_or_default();
        for entry in given["units"].as_object().into_iter().flat_map(Map::values) {
            let mut unit = self.unit(entry, average, &battle.tables, &mut random);
            let character = number(entry, "character");
            unit.goal = match objective {
                "defeat_leader" => unit.leader,
                "destroy_targets" => TARGETS.iter().any(|t| t.contains(&character)),
                _ => true,
            };
            unit.unhurt = character == LLEDNAR && UNHURT.contains(&key);
            battle.units.push(unit);
            let name = if character == 1 {
                name(entry)
            } else {
                self.characters.get(&format!("{character:04}")).map_or_else(|| name(entry), name)
            };
            people.push(Person { name, character, clan: None });
        }
        let judge = JUDGE_NAMES.iter().position(|n| given["judge"] == *n);
        if let (Some(row), Some(&cell)) = (judge, places(&given["judge_place"]).first()) {
            let entry = &self.battles.get(JUDGES).unwrap_or(&Value::Null)["units"][format!("{:02}", row + 1)];
            let mut unit = self.unit(entry, average, &battle.tables, &mut random);
            (unit.cell, unit.neutral, unit.facing) = (cell, true, 0);
            battle.units.push(unit);
            people.push(Person { name: name(entry), character: number(entry, "character"), clan: None });
        }
        // The clan looks at the enemies' leader, or at the first enemy.
        let enemies = || battle.units.iter().filter(|u| u.enemy);
        let look = enemies().find(|u| u.leader).or_else(|| enemies().next()).map(|u| u.cell);
        let room = number(given, "player_units") as usize;
        for (place, cell) in chosen.iter().zip(places(&given["player_places"])).take(room) {
            let own = save.units.iter().find(|u| u.place == *place).ok_or_else(|| format!("no unit {place}"))?;
            let mut unit = self.clan_unit(own, &battle.tables);
            unit.cell = cell;
            unit.facing = look.map_or(0, |to| towards(cell, to));
            battle.units.push(unit);
            people.push(Person { name: own.name.clone(), character: own.character.into(), clan: Some(*place) });
        }
        battle.random = random;
        battle.gil = save.clan.gil.min(i32::MAX as u32) as i32;
        battle.day = save.calendar.day;
        let owned = save.items.iter().map(|s| (s.item.id, Count { owned: s.count, worn: s.equipped }));
        battle.stock = Stock(owned.collect());
        battle.number_units();
        Ok((battle, people))
    }

    /// A unit of the save, on no cell yet.
    pub fn clan_unit(&self, own: &save::Unit, tables: &Tables) -> Unit {
        // The names in a save are only for people: the rows count.
        let ability = |row: &save::Ref| {
            self.lists.get(&own.race).and_then(|l| l[format!("{:02}", row.id)]["ability"].as_str()).unwrap_or_default()
        };
        let mut unit = Unit {
            base_job: own.base_job.id,
            job: own.job.id,
            race: RACES.iter().position(|race| *race == own.race).map_or(0, |at| at as u8 + 1),
            level: own.level.into(),
            experience: own.experience.into(),
            undead: UNDEAD.contains(&own.job.id),
            hp: own.hp.into(),
            max_hp: own.max_hp.into(),
            mp: own.mp.into(),
            max_mp: own.max_mp.into(),
            speed: own.speed.into(),
            attack: own.attack.into(),
            defense: own.defense.into(),
            magic_power: own.magic_power.into(),
            magic_resistance: own.magic_resistance.into(),
            reaction: Reaction::named(ability(&own.reaction)),
            support: Support::named(ability(&own.support)),
            bound_to: 0xff,
            ..Unit::default()
        };
        unit.affinities = unit.values(tables).map(|job| job.affinities).unwrap_or_default();
        for (slot, item) in unit.items.iter_mut().zip(&own.equipment) {
            *slot = item.id;
        }
        // Mastered, or taught by something that the unit wears.
        let knows = |row: usize, _: &str| own.abilities.iter().any(|a| usize::from(a.row) == row && a.mastered);
        unit.abilities = self.commands([own.job.id, own.second_job.id], tables, knows);
        (unit.jp, unit.defeated) = (own.judge_points.into(), own.defeated.into());
        unit
    }
}
