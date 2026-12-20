//! Editable numbers of the rules: rewards, experience, chances, damage, healing, the cost of a turn,
//! MP and the level of enemies.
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
    /// Percentages of the HP that blows and abilities take.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_damage: Option<i32>,
    /// MP that come back when a turn starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_mp: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_turn_mp: Option<i32>,
    /// Percentages of the judge points for a defeat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub judge_points: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_judge_points: Option<i32>,
    /// Percentages of the HP that blows and abilities give back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub healing: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_healing: Option<i32>,
    /// Percentages of what Regen gives and Poison takes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regen: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_regen: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poison: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_poison: Option<i32>,
    /// Charge that a turn takes, and what a move and an action add. A unit acts again at 1000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_cost: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_turn_cost: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_cost: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_move_cost: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_cost: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_action_cost: Option<i32>,
    /// Percentages of the HP that a fall takes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fall_damage: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_fall_damage: Option<i32>,
}

struct Rule {
    name: &'static str,
    original: i32,
    least: i32,
    most: i32,
    places: &'static [usize],
}
const fn rule(name: &'static str, original: i32, least: i32, most: i32, places: &'static [usize]) -> Rule {
    Rule { name, original, least, most, places }
}
pub const COUNT: usize = RULES.len();
/// In the order of the fields and of the words that the routine reads.
const RULES: [Rule; 29] = [
    rule("mission_gil", 100, 0, MOST_PERCENT, &[0]),
    rule("mission_ap", 100, 0, MOST_PERCENT, &[0]),
    rule("experience", 100, 0, MOST_PERCENT, &[1]),
    rule("enemy_experience", 100, 0, MOST_PERCENT, &[1]),
    rule("hit_bonus", 10, -100, 100, &[2, 7]),
    rule("enemy_hit_bonus", 0, -100, 100, &[2, 7]),
    rule("critical_bonus", 0, -100, 100, &[3]),
    rule("enemy_critical_bonus", 0, -100, 100, &[3]),
    rule("enemy_level", 0, -49, 49, &[4]),
    rule("damage", 100, 0, MOST_PERCENT, &[5, 6]),
    rule("enemy_damage", 100, 0, MOST_PERCENT, &[5, 6]),
    rule("turn_mp", 5, 0, 999, &[8]),
    rule("enemy_turn_mp", 5, 0, 999, &[8]),
    rule("judge_points", 100, 0, MOST_PERCENT, &[9]),
    rule("enemy_judge_points", 100, 0, MOST_PERCENT, &[9]),
    rule("healing", 100, 0, MOST_PERCENT, &[5, 6]),
    rule("enemy_healing", 100, 0, MOST_PERCENT, &[5, 6]),
    rule("regen", 100, 0, MOST_PERCENT, &[12]),
    rule("enemy_regen", 100, 0, MOST_PERCENT, &[12]),
    rule("poison", 100, 0, MOST_PERCENT, &[13]),
    rule("enemy_poison", 100, 0, MOST_PERCENT, &[13]),
    rule("turn_cost", 500, 100, 1000, &[10]),
    rule("enemy_turn_cost", 500, 100, 1000, &[10]),
    rule("move_cost", 200, 0, 1000, &[10]),
    rule("enemy_move_cost", 200, 0, 1000, &[10]),
    rule("action_cost", 300, 0, 1000, &[11]),
    rule("enemy_action_cost", 300, 0, 1000, &[11]),
    rule("fall_damage", 100, 0, MOST_PERCENT, &[14]),
    rule("enemy_fall_damage", 100, 0, MOST_PERCENT, &[14]),
];

