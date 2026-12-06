//! `dsn build`: the image for the device, and the folder for the card.

use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;
use clap::Args;

use crate::commands::cargo_arguments::CargoArguments;
use crate::compile;
use crate::compile::{CargoOptions, card_folder};
use crate::project::{Project, manifest};
use crate::report::footprint::Footprint;

#[derive(Args)]
pub struct Arguments {
    /// Also build the test image the screen tests run
    #[arg(long)]
    test: bool,
    #[command(flatten)]
    cargo: CargoArguments,
}

pub fn run(folder: &Path, arguments: &Arguments) -> Result<ExitCode> {
    let project = Project::find(folder)?;
    manifest::require_valid(&project)?;
    let options = CargoOptions::from(&arguments.cargo);
    let release = compile::release(&project, options)?;
    let plugin = card_folder::stage(&project, &release)?;
    if arguments.test {
        let test = compile::test(&project, options)?;
        println!("test image: {}", project.show(&test.image));
    }
    let footprint = Footprint::of_build(&project, &release.elf, &release.image, 0)?;
    let requires_psram = manifest::requires_psram(&project.manifest);
    print!("\n{}", footprint.text(requires_psram, false));
    println!(
        "\nfor the card: {}/ (copy it into /plugins/)",
        project.show(&plugin)
    );
    Ok(ExitCode::SUCCESS)
}
