//! One connection: one request, one answer, then the connection closes.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;

use crate::emulator::web::mirror::{Mirror, MirrorError};
use crate::emulator::web::server::content_type::content_type;
use crate::emulator::web::server::is_servable;
use crate::emulator::web::server::request::{self, Method};
use crate::emulator::web::server::response::Response;

/// What the server serves, and from where.
pub struct Site {
    pub files: HashMap<String, PathBuf>,
    pub mirror: Option<Mirror>,
    /// `http://127.0.0.1:<port>`: the only page it answers.
    pub origin: String,
}

pub fn handle(mut stream: TcpStream, site: &Site) {
    // A client that stops talking does not keep a thread forever.
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    // The client may already be gone; nobody is left to tell.
    let _ = answer(&mut stream, site);
}

fn answer(stream: &mut TcpStream, site: &Site) -> io::Result<()> {
    let head = request::read_head(stream)?;
    let Ok(request) = request::parse(&head) else {
        return send(stream, &Response::error(400, "Bad Request"), true);
    };
    let with_body = request.method != Method::Head;
    if request
        .origin
        .as_deref()
        .is_some_and(|given| given != site.origin)
    {
        return send(stream, &Response::error(403, "Forbidden"), with_body);
    }
    if request.method == Method::Other {
        let refused = Response::error(405, "Method Not Allowed");
        return send(stream, &refused, true);
    }
    let path = if request.path == "/" {
        "/index.html"
    } else {
        request.path.as_str()
    };
    let host_path = match find(site, path) {
        Ok(host_path) => host_path,
        Err(response) => return send(stream, &response, with_body),
    };
    let Ok(mut file) = File::open(&host_path) else {
        return send(stream, &Response::error(404, "Not Found"), with_body);
    };
    let length = file.metadata()?.len();
    send(stream, &Response::file(content_type(path), length), false)?;
    if with_body {
        io::copy(&mut file, stream)?;
    }
    stream.flush()
}

/// The file to answer `path` with: one of the site's own, else the page's
/// kept copy.
fn find(site: &Site, path: &str) -> Result<PathBuf, Response> {
    if let Some(host_path) = site.files.get(path) {
        return Ok(host_path.clone());
    }
    let not_found = Response::error(404, "Not Found");
    let Some(mirror) = site.mirror.as_ref().filter(|_| is_servable(path)) else {
        return Err(not_found);
    };
    mirror.file(path).map_err(|error| match error {
        MirrorError::NotFound => not_found,
        MirrorError::Unavailable(why) => {
            eprintln!("dsn: eink-qemu's page: {why}");
            Response::error(502, "Bad Gateway")
        }
    })
}

fn send(stream: &mut TcpStream, response: &Response, with_body: bool) -> io::Result<()> {
    stream.write_all(&response.head())?;
    if with_body {
        stream.write_all(response.body())?;
    }
    stream.flush()
}
