//! HD pictures of mods, read from their PNG files at start and drawn by the
//! presenter over the tiles that they show (`gba_core::hd`). They do not go
//! into the asset pack. Rules for authors: docs/asset_pack.md#hd-pictures.
use crate::{asset_files, asset_images};
use gba_core::rom_data::portrait_assets::Image;
use gba_core::hd::{Colors, HdTiles, CLEAR, TILE};
use gba_core::rom_data::palette_assets::nearest;
use crate::assets::Dataset;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Folder of a mod with its HD pictures.
pub const FOLDER: &str = "hd";
/// Ending of a picture that shows a game picture as the game draws it, beside its HD picture.
pub const NATIVE: &str = ".native.png";
/// The most pixels of the game that one HD pixel side can stand for.
pub const MOST_SCALE: usize = 8;
/// Width of the atlas in pixels; its height grows with the cells.
const ATLAS_WIDTH: usize = 4096;
const MOST_SIDE: u32 = 16384;

/// Pictures of tiles at `scale` times their size, in the order of their cells.
pub struct HdPack {
    pub tiles: HdTiles,
    pub scale: usize,
    /// RGBA, `ATLAS_WIDTH` wide, cells left to right then down.
    pub atlas: Vec<[u8; 4]>,
    pub atlas_size: (u32, u32),
    /// Pictures read and tiles that they gave, for the report.
    pub pictures: usize,
    /// Wide pictures: game pictures with more around them, for the parts of a wider screen
    /// where the game shows only its backdrop.
    pub wide: Vec<WideGroup>,
    /// For each cell, where it lies in a game picture with wide pictures: see `place_of`.
    pub places: Vec<u32>,
}

/// Folder of a mod with its wide pictures.
pub const WIDE_FOLDER: &str = "wide";
const WIDE_WORLD_LAND: &str = "graphics/world_map/land.png";
/// Most wide pictures drawn in one frame.
pub const MOST_WIDE: usize = 2;
/// A cell found in more than one place, which cannot tell where its picture is.
const AMBIGUOUS: u32 = u32::MAX;

/// The wide pictures of one game picture, one for each size of screen.
pub struct WideGroup {
    /// The game picture, as `graphics/world_map/0000.png`, and its size in pixels.
    pub name: String,
    pub native: (usize, usize),
    /// Groups with a higher order are drawn over the others.
    pub order: i32,
    pub variants: Vec<WideVariant>,
}

/// One wide picture: the game picture at `scale` times its size, `left` and `top` pixels of
/// the game from the picture's left and top edges, with more drawn around it.
pub struct WideVariant {
    pub file: String,
    pub scale: usize,
    pub left: i32,
    pub top: i32,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[u8; 4]>,
}

impl WideVariant {
    /// Its size in pixels of the game.
    pub fn game_size(&self) -> (i32, i32) {
        ((self.width / self.scale) as i32, (self.height / self.scale) as i32)
    }
}

/// A wide picture to draw on a frame: `origin` is where the frame shows the top left pixel of
/// its game picture, in pixels of the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub group: usize,
    pub variant: usize,
    pub origin: (i32, i32),
}

impl Placed {
    /// Where the frame shows the top left pixel of the wide picture.
    pub fn corner(&self, pack: &HdPack) -> (i32, i32) {
        let variant = &pack.wide[self.group].variants[self.variant];
        (self.origin.0 - variant.left, self.origin.1 - variant.top)
    }
}

fn place_of(group: usize, column: usize, row: usize) -> u32 {
    ((group as u32 + 1) << 20) | (column as u32) << 10 | row as u32
}

impl HdPack {
    /// The wide pictures to draw on a frame of `width` x `height` pixels with these presenter
    /// values (`gba_core::hd`): those whose game picture the frame shows, placed where the
    /// frame shows it, in the order to draw them. Each takes the smallest of its sizes that
    /// covers the frame, or else the largest.
    pub fn place(&self, values: &[u32], width: usize, height: usize) -> Vec<Placed> {
        if self.wide.is_empty() {
            return Vec::new();
        }
        let mut votes: std::collections::HashMap<(usize, i32, i32), u32> = Default::default();
        for y in (0..height).step_by(2) {
            for x in (0..width).step_by(2) {
                let value = values[y * width + x];
                // Mirrored cells cannot tell where they are.
                if value >> 31 == 0 || value >> gba_core::hd::MIRROR_SHIFT & 3 != 0 {
                    continue;
                }
                let cell = (value >> gba_core::hd::CELL_SHIFT) as usize & (gba_core::hd::MOST_CELLS - 1);
                let place = self.places.get(cell).copied().unwrap_or(0);
                if place == 0 || place == AMBIGUOUS {
                    continue;
                }
                let (group, column, row) = ((place >> 20) as usize - 1, (place >> 10 & 1023) as i32, (place & 1023) as i32);
                let (px, py) = (column * TILE as i32 + (value & 7) as i32, row * TILE as i32 + (value >> 3 & 7) as i32);
                *votes.entry((group, x as i32 - px, y as i32 - py)).or_default() += 1;
            }
        }
        let mut best: std::collections::HashMap<usize, ((i32, i32), u32)> = Default::default();
        for ((group, ox, oy), count) in votes {
            let entry = best.entry(group).or_insert(((ox, oy), 0));
            if count > entry.1 || (count == entry.1 && (ox, oy) < entry.0) {
                *entry = ((ox, oy), count);
            }
        }
        let mut out: Vec<Placed> = best
            .into_iter()
            .filter(|(_, (_, count))| *count >= 4)
            .map(|(group, (origin, _))| {
                // The frame shows the game picture's pixels from -origin to size - origin.
                let wide = &self.wide[group];
                let covers = |v: &WideVariant| {
                    let (w, h) = v.game_size();
                    v.left >= origin.0 && v.top >= origin.1
                        && w - v.left >= width as i32 - origin.0 && h - v.top >= height as i32 - origin.1
                };
                let area = |v: &WideVariant| v.width / v.scale * (v.height / v.scale);
                let variant = (0..wide.variants.len())
                    .filter(|&i| covers(&wide.variants[i]))
                    .min_by_key(|&i| area(&wide.variants[i]))
                    .or_else(|| (0..wide.variants.len()).max_by_key(|&i| area(&wide.variants[i])))
                    .unwrap_or(0);
                Placed { group, variant, origin }
            })
            .collect();
        out.sort_by_key(|placed| (self.wide[placed.group].order, placed.group));
        out.truncate(MOST_WIDE);
        out
    }
}

impl HdPack {
    pub fn cells_per_row(&self) -> usize {
        ATLAS_WIDTH / (TILE * self.scale)
    }
}

static CURRENT: Mutex<Option<Arc<HdPack>>> = Mutex::new(None);

/// The pack of the mods in use, if any has HD pictures.
pub fn current() -> Option<Arc<HdPack>> {
    CURRENT.lock().unwrap().clone()
}

pub fn set_current(pack: Option<Arc<HdPack>>) {
    *CURRENT.lock().unwrap() = pack;
}

/// An RGBA picture.
struct Rgba {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 4]>,
}

fn decode_rgba(bytes: &[u8]) -> Result<Rgba, String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| format!("not a readable PNG: {e}"))?;
    let (width, height) = (reader.info().width, reader.info().height);
    if width > MOST_SIDE || height > MOST_SIDE {
        return Err(format!("{width}x{height} pixels is too large"));
    }
    let mut samples = vec![0; reader.output_buffer_size().ok_or("the picture is too large")?];
    let frame = reader.next_frame(&mut samples).map_err(|e| e.to_string())?;
    let pixels = samples[..frame.buffer_size()]
        .chunks_exact(frame.color_type.samples())
        .map(|pixel| match *pixel {
            [grey] => Ok([grey, grey, grey, 255]),
            [grey, alpha] => Ok([grey, grey, grey, alpha]),
            [red, green, blue] => Ok([red, green, blue, 255]),
            [red, green, blue, alpha] => Ok([red, green, blue, alpha]),
            _ => Err("unsupported PNG color type".to_string()),
        })
        .collect::<Result<_, _>>()?;
    Ok(Rgba { width: width as usize, height: height as usize, pixels })
}

