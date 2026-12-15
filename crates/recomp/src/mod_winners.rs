//! Values that two mods set differently, where the player chose the mod that wins. Everywhere else
//! the load order decides.
use crate::asset_files::Files;
use crate::mod_names;
use serde_json::Value;
use std::collections::BTreeMap;

/// The ID of the mod that wins, by the place of the value: a file, then the names that lead to it.
pub type Winners = BTreeMap<String, String>;

/// Take each chosen value away from the mods that lose it.
pub fn settle(mods: &mut [(String, Files)], winners: &Winners) {
    for (place, winner) in winners {
        // Without the winner the others go on as usual.
        if !mods.iter().any(|(id, files)| id == winner && has(files, place)) {
            continue;
        }
        mods.iter_mut().filter(|(id, _)| id != winner).for_each(|(_, files)| take(files, place));
    }
}

/// The file of a place, and the names after it. Names of files have no spaces.
fn split(place: &str) -> (&str, &str) {
    place.split_once(' ').unwrap_or((place, ""))
}

fn has(files: &Files, place: &str) -> bool {
    let (file, names) = split(place);
    match files.get(file) {
        Some(_) if names.is_empty() => true,
        Some(bytes) => serde_json::from_slice::<Value>(bytes).is_ok_and(|value| find(&value, names)),
        None => false,
    }
}

fn find(value: &Value, names: &str) -> bool {
    value.as_object().is_some_and(|fields| {
        fields.iter().any(|(key, below)| names == key || names.strip_prefix(key.as_str()).and_then(|rest| rest.strip_prefix(' ')).is_some_and(|rest| find(below, rest)))
    })
}

fn take(files: &mut Files, place: &str) {
    let (file, names) = split(place);
    if names.is_empty() {
        // Notes and recordings of a song belong together.
        let song = mod_names::song(file);
        files.retain(|name, _| name != file && (song.is_none() || mod_names::song(name) != song));
    } else if let Some(bytes) = files.get_mut(file) {
        if let Ok(mut value) = serde_json::from_slice::<Value>(bytes) {
            remove(&mut value, names);
            *bytes = value.to_string().into_bytes();
        }
    }
}

fn remove(value: &mut Value, names: &str) {
    let Some(fields) = value.as_object_mut() else { return };
    fields.remove(names);
    for (key, below) in fields.iter_mut() {
        if let Some(rest) = names.strip_prefix(key.as_str()).and_then(|rest| rest.strip_prefix(' ')) {
            remove(below, rest);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loser_gives_up_only_the_chosen_value() {
        let items = |price: u32, defense: u32| format!("{{\"items\":{{\"0001\":{{\"price\":{price},\"defense\":{defense}}}}}}}").into_bytes();
        let files = |price, defense, song: &str| Files::from([("data/items.json".to_string(), items(price, defense)), (format!("audio/songs/0001.{song}"), vec![1])]);
        let start = vec![("a".to_string(), files(1, 2, "mid")), ("b".to_string(), files(3, 4, "wav"))];
        let winners = Winners::from([("data/items.json items 0001 price".into(), "a".into()), ("data/items.json items 0009".into(), "a".into()), ("audio/songs/0001.mid".into(), "a".into())]);
        let mut mods = start.clone();
        settle(&mut mods, &winners);
        assert_eq!(mods[0], start[0]);
        assert_eq!(mods[1].1, Files::from([("data/items.json".to_string(), br#"{"items":{"0001":{"defense":4}}}"#.to_vec())]));
        // A winner that does not set the value, or is not there, changes nothing.
        let mut mods = start.clone();
        settle(&mut mods, &Winners::from([("data/items.json items 0001 price".into(), "gone".into()), ("data/jobs.json".into(), "b".into())]));
        assert_eq!(mods, start);
    }
}
