//! An app's memory budget, `[package.metadata.dessen.budget]` in its
//! Cargo.toml, and what is held against it: the memory the image asks for
//! (which is never past the ceiling, `crate::report::boards::CEILING`), its
//! code, and the most heap and stack one step of its walks used, each within
//! its budget plus the slack. The heap and
//! stack an app sets aside (`dessen::heap!`, `dessen::stack!`) are held to
//! their peaks too: at least [`TIGHT`] over them, and not much more than
//! [`LOOSE`].

pub mod measuring;
pub mod table;

use serde::Serialize;

use crate::findings::Findings;
use crate::report::numbers::bytes;

/// The table's name in Cargo.toml.
pub const TABLE: &str = "package.metadata.dessen.budget";

/// The slack `dsn report --update-budget` writes when the table has none.
pub const DEFAULT_SLACK: u32 = 256;

/// The least room over a peak, in percent: less fails.
pub const TIGHT: u32 = 10;

/// The most room over a peak, in percent, before a warning.
pub const LOOSE: u32 = 50;

/// The room `dsn check` suggests over a peak that has too much, in percent.
const SUGGESTED: u32 = 25;

/// `[package.metadata.dessen.budget]`: the most each may be, in bytes, and
/// how far past any of them a build may go before it fails.
#[derive(Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Budget {
    /// The memory the image header asks for.
    pub asks: Option<u32>,
    /// `.text`.
    pub code: Option<u32>,
    /// The most heap one step of the walks used.
    pub heap_peak: Option<u32>,
    /// The most stack one step of the walks used.
    pub stack_peak: Option<u32>,
    pub slack: u32,
}

/// What a build measures, to hold against the budget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Measured {
    pub asks: u32,
    pub code: u32,
    /// The most heap and stack one step used; `None` when the walks did not
    /// run.
    pub heap_peak: Option<u32>,
    pub stack_peak: Option<u32>,
    /// What `dessen::heap!` sets aside; `None` without one.
    pub heap_room: Option<u32>,
    /// The stack's room: from the end of `.bss` to the top.
    pub stack_room: u32,
    /// The test build's peaks (the `inspect` feature reports what it draws,
    /// and takes heap and stack for it): it runs in the same room, so the
    /// room may be as big as it needs. `None` when not measured.
    pub test_heap_peak: Option<u32>,
    pub test_stack_peak: Option<u32>,
}

impl Budget {
    /// The budget that holds what was measured: each number as it is now.
    pub fn of(measured: &Measured, slack: u32) -> Budget {
        Budget {
            asks: Some(measured.asks),
            code: Some(measured.code),
            heap_peak: measured.heap_peak,
            stack_peak: measured.stack_peak,
            slack,
        }
    }
}

/// Holds a build to its budget (when it has one) and its peaks; the
/// ceiling is `dsn check`'s image check.
pub fn judge(budget: Option<&Budget>, measured: &Measured, findings: &mut Findings) {
    if let Some(budget) = budget {
        let fields = [
            ("asks", budget.asks, Some(measured.asks)),
            ("code", budget.code, Some(measured.code)),
            ("heap_peak", budget.heap_peak, measured.heap_peak),
            ("stack_peak", budget.stack_peak, measured.stack_peak),
        ];
        for (name, allowed, now) in fields {
            if let (Some(allowed), Some(now)) = (allowed, now) {
                over_budget(name, allowed, budget.slack, now, findings);
            }
        }
    }
    if let Some(peak) = measured.heap_peak {
        let room_now = measured.heap_room.unwrap_or(0);
        room(
            "dessen::heap!",
            room_now,
            peak,
            measured.test_heap_peak,
            findings,
        );
    }
    if let Some(peak) = measured.stack_peak {
        room(
            "dessen::stack!",
            measured.stack_room,
            peak,
            measured.test_stack_peak,
            findings,
        );
    }
}

/// The room over `peak` that is too much: more than [`LOOSE`] % over it,
/// and more than the test build's peak needs ([`TIGHT`] % over that).
pub fn too_much(peak: u32, test_peak: Option<u32>) -> u32 {
    let release = peak + peak * LOOSE / 100;
    let test = test_peak.map_or(0, |test| round_up(test + (test * TIGHT).div_ceil(100)));
    release.max(test)
}

fn over_budget(name: &str, allowed: u32, slack: u32, now: u32, findings: &mut Findings) {
    if now > allowed.saturating_add(slack) {
        findings.error(
            format!(
                "{name} is {}, over its budget of {} plus {} slack",
                bytes(now),
                bytes(allowed),
                bytes(slack)
            ),
            "bring it back down, or if the growth is meant: dsn report --update-budget",
        );
    } else {
        findings.good(format!(
            "{name} is {}, its budget {} plus {} slack",
            bytes(now),
            bytes(allowed),
            bytes(slack)
        ));
    }
}

/// Holds the room set aside for the heap or stack to its peak: at least
/// [`TIGHT`] % over it, and no more than [`too_much`].
fn room(what: &str, room: u32, peak: u32, test_peak: Option<u32>, findings: &mut Findings) {
    if peak == 0 {
        if room > 0 && test_peak.is_none_or(|test| test == 0) {
            findings.warn(
                format!("{what} sets aside {} the walks never use", bytes(room)),
                "take it out, or give a walk that uses it",
            );
        }
        return;
    }
    let over = u64::from(room.saturating_sub(peak)) * 100 / u64::from(peak);
    let at_least = peak + (peak * TIGHT).div_ceil(100);
    let test_note = test_peak
        .filter(|test| *test > peak)
        .map_or_else(String::new, |test| {
            format!(", the test build's {}", bytes(test))
        });
    if room < at_least {
        findings.error(
            format!(
                "{what} leaves {}, {over} % over its peak of {} (at least {TIGHT} %)",
                bytes(room),
                bytes(peak)
            ),
            format!("raise it to {} or more", bytes(round_up(at_least))),
        );
    } else if room > too_much(peak, test_peak) {
        let test_need = test_peak.map_or(0, |test| test + (test * TIGHT).div_ceil(100));
        let suggested = round_up((peak + peak * SUGGESTED / 100).max(test_need));
        findings.warn(
            format!(
                "{what} leaves {}, {over} % over its peak of {}{test_note} (more than {LOOSE} %)",
                bytes(room),
                bytes(peak)
            ),
            format!("lower it to about {}", bytes(suggested)),
        );
    } else {
        findings.good(format!(
            "{what} leaves {}, {over} % over its peak of {}{test_note}",
            bytes(room),
            bytes(peak)
        ));
    }
}

/// `value` rounded up to the 16 bytes the image and the heap work in.
fn round_up(value: u32) -> u32 {
    value.div_ceil(16) * 16
}

#[cfg(test)]
mod tests;
