use std::collections::HashMap;
use std::io::Write;
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use flate2::Compression;
use flate2::write::GzEncoder;
use sha2::{Digest, Sha256};

use crate::emulator::web::server::request::read_head;
use crate::update::install::{checksum_of, hex, install, tarball_name, unpack};
use crate::update::version::is_newer;
use crate::update::{REPOSITORY, Releases, TARGET};

/// Path to status and body.
type Routes = Arc<Mutex<HashMap<String, (u16, Vec<u8>)>>>;

/// A stand-in for GitHub's API.
struct GitHub {
    url: String,
    routes: Routes,
}

impl GitHub {
    fn start() -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("binds");
        let url = format!(
            "http://127.0.0.1:{}",
            listener.local_addr().expect("a port").port()
        );
        let routes: Routes = Arc::default();
        let served = Arc::clone(&routes);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let head = String::from_utf8(read_head(&mut stream).unwrap_or_default())
                    .unwrap_or_default();
                let path = head.split(' ').nth(1).unwrap_or("").to_owned();
                let (status, body) = served
                    .lock()
                    .unwrap()
                    .get(&path)
                    .cloned()
                    .unwrap_or((404, Vec::new()));
                let mut answer = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .into_bytes();
                answer.extend(body);
                let _ = stream.write_all(&answer);
            }
        });
        GitHub { url, routes }
    }

    fn put(&self, path: &str, body: &[u8]) {
        self.routes
            .lock()
            .unwrap()
            .insert(path.into(), (200, body.to_vec()));
    }

    /// Release `version` with `files`, each served from /assets/<name>.
    fn release(&self, version: &str, files: &[(&str, Vec<u8>)]) {
        let assets: Vec<String> = files
            .iter()
            .map(|(name, _)| {
                format!(
                    r#"{{ "name": "{name}", "url": "{}/assets/{name}" }}"#,
                    self.url
                )
            })
            .collect();
        let json = format!(
            r#"{{ "tag_name": "v{version}", "assets": [{}] }}"#,
            assets.join(", ")
        );
        self.put(
            &format!("/repos/{REPOSITORY}/releases/latest"),
            json.as_bytes(),
        );
        for (name, body) in files {
            self.put(&format!("/assets/{name}"), body);
        }
    }
}

/// A gzipped tarball with `dsn` holding `binary`, after a LICENSE, as a
/// release packs them.
fn tarball(binary: &[u8]) -> Vec<u8> {
    let mut builder = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    let license = b"MIT License";
    let mut license_header = tar::Header::new_gnu();
    license_header.set_size(license.len() as u64);
    license_header.set_mode(0o644);
    license_header.set_cksum();
    builder
        .append_data(&mut license_header, "LICENSE", &license[..])
        .expect("appended");
    let mut header = tar::Header::new_gnu();
    header.set_size(binary.len() as u64);
    header.set_mode(0o755);
    header.set_cksum();
    builder
        .append_data(&mut header, "dsn", binary)
        .expect("appended");
    builder
        .into_inner()
        .expect("a tarball")
        .finish()
        .expect("gzipped")
}

/// A dsn that says it is `version`.
fn program(version: &str) -> Vec<u8> {
    format!("#!/bin/sh\necho \"dsn {version} (dessen 1)\"\n").into_bytes()
}

/// A release of `binary` with its SHA256SUMS.
fn release_of(github: &GitHub, version: &str, binary: &[u8]) {
    let tarball = tarball(binary);
    let name = tarball_name(TARGET);
    let sums = format!(
        "{}  {name}\n{}  dsn-other.tar.gz\n",
        hex(&Sha256::digest(&tarball)),
        "0".repeat(64)
    );
    github.release(
        version,
        &[(name.as_str(), tarball), ("SHA256SUMS", sums.into_bytes())],
    );
}

