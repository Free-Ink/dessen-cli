//! The memory budget: `[package.metadata.dessen.budget]` in Cargo.toml,
//! held against the release build and its walks' peaks once both builds
//! are there.

use crate::findings::Findings;
use crate::project::Project;
use crate::report::budget::measuring::measured;
use crate::report::budget::{TABLE, judge, table};

/// `built`: the builds must be there (`dsn check --budget`, after
/// `dsn build --test`); otherwise a folder not built yet is fine.
pub(super) fn budget(project: &Project, built: bool, findings: &mut Findings) {
    let budget = match table::read(&project.cargo) {
        Ok(budget) => budget,
        Err(problem) => {
            findings.error(
                format!("Cargo.toml: {problem:#}"),
                "dsn report --update-budget writes the table",
            );
            return;
        }
    };
    let images = [project.release_image(), project.test_image()];
    if let Some(missing) = images.iter().find(|image| !image.is_file()) {
        if built {
            findings.error(
                format!("no {} to hold to the budget", project.show(missing)),
                "dsn build --test makes both builds",
            );
        } else if budget.is_some() {
            findings.good(format!(
                "Cargo.toml: [{TABLE}], held to once built (dsn build --test)"
            ));
        }
        return;
    }
    match measured(project) {
        Ok((now, _)) => {
            if budget.is_none() {
                findings.warn(
                    format!("Cargo.toml has no [{TABLE}]"),
                    "dsn report --update-budget writes one from this build, so growth fails dsn check",
                );
            }
            judge(budget.as_ref(), &now, findings);
        }
        Err(problem) => findings.error(
            format!("the budget could not be measured: {problem:#}"),
            "dsn test --peaks says more",
        ),
    }
}
