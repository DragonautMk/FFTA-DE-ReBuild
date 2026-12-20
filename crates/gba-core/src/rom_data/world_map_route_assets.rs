//! Where the 30 places of the world map are, and the roads between them. Format: docs/asset_pack.md.
use super::record_assets::changed_runs;
use super::world_nodes::{self, WorldNodes, NODE_COUNT};
use super::world_roads::{self, WorldRoads, HEADER_BYTES, PATH_COUNT};
use crate::asset_pack::{Extension, Segment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const LINKS: usize = 4;
const LINK_BYTES: usize = 4;
/// A position is the top left corner of a sign of 16x16 pixels, in squares of 8x8.
const SQUARE: i32 = 8;
/// Positions that the cursor can reach, across and down.
const REACH: [(u8, u8); 2] = [(1, 27), (2, 40)];
/// Steps of a road: the game keeps the number in a byte.
const MOST_STEPS: usize = 255;
/// Pixels between two points that the units cross in one step.
const STRIDE: i32 = 2;

type Point = [i32; 2];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Place {
    /// From the top left corner of the map, in squares of 8x8 pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<[u8; 2]>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Road {
    /// The two places, or 0 and 0 for no road.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub between: Option<[u8; 2]>,
    /// Pixels of the map where the clan passes from the first place to the second, such as `24,40 30,46`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}
pub type Places = BTreeMap<String, Place>;
pub type Roads = BTreeMap<String, Road>;

/// The original data.
pub struct Routes {
    nodes: WorldNodes,
    roads: WorldRoads,
    /// Places of each road, the lower first.
    ends: Vec<[usize; 2]>,
}

/// A number from 1 written with two digits, counted from 0.
fn number(key: &str, count: usize) -> Option<usize> {
    let number: usize = key.parse().ok()?;
    ((1..=count).contains(&number) && format!("{number:02}") == key).then(|| number - 1)
}
/// The middle of a place, in pixels.
fn middle(position: [u8; 2]) -> Point {
    position.map(|square| i32::from(square) * SQUARE + SQUARE)
}
fn write_path(path: &[Point]) -> String {
    path.iter().map(|[x, y]| format!("{x},{y}")).collect::<Vec<_>>().join(" ")
}
fn read_path(text: &str) -> Result<Vec<Point>, String> {
    let number = |text: &str| text.parse().ok().filter(|n| (0..1000).contains(n));
    let point = |text: &str| text.split_once(',').and_then(|(x, y)| Some([number(x)?, number(y)?]));
    text.split_whitespace().map(|text| point(text).ok_or_else(|| format!("{text:?} is not a point of the path, such as 24,40"))).collect()
}
fn far(a: Point, b: Point) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}
/// `points` without gaps and without repeated points, up to the end.
fn walk(start: Point, points: impl Iterator<Item = Point>, end: Point) -> Vec<Point> {
    let (mut last, mut steps) = (start, Vec::new());
    for point in points.chain([end]) {
        let length = far(last, point);
        if length > STRIDE {
            let from = last;
            let part = |axis: usize, step: i32| {
                let way = (point[axis] - from[axis]) * step;
                from[axis] + (2 * way + way.signum() * length) / (2 * length)
            };
            steps.extend((1..length).map(|step| [part(0, step), part(1, step)]));
        }
        if length > 0 {
            steps.push(point);
            last = point;
        }
    }
    steps
}

impl Routes {
    pub fn new(nodes: WorldNodes, roads: WorldRoads) -> Result<Self, String> {
        nodes.validate()?;
        roads.validate()?;
        let mut ends = vec![[NODE_COUNT; 2]; PATH_COUNT];
        for (at, node) in nodes.nodes.iter().enumerate() {
            for link in node.links.iter().filter(|link| link.path_id != 0) {
                let other = usize::from(link.neighbor);
                let road = ends.get_mut(usize::from(link.path_id) - 1).filter(|_| other < NODE_COUNT).ok_or("an unknown road")?;
                *road = [at.min(other), at.max(other)];
            }
        }
        if ends.iter().any(|ends| ends[0] == NODE_COUNT) {
            return Err("a road without places".into());
        }
        Ok(Self { nodes, roads, ends })
    }
    fn position(&self, place: usize) -> [u8; 2] {
        let node = &self.nodes.nodes[place];
        [node.x_tile, node.y_tile]
    }
    /// The original points of a road, on the map.
    fn path(&self, road: usize) -> Vec<Point> {
        let [x, y] = middle(self.position(self.ends[road][0]));
        self.roads.paths[road].points.iter().map(|point| [x + i32::from(point.x), y + i32::from(point.y)]).collect()
    }

    pub fn export(&self) -> (Places, Roads) {
        let places = (0..NODE_COUNT).map(|place| (format!("{:02}", place + 1), Place { position: Some(self.position(place)) }));
        let road = |road: usize| Road { between: Some(self.ends[road].map(|place| place as u8 + 1)), path: Some(write_path(&self.path(road))) };
        (places.collect(), (0..PATH_COUNT).map(|at| (format!("{:02}", at + 1), road(at))).collect())
    }

    pub fn build(&self, places: &Places, roads: &Roads, out: &mut Extension) -> Result<Vec<Segment>, Vec<String>> {
        let mut errors = Vec::new();
        let mut positions: Vec<[u8; 2]> = (0..NODE_COUNT).map(|place| self.position(place)).collect();
        for (key, edit) in places {
            match (number(key, NODE_COUNT), edit.position) {
                (None, _) => errors.push(format!("there is no place {key:?}; places go from 01 to {NODE_COUNT}")),
                (Some(_), Some(position)) if position.iter().zip(REACH).any(|(at, (first, last))| !(first..=last).contains(at)) => {
                    let [(left, right), (top, bottom)] = REACH;
                    errors.push(format!("places {key}: position must be from {left} to {right} across and from {top} to {bottom} down"));
                }
                (Some(place), Some(position)) => positions[place] = position,
                (Some(_), None) => {}
            }
        }
        for (b, second) in positions.iter().enumerate() {
            if let Some(a) = positions[..b].iter().position(|first| first[0].abs_diff(second[0]) < 2 && first[1].abs_diff(second[1]) < 2) {
                errors.push(format!("places {:02} and {:02} cover each other", a + 1, b + 1));
            }
        }

        // The ends of every road, none if it goes away, and the path that a mod draws.
        let mut ends: Vec<Option<[usize; 2]>> = self.ends.iter().copied().map(Some).collect();
        let mut drawn: BTreeMap<usize, Vec<Point>> = BTreeMap::new();
        for (key, edit) in roads {
            let Some(road) = number(key, PATH_COUNT) else {
                errors.push(format!("there is no road {key:?}; roads go from 01 to {PATH_COUNT}"));
                continue;
            };
            let mut turned = false;
            match edit.between.map(|between| between.map(usize::from)) {
                None => {}
                Some([0, 0]) => ends[road] = None,
                Some([a, b]) if a != b && [a, b].iter().all(|place| (1..=NODE_COUNT).contains(place)) => {
                    turned = a > b;
                    ends[road] = Some([a.min(b) - 1, a.max(b) - 1]);
                }
                Some(_) => errors.push(format!("roads {key}: between must be two different places from 1 to {NODE_COUNT}, or 0 and 0 for no road")),
            }
            if let Some(path) = &edit.path {
                match read_path(path) {
                    Ok(mut path) => {
                        if turned {
                            path.reverse();
                        }
                        drawn.insert(road, path);
                    }
                    Err(error) => errors.push(format!("roads {key}: {error}")),
                }
            }
        }
        for (b, second) in ends.iter().enumerate() {
            if let Some(a) = second.and_then(|_| ends[..b].iter().position(|first| first == second)) {
                errors.push(format!("roads {:02} and {:02} join the same places", a + 1, b + 1));
            }
        }
        let mut links = vec![Vec::new(); NODE_COUNT];
        for (road, [a, b]) in ends.iter().enumerate().filter_map(|(road, ends)| Some((road, (*ends)?))) {
            links[a].push((road + 1, b));
            links[b].push((road + 1, a));
        }
        errors.extend(links.iter().enumerate().filter(|(_, links)| links.len() > LINKS).map(|(place, links)| {
            format!("place {:02} has {} roads, but there is room for {LINKS}", place + 1, links.len())
        }));
        let mut reached = vec![0];
        for at in 0..NODE_COUNT {
            let Some(&place) = reached.get(at) else { break };
            for (_, other) in &links[place] {
                if !reached.contains(other) {
                    reached.push(*other);
                }
            }
        }
        let alone: Vec<_> = (0..NODE_COUNT).filter(|place| !reached.contains(place)).map(|place| format!("{:02}", place + 1)).collect();
        if !alone.is_empty() {
            errors.push(format!("no road leads from place 01 to {}", alone.join(", ")));
        }

        let mut segments = Vec::new();
        for (road, [a, b]) in ends.iter().enumerate().filter_map(|(road, ends)| Some((road, (*ends)?))) {
            let path = drawn.get(&road).filter(|path| **path != self.path(road));
            let moved = [a, b].map(|place| positions[place] != self.position(place));
            if path.is_none() && [a, b] == self.ends[road] && moved == [false; 2] {
                continue;
            }
            let (start, end) = (middle(positions[a]), middle(positions[b]));
            let steps = match path {
                Some(path) => walk(start, path.iter().copied(), end),
                None if [a, b] == self.ends[road] => {
                    // The road keeps its shape and follows its places.
                    let old = self.path(road);
                    let (from, to) = (middle(self.position(a)), middle(self.position(b)));
                    let count = old.len() as i32;
                    let follow = |(i, point): (usize, Point)| {
                        let done = i as i32 + 1;
                        let axis = |axis: usize| {
                            let (first, last) = (start[axis] - from[axis], end[axis] - to[axis]);
                            point[axis] + (first * (count - done) + last * done) / count
                        };
                        [axis(0), axis(1)]
                    };
                    walk(start, old.into_iter().enumerate().map(follow), end)
                }
                None => walk(start, [].into_iter(), end),
            };
            match Self::write(road, start, &steps, out, &mut segments) {
                Ok(()) => {}
                Err(error) => errors.push(format!("roads {:02}: {error}", road + 1)),
            }
        }
        if !errors.is_empty() {
            return Err(errors.into_iter().map(|error| format!("data/world_map.json {error}")).collect());
        }

        let mut old = Vec::new();
        let mut new = Vec::new();
        for (place, node) in self.nodes.nodes.iter().enumerate() {
            old.extend([node.x_tile, node.y_tile]);
            new.extend(positions[place]);
            for slot in 0..LINKS {
                let link = &node.links[slot];
                old.extend([link.path_id, link.neighbor, link.opaque[0], link.opaque[1]]);
                let (road, other) = links[place].get(slot).copied().unwrap_or_default();
                new.extend([road as u8, other as u8, link.opaque[0], link.opaque[1]]);
            }
            old.extend(node.opaque_tail);
            new.extend(node.opaque_tail);
        }
        debug_assert_eq!(old.len(), NODE_COUNT * (2 + LINKS * LINK_BYTES + 2));
        segments.extend(changed_runs(world_nodes::SOURCE, &old, &new));
        Ok(segments)
    }

    /// The game has the points as signed bytes from the first place, and stops at one that is zero.
    fn write(road: usize, start: Point, steps: &[Point], out: &mut Extension, segments: &mut Vec<Segment>) -> Result<(), String> {
        if steps.len() > MOST_STEPS {
            return Err(format!("{} steps, but a road has {MOST_STEPS} at most", steps.len()));
        }
        let mut bytes = Vec::new();
        for point in steps {
            let [x, y] = [0, 1].map(|axis| i8::try_from(point[axis] - start[axis]));
            match (x, y) {
                (Ok(0), Ok(0)) => return Err("the path goes back to its first place".into()),
                (Ok(x), Ok(y)) => bytes.extend([x as u8, y as u8]),
                _ => return Err(format!("{},{} is more than 127 pixels away from the first of its places", point[0], point[1])),
            }
        }
        let at = out.add(segments, bytes)?;
        let header = world_roads::HEADERS + (road * HEADER_BYTES) as u32;
        segments.push(Segment { offset: header, bytes: vec![steps.len() as u8] });
        segments.push(Segment { offset: header + 4, bytes: (0x0800_0000 + at).to_le_bytes().to_vec() });
        Ok(())
    }
}

#[cfg(test)]
#[path = "world_map_route_assets_tests.rs"]
mod tests;
