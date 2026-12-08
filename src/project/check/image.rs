//! The built image: a dessen image that asks for no more than the ceiling.

use crate::findings::Findings;
use crate::image::header::Header;
use crate::project::Project;
use crate::report::boards::CEILING;
use crate::report::numbers::bytes;

pub(super) fn image(project: &Project, findings: &mut Findings) {
    let path = project.release_image();
    let Ok(contents) = std::fs::read(&path) else {
        return; // not built yet: dsn build checks it
    };
    let shown = project.show(&path);
    match Header::read(&contents) {
        Ok(header) if header.memory_size > CEILING => findings.error(
            format!(
                "{shown} asks for {}, over the {} ceiling of every board",
                bytes(header.memory_size),
                bytes(CEILING)
            ),
            "cut it down: dsn report --by crate shows the code, dsn test --peaks the heap and stack",
        ),
        Ok(header) => findings.good(format!(
            "{shown}: dessen API {}, asks for {}",
            header.api_version,
            bytes(header.memory_size)
        )),
        Err(problem) => findings.error(format!("{shown}: {problem}"), "dsn build makes it again"),
    }
}
