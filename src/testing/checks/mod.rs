//! The rules every frame keeps (screen, fit, text), the screen standards an
//! app declares (bar, taps, actions), and the elements a golden records.

pub mod capsules;
pub mod elements;
pub mod every_frame;
pub mod geometry;
pub mod standards;

use crate::testing::checks::every_frame::{check_fit, check_screen, check_text};
use crate::testing::checks::standards::{check_actions, check_bar, check_taps};
use crate::testing::trace::{Frame, Run};

/// A screen's width and height.
pub type Size = (i32, i32);

/// A rule: what is wrong with a frame at a size, for a run, on a pushed screen or not.
pub type Check = fn(&Frame, Size, &Run, bool) -> Vec<String>;

/// The checks every frame gets.
pub const ALWAYS: [(&str, Check); 3] = [
    ("screen", check_screen),
    ("fit", check_fit),
    ("text", check_text),
];

/// The standards an app declares, in order.
pub const STANDARDS: [(&str, Check); 3] = [
    ("bar", check_bar),
    ("taps", check_taps),
    ("actions", check_actions),
];

#[cfg(test)]
pub(crate) mod tests;
