use super::super::world_nodes::{Link, Node};
use super::super::world_roads::{self, Path};
use super::*;
use serde_json::json;

/// Places in rows of six, three squares apart. Roads 1 to 29 join each place to the next, 30 to 45 to the one below.
fn routes() -> Routes {
    let position = |place: usize| [2 + place % 6 * 3, 3 + place / 6 * 3];
    let ends = |road: usize| if road < 29 { [road, road + 1] } else { [road - 29, road - 23] };
    let links = |place: usize| {
        let mut links: Vec<Link> = (0..PATH_COUNT)
            .filter(|road| ends(*road).contains(&place))
            .map(|road| Link { path_id: road as u8 + 1, neighbor: ends(road).into_iter().find(|end| *end != place).unwrap() as u8, opaque: [0; 2] })
            .collect();
        links.resize(LINKS, Link { path_id: 0, neighbor: 0, opaque: [0; 2] });
        links.try_into().unwrap()
    };
    let nodes = (0..NODE_COUNT).map(|place| {
        let [x, y] = position(place);
        Node { index: place as u8, x_tile: x as u8, y_tile: y as u8, links: links(place), opaque_tail: [0; 2] }
    });
    let mut at = world_roads::POINTS_START;
    let paths = (0..PATH_COUNT).map(|road| {
        let [a, b] = ends(road).map(|place| middle(position(place).map(|square| square as u8)));
        let points: Vec<_> = walk(a, [].into_iter(), b).iter().map(|p| world_roads::Point { x: (p[0] - a[0]) as i8, y: (p[1] - a[1]) as i8 }).collect();
        let path = Path { index: road as u8, point_count: points.len() as u8, opaque: [0; 3], encoded_pointer: 0x0800_0000 + at, points };
        at += path.points.len() as u32 * 2;
        path
    });
    let roads = WorldRoads { headers_offset: world_roads::HEADERS, paths: paths.collect() };
    let nodes = WorldNodes { source_offset: world_nodes::SOURCE, nodes: nodes.collect() };
    let mut ends_of = vec![[0; 2]; PATH_COUNT];
    ends_of.iter_mut().enumerate().for_each(|(road, pair)| *pair = ends(road));
    Routes { nodes, roads, ends: ends_of }
}
fn build(places: serde_json::Value, roads: serde_json::Value) -> Result<Vec<Segment>, String> {
    let (places, roads) = (serde_json::from_value(places).unwrap(), serde_json::from_value(roads).unwrap());
    routes().build(&places, &roads, &mut Extension::default()).map_err(|errors| errors.join("\n"))
}
/// The points of the only road that changed, after checking that its header counts them.
fn points(segments: &[Segment], road: u32) -> Vec<[i8; 2]> {
    let count = segments.iter().find(|s| s.offset == world_roads::HEADERS + (road - 1) * 8).unwrap().bytes[0];
    let pointer = &segments.iter().find(|s| s.offset == world_roads::HEADERS + (road - 1) * 8 + 4).unwrap().bytes;
    let at = u32::from_le_bytes(pointer[..].try_into().unwrap()) - 0x0800_0000;
    let points = &segments.iter().find(|s| s.offset == at).unwrap().bytes;
    assert_eq!(points.len(), usize::from(count) * 2);
    points.chunks(2).map(|p| [p[0] as i8, p[1] as i8]).collect()
}

#[test]
fn unedited_routes_change_nothing() {
    let (places, roads) = routes().export();
    assert_eq!((places.len(), roads.len(), places["07"].position), (30, 45, Some([2, 6])));
    assert_eq!((roads["30"].between, roads["30"].path.as_ref().unwrap().starts_with("24,33 24,34 ")), (Some([1, 7]), true));
    assert_eq!(routes().build(&places, &roads, &mut Extension::default()).unwrap(), []);
}
#[test]
fn roads_follow_a_place() {
    let segments = build(json!({"22": {"position": [12, 13]}}), json!({})).unwrap();
    // Place 22 has roads 21, 22 and 45. They reach it where it is now, without gaps.
    for (road, end) in [(21, [32, 8]), (22, [16, -8]), (45, [8, 32])] {
        let points = points(&segments, road);
        assert_eq!(*points.last().unwrap(), end, "{road}");
        assert!(points.windows(2).all(|p| (p[0][0] - p[1][0]).abs().max((p[0][1] - p[1][1]).abs()) <= 2), "{points:?}");
    }
    let place = segments.iter().find(|s| s.offset == world_nodes::SOURCE + 21 * 20).unwrap();
    assert_eq!((&place.bytes[..], segments.len()), (&[12, 13][..], 10));
}
#[test]
fn a_road_can_be_drawn_moved_and_taken_away() {
    let path = "24,40 30,46 24,52";
    let drawn = points(&build(json!({}), json!({"30": {"path": path}})).unwrap(), 30);
    assert_eq!((drawn.len(), drawn[7], drawn[13], drawn[23]), (24, [0, 8], [6, 14], [0, 24]));
    // From the higher place to the lower: the game wants it the other way round.
    let segments = build(json!({}), json!({"30": {"between": [6, 1], "path": "100,56"}})).unwrap();
    assert_eq!(points(&segments, 30)[75], [76, 24]);
    // Place 1 has road 30 to place 6, and place 7 no longer has it.
    assert!(segments.iter().any(|s| s.offset == world_nodes::SOURCE + 2 + 4 + 1 && s.bytes == [5]));
    let gone = build(json!({}), json!({"30": {"between": [0, 0]}})).unwrap();
    assert!(gone.iter().all(|s| (world_nodes::SOURCE..world_nodes::SOURCE + 600).contains(&s.offset)));
}
#[test]
fn impossible_routes_are_reported() {
    let none = json!({});
    for (places, roads, expected) in [
        (json!({"31": {}}), none.clone(), "there is no place \"31\""),
        (json!({"01": {"position": [0, 3]}}), none.clone(), "from 1 to 27 across and from 2 to 40 down"),
        (json!({"01": {"position": [5, 4]}}), none.clone(), "places 01 and 02 cover each other"),
        (none.clone(), json!({"46": {}}), "there is no road"),
        (none.clone(), json!({"01": {"between": [3, 3]}}), "two different places"),
        (none.clone(), json!({"01": {"between": [2, 3]}}), "roads 01 and 02 join the same places"),
        (none.clone(), json!({"45": {"between": [8, 30]}}), "place 08 has 5 roads"),
        (none.clone(), json!({"29": {"between": [0, 0]}, "45": {"between": [0, 0]}}), "no road leads from place 01 to 30"),
        (none.clone(), json!({"01": {"path": "152,32"}}), "more than 127 pixels away"),
        (none.clone(), json!({"01": {"path": "30;32"}}), "\"30;32\" is not a point"),
        (none.clone(), json!({"01": {"path": "30,32 24,32"}}), "goes back to its first place"),
        (none.clone(), json!({"01": {"path": "24,130 30,34 30,130"}}), "steps, but a road has 255"),
    ] {
        let error = build(places, roads).unwrap_err();
        assert!(error.contains(expected), "{expected} not in:\n{error}");
    }
}
