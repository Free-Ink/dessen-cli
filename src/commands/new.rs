//! `dsn new`: a new app, from dessen-tooling's template. `dsn new NAME` makes
//! it in a new folder; `dsn new` alone makes it in the current folder, empty,
//! and names it after the folder. It asks for what the menu shows, how the
//! app is driven, what it needs, the readers to test it on and who makes it,
//! offering what git knows, then shows the answers to confirm. A flag skips
//! its question; `--yes`, or no terminal, takes every default.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail, ensure};
use clap::Args;

use crate::project::manifest::store::{is_id, is_person, is_website};
use crate::project::manifest::{Manifest, REQUIREMENTS, SCHEMA};
use crate::report::boards::{CEILING, ceiling};
use crate::scaffold::author::{email_of, git_author, id_from, stand_in_id};
use crate::scaffold::choices::{Driven, golden_sizes, readers_for, requires};
use crate::scaffold::names::{check_name, check_title, name_from_folder, title_from};
use crate::scaffold::readers::Reader;
use crate::scaffold::template::icon_name;
use crate::scaffold::{FIRST_VERSION, NewApp};
use crate::{prompt, scaffold};

/// What the menu shows under the title until the app's author says better.
const DEFAULT_DESCRIPTION: &str = "A dessen app";

/// The answer that leaves a question's key out of the manifest.
const NONE: &str = "-";

const PERSON: &str = "a name, or a name and an email address: Ana Lima <ana@example.org>";
const WEBSITE: &str = "a web address (https://…)";
const ID: &str = "a reverse-DNS identifier, as org.example.word-game";

/// Where every key of the files `dsn new` writes is explained.
const REFERENCE: &str = "https://github.com/Free-Ink/dessen-cli/blob/main/docs/configuration.md";

#[derive(Args)]
pub struct Arguments {
    /// The app's name: its package, its binary and its folder on the card.
    /// Without one, the app is made here, named after this folder
    name: Option<String>,
    /// The title the reader's menu shows (asked for, if not given)
    #[arg(long)]
    title: Option<String>,
    /// The line under the title in the menu (asked for, if not given)
    #[arg(long)]
    description: Option<String>,
    /// What a board needs to run the app: touch, buttons, psram
    /// (comma-separated; asked for as how it is driven and whether it needs
    /// PSRAM, if not given)
    #[arg(long, value_delimiter = ',', value_name = "NEEDS")]
    requires: Vec<String>,
    /// Offer the app as the reader's Home screen, a launcher (asked for, if
    /// not given)
    #[arg(long)]
    home: bool,
    /// An author, as "Ana Lima <ana@example.org>"; once for each (asked
    /// for; git's user.name if not)
    #[arg(long = "author", value_name = "PERSON")]
    authors: Vec<String>,
    /// The app's web page (asked for; left out if not)
    #[arg(long)]
    website: Option<String>,
    /// The app's reverse-DNS identifier, as org.example.word-game (asked
    /// for; else what the website or the author's email address suggests,
    /// else com.example.NAME)
    #[arg(long)]
    id: Option<String>,
    /// Ask nothing: what is not given takes its default
    #[arg(long)]
    yes: bool,
}

pub fn run(arguments: Arguments) -> Result<ExitCode> {
    let (name, folder) = name_and_folder(arguments.name.as_deref())?;
    for word in &arguments.requires {
        anyhow::ensure!(
            REQUIREMENTS.contains(&word.as_str()),
            "{word} is not something a board has: {}",
            REQUIREMENTS.join(", ")
        );
    }
    let asking = !arguments.yes && prompt::can_ask();
    let title = match arguments.title {
        Some(title) => title,
        None if asking => prompt::checked(
            "Title, as the reader's menu shows it",
            &title_from(&name),
            check_title,
        )?,
        None => title_from(&name),
    };
    let description = match arguments.description {
        Some(description) => description,
        None if asking => prompt::text("What it is for, in one line", DEFAULT_DESCRIPTION)?,
        None => DEFAULT_DESCRIPTION.to_string(),
    };
    let requires = if arguments.requires.is_empty() && asking {
        ask_requires()?
    } else {
        arguments.requires
    };
    let home = arguments.home
        || (asking
            && prompt::choose(
                "Offer it as the reader's Home screen?",
                &["No", "Yes: it is a launcher"],
                0,
            )? == 1);
    let readers = if asking {
        ask_readers(&requires)?
    } else {
        readers_for(&requires)
    };
    let authors = if !arguments.authors.is_empty() {
        let mut authors = Vec::new();
        for author in arguments.authors {
            authors.push(given(author, PERSON, is_person)?);
        }
        authors
    } else if asking {
        ask(
            "Author, as Name <email>",
            &git_author(true).unwrap_or_default(),
            PERSON,
            is_person,
        )?
        .into_iter()
        .collect()
    } else {
        // No email address unasked: the manifest is published with the app.
        git_author(false).into_iter().collect()
    };
    let website = match arguments.website {
        Some(website) => Some(given(website, WEBSITE, is_website)?),
        None if asking => ask("Website, the app's page", "", WEBSITE, is_website)?,
        None => None,
    };
    let email = authors.first().and_then(|author| email_of(author));
    let suggested = id_from(&name, website.as_deref(), email).unwrap_or_else(|| stand_in_id(&name));
    let id = match arguments.id {
        Some(id) => Some(given(id, ID, is_id)?),
        None if asking => ask("Identifier, reverse-DNS", &suggested, ID, is_id)?,
        None => Some(suggested),
    };
    let icon = icon_name(&name);
    let app = NewApp {
        name,
        manifest: Manifest {
            schema: Some(SCHEMA.to_string()),
            title,
            description,
            id,
            version: Some(FIRST_VERSION.to_string()),
            website,
            authors,
            contributors: Vec::new(),
            icon: Some(icon),
            requires,
            home,
        },
        readers,
        folder,
    };
    if asking {
        eprintln!("\n{}", summary(&app));
        if !prompt::confirm("Make it?", true)? {
            eprintln!("nothing made");
            return Ok(ExitCode::FAILURE);
        }
    }
    let files = scaffold::create(&app)?;
    print_made(&app, &files);
    Ok(ExitCode::SUCCESS)
}

