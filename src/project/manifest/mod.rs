//! The app's menu entry, `manifest.json` on the card (`app.json` in the app's
//! folder): its title and description, the boards it needs, and whether it
//! can be the reader's Home screen. dessen's docs/writing-apps.md says what
//! each key means to the firmware. It also says what a store will list the app
//! by (store.rs) and its icon (icon.rs), which no key needs yet.

pub mod icon;
pub mod rules;
pub mod store;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::Value;

use crate::findings::Findings;
use crate::project::Project;

/// What `requires` may name: a board without it cannot run the app.
pub const REQUIREMENTS: [&str; 3] = ["touch", "buttons", "psram"];

/// The key that names the manifest's JSON Schema, for an editor: dsn check
/// takes it, and dsn build leaves it out of the card's manifest.json.
pub const SCHEMA_KEY: &str = "$schema";

/// The manifest's JSON Schema, `schemas/app.schema.json` in this repository.
pub const SCHEMA: &str =
    "https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/schemas/app.schema.json";

#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    /// [`SCHEMA`], for an editor.
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub title: String,
    pub description: String,
    /// Reverse-DNS, as `org.example.word-game`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The app's own web page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// Who made it, as Cargo's `authors` were: `Ana Lima <ana@example.org>`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    /// People who helped since, credited beside the authors, written the same.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub contributors: Vec<String>,
    /// A PNG's file name, beside the manifest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub home: bool,
}

impl Manifest {
    /// As the app's folder keeps it: two-space indents and a final newline.
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("a manifest is plain JSON");
        text.push('\n');
        text
    }
}

/// The manifest as the card gets it, when it differs from the app's: without
/// [`SCHEMA_KEY`], which only an editor reads. `None`: copy it as it is.
pub fn for_card(text: &str) -> Option<String> {
    let Ok(Value::Object(mut entries)) = serde_json::from_str::<Value>(text) else {
        return None;
    };
    entries.shift_remove(SCHEMA_KEY)?;
    let mut text =
        serde_json::to_string_pretty(&Value::Object(entries)).expect("a manifest is plain JSON");
    text.push('\n');
    Some(text)
}

/// Stops a build whose manifest the firmware could not read.
pub fn require_valid(project: &Project) -> Result<()> {
    require_valid_at(&project.manifest, &project.show(&project.manifest))
}

/// As `require_valid`, for the manifest at `path`, named `shown` when said.
pub fn require_valid_at(path: &Path, shown: &str) -> Result<()> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("no {shown}: the app's menu entry (dsn check)"))?;
    let mut found = Findings::default();
    rules::check(shown, &text, &folder_of(path), &mut found);
    if found.has_errors() {
        found.print("the manifest:");
        bail!("{shown} has problems the firmware would trip on");
    }
    Ok(())
}

/// Whether the manifest at `path` says the app needs PSRAM.
pub fn requires_psram(path: &Path) -> bool {
    value_in(path, "requires")
        .and_then(|requires| requires.as_array().cloned())
        .is_some_and(|words| words.iter().any(|word| word == "psram"))
}

/// What the manifest at `path` says the app requires.
pub fn requirements_of(path: &Path) -> Vec<String> {
    value_in(path, "requires")
        .and_then(|requires| requires.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|word| word.as_str().map(str::to_string))
        .collect()
}

/// What of `requires` a board with `has` lacks, in the manifest's order.
pub fn unmet(requires: &[String], has: crate::runtime::options::Board) -> Vec<String> {
    requires
        .iter()
        .filter(|word| match word.as_str() {
            "touch" => !has.touch,
            "buttons" => !has.buttons,
            "psram" => !has.psram,
            _ => true,
        })
        .cloned()
        .collect()
}

/// The icon the manifest at `path` names, beside it: a file name only, never
/// a path out of the app's folder.
pub fn icon_of(path: &Path) -> Option<PathBuf> {
    let file = value_in(path, "icon")?;
    let file = file.as_str().filter(|file| icon::is_file_name(file))?;
    Some(folder_of(path).join(file))
}

/// The version the manifest at `path` gives.
pub fn version_of(path: &Path) -> Option<String> {
    value_in(path, "version")?.as_str().map(str::to_string)
}

/// The folder the manifest at `path` is in: its icon is beside it.
pub fn folder_of(path: &Path) -> PathBuf {
    path.parent().map_or_else(PathBuf::new, Path::to_path_buf)
}

fn value_in(path: &Path, key: &str) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<Value>(&text).ok()?.get(key).cloned()
}

#[cfg(test)]
mod tests;
