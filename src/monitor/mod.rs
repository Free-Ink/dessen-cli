//! `dsn monitor`: the reader's log over USB, as `pio device monitor` shows
//! it, until Ctrl-C. With the firmware's ELF, each code address a line names
//! (a crash's backtrace, its registers) is followed by the function and
//! source line it was in; a dessen app's panic stands out. When the reader
//! restarts and its port goes away, the monitor waits for it to come back.

pub mod lines;
pub mod symbols;

use std::io::{ErrorKind, IsTerminal, Write};
use std::thread::sleep;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serialport::{FlowControl, SerialPort};

use crate::monitor::lines::{Lines, Output, code_addresses, is_app_panic};
use crate::monitor::symbols::Symbols;

/// How long a line may wait for its end before its start is shown.
const QUIET: Duration = Duration::from_millis(150);

/// Shows the log on `port_name` until the process is stopped; `reset`
/// restarts the reader first, so the log starts at its boot.
pub fn follow(port_name: &str, symbols: Option<&Symbols>, reset: bool) -> Result<()> {
    let mut reset = reset;
    let mut waiting = false;
    let style = Style::new();
    loop {
        if let Ok(mut port) = open(port_name) {
            if waiting {
                eprintln!("(the reader is back)");
                waiting = false;
            }
            if reset {
                restart(port.as_mut()).context("cannot restart the reader")?;
                reset = false;
            }
            show(port.as_mut(), symbols, &style);
        }
        if !waiting {
            eprintln!("(the reader is gone from {port_name}: waiting for it; Ctrl-C ends)");
            waiting = true;
        }
        sleep(Duration::from_millis(300));
    }
}

/// Waits up to `limit` for a log line containing `needle` on `port_name`,
/// the reader coming back to USB after a restart included.
pub fn wait_for_line(port_name: &str, needle: &str, limit: Duration) -> Option<String> {
    let start = Instant::now();
    let mut chunk = [0_u8; 1024];
    while start.elapsed() < limit {
        let Ok(mut port) = open(port_name) else {
            sleep(Duration::from_millis(200));
            continue;
        };
        let mut lines = Lines::default();
        while start.elapsed() < limit {
            match port.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => {
                    let output = lines.take(&chunk[..count], false);
                    if let Some((line, _)) = output
                        .lines
                        .into_iter()
                        .find(|(line, _)| line.contains(needle))
                    {
                        return Some(line);
                    }
                }
                Err(problem) if problem.kind() == ErrorKind::TimedOut => {}
                Err(_) => break,
            }
        }
    }
    None
}

fn open(port_name: &str) -> serialport::Result<Box<dyn SerialPort>> {
    serialport::new(port_name, 115_200)
        .flow_control(FlowControl::None)
        .timeout(Duration::from_millis(50))
        .open()
}

/// Restarts the chip into its firmware through the USB port's lines, as
/// espflash does after a write (RTS is the chip's reset; DTR low keeps it
/// out of its loader).
fn restart(port: &mut dyn SerialPort) -> serialport::Result<()> {
    sleep(Duration::from_millis(100));
    port.write_data_terminal_ready(false)?;
    sleep(Duration::from_millis(100));
    port.write_request_to_send(true)?;
    port.write_data_terminal_ready(false)?;
    port.write_request_to_send(true)?;
    sleep(Duration::from_millis(100));
    port.write_request_to_send(false)
}

/// Shows what arrives until the port fails (the reader restarted or was
/// unplugged).
fn show(port: &mut dyn SerialPort, symbols: Option<&Symbols>, style: &Style) {
    let mut lines = Lines::default();
    let mut chunk = [0_u8; 1024];
    let mut last = Instant::now();
    loop {
        let (bytes, quiet) = match port.read(&mut chunk) {
            Ok(0) => return,
            Ok(count) => {
                last = Instant::now();
                (&chunk[..count], false)
            }
            Err(problem) if problem.kind() == ErrorKind::TimedOut => {
                (&chunk[..0], last.elapsed() >= QUIET)
            }
            Err(_) => return,
        };
        print_output(&lines.take(bytes, quiet), symbols, style);
    }
}

fn print_output(output: &Output, symbols: Option<&Symbols>, style: &Style) {
    let mut out = std::io::stdout().lock();
    for (line, shown) in &output.lines {
        // A line cut inside a character shows whole rather than half.
        let rest = line.get(*shown..).unwrap_or(line);
        if is_app_panic(line) {
            let _ = writeln!(out, "{}{rest}{}", style.alert, style.plain);
        } else {
            let _ = writeln!(out, "{rest}");
        }
        if let Some(symbols) = symbols {
            for address in code_addresses(line) {
                for (depth, frame) in symbols.frames(address).iter().enumerate() {
                    let at = if depth == 0 {
                        format!("{address:#010x}")
                    } else {
                        " ".repeat(10)
                    };
                    let place = frame.place.as_deref().unwrap_or("?");
                    let _ = writeln!(
                        out,
                        "{}  {at}  {} at {place}{}",
                        style.faint, frame.function, style.plain
                    );
                }
            }
        }
    }
    let _ = write!(out, "{}", output.partial);
    let _ = out.flush();
}

/// Terminal styles, empty when the output is not a terminal.
struct Style {
    alert: &'static str,
    faint: &'static str,
    plain: &'static str,
}

impl Style {
    fn new() -> Style {
        if std::io::stdout().is_terminal() {
            Style {
                alert: "\x1b[1;31m",
                faint: "\x1b[2m",
                plain: "\x1b[0m",
            }
        } else {
            Style {
                alert: "",
                faint: "",
                plain: "",
            }
        }
    }
}

#[cfg(test)]
mod tests;
