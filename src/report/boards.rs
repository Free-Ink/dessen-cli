//! The boards CrossPoint runs on, and the memory each lets an app ask for.

use serde::Serialize;
/// The memory an app links within: `APP_MEM`, 64 KB.
pub const APP_MEMORY: u32 = 64 * 1024;

/// The most an app may ask for, on every board: 64 KB less a 4 KB buffer
/// kept free. Apps must run on boards without PSRAM, and there is no asking
/// for more.
pub const CEILING: u32 = 60 * 1024;

/// The boards CrossPoint runs on (`DessenAppActivity`): `memory` is what the
/// firmware would hand an app, but every app stays within [`CEILING`].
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
