//! What Godot can ask to `ffta-engine`. Saves cross as JSON text, so scripts read them with Godot's own parser.

use ffta_engine::{
    cartridge,
    content::Content,
    field::{Cell, Field, Mover, Reached},
    save::Save,
};
use godot::prelude::*;
use std::collections::BTreeMap;
use std::path::Path;

struct Bridge;

#[gdextension]
unsafe impl ExtensionLibrary for Bridge {}

fn answer(result: Result<serde_json::Value, String>) -> GString {
    let value = result.unwrap_or_else(|error| serde_json::json!({ "error": error }));
    GString::from(&value.to_string())
}

/// Every answer is a JSON object. One with `error` says what went wrong, in English.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
struct FftaSaves {}

#[godot_api]
impl FftaSaves {
    /// The saves inside a cartridge file, already converted but not stored: `{"saves": [...]}`.
    #[func]
    fn read_cartridge(file: GString, assets: GString, locale: GString) -> GString {
        answer((|| {
            let file = file.to_string();
            let bytes = std::fs::read(&file).map_err(|e| format!("{file}: {e}"))?;
            let content = Content::read(Path::new(&assets.to_string()), &locale.to_string())?;
            let name = Path::new(&file).file_name().unwrap_or_default().to_string_lossy().into_owned();
            let saves: Vec<_> =
                cartridge::read(&bytes)?.iter().map(|r| Save::import(r, &name, &content)).collect();
            Ok(serde_json::json!({ "saves": saves }))
        })())
    }

    /// Stores a save of this version, checked first. The previous file stays as `.bak`.
    #[func]
    fn store(json: GString, file: GString) -> GString {
        answer(
            Save::from_json(json.to_string().as_bytes())
                .and_then(|save| save.store(Path::new(&file.to_string())))
                .map(|()| serde_json::json!({})),
        )
    }

    /// `{"save": {...}}`
    #[func]
    fn load(file: GString) -> GString {
        answer(Save::load(Path::new(&file.to_string())).map(|save| serde_json::json!({ "save": save })))
    }
}

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
struct FftaField {
    field: Field,
    reached: BTreeMap<Cell, Reached>,
}

fn cells(array: &PackedVector2Array) -> Vec<Cell> {
    array.as_slice().iter().map(|v| (v.x as i32, v.y as i32)).collect()
}

fn points(cells: impl IntoIterator<Item = Cell>) -> PackedVector2Array {
    cells.into_iter().map(|(x, y)| Vector2::new(x as f32, y as f32)).collect()
}

fn mover_items(given: &VarDictionary) -> Vec<VarDictionary> {
    let items = given.get("items").and_then(|v| v.try_to::<VarArray>().ok()).unwrap_or_default();
    items.iter_shared().filter_map(|item| item.try_to().ok()).collect()
}

#[godot_api]
impl FftaField {
    /// One map of `data/maps.json`. Returns an error, or nothing.
    #[func]
    fn read_map(&mut self, json: GString) -> GString {
        match Field::from_json(&json.to_string()) {
            Ok(field) => {
                self.field = field;
                self.reached.clear();
                GString::new()
            }
            Err(error) => GString::from(&error),
        }
    }

    /// Cells where the unit can end its move. `given` has `move`, `jump`, `mode`, `class` and `items`, the worn
    /// records of `data/items.json`.
    #[func]
    fn reachable(
        &mut self,
        start: Vector2i,
        given: VarDictionary,
        friends: PackedVector2Array,
        enemies: PackedVector2Array,
    ) -> PackedVector2Array {
        let number = |key: &str| given.get(key).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0);
        let word = |key: &str| given.get(key).map(|v| v.to_string()).unwrap_or_default();
        let mut mover = Mover {
            moves: number("move").max(0) as u32,
            jump: number("jump") as i32,
            mode: word("mode"),
            class: word("class"),
        };
        for item in mover_items(&given) {
            let value = |key: &str| item.get(key).and_then(|v| v.try_to::<f64>().ok()).unwrap_or(0.0);
            mover.wear(value("move") as i32, value("jump") as i32, value("ability_set") as u32);
        }
        let start = (start.x, start.y);
        let (friends, enemies) = (cells(&friends), cells(&enemies));
        self.reached = self.field.reachable(start, &mover, &enemies);
        points(
            self.reached.keys().copied().filter(|&c| self.field.can_stop(c, start, &mover, &[&friends, &enemies])),
        )
    }

    /// The way to a cell found by the last `reachable`, without the start.
    #[func]
    fn way(&self, to: Vector2i) -> PackedVector2Array {
        points(Field::way(&self.reached, (to.x, to.y)))
    }
}