/// `requires`, from how the app is driven and whether it needs PSRAM.
fn ask_requires() -> Result<Vec<String>> {
    let driven: Vec<&str> = Driven::ALL.iter().map(|driven| driven.words()).collect();
    let driven = Driven::ALL[prompt::choose("How is it driven?", &driven, 0)?];
    let without = format!(
        "No: {} KB at most, which every reader gives",
        CEILING / 1024
    );
    let with = format!(
        "Yes: up to {} MB, on readers with PSRAM (not the Xteink X3 or X4)",
        ceiling(true) / (1024 * 1024)
    );
    let psram = prompt::choose("Does it need PSRAM?", &[&without, &with], 0)? == 1;
    Ok(requires(driven, psram))
}

/// The readers to test on, of those that can run an app that requires
/// these: every one of them unless the answer leaves some out.
fn ask_readers(requires: &[String]) -> Result<Vec<Reader>> {
    let readers = readers_for(requires);
    let labels: Vec<String> = readers.iter().map(|reader| reader.label()).collect();
    loop {
        let picked = prompt::choose_many(
            "Readers to test on (Space ticks, Return accepts)",
            &labels,
            &vec![true; readers.len()],
        )?;
        if !picked.is_empty() {
            return Ok(picked.into_iter().map(|index| readers[index]).collect());
        }
        eprintln!("  tick one reader at least");
    }
}

/// The answers, to confirm before anything is made.
fn summary(app: &NewApp) -> String {
    let manifest = &app.manifest;
    let none = || "none".to_string();
    let requires = &manifest.requires;
    let readers: Vec<String> = app.readers.iter().map(|reader| reader.label()).collect();
    let rows = [
        ("Name", app.name.clone()),
        (
            "Folder",
            if app.folder == Path::new(".") {
                "this one".to_string()
            } else {
                format!("{}/", app.folder.display())
            },
        ),
        ("Title", manifest.title.clone()),
        ("Description", manifest.description.clone()),
        ("Driven by", Driven::of(requires).words().to_lowercase()),
        (
            "PSRAM",
            if requires.iter().any(|need| need == "psram") {
                "needed".to_string()
            } else {
                "not needed".to_string()
            },
        ),
        (
            "Home screen",
            if manifest.home { "yes" } else { "no" }.to_string(),
        ),
        ("Readers", readers.join(", ")),
        ("Goldens", golden_sizes(&app.readers).join(", ")),
        (
            "Authors",
            if manifest.authors.is_empty() {
                none()
            } else {
                manifest.authors.join(", ")
            },
        ),
        ("Website", manifest.website.clone().unwrap_or_else(none)),
        ("Identifier", manifest.id.clone().unwrap_or_else(none)),
    ];
    rows.iter()
        .map(|(label, value)| format!("  {label:<12} {value}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// An answer, or none: an empty one, or `-`.
fn optional(answer: String) -> Option<String> {
    (!answer.is_empty() && answer != NONE).then_some(answer)
}

/// Asks until the answer is valid (`what` says what it should be), or none.
fn ask(
    question: &str,
    default: &str,
    what: &str,
    valid: fn(&str) -> bool,
) -> Result<Option<String>> {
    let answer = prompt::checked(
        &format!("{question} ({NONE} for none)"),
        default,
        |answer| {
            ensure!(
                answer.is_empty() || answer == NONE || valid(answer),
                "{answer:?} is not {what}"
            );
            Ok(())
        },
    )?;
    Ok(optional(answer))
}

/// A value from the command line, if it is what it says.
fn given(value: String, what: &str, valid: fn(&str) -> bool) -> Result<String> {
    ensure!(valid(&value), "{value:?} is not {what}");
    Ok(value)
}

/// The name given and a folder named after it, or this folder and the name
/// its own name gives.
fn name_and_folder(name: Option<&str>) -> Result<(String, PathBuf)> {
    if let Some(name) = name {
        check_name(name)?;
        return Ok((name.to_string(), PathBuf::from(name)));
    }
    let here = std::env::current_dir().context("cannot read the current folder")?;
    if !scaffold::is_empty(&here)? {
        bail!(
            "this folder is not empty: run dsn new in an empty one, or dsn new NAME to make the app in a new folder"
        );
    }
    let folder_name = here
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let Some(name) = name_from_folder(&folder_name) else {
        bail!("{folder_name:?} gives no app name (a lower-case letter first): dsn new NAME");
    };
    Ok((name, PathBuf::from(".")))
}

fn print_made(app: &NewApp, files: &[PathBuf]) {
    let here = app.folder == Path::new(".");
    if here {
        println!("made {} here", app.name);
    } else {
        println!("made {}/", app.folder.display());
    }
    for file in files {
        println!("  {}", file.display());
    }
    println!("\nnext:");
    if !here {
        println!("  cd {}", app.folder.display());
    }
    println!(
        "  dsn test    # the first run writes the goldens and fails: look at them, then run it again\n  \
         dsn run     # on a reader's firmware (dsn doctor says what it needs)"
    );
    println!("\nevery key of app.json, dsn.toml and the budget: {REFERENCE}");
}
