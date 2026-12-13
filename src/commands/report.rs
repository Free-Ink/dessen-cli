//! `dsn report`: what the app costs; with --by where its code comes from,
//! with --peaks how much of its heap and stack it uses, with --against what
//! moved since a saved report, and with --update-budget its budget written.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::Args;

use crate::commands::cargo_arguments::CargoArguments;
use crate::commands::failed_if;
use crate::compile;
use crate::compile::CargoOptions;
use crate::findings::{Findings, Level};
use crate::project::{Project, manifest};
use crate::report::attribution::By;
use crate::report::attribution::crates::Crates;
use crate::report::boards::{ceiling, ceiling_words};
use crate::report::budget::{Budget, DEFAULT_SLACK, TABLE, judge, measuring, table};
use crate::report::footprint::Footprint;
use crate::report::numbers::bytes;
use crate::report::{attribution, diff, peaks};

#[derive(Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "command-line switches, each on its own"
)]
pub struct Arguments {
    /// Also run the app and measure how much heap and stack it uses
    #[arg(long)]
    peaks: bool,
    /// The keys the app is run with for --peaks: c confirm, b back, p previous, n next
    #[arg(long, default_value = peaks::DEFAULT_KEYS)]
    keys: String,
    /// Where the code comes from, from a side build with debug info:
    /// crate, file (source folders and files) or type (with copies and drop glue)
    #[arg(long, value_delimiter = ',', value_name = "GROUPINGS")]
    by: Vec<By>,
    /// How many of the largest functions and data to list
    #[arg(long, default_value_t = 10)]
    top: usize,
    /// Print JSON instead, for other programs (and for --against later)
    #[arg(long)]
    json: bool,
    /// What moved since a report saved with --json: sections, crates, folders, largest
    #[arg(long, value_name = "REPORT.json")]
    against: Option<PathBuf>,
    /// With --against, fail when the memory asked for or a section grew by more than N bytes
    #[arg(long, value_name = "N", requires = "against")]
    fail_on_growth: Option<u32>,
    /// Write the budget in Cargo.toml from this build and its walks' peaks
    #[arg(long, conflicts_with_all = ["json", "against"])]
    update_budget: bool,
    /// Report on the image already built
    #[arg(long)]
    no_build: bool,
    #[command(flatten)]
    cargo: CargoArguments,
}

pub fn run(folder: &Path, arguments: &Arguments) -> Result<ExitCode> {
    let project = Project::find(folder)?;
    let options = CargoOptions::from(&arguments.cargo);
    if !arguments.no_build {
        compile::release(&project, options)?;
    }
    let image = project.release_image();
    if !image.is_file() {
        bail!("no {} yet: dsn build makes it", project.show(&image));
    }
    if arguments.update_budget {
        return update_budget(&project, arguments);
    }
    let baseline = arguments
        .against
        .as_ref()
        .map(|path| -> Result<serde_json::Value> {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("cannot read {}", path.display()))?;
            serde_json::from_str(&text)
                .with_context(|| format!("{} is not dsn report --json", path.display()))
        })
        .transpose()?;
    let footprint = Footprint::of_build(&project, &project.release_elf(), &image, arguments.top)?;
    // A baseline with attribution is compared crate by crate, --by or not.
    let attributed = !arguments.by.is_empty()
        || baseline
            .as_ref()
            .is_some_and(|baseline| baseline["attribution"].is_object());
    let attribution = if attributed {
        Some(attribute(&project, arguments)?)
    } else {
        None
    };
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
    let mut document = serde_json::json!({ "footprint": footprint, "peaks": measured });
    if let Some(attribution) = &attribution {
        document["attribution"] = serde_json::to_value(attribution)?;
    }
    let movement = baseline
        .as_ref()
        .map(|baseline| diff::compare(baseline, &document));
    if arguments.json {
        if let Some(movement) = &movement {
            document["against"] = serde_json::to_value(movement)?;
        }
        println!("{}", serde_json::to_string_pretty(&document)?);
    } else {
        print!(
            "{}",
            footprint.text(manifest::requires_psram(&project.manifest), true)
        );
        if let Some(attribution) = attribution.as_ref().filter(|_| !arguments.by.is_empty()) {
            print!(
                "{}",
                attribution::text::text(attribution, &arguments.by, arguments.top)
            );
        }
        if let Some(measured) = measured {
            print!("{}", peaks::text(&measured, &footprint, &arguments.keys));
        }
        if let (Some(movement), Some(path)) = (&movement, &arguments.against) {
            print!(
                "{}",
                diff::text::text(movement, &path.display().to_string(), arguments.top)
            );
        }
    }
    Ok(growth_verdict(movement.as_ref(), arguments.fail_on_growth))
}

