//! Cargo.toml: the dependencies, features and release profile an app needs.

use std::path::PathBuf;

use crate::compile::INSPECT;
use crate::findings::Findings;
use crate::project::Project;

pub(super) fn cargo(project: &Project, findings: &mut Findings) {
    findings.good(format!(
        "Cargo.toml: package {}, binary {}",
        project.package, project.binary
    ));
    let depends = |name: &str| {
        project
            .cargo
            .get("dependencies")
            .and_then(toml::Value::as_table)
            .is_some_and(|dependencies| dependencies.contains_key(name))
    };
    if depends("xpui-dessen") {
        if depends("dessen") {
            findings.warn(
                "Cargo.toml depends on dessen as well as xpui-dessen",
                "xpui-dessen is an xpui app's one route to the device (its `system` module, \
                 `heap!` and `stack!`): drop dessen, so the app cannot draw around xpui",
            );
        }
    } else if !depends("dessen") {
        findings.error(
            "Cargo.toml depends on neither dessen nor xpui-dessen",
            "one of them gives the app its entry point, image header and link script",
        );
    }
    if !project.has_feature(INSPECT) {
        findings.warn(
            "Cargo.toml has no `inspect` feature",
            "the screen tests' checks name components through it: \
             inspect = [\"xpui/inspect\", \"xpui-dessen/inspect\"]",
        );
    }
    let Some((profile, path)) = release_profile(project) else {
        findings.warn(
            "no [profile.release]",
            "dessen apps build with opt-level = \"z\", lto = true, codegen-units = 1, panic = \"abort\"",
        );
        return;
    };
    let shown = project.show(&path);
    let value = |key: &str| profile.get(key).map(ToString::to_string);
    if value("panic").as_deref() != Some("\"abort\"") {
        findings.warn(
            format!("{shown}: the release build does not abort on panic"),
            "panic = \"abort\": unwinding takes room the app's 64 KB cannot spare",
        );
    }
    if !matches!(value("opt-level").as_deref(), Some("\"z\"" | "\"s\"")) {
        findings.warn(
            format!("{shown}: the release build is not optimized for size"),
            "opt-level = \"z\"",
        );
    }
}

/// The release profile, from the app's Cargo.toml or its workspace's.
pub(super) fn release_profile(project: &Project) -> Option<(toml::Table, PathBuf)> {
    project.root.ancestors().find_map(|folder| {
        let path = folder.join("Cargo.toml");
        let text = std::fs::read_to_string(&path).ok()?;
        let cargo: toml::Table = toml::from_str(&text).ok()?;
        let profile = cargo.get("profile")?.get("release")?.as_table()?.clone();
        Some((profile, path))
    })
}

/// The nearest file named `name` in the app's folder or above it, as cargo
/// and rustup look for them.
pub(super) fn nearest(project: &Project, name: &str) -> Option<PathBuf> {
    project
        .root
        .ancestors()
        .map(|folder| folder.join(name))
        .find(|path| path.is_file())
}
