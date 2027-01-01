//! Editable recruits: who can ask to join after a mission. Format and rules: docs/asset_pack.md.
use super::ability_assets::{AbilityLists, Names};
use super::{battle_assets::{AddedCharacter, PagedOpponent}, metadata14::{FIRST_AUTHORED_ID, LAST_AUTHORED_ID, LAST_BYTE_NAME_ID, LAST_DIRECT_AUTHORED_ID, PORTRAIT_SELECTOR_LAST_ID, PagedCharacters, RECRUIT_CANDIDATE, RECRUIT_REQUEST}};
use super::record_assets::{RECRUITS, changed_runs};
use crate::asset_pack::Segment;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-recruits-1";
/// Candidates drawn by 080D5F3C. The last row of a list has kind 0: nobody.
pub const SOURCE: u32 = 0x6e_92dc;
const RECORD_BYTES: usize = 12;
const RECORD_COUNT: usize = 160;
const MAX_CANDIDATES: usize = 9999;
const CHANCE: usize = 0;
const LEVEL: usize = 1;
const KIND: usize = 2;
const JOB: usize = 3;
const ABILITIES: std::ops::Range<usize> = 4..8;
/// The game takes it from the level.
const LEVEL_BIAS: i16 = 3;
const LEVELS: std::ops::RangeInclusive<i16> = -3..=99;
const ORDINARY: u8 = 1;
/// The code gives everything of the characters from here on.
const FIRST_OF_STORY: u8 = 150;
/// Jobs of the five races.
const JOBS: std::ops::RangeInclusive<u8> = 2..=43;
/// Abilities that fit in the unit the game prepares.
const MOST_ROWS: usize = 160;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Candidate {
    /// Name of the original job, for reading only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Percentage. What is left of 100 is for nobody.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chance: Option<u8>,
    /// `none`, or somebody who can only join once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job: Option<u8>,
    /// Difference from the average level of the clan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i16>,
    /// What they already know, at most two.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abilities: Option<Vec<String>>,
    /// Five equipment slots, in battle-template order. Zero leaves a slot empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equipment: Option<[u16; 5]>,
}
const LOADOUT_BYTES: usize = 32;
pub type Loadouts = BTreeMap<u32, [u8; LOADOUT_BYTES]>;
pub struct CompiledRecruits {
    pub segments: Vec<Segment>,
    pub loadouts: Loadouts,
    pub candidates: BTreeMap<u32, u16>,
}
/// Content of the file: the candidates of each list by number, from `01`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Recruits {
    pub lists: BTreeMap<String, BTreeMap<String, Candidate>>,
}

/// A list and its first row. The others of `recruit` in a mission have no candidates of their own.
fn lists() -> impl Iterator<Item = (usize, &'static str)> {
    RECRUITS.iter().filter(|list| list.0 > 1).map(|list| (list.0 as usize, list.1))
}
/// The characters have the number of their own list.
fn characters() -> impl Iterator<Item = (u8, &'static str)> {
    lists().filter(|list| list.0 >= 138).map(|(row, name)| (row as u8, name))
}

/// The exact EUR recruit table uses no candidate kind in 160 through 254.
const FIRST_AUTHORED_KIND: u8 = 160;
/// Unused EUR candidate kind. The job byte carries an extended character ID.
const EXTENDED_AUTHORED_KIND: u8 = 159;
const PAGED_AUTHORED_KIND: u8 = 255;
const AUTHORED_DISPATCH: u32 = 0x0d_5fd4;
const LIST_BASE: u32 = 0x0d_5fa4;
pub(crate) const AUTHORED_CODE_CHANGE: (u32, std::ops::Range<u32>) =
    (AUTHORED_DISPATCH, 0x0d_5f3c..0x0d_64e0);
pub(crate) const LIST_CODE_CHANGE: (u32, std::ops::Range<u32>) =
    (LIST_BASE, 0x0d_5f3c..0x0d_64e0);

