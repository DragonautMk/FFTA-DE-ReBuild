//! PNG files of the asset folders. Pictures are exported with a color table; any ordinary
//! PNG is accepted back, because many editors save true color.
use gba_core::rom_data::portrait_assets::Image;
use std::collections::HashMap;
use std::io::Cursor;

/// Large enough for any picture of the game, small enough to refuse a wrong file at once.
const MAX_SIDE: u32 = 4096;
const OPAQUE: u8 = 128;

pub fn encode(image: &Image) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width as u32, image.height as u32);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_palette(image.colors.concat());
    encoder.set_trns(vec![0u8]);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&image.pixels).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(bytes)
}

pub fn decode_party(bytes: &[u8]) -> Result<Image, String> {
    let image = decode_indexed(bytes)?;
    gba_core::rom_data::clan_roster_assets::encode_party_image(&image)?;
    Ok(image)
}

pub fn decode_indexed(bytes: &[u8]) -> Result<Image, String> {
    let reader = png::Decoder::new(Cursor::new(bytes)).read_info().map_err(|error| error.to_string())?;
    let info = reader.info();
    if info.color_type != png::ColorType::Indexed
        || !info.trns.as_deref().and_then(|colors| colors.first()).is_some_and(|&a| a < OPAQUE)
    {
        return Err("Expected an indexed PNG with transparent index 0".into());
    }
    decode(bytes)
}

pub fn decode(bytes: &[u8]) -> Result<Image, String> {
    let open = |transformations| {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(transformations);
        let reader = decoder.read_info().map_err(|e| format!("not a readable PNG: {e}"))?;
        let info = reader.info();
        if info.width > MAX_SIDE || info.height > MAX_SIDE {
            return Err(format!("{}x{} pixels is too large", info.width, info.height));
        }
        Ok(reader)
    };
    let mut reader = open(png::Transformations::IDENTITY)?;
    let info = reader.info();
    let (width, height) = (info.width as usize, info.height as usize);
    if info.color_type == png::ColorType::Indexed {
        let table = info.palette.as_deref().ok_or("the PNG has no color table")?;
        let colors: Vec<[u8; 3]> = table.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        let trns = info.trns.as_deref().unwrap_or(&[]).to_vec();
        let depth = info.bit_depth as usize;
        let mut rows = vec![0; reader.output_buffer_size().ok_or("the picture is too large")?];
        let line = reader.next_frame(&mut rows).map_err(|e| e.to_string())?.line_size;
        let mut pixels: Vec<u8> = (0..width * height)
            .map(|i| {
                let (x, y) = (i % width, i / width);
                let byte = rows[y * line + x * depth / 8];
                byte >> (8 - depth - x * depth % 8) & (0xff >> (8 - depth))
            })
            .collect();
        let clear = |v: u8| trns.get(usize::from(v)).is_some_and(|alpha| *alpha < OPAQUE);
        // Number 0 means transparent, so a table that draws with it is matched by color below.
        if clear(0) || !pixels.contains(&0) {
            pixels.iter_mut().filter(|v| clear(**v)).for_each(|v| *v = 0);
            return Ok(Image { width, height, colors, pixels });
        }
    }
    let mut reader = open(png::Transformations::EXPAND | png::Transformations::STRIP_16)?;
    let mut samples = vec![0; reader.output_buffer_size().ok_or("the picture is too large")?];
    let frame = reader.next_frame(&mut samples).map_err(|e| e.to_string())?;
    let channels = frame.color_type.samples();
    let mut colors = vec![[0; 3]];
    let mut numbers = HashMap::new();
    let mut pixels = Vec::with_capacity(width * height);
    for pixel in samples[..frame.buffer_size()].chunks_exact(channels) {
        let (color, alpha) = match *pixel {
            [grey] => ([grey; 3], 255),
            [grey, alpha] => ([grey; 3], alpha),
            [red, green, blue] => ([red, green, blue], 255),
            [red, green, blue, alpha] => ([red, green, blue], alpha),
            _ => return Err("unsupported PNG color type".into()),
        };
        pixels.push(if alpha < OPAQUE {
            0
        } else {
            let next = colors.len();
            let number = *numbers.entry(color).or_insert(next);
            if number == next {
                colors.push(color);
            }
            u8::try_from(number).map_err(|_| "the picture has more than 255 colors")?
        });
    }
    Ok(Image { width, height, colors, pixels })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Image {
        Image { width: 3, height: 2, colors: vec![[0; 3], [255, 0, 0], [0, 0, 255]], pixels: vec![0, 1, 2, 2, 1, 0] }
    }
    fn png(color: png::ColorType, depth: png::BitDepth, table: Option<&[u8]>, data: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, 3, 2);
        encoder.set_color(color);
        encoder.set_depth(depth);
        if let Some(table) = table {
            encoder.set_palette(table.to_vec());
        }
        encoder.write_header().unwrap().write_image_data(data).unwrap();
        bytes
    }

    #[test]
    fn pictures_survive_a_round_trip_and_true_color_editors() {
        assert_eq!(decode(&encode(&sample()).unwrap()), Ok(sample()));
        // The same picture as RGBA, with invisible color under the transparent pixels.
        let rgba: Vec<u8> = sample()
            .pixels
            .iter()
            .flat_map(|&v| [[9, 9, 9, 0], [255, 0, 0, 255], [0, 0, 255, 255]][usize::from(v)])
            .collect();
        assert_eq!(decode(&png(png::ColorType::Rgba, png::BitDepth::Eight, None, &rgba)), Ok(sample()));
    }

    #[test]
    fn packed_tables_and_opaque_first_colors_are_read() {
        let table = [1, 1, 1, 255, 0, 0, 0, 0, 255];
        // Two bits per pixel: 1 1 2 / 2 1 1, then a row that draws with number 0.
        let image = decode(&png(png::ColorType::Indexed, png::BitDepth::Two, Some(&table), &[0x58, 0x94])).unwrap();
        assert_eq!(image.pixels, [1, 1, 2, 2, 1, 1]);
        let image = decode(&png(png::ColorType::Indexed, png::BitDepth::Two, Some(&table), &[0x18, 0x94])).unwrap();
        assert_eq!((image.pixels, image.colors[1]), (vec![1, 2, 3, 3, 2, 2], [1, 1, 1]));
        assert!(decode(b"GIF89a").unwrap_err().contains("not a readable PNG"));
    }
}
