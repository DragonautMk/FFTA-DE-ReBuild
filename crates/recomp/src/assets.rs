//! `recomp assets`: export editable files from a verified dataset and build the compiled
//! pack that the game loads. Formats and rules: docs/asset_pack.md.
use crate::asset_files::{self, FolderEdits};
use crate::{mod_cache, mods, new_characters, rom_data};
use gba_core::asset_pack::{self, AssetPack, Extension, EXTENSION_START};
use gba_core::rom_data::audio_assets::Audio;
use gba_core::rom_data::font_assets::Font;
use gba_core::rom_data::icon_assets::{self, Choice, Icons};
use gba_core::rom_data::interface_assets::Interface;
use gba_core::rom_data::visual_effect_assets::Effects;
use gba_core::rom_data::item_assets;
use gba_core::rom_data::ability_assets::{AbilityLists, Names};
use gba_core::rom_data::battle_assets::Battles;
use gba_core::rom_data::color_mode_palettes::ColorModePalettes;
use gba_core::rom_data::conditional_descriptor_banks::DescriptorBanks;
use gba_core::rom_data::bg_packet_data::Programs;
use gba_core::rom_data::encounter_coordinates::EncounterCoordinates;
use gba_core::rom_data::encounter_headers::EncounterHeaders;
use gba_core::rom_data::encounter_unit_templates::EncounterUnitTemplates;
use gba_core::rom_data::event_assets::{self, EventSources};
use gba_core::rom_data::event_records12::EventRecords12;
use gba_core::rom_data::parameter_records27::ParameterRecords27;
use gba_core::rom_data::conditional_records8::Records8;
use gba_core::rom_data::records4::Records4;
use gba_core::rom_data::metadata12::Metadata12;
use gba_core::rom_data::indexed_records16::IndexedRecords16;
use gba_core::rom_data::conditional_property_masks::Masks;
use gba_core::rom_data::equipment_assets::{self, Equipment, Wearer};
use gba_core::rom_data::job_requirement_assets::{self, Requirements};
use gba_core::rom_data::conditional_descriptor_bank_zero::BankZero;
use gba_core::rom_data::new_consumable_assets;
use gba_core::rom_data::new_language_assets;
use gba_core::rom_data::new_item_assets::{self, NewItems};
use gba_core::rom_data::metadata4::Metadata4;
use gba_core::rom_data::law_assets::{self, Laws};
use gba_core::rom_data::new_game_assets::{self, NewGame};
use gba_core::rom_data::rule_assets::{self, Rules};
use gba_core::rom_data::progress_assets::{self, Progress};
use gba_core::rom_data::random_item_assets::{self, RandomItems};
use gba_core::rom_data::recruit_assets::{self, Recruits};
use gba_core::rom_data::observed_lz::ObservedLzBlock;
use gba_core::rom_data::world_map_assets::{self, WorldMap};
use gba_core::rom_data::world_map_picture_assets;
use gba_core::rom_data::world_map_route_assets::Routes;
use gba_core::rom_data::status_assets::{self, StatusRules};
use gba_core::rom_data::white_flowers_isolated_values::WhiteFlowersIsolatedValues;
use gba_core::rom_data::indexed_graphics::IndexedGraphics;
use gba_core::rom_data::item_links::Links;
use gba_core::rom_data::items::{self, Items};
use gba_core::rom_data::map_assets::Maps;
use gba_core::rom_data::map_picture_assets::Pictures;
use gba_core::rom_data::metadata14::Metadata14;
use gba_core::rom_data::metadata28::Metadata28;
use gba_core::rom_data::indexed_words_3959::IndexedWords3959;
use gba_core::rom_data::metadata16::Metadata16;
use gba_core::rom_data::metadata52::Metadata52;
use gba_core::rom_data::mission_records70::Records70;
use gba_core::rom_data::obj_graphics::Graphics;
use gba_core::rom_data::obj_lists::Lists;
use gba_core::rom_data::palette_assets;
use gba_core::rom_data::portrait_assets::{self, Portraits};
use gba_core::rom_data::record_assets::{self, RecordTable, Value, ABILITIES, CHARACTERS, CLANS, EFFECTS, JOBS, MISSIONS, RUMORS, SCENES};
use gba_core::rom_data::script_archive::ScriptArchive;
use gba_core::rom_data::script_text::ScriptText;
use gba_core::rom_data::sprite_assets::{self, Sprites, User};
use gba_core::rom_data::text_assets::{self, Letters, Table, TextSources};
use gba_core::rom_data::text_catalogs::TextCatalogs;
use serde::{de::DeserializeOwned, Deserialize};
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const USAGE: &str =
    "recomp assets export <dataset> <folder> | hd-template <dataset> <folder> | build [--rom <EUR ROM>] <dataset> <folder>... <pack> | check [--rom <EUR ROM>] <dataset> <folder>... | check-race-probe <EUR ROM> [--dataset <dataset>] <mod folder>... | build-race-probe <EUR ROM> [--dataset <dataset>] <mod folder>... <pack> | schemas <dataset> <mod folder> | inspect <pack>";
/// "Magic Trophy", in the numbers shared by all items.
const FIRST_MISSION_ITEM: usize = 395;

/// The manifest fields needed here; the full schema belongs to `rom_data`.
#[derive(Deserialize)]
struct Manifest {
    source_rom_sha256: String,
    resources: Vec<Resource>,
}
#[derive(Deserialize)]
struct Resource {
    id: String,
    path: String,
    sha256: String,
    sources: Vec<Span>,
}
#[derive(Deserialize)]
struct Span {
    offset: u32,
    length: usize,
}
impl Resource {
    fn read(&self, directory: &Path) -> Result<Vec<u8>, String> {
        let path = directory.join(&self.path);
        let bytes = read(&path)?;
        if hex(&Sha256::digest(&bytes)) != self.sha256 {
            return Err(format!("{} does not match the dataset manifest", path.display()));
        }
        Ok(bytes)
    }
}

