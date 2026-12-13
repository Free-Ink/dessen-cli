//! `dsn install`: builds the app and puts it on the reader's card, mounted
//! on this computer (the reader's USB Drive, or the card in a card reader).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::Args;

use crate::commands::cargo_arguments::CargoArguments;
use crate::commands::monitor::{symbols_for, watch};
use crate::commands::run::pick_board;
use crate::compile;
use crate::compile::{CargoOptions, card_folder};
use crate::emulator::Board;
use crate::emulator::card::home_app::with_home_app;
use crate::flash::device::wait_for_reader;
use crate::install::{eject, install, pick_card};
use crate::project::manifest::{requirements_of, unmet};
use crate::project::{Project, manifest};
use crate::settings::files::Layers;

#[derive(Args)]
#[allow(clippy::struct_excessive_bools, reason = "each is a command-line flag")]
pub struct Arguments {
    /// The card's folder, as mounted (default: the settings' install.to, else the one
    /// CrossPoint card mounted)
    #[arg(long, value_name = "PATH")]
    to: Option<PathBuf>,
    /// Make the app the reader's Home screen, so it opens at boot, as `dsn run` does
    /// (default: the settings' install.home, else no)
    #[arg(long, overrides_with = "no_home")]
    home: bool,
    /// Leave the reader's Home screen as it is
    #[arg(long, overrides_with = "home")]
    no_home: bool,
    /// Eject the card after (default: the settings' install.eject, else yes)
    #[arg(long, overrides_with = "no_eject")]
    eject: bool,
    /// Leave the card mounted
    #[arg(long, overrides_with = "eject")]
    no_eject: bool,
    /// The reader's board, which the manifest's "requires" is checked against
    /// (default: the settings' run.board)
    #[arg(long, value_enum)]
    board: Option<Board>,
    /// Then show the reader's log once it is back on USB, as `dsn monitor` does
    #[arg(long)]
    monitor: bool,
    /// The reader's serial port, for --monitor (default: the one Espressif device on USB)
    #[arg(long, value_name = "PORT", requires = "monitor")]
    port: Option<String>,
    #[command(flatten)]
    cargo: CargoArguments,
}

pub fn run(folder: &Path, arguments: &Arguments) -> Result<ExitCode> {
    let project = Project::find(folder)?;
    manifest::require_valid(&project)?;
    let settings = Layers::load(folder)?.merged();
    let to = arguments.to.as_deref().or(settings.install.to.as_deref());
    let home =
        either(arguments.home, arguments.no_home).unwrap_or(settings.install.home.unwrap_or(false));
    let eject_card = either(arguments.eject, arguments.no_eject)
        .unwrap_or(settings.install.eject.unwrap_or(true));
    let board = arguments.board.or_else(|| pick_board(None, &settings).ok());
    check_requires(&project, board)?;
    let card = pick_card(to)?;
    let release = compile::release(&project, CargoOptions::from(&arguments.cargo))?;
    let plugin = card_folder::stage(&project, &release)?;
    let bytes = std::fs::metadata(&release.image).map_or(0, |found| found.len());
    println!(
        "built     {} ({bytes} bytes, as dsn build makes it)",
        project.show(&release.image)
    );
    let destination = install(&plugin, &card, &project.binary)?;
    println!("installed {}", destination.display());
    if home {
        set_home(&card, &project.binary)?;
    }
    if eject_card {
        eject(&card)?;
        println!("ejected   {}: open the app from Plugins", card.display());
    }
    if arguments.monitor {
        let port = wait_for_reader(
            arguments.port.as_deref(),
            "waiting   for the reader on USB: put its card back, or leave USB Drive (Ctrl-C ends)",
        )?;
        let symbols = symbols_for(&settings, board, None);
        watch(&port, symbols.as_ref(), false)?;
    }
    Ok(ExitCode::SUCCESS)
}

/// Refuses an app the board cannot drive, as the reader would: its
/// manifest's `requires` against what the board has. Said, not checked,
/// when no board is known.
fn check_requires(project: &Project, board: Option<Board>) -> Result<()> {
    let requires = requirements_of(&project.manifest);
    if requires.is_empty() {
        return Ok(());
    }
    let Some(board) = board else {
        println!(
            "requires  {} (not checked: name the reader's board with --board or run.board)",
            requires.join(", ")
        );
        return Ok(());
    };
    let missing = unmet(&requires, board.has());
    if !missing.is_empty() {
        bail!(
            "the app requires {}, which the {} does not have: the reader would not open it, \
             so nothing is installed (another reader: --board)",
            missing.join(" and "),
            board.name()
        );
    }
    println!(
        "requires  {}: the {} has it",
        requires.join(", "),
        board.name()
    );
    Ok(())
}

/// What a pair of on/off flags said, if either was given.
fn either(on: bool, off: bool) -> Option<bool> {
    (on || off).then_some(on)
}

/// The app as the Home screen in the card's `/.crosspoint/settings.json`,
/// its other settings kept.
fn set_home(card: &Path, binary: &str) -> Result<()> {
    let path = card.join(".crosspoint").join("settings.json");
    let current = std::fs::read(&path).ok();
    let merged = with_home_app(current.as_deref(), &format!("/plugins/{binary}/app.bin"))?;
    std::fs::create_dir_all(card.join(".crosspoint"))?;
    std::fs::write(&path, merged)?;
    println!("home      /plugins/{binary}/app.bin opens at boot");
    Ok(())
}
