//! What measuring the peaks is doing while it runs: every walk one step at
//! a time takes a while (OPDS's 144 walks take more than a minute), and a
//! command that says nothing for that long looks stuck.
//!
//! On a terminal one line counts up in place and is cleared at the end, so
//! the command's own report reads as before. Elsewhere (CI, a pipe) one line
//! says what is coming, without a stream of counts in the log.

use std::io::{IsTerminal, Write, stderr};

pub struct Progress {
    total: usize,
    live: bool,
    widest: usize,
}

impl Progress {
    pub fn start(total: usize) -> Self {
        let live = stderr().is_terminal();
        if !live {
            eprintln!("measuring the peaks: {total} walk runs, one step at a time");
        }
        Self {
            total,
            live,
            widest: 0,
        }
    }

    /// `done` runs finished; `label` is the one starting now.
    pub fn show(&mut self, done: usize, label: &str) {
        if !self.live {
            return;
        }
        let line = format!("measuring the peaks: {}/{} {label}", done + 1, self.total);
        let width = line.chars().count();
        let pad = self.widest.saturating_sub(width);
        self.widest = self.widest.max(width);
        let mut out = stderr().lock();
        let _ = write!(out, "\r{line}{:pad$}", "");
        let _ = out.flush();
    }

    pub fn finish(self) {
        if self.live && self.widest > 0 {
            let mut out = stderr().lock();
            let _ = write!(out, "\r{:width$}\r", "", width = self.widest);
            let _ = out.flush();
        }
    }
}
