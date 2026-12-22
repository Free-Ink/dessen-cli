//! The screen tests: scenario files that read, with a golden for every walk
//! at every golden size it runs at.

use std::path::Path;

use crate::findings::Findings;
use crate::project::Project;
use crate::settings::files::Layers;
use crate::testing::engine::golden_walks;
use crate::testing::engine::options::GOLDEN_SIZE;
use crate::testing::goldens::Goldens;
use crate::testing::spec;

pub(super) fn screen_tests(project: &Project, findings: &mut Findings) {
    let files = match project.scenario_files() {
        Ok(files) => files,
        Err(problem) => {
            findings.error(problem.to_string(), "");
            return;
        }
    };
    if files.is_empty() {
        findings.warn(
            "no screen tests",
            format!(
                "give every screen a walk in {} (dsn test runs them)",
                project.show(&project.tests.join(format!("{}.scenarios", project.binary)))
            ),
        );
        return;
    }
    let sizes =
        match Layers::load(&project.root).and_then(|layers| layers.merged().test.golden_sizes()) {
            Ok(sizes) => sizes,
            Err(problem) => {
                findings.error(
                    format!("{problem:#}"),
                    "test.goldens in dsn.toml names the golden sizes",
                );
                return;
            }
        };
    for file in files {
        scenario_file(project, &file, &sizes, findings);
    }
}

/// One scenario file: that it reads, its manifest, and its goldens at each
/// of `sizes`, the golden sizes.
pub(super) fn scenario_file(
    project: &Project,
    file: &Path,
    sizes: &[String],
    findings: &mut Findings,
) {
    let shown = project.show(file);
    let parsed = match spec::read_spec(&file.to_string_lossy()) {
        Ok(parsed) => parsed,
        Err(problem) => {
            findings.error(
                format!("{shown}: {problem}"),
                "the format is the Dessen CLI's docs/scenarios.md",
            );
            return;
        }
    };
    if !parsed.manifest.is_empty() && !project.root.join(&parsed.manifest).is_file() {
        findings.error(
            format!("{shown}: manifest = {} does not exist", parsed.manifest),
            "the path is from the app's folder",
        );
    }
    for size in sizes {
        golden_files(project, &shown, &parsed, size, findings);
    }
}

/// The goldens of `parsed`'s walks at `size`: one for every walk that runs
/// there, none of a walk that is gone.
fn golden_files(
    project: &Project,
    shown: &str,
    parsed: &spec::Spec,
    size: &str,
    findings: &mut Findings,
) {
    // Said of every size but 480x800, whose messages name none.
    let at = if size == GOLDEN_SIZE {
        String::new()
    } else {
        format!(" at {size}")
    };
    let goldens = Goldens::open(&parsed.golden_root(), &parsed.app, size);
    // Only a walk run at a golden size has a golden there. The folder is
    // shared by every scenario file beside this one that names the same app,
    // so a golden is stale only when none of them has its walk.
    let walks: Vec<&str> = parsed
        .walks
        .iter()
        .filter(|walk| walk.sizes.iter().any(|walk_size| walk_size == size))
        .map(|walk| walk.name.as_str())
        .collect();
    let missing = walks
        .iter()
        .filter(|walk| goldens.find(walk).is_none())
        .count();
    let kept = golden_walks(parsed, size);
    let stale: Vec<&str> = goldens
        .index
        .iter()
        .map(|entry| entry.walk.as_str())
        .filter(|walk| !kept.iter().any(|name| name == walk))
        .collect();
    if missing > 0 {
        findings.warn(
            format!(
                "{shown}: {missing} of {} walks have no golden{at} yet",
                walks.len()
            ),
            "dsn test writes them and fails: look at each picture, then run it again",
        );
    } else {
        findings.good(format!(
            "{shown}: {} walks, each with its golden{at}",
            walks.len()
        ));
    }
    if !stale.is_empty() {
        findings.warn(
            format!(
                "{}: goldens{at} of walks that are gone: {}",
                project.show(goldens.dir()),
                stale.join(", ")
            ),
            "dsn test --update drops them",
        );
    }
}
