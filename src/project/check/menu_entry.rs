//! The manifest file: there, what the firmware reads in it, and the version
//! Cargo.toml gives, which it should repeat.

use crate::findings::Findings;
use crate::project::Project;
use crate::project::manifest::{folder_of, rules, version_of};

pub(super) fn manifest_file(project: &Project, findings: &mut Findings) {
    let shown = project.show(&project.manifest);
    let Ok(text) = std::fs::read_to_string(&project.manifest) else {
        findings.error(
            format!("no {shown}"),
            "the app's menu entry: { \"title\": \"…\", \"description\": \"…\" }",
        );
        return;
    };
    rules::check(&shown, &text, &folder_of(&project.manifest), findings);
    same_version(project, &shown, findings);
}

/// The manifest's version is the package's: one release, one number.
fn same_version(project: &Project, shown: &str, findings: &mut Findings) {
    let package = project
        .cargo
        .get("package")
        .and_then(|package| package.get("version"))
        .and_then(toml::Value::as_str);
    let manifest = version_of(&project.manifest);
    if let (Some(package), Some(manifest)) = (package, manifest)
        && package != manifest
    {
        findings.warn(
            format!("{shown} says version {manifest}, Cargo.toml {package}"),
            "give both the same version when you release",
        );
    }
}
