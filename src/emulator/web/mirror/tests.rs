use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use crate::emulator::web::mirror::{Mirror, MirrorError};
use crate::emulator::web::server::request::read_head;

/// Path to `ETag` and contents.
type Files = Arc<Mutex<HashMap<String, (String, Vec<u8>)>>>;
/// Each request's path and `If-None-Match`.
type Asked = Arc<Mutex<Vec<(String, Option<String>)>>>;

/// A stand-in for the hosted page: its files each with its `ETag`, and every
/// request it got (path, If-None-Match).
struct Upstream {
    url: String,
    files: Files,
    asked: Asked,
}

impl Upstream {
    fn start() -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("binds");
        let url = format!(
            "http://127.0.0.1:{}",
            listener.local_addr().expect("a port").port()
        );
        let files: Files = Arc::default();
        let asked: Asked = Arc::default();
        let (served, log) = (Arc::clone(&files), Arc::clone(&asked));
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let head = String::from_utf8(read_head(&mut stream).unwrap_or_default())
                    .unwrap_or_default();
                let path = head.split(' ').nth(1).unwrap_or("").to_owned();
                let tag = head.lines().find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("if-none-match")
                        .then(|| value.trim().to_owned())
                });
                log.lock().unwrap().push((path.clone(), tag.clone()));
                let file = served.lock().unwrap().get(&path).cloned();
                let answer = match file {
                    Some((etag, _)) if tag.as_deref() == Some(etag.as_str()) => {
                        b"HTTP/1.1 304 Not Modified\r\nConnection: close\r\n\r\n".to_vec()
                    }
                    Some((etag, body)) => {
                        let mut answer = format!(
                            "HTTP/1.1 200 OK\r\nETag: {etag}\r\nContent-Length: {}\r\n\
                             Connection: close\r\n\r\n",
                            body.len()
                        )
                        .into_bytes();
                        answer.extend(body);
                        answer
                    }
                    None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\
                              Connection: close\r\n\r\n"
                        .to_vec(),
                };
                let _ = stream.write_all(&answer);
            }
        });
        Upstream { url, files, asked }
    }

    fn put(&self, path: &str, etag: &str, body: &[u8]) {
        self.files
            .lock()
            .unwrap()
            .insert(path.into(), (etag.into(), body.to_vec()));
    }

    /// The requests since the last call.
    fn take_asked(&self) -> Vec<(String, Option<String>)> {
        std::mem::take(&mut *self.asked.lock().unwrap())
    }
}

fn cache(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dsn-mirror-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn read(mirror: &Mirror, path: &str) -> Vec<u8> {
    fs::read(mirror.file(path).expect("served")).expect("kept")
}

#[test]
fn fetches_a_file_once_a_run_and_keeps_it() {
    let upstream = Upstream::start();
    upstream.put("/runtime.js", "\"one\"", b"first");
    let dir = cache("once");
    let mirror = Mirror::new(&upstream.url, &dir);
    assert_eq!(read(&mirror, "/runtime.js"), b"first");
    assert_eq!(read(&mirror, "/runtime.js"), b"first");
    assert_eq!(upstream.take_asked(), [("/runtime.js".into(), None)]);
    assert_eq!(
        fs::read(dir.join("files/runtime.js")).expect("kept"),
        b"first"
    );
}

#[test]
fn a_new_run_asks_whether_a_kept_file_changed() {
    let upstream = Upstream::start();
    upstream.put("/runtime.js", "\"one\"", b"first");
    let dir = cache("changed");
    read(&Mirror::new(&upstream.url, &dir), "/runtime.js");
    upstream.take_asked();

    assert_eq!(
        read(&Mirror::new(&upstream.url, &dir), "/runtime.js"),
        b"first"
    );
    assert_eq!(
        upstream.take_asked(),
        [("/runtime.js".into(), Some("\"one\"".into()))],
        "asked with its `ETag`, answered 304"
    );

    upstream.put("/runtime.js", "\"two\"", b"second");
    assert_eq!(
        read(&Mirror::new(&upstream.url, &dir), "/runtime.js"),
        b"second"
    );
    upstream.take_asked();
    read(&Mirror::new(&upstream.url, &dir), "/runtime.js");
    assert_eq!(
        upstream.take_asked(),
        [("/runtime.js".into(), Some("\"two\"".into()))],
        "keeps the new ETag"
    );
}

#[test]
fn never_asks_again_for_a_kept_asset() {
    let upstream = Upstream::start();
    upstream.put("/assets/main-Ab12.js", "\"a\"", b"main");
    let dir = cache("assets");
    read(&Mirror::new(&upstream.url, &dir), "/assets/main-Ab12.js");
    upstream.take_asked();
    assert_eq!(
        read(&Mirror::new(&upstream.url, &dir), "/assets/main-Ab12.js"),
        b"main"
    );
    assert_eq!(upstream.take_asked(), []);
}

#[test]
fn serves_the_kept_copy_without_a_network() {
    let upstream = Upstream::start();
    upstream.put("/index.html", "\"i\"", b"<html>");
    let dir = cache("offline");
    read(&Mirror::new(&upstream.url, &dir), "/index.html");

    let closed = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("binds");
    let nowhere = format!("http://127.0.0.1:{}", closed.local_addr().unwrap().port());
    drop(closed);
    let offline = Mirror::new(&nowhere, &dir);
    assert_eq!(read(&offline, "/index.html"), b"<html>");
    assert!(matches!(
        offline.file("/runtime.js"),
        Err(MirrorError::Unavailable(_))
    ));
}

#[test]
fn says_when_the_page_has_no_such_file() {
    let upstream = Upstream::start();
    let mirror = Mirror::new(&upstream.url, &cache("missing"));
    assert!(matches!(
        mirror.file("/favicon.ico"),
        Err(MirrorError::NotFound)
    ));
}