fn redirect_lists(
    relocated: &BTreeMap<usize, u32>, extension: &mut crate::asset_pack::Extension,
    segments: &mut Vec<Segment>,
) -> Result<(), String> {
    // The guest narrows the selector to a byte before indexing the list.
    let pointers = (0..=usize::from(u8::MAX)).flat_map(|row| {
        relocated.get(&row).copied()
            .unwrap_or(0x0800_0000 + SOURCE + (row * RECORD_BYTES) as u32)
            .to_le_bytes()
    }).collect();
    let table = 0x0800_0000 + extension.add(segments, pointers)?;
    let mut code = super::thumb_asm::Asm::default();
    code.lsl(0, 6, 2);
    code.ldr_word(1, table);
    code.add3(0, 0, 1);
    code.ldr(0, 0, 0);
    code.jump(1, 0x080d_5fae);
    super::clan_roster_assets::redirect(segments, extension, LIST_BASE, 1, code)
}

/// Route selected authored candidates to the existing story-unit constructor.
/// Only the enabled character IDs may enter this route.
#[doc(hidden)]
pub fn build_authored_dispatch(
    rom: &str,
    ids: &[u8],
    capacity: u32,
    extension: &mut crate::asset_pack::Extension,
) -> Result<Vec<Segment>, String> {
    build_authored_dispatch_with_loadouts(rom, ids, capacity, &Loadouts::new(), extension)
}

pub fn build_authored_dispatch_with_loadouts(
    rom: &str,
    ids: &[u8],
    capacity: u32,
    loadouts: &Loadouts,
    extension: &mut crate::asset_pack::Extension,
) -> Result<Vec<Segment>, String> {
    build_dispatch(rom, ids, capacity, loadouts, None, extension)
}

pub fn build_paged_dispatch(
    rom: &str, ids: &[u8], capacity: u32, recruits: &CompiledRecruits, table: &PagedCharacters,
    extension: &mut crate::asset_pack::Extension,
) -> Result<Vec<Segment>, String> {
    let mut segments = Vec::new();
    let registry = table.build_pointer_registry(&recruits.candidates, extension, &mut segments)?;
    segments.extend(build_dispatch(rom, ids, capacity, &recruits.loadouts, Some(registry), extension)?);
    super::metadata14::build_clan_release(extension, &mut segments)?;
    super::metadata14::build_recruit_offer_release(extension, &mut segments)?;
    Ok(segments)
}

