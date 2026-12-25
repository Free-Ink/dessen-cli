//! `[package.metadata.dessen.budget]` read from Cargo.toml, and written
//! back into its text with everything else in the file left as it was.

use std::fmt::Write as _;

use anyhow::{Context, Result, bail};

use crate::report::budget::{Budget, TABLE};

/// The keys of the table, in the order they are written.
pub const KEYS: [&str; 5] = ["asks", "code", "heap_peak", "stack_peak", "slack"];

/// The budget in a parsed Cargo.toml; `None` when it has no table.
pub fn read(cargo: &toml::Table) -> Result<Option<Budget>> {
    let Some(table) = cargo
        .get("package")
        .and_then(|package| package.get("metadata"))
        .and_then(|metadata| metadata.get("dessen"))
        .and_then(|dessen| dessen.get("budget"))
    else {
        return Ok(None);
    };
    let table = table
        .as_table()
        .with_context(|| format!("[{TABLE}] is not a table"))?;
    if let Some(unknown) = table.keys().find(|key| !KEYS.contains(&key.as_str())) {
        bail!("[{TABLE}] has {unknown}: its keys are {}", KEYS.join(", "));
    }
    let number = |key: &str| -> Result<Option<u32>> {
        table
            .get(key)
            .map(|value| {
                value
                    .as_integer()
                    .and_then(|number| u32::try_from(number).ok())
                    .with_context(|| format!("[{TABLE}] {key} is not a number of bytes: {value}"))
            })
            .transpose()
    };
    Ok(Some(Budget {
        asks: number("asks")?,
        code: number("code")?,
        heap_peak: number("heap_peak")?,
        stack_peak: number("stack_peak")?,
        slack: number("slack")?.unwrap_or(0),
    }))
}

/// Cargo.toml's text with the table set to `budget`: each key's value
/// replaced where it is (its comment kept), keys it lacks added after the
/// table's last, and the table added at the end when there is none.
pub fn write(text: &str, budget: &Budget) -> String {
    let values = [
        ("asks", budget.asks),
        ("code", budget.code),
        ("heap_peak", budget.heap_peak),
        ("stack_peak", budget.stack_peak),
        ("slack", Some(budget.slack)),
    ];
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let header = format!("[{TABLE}]");
    let Some(start) = lines.iter().position(|line| line.trim() == header) else {
        let mut out = text.trim_end().to_string();
        out.push_str(
            "\n\n# The memory the app may use, in bytes: `dsn check` fails when one of them\n\
             # grows past its number plus the slack. `dsn report --update-budget` writes it.\n",
        );
        out.push_str(&header);
        out.push('\n');
        for (key, value) in values {
            if let Some(value) = value {
                let _ = writeln!(out, "{key} = {value}");
            }
        }
        return out;
    };
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.trim_start().starts_with('['))
        .map_or(lines.len(), |offset| start + 1 + offset);
    let mut last_key = start;
    let mut missing = Vec::new();
    for (key, value) in values {
        let found = (start + 1..end).find(|&index| key_of(&lines[index]) == Some(key));
        match (found, value) {
            (Some(index), Some(value)) => {
                let comment = lines[index]
                    .find('#')
                    .map_or_else(String::new, |at| format!("  {}", &lines[index][at..]));
                lines[index] = format!("{key} = {value}{comment}");
                last_key = last_key.max(index);
            }
            (None, Some(value)) => missing.push(format!("{key} = {value}")),
            _ => {}
        }
    }
    let at = last_key + 1;
    lines.splice(at..at, missing);
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// The key a `key = value` line sets, outside comments.
fn key_of(line: &str) -> Option<&str> {
    let code = line.split('#').next()?;
    let (key, _) = code.split_once('=')?;
    Some(key.trim())
}
