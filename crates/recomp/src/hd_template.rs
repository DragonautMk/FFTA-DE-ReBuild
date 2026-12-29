//! A starting folder for HD texture packs: every picture of the game by category, with the game
//! picture in each other set of colors that the screen can show it in, named as `hd/` expects.
//! See docs/asset_pack.md#hd-pictures.
use crate::asset_files;
use crate::asset_images;
use crate::assets::{write, Dataset};
use crate::hd_pack::NATIVE;
use gba_core::rom_data::interface_assets;
use gba_core::rom_data::visual_effect_assets;
use gba_core::rom_data::map_motion_assets;
use gba_core::rom_data::map_picture_assets;
use gba_core::rom_data::palette_assets::nearest;
use gba_core::rom_data::portrait_assets::Image;
use gba_core::rom_data::world_map_picture_assets;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path};

/// The values of the Color Mode option. The export draws every picture with the first.
pub const MODES: [&str; 3] = ["lcd_a", "lcd_b", "tv"];
const INDEX_FILE: &str = "hd-template.json";
const README_FILE: &str = "README.md";

#[derive(Deserialize)]
struct TemplateIndex {
    schema: String,
    pictures: BTreeMap<String, IndexedPicture>,
}

#[derive(Deserialize)]
struct IndexedPicture {
    variants: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct TextureMatch {
    id: String,
    hd_path: String,
    template_png: String,
}

impl TextureMatch {
    pub(crate) fn identified_map(layer: gba_core::hd::MapLayer) -> Self {
        use gba_core::{hd::MapLayer, rom_data::map_picture_assets::layer_name};
        let export = match layer {
            MapLayer::Battle(id) => layer_name(id),
            MapLayer::Motion(layer, animation, picture) =>
                gba_core::rom_data::map_motion_assets::picture_name((layer, animation, picture)),
            MapLayer::World(0) => "graphics/world_map/land.png".into(),
            MapLayer::World(_) => "graphics/world_map/relief.png".into(),
            MapLayer::WorldPatch(0) => "graphics/world_map/bervenia_palace.png".into(),
            MapLayer::WorldPatch(_) => "graphics/world_map/ambervale.png".into(),
        };
        let hd_path = format!("hd/by-id/{}", export.strip_prefix("graphics/").unwrap());
        let template_png = match layer {
            MapLayer::Motion(layer, _, 1) => layer_name(layer),
            _ => export.clone(),
        };
        Self { id: export, hd_path, template_png }
    }

    pub(crate) fn identified_portrait(id: u8) -> Self {
        Self::identified("portraits", id)
    }

    pub(crate) fn identified_sprite(id: u8) -> Self {
        Self::identified("sprites", id)
    }

