//! GitHub's API, as dsn reads it: its own releases (`dsn self-update`) and
//! who wrote a repository's commits (`dsn changelog`). Read only. `GH_TOKEN`
//! or `GITHUB_TOKEN`, when set, is sent to it: a private repository needs
//! one, and it raises the hourly limit.

use std::time::Duration;

use anyhow::{Context, Result};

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
        let body = response
            .body_mut()
            .with_config()
            .limit(LARGEST_ANSWER)
            .read_to_vec()
            .with_context(|| format!("{url}: the answer broke off"))?;
        Ok((status, body))
    }
}
