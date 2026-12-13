//! `dsn doctor`: are the programs dsn runs where it can find them? (The
//! dessen runtime the tests run apps on is built into dsn.)

use std::path::Path;
use std::process::ExitCode;

use crate::commands::failed_if;
use crate::findings::Findings;
use crate::settings::Settings;
use crate::settings::files::{Layer, Layers};
use crate::tools;

pub fn run(folder: &Path) -> ExitCode {
    let mut found = Findings::default();
    let settings = match Layers::load(folder) {
        Ok(layers) => {
            if let Some(project) = &layers.project {
                settings_file(&mut found, "app", project);
            }
            settings_file(&mut found, "global", &layers.global);
            layers.merged()
        }
        Err(problem) => {
            found.error(
                format!("{problem:#}"),
                "fix the file, or set DSN_CONFIG to another one",
            );
            Settings::default()
        }
    };
    check(&settings, &mut found);
    found.print(&format!("dsn {}", env!("CARGO_PKG_VERSION")));
    failed_if(found.has_errors())
}

/// One settings file: there, or where `dsn config set` would write it.
fn settings_file(findings: &mut Findings, which: &str, layer: &Layer) {
    let file = layer.file.display();
    if layer.file.is_file() {
        findings.good(format!("{which} settings: {file}"));
    } else {
        findings.good(format!(
            "{which} settings: none yet ({file} once `dsn config set` writes one)"
        ));
    }
}

fn check(settings: &Settings, findings: &mut Findings) {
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
    emulator(settings, findings);
    firmware(settings, findings);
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
