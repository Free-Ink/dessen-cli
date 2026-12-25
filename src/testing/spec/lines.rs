//! The lines of a scenario file, one at a time: a setting, a walk and its
//! words, or a check.

use std::collections::{BTreeMap, BTreeSet};

use crate::testing::checks::{ALWAYS, STANDARDS};
use crate::testing::intent::parse::parse_check;
use crate::testing::spec::{Spec, Walk};
use crate::testing::text::repr::repr;
use crate::testing::text::split::shell_split;

pub(super) const BLANKS: &[char] = &[' ', '\t', '\r', '\n'];

/// The settings a scenario file may give before its walks: the parser takes
/// these alone, so a new one is added here (and to docs/configuration.md).
pub const SETTINGS: [&str; 6] = ["app", "manifest", "board", "sizes", "standards", "coverage"];

/// The options a walk may give after its name: the parser takes these
/// alone, so a new one is added here (and to docs/configuration.md).
pub const WALK_OPTIONS: [&str; 8] = [
    "expect", "board", "sizes", "fs", "net", "covers", "pushed", "skip",
];

/// `<width>x<height>`, each 1 to 32767.
pub fn parse_size(size: &str) -> Option<(i32, i32)> {
    let (width, height) = size.split_once('x')?;
    let (width, height): (i32, i32) = (width.parse().ok()?, height.parse().ok()?);
    ((1..32768).contains(&width) && (1..32768).contains(&height)).then_some((width, height))
}

fn valid_event(event: &str) -> bool {
    if event.is_empty() {
        return false;
    }
    if event.starts_with('@') || event.starts_with("type:") {
        return true;
    }
    if (event.starts_with('t') || event.starts_with('T')) && event.contains(',') {
        return true;
    }
    event.chars().all(|key| "cbpn^v<>".contains(key))
}

fn joined(names: &BTreeSet<String>) -> String {
    let items: Vec<String> = names.iter().map(|name| repr(name)).collect();
    format!("[{}]", items.join(", "))
}

fn known_check(name: &str) -> bool {
    ALWAYS
        .iter()
        .chain(STANDARDS.iter())
        .any(|(known, _)| *known == name)
}

fn read_walk(spec: &mut Spec, rest: &str) -> Result<(), String> {
    let (head, tail) = rest.split_once(" :").unwrap_or((rest, ""));
    let (Some(head_words), Some(events)) = (shell_split(head), shell_split(tail)) else {
        return Err("unbalanced quotes".into());
    };
    let Some(name) = head_words.first() else {
        return Err("a walk without a name".into());
    };
    let mut options: BTreeMap<String, String> = BTreeMap::new();
    for word in &head_words[1..] {
        let (key, value) = word.split_once('=').unwrap_or((word, ""));
        options.insert(key.to_string(), value.to_string());
    }
    let unknown: BTreeSet<String> = options
        .keys()
        .filter(|key| !WALK_OPTIONS.contains(&key.as_str()))
        .cloned()
        .collect();
    if !unknown.is_empty() {
        return Err(format!("{name}: unknown options {}", joined(&unknown)));
    }
    let mut walk = Walk {
        name: name.clone(),
        ..Walk::default()
    };
    walk.board = options
        .remove("board")
        .unwrap_or_else(|| spec.board.clone());
    walk.fs = options.remove("fs").unwrap_or_default();
    walk.net = options.remove("net").unwrap_or_default();
    walk.covers = options.remove("covers").is_some();
    walk.pushed = options.remove("pushed").is_some();
    walk.sizes = match options.remove("sizes") {
        Some(sizes) => sizes.split(',').map(String::from).collect(),
        None => spec.sizes.clone(),
    };
    if let Some(skip) = options.remove("skip") {
        walk.skip = skip
            .split(',')
            .filter(|name| !name.is_empty())
            .map(String::from)
            .collect();
    }
    walk.expect = options.remove("expect").unwrap_or_default();
    if !options.is_empty() {
        let keys: BTreeSet<String> = options.into_keys().collect();
        return Err(format!("{}: unknown options {}", walk.name, joined(&keys)));
    }
    let unknown: BTreeSet<String> = walk
        .skip
        .iter()
        .filter(|name| !known_check(name))
        .cloned()
        .collect();
    if !unknown.is_empty() {
        return Err(format!(
            "{}: unknown checks to skip {}",
            walk.name,
            joined(&unknown)
        ));
    }
    if !["touch", "buttons", "both"].contains(&walk.board.as_str()) {
        return Err(format!("{}: board is touch, buttons or both", walk.name));
    }
    let mut folders: Vec<&str> = Vec::new();
    if !walk.fs.is_empty() {
        folders.extend(walk.fs.split(','));
    }
    if !walk.net.is_empty() {
        folders.push(&walk.net);
    }
    if let Some(bad) = folders
        .iter()
        .find(|folder| folder.is_empty() || folder.starts_with('/'))
    {
        return Err(format!(
            "{}: fs= and net= name folders beside the scenario file, not {bad:?}",
            walk.name
        ));
    }
    if let Some(bad) = walk.sizes.iter().find(|size| parse_size(size).is_none()) {
        return Err(format!(
            "{}: a size is <width>x<height>, not {bad}",
            walk.name
        ));
    }
    if let Some(bad) = events.iter().find(|event| !valid_event(event)) {
        return Err(format!("unknown event {bad}"));
    }
    walk.events = events;
    spec.walks.push(walk);
    Ok(())
}

pub(super) fn read_line(spec: &mut Spec, line: &str) -> Result<(), String> {
    if let Some(rest) = line.strip_prefix("walk ") {
        return read_walk(spec, rest);
    }
    if let Some(rest) = line.strip_prefix("check ") {
        let Some(walk) = spec.walks.last_mut() else {
            return Err("a check belongs under a walk".into());
        };
        walk.checks
            .push(parse_check(rest).map_err(|problem| format!("check {rest}: {problem}"))?);
        return Ok(());
    }
    let (key, value) = line.split_once('=').unwrap_or((line, ""));
    let (key, value) = (key.trim_matches(BLANKS), value.trim_matches(BLANKS));
    let words = || {
        value
            .split(' ')
            .map(|word| word.trim_matches(BLANKS))
            .filter(|word| !word.is_empty())
            .map(String::from)
            .collect()
    };
    match key {
        _ if !SETTINGS.contains(&key) => return Err(format!("unknown setting {key}")),
        "app" => spec.app = value.into(),
        "manifest" => spec.manifest = value.into(),
        "board" => spec.board = value.into(),
        "sizes" => spec.sizes = words(),
        "standards" => spec.standards = words(),
        "coverage" => {
            if value != "full" && value != "report" {
                return Err(format!("coverage is full or report, not {value}"));
            }
            spec.full_coverage = value == "full";
        }
        _ => return Err(format!("unknown setting {key}")),
    }
    Ok(())
}
