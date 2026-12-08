//! `dsn report --against REPORT.json`: what moved since a report saved
//! with `dsn report --json` (with `--by`, crates and folders too): the
//! sections, the crates, the source folders and the largest functions and
//! data, each by how much it grew or shrank.

pub mod text;

use serde::Serialize;
use serde_json::Value;

/// The sections compared, as the footprint names them, and as shown.
pub const SECTIONS: [(&str, &str); 7] = [
    ("memory", "asks"),
    ("image", "image"),
    ("code", "code"),
    ("constants", "constants"),
    ("data", "data"),
    ("zeroed", "zeroed"),
    ("stack", "stack"),
];

/// What moved between two reports.
#[derive(Serialize, Default, Debug, PartialEq, Eq)]
pub struct Movement {
    pub sections: Vec<Change>,
    /// Empty when either report was made without `--by`.
    pub crates: Vec<Change>,
    pub folders: Vec<Change>,
    /// The largest functions and data both reports list.
    pub symbols: Vec<Change>,
    /// Among the largest now, not before: new, or grown into the list.
    pub entered: Vec<Listed>,
    /// Among the largest before, not now: gone, or shrunk out of the list.
    pub left: Vec<Listed>,
    /// Whether both reports had attribution to compare.
    pub attributed: bool,
}

/// A function or data among the largest of one report only.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub name: String,
    pub size: u64,
}

/// One thing's bytes before and after; 0 when a report does not have it.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub name: String,
    pub before: u64,
    pub after: u64,
}

impl Change {
    /// How much it grew: negative when it shrank.
    pub fn growth(&self) -> i64 {
        i64::try_from(self.after).unwrap_or(i64::MAX)
            - i64::try_from(self.before).unwrap_or(i64::MAX)
    }
}

/// What moved from `before` to `after`, both `dsn report --json` documents;
/// only what changed, the largest movement first.
pub fn compare(before: &Value, after: &Value) -> Movement {
    let sections = SECTIONS
        .iter()
        .map(|(key, name)| Change {
            name: (*name).to_string(),
            before: number(&before["footprint"][key]),
            after: number(&after["footprint"][key]),
        })
        .filter(|change| change.growth() != 0)
        .collect();
    let attributed = before["attribution"].is_object() && after["attribution"].is_object();
    let shares = |key: &str| {
        if attributed {
            changes(
                &entries(&before["attribution"][key], "bytes"),
                &entries(&after["attribution"][key], "bytes"),
            )
        } else {
            Vec::new()
        }
    };
    let (mut old, mut new) = (
        entries(&before["footprint"]["largest"], "size"),
        entries(&after["footprint"]["largest"], "size"),
    );
    // Each lists its --top largest, largest first: compare as many of each.
    let listed = old.len().min(new.len());
    old.truncate(listed);
    new.truncate(listed);
    let only = |list: &[(String, u64)], other: &[(String, u64)]| -> Vec<Listed> {
        list.iter()
            .filter(|(name, _)| !other.iter().any(|(entry, _)| entry == name))
            .map(|(name, size)| Listed {
                name: name.clone(),
                size: *size,
            })
            .collect()
    };
    let in_both = |list: &[(String, u64)], other: &[(String, u64)]| -> Vec<(String, u64)> {
        list.iter()
            .filter(|(name, _)| other.iter().any(|(entry, _)| entry == name))
            .cloned()
            .collect()
    };
    Movement {
        sections,
        crates: shares("crates"),
        folders: shares("folders"),
        symbols: changes(&in_both(&old, &new), &in_both(&new, &old)),
        entered: only(&new, &old),
        left: only(&old, &new),
        attributed,
    }
}

/// The largest growth of the memory asked for or of any section, in bytes.
pub fn largest_growth(movement: &Movement) -> i64 {
    movement
        .sections
        .iter()
        .map(Change::growth)
        .max()
        .unwrap_or(0)
}

/// A list of `{name, <size_key>}` as pairs.
fn entries(list: &Value, size_key: &str) -> Vec<(String, u64)> {
    list.as_array().map_or_else(Vec::new, |items| {
        items
            .iter()
            .filter_map(|item| Some((item["name"].as_str()?.to_string(), number(&item[size_key]))))
            .collect()
    })
}

/// Two lists' entries by name, those that changed, the largest movement
/// first; a name one list lacks counts 0 there.
fn changes(old: &[(String, u64)], new: &[(String, u64)]) -> Vec<Change> {
    let mut names: Vec<&String> = old.iter().chain(new.iter()).map(|(name, _)| name).collect();
    names.sort();
    names.dedup();
    let size_in = |list: &[(String, u64)], name: &str| {
        list.iter()
            .filter(|(entry, _)| entry == name)
            .map(|(_, size)| size)
            .sum()
    };
    let mut moved: Vec<Change> = names
        .into_iter()
        .map(|name| Change {
            name: name.clone(),
            before: size_in(old, name),
            after: size_in(new, name),
        })
        .filter(|change| change.growth() != 0)
        .collect();
    moved.sort_by(|left, right| {
        right
            .growth()
            .abs()
            .cmp(&left.growth().abs())
            .then(left.name.cmp(&right.name))
    });
    moved
}

fn number(value: &Value) -> u64 {
    value.as_u64().unwrap_or(0)
}

#[cfg(test)]
mod tests;
