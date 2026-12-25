//! An app's name, title and type name: what they may be, and one from another.

use anyhow::{Result, ensure};
/// Names the app's struct cannot take: the template's `main.rs` and
/// `screen.rs`, where it lives, already use them.
pub(super) const TAKEN_TYPE_NAMES: [&str; 10] = [
    "App",
    "Count",
    "Counter",
    "Default",
    "Msg",
    "NavigationScreen",
    "Option",
    "Screen",
    "Some",
    "View",
];

/// Names cargo or Rust will not take for a package.
pub(super) const RESERVED_NAMES: [&str; 12] = [
    "alloc", "core", "crate", "dessen", "self", "std", "super", "test", "xpui", "main", "fn", "mod",
];

/// A package name the card, cargo and Rust all accept.
pub fn check_name(name: &str) -> Result<()> {
    let mut characters = name.chars();
    ensure!(
        characters
            .next()
            .is_some_and(|first| first.is_ascii_lowercase()),
        "a name starts with a lower-case letter: {name:?}"
    );
    ensure!(
        characters.all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '_'
                || character == '-'
        }),
        "a name has lower-case letters, digits, - and _ only: {name:?}"
    );
    ensure!(
        name.len() <= 32,
        "a name is at most 32 characters: {name:?}"
    );
    ensure!(
        !RESERVED_NAMES.contains(&name),
        "{name} is taken by Rust or a crate the app uses"
    );
    Ok(())
}

/// A title the menu, the app's code and its scenarios can all hold.
pub fn check_title(title: &str) -> Result<()> {
    ensure!(!title.trim().is_empty(), "the title is empty");
    ensure!(
        !title.contains(['"', '\\']) && !title.chars().any(char::is_control),
        "a title has no quotes, backslashes or control characters"
    );
    Ok(())
}

/// `word-game` → `Word Game`: the title a name suggests.
/// The app name a folder's name gives: lower case, with a - for each run of
/// spaces and other characters a name cannot have (`Word Game` gives
/// `word-game`). None when nothing usable is left.
pub fn name_from_folder(folder: &str) -> Option<String> {
    let mut name = String::new();
    for character in folder.trim().chars() {
        let lower = character.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || lower.is_ascii_digit() || lower == '_' || lower == '-' {
            name.push(lower);
        } else if !name.ends_with('-') {
            name.push('-');
        }
    }
    let name = name
        .trim_start_matches(|character: char| !character.is_ascii_lowercase())
        .trim_end_matches('-')
        .to_string();
    let name: String = name.chars().take(32).collect();
    let name = name.trim_end_matches('-').to_string();
    check_name(&name).is_ok().then_some(name)
}

pub fn title_from(name: &str) -> String {
    name.split(['-', '_'])
        .filter(|word| !word.is_empty())
        .map(capitalized)
        .collect::<Vec<_>>()
        .join(" ")
}

/// `word-game` → `WordGame`: the app's struct.
pub(super) fn type_name(name: &str) -> String {
    let joined: String = name
        .split(['-', '_'])
        .filter(|word| !word.is_empty())
        .map(capitalized)
        .collect();
    if TAKEN_TYPE_NAMES.contains(&joined.as_str()) {
        format!("{joined}App")
    } else {
        joined
    }
}

pub(super) fn capitalized(word: &str) -> String {
    let mut characters = word.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(characters).collect()
    })
}
