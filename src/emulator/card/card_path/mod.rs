//! A path on the card, like `/plugins/hello/app.bin`: absolute, `/`-separated,
//! and only names FAT can hold.

use crate::emulator::card::error::CardError;

/// Characters a FAT long name cannot hold (besides control characters).
const FORBIDDEN: &[char] = &['"', '*', ':', '<', '>', '?', '\\', '|'];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardPath {
    names: Vec<String>,
}

impl CardPath {
    pub fn parse(text: &str) -> Result<Self, CardError> {
        let invalid = || CardError::InvalidPath(text.to_owned());
        let relative = text.strip_prefix('/').ok_or_else(invalid)?;
        let names: Vec<String> = relative.split('/').map(str::to_owned).collect();
        if names.iter().all(|name| is_valid_name(name)) {
            Ok(Self { names })
        } else {
            Err(invalid())
        }
    }

    /// The folders above the file, outermost first, as fatfs paths.
    pub fn folders(&self) -> impl Iterator<Item = String> + '_ {
        (1..self.names.len()).map(|depth| self.names[..depth].join("/"))
    }

    /// The path for fatfs, which takes paths relative to the root folder.
    pub fn relative(&self) -> String {
        self.names.join("/")
    }

    /// FAT compares names without case, so two paths that differ only in case
    /// are the same file; this key sorts them component by component, which is
    /// the order mksd.py's walk writes a folder's entries in.
    pub fn key(&self) -> Vec<String> {
        self.names.iter().map(|name| name.to_lowercase()).collect()
    }
}

fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name.len() <= 255
        && !name.ends_with(' ')
        && !name.ends_with('.')
        && !name
            .chars()
            .any(|character| character.is_control() || FORBIDDEN.contains(&character))
}

#[cfg(test)]
mod tests;
