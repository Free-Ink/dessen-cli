use std::fs;
use std::path::Path;

use crate::testing::fixtures::storage;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn a_walk_gets_a_copy_of_its_folders() {
    let place = std::env::temp_dir().join(format!("dsn-fixtures-{}", std::process::id()));
    let _ = fs::remove_dir_all(&place);
    let (tests, scratch) = (place.join("tests"), place.join("scratch"));
    write(&tests.join("fixtures/log/.crosspoint/log.jsonl"), "log");
    write(&tests.join("fixtures/log/.dessen/shelf.tsv"), "three books");
    write(&tests.join("fixtures/no-shelf/.dessen/shelf.tsv"), "");
    write(&tests.join("fixtures/server/example.test/api"), "{}");

    assert_eq!(storage("", "", &tests, &scratch), Ok((None, None)));

    // Each folder over the ones before it, hidden folders and all; the
    // network fixtures where they are.
    let (root, net) = storage(
        "fixtures/log,fixtures/no-shelf",
        "fixtures/server",
        &tests,
        &scratch,
    )
    .unwrap();
    let root = root.unwrap();
    assert_eq!(root, scratch.join("fs"));
    assert_eq!(net, Some(tests.join("fixtures/server")));
    let read = |path: &str| fs::read_to_string(root.join(path)).unwrap();
    assert_eq!(read(".crosspoint/log.jsonl"), "log");
    assert_eq!(read(".dessen/shelf.tsv"), "");

    // What the app writes stays in the copy.
    fs::write(root.join(".crosspoint/log.jsonl"), "changed").unwrap();
    let source = tests.join("fixtures/log/.crosspoint/log.jsonl");
    assert_eq!(fs::read_to_string(source).unwrap(), "log");
    // And the second run of the walk, to see it draws the same, gets a fresh one.
    let (again, _) = storage("fixtures/log", "", &tests, &place.join("again")).unwrap();
    let again = again.unwrap().join(".crosspoint/log.jsonl");
    assert_eq!(fs::read_to_string(again).unwrap(), "log");

    let empty = storage("empty", "", &tests, &place.join("other")).unwrap();
    assert_eq!(empty.1, None);
    assert_eq!(fs::read_dir(empty.0.unwrap()).unwrap().count(), 0);

    let missing = storage("fixtures/log,fixtures/nowhere", "", &tests, &scratch);
    assert!(
        missing
            .unwrap_err()
            .starts_with("fs=fixtures/nowhere: no folder ")
    );
    let missing = storage("", "fixtures/offline", &tests, &scratch);
    assert!(
        missing
            .unwrap_err()
            .starts_with("net=fixtures/offline: no folder ")
    );
    fs::remove_dir_all(&place).unwrap();
}
