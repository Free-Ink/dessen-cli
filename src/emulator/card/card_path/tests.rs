use crate::emulator::card::card_path::CardPath;

#[test]
fn splits_folders_from_the_file() {
    let path = CardPath::parse("/plugins/hello/app.bin").expect("a valid path");
    assert_eq!(path.relative(), "plugins/hello/app.bin");
    assert_eq!(
        path.folders().collect::<Vec<_>>(),
        ["plugins", "plugins/hello"]
    );
}

#[test]
fn a_file_in_the_root_has_no_folders() {
    let path = CardPath::parse("/book.epub").expect("a valid path");
    assert_eq!(path.folders().count(), 0);
}

#[test]
fn keeps_hidden_folders() {
    assert!(CardPath::parse("/.crosspoint/settings.json").is_ok());
}

#[test]
fn refuses_paths_that_leave_or_skip() {
    for text in [
        "plugins/app.bin",
        "/",
        "/plugins//app.bin",
        "/plugins/",
        "/../app.bin",
        "/plugins/./app.bin",
        "/a:b",
        "/a\\b",
        "/trailing.",
        "/new\nline",
    ] {
        assert!(CardPath::parse(text).is_err(), "{text:?} should be refused");
    }
}

#[test]
fn sorts_without_case_by_component() {
    let upper = CardPath::parse("/Plugins/App.bin").expect("a valid path");
    let lower = CardPath::parse("/plugins/app.bin").expect("a valid path");
    assert_eq!(upper.key(), lower.key());
    // A folder sorts before a sibling file whose name it begins, as in a walk.
    let folder_file = CardPath::parse("/a/b").expect("a valid path");
    let sibling = CardPath::parse("/a.txt").expect("a valid path");
    assert!(folder_file.key() < sibling.key());
}
