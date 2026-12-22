//! `dsn run`: the app on a reader's own firmware, in eink-qemu: its
//! command-line tool when it is installed, else its web page. The app is
//! the Cargo package's, built first, or apps already built (by `make sd`, a
//! Zig or C build): their folders or an `app.bin`, run as they are.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, anyhow, bail};
use clap::{Args, ValueEnum};

use crate::commands::cargo_arguments::CargoArguments;
use crate::commands::exit_code;
use crate::compile::{CargoOptions, card_folder};
use crate::emulator::apps::{Apps, built_at};
use crate::emulator::{Board, Launch, desktop, web};
use crate::project::manifest::require_valid_at;
use crate::project::{Project, manifest};
use crate::settings::Settings;
use crate::settings::files::Layers;
use crate::{compile, tools};

#[derive(Args)]
#[allow(clippy::struct_excessive_bools, reason = "each is a command-line flag")]
pub struct Arguments {
    /// The board to emulate (default: the settings' run.board)
    #[arg(long, value_enum)]
    board: Option<Board>,
    /// The firmware: a build folder or a firmware .bin (default: the settings' firmware.<board>)
    #[arg(long, value_name = "PATH")]
    firmware: Option<PathBuf>,
    /// Keep --firmware as the board's firmware in the app's dsn.toml, so the
    /// next `dsn run --board` finds it (as `dsn config set firmware.<board>` does)
    #[arg(long, requires = "firmware")]
    save: bool,
    /// The SD card image to start from; the run uses a copy (default: the settings' run.card, else a blank card)
    #[arg(long, value_name = "IMAGE")]
    card: Option<PathBuf>,
    /// Only put the app on the card; open it from the firmware's Plugins menu
    #[arg(long)]
    no_open: bool,
    /// No window: run the steps and keep what they saw (shots/, report.html)
    #[arg(long)]
    headless: bool,
    /// Fast peripherals: quicker, but without the device's timing
    #[arg(long)]
    turbo: bool,
    /// Wi-Fi on, with eink-qemu's network saved on the card so the app joins
    /// it (the default, unless the settings' run.wifi is false)
    #[arg(long, overrides_with = "no_wifi")]
    wifi: bool,
    /// Wi-Fi off: how the app does without a network
    #[arg(long, overrides_with = "wifi")]
    no_wifi: bool,
    /// The eink-qemu command-line tool (default: the settings' emulator, eink-qemu on the PATH, or the macOS app)
    #[arg(long, value_name = "PATH", conflicts_with = "web")]
    emulator: Option<PathBuf>,
    /// In eink-qemu's web page, served from this machine, even with eink-qemu installed
    #[arg(long, conflicts_with = "headless")]
    web: bool,
    #[command(flatten)]
    cargo: CargoArguments,
    /// eink-qemu steps, such as ready press:confirm wait-screen shot:next (`eink-qemu steps` lists them)
    #[arg(trailing_var_arg = true)]
    steps: Vec<String>,
}

/// What `dsn run` runs: the app of the Cargo package around the folder, to
/// build, or apps already built.
enum Source {
    Project(Project),
    Built(Vec<(PathBuf, String)>),
}

pub fn run(folder: &Path, arguments: Arguments) -> Result<ExitCode> {
    let source = match built_at(folder)? {
        Some(plugins) => Source::Built(checked(plugins)?),
        None => Source::Project(Project::find(folder)?),
    };
    let mut layers = match &source {
        Source::Project(project) => Layers::load(&project.root)?,
        Source::Built(_) => Layers::load(folder)?,
    };
    let settings = layers.merged();
    let board = pick_board(arguments.board, &settings)?;
    if !board.emulated() {
        bail!(
            "eink-qemu has no {} to run: dsn flash --board {} puts the firmware on the reader",
            board.name(),
            board.name()
        );
    }
    let wifi = if arguments.wifi || arguments.no_wifi {
        arguments.wifi
    } else {
        settings.run.wifi.unwrap_or(true)
    };
    let emulator = pick_emulator(&arguments, &settings)?;
    let firmware = match arguments.firmware {
        Some(firmware) if arguments.save => save_firmware(&mut layers, board, &firmware)?,
        Some(firmware) => firmware,
        None => firmware_of(board, &settings)?,
    };
    let apps = match source {
        Source::Project(project) => {
            manifest::require_valid(&project)?;
            let release = compile::release(&project, CargoOptions::from(&arguments.cargo))?;
            let plugin = card_folder::stage(&project, &release)?;
            Apps::of_project(&project, plugin)
        }
        Source::Built(plugins) => Apps::built(plugins)?,
    };
    let home = if arguments.no_open {
        None
    } else {
        apps.only().map(str::to_string)
    };
    if home.is_none() && !arguments.no_open {
        println!(
            "note: {} apps go on the card, and one opens at boot only when it is alone: \
             open them from Plugins",
            apps.plugins.len()
        );
    }
    let launch = Launch {
        firmware,
        board,
        card: arguments.card.or(settings.run.card),
        home,
        window: !arguments.headless,
        turbo: arguments.turbo,
        wifi,
        steps: arguments.steps,
    };
    let code = match emulator {
        Some(program) => desktop::run(&apps, &launch, &program)?,
        None => web::run(&apps, &launch)?,
    };
    Ok(exit_code(code))
}

