//! eink-qemu's command-line tool: a window, or steps run without one.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

use crate::emulator::Launch;
use crate::emulator::apps::Apps;
use crate::emulator::crosspoint::{WIFI_PATH, emulated_wifi, stage_settings};
use crate::{clock, tools};

/// Runs the firmware with the apps on its card; returns eink-qemu's exit code.
pub fn run(apps: &Apps, launch: &Launch, program: &Path) -> Result<i32> {
    let stamp = clock::stamp();
    let folder = &apps.runs;
    let out = folder.join(format!("{stamp}-{}", launch.board.name()));
    let mut emulator = Command::new(program);
    emulator
        .arg("run")
        .arg(&launch.firmware)
        .args(["--machine", launch.board.name()])
        .arg("--out")
        .arg(&out);
    for (plugin, _) in &apps.plugins {
        emulator
            .arg("--put")
            .arg(format!("{}=/plugins", plugin.display()));
    }
    if let Some(card) = &launch.card {
        emulator.arg("--sd").arg(card);
    }
    if launch.home.is_some() || launch.wifi {
        let staged = folder.join("card");
        let _ = fs::remove_dir_all(&staged);
        let settings = staged.join(".crosspoint");
        fs::create_dir_all(&settings)
            .with_context(|| format!("cannot make {}", settings.display()))?;
        if let Some(home) = &launch.home {
            stage_settings(home, launch, program, &staged)?;
        }
        if launch.wifi {
            let wifi = staged.join(WIFI_PATH.trim_start_matches('/'));
            fs::write(&wifi, emulated_wifi())
                .with_context(|| format!("cannot write {}", wifi.display()))?;
            emulator.arg("--wifi");
        }
        emulator
            .arg("--put")
            .arg(format!("{}=/", settings.display()));
    }
    if launch.window {
        emulator.args(["--gui", "--sleep", "on"]);
    }
    if launch.turbo {
        emulator.arg("--turbo");
    }
    emulator.args(steps(launch));
    println!("$ {}", tools::describe(&emulator));
    let status = emulator
        .status()
        .with_context(|| format!("cannot run {}", program.display()))?;
    // The firmware logs why an app panicked; say it here too.
    let log = fs::read_to_string(out.join("log.txt")).unwrap_or_default();
    for panic in panics(&log) {
        println!("{panic}");
    }
    if !launch.window {
        println!("run: {} (shots/, log.txt, report.html)", apps.show(&out));
    }
    Ok(status.code().unwrap_or(1))
}

/// The firmware's log lines about an app that panicked, as `dsn test` says
/// them: `app panicked: out of memory: 1024 bytes (/plugins/app/app.bin)`.
pub(super) fn panics(log: &str) -> Vec<String> {
    log.lines()
        .filter_map(|line| line.split_once("App panicked: "))
        .map(|(_, why)| format!("app panicked: {why}"))
        .collect()
}

/// The steps to run: the ones given, else wait for the boot, and headless,
/// keep a picture of what it shows.
pub(super) fn steps(launch: &Launch) -> Vec<String> {
    if !launch.steps.is_empty() {
        return launch.steps.clone();
    }
    if launch.window {
        vec!["ready".to_string()]
    } else {
        vec!["ready".to_string(), "shot:app".to_string()]
    }
}
