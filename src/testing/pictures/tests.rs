use crate::testing::pictures::{Ink, compare, decode_gray1, diff_picture};
use crate::testing::trace::Rect;

pub fn picture(width: usize, height: usize, ink: &[(usize, usize)]) -> Ink {
    let mut picture = Ink {
        width,
        height,
        pixels: vec![0; width * height],
    };
    for &(column, row) in ink {
        picture.pixels[row * width + column] = 1;
    }
    picture
}

/// A 1-bit gray PNG, as the runtime writes one.
pub fn gray1(width: u32, height: u32, rows: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::One);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(rows)
        .unwrap();
    out
}

#[test]
fn a_pixel_moved_within_the_tolerance_matches() {
    assert_eq!(
        compare(&picture(8, 8, &[(3, 3)]), &picture(8, 8, &[(4, 4)]), 1).count,
        Some(0)
    );
}

#[test]
fn a_pixel_moved_beyond_it_does_not_and_says_where() {
    let mismatch = compare(&picture(8, 8, &[(1, 1)]), &picture(8, 8, &[(4, 5)]), 1);
    assert_eq!(mismatch.count, Some(2));
    assert_eq!(mismatch.bounds, Rect::new(1, 1, 4, 5));
}

#[test]
fn a_picture_of_another_size() {
    assert_eq!(
        compare(&picture(8, 8, &[]), &picture(8, 9, &[]), 1).count,
        None
    );
}

#[test]
fn a_png_reads_back_as_encoded() {
    let rows = [0xff, 0xff, 0x7f, 0xff, 0xfe, 0xff]; // 9 px wide, 3 rows: ink at 0,1 and 7,2
    assert_eq!(
        decode_gray1(&gray1(9, 3, &rows)).unwrap(),
        picture(9, 3, &[(0, 1), (7, 2)])
    );
    assert_eq!(decode_gray1(&[1, 2, 3]).unwrap_err(), "not a PNG");
}

#[test]
fn the_diff_picture_colours() {
    let (golden, now) = (
        picture(2, 2, &[(0, 0), (1, 0)]),
        picture(2, 2, &[(0, 0), (0, 1)]),
    );
    let png = diff_picture(&golden, &now, &[0, 0, 1, 0]);
    let mut reader = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .unwrap();
    let mut rgb = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut rgb).unwrap();
    assert_eq!(
        &rgb[..12],
        &[
            0, 0, 0, 0x90, 0xb8, 0xf0, 0xe0, 0x20, 0x20, 0xff, 0xff, 0xff
        ]
    );
}

#[test]
fn two_px_to_the_side_is_beyond_one_px_of_tolerance_either_way() {
    assert_eq!(
        compare(&picture(8, 8, &[(3, 3)]), &picture(8, 8, &[(5, 3)]), 1).count,
        Some(2)
    );
    assert_eq!(
        compare(&picture(8, 8, &[(5, 3)]), &picture(8, 8, &[(3, 3)]), 1).count,
        Some(2)
    );
}
