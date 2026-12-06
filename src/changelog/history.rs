//! What git says about a range of history: the commits on its main line, and
//! for each merge, who wrote the commits it brought in.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::changelog::Person;

/// Separates a commit's fields, and commits, in `git log`'s output.
const FIELD: char = '\u{1f}';
const RECORD: char = '\u{1e}';

/// One commit on the main line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Commit {
    pub sha: String,
    pub subject: String,
    pub body: String,
    pub author: Person,
    /// For a merge: the commits it brought in, oldest first.
    pub merged: Vec<Commit>,
}

/// The main line's commits after `from` up to `to`, oldest first (all of
/// them up to `to` without `from`).
pub fn commits(folder: &Path, from: Option<&str>, to: &str) -> Result<Vec<Commit>> {
    let range = from.map_or_else(|| to.to_string(), |from| format!("{from}..{to}"));
    let mut commits = Vec::new();
    for (parents, commit) in log(folder, &["--first-parent", &range])? {
        let mut commit = commit;
        if let [first, second, ..] = parents.as_slice() {
            commit.merged = log(folder, &["--no-merges", &format!("{first}..{second}")])?
                .into_iter()
                .map(|(_, merged)| merged)
                .collect();
        }
        commits.push(commit);
    }
    Ok(commits)
}

/// The tag on `to`, if it has one: a release's name.
pub fn tag_at(folder: &Path, to: &str) -> Result<Option<String>> {
    let tags = git(
        folder,
        &["tag", "--points-at", to, "--sort=-version:refname"],
    )?;
    Ok(tags.lines().next().map(str::to_string))
}

/// The newest tag behind `to` other than `except`: where the release starts.
pub fn tag_before(folder: &Path, to: &str, except: Option<&str>) -> Result<Option<String>> {
    let tags = git(folder, &["tag", "--merged", to, "--sort=-version:refname"])?;
    let at_to = git(folder, &["tag", "--points-at", to])?;
    Ok(tags
        .lines()
        .find(|tag| Some(*tag) != except && !at_to.lines().any(|here| here == *tag))
        .map(str::to_string))
}

/// The day `to` was committed, as 2026-12-06.
pub fn date_of(folder: &Path, to: &str) -> Result<String> {
    Ok(git(folder, &["log", "-1", "--format=%cs", to])?
        .trim()
        .to_string())
}

/// The commit `reference` names, as a full SHA: GitHub knows no `HEAD`.
pub fn sha_of(folder: &Path, reference: &str) -> Result<String> {
    Ok(
        git(folder, &["rev-parse", &format!("{reference}^{{commit}}")])?
            .trim()
            .to_string(),
    )
}

/// Where `origin` is, if the repository has one.
pub fn origin(folder: &Path) -> Option<String> {
    git(folder, &["remote", "get-url", "origin"])
        .ok()
        .map(|url| url.trim().to_string())
}

/// `git log` in `folder`, each commit with its parents.
fn log(folder: &Path, arguments: &[&str]) -> Result<Vec<(Vec<String>, Commit)>> {
    let format = format!("--format=%H{FIELD}%P{FIELD}%an{FIELD}%ae{FIELD}%s{FIELD}%b{RECORD}");
    let mut all = vec!["log", "--reverse", &format];
    all.extend(arguments);
    let output = git(folder, &all)?;
    Ok(output
        .split(RECORD)
        .filter(|record| !record.trim().is_empty())
        .map(|record| {
            let mut fields = record.trim_start_matches('\n').split(FIELD);
            let mut field = || fields.next().unwrap_or_default().to_string();
            let sha = field();
            let parents = field().split_whitespace().map(str::to_string).collect();
            let author = Person {
                name: field(),
                email: field(),
                login: None,
            };
            let subject = field();
            let body = field().trim().to_string();
            (
                parents,
                Commit {
                    sha,
                    subject,
                    body,
                    author,
                    merged: Vec::new(),
                },
            )
        })
        .collect())
}

fn git(folder: &Path, arguments: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .output()
        .context("cannot run git: is it installed?")?;
    if !output.status.success() {
        bail!(
            "git {}: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    String::from_utf8(output.stdout).context("git wrote something that is not UTF-8")
}
