//! How much of its heap and stack an app really uses: the runtime fills both
//! with a pattern, runs the app with keys, and reports how far the app wrote
//! into each (as dessen's runner does with `DESSEN_PAINT`).

use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::report::footprint::Footprint;
use crate::report::numbers::bytes;
use crate::runtime::answer::State;
use crate::runtime::options::{NOW, Options, Paint, SEED};
use crate::runtime::session::Session;

/// What the arena of `dessen::heap!` keeps for itself after its bytes: the
/// free list's state, in the last 16 bytes of `Heap` (dessen's
/// `sdk/rust/src/heap.rs`, `repr(C)`).
const HEAP_BOOKKEEPING: u32 = 16;

/// Keys the app is run with when none are given: next, confirm, previous,
/// back (dessen-apps' tools/peaks.sh).
pub const DEFAULT_KEYS: &str = "nnnccnnppb";

/// The screens measured: the common portrait one and the largest.
pub const SIZES: [&str; 2] = ["480x800", "1072x1448"];

#[derive(Serialize)]
pub struct Peak {
    pub size: String,
    pub heap: u32,
    pub stack: u32,
    /// Stack never touched: how much more it could have gone down.
    pub stack_spare: u32,
}

/// Runs the image once per screen size with `keys` as its input, in the
/// screen tests' world (the clock, the seed, FreeInk's fonts), and reads how
/// far it wrote into its heap and stack.
pub fn measure(
    image: &Path,
    manifest: &Path,
    footprint: &Footprint,
    keys: &str,
) -> Result<Vec<Peak>> {
    let paint = paint(footprint);
    SIZES
        .iter()
        .map(|size| measure_at(image, manifest, paint, keys, size))
        .collect()
}

/// What to paint before a run of this build: the arena of `dessen::heap!`
/// (without the free list's state after it), and the stack's room.
pub fn paint(footprint: &Footprint) -> Paint {
    let (heap_start, heap_length) = footprint
        .heap
        .map_or((footprint.end_of_zeroed, 0), |arena| {
            (arena.address, arena.size.saturating_sub(HEAP_BOOKKEEPING))
        });
    Paint {
        heap_start,
        heap_length,
        stack_start: footprint.end_of_zeroed,
    }
}

/// The bytes the heap of `dessen::heap!` can hand out, when there is one.
pub fn heap_room(footprint: &Footprint) -> Option<u32> {
    footprint
        .heap
        .map(|arena| arena.size.saturating_sub(HEAP_BOOKKEEPING))
}

fn measure_at(image: &Path, manifest: &Path, paint: Paint, keys: &str, size: &str) -> Result<Peak> {
    let (width, height) = size
        .split_once('x')
        .and_then(|(width, height)| Some((width.parse().ok()?, height.parse().ok()?)))
        .with_context(|| format!("{size} is not WIDTHxHEIGHT"))?;
    let mut options = Options::new(image);
    options.width = width;
    options.height = height;
    options.manifest = manifest.is_file().then(|| manifest.to_path_buf());
    options.seed = SEED;
    options.now = NOW;
    options.paint = Some(paint);
    let (mut session, started) = Session::open(&options)?;
    if let State::Failed(status) = started.state {
        bail!(
            "the app did not start at {size} ({status}): {}",
            started.error.unwrap_or_default()
        );
    }
    session.events(keys);
    let peaks = session
        .peaks()
        .with_context(|| format!("the runtime measured nothing at {size}"))?;
    Ok(Peak {
        size: size.to_string(),
        heap: peaks.heap,
        stack: peaks.stack,
        stack_spare: peaks.free,
    })
}

pub fn text(peaks: &[Peak], footprint: &Footprint, keys: &str) -> String {
    let heap = heap_room(footprint);
    let mut text = format!("\n  peaks, run with the keys {keys}\n");
    for peak in peaks {
        let heap_part = match heap {
            Some(arena) => format!("heap {} of {}", bytes(peak.heap), bytes(arena)),
            None => "no dessen::heap!".to_string(),
        };
        let _ = writeln!(
            text,
            "    {:<10} {heap_part}, stack {} of {}",
            peak.size,
            bytes(peak.stack),
            bytes(footprint.stack)
        );
    }
    text
}
