//! `dsn test`: the app's screen tests, then a page that shows every walk's
//! screens. With scenario files named, it tests those (and the images named
//! before them) instead of the app in the folder: how a repository of several
//! apps runs them.

use std::path::Path;
use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::Args;

use crate::commands::cargo_arguments::CargoArguments;
use crate::commands::exit_code;
use crate::compile::CargoOptions;
use crate::project::Project;
use crate::report::footprint::Footprint;
use crate::testing;
use crate::testing::peaks::Selection;
use crate::testing::request;
use crate::testing::request::{Mode, Request};
use crate::{compile, tools};

#[derive(Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "command-line switches, each on its own"
)]
pub struct Arguments {
    /// Rewrite the goldens that differ and drop the ones no walk ends on
    #[arg(long, env = "UPDATE_GOLDENS", value_parser = clap::builder::BoolishValueParser::new())]
    update: bool,
    /// Only this walk (WALK), or with scenario files named, one app (APP) or walk (APP/WALK)
    #[arg(long, value_name = "WALK")]
    walk: Option<String>,
    /// Only these screen sizes (480x800,800x480)
    #[arg(long, value_delimiter = ',', value_name = "SIZES")]
    sizes: Vec<String>,
    /// Print the trace of each walk's last screen
    #[arg(long)]
    show: bool,
    /// List what the app still breaks of the screen standards; compares nothing
    #[arg(long)]
    standards: bool,
    /// Per screen, what the checks name of what the app reports; compares nothing
    #[arg(long)]
    coverage: bool,
    /// Run every walk on the release image one step at a time: each step's
    /// heap, stack and instructions, the most per screen; compares nothing
    #[arg(long, conflicts_with_all = ["update", "standards", "coverage", "show"])]
    peaks: bool,
    /// With --peaks, print JSON instead, for other programs
    #[arg(long, requires = "peaks")]
    json: bool,
    /// Open the page of screens (build/screens.html) afterwards
    #[arg(long)]
    open: bool,
    /// Test the image already built
    #[arg(long)]
    no_build: bool,
    /// How far ink may move, in pixels, before a picture differs from its golden
    #[arg(long, env = "SCREEN_TOLERANCE", default_value_t = 1)]
    tolerance: i32,
    #[command(flatten)]
    cargo: CargoArguments,
    /// Scenario files to test instead of the app's, each after the image it runs
    /// (APP.bin SCENARIOS...); the image defaults to build/<app>.bin
    #[arg(value_name = "FILES")]
    files: Vec<String>,
}

impl Arguments {
    fn request(&self) -> Request {
        Request {
            mode: if self.standards {
                Mode::Standards
            } else if self.coverage {
                Mode::Coverage
            } else {
                Mode::Compare {
                    update: self.update,
                }
            },
            walk: self.walk.clone(),
            sizes: self.sizes.clone(),
            show: self.show,
            tolerance: self.tolerance,
        }
    }
}

pub fn run(folder: &Path, arguments: &Arguments) -> Result<ExitCode> {
    if arguments.peaks && !arguments.files.is_empty() {
        bail!("--peaks measures the app in the folder: its ELF says where the heap is");
    }
    if !arguments.files.is_empty() {
        let code = request::run_files(folder, &arguments.files, &arguments.request())?;
        return Ok(exit_code(code));
    }
    let project = Project::find(folder)?;
    if arguments.peaks {
        return peaks(&project, arguments);
    }
    let image = if arguments.no_build {
        project.test_image()
    } else {
        compile::test(&project, CargoOptions::from(&arguments.cargo))?.image
    };
    if !image.is_file() {
        bail!("no {} yet: dsn build --test makes it", project.show(&image));
    }
    let code = request::run(&project, &image, &arguments.request())?;
    if arguments.open {
        tools::open_file(&project.build_dir().join("screens.html"))?;
    }
    Ok(exit_code(code))
}

/// `--peaks`: the walks on the release image, step by step.
fn peaks(project: &Project, arguments: &Arguments) -> Result<ExitCode> {
    if !arguments.no_build {
        compile::release(project, CargoOptions::from(&arguments.cargo))?;
        compile::test(project, CargoOptions::from(&arguments.cargo))?;
    }
    let (image, labels) = (project.release_image(), project.test_image());
    for built in [&image, &labels] {
        if !built.is_file() {
            bail!("no {} yet: dsn build --test makes it", project.show(built));
        }
    }
    let footprint = Footprint::of_build(project, &project.release_elf(), &image, 0)?;
    let selection = Selection {
        walk: arguments.walk.clone(),
        sizes: arguments.sizes.clone(),
    };
    let measured = testing::peaks::measure(project, &image, Some(&labels), &footprint, &selection)?;
    if arguments.json {
        println!("{}", serde_json::to_string_pretty(&measured)?);
    } else {
        print!("{}", testing::peaks::text::text(&measured));
    }
    Ok(ExitCode::SUCCESS)
}
