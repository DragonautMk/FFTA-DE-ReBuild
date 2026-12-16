//! Editable ground of the battle maps: the height and kind of each cell, and what stands in front of the
//! units. Format: docs/asset_pack.md.
use super::bg_descriptors::RECORD_BYTES;
use super::bg_packet_data::{Family, Writes};
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "ffta-maps-1";
/// Cells on each side of the grid; most maps use fewer.
pub const SIDE: usize = 16;
/// Highest original ground.
const MAX_HEIGHT: u8 = 31;
/// Table of the maps; its links count from here.
pub(super) const ROOT: u32 = 0x7662a8;
/// Places of the links in a descriptor.
const FRONT_LINK: u32 = 8;
const GROUND_LINK: u32 = 0x10;
/// Pixels of the pieces that the front layer is divided into, and how many there are.
const PIECE: (usize, usize) = (16, 8);
const PIECES: (usize, usize) = (32, 64);
/// A piece in front of every unit, and how the files call it.
const ALWAYS: (u16, &str) = (0x7fff, "always");
/// A piece behind every unit.
const NEVER: (u16, &str) = (0, "never");
/// Character of each kind of cell, and its flags in the game.
pub(super) const KINDS: [(char, u8); 7] = [('.', 0), ('#', 1), ('~', 2), ('%', 3), ('^', 4), ('o', 8), ('O', 9)];
/// No cell: no height and no flags.
const NOTHING: char = '-';

/// Height and flags of every cell, row by row.
type Grid = [[u8; 2]; SIDE * SIDE];

/// Rows have two-digit numbers, from 00 at the back.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Map {
    /// Label: the battles that take place here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battles: Option<String>,
    #[serde(default)]
    pub heights: BTreeMap<String, String>,
    #[serde(default)]
    pub ground: BTreeMap<String, String>,
    /// For the pieces of the front layer, by the pixel of their corner: the cell they belong to.
    #[serde(default)]
    pub front: BTreeMap<String, String>,
}
pub type MapEdits = BTreeMap<usize, Map>;

pub struct Maps {
    grids: Vec<Grid>,
    /// The map whose ground each one starts from.
    bases: Vec<Option<usize>>,
    /// The same for the pieces of the front layer.
    fronts: Vec<Front>,
    front_bases: Vec<Option<usize>>,
    battles: Vec<String>,
}

/// The owner of each piece, row by row: column in the low 5 bits, then height, then row. A second
/// half names the cell behind each piece; no code that reads it was found.
type Front = Vec<u16>;

/// Content of a family of `size` halfwords for each map, and the map each one starts from.
#[allow(clippy::type_complexity)]
fn load(family: &Family, size: usize) -> Result<(Vec<Vec<u16>>, Vec<Option<usize>>), String> {
    let content = |map| {
        let mut words = vec![0; size];
        for program in family.ordered_programs(map)? {
            let Writes::Halfwords(writes) = &program.writes else {
                return Err("unexpected map data".to_string());
            };
            for packet in &writes.packets {
                let at = usize::from(packet.byte_offset) / 2;
                words.get_mut(at..at + packet.values.len()).ok_or("map data outside its place")?.copy_from_slice(&packet.values);
            }
        }
        Ok(words)
    };
    let count = family.descriptor_programs.len();
    let parent = |map| family.program(map)?.parent_descriptor.map(usize::from);
    Ok(((0..count).map(content).collect::<Result<_, _>>()?, (0..count).map(parent).collect()))
}

impl Maps {
    /// `battles` has a label for each map.
    pub fn new(ground: &Family, front: &Family, battles: Vec<String>) -> Result<Self, String> {
        let (grids, bases) = load(ground, SIDE * SIDE)?;
        let (fronts, front_bases) = load(front, PIECES.0 * PIECES.1 * 2)?;
        let grid = |words: Vec<u16>| std::array::from_fn(|i| words[i].to_le_bytes());
        Ok(Self { grids: grids.into_iter().map(grid).collect(), bases, fronts, front_bases, battles })
    }

