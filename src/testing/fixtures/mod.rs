//! The storage (and network) a walk's `fs=` gives an app.
//!
//! - `empty`: a storage root with nothing in it.
//! - `readstats`: a reading-session log, dated relative to the fixed clock.
//!   Expected by the readstats app: Today 30m, Last 7 days 45m, Streak 2 days,
//!   Total 5h 45m over 32 sessions.
//! - `sync`: `KOReader` sync settings, and the same log served by a fake sync
//!   server (the runtime's network fixtures).
//!
//! The runtime runs every walk in UTC, so the log's zone offset is 0.

use std::path::{Path, PathBuf};
use std::{fs, io};

fn json(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        if character == '"' || character == '\\' {
            out.push('\\');
        }
        out.push(character);
    }
    out.push('"');
    out
}

fn readstats_log(now: i64) -> String {
    let dune = "d".repeat(32);
    let hand = "a".repeat(32);
    let session = |doc: &str, title: &str, days_ago: i64, secs: i32| {
        format!(
            "{{\"doc\":{},\"start\":{},\"secs\":{secs},\"tz\":0,\"from\":1000,\"to\":1500,\"title\":{},\"path\":\"/books/x.epub\"}}",
            json(doc),
            now - days_ago * 86400,
            json(title)
        )
    };
    let mut log = String::new();
    for days_ago in (10..=39).rev() {
        log += &session(&dune, "Dune", days_ago, 600); // 30 older: several read chunks
        log.push('\n');
    }
    log += "not json\n";
    log += &"x".repeat(3000); // longer than the app's buffer
    log.push('\n');
    log += &session(&hand, "The \"Left\" Hand", 1, 900); // escaped quotes in the title
    log.push('\n');
    log += &session(&dune, "Dune", 0, 1800);
    log.push('\n');
    log += &session(&dune, "Dune", -3, 5000); // dated in the future: ignored
    log.push('\n');
    log += &session(&dune, "Dune", 0, 9999); // unfinished last line: ignored
    log
}

/// Writes `<root>/.crosspoint/reading_sessions.jsonl`.
pub fn write_readstats_log(root: &Path, now: i64) -> io::Result<()> {
    fs::create_dir_all(root.join(".crosspoint"))?;
    fs::write(
        root.join(".crosspoint/reading_sessions.jsonl"),
        readstats_log(now),
    )
}

/// The storage and network roots `fs=<kind>` gives an app, built under `scratch`.
pub fn storage(
    kind: &str,
    scratch: &Path,
    now: i64,
) -> io::Result<(Option<PathBuf>, Option<PathBuf>)> {
    if kind.is_empty() {
        return Ok((None, None));
    }
    let root = scratch.join("fs");
    fs::create_dir_all(&root)?;
    if kind == "readstats" {
        write_readstats_log(&root, now)?;
    }
    if kind != "sync" {
        return Ok((Some(root), None));
    }
    let net = scratch.join("net");
    let api = net.join("sync.test/api/v1/stats/sessions");
    fs::create_dir_all(root.join(".crosspoint"))?;
    fs::create_dir_all(&api)?;
    fs::write(
        root.join(".crosspoint/koreader.json"),
        r#"{"username":"reader","password_obf":"","serverUrl":"https://sync.test/"}"#,
    )?;
    fs::write(
        api.join("export-link?tz=0"),
        r#"{"path":"/api/v1/stats/sessions/export?export_token=t","sessions":32}"#,
    )?;
    write_readstats_log(&net, now)?;
    fs::rename(
        net.join(".crosspoint/reading_sessions.jsonl"),
        api.join("export?export_token=t"),
    )?;
    Ok((Some(root), Some(net)))
}

#[cfg(test)]
mod tests;
