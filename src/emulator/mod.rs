//! `dsn run`: the app on a reader's own firmware, in eink-qemu
//! (<https://github.com/serialx/eink-qemu>): its command-line tool
//! ([`desktop`]) when it is installed, else its web page ([`web`]). The app
//! goes onto a copy of the SD card as the firmware finds plugins
//! (`/plugins/<app>/`), and, unless told otherwise, becomes the firmware's
//! Home screen so it opens at boot.

pub mod card;
pub mod crosspoint;
pub mod desktop;
pub mod web;

use std::path::PathBuf;

use clap::ValueEnum;

/// The boards eink-qemu emulates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Board {
    /// Xteink X3: ESP32-C3, keys
    X3,
    /// Xteink X4: ESP32-C3, keys
    X4,
    /// Xteink X4 Pro: ESP32-S3 with PSRAM, touch and three keys
    #[value(name = "x4pro")]
    X4Pro,
    /// BOOX Picco: ESP32-S3 with PSRAM, touch
    Picco,
}

impl Board {
    pub fn name(self) -> &'static str {
        match self {
            Board::X3 => "x3",
            Board::X4 => "x4",
            Board::X4Pro => "x4pro",
            Board::Picco => "picco",
        }
    }
}

/// One run of the firmware with the app on its card.
pub struct Launch {
    pub firmware: PathBuf,
    pub board: Board,
    /// The card to start from; the run uses a copy. None: a blank card.
    pub card: Option<PathBuf>,
    /// Make the app the firmware's Home screen, so it opens at boot.
    pub open_app: bool,
    /// In eink-qemu's window, to use by hand; otherwise headless.
    pub window: bool,
    pub turbo: bool,
    /// eink-qemu steps (`press:confirm`, `shot:NAME`...).
    pub steps: Vec<String>,
}

#[cfg(test)]
mod tests;
