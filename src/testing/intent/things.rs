//! The things on a screen a check can name: texts and buttons in the draw
//! calls, and what the app describes.

use crate::testing::checks::geometry::overlaps;
use crate::testing::intent::Thing;
use crate::testing::intent::capsules::capsules;
use crate::testing::trace::Frame;

/// Texts and buttons from the draw calls, then every report, each ranked among
/// those of its kind and label in reading order (top to bottom, left to right).
pub fn things(frame: &Frame) -> Vec<Thing> {
    const FONTS: [&str; 3] = ["small", "body", "title"];
    let mut all: Vec<Thing> = Vec::new();
    for text in frame.texts() {
        if text.words().width <= 0 {
            continue;
        }
        let font = usize::try_from(text.font)
            .ok()
            .and_then(|index| FONTS.get(index))
            .map_or(text.font.to_string(), ToString::to_string);
        let bold = if text.line.contains(" bold") {
            "yes"
        } else {
            "no"
        };
        all.push(Thing {
            kind: "text".into(),
            label: text.text.clone(),
            rect: text.words(),
            props: vec![("font".into(), font), ("bold".into(), bold.into())],
            ..Thing::default()
        });
    }
    for capsule in capsules(frame) {
        let style = if capsule.solid {
            "prominent"
        } else {
            "bordered"
        };
        all.push(Thing {
            kind: "button".into(),
            label: capsule.label,
            rect: capsule.rect,
            props: vec![("style".into(), style.into())],
            ..Thing::default()
        });
    }
    // A report of a text or a button the draw calls show too is one thing: the
    // report's kind, label and properties, with the drawn one's properties it
    // lacks, where it was drawn (the ink of a text, the capsule of a button).
    for report in &frame.reports {
        let mut reported = Thing {
            kind: report.kind.clone(),
            label: report.label.clone(),
            rect: report.rect,
            props: report.props.clone(),
            reported: true,
            rank: 0,
        };
        let same = all.iter().position(|drawn| {
            !drawn.reported
                && drawn.kind == report.kind
                && drawn.label == report.label
                && overlaps(&drawn.rect, &report.rect)
        });
        if let Some(index) = same {
            let drawn = all.remove(index);
            for prop in drawn.props {
                if !reported.props.iter().any(|known| known.0 == prop.0) {
                    reported.props.push(prop);
                }
            }
            reported.rect = drawn.rect;
        }
        all.push(reported);
    }
    rank_in_reading_order(&mut all);
    all
}

/// Numbers the things of each kind and label 1, 2, ... in reading order; a
/// thing that is the only one of its kind and label gets 0.
pub(super) fn rank_in_reading_order(all: &mut [Thing]) {
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|&index| (all[index].rect.top, all[index].rect.left));
    for (place, &index) in order.iter().enumerate() {
        all[index].rank = order[..=place]
            .iter()
            .filter(|&&earlier| {
                all[earlier].kind == all[index].kind && all[earlier].label == all[index].label
            })
            .count();
    }
    // A rank is only shown (and needed) where there are several.
    let counts: Vec<usize> = all
        .iter()
        .map(|thing| {
            all.iter()
                .filter(|other| other.kind == thing.kind && other.label == thing.label)
                .count()
        })
        .collect();
    for (thing, count) in all.iter_mut().zip(counts) {
        if count == 1 {
            thing.rank = 0;
        }
    }
}
