use std::path::PathBuf;

use crate::project::manifest::Manifest;
use crate::project::manifest::store::is_id;
use crate::scaffold::author::{email_of, id_from, stand_in_id};
use crate::scaffold::names::{check_name, check_title, name_from_folder, title_from, type_name};
use crate::scaffold::template::{ICON, TEMPLATE, icon_name, render};
use clap::ValueEnum;

use crate::emulator::Board;
use crate::project::manifest::{REQUIREMENTS, SCHEMA, SCHEMA_KEY};
use crate::scaffold::choices::{Driven, golden_sizes, readers_for, requires};
use crate::scaffold::readers::READERS;
use crate::scaffold::{FIRST_VERSION, NewApp, create, is_empty};
use crate::testing::spec::lines::parse_size;
use crate::testing::spec::read_spec_text;

fn app(name: &str, title: &str) -> NewApp {
    NewApp {
        name: name.into(),
        manifest: Manifest {
            title: title.into(),
            description: "Words to find".into(),
            ..Manifest::default()
        },
        readers: READERS.to_vec(),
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
    let unit_path = "tests/unit/Cargo.toml";
    let (path, unit) = render(unit_path, template(unit_path), &made);
    assert_eq!(path, PathBuf::from(unit_path));
    assert!(unit.contains("name = \"word-game-unit\""));
    let (_, readme) = render("README.md", template("README.md"), &made);
    assert!(readme.starts_with("# Word Game\n"));
    assert!(readme.contains("tests/golden/word-game/root@552x768.png"));
    assert!(!readme.contains("Tally") && !readme.contains("tally"));
}

/// What one set of `dsn new`'s answers writes: the golden sizes, whether
/// the X3's walks and the touch-only ones stay, and the README's pictures.
struct Variant {
    requires: &'static [&'static str],
    /// The readers ticked; `None`: every one the answers allow.
    readers: Option<&'static [Board]>,
    goldens: &'static str,
    x3_walks: bool,
    touch_walks: bool,
    pictures: &'static [&'static str],
}

const VARIANTS: [Variant; 8] = [
    // The defaults: keys and touch, no PSRAM, every reader (as --yes).
    Variant {
        requires: &[],
        readers: None,
        goldens: r#"goldens = ["480x800", "528x792", "552x768"]"#,
        x3_walks: true,
        touch_walks: true,
        pictures: &["three-by-keys.png", "root@552x768.png"],
    },
    Variant {
        requires: &["touch"],
        readers: None,
        goldens: r#"goldens = ["480x800", "552x768"]"#,
        x3_walks: false,
        touch_walks: true,
        pictures: &["three-by-keys.png", "root@552x768.png"],
    },
    Variant {
        requires: &["buttons"],
        readers: None,
        goldens: r#"goldens = ["480x800", "528x792", "552x768"]"#,
        x3_walks: true,
        touch_walks: false,
        pictures: &["three-by-keys.png", "root@552x768.png"],
    },
    Variant {
        requires: &["psram"],
        readers: None,
        goldens: r#"goldens = ["480x800", "552x768"]"#,
        x3_walks: false,
        touch_walks: true,
        pictures: &["three-by-keys.png", "root@552x768.png"],
    },
    Variant {
        requires: &[],
        readers: Some(&[Board::X4]),
        goldens: r#"goldens = ["480x800"]"#,
        x3_walks: false,
        touch_walks: false,
        pictures: &["three-by-keys.png"],
    },
    Variant {
        requires: &[],
        readers: Some(&[Board::EegoA4]),
        goldens: r#"goldens = ["552x768"]"#,
        x3_walks: false,
        touch_walks: true,
        pictures: &["root@552x768.png"],
    },
    Variant {
        requires: &[],
        readers: Some(&[Board::X3]),
        goldens: r#"goldens = ["528x792"]"#,
        x3_walks: true,
        touch_walks: false,
        pictures: &["x3-add@528x792.png"],
    },
    Variant {
        requires: &["touch", "psram"],
        readers: Some(&[Board::Picco, Board::Sticky]),
        goldens: r#"goldens = ["480x800"]"#,
        x3_walks: false,
        touch_walks: true,
        pictures: &["three-by-keys.png"],
    },
];

fn variant_app(variant: &Variant) -> NewApp {
    let mut made = app("word-game", "Word Game");
    made.manifest.requires = variant.requires.iter().map(ToString::to_string).collect();
    made.readers = match variant.readers {
        Some(boards) => READERS
            .into_iter()
            .filter(|reader| boards.contains(&reader.board))
            .collect(),
        None => readers_for(&made.manifest.requires),
    };
    made
}

#[test]
fn the_answers_decide_the_goldens_the_walks_and_the_pictures() {
    let scenarios = "tests/tally.scenarios";
    for variant in &VARIANTS {
        let made = variant_app(variant);
        let label = format!("{:?} on {:?}", variant.requires, variant.readers);
        let (_, settings) = render("dsn.toml", template("dsn.toml"), &made);
        assert!(
            settings.lines().any(|line| line == variant.goldens),
            "{label}: {settings}"
        );
        assert!(settings.starts_with("#:schema https://"), "{label}");
        let (_, walks) = render(scenarios, template(scenarios), &made);
        assert!(walks.contains("walk root "), "{label}: the keys walks stay");
        assert_eq!(walks.contains("board=buttons"), variant.x3_walks, "{label}");
        assert_eq!(
            walks.contains("board=touch"),
            variant.touch_walks,
            "{label}"
        );
        assert!(
            read_spec_text(scenarios, &walks).is_ok(),
            "{label}: it parses"
        );
        let (_, readme) = render("README.md", template("README.md"), &made);
        let pictures: Vec<&str> = readme
            .lines()
            .filter_map(|line| {
                line.trim()
                    .strip_prefix("<img src=\"tests/golden/word-game/")
            })
            .map(|rest| rest.split('"').next().unwrap())
            .collect();
        assert_eq!(pictures, variant.pictures, "{label}");
    }
}

