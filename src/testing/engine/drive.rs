//! Driving the app through a walk: its events, and the taps on what a screen shows.

use std::collections::BTreeSet;

use crate::testing::checks::Size;
use crate::testing::engine::numbers::coordinate;
use crate::testing::player::{PlayConfig, Player};
use crate::testing::text::repr::{repr, repr_list};
use crate::testing::trace::{Frame, Rect, Run};

pub(super) fn middle_of(rect: &Rect) -> (i32, i32) {
    (rect.left + rect.width / 2, rect.top + rect.height / 2)
}

/// Where `@label` taps: the shown part of the drawn text that reads `label`
/// (words a clip hides can't be tapped), else a button
/// the app reports by that name (an icon button draws no words, so its name
/// is only in the report). The last drawn or reported is on top.
pub(super) fn find_label(frame: &Frame, label: &str) -> Result<(i32, i32), String> {
    let mut shown = BTreeSet::new();
    let mut hit = None;
    for text in frame.shown_texts() {
        shown.insert(text.op.text.clone());
        if text.op.text == label {
            hit = Some(text.words);
        }
    }
    if let Some(words) = hit {
        return Ok(middle_of(&words));
    }
    let mut named = BTreeSet::new();
    let mut button = None;
    for report in frame
        .reports
        .iter()
        .filter(|report| report.kind == "button")
    {
        named.insert(report.label.clone());
        if report.label == label {
            button = Some(report);
        }
    }
    if let Some(button) = button {
        return Ok(middle_of(&button.rect));
    }
    let shown: Vec<String> = shown.into_iter().collect();
    let named: Vec<String> = named.into_iter().collect();
    Err(format!(
        "no text or button {} on screen; it shows {} and reports buttons {}",
        repr(label),
        repr_list(&shown),
        repr_list(&named)
    ))
}

/// The back arrow in the bar (above `bar`): three 3 px strokes, or else the
/// way back the app reports (`button role=back`, as an xpui bar's arrow and
/// title do), tapped on its leading square, where the arrow is.
pub(super) fn find_back(frame: &Frame, bar: i32) -> Result<(i32, i32), String> {
    let strokes: Vec<Rect> = frame
        .ops
        .iter()
        .filter(|op| op.kind == "line" && op.width == 3 && op.rect.top < bar)
        .take(3)
        .map(|op| op.rect)
        .collect();
    if strokes.len() < 3 {
        let reported = frame.reports.iter().find(|report| {
            report.kind == "button"
                && report.rect.top < bar
                && report
                    .props
                    .iter()
                    .any(|(key, value)| key == "role" && value == "back")
        });
        return match reported {
            Some(back) => {
                let side = back.rect.width.min(back.rect.height);
                Ok((
                    back.rect.left + side / 2,
                    back.rect.top + back.rect.height / 2,
                ))
            }
            None => Err(
                "no back arrow (three 3 px strokes, or a reported button role=back) in the bar"
                    .into(),
            ),
        };
    }
    let left = strokes.iter().map(|rect| rect.left).min().unwrap_or(0);
    let top = strokes.iter().map(|rect| rect.top).min().unwrap_or(0);
    let right = strokes
        .iter()
        .map(|rect| rect.left + rect.width)
        .max()
        .unwrap_or(0);
    let bottom = strokes
        .iter()
        .map(|rect| rect.top + rect.height)
        .max()
        .unwrap_or(0);
    Ok((i32::midpoint(left, right), i32::midpoint(top, bottom)))
}

pub(super) fn point_event(kind: char, horizontal: i32, vertical: i32) -> String {
    format!("{kind}{horizontal},{vertical};")
}

/// What the player reported so far, with only its last frame (the screen
/// it shows now), and how it ended or waits.
pub(super) fn screen_run(player: &Player) -> Result<Run, String> {
    let mut run = player.screen()?;
    run.code = player.status;
    run.err.clone_from(&player.err);
    Ok(run)
}

/// Everything the player reported, read into a run, with its picture.
fn finished_run(player: Player, png: Vec<u8>) -> Result<Run, String> {
    let (code, err) = (player.status, player.err.clone());
    let mut run = player.into_run()?;
    run.code = code;
    run.err = err;
    run.png = png;
    Ok(run)
}

/// The tap a `@label` (or `@@label`, a long press) event lands as, found on
/// the last frame the player refreshed.
pub(super) fn tap_on_label(
    player: &Player,
    event: &str,
    label: &str,
    size: Size,
) -> Result<String, String> {
    let (long, label) = match label.strip_prefix('@') {
        Some(rest) => (true, rest),
        None => (false, label),
    };
    let screen = screen_run(player)?;
    let Some(last) = screen.frames.last() else {
        return Err(format!("{event}: nothing on screen yet"));
    };
    let (horizontal, vertical) = if label == "back" {
        // A frame that does not show the way back (one a parked app's popup
        // alone drew) still has one where the app told the runner: a tap
        // there is Back, as on a device.
        find_back(last, size.1 / 4).or_else(|missing| {
            player
                .back_button()
                .map(|[left, top, width, height]| {
                    let square = width.min(height);
                    (left + square / 2, top + height / 2)
                })
                .ok_or(missing)
        })?
    } else {
        find_label(last, label)?
    };
    Ok(point_event(
        if long { 'T' } else { 't' },
        horizontal,
        vertical,
    ))
}

/// Runs the events in one player, resolving each tap on a label against the
/// screen it lands on: the player runs the events before it and pauses, and
/// the label is found on its last refreshed frame.
pub(super) fn drive(config: &PlayConfig, events: &[String], size: Size) -> Result<Run, String> {
    let mut player = Player::start(config)?;
    let mut pending = String::new();
    for event in events {
        if let Some(label) = event.strip_prefix('@') {
            if !pending.is_empty() {
                player.events(&std::mem::take(&mut pending));
            }
            pending += &tap_on_label(&player, event, label, size)?;
        } else if (event.starts_with('t') || event.starts_with('T')) && event.contains(',') {
            let (horizontal, vertical) = event[1..].split_once(',').unwrap_or_default();
            let kind = event.chars().next().unwrap_or('t');
            pending += &point_event(
                kind,
                coordinate(horizontal, size.0),
                coordinate(vertical, size.1),
            );
        } else if let Some(typed) = event.strip_prefix("type:") {
            pending += typed;
            pending.push('\n');
        } else {
            pending += event;
        }
    }
    player.events(&pending);
    let png = player.png();
    finished_run(player, png)
}
