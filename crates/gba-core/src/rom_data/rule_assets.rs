//! Editable numbers of the rules: rewards, experience, chances and the level of enemies.
//! They sit in the original code, so a few places of it lead to the routine below. Those places
//! are where a call returns to: the program always looks there whether a mod changed the code.
//! Format: docs/asset_pack.md.
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "ffta-rules-1";
const GUEST_ROM: u32 = 0x0800_0000;
const MOST_PERCENT: i32 = 1000;

/// Content of the file. What is absent keeps its original value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Rules {
    /// Percentages of what a mission gives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mission_gil: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mission_ap: Option<i32>,
    /// Percentages of what an action teaches.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experience: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_experience: Option<i32>,
    /// Points added to a chance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit_bonus: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_hit_bonus: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical_bonus: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_critical_bonus: Option<i32>,
    /// Levels added to whoever follows the average of the clan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_level: Option<i32>,
}

struct Rule {
    name: &'static str,
    original: i32,
    least: i32,
    most: i32,
    place: usize,
}
const fn rule(name: &'static str, original: i32, least: i32, most: i32, place: usize) -> Rule {
    Rule { name, original, least, most, place }
}
pub const COUNT: usize = RULES.len();
/// In the order of the fields and of the words that the routine reads.
const RULES: [Rule; 9] = [
    rule("mission_gil", 100, 0, MOST_PERCENT, 0),
    rule("mission_ap", 100, 0, MOST_PERCENT, 0),
    rule("experience", 100, 0, MOST_PERCENT, 1),
    rule("enemy_experience", 100, 0, MOST_PERCENT, 1),
    rule("hit_bonus", 10, -100, 100, 2),
    rule("enemy_hit_bonus", 0, -100, 100, 2),
    rule("critical_bonus", 0, -100, 100, 3),
    rule("enemy_critical_bonus", 0, -100, 100, 3),
    rule("enemy_level", 0, -49, 49, 4),
];

/// A place of the original code: its offset and the part of the routine it leads to. The routine
/// does what the replaced instructions did. No jump of the original code leads between them.
const PLACES: [(u32, u32); 5] = [
    (0x0004_88bc, 0x00), // the gil and AP of a mission or battle, before they are shown
    (0x0013_22d6, 0x34), // the experience of an action, from the two levels
    (0x000a_5f74, 0x6e), // the chance to hit
    (0x000a_6014, 0x82), // the chance of a critical blow
    (0x000c_d38c, 0xaa), // the average level of the clan for a new unit
];

impl Rules {
    fn values(&self) -> [Option<i32>; RULES.len()] {
        [
            self.mission_gil,
            self.mission_ap,
            self.experience,
            self.enemy_experience,
            self.hit_bonus,
            self.enemy_hit_bonus,
            self.critical_bonus,
            self.enemy_critical_bonus,
            self.enemy_level,
        ]
    }
}

pub fn export() -> Rules {
    let [mission_gil, mission_ap, experience, enemy_experience, hit_bonus, enemy_hit_bonus, critical_bonus, enemy_critical_bonus, enemy_level] =
        RULES.map(|rule| Some(rule.original));
    Rules { mission_gil, mission_ap, experience, enemy_experience, hit_bonus, enemy_hit_bonus, critical_bonus, enemy_critical_bonus, enemy_level }
}

