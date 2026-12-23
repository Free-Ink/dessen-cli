//! The command line: `dsn [--app FOLDER] COMMAND`. Each command's own
//! arguments live with the command, in `commands/`.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::commands::{
    build, changelog, check, config, device, flash, install, monitor, new, report, run,
    self_update, test,
};

/// Make, check, build, test and run dessen apps.
///
/// dessen apps are small sandboxed programs that CrossPoint and FreeInk
/// e-paper readers run from their SD card. dsn works on the app in the
/// current folder (or --app FOLDER): a Cargo package with an `app.json` and
/// screen tests in `tests/`.
#[derive(Parser)]
#[command(
    name = "dsn",
    version = concat!(env!("CARGO_PKG_VERSION"), " (dessen ", env!("DESSEN_VERSION"), ")"),
    propagate_version = true
)]
pub struct Cli {
    /// The app's folder, instead of the current one; for `dsn run`, also an
    /// app already built: its folder or its app.bin, or a folder of them
    #[arg(long, global = true, value_name = "FOLDER")]
    pub app: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Make a new app: an xpui app with its manifest, screen tests and CI
    New(new::Arguments),
    /// Check the app's folder: Cargo.toml, compiler, link settings, manifest, tests, memory budget
    Check(check::Arguments),
    /// Build the image for the device and the folder to copy to the card
    Build(build::Arguments),
    /// What the app costs: bytes on the card, memory, boards, largest code
    Report(report::Arguments),
    /// Run the app's screen tests
    Test(test::Arguments),
    /// Run the app on a reader's firmware in the eink-qemu emulator
    Run(run::Arguments),
    /// Write a reader's firmware over USB (X3, X4, X4 Pro, EEGO A4, Sticky, Picco)
    Flash(flash::Arguments),
    /// What the readers on USB are; back up, restore or watch one
    Device(device::Arguments),
    /// Build the app (as `dsn build` does), or take apps already built, and put it on the
    /// reader's card, mounted here (its USB Drive, or the card itself)
    Install(install::Arguments),
    /// Show a reader's log over USB until Ctrl-C, with a crash's addresses named
    Monitor(monitor::Arguments),
    /// Check that the programs dsn runs are installed
    Doctor,
    /// Show or change dsn's settings: emulator, firmware per board
    Config(config::Arguments),
    /// What changed in a release and who to thank, from git: for CHANGELOG.md
    Changelog(changelog::Arguments),
    /// Whether a newer dsn is released
    CheckUpdate,
    /// Replace this dsn with the latest release, from GitHub
    SelfUpdate(self_update::Arguments),
    /// One walk for `dsn test` and `dsn check`, which run walks side by
    /// side in copies of dsn: the job on its input, the answer on its output
    #[command(hide = true)]
    Worker,
}

impl Cli {
    /// The app's folder: --app, else the current one.
    pub fn folder(&self) -> PathBuf {
        self.app.clone().unwrap_or_else(|| PathBuf::from("."))
    }
}
