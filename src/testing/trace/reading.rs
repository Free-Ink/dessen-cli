//! A whole run's trace, read into frames.

use crate::testing::trace::described::parse_described;
use crate::testing::trace::ops::parse_op;
use crate::testing::trace::{Frame, Run};

/// Reads trace lines into a run; `Err` names an unreadable line.
///
/// `# held` is a frame the runner kept off the panel, refreshed while the
/// Back that stopped a download was on its way: what it drew is set aside,
/// and the next frame is what is drawn after it. `# unheld` shows it after
/// all (the Back drew nothing), ahead of what is drawn since.
pub fn read_run(lines: &[String]) -> Result<Run, String> {
    let mut run = Run::default();
    let mut ops = Vec::new();
    let mut reports = Vec::new();
    let mut held = (Vec::new(), Vec::new());
    for line in lines {
        if line == "# held" {
            held = (std::mem::take(&mut ops), std::mem::take(&mut reports));
        } else if line == "# unheld" {
            let (mut held_ops, mut held_reports) = std::mem::take(&mut held);
            held_ops.append(&mut ops);
            held_reports.append(&mut reports);
            (ops, reports) = (held_ops, held_reports);
        } else if line.starts_with("describe ") {
            reports
                .push(parse_described(line).ok_or_else(|| format!("unreadable report: {line}"))?);
        } else if line == "refresh" {
            held = (Vec::new(), Vec::new());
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