    pub fn export(&self) -> Result<BTreeMap<String, Map>, String> {
        let export = |(id, grid): (usize, &Grid)| {
            let mut map = Map { battles: self.battles.get(id).filter(|label| !label.is_empty()).cloned(), ..Default::default() };
            for (y, row) in grid.chunks_exact(SIDE).enumerate().filter(|(_, row)| row.iter().any(|cell| *cell != [0; 2])) {
                let heights: Vec<_> = row.iter().map(|cell| height(cell[0])).collect();
                let ground = row.iter().map(|cell| kind(*cell)).collect::<Option<String>>();
                map.heights.insert(format!("{y:02}"), heights.join(" "));
                map.ground.insert(format!("{y:02}"), ground.ok_or_else(|| format!("map {id:04}: unknown kind of cell"))?);
            }
            let owners = self.fronts[id][..PIECES.0 * PIECES.1].iter().enumerate().filter(|(_, owner)| **owner != NEVER.0);
            map.front = owners.map(|(piece, owner)| (piece_name(piece), owner_name(*owner))).collect();
            Ok((format!("{id:04}"), map))
        };
        self.grids.iter().enumerate().map(export).collect()
    }

    /// The ground with the edits.
    pub fn edit(&self, edits: &MapEdits) -> Result<Ground, Vec<String>> {
        let (mut grids, mut fronts, mut errors) = (self.grids.clone(), self.fronts.clone(), Vec::new());
        for (&id, map) in edits {
            let place = format!("data/maps.json map {id:04}");
            let Some(grid) = grids.get_mut(id) else {
                errors.push(format!("{place}: they go from 0000 to {:04}", self.grids.len() - 1));
                continue;
            };
            if map.battles.as_ref().is_some_and(|label| Some(label) != self.battles.get(id)) {
                errors.push(format!("{place}: battles is only a label; `map` in data/battles.json chooses the map"));
            }
            for (key, text) in &map.heights {
                let cells: Option<Vec<_>> = text.split_whitespace().map(read_height).collect();
                match (row(key), cells.filter(|cells| cells.len() == SIDE)) {
                    (Some(y), Some(cells)) => (0..SIDE).for_each(|x| grid[y * SIDE + x][0] = cells[x]),
                    (None, _) => errors.push(format!("{place} heights {key}: rows go from 00 to 15")),
                    _ => errors.push(format!("{place} heights {key}: give 16 numbers from 1 to {MAX_HEIGHT}, or - for no cell")),
                }
            }
            for (key, text) in &map.ground {
                let cells: Option<Vec<_>> = text.chars().map(read_kind).collect();
                match (row(key), cells.filter(|cells| cells.len() == SIDE)) {
                    (Some(y), Some(cells)) => (0..SIDE).for_each(|x| grid[y * SIDE + x][1] = cells[x]),
                    (None, _) => errors.push(format!("{place} ground {key}: rows go from 00 to 15")),
                    _ => {
                        let known: String = KINDS.iter().map(|(c, _)| *c).collect();
                        errors.push(format!("{place} ground {key}: give 16 characters out of {known}{NOTHING}"));
                    }
                }
            }
            let wrong = |y: &usize| {
                let key = format!("{y:02}");
                // The character for no cell has the same flags as the plain one, so compare the texts.
                let ground = map.ground.get(&key);
                (0..SIDE).any(|x| {
                    let cell = grid[y * SIDE + x];
                    let given = ground.and_then(|text| text.chars().nth(x));
                    (cell[0] == 0) != given.map_or(kind(cell) == Some(NOTHING), |c| c == NOTHING)
                })
            };
            for y in (0..SIDE).filter(wrong) {
                errors.push(format!("{place} row {y:02}: the same cells must be - in heights and in ground"));
            }
            for (key, text) in &map.front {
                let Some(piece) = read_piece(key) else {
                    errors.push(format!("{place} front {key}: give the corner of a 16x8 piece, like \"240,128\""));
                    continue;
                };
                match read_owner(text, grid) {
                    Some(owner) => fronts[id][piece] = owner,
                    None => errors.push(format!(
                        "{place} front {key}: give the cell of the object as \"column,row\" or \"column,row,height\", {:?} or {:?}",
                        ALWAYS.1, NEVER.1
                    )),
                }
            }
        }
        if errors.is_empty() { Ok(Ground { grids, fronts }) } else { Err(errors) }
    }

