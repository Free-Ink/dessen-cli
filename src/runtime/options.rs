//! One run's world: the image, the panel, the board, the clock and seed, and
//! whether to draw pictures or measure memory.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The clock the screen tests and the peaks see: 2025-11-24 16:00 UTC, a Monday.
pub const NOW: i64 = 1_764_000_000;
/// The random numbers the screen tests and the peaks see.
pub const SEED: u32 = 7;

/// One run's world. [`Options::new`] gives the screen tests' defaults.
#[derive(Clone, Debug)]
pub struct Options {
    /// The app's `.bin`.
    pub image: PathBuf,
    /// The panel's safe area, in pixels: 1 to 32767 each way.
    pub width: u16,
    pub height: u16,
    /// What the board has.
    pub board: Board,
    /// The manifest whose `"requires"` the board must meet; `None`: a
    /// `manifest.json` beside the image, if there is one.
    pub manifest: Option<PathBuf>,
    /// The random numbers' seed; 0 takes the operating system's randomness.
    pub seed: u32,
    /// The clock, stopped, in Unix seconds; negative: `DESSEN_NOW` or the
    /// real clock.
    pub now: i64,
    /// The app's storage; `None`: no storage.
    pub fs_root: Option<PathBuf>,
    /// Network fixtures, as `DESSEN_NET_ROOT`.
    pub net_root: Option<PathBuf>,
    /// Draw through FreeInk's framebuffer with its fonts, as the screen tests
    /// do: pictures ([`Session::png`]) and real text metrics. Off, text is
    /// measured as the plain runner (`dessen app.bin`) measures it, 8 by 16
    /// pixels a character, and there are no pictures.
    pub pictures: bool,
    /// Give every book a stand-in cover (`dsn_book_cover`); off, a book has none.
    pub covers: bool,
    /// Paint memory before the run, to measure the app's peaks
    /// ([`Session::peaks`]).
    pub paint: Option<Paint>,
}

impl Options {
    /// The screen tests' world: 800×480, touch, buttons and PSRAM (as an X4
    /// Pro, so an app that requires `psram` runs), seed 7, the clock
    /// stopped at 1764000000 (2025-11-24 16:00 UTC), pictures, no storage, no
    /// covers.
    pub fn new(image: impl Into<PathBuf>) -> Options {
        Options {
            image: image.into(),
            width: 800,
            height: 480,
            board: Board {
                touch: true,
                buttons: true,
                psram: true,
            },
            manifest: None,
            seed: 7,
            now: 1_764_000_000,
            fs_root: None,
            net_root: None,
            pictures: true,
            covers: false,
            paint: None,
        }
    }
}

/// What a board has, for the manifest's `"requires"`: PSRAM lets an app that
/// requires `psram` run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Board {
    pub touch: bool,
    pub buttons: bool,
    pub psram: bool,
}

/// The areas painted before a run, as the runner's `DESSEN_PAINT="<heap
/// start> <heap length> <stack start>"`: the heap arena, and the stack from
/// its start to the top of the app's memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paint {
    pub heap_start: u32,
    pub heap_length: u32,
    pub stack_start: u32,
}

/// How far the app wrote into the painted areas, as the runner's `MEASURE
/// heap <heap> stack <stack> free <free>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Peaks {
    /// Bytes of the heap arena used, up to the highest one written.
    pub heap: u32,
    /// Bytes of stack used, down to the lowest one written.
    pub stack: u32,
    /// Bytes of the stack area never touched.
    pub free: u32,
}
