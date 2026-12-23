//! The screen tests as `dsn test` asks for them: on the app in the folder,
//! with a page of its screens afterwards, or on scenario files named one by
//! one, as a repository of several apps runs them.

use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::project::Project;
use crate::testing::engine::options::Options;
use crate::testing::page::write_page;
use crate::testing::{engine, player, spec};

pub struct Request {
    pub mode: Mode,
    /// One walk: its name, or with scenario files named, APP or APP/WALK.
    pub walk: Option<String>,
    pub sizes: Vec<String>,
    /// The sizes with goldens: the settings' `test.goldens`.
    pub goldens: Vec<String>,
    /// Print the trace of each walk's last screen.
    pub show: bool,
    /// How far ink may move, in pixels, before a picture differs.
    pub tolerance: i32,
    /// How many walks run at once.
    pub jobs: usize,
}

/// What the engine does with the walks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Compare with the goldens; with `update`, rewrite the ones that differ.
    Compare { update: bool },
    /// List what the app breaks of the screen standards.
    Standards,
    /// Per screen, what the checks name of what the app reports.
    Coverage,
}

impl Request {
    /// The engine's options for these scenario files, each with its image.
    fn options(&self, root: &Path, only: String, files: Vec<(String, String)>) -> Options {
        Options {
            root: root.to_string_lossy().into_owned(),
            update: self.mode == Mode::Compare { update: true },
            show: self.show,
            standards: self.mode == Mode::Standards,
            coverage: self.mode == Mode::Coverage,
            only,
            sizes: self.sizes.clone(),
            goldens: self.goldens.clone(),
            files,
            tolerance: self.tolerance,
            version: player::version(),
            jobs: self.jobs,
        }
    }
}

/// Runs every scenario file of the app on `image`, then writes the page of
/// screens; returns the engine's exit code.
pub fn run(project: &Project, image: &Path, request: &Request) -> Result<i32> {
    let files = project.scenario_files()?;
    if files.is_empty() {
        bail!(
            "no screen tests: {} has the walks (dsn new makes one)",
            project.show(&project.tests.join(format!("{}.scenarios", project.binary)))
        );
    }
    let only = match &request.walk {
        Some(walk) => {
            let app = spec::read_spec(&files[0].to_string_lossy())
                .map_err(anyhow::Error::msg)?
                .app;
            format!("{app}/{walk}")
        }
        None => String::new(),
    };
    let image = image.to_string_lossy().into_owned();
    let pairs = files
        .iter()
        .map(|file| (file.to_string_lossy().into_owned(), image.clone()))
        .collect();
    let options = request.options(&project.root, only, pairs);
    let mut log = Tee {
        copy: Vec::new(),
        terminal: std::io::stdout(),
    };
    let code = engine::run(&options, &mut log, &mut std::io::stderr())
        .context("the screen tests could not run")?;
    log.terminal.flush()?;
    if matches!(request.mode, Mode::Compare { .. }) {
        let page = write_page(
            project,
            &files,
            &request.goldens,
            &String::from_utf8_lossy(&log.copy),
        )?;
        println!("screens: {}", project.show(&page));
    }
    Ok(code)
}

/// Runs the scenario files named, each on the image named before it (else
/// `build/<app>.bin` under `root`); returns the engine's exit code.
pub fn run_files(root: &Path, arguments: &[String], request: &Request) -> Result<i32> {
    let mut files = Vec::new();
    let mut image = String::new();
    for argument in arguments {
        if is_image(argument) {
            image.clone_from(argument);
        } else {
            files.push((argument.clone(), std::mem::take(&mut image)));
        }
    }
    if files.is_empty() {
        bail!("no scenario files among {}", arguments.join(" "));
    }
    let only = request.walk.clone().unwrap_or_default();
    let options = request.options(root, only, files);
    let stdout = std::io::stdout();
    let code = engine::run(&options, &mut stdout.lock(), &mut std::io::stderr())
        .context("the screen tests could not run")?;
    Ok(code)
}

/// An app image: a name ending in `.bin`, in lowercase as images are named.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "an image is named with a lowercase .bin; any other name is a scenario file"
)]
fn is_image(argument: &str) -> bool {
    argument.len() > 4 && argument.ends_with(".bin")
}

/// Prints what it is given and keeps a copy.
struct Tee {
    copy: Vec<u8>,
    terminal: std::io::Stdout,
}

impl Write for Tee {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.copy.extend_from_slice(bytes);
        self.terminal.write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.terminal.flush()
    }
}
