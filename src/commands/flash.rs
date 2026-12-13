//! `dsn flash`: the board's firmware onto a reader on USB, with nothing else
//! to install. The firmware comes from the settings, as for `dsn run`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use std::time::Duration;

use anyhow::{Result, bail};
use clap::Args;
use md5::{Digest, Md5};

use crate::commands::device::{show_inspection, show_table, verdict};
use crate::commands::monitor::{symbols_of, watch};
use crate::commands::run::{firmware_of, pick_board, save_firmware};
use crate::emulator::Board;
use crate::flash::backup;
use crate::flash::checks::{Inspection, checks, slot, thousands};
use crate::flash::device::{Reader, find_port};
use crate::flash::image::AppDescription;
use crate::flash::partitions::Table;
use crate::flash::profiles::{Profile, Writes};
use crate::flash::rehearsal::{patched, rehearse};
use crate::flash::source::Firmware;
use crate::flash::{Segment, plan, source};
use crate::monitor::wait_for_line;
use crate::settings::Settings;
use crate::settings::files::Layers;
use crate::tools;

#[derive(Args)]
#[allow(clippy::struct_excessive_bools, reason = "each is a command-line flag")]
pub struct Arguments {
    /// The reader's board (default: the settings' run.board)
    #[arg(long, value_enum)]
    board: Option<Board>,
    /// The firmware: a build folder, its firmware.factory.bin, or a firmware.bin (default: the settings' firmware.<board>)
    #[arg(long, value_name = "PATH")]
    firmware: Option<PathBuf>,
    /// Keep --firmware as the board's firmware in the app's dsn.toml, as
    /// `dsn run --save` does
    #[arg(long, requires = "firmware")]
    save: bool,
    /// The reader's serial port (default: the one Espressif device on USB)
    #[arg(long, value_name = "PORT")]
    port: Option<String>,
    /// Write the build's bootloader and partition table too, as `pio run -t upload`
    /// does (default: the firmware alone, into the slot the reader's own table names)
    #[arg(long)]
    full: bool,
    /// Check everything and show what would be written, and write nothing: with the
    /// reader when one is plugged in, else from the build alone
    #[arg(long)]
    dry_run: bool,
    /// Then show the reader's log until Ctrl-C, as `dsn monitor` does
    #[arg(long, conflicts_with = "dry_run")]
    monitor: bool,
}

pub fn run(folder: &Path, arguments: &Arguments) -> Result<ExitCode> {
    let mut layers = Layers::load(folder)?;
    let settings = layers.merged();
    let board = pick_board(arguments.board, &settings)?;
    let path = match &arguments.firmware {
        Some(firmware) if arguments.save => save_firmware(&mut layers, board, firmware)?,
        Some(firmware) => firmware.clone(),
        None => firmware_of(board, &settings)?,
    };
    let firmware = source::read(&path)?;
    let profile = Profile::of(board);
    show_firmware(&path, &profile, &firmware);
    let port = match find_port(arguments.port.as_deref()) {
        Ok(port) => Some(port),
        Err(_) if arguments.dry_run => None,
        Err(problem) => return Err(problem),
    };
    let Some(port) = port else {
        return dry_run_alone(&profile, &firmware, arguments.full);
    };
    let mut reader = Reader::connect(&port)?;
    let prepared = prepare(&mut reader, &profile, &firmware, arguments.full, &settings);
    let segments = match prepared {
        Ok(segments) => segments,
        Err(problem) => {
            reader.restart()?;
            return Err(problem.context("nothing written"));
        }
    };
    if arguments.dry_run {
        reader.restart()?;
        println!("dry run: nothing written");
        return Ok(ExitCode::SUCCESS);
    }
    println!("writing");
    reader.write(&segments)?;
    println!(
        "done: the reader restarts on the new firmware (its card, books and settings are as they were)"
    );
    drop(reader);
    if profile.guarded {
        confirm_boot(&port.port_name);
    }
    if arguments.monitor {
        let symbols = symbols_of(&path);
        watch(&port.port_name, symbols.as_ref(), false)?;
    }
    Ok(ExitCode::SUCCESS)
}

