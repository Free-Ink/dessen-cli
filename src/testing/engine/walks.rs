//! Each walk of a scenario file at each size: run, checked, compared, reported.

use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::testing::checks::Size;
use crate::testing::engine::drive::drive;
use crate::testing::engine::files::{TempDir, join, write_file};
use crate::testing::engine::golden::compare_with_golden;
use crate::testing::engine::listing::{Cover, Found, rule_of};
use crate::testing::engine::live::{Outcome, live_checks};
use crate::testing::engine::options::Options;
use crate::testing::engine::trace_text::trace_text;
use crate::testing::fixtures::storage;
use crate::testing::goldens::Goldens;
use crate::testing::player::PlayConfig;
use crate::testing::spec::lines::parse_size;
use crate::testing::spec::{Spec, Walk};
use crate::testing::trace::Run;
use crate::testing::workers::{Job, in_order};

/// Runs every walk of a scenario file at each of its sizes, printing what
/// failed (not with --standards or --coverage, which only gather). With
/// `jobs` above one, the walks run side by side, each in a copy of dsn, and
/// are taken in order.
pub(super) fn run_walks(
    out: &mut dyn Write,
    options: &Options,
    spec: &Spec,
    image: &str,
    goldens: &mut [Goldens],
) -> std::io::Result<Found> {
    let mut found = Found::default();
    // What each walk reported and named, merged per screen once every walk
    // has drawn: a first run knows only then which walks share a screen.
    let mut by_walk = Cover::new();
    let mut picked = Vec::new();
    for (index, walk) in spec.walks.iter().enumerate() {
        for size in &walk.sizes {
            if selected(options, spec, walk, size) {
                picked.push((index, size.clone()));
            }
        }
    }
    let jobs: Vec<Job> = picked
        .iter()
        .map(|(walk, size)| Job::Walk {
            options: options.clone(),
            spec: spec.path.clone(),
            walk: *walk,
            image: image.to_string(),
            size: size.clone(),
        })
        .collect();
    let here = |index: usize| {
        let (walk, size) = &picked[index];
        Ok(walk_and_check(
            options,
            spec,
            &spec.walks[*walk],
            image,
            size,
        ))
    };
    in_order(&jobs, options.jobs, here, |index, walked| {
        let (walk, size) = &picked[index];
        let walk = &spec.walks[*walk];
        found.checked += 1;
        let label = format!("{}/{}@{size}", spec.app, walk.name);
        let walked = walked.unwrap_or_else(Walked::failed);
        let outcome = check_walk(out, options, spec, walk, size, goldens, walked);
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
            return Ok(());
        }
        if options.coverage {
            return Ok(());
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
        out.flush()
    })?;
    for ((size, walk), (reported, named)) in by_walk {
        let name = screen_name(goldens, &size, &walk);
        let screen = found.cover.entry((size, name)).or_default();
        screen.0.extend(reported);
        screen.1.extend(named);
    }
    Ok(found)
}

/// The screen `walk` ends on at `size`, as that size's goldens name it; at a
/// size without goldens, as the first golden size's do.
fn screen_name(goldens: &[Goldens], size: &str, walk: &str) -> String {
    goldens
        .iter()
        .find(|kept| kept.size() == size)
        .or(goldens.first())
        .map_or_else(|| walk.to_string(), |kept| kept.screen_name(walk))
}

/// Whether --only and --sizes (and --coverage's sizes) leave this walk at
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
    // --coverage: the golden sizes, or a walk's first size when it has none.
    let golden = |wanted: &String| options.goldens.contains(wanted);
    let counted = if walk.sizes.iter().any(golden) {
        golden(&size.to_string())
    } else {
        size == walk.sizes[0]
    };
    !(options.coverage && options.sizes.is_empty() && !counted)
}

/// What a walk at a size gave before its golden: what the live checks
/// found, its last screen (a run with only its last frame; none when there
/// is nothing to compare), and its trace as --show prints it.
#[derive(Default, Serialize, Deserialize)]
pub struct Walked {
    outcome: Outcome,
    screen: Option<Run>,
    shown: Option<String>,
}

impl Walked {
    /// A walk that could not run.
    fn failed(problem: String) -> Self {
        let mut walked = Walked::default();
        walked
            .outcome
            .problems
            .push(if problem.starts_with("unreadable") {
                problem
            } else {
                format!("could not walk: {problem}")
            });
        walked
    }
}

/// One walk at one size, run and given the live checks and the standards.
/// With --standards it checks every standard.
pub(super) fn walk_and_check(
    options: &Options,
    spec: &Spec,
    walk: &Walk,
    image: &str,
    size: &str,
) -> Walked {
    let (result, again) = match walk_runs(options, spec, walk, image, size) {
        Ok(runs) => runs,
        Err(error) => return Walked::failed(error),
    };
    let mut outcome = Outcome::default();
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
        return Walked {
            outcome,
            ..Walked::default()
        };
    }
    let shown = options.show.then(|| trace_text(spec, walk, size, &result));
    let screen = Run {
        frames: result.frames.last().cloned().into_iter().collect(),
        ..result
    };
    Walked {
        outcome,
        screen: Some(screen),
        shown,
    }
}

/// What a walk gave, then at a golden size the comparison with its golden
/// there (not with --standards or --coverage, which compare nothing).
fn check_walk(
    out: &mut dyn Write,
    options: &Options,
    spec: &Spec,
    walk: &Walk,
    size: &str,
    goldens: &mut [Goldens],
    walked: Walked,
) -> Outcome {
    let Walked {
        mut outcome,
        screen,
        shown,
    } = walked;
    let Some(result) = screen else {
        return outcome;
    };
    if let Some(text) = shown {
        let _ = out.write_all(text.as_bytes());
    }
    let Some(last) = result.frames.last() else {
        return outcome;
    };
    let Some(kept) = goldens.iter_mut().find(|kept| kept.size() == size) else {
        // no golden: the picture is kept under build/ for a look
        write_file(
            &join(
                &options.root,
                &format!("build/screens/{}/{}@{size}.png", spec.app, walk.name),
            ),
            &result.png,
        );
        return outcome;
    };
    compare_with_golden(options, spec, walk, &result, last, kept, &mut outcome);
    outcome
}

/// Runs a walk at a size, and a second time, on a fresh copy of its storage,
/// to see it draws the same: at the golden sizes only, and not with
/// --standards.
pub(super) fn walk_runs(
    options: &Options,
    spec: &Spec,
    walk: &Walk,
    image: &str,
    size: &str,
) -> Result<(Run, Option<Run>), String> {
    let dimensions: Size = parse_size(size).unwrap_or((0, 0));
    let mut config = PlayConfig {
        image: image.to_string(),
        width: dimensions.0,
        height: dimensions.1,
        board: walk.board.clone(),
        covers: walk.covers,
        manifest: (!spec.manifest.is_empty()).then(|| join(&options.root, &spec.manifest)),
        ..PlayConfig::default()
    };
    let scratch = TempDir::new().map_err(|error| format!("a temporary folder: {error}"))?;
    let base = Path::new(&spec.path).parent().unwrap_or(Path::new("."));
    (config.fs_root, config.net_root) =
        storage(&walk.fs, &walk.net, base, &scratch.path().join("first"))?;
    let result = drive(&config, &walk.events, dimensions)?;
    let again = !options.standards && options.goldens.iter().any(|golden| golden == size);
    let again = if again {
        (config.fs_root, config.net_root) =
            storage(&walk.fs, &walk.net, base, &scratch.path().join("again"))?;
        Some(drive(&config, &walk.events, dimensions)?)
    } else {
        None
    };
    Ok((result, again))
}
