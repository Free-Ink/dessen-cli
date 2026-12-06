//! Writing goldens: what a run drew, under the rules for when a golden may
//! change, and the files that list them.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::testing::goldens::{Drawn, Entry, Goldens, INDEX, VERSION};

impl Goldens {
    /// Writes the screens of the walks in `order`: the ones drawn now where
    /// there was none (or with update), the recorded ones otherwise. Only with
    /// update is a walk no longer in `order` dropped and a file no walk ends on
    /// removed. Stamps them `dessen <version>` when it writes a new screen or updates.
    pub fn save(&mut self, order: &[String], update: bool, version: &str) -> std::io::Result<()> {
        if self.fresh.is_empty() {
            return Ok(());
        }
        let mut order: Vec<String> = order.to_vec();
        if !update {
            let mut all: Vec<String> = self.index.iter().map(|entry| entry.walk.clone()).collect();
            for walk in order {
                if !all.contains(&walk) {
                    all.push(walk);
                }
            }
            order = all;
        }
        let mut drawn: Vec<(String, Drawn)> = Vec::new();
        let mut wrote_new = false;
        for walk in &order {
            let old = self.screen(walk);
            match (self.drawn_now(walk), old) {
                (Some(now), old) if update || old.is_none() => {
                    wrote_new |= old.is_none();
                    drawn.push((walk.clone(), now.clone()));
                }
                (_, Some(old)) => drawn.push((walk.clone(), old)),
                _ => {}
            }
        }
        // Each distinct picture and elements once, named after the first walk on it.
        let mut names: Vec<(usize, String)> = Vec::new();
        let mut index = Vec::new();
        for (position, (walk, screen)) in drawn.iter().enumerate() {
            let seen = names.iter().rev().find(|(first, _)| {
                drawn[*first].1.png == screen.png && drawn[*first].1.elements == screen.elements
            });
            let name = if let Some((_, name)) = seen {
                name.clone()
            } else {
                names.push((position, walk.clone()));
                walk.clone()
            };
            index.push(Entry {
                walk: walk.clone(),
                screen: name,
                ending: screen.ending.clone(),
            });
        }
        fs::create_dir_all(&self.dir)?;
        let mut keep: BTreeSet<String> = [INDEX.to_string()].into();
        for (first, name) in &names {
            let screen = &drawn[*first].1;
            keep.insert(format!("{name}.png"));
            keep.insert(format!("{name}.elements"));
            write_if_changed(&self.dir.join(format!("{name}.png")), &screen.png)?;
            write_if_changed(
                &self.dir.join(format!("{name}.elements")),
                screen.elements.as_bytes(),
            )?;
        }
        let mut text = String::new();
        for entry in &index {
            let _ = writeln!(text, "{} {} {}", entry.walk, entry.screen, entry.ending);
        }
        write_if_changed(&self.dir.join(INDEX), text.as_bytes())?;
        if update || wrote_new {
            self.drawn_by = format!("dessen {version}");
            write_if_changed(
                &self.dir.join(VERSION),
                format!("{}\n", self.drawn_by).as_bytes(),
            )?;
        }
        if update {
            for file in fs::read_dir(&self.dir)? {
                let name = file?.file_name().to_string_lossy().into_owned();
                let ours = [".png", ".elements", ".trace"]
                    .iter()
                    .any(|extension| name.ends_with(extension));
                if ours && !keep.contains(&name) {
                    fs::remove_file(self.dir.join(&name))?;
                }
            }
        }
        self.index = index;
        Ok(())
    }
}

fn write_if_changed(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if fs::read(path).is_ok_and(|old| old == data) {
        return Ok(());
    }
    fs::write(path, data)
}
