use crate::findings::{Findings, Level};
use crate::project::Project;
use crate::project::check::linking::{defined, inlines, link_settings};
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

#[test]
fn reads_the_inline_threshold_outside_comments() {
    assert!(inlines(
        r#"rustflags = ["-C", "llvm-args=-inline-threshold=23"]"#
    ));
    assert!(!inlines(
        "# \"-C\", \"llvm-args=-inline-threshold=23\",\nrustflags = []"
    ));
    assert!(!inlines(r#"rustflags = ["-C", "link-arg=--icf=all"]"#));
}

#[test]
fn an_xpui_app_without_the_inline_threshold_is_warned() {
    let folder = std::env::temp_dir().join(format!("dsn-check-inline-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join(".cargo")).expect("a folder");
    let write = |file: &str, text: &str| std::fs::write(folder.join(file), text).expect("written");
    let flags = |extra: &str| {
        format!(
            "[target.riscv32im-unknown-none-elf]\nrustflags = [\"-C\", \"link-arg=-Tdessen.ld\"{extra}]\n"
        )
    };
    let warnings = |dependencies: &str, config: &str| {
        write(
            "Cargo.toml",
            &format!(
                "[package]\nname = \"tally\"\nversion = \"0.1.0\"\n\n[dependencies]\n{dependencies}"
            ),
        );
        write(".cargo/config.toml", config);
        let mut findings = Findings::default();
        link_settings(&Project::find(&folder).expect("an app"), &mut findings);
        findings
            .list
            .into_iter()
            .filter(|finding| finding.level == Level::Warning)
            .map(|finding| finding.message)
            .collect::<Vec<_>>()
    };
    let xpui = "xpui = \"0.1\"\ndessen = \"0.1\"\n";
    assert_eq!(
        warnings(xpui, &flags("")),
        [".cargo/config.toml does not set xpui's inline threshold"]
    );
    let inline = flags(", \"-C\", \"llvm-args=-inline-threshold=23\"");
    assert_eq!(warnings(xpui, &inline), Vec::<String>::new());
    assert_eq!(
        warnings("dessen = \"0.1\"\n", &flags("")),
        Vec::<String>::new(),
        "an app without xpui needs no threshold"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
