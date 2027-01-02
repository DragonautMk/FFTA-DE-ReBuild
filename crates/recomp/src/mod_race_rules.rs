//! Draft race definitions in the existing selected mod layers.

use super::{dependency_layers, namespace_contract, Manifest, Resolved};
use crate::{
    asset_files::{self, Files, FolderEdits, NEW_PORTRAITS_FOLDER, NEW_SPRITES_FOLDER, PARTY_IMAGES_FOLDER},
    assets::{self, Dataset},
};
use crate::mod_versions::check_id;
use gba_core::{
    asset_pack::{self, AssetPack, Extension, ModAssetOwner, Segment},
    ffta_rom,
    rom_data::{ability_assets::encode_ap_cost, clan_save_assets::NEXT_CLAN_CAPACITY, conditional_descriptor_banks, job_requirement_assets, metadata28, metadata52, race_assets, recruit_assets, text_assets},
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const FILE: &str = "data/new_races.json";
const SCHEMA: &str = "ffta-new-races-probe-1";
pub(crate) const PUBLIC_SCHEMA: &str = "ffta-new-races-1";
const LAST_AUTHORED_ACTION_ID: u16 = 527;
const FIRST_AUTHORED_REACTION_ID: u16 = 528;
const LAST_AUTHORED_REACTION_ID: u16 = 543;
const FIRST_AUTHORED_SUPPORT_ID: u16 = 544;
const LAST_AUTHORED_SUPPORT_ID: u16 = 559;
const FIRST_AUTHORED_COMBO_ID: u16 = 560;
pub(crate) const LAST_AUTHORED_ABILITY_ID: u16 = 592;
pub(crate) const STOCK_COMBO_IDS: std::ops::RangeInclusive<u16> = 1..=33;
pub(crate) const STOCK_SUPPORT_IDS: [u16; 14] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15];
pub(crate) const STOCK_REACTION_IDS: std::ops::RangeInclusive<u16> = 1..=15;

pub(crate) struct ActionTemplate {
    pub id: u16,
    pub name: &'static str,
    race: u8,
    lesson: u8,
}

pub(crate) const ACTION_TEMPLATES: [ActionTemplate; 4] = [
    ActionTemplate { id: 1, name: "Cure", race: 1, lesson: 58 },
    ActionTemplate { id: 8, name: "Shell", race: 4, lesson: 40 },
    ActionTemplate { id: 9, name: "Protect", race: 4, lesson: 41 },
    ActionTemplate { id: 25, name: "Firaga", race: 5, lesson: 68 },
];

fn action_template(id: u16) -> Result<&'static ActionTemplate, String> {
    ACTION_TEMPLATES.iter().find(|template| template.id == id).ok_or_else(|| {
        let options: Vec<_> = ACTION_TEMPLATES.iter().map(|template| {
            format!("{} ({})", template.name, template.id)
        }).collect();
        format!("choose a stock action template: {}", options.join(", "))
    })
}


#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    schema: String,
    #[serde(default)]
    races: BTreeMap<String, Definition<Race>>,
    #[serde(default)]
    jobs: BTreeMap<String, Definition<Job>>,
    #[serde(default)]
    race_edits: BTreeMap<String, Definition<RaceEdit>>,
    #[serde(default)]
    abilities: BTreeMap<String, Definition<Ability>>,
    starter: Option<Starter>,
    recruit: Option<Recruit>,
}

fn read_definition(bytes: &[u8], manifest: &Manifest, allow_probe: bool) -> Result<File, String> {
    let file: File = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    if file.schema == PUBLIC_SCHEMA {
        namespace_contract(manifest, "authored-race").map_err(|errors| errors.join("\n"))?;
    } else if file.schema != SCHEMA || !allow_probe {
        return Err(format!("Expected {PUBLIC_SCHEMA}"));
    }
    if !file.abilities.is_empty() || file.races.values().any(|race| !race.data.ability_links.is_empty()) {
        namespace_contract(manifest, "authored-ability").map_err(|errors| errors.join("\n"))?;
    }
    if file.abilities.is_empty() && file.races.is_empty() && file.jobs.is_empty() && file.race_edits.is_empty()
        && file.starter.is_none() && file.recruit.is_none()
    {
        return Err("Supply a race, job, ability, race edit, starter or recruit definition".into());
    }
    for (key, entry) in &file.abilities {
        let data = &entry.data;
        let error = |message: &str| format!("ability {key}: {message}");
        let slots = match data.kind {
            AbilityKind::Action => {
                action_template(data.template).map_err(|message| error(&message))?;
                if !data.mp_cost.is_some_and(|cost| cost <= 99) {
                    return Err(error("supply an MP cost from 0 to 99 for an action"));
                }
                metadata28::FIRST_AUTHORED_ABILITY_ID..=LAST_AUTHORED_ACTION_ID
            }
            AbilityKind::Reaction => {
                if !STOCK_REACTION_IDS.contains(&data.template) {
                    return Err(error("choose a stock reaction ID from 1 to 15 as the template"));
                }
                FIRST_AUTHORED_REACTION_ID..=LAST_AUTHORED_REACTION_ID
            }
            AbilityKind::Support => {
                if !STOCK_SUPPORT_IDS.contains(&data.template) {
                    return Err(error("choose stock support ID 1 through 13 or 15 as the template"));
                }
                FIRST_AUTHORED_SUPPORT_ID..=LAST_AUTHORED_SUPPORT_ID
            }
            AbilityKind::Combo => {
                if !STOCK_COMBO_IDS.contains(&data.template) {
                    return Err(error("choose a stock combo ID from 1 to 33 as the template"));
                }
                FIRST_AUTHORED_COMBO_ID..=LAST_AUTHORED_ABILITY_ID
            }
        };
        if data.kind != AbilityKind::Action && (data.mp_cost.is_some() || data.power.is_some()) {
            return Err(error("only action abilities take MP cost or power"));
        }
        id(key, slots, "ability")?;
    }
    Ok(file)
}

