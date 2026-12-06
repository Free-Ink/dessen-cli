//! eink-qemu's command-line tool: a window, or steps run without one.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

use crate::emulator::Launch;
use crate::emulator::crosspoint::stage_settings;
use crate::project::Project;
use crate::{clock, tools};

/// Runs the firmware with the app on its card; returns eink-qemu's exit code.
pub fn run(project: &Project, plugin: &Path, launch: &Launch, program: &Path) -> Result<i32> {
    let stamp = clock::stamp();
    let folder = project.build_dir().join("emulator");
    let out = folder.join(format!("{stamp}-{}", launch.board.name()));
    let mut emulator = Command::new(program);
    emulator
        .arg("run")
        .arg(&launch.firmware)
        .args(["--machine", launch.board.name()])
        .arg("--out")
        .arg(&out)
        .arg("--put")
        .arg(format!("{}=/plugins", plugin.display()));
    if let Some(card) = &launch.card {
        emulator.arg("--sd").arg(card);
    }
    if launch.open_app {
        let staged = folder.join("card");
        stage_settings(project, launch, program, &staged)?;
        emulator
            .arg("--put")
            .arg(format!("{}=/", staged.join(".crosspoint").display()));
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
    if !launch.window {
        println!("run: {} (shots/, log.txt, report.html)", project.show(&out));
    }
    Ok(status.code().unwrap_or(1))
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
