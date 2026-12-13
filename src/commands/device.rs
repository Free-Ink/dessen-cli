//! `dsn device`: the readers on USB, read and shown with nothing to set up
//! (chip, flash, MAC, security eFuses, partition table, the app it boots,
//! which board it looks like, its backup); `backup` and `restore` of a
//! reader's whole flash; `monitor`, its log.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::{Args, Subcommand};

use crate::commands::monitor;
use crate::flash::Segment;
use crate::flash::backup::{self, Backup};
use crate::flash::checks::{Check, Inspection, megabytes};
use crate::flash::device::{NO_READER, Reader, find_port, named_port, readers_on_usb};
use crate::flash::partitions::{KIND_APP, Table};
use crate::flash::profiles::guess;

#[derive(Args)]
pub struct Arguments {
    #[command(subcommand)]
    action: Option<Action>,
    /// The reader's serial port (default: every Espressif device on USB)
    #[arg(long, value_name = "PORT")]
    port: Option<String>,
}

#[derive(Subcommand)]
enum Action {
    /// Copy the reader's whole flash into a file, checked against the reader's own MD5
    Backup {
        /// The file (default: dsn's backups folder, under the reader's MAC and the time)
        #[arg(long, value_name = "FILE")]
        to: Option<PathBuf>,
        /// The reader's serial port (default: the one Espressif device on USB)
        #[arg(long, value_name = "PORT")]
        port: Option<String>,
    },
    /// Write a backup back onto the reader it was taken from, its whole flash
    Restore {
        /// The backup's image (default: the reader's newest backup)
        file: Option<PathBuf>,
        /// The reader's serial port (default: the one Espressif device on USB)
        #[arg(long, value_name = "PORT")]
        port: Option<String>,
    },
    /// The reader's log until Ctrl-C (the same as `dsn monitor`)
    Monitor(monitor::Arguments),
}

pub fn run(folder: &Path, arguments: &Arguments) -> Result<ExitCode> {
    match &arguments.action {
        None => show_all(arguments.port.as_deref()),
        Some(Action::Backup { to, port }) => take_backup(port.as_deref(), to.as_deref()),
        Some(Action::Restore { file, port }) => restore(port.as_deref(), file.as_deref()),
        Some(Action::Monitor(arguments)) => monitor::run(folder, arguments),
    }
}

