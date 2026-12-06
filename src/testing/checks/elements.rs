//! The elements a golden records (texts, buttons, rules and what the app
//! describes), written, read back and compared.

use std::collections::{BTreeMap, BTreeSet};

use crate::testing::checks::capsules::capsules;
use crate::testing::checks::geometry::at;
use crate::testing::text::repr::repr;
use crate::testing::text::split::split_lines;
use crate::testing::trace::{Frame, Rect};

/// Kind and label.
pub type ElementKey = (String, String);

pub type Elements = BTreeMap<ElementKey, Vec<Rect>>;

/// What a reader sees and a test can name: every text where its words land,
/// and every button, keyed by kind and label.
pub fn elements(frame: &Frame) -> Elements {
    let mut out = Elements::new();
    for text in frame.texts() {
        let words = text.words();
        if words.width > 0 {
            out.entry(("text".into(), text.text.clone()))
                .or_default()
                .push(words);
        }
    }
    for capsule in capsules(frame) {
        out.entry(("button".into(), capsule.label))
            .or_default()
            .push(capsule.rect);
    }
    for rects in out.values_mut() {
        rects.sort_by_key(|rect| (rect.top, rect.left));
    }
    out
}

pub fn elements_text(frame: &Frame) -> String {
    let mut lines = Vec::new();
    for ((kind, label), rects) in elements(frame) {
        for rect in rects {
            lines.push(format!(
                "{kind} {} {}x{} | {label}",
                at(&rect),
                rect.width,
                rect.height
            ));
        }
    }
    lines.join("\n") + "\n"
}

pub(super) fn read_element(head: &str) -> Option<(String, Rect)> {
    let mut words = head.split_whitespace();
    let kind = words.next()?.to_string();
    let (left, top) = words.next()?.split_once(',')?;
    let (width, height) = words.next()?.split_once('x')?;
    Some((
        kind,
        Rect::new(
            left.parse().ok()?,
            top.parse().ok()?,
            width.parse().ok()?,
            height.parse().ok()?,
        ),
    ))
}

pub fn read_elements(text: &str) -> Elements {
    let mut out = Elements::new();
    for line in split_lines(text) {
        let (head, label) = line.split_once(" | ").unwrap_or((line.as_str(), ""));
        if let Some((kind, rect)) = read_element(head) {
            out.entry((kind, label.to_string())).or_default().push(rect);
        }
    }
    out
}

pub fn compare_elements(old: &Elements, now: &Elements, by: i32) -> Vec<String> {
    let keys: BTreeSet<&ElementKey> = old.keys().chain(now.keys()).collect();
    let mut problems = Vec::new();
    for key in keys {
        let before = old.get(key).map_or(&[][..], Vec::as_slice);
        let after = now.get(key).map_or(&[][..], Vec::as_slice);
        let name = format!("{} {}", key.0, repr(&key.1));
        for (was, is) in before.iter().zip(after) {
            let (moved_x, moved_y) = (is.left - was.left, is.top - was.top);
            let (grown_x, grown_y) = (is.width - was.width, is.height - was.height);
            if moved_x.abs().max(moved_y.abs()) > by {
                problems.push(format!(
                    "{name} moved {moved_x:+},{moved_y:+} ({},{} -> {},{})",
                    was.left, was.top, is.left, is.top
                ));
            }
            if grown_x.abs().max(grown_y.abs()) > by {
                problems.push(format!(
                    "{name} resized {}x{} -> {}x{}",
                    was.width, was.height, is.width, is.height
                ));
            }
        }
        for rect in after.iter().skip(before.len()) {
            problems.push(format!("{name} is new, at {}", at(rect)));
        }
        for rect in before.iter().skip(after.len()) {
            problems.push(format!("{name} is missing (was at {})", at(rect)));
        }
    }
    problems
}
