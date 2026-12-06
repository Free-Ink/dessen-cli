//! A tiny local web server for eink-qemu's web page: on 127.0.0.1, the
//! firmware and the card it is given, and every other path from the page's
//! kept copy ([`Mirror`]), all from one origin. The page takes the firmware
//! and the card as `?flash=<url>&sd=<url>` and reads them with a plain
//! `fetch(url)` (GET, no Range, no credentials).
//!
//! Every answer isolates the page (COOP and COEP: the emulator needs
//! `SharedArrayBuffer`) and is for this origin alone (CORP); a request another
//! site's page makes is refused.

pub mod connection;
pub mod content_type;
pub mod link;
pub mod request;
pub mod response;

use std::collections::HashMap;
use std::io;
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

use crate::emulator::web::mirror::Mirror;
use crate::emulator::web::server::connection::Site;

/// A running server; dropping it stops it.
pub struct Server {
    port: u16,
    stopping: Arc<AtomicBool>,
    accepter: Option<JoinHandle<()>>,
}

/// Serves `files`, each `(url path, host path)` like
/// `("/firmware.bin", Path::new(".pio/build/default/firmware.bin"))`, and
/// every other path from `mirror`, on 127.0.0.1: on `preferred_port` when it
/// is free (one origin from run to run keeps the page's own settings), else
/// on any free port. A file is opened on every request, so a card written
/// again is served as it is now.
///
/// # Errors
///
/// A URL path that is not plain names under `/`, or no free port.
pub fn serve(
    files: &[(&str, &Path)],
    mirror: Option<Mirror>,
    preferred_port: Option<u16>,
) -> io::Result<Server> {
    let mut routes = HashMap::new();
    for (url_path, host_path) in files {
        if !is_servable(url_path) {
            return Err(invalid(format!("cannot serve at {url_path:?}")));
        }
        routes.insert((*url_path).to_owned(), host_path.to_path_buf());
    }
    let listener = preferred_port
        .and_then(|port| TcpListener::bind((Ipv4Addr::LOCALHOST, port)).ok())
        .map_or_else(|| TcpListener::bind((Ipv4Addr::LOCALHOST, 0)), Ok)?;
    let port = listener.local_addr()?.port();
    let site = Arc::new(Site {
        files: routes,
        mirror,
        origin: origin_of(port),
    });
    let stopping = Arc::new(AtomicBool::new(false));
    let accepter = {
        let stopping = Arc::clone(&stopping);
        thread::spawn(move || accept(&listener, &site, &stopping))
    };
    Ok(Server {
        port,
        stopping,
        accepter: Some(accepter),
    })
}

fn origin_of(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}

fn accept(listener: &TcpListener, site: &Arc<Site>, stopping: &AtomicBool) {
    for stream in listener.incoming() {
        if stopping.load(Ordering::SeqCst) {
            break;
        }
        if let Ok(stream) = stream {
            let site = Arc::clone(site);
            thread::spawn(move || connection::handle(stream, &site));
        }
    }
}

impl Server {
    /// The port it listens on, as the tests ask for it.
    #[cfg(test)]
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Where the page and the files are: `http://127.0.0.1:<port>`.
    #[must_use]
    pub fn origin(&self) -> String {
        origin_of(self.port)
    }

    /// Serves until the process ends.
    pub fn wait(mut self) {
        if let Some(accepter) = self.accepter.take() {
            let _ = accepter.join();
        }
    }

    /// Stops it now, as the tests do; dropping it does the same.
    #[cfg(test)]
    pub fn stop(self) {
        drop(self);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(accepter) = self.accepter.take() {
            self.stopping.store(true, Ordering::SeqCst);
            // Wakes the accepting thread, which then sees `stopping`.
            let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, self.port));
            let _ = accepter.join();
        }
    }
}

/// An absolute path of plain names: no `.` or `..`, nothing to decode.
pub fn is_servable(url_path: &str) -> bool {
    url_path.strip_prefix('/').is_some_and(|relative| {
        relative.split('/').all(|name| {
            !name.is_empty()
                && name != "."
                && name != ".."
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-._~".contains(&byte))
        })
    })
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests;
