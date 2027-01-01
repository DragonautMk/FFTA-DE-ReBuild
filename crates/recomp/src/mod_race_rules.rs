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
    rom_data::{ability_assets::encode_ap_cost, conditional_descriptor_banks, job_requirement_assets, metadata52, race_assets, recruit_assets, text_assets},
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const FILE: &str = "data/new_races.json";
const SCHEMA: &str = "ffta-new-races-probe-1";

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
    starter: Option<Starter>,
    recruit: Option<Recruit>,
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

fn claim<T>(
    claims: &mut BTreeMap<u8, Claim<T>>,
    manifest: &Manifest,
    id: u8,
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

fn id(key: &str, range: std::ops::RangeInclusive<u8>, kind: &str) -> Result<u8, String> {
    key.parse::<u8>()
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
    races: BTreeMap<u8, Claim<Race>>,
    race_edits: BTreeMap<u8, Claim<RaceEdit>>,
    art: FolderEdits,
    job_races: BTreeMap<u8, u8>,
    jobs: BTreeMap<u8, Claim<Job>>,
    requirements: BTreeMap<u8, BTreeMap<u8, u8>>,
    starter: Option<(Starter, u8)>,
    recruit: Option<(Recruit, u8)>,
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
        if mods
            .winners
            .keys()
            .any(|place| place.split(' ').next() == Some(FILE))
        {
            return Err(format!(
                "{FILE}: use an explicit owner override for each slot"
            ));
        }

        let race_id = race_assets::FIRST_ADDED_RACE;
        let first_job = metadata52::RECORD_COUNT as u8;
        let mut races = BTreeMap::new();
        let mut race_edits = BTreeMap::new();
        let mut jobs = BTreeMap::new();
        let mut job_races = BTreeMap::new();
        let mut scopes = BTreeMap::new();
        let mut contents = Vec::with_capacity(mods.layers.len());
        let mut starter: Option<(usize, Starter)> = None;
        let mut recruit: Option<(usize, Recruit)> = None;
        for (at, layer) in mods.layers.iter().enumerate() {
            let files = layer
                .read()
                .map_err(|errors| format!("{}: {}", layer.title(), errors.join("\n")))?;
            let art_files = files.iter().filter(|(name, _)| {
                [NEW_SPRITES_FOLDER, NEW_PORTRAITS_FOLDER, PARTY_IMAGES_FOLDER]
                    .iter().any(|folder| name.starts_with(folder))
            }).map(|(name, bytes)| (name.clone(), bytes.clone())).collect();
            contents.push(art_files);
            let Some(bytes) = files.get(FILE) else {
                continue;
            };
            let mut resolve_layer = || -> Result<(), String> {
                let File {
                    schema,
                    races: new_races,
                    jobs: new_jobs,
                    race_edits: new_edits,
                    starter: new_starter,
                    recruit: new_recruit,
                } = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
                if schema != SCHEMA
                    || new_races.is_empty() && new_jobs.is_empty() && new_edits.is_empty()
                        && new_starter.is_none() && new_recruit.is_none()
                {
                    return Err(format!(
                        "Expected {SCHEMA} with a race, job, race edit, starter or recruit definition"
                    ));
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
        if races.is_empty() && race_edits.is_empty() {
            return Err(format!("{FILE}: the selected mods must define or edit a race"));
        }
        if !races.is_empty() && !races.contains_key(&race_id) {
            return Err(format!("{FILE}: the selected mods must define race {race_id:04} first"));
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
            races,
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
        )
    }

    #[cfg(test)]
    fn build(&self, rom: &[u8]) -> Result<Vec<u8>, String> {
        self.build_with_dataset(rom, None)
    }

    fn build_job_names(
        &self,
        dataset: Option<&Dataset>,
        extension: &mut Extension,
        segments: &mut Vec<Segment>,
    ) -> Result<BTreeMap<u8, u16>, String> {
        let named = self.jobs.iter().filter_map(|(&slot, job)| {
            job.data.name.as_ref().map(|name| (slot, name))
        });
        if named.clone().next().is_none() {
            return Ok(BTreeMap::new());
        }
        let dataset = dataset.ok_or("Added class names require --dataset with an authenticated EUR dataset")?;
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
            .map_err(|errors| format!("{FILE} class names: {}", errors.join("\n")))?);
        Ok(ids)
    }

    fn build_with_dataset(&self, rom: &[u8], dataset: Option<&Dataset>) -> Result<Vec<u8>, String> {
        let banks = conditional_descriptor_banks::Catalog::from_rom(rom)?.decoded;
        let digest = ffta_rom::EUROPE_SHA256.as_bytes();
        let hash = std::array::from_fn(|i| {
            u8::from_str_radix(std::str::from_utf8(&digest[i * 2..i * 2 + 2]).unwrap(), 16).unwrap()
        });
        let mut segments = Vec::new();
        for (&race, edit) in &self.race_edits {
            let bank = &banks.banks[usize::from(race - 1)];
            for (row, lesson) in edit_lessons(
                &edit.data.ability_ap, &edit.data.ability_assignments, bank, &banks, race,
            )? {
                let offset = bank.source_offset + u32::from(row) * 8;
                let original = bank.records[usize::from(row)].bytes();
                let bytes = lesson.bytes();
                if original[..6] != bytes[..6] {
                    segments.push(Segment { offset, bytes: bytes[..6].to_vec() });
                }
                if original[7] != bytes[7] {
                    segments.push(Segment { offset: offset + 7, bytes: vec![bytes[7]] });
                }
            }
        }
        // Stock lesson edits add no persistent IDs or discovery data.
        if self.races.is_empty() {
            return asset_pack::encode(hash, [0; 32], segments);
        }

        let owners = self.owners()?;
        let mut extension = Extension::default();
        let names = self.build_job_names(dataset, &mut extension, &mut segments)?;
        let graphics = if self.art.new_sprite_sheets.is_empty() && self.art.new_portraits.is_empty() {
            assets::RaceArt::default()
        } else {
            let dataset = dataset.ok_or("Added class art requires --dataset with an authenticated EUR dataset")?;
            if dataset.rom_sha256 != hash {
                return Err("The EUR race pack and graphics dataset must use the same ROM".into());
            }
            let mut sprite_jobs = BTreeMap::<&str, BTreeSet<u8>>::new();
            for entry in self.jobs.values() {
                for name in [&entry.data.sprite, &entry.data.alternate_sprite].into_iter().flatten() {
                    sprite_jobs.entry(name.as_str()).or_default().insert(entry.data.template);
                }
            }
            assets::build_race_art(dataset, &self.art, &sprite_jobs, &mut extension, &mut segments)?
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
            ffta_rom::EUROPE_SHA256, &party_images, &mut extension,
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
            if let Some(name) = names.get(&slot) {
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
        segments.extend(job_requirement_assets::append_race_requirements(
            rom,
            &requirements,
            &mut jobs,
            &mut extension,
        )?);
        segments.extend(race_assets::build_owned_races_probe(
            rom,
            &rows,
            &jobs,
            &owners,
            &mut extension,
        )?);
        segments.extend(race_assets::build_result_dialogue(
            rom,
            &templates,
            &mut extension,
        )?);
        let loadout = |place, job, equipment, abilities: &[u8]| {
            race_assets::UnitLoadout::new(rom, equipment, abilities, rows[&self.job_races[&job]])
                .map_err(|error| format!("{FILE} {place}: {error}"))
        };
        if let Some((starter, job)) = &self.starter {
            let payload = loadout("starter", *job, starter.equipment, &starter.abilities)?;
            segments.extend(race_assets::build_starter_probe(
                rom,
                *job,
                starter.level,
                &payload,
                &mut extension,
            )?);
        }
        if let Some((recruit, job)) = &self.recruit {
            let payload = loadout("recruit", *job, recruit.equipment, &recruit.abilities)?;
            segments.extend(recruit_assets::build_race_candidate(
                rom, &recruit.list, recruit.candidate, *job, &payload, &mut extension,
            ).map_err(|error| format!("{FILE} {error}"))?);
        }
        asset_pack::encode_race_probe(hash, segments, &owners)
    }
}

/// Compile in memory so experimental packs never go through the public runtime loader.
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