/// The colors of each 8x8 cell of a game picture, row by row of cells.
pub(crate) fn cells(picture: &Image) -> Vec<Colors> {
    let colors: Vec<u16> = picture.colors.iter().map(|&color| nearest(color)).collect();
    let mut out = Vec::new();
    for cy in 0..picture.height / TILE {
        for cx in 0..picture.width / TILE {
            out.push(std::array::from_fn(|i| {
                let (x, y) = (cx * TILE + i % TILE, cy * TILE + i / TILE);
                match picture.pixels[y * picture.width + x] {
                    0 => CLEAR,
                    index => colors.get(usize::from(index)).copied().unwrap_or(CLEAR),
                }
            }));
        }
    }
    out
}

/// One HD picture and the game picture it stands for.
struct Pair {
    native: Image,
    hd: Rgba,
    scale: usize,
}

fn pair(folder: &Path, name: &str, game: &dyn Fn(&str) -> Option<Vec<u8>>) -> Result<Pair, String> {
    let at = folder.join(FOLDER).join(name);
    let read = |path: &Path| std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
    let hd = decode_rgba(&read(&at)?)?;
    let beside = at.with_file_name(format!("{}{NATIVE}", name.rsplit('/').next().unwrap().trim_end_matches(".png")));
    let native = if beside.exists() {
        read(&beside)?
    } else {
        game(name).ok_or_else(|| format!("no {} beside it, and the game has no picture {name}", beside.file_name().unwrap().to_string_lossy()))?
    };
    let native = asset_images::decode(&native)?;
    let scale = hd.width / native.width.max(1);
    if scale == 0 || scale > MOST_SCALE || hd.width != native.width * scale || hd.height != native.height * scale {
        return Err(format!(
            "it is {}x{}; the game picture is {}x{}, so it must be 1 to {MOST_SCALE} times that, the same in both directions",
            hd.width, hd.height, native.width, native.height
        ));
    }
    Ok(Pair { native, hd, scale })
}

fn pictures(folder: &Path) -> Vec<String> {
    pictures_in(&folder.join(FOLDER))
}

/// The PNG files under `root`, as paths from it, without the game pictures beside them.
fn pictures_in(root: &Path) -> Vec<String> {
    let root = root.to_path_buf();
    let mut out = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(directory) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Some(name) = path.strip_prefix(&root).ok().and_then(Path::to_str) {
                let name = name.replace('\\', "/");
                if name.ends_with(".png") && !name.ends_with(NATIVE) {
                    out.push(name);
                }
            }
        }
    }
    out.sort();
    out
}

/// One wide picture file under `wide/`: the name of its game picture, that picture, the order
/// of its group, and the picture. Its JSON beside it gives `scale`, and `left`, `top` and
/// `order` when they are not 0.
fn wide_variant(folder: &Path, file: &str, game: &dyn Fn(&str) -> Option<Vec<u8>>) -> Result<(String, Image, i32, WideVariant), String> {
    let at = folder.join(WIDE_FOLDER).join(file);
    let read = |path: &Path| std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
    let settings = at.with_extension("json");
    let settings: serde_json::Value = serde_json::from_slice(&read(&settings)?)
        .map_err(|e| format!("{}: {e}", settings.display()))?;
    let number = |key: &str, default: i64| match settings.get(key) {
        None => Ok(default),
        Some(value) => value.as_i64().ok_or_else(|| format!("\"{key}\" in its JSON must be a whole number")),
    };
    let (scale, left, top, order) = (number("scale", 0)?, number("left", 0)?, number("top", 0)?, number("order", 0)?);
    if !(1..=MOST_SCALE as i64).contains(&scale) {
        return Err(format!("its JSON needs \"scale\", from 1 to {MOST_SCALE}: how many pixels of the picture stand for one of the game"));
    }
    if left < 0 || top < 0 || left > 4096 || top > 4096 {
        return Err("\"left\" and \"top\" in its JSON must be 0 or more pixels of the game".into());
    }
    let (directory, name) = file.rsplit_once('/').unwrap_or(("", file));
    let base = name.trim_end_matches(".png").split('.').next().unwrap_or_default();
    let group = if directory.is_empty() { format!("{base}.png") } else { format!("{directory}/{base}.png") };
    let beside = at.with_file_name(format!("{base}{NATIVE}"));
    let native = if group == WIDE_WORLD_LAND {
        game(&group).ok_or("Wide world maps need the extracted world map dataset")?
    } else if beside.exists() {
        read(&beside)?
    } else {
        game(&group).ok_or_else(|| format!("no {base}{NATIVE} beside it, and the game has no picture {group}"))?
    };
    let native = asset_images::decode(&native)?;
    let picture = decode_rgba(&read(&at)?)?;
    let (scale, left, top) = (scale as usize, left as usize, top as usize);
    if picture.width % scale != 0 || picture.height % scale != 0
        || (left + native.width) * scale > picture.width || (top + native.height) * scale > picture.height
    {
        return Err(format!(
            "it is {}x{}: at scale {scale} it must hold the {}x{} game picture {left} pixels from its left and {top} from its top, in whole pixels of the game",
            picture.width, picture.height, native.width, native.height
        ));
    }
    let variant = WideVariant {
        file: file.to_string(),
        scale,
        left: left as i32,
        top: top as i32,
        width: picture.width,
        height: picture.height,
        pixels: picture.pixels,
    };
    Ok((group, native, order as i32, variant))
}

/// Read the wide pictures of these mod folders, a later folder winning for a game picture
/// that two of them widen; with each group its game picture.
fn wide_groups(folders: &[PathBuf], game: &dyn Fn(&str) -> Option<Vec<u8>>, problems: &mut Vec<String>) -> Vec<(WideGroup, Image)> {
    let mut groups: Vec<(WideGroup, Image, usize)> = Vec::new();
    for (index, folder) in folders.iter().enumerate().rev() {
        for file in pictures_in(&folder.join(WIDE_FOLDER)) {
            match wide_variant(folder, &file, game) {
                Ok((name, native, order, variant)) => match groups.iter_mut().find(|(group, ..)| group.name == name) {
                    Some((group, _, from)) if *from == index => group.variants.push(variant),
                    Some(_) => {}
                    None => groups.push((
                        WideGroup { name, native: (native.width, native.height), order, variants: vec![variant] },
                        native,
                        index,
                    )),
                },
                Err(problem) => problems.push(format!("{}: {WIDE_FOLDER}/{file}: {problem}", folder.display())),
            }
        }
    }
    groups.sort_by(|a, b| a.0.name.cmp(&b.0.name));
    groups.into_iter().map(|(group, native, _)| (group, native)).collect()
}

/// The part of a wide picture that shows its game picture: its HD picture.
fn center(variant: &WideVariant, native: &Image) -> Rgba {
    let (width, height) = (native.width * variant.scale, native.height * variant.scale);
    let (x0, y0) = (variant.left as usize * variant.scale, variant.top as usize * variant.scale);
    let pixels = (0..width * height).map(|i| variant.pixels[(y0 + i / width) * variant.width + x0 + i % width]).collect();
    Rgba { width, height, pixels }
}

const PORTRAIT_ID_DIR: &str = "by-id/portraits/";
const SPRITE_ID_DIR: &str = "by-id/sprites/";

fn texture_id(name: &str, directory: &str, count: usize) -> Result<u8, String> {
    let stem = name.strip_prefix(directory).and_then(|name| name.strip_suffix(".png"));
    stem.and_then(|stem| {
        let id = stem.parse::<u8>().ok()?;
        (usize::from(id) < count && stem == format!("{id:04}")).then_some(id)
    }).ok_or_else(|| format!("Expected {directory}0000.png through {directory}{:04}.png", count - 1))
}