fn build_dispatch(
    rom: &str, ids: &[u8], capacity: u32, loadouts: &Loadouts, registry: Option<u32>,
    extension: &mut crate::asset_pack::Extension,
) -> Result<Vec<Segment>, String> {
    use crate::ffta_units::{CLAN_SLOTS, CLAN_UNITS, SLOT_STRIDE};
    use super::clan_save_assets::{CLAN_CAPACITY, NEXT_CLAN_CAPACITY, ROSTER_ALIAS};
    use super::thumb_asm::{cond, Asm};
    if rom != crate::ffta_rom::EUROPE_SHA256 {
        return Err("Authored recruits require the exact European ROM".into());
    }
    let base = match capacity {
        CLAN_SLOTS => CLAN_UNITS,
        CLAN_CAPACITY | NEXT_CLAN_CAPACITY => ROSTER_ALIAS,
        _ => return Err(format!("Unsupported clan capacity {capacity}")),
    };
    let direct_last = if ids.iter().any(|&id| id > PORTRAIT_SELECTOR_LAST_ID) {
        LAST_DIRECT_AUTHORED_ID
    } else {
        PORTRAIT_SELECTOR_LAST_ID
    };
    let extended = ids.iter().any(|&id| id > LAST_DIRECT_AUTHORED_ID);
    let last = if ids.iter().any(|&id| id > LAST_BYTE_NAME_ID) {
        LAST_AUTHORED_ID
    } else if extended {
        LAST_BYTE_NAME_ID
    } else {
        direct_last
    };
    let direct_count = direct_last - FIRST_AUTHORED_ID + 1;
    let count = last - FIRST_AUTHORED_ID + 1;
    let mut enabled = vec![0; usize::from(count)];
    for &id in ids {
        let index = id.wrapping_sub(FIRST_AUTHORED_ID) as usize;
        let slot = enabled.get_mut(index).ok_or("Invalid authored recruit ID")?;
        *slot = id;
    }

    let mut code = Asm::default();
    let stock = code.label();
    let missing = code.label();
    let scan = code.label();
    let check_clan = code.label();
    let table = code.data(enabled);
    code.code(0x4640); // mov r0, r8, the selected row
    code.ldrb(0, 0, KIND as u16);
    if let Some(registry) = registry {
        let direct = code.label();
        code.cmp(0, PAGED_AUTHORED_KIND);
        code.b_if(cond::NE, direct);
        code.ldr_word(1, RECRUIT_CANDIDATE);
        code.mov_hi(0, 8);
        code.str(0, 1, 0);
        code.ldr_word(2, RECRUIT_REQUEST);
        code.ldr_word(0, registry);
        code.str(0, 2, 0);
        code.ldr(0, 1, 0);
        code.cmp(0, 0);
        code.b_if(cond::EQ, stock);
        code.cmp(0, u8::MAX);
        code.b_if(cond::EQ, missing);
        code.copy(6, 0);
        code.b(check_clan);
        code.at(direct);
    }
    let enabled_id = code.label();
    if extended {
        let direct = code.label();
        code.cmp(0, EXTENDED_AUTHORED_KIND);
        code.b_if(cond::NE, direct);
        code.mov_hi(0, 8);
        code.ldrb(0, 0, JOB as u16);
        code.sub(0, FIRST_AUTHORED_ID);
        code.cmp(0, direct_count);
        code.b_if(cond::CC, missing);
        code.cmp(0, count - 1);
        code.b_if(cond::HI, missing);
        code.b(enabled_id);
        code.at(direct);
    }
    code.sub(0, FIRST_AUTHORED_KIND);
    code.cmp(0, direct_count - 1);
    code.b_if(cond::HI, stock);
    code.at(enabled_id);
    code.adr(1, table);
    code.ldrb_reg(6, 1, 0);
    code.cmp(6, 0);
    code.b_if(cond::EQ, missing);
    code.at(check_clan);
    code.ldr_word(1, base + 4);
    code.ldr_word(2, SLOT_STRIDE);
    code.mov(0, capacity as u8);
    code.at(scan);
    code.ldrb(3, 1, 0);
    code.cmp_reg(3, 6);
    code.b_if(cond::EQ, missing);
    code.add3(1, 1, 2);
    code.sub(0, 1);
    code.b_if(cond::NE, scan);
    code.strb(6, 4, 0);
    code.strb(0, 4, 1);
    code.strb(0, 4, 2);
    if !loadouts.is_empty() {
        let payload = code.data(loadouts.iter().flat_map(|(&address, bytes)| {
            address.to_le_bytes().into_iter().chain(bytes.iter().copied())
        }).chain([0; 4]).collect());
        let search = code.label();
        let found = code.label();
        let copy = code.label();
        let ready = code.label();
        code.adr(1, payload);
        code.mov_hi(2, 8);
        code.at(search);
        code.ldr(3, 1, 0);
        code.cmp(3, 0);
        code.b_if(cond::EQ, ready);
        code.cmp_reg(3, 2);
        code.b_if(cond::EQ, found);
        code.add(1, 4 + LOADOUT_BYTES as u8);
        code.b(search);
        code.at(found);
        // Copy equipment and learned ability bits into the ordinary descriptor.
        code.copy(2, 4);
        code.add(2, 8);
        code.add(1, 4);
        code.mov(0, LOADOUT_BYTES as u8 / 4);
        code.at(copy);
        code.ldr(3, 1, 0);
        code.str(3, 2, 0);
        code.add(1, 4);
        code.add(2, 4);
        code.sub(0, 1);
        code.b_if(cond::NE, copy);
        code.at(ready);
    }
    code.jump(0, 0x080d_63f8);
    code.at(missing);
    code.jump(0, 0x080d_5f8e);

    code.at(stock);
    code.copy(0, 6);
    code.sub(0, FIRST_OF_STORY);
    code.cmp(0, 8);
    let ordinary = code.label();
    code.b_if(cond::HI, ordinary);
    code.lsl(0, 0, 2);
    code.ldr_word(1, 0x080d_5fe8);
    code.jump(3, 0x080d_5fdc);
    code.at(ordinary);
    code.jump(0, 0x080d_62d4);

    let mut segments = Vec::new();
    let target = 0x0800_0000 + extension.add(&mut segments, code.finish()?)?;
    let mut entry = Asm::default();
    entry.jump(1, target);
    segments.push(Segment { offset: AUTHORED_DISPATCH, bytes: entry.finish()? });
    Ok(segments)
}

