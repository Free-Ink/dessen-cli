//! A whole run's trace, read into frames.

use crate::testing::trace::described::parse_described;
use crate::testing::trace::ops::parse_op;
use crate::testing::trace::{Frame, Run};

/// Reads trace lines into a run; `Err` names an unreadable line.
pub fn read_run(lines: &[String]) -> Result<Run, String> {
    let mut run = Run::default();
    let mut ops = Vec::new();
    let mut reports = Vec::new();
    for line in lines {
        if line.starts_with("describe ") {
            reports
                .push(parse_described(line).ok_or_else(|| format!("unreadable report: {line}"))?);
        } else if line == "refresh" {
            run.frames.push(Frame {
                ops: std::mem::take(&mut ops),
                reports: std::mem::take(&mut reports),
            });
        } else if let Some(rest) = line.strip_prefix("# line heights ") {
            // As sscanf("%d %d %d") reads them: as many as parse, the rest left.
            for (slot, word) in run.line_heights.iter_mut().zip(rest.split_whitespace()) {
                match word.parse() {
                    Ok(height) => *slot = height,
                    Err(_) => break,
                }
            }
        } else if line.starts_with('[') {
            run.notes.push(line.clone());
        } else if !line.is_empty() && !line.starts_with('#') {
            ops.push(parse_op(line).ok_or_else(|| format!("unreadable draw call: {line}"))?);
        }
    }
    run.pending = ops;
    run.pending_reports = reports;
    Ok(run)
}
