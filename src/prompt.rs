//! Questions on the terminal, for what the command line left out.

use std::io::{BufRead, IsTerminal, Write};

use anyhow::{Context, Result, bail};

/// Whether there is a person to ask: input and output are a terminal.
pub fn can_ask() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

/// One line of text; an empty answer takes `default`.
pub fn text(question: &str, default: &str) -> Result<String> {
    if default.is_empty() {
        print!("{question}: ");
    } else {
        print!("{question} [{default}]: ");
    }
    std::io::stdout().flush()?;
    let mut answer = String::new();
    let read = std::io::stdin()
        .lock()
        .read_line(&mut answer)
        .context("cannot read the answer")?;
    if read == 0 {
        bail!("no answer: the input ended");
    }
    let answer = answer.trim();
    Ok(if answer.is_empty() {
        default.to_string()
    } else {
        answer.to_string()
    })
}

/// Asks until `valid` accepts the answer, printing why it did not.
pub fn checked(
    question: &str,
    default: &str,
    valid: impl Fn(&str) -> Result<()>,
) -> Result<String> {
    loop {
        let answer = text(question, default)?;
        match valid(&answer) {
            Ok(()) => return Ok(answer),
            Err(problem) => println!("  {problem}"),
        }
    }
}
