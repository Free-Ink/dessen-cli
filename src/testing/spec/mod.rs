//! Scenario files: settings, then one walk a line, each with the checks under it.
//!
//! ```text
//! # a comment
//! app = nook_xpui                     the image: build/<app>.bin
//! manifest = apps/nook_xpui.json      optional
//! board = touch                       default board for every walk (both)
//! sizes = 480x800 800x480 1448x1072   default sizes
//! standards = bar taps actions        the standards checked
//! coverage = full                     every reported thing must be named by a check
//! walk help [board=touch] [fs=fixtures/log] [net=fixtures/server] [covers] [pushed] [skip=fit] [expect="How to"] : @? @back
//! check "How to Play" below "Rules"
//! ```

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::testing::checks::STANDARDS;
use crate::testing::intent::IntentCheck;
use crate::testing::spec::lines::{BLANKS, read_line};
use crate::testing::text::repr::repr;

pub mod lines;

#[derive(Clone, Debug, Default)]
pub struct Walk {
    pub name: String,
    pub board: String,
    /// The storage: folders beside the scenario file, comma-separated, or
    /// `empty`; empty for none (`crate::testing::fixtures`).
    pub fs: String,
    /// The network fixtures: a folder beside the scenario file; empty for none.
    pub net: String,
    /// Every book has a stand-in cover.
    pub covers: bool,
    pub expect: String,
    pub pushed: bool,
    pub sizes: Vec<String>,
    pub events: Vec<String>,
    pub skip: BTreeSet<String>,
    /// The check lines under the walk.
    pub checks: Vec<IntentCheck>,
}

#[derive(Clone, Debug)]
pub struct Spec {
    pub path: String,
    pub app: String,
    pub manifest: String,
    pub board: String,
    pub sizes: Vec<String>,
    pub standards: Vec<String>,
    /// `coverage = full`: every reported thing must be named by a check.
    pub full_coverage: bool,
    pub walks: Vec<Walk>,
}

impl Spec {
    /// Where this file's goldens are: beside it, in `golden/<app>/`.
    pub fn golden_root(&self) -> PathBuf {
        Path::new(&self.path)
            .parent()
            .unwrap_or(Path::new("."))
            .join("golden")
    }
}

impl Default for Spec {
    fn default() -> Self {
        Spec {
            path: String::new(),
            app: String::new(),
            manifest: String::new(),
            board: "both".into(),
            sizes: ["480x800", "800x480", "1448x1072"]
                .map(String::from)
                .to_vec(),
            standards: Vec::new(),
            full_coverage: false,
            walks: Vec::new(),
        }
    }
}

/// Reads a scenario file; `Err` is `<path>:<line>: <what>`.
pub fn read_spec(path: &str) -> Result<Spec, String> {
    let text = std::fs::read(path).map_err(|_| format!("{path}: cannot open"))?;
    read_spec_text(path, &String::from_utf8_lossy(&text))
}

/// Reads a scenario file's text, named `path` in messages.
pub fn read_spec_text(path: &str, text: &str) -> Result<Spec, String> {
    let mut spec = Spec {
        path: path.to_string(),
        ..Spec::default()
    };
    for (number, raw) in text.lines().enumerate() {
        // a comment: its own line, or two spaces and #
        let line = raw
            .split_once("  #")
            .map_or(raw, |(code, _)| code)
            .trim_matches(BLANKS);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        read_line(&mut spec, line)
            .map_err(|problem| format!("{path}:{}: {problem}", number + 1))?;
    }
    if spec.app.is_empty() {
        return Err(format!("{path}: no app = line"));
    }
    if let Some(unknown) = spec
        .standards
        .iter()
        .find(|standard| !STANDARDS.iter().any(|(known, _)| known == standard))
    {
        return Err(format!(
            "{path}: unknown standard {} (known: bar, taps, actions)",
            repr(unknown)
        ));
    }
    Ok(spec)
}

#[cfg(test)]
mod tests;