    /// Every changed map gets a ground of its own, and so for its front pieces.
    pub fn build(&self, edited: &Ground, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let mut segments = Vec::new();
        let error = |e| vec![format!("data/maps.json: {e}")];
        // An untouched map must not follow the one it starts from.
        let changed = |id, bases: &[Option<usize>], same: &dyn Fn(usize) -> bool| {
            std::iter::successors(Some(id), |map: &usize| bases[*map]).any(|map| !same(map))
        };
        let mut moved = BTreeMap::new();
        for (id, new) in edited.grids.iter().enumerate() {
            if changed(id, &self.bases, &|map| edited.grids[map] == self.grids[map]) {
                // Not compressed, on top of nothing; one run from cell 0, then the end.
                let mut bytes = vec![1, 0xff, 0xff, 0xff, 0, 0];
                bytes.extend((2 * new.len() as u16).to_le_bytes());
                bytes.extend(new.as_flattened());
                bytes.extend([0; 4]);
                relink(&mut segments, &mut moved, out, (id, GROUND_LINK), bytes).map_err(error)?;
            }
        }
        for (id, new) in edited.fronts.iter().enumerate() {
            if changed(id, &self.front_bases, &|map| edited.fronts[map] == self.fronts[map]) {
                // Type 0: the plain content.
                let bytes = [0; 4].into_iter().chain(new.iter().flat_map(|owner| owner.to_le_bytes())).collect();
                relink(&mut segments, &mut moved, out, (id, FRONT_LINK), bytes).map_err(error)?;
            }
        }
        Ok(segments)
    }
}

/// Point a link of a map to new data, which equal ones share.
pub(super) fn relink(
    segments: &mut Vec<Segment>,
    moved: &mut BTreeMap<Vec<u8>, u32>,
    out: &mut Extension,
    (map, field): (usize, u32),
    bytes: Vec<u8>,
) -> Result<(), String> {
    let at = match moved.get(&bytes) {
        Some(at) => *at,
        None => *moved.entry(bytes.clone()).or_insert(out.add(segments, bytes)?),
    };
    segments.push(Segment { offset: ROOT + (map * RECORD_BYTES) as u32 + field, bytes: (at - ROOT).to_le_bytes().to_vec() });
    Ok(())
}

/// The ground of every map after the edits.
#[derive(Default)]
pub struct Ground {
    grids: Vec<Grid>,
    fronts: Vec<Front>,
}
impl Ground {
    pub fn maps(&self) -> usize {
        self.grids.len()
    }
    /// Whether a unit can be put on a cell.
    pub fn holds(&self, map: usize, x: usize, y: usize) -> bool {
        let cell = self.grids.get(map).filter(|_| x < SIDE && y < SIDE).map(|grid| grid[y * SIDE + x]);
        cell.is_some_and(|[height, flags]| height != 0 && matches!(flags, 0 | 2))
    }
}

fn height(height: u8) -> String {
    match height {
        0 => format!("{NOTHING:>2}"),
        _ => format!("{height:2}"),
    }
}
fn read_height(text: &str) -> Option<u8> {
    match text.parse() {
        Ok(height) if (1..=MAX_HEIGHT).contains(&height) => Some(height),
        Err(_) if text.len() == 1 && text.starts_with(NOTHING) => Some(0),
        _ => None,
    }
}
fn kind(cell: [u8; 2]) -> Option<char> {
    match cell {
        [0, 0] => Some(NOTHING),
        [0, _] => None,
        [_, flags] => KINDS.iter().find(|(_, other)| *other == flags).map(|(c, _)| *c),
    }
}
fn read_kind(c: char) -> Option<u8> {
    match c {
        NOTHING => Some(0),
        _ => KINDS.iter().find(|(other, _)| *other == c).map(|(_, flags)| *flags),
    }
}
fn row(key: &str) -> Option<usize> {
    (0..SIDE).find(|y| format!("{y:02}") == key)
}

