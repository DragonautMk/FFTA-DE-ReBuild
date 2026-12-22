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
fn cells(picture: &Image) -> Vec<Colors> {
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
    let root = folder.join(FOLDER);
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

/// Read the HD pictures of these mod folders. A later folder wins for a tile that two of them draw.
/// Returns None when none has any, and the problems of the pictures that cannot be used.
pub fn load(folders: &[PathBuf], game: &dyn Fn(&str) -> Option<Vec<u8>>) -> (Option<HdPack>, Vec<String>) {
    let mut problems = Vec::new();
    let mut pairs = Vec::new();
    for folder in folders.iter().rev() {
        for name in pictures(folder) {
            match pair(folder, &name, game) {
                Ok(found) => pairs.push(found),
                Err(problem) => problems.push(format!("{}: {FOLDER}/{name}: {problem}", folder.display())),
            }
        }
    }
    let Some(scale) = pairs.iter().map(|pair| pair.scale).max() else { return (None, problems) };
    let side = TILE * scale;
    let per_row = ATLAS_WIDTH / side;
    let mut tiles = HdTiles::default();
    let mut atlas: Vec<[u8; 4]> = Vec::new();
    for pair in &pairs {
        let columns = pair.native.width / TILE;
        for (index, colors) in cells(&pair.native).iter().enumerate() {
            let Some(cell) = tiles.add(colors) else { continue };
            let (ax, ay) = (cell as usize % per_row * side, cell as usize / per_row * side);
            if atlas.len() < (ay + side) * ATLAS_WIDTH {
                atlas.resize((ay + side) * ATLAS_WIDTH, [0; 4]);
            }
            let (cx, cy) = (index % columns * TILE * pair.scale, index / columns * TILE * pair.scale);
            for y in 0..side {
                for x in 0..side {
                    // A picture with less detail than the others is enlarged.
                    let (sx, sy) = (cx + x * pair.scale / scale, cy + y * pair.scale / scale);
                    atlas[(ay + y) * ATLAS_WIDTH + ax + x] = pair.hd.pixels[sy * pair.hd.width + sx];
                }
            }
        }
    }
    if tiles.cells() == 0 {
        problems.push("The HD pictures have no tile that the game can show: each needs some 8x8 squares of more than one color".into());
        return (None, problems);
    }
    let height = atlas.len() / ATLAS_WIDTH;
    let pack = HdPack { tiles, scale, atlas, atlas_size: (ATLAS_WIDTH as u32, height as u32), pictures: pairs.len() };
    (Some(pack), problems)
}

/// `load` with the game pictures exported from this dataset.
pub fn load_with(dataset: Option<&Dataset>, folders: &[PathBuf]) -> (Option<HdPack>, Vec<String>) {
    let game = |name: &str| dataset.and_then(|dataset| asset_files::export_file(dataset, name).ok()).map(|(bytes, _)| bytes);
    load(folders, &game)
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
    fn a_picture_and_its_game_picture_make_cells() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(folder.path().join("hd/graphics/portraits")).unwrap();
        // The game picture: 16x8, two tiles; the left one of two colors, the right one empty.
        let native: Vec<[u8; 4]> = (0..16 * 8).map(|i| if i % 16 < 8 { if i % 2 == 0 { [255, 0, 0, 255] } else { [0, 0, 255, 255] } } else { [0; 4] }).collect();
        let hd: Vec<[u8; 4]> = (0..32 * 16).map(|i| [i as u8, 1, 2, 255]).collect();
        std::fs::write(folder.path().join("hd/graphics/portraits/0001.png"), png(32, 16, &hd)).unwrap();
        let game = |name: &str| (name == "graphics/portraits/0001.png").then(|| png(16, 8, &native));
        let (pack, problems) = load(&[folder.path().to_path_buf()], &game);
        assert!(problems.is_empty(), "{problems:?}");
        let pack = pack.unwrap();
        assert_eq!((pack.tiles.cells(), pack.scale, pack.pictures, pack.atlas_size), (1, 2, 1, (4096, 16)));
        // The cell keeps the left 16x16 of the HD picture.
        assert_eq!(pack.atlas[4096 + 5], hd[32 + 5]);
        // A wrong size is told.
        std::fs::write(folder.path().join("hd/other.png"), png(20, 16, &hd[..320])).unwrap();
        std::fs::write(folder.path().join("hd/other.native.png"), png(16, 8, &native)).unwrap();
        let (_, problems) = load(&[folder.path().to_path_buf()], &game);
        assert!(problems.len() == 1 && problems[0].contains("1 to 8 times"), "{problems:?}");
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
        let pack = HdPack { tiles: Default::default(), scale: 1, atlas, atlas_size: (ATLAS_WIDTH as u32, 8), pictures: 2 };
        let (white, black) = (1u32 << 31, 1u32 << 31 | 1 << gba_core::hd::CELL_SHIFT);
        // Half of the white picture over half of a game color that is white too.
        let effect = gba_core::hd::effect(gba_core::hd::EFFECT_BLEND, 8, 8, 0x7fff);
        let frame = [[9u8; 3]];
        // Without the lower picture the game color counts; with it, the black picture does.
        assert_eq!(compose_cpu(&pack, &frame, 1, 1, &[white], &[effect], &[]), vec![[255; 3]]);
        assert_eq!(compose_cpu(&pack, &frame, 1, 1, &[white], &[effect], &[black]), vec![[128; 3]]);
    }
}

/// Draw a frame with its HD pictures on the CPU, `scale` times larger: for headless runs and
/// for screens without the GPU presenter. `frame`, `values` and `effects` have `width` x `height`
/// pixels; `effects` may be empty.
/// `below` holds, where both layers of a blend have a picture, the value of the lower one.
pub fn compose_cpu(pack: &HdPack, frame: &[[u8; 3]], width: usize, height: usize, values: &[u32], effects: &[u32], below: &[u32]) -> Vec<[u8; 3]> {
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
                    }
                    out[(y * scale + sy) * width * scale + x * scale + sx] = color;
                }
            }
        }
    }
    out
}
