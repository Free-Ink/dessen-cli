//! The rules every frame keeps: on the screen, fitting its box, texts apart
//! and tall enough.

use crate::testing::checks::Size;
use crate::testing::checks::geometry::{at, inside, overlaps};
use crate::testing::text::repr::repr;
use crate::testing::trace::{Frame, Rect, Run};

// ---- the rules ----------------------------------------------------------------

pub fn check_screen(frame: &Frame, size: Size, _: &Run, _: bool) -> Vec<String> {
    let mut clip: Option<Rect> = None;
    let mut out = Vec::new();
    for op in &frame.ops {
        if op.kind == "clip" {
            clip = Some(op.rect);
            continue;
        }
        // What lands: the part inside the clip in force, as a panel draws it.
        let rect = clip.map_or(op.rect, |bounds| op.rect.within(&bounds));
        if rect.width <= 0 || rect.height <= 0 {
            continue;
        }
        if rect.left < 0
            || rect.top < 0
            || rect.left + rect.width > size.0
            || rect.top + rect.height > size.1
        {
            out.push(format!("off the screen: {}", op.line));
        }
    }
    out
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

/// Every text's shown words inside the screen's width, and no two on top of
/// each other, unless a fill drawn between them hides where the first meets
/// the second (a dialog or a popup over the screen it opened from, cutting
/// through a line of it). Words a clip hides don't count.
pub fn check_text(frame: &Frame, size: Size, _: &Run, _: bool) -> Vec<String> {
    let texts = frame.shown_texts();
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
            let meeting = under.words.within(&over.words);
            let hidden = frame.ops[under.index + 1..over.index]
                .iter()
                .any(|between| between.kind == "fill" && inside(&meeting, &between.rect));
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
