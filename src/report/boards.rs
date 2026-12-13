//! The boards CrossPoint runs on, and the memory each lets an app ask for.

use serde::Serialize;

use crate::report::numbers::bytes;
/// The memory an app links within: `APP_MEM`, 64 KB.
pub const APP_MEMORY: u32 = 64 * 1024;

/// The most an app may ask for, on every board: 64 KB less a 4 KB buffer
/// kept free. Apps run on boards without PSRAM; one whose manifest requires
/// `psram` gives them up, and is held to [`ceiling`] instead.
pub const CEILING: u32 = 60 * 1024;

/// The boards CrossPoint runs on, from its `platformio.ini` on the dessen
/// branch: `memory` is `DessenAppActivity::MAX_APP_MEMORY`, 128 KB of
/// internal RAM on the ESP32-C3 and 4 MB on every ESP32-S3, whose board
/// definition (`esp32-s3-devkitc1-n16r8`) sets `BOARD_HAS_PSRAM`.
pub const BOARDS: [Board; 2] = [
    Board {
        name: "X3, X4 (ESP32-C3, no PSRAM)",
        memory: 128 * 1024,
        psram: false,
    },
    Board {
        name: "X4 Pro, X4C, Sticky, Paper Mono, Metalio, EEGO A4, Picco (ESP32-S3, PSRAM)",
        memory: 4 * 1024 * 1024,
        psram: true,
    },
];

/// The most an app may ask for: [`CEILING`], or, for an app that requires
/// `psram`, the least that a board with PSRAM hands an app.
pub fn ceiling(requires_psram: bool) -> u32 {
    if !requires_psram {
        return CEILING;
    }
    BOARDS
        .iter()
        .filter(|board| board.psram)
        .map(|board| board.memory)
        .min()
        .unwrap_or(CEILING)
}

/// Where [`ceiling`] comes from, for a sentence: "over the {}".
pub fn ceiling_words(requires_psram: bool) -> String {
    if requires_psram {
        format!("{} a PSRAM board gives an app", bytes(ceiling(true)))
    } else {
        format!("{} ceiling of every board", bytes(CEILING))
    }
}

#[derive(Serialize)]
pub struct Board {
    pub name: &'static str,
    pub memory: u32,
    pub psram: bool,
}