impl Recruits {
    pub fn authored_references(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        self.lists.iter().flat_map(|(list, candidates)| {
            candidates.iter().filter_map(move |(number, candidate)| {
                let reference = candidate.character.as_deref().filter(|name| name.contains(':'))?;
                Some((list.as_str(), number.as_str(), reference))
            })
        })
    }
}

const RACE_LOADOUT: u32 = 0x0d_6350;
pub(crate) const RACE_LOADOUT_CODE_CHANGE: (u32, std::ops::Range<u32>) =
    (RACE_LOADOUT, 0x0d_5f3c..0x0d_64e0);

/// Replace one generic candidate while keeping its original chance and level offset.
#[doc(hidden)]
pub fn build_race_candidate(
    rom: &[u8],
    list: &str,
    position: usize,
    job: u8,
    loadout: &super::race_assets::UnitLoadout,
    extension: &mut crate::asset_pack::Extension,
) -> Result<Vec<Segment>, String> {
    let place = format!("recruit {list:?} candidate {position}");
    if !(super::metadata52::RECORD_COUNT as u8..=127).contains(&job) {
        return Err(format!("{place}: expected an additional job from 116 to 127"));
    }
    let source = SOURCE as usize;
    let rows = rom.get(source..source + RECORD_COUNT * RECORD_BYTES)
        .ok_or("Missing EUR recruit table")?;
    let table = Table::new(rows)?;
    let (start, _) = lists().find(|&(_, name)| name == list)
        .ok_or_else(|| format!("{place}: unknown recruit list"))?;
    if !(1..=table.places(start)).contains(&position) {
        return Err(format!("{place}: choose an existing candidate (numbered from 1)"));
    }
    let row = start + position - 1;
    let original = table.row(row);
    if original[KIND] != ORDINARY || original[CHANCE] & 0x7f == 0 {
        return Err(format!("{place}: choose a generic candidate with a positive chance"));
    }
    let mut bytes = original.to_vec();
    bytes[JOB] = job;
    bytes[ABILITIES].fill(0);
    let offset = SOURCE + (row * RECORD_BYTES) as u32;
    let mut segments = vec![Segment { offset, bytes }];
    let payload = loadout.bytes();
    if payload.iter().any(|&byte| byte != 0) {
        use super::thumb_asm::{cond, Asm};
        let mut code = Asm::default();
        let other = code.label();
        let data = code.data(payload.to_vec());
        code.mov_hi(1, 8); // The original draw keeps the candidate pointer in r8.
        code.ldr_word(2, 0x0800_0000 + offset);
        code.cmp_reg(1, 2);
        code.b_if(cond::NE, other);
        code.adr(2, data);
        for at in (0..32).step_by(4) {
            code.ldr(3, 2, at);
            code.str(3, 4, 8 + at);
        }
        code.at(other);
        // Replay the instructions overwritten by the hook for every candidate.
        code.ldrb(0, 1, 2);
        code.sub(0, 0x8a);
        code.copy(5, 4);
        code.jump(3, 0x080d_6358);
        super::clan_roster_assets::redirect(&mut segments, extension, RACE_LOADOUT, 3, code)?;
    }
    Ok(segments)
}

/// Original rows.
pub struct Table(Vec<u8>);

impl Table {
    pub fn new(rows: &[u8]) -> Result<Self, String> {
        let table = Self(rows.to_vec());
        if rows.len() != RECORD_COUNT * RECORD_BYTES || lists().any(|(start, _)| table.places(start) == 0) {
            return Err("The dataset has another table of recruits; extract the European ROM again".into());
        }
        Ok(table)
    }
    fn row(&self, at: usize) -> &[u8] {
        &self.0[at * RECORD_BYTES..][..RECORD_BYTES]
    }
    /// Candidates of the list that starts here.
    fn places(&self, start: usize) -> usize {
        (start..RECORD_COUNT).take_while(|at| self.row(*at)[KIND] != 0).count()
    }

