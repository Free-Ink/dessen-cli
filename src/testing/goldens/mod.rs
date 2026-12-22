//! One app's goldens at one golden size: `<screen>.png` and `<screen>.elements`
//! for each screen a walk ends on, `walks.txt` (walk, screen, ending), and
//! `version`, the dessen that drew them. At 480x800 the files have these
//! names; at any other size they sit beside them with the size before the
//! extension: `<screen>@552x768.png`, `walks@552x768.txt`, `version@552x768`.
//!
//! The save rules keep a run from destroying work: without update nothing is
//! ever removed and a recorded screen is never replaced; a run that drew
//! nothing at this size writes nothing at all.

use std::fs;
use std::path::{Path, PathBuf};

use crate::testing::engine::options::GOLDEN_SIZE;
use crate::testing::spec::lines::parse_size;

const INDEX: &str = "walks";
const VERSION: &str = "version";

/// What a golden file's name carries before its extension at `size`:
/// nothing at 480x800, `@<size>` at any other.
pub fn size_suffix(size: &str) -> String {
    if size == GOLDEN_SIZE {
        String::new()
    } else {
        format!("@{size}")
    }
}

/// The size a golden file's name says it is of: 480x800 unless its stem
/// ends in `@<size>`.
fn size_of_file(name: &str) -> &str {
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    match stem.rsplit_once('@') {
        Some((_, size)) if parse_size(size).is_some() => size,
        _ => GOLDEN_SIZE,
    }
}

/// What a walk drew on its last screen, as a golden keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    pub png: Vec<u8>,
    pub elements: String,
    pub ending: String,
}

/// A line of walks.txt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub walk: String,
    pub screen: String,
    pub ending: String,
}

/// One app's goldens at one size: a picture and its elements for each screen
/// a walk ends on, stored once however many walks end there and named after
/// the first.
pub struct Goldens {
    dir: PathBuf,
    /// The size they are of, as a scenario file writes it (`480x800`).
    size: String,
    /// Who drew them, from `<app>/version` (`dessen 0.1.0`); empty for goldens
    /// older than the stamp.
    pub drawn_by: String,
    /// walks.txt, in order.
    pub index: Vec<Entry>,
    /// What each walk drew now, in the order the walks ran.
    pub fresh: Vec<(String, Drawn)>,
}

/// The screen a walk with no golden of its own ends on, by what it drew now.
#[derive(Debug, PartialEq, Eq)]
pub enum Shared {
    /// A screen already among the goldens.
    Recorded(String),
    /// The screen an earlier walk of this run drew first, saved under its name.
    ThisRun(String),
}

impl Goldens {
    /// The goldens of `app` at `size` in `golden_root`; none yet when its
    /// files are not there.
    pub fn open(golden_root: &Path, app: &str, size: &str) -> Self {
        let dir = golden_root.join(app);
        let suffix = size_suffix(size);
        let drawn_by = fs::read_to_string(dir.join(format!("{VERSION}{suffix}")))
            .map_or_default(|stamp| stamp.trim_end_matches(['\n', '\r', ' ']).to_string());
        let mut index: Vec<Entry> = Vec::new();
        for line in fs::read_to_string(dir.join(format!("{INDEX}{suffix}.txt")))
            .unwrap_or_default()
            .lines()
        {
            let mut parts = line.splitn(3, ' ');
            let walk = parts.next().unwrap_or("").to_string();
            let entry = Entry {
                walk,
                screen: parts.next().unwrap_or("").to_string(),
                ending: parts.next().unwrap_or("").to_string(),
            };
            if entry.walk.is_empty() {
                continue;
            }
            match index
                .iter_mut()
                .find(|recorded| recorded.walk == entry.walk)
            {
                Some(old) => *old = entry,
                None => index.push(entry),
            }
        }
        Goldens {
            dir,
            size: size.to_string(),
            drawn_by,
            index,
            fresh: Vec::new(),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The size they are of.
    pub fn size(&self) -> &str {
        &self.size
    }

    /// The file of `screen`'s picture or elements (`extension`) at this size.
    pub fn file(&self, screen: &str, extension: &str) -> PathBuf {
        self.dir
            .join(format!("{screen}{}.{extension}", size_suffix(&self.size)))
    }

    /// Whether the file named `name` in the folder is one of this size's.
    fn holds(&self, name: &str) -> bool {
        size_of_file(name) == self.size
    }

    pub fn find(&self, walk: &str) -> Option<&Entry> {
        self.index.iter().find(|entry| entry.walk == walk)
    }

    /// What `walk` ended on when its golden was recorded; `None` when none was.
    pub fn screen(&self, walk: &str) -> Option<Drawn> {
        let entry = self.find(walk)?;
        let png = fs::read(self.file(&entry.screen, "png")).ok()?;
        let elements = fs::read(self.file(&entry.screen, "elements")).ok()?;
        Some(Drawn {
            png,
            elements: String::from_utf8_lossy(&elements).into_owned(),
            ending: entry.ending.clone(),
        })
    }

    /// Keeps what `walk` drew now, in place of what it drew before.
    pub fn record(&mut self, walk: &str, drawn: Drawn) {
        match self.fresh.iter_mut().find(|(name, _)| name == walk) {
            Some((_, kept)) => *kept = drawn,
            None => self.fresh.push((walk.to_string(), drawn)),
        }
    }

    /// What `walk` drew now, if it ran at this size.
    pub fn drawn_now(&self, walk: &str) -> Option<&Drawn> {
        self.fresh
            .iter()
            .find_map(|(name, drawn)| (name == walk).then_some(drawn))
    }

    /// Where `walk`, with no golden of its own, ends: on a recorded screen
    /// with `drawn`'s picture and elements, or on the screen an earlier walk
    /// of this run drew first. Saving names them so; this says it before.
    pub fn shared(&self, walk: &str, drawn: &Drawn) -> Option<Shared> {
        if let Some(screen) = self.known(drawn) {
            return Some(Shared::Recorded(screen));
        }
        self.fresh
            .iter()
            .take_while(|(earlier, _)| earlier != walk)
            .find(|(earlier, now)| {
                self.find(earlier).is_none()
                    && now.png == drawn.png
                    && now.elements == drawn.elements
            })
            .map(|(earlier, _)| Shared::ThisRun(earlier.clone()))
    }

    /// The screen `walk` ends on, as the goldens name it once saved: its
    /// recorded one, else the one it shares, else its own name.
    pub fn screen_name(&self, walk: &str) -> String {
        if let Some(entry) = self.find(walk) {
            return entry.screen.clone();
        }
        match self
            .drawn_now(walk)
            .and_then(|drawn| self.shared(walk, drawn))
        {
            Some(Shared::Recorded(screen) | Shared::ThisRun(screen)) => screen,
            None => walk.to_string(),
        }
    }

    /// The screen that already has `drawn`'s picture and elements, if any.
    pub fn known(&self, drawn: &Drawn) -> Option<String> {
        self.index.iter().find_map(|entry| {
            let old = self.screen(&entry.walk)?;
            (old.png == drawn.png && old.elements == drawn.elements).then(|| entry.screen.clone())
        })
    }
}

pub mod saving;

#[cfg(test)]
mod tests;