fn id_image(folder: &Path, name: &str, width: usize, height: usize) -> Result<(Rgba, usize), String> {
    let path = folder.join(FOLDER).join(name);
    let hd = decode_rgba(&std::fs::read(&path).map_err(|error| error.to_string())?)?;
    let scale = hd.width / width;
    if !(1..=MOST_SCALE).contains(&scale) || hd.width != width * scale || hd.height != height * scale {
        return Err(format!("Expected {width}x{height} scaled uniformly by an integer from 1 to {MOST_SCALE}"));
    }
    Ok((hd, scale))
}

type MapLayout = (usize, usize, Vec<Option<u16>>, gba_core::hd::MapGuard);

fn map_layer_id(name: &str) -> Option<gba_core::hd::MapLayer> {
    use gba_core::{hd::MapLayer, rom_data::map_picture_assets::layer_number};
    match name {
        "by-id/world_map/land.png" => Some(MapLayer::World(0)),
        "by-id/world_map/relief.png" => Some(MapLayer::World(1)),
        "by-id/world_map/bervenia_palace.png" => Some(MapLayer::WorldPatch(0)),
        "by-id/world_map/ambervale.png" => Some(MapLayer::WorldPatch(1)),
        _ => {
            let path = format!("graphics/{}", name.strip_prefix("by-id/")?);
            layer_number(&path).map(MapLayer::Battle).or_else(|| {
                let (layer, animation, picture) = gba_core::rom_data::map_motion_assets::hd_picture_place(&path)?;
                Some(MapLayer::Motion(layer, animation, picture))
            })
        }
    }
}

fn visible_map_squares(image: &Rgba, scale: usize, squares: &mut [Option<u16>]) {
    let side = TILE * scale;
    let columns = image.width / side;
    for (index, square) in squares.iter_mut().enumerate() {
        if square.is_none() {
            continue;
        }
        let x = index % columns * side;
        let y = index / columns * side;
        if !(y..y + side).any(|y| image.pixels[y * image.width + x..][..side].iter().any(|pixel| pixel[3] != 0)) {
            *square = None;
        }
    }
}

/// Read the HD pictures of these mod folders. A later folder wins for a tile that two of them draw.
/// Returns None when none has any, and the problems of the pictures that cannot be used.
fn load(
    folders: &[PathBuf],
    game: impl Fn(&str) -> Option<Vec<u8>>,
    sprite_layout: impl Fn(u8) -> Result<gba_core::rom_data::sprite_assets::SheetLayout, String>,
    map_layout: impl Fn(gba_core::hd::MapLayer) -> Result<MapLayout, String>,
) -> (Option<HdPack>, Vec<String>) {
    use gba_core::rom_data::{portrait_assets, sprite_assets};
    let mut problems = Vec::new();
    let mut pairs = Vec::new();
    let mut portraits = std::collections::BTreeMap::new();
    let mut sprites = std::collections::BTreeMap::new();
    let mut maps = std::collections::BTreeMap::new();
    for folder in folders.iter().rev() {
        for name in pictures(folder) {
            let result = if name.starts_with(PORTRAIT_ID_DIR) {
                texture_id(&name, PORTRAIT_ID_DIR, portrait_assets::COUNT).and_then(|id| {
                    let picture = id_image(folder, &name, portrait_assets::WIDTH, portrait_assets::HEIGHT)?;
                    portraits.entry(id).or_insert(picture);
                    Ok(())
                })
            } else if name.starts_with(SPRITE_ID_DIR) {
                texture_id(&name, SPRITE_ID_DIR, sprite_assets::COUNT).and_then(|id| {
                    if let std::collections::btree_map::Entry::Vacant(entry) = sprites.entry(id) {
                        let layout = sprite_layout(id)?;
                        let (image, scale) = id_image(folder, &name, layout.width, layout.height)?;
                        entry.insert((image, scale, layout));
                    }
                    Ok(())
                })
            } else if name.starts_with("by-id/maps/") || name.starts_with("by-id/world_map/") {
                let mut read_map = || -> Result<(), String> {
                    let id = map_layer_id(&name).ok_or("Expected an exported battle or world map layer filename")?;
                    if let std::collections::btree_map::Entry::Vacant(entry) = maps.entry(id) {
                        let (width, height, mut squares, guard) = map_layout(id)?;
                        let (image, scale) = id_image(folder, &name, width, height)?;
                        visible_map_squares(&image, scale, &mut squares);
                        if !squares.iter().any(Option::is_some) {
                            return Err("The replacement has no visible pixels in the selected map squares".into());
                        }
                        entry.insert((image, scale, squares, width / TILE, guard));
                    }
                    Ok(())
                };
                read_map()
            } else if name.starts_with("by-id/") {
                Err("Expected a by-id/ portraits, sprites, maps or world_map directory".into())
            } else {
                pair(folder, &name, &game).map(|pair| pairs.push(pair))
            };
            if let Err(problem) = result {
                problems.push(format!("{}: {FOLDER}/{name}: {problem}", folder.display()));
            }
        }
    }
    // The game pictures inside wide pictures are HD pictures too, after those of `hd/`.
    let wide = wide_groups(folders, &game, &mut problems);
    for (group, native) in &wide {
        if group.name == WIDE_WORLD_LAND {
            use gba_core::hd::MapLayer;
            let id = MapLayer::World(0);
            if let std::collections::btree_map::Entry::Vacant(entry) = maps.entry(id) {
                match map_layout(id) {
                    Ok((width, height, squares, guard)) if (width, height) == group.native => {
                        let variant = &group.variants[0];
                        entry.insert((center(variant, native), variant.scale, squares, width / TILE, guard));
                    }
                    Ok(_) => problems.push(format!("{WIDE_FOLDER}/{}: expected the exported land canvas", group.name)),
                    Err(error) => problems.push(format!("{WIDE_FOLDER}/{}: {error}", group.name)),
                }
            }
            continue;
        }
        let variant = &group.variants[0];
        pairs.push(Pair { native: native.clone(), hd: center(variant, native), scale: variant.scale });
    }
    let Some(scale) = pairs.iter().map(|pair| pair.scale)
        .chain(portraits.values().map(|(_, scale)| *scale))
        .chain(sprites.values().map(|(_, scale, _)| *scale))
        .chain(maps.values().map(|(_, scale, _, _, _)| *scale))
        .chain(wide.iter().flat_map(|(group, _)| group.variants.iter().map(|variant| variant.scale)))
        .max() else { return (None, problems) };
    let side = TILE * scale;
    let per_row = ATLAS_WIDTH / side;
    let mut tiles = HdTiles::default();
    let mut atlas: Vec<[u8; 4]> = Vec::new();
    let mut write_cell = |cell: u32, image: &Rgba, image_scale: usize, (x, y): (usize, usize)| {
        let (ax, ay) = (cell as usize % per_row * side, cell as usize / per_row * side);
        if atlas.len() < (ay + side) * ATLAS_WIDTH {
            atlas.resize((ay + side) * ATLAS_WIDTH, [0; 4]);
        }
        let (cx, cy) = (x * image_scale, y * image_scale);
        for y in 0..side {
            for x in 0..side {
                let (sx, sy) = (cx + x * image_scale / scale, cy + y * image_scale / scale);
                atlas[(ay + y) * ATLAS_WIDTH + ax + x] = image.pixels[sy * image.width + sx];
            }
        }
    };
    for pair in &pairs {
        for (index, colors) in cells(&pair.native).iter().enumerate() {
            if let Some(cell) = tiles.add(colors) {
                let columns = pair.native.width / TILE;
                write_cell(cell, &pair.hd, pair.scale, (index % columns * TILE, index / columns * TILE));
            }
        }
    }
    use gba_core::rom_data::portrait_assets::{HEIGHT, WIDTH};
    for (&id, (hd, image_scale)) in &portraits {
        if let Some(first) = tiles.add_portrait(id) {
            for index in 0..WIDTH * HEIGHT / (TILE * TILE) {
                write_cell(first + index as u32, hd, *image_scale, (index % (WIDTH / TILE) * TILE, index / (WIDTH / TILE) * TILE));
            }
        }
    }
    for (&id, (image, scale, layout)) in &sprites {
        for frame in &layout.frames {
            if let Some(first) = tiles.add_sprite_frame(frame.source, id, frame.tiles.len() as u32) {
                for (index, &coordinates) in frame.tiles.iter().enumerate() {
                    write_cell(first + index as u32, image, *scale, coordinates);
                }
            }
        }
    }
    let map_count = maps.len();
    let mut land = None;
    for (id, (image, scale, squares, columns, guard)) in maps {
        if let Some(first) = tiles.add_map_layer(id, columns, &squares, guard) {
            for (cell, (index, _)) in squares.iter().enumerate().filter(|(_, square)| square.is_some()).enumerate() {
                write_cell(first + cell as u32, &image, scale, (index % columns * TILE, index / columns * TILE));
            }
            if id == gba_core::hd::MapLayer::World(0) {
                land = Some((first as usize, columns, squares));
            }
        }
    }
    if tiles.cells() == 0 {
        problems.push("The HD pictures have no tile that the game can show: each needs some 8x8 squares of more than one color".into());
        return (None, problems);
    }
    let height = atlas.len() / ATLAS_WIDTH;
    // Where each cell lies in a game picture with wide pictures, when only one place has it.
    let mut places = vec![0u32; tiles.cells() as usize];
    for (index, (group, native)) in wide.iter().enumerate() {
        if group.name == WIDE_WORLD_LAND {
            if let Some((first, columns, ref squares)) = land {
                for (cell, (at, _)) in squares.iter().enumerate().filter(|(_, square)| square.is_some()).enumerate() {
                    places[first + cell] = place_of(index, at % columns, at / columns);
                }
            }
            continue;
        }
        let columns = native.width / TILE;
        for (at, colors) in cells(native).iter().enumerate() {
            let Some((cell, flip)) = tiles.cell_of(colors) else { continue };
            let place = &mut places[cell as usize];
            let here = place_of(index, at % columns, at / columns);
            *place = if flip != 0 || (*place != 0 && *place != here) { AMBIGUOUS } else { here };
        }
    }
    let wide = wide.into_iter().map(|(group, _)| group).collect();
    let pack = HdPack { tiles, scale, atlas, atlas_size: (ATLAS_WIDTH as u32, height as u32), pictures: pairs.len() + portraits.len() + sprites.len() + map_count, wide, places };
    (Some(pack), problems)
}

