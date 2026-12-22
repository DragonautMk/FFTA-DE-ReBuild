//! A starting folder for HD texture packs: every picture of the game by category, with the game
//! picture in each other set of colors that the screen can show it in, named as `hd/` expects.
//! See docs/asset_pack.md#hd-pictures.
use crate::asset_files;
use crate::asset_images;
use crate::assets::{write, Dataset};
use crate::hd_pack::NATIVE;
use gba_core::rom_data::map_motion_assets;
use gba_core::rom_data::map_picture_assets;
use gba_core::rom_data::palette_assets::nearest;
use gba_core::rom_data::portrait_assets::Image;
use gba_core::rom_data::world_map_picture_assets;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// The values of the Color Mode option. The export draws every picture with the first.
pub const MODES: [&str; 3] = ["lcd_a", "lcd_b", "tv"];
const INDEX_FILE: &str = "hd-template.json";
const README_FILE: &str = "README.md";
/// Unit palettes a sprite sheet can be shown with: the three sides and the statuses.
const UNIT_PALETTES: [&str; 7] =
    ["units/blue", "units/red", "units/green", "units/zombie", "units/poison", "units/berserk", "units/grey"];
/// The faces in the party list follow the side of the job.
const SIDE_PALETTES: [&str; 3] = ["units/blue", "units/red", "units/green"];

/// One other way the screen shows a picture.
pub struct Variant {
    pub name: String,
    pub image: Image,
}

/// What `variants` found for a picture: the others and the reason when there are none.
pub struct Found {
    pub variants: Vec<Variant>,
    pub how: &'static str,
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
/// Map pictures need the dataset; the others only `palettes`.
pub fn variants(dataset: Option<&Dataset>, palettes: &Palettes, name: &str, base: &Image) -> Result<Found, String> {
    let dataset = || dataset.ok_or_else(|| "map pictures need the dataset".to_string());
    let stem = name.rsplit('/').next().unwrap_or(name).trim_end_matches(".png");
    let mut candidates: Vec<(String, Image)> = Vec::new();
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
            if let Some(image) = dataset()?.map_pictures()?.export_in_mode(id, None, mode)? {
                candidates.push((format!("{stem}-{label}"), image));
            }
        }
    } else if let Some(place) = map_motion_assets::picture_place(name) {
        how = "Color Mode";
        for (mode, label) in MODES.iter().enumerate().skip(1) {
            if let Some(image) = dataset()?.map_pictures()?.export_in_mode(place.0, Some(place), mode)? {
                candidates.push((format!("{stem}-{label}"), image));
            }
        }
    } else if name.starts_with(world_map_picture_assets::FOLDER) {
        how = "Color Mode";
        for (mode, label) in MODES.iter().enumerate().skip(1) {
            if let Some(image) = dataset()?.world_pictures()?.export_in_mode(name, mode) {
                candidates.push((format!("{stem}-{label}"), image));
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
        // Interface sheets hold several palettes in blocks of 15 colors; only the first is known.
        let partial = base.colors.len() > palettes.units[own].get(MODES[0]).map_or(0, Vec::len) + 1;
        how = if partial {
            "Color Mode, first palette of the sheet only"
        } else if targets.len() > 1 {
            "unit palettes x Color Mode"
        } else {
            "Color Mode"
        };
        for target in targets {
            let short = target.rsplit('/').next().unwrap_or(target);
            for (mode, colors) in palettes.units.get(target).into_iter().flatten() {
                candidates.push((format!("{stem}-{short}-{mode}"), recolor(base, colors)));
            }
        }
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
    Ok(Found { variants, how })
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
        index.insert(name, json!({ "colors": found.how, "variants": names }));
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

- Letters and effects come only in the colors of the export, and interface sheets only with
  their first palette in the other Color Modes: the other palettes are not extracted yet.
- The darker faces of units not selected in the party list, palettes that the game changes
  while it runs (map animations, fades, flashes) and the colors of letters.
- Job labels, status signs and icons come in their own palette only; other sides were not seen.
"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let found = variants(None, &palettes, "graphics/interface/en/unit_menu.png", &wide).unwrap();
        assert_eq!(found.how, "Color Mode, first palette of the sheet only");
        assert_eq!(found.variants.len(), 2);

        let face = sheet(&palettes.portraits["0000"]["lcd_a"], 0);
        let found = variants(None, &palettes, "graphics/portraits/0005.png", &face).unwrap();
        assert_eq!(found.variants.len(), 5);
        assert!(names(&found).contains(&"0005-0001-lcd_a"));

        let other = sheet(&palette(500), 0);
        let found = variants(None, &palettes, "graphics/font/0000.png", &other).unwrap();
        assert!(found.variants.is_empty());
        assert_eq!(found.how, "none known");
        assert!(variants(None, &palettes, "graphics/maps/0000_back.png", &other).is_err());
    }
}
