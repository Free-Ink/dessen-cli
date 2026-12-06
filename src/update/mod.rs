//! dsn's own releases on GitHub: which is the latest, and its files.
//! `dsn check-update` compares it with this dsn; `dsn self-update` puts its
//! binary in this one's place (install.rs). While the repository is private,
//! `GH_TOKEN` or `GITHUB_TOKEN` lets dsn read it.

pub mod install;
pub mod version;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::github::Client;

/// Where dsn's releases are.
pub const REPOSITORY: &str = "Free-Ink/dessen-cli";

/// This dsn's version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The platform this dsn was built for: its tarball is dsn-<target>.tar.gz.
pub const TARGET: &str = env!("DSN_TARGET");

/// The file with every tarball's SHA-256.
pub const CHECKSUMS: &str = "SHA256SUMS";

/// A release: its version (the tag without its `v`) and its files.
#[derive(Debug, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    pub version: String,
    pub assets: Vec<Asset>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    /// The API's address for it: works for a private repository too.
    pub api_url: String,
}

/// dsn's releases, through GitHub's API (or another server, in tests).
pub struct Releases {
    client: Client,
}

impl Releases {
    /// GitHub's, with `GH_TOKEN` or `GITHUB_TOKEN` if one is set.
    pub fn github() -> Self {
        Releases {
            client: Client::from_environment(),
        }
    }

    /// Another server's, as GitHub's.
    #[cfg(test)]
    pub fn new(api: &str, token: Option<String>) -> Self {
        Releases {
            client: Client::new(api, token),
        }
    }

    /// The latest release (not a draft or a pre-release).
    pub fn latest(&self) -> Result<Release> {
        let url = self
            .client
            .url(&format!("/repos/{REPOSITORY}/releases/latest"));
        let body = self.get(&url, "application/vnd.github+json")?;
        let release: Value = serde_json::from_slice(&body)
            .with_context(|| format!("{url} did not answer with JSON"))?;
        let tag = release["tag_name"]
            .as_str()
            .with_context(|| format!("{url}: a release without a tag"))?
            .to_string();
        let assets = release["assets"]
            .as_array()
            .map_or_else(Vec::new, |assets| {
                assets
                    .iter()
                    .filter_map(|asset| {
                        Some(Asset {
                            name: asset["name"].as_str()?.to_string(),
                            api_url: asset["url"].as_str()?.to_string(),
                        })
                    })
                    .collect()
            });
        Ok(Release {
            version: tag.trim_start_matches('v').to_string(),
            tag,
            assets,
        })
    }

    /// The release's file `name`.
    pub fn download(&self, release: &Release, name: &str) -> Result<Vec<u8>> {
        let Some(asset) = release.assets.iter().find(|asset| asset.name == name) else {
            bail!("release {} has no {name}", release.tag);
        };
        self.get(&asset.api_url, "application/octet-stream")
    }

    fn get(&self, url: &str, accept: &str) -> Result<Vec<u8>> {
        match self.client.get(url, accept)? {
            (200, body) => Ok(body),
            (404, _) if !self.client.has_token() => {
                bail!("{url}: not found (a private repository needs GH_TOKEN or GITHUB_TOKEN set)")
            }
            (404, _) => bail!("{url}: not found (no release yet?)"),
            (status, _) => bail!("{url}: HTTP {status}"),
        }
    }
}

#[cfg(test)]
mod tests;