/// `load` with the game pictures exported from this dataset.
pub fn load_with(dataset: Option<&Dataset>, folders: &[PathBuf]) -> (Option<HdPack>, Vec<String>) {
    let game = |name: &str| dataset.and_then(|dataset| asset_files::export_file(dataset, name).ok()).map(|(bytes, _)| bytes);
    load(folders, game, |id| {
        dataset.ok_or("Sprite replacements by ID need the extracted sprite dataset")?
            .sprites()?.sheet_layout(usize::from(id))
            .ok_or_else(|| format!("Sprite {id:04} has no exported sheet; use its source sheet ID"))
    }, |layer| {
        use gba_core::{hd::{MapGuard, MapLayer}, rom_data::{map_picture_assets, world_map_picture_assets}};
        let dataset = dataset.ok_or("Map replacements by ID need the extracted map dataset")?;
        match layer {
            MapLayer::Battle(id) => {
                let size = map_picture_assets::SIZE;
                let maps = dataset.map_pictures()?;
                if id / 2 >= maps.count() {
                    return Err(format!("Map {:04} has no exported layer", id / 2));
                }
                Ok((size, size, maps.hd_layer(id)?, MapGuard::Static))
            }
            MapLayer::Motion(layer, animation, picture) => {
                let size = map_picture_assets::SIZE;
                let (squares, guard) = dataset.map_pictures()?.hd_motion((layer, animation, picture))?;
                Ok((size, size, squares, guard))
            }
            MapLayer::WorldPatch(id) => world_map_picture_assets::Pictures::hd_patch(id)
                .ok_or_else(|| "No such world map patch".into()),
            MapLayer::World(id) => {
                let (width, height) = world_map_picture_assets::HD_SIZE;
                let squares = dataset.world_pictures()?.hd_layer(id).ok_or("No such world map layer")?;
                Ok((width, height, squares, MapGuard::Static))
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: usize, height: usize, pixels: &[[u8; 4]]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&pixels.iter().flatten().copied().collect::<Vec<_>>()).unwrap();
        drop(writer);
        out
    }

    #[test]
    #[ignore = "requires the private EUR ROM and matching map dataset"]
    fn european_animated_maps_and_world_patches_use_their_own_ids() {
        use gba_core::{hd::{MapGuard, MapLayer}, rom_data::world_map_picture_assets::Pictures, Bus};
        let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
        let folder = tempfile::tempdir().unwrap();
        for (name, width, height) in [
            ("maps/0004_back_a2.png", 512, 512),
            ("world_map/bervenia_palace.png", 80, 24),
            ("world_map/ambervale.png", 32, 32),
        ] {
            let path = folder.path().join("hd/by-id").join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, png(width, height, &vec![[255; 4]; width * height])).unwrap();
        }
        let (pack, errors) = load_with(Some(&dataset), &[folder.path().to_path_buf()]);
        assert!(errors.is_empty(), "{errors:?}");
        let pack = pack.unwrap();
        assert_eq!(pack.pictures, 3);

        crate::configure_headless_widescreen();
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let mut machine = gba_core::Machine::new(rom);
        machine.bus.enable_hd(true);
        assert!(machine.bus.set_hd_map_layers(pack.tiles.map_layers()));

        let (squares, guard) = dataset.map_pictures().unwrap().hd_motion((9, 0, 2)).unwrap();
        let MapGuard::Motion { start, bytes } = guard else { unreachable!() };
        let (index, entry, pixel) = squares.iter().enumerate().find_map(|(i, entry)| {
            let entry = (*entry)?;
            let offset = (usize::from(entry & 1023) * 32).checked_sub(start)?;
            let tile = bytes.get(offset..offset + 32)?;
            let pixel = (0..64).find(|&at| tile[at / 2] >> (at % 2 * 4) & 15 != 0)?;
            Some((i, entry, pixel))
        }).unwrap();
        let bus = &mut machine.bus;
        bus.write16(0x0400_0000, 0x0100);
        bus.write16(0x0400_0008, 0x4c03);
        bus.write16(0x0200_7f10, 4);
        bus.write16(0x0600_6000, entry);
        bus.ffta_stage.bases[0] = Some(0x0200_b1a0);
        bus.ffta_stage.origins[0] = Some(((index % 64) as i32, (index / 64) as i32));
        bus.ffta_stage.valid[0] = true;
        bus.vram[start..start + bytes.len()].copy_from_slice(&bytes);
        let pixel_id = |bus: &mut gba_core::mem::MemMap, x, y| {
            gba_core::ppu::render_scanline(bus, y);
            pack.tiles.map_layer_id(bus.hd_sources[y * 240 + x])
        };
        let (x, y) = (pixel % 8, pixel / 8);
        assert_eq!(pixel_id(bus, x, y), Some(MapLayer::Motion(9, 0, 2)));
        bus.vram[start + bytes.len() - 1] ^= 0x80;
        assert_eq!(pixel_id(bus, x, y), None);

        bus.write16(0x0400_0000, 0x0300);
        bus.write16(0x0400_0008, 0xaa03);
        bus.write16(0x0400_000a, 0xac02);
        for patch in 0..2 {
            let (width, _, _, guard) = Pictures::hd_patch(patch).unwrap();
            let MapGuard::WorldPatch { x, y, entries } = guard else { unreachable!() };
            let entry = entries[0];
            let tile = usize::from(entry & 1023) * 32;
            bus.vram[tile..tile + 32].fill(0x11);
            let start = 0x0600_6000 + (y * 32 + x) as u32 * 2;
            bus.write16(start, entry);
            assert_eq!(pixel_id(bus, x * 8, y * 8), None);
            for (i, &entry) in entries.iter().enumerate() {
                let columns = width / 8;
                let at = (y + i / columns) * 32 + x + i % columns;
                bus.write16(0x0600_6000 + at as u32 * 2, entry);
            }
            assert_eq!(pixel_id(bus, x * 8, y * 8), Some(MapLayer::WorldPatch(patch)));
        }
    }

    #[test]
    #[ignore = "requires the private EUR ROM, dataset and world map snapshot"]
    fn european_wide_world_map_uses_land_ids_and_fills_the_frame_margins() {
        let dataset = std::env::var_os("FFTA_CHARACTER_DATASET").unwrap();
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("mod.toml"), r#"
id = "test-wide-world-map"
api = 3
name = "Wide world map test"
version = "1.0.0"
description = "Synthetic wide world map fixtures"
changes = ["hd_pictures"]
"#).unwrap();
        let wide = folder.path().join("wide/graphics/world_map");
        std::fs::create_dir_all(&wide).unwrap();
        let center_color = [234, 98, 40, 255];
        let variants = [
            ("16x9", 328, [17, 241, 99, 255]),
            ("21x9", 448, [71, 13, 213, 255]),
        ];
        let scale = 2;
        for (suffix, width, margin) in variants {
            let left = (width - 240) / 2;
            let mut pixels = vec![margin; width * 352 * scale * scale];
            for row in pixels.chunks_exact_mut(width * scale) {
                row[left * scale..(left + 240) * scale].fill(center_color);
            }
            std::fs::write(wide.join(format!("land.{suffix}.png")),
                png(width * scale, 352 * scale, &pixels)).unwrap();
            std::fs::write(wide.join(format!("land.{suffix}.json")),
                format!(r#"{{"scale":{scale},"left":{left}}}"#)).unwrap();
        }

        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let state = std::fs::read(std::env::var_os("FFTA_HD_WORLD_STATE").unwrap()).unwrap();
        let mut modified = gba_core::Machine::new(rom.clone());
        let report = crate::assets::attach(&mut modified, &[folder.path().to_path_buf()],
            Some(Path::new(&dataset)), false).unwrap();
        let pack = current().expect(&report);
        set_current(None);
        assert_eq!(pack.pictures, 1);
        assert_eq!(pack.scale, scale);

        let mut native_origin = None;
        gba_core::mem::set_extra_y(0);
        for (extra, (suffix, _, margin)) in [22, 66].into_iter().zip(variants) {
            gba_core::mem::set_extra(extra);
            let mut original = gba_core::Machine::new(rom.clone());
            for machine in [&mut original, &mut modified] {
                crate::save_state::load_bytes(machine, &state).unwrap();
                machine.bus.keys = 0x3ff;
                for _ in 0..3 {
                    machine.run_frame(1_000_000);
                    assert!(machine.bus.frame_ready);
                }
            }
            let (width, height) = (240 + 2 * extra, 160);
            let size = width * height;
            let bus = &modified.bus;
            assert_eq!(original.bus.wide_framebuffer[..size], bus.wide_framebuffer[..size]);
            let mut resolver = gba_core::hd::Resolver::default();
            let mut values = Vec::new();
            resolver.resolve(&pack.tiles, &bus.vram, &bus.palette, &bus.hd_sources[..size], &mut values);
            let placed = pack.place(&values, width, height);
            assert_eq!(placed.len(), 1);
            let placement = &placed[0];
            let origin = (placement.origin.0 - extra as i32, placement.origin.1);
            assert_eq!(origin, *native_origin.get_or_insert(origin));
            assert_eq!(pack.wide[placement.group].variants[placement.variant].file,
                format!("graphics/world_map/land.{suffix}.png"));
            let frame = vec![[0, 0, 0]; size];
            let pixels = compose_cpu(&pack, &frame, width, height, &values,
                &bus.hd_effects[..size], &[], &placed);
            for x in [0, width - 1] {
                assert!((0..height).any(|y| pixels[y * scale * width * scale + x * scale] == margin[..3]),
                    "{suffix}: no HD margin on column {x}");
            }
        }
        gba_core::mem::set_extra(0);
    }

    #[test]
    #[ignore = "requires the private EUR ROM, dataset and two verified map snapshots"]
    fn european_maps_use_descriptor_and_layer_ids() {
        use gba_core::hd::{MapLayer, Resolver};

        let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
        let low = tempfile::tempdir().unwrap();
        let high = tempfile::tempdir().unwrap();
        let folders = [low.path().to_path_buf(), high.path().to_path_buf()];
        let layer_colors = [
            (MapLayer::Battle(0), [255, 0, 0, 255]),
            (MapLayer::Battle(1), [0, 255, 0, 255]),
            (MapLayer::World(0), [0, 0, 255, 255]),
            (MapLayer::World(1), [255, 255, 0, 255]),
        ];
        let files = [
            (0, "maps/0000_front.png", 512, 512, [255, 255, 255, 255]),
            (1, "maps/0000_front.png", 512, 512, layer_colors[0].1),
            (0, "maps/0000_back.png", 512, 512, layer_colors[1].1),
            (0, "world_map/land.png", 240, 352, layer_colors[2].1),
            (0, "world_map/relief.png", 240, 352, layer_colors[3].1),
        ];
        for (folder, name, width, height, color) in files {
            let path = folders[folder].join("hd/by-id").join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, png(width, height, &vec![color; width * height])).unwrap();
        }
        let (pack, errors) = load_with(Some(&dataset), &folders);
        assert!(errors.is_empty(), "{errors:?}");
        let pack = pack.unwrap();
        assert_eq!(pack.pictures, 4);

        crate::configure_headless_widescreen();
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        for (variable, expected) in [
            ("FFTA_HD_BATTLE_STATE", &layer_colors[..2]),
            ("FFTA_HD_WORLD_STATE", &layer_colors[2..]),
        ] {
            let state = std::fs::read(std::env::var_os(variable).unwrap()).unwrap();
            let mut original = gba_core::Machine::new(rom.clone());
            let mut modified = gba_core::Machine::new(rom.clone());
            modified.bus.enable_hd(true);
            assert!(modified.bus.set_hd_map_layers(pack.tiles.map_layers()));
            for machine in [&mut original, &mut modified] {
                crate::save_state::load_bytes(machine, &state).unwrap();
                machine.bus.keys = 0x3ff;
                for _ in 0..3 {
                    machine.run_frame(1_000_000);
                    assert!(machine.bus.frame_ready);
                }
            }
            assert_eq!(original.bus.framebuffer, modified.bus.framebuffer);
            let size = 240 * 160;
            let sources = &modified.bus.hd_sources[..size];
            let below = &modified.bus.hd_below[..size];
            let mut resolver = Resolver::default();
            let mut values = Vec::new();
            let mut below_values = Vec::new();
            resolver.resolve(&pack.tiles, &modified.bus.vram, &modified.bus.palette, sources, &mut values);
            resolver.resolve(&pack.tiles, &modified.bus.vram, &modified.bus.palette, below, &mut below_values);
            let frame = vec![[0, 0, 0]; size];
            let mut seen = std::collections::BTreeMap::new();
            for (plane, cells) in [(sources, &values), (below, &below_values)] {
                let pixels = compose_cpu(&pack, &frame, 240, 160, cells, &[], &[], &[]);
                for (&source, pixel) in plane.iter().zip(pixels) {
                    if let Some(layer) = pack.tiles.map_layer_id(source) {
                        let (_, color) = expected.iter().find(|(id, _)| *id == layer).unwrap();
                        assert_eq!(pixel, color[..3]);
                        *seen.entry(layer).or_insert(0) += 1;
                    } else {
                        assert_eq!(pixel, [0; 3]);
                    }
                }
            }
            if variable == "FFTA_HD_WORLD_STATE" {
                let effects = &modified.bus.hd_effects[..size];
                let blended = compose_cpu(&pack, &frame, 240, 160, &values, effects, &below_values, &[]);
                let land_only = compose_cpu(&pack, &frame, 240, 160, &values, effects, &[], &[]);
                assert!(blended.iter().zip(land_only).zip(below).any(|((blended, land), &source)| {
                    pack.tiles.map_layer_id(source) == Some(MapLayer::World(1)) && *blended != land
                }));
            }
            println!("{variable}: matched map pixels by layer {seen:?}");
            for (layer, _) in expected {
                assert!(seen.get(layer).copied().unwrap_or(0) > 0, "missing layer {layer:?}");
            }
        }
    }

    #[test]
    #[ignore = "requires the private EUR ROM, dataset and snowball battle snapshot"]
    fn european_sprite_ids_follow_live_animation_uploads() {
        let dataset = Dataset::open(Path::new(&std::env::var_os("FFTA_CHARACTER_DATASET").unwrap())).unwrap();
        let lower = tempfile::tempdir().unwrap();
        let higher = tempfile::tempdir().unwrap();
        let folders = [lower.path().to_path_buf(), higher.path().to_path_buf()];
        let red = [255, 0, 0, 255];
        let green = [0, 255, 0, 255];
        let blue = [0, 0, 255, 255];
        for (folder, id, color) in [(0, 44, red), (1, 44, blue), (0, 48, green)] {
            let sheet = dataset.sprites().unwrap().sheet_layout(id).unwrap();
            let directory = folders[folder].join(FOLDER).join(SPRITE_ID_DIR);
            std::fs::create_dir_all(&directory).unwrap();
            let pixels = vec![color; sheet.width * sheet.height];
            std::fs::write(directory.join(format!("{id:04}.png")), png(sheet.width, sheet.height, &pixels)).unwrap();
        }
        let (pack, errors) = load_with(Some(&dataset), &folders);
        assert!(errors.is_empty(), "{errors:?}");
        let pack = pack.unwrap();
        assert_eq!(pack.pictures, 2);

        crate::configure_headless_widescreen();
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let state = std::fs::read(std::env::var_os("FFTA_HD_SPRITE_STATE").unwrap()).unwrap();
        let mut baseline = gba_core::Machine::new(rom.clone());
        let mut machine = gba_core::Machine::new(rom);
        machine.bus.enable_hd(true);
        assert!(machine.bus.set_hd_sprite_frames(pack.tiles.sprite_frames()));
        for machine in [&mut baseline, &mut machine] {
            crate::save_state::load_bytes(machine, &state).unwrap();
            machine.bus.keys = 0x3ff;
        }
        let mut values = Vec::new();
        let mut resolver = gba_core::hd::Resolver::default();
        let frame = vec![[0, 0, 0]; 240 * 160];
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..45 {
            baseline.run_frame(1_000_000);
            machine.run_frame(1_000_000);
            assert!(baseline.bus.frame_ready && machine.bus.frame_ready);
            assert_eq!(baseline.bus.framebuffer, machine.bus.framebuffer);
            let sources = &machine.bus.hd_sources[..frame.len()];
            resolver.resolve(&pack.tiles, &machine.bus.vram, &machine.bus.palette, sources, &mut values);
            let composed = compose_cpu(&pack, &frame, 240, 160, &values, &[], &[], &[]);
            for (&source, color) in sources.iter().zip(composed) {
                match pack.tiles.sprite_id(source) {
                    Some(44) => { assert_eq!(color, blue[..3]); seen.insert(44); }
                    Some(48) => { assert_eq!(color, green[..3]); seen.insert(48); }
                    other => { assert_eq!(other, None); assert_eq!(color, [0; 3]); }
                }
            }
        }
        assert_eq!(seen, [44, 48].into());
        println!("Original EUR DMA rendered both HD sprite IDs 0044 and 0048");
    }

    #[test]
    #[ignore = "requires the private EUR ROM and school dialogue snapshot"]
    fn european_portrait_by_id_uses_the_rendered_identity_and_mod_order() {
        let lower = tempfile::tempdir().unwrap();
        let higher = tempfile::tempdir().unwrap();
        let folders = [lower.path().to_path_buf(), higher.path().to_path_buf()];
        let colors = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]];
        for (folder, id, color) in [(0, 96, colors[0]), (0, 95, colors[1]), (1, 96, colors[2])] {
            let directory = folders[folder].join(FOLDER).join(PORTRAIT_ID_DIR);
            std::fs::create_dir_all(&directory).unwrap();
            let mut pixels = vec![color; 128 * 208];
            // Distinguish the two horizontal halves to check atlas coordinates.
            for row in pixels.chunks_exact_mut(128) {
                row[..64].fill([255; 4]);
            }
            std::fs::write(directory.join(format!("{id:04}.png")), png(128, 208, &pixels)).unwrap();
        }
        let (pack, errors) = load_with(None, &folders);
        assert!(errors.is_empty(), "{errors:?}");
        let pack = pack.unwrap();
        assert_eq!(pack.pictures, 2);
        assert_eq!(pack.scale, 2);
        crate::configure_headless_widescreen();
        let rom = std::fs::read(std::env::var_os("FFTA_STATE_TEST_ROM").unwrap()).unwrap();
        let state = std::fs::read(std::env::var_os("FFTA_HD_PORTRAIT_STATE").unwrap()).unwrap();
        let mut machine = gba_core::Machine::new(rom);
        machine.bus.enable_hd(true);
        assert!(machine.bus.set_hd_portraits(pack.tiles.portrait_ids()));
        crate::save_state::load_bytes(&mut machine, &state).unwrap();
        for frame in 0..322 {
            machine.bus.keys = if frame < 300 && frame % 50 < 3 { 0x3fe } else { 0x3ff };
            machine.run_frame(1_000_000);
            assert!(machine.bus.frame_ready);
        }

        let mut values = Vec::new();
        let sources = &machine.bus.hd_sources[..240 * 160];
        let found = gba_core::hd::Resolver::default().resolve(
            &pack.tiles, &machine.bus.vram, &machine.bus.palette, sources, &mut values,
        );
        assert!(found.replaced > 100, "expected the school dialogue portrait to be visible");
        assert!(sources.iter().filter_map(|&source| gba_core::hd::portrait_id(source)).all(|id| id == 96));
        assert!(values.iter().zip(sources).all(|(&value, &source)| value == 0 || gba_core::hd::portrait_id(source) == Some(96)));
        let frame = vec![[0, 0, 0]; 240 * 160];
        let composed = compose_cpu(&pack, &frame, 240, 160, &values, &[], &[], &[]);
        assert!(composed.contains(&[0, 0, 255]));
        assert!(composed.contains(&[255, 255, 255]));
        assert!(!composed.contains(&[255, 0, 0]));
        assert!(!composed.contains(&[0, 255, 0]));
        println!("EUR portrait 0096 replaced {} pixels", found.replaced);
    }

    #[test]
    fn a_picture_and_its_game_picture_make_cells() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(folder.path().join("hd/graphics/portraits")).unwrap();
        // The game picture: 16x8, two tiles; the left one of two colors, the right one empty.
        let native: Vec<[u8; 4]> = (0..16 * 8).map(|i| if i % 16 < 8 { if i % 2 == 0 { [255, 0, 0, 255] } else { [0, 0, 255, 255] } } else { [0; 4] }).collect();
        let hd: Vec<[u8; 4]> = (0..32 * 16).map(|i| [i as u8, 1, 2, 255]).collect();
        std::fs::write(folder.path().join("hd/graphics/portraits/0001.png"), png(32, 16, &hd)).unwrap();
        let game = |name: &str| (name == "graphics/portraits/0001.png").then(|| png(16, 8, &native));
        let (pack, problems) = load(&[folder.path().to_path_buf()], &game, |_| unreachable!(), |_| unreachable!());
        assert!(problems.is_empty(), "{problems:?}");
        let pack = pack.unwrap();
        assert_eq!((pack.tiles.cells(), pack.scale, pack.pictures, pack.atlas_size), (1, 2, 1, (4096, 16)));
        // The cell keeps the left 16x16 of the HD picture.
        assert_eq!(pack.atlas[4096 + 5], hd[32 + 5]);
        // A wrong size is told.
        std::fs::write(folder.path().join("hd/other.png"), png(20, 16, &hd[..320])).unwrap();
        std::fs::write(folder.path().join("hd/other.native.png"), png(16, 8, &native)).unwrap();
        let (_, problems) = load(&[folder.path().to_path_buf()], &game, |_| unreachable!(), |_| unreachable!());
        assert!(problems.len() == 1 && problems[0].contains("1 to 8 times"), "{problems:?}");
    }

    #[test]
    fn a_wide_picture_finds_its_place_and_fills_the_backdrop() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(folder.path().join("wide/graphics/maps")).unwrap();
        // The game picture: 16x8, two tiles of two colors each, different from each other.
        let native: Vec<[u8; 4]> = (0..16 * 8)
            .map(|i| match (i % 16 < 8, i % 2 == 0) {
                (true, true) => [255, 0, 0, 255],
                (true, false) => [0, 0, 255, 255],
                (false, true) => [0, 255, 0, 255],
                (false, false) => [255, 255, 0, 255],
            })
            .collect();
        // The wide picture at scale 1: grey, with the game picture 8 pixels from its left.
        let mut wide = vec![[50u8, 60, 70, 255]; 32 * 8];
        for y in 0..8 {
            for x in 0..16 {
                wide[y * 32 + 8 + x] = native[y * 16 + x];
            }
        }
        std::fs::write(folder.path().join("wide/graphics/maps/0001.16x9.png"), png(32, 8, &wide)).unwrap();
        std::fs::write(folder.path().join("wide/graphics/maps/0001.16x9.json"), r#"{"scale": 1, "left": 8}"#).unwrap();
        let game = |name: &str| (name == "graphics/maps/0001.png").then(|| png(16, 8, &native));
        let (pack, problems) = load(&[folder.path().to_path_buf()], &game, |_| unreachable!(), |_| unreachable!());
        assert!(problems.is_empty(), "{problems:?}");
        let pack = pack.unwrap();
        assert_eq!((pack.wide.len(), pack.wide[0].name.as_str(), pack.tiles.cells()), (1, "graphics/maps/0001.png", 2));
        // A 24x8 frame showing the game picture from its column 4: the left 12 pixels show the backdrop.
        let (width, height) = (24, 8);
        let mut values = vec![0u32; width * height];
        let mut effects = vec![gba_core::hd::BACKDROP; width * height];
        for y in 0..height {
            for x in 12..width {
                let column = x - 12 + 4;
                let cell = column / 8;
                values[y * width + x] = 1 << 31 | (cell as u32) << gba_core::hd::CELL_SHIFT | (y as u32) << 3 | (column % 8) as u32;
                effects[y * width + x] = 0;
            }
        }
        let placed = pack.place(&values, width, height);
        assert_eq!(placed, vec![Placed { group: 0, variant: 0, origin: (8, 0) }]);
        let frame = vec![[1u8, 2, 3]; width * height];
        let out = compose_cpu(&pack, &frame, width, height, &values, &effects, &[], &placed);
        // Frame column 0 is wide column 0 - 8 + 8 = 0: grey. Column 7 is wide column 7: grey too;
        // column 8 is the game picture's first column inside the wide one, here still backdrop.
        assert_eq!(out[0], [50, 60, 70]);
        assert_eq!(&out[8], &wide[8][..3]);
        assert_eq!(out[12], [native[4][0], native[4][1], native[4][2]]);
        // Without the backdrop flag nothing is drawn there.
        effects.fill(0);
        let out = compose_cpu(&pack, &frame, width, height, &vec![0; width * height], &effects, &[], &placed);
        assert_eq!(out[0], [1, 2, 3]);
    }

    #[test]
    fn a_blend_of_two_pictures_mixes_both() {
        // Two cells at scale 1: white, and black.
        let mut atlas = vec![[0u8; 4]; ATLAS_WIDTH * 8];
        for y in 0..8 {
            for x in 0..8 {
                atlas[y * ATLAS_WIDTH + x] = [255, 255, 255, 255];
                atlas[y * ATLAS_WIDTH + 8 + x] = [0, 0, 0, 255];
            }
        }
        let pack = HdPack { tiles: Default::default(), scale: 1, atlas, atlas_size: (ATLAS_WIDTH as u32, 8), pictures: 2, wide: Vec::new(), places: Vec::new() };
        let (white, black) = (1u32 << 31, 1u32 << 31 | 1 << gba_core::hd::CELL_SHIFT);
        // Half of the white picture over half of a game color that is white too.
        let effect = gba_core::hd::effect(gba_core::hd::EFFECT_BLEND, 8, 8, 0x7fff);
        let frame = [[9u8; 3]];
        // Without the lower picture the game color counts; with it, the black picture does.
        assert_eq!(compose_cpu(&pack, &frame, 1, 1, &[white], &[effect], &[], &[]), vec![[255; 3]]);
        assert_eq!(compose_cpu(&pack, &frame, 1, 1, &[white], &[effect], &[black], &[]), vec![[128; 3]]);
    }

    #[test]
    fn software_ui_draws_hd_and_blends_hd_world() {
        let mut atlas = vec![[0u8; 4]; ATLAS_WIDTH * 8];
        for y in 0..8 {
            for x in 0..8 {
                atlas[y * ATLAS_WIDTH + x] = [255, 0, 0, 255];
                atlas[y * ATLAS_WIDTH + 8 + x] = [0, 0, 255, 255];
            }
        }
        let pack = HdPack { tiles: Default::default(), scale: 1, atlas, atlas_size: (ATLAS_WIDTH as u32, 8), pictures: 2, wide: Vec::new(), places: Vec::new() };
        let (red, blue) = (1u32 << 31, 1u32 << 31 | 1 << gba_core::hd::CELL_SHIFT);
        let mut pixels = vec![[0, 0, 0, 16]; 480 * 160];
        pixels[0] = [0, 0, 16, 0];
        let lut = vec![[0, 0, 0, 255]; 32768];
        let world = [0u16];
        let frame = screen::ui_layer::Frame { grid: None, pixels_revision: None, pixels: &pixels, raw_world: &world, world_dims: (1, 1), lut: &lut,
            layout: screen::ui_layer::Layout { rect: [0., 0., 480., 160.], clip: [0., 0., 480., 160.] }, world_view: [0., 0., 1., 1.] };
        let pairs = [red, 0];
        let no_world = || CpuWorld { values: &[], effects: &[], below: &[] };
        assert_eq!(sample_ui_cpu(&pack, &frame, &pairs, no_world(), 0.5, 0.5), Some([255, 0, 0, 255]));
        assert_eq!(sample_ui_cpu(&pack, &frame, &pairs, no_world(), 1.5, 0.5), None);
        let mut blended_pixels = pixels.clone();
        blended_pixels[0] = [0, 0, 8, 8];
        let frame = screen::ui_layer::Frame { pixels: &blended_pixels, ..frame };
        let hd_world = CpuWorld { values: &[blue], effects: &[], below: &[] };
        assert_eq!(sample_ui_cpu(&pack, &frame, &pairs, hd_world, 0.5, 0.5), Some([128, 0, 128, 255]));
        let hd_world = CpuWorld { values: &[blue], effects: &[], below: &[] };
        assert_eq!(sample_ui_cpu(&pack, &frame, &[], hd_world, 0.5, 0.5), Some([0, 0, 128, 255]));
    }
}

