//! Who makes a new app: the author git knows, and the identifier a website
//! or an email address suggests.

use std::process::Command;

use crate::project::manifest::store::is_id;

/// Sites whose addresses name a person in their first folder:
/// `https://github.com/someone/…` is someone's.
const CODE_HOSTS: [&str; 3] = ["github.com", "gitlab.com", "codeberg.org"];

/// The author git knows: `user.name`, with `<user.email>` after it when
/// `with_email` and git has one.
pub fn git_author(with_email: bool) -> Option<String> {
    let name = git_config("user.name")?;
    match git_config("user.email") {
        Some(email) if with_email => Some(format!("{name} <{email}>")),
        _ => Some(name),
    }
}

/// The email address in `Ana Lima <ana@example.org>`.
pub fn email_of(person: &str) -> Option<&str> {
    person.split_once('<')?.1.strip_suffix('>')
}

/// `git config <key>`, when git is there and the key is set.
fn git_config(key: &str) -> Option<String> {
    let output = Command::new("git").args(["config", key]).output().ok()?;
    let value = String::from_utf8(output.stdout).ok()?.trim().to_string();
    (output.status.success() && !value.is_empty()).then_some(value)
}

/// The reverse-DNS identifier the author's website, else their email
/// address, suggests for the app `name`: `https://example.org` gives
/// `org.example.<name>`, `https://github.com/someone` gives
/// `com.github.someone.<name>`, `someone@example.org` gives
/// `org.example.someone.<name>`. None when what is left is not an identifier.
pub fn id_from(name: &str, website: Option<&str>, email: Option<&str>) -> Option<String> {
    let mut parts = if let Some(website) = website {
        let address = website.split_once("://").map_or(website, |(_, rest)| rest);
        let mut folders = address.split(['/', '?', '#']);
        let host = folders.next()?.split(':').next()?.to_ascii_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
        let mut parts: Vec<String> = host.split('.').rev().map(str::to_string).collect();
        if CODE_HOSTS.contains(&host.as_str())
            && let Some(person) = folders.find(|folder| !folder.is_empty())
        {
            parts.push(person.to_string());
        }
        parts
    } else {
        let (person, domain) = email?.split_once('@')?;
        let mut parts: Vec<String> = domain.split('.').rev().map(str::to_string).collect();
        parts.push(person.to_string());
        parts
    };
    parts.push(name.to_string());
    let id = parts
        .iter()
        .map(|part| id_part(part))
        .collect::<Vec<_>>()
        .join(".");
    is_id(&id).then_some(id)
}

/// The identifier of an app whose author gave no website or email address
/// to make one from: `com.example.<name>`, valid for every name `dsn new`
/// takes, until the author gives one of a domain they own.
pub fn stand_in_id(name: &str) -> String {
    format!("com.example.{name}")
}

/// A part as an identifier holds it: lower case, a `-` for anything else.
fn id_part(part: &str) -> String {
    part.chars()
        .map(|character| {
            let lower = character.to_ascii_lowercase();
            if lower.is_ascii_lowercase() || lower.is_ascii_digit() || lower == '_' {
                lower
            } else {
                '-'
            }
        })
        .collect()
}
