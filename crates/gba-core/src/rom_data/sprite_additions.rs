//! Compile independent sprite sheets and their guest lookup tables.
use super::{animations::{self, Drawn, Redrawn, PARTS}, *};

const DIRECTORY_LITERAL: u32 = 0x2219c;
const ROOMS_LITERAL: u32 = 0x221d0;
const ACTION_COUNT: usize = 100;
// This is the normal per-unit allocation used by the guest.
const ROOM: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sheet {
    pub frame_size: [usize; 2],
    pub origin: [i32; 2],
    pub actions: Actions,
}

impl Sheet {
    fn frames(&self, image: &Image) -> Result<(usize, usize), String> {
        let [width, height] = self.frame_size;
        if !(1..=512).contains(&width) || !(1..=256).contains(&height)
            || !(0..width as i32).contains(&self.origin[0])
            || !(0..height as i32).contains(&self.origin[1])
        {
            return Err("frame_size must be within 512 by 256 pixels and origin inside the frame".into());
        }
        if image.width == 0 || image.height == 0 || image.width % width != 0 || image.height % height != 0
            || image.width.checked_mul(image.height) != Some(image.pixels.len())
        {
            return Err("PNG dimensions must consist of whole frames".into());
        }
        if image.pixels.iter().any(|&pixel| pixel >= COLORS as u8 || usize::from(pixel) >= image.colors.len()) {
            return Err("PNG pixels must use palette indices 0 to 15".into());
        }
        Ok((image.width / width, image.height / height))
    }

    fn encode_frames(
        &self, id: usize, image: &Image, extension: &mut Extension, segments: &mut Vec<Segment>,
    ) -> Result<Redrawn, String> {
        let (columns, rows) = self.frames(image)?;
        let [width, height] = self.frame_size;
        let [origin_x, origin_y] = self.origin;
        let mut frames = Redrawn::new();
        let used: BTreeSet<_> = self.actions.values().flat_map(|action| action.parts())
            .filter_map(Option::as_ref).flatten().filter_map(|step| step.frame).collect();
        for number in used {
            if number >= rows * columns {
                return Err(format!("frame {number} is outside the PNG"));
            }
            let left = number % columns * width;
            let top = number / columns * height;
            let mut dots = Vec::new();
            for y in 0..height {
                for x in 0..width {
                    let color = image.pixels[(top + y) * image.width + left + x];
                    if color != 0 {
                        dots.push((x as i32 - origin_x, y as i32 - origin_y, color));
                    }
                }
            }
            if dots.is_empty() {
                return Err(format!("frame {number} is fully transparent; use a hide step"));
            }
            let (list, tiles) = animations::pack(&dots, ROOM).map_err(|error| format!("frame {number}: {error}"))?;
            let count = tiles.len() / TILE_BYTES;
            let list = extension.add(segments, list.source_bytes()?)? - OBJECT_BASE;
            let pixels = extension.add(segments, tiles)? - PIXEL_BASE;
            frames.insert((id, number), Drawn { pixels, list, tiles: count });
        }
        Ok(frames)
    }

    fn action(&self, name: &str) -> Result<&Action, String> {
        let mut chain = BTreeSet::new();
        let mut key = name;
        loop {
            let action = self.actions.get(key).ok_or_else(|| format!("missing action {key:?}"))?;
            let Some(other) = action.same_as.as_deref() else { return Ok(action) };
            if action.parts().iter().any(|part| part.is_some()) {
                return Err(format!("action {key}: give either same_as or steps"));
            }
            if !chain.insert(key) {
                return Err(format!("action {name}: cyclic same_as"));
            }
            key = other;
        }
    }

