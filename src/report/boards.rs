//! The boards CrossPoint runs on, and the memory each lets an app ask for.

use serde::Serialize;
/// The memory every dessen app gets unless it asks for more; dessen's apps
/// stay within it.
pub const APP_MEMORY: u32 = 64 * 1024;

/// What the firmware lets an app ask for, per kind of board
/// (`DessenAppActivity` in CrossPoint).
pub const BOARDS: [Board; 2] = [
    Board {
        name: "X3, X4 (ESP32-C3, no PSRAM)",
        memory: 128 * 1024,
        psram: false,
    },
    Board {
        name: "X4 Pro, Picco (PSRAM)",
        memory: 4 * 1024 * 1024,
        psram: true,
    },
];

#[derive(Serialize)]
pub struct Board {
    pub name: &'static str,
    pub memory: u32,
    pub psram: bool,
}
