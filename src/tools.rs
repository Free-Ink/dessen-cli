//! Finding the programs dsn runs: the emulator, cargo.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::settings::Settings;

/// A program, and how dsn found it.
pub struct Located {
    pub path: PathBuf,
    pub source: Source,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Flag,
    Settings,
    Path,
    Usual,
}

impl fmt::Display for Source {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Source::Flag => formatter.write_str("from the command line"),
            Source::Settings => formatter.write_str("from dsn's settings"),
            Source::Path => formatter.write_str("on the PATH"),
            Source::Usual => formatter.write_str("where it is usually installed"),
        }
    }
}

/// Where the macOS app keeps its command-line tool.
const EMULATOR_IN_APP: &str = "eink-qemu.app/Contents/MacOS/eink-qemu";

/// The eink-qemu command-line tool: `--emulator`, else the settings'
/// `emulator`, else `eink-qemu` on the PATH, else inside the macOS app.
pub fn emulator(flag: Option<&Path>, settings: &Settings) -> Result<Located> {
    if let Some(path) = flag {
        return Ok(located(path, Source::Flag));
    }
    if let Some(path) = &settings.emulator {
        return Ok(located(path, Source::Settings));
    }
    if let Some(path) = on_path("eink-qemu") {
        return Ok(located(&path, Source::Path));
    }
    let mut folders = vec![PathBuf::from("/Applications")];
    if let Some(home) = std::env::home_dir() {
        folders.push(home.join("Applications"));
    }
    for folder in folders {
        let path = folder.join(EMULATOR_IN_APP);
        if path.is_file() {
            return Ok(located(&path, Source::Usual));
        }
    }
    bail!(
        "no eink-qemu: install it (https://github.com/serialx/eink-qemu/releases), \
         then `dsn config set emulator path/to/eink-qemu` if it is not on the PATH"
    )
}

fn located(path: &Path, source: Source) -> Located {
    Located {
        path: path.to_path_buf(),
        source,
    }
}

/// A program on the PATH.
pub fn on_path(name: &str) -> Option<PathBuf> {
    let folders = std::env::var_os("PATH")?;
    std::env::split_paths(&folders)
        .map(|folder| folder.join(name))
        .find(|path| path.is_file())
}

/// The first line a program prints with `--version`.
pub fn version_of(program: &Path) -> Result<String> {
    let output = Command::new(program)
        .arg("--version")
        .output()
        .with_context(|| format!("cannot run {}", program.display()))?;
    if !output.status.success() {
        bail!("{} --version failed", program.display());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text.lines().next().unwrap_or_default().trim().to_string())
}

/// Runs a command with the terminal as its input and output, and fails if it
/// does.
pub fn run(command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("cannot run {}", describe(command)))?;
    if !status.success() {
        bail!("{} failed ({status})", describe(command));
    }
    Ok(())
}

/// Runs a command and gives what it printed; its errors go to the terminal.
pub fn output(command: &mut Command) -> Result<String> {
    let output = command
        .stderr(std::process::Stdio::inherit())
        .output()
        .with_context(|| format!("cannot run {}", describe(command)))?;
    if !output.status.success() {
        bail!("{} failed ({})", describe(command), output.status);
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Opens a file the way the desktop does.
pub fn open_file(path: &Path) -> Result<()> {
    run(Command::new(OPENER).arg(path))
}

/// Opens a web link in the default browser.
pub fn open_link(link: &str) -> Result<()> {
    run(Command::new(OPENER).arg(link))
}

/// What opens files and links on this system.
const OPENER: &str = if cfg!(target_os = "macos") {
    "open"
} else if cfg!(windows) {
    "explorer"
} else {
    "xdg-open"
};

/// A command as a person would type it.
pub fn describe(command: &Command) -> String {
    let mut words = vec![command.get_program().to_string_lossy().into_owned()];
    words.extend(command.get_args().map(|argument| {
        let text = argument.to_string_lossy();
        if text.contains([' ', '"', '\'']) {
            format!("'{text}'")
        } else {
            text.into_owned()
        }
    }));
    words.join(" ")
}
