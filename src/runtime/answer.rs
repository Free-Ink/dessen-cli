//! What a session says after each step, and what can stop one from opening.

use std::fmt;
use std::path::PathBuf;

use crate::runtime::options::Paint;

/// Where a run stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The app waits for input.
    Waiting,
    /// The app ended: its exit code, or 101 or 102 on a
    /// fault; 0 when it launched something.
    Ended(i32),
    /// It never started: 2 for a bad image or
    /// manifest, 103 when the board cannot drive the app.
    Failed(i32),
}

/// What a session answers after a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The trace lines drawn since the last answer, as the runner prints
    /// them (bytes that are not UTF-8 are replaced). A line holds a new line
    /// when the app drew text with one; the printed trace splits it.
    pub lines: Vec<String>,
    /// Why it failed or where it faulted. Once there is one, every answer
    /// after carries it.
    pub error: Option<String>,
    pub state: State,
}

/// Why a session could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Another session is alive in this process.
    Busy,
    /// A path holds a NUL byte, or (off Unix) is not UTF-8.
    Path(PathBuf),
    /// The width or height is 0 or over 32767.
    Size { width: u16, height: u16 },
    /// The painted areas are outside the app's memory.
    PaintOutsideMemory(Paint),
    /// The runner could not make the session (out of memory).
    Open,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Busy => write!(formatter, "another dessen session is alive in this process"),
            Error::Path(path) => write!(
                formatter,
                "{}: not a path the runner can take",
                path.display()
            ),
            Error::Size { width, height } => {
                write!(
                    formatter,
                    "{width}x{height}: a size is 1 to 32767 pixels each way"
                )
            }
            Error::PaintOutsideMemory(paint) => write!(
                formatter,
                "paint {} {} {} is outside the app's memory",
                paint.heap_start, paint.heap_length, paint.stack_start
            ),
            Error::Open => write!(formatter, "the runner could not make a session"),
        }
    }
}

impl std::error::Error for Error {}