fn piece_name(piece: usize) -> String {
    format!("{},{}", piece % PIECES.0 * PIECE.0, piece / PIECES.0 * PIECE.1)
}
fn read_piece(key: &str) -> Option<usize> {
    let (x, y) = key.split_once(',')?;
    let piece = y.parse::<usize>().ok()? / PIECE.1 * PIECES.0 + x.parse::<usize>().ok()? / PIECE.0;
    (piece < PIECES.0 * PIECES.1 && piece_name(piece) == key).then_some(piece)
}
fn owner_name(owner: u16) -> String {
    match owner {
        _ if owner == ALWAYS.0 => ALWAYS.1.into(),
        _ => format!("{},{},{}", owner & 31, owner >> 10, owner >> 5 & 31),
    }
}
/// Without a height, the one of the ground.
fn read_owner(text: &str, grid: &Grid) -> Option<u16> {
    if let Some((owner, _)) = [ALWAYS, NEVER].into_iter().find(|(_, name)| *name == text) {
        return Some(owner);
    }
    let numbers: Vec<u16> = text.split(',').map(|number| number.parse().ok().filter(|n| *n < 32)).collect::<Option<_>>()?;
    let (x, y, height) = match numbers[..] {
        [x, y] => (x, y, grid.get(usize::from(y) * SIDE + usize::from(x)).filter(|cell| x < 16 && cell[0] != 0)?[0].into()),
        [x, y, height] => (x, y, height),
        _ => return None,
    };
    Some(x | height << 5 | y << 10).filter(|owner| *owner != NEVER.0)
}

