//! .cargo/config.toml: dessen's link script, and the memory the app asks for.

use crate::findings::Findings;
use crate::project::Project;
use crate::project::check::cargo::nearest;
use crate::report::boards::APP_MEMORY;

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
        Some(memory) if memory > APP_MEMORY => findings.warn(
            format!("{shown}: APP_MEM is {memory}, more than the {APP_MEMORY} every app gets"),
            "boards without PSRAM give an app 128 KB at most; keep an app within 64 KB",
        ),
        _ => findings.good(format!("{shown}: links with dessen.ld")),
    }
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
