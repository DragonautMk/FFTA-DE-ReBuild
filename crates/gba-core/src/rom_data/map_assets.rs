//! Editable ground of the battle maps: the height and kind of each cell. Format: docs/asset_pack.md.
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
const ROOT: u32 = 0x7662a8;
/// Place of the link to the ground in a descriptor.
const GROUND_LINK: u32 = 0x10;
/// Character of each kind of cell, and its flags in the game.
const KINDS: [(char, u8); 7] = [('.', 0), ('#', 1), ('~', 2), ('%', 3), ('^', 4), ('o', 8), ('O', 9)];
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
}
pub type MapEdits = BTreeMap<usize, Map>;

pub struct Maps {
    grids: Vec<Grid>,
    /// The map whose ground each one starts from.
    bases: Vec<Option<usize>>,
    battles: Vec<String>,
}

impl Maps {
    /// `battles` has a label for each map.
    pub fn new(ground: &Family, battles: Vec<String>) -> Result<Self, String> {
        let grid = |map| {
            let mut bytes = [0; SIDE * SIDE * 2];
            for program in ground.ordered_programs(map)? {
                let Writes::Halfwords(writes) = &program.writes else {
                    return Err("unexpected ground data".to_string());
                };
                for packet in &writes.packets {
                    let at = usize::from(packet.byte_offset);
                    let values: Vec<u8> = packet.values.iter().flat_map(|value| value.to_le_bytes()).collect();
                    bytes.get_mut(at..at + values.len()).ok_or("ground outside the grid")?.copy_from_slice(&values);
                }
            }
            Ok(std::array::from_fn(|i| [bytes[i * 2], bytes[i * 2 + 1]]))
        };
        let count = ground.descriptor_programs.len();
        let grids = (0..count).map(grid).collect::<Result<_, _>>()?;
        let bases = (0..count).map(|map| ground.program(map)?.parent_descriptor.map(usize::from)).collect();
        Ok(Self { grids, bases, battles })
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
            Ok((format!("{id:04}"), map))
        };
        self.grids.iter().enumerate().map(export).collect()
    }

    /// The ground with the edits.
    pub fn edit(&self, edits: &MapEdits) -> Result<Ground, Vec<String>> {
        let (mut grids, mut errors) = (self.grids.clone(), Vec::new());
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
        }
        if errors.is_empty() { Ok(Ground { grids }) } else { Err(errors) }
    }

    /// Every changed map gets a ground of its own.
    pub fn build(&self, edited: &Ground, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let mut segments = Vec::new();
        let mut moved = BTreeMap::new();
        for (id, new) in edited.grids.iter().enumerate() {
            // An untouched map must not follow the one it starts from.
            let mut chain = std::iter::successors(Some(id), |map| self.bases[*map]);
            if chain.all(|map| edited.grids[map] == self.grids[map]) {
                continue;
            }
            let at = match moved.get(new) {
                Some(at) => *at,
                None => {
                    // Not compressed, on top of nothing; one run from cell 0, then the end.
                    let mut bytes = vec![1, 0xff, 0xff, 0xff, 0, 0];
                    bytes.extend((2 * new.len() as u16).to_le_bytes());
                    bytes.extend(new.as_flattened());
                    bytes.extend([0; 4]);
                    *moved.entry(*new).or_insert(out.add(&mut segments, bytes).map_err(|e| vec![format!("data/maps.json: {e}")])?)
                }
            };
            let link = ROOT + (id * RECORD_BYTES) as u32 + GROUND_LINK;
            segments.push(Segment { offset: link, bytes: (at - ROOT).to_le_bytes().to_vec() });
        }
        Ok(segments)
    }
}

/// The ground of every map after the edits.
#[derive(Default)]
pub struct Ground {
    grids: Vec<Grid>,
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

/// Ground for other tests: every cell of every map is free but column 15.
#[cfg(test)]
pub(super) fn sample_ground(maps: usize) -> Ground {
    Ground { grids: vec![std::array::from_fn(|i| [u8::from(i % SIDE != 15), 0]); maps] }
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
        Maps { grids: vec![grid, second, grid], bases: vec![None, Some(0), None], battles: vec!["0003".into()] }
    }
    fn edit(heights: &[(&str, &str)], ground: &[(&str, &str)]) -> Result<Ground, String> {
        let rows = |rows: &[(&str, &str)]| rows.iter().map(|(y, row)| (y.to_string(), row.to_string())).collect();
        let map = Map { battles: None, heights: rows(heights), ground: rows(ground) };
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
