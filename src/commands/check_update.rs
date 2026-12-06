//! `dsn check-update`: whether a newer dsn is released.

use std::process::ExitCode;

use anyhow::Result;

use crate::update::version::is_newer;
use crate::update::{Releases, VERSION};

pub fn run() -> Result<ExitCode> {
    let latest = Releases::github().latest()?;
    if is_newer(&latest.version, VERSION) {
        println!(
            "dsn {} is out (this is {VERSION}): dsn self-update installs it",
            latest.version
        );
    } else {
        println!("dsn {VERSION} is the latest");
    }
    Ok(ExitCode::SUCCESS)
}
