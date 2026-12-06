//! What --standards and --coverage list, and what `coverage = full` misses.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use crate::testing::engine::trace_text::without_frame;
use crate::testing::spec::Spec;

/// The key a problem is counted under in --standards: up to its first `:` or
/// `(` on each line, then without a leading frame number.
pub(super) fn rule_of(problem: &str) -> String {
    let mut out = String::new();
    let mut cutting = false;
    for character in problem.chars() {
        if character == '\n' || character == '\r' {
            cutting = false;
        } else if cutting {
            continue;
        } else if character == ':' || character == '(' {
            cutting = true;
            continue;
        }
        out.push(character);
    }
    without_frame(&out).to_string()
}

pub(super) fn padded(text: &str, width: usize) -> String {
    format!(
        "{text}{}",
        " ".repeat(width.saturating_sub(text.chars().count()))
    )
}

/// Per size and screen: what was reported, and what checks named.
pub(super) type Cover = BTreeMap<(String, String), (BTreeSet<String>, BTreeSet<String>)>;

/// Per rule broken (--standards): the walks that broke it.
pub(super) type Broken = BTreeMap<String, Vec<String>>;

/// What one app's walks found, for the summaries after them.
#[derive(Default)]
pub(super) struct Found {
    /// Walks run.
    pub(super) checked: usize,
    /// Walks (and coverage screens) that failed.
    pub(super) failed: usize,
    pub(super) broken: Broken,
    pub(super) cover: Cover,
}

/// What the checks name of what each screen reports, per screen and in all.
pub(super) fn report_coverage(
    out: &mut dyn Write,
    spec: &Spec,
    cover: &Cover,
) -> std::io::Result<()> {
    writeln!(
        out,
        "{} (coverage: {})",
        spec.app,
        if spec.full_coverage { "full" } else { "report" }
    )?;
    let (mut total, mut named) = (0, 0);
    for ((size, screen), (reported, checked)) in cover {
        let hit = reported.iter().filter(|id| checked.contains(*id)).count();
        total += reported.len();
        named += hit;
        let place = format!("{screen}@{size}");
        let pad = " ".repeat(28usize.saturating_sub(place.len()));
        writeln!(
            out,
            "    {place}{pad} {hit:>3} of {:>3} reported things checked",
            reported.len()
        )?;
        for id in reported.iter().filter(|id| !checked.contains(*id)) {
            writeln!(out, "        not checked: {id}")?;
        }
    }
    if let Some(percent) = (100 * named).checked_div(total) {
        writeln!(out, "    total: {named} of {total} ({percent}%)")
    } else {
        writeln!(
            out,
            "    total: nothing reported (dsn_describe); texts and buttons can still be checked"
        )
    }
}

/// What each rule an app breaks of the standards (--standards).
pub(super) fn report_standards(
    out: &mut dyn Write,
    spec: &Spec,
    broken: &Broken,
) -> std::io::Result<()> {
    let declared = if spec.standards.is_empty() {
        "none".to_string()
    } else {
        spec.standards.join(" ")
    };
    writeln!(out, "{} (declares: {declared})", spec.app)?;
    for (rule, places) in broken {
        writeln!(
            out,
            "    {} {:>3} walks, e.g. {}",
            padded(rule, 66),
            places.len(),
            places[0]
        )?;
    }
    if broken.is_empty() {
        writeln!(out, "    meets every standard")?;
    }
    Ok(())
}

/// `coverage = full`: a screen fails for each reported thing no check names.
/// Gives how many screens failed.
pub(super) fn report_missed_coverage(
    out: &mut dyn Write,
    spec: &Spec,
    cover: &Cover,
) -> std::io::Result<usize> {
    let mut failed = 0;
    for ((size, screen), (reported, named)) in cover {
        let missed: Vec<&String> = reported.iter().filter(|id| !named.contains(*id)).collect();
        if missed.is_empty() {
            continue;
        }
        failed += 1;
        writeln!(out, "  FAIL  {} coverage, screen {screen}@{size}", spec.app)?;
        for id in missed {
            writeln!(out, "        {id} is reported and no check names it")?;
        }
    }
    Ok(failed)
}
