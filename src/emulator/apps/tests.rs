use std::fs;
use std::path::{Path, PathBuf};

use crate::emulator::apps::{Apps, built_at};

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("dsn-apps-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn built_app(folder: &Path) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join("app.bin"), b"image").unwrap();
    fs::write(folder.join("manifest.json"), b"{}").unwrap();
}

fn names(path: &Path) -> Option<Vec<String>> {
    built_at(path)
        .unwrap()
        .map(|apps| apps.into_iter().map(|(_, name)| name).collect())
}

#[test]
fn an_app_built_without_cargo_is_found_by_its_folder_or_its_image() {
    let root = scratch("one");
    let plugins = root.join("build/sd/plugins");
    built_app(&plugins.join("hello_xpui"));
    built_app(&plugins.join("dice_zig"));

    assert_eq!(names(&plugins.join("hello_xpui")).unwrap(), ["hello_xpui"]);
    assert_eq!(
        names(&plugins.join("hello_xpui/app.bin")).unwrap(),
        ["hello_xpui"]
    );
    let (folder, _) = &built_at(&plugins.join("dice_zig/app.bin"))
        .unwrap()
        .unwrap()[0];
    assert!(folder.ends_with("build/sd/plugins/dice_zig"));
    assert_eq!(names(&plugins).unwrap(), ["dice_zig", "hello_xpui"]);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_project_or_a_folder_without_apps_is_built() {
    let root = scratch("project");
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"word-game\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    assert_eq!(names(&root), None);
    assert_eq!(names(&root.join("src")), None);

    // A package's folder is built, even with a built app in a folder of it.
    built_app(&root.join("dist"));
    assert_eq!(names(&root), None);
    assert_eq!(names(&root.join("dist")).unwrap(), ["dist"]);
    assert_eq!(names(&root.join("gone")), None);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_file_other_than_app_bin_is_refused() {
    let root = scratch("file");
    fs::write(root.join("hello_xpui.bin"), b"image").unwrap();
    let problem = built_at(&root.join("hello_xpui.bin")).unwrap_err();
    assert!(problem.to_string().contains("is not an app dsn can run"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn only_one_app_can_open_at_boot() {
    let one = Apps {
        plugins: vec![(PathBuf::from("/apps/dice"), "dice".to_string())],
        runs: PathBuf::from("/cache/emulator"),
        root: None,
    };
    assert_eq!(one.only(), Some("dice"));
    let two = Apps {
        plugins: vec![
            (PathBuf::from("/apps/dice"), "dice".to_string()),
            (PathBuf::from("/apps/hello"), "hello".to_string()),
        ],
        root: Some(PathBuf::from("/apps")),
        ..one
    };
    assert_eq!(two.only(), None);
    assert_eq!(
        two.show(Path::new("/apps/build/emulator")),
        "build/emulator"
    );
    assert_eq!(two.show(Path::new("/cache/emulator")), "/cache/emulator");
}