/// Draw a frame with its HD pictures on the CPU, `scale` times larger: for headless runs and
/// for screens without the GPU presenter. `frame`, `values` and `effects` have `width` x `height`
/// pixels; `effects` may be empty.
/// `below` holds, where both layers of a blend have a picture, the value of the lower one.
/// `wide` are the wide pictures to draw where the frame shows its backdrop (`HdPack::place`).
#[allow(clippy::too_many_arguments)]
pub fn compose_cpu(pack: &HdPack, frame: &[[u8; 3]], width: usize, height: usize, values: &[u32], effects: &[u32], below: &[u32], wide: &[Placed]) -> Vec<[u8; 3]> {
    let scale = pack.scale;
    let (side, per_row) = (TILE * scale, pack.cells_per_row());
    // The texel of the picture at (sx, sy) inside the game pixel of `value`.
    let texel = |value: u32, sx: usize, sy: usize| {
        let cell = (value >> gba_core::hd::CELL_SHIFT) as usize & (gba_core::hd::MOST_CELLS - 1);
        let (u, v) = ((value & 7) as usize, (value >> 3 & 7) as usize);
        // A mirrored cell mirrors the detail inside each texel too.
        let mirror = value >> gba_core::hd::MIRROR_SHIFT & 3;
        let dx = if mirror & 1 != 0 { scale - 1 - sx } else { sx };
        let dy = if mirror & 2 != 0 { scale - 1 - sy } else { sy };
        let ax = cell % per_row * side + u * scale + dx;
        let ay = cell / per_row * side + v * scale + dy;
        pack.atlas[ay * ATLAS_WIDTH + ax]
    };
    let unit = |c: u8| c as f32 / 255.0;
    let mut out = vec![[0; 3]; width * scale * height * scale];
    for y in 0..height {
        for x in 0..width {
            let (native, value) = (frame[y * width + x], values[y * width + x]);
            let effect = effects.get(y * width + x).copied().unwrap_or(0);
            let lower = below.get(y * width + x).copied().unwrap_or(0);
            for sy in 0..scale {
                for sx in 0..scale {
                    let mut color = native;
                    if value != 0 {
                        let [r, g, b, a] = texel(value, sx, sy);
                        // The other layer of a blend: its picture over its game color.
                        let mut other = gba_core::hd::effect_color(effect);
                        if lower != 0 {
                            let [lr, lg, lb, la] = texel(lower, sx, sy).map(unit);
                            let hd = [lr, lg, lb];
                            other = std::array::from_fn(|i| hd[i] * la + other[i] * (1.0 - la));
                        }
                        // The blend or fade of the game, on the picture.
                        let [r, g, b] = gba_core::hd::apply_effect_over(effect, [r, g, b].map(unit), other)
                            .map(|c| (c * 255.0).round().clamp(0.0, 255.0) as u8);
                        let mix = |hd: u8, under: u8| ((hd as u32 * a as u32 + under as u32 * (255 - a as u32)) / 255) as u8;
                        color = [mix(r, native[0]), mix(g, native[1]), mix(b, native[2])];
                    } else if effect & gba_core::hd::BACKDROP != 0 {
                        // Wide pictures over the backdrop, with the backdrop's fade.
                        for placed in wide {
                            let variant = &pack.wide[placed.group].variants[placed.variant];
                            let corner = placed.corner(pack);
                            let wx = (x as i32 - corner.0) * variant.scale as i32 + (sx * variant.scale / scale) as i32;
                            let wy = (y as i32 - corner.1) * variant.scale as i32 + (sy * variant.scale / scale) as i32;
                            if wx < 0 || wy < 0 || wx as usize >= variant.width || wy as usize >= variant.height {
                                continue;
                            }
                            let [r, g, b, a] = variant.pixels[wy as usize * variant.width + wx as usize];
                            let [r, g, b] = gba_core::hd::apply_effect(effect, [r, g, b].map(unit))
                                .map(|c| (c * 255.0).round().clamp(0.0, 255.0) as u8);
                            let mix = |hd: u8, under: u8| ((hd as u32 * a as u32 + under as u32 * (255 - a as u32)) / 255) as u8;
                            color = [mix(r, color[0]), mix(g, color[1]), mix(b, color[2])];
                        }
                    }
                    out[(y * scale + sy) * width * scale + x * scale + sx] = color;
                }
            }
        }
    }
    out
}

