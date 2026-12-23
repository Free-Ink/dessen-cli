//! Reading a session's trace: one line per draw call, `refresh` when a frame
//! goes to the panel, `describe ...` for what the app reports it drew
//! (`dsn_describe`), and `[...]` notes for how the app ended.

mod cursor;
pub mod described;
pub mod ops;
pub mod reading;

use serde::{Deserialize, Serialize};

/// A box on the screen, in pixels.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, width: i32, height: i32) -> Self {
        Rect {
            left,
            top,
            width,
            height,
        }
    }

    /// The part of this box inside `bounds`; no width or no height when
    /// they don't meet.
    pub fn within(&self, bounds: &Rect) -> Rect {
        let left = self.left.max(bounds.left);
        let top = self.top.max(bounds.top);
        let right = (self.left + self.width).min(bounds.left + bounds.width);
        let bottom = (self.top + self.height).min(bounds.top + bounds.height);
        Rect::new(left, top, (right - left).max(0), (bottom - top).max(0))
    }
}

/// One draw call: its kind, its bounding box, and what else it said.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Op {
    pub line: String,
    pub kind: String,
    pub text: String,
    pub align: String,
    pub rect: Rect,
    pub ink: Rect,
    pub has_ink: bool,
    pub rotated: bool,
    pub width: i32,
    pub radius: i32,
    pub color: i32,
    /// Drawn as a dither (`d`): a scrim, not a solid grey.
    pub dithered: bool,
    pub font: i32,
}

impl Op {
    /// Where the words land: the runtime's measure, else 8 px a character.
    pub fn words(&self) -> Rect {
        if self.has_ink {
            return self.ink;
        }
        let characters = i32::try_from(self.text.len()).unwrap_or(i32::MAX);
        let width = characters.saturating_mul(8).min(self.rect.width);
        let left = self.rect.left
            + match self.align.as_str() {
                "right" => self.rect.width - width,
                "center" => (self.rect.width - width) / 2,
                _ => 0,
            };
        Rect::new(left, self.rect.top, width, self.rect.height)
    }
}

/// A `dsn_describe` report: what the app says it drew where.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Described {
    pub line: String,
    pub kind: String,
    pub label: String,
    pub rect: Rect,
    pub props: Vec<(String, String)>,
}

impl Described {
    /// The value of one key, as the tests ask for it.
    #[cfg(test)]
    pub fn prop(&self, key: &str) -> Option<&str> {
        self.props
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }
}

/// A text as a reader sees it: its draw call, where that call is in the
/// frame, and where its words show inside the clip.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'frame> {
    pub index: usize,
    pub op: &'frame Op,
    pub words: Rect,
}

/// What one refresh put on the panel.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Frame {
    pub ops: Vec<Op>,
    /// In the order reported; not draw calls, not in the goldens.
    pub reports: Vec<Described>,
}

impl Frame {
    /// A frame of these draw calls and no reports, as the tests write one.
    #[cfg(test)]
    pub fn new(ops: Vec<Op>) -> Self {
        Frame {
            ops,
            reports: Vec::new(),
        }
    }

    pub fn texts(&self) -> impl Iterator<Item = &Op> {
        self.ops.iter().filter(|op| op.kind == "text")
    }

    /// Every text a reader can see, with where in the draw calls it is and
    /// where its words show: cut to the clip in force when it was drawn.
    /// A text the clip hides entirely, or with no words, is left out.
    pub fn shown_texts(&self) -> Vec<Shown<'_>> {
        let mut clip: Option<Rect> = None;
        let mut out = Vec::new();
        for (index, op) in self.ops.iter().enumerate() {
            if op.kind == "clip" {
                clip = Some(op.rect);
                continue;
            }
            if op.kind != "text" {
                continue;
            }
            let words = op.words();
            let words = clip.map_or(words, |bounds| words.within(&bounds));
            if words.width > 0 && words.height > 0 {
                out.push(Shown { index, op, words });
            }
        }
        out
    }
}

/// What one run printed, read into frames, and its picture.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub frames: Vec<Frame>,
    pub notes: Vec<String>,
    /// Drawn and never refreshed.
    pub pending: Vec<Op>,
    pub pending_reports: Vec<Described>,
    pub line_heights: [i32; 3],
    pub code: i32,
    pub err: String,
    /// Empty: nothing refreshed.
    pub png: Vec<u8>,
}

impl Default for Run {
    fn default() -> Self {
        Run {
            frames: Vec::new(),
            notes: Vec::new(),
            pending: Vec::new(),
            pending_reports: Vec::new(),
            line_heights: [16; 3],
            code: 0,
            err: String::new(),
            png: Vec::new(),
        }
    }
}

impl Run {
    pub fn line_of(&self, font: i32) -> i32 {
        usize::try_from(font)
            .ok()
            .and_then(|index| self.line_heights.get(index))
            .copied()
            .unwrap_or(self.line_heights[0])
    }

    /// Why the app panicked, as the runner says it (`app panicked: out of
    /// memory: 1024 bytes`), when it did.
    pub fn panic(&self) -> Option<&str> {
        self.err
            .lines()
            .find(|line| line.starts_with("app panicked"))
    }

    /// How the run ended: its notes, a fault, an exit code, or waiting.
    pub fn ending(&self) -> String {
        if !self.notes.is_empty() {
            return self.notes.join(" ");
        }
        if self.err.contains("FAULT") {
            let last = self.err.trim_end();
            let last = last.rsplit('\n').next().unwrap_or(last);
            return format!("fault: {last}");
        }
        if self.code != 0 {
            format!("exit {}", self.code)
        } else {
            "waiting".into()
        }
    }
}

#[cfg(test)]
mod tests;
