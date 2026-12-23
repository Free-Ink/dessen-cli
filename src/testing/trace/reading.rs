//! A whole run's trace, read into frames.

use crate::testing::trace::described::parse_described;
use crate::testing::trace::ops::parse_op;
use crate::testing::trace::{Described, Frame, Op, Run};

/// Reads trace lines into a run; `Err` names an unreadable line.
#[cfg(test)]
pub fn read_run(lines: &[String]) -> Result<Run, String> {
    let mut reader = Reader::default();
    for line in lines {
        reader.read(line);
    }
    reader.into_run()
}

/// A trace read one line at a time, as a run prints it, so what was read
/// so far is never read again.
///
/// `# held` is a frame the runner kept off the panel, refreshed while the
/// Back that stopped a download was on its way: what it drew is set aside,
/// and the next frame is what is drawn after it. `# unheld` shows it after
/// all (the Back drew nothing), ahead of what is drawn since.
#[derive(Default)]
pub struct Reader {
    run: Run,
    ops: Vec<Op>,
    reports: Vec<Described>,
    held: (Vec<Op>, Vec<Described>),
    /// The first unreadable line: nothing after it is read.
    unreadable: Option<String>,
}

impl Reader {
    /// Reads one more line.
    pub fn read(&mut self, line: &str) {
        if self.unreadable.is_none()
            && let Err(error) = self.read_line(line)
        {
            self.unreadable = Some(error);
        }
    }

    fn read_line(&mut self, line: &str) -> Result<(), String> {
        if line == "# held" {
            self.held = (
                std::mem::take(&mut self.ops),
                std::mem::take(&mut self.reports),
            );
        } else if line == "# unheld" {
            let (mut held_ops, mut held_reports) = std::mem::take(&mut self.held);
            held_ops.append(&mut self.ops);
            held_reports.append(&mut self.reports);
            (self.ops, self.reports) = (held_ops, held_reports);
        } else if line.starts_with("describe ") {
            self.reports
                .push(parse_described(line).ok_or_else(|| format!("unreadable report: {line}"))?);
        } else if line == "refresh" {
            self.held = (Vec::new(), Vec::new());
            self.run.frames.push(Frame {
                ops: std::mem::take(&mut self.ops),
                reports: std::mem::take(&mut self.reports),
            });
        } else if let Some(rest) = line.strip_prefix("# line heights ") {
            // As sscanf("%d %d %d") reads them: as many as parse, the rest left.
            let heights = &mut self.run.line_heights;
            for (slot, word) in heights.iter_mut().zip(rest.split_whitespace()) {
                match word.parse() {
                    Ok(height) => *slot = height,
                    Err(_) => break,
                }
            }
        } else if line.starts_with('[') {
            self.run.notes.push(line.to_string());
        } else if !line.is_empty() && !line.starts_with('#') {
            self.ops
                .push(parse_op(line).ok_or_else(|| format!("unreadable draw call: {line}"))?);
        }
        Ok(())
    }

    /// The run read so far with only its last frame (the screen shown
    /// now): as long to make at the end of a long run as at its start.
    pub fn screen(&self) -> Result<Run, String> {
        self.readable()?;
        Ok(Run {
            frames: self.run.frames.last().cloned().into_iter().collect(),
            notes: self.run.notes.clone(),
            pending: self.ops.clone(),
            pending_reports: self.reports.clone(),
            line_heights: self.run.line_heights,
            ..Run::default()
        })
    }

    /// The whole run read.
    pub fn into_run(self) -> Result<Run, String> {
        self.readable()?;
        Ok(Run {
            pending: self.ops,
            pending_reports: self.reports,
            ..self.run
        })
    }

    fn readable(&self) -> Result<(), String> {
        self.unreadable.clone().map_or(Ok(()), Err)
    }
}