    pub fn export(&self, abilities: &AbilityLists) -> Result<Recruits, String> {
        let candidate = |record: &[u8]| {
            let character = characters().find(|character| character.0 == record[KIND]);
            let mut candidate = Candidate {
                chance: Some(record[CHANCE]),
                level: Some(i16::from(record[LEVEL]) - LEVEL_BIAS),
                character: Some(character.map_or("none", |character| character.1).into()),
                ..Default::default()
            };
            if record[KIND] < FIRST_OF_STORY {
                candidate.name = abilities.job_names.get(usize::from(record[JOB])).cloned();
                candidate.job = Some(record[JOB]);
                candidate.abilities = Some(known(abilities, record)?);
            }
            Ok::<_, String>(candidate)
        };
        let list = |(start, name): (usize, &str)| {
            let candidates = (0..self.places(start)).map(|at| Ok((format!("{:02}", at + 1), candidate(self.row(start + at))?)));
            Ok((name.to_string(), candidates.collect::<Result<_, String>>()?))
        };
        Ok(Recruits { lists: lists().map(list).collect::<Result<_, String>>()? })
    }

    pub fn build(&self, names: &Names, edits: &Recruits) -> Result<Vec<Segment>, Vec<String>> {
        self.build_with_characters(names, edits, &BTreeMap::new()).map(|(segments, _)| segments)
    }

    pub fn build_with_characters(
        &self, names: &Names, edits: &Recruits, characters: &BTreeMap<String, AddedCharacter>,
    ) -> Result<(Vec<Segment>, Loadouts), Vec<String>> {
        self.build_with_paged_characters(names, edits, characters, &BTreeMap::new(), None)
            .map(|build| (build.segments, build.loadouts))
    }

