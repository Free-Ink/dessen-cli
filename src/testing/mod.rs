//! Screen tests for dessen apps.
//!
//! An app's walks (scenario files) are run on the dessen runtime compiled into
//! dsn (`crate::runtime`), which draws each screen with `FreeInk`'s own
//! renderer and fonts. These modules read what a session reports, check every
//! frame, compare the last screen of each walk with its golden, and run the
//! hand-written checks. Nothing here draws: a picture is the runtime's.

pub mod checks;
pub mod engine;
pub mod fixtures;
pub mod goldens;
pub mod intent;
pub mod page;
pub mod peaks;
pub mod pictures;
pub mod player;
pub mod request;
pub mod spec;
pub mod text;
pub mod trace;
pub mod workers;
