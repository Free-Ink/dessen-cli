//! Capsules: the rounded boxes buttons are drawn as.

use crate::testing::checks::geometry::inside;
use crate::testing::trace::{Frame, Op, Rect};

/// The trace's light grey (FreeInk's `Color::LightGray`, dessen's `DSN_LIGHT_GRAY`).
const LIGHT_GREY: i32 = 2;

/// A button: a capsule (a fill or stroke rounded by half its height) with a label inside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capsule {
    pub rect: Rect,
    pub label: String,
    pub solid: bool,
}

/// A selection highlight: a solid light-grey rounded fill, drawn behind a
/// focused control or around a solid one (CrossPoint Lyra's look, xpui's
/// default). It marks where focus is; the control's own outline, text or
/// solid fill says what the control is.
fn is_highlight(op: &Op) -> bool {
    op.kind == "fill" && op.color == LIGHT_GREY && !op.dithered && op.radius > 0
}

/// Buttons, in the order first drawn. The trace cannot say what is tappable,
/// so a badge drawn as a capsule counts; a selection highlight does not.
pub fn capsules(frame: &Frame) -> Vec<Capsule> {
    let mut found: Vec<Capsule> = Vec::new();
    let mut labelled: Vec<bool> = Vec::new();
    for op in &frame.ops {
        if (op.kind == "fill" || op.kind == "stroke")
            && !is_highlight(op)
            && op.radius > 0
            && 2 * op.radius >= op.rect.height - 2
        {
            let solid = op.kind == "fill" && op.color == 4;
            if let Some(index) = found.iter().position(|capsule| capsule.rect == op.rect) {
                found[index].solid |= solid;
                found[index].label.clear();
                labelled[index] = false;
            } else {
                found.push(Capsule {
                    rect: op.rect,
                    label: String::new(),
                    solid,
                });
                labelled.push(false);
            }
        }
    }
    for text in frame.texts() {
        let words = text.words();
        for (index, capsule) in found.iter_mut().enumerate() {
            if !labelled[index] && inside(&words, &capsule.rect) {
                capsule.label.clone_from(&text.text);
                labelled[index] = true;
            }
        }
    }
    found
        .into_iter()
        .zip(labelled)
        .filter(|(_, has_label)| *has_label)
        .map(|(capsule, _)| capsule)
        .collect()
}
