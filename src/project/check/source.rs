//! The source: no unsafe code.

use crate::findings::Findings;
use crate::project::Project;

pub(super) fn source(project: &Project, findings: &mut Findings) {
    let main = project.root.join("src").join("main.rs");
    let Ok(text) = std::fs::read_to_string(&main) else {
        return;
    };
    if !text.contains("#![forbid(unsafe_code)]") {
        findings.warn(
            "src/main.rs does not forbid unsafe code",
            "dessen apps use no unsafe: #![forbid(unsafe_code)]",
        );
    }
}
