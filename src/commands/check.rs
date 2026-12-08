//! `dsn check`: is the app's folder what building, testing and installing it
//! need?

use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;
use clap::Args;

use crate::commands::failed_if;
use crate::findings::Level;
use crate::project::{Project, check};

#[derive(Args)]
pub struct Arguments {
    /// Only the built image and the memory budget, and both builds must be
    /// there: after dsn build --test
    #[arg(long)]
    budget: bool,
}

pub fn run(folder: &Path, arguments: &Arguments) -> Result<ExitCode> {
    let project = Project::find(folder)?;
    let found = if arguments.budget {
        check::check_budget(&project)
    } else {
        check::check(&project)
    };
    found.print(&format!("{} ({})", project.binary, project.root.display()));
    let errors = found.count(Level::Error);
    let warnings = found.count(Level::Warning);
    println!("\n{errors} problems, {warnings} warnings");
    Ok(failed_if(errors > 0))
}
