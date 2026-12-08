//! `dsn check`: is the app's folder what building, testing and installing it
//! need? Cargo.toml, the compiler, the link settings, the manifest, the
//! screen tests and their goldens, the built image, and its memory budget.

mod budget;
mod cargo;
mod image;
mod linking;
mod menu_entry;
mod screens;
mod source;
mod toolchain;

use crate::findings::Findings;
use crate::project::Project;
use crate::project::check::budget::budget;
use crate::project::check::cargo::cargo;
use crate::project::check::image::image;
use crate::project::check::linking::link_settings;
use crate::project::check::menu_entry::manifest_file;
use crate::project::check::screens::screen_tests;
use crate::project::check::source::source;
use crate::project::check::toolchain::toolchain;

pub fn check(project: &Project) -> Findings {
    let mut findings = Findings::default();
    cargo(project, &mut findings);
    toolchain(project, &mut findings);
    link_settings(project, &mut findings);
    manifest_file(project, &mut findings);
    source(project, &mut findings);
    screen_tests(project, &mut findings);
    image(project, &mut findings);
    budget(project, false, &mut findings);
    findings
}

/// The built image and the memory budget only, with both builds required:
/// `dsn check --budget`, after `dsn build --test` (the dessen-test action).
pub fn check_budget(project: &Project) -> Findings {
    let mut findings = Findings::default();
    image(project, &mut findings);
    budget(project, true, &mut findings);
    findings
}

#[cfg(test)]
mod tests;
