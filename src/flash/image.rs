//! What an ESP32 image says about itself: its first byte is 0xE9, and the
//! chip it is built for is the 16-bit id at byte 12 of its header. The
//! bootloader and the app both start with that header.

use anyhow::{Result, bail};

use crate::emulator::Board;

/// The byte every ESP32 image starts with.
pub const MAGIC: u8 = 0xE9;

/// The chips of the readers `dsn flash` writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chip {
    C3,
    S3,
}

impl Chip {
    /// The chip in a board.
    pub fn of(board: Board) -> Chip {
        match board {
            Board::X3 | Board::X4 => Chip::C3,
            Board::X4Pro | Board::Picco | Board::EegoA4 | Board::Sticky => Chip::S3,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Chip::C3 => "ESP32-C3",
            Chip::S3 => "ESP32-S3",
        }
    }

    /// The id an image's header names it by.
    fn id(self) -> u16 {
        match self {
            Chip::C3 => 5,
            Chip::S3 => 9,
        }
    }
}

/// espflash's name for a chip (`esp32s3`) as Espressif writes it (`ESP32-S3`).
pub fn chip_label(name: &str) -> String {
    let upper = name.to_ascii_uppercase();
    match upper.strip_prefix("ESP32") {
        Some(rest) if !rest.is_empty() => format!("ESP32-{rest}"),
        _ => upper,
    }
}

/// Checks that `bytes`, the image called `what`, is an ESP32 image built for
/// `chip`.
pub fn check(bytes: &[u8], what: &str, chip: Chip) -> Result<()> {
    if bytes.len() < 24 || bytes[0] != MAGIC {
        bail!("{what} is not an ESP32 image (it does not start with 0xE9)");
    }
    let id = u16::from_le_bytes([bytes[12], bytes[13]]);
    if id != chip.id() {
        bail!(
            "{what} is built for {}, not the {} this board has",
            chip_name(id),
            chip.name()
        );
    }
    Ok(())
}

/// The chip an image header's id names, as Espressif names it.
fn chip_name(id: u16) -> String {
    match id {
        0 => "the ESP32".to_string(),
        2 => "the ESP32-S2".to_string(),
        5 => "the ESP32-C3".to_string(),
        9 => "the ESP32-S3".to_string(),
        12 => "the ESP32-C2".to_string(),
        13 => "the ESP32-C6".to_string(),
        16 => "the ESP32-H2".to_string(),
        18 => "the ESP32-P4".to_string(),
        other => format!("chip {other}"),
    }
}

/// What an app image says it is: its `esp_app_desc_t`, right after the
/// image header and the first segment's header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDescription {
    pub project: String,
    pub version: String,
    pub date: String,
    pub time: String,
    pub idf: String,
}

impl AppDescription {
    const OFFSET: usize = 32;
    const MAGIC: u32 = 0xABCD_5432;

    /// The description in an app image's first bytes, if it has one.
    pub fn read(image: &[u8]) -> Option<AppDescription> {
        let desc = image.get(Self::OFFSET..Self::OFFSET + 144)?;
        if u32::from_le_bytes([desc[0], desc[1], desc[2], desc[3]]) != Self::MAGIC {
            return None;
        }
        let text = |start: usize, length: usize| {
            let field = &desc[start..start + length];
            let end = field.iter().position(|byte| *byte == 0).unwrap_or(length);
            String::from_utf8_lossy(&field[..end]).trim().to_string()
        };
        Some(AppDescription {
            version: text(16, 32),
            project: text(48, 32),
            time: text(80, 16),
            date: text(96, 16),
            idf: text(112, 32),
        })
    }
}

impl std::fmt::Display for AppDescription {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let date = self.date.split_whitespace().collect::<Vec<_>>().join(" ");
        write!(
            formatter,
            "{} {}, built {date} {}, ESP-IDF {}",
            self.project,
            self.version,
            self.time,
            self.idf.trim_start_matches('v')
        )
    }
}

/// How long the image at the start of a slot is, from its header and its
/// segments' headers: what the slot holds, not the slot's size.
/// `read(offset, length)` reads the slot; `None` when the slot holds no
/// image, or one that runs past `limit`.
pub fn stored_length(mut read: impl FnMut(u32, u32) -> Option<Vec<u8>>, limit: u32) -> Option<u32> {
    const HEADER: u32 = 24;
    const SEGMENT_HEADER: u32 = 8;
    const HASH: u32 = 32;
    let header = read(0, HEADER)?;
    if header.len() < HEADER as usize || header[0] != MAGIC {
        return None;
    }
    let segments = header[1];
    let hash_appended = header[23] == 1;
    let mut offset = HEADER;
    for _ in 0..segments {
        let segment = read(offset, SEGMENT_HEADER)?;
        let length = u32::from_le_bytes(segment.get(4..8)?.try_into().ok()?);
        offset = offset.checked_add(SEGMENT_HEADER)?.checked_add(length)?;
        if offset > limit {
            return None;
        }
    }
    // The checksum byte ends a 16-byte block; the SHA-256 follows it.
    let mut length = (offset + 16) & !15;
    if hash_appended {
        length += HASH;
    }
    (length <= limit).then_some(length)
}