    fn identified(category: &str, id: u8) -> Self {
        let export = format!("graphics/{category}/{id:04}.png");
        Self {
            id: export.clone(),
            hd_path: format!("hd/by-id/{category}/{id:04}.png"),
            template_png: export,
        }
    }
}

/// Record native sprite and map identities without loading replacement pixels.
pub(crate) fn track_original_ids(
    bus: &mut gba_core::mem::MemMap,
    directory: &Path,
) -> Result<gba_core::hd::HdTiles, String> {
    use gba_core::{ffta_rom, hd::{HdTiles, MapGuard, MapLayer}};

    let dataset = Dataset::open(directory)?;
    if crate::assets::hex(&dataset.rom_sha256) != ffta_rom::EUROPE_SHA256
        || ffta_rom::digest(&bus.rom) != ffta_rom::EUROPE_SHA256
    {
        return Err("Direct HD identification requires the exact European ROM and matching dataset".into());
    }

    let mut tiles = HdTiles::default();
    let sprites = dataset.sprites()?;
    for id in sprites.sheets() {
        let layout = sprites.sheet_layout(id).expect("exported sprite sheet");
        for frame in layout.frames {
            tiles.add_sprite_frame(frame.source, id as u8, frame.tiles.len() as u32);
        }
    }

    let maps = dataset.map_pictures()?;
    let columns = map_picture_assets::SIZE / gba_core::hd::TILE;
    for layer in 0..maps.count() * 2 {
        tiles.add_map_layer(MapLayer::Battle(layer), columns, &maps.hd_layer(layer)?, MapGuard::Static);
    }
    let mut pictures = BTreeSet::new();
    for (layer, animation, picture) in maps.moving_layers()? {
        pictures.insert((layer, animation, 1));
        pictures.insert((layer, animation, picture));
    }
    for (layer, animation, picture) in pictures {
        // Indistinguishable frames have no direct ID; the color lookup can still list them.
        if let Ok((squares, guard)) = maps.hd_motion((layer, animation, picture)) {
            tiles.add_map_layer(MapLayer::Motion(layer, animation, picture), columns, &squares, guard);
        }
    }

    let world = dataset.world_pictures()?;
    for layer in 0..2 {
        if let Some(squares) = world.hd_layer(layer) {
            let columns = world_map_picture_assets::HD_SIZE.0 / gba_core::hd::TILE;
            tiles.add_map_layer(MapLayer::World(layer), columns, &squares, MapGuard::Static);
        }
        if let Some((width, _, squares, guard)) = world_map_picture_assets::Pictures::hd_patch(layer) {
            tiles.add_map_layer(MapLayer::WorldPatch(layer), width / gba_core::hd::TILE, &squares, guard);
        }
    }
    bus.set_hd_sprite_frames(tiles.sprite_frames());
    bus.set_hd_map_layers(tiles.map_layers());
    bus.enable_hd(true);
    Ok(tiles)
}

/// Return every exported picture that contains the selected native tile, including mirrors.
pub(crate) fn identify_tile(
    folder: &Path,
    colors: &gba_core::hd::Colors,
) -> Result<Vec<TextureMatch>, String> {
    let mut tile = gba_core::hd::HdTiles::default();
    if tile.add(colors).is_none() {
        return Ok(Vec::new());
    }
    let read = |name: &str| {
        let path = folder.join(name);
        fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))
    };
    let index: TemplateIndex = serde_json::from_slice(&read(INDEX_FILE)?)
        .map_err(|error| format!("{INDEX_FILE}: {error}"))?;
    if index.schema != "ffta-hd-template-1" {
        return Err(format!("Unsupported HD template schema: {}", index.schema));
    }

    let mut matches = Vec::new();
    for (id, picture) in index.pictures {
        if !id.starts_with("graphics/") || !id.ends_with(".png") || id.contains(['\\', ':'])
            || !Path::new(&id).components().all(|part| matches!(part, Component::Normal(_)))
        {
            return Err(format!("Invalid graphics path in {INDEX_FILE}: {id:?}"));
        }
        let (directory, _) = id.rsplit_once('/').unwrap();
        let mut sources = vec![(id.clone(), id.clone())];
        for variant in picture.variants {
            if variant.is_empty() || variant == "." || variant == ".." || variant.contains(['/', '\\', ':']) {
                return Err(format!("Invalid palette variant in {INDEX_FILE}: {variant:?}"));
            }
            sources.push((
                format!("{directory}/{variant}{NATIVE}"),
                format!("{directory}/{variant}.png"),
            ));
        }
        for (template_png, replacement) in sources {
            let image = asset_images::decode(&read(&template_png)?)
                .map_err(|error| format!("{template_png}: {error}"))?;
            if crate::hd_pack::cells(&image).iter().any(|cell| tile.cell_of(cell).is_some()) {
                matches.push(TextureMatch { id: id.clone(), hd_path: format!("hd/{replacement}"), template_png });
            }
        }
    }
    Ok(matches)
}
/// Unit palettes a sprite sheet can be shown with: the three sides and the statuses.
const UNIT_PALETTES: [&str; 7] =
    ["units/blue", "units/red", "units/green", "units/zombie", "units/poison", "units/berserk", "units/grey"];
/// The faces in the party list follow the side of the job.
const SIDE_PALETTES: [&str; 3] = ["units/blue", "units/red", "units/green"];

/// The books of palettes chosen by 080CF49C (OBJ), 080CF4E4 (companion BG, whose LCD B is the
/// LCD A book), 080CF51C (supplemental) and 080CF5DC (special units): the rows of the first
/// Color Mode, and how far the same row is for LCD B and for TV.
/// See docs/rom_data_color_palettes.md.
const BOOKS: [(u32, u32, u32, u32); 4] = [
    (0x40F290, 0x40F490, 0x1660, 0xB80),
    (0x40F490, 0x40F690, 0, 0xB80),
    (0x40F690, 0x40FA90, 0x1660, 0xB80),
    (0x40FA90, 0x40FBB0, 0x1660, 0xB80),
];
/// Tables of the banks of 32 palettes (BG then OBJ) for the menus, the world map and the bank
/// that 08139A80 copies: a BG and an OBJ pointer for each value of the option at 02002FC2.
const BANK_TABLES: [u32; 3] = [0x397DD0, 0x395644, 0x3ADC88];
const BANK_BYTES: u32 = 0x400;
/// The three sides in the party list, then the darker rows of the units not selected: rows 16
/// to 21 of the menu bank.
const PARTY_ROW: u32 = 16;
const PARTY_DIM_ROW: u32 = 19;

type Row = [u16; 15];
type Reader<'a> = dyn Fn(u32) -> Option<u8> + 'a;

