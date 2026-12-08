//! The engine: each walk run on the dessen runtime in a fixed world (the clock,
//! the time zone, the random numbers), drawn through `FreeInk`'s own framebuffer
//! with real fonts, then checked and compared with its golden.

mod drive;
mod files;
mod golden;
mod listing;
mod live;
mod numbers;
pub mod options;
pub mod steps;
mod trace_text;
mod walks;

use std::io::Write;
use std::path::Path;

use crate::testing::engine::files::join;
use crate::testing::engine::listing::{report_coverage, report_missed_coverage, report_standards};
use crate::testing::engine::options::{GOLDEN_SIZE, Options};
use crate::testing::engine::walks::run_walks;
use crate::testing::goldens::Goldens;
use crate::testing::spec::{Spec, read_spec};

/// Runs one scenario file and reports on it; gives the walks it ran and how
/// many failed.
fn run_spec(
    out: &mut dyn Write,
    options: &Options,
    spec: &Spec,
    image: &str,
) -> std::io::Result<(usize, usize)> {
    let mut goldens = Goldens::open(&spec.golden_root(), &spec.app);
    let mut found = run_walks(out, options, spec, image, &mut goldens)?;
    if options.standards {
        report_standards(out, spec, &found.broken)?;
        return Ok((found.checked, found.failed));
    }
    if options.coverage {
        report_coverage(out, spec, &found.cover)?;
        return Ok((found.checked, found.failed));
    }
    if spec.full_coverage {
        found.failed += report_missed_coverage(out, spec, &found.cover)?;
    }
    let mut order: Vec<String> = Vec::new();
    for walk in &spec.walks {
        if walk.sizes.iter().any(|size| size == GOLDEN_SIZE) && !order.contains(&walk.name) {
            order.push(walk.name.clone());
        }
    }
    let stamp = format!("dessen {}", options.version);
    if !options.update && !goldens.drawn_by.is_empty() && goldens.drawn_by != stamp {
        writeln!(
            out,
            "  note  {}: its goldens were drawn by {}; this is {stamp}",
            spec.app, goldens.drawn_by
        )?;
    }
    goldens.save(&order, options.update, &options.version)?;
    Ok((found.checked, found.failed))
}

/// Runs the walks; prints what failed and a summary to `out`, errors (a bad
/// scenario file) to `err`. 0 when every walk passed, 1 when one failed, 2 on
/// an error. --standards and --coverage return 0 unless a file is unreadable.
pub fn run(options: &Options, out: &mut dyn Write, err: &mut dyn Write) -> std::io::Result<i32> {
    let (mut failed, mut checked) = (0, 0);
    for (path, image_override) in &options.files {
        let spec = match read_spec(path) {
            Ok(spec) => spec,
            Err(error) => {
                writeln!(err, "{error}")?;
                return Ok(2);
            }
        };
        let image = if image_override.is_empty() {
            join(&options.root, &format!("build/{}.bin", spec.app))
        } else {
            image_override.clone()
        };
        if !Path::new(&image).exists() {
            writeln!(err, "{image}: no such app image; build it first")?;
            return Ok(2);
        }
        let (walks, walks_failed) = run_spec(out, options, &spec, &image)?;
        checked += walks;
        failed += walks_failed;
    }
    if options.standards || options.coverage {
        return Ok(0);
    }
    writeln!(
        out,
        "screen tests: {checked} walks, {failed} failed (tolerance {} px)",
        options.tolerance
    )?;
    Ok(i32::from(failed > 0))
}

#[cfg(test)]
mod tests;
