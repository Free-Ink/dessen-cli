//! The app's icon: a PNG beside the manifest, named by `"icon"`. A reader's
//! panel is black, white and a few greys, so the icon is too, at one size.
//! dsn build copies it into the card folder; the firmware does not draw it
//! yet.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value};

use crate::findings::Findings;

/// An icon's width and height, in pixels.
pub const ICON_SIZE: u32 = 64;

/// The most greys a panel shows: black, white and two between.
pub const MOST_SHADES: usize = 4;

/// The largest picture `read` unpacks; a larger one is only measured.
const LARGEST_READ: u32 = 1024;

/// What the icon's pixels hold.
#[derive(Debug, PartialEq, Eq)]
pub struct Icon {
    pub width: u32,
    pub height: u32,
    /// A pixel whose red, green and blue differ.
    pub has_colour: bool,
    /// A pixel that is not fully opaque.
    pub has_transparency: bool,
    /// How many different greys the pixels have.
    pub shades: usize,
}

/// Decodes a PNG into what the rules look at.
pub fn read(png: &[u8]) -> Result<Icon, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|problem| problem.to_string())?;
    let (width, height) = (reader.info().width, reader.info().height);
    if width > LARGEST_READ || height > LARGEST_READ {
        // Wrong whatever its pixels hold; not worth unpacking.
        return Ok(Icon {
            width,
            height,
            has_colour: false,
            has_transparency: false,
            shades: 0,
        });
    }
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("the PNG is too large")?];
    let frame = reader
        .next_frame(&mut pixels)
        .map_err(|problem| problem.to_string())?;
    let channels = frame.color_type.samples();
    let mut icon = Icon {
        width: frame.width,
        height: frame.height,
        has_colour: false,
        has_transparency: false,
        shades: 0,
    };
    let mut greys = BTreeSet::new();
    for pixel in pixels[..frame.buffer_size()].chunks_exact(channels) {
        let (colour, alpha) = match pixel {
            [grey] => ([*grey; 3], 255),
            [grey, alpha] => ([*grey; 3], *alpha),
            [red, green, blue] => ([*red, *green, *blue], 255),
            [red, green, blue, alpha] => ([*red, *green, *blue], *alpha),
            _ => return Err(format!("a PNG pixel of {channels} samples")),
        };
        icon.has_colour |= colour[0] != colour[1] || colour[1] != colour[2];
        icon.has_transparency |= alpha != 255;
        greys.insert(colour[0]);
    }
    icon.shades = greys.len();
    Ok(icon)
}

/// `"icon"`, if present: a PNG file name beside the manifest, in `folder`.
pub(super) fn check(
    name: &str,
    entries: &Map<String, Value>,
    folder: &Path,
    findings: &mut Findings,
) {
    let Some(icon) = entries.get("icon") else {
        return;
    };
    let Some(file) = icon.as_str().filter(|file| is_file_name(file)) else {
        findings.error(
            format!("{name}: \"icon\" is not a PNG's file name"),
            format!(
                r#"write it as "icon": "icon.png", a file beside {name} (the card keeps them side by side)"#
            ),
        );
        return;
    };
    let Ok(bytes) = std::fs::read(folder.join(file)) else {
        findings.error(
            format!("{name}: the icon, {file}, is not beside it"),
            format!("a {ICON_SIZE}×{ICON_SIZE} PNG, black, white and greys"),
        );
        return;
    };
    let icon = match read(&bytes) {
        Ok(icon) => icon,
        Err(problem) => {
            findings.error(
                format!("{name}: the icon, {file}, is not a PNG: {problem}"),
                format!("a {ICON_SIZE}×{ICON_SIZE} PNG, black, white and greys"),
            );
            return;
        }
    };
    let mut good = true;
    if (icon.width, icon.height) != (ICON_SIZE, ICON_SIZE) {
        good = false;
        findings.error(
            format!("{file} is {}×{}", icon.width, icon.height),
            format!("an icon is {ICON_SIZE}×{ICON_SIZE} pixels"),
        );
    }
    if icon.has_colour {
        good = false;
        findings.error(
            format!("{file} has colour"),
            "a reader's panel shows black, white and greys only: draw the icon in them",
        );
    }
    if icon.has_transparency {
        good = false;
        findings.warn(
            format!("{file} has transparent pixels"),
            "paper has nothing to show through: make them white",
        );
    }
    if icon.shades > MOST_SHADES {
        good = false;
        findings.warn(
            format!("{file} has {} shades of grey", icon.shades),
            format!(
                "a panel shows {MOST_SHADES} at most (black, white and two greys): \
                 the others will look like their neighbours"
            ),
        );
    }
    if good {
        findings.good(format!("{name}: icon {file}"));
    }
}

/// A plain file name ending in `.png`: no folders, nothing hidden.
pub fn is_file_name(file: &str) -> bool {
    Path::new(file)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
        && !file.starts_with('.')
        && !file.contains(['/', '\\'])
}