/// Ground for other tests: every cell of every map is free but column 15.
#[cfg(test)]
pub(super) fn sample_ground(maps: usize) -> Ground {
    Ground { grids: vec![std::array::from_fn(|i| [u8::from(i % SIDE != 15), 0]); maps], fronts: vec![] }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two cells in the first row; map 1 starts from map 0.
    fn maps() -> Maps {
        let mut grid = [[0; 2]; 256];
        (grid[0], grid[1]) = ([7, 0], [12, 1]);
        let mut second = grid;
        second[2] = [3, 2];
        let mut front = vec![0; 4096];
        (front[33], front[34], front[2048]) = (2 | 7 << 5 | 1 << 10, 0x7fff, 5);
        Maps {
            grids: vec![grid, second, grid],
            bases: vec![None, Some(0), None],
            fronts: vec![front; 3],
            front_bases: vec![None, None, Some(0)],
            battles: vec!["0003".into()],
        }
    }
    fn edit(heights: &[(&str, &str)], ground: &[(&str, &str)]) -> Result<Ground, String> {
        let rows = |rows: &[(&str, &str)]| rows.iter().map(|(y, row)| (y.to_string(), row.to_string())).collect();
        let map = Map { heights: rows(heights), ground: rows(ground), ..Default::default() };
        maps().edit(&MapEdits::from([(0, map)])).map_err(|e| e.join("\n"))
    }

    #[test]
    fn originals_build_nothing() {
        let maps = maps();
        let export = maps.export().unwrap();
        assert_eq!(export["0000"].battles.as_deref(), Some("0003"));
        assert_eq!(export["0001"].heights, BTreeMap::from([("00".into(), format!(" 7 12  3{}", "  -".repeat(13)))]));
        assert_eq!(export["0001"].ground, BTreeMap::from([("00".into(), format!(".#~{}", "-".repeat(13)))]));
        let edits = export.into_values().enumerate().collect();
        let ground = maps.edit(&edits).unwrap();
        assert_eq!(maps.build(&ground, &mut Extension::default()), Ok(vec![]));
        assert!(ground.holds(1, 0, 0) && ground.holds(1, 2, 0));
        assert!(!ground.holds(1, 1, 0) && !ground.holds(1, 3, 0) && !ground.holds(3, 0, 0) && !ground.holds(1, 16, 0));
    }

    #[test]
    fn an_edited_map_leaves_the_others_alone() {
        let ground = edit(&[("00", "9 12 5 - - - - - - - - - - - - -")], &[]).unwrap();
        assert!(ground.holds(0, 2, 0));
        let segments = maps().build(&ground, &mut Extension::default()).unwrap();
        // The ground of map 0 and, as it was, the one of map 1.
        assert_eq!(segments.iter().map(|s| s.bytes.len()).collect::<Vec<_>>(), [524, 4, 524, 4]);
        assert_eq!(segments[0].bytes[..14], [1, 255, 255, 255, 0, 0, 0, 2, 9, 0, 12, 1, 5, 0]);
        assert_eq!(segments[2].bytes[8..14], [7, 0, 12, 1, 3, 2]);
        assert_eq!((segments[1].offset, segments[3].offset), (ROOT + 0x10, ROOT + 88 + 0x10));
        assert_eq!(u32::from_le_bytes(segments[3].bytes[..].try_into().unwrap()), segments[2].offset - ROOT);
    }

    #[test]
    fn front_pieces_belong_to_cells() {
        let edit = |pieces: &[(&str, &str)]| {
            let front = pieces.iter().map(|(piece, owner)| (piece.to_string(), owner.to_string())).collect();
            maps().edit(&MapEdits::from([(0, Map { front, ..Default::default() })])).map_err(|e| e.join("\n"))
        };
        let export = maps().export().unwrap();
        let expected = [("16,8", "2,1,7"), ("32,8", "always")].map(|(piece, owner)| (piece.to_string(), owner.to_string()));
        assert_eq!(export["0000"].front, BTreeMap::from(expected));
        let ground = edit(&[("16,8", "never"), ("496,504", "1,0"), ("0,0", "3,4,9")]).unwrap();
        let segments = maps().build(&ground, &mut Extension::default()).unwrap();
        // Map 2 starts from map 0.
        assert_eq!(segments.iter().map(|s| s.bytes.len()).collect::<Vec<_>>(), [8196, 4, 8196, 4]);
        assert_eq!((segments[1].offset, segments[3].offset), (ROOT + 8, ROOT + 2 * 88 + 8));
        let word = |segment: &Segment, piece: usize| u16::from_le_bytes([segment.bytes[4 + piece * 2], segment.bytes[5 + piece * 2]]);
        assert_eq!([0, 33, 34, 2047, 2048].map(|piece| word(&segments[0], piece)), [3 | 9 << 5 | 4 << 10, 0, 0x7fff, 1 | 12 << 5, 5]);
        assert_eq!([0, 33].map(|piece| word(&segments[2], piece)), [0, 2 | 7 << 5 | 1 << 10]);
        for (piece, owner, expected) in [
            ("8,8", "1,0", "give the corner of a 16x8 piece"),
            ("512,0", "1,0", "give the corner"),
            ("0,0", "5,0", "give the cell of the object"),
            ("0,0", "1,0,32", "give the cell"),
        ] {
            let error = edit(&[(piece, owner)]).err().unwrap();
            assert!(error.contains(expected), "{expected} not in {error}");
        }
    }

    #[test]
    fn mistakes_name_the_row() {
        let blank = "-".repeat(13);
        for (heights, ground, expected) in [
            (("16", ""), None, "rows go from 00 to 15"),
            (("00", "1 2"), None, "give 16 numbers from 1 to 31"),
            (("00", "32 12 - - - - - - - - - - - - - -"), None, "give 16 numbers"),
            (("00", "7 - - - - - - - - - - - - - - -"), None, "row 00: the same cells"),
            (("01", "7 - - - - - - - - - - - - - - -"), Some(("00", format!("..?{blank}"))), "16 characters out of .#~%^oO-"),
            (("01", "7 - - - - - - - - - - - - - - -"), Some(("00", format!("...{blank}"))), "row 00: the same cells"),
            (("00", "7 7 7 - - - - - - - - - - - - -"), Some(("00", format!(".--{blank}"))), "row 00: the same cells"),
        ] {
            let ground: Vec<_> = ground.iter().map(|(y, row)| (*y, row.as_str())).collect();
            let error = edit(&[heights], &ground).err().unwrap();
            assert!(error.contains(expected), "{expected} not in {error}");
        }
    }
}
