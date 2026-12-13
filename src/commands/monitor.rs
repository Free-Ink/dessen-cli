//! `dsn monitor`: the reader's log over USB until Ctrl-C, with a crash's
//! addresses named from the firmware's ELF.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Result;
use clap::Args;

use crate::commands::run::pick_board;
use crate::emulator::Board;
use crate::flash::device::find_port;
use crate::monitor::follow;
use crate::monitor::symbols::Symbols;
use crate::settings::Settings;
use crate::settings::files::Layers;

#[derive(Args)]
pub struct Arguments {
    /// The reader's board, for its firmware's ELF (default: the settings' run.board)
    #[arg(long, value_enum)]
    board: Option<Board>,
    /// The firmware the reader runs, whose firmware.elf names a crash's functions: a
    /// build folder, or a .bin with firmware.elf beside it (default: the settings' firmware.<board>)
    #[arg(long, value_name = "PATH")]
    firmware: Option<PathBuf>,
    /// The reader's serial port (default: the one Espressif device on USB)
    #[arg(long, value_name = "PORT")]
    port: Option<String>,
    /// Restart the reader first, to see it boot
    #[arg(long)]
    reset: bool,
}

pub fn run(folder: &Path, arguments: &Arguments) -> Result<ExitCode> {
    let settings = Layers::load(folder)?.merged();
    let symbols = symbols_for(&settings, arguments.board, arguments.firmware.as_deref());
    let port = find_port(arguments.port.as_deref())?;
    watch(&port.port_name, symbols.as_ref(), arguments.reset)?;
    Ok(ExitCode::SUCCESS)
}

/// The names for the reader's log: `firmware`'s ELF, else that of the
/// settings' firmware for `board` (else `run.board`).
pub fn symbols_for(
    settings: &Settings,
    board: Option<Board>,
    firmware: Option<&Path>,
) -> Option<Symbols> {
    let firmware = firmware.map(Path::to_path_buf).or_else(|| {
        let board = board.or_else(|| pick_board(None, settings).ok())?;
        settings.firmware.get(board.name()).cloned()
    })?;
    symbols_of(&firmware)
}

/// Follows the log on `port_name`, saying first what it reads names from.
pub fn watch(port_name: &str, symbols: Option<&Symbols>, reset: bool) -> Result<()> {
    println!("monitor   {port_name} (Ctrl-C ends)");
    if let Some(symbols) = symbols {
        println!("names     {}", symbols.elf.display());
    }
    follow(port_name, symbols, reset)
}

/// The names in the ELF that goes with `firmware`: `firmware.elf` in a
/// build folder, or beside a `.bin`. None (said so) without one.
pub fn symbols_of(firmware: &Path) -> Option<Symbols> {
    let folder = if firmware.is_dir() {
        firmware
    } else {
        firmware.parent()?
    };
    let elf = folder.join("firmware.elf");
    if !elf.is_file() {
        println!(
            "note: no firmware.elf in {}: a crash's addresses stay numbers",
            folder.display()
        );
        return None;
    }
    match Symbols::load(&elf) {
        Ok(symbols) => Some(symbols),
        Err(problem) => {
            println!("note: {problem:#}: a crash's addresses stay numbers");
            None
        }
    }
}
