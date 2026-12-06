//! Screen pictures: reading the runtime's 1-bit PNGs, comparing two with a
//! tolerance, and the diff picture.

use crate::testing::trace::Rect;

/// A picture as one byte a pixel, 1 where there is ink.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ink {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

/// Reads a screen picture: a 1-bit gray PNG, a set bit white, as `FreeInk`'s
/// framebuffer holds it and the runtime writes it.
pub fn decode_gray1(data: &[u8]) -> Result<Ink, String> {
    const MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";
    if !data.starts_with(MAGIC) {
        return Err("not a PNG".into());
    }
    let mut decoder = png::Decoder::new(std::io::Cursor::new(data));
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder
        .read_info()
        .map_err(|_| "a PNG that does not unpack".to_string())?;
    let info = reader.info();
    if info.color_type != png::ColorType::Grayscale || info.bit_depth != png::BitDepth::One {
        return Err("not a 1-bit gray PNG".into());
    }
    let (width, height) = (info.width as usize, info.height as usize);
    if width == 0 || height == 0 || width > 32767 || height > 32767 {
        return Err("a PNG without a size".into());
    }
    let mut raw = vec![0; reader.output_buffer_size().ok_or("a PNG too large")?];
    let frame = reader
        .next_frame(&mut raw)
        .map_err(|_| "a PNG that does not unpack".to_string())?;
    let stride = frame.line_size;
    let mut pixels = vec![0u8; width * height];
    for row in 0..height {
        let bits = &raw[row * stride..];
        for column in 0..width {
            pixels[row * width + column] = u8::from(bits[column / 8] >> (7 - column % 8) & 1 == 0);
        }
    }
    Ok(Ink {
        width,
        height,
        pixels,
    })
}

/// Ink in either picture with no ink within `by` px in the other.
#[derive(Clone, Debug, Default)]
pub struct Mismatch {
    /// `None`: the sizes differ.
    pub count: Option<usize>,
    pub bounds: Rect,
    /// One byte a pixel: 1 where the tolerance broke.
    pub bad: Vec<u8>,
}

/// Every ink pixel grown into a (2 by + 1) square: where a moved pixel may land.
fn spread(picture: &Ink, by: usize) -> Vec<u8> {
    let (width, height) = (picture.width, picture.height);
    let mut wide = vec![0u8; picture.pixels.len()];
    let mut out = vec![0u8; picture.pixels.len()];
    for row in 0..height {
        for column in 0..width {
            if picture.pixels[row * width + column] != 0 {
                wide[row * width + column.saturating_sub(by)
                    ..=row * width + (column + by).min(width - 1)]
                    .fill(1);
            }
        }
    }
    for row in 0..height {
        for near_row in row.saturating_sub(by)..=(row + by).min(height - 1) {
            for column in 0..width {
                out[row * width + column] |= wide[near_row * width + column];
            }
        }
    }
    out
}

/// A pixel coordinate as a rectangle takes it: a picture is at most 32767 px
/// a side.
fn coordinate(pixels: usize) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

/// Compares two pictures; a count of 0 is a match.
pub fn compare(before: &Ink, after: &Ink, by: i32) -> Mismatch {
    let mut mismatch = Mismatch::default();
    if before.width != after.width || before.height != after.height {
        return mismatch;
    }
    mismatch.count = Some(0);
    if before.pixels == after.pixels {
        return mismatch;
    }
    let by = usize::try_from(by).unwrap_or(0);
    let (reach_before, reach_after) = (spread(before, by), spread(after, by));
    mismatch.bad = vec![0; before.pixels.len()];
    let (mut left, mut top, mut right, mut bottom) = (before.width, before.height, 0, 0);
    let mut count = 0;
    for row in 0..before.height {
        for column in 0..before.width {
            let index = row * before.width + column;
            if (after.pixels[index] != 0 && reach_before[index] == 0)
                || (before.pixels[index] != 0 && reach_after[index] == 0)
            {
                mismatch.bad[index] = 1;
                count += 1;
                (left, top, right, bottom) = (
                    left.min(column),
                    top.min(row),
                    right.max(column),
                    bottom.max(row),
                );
            }
        }
    }
    if count > 0 {
        mismatch.bounds = Rect::new(
            coordinate(left),
            coordinate(top),
            coordinate(right - left + 1),
            coordinate(bottom - top + 1),
        );
    }
    mismatch.count = Some(count);
    mismatch
}

/// Ink in both black, only in the golden light blue, only now grey, and what
/// broke the tolerance red: an RGB PNG.
pub fn diff_picture(golden: &Ink, now: &Ink, bad: &[u8]) -> Vec<u8> {
    const RED: [u8; 3] = [0xe0, 0x20, 0x20];
    const BLACK: [u8; 3] = [0, 0, 0];
    const BLUE: [u8; 3] = [0x90, 0xb8, 0xf0];
    const GREY: [u8; 3] = [0x90, 0x90, 0x90];
    const WHITE: [u8; 3] = [0xff, 0xff, 0xff];
    let mut rgb = Vec::with_capacity(golden.pixels.len() * 3);
    for index in 0..golden.pixels.len() {
        let colour = match (
            bad[index] != 0,
            golden.pixels[index] != 0,
            now.pixels[index] != 0,
        ) {
            (true, _, _) => RED,
            (false, true, true) => BLACK,
            (false, true, false) => BLUE,
            (false, false, true) => GREY,
            (false, false, false) => WHITE,
        };
        rgb.extend_from_slice(&colour);
    }
    let mut out = Vec::new();
    {
        let width = u32::try_from(golden.width).expect("a picture's width fits a PNG");
        let height = u32::try_from(golden.height).expect("a picture's height fits a PNG");
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("a PNG header in memory");
        writer.write_image_data(&rgb).expect("a PNG in memory");
    }
    out
}

#[cfg(test)]
pub(crate) mod tests;
