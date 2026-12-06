//! GitHub's API, as dsn reads it: its own releases (`dsn self-update`) and
//! who wrote a repository's commits (`dsn changelog`). Read only. `GH_TOKEN`
//! or `GITHUB_TOKEN`, when set, is sent to it: a private repository needs
//! one, and it raises the hourly limit.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};

/// GitHub's API.
pub const API: &str = "https://api.github.com";

/// The largest answer dsn reads: a release's tarball is the largest.
const LARGEST_ANSWER: u64 = 200 * 1024 * 1024;

pub struct Client {
    api: String,
    token: Option<String>,
    agent: ureq::Agent,
}

impl Client {
    /// GitHub's API, with `GH_TOKEN` or `GITHUB_TOKEN` if one is set.
    pub fn from_environment() -> Self {
        let token = ["GH_TOKEN", "GITHUB_TOKEN"]
            .iter()
            .find_map(|name| std::env::var(name).ok().filter(|token| !token.is_empty()));
        Client::new(API, token)
    }

    /// `api`'s, as GitHub's (another server, in tests).
    pub fn new(api: &str, token: Option<String>) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(300)))
            .http_status_as_error(false)
            .user_agent(format!("dsn/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .into();
        Client {
            api: api.trim_end_matches('/').to_string(),
            token,
            agent,
        }
    }

    /// The API's address for `path` (`/repos/…`).
    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.api)
    }

    pub fn has_token(&self) -> bool {
        self.token.is_some()
    }

    /// `url`'s status and body; `accept` is the kind of answer wanted.
    pub fn get(&self, url: &str, accept: &str) -> Result<(u16, Vec<u8>)> {
        let mut request = self
            .agent
            .get(url)
            .header("Accept", accept)
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(token) = &self.token {
            request = request.header("Authorization", &format!("Bearer {token}"));
        }
        let mut response = request
            .call()
            .with_context(|| format!("cannot reach {url}"))?;
        let status = response.status().as_u16();
        if matches!(status, 403 | 429) {
            let header = |name: &str| {
                response
                    .headers()
                    .get(name)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned)
            };
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs());
            if let Some(problem) = limit_reached(
                header("x-ratelimit-remaining").as_deref(),
                header("x-ratelimit-reset").as_deref(),
                now,
                self.has_token(),
            ) {
                bail!("{url}: {problem}");
            }
        }
        let body = response
            .body_mut()
            .with_config()
            .limit(LARGEST_ANSWER)
            .read_to_vec()
            .with_context(|| format!("{url}: the answer broke off"))?;
        Ok((status, body))
    }
}

/// What to say when GitHub refused a request because the hour's requests are
/// used up: its `x-ratelimit-remaining` is 0. `reset` is when they come
/// back, in seconds since 1970, as GitHub sends it; `now` is the time now.
/// `None` for any other refusal.
pub fn limit_reached(
    remaining: Option<&str>,
    reset: Option<&str>,
    now: u64,
    has_token: bool,
) -> Option<String> {
    if remaining.map(str::trim) != Some("0") {
        return None;
    }
    let when = match reset.and_then(|reset| reset.trim().parse::<u64>().ok()) {
        Some(reset) => match reset.saturating_sub(now).div_ceil(60) {
            0 | 1 => "in a minute".to_string(),
            minutes => format!("in {minutes} minutes"),
        },
        None => "within the hour".to_string(),
    };
    Some(if has_token {
        format!("GitHub's hourly limit for this token is used up; it resets {when}")
    } else {
        format!(
            "GitHub's hourly limit for requests without a token is used up; it resets {when}. \
             A token raises it: GH_TOKEN=$(gh auth token) dsn …"
        )
    })
}

#[cfg(test)]
mod tests;