pub fn build(edits: &Rules, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
    let mut errors = Vec::new();
    let mut places = [false; PLACES.len()];
    let mut bytes: Vec<u8> = ROUTINE.iter().flat_map(|code| code.to_le_bytes()).collect();
    for (rule, value) in RULES.iter().zip(edits.values()) {
        let value = value.unwrap_or(rule.original);
        if !(rule.least..=rule.most).contains(&value) {
            errors.push(format!("data/rules.json: {} must be a number from {} to {}", rule.name, rule.least, rule.most));
        }
        places[rule.place] |= value != rule.original;
        bytes.extend(value.to_le_bytes());
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    if places == [false; PLACES.len()] {
        return Ok(Vec::new());
    }
    bytes.extend(WORDS.into_iter().flat_map(u32::to_le_bytes));
    let mut segments = Vec::new();
    let start = GUEST_ROM + out.add(&mut segments, bytes).map_err(|e| vec![e])?;
    for ((offset, part), _) in PLACES.into_iter().zip(places).filter(|(_, changed)| *changed) {
        // ldr r3, =part; bx r3. The word must be at a multiple of four.
        let codes: &[u16] = if offset % 4 == 0 { &[0x4b00, 0x4718] } else { &[0x4b01, 0x4718, 0x46c0] };
        let mut bytes: Vec<u8> = codes.iter().flat_map(|code| code.to_le_bytes()).collect();
        // Odd addresses are Thumb code.
        bytes.extend((start + part + 1).to_le_bytes());
        segments.push(Segment { offset, bytes });
    }
    Ok(segments)
}

/// The words after the rules: limits, where the original code goes on, and its routines.
const WORDS: [u32; 9] = [
    999_999,     // most gil
    0x0804_88c5, // next of a reward
    0x080c_bb99, // is an enemy
    0x0813_22e9, // next of experience
    0x080a_5f8b, // next of a hit
    0x080a_601d, // next of a critical
    0x0800_2869, // random number
    0x080c_d397, // next of a level
    0x0814_607d, // divide
];

#[rustfmt::skip]
const ROUTINE: [u16; 114] = [
    // reward: 0x0
    0xb401, // push {r0}
    0x6828, // ldr r0, [r5]
    0x4937, // ldr r1, =mission_gil
    0xf000, 0xf85d, // bl percent
    0x493f, // ldr r1, =most gil
    0x4288, // cmp r0, r1
    0xd900, // bls gil
    0x0008, // mov r0, r1
    // gil: 0x12
    0x6028, // str r0, [r5]
    0x8820, // ldrh r0, [r4]
    0x4934, // ldr r1, =mission_ap
    0xf000, 0xf854, // bl percent
    0x2863, // cmp r0, #99
    0xd900, // bls ap
    0x2063, // mov r0, #99
    // ap: 0x22
    0x8020, // strh r0, [r4]
    0xbc01, // pop {r0}
    0x0600, // lsl r0, r0, #24
    0x0e00, // lsr r0, r0, #24
    0x4b38, // ldr r3, =next of a reward
    0x2803, // cmp r0, #3
    0xd000, // beq nothing
    0x3306, // add r3, #6
    // nothing: 0x32
    0x4718, // bx r3
    // experience: 0x34
    0x1a24, // sub r4, r4, r0
    0x0064, // lsl r4, r4, #1
    0x340a, // add r4, #10
    0x2c01, // cmp r4, #1
    0xda00, // bge least
    0x2401, // mov r4, #1
    // least: 0x40
    0x2c64, // cmp r4, #100
    0xdd00, // ble most
    0x2464, // mov r4, #100
    // most: 0x46
    0x0030, // mov r0, r6
    0x4b31, // ldr r3, =is an enemy
    0xf000, 0xf84a, // bl go
    0x2800, // cmp r0, #0
    0x4926, // ldr r1, =experience of the clan
    0xd000, // beq clan
    0x4926, // ldr r1, =enemy_experience
    // clan: 0x56
    0x0020, // mov r0, r4
    0x000c, // mov r4, r1
    0xf000, 0xf833, // bl percent
    0x2800, // cmp r0, #0
    0xd102, // bne some
    0x2c00, // cmp r4, #0
    0xd000, // beq some
    0x2001, // mov r0, #1
    // some: 0x68
    0x0005, // mov r5, r0
    0x4b2a, // ldr r3, =next of experience
    0x4718, // bx r3
    // hit: 0x6e
    0x0600, // lsl r0, r0, #24
    0x4920, // ldr r1, =hit_bonus
    0xd000, // beq own hit
    0x4920, // ldr r1, =enemy_hit_bonus
    // own hit: 0x76
    0x1860, // add r0, r4, r1
    0xf000, 0xf82c, // bl chance
    0x0005, // mov r5, r0
    0x4b26, // ldr r3, =next of a hit
    0x4718, // bx r3
    // critical: 0x82
    0x0005, // mov r5, r0
    0x4649, // mov r1, r9
    0x6808, // ldr r0, [r1]
    0x6800, // ldr r0, [r0]
    0x4b21, // ldr r3, =is an enemy
    0xf000, 0xf829, // bl go
    0x2800, // cmp r0, #0
    0x491a, // ldr r1, =critical_bonus
    0xd000, // beq own blow
    0x491a, // ldr r1, =enemy_critical_bonus
    // own blow: 0x98
    0x1868, // add r0, r5, r1
    0xf000, 0xf81b, // bl chance
    0x0005, // mov r5, r0
    0x4649, // mov r1, r9
    0x6808, // ldr r0, [r1]
    0x6800, // ldr r0, [r0]
    0x4b1d, // ldr r3, =next of a critical
    0x4718, // bx r3
    // level: 0xaa
    0x4916, // ldr r1, =enemy_level
    0x1844, // add r4, r0, r1
    0x2c01, // cmp r4, #1
    0xda00, // bge one
    0x2401, // mov r4, #1
    // one: 0xb4
    0x2c32, // cmp r4, #50
    0xdd00, // ble fifty
    0x2432, // mov r4, #50
    // fifty: 0xba
    0x4b19, // ldr r3, =random number
    0xf000, 0xf811, // bl go
    0x4b18, // ldr r3, =next of a level
    0x4718, // bx r3
    // percent: 0xc4
    0xb500, // push {lr}
    0x4348, // mul r0, r1
    0x2164, // mov r1, #100
    0x4b17, // ldr r3, =divide
    0xf000, 0xf809, // bl go
    0xbc08, // pop {r3}
    0x4718, // bx r3
    // chance: 0xd4
    0x2800, // cmp r0, #0
    0xda00, // bge not below
    0x2000, // mov r0, #0
    // not below: 0xda
    0x2864, // cmp r0, #100
    0xdd00, // ble not above
    0x2064, // mov r0, #100
    // not above: 0xe0
    0x4770, // bx lr
    // go: 0xe2
    0x4718, // bx r3
];

#[cfg(test)]
#[path = "rule_assets_tests.rs"]
mod tests;
