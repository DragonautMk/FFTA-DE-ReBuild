//! Desktop presentation of the EUR draft race pack's AP unlock events.

use gba_core::{
    rom_data::{
        metadata52, race_assets, text_assets,
        text_catalogs::Program,
        text_short::{Text, Unit},
    },
    Bus, MemMap,
};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

const DISPLAY_TIME: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(crate) struct Notices {
    waiting: VecDeque<String>,
    active: Option<menu::notice::Notice>,
    shown: Duration,
    last_presented: Option<Instant>,
}

impl Notices {
    pub(crate) fn update(&mut self, bus: &mut MemMap) {
        for job in race_assets::take_job_unlocks(bus) {
            self.waiting
                .push_back(job_name(bus, job).unwrap_or_else(|| format!("Class {job}")));
        }
        self.advance();
    }

    fn advance(&mut self) {
        if self.active.is_none() {
            if let Some(name) = self.waiting.pop_front() {
                self.active = Some(menu::notice::Notice::new("Class unlocked", &name));
                self.shown = Duration::ZERO;
                self.last_presented = None;
            }
        }
    }

    pub(crate) fn frame(
        &self,
        window: (u32, u32),
        dpi: f64,
    ) -> Option<screen::ui_layer::Frame<'_>> {
        self.active.as_ref()?.frame(window, dpi)
    }

    pub(crate) fn presented(&mut self, now: Instant) {
        if self.active.is_none() {
            return;
        }
        if let Some(last) = self.last_presented.replace(now) {
            self.shown += now
                .saturating_duration_since(last)
                .min(Duration::from_millis(250));
        }
        if self.shown >= DISPLAY_TIME {
            self.active = None;
            self.advance();
        }
    }

    pub(crate) fn hide(&mut self) {
        self.last_presented = None;
    }
}

pub(crate) fn job_name(bus: &mut MemMap, job: u8) -> Option<String> {
    // The original job property reader uses this relocated metadata52 pointer.
    let jobs = bus.read32(0x080c_bef0);
    if !(0x0800_0000..0x0a00_0000).contains(&jobs) {
        return None;
    }
    let record = jobs + u32::from(job) * metadata52::RECORD_BYTES as u32;
    let index = u32::from(bus.read16(record));
    // English names are the default for desktop notices.
    let names = bus.read32(0x0801_6644);
    if !(0x0800_0000..0x0a00_0000).contains(&names) {
        return None;
    }
    let source = bus.read32(names + index * 4);
    if !(0x0800_0000..0x0a00_0000).contains(&source) {
        return None;
    }
    let bytes: Vec<_> = (0..512).map(|i| bus.read8(source + i)).collect();
    let name = if bytes[0] == 1 {
        Text::decode(&bytes, source)
            .ok()?
            .0
            .units
            .iter()
            .filter_map(|unit| match unit {
                Unit::Glyph { index } => Some(text_assets::letter(*index)),
                Unit::ControlByte { .. } => None,
            })
            .collect()
    } else {
        let mut program = vec![0, 0];
        program.extend(bytes);
        text_assets::to_markup(&Program::decode(&program, 0).ok()?.0.units)
    };
    (!name.trim().is_empty()).then_some(name)
}
