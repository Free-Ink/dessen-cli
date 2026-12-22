//! Building an app: cargo builds the ELF, dsn cuts the image the VM loads out
//! of it, and stages the folder that goes on the reader's card.

pub mod card_folder;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result};

use crate::image::elf::Elf;
use crate::image::flatten::flatten;
use crate::image::header::Header;
use crate::project::Project;
use crate::tools;

/// The memory the test build may ask for: the 1 MB the desktop gives an
/// app. The `inspect` feature makes it bigger, and it only runs there.
const TEST_MEMORY: u32 = 1024 * 1024;

/// The feature that makes every xpui component report what it is, for the
/// screen tests' checks.
pub const INSPECT: &str = "inspect";

pub struct Built {
    pub image: PathBuf,
    pub elf: PathBuf,
}

/// How cargo is asked to build.
#[derive(Clone, Copy, Default)]
pub struct CargoOptions {
    /// Build the versions the lockfile names, and fail if it is out of date.
    pub locked: bool,
}

/// The build for the device.
pub fn release(project: &Project, options: CargoOptions) -> Result<Built> {
    let mut cargo = cargo_build(project, "release", options);
    tools::run(&mut cargo).context("the release build failed")?;
    cut_image(&project.release_elf(), project.release_image())
}

/// The build the screen tests run: with the `inspect` feature, if the app
/// has it, room for what it adds, and dessen's whole panic message, so a
/// walk whose app panics says what and where. The release build keeps
/// none of it.
pub fn test(project: &Project, options: CargoOptions) -> Result<Built> {
    let mut cargo = cargo_build(project, "test", options);
    if project.has_feature(INSPECT) {
        cargo.args(["--features", INSPECT]);
    }
    cargo.arg("--config").arg(test_rustflags(&project.target));
    tools::run(&mut cargo).context("the test build failed")?;
    cut_image(&project.test_elf(), project.test_image())
}

/// The release build again with debug information (`debuginfo=limited`),
/// into `build/attribution/`, for `dsn report --by`: debug information
/// leaves the code as it is, so its DWARF says where each byte of the
/// release build's code came from. Gives its ELF.
pub fn attribution(project: &Project, options: CargoOptions) -> Result<PathBuf> {
    let mut cargo = cargo_build(project, "attribution", options);
    cargo
        .env("CARGO_PROFILE_RELEASE_DEBUG", "limited")
        .env("CARGO_PROFILE_RELEASE_STRIP", "none");
    tools::run(&mut cargo).context("the build with debug info failed")?;
    Ok(project.attribution_elf())
}

/// The test build's flags, after the app's own (cargo joins them): its
/// memory, and `--cfg dessen_panic_message` for the panic handler of
/// dessen's Rust SDK.
fn test_rustflags(target: &str) -> String {
    format!(
        "target.{target}.rustflags=[\"-C\", \"link-arg=--defsym=APP_MEM={TEST_MEMORY}\", \
         \"--cfg\", \"{PANIC_MESSAGE}\"]"
    )
}

/// The cfg that has dessen's panic handler report the whole message and
/// where (`sdk/rust/src/rt.rs`).
const PANIC_MESSAGE: &str = "dessen_panic_message";

fn cargo_build(project: &Project, build: &str, options: CargoOptions) -> Command {
    // cargo through rustup, which picks the app's rust-toolchain.toml.
    let mut cargo = Command::new("cargo");
    cargo
        .current_dir(&project.root)
        .args(["build", "--release", "--target", &project.target])
        .args(["--package", &project.package, "--bin", &project.binary])
        .arg("--target-dir")
        .arg(project.build_dir().join(build));
    if options.locked {
        cargo.arg("--locked");
    }
    // Inside `cargo run` (dsn's own development), cargo sets variables that
    // would point the app's build at dsn's toolchain.
    for variable in ["CARGO", "RUSTC", "RUSTUP_TOOLCHAIN", "CARGO_TARGET_DIR"] {
        cargo.env_remove(variable);
    }
    cargo
}

/// Writes the image cut from `elf` to `image`, after reading its header.
fn cut_image(elf: &std::path::Path, image: PathBuf) -> Result<Built> {
    let parsed = Elf::read(elf)?;
    let bytes = flatten(&parsed)?;
    Header::read(&bytes).with_context(|| {
        format!(
            "{} is not a dessen app: does it depend on dessen or xpui-dessen and link with dessen.ld?",
            elf.display()
        )
    })?;
    std::fs::write(&image, &bytes).with_context(|| format!("cannot write {}", image.display()))?;
    Ok(Built {
        image,
        elf: elf.to_path_buf(),
    })
}
