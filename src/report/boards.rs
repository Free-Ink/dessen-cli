//! The devices CrossPoint runs on, and the memory each lets an app ask for.

use std::sync::LazyLock;

use serde::Serialize;

use crate::devices;
use crate::report::numbers::bytes;

/// The memory an app links within: `APP_MEM`, 64 KB.
pub const APP_MEMORY: u32 = 64 * 1024;

/// What `dsn new` links an app that requires `psram` within (its
/// `APP_MEM`): 128 KB, one line in its `.cargo/config.toml` to raise, up to
/// what a PSRAM board gives an app ([`ceiling`]).
pub const PSRAM_LINK: u32 = 128 * 1024;

/// The most an app may ask for, on every board: 64 KB less a 4 KB buffer
/// kept free. Apps run on boards without PSRAM; one whose manifest requires
/// `psram` gives them up, and is held to [`ceiling`] instead.
pub const CEILING: u32 = 60 * 1024;

/// What CrossPoint lets an app ask for (`DessenAppActivity::MAX_APP_MEMORY`):
/// 4 MB on a device with PSRAM (`BOARD_HAS_PSRAM`), 128 KB of internal RAM
/// on one without.
pub fn memory_of(psram: bool) -> u32 {
    if psram { 4 * 1024 * 1024 } else { 128 * 1024 }
}

/// The devices dsn knows (`devices.toml`), as the report lists them: one
/// line for each chip, with PSRAM or without, the least memory first.
pub fn boards() -> &'static [Board] {
    static BOARDS: LazyLock<Vec<Board>> = LazyLock::new(|| {
        let mut groups: Vec<(&str, bool, Vec<String>)> = Vec::new();
        for device in devices::listed() {
            let chip = device.chip.as_str();
            match groups
                .iter_mut()
                .find(|(other, psram, _)| *other == chip && *psram == device.psram)
            {
                Some((_, _, titles)) => titles.push(device.title()),
                None => groups.push((chip, device.psram, vec![device.title()])),
            }
        }
        let mut boards: Vec<Board> = groups
            .into_iter()
            .map(|(chip, psram, titles)| Board {
                name: format!(
                    "{} ({chip}, {})",
                    titles.join(", "),
                    if psram { "PSRAM" } else { "no PSRAM" }
                ),
                memory: memory_of(psram),
                psram,
            })
            .collect();
        boards.sort_by_key(|board| board.memory);
        boards
    });
    &BOARDS
}

/// The most an app may ask for: [`CEILING`], or, for an app that requires
/// `psram`, the least that a board with PSRAM hands an app.
pub fn ceiling(requires_psram: bool) -> u32 {
    if !requires_psram {
        return CEILING;
    }
    boards()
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
    pub name: String,
    pub memory: u32,
    pub psram: bool,
}
