use std::path::PathBuf;

use crate::devices::{Device, listed, listed_by_id};
use crate::project::manifest::Manifest;
use crate::project::manifest::store::is_id;
use crate::project::manifest::{REQUIREMENTS, SCHEMA, SCHEMA_KEY};
use crate::scaffold::author::{email_of, id_from, stand_in_id};
use crate::scaffold::choices::{
    Driven, KEYS_WALKS_SCREEN, devices_for, golden_sizes, named_devices, requires,
};
use crate::scaffold::names::{check_name, check_title, name_from_folder, title_from, type_name};
use crate::scaffold::template::{ICON, TEMPLATE, icon_name, render};
use crate::scaffold::{FIRST_VERSION, NewApp, create, is_empty};
use crate::testing::spec::read_spec_text;

fn app(name: &str, title: &str) -> NewApp {
    NewApp {
        name: name.into(),
        manifest: Manifest {
            title: title.into(),
            description: "Words to find".into(),
            ..Manifest::default()
        },
        devices: listed().to_vec(),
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

/// A device of the user's own, as "Not listed" asks for one: 600x960,
/// touch alone, PSRAM.
fn own_device() -> Device {
    Device {
        id: String::new(),
        brand: "Acme".into(),
        name: "Reader 6".into(),
        screen: "600x960".into(),
        chip: String::new(),
        buttons: false,
        touch: true,
        psram: true,
    }
}

/// What one set of `dsn new`'s answers writes: the golden sizes, whether
/// the walks with keys alone and the touch-only ones stay, and the README's
/// pictures.
struct Variant {
    requires: &'static [&'static str],
    /// The devices ticked, by id (`own`: [`own_device`]); `None`: every one
    /// dsn knows that the answers allow.
    devices: Option<&'static [&'static str]>,
    goldens: &'static str,
    /// The scenarios' `sizes`, when it is not the template's.
    sizes: Option<&'static str>,
    keys_walks: bool,
    touch_walks: bool,
    pictures: &'static [&'static str],
}

const VARIANTS: [Variant; 10] = [
    // The defaults: keys and touch, no PSRAM, every device (as --yes).
    Variant {
        requires: &[],
        devices: None,
        goldens: r#"goldens = ["480x800", "528x792", "552x768"]"#,
        sizes: None,
        keys_walks: true,
        touch_walks: true,
        pictures: &["three-by-keys.png", "root@552x768.png"],
    },
    Variant {
        requires: &["touch"],
        devices: None,
        goldens: r#"goldens = ["480x800", "552x768"]"#,
        sizes: None,
        keys_walks: false,
        touch_walks: true,
        pictures: &["three-by-keys.png", "root@552x768.png"],
    },
    Variant {
        requires: &["buttons"],
        devices: None,
        goldens: r#"goldens = ["480x800", "528x792", "552x768"]"#,
        sizes: None,
        keys_walks: true,
        touch_walks: false,
        pictures: &["three-by-keys.png", "root@552x768.png"],
    },
    Variant {
        requires: &["psram"],
        devices: None,
        goldens: r#"goldens = ["480x800", "552x768"]"#,
        sizes: None,
        keys_walks: false,
        touch_walks: true,
        pictures: &["three-by-keys.png", "root@552x768.png"],
    },
    Variant {
        requires: &[],
        devices: Some(&["x4"]),
        goldens: r#"goldens = ["480x800"]"#,
        sizes: None,
        keys_walks: false,
        touch_walks: false,
        pictures: &["three-by-keys.png"],
    },
    Variant {
        requires: &[],
        devices: Some(&["eego_a4"]),
        goldens: r#"goldens = ["552x768"]"#,
        sizes: None,
        keys_walks: false,
        touch_walks: true,
        pictures: &["root@552x768.png"],
    },
    Variant {
        requires: &[],
        devices: Some(&["x3"]),
        goldens: r#"goldens = ["528x792"]"#,
        sizes: None,
        keys_walks: true,
        touch_walks: false,
        pictures: &["x3-add@528x792.png"],
    },
    Variant {
        requires: &["touch", "psram"],
        devices: Some(&["picco", "sticky"]),
        goldens: r#"goldens = ["480x800"]"#,
        sizes: None,
        keys_walks: false,
        touch_walks: true,
        pictures: &["three-by-keys.png"],
    },
    // The X4 and the EEGO A4, ticked from the defaults.
    Variant {
        requires: &[],
        devices: Some(&["x4", "eego_a4"]),
        goldens: r#"goldens = ["480x800", "552x768"]"#,
        sizes: None,
        keys_walks: false,
        touch_walks: true,
        pictures: &["three-by-keys.png", "root@552x768.png"],
    },
    // A device of the user's own alone: touch only, at a screen the
    // template does not run at, which the scenarios' sizes gain.
    Variant {
        requires: &[],
        devices: Some(&["own"]),
        goldens: r#"goldens = ["600x960"]"#,
        sizes: Some("sizes = 480x800 800x480 552x768 1448x1072 600x960"),
        keys_walks: false,
        touch_walks: true,
        pictures: &[],
    },
];

