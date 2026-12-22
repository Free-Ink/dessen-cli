//! One app run: opened, driven with events, asked for its picture and peaks.

use std::ffi::CString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::runtime::answer::{Answer, Error, State};
use crate::runtime::ffi;
use crate::runtime::options::{Options, Peaks};

/// Whether a session is alive in this process.
pub(super) static LIVE: AtomicBool = AtomicBool::new(false);

/// The claim on [`LIVE`], given up when dropped.
pub(super) struct Live;

impl Live {
    fn claim() -> Result<Live, Error> {
        LIVE.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| Live)
            .map_err(|_| Error::Busy)
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        LIVE.store(false, Ordering::Release);
    }
}

/// One app run. At most one is alive in a process.
pub struct Session {
    // Dropped before `_live`, so the next session opens only once this one
    // is gone.
    pub(super) handle: ffi::Handle,
    pub(super) shown: usize,
    pub(super) _live: Live,
}

impl fmt::Debug for Session {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Session")
            .field("shown", &self.shown)
            .field("state", &self.state())
            .finish_non_exhaustive()
    }
}

pub(super) fn c_path(path: &Path) -> Result<CString, Error> {
    #[cfg(unix)]
    let bytes = std::os::unix::ffi::OsStrExt::as_bytes(path.as_os_str()).to_vec();
    #[cfg(not(unix))]
    let bytes = path
        .to_str()
        .ok_or_else(|| Error::Path(path.to_path_buf()))?
        .as_bytes()
        .to_vec();
    CString::new(bytes).map_err(|_| Error::Path(path.to_path_buf()))
}

pub(super) fn optional_c_path(path: Option<&PathBuf>) -> Result<Option<CString>, Error> {
    path.map(|path| c_path(path)).transpose()
}

pub(super) fn pixels(width: u16, height: u16) -> Result<(i16, i16), Error> {
    match (i16::try_from(width), i16::try_from(height)) {
        (Ok(across), Ok(down)) if across > 0 && down > 0 => Ok((across, down)),
        _ => Err(Error::Size { width, height }),
    }
}

impl Session {
    /// Loads the app and runs it until it waits for input; the answer is what
    /// it drew so far. A bad image or manifest, or a board that cannot drive
    /// the app, is a session in [`State::Failed`], not an error.
    ///
    /// # Errors
    ///
    /// [`Error::Busy`] while another session is alive, [`Error::Path`] or
    /// [`Error::Size`] for options the runner cannot take,
    /// [`Error::PaintOutsideMemory`] for a paint beyond the app's memory, and
    /// [`Error::Open`] when the runner could not make the session.
    pub fn open(options: &Options) -> Result<(Session, Answer), Error> {
        let (width, height) = pixels(options.width, options.height)?;
        let strings = ffi::OptionStrings {
            image: c_path(&options.image)?,
            manifest: optional_c_path(options.manifest.as_ref())?,
            fs_root: optional_c_path(options.fs_root.as_ref())?,
            net_root: optional_c_path(options.net_root.as_ref())?,
        };
        let mut raw = ffi::RawOptions {
            image: std::ptr::null(),
            manifest: std::ptr::null(),
            fs_root: std::ptr::null(),
            net_root: std::ptr::null(),
            now: options.now,
            seed: options.seed,
            width,
            height,
            has_touch: options.board.touch.into(),
            has_buttons: options.board.buttons.into(),
            has_psram: options.board.psram.into(),
            pictures: options.pictures.into(),
            covers: options.covers.into(),
        };
        let live = Live::claim()?;
        let handle = ffi::Handle::open(&strings, &mut raw).ok_or(Error::Open)?;
        let mut session = Session {
            handle,
            shown: 0,
            _live: live,
        };
        if let Some(paint) = options.paint
            && session.handle.state().0 != ffi::FAILED
            && !session
                .handle
                .paint(paint.heap_start, paint.heap_length, paint.stack_start)
        {
            return Err(Error::PaintOutsideMemory(paint));
        }
        session.handle.run();
        let answer = session.answer();
        Ok((session, answer))
    }

    /// Appends event text and runs until the app waits or ends: `c b p n` for
    /// the keys, `^ v < >` for
    /// swipes, `t<x>,<y>;` a tap, `T<x>,<y>;` a long press, a line of text
    /// (ending in a new line) for a text prompt.
    pub fn events(&mut self, text: &str) -> Answer {
        self.handle.events(text);
        self.answer()
    }

    /// Where a tap is Back: the rect the app gave `back_button` (x, y,
    /// width, height, panel pixels), `None` when it keeps none.
    #[must_use]
    pub fn back_button(&self) -> Option<[i32; 4]> {
        self.handle.back_button()
    }

    /// The last refreshed frame as a PNG: 1-bit gray, a set bit white. `None` when nothing was
    /// refreshed, or the session draws no pictures.
    #[must_use]
    pub fn png(&self) -> Option<Vec<u8>> {
        self.handle.png()
    }

    /// How far the app wrote into the memory [`Options::paint`] painted;
    /// `None` when nothing was painted. Read it after the run, as the runner
    /// prints its `MEASURE` line at the end.
    pub fn peaks(&mut self) -> Option<Peaks> {
        self.handle
            .measure()
            .map(|(heap, stack, free)| Peaks { heap, stack, free })
    }

    /// Paints again what the app is not using now (the stack below its
    /// stack pointer, the heap's free blocks), so the next [`Session::peaks`]
    /// is how far it wrote since: one step's own peaks. `Some(false)` when
    /// the heap's free list could not be read and only the stack was
    /// painted; `None` when nothing was painted.
    pub fn repaint(&mut self) -> Option<bool> {
        self.handle.repaint()
    }

    /// The instructions the app has run since the session opened.
    #[must_use]
    pub fn instructions(&self) -> u64 {
        self.handle.instructions()
    }

    /// Where the run stands now.
    #[must_use]
    pub fn state(&self) -> State {
        match self.handle.state() {
            (ffi::FAILED, status) => State::Failed(status),
            (ffi::ENDED, status) => State::Ended(status),
            _ => State::Waiting,
        }
    }

    /// The lines since the last answer, the error and the state.
    fn answer(&mut self) -> Answer {
        let count = self.handle.line_count();
        let lines = (self.shown..count)
            .filter_map(|index| self.handle.line(index))
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .collect();
        self.shown = count;
        Answer {
            lines,
            error: self
                .handle
                .error()
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()),
            state: self.state(),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