    pub fn build_with_paged_characters(
        &self, names: &Names, edits: &Recruits, characters: &BTreeMap<String, AddedCharacter>,
        paged: &BTreeMap<String, PagedOpponent>,
        mut extension: Option<&mut crate::asset_pack::Extension>,
    ) -> Result<CompiledRecruits, Vec<String>> {
        let mut new = self.0.clone();
        let mut errors = Vec::new();
        let mut loadouts = Loadouts::new();
        let mut logical_candidates = BTreeMap::new();
        let mut segments = Vec::new();
        let mut relocated = BTreeMap::new();
        for (list, candidates) in &edits.lists {
            let Some((start, _)) = lists().find(|known| known.1 == list) else {
                let known: Vec<_> = lists().map(|list| list.1).collect();
                errors.push(format!("data/recruits.json: there is no list {list:?}; choose from {}", known.join(", ")));
                continue;
            };
            let places = self.places(start);
            let count = candidates.keys().filter_map(|key| key.parse::<usize>().ok())
                .filter(|&n| n <= MAX_CANDIDATES).max().unwrap_or(0).max(places);
            let mut rows = self.0[start * RECORD_BYTES..(start + places) * RECORD_BYTES].to_vec();
            rows.resize((count + 1) * RECORD_BYTES, 0);
            let mut payloads = BTreeMap::new();
            let mut identities = BTreeMap::new();
            for at in places + 1..=count {
                if candidates.get(&format!("{at:02}")).is_none_or(|edit| {
                    edit.chance.is_none() || edit.character.as_ref().is_none_or(|name| !name.contains(':'))
                }) {
                    errors.push(format!("data/recruits.json {list} {at:02}: appended candidates need a qualified character and chance, with no gaps"));
                    break;
                }
            }
            for (key, edit) in candidates {
                let place = format!("data/recruits.json {list} {key}");
                let Some(at) = key.parse().ok().filter(|n| (1..=count).contains(n) && format!("{n:02}") == *key) else {
                    errors.push(format!("{place}: use a candidate number from 01 through {MAX_CANDIDATES}"));
                    continue;
                };
                let offset = (at - 1) * RECORD_BYTES;
                let reference = edit.character.as_ref();
                let logical = reference.and_then(|reference| paged.get(reference));
                let job = logical.map(|definition| AddedCharacter { id: 0, base_job: definition.base_job, job: definition.job });
                let character = reference.and_then(|reference| characters.get(reference)).or(job.as_ref());
                match loadout(names, edit, character) {
                    Ok(Some(payload)) => { payloads.insert(offset, payload); }
                    Ok(None) => {}
                    Err(error) => errors.push(format!("{place}: {error}")),
                }
                match change(names, &rows[offset..offset + RECORD_BYTES], edit, characters, logical.is_some()) {
                    Ok(record) => {
                        rows[offset..offset + RECORD_BYTES].copy_from_slice(&record);
                        if let Some(logical) = logical {
                            identities.insert(offset, logical.logical_id);
                        }
                    }
                    Err(problems) => errors.extend(problems.into_iter().map(|e| format!("{place}: {e}"))),
                }
            }
            let chances: u32 = rows.chunks_exact(RECORD_BYTES).take(count).map(|row| u32::from(row[CHANCE])).sum();
            if chances > 100 {
                errors.push(format!("data/recruits.json {list}: the chances make {chances}; they can make 100 at most"));
                continue;
            }
            rows[count * RECORD_BYTES] = (100 - chances) as u8;
            let base = if count > places {
                let Some(extension) = extension.as_deref_mut() else {
                    errors.push(format!("data/recruits.json {list}: appended candidates require an asset pack"));
                    continue;
                };
                let base = 0x0800_0000 + extension.add(&mut segments, rows).map_err(|error| vec![error])?;
                relocated.insert(start, base);
                base
            } else {
                let offset = start * RECORD_BYTES;
                let candidate_bytes = places * RECORD_BYTES;
                new[offset..offset + candidate_bytes].copy_from_slice(&rows[..candidate_bytes]);
                new[offset + candidate_bytes] = rows[candidate_bytes];
                0x0800_0000 + SOURCE + offset as u32
            };
            loadouts.extend(payloads.into_iter().map(|(offset, payload)| (base + offset as u32, payload)));
            logical_candidates.extend(identities.into_iter().map(|(offset, id)| (base + offset as u32, id)));
        }
        if errors.is_empty() {
            if let Some(extension) = extension.filter(|_| !relocated.is_empty()) {
                redirect_lists(&relocated, extension, &mut segments).map_err(|error| vec![error])?;
            }
            segments.extend(changed_runs(SOURCE, &self.0, &new));
            Ok(CompiledRecruits { segments, loadouts, candidates: logical_candidates })
        } else {
            Err(errors)
        }
    }
}

/// Rows of the abilities in the list of the race.
fn rows(record: &[u8]) -> Vec<usize> {
    record[ABILITIES].chunks(2).map(|row| u16::from_le_bytes([row[0], row[1]]).into()).filter(|row| *row != 0).collect()
}
fn known(abilities: &AbilityLists, record: &[u8]) -> Result<Vec<String>, String> {
    rows(record).into_iter().map(|row| abilities.label(abilities.race(record[JOB]), record[JOB], row, None)).collect()
}

fn loadout(names: &Names, edit: &Candidate, character: Option<&AddedCharacter>) -> Result<Option<[u8; LOADOUT_BYTES]>, String> {
    if edit.equipment.is_none() && (edit.abilities.is_none() || character.is_none()) {
        return Ok(None);
    }
    let character = character.ok_or("equipment requires a qualified authored character")?;
    let mut bytes = [0; LOADOUT_BYTES];
    if let Some(equipment) = edit.equipment {
        for (item, slot) in equipment.into_iter().zip(bytes[..10].chunks_exact_mut(2)) {
            if item > 999 {
                return Err(format!("equipment item {item} is outside 0–999"));
            }
            slot.copy_from_slice(&item.to_le_bytes());
        }
    }
    let race = names.original.race(character.base_job);
    for name in edit.abilities.iter().flatten() {
        let row = names.row(race, character.job, name, None).filter(|row| (1..=MOST_ROWS).contains(row))
            .ok_or_else(|| format!("{name:?} is not an ability of the authored character's race"))?;
        bytes[12 + (row - 1) / 8] |= 1 << ((row - 1) % 8);
    }
    Ok(Some(bytes))
}

