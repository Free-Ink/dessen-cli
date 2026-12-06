//! Where boxes are relative to each other, and how a box is written in a message.

use crate::testing::trace::{Op, Rect};

pub fn inside(inner: &Rect, outer: &Rect) -> bool {
    inner.left >= outer.left
        && inner.top >= outer.top
        && inner.left + inner.width <= outer.left + outer.width
        && inner.top + inner.height <= outer.top + outer.height
}

/// Pixels between two boxes (0 when they touch or overlap).
pub fn gap(first: &Rect, second: &Rect) -> i32 {
    [
        second.left - (first.left + first.width),
        first.left - (second.left + second.width),
        second.top - (first.top + first.height),
        first.top - (second.top + second.height),
        0,
    ]
    .into_iter()
    .max()
    .unwrap_or(0)
}

pub fn overlaps(first: &Rect, second: &Rect) -> bool {
    first.left < second.left + second.width
        && second.left < first.left + first.width
        && first.top < second.top + second.height
        && second.top < first.top + first.height
}

/// A divider: a 1 px line or fill across most of the screen's width or height.
pub(super) fn is_rule(op: &Op) -> bool {
    let rect = &op.rect;
    (op.kind == "line" || op.kind == "fill")
        && op.width <= 1
        && op.radius == 0
        && ((rect.height <= 1 && rect.width >= 32) || (rect.width <= 1 && rect.height >= 32))
}

pub(super) fn at(rect: &Rect) -> String {
    format!("{},{}", rect.left, rect.top)
}
