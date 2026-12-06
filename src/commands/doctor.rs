//! `dsn doctor`: are the programs dsn runs where it can find them? (The
//! dessen runtime the tests run apps on is built into dsn.)

use std::process::ExitCode;

use anyhow::Result;

use crate::commands::failed_if;
use crate::findings::Findings;
use crate::settings::Settings;
use crate::{settings, tools};

pub fn run() -> Result<ExitCode> {
    let settings = Settings::load()?;
    let found = check(&settings);
    found.print(&format!("dsn {}", env!("CARGO_PKG_VERSION")));
    Ok(failed_if(found.has_errors()))
}

fn check(settings: &Settings) -> Findings {
    let mut findings = Findings::default();
    match settings::path() {
        Ok(path) if path.is_file() => findings.good(format!("settings: {}", path.display())),
        Ok(path) => findings.good(format!(
            "settings: none yet ({} once `dsn config set` writes one)",
            path.display()
        )),
        Err(problem) => findings.error(problem.to_string(), "set DSN_CONFIG to a file"),
    }
    for program in ["cargo", "rustup"] {
        match tools::on_path(program) {
            Some(path) => findings.good(format!("{program}: {}", path.display())),
            None => findings.error(
                format!("no {program} on the PATH"),
                "install Rust with rustup (https://rustup.rs): apps pin their compiler with it",
            ),
        }
    }
    findings.good(format!(
        "runtime: dessen {}, built in",
        crate::runtime::version()
    ));
    emulator(settings, &mut findings);
    firmware(settings, &mut findings);
    findings
}

fn emulator(settings: &Settings, findings: &mut Findings) {
    match tools::emulator(None, settings) {
        Ok(located) => match tools::version_of(&located.path) {
            Ok(version) => findings.good(format!(
                "emulator: {} ({version}, {})",
                located.path.display(),
                located.source
            )),
            Err(problem) => findings.warn(format!("emulator: {problem}"), "dsn run needs it"),
        },
        Err(problem) => findings.warn(
            problem.to_string(),
            "dsn run opens eink-qemu's web page instead; --headless and steps need it",
        ),
    }
}

fn firmware(settings: &Settings, findings: &mut Findings) {
    if settings.firmware.is_empty() {
        findings.warn(
            "no firmware for dsn run",
            "a CrossPoint build with dessen apps (branch feat/dessen-apps): \
             dsn config set firmware.x3 path/to/.pio/build/default",
        );
        return;
    }
    for (board, path) in &settings.firmware {
        if path.exists() {
            findings.good(format!("firmware.{board}: {}", path.display()));
        } else {
            findings.error(
                format!("firmware.{board}: {} does not exist", path.display()),
                format!(
                    "dsn config set firmware.{board} PATH, or dsn config unset firmware.{board}"
                ),
            );
        }
    }
    if let Some(board) = &settings.run.board
        && !settings.firmware.contains_key(board)
    {
        findings.warn(
            format!("run.board is {board}, which has no firmware"),
            format!("dsn config set firmware.{board} PATH"),
        );
    }
}
