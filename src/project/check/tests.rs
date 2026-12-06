use crate::findings::{Findings, Level};
use crate::project::Project;
use crate::project::check::linking::defined;
use crate::project::check::menu_entry::manifest_file;

#[test]
fn reads_defined_symbols() {
    let config = r#"rustflags = ["-C", "link-arg=--defsym=APP_MEM=65536", "-C", "link-arg=--defsym=APP_STACK=0x2000"]"#;
    assert_eq!(defined(config, "APP_MEM"), Some(65_536));
    assert_eq!(defined(config, "APP_STACK"), Some(0x2000));
    assert_eq!(defined(config, "APP_HEAP"), None);
}

#[test]
fn the_manifest_repeats_the_packages_version() {
    let folder = std::env::temp_dir().join(format!("dsn-check-version-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    let write = |file: &str, text: &str| std::fs::write(folder.join(file), text).expect("written");
    write(
        "Cargo.toml",
        "[package]\nname = \"tally\"\nversion = \"0.2.0\"\n",
    );
    let warnings = |manifest_version: &str| {
        write(
            "app.json",
            &format!(
                r#"{{ "title": "Tally", "description": "Counts", "version": "{manifest_version}" }}"#
            ),
        );
        let mut findings = Findings::default();
        manifest_file(&Project::find(&folder).expect("an app"), &mut findings);
        findings
            .list
            .into_iter()
            .filter(|finding| finding.level == Level::Warning)
            .map(|finding| finding.message)
            .collect::<Vec<_>>()
    };
    assert_eq!(warnings("0.2.0"), Vec::<String>::new());
    assert_eq!(
        warnings("0.1.0"),
        ["app.json says version 0.1.0, Cargo.toml 0.2.0"]
    );
}
