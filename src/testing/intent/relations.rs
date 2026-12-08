//! The relations a check can ask about: where one thing is relative to another.

use crate::testing::checks::geometry::inside;
use crate::testing::trace::Rect;

/// A relation between two things, as checks name it ("left of").
pub struct Relation {
    pub words: &'static str,
    pub holds: fn(&Rect, &Rect) -> bool,
    /// Why it does not hold (or, for a negated check, why it does): "214 < 254".
    pub why: fn(&Rect, &Rect) -> String,
}

pub(super) fn right(rect: &Rect) -> i32 {
    rect.left + rect.width
}

pub(super) fn bottom(rect: &Rect) -> i32 {
    rect.top + rect.height
}

pub(super) fn middle_x(rect: &Rect) -> i32 {
    rect.left + rect.width / 2
}

pub(super) fn middle_y(rect: &Rect) -> i32 {
    rect.top + rect.height / 2
}

pub(super) fn boxed(rect: &Rect) -> String {
    format!("{},{} {}x{}", rect.left, rect.top, rect.width, rect.height)
}

/// Aligned and centred allow the pixel a framework may round differently.
pub(super) fn near(first: i32, second: i32) -> bool {
    (first - second).abs() <= 1
}

pub(super) fn comparison(
    value: i32,
    below: bool,
    other: i32,
    if_below: &str,
    otherwise: &str,
) -> String {
    format!("{value}{}{other}", if below { if_below } else { otherwise })
}

pub const RELATIONS: [Relation; 14] = [
    Relation {
        words: "below",
        holds: |subject, object| subject.top >= bottom(object),
        why: |subject, object| {
            comparison(
                subject.top,
                subject.top < bottom(object),
                bottom(object),
                " < ",
                " >= ",
            )
        },
    },
    Relation {
        words: "above",
        holds: |subject, object| bottom(subject) <= object.top,
        why: |subject, object| {
            comparison(
                bottom(subject),
                bottom(subject) > object.top,
                object.top,
                " > ",
                " <= ",
            )
        },
    },
    Relation {
        words: "left of",
        holds: |subject, object| right(subject) <= object.left,
        why: |subject, object| {
            comparison(
                right(subject),
                right(subject) > object.left,
                object.left,
                " > ",
                " <= ",
            )
        },
    },
    Relation {
        words: "right of",
        holds: |subject, object| subject.left >= right(object),
        why: |subject, object| {
            comparison(
                subject.left,
                subject.left < right(object),
                right(object),
                " < ",
                " >= ",
            )
        },
    },
    Relation {
        words: "inside",
        holds: |subject, object| inside(subject, object),
        why: |subject, object| format!("{} and {}", boxed(subject), boxed(object)),
    },
    // One row: each one's middle within the other's height.
    Relation {
        words: "in one row with",
        holds: |subject, object| {
            middle_y(subject) >= object.top
                && middle_y(subject) < bottom(object)
                && middle_y(object) >= subject.top
                && middle_y(object) < bottom(subject)
        },
        why: |subject, object| {
            format!(
                "middles at y={} and y={}",
                middle_y(subject),
                middle_y(object)
            )
        },
    },
    Relation {
        words: "in one column with",
        holds: |subject, object| {
            middle_x(subject) >= object.left
                && middle_x(subject) < right(object)
                && middle_x(object) >= subject.left
                && middle_x(object) < right(subject)
        },
        why: |subject, object| {
            format!(
                "middles at x={} and x={}",
                middle_x(subject),
                middle_x(object)
            )
        },
    },
    Relation {
        words: "aligned left with",
        holds: |subject, object| near(subject.left, object.left),
        why: |subject, object| format!("x={} and x={}", subject.left, object.left),
    },
    Relation {
        words: "aligned right with",
        holds: |subject, object| near(right(subject), right(object)),
        why: |subject, object| format!("right edges at {} and {}", right(subject), right(object)),
    },
    Relation {
        words: "aligned top with",
        holds: |subject, object| near(subject.top, object.top),
        why: |subject, object| format!("y={} and y={}", subject.top, object.top),
    },
    Relation {
        words: "aligned bottom with",
        holds: |subject, object| near(bottom(subject), bottom(object)),
        why: |subject, object| {
            format!("bottom edges at {} and {}", bottom(subject), bottom(object))
        },
    },
    // At least as large, for a tap target against the bar.
    Relation {
        words: "at least as tall as",
        holds: |subject, object| subject.height >= object.height,
        why: |subject, object| format!("{} px and {} px tall", subject.height, object.height),
    },
    Relation {
        words: "at least as wide as",
        holds: |subject, object| subject.width >= object.width,
        why: |subject, object| format!("{} px and {} px wide", subject.width, object.width),
    },
    Relation {
        words: "centered with",
        holds: |subject, object| near(middle_x(subject), middle_x(object)),
        why: |subject, object| {
            format!(
                "middles at x={} and x={}",
                middle_x(subject),
                middle_x(object)
            )
        },
    },
];