/// The apps already built, each manifest checked as the firmware reads it
/// before any runs: one it would trip on stops the run.
fn checked(plugins: Vec<(PathBuf, String)>) -> Result<Vec<(PathBuf, String)>> {
    for (plugin, name) in &plugins {
        let manifest = plugin.join("manifest.json");
        require_valid_at(&manifest, &manifest.display().to_string())?;
        let bytes = std::fs::metadata(plugin.join("app.bin")).map_or(0, |found| found.len());
        println!("app       {name} ({bytes} bytes, as built)");
    }
    Ok(plugins)
}

/// The eink-qemu tool to run, or `None` for its web page: with --web, or
/// when none is installed and nothing needs the tool (no --headless, no steps).
fn pick_emulator(arguments: &Arguments, settings: &Settings) -> Result<Option<PathBuf>> {
    let needs_tool = arguments.headless || !arguments.steps.is_empty();
    if arguments.web {
        if needs_tool {
            bail!("eink-qemu's web page runs no steps: leave them out, or install eink-qemu");
        }
        return Ok(None);
    }
    match tools::emulator(arguments.emulator.as_deref(), settings) {
        Ok(found) => Ok(Some(found.path)),
        Err(problem) if !needs_tool && arguments.emulator.is_none() => {
            println!("{problem:#}: using eink-qemu's web page");
            Ok(None)
        }
        Err(problem) => Err(problem.context("--headless and steps need eink-qemu installed")),
    }
}

/// The board named, else the settings' run.board, else the only board with
/// firmware.
pub(crate) fn pick_board(named: Option<Board>, settings: &Settings) -> Result<Board> {
    if let Some(board) = named {
        return Ok(board);
    }
    let name = match (
        &settings.run.board,
        settings.firmware.keys().collect::<Vec<_>>().as_slice(),
    ) {
        (Some(board), _) => board.clone(),
        (None, [only]) => (*only).clone(),
        (None, []) => bail!(
            "which board? --board x3|x4|x4pro|picco, with its firmware: dsn config set firmware.x3 PATH"
        ),
        (None, _) => bail!("which board? --board, or dsn config set run.board NAME"),
    };
    Board::from_str(&name, true).map_err(|_| anyhow!("{name} is not a board"))
}

/// `--save`: writes the board's firmware into the app's settings before the
/// run, so a run that fails still leaves it kept.
pub(crate) fn save_firmware(layers: &mut Layers, board: Board, firmware: &Path) -> Result<PathBuf> {
    let layer = layers.target(false);
    layer.settings.set_firmware(board.name(), firmware)?;
    layer.save()?;
    println!("firmware.{} set in {}", board.name(), layer.file.display());
    Ok(layer.settings.firmware[board.name()].clone())
}

pub(crate) fn firmware_of(board: Board, settings: &Settings) -> Result<PathBuf> {
    settings
        .firmware
        .get(board.name())
        .cloned()
        .with_context(|| {
            format!(
                "no firmware for {name} in the app's dsn.toml or the global settings: \
                 --firmware PATH (with --save to keep it), or dsn config set firmware.{name} PATH \
                 (a CrossPoint build with dessen apps)",
                name = board.name()
            )
        })
}
