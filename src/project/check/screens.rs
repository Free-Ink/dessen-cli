//! The screen tests: scenario files that read, with a golden for every walk.

use std::path::Path;

use crate::findings::Findings;
use crate::project::Project;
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
    for file in files {
        scenario_file(project, &file, findings);
    }
}

pub(super) fn scenario_file(project: &Project, file: &Path, findings: &mut Findings) {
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
    let goldens = Goldens::open(&parsed.golden_root(), &parsed.app);
    // Only a walk run at the golden size has a golden. The folder is shared
    // by every scenario file beside this one that names the same app, so a
    // golden is stale only when none of them has its walk.
    let walks: Vec<&str> = parsed
        .walks
        .iter()
        .filter(|walk| walk.sizes.iter().any(|size| size == GOLDEN_SIZE))
        .map(|walk| walk.name.as_str())
        .collect();
    let missing = walks
        .iter()
        .filter(|walk| goldens.find(walk).is_none())
        .count();
    let kept = golden_walks(&parsed);
    let stale: Vec<&str> = goldens
        .index
        .iter()
        .map(|entry| entry.walk.as_str())
        .filter(|walk| !kept.iter().any(|name| name == walk))
        .collect();
    if missing > 0 {
        findings.warn(
            format!(
                "{shown}: {missing} of {} walks have no golden yet",
                walks.len()
            ),
            "dsn test writes them and fails: look at each picture, then run it again",
        );
    } else {
        findings.good(format!(
            "{shown}: {} walks, each with its golden",
            walks.len()
        ));
    }
    if !stale.is_empty() {
        findings.warn(
            format!(
                "{}: goldens of walks that are gone: {}",
                project.show(goldens.dir()),
                stale.join(", ")
            ),
            "dsn test --update drops them",
        );
    }
}
