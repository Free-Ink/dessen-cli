//! A walk's trace as text: what --show prints and what a golden keeps.

use std::collections::BTreeSet;
use std::fmt::Write;

use crate::testing::engine::golden::DIFF_LINES;
use crate::testing::spec::{Spec, Walk};
use crate::testing::trace::Run;

pub(super) fn trace_text(spec: &Spec, walk: &Walk, size: &str, run: &Run) -> String {
    let mut world = String::new();
    if !walk.fs.is_empty() {
        let _ = write!(world, " fs={}", walk.fs);
    }
    if !walk.net.is_empty() {
        let _ = write!(world, " net={}", walk.net);
    }
    let mut out = format!(
        "# {} {} @{size} board={}{world}\n# events:",
        spec.app, walk.name, walk.board
    );
    for event in &walk.events {
        out += " ";
        out += event;
    }
    if walk.events.is_empty() {
        out += " ";
    }
    let _ = write!(
        out,
        "\n# frames: {}, then {}\n# line heights {} {} {}\n",
        run.frames.len(),
        run.ending(),
        run.line_heights[0],
        run.line_heights[1],
        run.line_heights[2]
    );
    if let Some(last) = run.frames.last() {
        for op in &last.ops {
            out += &op.line;
            out.push('\n');
        }
        for report in &last.reports {
            out += &report.line;
            out.push('\n');
        }
    }
    if !run.pending.is_empty() || !run.pending_reports.is_empty() {
        out += "# drawn after the last refresh:\n";
        for op in &run.pending {
            out += &op.line;
            out.push('\n');
        }
        for report in &run.pending_reports {
            out += &report.line;
            out.push('\n');
        }
    }
    out
}

pub(super) fn cut(mut lines: Vec<String>) -> Vec<String> {
    if lines.len() <= DIFF_LINES {
        return lines;
    }
    let more = lines.len() - DIFF_LINES;
    lines.truncate(DIFF_LINES);
    lines.push(format!("... {more} more"));
    lines
}

/// Without a leading `frame <n>: `.
pub(super) fn without_frame(problem: &str) -> &str {
    let Some(rest) = problem.strip_prefix("frame ") else {
        return problem;
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return problem;
    }
    rest[digits..].strip_prefix(": ").unwrap_or(problem)
}

pub(super) fn dedupe(items: Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    items
        .into_iter()
        .filter(|item| seen.insert(without_frame(item).to_string()))
        .collect()
}
