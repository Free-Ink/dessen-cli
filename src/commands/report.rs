//! `dsn report`: what the app costs, and with --peaks how much of its heap
//! and stack it uses.

use std::path::Path;
use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::Args;

use crate::commands::cargo_arguments::CargoArguments;
use crate::compile;
use crate::compile::CargoOptions;
use crate::project::{Project, manifest};
use crate::report::footprint::Footprint;
use crate::report::peaks;

#[derive(Args)]
pub struct Arguments {
    /// Also run the app and measure how much heap and stack it uses
    #[arg(long)]
    peaks: bool,
    /// The keys the app is run with for --peaks: c confirm, b back, p previous, n next
    #[arg(long, default_value = peaks::DEFAULT_KEYS)]
    keys: String,
    /// How many of the largest functions and data to list
    #[arg(long, default_value_t = 10)]
    top: usize,
    /// Print JSON instead, for other programs
    #[arg(long)]
    json: bool,
    /// Report on the image already built
    #[arg(long)]
    no_build: bool,
    #[command(flatten)]
    cargo: CargoArguments,
}

pub fn run(folder: &Path, arguments: &Arguments) -> Result<ExitCode> {
    let project = Project::find(folder)?;
    if !arguments.no_build {
        compile::release(&project, CargoOptions::from(&arguments.cargo))?;
    }
    let image = project.release_image();
    if !image.is_file() {
        bail!("no {} yet: dsn build makes it", project.show(&image));
    }
    let footprint = Footprint::of_build(&project, &project.release_elf(), &image, arguments.top)?;
    let measured = if arguments.peaks {
        Some(peaks::measure(
            &image,
            &project.manifest,
            &footprint,
            &arguments.keys,
        )?)
    } else {
        None
    };
    if arguments.json {
        let document = serde_json::json!({ "footprint": footprint, "peaks": measured });
        println!("{}", serde_json::to_string_pretty(&document)?);
        return Ok(ExitCode::SUCCESS);
    }
    print!(
        "{}",
        footprint.text(manifest::requires_psram(&project.manifest), true)
    );
    if let Some(measured) = measured {
        print!("{}", peaks::text(&measured, &footprint, &arguments.keys));
    }
    Ok(ExitCode::SUCCESS)
}
