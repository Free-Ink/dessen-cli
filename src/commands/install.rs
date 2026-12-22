//! `dsn install`: builds the app and puts it on the reader's card, mounted
//! on this computer (the reader's USB Drive, or the card in a card reader).
//! Given folders, it puts those apps there as they were built, with no
//! project: what someone else built and sent (`app.bin` and its manifest).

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
use crate::emulator::apps::built_at;
use crate::emulator::card::home_app::with_home_app;
use crate::flash::device::wait_for_reader;
use crate::install::{built_apps, eject, install, pick_card};
use crate::project::manifest::{require_valid_at, requirements_of, unmet};
use crate::project::{Project, manifest};
use crate::settings::files::Layers;

#[derive(Args)]
#[command(after_help = "\
Examples:
  dsn install                          build the app here, then install it
  dsn install .                        the app already built in this folder (app.bin and manifest.json)
  dsn install build/sd/plugins/home    an app already built, made with no Cargo.toml (make sd, Zig, C)
  dsn install build/sd/plugins         every app already built in that folder")]
#[allow(clippy::struct_excessive_bools, reason = "each is a command-line flag")]
pub struct Arguments {
    /// Apps already built, to install as they are with nothing built and no
    /// Cargo.toml needed: an app's folder (its app.bin and manifest.json, as
    /// make sd or dsn build leave it), or a folder of them, as a card's
    /// plugins/. Name the current folder with `.`; with none named, dsn
    /// builds the app here
    #[arg(value_name = "BUILT")]
    built: Vec<PathBuf>,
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
    let settings = Layers::load(folder)?.merged();
    let to = arguments.to.as_deref().or(settings.install.to.as_deref());
    let home =
        either(arguments.home, arguments.no_home).unwrap_or(settings.install.home.unwrap_or(false));
    let eject_card = either(arguments.eject, arguments.no_eject)
        .unwrap_or(settings.install.eject.unwrap_or(true));
    let board = arguments.board.or_else(|| pick_board(None, &settings).ok());
    let apps = if arguments.built.is_empty() {
        build(folder, arguments, board, to)?
    } else {
        built(&arguments.built, board, home, to)?
    };
    let card = &apps.card;
    for (plugin, binary) in &apps.plugins {
        let destination = install(plugin, card, binary)?;
        println!("installed {}", destination.display());
    }
    if home && let [(_, binary)] = apps.plugins.as_slice() {
        set_home(card, binary)?;
    }
    if eject_card {
        eject(card)?;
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

/// The card, and each app's folder to copy there with its name on the card.
struct Apps {
    card: PathBuf,
    plugins: Vec<(PathBuf, String)>,
}

/// The app in `folder`, checked and built as `dsn build` builds it.
fn build(
    folder: &Path,
    arguments: &Arguments,
    board: Option<Board>,
    to: Option<&Path>,
) -> Result<Apps> {
    let project = Project::find(folder).map_err(|problem| match built_at(folder) {
        Ok(Some(apps)) => {
            let (what, as_they_are) = match apps.len() {
                1 => ("an app".to_string(), "it as it is"),
                count => (format!("{count} apps"), "them as they are"),
            };
            anyhow::anyhow!(
                "no Cargo.toml to build here, but {folder} holds {what} already built: \
                 `dsn install {folder}` installs {as_they_are}",
                folder = folder.display(),
            )
        }
        _ => problem,
    })?;
    manifest::require_valid(&project)?;
    check_requires(&project.manifest, board)?;
    let card = pick_card(to)?;
    let release = compile::release(&project, CargoOptions::from(&arguments.cargo))?;
    let plugin = card_folder::stage(&project, &release)?;
    let bytes = std::fs::metadata(&release.image).map_or(0, |found| found.len());
    println!(
        "built     {} ({bytes} bytes, as dsn build makes it)",
        project.show(&release.image)
    );
    Ok(Apps {
        card,
        plugins: vec![(plugin, project.binary.clone())],
    })
}

/// The built apps in `folders`, each checked as a built one would be, and
/// all of them before any is copied: one the reader would refuse stops
/// the install.
fn built(folders: &[PathBuf], board: Option<Board>, home: bool, to: Option<&Path>) -> Result<Apps> {
    let mut plugins = Vec::new();
    for folder in folders {
        plugins.extend(built_apps(folder)?);
    }
    if home && plugins.len() != 1 {
        bail!(
            "--home makes one app the Home screen, and {} are named: install that one alone",
            plugins.len()
        );
    }
    for (plugin, binary) in &plugins {
        let manifest = plugin.join("manifest.json");
        require_valid_at(&manifest, &manifest.display().to_string())?;
        let bytes = std::fs::metadata(plugin.join("app.bin")).map_or(0, |found| found.len());
        println!("app       {binary} ({bytes} bytes, as built)");
        check_requires(&manifest, board)?;
    }
    let card = pick_card(to)?;
    Ok(Apps { card, plugins })
}

/// Refuses an app the board cannot drive, as the reader would: its
/// manifest's `requires` against what the board has. Said, not checked,
/// when no board is known.
fn check_requires(manifest: &Path, board: Option<Board>) -> Result<()> {
    let requires = requirements_of(manifest);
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
