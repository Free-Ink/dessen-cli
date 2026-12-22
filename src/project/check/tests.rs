use crate::findings::{Findings, Level};
use crate::project::Project;
use crate::project::check::cargo::cargo;
use crate::project::check::image::image;
use crate::project::check::linking::{defined, inlines, link_settings};
use crate::project::check::menu_entry::manifest_file;
use crate::project::check::toolchain::toolchain;

#[test]
fn reads_defined_symbols() {
    let config = r#"rustflags = ["-C", "link-arg=--defsym=APP_MEM=65536", "-C", "link-arg=--defsym=APP_STACK=0x2000"]"#;
    assert_eq!(defined(config, "APP_MEM"), Some(65_536));
    assert_eq!(defined(config, "APP_STACK"), Some(0x2000));
    assert_eq!(defined(config, "APP_HEAP"), None);
    let twice = "\"link-arg=--defsym=APP_MEM=65536\"\n[target.'cfg(target_arch = \"riscv32\")']\n\
                 rustflags = [\"-C\", \"link-arg=--defsym=APP_MEM=163840\"]";
    assert_eq!(defined(twice, "APP_MEM"), Some(163_840), "the largest");
}

/// An app that requires psram may link past 64 KB, within what a PSRAM board
/// gives an app; any other app may not.
#[test]
fn an_app_that_requires_psram_links_past_64_kb() {
    let folder = std::env::temp_dir().join(format!("dsn-check-psram-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join(".cargo")).expect("a folder");
    std::fs::write(
        folder.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .expect("written");
    std::fs::write(
        folder.join(".cargo/config.toml"),
        "rustflags = [\"-C\", \"link-arg=-Tdessen.ld\", \"-C\", \"link-arg=--defsym=APP_MEM=163840\"]\n",
    )
    .expect("written");
    let errors = |manifest: &str| {
        std::fs::write(folder.join("app.json"), manifest).expect("written");
        let mut findings = Findings::default();
        link_settings(&Project::find(&folder).expect("an app"), &mut findings);
        findings
            .list
            .into_iter()
            .filter(|finding| finding.level == Level::Error)
            .count()
    };
    assert_eq!(errors("{ \"title\": \"Demo\" }"), 1, "64 KB at most");
    assert_eq!(
        errors("{ \"title\": \"Demo\", \"requires\": [\"psram\"] }"),
        0
    );
    let _ = std::fs::remove_dir_all(&folder);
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

#[test]
fn an_xpui_app_reaches_the_device_through_xpui_dessen_alone() {
    let folder = std::env::temp_dir().join(format!("dsn-check-route-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    let findings = |dependencies: &str| {
        std::fs::write(
            folder.join("Cargo.toml"),
            format!(
                "[package]\nname = \"tally\"\nversion = \"0.1.0\"\n\n[features]\ninspect = []\n\n\
                 [dependencies]\n{dependencies}\n[profile.release]\nopt-level = \"z\"\npanic = \"abort\"\n"
            ),
        )
        .expect("written");
        let mut findings = Findings::default();
        cargo(&Project::find(&folder).expect("an app"), &mut findings);
        findings
            .list
            .into_iter()
            .filter(|finding| finding.level != Level::Good)
            .map(|finding| finding.message)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        findings("xpui = \"0.2\"\nxpui-dessen = \"0.2\"\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        findings("dessen = \"0.1\"\n"),
        Vec::<String>::new(),
        "a plain dessen app"
    );
    assert_eq!(
        findings("xpui-dessen = \"0.2\"\ndessen = \"0.1\"\n"),
        ["Cargo.toml depends on dessen as well as xpui-dessen"]
    );
    assert_eq!(
        findings("xpui = \"0.2\"\n"),
        ["Cargo.toml depends on neither dessen nor xpui-dessen"]
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_toolchain_names_the_apps_target_rv32imc_or_rv32im() {
    let folder = std::env::temp_dir().join(format!("dsn-check-target-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join(".cargo")).expect("a folder");
    let write = |file: &str, text: &str| std::fs::write(folder.join(file), text).expect("written");
    write(
        "Cargo.toml",
        "[package]\nname = \"tally\"\nversion = \"0.1.0\"\n",
    );
    let findings = |target: &str, targets: &str| {
        write(
            ".cargo/config.toml",
            &format!("[build]\ntarget = \"{target}\"\n"),
        );
        write(
            "rust-toolchain.toml",
            &format!("[toolchain]\ntargets = [\"{targets}\"]\n"),
        );
        let mut findings = Findings::default();
        toolchain(&Project::find(&folder).expect("an app"), &mut findings);
        findings
            .list
            .into_iter()
            .map(|finding| (finding.level, finding.message))
            .collect::<Vec<_>>()
    };
    let imc = "riscv32imc-unknown-none-elf";
    let im = "riscv32im-unknown-none-elf";
    assert_eq!(
        findings(imc, imc),
        [(Level::Good, format!("rust-toolchain.toml: {imc}"))]
    );
    assert_eq!(
        findings(im, im),
        [(Level::Good, format!("rust-toolchain.toml: {im}"))]
    );
    assert_eq!(
        findings(im, imc),
        [(
            Level::Warning,
            format!("rust-toolchain.toml does not name {im}")
        )],
        "riscv32im is not found inside riscv32imc"
    );
    assert_eq!(
        findings("riscv32imac-unknown-none-elf", imc)[0],
        (
            Level::Error,
            "the app is built for riscv32imac-unknown-none-elf".to_string()
        )
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// Two scenario files of one app share its golden folder: neither file's
/// goldens are stale to the other, and a walk that never runs at the golden
/// size needs none.
#[test]
fn scenario_files_of_one_app_share_its_goldens() {
    use crate::project::check::screens::scenario_file;
    use crate::testing::engine::golden_walks;
    use crate::testing::goldens::{Drawn, Goldens};
    use crate::testing::spec::read_spec;

    let folder = std::env::temp_dir().join(format!("dsn-check-shared-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let tests = folder.join("tests");
    std::fs::create_dir_all(&tests).expect("a folder");
    std::fs::write(
        folder.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .expect("written");
    let files = [
        (
            "browse.scenarios",
            "app = demo\nwalk root :\nwalk wide sizes=800x480 : n\n",
        ),
        ("long.scenarios", "app = demo\nwalk end : n\n"),
    ];
    for (name, text) in files {
        std::fs::write(tests.join(name), text).expect("written");
    }
    for (name, walk) in [("browse.scenarios", "root"), ("long.scenarios", "end")] {
        let spec = read_spec(&tests.join(name).to_string_lossy()).expect("a scenario file");
        let mut goldens = Goldens::open(&spec.golden_root(), &spec.app, "480x800");
        let drawn = Drawn {
            png: walk.as_bytes().to_vec(),
            elements: format!("{walk}\n"),
            ending: "waiting".into(),
        };
        goldens.record(walk, drawn);
        goldens
            .save(&golden_walks(&spec, "480x800"), true, "0.1.0")
            .expect("saved");
    }

    let project = Project::find(&folder).expect("an app");
    let mut findings = Findings::default();
    for (name, _) in files {
        scenario_file(
            &project,
            &tests.join(name),
            &["480x800".to_string()],
            &mut findings,
        );
    }
    let said: Vec<String> = findings
        .list
        .into_iter()
        .map(|finding| format!("{:?} {}", finding.level, finding.message))
        .collect();
    assert_eq!(
        said,
        [
            "Good tests/browse.scenarios: 1 walks, each with its golden",
            "Good tests/long.scenarios: 1 walks, each with its golden",
        ]
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// At a second golden size a walk needs a golden of its own there, and a
/// golden of a walk that is gone is stale at that size alone.
#[test]
fn every_golden_size_needs_its_goldens() {
    use crate::project::check::screens::scenario_file;
    use crate::testing::goldens::{Drawn, Goldens};
    use crate::testing::spec::read_spec;

    let folder = std::env::temp_dir().join(format!("dsn-check-sizes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let tests = folder.join("tests");
    std::fs::create_dir_all(&tests).expect("a folder");
    std::fs::write(
        folder.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .expect("written");
    let file = tests.join("demo.scenarios");
    std::fs::write(&file, "app = demo\nsizes = 480x800 552x768\nwalk root :\n").expect("written");
    let spec = read_spec(&file.to_string_lossy()).expect("a scenario file");
    let drawn = Drawn {
        png: b"root".to_vec(),
        elements: "root\n".into(),
        ending: "waiting".into(),
    };
    let mut tall = Goldens::open(&spec.golden_root(), &spec.app, "480x800");
    tall.record("root", drawn.clone());
    tall.save(&["root".to_string()], true, "0.1.0")
        .expect("saved");
    let mut wide = Goldens::open(&spec.golden_root(), &spec.app, "552x768");
    wide.record("gone", drawn);
    wide.save(&["gone".to_string()], true, "0.1.0")
        .expect("saved");

    let project = Project::find(&folder).expect("an app");
    let mut findings = Findings::default();
    let sizes = ["480x800".to_string(), "552x768".to_string()];
    scenario_file(&project, &file, &sizes, &mut findings);
    let said: Vec<String> = findings
        .list
        .into_iter()
        .map(|finding| format!("{:?} {}", finding.level, finding.message))
        .collect();
    assert_eq!(
        said,
        [
            "Good tests/demo.scenarios: 1 walks, each with its golden",
            "Warning tests/demo.scenarios: 1 of 1 walks have no golden at 552x768 yet",
            "Warning tests/golden/demo: goldens at 552x768 of walks that are gone: gone",
        ]
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// An image built for RV32IMC is warned: a device's default VM refuses it.
#[test]
fn a_compressed_image_is_warned() {
    let folder = std::env::temp_dir().join(format!("dsn-check-compressed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    std::fs::write(
        folder.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .expect("written");
    let project = Project::find(&folder).expect("an app");
    let levels = |version: u32| {
        let mut header = Vec::new();
        for word in [0x314e_5344_u32, 32_768, 16, version] {
            header.extend_from_slice(&word.to_le_bytes());
        }
        let path = project.release_image();
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        std::fs::write(&path, header).expect("written");
        let mut findings = Findings::default();
        image(&project, &mut findings);
        findings
            .list
            .into_iter()
            .map(|finding| (finding.level, finding.message))
            .collect::<Vec<_>>()
    };
    let shown = project.show(&project.release_image());
    assert_eq!(
        levels(1),
        [(
            Level::Good,
            format!("{shown}: dessen API 1, RV32IM, asks for 32,768 B")
        )]
    );
    assert_eq!(
        levels(0x8000_0001),
        [
            (
                Level::Good,
                format!("{shown}: dessen API 1, RV32IMC, asks for 32,768 B")
            ),
            (
                Level::Warning,
                format!("{shown} uses compressed instructions")
            ),
        ]
    );
    let _ = std::fs::remove_dir_all(&folder);
}
