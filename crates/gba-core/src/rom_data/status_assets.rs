//! Editable rules between statuses and what happens to a unit: which statuses stop an action or a
//! reaction, and which ones it removes. Format and rules: docs/asset_pack.md.
use super::metadata12::{Metadata12, RECORD_BYTES, SOURCE_OFFSET};
use super::record_assets::{changed_runs, EFFECT_ACTIONS};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-status-rules-1";

/// The bits of the six live status bytes of a unit, from +0xE8.
pub const STATUSES: [&str; 44] = [
    "knocked_out", "quicken", "auto_life", "regen", "astra", "reflect", "petrify", "berserk",
    "frog", "poison", "blind", "zombie", "conceal", "defend", "boost", "hibernate",
    "advice", "mow_down", "morph", "cover", "doom", "haste", "slow", "stop",
    "shell", "protect", "sleep", "silence", "confuse", "charm", "immobilize", "disable",
    "addle", "expert_guard", "speed_down", "attack_up", "attack_down", "magic_up", "magic_down", "defense_up",
    "defense_down", "resistance_up", "resistance_down", "control",
];
/// Rows after the actions: the code of the last action reads the first row of the reactions' table,
/// and no reaction has number 0.
const FIRST_REACTION: usize = 93;
pub(super) const REACTIONS: [&str; 15] = [
    "last_quicken", "last_haste", "last_berserk", "catch", "reflex", "block_arrows", "strikeback", "counter",
    "return_fire", "bonecrusher", "return_magic", "dragonheart", "damage_to_mp", "auto_regen", "absorb_mp",
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped_by: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removes: Option<Vec<String>>,
}
/// Content of the file. Absent rules and lists keep their original value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct StatusRules {
    pub actions: BTreeMap<String, Rule>,
    pub reactions: BTreeMap<String, Rule>,
}

/// Rows of the table with the word of each one.
fn actions() -> impl Iterator<Item = (usize, &'static str)> {
    // The row of `none` is empty and never used.
    EFFECT_ACTIONS.iter().skip(1).map(|(id, name)| (*id as usize, *name))
}
fn reactions() -> impl Iterator<Item = (usize, &'static str)> {
    REACTIONS.iter().enumerate().map(|(i, name)| (FIRST_REACTION + i, *name))
}

/// Two bits for each status: the action goes on although the unit has it, and the action removes it.
const GOES_ON: usize = 0;
const REMOVES: usize = 1;
fn bit(record: &[u8], status: usize, which: usize) -> bool {
    let at = status * 2 + which;
    record[at / 8] >> (at % 8) & 1 != 0
}
fn set(record: &mut [u8], which: usize, value: impl Fn(&str) -> bool) {
    for (status, name) in STATUSES.iter().enumerate() {
        let at = status * 2 + which;
        record[at / 8] = record[at / 8] & !(1 << (at % 8)) | u8::from(value(name)) << (at % 8);
    }
}

pub fn export(table: &Metadata12) -> StatusRules {
    let source = table.source_bytes();
    let rule = |(row, name): (usize, &str)| {
        let record = &source[row * RECORD_BYTES..][..RECORD_BYTES];
        let list = |which, on| {
            let statuses = STATUSES.iter().enumerate().filter(|(status, _)| bit(record, *status, which) == on);
            Some(statuses.map(|(_, name)| name.to_string()).collect())
        };
        (name.to_string(), Rule { stopped_by: list(GOES_ON, false), removes: list(REMOVES, true) })
    };
    StatusRules { actions: actions().map(rule).collect(), reactions: reactions().map(rule).collect() }
}

pub fn build(table: &Metadata12, edits: &StatusRules) -> Result<Vec<Segment>, Vec<String>> {
    let source = table.source_bytes();
    let mut edited = source.clone();
    let mut errors = Vec::new();
    let rows: [(&str, &BTreeMap<String, Rule>, BTreeMap<&str, usize>); 2] = [
        ("actions", &edits.actions, actions().map(|(row, name)| (name, row)).collect()),
        ("reactions", &edits.reactions, reactions().map(|(row, name)| (name, row)).collect()),
    ];
    for (group, rules, rows) in rows {
        for (name, rule) in rules {
            let place = format!("data/status_rules.json {group}/{name}");
            let Some(row) = rows.get(name.as_str()) else {
                let known: Vec<_> = rows.keys().copied().collect();
                errors.push(format!("{place}: must be one of {}", known.join(", ")));
                continue;
            };
            let record = &mut edited[row * RECORD_BYTES..][..RECORD_BYTES];
            for (field, list, which) in [("stopped_by", &rule.stopped_by, GOES_ON), ("removes", &rule.removes, REMOVES)] {
                let Some(list) = list else { continue };
                if let Some(wrong) = list.iter().find(|status| !STATUSES.contains(&status.as_str())) {
                    errors.push(format!("{place}: {field} has {wrong:?}; the statuses are {}", STATUSES.join(", ")));
                    continue;
                }
                set(record, which, |status| list.iter().any(|s| s == status) == (which == REMOVES));
            }
        }
    }
    if errors.is_empty() { Ok(changed_runs(SOURCE_OFFSET, &source, &edited)) } else { Err(errors) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires FFTA_STATE_TEST_ROM"]
    fn original_rules_round_trip() {
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let table = super::super::metadata12::Catalog::from_rom(&rom).unwrap().decoded;
        let rules = export(&table);
        assert_eq!((rules.actions.len(), rules.reactions.len()), (91, 15));
        assert_eq!(build(&table, &rules), Ok(vec![]));
        let list = |words: &[&str]| Some(words.iter().map(|w| w.to_string()).collect::<Vec<_>>());
        assert_eq!(rules.actions["poison"], Rule { stopped_by: list(&["knocked_out", "petrify"]), removes: list(&["astra", "conceal"]) });
        assert_eq!(rules.actions["cure_petrify"].removes, list(&["petrify", "conceal"]));
        assert_eq!(rules.reactions["counter"].removes, list(&["conceal", "boost"]));

        let edit = |group: &str, rule: &str, value: Rule| {
            let rules = BTreeMap::from([(rule.to_string(), value)]);
            build(&table, &match group {
                "actions" => StatusRules { actions: rules, ..Default::default() },
                _ => StatusRules { reactions: rules, ..Default::default() },
            })
        };
        // Poison also removes regen, the fourth status: bit 7 of the first byte.
        let removes = Rule { removes: list(&["regen", "astra", "conceal"]), ..Default::default() };
        let start = SOURCE_OFFSET + 61 * RECORD_BYTES as u32;
        assert_eq!(edit("actions", "poison", removes), Ok(vec![Segment { offset: start, bytes: vec![0xd4] }]));
        let never = Rule { stopped_by: list(&[]), ..Default::default() };
        assert_eq!(edit("actions", "poison", never.clone()).unwrap()[0], Segment { offset: start, bytes: vec![0x55, 0x57] });
        let counter = edit("reactions", "counter", never.clone()).unwrap();
        assert_eq!(counter[0].offset, SOURCE_OFFSET + 100 * RECORD_BYTES as u32);
        assert!(edit("actions", "counter", never).unwrap_err()[0].contains("must be one of abate, "));
        let wrong = Rule { stopped_by: list(&["stun"]), ..Default::default() };
        assert!(edit("actions", "poison", wrong).unwrap_err()[0].contains("stopped_by has \"stun\""));
    }
}
