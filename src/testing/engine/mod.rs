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
use crate::testing::engine::options::Options;
use crate::testing::engine::walks::{Walked, run_walks, walk_and_check};
use crate::testing::goldens::{Goldens, size_suffix};
use crate::testing::spec::{Spec, read_spec};

/// A worker's walk: the walk at `walk` in the scenario file at `spec`, at
/// `size` on `image`, run and given the live checks.
pub fn walked(
    options: &Options,
    spec: &str,
    walk: usize,
    image: &str,
    size: &str,
) -> Result<Walked, String> {
    let spec = read_spec(spec)?;
    let walk = spec
        .walks
        .get(walk)
        .ok_or_else(|| format!("{}: no walk {walk}", spec.path))?;
    Ok(walk_and_check(options, &spec, walk, image, size))
}

/// Runs one scenario file and reports on it; gives the walks it ran and how
/// many failed.
fn run_spec(
    out: &mut dyn Write,
    options: &Options,
    spec: &Spec,
    image: &str,
) -> std::io::Result<(usize, usize)> {
    let mut goldens: Vec<Goldens> = options
        .goldens
        .iter()
        .map(|size| Goldens::open(&spec.golden_root(), &spec.app, size))
        .collect();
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
    let stamp = format!("dessen {}", options.version);
    for kept in &mut goldens {
        let order = golden_walks(spec, kept.size());
        if !options.update && !kept.drawn_by.is_empty() && kept.drawn_by != stamp {
            writeln!(
                out,
                "  note  {}{}: its goldens were drawn by {}; this is {stamp}",
                spec.app,
                size_suffix(kept.size()),
                kept.drawn_by
            )?;
        }
        kept.save(&order, options.update, &options.version)?;
    }
    Ok((found.checked, found.failed))
}

/// The walks whose goldens at `size` a save of `spec`'s keeps: those of every
/// scenario file beside it that names the same app, itself included, that run
/// at `size`, in the order of their file names, whether or not this run reads
/// them. The files share one golden folder, so an update from one keeps the
/// others'.
pub fn golden_walks(spec: &Spec, size: &str) -> Vec<String> {
    let folder = Path::new(&spec.path)
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|file| file.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "scenarios")
        })
        .filter(|path| path.as_path() != Path::new(&spec.path))
        .collect();
    paths.push(Path::new(&spec.path).to_path_buf());
    paths.sort_by(|left, right| left.file_name().cmp(&right.file_name()));
    let mut order: Vec<String> = Vec::new();
    for path in paths {
        let read = if path.as_path() == Path::new(&spec.path) {
            None
        } else {
            read_spec(&path.to_string_lossy()).ok()
        };
        let file = read.as_ref().unwrap_or(spec);
        if file.app != spec.app {
            continue;
        }
        for walk in &file.walks {
            if walk.sizes.iter().any(|walk_size| walk_size == size) && !order.contains(&walk.name) {
                order.push(walk.name.clone());
            }
        }
    }
    order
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
