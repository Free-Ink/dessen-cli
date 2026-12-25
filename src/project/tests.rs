use std::path::PathBuf;

use anyhow::Result;

use crate::project::{Project, TARGET};

fn project(cargo: &str) -> Result<Project> {
    Project::from_cargo(PathBuf::from("/apps/tally"), toml::from_str(cargo).unwrap())
}

#[test]
fn the_binary_is_the_package_unless_cargo_names_one() {
    let plain = project("[package]\nname = \"tally\"").unwrap();
    assert_eq!(plain.binary, "tally");
    assert_eq!(plain.manifest, PathBuf::from("/apps/tally/app.json"));
    let named = project("[package]\nname = \"tally\"\n[[bin]]\nname = \"counter\"").unwrap();
    assert_eq!(named.binary, "counter");
    assert_eq!(
        named.release_image(),
        PathBuf::from("/apps/tally/build/counter.bin")
    );
}

#[test]
fn several_binaries_need_one_named_after_the_package() {
    let cargo = "[package]\nname = \"tally\"\n[[bin]]\nname = \"one\"\n[[bin]]\nname = \"two\"";
    let problem = project(cargo).err().unwrap();
    assert!(problem.to_string().contains("which is the app?"));
}

#[test]
fn metadata_can_name_the_manifest() {
    let cargo =
        "[package]\nname = \"nook\"\n[package.metadata.dessen]\nmanifest = \"../nook.json\"";
    let named = project(cargo).unwrap();
    assert_eq!(named.manifest, PathBuf::from("/apps/tally/../nook.json"));
}

#[test]
fn the_target_is_the_apps_cargo_config_else_rv32im() {
    let folder = std::env::temp_dir().join(format!("dsn-project-target-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("app/.cargo")).expect("a folder");
    std::fs::write(
        folder.join("app/Cargo.toml"),
        "[package]\nname = \"tally\"\n",
    )
    .expect("written");
    let found = || Project::find(&folder.join("app")).expect("an app");
    assert_eq!(found().target, TARGET);
    assert_eq!(TARGET, "riscv32im-unknown-none-elf");
    std::fs::write(
        folder.join("app/.cargo/config.toml"),
        "[build]\ntarget = \"riscv32imc-unknown-none-elf\"\n",
    )
    .expect("written");
    let rv32imc = found();
    assert_eq!(rv32imc.target, "riscv32imc-unknown-none-elf");
    assert!(
        rv32imc
            .release_elf()
            .ends_with("build/release/riscv32imc-unknown-none-elf/release/tally")
    );
    // A config without [build] target leaves it to the one above it.
    std::fs::write(
        folder.join("app/.cargo/config.toml"),
        "[alias]\nb = \"build\"\n",
    )
    .expect("written");
    std::fs::create_dir_all(folder.join(".cargo")).expect("a folder");
    std::fs::write(
        folder.join(".cargo/config.toml"),
        "[build]\ntarget = \"riscv32imc-unknown-none-elf\"\n",
    )
    .expect("written");
    assert_eq!(found().target, "riscv32imc-unknown-none-elf");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_configuration_reference_names_every_key() {
    let reference = include_str!("../../docs/configuration.md");
    let named = |key: &str| reference.contains(&format!("| `{key}"));
    let lists: [(&str, &[&str]); 5] = [
        ("app.json", &crate::project::manifest::rules::KEYS),
        ("the budget", &crate::report::budget::table::KEYS),
        ("a scenario file", &crate::testing::spec::lines::SETTINGS),
        ("a walk", &crate::testing::spec::lines::WALK_OPTIONS),
        ("app.json", &[crate::project::manifest::SCHEMA_KEY]),
    ];
    for (file, keys) in lists {
        for key in keys {
            assert!(
                named(key),
                "docs/configuration.md has no row for {file}'s {key}"
            );
        }
    }
    for key in &crate::settings::EVERY_KEY {
        assert!(
            named(key.name),
            "docs/configuration.md has no row for {}",
            key.name
        );
    }
    for key in ["manifest", "tests"] {
        assert!(named(key), "[package.metadata.dessen] {key}");
    }
}
