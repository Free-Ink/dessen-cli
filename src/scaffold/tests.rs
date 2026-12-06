use std::path::PathBuf;

use crate::project::manifest::Manifest;
use crate::scaffold::author::{email_of, id_from};
use crate::scaffold::names::{check_name, check_title, name_from_folder, title_from, type_name};
use crate::scaffold::template::{TEMPLATE, render};
use crate::scaffold::{FIRST_VERSION, NewApp, create, is_empty};

fn app(name: &str, title: &str) -> NewApp {
    NewApp {
        name: name.into(),
        manifest: Manifest {
            title: title.into(),
            description: "Words to find".into(),
            ..Manifest::default()
        },
        folder: PathBuf::from("/nowhere"),
    }
}

/// A template file's text, by its path.
fn template(path: &str) -> &'static str {
    TEMPLATE
        .iter()
        .find(|(name, _)| *name == path)
        .map_or_else(|| panic!("no {path} in the template"), |(_, text)| *text)
}

#[test]
fn names() {
    assert!(check_name("word-game").is_ok());
    assert!(check_name("Word").is_err());
    assert!(check_name("9lives").is_err());
    assert!(check_name("word game").is_err());
    assert!(check_name("test").is_err());
    assert_eq!(title_from("word-game"), "Word Game");
    assert_eq!(type_name("word_game"), "WordGame");
    assert_eq!(type_name("screen"), "ScreenApp");
    assert!(check_title("Say \"Hi\"").is_err());
}

#[test]
fn renames_the_template() {
    let made = app("word-game", "Word Game");
    let (path, main) = render("src/main.rs", template("src/main.rs"), &made);
    assert_eq!(path, PathBuf::from("src/main.rs"));
    assert!(main.starts_with("//! Word Game: "));
    assert!(main.contains("screen::WordGame::default()"));
    assert!(!main.contains("Tally"));
    let (path, screen) = render("src/screen.rs", template("src/screen.rs"), &made);
    assert_eq!(path, PathBuf::from("src/screen.rs"));
    assert!(screen.contains("Some(\"Word Game\")"));
    assert!(screen.contains("pub struct WordGame {"));
    assert!(screen.contains("impl Screen for WordGame {"));
    assert!(!screen.contains("Tally"));
    let scenarios_path = "tests/tally.scenarios";
    let (path, scenarios) = render(scenarios_path, template(scenarios_path), &made);
    assert_eq!(path, PathBuf::from("tests/word-game.scenarios"));
    assert!(scenarios.contains("app = word-game\n"));
    assert!(scenarios.contains("check bar \"Word Game\" is"));
    let (_, cargo) = render("Cargo.toml", template("Cargo.toml"), &made);
    assert!(cargo.contains("name = \"word-game\""));
    assert!(!cargo.contains("tally"));
}

#[test]
fn makes_a_folder_and_refuses_a_full_one() {
    let scratch = std::env::temp_dir().join(format!("dsn-new-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let mut made = app("word-game", "Word Game");
    made.folder = scratch.join("word-game");
    let files = create(&made).unwrap();
    assert_eq!(files.len(), 12);
    assert!(made.folder.join("CHANGELOG.md").is_file());
    assert!(made.folder.join(".github/workflows/release.yml").is_file());
    let manifest = std::fs::read_to_string(made.folder.join("app.json")).unwrap();
    assert!(manifest.contains("\"title\": \"Word Game\""));
    assert!(made.folder.join(".cargo/config.toml").is_file());
    let again = create(&made).unwrap_err();
    assert!(
        again
            .to_string()
            .ends_with("already exists and is not empty")
    );
    std::fs::remove_dir_all(&scratch).unwrap();
}

#[test]
fn a_folder_names_the_app() {
    assert_eq!(name_from_folder("word-game").as_deref(), Some("word-game"));
    assert_eq!(name_from_folder("Word Game").as_deref(), Some("word-game"));
    assert_eq!(name_from_folder("Word_Game").as_deref(), Some("word_game"));
    assert_eq!(name_from_folder("2048 Tiles").as_deref(), Some("tiles"));
    assert_eq!(
        name_from_folder("My  Book (copy)").as_deref(),
        Some("my-book-copy")
    );
    assert_eq!(name_from_folder("2048"), None);
    assert_eq!(name_from_folder("test"), None);
    assert_eq!(name_from_folder("."), None);
}

#[test]
fn a_folder_with_only_git_or_finder_files_is_empty() {
    let scratch = std::env::temp_dir().join(format!("dsn-empty-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(scratch.join(".git")).unwrap();
    std::fs::write(scratch.join(".DS_Store"), b"").unwrap();
    assert!(is_empty(&scratch).unwrap());
    std::fs::write(scratch.join("notes.txt"), b"").unwrap();
    assert!(!is_empty(&scratch).unwrap());
    std::fs::remove_dir_all(&scratch).unwrap();
    assert!(is_empty(&scratch).is_err());
}

#[test]
fn a_website_or_an_email_address_suggests_the_identifier() {
    let id = |website: Option<&str>, email: Option<&str>| id_from("word-game", website, email);
    assert_eq!(
        id(
            Some("https://www.Example.org:8080/apps"),
            Some("ana@mail.net")
        )
        .as_deref(),
        Some("org.example.word-game"),
        "the website first"
    );
    assert_eq!(
        id(Some("https://github.com/Some.One/word-game"), None).as_deref(),
        Some("com.github.some-one.word-game"),
        "a code host's first folder names the person"
    );
    assert_eq!(
        id(Some("https://someone.github.io"), None).as_deref(),
        Some("io.github.someone.word-game")
    );
    assert_eq!(
        id(None, Some("ana.lima@example.org")).as_deref(),
        Some("org.example.ana-lima.word-game")
    );
    assert_eq!(id(None, None), None);
    assert_eq!(
        email_of("Ana Lima <ana@example.org>"),
        Some("ana@example.org")
    );
    assert_eq!(email_of("Ana Lima"), None);
    assert_eq!(
        id(Some("https://127.0.0.1"), None),
        None,
        "nothing that is not an identifier"
    );
}

#[test]
fn a_new_app_starts_at_its_packages_version() {
    let line = format!("version = \"{FIRST_VERSION}\"");
    assert!(
        template("Cargo.toml").lines().any(|text| text == line),
        "the template's Cargo.toml has {line}"
    );
}
