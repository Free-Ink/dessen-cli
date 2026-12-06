//! Who wrote a release's commits, as GitHub knows them: the accounts behind
//! the commits' email addresses, so a change can thank `@someone`.

use std::collections::HashMap;

use anyhow::{Result, bail};
use serde_json::Value;

use crate::github::Client;

/// Commits GitHub gives per page, and the most pages dsn reads.
const PER_PAGE: usize = 100;
const MOST_PAGES: usize = 30;

/// `owner/repository` for a remote on github.com, as git or ssh writes it.
pub fn repository_of(remote: &str) -> Option<String> {
    let path = [
        "https://github.com/",
        "http://github.com/",
        "ssh://git@github.com/",
        "git@github.com:",
    ]
    .iter()
    .find_map(|start| remote.strip_prefix(start))?;
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, repository) = path.split_once('/')?;
    (!owner.is_empty() && !repository.is_empty() && !repository.contains('/'))
        .then(|| format!("{owner}/{repository}"))
}

/// The account in a GitHub address that hides an email:
/// `12345+someone@users.noreply.github.com` is someone's.
pub fn login_from_email(email: &str) -> Option<String> {
    let person = email.strip_suffix("@users.noreply.github.com")?;
    let login = person.split_once('+').map_or(person, |(_, login)| login);
    (!login.is_empty()).then(|| login.to_string())
}

/// Each commit's author's account, by SHA: the commits after `from` up to
/// `to` (both SHAs), or all of them up to `to`.
pub fn logins(
    client: &Client,
    repository: &str,
    from: Option<&str>,
    to: &str,
) -> Result<HashMap<String, String>> {
    let mut found = HashMap::new();
    for page in 1..=MOST_PAGES {
        let path = match from {
            Some(from) => {
                format!("/repos/{repository}/compare/{from}...{to}?per_page={PER_PAGE}&page={page}")
            }
            None => format!("/repos/{repository}/commits?sha={to}&per_page={PER_PAGE}&page={page}"),
        };
        let url = client.url(&path);
        let (status, body) = client.get(&url, "application/vnd.github+json")?;
        if status != 200 {
            bail!("{url}: HTTP {status}");
        }
        let answer: Value = serde_json::from_slice(&body)?;
        let commits = answer
            .get("commits")
            .unwrap_or(&answer)
            .as_array()
            .cloned()
            .unwrap_or_default();
        for commit in &commits {
            if let (Some(sha), Some(login)) =
                (commit["sha"].as_str(), commit["author"]["login"].as_str())
            {
                found.insert(sha.to_string(), login.to_string());
            }
        }
        if commits.len() < PER_PAGE {
            break;
        }
    }
    Ok(found)
}
