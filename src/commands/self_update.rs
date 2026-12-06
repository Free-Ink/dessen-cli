//! `dsn self-update`: the latest released dsn, in this one's place.

use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Args;

use crate::update::install::install;
use crate::update::version::is_newer;
use crate::update::{Releases, VERSION};

#[derive(Args)]
pub struct Arguments {
    /// Install the latest release even if it is not newer
    #[arg(long)]
    force: bool,
}

pub fn run(arguments: &Arguments) -> Result<ExitCode> {
    let releases = Releases::github();
    let latest = releases.latest()?;
    if !arguments.force && !is_newer(&latest.version, VERSION) {
        println!("dsn {VERSION} is the latest");
        return Ok(ExitCode::SUCCESS);
    }
    let program = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .context("cannot tell where this dsn is")?;
    install(&releases, &latest, &program)?;
    println!(
        "dsn {VERSION} -> {} ({})",
        latest.version,
        program.display()
    );
    Ok(ExitCode::SUCCESS)
}
