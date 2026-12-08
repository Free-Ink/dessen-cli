//! .cargo/config.toml: dessen's link script, the memory the app asks for,
//! and, for an xpui app, the inline threshold it is measured with.

use crate::findings::Findings;
use crate::project::Project;
use crate::project::check::cargo::nearest;
use crate::report::boards::{APP_MEMORY, CEILING};

pub(super) fn link_settings(project: &Project, findings: &mut Findings) {
    let Some(path) = nearest(project, ".cargo/config.toml") else {
        findings.error(
            "no .cargo/config.toml",
            "it links the app with dessen's link script: -C link-arg=-Tdessen.ld",
        );
        return;
    };
    let shown = project.show(&path);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    if !text.contains("-Tdessen.ld") {
        findings.error(
            format!("{shown} does not link with dessen.ld"),
            "add \"-C\", \"link-arg=-Tdessen.ld\" to the target's rustflags",
        );
        return;
    }
    match defined(&text, "APP_MEM") {
        Some(memory) if memory > APP_MEMORY => findings.error(
            format!("{shown}: APP_MEM is {memory}, more than {APP_MEMORY}"),
            format!(
                "set --defsym=APP_MEM={APP_MEMORY}: every app links within 64 KB, and asks for \
                 {CEILING} B at most, on every board"
            ),
        ),
        _ => findings.good(format!("{shown}: links with dessen.ld")),
    }
    if depends_on_xpui(project) && !inlines(&text) {
        findings.warn(
            format!("{shown} does not set xpui's inline threshold"),
            "add \"-C\", \"llvm-args=-inline-threshold=23\" to the target's rustflags: \
             an xpui app comes out smaller and faster (the app template has it)",
        );
    }
}

/// Whether the app is built on xpui: a dependency named `xpui`.
fn depends_on_xpui(project: &Project) -> bool {
    project
        .cargo
        .get("dependencies")
        .and_then(toml::Value::as_table)
        .is_some_and(|dependencies| dependencies.contains_key("xpui"))
}

/// Whether a config file sets LLVM's inline threshold, outside a comment.
pub(super) fn inlines(text: &str) -> bool {
    text.lines()
        .filter_map(|line| line.split('#').next())
        .any(|code| code.contains("llvm-args=-inline-threshold="))
}

/// The value of `--defsym=NAME=value` in a config file.
pub(super) fn defined(text: &str, name: &str) -> Option<u32> {
    let marker = format!("--defsym={name}=");
    let start = text.find(&marker)? + marker.len();
    let digits: String = text[start..]
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    match digits.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => digits.parse().ok(),
    }
}