pub(super) fn check_install(bytes: &[u8], manifest: &Manifest) -> Result<(), String> {
    read_definition(bytes, manifest, false).map(|_| ())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Starter {
    job: String,
    level: u8,
    #[serde(default)]
    equipment: [u16; 5],
    #[serde(default)]
    abilities: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recruit {
    list: String,
    candidate: usize,
    job: String,
    #[serde(default)]
    equipment: [u16; 5],
    #[serde(default)]
    abilities: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition<T> {
    key: String,
    owner: Option<String>,
    data: T,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Race {
    template: u8,
    #[serde(default)]
    ability_ap: BTreeMap<String, u32>,
    #[serde(default)]
    ability_assignments: BTreeMap<String, LessonSource>,
    #[serde(default)]
    ability_links: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AbilityKind {
    #[default]
    Action,
    Reaction,
    Support,
    Combo,
}

impl AbilityKind {
    fn lesson_kind(self) -> u8 {
        match self {
            Self::Action => 1,
            Self::Reaction => 2,
            Self::Support => 3,
            Self::Combo => 5,
        }
    }

    fn destination(self) -> &'static str {
        match self {
            Self::Action => "an action lesson",
            Self::Reaction => "a reaction lesson",
            Self::Support => "a support lesson",
            Self::Combo => "a combo lesson",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ability {
    #[serde(default)]
    kind: AbilityKind,
    template: u16,
    name: String,
    mp_cost: Option<u8>,
    power: Option<u8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RaceEdit {
    #[serde(default)]
    ability_ap: BTreeMap<String, u32>,
    #[serde(default)]
    ability_assignments: BTreeMap<String, LessonSource>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LessonSource {
    race: u8,
    row: u8,
}

fn edit_lessons(
    costs: &BTreeMap<String, u32>,
    assignments: &BTreeMap<String, LessonSource>,
    bank: &conditional_descriptor_banks::Bank,
    stock: &conditional_descriptor_banks::DescriptorBanks,
    race: u8,
) -> Result<BTreeMap<u8, conditional_descriptor_banks::Record>, String> {
    let places: BTreeSet<_> = costs.keys().chain(assignments.keys()).collect();
    places.into_iter().map(|key| {
        let row = id(key, 1..=(bank.records.len() - 1) as u8, "ability row")
            .map_err(|error| format!("{FILE} race {race:04}: {error}"))?;
        let place = format!("{FILE} race {race:04} ability row {key}");
        let mut lesson = bank.records[usize::from(row)].clone();
        if lesson.kind == 0 {
            return Err(format!("{place}: choose a row with an ability"));
        }
        if let Some(source) = assignments.get(key) {
            let donor = stock.select(source.race, source.row)
                .filter(|_| (1..=5).contains(&source.race) && source.row != 0)
                .ok_or_else(|| format!("{place}: choose a lesson row from stock race 1 through 5"))?;
            if lesson.kind != donor.kind {
                return Err(format!("{place}: the source and destination need the same ability kind"));
            }
            lesson.field0 = donor.field0;
            lesson.field2 = donor.field2;
            lesson.field4 = donor.field4;
        }
        if let Some(&cost) = costs.get(key) {
            lesson.byte7 = encode_ap_cost(cost).map_err(|error| format!("{place}: {error}"))?;
        }
        Ok((row, lesson))
    }).collect()
}

fn merge_stock_lesson(
    segments: &mut Vec<Segment>,
    offset: u32,
    original: [u8; 8],
    lesson: [u8; 8],
    edit: &RaceEdit,
    race: u8,
    row: u8,
    ordinary_teaches: &BTreeSet<(u8, u8)>,
) -> Result<(), String> {
    let written: [Option<u8>; 8] = std::array::from_fn(|byte| {
        let address = offset + byte as u32;
        segments.iter().find_map(|segment| {
            let relative = address.checked_sub(segment.offset)? as usize;
            segment.bytes.get(relative).copied()
        })
    });
    let effective = std::array::from_fn::<_, 8, _>(|byte| written[byte].unwrap_or(original[byte]));
    let key = format!("{row:04}");
    let assignment = edit.ability_assignments.contains_key(&key);
    let cost = edit.ability_ap.contains_key(&key);
    // The first seven bytes describe the ability as a unit. Comparing only
    // intersecting byte offsets could produce a mix of two different skills.
    let conflict = if assignment && written[..7].iter().any(Option::is_some) && effective[..7] != lesson[..7] {
        Some("ability assignment")
    } else if cost && written[7].is_some() && effective[7] != lesson[7] {
        Some("AP cost")
    } else {
        None
    };
    if let Some(field) = conflict {
        return Err(format!("{FILE} race {race:04} ability row {key}: {field} conflicts with data/ability_lists.json"));
    }
    if assignment && effective[..6] != lesson[..6] {
        if ordinary_teaches.contains(&(race, row)) {
            return Err(format!("{FILE} race {race:04} ability row {key}: assignment changes a lesson taught by an edited item set in data/ability_lists.json"));
        }
        segments.push(Segment { offset, bytes: lesson[..6].to_vec() });
    }
    if cost && effective[7] != lesson[7] {
        segments.push(Segment { offset: offset + 7, bytes: vec![lesson[7]] });
    }
    Ok(())
}

fn ordinary_taught_rows(rom: &[u8], segments: &[Segment]) -> BTreeSet<(u8, u8)> {
    use gba_core::rom_data::item_links::{SOURCE_OFFSET, RECORD_BYTES, RECORD_COUNT};
    let start = SOURCE_OFFSET as usize;
    let original = &rom[start..start + RECORD_BYTES * RECORD_COUNT];
    let mut links = original.to_vec();
    for segment in segments {
        let start = segment.offset.max(SOURCE_OFFSET);
        let stop = (segment.offset + segment.bytes.len() as u32)
            .min(SOURCE_OFFSET + original.len() as u32);
        if start < stop {
            let source = (start - segment.offset) as usize;
            let length = (stop - start) as usize;
            links[(start - SOURCE_OFFSET) as usize..(stop - SOURCE_OFFSET) as usize]
                .copy_from_slice(&segment.bytes[source..source + length]);
        }
    }
    links.chunks_exact(RECORD_BYTES).zip(original.chunks_exact(RECORD_BYTES))
        .filter(|(edited, stock)| *edited != *stock)
        .flat_map(|(edited, _)| edited[2..].chunks_exact(2).take(usize::from(edited[0])))
        .filter(|pair| usize::from(pair[0]) < metadata52::RECORD_COUNT)
        .map(|pair| {
            let record = metadata52::SOURCE_OFFSET as usize + usize::from(pair[0]) * metadata52::RECORD_BYTES;
            (rom[record + 4], pair[1])
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    race: String,
    template: u8,
    name: Option<String>,
    first_ability: Option<u8>,
    last_ability: Option<u8>,
    sprite: Option<String>,
    alternate_sprite: Option<String>,
    portrait: Option<String>,
    party_image: Option<String>,
    #[serde(default)]
    requires: BTreeMap<String, u8>,
}

struct Claim<T> {
    owner: ModAssetOwner,
    data: T,
}

fn claim<T, I: Copy + Ord + std::fmt::Display>(
    claims: &mut BTreeMap<I, Claim<T>>,
    manifest: &Manifest,
    id: I,
    definition: Definition<T>,
    kind: &str,
) -> Result<Option<T>, String> {
    let owner = definition.owner.as_deref().unwrap_or(&manifest.id);
    check_id(owner)?;
    check_id(&definition.key)?;
    let identity = ModAssetOwner {
        mod_id: owner.into(),
        key: definition.key,
    };
    if owner == manifest.id {
        if let Some(previous) = claims.get(&id) {
            return Err(format!(
                "{kind} {id:04}: {:?} and {:?} both claim this ID",
                previous.owner.mod_id, manifest.id
            ));
        }
        if let Some((&previous, _)) = claims.iter().find(|(_, claim)| claim.owner == identity) {
            return Err(format!(
                "{kind} {id:04}: {:?} already occupies ID {previous:04}",
                identity.key
            ));
        }
    } else {
        if !manifest.requires.iter().any(|need| need.id == owner) {
            return Err(format!(
                "{kind} {id:04}: overriding {owner:?} requires a direct dependency"
            ));
        }
        if claims.get(&id).is_none_or(|claim| claim.owner != identity) {
            return Err(format!(
                "{kind} {id:04}: the selected files of {owner:?} do not define key {:?} on this ID",
                identity.key
            ));
        }
    }
    let previous = claims.insert(
        id,
        Claim {
            owner: identity,
            data: definition.data,
        },
    );
    Ok(previous.map(|claim| claim.data))
}

fn id<I: Copy + PartialOrd + std::fmt::Display + std::str::FromStr>(
    key: &str,
    range: std::ops::RangeInclusive<I>,
    kind: &str,
) -> Result<I, String> {
    key.parse::<I>()
        .ok()
        .filter(|id| range.contains(id) && format!("{id:04}") == key)
        .ok_or_else(|| {
            format!(
                "{kind} {key:?}: expected a four-digit ID from {:04} to {:04}",
                range.start(),
                range.end()
            )
        })
}

struct Profile {
    shared_edits: bool,
    races: BTreeMap<u8, Claim<Race>>,
    abilities: BTreeMap<u16, Claim<Ability>>,
    ability_links: BTreeMap<(u8, u8), u16>,
    race_edits: BTreeMap<u8, Claim<RaceEdit>>,
    art: FolderEdits,
    job_races: BTreeMap<u8, u8>,
    jobs: BTreeMap<u8, Claim<Job>>,
    requirements: BTreeMap<u8, BTreeMap<u8, u8>>,
    starter: Option<(Starter, u8)>,
    recruit: Option<(Recruit, u8)>,
}

#[derive(Clone, Copy)]
enum RaceTransport {
    Probe,
    Stock,
    Fifty,
}

fn load_job_art(
    mods: &Resolved,
    contents: &[Files],
    scopes: &BTreeMap<u8, usize>,
    jobs: &BTreeMap<u8, Claim<Job>>,
) -> Result<FolderEdits, String> {
    let mut art = FolderEdits::default();
    for (&slot, entry) in jobs {
        let at = scopes[&slot];
        let allowed = dependency_layers(mods, at);
        for (reference, folder, namespace) in [
            (&entry.data.sprite, NEW_SPRITES_FOLDER, "authored-sprite"),
            (&entry.data.alternate_sprite, NEW_SPRITES_FOLDER, "authored-sprite"),
            (&entry.data.portrait, NEW_PORTRAITS_FOLDER, "authored-portrait"),
            (&entry.data.party_image, PARTY_IMAGES_FOLDER, "authored-party-image"),
        ] {
            let Some(reference) = reference else { continue };
            let place = format!("{FILE} job {slot:04}");
            let (owner, key) = reference.split_once(':').ok_or_else(|| {
                format!("{place}: use a qualified {namespace} reference such as art:scout")
            })?;
            check_id(owner).and_then(|_| check_id(key)).map_err(|error| format!("{place}: {error}"))?;
            let owner_at = std::iter::once(at).chain(allowed.iter().copied())
                .find(|&index| mods.layers[index].manifest.id == owner)
                .ok_or_else(|| format!("{place}: {reference:?} needs a selected definition from this mod or a required mod"))?;
            for index in [at, owner_at] {
                namespace_contract(&mods.layers[index].manifest, namespace)
                    .map_err(|errors| format!("{place}: {}", errors.join("\n")))?;
            }
            let file = |suffix| format!("{folder}{owner}/{key}.{suffix}");
            let read = |file: &str| contents[owner_at].get(file)
                .ok_or_else(|| format!("{place}: missing {file} in selected mod {owner:?}"));
            if folder == NEW_SPRITES_FOLDER {
                for suffix in ["json", "png"] {
                    let name = file(suffix);
                    asset_files::read_new_sprite(&mut art, &name, read(&name)?, true)
                        .map_err(|error| format!("{place} {name}: {error}"))?;
                }
            } else if folder == PARTY_IMAGES_FOLDER {
                if !art.party_images.contains_key(reference) {
                    let name = file("png");
                    let image = crate::asset_images::decode_party(read(&name)?)
                        .map_err(|error| format!("{place} {name}: {error}"))?;
                    art.party_images.insert(reference.clone(), image);
                }
            } else if !art.new_portraits.contains_key(reference) {
                let name = file("png");
                let image = crate::asset_images::decode(read(&name)?)
                    .map_err(|error| format!("{place} {name}: {error}"))?;
                art.new_portraits.insert(reference.clone(), image);
            }
        }
    }
    Ok(art)
}

impl Profile {
    fn resolve(mods: &Resolved) -> Result<Self, String> {
        Self::resolve_profile(mods, false)
    }

    fn resolve_profile(mods: &Resolved, desktop: bool) -> Result<Self, String> {
        if !mods.skipped.is_empty() {
            return Err(format!(
                "Some mods could not be selected: {}",
                mods.skipped
                    .iter()
                    .map(|(name, reasons)| format!("{name}: {}", reasons.join(", ")))
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
        if mods.winners.keys().any(|place| place.split(' ').next() == Some(FILE))
        {
            return Err(format!(
                "{FILE}: use an explicit owner override for each slot"
            ));
        }

        let race_id = race_assets::FIRST_ADDED_RACE;
        let first_job = metadata52::RECORD_COUNT as u8;
        let mut races = BTreeMap::new();
        let mut race_edits = BTreeMap::new();
        let mut abilities = BTreeMap::new();
        let mut race_scopes = BTreeMap::new();
        let mut jobs = BTreeMap::new();
        let mut job_races = BTreeMap::new();
        let mut scopes = BTreeMap::new();
        let mut shared_edits = false;
        let mut contents = Vec::with_capacity(mods.layers.len());
        let mut starter: Option<(usize, Starter)> = None;
        let mut recruit: Option<(usize, Recruit)> = None;
        for (at, layer) in mods.layers.iter().enumerate() {
            let files = layer
                .read()
                .map_err(|errors| format!("{}: {}", layer.title(), errors.join("\n")))?;
            if desktop {
                if layer.manifest.claims.is_some() || layer.manifest.requires_assets.is_some() {
                    return Err(format!("{}: fixed asset claims and requirements cannot be used with the draft race profile", layer.title()));
                }
                if let Some(name) = files.keys().find(|name| **name != FILE && !job_art_file(name) && !shared_file(name)) {
                    return Err(format!("{}: {name} cannot be compiled with the draft race profile", layer.title()));
                }
                shared_edits |= layer.manifest.clan_capacity.is_some()
                    || files.keys().any(|name| shared_file(name));
            }
            let art_files = files.iter().filter(|(name, _)| {
                job_art_file(name)
            }).map(|(name, bytes)| (name.clone(), bytes.clone())).collect();
            contents.push(art_files);
            let Some(bytes) = files.get(FILE) else {
                continue;
            };
            let mut resolve_layer = || -> Result<(), String> {
                let File {
                    schema: _,
                    races: new_races,
                    jobs: new_jobs,
                    race_edits: new_edits,
                    abilities: new_abilities,
                    starter: new_starter,
                    recruit: new_recruit,
                } = read_definition(bytes, &layer.manifest, true)?;
                for (key, entry) in new_abilities {
                    let slot = id(&key, metadata28::FIRST_AUTHORED_ABILITY_ID..=LAST_AUTHORED_ABILITY_ID, "ability")?;
                    let name = &entry.data.name;
                    if name.trim().is_empty() || name.contains(['{', '}']) || name.chars().any(char::is_control) {
                        return Err(format!("ability {slot:04}: name must be nonempty plain text"));
                    }
                    claim(&mut abilities, &layer.manifest, slot, entry, "ability")?;
                }
                for (key, entry) in new_races {
                    let slot = id(&key, race_id..=race_assets::LAST_ADDED_RACE, "race")?;
                    let template = entry.data.template;
                    if !(1..=5).contains(&template) {
                        return Err(format!(
                            "race {slot:04}: template must be a playable stock race from 1 to 5"
                        ));
                    }
                    if let Some(previous) = claim(&mut races, &layer.manifest, slot, entry, "race")?
                    {
                        if previous.template != template {
                            return Err(format!("race {slot:04}: an override must preserve the template ability bank"));
                        }
                    }
                    race_scopes.insert(slot, at);
                }
                for (key, entry) in new_edits {
                    let slot = id(&key, 1..=5, "stock race edit")?;
                    if entry.data.ability_ap.is_empty() && entry.data.ability_assignments.is_empty() {
                        return Err(format!("stock race edit {slot:04}: supply at least one ability edit"));
                    }
                    claim(&mut race_edits, &layer.manifest, slot, entry, "stock race edit")?;
                }
                let allowed = dependency_layers(mods, at);
                for (key, entry) in new_jobs {
                    let slot = id(&key, first_job..=127, "job")?;
                    if entry.data.name.as_ref().is_some_and(|name| {
                        name.trim().is_empty() || name.contains(['{', '}']) || name.chars().any(char::is_control)
                    }) {
                        return Err(format!("job {slot:04}: name must be nonempty plain text"));
                    }
                    let reference = &entry.data.race;
                    let known = races.iter().find(|(_, race)| {
                        *reference == format!("{}:{}", race.owner.mod_id, race.owner.key)
                            && (race.owner.mod_id == layer.manifest.id
                                || allowed.iter().any(|&index| {
                                    mods.layers[index].manifest.id == race.owner.mod_id
                                }))
                    });
                    let (&race, _) = known.ok_or_else(|| format!(
                        "job {slot:04}: race {reference:?} needs a selected definition from this mod or a required mod"
                    ))?;
                    if job_races.get(&slot).is_some_and(|&previous| previous != race) {
                        return Err(format!("job {slot:04}: an override must preserve its race"));
                    }
                    claim(&mut jobs, &layer.manifest, slot, entry, "job")?;
                    job_races.insert(slot, race);
                    scopes.insert(slot, at);
                }
                if let Some(new_starter) = new_starter {
                    if let Some((previous, _)) = &starter {
                        return Err(format!(
                            "a starter is already declared by {}",
                            mods.layers[*previous].title()
                        ));
                    }
                    starter = Some((at, new_starter));
                }
                if let Some(new_recruit) = new_recruit {
                    if let Some((previous, _)) = &recruit {
                        return Err(format!(
                            "a recruit is already declared by {}",
                            mods.layers[*previous].title()
                        ));
                    }
                    recruit = Some((at, new_recruit));
                }
                Ok(())
            };
            resolve_layer().map_err(|error| format!("{} {FILE}: {error}", layer.title()))?;
        }
        if races.is_empty() && !abilities.is_empty() {
            return Err(format!("{FILE}: authored abilities require a selected added race"));
        }
        if races.is_empty() && race_edits.is_empty() {
            return Err(format!("{FILE}: the selected mods must define or edit a race"));
        }
        if !races.is_empty() && !races.contains_key(&race_id) {
            return Err(format!("{FILE}: the selected mods must define race {race_id:04} first"));
        }
        if desktop && !races.is_empty() {
            if let Some(layer) = mods.layers.iter().find(|layer| {
                layer.manifest.clan_capacity.is_some_and(|capacity| capacity != NEXT_CLAN_CAPACITY)
            }) {
                return Err(format!("{}: added race IDs support the stock clan or Clan Expansion 50", layer.title()));
            }
        }
        let actions = abilities.range(..=LAST_AUTHORED_ACTION_ID);
        let first = metadata28::FIRST_AUTHORED_ABILITY_ID;
        if !actions.clone().map(|(&slot, _)| slot).eq(first..first + actions.count() as u16) {
            return Err(format!("{FILE}: authored action IDs must be contiguous starting at 0512"));
        }
        let mut ability_links = BTreeMap::new();
        for (&race, entry) in &races {
            let at = race_scopes[&race];
            let mut allowed = dependency_layers(mods, at);
            allowed.insert(at);
            let max_row = conditional_descriptor_banks::BANK_COUNTS[usize::from(entry.data.template - 1)] - 1;
            for (key, reference) in &entry.data.ability_links {
                let row = id(key, 1..=max_row as u8, "ability row")?;
                if entry.data.ability_assignments.contains_key(key) {
                    return Err(format!("{FILE} race {race:04} row {row:04}: choose either a stock assignment or an authored link"));
                }
                let (&slot, _) = abilities.iter().find(|(_, candidate)| {
                    *reference == format!("{}:{}", candidate.owner.mod_id, candidate.owner.key)
                        && allowed.iter().any(|&index| mods.layers[index].manifest.id == candidate.owner.mod_id)
                }).ok_or_else(|| format!("{FILE} race {race:04} row {row:04}: ability {reference:?} needs a selected definition from this mod or a required mod"))?;
                ability_links.insert((race, row), slot);
            }
        }
        let mut requirements = BTreeMap::new();
        for (&slot, job) in &jobs {
            let at = scopes[&slot];
            let mut allowed = dependency_layers(mods, at);
            allowed.insert(at);
            let mut required = BTreeMap::new();
            if job.data.requires.len() > 2 {
                return Err(format!(
                    "{FILE} job {slot:04}: expected at most two prerequisites"
                ));
            }
            for (reference, &count) in &job.data.requires {
                let (&target, _) = jobs.iter().find(|(_, candidate)| {
                    *reference == format!("{}:{}", candidate.owner.mod_id, candidate.owner.key)
                        && allowed.iter().any(|&index| mods.layers[index].manifest.id == candidate.owner.mod_id)
                }).ok_or_else(|| format!("{FILE} job {slot:04}: prerequisite {reference:?} needs a selected job from this mod or a required mod"))?;
                if count == 0 || target == slot {
                    return Err(format!("{FILE} job {slot:04}: prerequisite {reference:?} must be a different job with a positive mastery count"));
                }
                if job_races[&target] != job_races[&slot] {
                    return Err(format!("{FILE} job {slot:04}: prerequisite {reference:?} must belong to the same race"));
                }
                required.insert(target, count);
            }
            requirements.insert(slot, required);
        }
        let mut reachable = BTreeSet::new();
        while reachable.len() < jobs.len() {
            let next = requirements
                .iter()
                .filter(|(slot, deps)| {
                    !reachable.contains(*slot)
                        && deps.keys().all(|target| reachable.contains(target))
                })
                .map(|(&slot, _)| slot)
                .collect::<Vec<_>>();
            if next.is_empty() {
                let blocked = jobs
                    .keys()
                    .filter(|slot| !reachable.contains(*slot))
                    .map(|slot| format!("{slot:04}"))
                    .collect::<Vec<_>>();
                return Err(format!(
                    "{FILE}: cyclic job prerequisites block {}",
                    blocked.join(", ")
                ));
            }
            reachable.extend(next);
        }
        let resolve_job = |at, role, reference: &str| {
            let mut allowed = dependency_layers(mods, at);
            allowed.insert(at);
            jobs.iter().find(|(_, job)| {
                reference == format!("{}:{}", job.owner.mod_id, job.owner.key)
                    && allowed.iter().any(|&index| mods.layers[index].manifest.id == job.owner.mod_id)
            }).map(|(&slot, _)| slot).ok_or_else(|| format!(
                "{FILE} {role}: job {reference:?} needs a selected definition from this mod or a required mod"
            ))
        };
        let starter = starter.map(|(at, starter)| {
            let slot = resolve_job(at, "starter", &starter.job)?;
            if !(1..=99).contains(&starter.level) || !requirements[&slot].is_empty() {
                return Err(format!("{FILE} starter: use a level from 1 to 99 and a job without prerequisites"));
            }
            Ok::<_, String>((starter, slot))
        }).transpose()?;
        let recruit = recruit.map(|(at, recruit)| {
            let slot = resolve_job(at, "recruit", &recruit.job)?;
            Ok::<_, String>((recruit, slot))
        }).transpose()?;
        Ok(Self {
            shared_edits,
            races,
            abilities,
            ability_links,
            race_edits,
            art: load_job_art(mods, &contents, &scopes, &jobs)?,
            job_races,
            jobs,
            requirements,
            starter,
            recruit,
        })
    }

    fn owners(&self) -> Result<race_assets::RaceOwners, String> {
        race_assets::RaceOwners::with_races(
            self.races.iter().map(|(&slot, race)| (slot, race.owner.clone())).collect(),
            self.jobs
                .iter()
                .map(|(&slot, job)| (slot, (job.owner.clone(), self.job_races[&slot])))
                .collect(),
        )?.with_ability_bindings(
            self.abilities.iter().map(|(&slot, entry)| (slot, entry.owner.clone())).collect(),
            self.ability_links.clone(),
        )
    }

    #[cfg(test)]
    fn build(&self, rom: &[u8]) -> Result<Vec<u8>, String> {
        self.build_with_dataset(rom, None)
    }

    fn build_names(
        &self,
        dataset: Option<&Dataset>,
        extension: &mut Extension,
        segments: &mut Vec<Segment>,
    ) -> Result<BTreeMap<u16, u16>, String> {
        let named = self.jobs.iter().filter_map(|(&slot, job)| {
            job.data.name.as_ref().map(|name| (u16::from(slot), name))
        }).chain(self.abilities.iter().map(|(&slot, entry)| (slot, &entry.data.name)));
        if named.clone().next().is_none() {
            return Ok(BTreeMap::new());
        }
        let dataset = dataset.ok_or("Added class and ability names require --dataset with an authenticated EUR dataset")?;
        if assets::hex(&dataset.rom_sha256) != ffta_rom::EUROPE_SHA256 {
            return Err("The EUR race pack and names dataset must use the same ROM".into());
        }
        let sources = dataset.sources();
        let table = text_assets::Table::Strings(text_assets::NAMES);
        let first = sources.entry_count(table, 0);
        if first == 0 || (1..text_assets::LOCALES.len()).any(|lang| sources.entry_count(table, lang) != first) {
            return Err("Unexpected EUR names table length".into());
        }
        let mut ids = BTreeMap::new();
        let mut lines = BTreeMap::new();
        for (index, (slot, name)) in named.enumerate() {
            let entry = first + index;
            ids.insert(slot, u16::try_from(entry).map_err(|_| "Too many entries in the EUR names table")?);
            lines.insert(entry, name.clone());
        }
        let more = [(table, lines.len())].into();
        let edits = [((table, 0), lines)].into();
        segments.extend(sources.build_more(&edits, &more, &[], &Default::default(), extension)
            .map_err(|errors| format!("{FILE} names: {}", errors.join("\n")))?);
        Ok(ids)
    }

    fn build_with_dataset(&self, rom: &[u8], dataset: Option<&Dataset>) -> Result<Vec<u8>, String> {
        self.build_with_transport(rom, dataset, RaceTransport::Probe)
    }

    fn build_with_transport(&self, rom: &[u8], dataset: Option<&Dataset>, transport: RaceTransport) -> Result<Vec<u8>, String> {
        let digest = ffta_rom::EUROPE_SHA256.as_bytes();
        let rom_hash = std::array::from_fn(|i| {
            u8::from_str_radix(std::str::from_utf8(&digest[i * 2..i * 2 + 2]).unwrap(), 16).unwrap()
        });
        let mut segments = Vec::new();
        let owners = self.append_parts(rom, &rom_hash, dataset, &mut Extension::default(), &mut segments, transport)?;
        encode_profile(rom_hash, segments, owners.as_ref(), transport)
    }

    fn append_parts(
        &self,
        rom: &[u8],
        rom_hash: &[u8; 32],
        dataset: Option<&Dataset>,
        extension: &mut Extension,
        segments: &mut Vec<Segment>,
        transport: RaceTransport,
    ) -> Result<Option<race_assets::RaceOwners>, String> {
        let banks = conditional_descriptor_banks::Catalog::from_rom(rom)?.decoded;
        let ordinary_teaches = ordinary_taught_rows(rom, segments);
        for (&race, edit) in &self.race_edits {
            let bank = &banks.banks[usize::from(race - 1)];
            for (row, lesson) in edit_lessons(
                &edit.data.ability_ap, &edit.data.ability_assignments, bank, &banks, race,
            )? {
                let offset = bank.source_offset + u32::from(row) * 8;
                let original = bank.records[usize::from(row)].bytes();
                merge_stock_lesson(segments, offset, original, lesson.bytes(), &edit.data, race, row, &ordinary_teaches)?;
            }
        }
        // Stock lesson edits add no persistent IDs or discovery data.
        if self.races.is_empty() {
            return Ok(None);
        }

        let owners = self.owners()?;
        let names = self.build_names(dataset, extension, segments)?;
        let mut authored_lessons = BTreeMap::new();
        let actions = self.abilities.range(..=LAST_AUTHORED_ACTION_ID);
        if actions.clone().next().is_some() {
            let original = metadata28::Catalog::from_rom(rom)?.decoded;
            let mut authored = Vec::new();
            for (&slot, entry) in actions {
                let template = action_template(entry.data.template)?;
                let source = &original.records[usize::from(template.id)];
                let lesson = banks.select(template.race, template.lesson)
                    .filter(|lesson| lesson.kind == 1 && lesson.field4 == template.id && lesson.field0 == source.field00)
                    .ok_or_else(|| format!("Unexpected stock {} lesson in the EUR race bank", template.name))?;
                let mut record = source.clone();
                record.index = slot;
                record.field00 = names[&slot];
                record.fields04_0b[0] = entry.data.mp_cost.ok_or("Missing authored action MP cost")?;
                if let Some(power) = entry.data.power {
                    record.fields04_0b[7] = power;
                }
                authored.push(record);
                authored_lessons.insert(slot, (slot, lesson.field2));
            }
            segments.extend(metadata28::build_authored_ability_probe(rom, &authored, extension)?);
        }
        for (&slot, entry) in self.abilities.range(FIRST_AUTHORED_REACTION_ID..) {
            let template = entry.data.template;
            let kind = entry.data.kind;
            let donor = banks.banks[..5].iter().flat_map(|bank| &bank.records)
                .find(|lesson| lesson.kind == kind.lesson_kind() && lesson.field4 == template)
                .ok_or_else(|| format!("Template {template} needs {} in a playable EUR race bank", kind.destination()))?;
            // The authored ID owns the lesson. The guest uses the stock template ID.
            authored_lessons.insert(slot, (template, donor.field2));
        }
        let graphics = if self.art.new_sprite_sheets.is_empty() && self.art.new_portraits.is_empty() {
            assets::RaceArt::default()
        } else {
            let dataset = dataset.ok_or("Added class art requires --dataset with an authenticated EUR dataset")?;
            if &dataset.rom_sha256 != rom_hash {
                return Err("The EUR race pack and graphics dataset must use the same ROM".into());
            }
            let mut sprite_jobs = BTreeMap::<&str, BTreeSet<u8>>::new();
            for entry in self.jobs.values() {
                for name in [&entry.data.sprite, &entry.data.alternate_sprite].into_iter().flatten() {
                    sprite_jobs.entry(name.as_str()).or_default().insert(entry.data.template);
                }
            }
            assets::build_race_art(dataset, &self.art, &sprite_jobs, extension, segments)?
        };
        let mut party_images = BTreeMap::new();
        for (&slot, entry) in &self.jobs {
            if let Some(name) = &entry.data.party_image {
                let tiles = gba_core::rom_data::clan_roster_assets::encode_party_image(&self.art.party_images[name])
                    .map_err(|error| format!("{FILE} job {slot:04} Party image {name:?}: {error}"))?;
                party_images.insert(slot, tiles);
            }
        }
        segments.extend(gba_core::rom_data::clan_roster_assets::build_job_party_images(
            ffta_rom::EUROPE_SHA256, &party_images, extension,
        )?);
        let original_jobs = metadata52::Catalog::from_rom(rom)?.decoded;
        let templates: BTreeMap<_, _> = self.races.iter()
            .map(|(&id, race)| (id, race.data.template)).collect();
        let mut added_banks = BTreeMap::new();
        for (&id, &template) in &templates {
            let bank = &banks.banks[usize::from(template - 1)];
            let race = &self.races[&id].data;
            let mut rows = bank.records.clone();
            for (row, lesson) in edit_lessons(
                &race.ability_ap, &race.ability_assignments, bank, &banks, id,
            )? {
                rows[usize::from(row)] = lesson;
            }
            for (&(_, row), &slot) in self.ability_links.range((id, 0)..=(id, u8::MAX)) {
                let lesson = &mut rows[usize::from(row)];
                let (guest_id, description) = authored_lessons[&slot];
                let kind = self.abilities[&slot].data.kind;
                if lesson.kind != kind.lesson_kind() {
                    return Err(format!("{FILE} race {id:04} row {row:04}: this authored ability requires {}", kind.destination()));
                }
                lesson.field0 = names[&slot];
                lesson.field2 = description;
                lesson.field4 = guest_id;
            }
            added_banks.insert(id, rows);
        }
        let rows = added_banks.iter().map(|(&id, rows)| (id, rows.as_slice())).collect::<BTreeMap<_, _>>();
        let mut jobs = self.jobs.iter().map(|(&slot, entry)| {
            let job = &entry.data;
            let race = self.job_races[&slot];
            let template_race = templates[&race];
            let source = original_jobs.records.get(usize::from(job.template))
                .filter(|record| record.routing == 0 && record.bytes_00_04[4] == template_race && record.bytes_06_1f[0] == 1)
                .ok_or_else(|| format!("{FILE} job {slot:04}: template {} must be a direct playable job of stock race {}", job.template, template_race))?;
            let mut row = source.clone();
            if let Some(name) = names.get(&u16::from(slot)) {
                row.bytes_00_04[..2].copy_from_slice(&name.to_le_bytes());
            }
            row.bytes_00_04[2] = slot - metadata52::RECORD_COUNT as u8 + 1;
            row.bytes_00_04[4] = race;
            row.bytes_20_33[0x0e] = job.first_ability.unwrap_or(source.bytes_20_33[0x0e]);
            row.bytes_20_33[0x0f] = job.last_ability.unwrap_or(source.bytes_20_33[0x0f]);
            for (reference, offset) in [(&job.sprite, 1), (&job.alternate_sprite, 3)] {
                if let Some(name) = reference {
                    row.bytes_06_1f[offset..offset + 2].copy_from_slice(&graphics.sprites[name.as_str()].to_le_bytes());
                }
            }
            if let Some(name) = &job.portrait {
                let (image, palette) = graphics.portraits[name.as_str()];
                row.bytes_06_1f[7..10].copy_from_slice(&[image, palette, palette]);
            }
            Ok(row)
        }).collect::<Result<Vec<_>, String>>()?;
        let first = metadata52::RECORD_COUNT as u8;
        for (&slot, required) in &self.requirements {
            for (&target, &count) in required {
                let job = &jobs[usize::from(target - first)];
                let [start, end] = [job.bytes_20_33[0x0e], job.bytes_20_33[0x0f]];
                let available = rows[&self.job_races[&slot]]
                    .get(usize::from(start)..=usize::from(end))
                    .map_or(0, |descriptors| {
                        descriptors.iter().filter(|row| row.kind == 1).count()
                    });
                if available < usize::from(count) {
                    return Err(format!("{FILE} job {slot:04}: requires {count} mastered actions from job {target:04}, which has {available}"));
                }
            }
        }
        let requirements: Vec<_> = self.requirements.values().cloned().collect();
        job_requirement_assets::merge_race_requirements(
            rom,
            &requirements,
            &mut jobs,
            segments,
            extension,
        )?;
        let race_segments = race_assets::build_owned_race_rules(
            rom,
            &rows,
            &jobs,
            &owners,
            segments,
            extension,
        )?;
        segments.extend(race_segments);
        match transport {
            RaceTransport::Probe => segments.extend(gba_core::rom_data::race_save_probe::build(
                ffta_rom::EUROPE_SHA256, &owners, extension,
            )?),
            RaceTransport::Stock => segments.extend(gba_core::rom_data::race_save_probe::build_production(
                ffta_rom::EUROPE_SHA256, &owners, extension,
            )?),
            RaceTransport::Fifty => {}
        }
        segments.extend(race_assets::build_result_dialogue(
            rom,
            &templates,
            extension,
        )?);
        let loadout = |place, job, equipment, abilities: &[u8]| {
            race_assets::UnitLoadout::with_stock_edits(rom, segments, equipment, abilities, rows[&self.job_races[&job]])
                .map_err(|error| format!("{FILE} {place}: {error}"))
        };
        let starter_loadout = self.starter.as_ref().map(|(starter, job)| {
            loadout("starter", *job, starter.equipment, &starter.abilities)
        }).transpose()?;
        let recruit_loadout = self.recruit.as_ref().map(|(recruit, job)| {
            loadout("recruit", *job, recruit.equipment, &recruit.abilities)
        }).transpose()?;
        if let Some(((starter, job), payload)) = self.starter.as_ref().zip(starter_loadout) {
            segments.extend(race_assets::build_starter_probe(
                rom,
                *job,
                starter.level,
                &payload,
                extension,
            )?);
        }
        if let Some(((recruit, job), payload)) = self.recruit.as_ref().zip(recruit_loadout) {
            segments.extend(recruit_assets::build_race_candidate(
                rom, &recruit.list, recruit.candidate, *job, &payload, extension,
            ).map_err(|error| format!("{FILE} {error}"))?);
        }
        Ok(Some(owners))
    }
}

fn job_art_file(name: &str) -> bool {
    [NEW_SPRITES_FOLDER, NEW_PORTRAITS_FOLDER, PARTY_IMAGES_FOLDER]
        .iter().any(|folder| name.starts_with(folder))
}

pub(super) fn shared_file(name: &str) -> bool {
    matches!(name, "data/items.json" | "data/jobs.json" | "data/job_requirements.json" | "data/ability_lists.json")
        || name.strip_prefix("text/").and_then(|path| path.split_once('/')).is_some_and(|(locale, file)| {
            text_assets::LOCALES.contains(&locale) && file == "strings/menu_labels.json"
        })
}

fn encode_profile(
    rom_hash: [u8; 32],
    segments: Vec<Segment>,
    owners: Option<&race_assets::RaceOwners>,
    transport: RaceTransport,
) -> Result<Vec<u8>, String> {
    match (owners, transport) {
        (Some(owners), RaceTransport::Probe) => asset_pack::encode_race_probe(rom_hash, segments, owners),
        (Some(owners), RaceTransport::Stock) => asset_pack::encode_stock_race(rom_hash, segments, owners),
        (None, _) => asset_pack::encode(rom_hash, [0; 32], segments),
        (Some(_), RaceTransport::Fifty) => Err("A 50-member race pack needs the shared clan compiler".into()),
    }
}

/// Compile the selected draft through the same desktop path as other folders.
pub(super) fn selected(mods: &Resolved) -> bool {
    mods.layers.iter().any(|layer| {
        super::mod_options::folders(&layer.folder, &layer.manifest.options, &layer.chosen)
            .iter().any(|folder| folder.join(FILE).is_file())
    })
}

pub(crate) fn compile_for_play(
    mods: &Resolved,
    rom: &[u8],
    dataset: Option<&std::path::Path>,
    status: bool,
) -> Result<Option<super::Compiled>, String> {
    if !selected(mods) {
        return Ok(None);
    }
    if ffta_rom::version(rom) != Some(ffta_rom::Version::Europe) {
        return Err("The draft race profile requires the exact European ROM".into());
    }
    let profile = Profile::resolve_profile(mods, true)?;
    let needs_dataset = profile.shared_edits || !profile.art.new_sprite_sheets.is_empty()
        || !profile.art.new_portraits.is_empty()
        || !profile.abilities.is_empty()
        || profile.jobs.values().any(|entry| entry.data.name.is_some());
    let dataset = if needs_dataset {
        Some(match dataset {
            Some(directory) => Dataset::open(directory)?,
            None => crate::rom_data::published_directory(rom)
                .and_then(|directory| Dataset::open(&directory))
                .or_else(|_| {
                    let prepared = crate::rom_data::prepare_startup(rom, status)?;
                    Dataset::open(prepared.directory())
                })?,
        })
    } else {
        None
    };
    profile.compile_selected(mods, rom, dataset.as_ref()).map(Some)
}

pub(super) fn compile_for_author(
    mods: &Resolved,
    rom: &[u8],
    dataset: &Dataset,
) -> Result<super::Compiled, String> {
    Profile::resolve_profile(mods, true)?.compile_selected(mods, rom, Some(dataset))
}

impl Profile {
    fn compile_selected(
        &self,
        mods: &Resolved,
        rom: &[u8],
        dataset: Option<&Dataset>,
    ) -> Result<super::Compiled, String> {
        if let Some(dataset) = dataset.filter(|_| self.shared_edits) {
            if assets::hex(&dataset.rom_sha256) != ffta_rom::EUROPE_SHA256 {
                return Err("The EUR race profile and the stock edits dataset must use the same ROM".into());
            }
            let mut extension = Extension::default();
            let fifty_owners = (!self.races.is_empty() && mods.layers.iter()
                .any(|layer| layer.manifest.clan_capacity == Some(NEXT_CLAN_CAPACITY)))
                .then(|| self.owners()).transpose()?;
            let mut result = super::compile_with_extension(
                dataset, mods.clone(), &mut extension, true, fifty_owners.as_ref(),
            )?;
            if !result.skipped.is_empty() {
                return Err(result.report());
            }
            let ordinary = AssetPack::decode(&result.pack)?;
            let mut segments: Vec<_> = ordinary.segments().map(|(offset, bytes)| Segment {
                offset,
                bytes: bytes.to_vec(),
            }).collect();
            let owners = self.append_parts(
                rom, &dataset.rom_sha256, Some(dataset), &mut extension, &mut segments,
                if fifty_owners.is_some() { RaceTransport::Fifty } else { RaceTransport::Stock },
            )?;
            result.pack = match (owners, fifty_owners) {
                (Some(owners), None) => asset_pack::encode_stock_race(dataset.rom_sha256, segments, &owners)?,
                _ => ordinary.file_with_segments(segments)?,
            };
            result.names.extend(self.report_names());
            return Ok(result);
        }
        let pack = self.build_with_transport(rom, dataset, RaceTransport::Stock)?;
        Ok(super::Compiled {
            pack,
            used: mods.layers.iter().map(|layer| layer.title()).collect(),
            names: self.report_names(),
            ..Default::default()
        })
    }

    fn report_names(&self) -> Vec<String> {
        let races = self.races.iter().map(|(slot, entry)| {
            format!("{}: race {} = {slot:04}", entry.owner.mod_id, entry.owner.key)
        });
        let edits = self.race_edits.iter().map(|(slot, entry)| {
            format!("{}: stock race {} = {slot:04}", entry.owner.mod_id, entry.owner.key)
        });
        let jobs = self.jobs.iter().map(|(slot, entry)| {
            format!("{}: job {} = {slot:04}", entry.owner.mod_id, entry.owner.key)
        });
        races.chain(edits).chain(jobs).collect()
    }
}

/// Compile in memory for the experimental authoring command.
pub(super) fn check(mods: &Resolved, rom: &[u8], dataset: Option<&Dataset>) -> Result<String, String> {
    let profile = Profile::resolve(mods)?;
    let pack = AssetPack::decode(&profile.build_with_dataset(rom, dataset)?)?;
    let mut report = String::new();
    for (slot, entry) in profile.races {
        let race = entry.owner;
        report.push_str(&format!("Race {slot:04} {}:{}\n", race.mod_id, race.key));
    }
    for (slot, entry) in profile.race_edits {
        let owner = entry.owner;
        report.push_str(&format!("Stock race {slot:04} edit {}:{}\n", owner.mod_id, owner.key));
    }
    for (slot, job) in profile.jobs {
        report.push_str(&format!(
            "Job {slot:04} {}:{}\n",
            job.owner.mod_id, job.owner.key
        ));
    }
    report.push_str(&format!(
        "Draft compiled in memory with {} segments\n",
        pack.segments().len()
    ));
    Ok(report)
}

pub(super) fn build(mods: &Resolved, rom: &[u8], dataset: Option<&Dataset>) -> Result<Vec<u8>, String> {
    Profile::resolve(mods)?.build_with_dataset(rom, dataset)
}

#[cfg(test)]
#[path = "mod_race_rules_tests.rs"]
mod tests;
