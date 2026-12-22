//! `dsn run`: the app on a reader's own firmware, in eink-qemu
//! (<https://github.com/serialx/eink-qemu>): its command-line tool
//! ([`desktop`]) when it is installed, else its web page ([`web`]). The app
//! goes onto a copy of the SD card as the firmware finds plugins
//! (`/plugins/<app>/`), and, unless told otherwise, becomes the firmware's
//! Home screen so it opens at boot.

pub mod apps;
pub mod card;
pub mod crosspoint;
pub mod desktop;
pub mod web;

use std::path::PathBuf;

use clap::ValueEnum;

/// The readers dsn knows: the ones eink-qemu emulates, and the ones
/// `dsn flash` writes but eink-qemu has no machine for.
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
    /// EEGOREAD A4: ESP32-S3 with PSRAM (flash only: eink-qemu has no A4)
    #[value(name = "eego_a4")]
    EegoA4,
    /// Sticky: ESP32-S3 with PSRAM (flash only: eink-qemu has no Sticky)
    Sticky,
}

impl Board {
    pub fn name(self) -> &'static str {
        match self {
            Board::X3 => "x3",
            Board::X4 => "x4",
            Board::X4Pro => "x4pro",
            Board::Picco => "picco",
            Board::EegoA4 => "eego_a4",
            Board::Sticky => "sticky",
        }
    }

    /// What the board gives an app, for the manifest's `requires`: every
    /// CrossPoint board delivers buttons (`hasButtons` is always on); touch
    /// and PSRAM as its build has them (`platformio.ini`, `BoardConfig.h`).
    pub fn has(self) -> crate::runtime::options::Board {
        let large = !matches!(self, Board::X3 | Board::X4);
        crate::runtime::options::Board {
            touch: large,
            buttons: true,
            psram: large,
        }
    }

    /// Whether eink-qemu has a machine for it (`--machine`, the page's `device`).
    pub fn emulated(self) -> bool {
        matches!(self, Board::X3 | Board::X4 | Board::X4Pro | Board::Picco)
    }
}

/// One run of the firmware with the app on its card.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is what dsn run was asked for"
)]
pub struct Launch {
    pub firmware: PathBuf,
    pub board: Board,
    /// The card to start from; the run uses a copy. None: a blank card.
    pub card: Option<PathBuf>,
    /// The app made the firmware's Home screen, so it opens at boot: its
    /// name on the card. None: open it from the Plugins menu.
    pub home: Option<String>,
    /// In eink-qemu's window, to use by hand; otherwise headless.
    pub window: bool,
    pub turbo: bool,
    /// Wi-Fi on, with eink-qemu's network saved on the card so
    /// `wifi_connect` joins it.
    pub wifi: bool,
    /// eink-qemu steps (`press:confirm`, `shot:NAME`...).
    pub steps: Vec<String>,
}

#[cfg(test)]
mod tests;
