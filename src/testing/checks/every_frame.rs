//! The rules every frame keeps: on the screen, fitting its box, texts apart
//! and tall enough.

use crate::testing::checks::Size;
use crate::testing::checks::geometry::{at, inside, overlaps};
use crate::testing::text::repr::repr;
use crate::testing::trace::{Frame, Op, Rect, Run};

// ---- the rules ----------------------------------------------------------------

pub fn check_screen(frame: &Frame, size: Size, _: &Run, _: bool) -> Vec<String> {
    frame
        .ops
        .iter()
        .filter(|op| {
            let rect = &op.rect;
            op.kind != "clip"
                && (rect.left < 0
                    || rect.top < 0
                    || rect.left + rect.width > size.0
                    || rect.top + rect.height > size.1)
        })
        .map(|op| format!("off the screen: {}", op.line))
        .collect()
}

pub fn check_fit(frame: &Frame, _: Size, run: &Run, _: bool) -> Vec<String> {
    let mut out = Vec::new();
    for text in frame.texts() {
        let line = run.line_of(text.font);
        if !text.rotated && text.rect.height < line {
            out.push(format!(
                "text box {} px tall for a {line} px line, draws nothing on a device: {}",
                text.rect.height, text.line
            ));
        }
    }
    out
}

/// A text drawn in a frame: where in the draw calls, the call, and where its words land.
pub(super) struct Placed<'frame> {
    pub(super) index: usize,
    pub(super) op: &'frame Op,
    pub(super) words: Rect,
}

/// Every text's words inside the screen's width, and no two on top of each
/// other, unless a fill drawn between them hides the first (a dialog over the
/// screen it opened from).
pub fn check_text(frame: &Frame, size: Size, _: &Run, _: bool) -> Vec<String> {
    let texts: Vec<Placed> = frame
        .ops
        .iter()
        .enumerate()
        .filter(|(_, op)| op.kind == "text" && op.words().width > 0)
        .map(|(index, op)| Placed {
            index,
            op,
            words: op.words(),
        })
        .collect();
    let mut out = Vec::new();
    for placed in &texts {
        let words = &placed.words;
        if words.left < 0 || words.left + words.width > size.0 {
            out.push(format!(
                "words past the side of the screen: {}",
                placed.op.line
            ));
        }
    }
    for (position, under) in texts.iter().enumerate() {
        for over in &texts[position + 1..] {
            if !overlaps(&under.words, &over.words) {
                continue;
            }
            let hidden = frame.ops[under.index + 1..over.index]
                .iter()
                .any(|between| between.kind == "fill" && inside(&under.words, &between.rect));
            if !hidden {
                out.push(format!(
                    "texts on top of each other: {} at {} and {} at {}",
                    repr(&under.op.text),
                    at(&under.words),
                    repr(&over.op.text),
                    at(&over.words)
                ));
            }
        }
    }
    out
}