/// Colors 1 to 15 of the palette at a ROM offset.
fn row(read: &Reader, at: u32) -> Option<Row> {
    let mut out = [0; 15];
    for (i, color) in out.iter_mut().enumerate() {
        let at = at + 2 + 2 * i as u32;
        *color = u16::from_le_bytes([read(at)?, read(at + 1)?]) & 0x7fff;
    }
    Some(out)
}

/// The colors of the palette at `offset` in LCD B and in TV: every version that a copy of it
/// has there. A palette outside the books and banks, such as the flags of the languages, keeps
/// its colors. A list stays empty when the dataset has none of the versions.
fn mode_rows(read: &Reader, offset: u32) -> Option<[Vec<Row>; 2]> {
    let own = row(read, offset)?;
    let mut out: [Vec<Row>; 2] = Default::default();
    let mut copies = 0;
    for (start, end, lcd_b, tv) in BOOKS.into_iter().chain(BANK_TABLES.iter().filter_map(|t| bank(read, *t))) {
        for at in (start..end).step_by(32).filter(|at| row(read, *at) == Some(own)) {
            copies += 1;
            for (list, delta) in out.iter_mut().zip([lcd_b, tv]) {
                if let Some(other) = row(read, at.wrapping_add(delta)) {
                    if !list.contains(&other) {
                        list.push(other);
                    }
                }
            }
        }
    }
    Some(if copies == 0 { [vec![own], vec![own]] } else { out })
}

fn word(read: &Reader, at: u32) -> Option<u32> {
    Some(u32::from_le_bytes([read(at)?, read(at + 1)?, read(at + 2)?, read(at + 3)?]))
}

/// The bank of a table as (first row, end, distance to LCD B, distance to TV).
fn bank(read: &Reader, table: u32) -> Option<(u32, u32, u32, u32)> {
    let mode = |m: u32| word(read, table + 8 * m)?.checked_sub(0x0800_0000);
    let (lcd_a, lcd_b, tv) = (mode(0)?, mode(1)?, mode(2)?);
    Some((lcd_a, lcd_a + BANK_BYTES, lcd_b.wrapping_sub(lcd_a), tv.wrapping_sub(lcd_a)))
}

fn palette_of(row: &Row) -> Vec<Option<u16>> {
    std::iter::once(None).chain(row.iter().map(|c| Some(*c))).collect()
}

/// One other way the screen shows a picture.
pub struct Variant {
    pub name: String,
    pub image: Image,
}

/// What `variants` found for a picture: the others and the reason when there are none.
pub struct Found {
    pub variants: Vec<Variant>,
    pub how: &'static str,
    /// ROM offsets of palettes whose other versions are unknown.
    pub unknown: Vec<u32>,
}

/// Colors of a palette in each Color Mode, as the screen shows them. Missing modes use the first.
type Modes = BTreeMap<String, Vec<Option<u16>>>;

fn color(text: &Value) -> Option<u16> {
    let digits = text.as_str()?.strip_prefix('#')?;
    let [_, r, g, b] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some(nearest([r, g, b]))
}

fn modes(value: &Value) -> Modes {
    let list = |mode: &str| value.get(mode).or_else(|| value.get("all")).or_else(|| value.get(MODES[0]));
    MODES
        .iter()
        .filter_map(|mode| Some((mode.to_string(), list(mode)?.as_array()?.iter().map(color).collect())))
        .collect()
}

fn rgb(word: u16) -> [u8; 3] {
    [0, 5, 10].map(|shift| ((word >> shift & 31) * 255 / 31) as u8)
}

/// The data that tells which colors each picture can have.
pub struct Palettes {
    units: BTreeMap<String, Modes>,
    portraits: BTreeMap<String, Modes>,
    /// The palettes of each portrait picture.
    faces: BTreeMap<String, Vec<String>>,
}

impl Palettes {
    pub fn read(dataset: &Dataset) -> Result<Self, String> {
        let json = |name: &str| -> Result<Value, String> {
            let (bytes, _) = asset_files::export_file(dataset, name)?;
            serde_json::from_slice(&bytes).map_err(|e| format!("{name}: {e}"))
        };
        let units = json("data/palettes.json")?;
        let portraits = json("data/portraits.json")?;
        let table = |value: &Value| -> BTreeMap<String, Modes> {
            value.as_object().into_iter().flatten().map(|(key, value)| (key.clone(), modes(value))).collect()
        };
        let faces = portraits["portraits"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(key, value)| {
                let list = value["palettes"].as_array().into_iter().flatten().filter_map(|p| Some(p.as_str()?.to_string()));
                (key.clone(), list.collect())
            })
            .collect();
        Ok(Palettes { units: table(&units["palettes"]), portraits: table(&portraits["palettes"]), faces })
    }