/// A place of the original code: its offset and the part of the routine it leads to. The routine
/// does what the replaced instructions did. No jump of the original code leads between them.
const PLACES: [(u32, u32); 15] = [
    (0x0004_88bc, 0x00), // the gil and AP of a mission or battle, before they are shown
    (0x0013_22d6, 0x34), // the experience of an action, from the two levels
    (0x000a_5f74, 0x6e), // the chance to hit
    (0x000a_6014, 0x82), // the chance of a critical blow
    (0x000c_d38c, 0xaa), // the average level of the clan for a new unit
    (0x0013_3ec4, 0xc4), // the damage of a blow
    (0x0013_57c8, 0xd8), // the amount of an effect
    (0x000a_6716, 0xf8), // the chance of an effect
    (0x0009_67ae, 0x10c), // the MP at the start of a turn
    (0x000b_f38e, 0x12a), // the judge points of an action
    (0x000a_301a, 0x16e), // the charge that a turn took, and whether the unit moved
    (0x000a_3028, 0x19a), // whether the unit acted
    (0x000a_2a46, 0x1b4), // the HP of Regen
    (0x000a_2bf8, 0x1d6), // the HP of Poison
    (0x0013_401a, 0x1f6), // the HP of a fall, from the maximum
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
            self.damage,
            self.enemy_damage,
            self.turn_mp,
            self.enemy_turn_mp,
            self.judge_points,
            self.enemy_judge_points,
            self.healing,
            self.enemy_healing,
            self.regen,
            self.enemy_regen,
            self.poison,
            self.enemy_poison,
            self.turn_cost,
            self.enemy_turn_cost,
            self.move_cost,
            self.enemy_move_cost,
            self.action_cost,
            self.enemy_action_cost,
            self.fall_damage,
            self.enemy_fall_damage,
        ]
    }
}

