//! The built image: a dessen image that asks for no more than an app gets.

use crate::findings::Findings;
use crate::image::header::Header;
use crate::project::Project;
use crate::report::boards::APP_MEMORY;

pub(super) fn image(project: &Project, findings: &mut Findings) {
    let path = project.release_image();
    let Ok(bytes) = std::fs::read(&path) else {
        return; // not built yet: dsn build checks it
    };
    let shown = project.show(&path);
    match Header::read(&bytes) {
        Ok(header) if header.memory_size > APP_MEMORY => findings.warn(
            format!("{shown} asks for {} bytes of memory", header.memory_size),
            format!("dessen apps stay within {APP_MEMORY}: dsn report shows where it goes"),
        ),
        Ok(header) => findings.good(format!(
            "{shown}: dessen API {}, asks for {} bytes",
            header.api_version, header.memory_size
        )),
        Err(problem) => findings.error(format!("{shown}: {problem}"), "dsn build makes it again"),
    }
}
