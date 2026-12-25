//! `dsn new`: a new app, from dessen-tooling's template. `dsn new NAME` makes
//! it in a new folder; `dsn new` alone makes it in the current folder, empty,
//! and names it after the folder. It asks for what the menu shows, how the
//! app is driven, what it needs, the devices to test it on and who makes it,
//! offering what git knows, then shows the answers to confirm. A device
//! dsn does not list is asked for ("Not listed") and kept in the global
//! settings for the next time. A flag skips
//! its question; `--yes`, or no terminal, takes every default.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail, ensure};
use clap::Args;

use crate::devices::{self, Device, check_screen, same_title};
use crate::project::manifest::store::{is_id, is_person, is_website};
use crate::project::manifest::{Manifest, REQUIREMENTS, SCHEMA};
use crate::report::boards::{CEILING, PSRAM_LINK};
use crate::scaffold::author::{email_of, git_author, id_from, stand_in_id};
use crate::scaffold::choices::{
    Driven, can_run, devices_for, golden_sizes, named_devices, requires,
};
use crate::scaffold::names::{check_name, check_title, name_from_folder, title_from};
use crate::scaffold::template::icon_name;
use crate::scaffold::{FIRST_VERSION, NewApp};
use crate::settings::files::{Layers, global_path};
use crate::{prompt, scaffold};

/// What the menu shows under the title until the app's author says better.
const DEFAULT_DESCRIPTION: &str = "A dessen app";

/// The answer that leaves a question's key out of the manifest.
const NONE: &str = "-";

const PERSON: &str = "a name, or a name and an email address: Ana Lima <ana@example.org>";
const WEBSITE: &str = "a web address (https://…)";
const ID: &str = "a reverse-DNS identifier, as org.example.word-game";

/// The last entry of the devices to test on: one dsn does not list.
const NOT_LISTED: &str = "Not listed: a device of your own";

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
    /// The devices to test on, by id: `x4,eego_a4` (comma-separated; one
    /// of your own by its brand and name, `acme_reader_6`; asked for, if
    /// not given: every one that can run the app)
    #[arg(long, value_delimiter = ',', value_name = "IDS")]
    devices: Vec<String>,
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
    let devices = devices(&arguments.devices, &requires, asking)?;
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
        devices,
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
        "No: {} KB at most, which every device gives",
        CEILING / 1024
    );
    let lacking: Vec<String> = devices::listed()
        .iter()
        .filter(|device| !device.psram)
        .map(Device::title)
        .collect();
    let with = format!(
        "Yes: up to {} KB, on devices with PSRAM (not the {})",
        PSRAM_LINK / 1024,
        lacking.join(" or ")
    );
    let psram = prompt::choose("Does it need PSRAM?", &[&without, &with], 0)? == 1;
    Ok(requires(driven, psram))
}

/// The devices to test on: the ones `--devices` names, else the answer to
/// the checklist, else every one that can run the app.
fn devices(named: &[String], requires: &[String], asking: bool) -> Result<Vec<Device>> {
    let known = known_devices()?;
    if !named.is_empty() {
        named_devices(named, requires, &known)
    } else if asking {
        ask_devices(requires, known)
    } else {
        Ok(devices_for(requires, &known))
    }
}

/// The devices dsn knows, then the user's own from the global settings.
fn known_devices() -> Result<Vec<Device>> {
    let layers = Layers::load_at(None, global_path()?)?;
    Ok(devices::listed()
        .iter()
        .cloned()
        .chain(layers.global.settings.devices)
        .collect())
}

/// The devices to test on, of those that can run an app that requires
/// these: every one of them unless the answer leaves some out. The last
/// entry, "Not listed", asks for one more and saves it.
fn ask_devices(requires: &[String], mut known: Vec<Device>) -> Result<Vec<Device>> {
    loop {
        let offered = devices_for(requires, &known);
        let mut labels: Vec<String> = offered.iter().map(Device::label).collect();
        labels.push(NOT_LISTED.to_string());
        let mut ticked = vec![true; offered.len()];
        ticked.push(false);
        let picked = prompt::choose_many(
            "Devices to test on (Space ticks, Return accepts)",
            &labels,
            &ticked,
        )?;
        let mut chosen: Vec<Device> = picked
            .iter()
            .filter_map(|index| offered.get(*index).cloned())
            .collect();
        if picked.contains(&offered.len()) {
            let device = ask_device(requires, &known)?;
            let file = save_own(&device)?;
            eprintln!(
                "  saved in {}: the next dsn new lists it (edit the file to change or remove it)",
                file.display()
            );
            if can_run(requires, &device) {
                chosen.push(device.clone());
            } else {
                eprintln!(
                    "  the {} cannot run an app that requires {}: not tested on",
                    device.title(),
                    requires.join(", ")
                );
            }
            known.push(device);
        }
        if !chosen.is_empty() {
            return Ok(chosen);
        }
        eprintln!("  tick one device at least");
    }
}

/// A device dsn does not list: its brand and name, its screen, and what it
/// has, each asked with what the app needs as the default.
fn ask_device(requires: &[String], known: &[Device]) -> Result<Device> {
    let needs = |word: &str| requires.iter().any(|need| need == word);
    let brand = prompt::checked("Its brand, as Xteink", "", |answer| {
        ensure!(!answer.is_empty(), "a brand, as Xteink");
        Ok(())
    })?;
    let name = prompt::checked("Its name, without the brand, as X4 Pro", "", |answer| {
        ensure!(!answer.is_empty(), "a name, as X4 Pro");
        let device = Device {
            id: String::new(),
            brand: brand.clone(),
            name: answer.to_string(),
            screen: String::new(),
            chip: String::new(),
            buttons: false,
            touch: false,
            psram: false,
        };
        ensure!(
            !known.iter().any(|other| same_title(other, &device)),
            "the {} is listed already",
            device.title()
        );
        Ok(())
    })?;
    let screen = prompt::checked("Its screen in portrait, WIDTHxHEIGHT", "", check_screen)?;
    let (buttons, touch) = loop {
        let buttons = yes_or_no("Has it buttons?", true)?;
        let touch = yes_or_no("Has it a touch screen?", needs("touch"))?;
        if buttons || touch {
            break (buttons, touch);
        }
        eprintln!("  buttons or touch, one at least: an app is used by them");
    };
    let psram = yes_or_no("Has it PSRAM?", needs("psram"))?;
    Ok(Device {
        id: String::new(),
        brand,
        name,
        screen,
        chip: String::new(),
        buttons,
        touch,
        psram,
    })
}

/// Yes or no, from a menu, `default` selected.
fn yes_or_no(question: &str, default: bool) -> Result<bool> {
    Ok(prompt::choose(question, &["Yes", "No"], usize::from(!default))? == 0)
}

/// Adds a device to the global settings' `[[devices]]`; returns the file.
fn save_own(device: &Device) -> Result<PathBuf> {
    let mut layers = Layers::load_at(None, global_path()?)?;
    let global = layers.target(true);
    global.settings.devices.push(device.clone());
    devices::check_own(&global.settings.devices)?;
    global.save()?;
    Ok(global.file.clone())
}

/// The answers, to confirm before anything is made.
fn summary(app: &NewApp) -> String {
    let manifest = &app.manifest;
    let none = || "none".to_string();
    let requires = &manifest.requires;
    let devices: Vec<String> = app.devices.iter().map(Device::label).collect();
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
        ("Devices", devices.join(", ")),
        ("Goldens", golden_sizes(&app.devices).join(", ")),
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
