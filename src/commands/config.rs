//! `dsn config`: show or change dsn's settings. In an app, a change goes to
//! the app's own file (`dsn.toml` or `.dsn.toml`); `--global`, or outside an
//! app, to `~/.config/dsn/config.toml`.

use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::settings::KEYS;
use crate::settings::files::Layers;

#[derive(Args)]
pub struct Arguments {
    /// Change the global settings (~/.config/dsn/config.toml), not the app's dsn.toml
    #[arg(long, global = true)]
    global: bool,
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// Show every setting and the file it comes from (the default)
    Show,
    /// Set one: emulator, firmware.<board>, run.board, run.card, run.wifi
    Set { key: String, value: String },
    /// Remove one
    Unset { key: String },
    /// Print the file a change goes to
    Path,
}

pub fn run(folder: &Path, arguments: Arguments) -> Result<ExitCode> {
    let mut layers = Layers::load(folder)?;
    match arguments.action.unwrap_or(Action::Show) {
        Action::Show => show(&layers),
        Action::Set { key, value } => {
            let layer = layers.target(arguments.global);
            layer.settings.set(&key, &value)?;
            layer.save()?;
            println!("{key} set in {}", layer.file.display());
        }
        Action::Unset { key } => {
            let layer = layers.target(arguments.global);
            layer.settings.unset(&key)?;
            layer.save()?;
            println!("{key} removed from {}", layer.file.display());
        }
        Action::Path => println!("{}", layers.target(arguments.global).file.display()),
    }
    Ok(ExitCode::SUCCESS)
}

fn show(layers: &Layers) {
    let mark = |file: &Path| if file.is_file() { "" } else { " (none yet)" };
    if let Some(project) = &layers.project {
        println!(
            "# app:    {}{}",
            project.file.display(),
            mark(&project.file)
        );
    }
    println!(
        "# global: {}{}",
        layers.global.file.display(),
        mark(&layers.global.file)
    );
    let entries = layers.merged().entries();
    if entries.is_empty() {
        println!("# nothing set: the keys are {KEYS}");
    }
    for (key, value) in entries {
        let origin = if layers.source(&key) == layers.global.file {
            "global"
        } else {
            "app"
        };
        println!("{key} = {value}  # {origin}");
    }
}
