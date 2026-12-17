//! rust-toolchain.toml: a pinned compiler that builds the app's target,
//! RV32IM or RV32IMC.

use crate::findings::Findings;
use crate::project::check::cargo::nearest;
use crate::project::{Project, TARGETS};

pub(super) fn toolchain(project: &Project, findings: &mut Findings) {
    let target = project.target.as_str();
    if !TARGETS.contains(&target) {
        findings.error(
            format!("the app is built for {target}"),
            format!(
                "a device's VM runs {}, and {} when built with DVM_RVC=1: \
                 set [build] target in .cargo/config.toml",
                TARGETS[0], TARGETS[1]
            ),
        );
    }
    let Some(path) = nearest(project, "rust-toolchain.toml") else {
        findings.warn(
            "no rust-toolchain.toml",
            format!("pin the compiler xpui is built with, and the {target} target"),
        );
        return;
    };
    let shown = project.show(&path);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    if text.contains(target) {
        findings.good(format!("{shown}: {target}"));
    } else {
        findings.warn(
            format!("{shown} does not name {target}"),
            format!("targets = [\"{target}\"], so rustup installs it"),
        );
    }
}
