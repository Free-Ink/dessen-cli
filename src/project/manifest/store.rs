//! What a store lists an app by: its identifier, version, web page, authors
//! and the people who helped. None of these keys is needed yet; each one
//! present must hold what a store could rely on.

use serde_json::{Map, Value};

use crate::findings::Findings;

/// The longest identifier a store keeps.
const LONGEST_ID: usize = 128;

/// A reverse-DNS identifier, as `org.example.word-game`: two or more parts
/// split by dots, each a lower-case letter followed by lower-case letters,
/// digits, `-` and `_`.
pub fn is_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    id.len() <= LONGEST_ID
        && parts.len() >= 2
        && parts.iter().all(|part| {
            let mut characters = part.chars();
            characters
                .next()
                .is_some_and(|first| first.is_ascii_lowercase())
                && characters.all(|character| {
                    character.is_ascii_lowercase()
                        || character.is_ascii_digit()
                        || character == '-'
                        || character == '_'
                })
        })
}

/// A version as Cargo writes one: `MAJOR.MINOR.PATCH`, maybe with a
/// pre-release after a `-` (`1.0.0-beta.2`).
pub fn is_version(version: &str) -> bool {
    let (release, pre_release) = match version.split_once('-') {
        Some((release, pre_release)) => (release, Some(pre_release)),
        None => (version, None),
    };
    let numbers: Vec<&str> = release.split('.').collect();
    numbers.len() == 3
        && numbers
            .iter()
            .all(|number| !number.is_empty() && number.chars().all(|digit| digit.is_ascii_digit()))
        && pre_release.is_none_or(|words| {
            words.split('.').all(|word| {
                !word.is_empty()
                    && word
                        .chars()
                        .all(|character| character.is_ascii_alphanumeric() || character == '-')
            })
        })
}

/// An address mail can reach: something, `@`, and a domain with a dot.
pub fn is_email(email: &str) -> bool {
    let Some((person, domain)) = email.split_once('@') else {
        return false;
    };
    !person.is_empty()
        && !domain.contains('@')
        && domain
            .split_once('.')
            .is_some_and(|(name, rest)| !name.is_empty() && !rest.is_empty())
        && !domain.ends_with('.')
        && !email.chars().any(char::is_whitespace)
}

/// A web address: `https://` or `http://`, then a host.
pub fn is_website(website: &str) -> bool {
    let Some(rest) = website
        .strip_prefix("https://")
        .or_else(|| website.strip_prefix("http://"))
    else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    !host.is_empty() && !website.chars().any(char::is_whitespace)
}

/// A person as Cargo's `authors` wrote one: `Ana Lima`, or
/// `Ana Lima <ana@example.org>`.
pub fn is_person(person: &str) -> bool {
    let person = person.trim();
    match person.split_once('<') {
        None => !person.is_empty() && !person.contains('>'),
        Some((name, rest)) => rest
            .strip_suffix('>')
            .is_some_and(|email| !name.trim().is_empty() && !name.contains('>') && is_email(email)),
    }
}

pub(super) fn check(name: &str, entries: &Map<String, Value>, findings: &mut Findings) {
    text(name, entries, "id", findings, |id| {
        (!is_id(id)).then(|| {
            (
                format!("{name}: \"{id}\" is not a reverse-DNS identifier"),
                "write it as org.example.word-game: lower-case parts split by dots, \
                 the first ones a domain you own",
            )
        })
    });
    text(name, entries, "version", findings, |version| {
        (!is_version(version)).then(|| {
            (
                format!("{name}: \"{version}\" is not a version"),
                "write it as Cargo does: 1.2.0, or 1.2.0-beta.1",
            )
        })
    });
    text(name, entries, "website", findings, |website| {
        (!is_website(website)).then(|| {
            (
                format!("{name}: \"{website}\" is not a web address"),
                "write it whole: https://example.org",
            )
        })
    });
    people(name, entries, "authors", findings);
    people(name, entries, "contributors", findings);
}

/// `key`, if present, is text; `problem` says what is wrong with the text.
fn text(
    name: &str,
    entries: &Map<String, Value>,
    key: &str,
    findings: &mut Findings,
    problem: impl Fn(&str) -> Option<(String, &'static str)>,
) {
    match entries.get(key) {
        None => {}
        Some(Value::String(text)) if text.trim().is_empty() => findings.error(
            format!("{name}: \"{key}\" is empty"),
            "leave the key out, or fill it in",
        ),
        Some(Value::String(text)) => {
            if let Some((message, hint)) = problem(text) {
                findings.error(message, hint);
            }
        }
        Some(_) => findings.error(
            format!("{name}: \"{key}\" is not a string"),
            "a store reads it as text",
        ),
    }
}

/// `authors` or `contributors`: a list of people, as Cargo's `authors` was.
fn people(name: &str, entries: &Map<String, Value>, key: &str, findings: &mut Findings) {
    const HOW: &str = r#"write each as "Ana Lima <ana@example.org>", or "Ana Lima""#;
    let Some(list) = entries.get(key) else {
        return;
    };
    let Some(people) = list.as_array() else {
        findings.error(
            format!("{name}: \"{key}\" is not a list"),
            format!(r#"write it as "{key}": ["Ana Lima <ana@example.org>"]"#),
        );
        return;
    };
    for person in people {
        match person.as_str() {
            Some(person) if is_person(person) => {}
            _ => findings.error(format!("{name}: \"{key}\" has {person}"), HOW),
        }
    }
}