/// The side build with debug info, attributed.
fn attribute(project: &Project, arguments: &Arguments) -> Result<attribution::Attribution> {
    let debug = if arguments.no_build {
        project.attribution_elf()
    } else {
        compile::attribution(project, CargoOptions::from(&arguments.cargo))?
    };
    if !debug.is_file() {
        bail!("no {} yet: dsn report --by makes it", project.show(&debug));
    }
    let crates = Crates::of_project(project)?;
    attribution::attribute(&debug, &project.release_elf(), &crates)
}

/// Fails when a section grew by more than `limit` bytes.
fn growth_verdict(movement: Option<&diff::Movement>, limit: Option<u32>) -> ExitCode {
    let (Some(movement), Some(limit)) = (movement, limit) else {
        return ExitCode::SUCCESS;
    };
    let growth = diff::largest_growth(movement);
    if growth > i64::from(limit) {
        eprintln!("dsn: a section grew by {growth} B, more than --fail-on-growth {limit}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// `--update-budget`: the release and test builds, the walks step by step,
/// and the numbers written into Cargo.toml; fails, the table written all
/// the same, when the build breaks the ceiling or its heap or stack is
/// too tight.
fn update_budget(project: &Project, arguments: &Arguments) -> Result<ExitCode> {
    if !arguments.no_build {
        compile::test(project, CargoOptions::from(&arguments.cargo))?;
    }
    let (now, peaks) = measuring::measured(project)?;
    if peaks.is_none() {
        println!(
            "no walks: the budget has no heap_peak or stack_peak (dsn new makes a scenario file)"
        );
    }
    let slack = table::read(&project.cargo)?.map_or(DEFAULT_SLACK, |budget| budget.slack);
    let written = Budget::of(&now, slack);
    let path = project.root.join("Cargo.toml");
    let text = std::fs::read_to_string(&path)
        .with_context(|| format!("cannot read {}", path.display()))?;
    let updated = table::write(&text, &written);
    let parsed: toml::Table =
        toml::from_str(&updated).context("the budget would break Cargo.toml")?;
    if table::read(&parsed)? != Some(written) {
        bail!("the budget written into Cargo.toml would not read back the same");
    }
    std::fs::write(&path, updated).with_context(|| format!("cannot write {}", path.display()))?;
    println!("{}: [{TABLE}]", project.show(&path));
    let field = |name: &str, value: Option<u32>| {
        if let Some(value) = value {
            println!("  {name:<10} = {value:>7}  {}", bytes(value));
        }
    };
    field("asks", written.asks);
    field("code", written.code);
    field("heap_peak", written.heap_peak);
    field("stack_peak", written.stack_peak);
    field("slack", Some(written.slack));
    let mut findings = Findings::default();
    let psram = manifest::requires_psram(&project.manifest);
    if now.asks > ceiling(psram) {
        findings.error(
            format!(
                "it asks for {}, over the {}: dsn check fails until it is cut down",
                bytes(now.asks),
                ceiling_words(psram)
            ),
            "dsn report --by crate shows the code, dsn test --peaks the heap and stack",
        );
    }
    judge(Some(&written), &now, &mut findings);
    let rooms: Vec<String> = findings
        .list
        .iter()
        .filter(|finding| finding.level != Level::Good)
        .map(ToString::to_string)
        .collect();
    if !rooms.is_empty() {
        println!("\n{}", rooms.join("\n"));
    }
    Ok(failed_if(findings.has_errors()))
}