pub struct Dataset {
    pub rom_sha256: [u8; 32],
    pub sha256: [u8; 32],
    catalogs: TextCatalogs,
    script: ScriptText,
    pub items: Items,
    pub palettes: ColorModePalettes,
    pub portraits: Portraits,
    /// One for each folder of menu pictures.
    pub icons: Vec<Icons>,
    pub ability_lists: AbilityLists,
    pub battles: Battles,
    characters: Metadata14,
    /// Source bytes of each record table, in `record_assets::TABLES` order.
    pub records: [Vec<u8>; 9],
    directory: PathBuf,
    manifest: Manifest,
    /// Read on first use: most mods change no sprite, and their data is large.
    sprites: OnceCell<Sprites>,
    /// Likewise.
    font: OnceCell<Font>,
    maps: OnceCell<Maps>,
    map_pictures: OnceCell<Pictures>,
    interface: OnceCell<Interface>,
    world_pictures: OnceCell<world_map_picture_assets::Pictures>,
    visual_effects: OnceCell<Effects>,
    audio: OnceCell<Audio>,
    /// The archive of the events, and the missions that start with each of them.
    events: OnceCell<(ScriptArchive, BTreeMap<usize, Vec<String>>)>,
}
impl Dataset {
    /// What each action and reaction does with the statuses of a unit.
    pub fn status_rules(&self) -> Result<Metadata12, String> {
        let rules: Metadata12 = self.manifest.load(&self.directory, "gameplay.linked-metadata12")?;
        rules.validate()?;
        Ok(rules)
    }
    /// What the laws forbid, and the laws of each day.
    fn laws(&self) -> Result<law_assets::Tables, String> {
        let laws: IndexedRecords16 = self.manifest.load(&self.directory, "gameplay.indexed-records16")?;
        let first: WhiteFlowersIsolatedValues = self.manifest.load(&self.directory, "engine.white-flowers-isolated-values")?;
        first.validate()?;
        let mut calendar: Vec<u8> = first.row.iter().flat_map(|law| law.to_le_bytes()).collect();
        let rest = self.manifest.spans(&self.directory, "gameplay.grouped-selection-tables")?;
        let rest = rest.iter().find(|(at, _)| *at == law_assets::CALENDAR_REST);
        calendar.extend(&rest.ok_or("The dataset has no calendar of laws; extract the European ROM again")?.1);
        law_assets::Tables::new(laws.source_bytes()?, calendar)
    }
    fn law_name(&self, entry: usize) -> Result<String, String> {
        self.sources().markup(Table::from_name(law_assets::NAMES_TABLE).unwrap(), 0, entry)
    }
    pub fn export_laws(&self) -> Result<Laws, String> {
        self.laws()?.export(|entry| self.law_name(entry))
    }
    /// How the clan grows, what the towns offer and what monsters eat.
    fn progress(&self) -> Result<progress_assets::Tables, String> {
        progress_assets::Tables::new(
            &self.manifest.load(&self.directory, "gameplay.progression-rewards")?,
            &self.manifest.load(&self.directory, "gameplay.progression-gates")?,
            &self.manifest.load(&self.directory, "gameplay.progression-selection-gates")?,
            &self.manifest.load(&self.directory, "gameplay.trade-parameters")?,
            &self.manifest.load(&self.directory, "gameplay.item-effect-parameters")?,
            &self.manifest.load(&self.directory, "gameplay.evaluation-parameters")?,
        )
    }
    fn clan_title(&self, entry: usize) -> Result<String, String> {
        self.sources().markup(Table::from_name(progress_assets::TITLES_TABLE).unwrap(), 0, entry)
    }
    pub fn export_progress(&self) -> Result<Progress, String> {
        self.progress()?.export(|entry| self.clan_title(entry))
    }
    /// Who can join after a mission.
    fn recruits(&self) -> Result<recruit_assets::Table, String> {
        let tables = self.manifest.spans(&self.directory, "gameplay.grouped-selection-tables")?;
        let rows = tables.iter().find(|(at, _)| *at == recruit_assets::SOURCE);
        recruit_assets::Table::new(rows.map_or(&[], |rows| &rows.1))
    }
    /// The bytes from here on, or none.
    fn span(&self, id: &str, source: u32) -> Result<Vec<u8>, String> {
        let spans = self.manifest.spans(&self.directory, id)?;
        Ok(spans.into_iter().find(|(at, _)| *at == source).map(|span| span.1).unwrap_or_default())
    }
    /// What the jobs can wear.
    fn equipment(&self) -> Result<Masks, String> {
        self.manifest.load(&self.directory, "gameplay.conditional-property-masks")
    }
    pub fn export_equipment(&self) -> Result<Equipment, String> {
        let jobs = &self.records[0];
        let mut names = vec![String::new(); equipment_assets::LAST_SET + 1];
        for (id, job) in jobs.chunks(JOBS.record_bytes).enumerate().take(JOBS.count) {
            let Some(entry) = JOBS.name_entry(jobs, id) else { continue };
            let Some(label) = names.get_mut(usize::from(job[equipment_assets::JOB_SET])) else { continue };
            let name = self.sources().markup(Table::from_name(JOBS.names).unwrap(), 0, entry)?;
            if !label.split(", ").any(|known| known == name) {
                label.push_str(if label.is_empty() { "" } else { ", " });
                label.push_str(&name);
            }
        }
        equipment_assets::export(&self.equipment()?, |set| names[set].clone())
    }
    fn requirements(&self) -> Result<Metadata4, String> {
        self.manifest.load(&self.directory, "gameplay.linked-metadata4")
    }
    pub fn export_requirements(&self) -> Result<Requirements, String> {
        let jobs = &self.records[0];
        job_requirement_assets::export(&self.requirements()?, jobs, |id| self.record_name(&JOBS, jobs, id))
    }
    /// What `random_1` and the others give.
    pub fn random_items(&self) -> Result<random_item_assets::Table, String> {
        random_item_assets::Table::new(&self.span("gameplay.grouped-selection-tables", random_item_assets::SOURCE)?)
    }
    /// Regions, their treasures and the clans that appear there.
    fn world_map(&self) -> Result<world_map_assets::Tables, String> {
        let kinds: IndexedWords3959 = self.manifest.load(&self.directory, "gameplay.indexed-words-3959a4")?;
        let banks = self.span("gameplay.menu-selection-banks", world_map_assets::BANKS_SOURCE)?;
        world_map_assets::Tables::new(kinds.source_bytes()?, &banks, &self.manifest.load(&self.directory, "gameplay.selection-byte-tables")?)
    }
    fn region_name(&self, entry: usize) -> Result<String, String> {
        self.sources().markup(Table::from_name("strings/names").unwrap(), 0, entry)
    }
    pub fn export_world_map(&self) -> Result<WorldMap, String> {
        let map = self.world_map()?.export(|entry| self.region_name(entry))?;
        let (places, roads) = self.world_routes()?.export();
        Ok(WorldMap { places, roads, palettes: self.world_pictures()?.export_palettes(), ..map })
    }
    fn world_routes(&self) -> Result<Routes, String> {
        Routes::new(self.manifest.load(&self.directory, "gameplay.world-nodes")?, self.manifest.load(&self.directory, "gameplay.world-roads")?)
    }
    pub fn world_pictures(&self) -> Result<&world_map_picture_assets::Pictures, String> {
        if self.world_pictures.get().is_none() {
            let blocks: ObservedLzBlock = self.manifest.load(&self.directory, "graphics.observed-lz-block")?;
            let bank = blocks.vram_bank.ok_or("The dataset has no world map; extract the European ROM again")?;
            let plain: gba_core::rom_data::ui_raw_transfers::RawTransfers = self.manifest.load(&self.directory, "graphics.ui-raw-transfers")?;
            let pictures = world_map_picture_assets::Pictures::new(bank.blocks.each_ref().map(|block| &block.decoded[..]), |at| plain.byte_at(at))?;
            let _ = self.world_pictures.set(pictures);
        }
        Ok(self.world_pictures.get().unwrap())
    }
    pub fn export_recruits(&self) -> Result<Recruits, String> {
        self.recruits()?.export(&self.ability_lists)
    }
    pub fn maps(&self) -> Result<&Maps, String> {
        if self.maps.get().is_none() {
            let programs: Programs = self.manifest.load(&self.directory, "graphics.bg-packet-programs")?;
            let ground = &programs.auxiliary;
            let _ = self.maps.set(Maps::new(ground, &programs.halfwords, self.battles.by_map(ground.descriptor_programs.len()))?);
        }
        Ok(self.maps.get().unwrap())
    }
    pub fn map_pictures(&self) -> Result<&Pictures, String> {
        if self.map_pictures.get().is_none() {
            let programs: Programs = self.manifest.load(&self.directory, "graphics.bg-packet-programs")?;
            let _ = self.map_pictures.set(Pictures {
                graphics: self.manifest.load(&self.directory, "graphics.bg-main-graphics")?,
                planes: programs.paired,
                bases: self.manifest.load(&self.directory, "graphics.bg-base-palettes")?,
                alternates: self.manifest.load(&self.directory, "graphics.bg-alternate-palettes")?,
                transfers: self.manifest.load(&self.directory, "graphics.bg-transfer-programs")?,
            });
        }
        Ok(self.map_pictures.get().unwrap())
    }
    pub fn interface(&self) -> Result<&Interface, String> {
        if self.interface.get().is_none() {
            let packed: Graphics = self.manifest.load(&self.directory, "graphics.obj-custom-banks")?;
            let more: gba_core::rom_data::ui_graphics::Graphics = self.manifest.load(&self.directory, "graphics.ui-custom-banks")?;
            let plain: gba_core::rom_data::ui_raw_transfers::RawTransfers = self.manifest.load(&self.directory, "graphics.ui-raw-transfers")?;
            let palettes: gba_core::rom_data::ui_palettes::Palettes = self.manifest.load(&self.directory, "graphics.ui-raw-palettes")?;
            let color = |at: u32| {
                let bank = palettes.banks.iter().find(|bank| (bank.source_offset..bank.source_offset + bank.colors.len() as u32 * 2).contains(&at))?;
                Some(bank.colors[(at - bank.source_offset) as usize / 2].to_le_bytes()[at as usize % 2])
            };
            let byte = |at| self.palettes.byte_at(at).or_else(|| plain.byte_at(at)).or_else(|| color(at));
            let _ = self.interface.set(Interface::new(packed.banks.iter().chain(&more.banks), byte)?);
        }
        Ok(self.interface.get().unwrap())
    }
    /// Reads bytes of the extracted palettes by ROM offset: the Color Mode books, the raw
    /// interface banks and the raw transfers, which hold the banks of each Color Mode with their
    /// tables. None where the dataset has nothing.
    pub fn palette_reader(&self) -> Result<impl Fn(u32) -> Option<u8> + '_, String> {
        let banks: gba_core::rom_data::ui_palettes::Palettes = self.manifest.load(&self.directory, "graphics.ui-raw-palettes")?;
        let plain: gba_core::rom_data::ui_raw_transfers::RawTransfers = self.manifest.load(&self.directory, "graphics.ui-raw-transfers")?;
        Ok(move |at: u32| {
            self.palettes.byte_at(at).or_else(|| plain.byte_at(at)).or_else(|| {
                let bank = banks.banks.iter().find(|bank| (bank.source_offset..bank.source_offset + bank.colors.len() as u32 * 2).contains(&at))?;
                Some(bank.colors[(at - bank.source_offset) as usize / 2].to_le_bytes()[at as usize % 2])
            })
        })
    }
    pub fn visual_effects(&self) -> Result<&Effects, String> {
        if self.visual_effects.get().is_none() {
            let programs = self.manifest.load(&self.directory, "graphics.blend-programs")?;
            let mut spans = BTreeMap::new();
            for id in ["graphics.tilemap-type2-transfers", "graphics.tilemap-type3-transfers", "graphics.physical-compact-obj-banks"] {
                spans.extend(self.manifest.spans(&self.directory, id)?);
            }
            let byte = |at: u32| spans.range(..=at).next_back().and_then(|(start, bytes)| bytes.get((at - start) as usize).copied());
            let _ = self.visual_effects.set(Effects::new(&programs, byte)?);
        }
        Ok(self.visual_effects.get().unwrap())
    }
    pub fn audio(&self) -> Result<&Audio, String> {
        if self.audio.get().is_none() {
            let directory = self.manifest.load(&self.directory, "audio.m4a-directory")?;
            let tones = self.manifest.load(&self.directory, "audio.m4a-tones")?;
            let sequences = self.manifest.load(&self.directory, "audio.m4a-sequences")?;
            let _ = self.audio.set(Audio::new(directory, tones, sequences)?);
        }
        Ok(self.audio.get().unwrap())
    }
    pub fn events(&self) -> Result<EventSources<'_>, String> {
        if self.events.get().is_none() {
            let archive: ScriptArchive = self.manifest.load(&self.directory, "engine.script-archive")?;
            let mut first: BTreeMap<usize, Vec<String>> = BTreeMap::new();
            for (id, scene) in self.records[4].chunks_exact(SCENES.record_bytes).enumerate().filter(|(_, scene)| scene[1] != 0) {
                first.entry(scene[1].into()).or_default().extend(self.missions_of(id)?);
            }
            let _ = self.events.set((archive, first));
        }
        let (archive, missions) = self.events.get().unwrap();
        EventSources::new(archive, &self.script, missions.clone())
    }
    pub fn font(&self) -> Result<&Font, String> {
        if self.font.get().is_none() {
            let font = Font::new(self.manifest.load(&self.directory, "font.complete-bank")?)?;
            let _ = self.font.set(font);
        }
        Ok(self.font.get().unwrap())
    }
    pub fn sources(&self) -> TextSources<'_> {
        TextSources { catalogs: &self.catalogs, script: &self.script }
    }
    /// English names of the missions that use a scene.
    fn missions_of(&self, scene: usize) -> Result<Vec<String>, String> {
        let table = Table::from_name(MISSIONS.names).unwrap();
        let missions = self.records[2].chunks_exact(MISSIONS.record_bytes).enumerate().filter(|(_, mission)| usize::from(mission[0x45]) == scene);
        missions.filter_map(|(id, _)| MISSIONS.name_entry(&self.records[2], id)).map(|entry| self.sources().markup(table, 0, entry)).collect()
    }
    /// The abilities that have an effect: the first ones by name, then how many more.
    fn abilities_with(&self, effect: usize) -> Result<String, String> {
        const SHOWN: usize = 6;
        let (mut names, mut more) = (Vec::new(), 0);
        for (id, ability) in self.records[1].chunks_exact(ABILITIES.record_bytes).enumerate().skip(1) {
            if !ability[0x0c..0x10].iter().any(|number| usize::from(*number) == effect) {
                continue;
            }
            let name = self.record_name(&ABILITIES, &self.records[1], id)?;
            match names.len() {
                _ if name == "-" || names.contains(&name) => {}
                SHOWN => more += 1,
                _ => names.push(name),
            }
        }
        let more = if more == 0 { String::new() } else { format!(" and {more} more") };
        Ok(names.join(", ") + &more)
    }
    /// English name of a record, the label shown beside its number.
    pub fn record_name(&self, table: &RecordTable, source: &[u8], id: usize) -> Result<String, String> {
        let entry = table.name_entry(source, id).ok_or("no such record")?;
        if table.id == SCENES.id {
            return Ok(self.missions_of(id)?.join(", "));
        }
        if table.id == EFFECTS.id {
            return self.abilities_with(id);
        }
        if table.id == CHARACTERS.id && entry == 0 {
            return Ok(String::new());
        }
        self.sources().markup(Table::from_name(table.names).unwrap(), 0, entry)
    }
    /// The sprites of jobs and characters.
    fn unit_users(&self) -> Result<Vec<User>, String> {
        // The code asks for this one by number.
        let mut users = vec![User { sprite: 230, name: "Frog status".into(), palette: String::new(), weapon: false }];
        for (table, source) in [(&JOBS, &self.records[0]), (&CHARACTERS, &self.records[3])] {
            for id in 0..table.count {
                if table.name_entry(source, id).is_none() {
                    continue;
                }
                let name = self.record_name(table, source, id)?;
                let Some(fields) = table.export(source, id, &name)? else { continue };
                let text = |key| match fields.0.iter().find(|(field, _)| *field == key) {
                    Some((_, Value::Text(text))) => text.as_str(),
                    _ => "",
                };
                let palette = match text("clan_palette") {
                    "own_1" | "own_2" => format!("special/{}", text("clan_own_palette")),
                    shared => format!("units/{shared}"),
                };
                let name = if name.is_empty() { format!("character {id:04}") } else { name.clone() };
                for field in ["sprite", "alternate_sprite"] {
                    let number = fields.0.iter().find(|(key, _)| *key == field);
                    // Jobs that never fight have 0 as their sprite in water, the Soldier's number.
                    if let Some((_, Value::Number(sprite))) = number.filter(|(key, v)| *key == "sprite" || *v != Value::Number(0)) {
                        users.push(User { sprite: *sprite as usize, name: name.clone(), palette: palette.clone(), weapon: false });
                    }
                }
            }
        }
        Ok(users)
    }
    pub fn sprites(&self) -> Result<&Sprites, String> {
        if let Some(sprites) = self.sprites.get() {
            return Ok(sprites);
        }
        let mut users = self.unit_users()?;
        for (id, item) in self.items.records.iter().enumerate().skip(1) {
            let item = item_assets::export(item, self.item_name(id)?.0)?;
            // 0 stands for no picture.
            if let (Some(sprite @ 1..), Some(name), Some(palette)) = (item.attack_sprite, item.name, item.attack_palette) {
                users.push(User { sprite: sprite.into(), name, palette: format!("units/{palette}"), weapon: true });
            }
        }
        let source = sprite_source(&self.manifest, &self.directory)?;
        let sprites = Sprites::new(&source, &users, palette_assets::first_mode(&self.palettes)?)?;
        Ok(self.sprites.get_or_init(|| sprites))
    }
    /// English item name, and its entry in strings/names.
    pub fn item_name(&self, id: usize) -> Result<(String, u16), String> {
        let entry = self.items.records.get(id).ok_or("no such item")?.halfwords_00_06[0];
        let names = Table::from_name("strings/names").unwrap();
        Ok((self.sources().markup(names, 0, entry.into())?, entry))
    }
    /// Read only the resources used here, each checked against the dataset manifest.
    pub fn open(directory: &Path) -> Result<Self, String> {
        let path = directory.join("manifest.toml");
        let bytes = read(&path)?;
        let text = std::str::from_utf8(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let manifest: Manifest =
            toml::from_str(text).map_err(|e| format!("{}: {e}", path.display()))?;
        let jobs: Metadata52 = manifest.load(directory, "gameplay.linked-metadata52")?;
        let abilities: Metadata28 = manifest.load(directory, "gameplay.linked-metadata28")?;
        let missions: Records70 = manifest.load(directory, "gameplay.mission-records70")?;
        jobs.validate()?;
        abilities.validate()?;
        missions.validate()?;
        let catalogs: TextCatalogs = manifest.load(directory, "text.catalogs")?;
        catalogs.validate()?;
        let script: ScriptText = manifest.load(directory, "text.script-archives")?;
        script.validate()?;
        let graphics: Graphics = manifest.load(directory, "graphics.obj-custom-banks")?;
        let lists: Lists = manifest.load(directory, "graphics.obj-static-lists")?;
        let indexed: IndexedGraphics = manifest.load(directory, "graphics.indexed-archives")?;
        let characters: Metadata14 = manifest.load(directory, "gameplay.linked-metadata14")?;
        characters.validate()?;
        let portraits = {
            let sources = TextSources { catalogs: &catalogs, script: &script };
            let english = |table: &str, entry| sources.markup(Table::from_name(table).unwrap(), 0, entry);
            let jobs = jobs.source_bytes();
            Portraits::new(
                &graphics,
                &lists,
                &indexed,
                &jobs,
                &characters,
                |id| match JOBS.name_entry(&jobs, id) {
                    Some(entry) => english(JOBS.names, entry),
                    None => Ok("-".into()),
                },
                |entry| english("strings/story_names", entry),
            )?
        };
        let mut people = vec![0; characters.first_id as usize * CHARACTERS.record_bytes];
        people.extend(characters.records.iter().flat_map(|r| r.source_bytes()));
        let items: Items = manifest.load(directory, "gameplay.item-records")?;
        items.validate()?;
        let palettes: ColorModePalettes = manifest.load(directory, "graphics.color-mode-palettes")?;
        palettes.validate()?;
        let (ability_lists, battles, scenes) = {
            let sources = TextSources { catalogs: &catalogs, script: &script };
            let english = |table: &str, entry| sources.markup(Table::from_name(table).unwrap(), 0, entry);
            let jobs = jobs.source_bytes();
            let job_names = (0..JOBS.count)
                .map(|id| JOBS.name_entry(&jobs, id).map_or(Ok(String::new()), |entry| english(JOBS.names, entry)))
                .collect::<Result<_, _>>()?;
            let units: EncounterUnitTemplates = manifest.load(directory, "gameplay.encounter-unit-templates")?;
            let headers: EncounterHeaders = manifest.load(directory, "gameplay.encounter-headers")?;
            let events: EventRecords12 = manifest.load(directory, "gameplay.event-records12")?;
            let banks: DescriptorBanks = manifest.load(directory, "gameplay.conditional-descriptor-banks")?;
            units.validate()?;
            headers.validate()?;
            let coordinates: EncounterCoordinates = manifest.load(directory, "gameplay.encounter-coordinates")?;
            coordinates.validate_headers(&headers)?;
            events.validate()?;
            banks.validate()?;
            let labels = mission_labels(&missions.source_bytes(), &events, headers.headers.len(), english)?;
            let links: Links = manifest.load(directory, "gameplay.item-links")?;
            links.validate()?;
            let mut set_items = vec![String::new(); links.records.len()];
            for item in items.records.iter().skip(1) {
                let name = english("strings/names", item.halfwords_00_06[0].into())?;
                if let Some(label) = item.byte(item_assets::ABILITY_SET).and_then(|set| set_items.get_mut(usize::from(set))) {
                    label.push_str(if label.is_empty() { "" } else { ", " });
                    label.push_str(&name);
                }
            }
            let ability_name = |entry| english("strings/menu_labels", entry);
            (
                AbilityLists::new(&banks, jobs, job_names, &links, set_items, ability_name)?,
                Battles::new(&units, &headers, &coordinates, people.clone(), labels)?,
                events.source_bytes(),
            )
        };
        let parameters: ParameterRecords27 = manifest.load(directory, "gameplay.parameter-records27")?;
        parameters.validate()?;
        let mut clans = vec![0; CLANS.count * CLANS.record_bytes];
        for record in &parameters.records {
            let start = usize::from(record.index) * CLANS.record_bytes;
            clans[start..start + CLANS.record_bytes].copy_from_slice(&record.source_bytes());
        }
        let effects: Records4 = manifest.load(directory, "gameplay.linked-records4")?;
        effects.validate()?;
        let effects = effects.records.iter().flat_map(|record| record.source_bytes()).collect();
        let rumors: Records8 = manifest.load(directory, "gameplay.conditional-records8")?;
        rumors.validate()?;
        let rumors = rumors.records.iter().take(RUMORS.count).flat_map(|record| record.source_bytes()).collect();
        let mission_items: Metadata16 = manifest.load(directory, "gameplay.linked-metadata16")?;
        mission_items.validate()?;
        let mut dataset = Self {
            records: [jobs.source_bytes(), abilities.source_bytes(), missions.source_bytes(), people, scenes, clans, effects, rumors, mission_items.source_bytes()],
            rom_sha256: unhex(&manifest.source_rom_sha256)?,
            sha256: Sha256::digest(&bytes).into(),
            catalogs,
            portraits,
            icons: Vec::new(),
            ability_lists,
            battles,
            characters,
            items,
            palettes,
            script,
            directory: directory.into(),
            manifest,
            sprites: OnceCell::new(),
            font: OnceCell::new(),
            maps: OnceCell::new(),
            map_pictures: OnceCell::new(),
            interface: OnceCell::new(),
            world_pictures: OnceCell::new(),
            visual_effects: OnceCell::new(),
            audio: OnceCell::new(),
            events: OnceCell::new(),
        };
        dataset.icons = dataset.read_icons(&indexed)?;
        Ok(dataset)
    }
    /// The menu pictures, with the palettes the game gives them.
    fn read_icons(&self, indexed: &IndexedGraphics) -> Result<Vec<Icons>, String> {
        let missing = || "The dataset has no menu pictures; extract the European ROM again".to_string();
        let colors = palette_assets::first_mode(&self.palettes)?;
        let tables = self.manifest.spans(&self.directory, "graphics.indexed-tile-attributes")?;
        let table = |offset| tables.iter().find(|(at, _)| *at == offset).ok_or_else(missing);
        let banks = indexed.reader_banks.as_ref().ok_or_else(missing)?;
        let bank = |offset| banks.archives.iter().find(|archive| archive.source_offset == offset).ok_or_else(missing);
        let mut icons = Vec::new();

        let name = |id: usize| {
            let entry = match self.items.records.get(id) {
                _ if id == 0 => None,
                Some(item) => Some(item.halfwords_00_06[0].into()),
                // Mission items follow the items; the first ones are not shown as such.
                None => (id >= FIRST_MISSION_ITEM).then_some(id + 104),
            };
            let names = Table::from_name("strings/names").unwrap();
            entry.map_or(Ok(String::new()), |entry| self.sources().markup(names, 0, entry))
        };
        let names = (0..icon_assets::ITEMS.ids.end).map(name).collect::<Result<_, _>>()?;
        let (at, palettes) = table(0x3bd70c)?;
        let folder = |set: &icon_assets::Set| set.folder.to_string();
        let set = &icon_assets::ITEMS;
        icons.push(Icons::new(set, folder(set), bank(0x3bdb24)?, Choice::Table(*at, palettes), names, colors.clone())?);

        let set = &icon_assets::INTERFACE;
        let (at, first) = table(0x3c943c)?;
        let (_, rest) = table(0x3c9461)?;
        // Another resource owns the byte between them, half of a pair of equal ones.
        let palettes = [&first[..], &rest[..1], &rest[..]].concat();
        let archive = &indexed.white_flowers_direct.as_ref().ok_or_else(missing)?.archive;
        icons.push(Icons::new(set, folder(set), archive, Choice::Table(*at, &palettes), vec![], colors.clone())?);

        let set = &icon_assets::JOB_LABELS;
        let labels = indexed.additional.as_ref().ok_or_else(missing)?;
        for (folder, prefix) in set.folders().into_iter().zip(&labels.embedded_prefixes) {
            let start = prefix.source_offset + prefix.bytes.len() as u32;
            let archive = labels.archives.iter().find(|archive| archive.source_offset == start).ok_or_else(missing)?;
            let choice = Choice::Table(prefix.source_offset, &prefix.bytes);
            icons.push(Icons::new(set, folder, archive, choice, vec![], colors.clone())?);
        }

        // The game finds the picture from the unit's sprite and gives it the unit's palette.
        let set = &icon_assets::MENU_UNITS;
        let selectors = &indexed.vram_selectors.as_ref().ok_or_else(missing)?.program_indices;
        let users = self.unit_users()?;
        let palette = |id: usize| {
            let mut users = users.iter().filter(|user| selectors.get(user.sprite).is_some_and(|program| usize::from(*program) == id));
            // The last two are a sign and a gate; the monsters with their numbers are never listed.
            users.next().filter(|_| id < 52).map_or("units/blue", |user| &user.palette).to_string()
        };
        let choice = Choice::Elsewhere(set.ids.clone().map(palette).collect());
        icons.push(Icons::new(set, folder(set), bank(0x3b5acc)?, choice, vec![], colors.clone())?);

        // Help and notices stand on paper, the other titles on windows.
        let title = |id| if id < 2 { "interface/message" } else { "interface/window" };
        let sign = |id| if id == 1 { "units/red" } else { "units/blue" };
        let signs = indexed.white_flowers.as_ref().ok_or_else(missing)?;
        let objectives = [0x437300, 0x4483e4, 0x459e40, 0x46b2a4, 0x47c948].map(bank).into_iter().collect::<Result<Vec<_>, _>>()?;
        let contexts: Vec<_> = indexed.contexts.iter().map(|c| [c.value, c.secondary_program, c.primary_program]).collect();
        // The boxes of the objectives: 24x4 squares each, six per language.
        let boxes: gba_core::rom_data::ui_raw_transfers::dynamic_fragments::Fragments = self.manifest.load(&self.directory, "graphics.dynamic-raw-fragments")?;
        for (locale, boxes) in boxes.localized_queued.ok_or_else(missing)?.banks.iter().enumerate() {
            let mut add = |set: &'static icon_assets::Set, archive, palette: &dyn Fn(usize) -> &'static str, shapes| {
                let choice = Choice::Elsewhere(set.ids.clone().map(|id| palette(id).into()).collect());
                icons.push(Icons::new(set, set.folders()[locale].clone(), archive, choice, vec![], colors.clone())?.shaped(shapes)?);
                Ok::<_, String>(())
            };
            let set = &icon_assets::WINDOW_TITLES;
            let shapes = set.ids.clone().map(|id| icon_assets::title_shape(&contexts, id)).collect();
            add(set, &indexed.archives[locale], &title, shapes)?;
            let set = &icon_assets::OBJECTIVES;
            let shapes = boxes.source_bytes().chunks_exact(192).map(icon_assets::objective_shape).collect::<Result<_, _>>()?;
            add(set, objectives[locale], &|_| "interface/objective", shapes)?;
            let set = &icon_assets::STATUS_SIGNS;
            add(set, &signs.archives[locale], &sign, set.ids.clone().map(icon_assets::sign_shape).collect())?;
        }
        Ok(icons)
    }
}

