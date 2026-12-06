//! Hand-written checks in scenario files: what is on the screen, what it is,
//! and where it is relative to something else. No pixels: positions are
//! recorded by the goldens; intent is written here.
//!
//! ```text
//! check "Hyperion" below "Dune"
//! check button "New" is style=prominent
//! check toggle "Wi-Fi" is state=on
//! check text "0" #2 in one row with text "0" #1
//! check not "Import" is shown
//! ```
//!
//! What a check names (its "things") comes from two places: texts and buttons
//! found in the draw calls (works for any app), and `dsn_describe` reports.
//! To add a relation: one entry in [`RELATIONS`], a row in the scenario
//! reference, and a test that it holds and fails.

pub mod judge;
pub mod parse;
pub mod relations;
pub mod things;

use crate::testing::checks::capsules;
use crate::testing::text::repr::repr;
use crate::testing::trace::Rect;

/// One thing on the screen a check can name.
#[derive(Clone, Debug, Default)]
pub struct Thing {
    pub kind: String,
    pub label: String,
    pub rect: Rect,
    pub props: Vec<(String, String)>,
    /// From `dsn_describe` (counts for coverage).
    pub reported: bool,
    /// Which of the same kind and label, in reading order: 1, 2, ... (0: the only one).
    pub rank: usize,
}

impl Thing {
    pub fn name(&self) -> String {
        let out = if self.label.is_empty() && self.kind != "text" {
            self.kind.clone()
        } else {
            format!("{} {}", self.kind, repr(&self.label))
        };
        if self.rank > 0 {
            format!("{out} #{}", self.rank)
        } else {
            out
        }
    }
}

/// The way a check names a thing: an optional kind, an optional label, an
/// optional #n among several.
#[derive(Clone, Debug, Default)]
pub struct Subject {
    pub kind: String,
    pub label: Option<String>,
    /// 0: there must be one.
    pub rank: usize,
}

impl Subject {
    pub fn text(&self) -> String {
        let mut out = self.kind.clone();
        if let Some(label) = &self.label {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push('"');
            out.push_str(label);
            out.push('"');
        }
        if self.rank > 0 {
            format!("{out} #{}", self.rank)
        } else {
            out
        }
    }
}

/// What a check asks.
#[derive(Clone, Debug, Default)]
pub enum Ask {
    /// `is shown` / `is missing`
    #[default]
    Shown,
    /// `is key=value ...`
    Props(Vec<(String, String)>),
    /// A relation (an index into [`RELATIONS`]) to another thing.
    Where(usize, Subject),
}

/// One `check` line.
#[derive(Clone, Debug, Default)]
pub struct IntentCheck {
    pub negated: bool,
    pub subject: Subject,
    pub ask: Ask,
}

#[cfg(test)]
mod tests;