    /// The unit palette whose first Color Mode is the color table of this picture.
    fn unit_palette(&self, image: &Image) -> Option<&str> {
        self.units.iter().find_map(|(name, modes)| {
            let colors = modes.get(MODES[0])?;
            let same = colors.len() <= image.colors.len()
                && colors.iter().enumerate().skip(1).all(|(i, c)| *c == Some(nearest(image.colors[i])));
            same.then_some(name.as_str())
        })
    }
}

/// The picture with its color table replaced from number 1 on.
fn recolor(image: &Image, colors: &[Option<u16>]) -> Image {
    let mut table = image.colors.clone();
    for (i, color) in colors.iter().enumerate().skip(1) {
        if let (Some(slot), Some(color)) = (table.get_mut(i), color) {
            *slot = rgb(*color);
        }
    }
    Image { colors: table, ..image.clone() }
}

/// What the screen shows of each pixel, to tell variants apart.
fn shown(image: &Image) -> Vec<Option<u16>> {
    image.pixels.iter().map(|&v| (v != 0).then(|| nearest(image.colors[usize::from(v)]))).collect()
}

/// The other sets of colors of a picture of the export, `base` as exported.
/// Maps, interface sheets and party faces need the dataset; the others only `palettes`.
pub fn variants(dataset: Option<&Dataset>, palettes: &Palettes, name: &str, base: &Image) -> Result<Found, String> {
    let need = || dataset.ok_or_else(|| "map pictures need the dataset".to_string());
    let stem = name.rsplit('/').next().unwrap_or(name).trim_end_matches(".png");
    let mut candidates: Vec<(String, Image)> = Vec::new();
    // Palettes whose colors in the other modes are not known; their squares keep the export's.
    let mut unknown = Vec::new();
    let how;
    if let Some(id) = name.strip_prefix("graphics/portraits/").and_then(|rest| rest.strip_suffix(".png")) {
        how = "portrait palettes x Color Mode";
        for palette in palettes.faces.get(id).into_iter().flatten() {
            for (mode, colors) in palettes.portraits.get(palette).into_iter().flatten() {
                candidates.push((format!("{stem}-{palette}-{mode}"), recolor(base, colors)));
            }
        }
    } else if let Some(id) = map_picture_assets::layer_number(name) {
        how = "Color Mode";
        for (mode, label) in MODES.iter().enumerate().skip(1) {
            if let Some(image) = need()?.map_pictures()?.export_in_mode(id, None, mode)? {
                candidates.push((format!("{stem}-{label}"), image));
            }
        }
    } else if let Some(place) = map_motion_assets::picture_place(name) {
        how = "Color Mode";
        for (mode, label) in MODES.iter().enumerate().skip(1) {
            if let Some(image) = need()?.map_pictures()?.export_in_mode(place.0, Some(place), mode)? {
                candidates.push((format!("{stem}-{label}"), image));
            }
        }
    } else if name.starts_with(world_map_picture_assets::FOLDER) {
        how = "Color Mode";
        for (mode, label) in MODES.iter().enumerate().skip(1) {
            if let Some(image) = need()?.world_pictures()?.export_in_mode(name, mode) {
                candidates.push((format!("{stem}-{label}"), image));
            }
        }
    } else if name.starts_with(interface_assets::FOLDER) {
        let dataset = need()?;
        let read = dataset.palette_reader()?;
        let interface = dataset.interface()?;
        let offsets = interface.palette_offsets(name).ok_or("no such sheet")?;
        let mut rows = BTreeMap::new();
        for offset in offsets {
            match mode_rows(&read, offset) {
                Some(found) if found.iter().all(|list| !list.is_empty()) => {
                    rows.insert(offset, found);
                }
                _ => unknown.push(offset),
            }
        }
        how = "Color Mode, every copy of its palettes";
        for (mode, label) in MODES.iter().enumerate().skip(1) {
            let most = rows.values().map(|found| found[mode - 1].len()).max().unwrap_or(0);
            for k in 0..most {
                let colors = |offset: u32| {
                    let list = &rows.get(&offset)?[mode - 1];
                    list.get(k).or(list.last()).map(|row| row.map(rgb))
                };
                let image = interface.export_recolored(name, &colors).ok_or("no such sheet")?;
                let suffix = if k == 0 { String::new() } else { format!("-{}", k + 1) };
                candidates.push((format!("{stem}-{label}{suffix}"), image));
            }
        }
    } else if let Some(own) = palettes.unit_palette(base) {
        let targets: Vec<&str> = if !own.starts_with("units/") {
            vec![own]
        } else if name.starts_with("graphics/sprites/") {
            UNIT_PALETTES.to_vec()
        } else if name.starts_with("graphics/menu_units/") {
            SIDE_PALETTES.to_vec()
        } else {
            vec![own]
        };
        how = if targets.len() > 1 { "unit palettes x Color Mode" } else { "Color Mode" };
        for target in targets {
            let short = target.rsplit('/').next().unwrap_or(target);
            for (mode, colors) in palettes.units.get(target).into_iter().flatten() {
                candidates.push((format!("{stem}-{short}-{mode}"), recolor(base, colors)));
            }
        }
        // The party list has its own copies of the sides, and darker ones for the units not selected.
        if let (true, Some(dataset)) = (name.starts_with("graphics/menu_units/"), dataset) {
            let read = dataset.palette_reader()?;
            let (menu, _, lcd_b, tv) = bank(&read, BANK_TABLES[0]).ok_or("the dataset lacks the table of the menu palettes")?;
            for (first, kind) in [(PARTY_ROW, "party"), (PARTY_DIM_ROW, "dim")] {
                for (side, short) in ["blue", "red", "green"].into_iter().enumerate() {
                    let at = menu + 32 * (first + side as u32);
                    for (label, delta) in MODES.into_iter().zip([0, lcd_b, tv]) {
                        let colors = row(&read, at + delta).ok_or_else(|| format!("the dataset lacks the party palette {:06X}", at + delta))?;
                        candidates.push((format!("{stem}-{short}-{kind}-{label}"), recolor(base, &palette_of(&colors))));
                    }
                }
            }
        }
    } else if name.starts_with(visual_effect_assets::FOLDER) {
        // The effect brings its own colors; Color Mode does not choose them.
        how = "the same in every Color Mode";
    } else if name.starts_with("graphics/font/") {
        how = "none: letters are drawn at any place inside the squares";
    } else {
        how = "none known";
    }
    // Keep only what the screen can tell apart from the export and from each other.
    let mut seen = vec![shown(base)];
    let mut variants = Vec::new();
    for (name, image) in candidates {
        let look = shown(&image);
        if !seen.contains(&look) {
            seen.push(look);
            variants.push(Variant { name, image });
        }
    }
    Ok(Found { variants, how, unknown })
}

