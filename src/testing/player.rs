//! One walk's run of the app, on the dessen runtime compiled into dsn
//! (`crate::runtime`): the same interpreter, FreeInk binding and renderer as
//! dessen's desktop runner, in a fixed world (the clock, the time zone, the
//! random numbers). This reads the trace as it comes and keeps where the app is.

use std::path::PathBuf;

use crate::runtime;
use crate::runtime::answer::{Answer, State as RuntimeState};
use crate::runtime::options::{NOW, Options, Paint, SEED};
use crate::runtime::session::Session;
use crate::testing::trace::Run;
use crate::testing::trace::reading::Reader;

/// How to start one run.
#[derive(Clone, Debug, Default)]
pub struct PlayConfig {
    pub image: String,
    pub width: i32,
    pub height: i32,
    /// touch, buttons or both.
    pub board: String,
    pub manifest: Option<String>,
    pub fs_root: Option<PathBuf>,
    pub net_root: Option<PathBuf>,
    /// Stand-in book covers (the walk's `covers`).
    pub covers: bool,
    /// Paint the heap and stack before the run, to measure peaks
    /// ([`Player::step_use`]).
    pub paint: Option<Paint>,
}

/// How much heap and stack one step used, and how many instructions it ran.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepUse {
    pub heap: u32,
    pub stack: u32,
    pub instructions: u64,
    /// Whether the heap's free list was read, so the next step's heap is its
    /// own; false: it counts what every step before it wrote.
    pub heap_alone: bool,
}

/// Where the app is after a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Waiting,
    Ended,
    /// It never started (a bad image or manifest, a board that cannot drive it).
    Failed,
}

/// A running app.
pub struct Player {
    session: Session,
    /// Every trace line so far, read.
    trace: Reader,
    pub state: State,
    /// The exit status the runner would give: the app's exit code, 101/102 on
    /// a fault, 2 or 103 when it never started, 0 while it waits.
    pub status: i32,
    /// What the runner would print on stderr at the end: a fault, or why it never started.
    pub err: String,
    /// The instructions run when the last step was measured.
    counted: u64,
}

/// The runtime's version, which new goldens record: `0.2.0`.
pub fn version() -> String {
    runtime::version().to_string()
}

impl Player {
    /// Starts the app and runs it until it waits for input.
    pub fn start(config: &PlayConfig) -> Result<Player, String> {
        let size = |value: i32| {
            u16::try_from(value).map_err(|_| format!("{value} px is not a screen size"))
        };
        let mut options = Options::new(&config.image);
        options.width = size(config.width)?;
        options.height = size(config.height)?;
        options.board.touch = config.board != "buttons";
        options.board.buttons = config.board != "touch";
        options.manifest = config.manifest.as_ref().map(PathBuf::from);
        options.seed = SEED;
        options.now = NOW;
        options.fs_root.clone_from(&config.fs_root);
        options.net_root.clone_from(&config.net_root);
        options.covers = config.covers;
        options.paint = config.paint;
        let (session, answer) = Session::open(&options).map_err(|error| error.to_string())?;
        let mut player = Player {
            session,
            trace: Reader::default(),
            state: State::Waiting,
            status: 0,
            err: String::new(),
            counted: 0,
        };
        player.take(answer);
        Ok(player)
    }

    /// Keeps what a step drew and where it left the app.
    fn take(&mut self, answer: Answer) {
        // A text with a new line in it is two lines of the trace, as the
        // runner prints it.
        for line in answer.lines {
            for part in line.split('\n') {
                self.trace.read(part);
            }
        }
        if let Some(error) = answer.error {
            self.err = error;
        }
        (self.state, self.status) = match answer.state {
            RuntimeState::Waiting => (State::Waiting, 0),
            RuntimeState::Ended(status) => (State::Ended, status),
            RuntimeState::Failed(status) => (State::Failed, status),
        };
    }

    /// Appends input (keys, taps, typed lines: the runner's event text) and
    /// runs until the app waits again or ends.
    pub fn events(&mut self, text: &str) {
        if self.state == State::Failed {
            return;
        }
        let answer = self.session.events(text);
        self.take(answer);
    }

    /// What the app used since the last call (or since it started): the
    /// heap and stack it wrote, then painted again for the next step, and
    /// the instructions it ran. `None` when the run was not painted.
    pub fn step_use(&mut self) -> Option<StepUse> {
        if self.state == State::Failed {
            return None;
        }
        let peaks = self.session.peaks()?;
        let instructions = self.session.instructions();
        let heap_alone = self.session.repaint() == Some(true);
        let used = StepUse {
            heap: peaks.heap,
            stack: peaks.stack,
            instructions: instructions - self.counted,
            heap_alone,
        };
        self.counted = instructions;
        Some(used)
    }

    /// The trace so far with only its last frame: the screen shown now.
    /// `Err` names an unreadable line.
    pub fn screen(&self) -> Result<Run, String> {
        self.trace.screen()
    }

    /// The whole trace, read into a run.
    pub fn into_run(self) -> Result<Run, String> {
        self.trace.into_run()
    }

    /// Where a tap is Back now, as the app told the runner (`back_button`).
    pub fn back_button(&self) -> Option<[i32; 4]> {
        self.session.back_button()
    }

    /// The last refreshed frame as a PNG, empty when nothing was refreshed.
    pub fn png(&self) -> Vec<u8> {
        if self.state == State::Failed {
            return Vec::new();
        }
        self.session.png().unwrap_or_default()
    }
}
