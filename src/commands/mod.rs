//! Each `dsn` command, from its arguments to its exit code: one module a
//! command, holding its arguments and what it does with them.

pub mod build;
pub mod cargo_arguments;
pub mod changelog;
pub mod check;
pub mod check_update;
pub mod config;
pub mod device;
pub mod doctor;
pub mod flash;
pub mod install;
pub mod monitor;
pub mod new;
pub mod report;
pub mod run;
pub mod self_update;
pub mod test;

use std::process::ExitCode;

use anyhow::Result;

use crate::cli::{Cli, Command};

pub fn dispatch(cli: Cli) -> Result<ExitCode> {
    let folder = cli.folder();
    match cli.command {
        Command::New(arguments) => new::run(arguments),
        Command::Check(arguments) => check::run(&folder, &arguments),
        Command::Build(arguments) => build::run(&folder, &arguments),
        Command::Report(arguments) => report::run(&folder, &arguments),
        Command::Test(arguments) => test::run(&folder, &arguments),
        Command::Run(arguments) => run::run(&folder, arguments),
        Command::Flash(arguments) => flash::run(&folder, &arguments),
        Command::Device(arguments) => device::run(&folder, &arguments),
        Command::Install(arguments) => install::run(&folder, &arguments),
        Command::Monitor(arguments) => monitor::run(&folder, &arguments),
        Command::Doctor => Ok(doctor::run(&folder)),
        Command::Config(arguments) => config::run(&folder, arguments),
        Command::Changelog(arguments) => changelog::run(&folder, arguments),
        Command::CheckUpdate => check_update::run(),
        Command::SelfUpdate(arguments) => self_update::run(&arguments),
        Command::Worker => Ok(crate::testing::workers::serve()),
    }
}

/// A process exit code from a count or status: 0 to 255, else 1.
pub fn exit_code(code: i32) -> ExitCode {
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}

/// 1 when anything failed, else 0.
pub fn failed_if(failed: bool) -> ExitCode {
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
