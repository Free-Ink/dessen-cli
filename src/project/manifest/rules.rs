//! What `dsn check` holds a manifest to.

use std::path::Path;

use serde_json::{Map, Value};

use crate::findings::Findings;
use crate::project::manifest::{REQUIREMENTS, SCHEMA_KEY, icon, store};

/// Every key a manifest may have.
pub const KEYS: [&str; 10] = [
    "title",
    "description",
    "requires",
    "home",
    "id",
    "version",
    "website",
    "authors",
    "contributors",
    "icon",
];

/// The screen standards' longest one-line label.
pub(super) const LONGEST_TITLE: usize = 36;

/// Words Title Case leaves in lower case, unless they come first.
pub(super) const MINOR_WORDS: [&str; 15] = [
    "a", "an", "and", "as", "at", "but", "by", "for", "in", "nor", "of", "on", "or", "the", "to",
];

/// Checks a manifest's text, as the firmware, the menu and a store will read
/// it; `folder` is where it is, with its icon.
pub fn check(name: &str, text: &str, folder: &Path, findings: &mut Findings) {
    let entries = match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(entries)) => entries,
        Ok(_) => {
            findings.error(
                format!("{name} is not a JSON object"),
                r#"write it as { "title": "…", "description": "…" }"#,
            );
            return;
        }
        Err(problem) => {
            findings.error(
                format!("{name} is not valid JSON: {problem}"),
                "the firmware cannot list the app without it",
            );
            return;
        }
    };
    check_title(name, &entries, findings);
    check_description(name, &entries, findings);
    check_requires(name, &entries, findings);
    match entries.get("home") {
        None | Some(Value::Bool(_)) => {}
        Some(_) => findings.error(
            format!("{name}: \"home\" is not true or false"),
            "true makes the app offered as the reader's Home screen",
        ),
    }
    store::check(name, &entries, findings);
    icon::check(name, &entries, folder, findings);
    match entries.get(SCHEMA_KEY) {
        None | Some(Value::String(_)) => {}
        Some(_) => findings.warn(
            format!("{name}: \"{SCHEMA_KEY}\" is not a string"),
            "an editor reads it as the address of the manifest's JSON Schema",
        ),
    }
    for key in entries.keys() {
        if !KEYS.contains(&key.as_str()) && key != SCHEMA_KEY {
            findings.warn(
                format!("{name}: \"{key}\" is not a manifest key"),
                format!("the keys are {}", KEYS.join(", ")),
            );
        }
    }
}

pub(super) fn check_title(name: &str, entries: &Map<String, Value>, findings: &mut Findings) {
    let Some(title) = entries.get("title").and_then(Value::as_str) else {
        findings.error(
            format!("{name} has no \"title\""),
            "the menu lists the app by its title",
        );
        return;
    };
    let characters = title.chars().count();
    if title.trim().is_empty() {
        findings.error(
            format!("{name}: the title is empty"),
            "the menu lists the app by its title",
        );
    } else if characters > LONGEST_TITLE {
        findings.warn(
            format!("{name}: the title is {characters} characters long"),
            format!(
                "a one-line label is at most about {LONGEST_TITLE} (dessen's screen standards)"
            ),
        );
    } else if let Some(word) = lower_case_word(title) {
        findings.warn(
            format!("{name}: \"{title}\" is not in Title Case (\"{word}\")"),
            "titles are in Title Case (dessen's screen standards): Next Shelf",
        );
    } else {
        findings.good(format!("{name}: title \"{title}\""));
    }
}

/// The first word Title Case would capitalize that is not.
pub(super) fn lower_case_word(title: &str) -> Option<&str> {
    title
        .split_whitespace()
        .enumerate()
        .find_map(|(index, word)| {
            let starts_lower = word.chars().next().is_some_and(char::is_lowercase);
            let minor = index > 0 && MINOR_WORDS.contains(&word);
            (starts_lower && !minor).then_some(word)
        })
}

pub(super) fn check_description(name: &str, entries: &Map<String, Value>, findings: &mut Findings) {
    match entries.get("description") {
        Some(Value::String(text)) if !text.trim().is_empty() => {}
        Some(Value::String(_)) | None => findings.warn(
            format!("{name} has no description"),
            "the menu shows it under the title: say what the app is for",
        ),
        Some(_) => findings.error(
            format!("{name}: \"description\" is not a string"),
            "the menu shows it under the title",
        ),
    }
}

pub(super) fn check_requires(name: &str, entries: &Map<String, Value>, findings: &mut Findings) {
    let Some(requires) = entries.get("requires") else {
        return;
    };
    let Some(words) = requires.as_array() else {
        findings.error(
            format!("{name}: \"requires\" is not a list"),
            r#"write it as "requires": ["touch"]"#,
        );
        return;
    };
    for word in words {
        match word.as_str() {
            Some(known) if REQUIREMENTS.contains(&known) => {}
            _ => findings.error(
                format!("{name}: \"requires\" names {word}"),
                format!(
                    "a firmware treats an app that needs what it does not know as not runnable; \
                     the words are {}",
                    REQUIREMENTS.join(", ")
                ),
            ),
        }
    }
    let names = |word: &str| words.iter().any(|entry| entry == word);
    if names("touch") && names("buttons") {
        findings.warn(
            format!("{name} requires both touch and buttons"),
            "only boards with both can run it; an app with a touch path and a button path needs neither",
        );
    }
}
