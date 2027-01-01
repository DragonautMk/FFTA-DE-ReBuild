//! Draft race definitions in the existing selected mod layers.

use super::{dependency_layers, Manifest, Resolved};
use crate::mod_versions::check_id;
use gba_core::{
    asset_pack::{self, AssetPack, Extension, ModAssetOwner},
    ffta_rom,
    rom_data::{conditional_descriptor_banks, job_requirement_assets, metadata52, race_assets, recruit_assets},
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
    starter: Option<Starter>,
    recruit: Option<Recruit>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Starter {
    job: String,
    level: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recruit {
    list: String,
    candidate: usize,
    job: String,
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
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    race: String,
    template: u8,
    first_ability: Option<u8>,
    last_ability: Option<u8>,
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
    race: Claim<Race>,
    jobs: BTreeMap<u8, Claim<Job>>,
    requirements: BTreeMap<u8, BTreeMap<u8, u8>>,
    starter: Option<(u8, u8)>,
    recruit: Option<(Recruit, u8)>,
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
        let mut jobs = BTreeMap::new();
        let mut scopes = BTreeMap::new();
        let mut starter: Option<(usize, Starter)> = None;
        let mut recruit: Option<(usize, Recruit)> = None;
        for (at, layer) in mods.layers.iter().enumerate() {
            let files = layer
                .read()
                .map_err(|errors| format!("{}: {}", layer.title(), errors.join("\n")))?;
            let Some(bytes) = files.get(FILE) else {
                continue;
            };
            let mut resolve_layer = || -> Result<(), String> {
                let File {
                    schema,
                    races: new_races,
                    jobs: new_jobs,
                    starter: new_starter,
                    recruit: new_recruit,
                } = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
                if schema != SCHEMA
                    || new_races.is_empty() && new_jobs.is_empty() && new_starter.is_none() && new_recruit.is_none()
                {
                    return Err(format!(
                        "Expected {SCHEMA} with a race, job, starter or recruit definition"
                    ));
                }
                for (key, entry) in new_races {
                    let slot = id(&key, race_id..=race_id, "race")?;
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
                let allowed = dependency_layers(mods, at);
                for (key, entry) in new_jobs {
                    let slot = id(&key, first_job..=127, "job")?;
                    let reference = &entry.data.race;
                    let known = races.get(&race_id).is_some_and(|race| {
                        *reference == format!("{}:{}", race.owner.mod_id, race.owner.key)
                            && (race.owner.mod_id == layer.manifest.id
                                || allowed.iter().any(|&index| {
                                    mods.layers[index].manifest.id == race.owner.mod_id
                                }))
                    });
                    if !known {
                        return Err(format!("job {slot:04}: race {reference:?} needs a selected definition from this mod or a required mod"));
                    }
                    claim(&mut jobs, &layer.manifest, slot, entry, "job")?;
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
        let race = races
            .remove(&race_id)
            .ok_or_else(|| format!("{FILE}: the selected mods do not define an additional race"))?;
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
            Ok::<_, String>((slot, starter.level))
        }).transpose()?;
        let recruit = recruit.map(|(at, recruit)| {
            let slot = resolve_job(at, "recruit", &recruit.job)?;
            Ok::<_, String>((recruit, slot))
        }).transpose()?;
        Ok(Self {
            race,
            jobs,
            requirements,
            starter,
            recruit,
        })
    }

    fn owners(&self) -> Result<race_assets::RaceOwners, String> {
        race_assets::RaceOwners::new(
            self.race.owner.clone(),
            self.jobs
                .iter()
                .map(|(&slot, job)| (slot, job.owner.clone()))
                .collect(),
        )
    }

    fn build(&self, rom: &[u8]) -> Result<Vec<u8>, String> {
        let owners = self.owners()?;
        let banks = conditional_descriptor_banks::Catalog::from_rom(rom)?.decoded;
        let original_jobs = metadata52::Catalog::from_rom(rom)?.decoded;
        let rows = &banks.banks[usize::from(self.race.data.template - 1)].records;
        let mut jobs = self.jobs.iter().map(|(&slot, entry)| {
            let job = &entry.data;
            let source = original_jobs.records.get(usize::from(job.template))
                .filter(|record| record.routing == 0 && record.bytes_00_04[4] == self.race.data.template && record.bytes_06_1f[0] == 1)
                .ok_or_else(|| format!("{FILE} job {slot:04}: template {} must be a direct playable job of stock race {}", job.template, self.race.data.template))?;
            let mut row = source.clone();
            row.bytes_00_04[2] = slot - metadata52::RECORD_COUNT as u8 + 1;
            row.bytes_00_04[4] = race_assets::FIRST_ADDED_RACE;
            row.bytes_20_33[0x0e] = job.first_ability.unwrap_or(source.bytes_20_33[0x0e]);
            row.bytes_20_33[0x0f] = job.last_ability.unwrap_or(source.bytes_20_33[0x0f]);
            Ok(row)
        }).collect::<Result<Vec<_>, String>>()?;
        let first = metadata52::RECORD_COUNT as u8;
        for (&slot, required) in &self.requirements {
            for (&target, &count) in required {
                let job = &jobs[usize::from(target - first)];
                let [start, end] = [job.bytes_20_33[0x0e], job.bytes_20_33[0x0f]];
                let available = rows
                    .get(usize::from(start)..=usize::from(end))
                    .map_or(0, |descriptors| {
                        descriptors.iter().filter(|row| row.kind == 1).count()
                    });
                if available < usize::from(count) {
                    return Err(format!("{FILE} job {slot:04}: requires {count} mastered actions from job {target:04}, which has {available}"));
                }
            }
        }
        let mut extension = Extension::default();
        let requirements: Vec<_> = self.requirements.values().cloned().collect();
        let mut segments = job_requirement_assets::append_race_requirements(
            rom,
            &requirements,
            &mut jobs,
            &mut extension,
        )?;
        segments.extend(race_assets::build_owned_race_probe(
            rom,
            rows,
            &jobs,
            &owners,
            &mut extension,
        )?);
        segments.extend(race_assets::build_result_dialogue(
            rom,
            self.race.data.template,
            &mut extension,
        )?);
        if let Some((job, level)) = self.starter {
            segments.extend(race_assets::build_starter_probe(
                rom,
                job,
                level,
                &mut extension,
            )?);
        }
        if let Some((recruit, job)) = &self.recruit {
            segments.push(
                recruit_assets::build_race_candidate(rom, &recruit.list, recruit.candidate, *job)
                    .map_err(|error| format!("{FILE} {error}"))?,
            );
        }
        let digest = ffta_rom::EUROPE_SHA256.as_bytes();
        let hash = std::array::from_fn(|i| {
            u8::from_str_radix(std::str::from_utf8(&digest[i * 2..i * 2 + 2]).unwrap(), 16).unwrap()
        });
        asset_pack::encode_race_probe(hash, segments, &owners)
    }
}

/// Compile in memory so experimental packs never go through the public runtime loader.
pub(super) fn check(mods: &Resolved, rom: &[u8]) -> Result<String, String> {
    let profile = Profile::resolve(mods)?;
    let pack = AssetPack::decode(&profile.build(rom)?)?;
    let race = &profile.race.owner;
    let mut report = format!("Race 0024 {}:{}\n", race.mod_id, race.key);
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

pub(super) fn build(mods: &Resolved, rom: &[u8]) -> Result<Vec<u8>, String> {
    Profile::resolve(mods)?.build(rom)
}

#[cfg(test)]
#[path = "mod_race_rules_tests.rs"]
mod tests;