fn variant_app(variant: &Variant) -> NewApp {
    let mut made = app("word-game", "Word Game");
    made.manifest.requires = variant.requires.iter().map(ToString::to_string).collect();
    made.devices = match variant.devices {
        Some(ids) => ids
            .iter()
            .map(|id| match *id {
                "own" => own_device(),
                id => listed_by_id(id).unwrap().clone(),
            })
            .collect(),
        None => devices_for(&made.manifest.requires, listed()),
    };
    made
}

#[test]
fn the_answers_decide_the_goldens_the_walks_and_the_pictures() {
    let scenarios = "tests/tally.scenarios";
    for variant in &VARIANTS {
        let made = variant_app(variant);
        let label = format!("{:?} on {:?}", variant.requires, variant.devices);
        let (_, settings) = render("dsn.toml", template("dsn.toml"), &made);
        assert!(
            settings.lines().any(|line| line == variant.goldens),
            "{label}: {settings}"
        );
        assert!(settings.starts_with("#:schema https://"), "{label}");
        let (_, walks) = render(scenarios, template(scenarios), &made);
        assert!(walks.contains("walk root "), "{label}: the keys walks stay");
        assert_eq!(
            walks.contains("board=buttons"),
            variant.keys_walks,
            "{label}"
        );
        let sizes = variant
            .sizes
            .unwrap_or("sizes = 480x800 800x480 552x768 1448x1072");
        assert!(walks.lines().any(|line| line == sizes), "{label}: {walks}");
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
    let ids = |requires: &[String]| -> Vec<String> {
        devices_for(requires, listed())
            .into_iter()
            .map(|device| device.id)
            .collect()
    };
    let every: Vec<String> = listed().iter().map(|device| device.id.clone()).collect();
    assert_eq!(ids(&[]), every);
    assert_eq!(
        ids(&requires(Driven::KeysOnly, false)),
        every,
        "every device dsn knows has keys"
    );
    let with_touch = [
        "picco",
        "eego_a4",
        "papermono",
        "metalio_eink4",
        "sticky",
        "x4pro",
    ];
    assert_eq!(ids(&requires(Driven::TouchOnly, false)), with_touch);
    let with_psram: Vec<&str> = every
        .iter()
        .map(String::as_str)
        .filter(|id| !["x3", "x4"].contains(id))
        .collect();
    assert_eq!(ids(&requires(Driven::KeysAndTouch, true)), with_psram);
    let own = vec![own_device()];
    assert_eq!(
        devices_for(&requires(Driven::KeysOnly, false), &own),
        Vec::<Device>::new(),
        "no keys"
    );
    assert_eq!(devices_for(&requires(Driven::TouchOnly, true), &own), own);
}

#[test]
fn golden_sizes_put_480x800_first_then_the_smaller() {
    assert_eq!(golden_sizes(listed()), ["480x800", "528x792", "552x768"]);
    let x4 = listed_by_id("x4").unwrap().clone();
    assert_eq!(golden_sizes(std::slice::from_ref(&x4)), ["480x800"]);
    let mut some = vec![own_device(), listed_by_id("eego_a4").unwrap().clone()];
    assert_eq!(golden_sizes(&some), ["552x768", "600x960"]);
    some.push(x4);
    assert_eq!(golden_sizes(&some), ["480x800", "552x768", "600x960"]);
    assert_eq!(
        listed_by_id("x3").unwrap().screen,
        KEYS_WALKS_SCREEN,
        "the walks with keys alone run at the X3's screen"
    );
}

#[test]
fn a_device_that_cannot_run_the_app_is_refused() {
    let mut made = app("word-game", "Word Game");
    made.manifest.requires = vec!["touch".into()];
    let scratch = std::env::temp_dir().join(format!("dsn-new-devices-{}", std::process::id()));
    made.folder = scratch.join("word-game");
    assert!(create(&made).is_err(), "the X3 has no touch");
    made.devices.clear();
    assert!(create(&made).is_err(), "no device at all");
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

/// `--devices`: ids of the devices dsn knows or of the user's own, each one
/// able to run the app.
#[test]
fn devices_are_named_by_id() {
    let known: Vec<Device> = listed().iter().cloned().chain([own_device()]).collect();
    let words = |list: &[&str]| -> Vec<String> { list.iter().map(ToString::to_string).collect() };
    let ids = |devices: Vec<Device>| -> Vec<String> { devices.iter().map(Device::key).collect() };
    let named = named_devices(&words(&["x4", "eego_a4"]), &[], &known).unwrap();
    assert_eq!(ids(named), ["x4", "eego_a4"], "in the order named");
    let own = named_devices(
        &words(&["acme_reader_6", "x4pro"]),
        &words(&["touch"]),
        &known,
    );
    assert_eq!(ids(own.unwrap()), ["acme_reader_6", "x4pro"]);
    let unknown = named_devices(&words(&["x5"]), &[], &known)
        .unwrap_err()
        .to_string();
    assert!(
        unknown.contains("\"x5\" is not a device dsn knows")
            && unknown.contains("x4pro")
            && unknown.ends_with("acme_reader_6"),
        "{unknown}"
    );
    let unable = named_devices(&words(&["x4"]), &words(&["touch"]), &known)
        .unwrap_err()
        .to_string();
    assert!(
        unable.starts_with("the Xteink X4 (x4) cannot run an app that requires touch: these can: ")
            && unable.contains("acme_reader_6"),
        "{unable}"
    );
    let keys_only = named_devices(&words(&["acme_reader_6"]), &words(&["buttons"]), &known);
    assert!(keys_only.is_err(), "the user's device has no keys");
}

/// An app that requires psram links within 128 KB, and says why; any other
/// keeps the template's 64 KB.
#[test]
fn an_app_that_requires_psram_links_within_128_kb() {
    let config = ".cargo/config.toml";
    let mut made = app("word-game", "Word Game");
    let (_, every_board) = render(config, template(config), &made);
    assert_eq!(every_board, template(config));
    assert!(every_board.contains("--defsym=APP_MEM=65536"));
    made.manifest.requires = vec!["psram".into()];
    let (_, psram) = render(config, template(config), &made);
    assert!(
        psram.contains("\"-C\", \"link-arg=--defsym=APP_MEM=131072\","),
        "{psram}"
    );
    assert!(
        !psram.contains("65536") && !psram.contains("61,440"),
        "{psram}"
    );
    assert!(
        psram.contains("# dessen's link script, in at most 128 KB:"),
        "{psram}"
    );
}
