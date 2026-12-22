//! .cargo/config.toml: dessen's link script, the memory the app asks for,
//! and, for an xpui app, the inline threshold it is measured with. Read as
//! cargo reads them: every config file from the app's folder up, joined.

use std::path::{Path, PathBuf};

use crate::findings::Findings;
use crate::project::Project;
use crate::project::check::cargo::nearest;
use crate::project::manifest::requires_psram;
use crate::report::boards::{APP_MEMORY, CEILING, ceiling};

pub(super) fn link_settings(project: &Project, findings: &mut Findings) {
    let files = config_files(project);
    let Some(own) = nearest(project, ".cargo/config.toml") else {
        findings.error(
            "no .cargo/config.toml",
            "it links the app with dessen's link script: -C link-arg=-Tdessen.ld",
        );
        return;
    };
    let flags = rustflags(&files, &project.target);
    let Some(script) = flags.iter().find(|flag| flag.text.contains("-Tdessen.ld")) else {
        let read: Vec<String> = files.iter().map(|file| project.show(file)).collect();
        findings.error(
            format!("{} does not link with dessen.ld", project.show(&own)),
            format!(
                "add \"-C\", \"link-arg=-Tdessen.ld\" to the target's rustflags (cargo joins \
                 the flags of {})",
                read.join(", ")
            ),
        );
        return;
    };
    // An app that requires psram links within what a PSRAM board gives it.
    let psram = requires_psram(&project.manifest);
    let most = if psram { ceiling(true) } else { APP_MEMORY };
    match defined(&flags, "APP_MEM") {
        Some((memory, file)) if memory > most && psram => findings.error(
            format!(
                "{}: APP_MEM is {memory}, more than {most}",
                project.show(file)
            ),
            format!("set --defsym=APP_MEM={most} at most: what a PSRAM board gives an app"),
        ),
        Some((memory, file)) if memory > most => findings.error(
            format!(
                "{}: APP_MEM is {memory}, more than {APP_MEMORY}",
                project.show(file)
            ),
            format!(
                "set --defsym=APP_MEM={APP_MEMORY}: every app links within 64 KB, and asks for \
                 {CEILING} B at most, on every board"
            ),
        ),
        _ => findings.good(format!(
            "{}: links with dessen.ld",
            project.show(&script.file)
        )),
    }
    if depends_on_xpui(project) && !inlines(&flags) {
        findings.warn(
            format!(
                "{} does not set xpui's inline threshold",
                project.show(&own)
            ),
            "add \"-C\", \"llvm-args=-inline-threshold=23\" to the target's rustflags: \
             an xpui app comes out smaller and faster (the app template has it)",
        );
    }
}

/// One of the flags cargo gives rustc, and the config file it comes from.
pub(super) struct Flag {
    pub text: String,
    pub file: PathBuf,
}

/// The config files cargo reads for a build in the app's folder, the one it
/// weighs least first: `$CARGO_HOME/config.toml`, then each folder's
/// `.cargo/config.toml` from the farthest up to the app's own. A folder with
/// the older `.cargo/config` counts that one, as cargo does.
pub(super) fn config_files(project: &Project) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = project
        .root
        .ancestors()
        .filter_map(|folder| config_in(&folder.join(".cargo")))
        .collect();
    if let Some(home) = cargo_home().and_then(|home| config_in(&home))
        && !files.contains(&home)
    {
        files.push(home);
    }
    files.reverse();
    files
}

/// The config file in a cargo folder (`.cargo/` or `$CARGO_HOME`), if any.
fn config_in(folder: &Path) -> Option<PathBuf> {
    ["config", "config.toml"]
        .into_iter()
        .map(|name| folder.join(name))
        .find(|path| path.is_file())
}

fn cargo_home() -> Option<PathBuf> {
    match std::env::var_os("CARGO_HOME") {
        Some(folder) if !folder.is_empty() => Some(PathBuf::from(folder)),
        _ => std::env::home_dir().map(|home| home.join(".cargo")),
    }
}

/// The rustflags cargo gives a build for `target` from `files` (weighed
/// least first), in cargo's order: each file's after those it outweighs
/// (within one file cargo gives its tables no order).
/// They are the `rustflags` of `[target.<target>]` and of every
/// `[target.'cfg(...)']` table (dsn takes each cfg to match), or, when no
/// file has those, of `[build]`. A file that is not TOML gives none: cargo
/// itself refuses it.
pub(super) fn rustflags(files: &[PathBuf], target: &str) -> Vec<Flag> {
    let configs: Vec<(toml::Table, &PathBuf)> = files
        .iter()
        .filter_map(|file| {
            let text = std::fs::read_to_string(file).ok()?;
            Some((toml::from_str(&text).ok()?, file))
        })
        .collect();
    let targeted = configs
        .iter()
        .any(|(config, _)| !of_target(config, target).is_empty());
    configs
        .iter()
        .flat_map(|(config, file)| {
            let values = if targeted {
                of_target(config, target)
            } else {
                of_build(config)
            };
            values
                .iter()
                .flat_map(words)
                .map(|text| Flag {
                    text,
                    file: (*file).clone(),
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A config's `rustflags` for `target`: its `[target.<target>]` table's and
/// its `[target.'cfg(...)']` tables'.
fn of_target(config: &toml::Table, target: &str) -> Vec<toml::Value> {
    config
        .get("target")
        .and_then(toml::Value::as_table)
        .map_or_else(Vec::new, |targets| {
            targets
                .iter()
                .filter(|(name, _)| *name == target || name.starts_with("cfg("))
                .filter_map(|(_, table)| table.get("rustflags").cloned())
                .collect()
        })
}

/// A config's `[build] rustflags`.
fn of_build(config: &toml::Table) -> Vec<toml::Value> {
    config
        .get("build")
        .and_then(|build| build.get("rustflags"))
        .cloned()
        .into_iter()
        .collect()
}

/// A rustflags value's flags: an array of strings, or one string of flags
/// apart by spaces.
fn words(value: &toml::Value) -> Vec<String> {
    match value {
        toml::Value::String(text) => text.split_whitespace().map(str::to_string).collect(),
        toml::Value::Array(items) => items
            .iter()
            .filter_map(toml::Value::as_str)
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether the app is built on xpui: a dependency named `xpui`.
fn depends_on_xpui(project: &Project) -> bool {
    project
        .cargo
        .get("dependencies")
        .and_then(toml::Value::as_table)
        .is_some_and(|dependencies| dependencies.contains_key("xpui"))
}

/// Whether the flags set LLVM's inline threshold.
pub(super) fn inlines(flags: &[Flag]) -> bool {
    flags
        .iter()
        .any(|flag| flag.text.contains("llvm-args=-inline-threshold="))
}

/// The value the flags give `--defsym=NAME=value`, and the file it is in:
/// the last one, as lld keeps the last.
pub(super) fn defined<'flags>(flags: &'flags [Flag], name: &str) -> Option<(u32, &'flags Path)> {
    let marker = format!("--defsym={name}=");
    flags.iter().rev().find_map(|flag| {
        let start = flag.text.find(&marker)? + marker.len();
        let digits: String = flag.text[start..]
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        let value = match digits.strip_prefix("0x") {
            Some(hex) => u32::from_str_radix(hex, 16).ok(),
            None => digits.parse().ok(),
        }?;
        Some((value, flag.file.as_path()))
    })
}
