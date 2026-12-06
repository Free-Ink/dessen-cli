//! The screen standards an app declares (`standards = bar taps actions`).

use crate::testing::checks::Size;
use crate::testing::checks::capsules::capsules;
use crate::testing::checks::geometry::{gap, is_rule, overlaps};
use crate::testing::text::repr::repr_rect;
use crate::testing::trace::{Frame, Op, Rect, Run};

/// Standard 2: the bar starts 8 px from the top and is a line plus 16 px.
pub fn check_bar(frame: &Frame, _: Size, run: &Run, pushed: bool) -> Vec<String> {
    let bar_height = run.line_of(1) + 16;
    let mut first: Option<&Op> = None;
    for text in frame.texts() {
        if text.rect.top < bar_height
            && first.is_none_or(|earlier| text.rect.top < earlier.rect.top)
        {
            first = Some(text);
        }
    }
    let Some(first) = first else {
        return vec![format!("no bar: no text in the top {bar_height} px")];
    };
    let mut out = Vec::new();
    if first.rect.top != 8 {
        out.push(format!(
            "the bar starts at y={}, not 8: {}",
            first.rect.top, first.line
        ));
    }
    if first.rect.height != bar_height {
        out.push(format!(
            "the bar is {} px tall, not a line + 16 ({bar_height}): {}",
            first.rect.height, first.line
        ));
    }
    if pushed {
        let strokes = frame
            .ops
            .iter()
            .filter(|op| op.kind == "line" && op.width == 3 && op.rect.top < 8 + bar_height)
            .count();
        let rule = frame.ops.iter().any(|op| {
            is_rule(op)
                && op.rect.height <= 1
                && 8 + bar_height <= op.rect.top
                && op.rect.top <= 16 + bar_height
        });
        if strokes < 3 {
            out.push("a pushed screen without a back arrow (three 3 px strokes) in the bar".into());
        }
        if !rule {
            out.push("a pushed screen without a rule under the bar".into());
        }
    }
    out
}

/// Standard 5 and decision 12: buttons at least the bar's height, 8 px apart,
/// and none within 2 px of a rule.
pub fn check_taps(frame: &Frame, _: Size, run: &Run, _: bool) -> Vec<String> {
    let bar_height = run.line_of(1) + 16;
    let mut buttons: Vec<Rect> = capsules(frame)
        .into_iter()
        .map(|capsule| capsule.rect)
        .collect();
    buttons.sort();
    let mut out = Vec::new();
    for button in &buttons {
        if button.height < bar_height {
            out.push(format!(
                "a button {} px tall, under the bar's {bar_height}: {}",
                button.height,
                repr_rect(button)
            ));
        }
    }
    for (index, first) in buttons.iter().enumerate() {
        for second in &buttons[index + 1..] {
            if gap(first, second) < 8 && !overlaps(first, second) {
                out.push(format!(
                    "buttons {} px apart, under 8: {} {}",
                    gap(first, second),
                    repr_rect(first),
                    repr_rect(second)
                ));
            }
        }
    }
    for button in &buttons {
        for op in &frame.ops {
            if is_rule(op) && !overlaps(button, &op.rect) && gap(button, &op.rect) < 2 {
                out.push(format!(
                    "a button within 2 px of a rule: {} {}",
                    repr_rect(button),
                    repr_rect(&op.rect)
                ));
            }
        }
    }
    out
}

/// Standards 2 and 4: at most three actions in the bar, one primary.
pub fn check_actions(frame: &Frame, _: Size, run: &Run, _: bool) -> Vec<String> {
    let found = capsules(frame);
    let bar = 8 + run.line_of(1) + 16;
    let mut out = Vec::new();
    if found
        .iter()
        .filter(|capsule| capsule.rect.top < bar)
        .count()
        > 3
    {
        out.push("more than 3 actions in the bar".into());
    }
    let solid: Vec<String> = found
        .iter()
        .filter(|capsule| capsule.solid)
        .map(|capsule| repr_rect(&capsule.rect))
        .collect();
    if solid.len() > 1 {
        out.push(format!(
            "{} solid (primary) buttons, over 1: [{}]",
            solid.len(),
            solid.join(", ")
        ));
    }
    out
}