/// The sprite archive is spread over the resources that were recovered one use at a time.
fn sprite_source(manifest: &Manifest, directory: &Path) -> Result<sprite_assets::Source, String> {
    use gba_core::rom_data as data;
    let mut spans = Vec::new();
    macro_rules! join {
        ($($id:literal => $kind:ty),* $(,)?) => {
            $(let part: $kind = manifest.load(directory, $id)?;
            spans.extend(part.source_spans()?.into_iter().map(|(at, bytes, _)| (at, bytes)));)*
        };
    }
    join! {
        "graphics.unit-obj-initial-pose" => data::unit_obj_initial_pose::UnitObjInitialPose,
        "graphics.unit-obj-equipment" => data::unit_obj_equipment::UnitObjEquipment,
        "graphics.unit-obj-normal-battle" => data::unit_obj_normal_battle::UnitObjNormalBattle,
        "graphics.unit-obj-alternate-battle" => data::unit_obj_alternate_battle::UnitObjAlternateBattle,
        "graphics.unit-obj-script-special-normal" => data::unit_obj_script_special_normal::UnitObjScriptSpecialNormal,
        "graphics.unit-obj-script-special-alternate" => data::unit_obj_script_special_alternate::UnitObjScriptSpecialAlternate,
        "graphics.unit-obj-script-override" => data::unit_obj_script_override::UnitObjScriptOverride,
        "graphics.unit-obj-script-registry-special" => data::unit_obj_script_registry_special::UnitObjScriptRegistrySpecial,
        "graphics.unit-obj-script-registry-generic" => data::unit_obj_script_registry_generic::UnitObjScriptRegistryGeneric,
        "graphics.script39-registry-poses" => data::script39_registry_poses::Script39RegistryPoses,
        "graphics.script39-special-poses" => data::script39_special_poses::Script39SpecialPoses,
        "graphics.unit-obj-property-words" => data::unit_obj_property_words::UnitObjPropertyWords,
    }
    spans.extend(manifest.spans(directory, "graphics.physical-unit-obj-bank")?);
    sprite_assets::Source::new(spans)
}