    pub fn require_actions<'a>(&self, actions: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
        for name in actions {
            let action = self.action(name)?;
            // The battle controller waits for these signals on both facings.
            let signals: &[u8] = match name {
                "02" => &[2],
                "12" | "13" | "14" | "20" | "21" | "22" | "23" | "24" | "25" | "29" | "30" | "31" => &[2, 1, 0, 3],
                "26" | "27" | "28" => &[2, 0, 3],
                _ => &[],
            };
            for (facing, steps) in [("front", &action.front), ("back", &action.back)] {
                let Some(steps) = steps.as_ref().filter(|steps| steps.iter().any(|step| step.frame.is_some())) else {
                    return Err(format!("action {name} needs a {facing} frame sequence"));
                };
                if !signals.is_empty() && !steps.iter().filter_map(|step| step.signal).eq(signals.iter().copied()) {
                    return Err(format!("action {name} {facing} needs signals {signals:?} in order"));
                }
            }
        }
        Ok(())
    }
}

impl Sprites {
    /// Append sheets in caller-assigned ID order. Existing ROM entries are kept byte for byte.
    pub fn build_additions(
        &self, sheets: &[(&str, &Sheet, &Image)], extension: &mut Extension,
    ) -> Result<Vec<Segment>, String> {
        if sheets.is_empty() {
            return Ok(Vec::new());
        }
        if COUNT + sheets.len() > usize::from(u16::MAX) + 1 {
            return Err("too many sprites for the guest sprite ID".into());
        }
        let mut segments = Vec::new();
        let mut directory: Vec<_> = self.roots.iter().flat_map(|root| (GUEST_ROM + root).to_le_bytes()).collect();
        let mut rooms: Vec<_> = self.rooms.iter().flat_map(|room| room.to_le_bytes()).collect();
        for (index, (name, sheet, image)) in sheets.iter().enumerate() {
            let root = self.build_addition(COUNT + index, sheet, image, extension, &mut segments)
                .map_err(|error| format!("sprite {name:?}: {error}"))?;
            directory.extend((GUEST_ROM + root).to_le_bytes());
            rooms.extend((ROOM as u16).to_le_bytes());
        }
        let directory = extension.add(&mut segments, directory)?;
        let rooms = extension.add(&mut segments, rooms)?;
        for (offset, root) in [(DIRECTORY_LITERAL, directory), (ROOMS_LITERAL, rooms)] {
            segments.push(Segment { offset, bytes: (GUEST_ROM + root).to_le_bytes().into() });
        }
        Ok(segments)
    }

    fn build_addition(
        &self, id: usize, sheet: &Sheet, image: &Image, extension: &mut Extension, segments: &mut Vec<Segment>,
    ) -> Result<u32, String> {
        sheet.require_actions(["00", "01", "02", "03", "05", "12", "13", "14", "17", "18"])?;
        let frames = sheet.encode_frames(id, image, extension, segments)?;
        let mut entries = vec![0; ACTION_COUNT * PARTS * 4];
        let mut sequences = BTreeMap::new();
        for name in sheet.actions.keys() {
            let number: usize = name.parse().ok().filter(|n| *n < ACTION_COUNT && format!("{n:02}") == *name)
                .ok_or_else(|| format!("action {name:?}: use a number from 00 to 99"))?;
            for (part, steps) in sheet.action(name)?.parts().into_iter().enumerate() {
                let Some(steps) = steps else { continue };
                let size = u16::try_from(steps.len()).ok().filter(|&size| size != 0)
                    .ok_or("an animation needs 1 to 65535 steps")?;
                let mut bytes = u32::from(size).to_le_bytes().to_vec();
                for step in steps {
                    if step.sheet.is_some() {
                        return Err("an independent sheet uses its own frames".into());
                    }
                    bytes.extend(self.encode(id, ROOM, step, &frames).map_err(|error| {
                        format!("action {name} {}: {error}", Action::NAMES[part])
                    })?);
                }
                let root = if let Some(&root) = sequences.get(&bytes) {
                    root
                } else {
                    let root = extension.add(segments, bytes.clone())?;
                    sequences.insert(bytes, root);
                    root
                };
                let offset = (number * PARTS + part) * 4;
                entries[offset..offset + 4].copy_from_slice(&(GUEST_ROM + root).to_le_bytes());
            }
        }
        extension.add(segments, entries)
    }
}
