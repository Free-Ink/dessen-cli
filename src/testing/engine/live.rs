//! The checks every frame of a walk gets, and the hand-written ones on its last screen.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::testing::checks::{ALWAYS, STANDARDS};
use crate::testing::engine::options::Options;
use crate::testing::engine::trace_text::{dedupe, trace_text};
use crate::testing::intent::Thing;
use crate::testing::intent::judge::run_check;
use crate::testing::intent::things::things;
use crate::testing::spec::lines::parse_size;
use crate::testing::spec::{Spec, Walk};
use crate::testing::text::repr::{repr, repr_list};
use crate::testing::trace::{Frame, Run};

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Outcome {
    pub(super) problems: Vec<String>,
    pub(super) notes: Vec<String>,
    /// Coverage: every reported thing on the last screen, and those a check named.
    pub(super) reported: Vec<String>,
    pub(super) named: BTreeSet<String>,
}

pub(super) fn thing_id(thing: &Thing) -> String {
    format!(
        "{} at {},{} {}x{}",
        thing.name(),
        thing.rect.left,
        thing.rect.top,
        thing.rect.width,
        thing.rect.height
    )
}

/// The walk's hand-written checks on its last screen, and what they named.
pub(super) fn run_checks(walk: &Walk, frame: &Frame, outcome: &mut Outcome) {
    let all = things(frame);
    // Words are pinned by the goldens and by expect=: a reported text is
    // checkable, and no check has to name it.
    outcome.reported.extend(
        all.iter()
            .filter(|thing| thing.reported && thing.kind != "text")
            .map(thing_id),
    );
    for check in &walk.checks {
        let mut named = Vec::new();
        let result = run_check(check, &all, &mut named);
        outcome.named.extend(
            named
                .iter()
                .filter(|&&index| all[index].reported)
                .map(|&index| thing_id(&all[index])),
        );
        if let Err(problem) = result {
            outcome.problems.push(format!("[check] {problem}"));
        }
    }
}

/// The checks that need no golden: the screen the walk is for, the same
/// picture twice, the rules on every frame, the standards and the
/// hand-written checks on the last.
pub(super) fn live_checks(
    options: &Options,
    spec: &Spec,
    walk: &Walk,
    size: &str,
    result: &Run,
    again: Option<&Run>,
    outcome: &mut Outcome,
) {
    let report = options.standards;
    let dimensions = parse_size(size).unwrap_or((0, 0));
    let problems = &mut outcome.problems;
    // The runner's words: the message, or the size the heap could not give.
    if let Some(panic) = result.panic() {
        problems.push(panic.to_string());
    }
    match result.frames.last() {
        Some(last) if !result.png.is_empty() => {
            let texts = last.shown_texts();
            if !walk.expect.is_empty()
                && !texts.iter().any(|text| text.op.text.contains(&walk.expect))
            {
                // the walk did not reach the screen it is for: a tap that missed
                let shown: BTreeSet<&str> =
                    texts.iter().map(|text| text.op.text.as_str()).collect();
                let shown: Vec<&str> = shown.into_iter().collect();
                problems.push(format!(
                    "did not reach its screen: no text with {} on it (it shows {})",
                    repr(&walk.expect),
                    repr_list(&shown)
                ));
            }
        }
        _ => problems.push(format!(
            "nothing was drawn and refreshed ({})",
            result.ending()
        )),
    }
    if let Some(again) = again
        && (again.png != result.png
            || trace_text(spec, walk, size, again) != trace_text(spec, walk, size, result))
    {
        problems.push("the same walk drew a different picture the second time (standard 9)".into());
    }
    for (index, frame) in result.frames.iter().enumerate() {
        for (name, check) in ALWAYS {
            if !walk.skip.contains(name) {
                for problem in check(frame, dimensions, result, walk.pushed) {
                    problems.push(format!("frame {}: [{name}] {problem}", index + 1));
                }
            }
        }
    }
    if let Some(last) = result.frames.last() {
        for (name, check) in STANDARDS {
            let wanted = report || spec.standards.iter().any(|standard| standard == name);
            if wanted && !walk.skip.contains(name) {
                for problem in check(last, dimensions, result, walk.pushed) {
                    problems.push(format!("[{name}] {problem}"));
                }
            }
        }
        run_checks(walk, last, outcome);
    }
    outcome.problems = dedupe(std::mem::take(&mut outcome.problems));
}
