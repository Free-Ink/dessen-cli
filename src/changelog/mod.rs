//! `dsn changelog`: a release's section of CHANGELOG.md, from git. A merged
//! pull request is one change, named by its title; a commit straight on the
//! main line is one change, named by its subject. Each change thanks the
//! people who wrote it (and their co-authors): `@someone` when GitHub knows
//! them (github.rs), else by name.

pub mod github;
pub mod history;

use std::collections::HashMap;
use std::fmt::Write;

use crate::changelog::github::login_from_email;
use crate::changelog::history::Commit;

/// Someone who wrote a commit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub email: String,
    /// Their GitHub account, when it is known.
    pub login: Option<String>,
}

impl Person {
    /// How a change thanks them: `@someone`, else their name.
    pub fn label(&self) -> String {
        self.login
            .as_ref()
            .map_or_else(|| self.name.clone(), |login| format!("@{login}"))
    }

    fn is_bot(&self) -> bool {
        self.name.ends_with("[bot]")
            || self
                .login
                .as_ref()
                .is_some_and(|login| login.ends_with("[bot]"))
    }
}

/// Gives each commit's author their GitHub account: from `logins` (by SHA),
/// else from a GitHub address that hides their email.
pub fn with_logins(commits: &mut [Commit], logins: &HashMap<String, String>) {
    for commit in commits {
        commit.author.login = logins
            .get(&commit.sha)
            .cloned()
            .or_else(|| login_from_email(&commit.author.email));
        with_logins(&mut commit.merged, logins);
    }
}

/// One line of a release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub text: String,
    pub people: Vec<Person>,
}

/// A release's section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    /// The tag, or `Unreleased`.
    pub title: String,
    pub date: Option<String>,
    pub changes: Vec<Change>,
}

/// The title of changes not released yet.
pub const UNRELEASED: &str = "Unreleased";

/// What a document starts with when it has no section yet.
pub const HEADING: &str = "# Changelog\n";

/// The changes the main line's commits make, oldest first.
pub fn changes(commits: &[Commit]) -> Vec<Change> {
    let mut found = Vec::new();
    for commit in commits {
        if commit.merged.is_empty() {
            found.push(Change {
                text: commit.subject.clone(),
                people: people_of(commit),
            });
            continue;
        }
        let title = commit
            .body
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty());
        let people: Vec<Person> = commit.merged.iter().flat_map(people_of).collect();
        match (title, pull_request(&commit.subject)) {
            // A pull request: its title, and its number.
            (Some(title), Some(number)) => found.push(Change {
                text: if title.contains(&format!("#{number}")) {
                    title.to_string()
                } else {
                    format!("{title} (#{number})")
                },
                people,
            }),
            (Some(title), None) => found.push(Change {
                text: title.to_string(),
                people,
            }),
            // A pull request with no title in its merge: what it brought in,
            // each with its number.
            (None, Some(number)) => {
                found.extend(changes(&commit.merged).into_iter().map(|change| Change {
                    text: format!("{} (#{number})", change.text),
                    ..change
                }));
            }
            // A merge that says nothing: what it brought in.
            (None, None) => found.extend(changes(&commit.merged)),
        }
    }
    found
}

/// The number in GitHub's `Merge pull request #13 from someone/branch`.
fn pull_request(subject: &str) -> Option<&str> {
    let number = subject.strip_prefix("Merge pull request #")?;
    let number = number.split_whitespace().next()?;
    number
        .chars()
        .all(|digit| digit.is_ascii_digit())
        .then_some(number)
}

/// A commit's author and its `Co-authored-by:` people.
fn people_of(commit: &Commit) -> Vec<Person> {
    let mut people = vec![commit.author.clone()];
    for line in commit.body.lines() {
        let Some((key, person)) = line.split_once(':') else {
            continue;
        };
        if !key.trim().eq_ignore_ascii_case("co-authored-by") {
            continue;
        }
        let person = person.trim();
        let (name, email) = match person.split_once('<') {
            Some((name, email)) => (name.trim(), email.trim_end_matches('>').trim()),
            None => (person, ""),
        };
        if !name.is_empty() {
            people.push(Person {
                name: name.to_string(),
                email: email.to_string(),
                login: login_from_email(email),
            });
        }
    }
    people
}

/// Who a change thanks, once each, in the order they appear; bots are not
/// thanked.
pub fn thanked(people: &[Person]) -> Vec<String> {
    let mut seen: Vec<&Person> = Vec::new();
    for person in people {
        let same = |other: &&Person| {
            other.name == person.name
                || (person.login.is_some() && other.login == person.login)
                || (!person.email.is_empty() && other.email.eq_ignore_ascii_case(&person.email))
        };
        if !person.is_bot() && !seen.iter().any(same) {
            seen.push(person);
        }
    }
    seen.into_iter().map(Person::label).collect()
}

/// `Ana, Bo and Cy`.
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

impl Release {
    /// The section, as CHANGELOG.md keeps it.
    pub fn markdown(&self) -> String {
        let heading = match &self.date {
            Some(date) => format!("## {} ({date})", self.title),
            None => format!("## {}", self.title),
        };
        format!("{heading}\n\n{}", self.body())
    }

    /// The section without its heading: a GitHub release's notes.
    pub fn body(&self) -> String {
        if self.changes.is_empty() {
            return "No changes.\n".to_string();
        }
        let mut text = String::new();
        for change in &self.changes {
            let names = thanked(&change.people);
            if names.is_empty() {
                let _ = writeln!(text, "- {}", change.text);
            } else {
                let _ = writeln!(text, "- {} (Thanks {})", change.text, listed(&names));
            }
        }
        text
    }
}

/// What `document` says under the heading of the release `title`, without
/// the heading; None when it has no such section.
pub fn section(document: &str, title: &str) -> Option<String> {
    let lines: Vec<&str> = document.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.starts_with("## ") && heading_title(line) == title)?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with("## "))
        .map_or(lines.len(), |offset| start + 1 + offset);
    let body = lines[start + 1..end].join("\n");
    Some(format!("{}\n", body.trim()))
}

/// The release a `## ` heading names: `## v1.2.0 (2026-12-06)` names v1.2.0.
fn heading_title(line: &str) -> &str {
    let title = line.trim_start_matches("## ");
    title.split(" (").next().unwrap_or(title).trim()
}

/// `document` with `release`'s section in it: in place of a section with the
/// same title or of the Unreleased one, else above the newest release.
pub fn insert(document: &str, release: &Release) -> String {
    let document = if document.trim().is_empty() {
        HEADING
    } else {
        document
    };
    let section = release.markdown();
    let lines: Vec<&str> = document.lines().collect();
    let is_heading = |line: &str| line.starts_with("## ");
    let replaced = lines.iter().position(|line| {
        is_heading(line) && [release.title.as_str(), UNRELEASED].contains(&heading_title(line))
    });
    let (before, after) = if let Some(start) = replaced {
        let end = lines[start + 1..]
            .iter()
            .position(|line| is_heading(line))
            .map_or(lines.len(), |offset| start + 1 + offset);
        (&lines[..start], &lines[end..])
    } else {
        let at = lines
            .iter()
            .position(|line| is_heading(line))
            .unwrap_or(lines.len());
        (&lines[..at], &lines[at..])
    };
    let mut text = before.join("\n").trim_end().to_string();
    text.push_str("\n\n");
    text.push_str(&section);
    if !after.is_empty() {
        text.push('\n');
        text.push_str(&after.join("\n"));
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests;
