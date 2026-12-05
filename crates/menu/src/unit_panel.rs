//! Rendering only for the read-only unit panel; the frontend reads guest memory.
use crate::canvas::Canvas;

pub struct Display<'a> {
    pub language: input_config::Language,
    /// Battle and RNG line, already localized.
    pub status: &'a str,
    /// Column header, already localized; cells separated by tabs.
    pub header: &'a str,
    /// One row per unit; cells separated by tabs.
    pub rows: &'a [String],
}

/// Left edge of each tab-separated cell, in pixels from the margin.
const COLUMNS: [f32; 9] = [0.0, 44.0, 104.0, 148.0, 196.0, 240.0, 330.0, 410.0, 470.0];

fn cells(canvas: &mut Canvas, x: f32, y: f32, line: &str, color: [u8; 3], available: f32) {
    for (i, cell) in line.split('\t').enumerate() {
        let left = COLUMNS.get(i).copied().unwrap_or(COLUMNS[COLUMNS.len() - 1]);
        if left >= available { break; }
        canvas.text(x + left, y, cell, color, 13.0, false, available - left);
    }
}

pub fn draw(view: &Display<'_>, pixels: &mut [[u8; 4]], width: usize, height: usize) {
    if width == 0 || height == 0 || width.checked_mul(height) != Some(pixels.len()) { return; }
    pixels.fill([15, 20, 27, 255]);
    let mut canvas = Canvas::new(pixels, width, height);
    let h = height as f32;
    let margin = 12.0;
    let available = (width as f32 - margin * 2.0).max(0.0);
    canvas.text(margin, 10.0, view.language.text("Unit panel"), [232, 224, 195], 20.0, true, available);
    canvas.text(margin, 35.0, view.status, [181, 204, 205], 13.0, false, available);
    cells(&mut canvas, margin, 56.0, view.header, [231, 210, 147], available);
    let bottom = (h - 40.0).max(76.0);
    let capacity = ((bottom - 76.0 + 1.0) / 17.0).max(0.0) as usize;
    let shown = if view.rows.len() > capacity { capacity.saturating_sub(1) } else { view.rows.len() };
    for (i, row) in view.rows.iter().take(shown).enumerate() {
        cells(&mut canvas, margin, 76.0 + i as f32 * 17.0, row, [218, 226, 226], available);
    }
    if shown < view.rows.len() && capacity > 0 {
        let more = crate::i18n::format(view.language, "… {count} more", &[("count", (view.rows.len() - shown).to_string())]);
        canvas.text(margin, 76.0 + shown as f32 * 17.0, &more, [165, 183, 187], 13.0, false, available);
    }
    canvas.text(margin, (h - 34.0).max(0.0), view.language.text("* Reference name, not yet confirmed in play"), [165, 183, 187], 12.0, false, available);
    canvas.text(margin, (h - 18.0).max(0.0), view.language.text("Read-only view, refreshed four times a second  ·  Esc Hide"), [165, 183, 187], 12.0, false, available);
    canvas.finish(pixels);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics;
    use input_config::Language;

    #[test]
    fn panel_draws_localized_title_rows_and_notes() {
        let rows = ["0\tOther\t0\t12\t40\t300/576".to_string()];
        for (language, title, note) in [
            (Language::default(), "Unit panel", "* Reference name, not yet confirmed in play"),
            (Language::parse("it"), "Pannello unità", "* Nome del riferimento, non ancora confermato in gioco"),
        ] {
            let (w, h) = (640, 240);
            let mut px = vec![[0, 0, 0, 255]; w * h];
            let runs = diagnostics::capture(|| draw(&Display { language, status: "status", header: "header", rows: &rows }, &mut px, w, h))
                .unwrap()
                .runs;
            let texts: Vec<&str> = runs.iter().map(|r| r.text.as_str()).collect();
            assert!(texts.contains(&title), "{texts:?}");
            assert!(texts.contains(&note), "{texts:?}");
            assert!(texts.contains(&"300/576") && texts.contains(&"Other"), "{texts:?}");
        }
    }

    #[test]
    fn rows_beyond_the_window_are_counted_not_dropped_silently() {
        let rows: Vec<String> = (0..20).map(|i| format!("{i}\tClan")).collect();
        let (w, h) = (640, 240);
        let mut px = vec![[0, 0, 0, 255]; w * h];
        let runs = diagnostics::capture(|| draw(&Display { language: Language::default(), status: "s", header: "h", rows: &rows }, &mut px, w, h))
            .unwrap()
            .runs;
        let texts: Vec<&str> = runs.iter().map(|r| r.text.as_str()).collect();
        // 240 px leave room for 7 rows: 6 rows and the remainder line.
        assert!(texts.contains(&"5") && !texts.contains(&"6"), "{texts:?}");
        assert!(texts.contains(&"… 14 more"), "{texts:?}");
    }
}
