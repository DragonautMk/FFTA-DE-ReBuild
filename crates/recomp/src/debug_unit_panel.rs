//! Optional host window showing live battle units and the RNG state (DREF-10).
//! Read-only: it borrows guest RAM at draw time and never writes it.
use std::{num::NonZeroU32, sync::Arc, time::{Duration, Instant}};
use winit::{event::{ElementState, WindowEvent}, event_loop::ActiveEventLoop, keyboard::{KeyCode, PhysicalKey}, window::Window};
use gba_core::ffta_units::{BattleView, Side};
use input_config::Language;
use menu::i18n::format as tr;

/// Localized status line and one row per unit; pure, for tests and the window.
pub(crate) fn presentation(view: &BattleView, language: Language) -> (String, String, Vec<String>) {
    let rng = format!("{:08X}", view.rng_state);
    let status = match view.unit_count {
        Some(count) => tr(language, "Battle: {count} units  ·  RNG state {rng}", &[("count", count.to_string()), ("rng", rng)]),
        None => tr(language, "No battle detected  ·  RNG state {rng}", &[("rng", rng)]),
    };
    let header = language.text("List\tSide\tSlot\tJob*\tLv\tHP\tMP\tCT\tSpeed*").to_string();
    let rows = view.units.iter().map(|u| {
        let side = language.text(match u.side { Side::Clan => "Clan", Side::Other => "Other" });
        format!("{}\t{}\t{}\t{}\t{}\t{}/{}\t{}/{}\t{}\t{}",
            u.list_index, side, u.slot, u.active_job, u.level, u.hp, u.max_hp, u.mp, u.max_mp, u.charge_time, u.speed)
    }).collect();
    (status, header, rows)
}

pub(crate) struct Panel {
    window: Arc<Window>,
    visible: bool,
    language: Language,
    _context: softbuffer::Context<Arc<Window>>,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    last_draw: Instant,
}

impl Panel {
    pub fn open(event_loop: &ActiveEventLoop, language: Language) -> Result<Self, String> {
        let attributes = Window::default_attributes().with_title(format!("FFTA — {}", language.text("Unit panel")))
            .with_inner_size(winit::dpi::LogicalSize::new(620.0, 520.0));
        let window = Arc::new(event_loop.create_window(attributes).map_err(|e| e.to_string())?);
        let context = softbuffer::Context::new(window.clone()).map_err(|e| e.to_string())?;
        let surface = softbuffer::Surface::new(&context, window.clone()).map_err(|e| e.to_string())?;
        Ok(Self { window, visible: true, language, _context: context, surface, last_draw: Instant::now() - Duration::from_secs(1) })
    }
    pub fn owns(&self, id: winit::window::WindowId) -> bool { self.window.id() == id }
    pub fn is_visible(&self) -> bool { self.visible }
    pub fn show(&mut self, language: Language) {
        self.language = language;
        self.window.set_title(&format!("FFTA — {}", language.text("Unit panel")));
        self.visible = true;
        self.window.set_visible(true);
        self.window.focus_window();
        self.last_draw = Instant::now() - Duration::from_secs(1);
    }
    pub fn hide(&mut self) { self.visible = false; self.window.set_visible(false); }
    /// Returns true when the user requests hiding the window.
    pub fn event(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::CloseRequested => true,
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } if event.state == ElementState::Pressed =>
                matches!(event.physical_key, PhysicalKey::Code(KeyCode::Escape)),
            WindowEvent::Resized(_) => { self.last_draw = Instant::now() - Duration::from_secs(1); false },
            _ => false,
        }
    }
    pub fn draw_if_due(&mut self, ewram: &[u8], iwram: &[u8]) -> Result<(), String> {
        if !self.visible || self.last_draw.elapsed() < Duration::from_millis(250) { return Ok(()); }
        self.last_draw = Instant::now();
        let size = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else { return Ok(()) };
        if w.get() > 1600 || h.get() > 1000 { return Err("Unit panel supports windows up to 1600×1000".into()); }
        let (width, height) = (w.get() as usize, h.get() as usize);
        let view = gba_core::ffta_units::battle_view(ewram, iwram);
        let (status, header, rows) = presentation(&view, self.language);
        let mut rgba = vec![[0, 0, 0, 255]; width * height];
        menu::unit_panel::draw(&menu::unit_panel::Display { language: self.language, status: &status, header: &header, rows: &rows }, &mut rgba, width, height);
        self.surface.resize(w, h).map_err(|e| e.to_string())?;
        let mut buffer = self.surface.buffer_mut().map_err(|e| e.to_string())?;
        for (out, p) in buffer.iter_mut().zip(rgba) { *out = (u32::from(p[0]) << 16) | (u32::from(p[1]) << 8) | u32::from(p[2]); }
        buffer.present().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gba_core::ffta_units::Unit;

    #[test]
    fn presentation_localizes_labels_and_keeps_values() {
        let unit = Unit { side: Side::Other, slot: 1, address: 0x0200_30cc, list_index: 4, active_job: 12, level: 40,
            hp: 300, max_hp: 576, mp: 20, max_mp: 124, charge_time: 1000, speed: 9 };
        let view = BattleView { unit_count: Some(12), rng_state: 0x1234_abcd, units: vec![unit] };
        let (status, header, rows) = presentation(&view, Language::default());
        assert_eq!(status, "Battle: 12 units  ·  RNG state 1234ABCD");
        assert_eq!(header.split('\t').count(), 9);
        assert_eq!(rows, ["4\tOther\t1\t12\t40\t300/576\t20/124\t1000\t9"]);
        let (status, _, rows) = presentation(&BattleView { unit_count: None, ..view }, Language::parse("it"));
        assert_eq!(status, "Nessuna battaglia rilevata  ·  Stato RNG 1234ABCD");
        assert!(rows[0].contains("Altro") && rows[0].contains("300/576"));
    }
}