/// A dry run with no reader: the build's own table, the checks that need
/// no reader, and the plan.
fn dry_run_alone(profile: &Profile, firmware: &Firmware, full: bool) -> Result<ExitCode> {
    let Some(boot) = &firmware.boot else {
        bail!(
            "a firmware.bin alone goes where the reader's own partition table says, read \
             once it is plugged in: give the build folder for a dry run"
        );
    };
    let whose = if full {
        "the build's, written with --full"
    } else {
        "the build's: the reader's own decides"
    };
    show_table(
        &boot.table,
        whose,
        incoming(profile, &boot.table, firmware),
        None,
    );
    if !verdict(&checks(profile, firmware, &boot.table, None, full)) {
        bail!("nothing would be written");
    }
    show(&plan(profile, firmware, &boot.table, full)?);
    println!("dry run, no reader plugged in: nothing written");
    Ok(ExitCode::SUCCESS)
}

/// Reads and shows the reader, runs every check, makes the plan, and on a
/// guarded reader backs it up and rehearses the write; what to write when
/// everything passed.
fn prepare(
    reader: &mut Reader,
    profile: &Profile,
    firmware: &Firmware,
    full: bool,
    settings: &Settings,
) -> Result<Vec<Segment>> {
    let inspection = reader.inspect()?;
    let Some(readers_table) = inspection.table.clone() else {
        show_inspection(&inspection, None);
        bail!("the reader's partition table cannot be read");
    };
    let table = if let (Some(boot), true, Writes::Whole) = (&firmware.boot, full, profile.writes) {
        show_inspection(&inspection, None);
        show_table(
            &boot.table,
            "the build's, written with --full",
            incoming(profile, &boot.table, firmware),
            None,
        );
        boot.table.clone()
    } else {
        show_inspection(&inspection, incoming(profile, &readers_table, firmware));
        readers_table
    };
    if !verdict(&checks(profile, firmware, &table, Some(&inspection), full)) {
        bail!("a check failed");
    }
    let segments = plan(profile, firmware, &table, full)?;
    show(&segments);
    if profile.guarded {
        let Writes::AppOnly { floor } = profile.writes else {
            bail!("a guarded reader is written app only");
        };
        let base = current_backup(reader, &inspection, floor)?;
        let emulator = tools::emulator(None, settings)?;
        rehearse(&emulator.path, &patched(&base, &segments)?, profile.board)?;
    }
    Ok(segments)
}

/// The reader's newest backup when its boot area (everything below
/// `floor`) is still what the reader holds, else a new one.
fn current_backup(reader: &mut Reader, inspection: &Inspection, floor: u32) -> Result<Vec<u8>> {
    let mac = inspection.info.mac.as_deref().unwrap_or_default();
    if let Some(newest) = backup::latest(mac)? {
        let (newest, bytes) = backup::load(&newest.image)?;
        let ours: [u8; 16] = Md5::digest(&bytes[..floor as usize]).into();
        if ours == reader.md5(0, floor)? {
            println!(
                "backup     {} (taken {}; its boot area is the reader's)",
                newest.image.display(),
                newest.about.taken
            );
            return Ok(bytes);
        }
        println!("backup     the reader's boot area changed since the last one: a new one");
    }
    let taken = backup::take(reader, inspection, None)?;
    let (_, bytes) = backup::load(&taken.image)?;
    Ok(bytes)
}

/// Waits for CrossPoint's first log line after the write.
fn confirm_boot(port_name: &str) {
    match wait_for_line(port_name, "CrossPoint", Duration::from_secs(30)) {
        Some(line) => println!("  booted     {}", line.trim()),
        None => println!(
            "  no CrossPoint line in 30 s: watch it with dsn device monitor; dsn device \
             restore writes the backup back"
        ),
    }
}

fn show_firmware(path: &Path, profile: &Profile, firmware: &Firmware) {
    println!("firmware   {}", path.display());
    println!(
        "  board      {} ({})",
        profile.board.name(),
        profile.chip.name()
    );
    if let Some(app) = AppDescription::read(&firmware.app) {
        println!("  app        {app}");
    }
    println!(
        "  size       {} bytes",
        thousands(firmware.app.len() as u64)
    );
    if let Writes::AppOnly { floor } = profile.writes {
        println!(
            "  guarded    app slot only, nothing below {floor:#x}; a backup and a rehearsal first"
        );
    }
}

/// Where the firmware goes under `table`, and its own size.
fn incoming(profile: &Profile, table: &Table, firmware: &Firmware) -> Option<(u32, u32)> {
    let length = u32::try_from(firmware.app.len()).unwrap_or(u32::MAX);
    slot(profile, table).ok().map(|slot| (slot.offset, length))
}

fn show(segments: &[Segment]) {
    println!("plan");
    for segment in segments {
        println!(
            "  {:#08x}  {:>9} bytes  {}",
            segment.address,
            segment.bytes.len(),
            segment.what
        );
    }
}
