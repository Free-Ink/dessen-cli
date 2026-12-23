//! The peaks of the last measure, kept in `build/peaks/` and taken again
//! while nothing they come from changed: this dsn (its version, the runtime's and its own bytes), the
//! images, where the heap and stack are, the walks asked for, and every
//! scenario file with the manifest and the fixture folders it names.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::project::Project;
use crate::runtime::options::Paint;
use crate::testing::peaks::{Peaks, Selection};
use crate::testing::player;
use crate::testing::spec::Spec;
use crate::update::install::hex;

/// What one measure's peaks come from.
pub struct Inputs<'inputs> {
    pub root: &'inputs Path,
    pub image: &'inputs Path,
    pub labels: Option<&'inputs Path>,
    pub paint: Paint,
    pub heap_room: Option<u32>,
    pub stack_room: u32,
    pub selection: &'inputs Selection,
    pub specs: &'inputs [Spec],
}

/// Where one image's peaks are kept, and the key they must have.
pub struct Kept {
    file: PathBuf,
    key: String,
    shown: String,
}

/// The file's contents.
#[derive(Deserialize)]
struct Saved {
    key: String,
    peaks: Peaks,
}

/// The same, to write.
#[derive(Serialize)]
struct Saving<'saved> {
    key: &'saved str,
    peaks: &'saved Peaks,
}

impl Kept {
    pub fn new(project: &Project, image: &Path, inputs: &Inputs) -> Result<Kept> {
        let name = image
            .file_name()
            .map_or_else(|| "image".into(), |name| name.to_string_lossy());
        let file = project
            .build_dir()
            .join("peaks")
            .join(format!("{name}.json"));
        Ok(Kept {
            shown: project.show(&file),
            key: key(inputs)?,
            file,
        })
    }

    /// The peaks kept, when their key is this one.
    pub fn read(&self) -> Option<Peaks> {
        let text = fs::read(&self.file).ok()?;
        let saved: Saved = serde_json::from_slice(&text).ok()?;
        if saved.key != self.key {
            return None;
        }
        eprintln!(
            "measuring the peaks: nothing changed, the last measure's ({})",
            self.shown
        );
        Some(saved.peaks)
    }

    /// Keeps `peaks` for the next measure; a cache that cannot be written
    /// only means the next measure runs again.
    pub fn write(&self, peaks: &Peaks) {
        let saved = Saving {
            key: &self.key,
            peaks,
        };
        if let (Some(folder), Ok(text)) = (self.file.parent(), serde_json::to_vec(&saved)) {
            let _ = fs::create_dir_all(folder).and_then(|()| fs::write(&self.file, text));
        }
    }
}

/// A SHA-256 of everything the peaks come from, each piece named and sized
/// so no two sets of inputs read the same.
pub(super) fn key(inputs: &Inputs) -> Result<String> {
    let mut hasher = Sha256::new();
    let mut feed = |name: &str, bytes: &[u8]| {
        hasher.update(name.as_bytes());
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(bytes);
    };
    feed("dsn", env!("CARGO_PKG_VERSION").as_bytes());
    feed("runtime", player::version().as_bytes());
    let program = std::env::current_exe().context("where this dsn is")?;
    feed("program", &read(&program)?);
    feed("image", &read(inputs.image)?);
    match inputs.labels {
        Some(labels) => feed("labels", &read(labels)?),
        None => feed("no labels", &[]),
    }
    let paint = inputs.paint;
    let numbers = format!(
        "{} {} {} {:?} {}",
        paint.heap_start, paint.heap_length, paint.stack_start, inputs.heap_room, inputs.stack_room
    );
    feed("memory", numbers.as_bytes());
    feed("selection", &serde_json::to_vec(inputs.selection)?);
    let root = inputs.root.to_string_lossy();
    for spec in inputs.specs {
        feed("scenarios", spec.path.as_bytes());
        feed("text", &read(Path::new(&spec.path))?);
        if !spec.manifest.is_empty() {
            // As the walks name it (the engine's join).
            let manifest = format!("{root}/{}", spec.manifest);
            feed("manifest", &fs::read(&manifest).unwrap_or_default());
        }
        let base = Path::new(&spec.path).parent().unwrap_or(Path::new("."));
        for walk in &spec.walks {
            let folders = walk.fs.split(',').chain([walk.net.as_str()]);
            for folder in folders.filter(|name| !name.is_empty() && *name != "empty") {
                feed("folder", folder.as_bytes());
                folder_tree(&base.join(folder), &mut feed);
            }
        }
    }
    Ok(hex(&hasher.finalize()))
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("cannot read {}", path.display()))
}

/// Every file under `folder`, in name order, with its path from it.
fn folder_tree(folder: &Path, feed: &mut impl FnMut(&str, &[u8])) {
    let mut entries: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    entries.sort();
    for path in entries {
        feed("entry", path.to_string_lossy().as_bytes());
        if path.is_dir() {
            folder_tree(&path, feed);
        } else {
            feed("bytes", &fs::read(&path).unwrap_or_default());
        }
    }
}
