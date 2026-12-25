//! Questions on the terminal, for what the command line left out: a line of
//! text, one of a few answers picked with the arrow keys, a checklist, yes or
//! no. Return takes the default. They are drawn on stderr (dialoguer).

use std::io::IsTerminal;

use anyhow::{Context, Result};
use dialoguer::theme::ColorfulTheme;
use dialoguer::{Confirm, Input, MultiSelect, Select};

/// Whether there is a person to ask: input and output are a terminal.
pub fn can_ask() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

/// One line of text; an empty answer takes `default`.
pub fn text(question: &str, default: &str) -> Result<String> {
    checked(question, default, |_| Ok(()))
}

/// One line of text, asked again until `valid` accepts it, with why it did not.
pub fn checked(
    question: &str,
    default: &str,
    valid: impl Fn(&str) -> Result<()>,
) -> Result<String> {
    let theme = ColorfulTheme::default();
    let mut input = Input::<String>::with_theme(&theme)
        .with_prompt(question)
        .allow_empty(true)
        .validate_with(|answer: &String| {
            valid(or_default(answer, default)).map_err(|problem| problem.to_string())
        });
    if !default.is_empty() {
        input = input.default(default.to_string());
    }
    let answer = input.interact_text().context("cannot read the answer")?;
    Ok(or_default(&answer, default).to_string())
}

/// The answer, trimmed, or `default` for an empty one.
fn or_default<'a>(answer: &'a str, default: &'a str) -> &'a str {
    match answer.trim() {
        "" => default,
        answer => answer,
    }
}

/// One of `answers`, moved to with the arrow keys; `default` starts selected.
pub fn choose(question: &str, answers: &[&str], default: usize) -> Result<usize> {
    Select::with_theme(&ColorfulTheme::default())
        .with_prompt(question)
        .items(answers)
        .default(default)
        .interact()
        .context("cannot read the answer")
}

/// Any of `answers`, ticked with Space; the ones `ticked` says start ticked.
pub fn choose_many(question: &str, answers: &[String], ticked: &[bool]) -> Result<Vec<usize>> {
    MultiSelect::with_theme(&ColorfulTheme::default())
        .with_prompt(question)
        .items(answers)
        .defaults(ticked)
        .interact()
        .context("cannot read the answer")
}

/// Yes or no.
pub fn confirm(question: &str, default: bool) -> Result<bool> {
    Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt(question)
        .default(default)
        .interact()
        .context("cannot read the answer")
}
