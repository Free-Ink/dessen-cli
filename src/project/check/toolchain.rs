//! rust-toolchain.toml: a pinned compiler that builds RV32IM.

use crate::findings::Findings;
use crate::project::check::cargo::nearest;
use crate::project::{Project, TARGET};

pub(super) fn toolchain(project: &Project, findings: &mut Findings) {
    let Some(path) = nearest(project, "rust-toolchain.toml") else {
        findings.warn(
            "no rust-toolchain.toml",
            format!("pin the compiler xpui is built with, and the {TARGET} target"),
        );
        return;
    };
    let shown = project.show(&path);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    if text.contains("riscv32imc") {
        findings.error(
            format!("{shown} names riscv32imc"),
            format!("the VM decodes no compressed instructions: use {TARGET}"),
        );
    } else if text.contains(TARGET) {
        findings.good(format!("{shown}: {TARGET}"));
    } else {
        findings.warn(
            format!("{shown} does not name {TARGET}"),
            format!("targets = [\"{TARGET}\"], so rustup installs it"),
        );
    }
}
