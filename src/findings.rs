//! What `dsn check` and `dsn doctor` find: a line per thing looked at, good
//! or not, with what to do about it.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Good,
    Warning,
    Error,
}

#[derive(Debug)]
pub struct Finding {
    pub level: Level,
    pub message: String,
    /// What to do about it, when it is not good.
    pub hint: Option<String>,
}

#[derive(Default)]
pub struct Findings {
    pub list: Vec<Finding>,
}

impl Findings {
    pub fn good(&mut self, message: impl Into<String>) {
        self.add(Level::Good, message.into(), None);
    }

    pub fn warn(&mut self, message: impl Into<String>, hint: impl Into<String>) {
        self.add(Level::Warning, message.into(), Some(hint.into()));
    }

    pub fn error(&mut self, message: impl Into<String>, hint: impl Into<String>) {
        self.add(Level::Error, message.into(), Some(hint.into()));
    }

    fn add(&mut self, level: Level, message: String, hint: Option<String>) {
        self.list.push(Finding {
            level,
            message,
            hint,
        });
    }

    pub fn count(&self, level: Level) -> usize {
        self.list
            .iter()
            .filter(|finding| finding.level == level)
            .count()
    }

    pub fn has_errors(&self) -> bool {
        self.count(Level::Error) > 0
    }

    /// The findings under a heading, then nothing more.
    pub fn print(&self, heading: &str) {
        if self.list.is_empty() {
            return;
        }
        println!("{heading}");
        for finding in &self.list {
            println!("{finding}");
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = match self.level {
            Level::Good => "ok  ",
            Level::Warning => "warn",
            Level::Error => "FAIL",
        };
        write!(formatter, "  {mark}  {}", self.message)?;
        if let Some(hint) = &self.hint {
            write!(formatter, "\n        {hint}")?;
        }
        Ok(())
    }
}