/// A folder with an installed dsn that says it is 0.1.0.
fn installed(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("dsn-update-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    std::fs::write(folder.join("dsn"), program("0.1.0")).expect("written");
    folder
}

fn files_in(folder: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .expect("listed")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn orders_versions() {
    assert!(is_newer("0.2.0", "0.1.0"));
    assert!(is_newer("v1.0.0", "0.9.9"));
    assert!(is_newer("0.10.0", "0.9.0"), "numbers, not text");
    assert!(
        is_newer("1.0.0", "1.0.0-beta.2"),
        "a release after its pre-releases"
    );
    assert!(is_newer("1.0.0-beta.10", "1.0.0-beta.2"));
    assert!(is_newer("1.0.0-beta", "1.0.0-alpha.3"));
    assert!(!is_newer("0.1.0", "0.1.0"));
    assert!(!is_newer("0.1.0", "0.2.0"));
    assert!(
        !is_newer("latest", "0.1.0"),
        "what does not parse is never newer"
    );
}

#[test]
fn reads_the_latest_release() {
    let github = GitHub::start();
    github.release("0.2.0", &[("SHA256SUMS", b"x".to_vec())]);
    let latest = Releases::new(&github.url, None)
        .latest()
        .expect("a release");
    assert_eq!(latest.tag, "v0.2.0");
    assert_eq!(latest.version, "0.2.0");
    assert_eq!(latest.assets[0].name, "SHA256SUMS");
    let problem = Releases::new(&format!("{}/nothing", github.url), None)
        .latest()
        .expect_err("no release");
    assert!(problem.to_string().contains("GH_TOKEN"), "{problem}");
}

#[test]
fn puts_the_new_dsn_in_place() {
    let github = GitHub::start();
    release_of(&github, "0.2.0", &program("0.2.0"));
    let folder = installed("new");
    let releases = Releases::new(&github.url, None);
    let latest = releases.latest().expect("a release");
    install(&releases, &latest, &folder.join("dsn")).expect("installed");
    assert_eq!(
        std::fs::read(folder.join("dsn")).expect("read"),
        program("0.2.0")
    );
    assert_eq!(files_in(&folder), ["dsn"], "nothing left beside it");
}

#[test]
fn keeps_the_old_dsn_when_the_download_is_not_the_release() {
    let github = GitHub::start();
    release_of(&github, "0.2.0", &program("0.2.0"));
    let name = tarball_name(TARGET);
    github.put(&format!("/assets/{name}"), &tarball(b"something else"));
    let folder = installed("tampered");
    let releases = Releases::new(&github.url, None);
    let problem = install(
        &releases,
        &releases.latest().expect("a release"),
        &folder.join("dsn"),
    )
    .expect_err("refused");
    assert!(
        problem
            .to_string()
            .contains("is not the file the release lists"),
        "{problem}"
    );
    assert_eq!(
        std::fs::read(folder.join("dsn")).expect("read"),
        program("0.1.0")
    );
}

#[test]
fn keeps_the_old_dsn_when_the_new_one_does_not_say_its_version() {
    let github = GitHub::start();
    release_of(&github, "0.2.0", &program("0.1.9"));
    let folder = installed("wrong");
    let releases = Releases::new(&github.url, None);
    let problem = install(
        &releases,
        &releases.latest().expect("a release"),
        &folder.join("dsn"),
    )
    .expect_err("refused");
    assert!(problem.to_string().contains("not dsn 0.2.0"), "{problem}");
    assert_eq!(
        std::fs::read(folder.join("dsn")).expect("read"),
        program("0.1.0")
    );
    assert_eq!(files_in(&folder), ["dsn"], "the new file is gone");
}

#[test]
fn reads_checksums_and_tarballs() {
    let sums = "abc  dsn-a.tar.gz\ndef *dsn-b.tar.gz\n";
    assert_eq!(checksum_of(sums, "dsn-a.tar.gz").as_deref(), Some("abc"));
    assert_eq!(checksum_of(sums, "dsn-b.tar.gz").as_deref(), Some("def"));
    assert_eq!(checksum_of(sums, "dsn-c.tar.gz"), None);
    assert_eq!(unpack(&tarball(b"binary")).expect("unpacked"), b"binary");
    assert!(unpack(b"not a tarball").is_err());
}