#[test]
fn the_defaults_make_the_template_itself() {
    let made = variant_app(&VARIANTS[0]);
    let (_, settings) = render("dsn.toml", template("dsn.toml"), &made);
    assert_eq!(
        settings,
        template("dsn.toml"),
        "the template keeps what --yes writes"
    );
    let schema_line = format!("#:schema {}\n", crate::settings::SCHEMA);
    assert!(
        settings.starts_with(&schema_line),
        "an editor finds the settings' schema"
    );
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../templates/xpui-app/app.json")).unwrap();
    assert_eq!(manifest[SCHEMA_KEY], SCHEMA, "and the manifest's");
}

#[test]
fn how_it_is_driven_and_psram_make_requires() {
    for driven in Driven::ALL {
        for psram in [false, true] {
            let requires = requires(driven, psram);
            assert_eq!(Driven::of(&requires), driven);
            assert_eq!(requires.iter().any(|need| need == "psram"), psram);
            assert!(
                requires
                    .iter()
                    .all(|need| REQUIREMENTS.contains(&need.as_str()))
            );
        }
    }
    assert_eq!(requires(Driven::KeysAndTouch, false), Vec::<String>::new());
    let boards = |requires: &[String]| -> Vec<Board> {
        readers_for(requires)
            .iter()
            .map(|reader| reader.board)
            .collect()
    };
    let every: Vec<Board> = READERS.iter().map(|reader| reader.board).collect();
    assert_eq!(boards(&[]), every);
    assert_eq!(
        boards(&requires(Driven::KeysOnly, false)),
        every,
        "every reader has keys"
    );
    let large = [Board::X4Pro, Board::Picco, Board::EegoA4, Board::Sticky];
    assert_eq!(boards(&requires(Driven::TouchOnly, false)), large);
    assert_eq!(boards(&requires(Driven::KeysAndTouch, true)), large);
}

#[test]
fn every_board_is_a_reader_with_a_screen() {
    for board in Board::value_variants() {
        let reader = READERS.iter().find(|reader| reader.board == *board);
        let reader = reader.unwrap_or_else(|| panic!("{board:?} is not among the readers"));
        assert!(parse_size(reader.screen).is_some(), "{board:?}");
    }
    let sizes = golden_sizes(&READERS);
    assert_eq!(sizes, ["480x800", "528x792", "552x768"]);
    assert_eq!(golden_sizes(&READERS[1..2]), ["480x800"]);
}

#[test]
fn a_reader_that_cannot_run_the_app_is_refused() {
    let mut made = app("word-game", "Word Game");
    made.manifest.requires = vec!["touch".into()];
    let scratch = std::env::temp_dir().join(format!("dsn-new-readers-{}", std::process::id()));
    made.folder = scratch.join("word-game");
    assert!(create(&made).is_err(), "the X3 has no touch");
    made.readers.clear();
    assert!(create(&made).is_err(), "no reader at all");
    assert!(!made.folder.exists(), "nothing is written");
}

#[test]
fn only_the_app_struct_and_the_title_name_the_app_in_code() {
    for (path, text) in TEMPLATE {
        let rust = std::path::Path::new(path).extension() == Some("rs".as_ref());
        if rust && !["src/main.rs", "src/screen.rs"].contains(&path) {
            assert!(
                !text.contains("Tally") && !text.contains("tally"),
                "{path} names the template, and dsn new renames only main.rs and screen.rs"
            );
        }
    }
}

#[test]
fn makes_a_folder_and_refuses_a_full_one() {
    let scratch = std::env::temp_dir().join(format!("dsn-new-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let mut made = app("word-game", "Word Game");
    made.folder = scratch.join("word-game");
    made.manifest.icon = Some(icon_name("word-game"));
    let files = create(&made).unwrap();
    assert_eq!(
        files.len(),
        TEMPLATE.len() + 2,
        "the template, the manifest and the icon"
    );
    assert_eq!(
        std::fs::read(made.folder.join("word-game.png")).unwrap(),
        ICON
    );
    assert!(made.folder.join("dsn.toml").is_file());
    assert!(made.folder.join("tests/unit/src/tests.rs").is_file());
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
    assert!(
        is_id(&stand_in_id("word_game-2")),
        "the stand-in is an identifier for any name"
    );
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
fn the_icon_is_one_a_manifest_may_name() {
    let icon = crate::project::manifest::icon::read(ICON).unwrap();
    assert_eq!((icon.width, icon.height), (64, 64));
    assert!(!icon.has_colour && !icon.has_transparency);
    assert!(icon.shades <= crate::project::manifest::icon::MOST_SHADES);
}

#[test]
fn a_new_app_starts_at_its_packages_version() {
    let line = format!("version = \"{FIRST_VERSION}\"");
    assert!(
        template("Cargo.toml").lines().any(|text| text == line),
        "the template's Cargo.toml has {line}"
    );
}
