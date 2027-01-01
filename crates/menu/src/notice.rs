//! Compact notices rendered with the desktop menu's typeface.

use crate::canvas::Canvas;
use screen::ui_layer::{self, Frame, Layout};
use std::sync::OnceLock;

const STRIDE: usize = 480;
const HEIGHT: usize = 160;
const WIDTH: usize = 240;

pub struct Notice {
    pixels: Vec<[u8; 4]>,
    height: usize,
    revision: u64,
}

impl Notice {
    pub fn new(title: &str, message: &str) -> Self {
        let lines = Canvas::wrap_text_with_fallback(message, 13., (WIDTH - 24) as f32);
        let lines = &lines[..lines.len().min(7)];
        let height = 28 + lines.len() * 15;
        let mut pixels = vec![[0, 0, 0, 255]; STRIDE * HEIGHT];
        let mut canvas = Canvas::new(&pixels, STRIDE, HEIGHT);
        canvas.rect(
            0.,
            0.,
            WIDTH as f32,
            height as f32,
            0.,
            [28, 37, 46],
            [16, 23, 31],
            [112, 149, 171],
        );
        canvas.text_with_fallback(12., 6., title, [248, 217, 134], 11., (WIDTH - 24) as f32);
        for (row, line) in lines.iter().enumerate() {
            canvas.text_with_fallback(
                12.,
                21. + row as f32 * 15.,
                line,
                [248, 249, 253],
                13.,
                (WIDTH - 24) as f32,
            );
        }
        canvas.finish(&mut pixels);
        for pixel in &mut pixels {
            let color = u16::from(pixel[0] >> 3)
                | (u16::from(pixel[1] >> 3) << 5)
                | (u16::from(pixel[2] >> 3) << 10);
            let [low, high] = color.to_le_bytes();
            *pixel = [low, high, 16, 0];
        }
        Self {
            pixels,
            height,
            revision: ui_layer::fresh_pixels_revision(),
        }
    }

    pub fn frame(&self, window: (u32, u32), dpi: f64) -> Option<Frame<'_>> {
        if window.0 == 0 || window.1 == 0 {
            return None;
        }
        static COLORS: OnceLock<Vec<[u8; 4]>> = OnceLock::new();
        let lut = COLORS.get_or_init(|| {
            (0..32768)
                .map(|color| {
                    let rgb = [0, 5, 10].map(|shift| (((color >> shift) & 31) * 255 / 31) as u8);
                    [rgb[0], rgb[1], rgb[2], 255]
                })
                .collect()
        });
        let scale = (2. * dpi as f32)
            .round()
            .clamp(1., 4.)
            .min(window.0 as f32 / (WIDTH + 16) as f32)
            .min(window.1 as f32 / (self.height + 16) as f32);
        let width = WIDTH as f32 * scale;
        let height = self.height as f32 * scale;
        let x = 8. * scale;
        let y = window.1 as f32 - height - 8. * scale;
        Some(Frame {
            grid: None,
            pixels: &self.pixels,
            pixels_revision: Some(self.revision),
            raw_world: &[0],
            world_dims: (1, 1),
            lut,
            layout: Layout {
                rect: [x, y, STRIDE as f32 * scale, HEIGHT as f32 * scale],
                clip: [x, y, width, height],
            },
            world_view: [0., 0., 1., 1.],
        })
    }
}