pub fn export() -> Rules {
    let values = RULES.iter().map(|rule| (rule.name.to_string(), rule.original.into()));
    serde_json::from_value(serde_json::Value::Object(values.collect())).expect("each rule is a field")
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
        rule.places.iter().for_each(|&place| places[place] |= value != rule.original);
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
const WORDS: [u32; 23] = [
    999_999,     // most gil
    0x0804_88c5, // next of a reward
    0x080c_bb99, // is an enemy
    0x0813_22e9, // next of experience
    0x080a_5f8b, // next of a hit
    0x080a_601d, // next of a critical
    0x0800_2869, // random number
    0x080c_d397, // next of a level
    0x0814_607d, // divide
    999,         // most damage
    0x0813_2fe1, // kind of effect
    0x0813_3ecd, // next of a strike
    0x0813_57d1, // next of an amount
    0x080a_6725, // next of an ability
    0x0809_67b9, // next of a turn
    0x080b_f399, // next of judge points
    500,         // original cost of a turn
    0x080a_3025, // next of a move
    0x080a_3033, // next of the turn costs
    0x0800_2895, // a scratch word
    0x080a_2a53, // next of regen
    0x080a_2c03, // next of poison
    0x0813_402f, // next of a fall
];

#[rustfmt::skip]
const ROUTINE: [u16; 340] = [
    // reward: 0x0
    0xb401, // push {r0}
    0x6828, // ldr r0, [r5]
    0x49a8, // ldr r1, =mission_gil
    0xf000, 0xf93e, // bl percent
    0x49c4, // ldr r1, =most gil
    0x4288, // cmp r0, r1
    0xd900, // bls gil
    0x0008, // mov r0, r1
    // gil: 0x12
    0x6028, // str r0, [r5]
    0x8820, // ldrh r0, [r4]
    0x49a5, // ldr r1, =mission_ap
    0xf000, 0xf935, // bl percent
    0x2863, // cmp r0, #99
    0xd900, // bls ap
    0x2063, // mov r0, #99
    // ap: 0x22
    0x8020, // strh r0, [r4]
    0xbc01, // pop {r0}
    0x0600, // lsl r0, r0, #24
    0x0e00, // lsr r0, r0, #24
    0x4bbd, // ldr r3, =next of a reward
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
    0x4bb6, // ldr r3, =is an enemy
    0xf000, 0xf92b, // bl go
    0x2800, // cmp r0, #0
    0x4997, // ldr r1, =experience of the clan
    0xd000, // beq clan
    0x4997, // ldr r1, =enemy_experience
    // clan: 0x56
    0x0020, // mov r0, r4
    0x000c, // mov r4, r1
    0xf000, 0xf914, // bl percent
    0x2800, // cmp r0, #0
    0xd102, // bne some
    0x2c00, // cmp r4, #0
    0xd000, // beq some
    0x2001, // mov r0, #1
    // some: 0x68
    0x0005, // mov r5, r0
    0x4baf, // ldr r3, =next of experience
    0x4718, // bx r3
    // hit: 0x6e
    0x0600, // lsl r0, r0, #24
    0x4991, // ldr r1, =hit_bonus
    0xd000, // beq own hit
    0x4991, // ldr r1, =enemy_hit_bonus
    // own hit: 0x76
    0x1860, // add r0, r4, r1
    0xf000, 0xf90d, // bl chance
    0x0005, // mov r5, r0
    0x4bab, // ldr r3, =next of a hit
    0x4718, // bx r3
    // critical: 0x82
    0x0005, // mov r5, r0
    0x4649, // mov r1, r9
    0x6808, // ldr r0, [r1]
    0x6800, // ldr r0, [r0]
    0x4ba6, // ldr r3, =is an enemy
    0xf000, 0xf90a, // bl go
    0x2800, // cmp r0, #0
    0x498b, // ldr r1, =critical_bonus
    0xd000, // beq own blow
    0x498b, // ldr r1, =enemy_critical_bonus
    // own blow: 0x98
    0x1868, // add r0, r5, r1
    0xf000, 0xf8fc, // bl chance
    0x0005, // mov r5, r0
    0x4649, // mov r1, r9
    0x6808, // ldr r0, [r1]
    0x6800, // ldr r0, [r0]
    0x4ba2, // ldr r3, =next of a critical
    0x4718, // bx r3
    // level: 0xaa
    0x4987, // ldr r1, =enemy_level
    0x1844, // add r4, r0, r1
    0x2c01, // cmp r4, #1
    0xda00, // bge one
    0x2401, // mov r4, #1
    // one: 0xb4
    0x2c32, // cmp r4, #50
    0xdd00, // ble fifty
    0x2432, // mov r4, #50
    // fifty: 0xba
    0x4b9e, // ldr r3, =random number
    0xf000, 0xf8f2, // bl go
    0x4b9d, // ldr r3, =next of a level
    0x4718, // bx r3
    // strike: 0xc4
    0x0004, // mov r4, r0
    0x0030, // mov r0, r6
    0xf000, 0xf8b4, // bl harm
    0x0030, // mov r0, r6
    0x4b9e, // ldr r3, =next of a strike
    0x2c00, // cmp r4, #0
    0xdc00, // bgt struck
    0x3314, // add r3, #20
    // struck: 0xd6
    0x4718, // bx r3
    // amount: 0xd8
    0x4344, // mul r4, r0
    0x4b9a, // ldr r3, =kind of effect
    0xf000, 0xf8e2, // bl go
    0x0600, // lsl r0, r0, #24
    0x0e00, // lsr r0, r0, #24
    0x2801, // cmp r0, #1
    0xd104, // bne not HP
    0xb401, // push {r0}
    0x6828, // ldr r0, [r5]
    0xf000, 0xf8a2, // bl harm
    0xbc01, // pop {r0}
    // not HP: 0xf2
    0x0600, // lsl r0, r0, #24
    0x4b95, // ldr r3, =next of an amount
    0x4718, // bx r3
    // ability: 0xf8
    0x0600, // lsl r0, r0, #24
    0x496f, // ldr r1, =hit_bonus
    0xd000, // beq own ability
    0x496f, // ldr r1, =enemy_hit_bonus
    // own ability: 0x100
    0x1860, // add r0, r4, r1
    0xf000, 0xf8c8, // bl chance
    0x0004, // mov r4, r0
    0x4b91, // ldr r3, =next of an ability
    0x4718, // bx r3
    // turn: 0x10c
    0x0004, // mov r4, r0
    0x4643, // mov r3, r8
    0x6858, // ldr r0, [r3, #4]
    0x6800, // ldr r0, [r0]
    0x4b83, // ldr r3, =is an enemy
    0xf000, 0xf8c5, // bl go
    0x2800, // cmp r0, #0
    0x496d, // ldr r1, =turn_mp
    0xd000, // beq own turn
    0x496d, // ldr r1, =enemy_turn_mp
    // own turn: 0x122
    0x1864, // add r4, r4, r1
    0x0424, // lsl r4, r4, #16
    0x4b8b, // ldr r3, =next of a turn
    0x4718, // bx r3
    // judge points: 0x12a
    0xb4b0, // push {r4, r5, r7}
    0x0035, // mov r5, r6
    0x0030, // mov r0, r6
    0x306e, // add r0, #110
    0x7807, // ldrb r7, [r0]
    // each: 0x134
    0x2f00, // cmp r7, #0
    0xd012, // beq all
    0x6828, // ldr r0, [r5]
    0x6800, // ldr r0, [r0]
    0x4b79, // ldr r3, =is an enemy
    0xf000, 0xf8b1, // bl go
    0x2800, // cmp r0, #0
    0x4965, // ldr r1, =judge_points
    0xd000, // beq own points
    0x4965, // ldr r1, =enemy_judge_points
    // own points: 0x14a
    0x7928, // ldrb r0, [r5, #4]
    0xf000, 0xf89b, // bl percent
    0x280a, // cmp r0, #10
    0xd900, // bls ten
    0x200a, // mov r0, #10
    // ten: 0x156
    0x7128, // strb r0, [r5, #4]
    0x3508, // add r5, #8
    0x3f01, // sub r7, #1
    0xe7ea, // b each
    // all: 0x15e
    0xbcb0, // pop {r4, r5, r7}
    0x0030, // mov r0, r6
    0x306e, // add r0, #110
    0x2178, // mov r1, #120
    0x1989, // add r1, r1, r6
    0x468a, // mov r10, r1
    0x4b7b, // ldr r3, =next of judge points
    0x4718, // bx r3
    // moved: 0x16e
    0x0600, // lsl r0, r0, #24
    0xb401, // push {r0}
    0x0028, // mov r0, r5
    0x4b6b, // ldr r3, =is an enemy
    0xf000, 0xf895, // bl go
    0x2800, // cmp r0, #0
    0x495f, // ldr r1, =turn_cost
    0x4a61, // ldr r2, =move_cost
    0xd001, // beq own move
    0x495f, // ldr r1, =enemy_turn_cost
    0x4a60, // ldr r2, =enemy_move_cost
    // own move: 0x186
    0xbc01, // pop {r0}
    0x1a64, // sub r4, r4, r1
    0x4974, // ldr r1, =original cost of a turn
    0x1864, // add r4, r4, r1
    0x2800, // cmp r0, #0
    0xd000, // beq stayed
    0x1aa4, // sub r4, r4, r2
    // stayed: 0x194
    0x2004, // mov r0, #4
    0x4b72, // ldr r3, =next of a move
    0x4718, // bx r3
    // acted: 0x19a
    0x0600, // lsl r0, r0, #24
    0xd008, // beq did nothing
    0x0028, // mov r0, r5
    0x4b60, // ldr r3, =is an enemy
    0xf000, 0xf87f, // bl go
    0x2800, // cmp r0, #0
    0x4958, // ldr r1, =action_cost
    0xd000, // beq own action
    0x4958, // ldr r1, =enemy_action_cost
    // own action: 0x1ae
    0x1a64, // sub r4, r4, r1
    // did nothing: 0x1b0
    0x4b6c, // ldr r3, =next of the turn costs
    0x4718, // bx r3
    // regen: 0x1b4
    0x0004, // mov r4, r0
    0xf000, 0xf834, // bl sufferer
    0x494c, // ldr r1, =regen
    0xd000, // beq own regen
    0x494c, // ldr r1, =enemy_regen
    // own regen: 0x1c0
    0xf000, 0xf84f, // bl share
    0x4240, // neg r0, r0
    0x003d, // mov r5, r7
    0x355c, // add r5, #92
    0x8028, // strh r0, [r5]
    0x4b66, // ldr r3, =a scratch word
    0xf000, 0xf869, // bl go
    0x4b66, // ldr r3, =next of regen
    0x4718, // bx r3
    // poison: 0x1d6
    0x0004, // mov r4, r0
    0xf000, 0xf823, // bl sufferer
    0x4945, // ldr r1, =poison
    0xd000, // beq own poison
    0x4945, // ldr r1, =enemy_poison
    // own poison: 0x1e2
    0xf000, 0xf83e, // bl share
    0x003c, // mov r4, r7
    0x345e, // add r4, #94
    0x8020, // strh r0, [r4]
    0x4b5e, // ldr r3, =a scratch word
    0xf000, 0xf859, // bl go
    0x4b5f, // ldr r3, =next of poison
    0x4718, // bx r3
    // fall: 0x1f6
    0x0001, // mov r1, r0
    0x2003, // mov r0, #3
    0x5620, // ldrsb r0, [r4, r0]
    0x2800, // cmp r0, #0
    0xda00, // bge jump
    0x4240, // neg r0, r0
    // jump: 0x202
    0x1a34, // sub r4, r6, r0
    0x434c, // mul r4, r1
    0x0364, // lsl r4, r4, #13
    0x1424, // asr r4, r4, #16
    0x0028, // mov r0, r5
    0x4b45, // ldr r3, =is an enemy
    0xf000, 0xf849, // bl go
    0x2800, // cmp r0, #0
    0x493f, // ldr r1, =fall_damage
    0xd000, // beq own fall
    0x493f, // ldr r1, =enemy_fall_damage
    // own fall: 0x21a
    0xf000, 0xf822, // bl share
    0x4b55, // ldr r3, =next of a fall
    0x4718, // bx r3
    // sufferer: 0x222
    0xb500, // push {lr}
    0x6838, // ldr r0, [r7]
    0x6800, // ldr r0, [r0]
    0x4b3e, // ldr r3, =is an enemy
    0xf000, 0xf83b, // bl go
    0xbc08, // pop {r3}
    0x2800, // cmp r0, #0
    0x4718, // bx r3
    // harm: 0x234
    0xb500, // push {lr}
    0x4b3b, // ldr r3, =is an enemy
    0xf000, 0xf834, // bl go
    0x2800, // cmp r0, #0
    0x4923, // ldr r1, =damage
    0x4a28, // ldr r2, =healing
    0xd001, // beq own harm
    0x4922, // ldr r1, =enemy_damage
    0x4a28, // ldr r2, =enemy_healing
    // own harm: 0x248
    0x2c00, // cmp r4, #0
    0xda05, // bge takes
    0x4264, // neg r4, r4
    0x0011, // mov r1, r2
    0xf000, 0xf807, // bl share
    0x4240, // neg r0, r0
    0xe001, // b harmed
    // takes: 0x258
    0xf000, 0xf803, // bl share
    // harmed: 0x25c
    0x0004, // mov r4, r0
    0xbc08, // pop {r3}
    0x4718, // bx r3
    // share: 0x262
    0xb500, // push {lr}
    0x0020, // mov r0, r4
    0x000c, // mov r4, r1
    0x2800, // cmp r0, #0
    0xd00a, // beq whole
    0xf000, 0xf80b, // bl percent
    0x2800, // cmp r0, #0
    0xd102, // bne some share
    0x2c00, // cmp r4, #0
    0xd000, // beq some share
    0x2001, // mov r0, #1
    // some share: 0x27a
    0x4931, // ldr r1, =most damage
    0x4288, // cmp r0, r1
    0xd900, // bls whole
    0x0008, // mov r0, r1
    // whole: 0x282
    0xbc08, // pop {r3}
    0x4718, // bx r3
    // percent: 0x286
    0xb500, // push {lr}
    0x4348, // mul r0, r1
    0x2164, // mov r1, #100
    0x4b2b, // ldr r3, =divide
    0xf000, 0xf809, // bl go
    0xbc08, // pop {r3}
    0x4718, // bx r3
    // chance: 0x296
    0x2800, // cmp r0, #0
    0xda00, // bge not below
    0x2000, // mov r0, #0
    // not below: 0x29c
    0x2864, // cmp r0, #100
    0xdd00, // ble not above
    0x2064, // mov r0, #100
    // not above: 0x2a2
    0x4770, // bx lr
    // go: 0x2a4
    0x4718, // bx r3
    0x46c0, // nop
];

#[cfg(test)]
#[path = "rule_assets_tests.rs"]
mod tests;
