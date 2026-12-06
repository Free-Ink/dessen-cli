//! `dsn check`: is the app's folder what building, testing and installing it
//! need?

use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;

use crate::commands::failed_if;
use crate::findings::Level;
use crate::project::{Project, check};

pub fn run(folder: &Path) -> Result<ExitCode> {
    let project = Project::find(folder)?;
    let found = check::check(&project);
    found.print(&format!("{} ({})", project.binary, project.root.display()));
    let errors = found.count(Level::Error);
    let warnings = found.count(Level::Warning);
    println!("\n{errors} problems, {warnings} warnings");
    Ok(failed_if(errors > 0))
}
