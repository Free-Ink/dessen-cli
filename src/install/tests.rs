use std::fs;
use std::path::PathBuf;

use crate::install::{built_apps, install, is_card, pick_card};

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("dsn-install-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn installs_over_the_app_keeping_what_it_saved() {
    let root = scratch("replace");
    let plugin = root.join("plugin");
    fs::create_dir_all(plugin.join("art")).unwrap();
    fs::write(plugin.join("app.bin"), b"image").unwrap();
    fs::write(plugin.join("manifest.json"), b"{}").unwrap();
    fs::write(plugin.join("art/tiles.bin"), b"tiles").unwrap();

    let card = root.join("card");
    fs::create_dir_all(card.join(".crosspoint")).unwrap();
    fs::create_dir_all(card.join("plugins/word-game")).unwrap();
    fs::create_dir_all(card.join("plugins/other")).unwrap();
    fs::write(card.join("plugins/word-game/app.bin"), b"old image").unwrap();
    fs::write(card.join("plugins/word-game/catalogs.json"), b"saved").unwrap();
    fs::write(card.join("plugins/other/app.bin"), b"theirs").unwrap();

    assert!(is_card(&card) && !is_card(&plugin));
    assert_eq!(pick_card(Some(&card)).unwrap(), card);
    assert!(pick_card(Some(&root.join("gone"))).is_err());

    let placed = install(&plugin, &card, "word-game").unwrap();
    assert_eq!(placed, card.join("plugins/word-game"));
    let mut names: Vec<String> = fs::read_dir(&placed)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["app.bin", "art", "catalogs.json", "manifest.json"]);
    assert_eq!(fs::read(placed.join("app.bin")).unwrap(), b"image");
    assert_eq!(fs::read(placed.join("catalogs.json")).unwrap(), b"saved");
    assert_eq!(fs::read(placed.join("art/tiles.bin")).unwrap(), b"tiles");
    assert_eq!(
        fs::read(card.join("plugins/other/app.bin")).unwrap(),
        b"theirs"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn ejects_a_mount_point_only() {
    use crate::install::is_mount_point;
    let here = std::env::temp_dir();
    assert!(is_mount_point(&here, &here));
    assert!(!is_mount_point(&here.join("card"), &here));
    assert!(!is_mount_point(std::path::Path::new("/"), &here));
}

/// The eject for real, on Linux: `DSN_EJECT_TEST` names a mounted folder.
#[test]
#[ignore = "unmounts DSN_EJECT_TEST: run in a throwaway Linux container"]
fn ejects_for_real() {
    let card = PathBuf::from(std::env::var("DSN_EJECT_TEST").unwrap());
    let inside = card.join("plugins");
    fs::create_dir_all(&inside).unwrap();
    let refused = crate::install::eject(&inside).unwrap_err();
    assert!(
        refused.to_string().contains("is not a mounted card"),
        "{refused}"
    );
    crate::install::eject(&card).unwrap();
    assert!(!inside.exists(), "still mounted");
}

#[test]
fn an_app_needs_what_its_board_has() {
    use crate::emulator::Board;
    use crate::project::manifest::unmet;
    let words = |list: &[&str]| {
        list.iter()
            .map(|word| (*word).to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(unmet(&words(&["touch"]), Board::X3.has()), ["touch"]);
    assert_eq!(
        unmet(&words(&["touch", "psram"]), Board::X4.has()),
        ["touch", "psram"]
    );
    assert_eq!(
        unmet(&words(&["buttons"]), Board::X3.has()),
        Vec::<String>::new()
    );
    for board in [Board::X4Pro, Board::Picco, Board::EegoA4, Board::Sticky] {
        assert_eq!(
            unmet(&words(&["touch", "buttons", "psram"]), board.has()),
            Vec::<String>::new(),
            "{}",
            board.name()
        );
    }
    assert_eq!(unmet(&words(&["stylus"]), Board::Picco.has()), ["stylus"]);
}

#[test]
fn finds_a_built_app_or_the_apps_in_a_folder() {
    let root = scratch("built");
    for name in ["dice", "hello"] {
        fs::create_dir_all(root.join("plugins").join(name)).unwrap();
        fs::write(root.join("plugins").join(name).join("app.bin"), b"image").unwrap();
    }
    fs::create_dir_all(root.join("plugins/notes")).unwrap();
    let names = |folder: PathBuf| -> Vec<String> {
        built_apps(&folder)
            .unwrap()
            .into_iter()
            .map(|(_, name)| name)
            .collect()
    };
    assert_eq!(names(root.join("plugins/dice")), ["dice"]);
    assert_eq!(names(root.join("plugins")), ["dice", "hello"]);
    assert!(built_apps(&root.join("plugins/notes")).is_err());
    assert!(built_apps(&root.join("gone")).is_err());
    fs::remove_dir_all(&root).unwrap();
}