/// HD values of the world sampled below a relocated software UI layer.
pub struct CpuWorld<'a> {
    pub values: &'a [u32],
    pub effects: &'a [u32],
    pub below: &'a [u32],
}

fn cpu_texel(pack: &HdPack, value: u32, inside: [f32; 2]) -> [f32; 4] {
    let scale = pack.scale;
    let cell = (value >> gba_core::hd::CELL_SHIFT) as usize & (gba_core::hd::MOST_CELLS - 1);
    let mut x = ((inside[0].fract().max(0.)) * scale as f32) as usize;
    let mut y = ((inside[1].fract().max(0.)) * scale as f32) as usize;
    x = x.min(scale - 1);
    y = y.min(scale - 1);
    let mirror = value >> gba_core::hd::MIRROR_SHIFT & 3;
    if mirror & 1 != 0 { x = scale - 1 - x; }
    if mirror & 2 != 0 { y = scale - 1 - y; }
    let side = TILE * scale;
    let ax = cell % pack.cells_per_row() * side + (value as usize & 7) * scale + x;
    let ay = cell / pack.cells_per_row() * side + ((value >> 3) as usize & 7) * scale + y;
    pack.atlas[ay * ATLAS_WIDTH + ax].map(|v| v as f32 / 255.)
}

/// Sample a relocated UI pixel with the same HD alpha and blend rules as the
/// GPU UI shader. The underlying Frame still supplies native colors and LUT.
pub fn sample_ui_cpu(pack: &HdPack, frame: &screen::ui_layer::Frame<'_>, pairs: &[u32], world: CpuWorld<'_>, x: f32, y: f32) -> Option<[u8; 4]> {
    let base = frame.sample(x, y)?;
    let index = frame.layout.source(x, y)?;
    let data = *frame.pixels.get(index)?;
    let clip = frame.layout.clip;
    let wp = [frame.world_view[0] + (x - clip[0]) / clip[2] * frame.world_view[2],
              frame.world_view[1] + (y - clip[1]) / clip[3] * frame.world_view[3]];
    let wx = wp[0].floor().clamp(0., frame.world_dims.0 as f32 - 1.) as usize;
    let wy = wp[1].floor().clamp(0., frame.world_dims.1 as f32 - 1.) as usize;
    let wi = wy * frame.world_dims.0 as usize + wx;
    let raw = *frame.raw_world.get(wi)?;
    let rgb555 = |c: u16| [(c & 31) as f32 / 31., ((c >> 5) & 31) as f32 / 31., ((c >> 10) & 31) as f32 / 31.];
    let game_world = rgb555(raw);
    let mut world_rgb = game_world;
    let value = world.values.get(wi).copied().unwrap_or(0);
    if value >> 31 != 0 {
        let effect = world.effects.get(wi).copied().unwrap_or(0);
        let hd = cpu_texel(pack, value, wp);
        let mut other = gba_core::hd::effect_color(effect);
        let lower = world.below.get(wi).copied().unwrap_or(0);
        if lower >> 31 != 0 {
            let lower = cpu_texel(pack, lower, wp);
            for i in 0..3 { other[i] = other[i] * (1. - lower[3]) + lower[i] * lower[3]; }
        }
        let color = gba_core::hd::apply_effect_over(effect, [hd[0], hd[1], hd[2]], other);
        for i in 0..3 { world_rgb[i] = game_world[i] * (1. - hd[3]) + color[i] * hd[3]; }
    }
    let mut color = [base[0] as f32 / 255., base[1] as f32 / 255., base[2] as f32 / 255.];
    let value = pairs.get(index * 2).copied().unwrap_or(0);
    if value >> 31 != 0 {
        let effect = pairs.get(index * 2 + 1).copied().unwrap_or(0);
        let rect = frame.layout.rect;
        let at = [(x - rect[0]) * 480. / rect[2], (y - rect[1]) * 160. / rect[3]];
        let hd = cpu_texel(pack, value, at);
        let mut picture = gba_core::hd::apply_effect_over(effect, [hd[0], hd[1], hd[2]], gba_core::hd::effect_color(effect));
        if data[2] != 16 || data[3] != 0 {
            for i in 0..3 { picture[i] = (picture[i] * data[2] as f32 / 16. + world_rgb[i] * data[3] as f32 / 16.).min(1.); }
        }
        for i in 0..3 { color[i] = color[i] * (1. - hd[3]) + picture[i] * hd[3]; }
    } else if data[2] != 16 || data[3] != 0 {
        for i in 0..3 { color[i] = (color[i] + (world_rgb[i] - game_world[i]) * data[3] as f32 / 16.).clamp(0., 1.); }
    }
    Some([(color[0] * 255.).round() as u8, (color[1] * 255.).round() as u8, (color[2] * 255.).round() as u8, base[3]])
}
