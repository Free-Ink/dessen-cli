//! Each walk of a scenario file at each size: run, checked, compared, reported.

use std::io::Write;
use std::path::Path;

use crate::testing::checks::Size;
use crate::testing::engine::drive::drive;
use crate::testing::engine::files::{TempDir, join, write_file};
use crate::testing::engine::golden::compare_with_golden;
use crate::testing::engine::listing::{Cover, Found, rule_of};
use crate::testing::engine::live::{Outcome, live_checks};
use crate::testing::engine::options::{GOLDEN_SIZE, Options};
use crate::testing::engine::trace_text::trace_text;
use crate::testing::fixtures::storage;
use crate::testing::goldens::Goldens;
use crate::testing::player::PlayConfig;
use crate::testing::spec::lines::parse_size;
use crate::testing::spec::{Spec, Walk};
use crate::testing::trace::Run;

/// Runs every walk of a scenario file at each of its sizes, printing what
/// failed (not with --standards or --coverage, which only gather).
pub(super) fn run_walks(
    out: &mut dyn Write,
    options: &Options,
    spec: &Spec,
    image: &str,
    goldens: &mut Goldens,
) -> std::io::Result<Found> {
    let mut found = Found::default();
    // What each walk reported and named, merged per screen once every walk
    // has drawn: a first run knows only then which walks share a screen.
    let mut by_walk = Cover::new();
    for walk in &spec.walks {
        for size in &walk.sizes {
            if !selected(options, spec, walk, size) {
                continue;
            }
            found.checked += 1;
            let label = format!("{}/{}@{size}", spec.app, walk.name);
            let outcome = check_walk(out, options, spec, walk, image, size, goldens);
            let walked = by_walk
                .entry((size.clone(), walk.name.clone()))
                .or_default();
            walked.0.extend(outcome.reported.iter().cloned());
            walked.1.extend(outcome.named.iter().cloned());
            if options.standards {
                for problem in &outcome.problems {
                    found
                        .broken
                        .entry(rule_of(problem))
                        .or_default()
                        .push(label.clone());
                }
                continue;
            }
            if options.coverage {
                continue;
            }
            for note in &outcome.notes {
                writeln!(out, "  note  {label}: {note}")?;
            }
            if !outcome.problems.is_empty() {
                found.failed += 1;
                writeln!(out, "  FAIL  {label}")?;
                for problem in &outcome.problems {
                    writeln!(out, "        {problem}")?;
                }
            }
            out.flush()?;
        }
    }
    for ((size, walk), (reported, named)) in by_walk {
        let screen = found
            .cover
            .entry((size, goldens.screen_name(&walk)))
            .or_default();
        screen.0.extend(reported);
        screen.1.extend(named);
    }
    Ok(found)
}

/// Whether --only and --sizes (and --coverage's one size) leave this walk at
/// this size to run.
pub(super) fn selected(options: &Options, spec: &Spec, walk: &Walk, size: &str) -> bool {
    if !options.only.is_empty()
        && options.only != spec.app
        && options.only != format!("{}/{}", spec.app, walk.name)
    {
        return false;
    }
    if !options.sizes.is_empty() && !options.sizes.iter().any(|wanted| wanted == size) {
        return false;
    }
    // --coverage: the golden size, or a walk's first size when it has none.
    let has_golden = walk.sizes.iter().any(|walk_size| walk_size == GOLDEN_SIZE);
    let first = if has_golden {
        GOLDEN_SIZE
    } else {
        walk.sizes[0].as_str()
    };
    !(options.coverage && options.sizes.is_empty() && size != first)
}

/// One walk at one size: the live checks, the standards, and at the golden
/// size the comparison with its golden. With --standards it checks every
/// standard and compares nothing.
pub(super) fn check_walk(
    out: &mut dyn Write,
    options: &Options,
    spec: &Spec,
    walk: &Walk,
    image: &str,
    size: &str,
    goldens: &mut Goldens,
) -> Outcome {
    let mut outcome = Outcome::default();
    let dimensions = parse_size(size).unwrap_or((0, 0));
    let (result, again) = match walk_runs(options, spec, walk, image, dimensions) {
        Ok(runs) => runs,
        Err(error) => {
            outcome.problems.push(if error.starts_with("unreadable") {
                error
            } else {
                format!("could not walk: {error}")
            });
            return outcome;
        }
    };
    live_checks(
        options,
        spec,
        walk,
        size,
        &result,
        again.as_ref(),
        &mut outcome,
    );
    if options.standards || options.coverage || result.png.is_empty() {
        return outcome;
    }

    if options.show {
        let _ = out.write_all(trace_text(spec, walk, size, &result).as_bytes());
    }
    let Some(last) = result.frames.last() else {
        return outcome;
    };
    if size != GOLDEN_SIZE {
        // no golden: the picture is kept under build/ for a look
        write_file(
            &join(
                &options.root,
                &format!("build/screens/{}/{}@{size}.png", spec.app, walk.name),
            ),
            &result.png,
        );
        return outcome;
    }
    compare_with_golden(options, spec, walk, &result, last, goldens, &mut outcome);
    outcome
}

/// Runs a walk at a size, and a second time, on a fresh copy of its storage,
/// to see it draws the same (not with --standards).
pub(super) fn walk_runs(
    options: &Options,
    spec: &Spec,
    walk: &Walk,
    image: &str,
    size: Size,
) -> Result<(Run, Option<Run>), String> {
    let mut config = PlayConfig {
        image: image.to_string(),
        width: size.0,
        height: size.1,
        board: walk.board.clone(),
        manifest: (!spec.manifest.is_empty()).then(|| join(&options.root, &spec.manifest)),
        ..PlayConfig::default()
    };
    let scratch = TempDir::new().map_err(|error| format!("a temporary folder: {error}"))?;
    let base = Path::new(&spec.path).parent().unwrap_or(Path::new("."));
    (config.fs_root, config.net_root) =
        storage(&walk.fs, &walk.net, base, &scratch.path().join("first"))?;
    let result = drive(&config, &walk.events, size)?;
    let again = if options.standards {
        None
    } else {
        (config.fs_root, config.net_root) =
            storage(&walk.fs, &walk.net, base, &scratch.path().join("again"))?;
        Some(drive(&config, &walk.events, size)?)
    };
    Ok((result, again))
}
