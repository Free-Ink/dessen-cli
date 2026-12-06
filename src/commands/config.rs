//! `dsn config`: show or change dsn's settings.

use std::process::ExitCode;

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::settings;
use crate::settings::{KEYS, Settings};

#[derive(Args)]
pub struct Arguments {
    #[command(subcommand)]
    action: Option<Action>,
}

#[derive(Subcommand)]
enum Action {
    /// Show every setting (the default)
    Show,
    /// Set one: emulator, firmware.<board>, run.board, run.card
    Set { key: String, value: String },
    /// Remove one
    Unset { key: String },
    /// Print where the settings are kept
    Path,
}

pub fn run(arguments: Arguments) -> Result<ExitCode> {
    match arguments.action.unwrap_or(Action::Show) {
        Action::Show => show()?,
        Action::Set { key, value } => {
            let mut settings = Settings::load()?;
            settings.set(&key, &value)?;
            let file = settings.save()?;
            println!("{key} set in {}", file.display());
        }
        Action::Unset { key } => {
            let mut settings = Settings::load()?;
            settings.unset(&key)?;
            let file = settings.save()?;
            println!("{key} removed from {}", file.display());
        }
        Action::Path => println!("{}", settings::path()?.display()),
    }
    Ok(ExitCode::SUCCESS)
}

fn show() -> Result<()> {
    let settings = Settings::load()?;
    println!("# {}", settings::path()?.display());
    let entries = settings.entries();
    if entries.is_empty() {
        println!("# nothing set: the keys are {KEYS}");
    }
    for (key, value) in entries {
        println!("{key} = {value}");
    }
    Ok(())
}
