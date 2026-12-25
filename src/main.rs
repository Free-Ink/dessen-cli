//! `dsn`, the Dessen CLI: make, check, build, test and run dessen apps.
//!
//! The commands are in `commands/`, one module each. What they work with is
//! beside them: the app's folder (`project`), building it (`compile`), its
//! image (`image`), what it costs (`report`), running it on a reader's
//! firmware (`emulator`), making a new one (`scaffold`), the devices dsn
//! knows (`devices`) and dsn's settings.
//! The screen tests are apart, in `testing`.

mod changelog;
mod cli;
mod clock;
mod commands;
mod compile;
mod devices;
mod emulator;
mod findings;
mod flash;
mod github;
mod image;
mod install;
mod monitor;
mod project;
mod prompt;
mod report;
mod runtime;
mod scaffold;
mod settings;
mod testing;
mod tools;
mod update;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::Cli;

fn main() -> ExitCode {
    match commands::dispatch(Cli::parse()) {
        Ok(code) => code,
        Err(problem) => {
            eprintln!("dsn: {problem:#}");
            ExitCode::from(2)
        }
    }
}