/// For each battle, from 0, the names of the missions whose event leads to it.
fn mission_labels(
    missions: &[u8],
    events: &EventRecords12,
    battles: usize,
    english: impl Fn(&str, usize) -> Result<String, String>,
) -> Result<Vec<String>, String> {
    let mut labels = vec![String::new(); battles + 1];
    for (id, mission) in missions.chunks_exact(MISSIONS.record_bytes).enumerate() {
        let (Some(entry), Some(event)) =
            (MISSIONS.name_entry(missions, id), events.records.get(usize::from(mission[0x45])))
        else {
            continue;
        };
        // Battle 0 is none.
        if let Some(label) = labels.get_mut(usize::from(event.primary02)).filter(|_| event.primary02 != 0) {
            let name = english(MISSIONS.names, entry)?;
            if !label.is_empty() {
                label.push_str(", ");
            }
            label.push_str(&name);
        }
    }
    Ok(labels)
}

impl Manifest {
    fn find(&self, id: &str) -> Result<&Resource, String> {
        let found = self.resources.iter().find(|r| r.id == id);
        found.ok_or_else(|| format!("The dataset has no {id}; extract the European ROM again"))
    }
    /// The source ranges of a binary file, which holds them one after another.
    fn spans(&self, directory: &Path, id: &str) -> Result<Vec<(u32, Vec<u8>)>, String> {
        let resource = self.find(id)?;
        let bytes = resource.read(directory)?;
        let mut rest = &bytes[..];
        resource
            .sources
            .iter()
            .map(|span| {
                let (part, after) = rest.split_at_checked(span.length).ok_or_else(|| format!("{} is too short", resource.path))?;
                rest = after;
                Ok((span.offset, part.to_vec()))
            })
            .collect()
    }
    fn load<T: DeserializeOwned>(&self, directory: &Path, id: &str) -> Result<T, String> {
        let resource = self.find(id)?;
        serde_json::from_slice(&resource.read(directory)?).map_err(|e| format!("{}: {e}", resource.path))
    }
}

pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))
}
pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn unhex(text: &str) -> Result<[u8; 32], String> {
    let bytes: Option<Vec<u8>> = (0..32)
        .map(|i| text.get(i * 2..i * 2 + 2).and_then(|v| u8::from_str_radix(v, 16).ok()))
        .collect();
    bytes
        .filter(|_| text.len() == 64)
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| format!("Invalid SHA-256 {text:?}"))
}
pub fn load(path: &Path) -> Result<Arc<AssetPack>, String> {
    AssetPack::decode(&read(path)?)
        .map(Arc::new)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The chooser at the first start with the flags and names of the new languages.
fn language_chooser(dataset: &Dataset, edits: &FolderEdits, extension: &mut Extension) -> Result<Vec<asset_pack::Segment>, Vec<String>> {
    let palettes: gba_core::rom_data::ui_palettes::Palettes = dataset.manifest.load(&dataset.directory, "graphics.ui-raw-palettes").map_err(|e| vec![e])?;
    let bank = palettes.banks.iter().find(|bank| bank.source_offset == new_language_assets::CHOOSER_PALETTES && bank.colors.len() >= 64);
    let colors = bank.ok_or_else(|| vec!["the palettes of the language chooser are missing from the extracted data".to_string()])?;
    let palettes: [[u16; 16]; 4] = std::array::from_fn(|p| std::array::from_fn(|i| colors.colors[p * 16 + i]));
    let (mut tiles, mut errors) = (Vec::new(), Vec::new());
    for language in &edits.languages {
        let name = format!("text/{}/language.png", language.code);
        match edits.language_pictures.get(&language.code) {
            Some(picture) => match new_language_assets::language_tiles(picture, &palettes) {
                Ok(more) => tiles.extend(more),
                Err(problems) => errors.extend(problems.into_iter().map(|error| format!("{name}: {error}"))),
            },
            None => errors.push(format!("{name} is missing: the flag and the name in the language chooser")),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    new_language_assets::add_chooser(&edits.languages, tiles, extension).map_err(|e| vec![e])
}

type NamedSprites<'a> = Vec<(&'a str, &'a sprite_assets::Sheet, &'a portrait_assets::Image)>;

fn named_sprites(edits: &FolderEdits) -> Result<(NamedSprites<'_>, BTreeMap<&str, u16>), Vec<String>> {
    let mut sprites = Vec::new();
    let mut ids = BTreeMap::new();
    for (reference, sheet) in &edits.new_sprite_sheets {
        let image = edits.new_sprite_images.get(reference)
            .ok_or_else(|| vec![format!("Sprite {reference:?} needs its PNG")])?;
        let id = u16::try_from(sprite_assets::COUNT + sprites.len())
            .map_err(|_| vec!["Too many named sprites".into()])?;
        sprites.push((reference.as_str(), sheet, image));
        ids.insert(reference.as_str(), id);
    }
    if let Some(reference) = edits.new_sprite_images.keys().find(|reference| !ids.contains_key(reference.as_str())) {
        return Err(vec![format!("Sprite {reference:?} needs its JSON sheet description")]);
    }
    Ok((sprites, ids))
}

fn check_named_sprite_jobs(
    dataset: &Dataset, edits: &FolderEdits, equipment: &Masks, sheet: &sprite_assets::Sheet, jobs: &BTreeSet<u8>,
) -> Result<(), String> {
    let records = &dataset.records[0];
    for &job in jobs {
        let id = usize::from(job);
        let start = id * JOBS.record_bytes;
        let mut row = records.get(start..start + JOBS.record_bytes).ok_or("missing job record")?.to_vec();
        if let Some(value) = edits.records.get(JOBS.id).and_then(|jobs| jobs.get(&id)).and_then(|job| job.get("equipment_set")) {
            JOBS.set(records, id, &mut row, "equipment_set", value)?;
        }
        let set = usize::from(row[equipment_assets::JOB_SET]);
        let actions = equipment_assets::required_weapon_actions(equipment, &edits.equipment, set);
        sheet.require_actions(actions.iter().map(String::as_str))
            .map_err(|error| format!("job {id:04}: {error}"))?;
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct RaceArt<'a> {
    pub sprites: BTreeMap<&'a str, u16>,
    pub portraits: BTreeMap<&'a str, (u8, u8)>,
}

pub(super) fn build_race_art<'a>(
    dataset: &Dataset,
    edits: &'a FolderEdits,
    sprite_jobs: &BTreeMap<&str, BTreeSet<u8>>,
    out: &mut Extension,
    segments: &mut Vec<gba_core::asset_pack::Segment>,
) -> Result<RaceArt<'a>, String> {
    let (sheets, sprites) = named_sprites(edits).map_err(|errors| errors.join("\n"))?;
    if !sheets.is_empty() {
        let equipment = dataset.equipment()?;
        for &(name, sheet, _) in &sheets {
            check_named_sprite_jobs(dataset, edits, &equipment, sheet, &sprite_jobs[name])
                .map_err(|error| format!("sprite {name:?}: {error}"))?;
        }
        segments.extend(dataset.sprites()?.build_additions(&sheets, out)?);
        segments.extend(gba_core::rom_data::clan_roster_assets::build_named_sprite_previews(out)?);
    }
    let images: Vec<_> = edits.new_portraits.iter().map(|(name, image)| (name.as_str(), image)).collect();
    if !images.is_empty() {
        segments.extend(dataset.portraits.build_with_additions(
            &Default::default(), &Default::default(), &images, out,
        ).map_err(|errors| errors.join("\n"))?);
    }
    let portraits = images.iter().enumerate().map(|(index, &(name, _))| {
        (name, ((portrait_assets::COUNT + index) as u8, (portrait_assets::PALETTE_COUNT + index) as u8))
    }).collect();
    Ok(RaceArt { sprites, portraits })
}

/// Compile edits. Every family reports its problems before the build stops.
pub fn build(
    dataset: &Dataset,
    edits: &FolderEdits,
    owners: &new_characters::Owners,
    link: &new_characters::Link,
) -> Result<Vec<u8>, Vec<String>> {
    let segments = build_segments(dataset, edits, owners, link, &mut Extension::default(), false)?;
    asset_pack::encode(dataset.rom_sha256, dataset.sha256, segments).map_err(|e| vec![e])
}

pub(super) fn build_segments(
    dataset: &Dataset,
    edits: &FolderEdits,
    owners: &new_characters::Owners,
    link: &new_characters::Link,
    extension: &mut Extension,
    fifty_race: bool,
) -> Result<Vec<asset_pack::Segment>, Vec<String>> {
    use gba_core::rom_data::{clan_roster_assets, clan_save_assets::{CLAN_CAPACITY, NEXT_CLAN_CAPACITY}};
    use gba_core::rom_data::{battle_assets::PagedOpponent, metadata14::{PagedCharacter, PagedCharacters}};
    let slots = &link.fixed;
    let mut clan_segments = match edits.clan_capacity {
        Some(CLAN_CAPACITY) if !link.paged_names.is_empty() =>
            clan_roster_assets::build_paged_twenty_seven(&hex(&dataset.rom_sha256), extension),
        Some(CLAN_CAPACITY) => clan_roster_assets::build(&hex(&dataset.rom_sha256), extension),
        Some(NEXT_CLAN_CAPACITY) => clan_roster_assets::build_fifty_party_with_discovery(
            &hex(&dataset.rom_sha256), extension, fifty_race,
        ),
        Some(capacity) => Err(format!("Unsupported clan capacity {capacity}")),
        None if !link.paged_names.is_empty() => gba_core::rom_data::clan_save_assets::build_paged_stock(
            &hex(&dataset.rom_sha256), extension,
        ),
        None => Ok(Vec::new()),
    }.map_err(|error| vec![error])?;
    if let Some(capacity) = edits.clan_capacity {
        clan_segments.extend(clan_roster_assets::build_party_counter(&hex(&dataset.rom_sha256), capacity, extension)
            .map_err(|error| vec![error])?);
    }
    let people = &dataset.records[3];
    let portrait_refs: BTreeSet<_> = slots.keys().chain(link.paged_names.keys())
        .filter_map(|id| new_characters::portrait_reference(&edits.new_characters[id]))
        .collect();
    if portrait_refs.len() > portrait_assets::ADDITIONAL_COUNT {
        return Err(vec![format!("A profile can add at most {} portraits", portrait_assets::ADDITIONAL_COUNT)]);
    }
    let added_portraits = portrait_refs.iter().map(|&reference| {
        let image = edits.new_portraits.get(reference)
            .ok_or_else(|| vec![format!("Portrait {reference:?} needs a selected definition from this mod or a required mod")])?;
        Ok((reference, image))
    }).collect::<Result<Vec<_>, Vec<String>>>()?;
    let portraits: BTreeMap<_, _> = added_portraits.iter().enumerate().map(|(index, &(reference, _))| {
        (reference, ((portrait_assets::COUNT + index) as u8, (portrait_assets::PALETTE_COUNT + index) as u8))
    }).collect();
    let (added_sprites, sprite_ids) = named_sprites(edits)?;
    let equipment = (!added_sprites.is_empty()).then(|| dataset.equipment()).transpose().map_err(|error| vec![error])?;
    let mut battle_jobs = BTreeMap::<&str, BTreeSet<u8>>::new();
    if equipment.is_some() {
        for (battle, unit, reference) in new_characters::battle_references(&edits.battles) {
            let job = match edits.battles[&battle].units[unit].get("job") {
                Some(Value::Number(job)) => u8::try_from(*job).ok(),
                None => unit.parse().ok().and_then(|unit| dataset.battles.unit_job(battle, unit)),
                _ => None,
            };
            // Zero selects the character's own job, which is already checked.
            if let Some(job) = job.filter(|&job| job != 0) {
                battle_jobs.entry(reference).or_default().insert(job);
            }
        }
    }
    let mut new_rows = BTreeMap::new();
    let mut paged_rows = BTreeMap::new();
    let mut paged_opponents = BTreeMap::new();
    let mut party_images = BTreeMap::new();
    for (&id, entry) in &edits.new_characters {
        let slot = slots.get(&id).copied();
        let party_image = new_characters::party_image_reference(entry)
            .map_err(|error| vec![format!("{} {id:04}: {error}", new_characters::FILE)])?
            .map(|reference| edits.party_images.get(reference)
                .ok_or_else(|| vec![format!("{} {id:04}: Party image {reference:?} needs a selected definition from this mod or a required mod", new_characters::FILE)]))
            .transpose()?;
        let portrait = new_characters::portrait_reference(entry).map(|reference| {
            if !edits.new_portraits.contains_key(reference) {
                return Err(vec![format!("{} {id:04}: portrait {reference:?} needs a selected definition from this mod or a required mod", new_characters::FILE)]);
            }
            Ok(portraits.get(reference).copied().unwrap_or((0, 0)))
        }).transpose()?;
        let mut sprite_numbers = [None; 2];
        for (index, reference) in new_characters::sprite_references(entry) {
            sprite_numbers[index] = Some(*sprite_ids.get(reference).ok_or_else(|| {
                vec![format!("{} {id:04}: sprite {reference:?} needs a selected definition from this mod or a required mod", new_characters::FILE)]
            })?);
        }
        let mut row = new_characters::row(people, slot.map(usize::from).unwrap_or(new_characters::FIRST), entry, portrait, sprite_numbers)
            .map_err(|error| vec![format!("{} {id:04}: {error}", new_characters::FILE)])?;
        if let Some(equipment) = &equipment {
            let mut jobs: BTreeSet<_> = row[1..4].iter().copied().collect();
            if let Some(extra) = owners.get(&id).and_then(|owner| battle_jobs.get(new_characters::battle_reference(owner).as_str())) {
                jobs.extend(extra.iter().copied());
            }
            for (_, reference) in new_characters::sprite_references(entry) {
                check_named_sprite_jobs(dataset, edits, equipment, &edits.new_sprite_sheets[reference], &jobs)
                    .map_err(|error| vec![format!("{} {id:04} sprite {reference:?}: {error}", new_characters::FILE)])?;
            }
        }
        if let Some(slot) = slot {
            new_rows.insert(slot, row);
            if let Some(image) = party_image {
                let tiles = clan_roster_assets::encode_party_image(image).map_err(|error| vec![error])?;
                party_images.insert(slot, tiles);
            }
        } else if let Some(&story_name) = link.paged_names.get(&id) {
            let owner = owners.get(&id).ok_or_else(|| vec![format!("Missing character owner for {id:04}")])?;
            let logical_id = id as u16;
            row[0] = 0;
            paged_opponents.insert(new_characters::battle_reference(owner), PagedOpponent {
                logical_id, base_job: row[1], job: row[2],
            });
            paged_rows.insert(logical_id, PagedCharacter { row, story_name: story_name as u16 });
        }
    }
    if (!new_rows.is_empty() || !paged_rows.is_empty() || !added_sprites.is_empty())
        && hex(&dataset.rom_sha256) != gba_core::ffta_rom::EUROPE_SHA256
    {
        return Err(vec!["Added characters require the exact European ROM".into()]);
    }
    let fixed_owners = new_characters::linked_owners(owners, slots);
    let battle_characters = new_characters::battle_characters(&fixed_owners, &new_rows);
    let mut paged_table = None;
    let mut build_paged_table = |extension: &mut Extension, segments: &mut Vec<gba_core::asset_pack::Segment>| {
        let pinned = slots.iter().map(|(&id, &slot)| {
            paged_rows.insert(id as u16, PagedCharacter {
                row: new_rows[&slot], story_name: new_characters::name_entry(usize::from(slot)) as u16,
            });
            (slot, id as u16)
        }).collect();
        PagedCharacters::build(gba_core::ffta_rom::EUROPE_SHA256, &paged_rows, &pinned, extension, segments)
            .map_err(|error| vec![error])
    };
    let mut letters = Ok(Letters::new());
    let mut font = Ok(Vec::new());
    if !edits.font.is_empty() || !edits.font_sheets.is_empty() {
        let original = dataset.font().map_err(|e| vec![e])?;
        letters = original.characters(&edits.font);
        font = original.build(&edits.font_sheets, &edits.font);
    }
    let mut parts = vec![
        font,
        // Without its letters, a text would only repeat the same mistakes.
        letters.and_then(|letters| {
            let (text, more) = with_new_lines(dataset, edits, link)?;
            dataset.sources().build_more(&text, &more, &edits.languages, &letters, extension)
        }),
        item_assets::build(&dataset.items, &edits.items, |id| dataset.item_name(id)),
        palette_assets::build(&dataset.palettes, &edits.palettes),
        dataset.portraits.build_with_additions(&edits.portrait_images, &edits.portraits, &added_portraits, extension),
        clan_roster_assets::build_party_images(&hex(&dataset.rom_sha256), &party_images, extension)
            .map_err(|error| vec![error]),
    ];
    if !edits.languages.is_empty() {
        parts.push(language_chooser(dataset, edits, extension));
    }
    for icons in &dataset.icons {
        let (pictures, details) = (edits.icon_pictures.get(&icons.folder), icons.set.details.and_then(|(file, _)| edits.icons.get(file)));
        if pictures.is_some() || details.is_some() {
            let (mut pictures, details) = (pictures.cloned().unwrap_or_default(), details.cloned().unwrap_or_default());
            if icons.set == &icon_assets::ITEMS {
                pictures.retain(|id, _| !new_item_assets::NUMBERS.contains(id));
            }
            parts.push(icons.build(&pictures, &details, extension));
        }
    }
    for (file, bytes) in &edits.visual_effects {
        let original = asset_files::export_file(dataset, file).map_err(|e| vec![format!("{file}: {e}")])?.0;
        if *bytes != original {
            parts.push(Err(vec![format!("{file}: visual effects are only information and cannot be changed")]));
        }
    }
    if !edits.interface.is_empty() {
        let interface = dataset.interface().map_err(|e| vec![e])?;
        parts.push(interface.build(&edits.interface, extension));
    }
    if !edits.sprite_sheets.is_empty() || !edits.sprites.sprites.is_empty() || !edits.animations.is_empty() {
        let sprites = dataset.sprites().map_err(|e| vec![e])?;
        parts.push(sprites.build(&edits.sprite_sheets, &edits.sprites, &edits.animations, extension));
    }
    if !added_sprites.is_empty() {
        let sprites = dataset.sprites().map_err(|error| vec![error])?;
        parts.push(sprites.build_additions(&added_sprites, extension).map_err(|error| vec![error]));
        parts.push(clan_roster_assets::build_named_sprite_previews(extension).map_err(|error| vec![error]));
    }
    if !edits.events.is_empty() {
        let events = dataset.events().map_err(|e| vec![e])?;
        let speakers = battle_characters.iter().map(|(name, character)| (name.clone(), character.id)).collect();
        let logical: BTreeMap<_, _> = event_assets::speaker_references(&edits.events)
            .filter_map(|(_, _, name)| paged_opponents.get(name).map(|speaker| (name.to_owned(), speaker.logical_id)))
            .collect();
        let mut segments = Vec::new();
        if !logical.is_empty() {
            paged_table = Some(build_paged_table(extension, &mut segments)?);
        }
        parts.push(Ok(segments));
        parts.push(events.build_with_paged_speakers(
            &edits.events, |table| dataset.sources().line_count(&edits.text, table),
            extension, &hex(&dataset.rom_sha256), &speakers,
            paged_table.as_ref().map(|table| (table, &logical)),
        ));
    }
    // The AP cost of an ability is used where the race lists repeat it.
    let costs = edits.records.get(ABILITIES.id).into_iter().flatten().filter_map(|(id, edit)| match edit.get("ap_cost") {
        Some(Value::Number(cost)) if ABILITIES.changes(&dataset.records[1], *id, "ap_cost", *cost) => Some((*id, (*cost / 10) as u8)),
        _ => None,
    });
    if edits.status_rules != StatusRules::default() {
        parts.push(dataset.status_rules().map_err(|e| vec![e]).and_then(|rules| status_assets::build(&rules, &edits.status_rules)));
    }
    if edits.laws != Laws::default() {
        parts.push(dataset.laws().map_err(|e| vec![e]).and_then(|laws| laws.build(&edits.laws, |entry| dataset.law_name(entry))));
    }
    if edits.progress != Progress::default() {
        parts.push(dataset.progress().map_err(|e| vec![e]).and_then(|tables| tables.build(&edits.progress, |entry| dataset.clan_title(entry))));
    }
    let original = &dataset.ability_lists;
    let edited = match original.build(&edits.ability_lists, &costs.collect()) {
        Ok((edited, segments)) => {
            parts.push(Ok(segments));
            Some(edited)
        }
        Err(errors) => {
            parts.push(Err(errors));
            None
        }
    };
    if edits.new_game != NewGame::default() {
        parts.push(new_game_assets::build(&edits.new_game, &edits.new_items.numbers(), extension));
    }
    if edits.equipment != Equipment::default() {
        parts.push(dataset.equipment().map_err(|e| vec![e]).and_then(|masks| equipment_assets::build(&masks, &edits.equipment)));
    }
    if edits.requirements != Requirements::default() {
        let taken = |id: usize| match edits.records.get(JOBS.id).and_then(|jobs| jobs.get(&id)?.get("job_requirement")) {
            Some(Value::Number(row)) => JOBS.changes(&dataset.records[0], id, "job_requirement", *row),
            _ => false,
        };
        let build = |table: Metadata4| job_requirement_assets::build(&table, &dataset.records[0], &edits.requirements, taken, extension);
        parts.push(dataset.requirements().map_err(|e| vec![e]).and_then(build));
    }
    if edits.rules != Rules::default() {
        parts.push(rule_assets::build(&edits.rules, extension));
    }
    if edits.random_items != RandomItems::default() {
        parts.push(dataset.random_items().map_err(|e| vec![e]).and_then(|table| table.build(&edits.random_items, extension)));
    }
    if edits.world_map != WorldMap::default() {
        parts.push(dataset.world_map().map_err(|e| vec![e]).and_then(|tables| tables.build(&edits.world_map, |entry| dataset.region_name(entry), extension)));
    }
    if !edits.world_map.places.is_empty() || !edits.world_map.roads.is_empty() {
        let map = &edits.world_map;
        parts.push(dataset.world_routes().map_err(|e| vec![e]).and_then(|routes| routes.build(&map.places, &map.roads, extension)));
    }
    if !edits.world_images.is_empty() || !edits.world_map.palettes.is_empty() {
        let pictures = dataset.world_pictures().map_err(|e| vec![e])?;
        parts.push(pictures.build(&edits.world_images, &edits.world_map.palettes, extension));
    }
    if edits.recruits != Recruits::default() {
        let names = Names { original, edited: edited.as_ref().unwrap_or(original) };
        let recruits = dataset.recruits().map_err(|e| vec![e])
            .and_then(|table| table.build_with_paged_characters(
                &names, &edits.recruits, &battle_characters, &paged_opponents, Some(extension),
            ))
            .and_then(|mut recruits| {
                let ids: Vec<_> = edits.recruits.authored_references()
                    .filter_map(|(_, _, reference)| battle_characters.get(reference).map(|character| character.id)).collect();
                let capacity = edits.clan_capacity.unwrap_or(gba_core::ffta_units::CLAN_SLOTS);
                if !recruits.candidates.is_empty() {
                    let mut segments = Vec::new();
                    if paged_table.is_none() {
                        paged_table = Some(build_paged_table(extension, &mut segments)?);
                    }
                    segments.extend(recruit_assets::build_paged_dispatch(
                        gba_core::ffta_rom::EUROPE_SHA256, &ids, capacity, &recruits, paged_table.as_ref().unwrap(), extension,
                    ).map_err(|error| vec![error])?);
                    recruits.segments.extend(segments);
                } else if !ids.is_empty() {
                    recruits.segments.extend(recruit_assets::build_authored_dispatch_with_loadouts(
                        &hex(&dataset.rom_sha256), &ids, capacity, &recruits.loadouts, extension,
                    ).map_err(|error| vec![error])?);
                }
                Ok(recruits.segments)
            });
        parts.push(recruits);
    }
    if !edits.audio.is_empty() {
        let audio = dataset.audio().map_err(|e| vec![e])?;
        parts.push(audio.build(&edits.audio, extension));
    }
    // Reading the maps takes time, so only for who needs them.
    if !(edits.map_layers.is_empty() && edits.map_moving.is_empty() && edits.map_motions.is_empty() && edits.map_palettes.is_empty()) {
        let pictures = dataset.map_pictures().map_err(|e| vec![e])?;
        parts.push(pictures.build(&edits.map_layers, &edits.map_moving, &edits.map_motions, &edits.map_palettes, extension));
    }
    if !edits.maps.is_empty() || !edits.battles.is_empty() {
        let maps = dataset.maps().map_err(|e| vec![e])?;
        match maps.edit(&edits.maps) {
            Ok(ground) => {
                parts.push(maps.build(&ground, extension));
                let names = Names { original, edited: edited.as_ref().unwrap_or(original) };
                if link.paged_names.is_empty() {
                    parts.push(dataset.battles.build(&names, &ground, &edits.battles, &battle_characters, extension));
                } else {
                    let compiled = dataset.battles.build_with_paged_characters(
                        &names, &ground, &edits.battles, &battle_characters, &paged_opponents, extension,
                    )?;
                    let mut segments = compiled.segments;
                    let table = match paged_table.take() {
                        Some(table) => table,
                        None => build_paged_table(extension, &mut segments)?,
                    };
                    table.build_encounter_dispatch(&compiled.descriptors, extension, &mut segments)
                        .map_err(|error| vec![error])?;
                    parts.push(Ok(segments));
                }
            }
            // Places in battles depend on the maps, so they come after.
            Err(errors) => parts.push(Err(errors)),
        }
    }
    for (table, source) in record_assets::TABLES.iter().zip(&dataset.records) {
        if let Some(edits) = edits.records.get(table.id) {
            parts.push(table.build(source, edits, |id| dataset.record_name(table, source, id)));
        }
    }
    if !new_rows.is_empty() && link.paged_names.is_empty() {
        // Keep edits to original rows in both views of the table.
        let mut edited = people.clone();
        for segment in parts.iter().filter_map(|part| part.as_ref().ok()).flatten() {
            if let Some(at) = segment.offset.checked_sub(CHARACTERS.source).map(|at| at as usize) {
                if let Some(bytes) = edited.get_mut(at..at + segment.bytes.len()) {
                    bytes.copy_from_slice(&segment.bytes);
                }
            }
        }
        let rows = edited.chunks_exact(CHARACTERS.record_bytes).zip(people.chunks_exact(CHARACTERS.record_bytes)).enumerate()
            .filter(|(_, (edited, original))| edited != original)
            .map(|(id, (row, _))| (id as u8, row.try_into().unwrap()));
        let rows = new_rows.into_iter().chain(rows).collect();
        parts.push(dataset.characters.build_relocated(
            gba_core::ffta_rom::EUROPE_SHA256, &rows, extension,
        ).map_err(|error| vec![error]));
    }
    parts.push(unknown_items(edits));
    let (mut segments, mut errors) = (Vec::new(), Vec::new());
    for part in parts {
        match part {
            Ok(part) => segments.extend(part),
            Err(part) => errors.extend(part),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    // These tables move as they are after all other changes, so this comes last.
    let icons = dataset.icons.iter().find(|icons| icons.set == &icon_assets::ITEMS).ok_or_else(|| vec!["the dataset has no item pictures".to_string()])?;
    let mut pictures = edits.icon_pictures.get(&icons.folder).cloned().unwrap_or_default();
    pictures.retain(|id, _| new_item_assets::NUMBERS.contains(id));
    if edits.new_items != NewItems::default() || !pictures.is_empty() {
        let sources = dataset.sources();
        let places = [Table::Strings(text_assets::NAMES), Table::Archive(new_item_assets::HELP_ARCHIVE), Table::Strings(text_assets::MENU_LABELS)]
            .map(|table| sources.entry_count(table, 0));
        let rows: BankZero = dataset.manifest.load(&dataset.directory, "gameplay.conditional-descriptor-bank-zero").map_err(|e| vec![e])?;
        rows.validate().map_err(|e| vec![e])?;
        let abilities = new_consumable_assets::Sources {
            abilities: dataset.records[1].clone(),
            rows: rows.records.iter().flat_map(|row| row.bytes()).collect(),
        };
        segments.extend(edits.new_items.build(&dataset.items, places, &abilities, icons, &pictures, &segments, extension)?);
    }
    segments.extend(clan_segments);
    Ok(segments)
}

/// Add names for characters and names and descriptions for items at the end of their tables.
fn with_new_lines<'a>(dataset: &Dataset, edits: &'a FolderEdits, link: &new_characters::Link) -> Result<(Cow<'a, text_assets::Edits>, text_assets::More), Vec<String>> {
    let mut text = Cow::Borrowed(&edits.text);
    let mut more = text_assets::More::new();
    let sources = dataset.sources();
    let fixed = link.fixed.iter().map(|(&id, &slot)| (id, new_characters::name_entry(usize::from(slot))));
    let names = fixed.chain(link.paged_names.iter().map(|(&id, &name)| (id, name)));
    if let Some(last) = names.clone().map(|(_, name)| name).max() {
        let table = Table::Strings(text_assets::STORY_NAMES);
        let first = sources.entry_count(table, 0);
        if first != gba_core::rom_data::text_short::ENTRY_COUNT {
            return Err(vec!["Unexpected original story name count".into()]);
        }
        if edits.text.iter().any(|(&(table_id, _), entries)| table_id == table && entries.range(first..).next().is_some()) {
            return Err(vec![format!("Added story names come from {}", new_characters::FILE)]);
        }
        more.insert(table, last + 1 - first);
        text.to_mut().entry((table, 0)).or_default().extend(
            names.map(|(id, name)| (name, edits.new_characters[&id].name.clone()))
        );
    }
    if edits.new_items == NewItems::default() {
        return Ok((text, more));
    }
    let help = Table::Archive(new_item_assets::HELP_ARCHIVE);
    let model = |language: usize, entry: usize| match edits.text.get(&(help, language)).and_then(|entries| entries.get(&entry)) {
        Some(edited) => Ok(edited.clone()),
        None => sources.markup(help, language, entry),
    };
    let (names, descriptions) = edits.new_items.lines(model)?;
    let labels = (Table::Strings(text_assets::MENU_LABELS), edits.new_items.labels(), edits.new_items.consumable_count());
    let count = edits.new_items.items.len();
    for (table, lines, count) in [(Table::Strings(text_assets::NAMES), names, count), (help, descriptions, count), labels] {
        if count == 0 {
            continue;
        }
        let first = sources.entry_count(table, 0);
        more.insert(table, count);
        for (language, at, line) in lines {
            text.to_mut().entry((table, language)).or_default().insert(first + at, line);
        }
    }
    Ok((text, more))
}

/// New items that no mod defines, where a file names one.
pub(super) fn unknown_items(edits: &FolderEdits) -> Result<Vec<asset_pack::Segment>, Vec<String>> {
    let added = edits.new_items.numbers();
    let mut errors = Vec::new();
    let mut check = |place: String, item: usize| {
        // Missions and treasures give mission items too, and their builders know the last one.
        let new = if place.starts_with("data/battles") { item >= items::RECORD_COUNT } else { new_item_assets::NUMBERS.contains(&item) };
        if new && !added.contains(&item) {
            errors.push(format!("{place}: data/new_items.json has no item {item:04} in this mod or its required mods"));
        }
    };
    let mut fields = |place: String, fields: &record_assets::Edit, start: &str| {
        for (field, value) in fields.iter().filter(|(field, _)| field.starts_with(start)) {
            if let Value::Number(item) = value {
                check(format!("{place} {field}"), usize::try_from(*item).unwrap_or(0));
            }
        }
    };
    for (battle, edit) in &edits.battles {
        for (unit, edit) in &edit.units {
            fields(format!("data/battles.json battle {battle:04} unit {unit}"), edit, "item_");
        }
    }
    for (mission, edit) in edits.records.get(MISSIONS.id).into_iter().flatten() {
        fields(format!("data/missions.json mission {mission:04}"), edit, "reward_item_");
    }
    for (list, places) in &edits.random_items.lists {
        places.iter().for_each(|(place, item)| check(format!("data/random_items.json {list} {place}"), (*item).into()));
    }
    for item in edits.random_items.clan_battles.iter().flatten() {
        check("data/random_items.json clan_battles".into(), (*item).into());
    }
    for (key, gift) in &edits.progress.skill_gifts {
        check(format!("data/progress.json skill_gifts {key}"), gift.item.unwrap_or(0).into());
    }
    let map = &edits.world_map;
    for (section, treasures) in [
        ("four_alike", &map.four_alike),
        ("three_alike", &map.three_alike),
        ("two_alike", &map.two_alike),
        ("two_and_two", &map.two_and_two),
        ("other_treasures", &map.other_treasures),
    ] {
        treasures.iter().for_each(|(key, item)| check(format!("data/world_map.json {section} {key}"), (*item).into()));
    }
    if errors.is_empty() { Ok(Vec::new()) } else { Err(errors) }
}

/// What a mod should look at again, although it can be built.
pub fn warnings(dataset: &Dataset, edits: &FolderEdits) -> Vec<String> {
    let mut found = text_warnings(dataset, edits);
    found.extend(unseen_weapons(dataset, edits).unwrap_or_default());
    found
}

/// Jobs and characters that get a weapon, or a sprite, which do not go together.
fn unseen_weapons(dataset: &Dataset, edits: &FolderEdits) -> Result<Vec<String>, String> {
    let touched = |table: &RecordTable, fields: &[&str]| {
        edits.records.get(table.id).into_iter().flat_map(|edits| edits.values()).any(|edit| fields.iter().any(|field| edit.contains_key(*field)))
    };
    if edits.equipment == Equipment::default() && !touched(&JOBS, &["equipment_set", "sprite"]) && !touched(&CHARACTERS, &["job", "sprite"]) {
        return Ok(Vec::new());
    }
    let (jobs, characters) = (&dataset.records[0], &dataset.records[3]);
    let value = |table: &RecordTable, source: &[u8], id: usize, field: &str, edited: bool| -> Option<usize> {
        let edit = edits.records.get(table.id).filter(|_| edited).and_then(|edits| edits.get(&id)).and_then(|edit| edit.get(field));
        let original = || table.export(source, id, "").ok()??.0.into_iter().find(|(name, _)| *name == field).map(|(_, value)| value);
        match edit.cloned().or_else(original)? {
            Value::Number(number) => number.try_into().ok(),
            _ => None,
        }
    };
    let wearers = |edited: bool| -> Result<Vec<Wearer>, String> {
        let mut all = Vec::new();
        for id in 0..JOBS.count {
            let of = |field| value(&JOBS, jobs, id, field, edited);
            if let (Some(set), Some(sprite)) = (of("equipment_set"), of("sprite")) {
                all.push(Wearer { name: format!("data/jobs.json {id:04} ({})", dataset.record_name(&JOBS, jobs, id)?), set, sprite });
            }
        }
        for id in 0..CHARACTERS.count {
            let of = |field| value(&CHARACTERS, characters, id, field, edited);
            // Set 0 wears nothing. Both lists must have the same characters.
            let set = of("job").and_then(|job| value(&JOBS, jobs, job, "equipment_set", edited)).unwrap_or(0);
            if let Some(sprite) = of("sprite") {
                all.push(Wearer { name: format!("data/characters.json {id:04} ({})", dataset.record_name(&CHARACTERS, characters, id)?), set, sprite });
            }
        }
        Ok(all)
    };
    let sprites = dataset.sprites()?;
    let edited = |id: usize| {
        let added = edits.animations.get(&id).into_iter().flat_map(|actions| actions.keys().cloned());
        sprites.actions(id).into_iter().chain(added).collect()
    };
    Ok(equipment_assets::unseen(&dataset.equipment()?, &edits.equipment, &wearers(false)?, &wearers(true)?, |id| sprites.actions(id), edited))
}

fn text_warnings(dataset: &Dataset, edits: &FolderEdits) -> Vec<String> {
    let Some(font) = (!edits.text.is_empty()).then(|| dataset.font().ok()).flatten() else { return Vec::new() };
    let (letters, widths) = (font.characters(&edits.font).unwrap_or_default(), font.widths(&edits.font));
    dataset.sources().warnings(&edits.text, &letters, &|glyph| widths.get(&glyph).copied().unwrap_or(0))
}

/// Compile for a cartridge whose data the game itself does not need. Checking the whole
/// dataset against the cartridge takes several times longer than compiling, and `Dataset`
/// checks each file it uses against the manifest, so that waits until something is wrong:
/// missing or damaged data is prepared again, and only then is a mod to blame.
fn compile_for(rom: &[u8], mods: mods::Resolved, paths: &[PathBuf], status: bool) -> Result<mods::Compiled, String> {
    let published = rom_data::published_directory(rom);
    let first = published.as_ref().map_err(String::clone).and_then(|directory| {
        let dataset = Dataset::open(directory)?;
        if hex(&dataset.rom_sha256) != gba_core::ffta_rom::digest(rom) {
            return Err("The extracted data is from another game version".into());
        }
        mods::compile(&dataset, mods)
    });
    if first.as_ref().is_ok_and(|result| result.skipped.is_empty()) {
        return first;
    }
    let prepared = rom_data::prepare_startup(rom, status)?;
    if prepared.reused() && published.is_ok_and(|directory| directory == prepared.directory()) {
        return first;
    }
    mods::compile(&Dataset::open(prepared.directory())?, mods::resolve(paths)?)
}

/// Attach what `--assets` names: one built pack, or folders of editable files. Folders are the
/// form to distribute; a pack only fits one game version. They are compiled from the extracted
/// data when something changed, and otherwise taken from the previous start. Returns what to
/// tell about the mods.
pub fn attach(
    machine: &mut gba_core::Machine,
    paths: &[PathBuf],
    dataset: Option<&Path>,
    status: bool,
) -> Result<String, String> {
    if paths.is_empty() {
        return Ok(String::new());
    }
    let mut folders = Vec::new();
    let (pack, report) = if paths.iter().any(|path| path.is_dir()) {
        let mods = mods::resolve(paths)?;
        let layers: Vec<_> = mods.layers.iter().map(|layer| (layer.title(), layer.folder.clone())).collect();
        let entry = match (rom_data::storage_root(), mod_cache::program()) {
            (Ok(root), Some(program)) => mod_cache::Entry::new(&root, &program, &machine.bus.rom, &mods),
            _ => None,
        };
        let (pack, report) = match entry.as_ref().and_then(|entry| entry.load()) {
            Some(found) => found,
            None => {
                let result = match mods::compile_race_for_play(&mods, &machine.bus.rom, dataset, status)? {
                    Some(race) => race,
                    None => match dataset {
                        Some(directory) => mods::compile(&Dataset::open(directory)?, mods)?,
                        None => compile_for(&machine.bus.rom, mods, paths, status)?,
                    },
                };
                let mut report = result.report();
                let warnings: usize = result.warnings.iter().map(|(_, warnings)| warnings.len()).sum();
                if warnings > 0 {
                    report += &format!("{warnings} warning(s); recomp assets check lists them\n");
                }
                // The game can start without it; the next start compiles again.
                if let Some(Err(error)) = entry.map(|entry| entry.store(&result.pack, &report)) {
                    eprintln!("Compiled mods were not kept: {error}");
                }
                (AssetPack::decode(&result.pack)?, report)
            }
        };
        folders = layers.into_iter()
            .filter(|(title, _)| mods::skipped(&report, title).is_none())
            .map(|(_, folder)| folder)
            .collect();
        print!("{report}");
        (Arc::new(pack), report)
    } else if let [path] = paths {
        (load(path)?, String::new())
    } else {
        return Err("Only folders can be combined; use one pack alone".into());
    };
    println!("ASSET_PACK id={} segments={}", pack.id(), pack.segments().len());
    machine.bus.set_asset_pack(Some(pack))?;
    Ok(report + &attach_hd(machine, &folders, dataset))
}

/// Read the HD pictures of the mods, if any has them, and have the game record the tiles of its pixels.
fn attach_hd(machine: &mut gba_core::Machine, folders: &[PathBuf], dataset: Option<&Path>) -> String {
    if !folders.iter().any(|folder| [crate::hd_pack::FOLDER, crate::hd_pack::WIDE_FOLDER]
        .iter().any(|name| folder.join(name).is_dir()))
    {
        crate::hd_pack::set_current(None);
        machine.bus.enable_hd(false);
        return String::new();
    }
    let directory = dataset.map(Path::to_path_buf).or_else(|| rom_data::published_directory(&machine.bus.rom).ok());
    let dataset = directory.and_then(|directory| Dataset::open(&directory).ok());
    let (pack, problems) = crate::hd_pack::load_with(dataset.as_ref(), folders);
    let mut report: String = problems.iter().map(|problem| format!("HD picture not used: {problem}\n")).collect();
    if let Some(pack) = &pack {
        if !machine.bus.set_hd_portraits(pack.tiles.portrait_ids()) {
            report += "HD portraits by ID require the exact European ROM.\n";
        }
        if !machine.bus.set_hd_sprite_frames(pack.tiles.sprite_frames()) {
            report += "HD sprites by ID require the exact European ROM.\n";
        }
        if !machine.bus.set_hd_map_layers(pack.tiles.map_layers()) {
            report += "HD maps by ID require the exact European ROM.\n";
        }
        report += &format!("HD pictures: {}, {} tiles at {}x\n", pack.pictures, pack.tiles.cells(), pack.scale);
    }
    print!("{report}");
    machine.bus.enable_hd(pack.is_some());
    crate::hd_pack::set_current(pack.map(Arc::new));
    report
}

pub fn report_usage(machine: &gba_core::Machine) {
    if let Some(pack) = machine.bus.asset_pack() {
        println!("ASSET_PACK_USE id={} bytes_read={}", pack.id(), pack.bytes_read());
    }
}

fn author_assets(command: &str, args: &[&str]) -> Result<(), String> {
    let (rom, args) = match args {
        ["--rom", path, rest @ ..] => (Some(read(Path::new(path))?), rest),
        _ => (None, args),
    };
    let (dataset, paths) = args.split_first().ok_or_else(|| format!("usage: {USAGE}"))?;
    let (folders, output) = if command == "build" {
        let (output, folders) = paths.split_last().ok_or_else(|| format!("usage: {USAGE}"))?;
        (folders, Some(*output))
    } else {
        (paths, None)
    };
    if folders.is_empty() {
        return Err(format!("usage: {USAGE}"));
    }
    let folders: Vec<PathBuf> = folders.iter().map(PathBuf::from).collect();
    if let Some(file) = folders.iter().find(|path| !path.is_dir()) {
        return Err(format!("{} is not a folder", file.display()));
    }
    let dataset = Dataset::open(Path::new(dataset))?;
    if rom.as_ref().is_some_and(|bytes| hex(&dataset.rom_sha256) != gba_core::ffta_rom::digest(bytes)) {
        return Err("The supplied ROM does not match the extracted dataset".into());
    }
    let selected = mods::resolve(&folders)?;
    let compile = |selected| mods::compile_for_author(&dataset, selected, rom.as_deref());
    let result = compile(selected.clone())?;
    print!("{}{}", result.report(), result.warning_list());
    if let Some(output) = output {
        // Written beside the target and renamed, so a failure keeps the last working pack.
        let temporary = PathBuf::from(format!("{output}.partial"));
        write(&temporary, &result.pack)?;
        fs::rename(&temporary, output).map_err(|e| format!("Cannot write {output}: {e}"))?;
        let pack = AssetPack::decode(&result.pack)?;
        println!("Built {output}: {} segments, id {}", pack.segments().len(), pack.id());
    } else {
        if !result.skipped.is_empty() {
            return Err(format!("{} mod(s) would be skipped", result.skipped.len()));
        }
        let problems = mods::check_options(&selected, compile);
        if !problems.is_empty() {
            return Err(format!("{} problem(s) with other choices of the player:\n  {}", problems.len(), problems.join("\n  ")));
        }
        println!("No problems found");
    }
    Ok(())
}

pub fn cmd(args: &[String]) -> Result<(), String> {
    let arguments: Vec<&str> = args.iter().map(String::as_str).collect();
    match arguments[..] {
        ["export", dataset, folder] => {
            let count = asset_files::export(&Dataset::open(Path::new(dataset))?, Path::new(folder))?;
            println!("Exported {count} entries to {folder}");
        }
        ["hd-template", dataset, folder] => {
            let (pictures, variants) = crate::hd_template::write_template(&Dataset::open(Path::new(dataset))?, Path::new(folder))?;
            println!("Wrote {pictures} pictures and {variants} in other colors to {folder}; see {folder}/README.md");
        }
        [command @ ("build" | "check"), ref arguments @ ..] => author_assets(command, arguments)?,
        [command @ ("check-race-probe" | "build-race-probe"), rom, ref arguments @ ..] => {
            let (dataset, paths) = match arguments {
                [flag, path, tail @ ..] if *flag == "--dataset" =>
                    (Some(Dataset::open(Path::new(path))?), tail),
                _ => (None, arguments),
            };
            let (output, folders) = if command == "build-race-probe" {
                let (output, folders) = paths.split_last().ok_or_else(|| format!("usage: {USAGE}"))?;
                (Some(output), folders)
            } else {
                (None, paths)
            };
            if folders.is_empty() {
                return Err(format!("usage: {USAGE}"));
            }
            let folders: Vec<_> = folders.iter().map(PathBuf::from).collect();
            let rom = read(Path::new(rom))?;
            if let Some(output) = output {
                let bytes = mods::build_race_probe(&folders, &rom, dataset.as_ref())?;
                crate::save_backups::atomic_write(Path::new(output), &bytes, false)?;
                println!("Built experimental EUR race pack {output}");
            } else {
                print!("{}", mods::check_race_probe(&folders, &rom, dataset.as_ref())?);
            }
        }
        ["schemas", dataset, folder] => {
            let place = crate::asset_schemas::write(&Dataset::open(Path::new(dataset))?, Path::new(folder))?;
            println!("Editors find the fields of each file in {}", place.display());
        }
        ["inspect", path] => {
            let pack = load(Path::new(path))?;
            println!("id              {}", pack.id());
            println!("base ROM        {}", hex(pack.rom_sha256()));
            println!("dataset         {}", hex(pack.dataset_sha256()));
            println!("payload bytes   {}", pack.payload_bytes());
            for (offset, bytes) in pack.segments() {
                let area = if offset >= EXTENSION_START { "added" } else { "replaced" };
                println!("{offset:08x}  {:>7} bytes  {area}", bytes.len());
            }
        }
        _ => return Err(format!("usage: {USAGE}")),
    }
    Ok(())
}

#[cfg(test)]
#[path = "assets_tests.rs"]
mod tests;