/// Write the template into a new folder. Returns the numbers of pictures and of variants.
pub fn write_template(dataset: &Dataset, folder: &Path) -> Result<(usize, usize), String> {
    if folder.exists() {
        return Err(format!("{} already exists; choose a new folder", folder.display()));
    }
    let palettes = Palettes::read(dataset)?;
    let mut index = BTreeMap::new();
    let mut categories: BTreeMap<String, (usize, usize, BTreeSet<&'static str>)> = BTreeMap::new();
    let (mut pictures, mut total) = (0, 0);
    for name in asset_files::names(dataset)?.into_iter().filter(|n| n.starts_with("graphics/") && n.ends_with(".png")) {
        let (bytes, _) = asset_files::export_file(dataset, &name).map_err(|e| format!("{name}: {e}"))?;
        let base = asset_images::decode(&bytes).map_err(|e| format!("{name}: {e}"))?;
        let found = variants(Some(dataset), &palettes, &name, &base).map_err(|e| format!("{name}: {e}"))?;
        let path = folder.join(&name);
        let parent = path.parent().unwrap();
        fs::create_dir_all(parent).map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
        write(&path, &bytes)?;
        let mut names = Vec::new();
        for variant in &found.variants {
            write(&parent.join(format!("{}{NATIVE}", variant.name)), &asset_images::encode(&variant.image)?)?;
            names.push(variant.name.clone());
        }
        let category = name.trim_start_matches("graphics/").split('/').next().unwrap_or_default().to_string();
        let entry = categories.entry(category).or_default();
        entry.0 += 1;
        entry.1 += names.len();
        entry.2.insert(found.how);
        pictures += 1;
        total += names.len();
        let mut entry = json!({ "colors": found.how, "variants": names });
        if !found.unknown.is_empty() {
            entry["palettes_unknown_in_other_modes"] = json!(found.unknown.iter().map(|o| format!("{o:06X}")).collect::<Vec<_>>());
        }
        index.insert(name, entry);
    }
    let summary: BTreeMap<_, _> = categories
        .iter()
        .map(|(name, (count, variants, how))| (name.clone(), json!({ "pictures": count, "variants": variants, "colors": how })))
        .collect();
    let document = json!({
        "schema": "ffta-hd-template-1",
        "base_rom_sha256": crate::assets::hex(&dataset.rom_sha256),
        "dataset_sha256": crate::assets::hex(&dataset.sha256),
        "categories": summary,
        "pictures": index,
    });
    write(&folder.join(INDEX_FILE), &serde_json::to_vec_pretty(&document).map_err(|e| e.to_string())?)?;
    write(&folder.join(README_FILE), readme(&categories).as_bytes())?;
    Ok((pictures, total))
}

fn readme(categories: &BTreeMap<String, (usize, usize, BTreeSet<&'static str>)>) -> String {
    let mut table = String::from("| Category | Pictures | Other colors | Colors from |\n|---|---|---|---|\n");
    for (name, (count, variants, how)) in categories {
        let how: Vec<_> = how.iter().copied().collect();
        table.push_str(&format!("| `graphics/{name}/` | {count} | {variants} | {} |\n", how.join("; ")));
    }
    format!(
        "# HD texture pack template

Every picture of the game, by category, to draw with more detail. These files are game data:
keep them out of commits and packages. The rules are in docs/asset_pack.md, \"HD pictures\".

## Draw a picture

1. Take a picture, for example `graphics/portraits/0058.png`, and draw it 1 to 8 times as large.
2. Save it in your mod as `hd/graphics/portraits/0058.png`, the same path under `hd/`.
3. Set `api = 3` in the `mod.toml` of your mod.

That picture replaces the squares that the screen shows in the colors of the export: the first
Color Mode (`lcd_a`) and, for units, the blue side.

## The same picture in other colors

The game finds each 8x8 square on the screen by its colors, so a picture shown in other colors
needs its own HD picture. Beside each picture, the `.native.png` files are the game picture in
each other set of colors the screen can show:

- `0058-0001-tv.native.png`: portrait 0058 with its palette 0001, Color Mode `tv`.
- `0000-red-lcd_b.native.png`: sprite sheet 0000 on the red side, Color Mode `lcd_b`.
- `0000-zombie-tv.native.png`: the same sheet on a zombie unit.
- `0068_back-tv.native.png`: a map layer in Color Mode `tv`.

To draw one, copy the `.native.png` into your mod beside your HD picture with the same name
without `.native`, for example `hd/graphics/sprites/0000-red-tv.png` and
`hd/graphics/sprites/0000-red-tv.native.png`. Draw only the colors your players need: a set
you leave out shows the game picture.

`hd-template.json` lists the variants of every picture.

{table}
## Not covered

- Letters: the game writes text into squares a pixel at a time, at any place, so the squares
  on the screen are never the squares of the font pictures and cannot be found.
- Effects bring their own colors, the same in every Color Mode: draw them once.
- Moving parts of maps change the drawing, not the colors: their pictures, such as
  `0040_back_a2.png`, have their own variants.
- Fades and the flashes of the screen change the brightness of the whole screen, not the
  colors of the pictures: nothing to draw for them.
- Job labels, status signs and icons come in their own palette only; other sides were not seen.
"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires the private EUR ROM, dataset and two gameplay snapshots"]
    fn identifies_original_european_sprites_and_maps_without_a_pack() {
        use gba_core::{hd::MapLayer, Machine};

        crate::configure_headless_widescreen();
        let rom = fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let directory = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
        let mut tracked = Machine::new(rom.clone());
        let tiles = track_original_ids(&mut tracked.bus, Path::new(&directory)).unwrap();
        let mut original = Machine::new(rom);

        let state = fs::read(std::env::var_os("FFTA_HD_SPRITE_STATE").unwrap()).unwrap();
        for machine in [&mut original, &mut tracked] {
            crate::save_state::load_bytes(machine, &state).unwrap();
            machine.bus.keys = 0x3ff;
        }
        let mut sprites = BTreeSet::new();
        let mut maps = BTreeSet::new();
        for _ in 0..45 {
            original.run_frame(1_000_000);
            tracked.run_frame(1_000_000);
            assert!(tracked.bus.frame_ready);
            assert_eq!(original.bus.framebuffer, tracked.bus.framebuffer);
            for &source in &tracked.bus.hd_sources[..240 * 160] {
                sprites.extend(tiles.sprite_id(source));
                maps.extend(tiles.map_layer_id(source));
            }
        }
        assert!(sprites.contains(&44) && sprites.contains(&48), "{sprites:?}");
        assert!(maps.contains(&MapLayer::Battle(0)) && maps.contains(&MapLayer::Battle(1)), "{maps:?}");

        let state = fs::read(std::env::var_os("FFTA_HD_WORLD_STATE").unwrap()).unwrap();
        for machine in [&mut original, &mut tracked] {
            crate::save_state::load_bytes(machine, &state).unwrap();
            machine.bus.keys = 0x3ff;
            machine.run_frame(1_000_000);
        }
        assert_eq!(original.bus.framebuffer, tracked.bus.framebuffer);
        let world: BTreeSet<_> = tracked.bus.hd_sources[..240 * 160].iter()
            .chain(&tracked.bus.hd_below[..240 * 160])
            .filter_map(|&source| tiles.map_layer_id(source)).collect();
        assert!(world.contains(&MapLayer::World(0)) && world.contains(&MapLayer::World(1)), "{world:?}");
        assert!(tracked.bus.asset_pack().is_none());
    }

    #[test]
    fn identifies_first_animation_picture_with_the_base_layer_reference() {
        use gba_core::hd::MapLayer;

        assert_eq!(
            TextureMatch::identified_map(MapLayer::Motion(9, 0, 1)),
            TextureMatch {
                id: "graphics/maps/0004_back_a1.png".into(),
                hd_path: "hd/by-id/maps/0004_back_a1.png".into(),
                template_png: "graphics/maps/0004_back.png".into(),
            },
        );
        assert_eq!(
            TextureMatch::identified_map(MapLayer::Motion(9, 0, 2)).template_png,
            "graphics/maps/0004_back_a2.png",
        );
    }

    #[test]
    fn identifies_shared_mirrored_tiles_and_points_to_the_palette_variant() {
        use gba_core::hd::{source, source_colors};

        let folder = tempfile::tempdir().unwrap();
        let index = json!({
            "schema": "ffta-hd-template-1",
            "pictures": {
                "graphics/portraits/0001.png": {"variants": ["0001-tv"]},
                "graphics/sprites/0001.png": {"variants": []},
            },
        });
        fs::write(folder.path().join(INDEX_FILE), index.to_string()).unwrap();

        let mut vram = vec![0; 32];
        vram[0] = 0x10;
        vram[4] = 0x02;
        let mut palette = vec![0; 1024];
        palette[2..6].copy_from_slice(&[0x1f, 0, 0xe0, 3]);
        let target = source_colors(source(0, 0, false, 1, 0, true, false), &vram, &palette).unwrap();
        let mut picture = Image {
            width: 8,
            height: 8,
            colors: vec![[0, 0, 0], [255, 0, 0], [0, 255, 0]],
            pixels: vec![0; 64],
        };
        picture.pixels[6] = 1;
        picture.pixels[15] = 2;
        let shared = asset_images::encode(&picture).unwrap();
        picture.colors[1] = [0, 0, 255];
        let base = asset_images::encode(&picture).unwrap();
        for (name, bytes) in [
            ("graphics/portraits/0001.png", &base),
            ("graphics/portraits/0001-tv.native.png", &shared),
            ("graphics/sprites/0001.png", &shared),
        ] {
            let path = folder.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }

        let results = identify_tile(folder.path(), &target).unwrap();
        assert_eq!(results, [
            TextureMatch {
                id: "graphics/portraits/0001.png".into(),
                hd_path: "hd/graphics/portraits/0001-tv.png".into(),
                template_png: "graphics/portraits/0001-tv.native.png".into(),
            },
            TextureMatch {
                id: "graphics/sprites/0001.png".into(),
                hd_path: "hd/graphics/sprites/0001.png".into(),
                template_png: "graphics/sprites/0001.png".into(),
            },
        ]);
    }

    fn palette(seed: u16) -> Vec<Option<u16>> {
        std::iter::once(None).chain((1..16).map(|i| Some(seed + i))).collect()
    }
    fn modes_of(seed: u16, same_tv: bool) -> Modes {
        let tv = if same_tv { seed } else { seed + 100 };
        [("lcd_a", seed), ("lcd_b", seed + 50), ("tv", tv)].into_iter().map(|(m, s)| (m.to_string(), palette(s))).collect()
    }
    fn palettes() -> Palettes {
        let mut units = BTreeMap::new();
        for (i, name) in UNIT_PALETTES.iter().enumerate() {
            units.insert(name.to_string(), modes_of(1000 * (i as u16 + 1), false));
        }
        // Identical in two modes, as interface/window is for lcd_a and lcd_b.
        units.insert("interface/window".into(), modes_of(9000, true));
        let mut portraits = BTreeMap::new();
        portraits.insert("0000".into(), modes_of(20000, false));
        portraits.insert("0001".into(), modes_of(21000, false));
        let faces = [("0005".to_string(), vec!["0000".to_string(), "0001".to_string()])].into_iter().collect();
        Palettes { units, portraits, faces }
    }
    fn sheet(table: &[Option<u16>], extra: usize) -> Image {
        let mut colors: Vec<[u8; 3]> = table.iter().map(|c| c.map_or([0; 3], rgb)).collect();
        colors.extend((0..extra).map(|i| rgb(30000 + i as u16)));
        let pixels = (0..64).map(|i| (i % colors.len()) as u8).collect();
        Image { width: 8, height: 8, colors, pixels }
    }
    fn names(found: &Found) -> Vec<&str> {
        found.variants.iter().map(|v| v.name.as_str()).collect()
    }

    #[test]
    fn sprites_get_every_unit_palette_in_every_mode_and_others_their_own() {
        let palettes = palettes();
        let blue = sheet(&palettes.units["units/blue"]["lcd_a"], 1);
        let found = variants(None, &palettes, "graphics/sprites/0007.png", &blue).unwrap();
        assert_eq!(found.variants.len(), UNIT_PALETTES.len() * 3 - 1, "all but the export itself");
        assert!(names(&found).contains(&"0007-red-tv"));
        assert!(!names(&found).contains(&"0007-blue-lcd_a"));
        // The unused color past the palette keeps its place.
        let red = &found.variants.iter().find(|v| v.name == "0007-red-tv").unwrap().image;
        assert_eq!(red.colors[16], blue.colors[16]);
        assert_eq!(nearest(red.colors[3]), palettes.units["units/red"]["tv"][3].unwrap());

        let found = variants(None, &palettes, "graphics/menu_units/0001.png", &blue).unwrap();
        assert_eq!(found.variants.len(), 8);
        let found = variants(None, &palettes, "graphics/item_icons/0001.png", &blue).unwrap();
        assert_eq!(names(&found), ["0001-blue-lcd_b", "0001-blue-tv"]);
        assert_eq!(found.how, "Color Mode");
    }

    #[test]
    fn identical_modes_partial_sheets_portraits_and_unknown_colors() {
        let palettes = palettes();
        let window = sheet(&palettes.units["interface/window"]["lcd_a"], 0);
        let found = variants(None, &palettes, "graphics/window_titles/en/0000.png", &window).unwrap();
        assert_eq!(names(&found), ["0000-window-lcd_b"], "tv shows what the export shows");

        let wide = sheet(&palettes.units["units/blue"]["lcd_a"], 20);
        assert!(variants(None, &palettes, "graphics/interface/en/unit_menu.png", &wide).is_err());

        let face = sheet(&palettes.portraits["0000"]["lcd_a"], 0);
        let found = variants(None, &palettes, "graphics/portraits/0005.png", &face).unwrap();
        assert_eq!(found.variants.len(), 5);
        assert!(names(&found).contains(&"0005-0001-lcd_a"));

        let other = sheet(&palette(500), 0);
        let found = variants(None, &palettes, "graphics/other/0000.png", &other).unwrap();
        assert!(found.variants.is_empty());
        assert_eq!(found.how, "none known");
        assert!(variants(None, &palettes, "graphics/maps/0000_back.png", &other).is_err());
    }

    #[test]
    fn copies_of_a_palette_give_each_version_of_the_other_modes() {
        let mut memory = BTreeMap::new();
        let mut put = |at: u32, seed: u16| {
            for i in 0..16u32 {
                let word = if i == 0 { 0 } else { seed + i as u16 };
                memory.insert(at + 2 * i, word.to_le_bytes()[0]);
                memory.insert(at + 2 * i + 1, word.to_le_bytes()[1]);
            }
        };
        // The same row in a book and in a menu bank, whose LCD B versions differ.
        put(0x40F290, 100);
        put(0x40F290 + 0x1660, 200);
        put(0x40F290 + 0xB80, 300);
        put(0xB4BF80, 100);
        put(0xB4BF80 + 0x800, 250);
        put(0xB4BF80 + 0x400, 300);
        // A palette in no bank, and one whose copies were not extracted.
        put(0x40FD90, 700);
        put(0x40F2D0, 800);
        // The table of the menu bank, as the game has it: LCD A, LCD B, TV.
        for (mode, bank) in [0xB4BD80u32, 0xB4C580, 0xB4C180].into_iter().enumerate() {
            for (i, byte) in (0x0800_0000 + bank).to_le_bytes().into_iter().enumerate() {
                memory.insert(0x397DD0 + 8 * mode as u32 + i as u32, byte);
            }
        }
        let read = |at: u32| memory.get(&at).copied();
        let [lcd_b, tv] = mode_rows(&read, 0x40F290).unwrap();
        assert_eq!(lcd_b.iter().map(|r| r[0]).collect::<Vec<_>>(), [201, 251]);
        assert_eq!(tv.iter().map(|r| r[0]).collect::<Vec<_>>(), [301]);
        let [lcd_b, tv] = mode_rows(&read, 0x40FD90).unwrap();
        assert_eq!((lcd_b[0][0], tv[0][0]), (701, 701));
        assert_eq!(mode_rows(&read, 0x40F2D0).unwrap(), [Vec::<Row>::new(), Vec::new()]);
    }
}