/// Every reader on USB (or the one on `port`), each restarted after.
fn show_all(port: Option<&str>) -> Result<ExitCode> {
    let ports = match port {
        Some(name) => vec![named_port(name)?],
        None => readers_on_usb()?,
    };
    if ports.is_empty() {
        bail!("{NO_READER}");
    }
    let mut failed = false;
    for (index, port) in ports.iter().enumerate() {
        if index > 0 {
            println!();
        }
        let shown = Reader::connect(port).and_then(|mut reader| {
            let inspection = reader.inspect();
            let restarted = reader.restart();
            let inspection = inspection?;
            show_inspection(&inspection, None);
            restarted
        });
        if let Err(problem) = shown {
            eprintln!("{}: {problem:#}", port.port_name);
            failed = true;
        }
    }
    Ok(if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn take_backup(port: Option<&str>, to: Option<&Path>) -> Result<ExitCode> {
    let port = find_port(port)?;
    let mut reader = Reader::connect(&port)?;
    let taken = reader.inspect().and_then(|inspection| {
        show_inspection(&inspection, None);
        backup::take(&mut reader, &inspection, to)
    });
    reader.restart()?;
    let taken = taken?;
    println!("done: {}", taken.image.display());
    Ok(ExitCode::SUCCESS)
}

fn restore(port: Option<&str>, file: Option<&Path>) -> Result<ExitCode> {
    let port = find_port(port)?;
    let mut reader = Reader::connect(&port)?;
    let segments = match plan_restore(&mut reader, file) {
        Ok(segments) => segments,
        Err(problem) => {
            reader.restart()?;
            return Err(problem.context("nothing written"));
        }
    };
    println!("writing");
    reader.write(&segments)?;
    println!("done: the reader restarts as it was when the backup was taken");
    Ok(ExitCode::SUCCESS)
}

fn plan_restore(reader: &mut Reader, file: Option<&Path>) -> Result<Vec<Segment>> {
    let inspection = reader.inspect()?;
    show_inspection(&inspection, None);
    let info = &inspection.info;
    let image = if let Some(file) = file {
        file.to_path_buf()
    } else {
        let mac = info.mac.as_deref().unwrap_or_default();
        match backup::latest(mac)? {
            Some(Backup { image, .. }) => image,
            None => bail!("dsn has no backup of this reader: name the image to restore"),
        }
    };
    println!("backup     {}", image.display());
    let (taken, bytes) = backup::load(&image)?;
    let about = &taken.about;
    println!("  taken      {} of {}", about.taken, about.reader);
    let same_mac = info
        .mac
        .as_deref()
        .is_some_and(|mac| mac.eq_ignore_ascii_case(&about.mac));
    let checks = [
        Check::new(
            true,
            format!("the image is the one taken (MD5 {})", about.md5),
        ),
        Check::new(
            same_mac,
            format!(
                "it was taken from this reader (MAC {}, this one {})",
                about.mac,
                info.mac.as_deref().unwrap_or("unknown")
            ),
        ),
        Check::new(
            about.chip == info.chip,
            format!(
                "it is an {} image; the reader is an {}",
                about.chip, info.chip
            ),
        ),
        Check::new(
            about.flash_bytes == info.flash_bytes,
            format!(
                "it is {}, the reader's whole flash ({})",
                megabytes(about.flash_bytes),
                megabytes(info.flash_bytes)
            ),
        ),
    ];
    if !verdict(&checks) {
        bail!("a check failed");
    }
    Ok(vec![Segment {
        address: 0,
        bytes,
        what: "the whole flash",
    }])
}

/// What dsn read from a reader. `firmware` marks the slot the firmware
/// goes into, with its size (offset, bytes).
pub fn show_inspection(inspection: &Inspection, firmware: Option<(u32, u32)>) {
    let info = &inspection.info;
    println!("reader     {}", inspection.port);
    let revision = info.revision.map_or_else(String::new, |(major, minor)| {
        format!(" revision v{major}.{minor}")
    });
    println!("  chip       {}{revision}", info.chip);
    if !info.features.is_empty() {
        println!("  features   {}", info.features.join(", "));
    }
    println!(
        "  flash      {}, crystal {}",
        megabytes(info.flash_bytes),
        info.crystal
    );
    if let Some(mac) = &info.mac {
        println!("  MAC        {mac}");
    }
    match info.security {
        Some(security) => println!(
            "  security   secure boot {}, flash encryption {}, download mode {}",
            on_off(security.secure_boot),
            on_off(security.encrypted()),
            if security.secure_download {
                "secure"
            } else {
                "normal"
            }
        ),
        None => println!("  security   not read on this chip"),
    }
    match &inspection.booted {
        Some((slot, Some(app))) => println!("  boots      {slot}: {app}"),
        Some((slot, None)) => println!("  boots      {slot}: no app description"),
        None => println!("  boots      nothing dsn can tell"),
    }
    println!("  looks like {}", guess(info, inspection.table.as_ref()));
    if let Some(mac) = &info.mac {
        match backup::latest(mac) {
            Ok(Some(newest)) => println!(
                "  backup     {} (taken {})",
                newest.image.display(),
                newest.about.taken
            ),
            Ok(None) => println!("  backup     none yet (dsn device backup)"),
            Err(_) => {}
        }
    }
    match (&inspection.table, &inspection.table_problem) {
        (Some(table), _) => show_table(table, "the reader's", firmware, Some(&inspection.stored)),
        (None, Some(problem)) => println!("partitions none readable: {problem}"),
        (None, None) => {}
    }
}

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// A partition table. `firmware` marks the slot the firmware goes into,
/// with the firmware's own size (offset, bytes); `stored` says, for a
/// reader's table, how much of each app slot the image in it takes now.
pub fn show_table(
    table: &Table,
    whose: &str,
    firmware: Option<(u32, u32)>,
    stored: Option<&[(u32, u32)]>,
) {
    let share = |bytes: u32, of: u32| {
        format!(
            "{} ({}%)",
            megabytes(u64::from(bytes)),
            u64::from(bytes) * 100 / u64::from(of.max(1))
        )
    };
    if stored.is_some() {
        println!("partitions ({whose}: size, and what the app in it takes now)");
    } else {
        println!("partitions ({whose})");
    }
    for partition in &table.partitions {
        let mark = match firmware {
            Some((offset, length)) if offset == partition.offset => {
                format!("  <- the firmware: {}", share(length, partition.size))
            }
            _ => String::new(),
        };
        let used = match stored {
            Some(stored) if partition.kind == KIND_APP => stored
                .iter()
                .find(|(offset, _)| *offset == partition.offset)
                .map_or_else(
                    || "empty".to_string(),
                    |(_, length)| format!("{} used", share(*length, partition.size)),
                ),
            _ => String::new(),
        };
        let used = if stored.is_some() {
            format!("  {used:<17}")
        } else {
            String::new()
        };
        let row = format!(
            "  {:<10} {:<14} {:#010x} {:>9}{used}{mark}",
            partition.name,
            partition.kind_name(),
            partition.offset,
            megabytes(u64::from(partition.size)),
        );
        println!("{}", row.trim_end());
    }
}

/// Prints every check; whether all passed.
pub fn verdict(checks: &[Check]) -> bool {
    println!("checks");
    for check in checks {
        let mark = if check.passed { "ok  " } else { "FAIL" };
        println!("  {mark} {}", check.text);
    }
    checks.iter().all(|check| check.passed)
}