fn change(
    names: &Names, original: &[u8], edit: &Candidate,
    characters_by_reference: &BTreeMap<String, AddedCharacter>, paged: bool,
) -> Result<Vec<u8>, Vec<String>> {
    let lists = names.original;
    let mut errors = Vec::new();
    let mut record = original.to_vec();
    let label = lists.job_names.get(usize::from(original[JOB]));
    if edit.name.as_ref().is_some_and(|name| Some(name) != label) {
        errors.push("name is only a label; use job or character".into());
    }
    match edit.chance {
        Some(chance) if chance > 100 => errors.push("chance must be a number from 0 to 100".into()),
        Some(chance) => record[CHANCE] = chance,
        None => {}
    }
    match edit.level {
        Some(level) if !LEVELS.contains(&level) => errors.push(format!("level must be a number from {} to {}", LEVELS.start(), LEVELS.end())),
        Some(level) => record[LEVEL] = (level + LEVEL_BIAS) as u8,
        None => {}
    }
    match edit.character.as_deref() {
        // The original keeps some other number for an ordinary unit.
        Some("none") if characters().all(|character| character.0 != original[KIND]) => {}
        Some("none") => record[KIND] = ORDINARY,
        Some(_) if paged => record[KIND] = PAGED_AUTHORED_KIND,
        Some(name) if name.contains(':') => {
            match characters_by_reference.get(name).map(|character| character.id) {
                Some(id) if (FIRST_AUTHORED_ID..=LAST_DIRECT_AUTHORED_ID).contains(&id) => {
                    record[KIND] = FIRST_AUTHORED_KIND + (id - FIRST_AUTHORED_ID);
                }
                Some(id) if (LAST_DIRECT_AUTHORED_ID + 1..=LAST_AUTHORED_ID).contains(&id) => {
                    record[KIND] = EXTENDED_AUTHORED_KIND;
                    record[JOB] = id;
                }
                _ => errors.push(format!("character {name:?} needs a selected mod-id:key definition")),
            }
        }
        Some(name) => match characters().find(|character| character.1 == name) {
            Some((kind, _)) => record[KIND] = kind,
            None => errors.push(format!("character must be one of none, {}", characters().map(|c| c.1).collect::<Vec<_>>().join(", "))),
        },
        None => {}
    }
    if record[KIND] >= FIRST_OF_STORY {
        if edit.job.is_some() || (edit.abilities.is_some() && !paged && !edit.character.as_ref().is_some_and(|name| characters_by_reference.contains_key(name))) {
            errors.push("this character has a job and abilities of their own; leave out both".into());
        }
        return if errors.is_empty() { Ok(record) } else { Err(errors) };
    }
    match edit.job {
        Some(job) if !JOBS.contains(&job) => errors.push(format!("job must be a number from {} to {}", JOBS.start(), JOBS.end())),
        Some(job) => record[JOB] = job,
        None if !JOBS.contains(&record[JOB]) => errors.push("it needs a job".into()),
        None => {}
    }
    let job = record[JOB];
    let race = lists.race(job);
    let moved = original[KIND] >= FIRST_OF_STORY || race != lists.race(original[JOB]);
    match &edit.abilities {
        Some(list) if !moved && known(lists, original).is_ok_and(|old| old == *list) => {}
        Some(list) if list.len() > 2 => errors.push("abilities can be two at most".into()),
        Some(list) => {
            record[ABILITIES].fill(0);
            for (name, place) in list.iter().zip(record[ABILITIES].chunks_mut(2)) {
                match names.row(race, job, name, None).filter(|row| *row <= MOST_ROWS) {
                    Some(row) => place.copy_from_slice(&(row as u16).to_le_bytes()),
                    None => errors.push(format!("{name:?} is not an ability of the race of this job")),
                }
            }
        }
        None if moved && !rows(original).is_empty() => errors.push("the new job belongs to another race; give its abilities too".into()),
        None => {}
    }
    if errors.is_empty() { Ok(record) } else { Err(errors) }
}

#[cfg(test)]
#[path = "recruit_assets_tests.rs"]
mod tests;
