//! The built image: a dessen image that asks for no more than the ceiling,
//! and runs on a device's default VM.

use crate::findings::Findings;
use crate::image::header::Header;
use crate::project::manifest::requires_psram;
use crate::project::{Project, TARGETS};
use crate::report::boards::{ceiling, ceiling_words};
use crate::report::numbers::bytes;

pub(super) fn image(project: &Project, findings: &mut Findings) {
    let path = project.release_image();
    let Ok(contents) = std::fs::read(&path) else {
        return; // not built yet: dsn build checks it
    };
    let shown = project.show(&path);
    let psram = requires_psram(&project.manifest);
    match Header::read(&contents) {
        Ok(header) if header.memory_size > ceiling(psram) => findings.error(
            format!(
                "{shown} asks for {}, over the {}",
                bytes(header.memory_size),
                ceiling_words(psram)
            ),
            "cut it down: dsn report --by crate shows the code, dsn test --peaks the heap and stack",
        ),
        Ok(header) => {
            findings.good(format!(
                "{shown}: dessen API {}, {}, asks for {}",
                header.api_version,
                header.instruction_set(),
                bytes(header.memory_size)
            ));
            if header.compressed {
                findings.warn(
                    format!("{shown} uses compressed instructions"),
                    format!(
                        "a device's VM is built without them (DVM_RVC=0, the default) and \
                         refuses it: build for {} ([build] target in .cargo/config.toml)",
                        TARGETS[0]
                    ),
                );
            }
        }
        Err(problem) => findings.error(format!("{shown}: {problem}"), "dsn build makes it again"),
    }
}
