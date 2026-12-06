//! `dsn changelog`: what changed in a release and who to thank, from the git
//! history of the current folder's repository (an app's, or any other).

use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Args;

use std::collections::HashMap;

use crate::changelog::github::{logins, repository_of};
use crate::changelog::history::{commits, date_of, origin, sha_of, tag_at, tag_before};
use crate::changelog::{Release, UNRELEASED, changes, insert, section, with_logins};
use crate::github::Client;

#[derive(Args)]
pub struct Arguments {
    /// Where the release starts (not in it): the tag before --to, if not given
    #[arg(long, value_name = "TAG")]
    from: Option<String>,
    /// Where the release ends: a tag, a branch or a commit
    #[arg(long, value_name = "REF", default_value = "HEAD")]
    to: String,
    /// The section's title: the tag on --to, else Unreleased (give the
    /// version to write the section before tagging)
    #[arg(long)]
    title: Option<String>,
    /// Put the section into this file (CHANGELOG.md, if no file is named), in
    /// place of the one with the same title or the Unreleased one; without
    /// it, print the section
    #[arg(long, value_name = "FILE", num_args = 0..=1, default_missing_value = CHANGELOG)]
    write: Option<String>,
    /// A GitHub release's notes: the section CHANGELOG.md has for the
    /// release, as written there, else the one git gives; without the heading
    #[arg(long, conflicts_with = "write")]
    release_notes: bool,
    /// Thank people by name and GitHub's hidden addresses only: do not ask
    /// GitHub who wrote the commits
    #[arg(long)]
    offline: bool,
}

/// The file `--write` and `--release-notes` work on unless told otherwise.
const CHANGELOG: &str = "CHANGELOG.md";

pub fn run(folder: &Path, arguments: Arguments) -> Result<ExitCode> {
    let title = match arguments.title {
        Some(title) => title,
        None => tag_at(folder, &arguments.to)?.unwrap_or_else(|| UNRELEASED.to_string()),
    };
    // A section written by hand is the notes as it is: git has nothing to add.
    if arguments.release_notes
        && let Some(written) = std::fs::read_to_string(folder.join(CHANGELOG))
            .ok()
            .and_then(|document| section(&document, &title))
    {
        print!("{written}");
        return Ok(ExitCode::SUCCESS);
    }
    let from = match arguments.from {
        Some(from) => Some(from),
        None => tag_before(folder, &arguments.to, Some(&title))?,
    };
    let release = Release {
        date: (title != UNRELEASED)
            .then(|| date_of(folder, &arguments.to))
            .transpose()?,
        title,
        changes: {
            let mut found = commits(folder, from.as_deref(), &arguments.to)?;
            let accounts = if arguments.offline {
                HashMap::new()
            } else {
                accounts(folder, from.as_deref(), &arguments.to)
            };
            with_logins(&mut found, &accounts);
            changes(&found)
        },
    };
    if arguments.release_notes {
        print!("{}", release.body());
        return Ok(ExitCode::SUCCESS);
    }
    let Some(file) = arguments.write else {
        print!("{}", release.markdown());
        return Ok(ExitCode::SUCCESS);
    };
    let path = folder.join(&file);
    let document = match std::fs::read_to_string(&path) {
        Ok(document) => document,
        Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(problem) => {
            return Err(problem).with_context(|| format!("cannot read {}", path.display()));
        }
    };
    std::fs::write(&path, insert(&document, &release))
        .with_context(|| format!("cannot write {}", path.display()))?;
    println!(
        "{file}: {}, {} change{} since {}",
        release.title,
        release.changes.len(),
        if release.changes.len() == 1 { "" } else { "s" },
        from.as_deref().unwrap_or("the first commit")
    );
    Ok(ExitCode::SUCCESS)
}

/// The GitHub accounts of the release's authors, by commit, when `origin` is
/// on GitHub and GitHub answers; else none, said on stderr.
fn accounts(folder: &Path, from: Option<&str>, to: &str) -> HashMap<String, String> {
    let Some(repository) = origin(folder).as_deref().and_then(repository_of) else {
        return HashMap::new();
    };
    let asked = || -> Result<HashMap<String, String>> {
        let to = sha_of(folder, to)?;
        let from = from.map(|from| sha_of(folder, from)).transpose()?;
        logins(
            &Client::from_environment(),
            &repository,
            from.as_deref(),
            &to,
        )
    };
    asked().unwrap_or_else(|problem| {
        eprintln!("dsn: GitHub did not say who wrote the commits ({problem:#}): thanking by name");
        HashMap::new()
    })
}
