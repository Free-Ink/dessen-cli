use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;

use crate::emulator::web::mirror::Mirror;
use crate::emulator::web::server::content_type::content_type;
use crate::emulator::web::server::serve;

fn ask(port: u16, request: &str) -> Vec<u8> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connects");
    stream.write_all(request.as_bytes()).expect("sends");
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).expect("reads");
    answer
}

fn split(answer: &[u8]) -> (String, &[u8]) {
    let end = answer
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("a head");
    (
        String::from_utf8_lossy(&answer[..end]).into_owned(),
        &answer[end + 4..],
    )
}

#[test]
fn serves_its_files_to_its_own_page_only() {
    let folder = std::env::temp_dir().join(format!("card-proto-{}-serve", std::process::id()));
    fs::create_dir_all(&folder).expect("makes the folder");
    let card = folder.join("card.img");
    let bytes: Vec<u8> = (0..=255).cycle().take(70_000).collect();
    fs::write(&card, &bytes).expect("writes");
    let server = serve(&[("/card.img", &card)], None, None).expect("serves");
    let port = server.port();
    assert_eq!(server.origin(), format!("http://127.0.0.1:{port}"));

    let answer = ask(
        port,
        &format!("GET /card.img HTTP/1.1\r\nOrigin: http://127.0.0.1:{port}\r\n\r\n"),
    );
    let (head, body) = split(&answer);
    assert!(head.starts_with("HTTP/1.1 200 OK"), "{head}");
    for line in [
        "Cross-Origin-Opener-Policy: same-origin",
        "Cross-Origin-Embedder-Policy: require-corp",
        "Cross-Origin-Resource-Policy: same-origin",
        "Content-Type: application/octet-stream",
    ] {
        assert!(head.contains(line), "{line} missing from {head}");
    }
    assert!(!head.contains("Access-Control"), "{head}");
    assert_eq!(body, bytes.as_slice());

    let answer = ask(port, "HEAD /card.img HTTP/1.1\r\n\r\n");
    let (head, body) = split(&answer);
    assert!(head.contains("Content-Length: 70000"), "{head}");
    assert_eq!(body, b"");

    for path in [
        "/",
        "/other.img",
        "/../card.img",
        "/./card.img",
        "/card.img/",
    ] {
        let answer = ask(port, &format!("GET {path} HTTP/1.1\r\n\r\n"));
        assert!(split(&answer).0.starts_with("HTTP/1.1 404"), "{path}");
    }
    for origin in ["https://serialx.github.io", "http://localhost:1", "null"] {
        let answer = ask(
            port,
            &format!("GET /card.img HTTP/1.1\r\nOrigin: {origin}\r\n\r\n"),
        );
        assert!(split(&answer).0.starts_with("HTTP/1.1 403"), "{origin}");
    }
    let answer = ask(port, "OPTIONS /card.img HTTP/1.1\r\n\r\n");
    assert!(split(&answer).0.starts_with("HTTP/1.1 405"));
    server.stop();
}

#[test]
fn serves_the_page_from_its_kept_copy() {
    let kept = std::env::temp_dir().join(format!("dsn-page-{}-kept", std::process::id()));
    let _ = fs::remove_dir_all(&kept);
    fs::create_dir_all(kept.join("files/assets")).expect("makes the folder");
    fs::write(kept.join("files/index.html"), "<html>").expect("writes");
    fs::write(kept.join("files/assets/app-1.js"), "app()").expect("writes");
    // Kept assets are never asked for again, and nothing listens here.
    let mirror = Mirror::new("http://127.0.0.1:9", &kept);
    let server = serve(&[], Some(mirror), None).expect("serves");
    let port = server.port();

    let answer = ask(port, "GET /?flash=%2Ff.bin HTTP/1.1\r\n\r\n");
    let (head, body) = split(&answer);
    assert!(head.contains("Content-Type: text/html"), "{head}");
    assert_eq!(body, b"<html>");
    let answer = ask(port, "GET /assets/app-1.js HTTP/1.1\r\n\r\n");
    let (head, body) = split(&answer);
    assert!(head.contains("Content-Type: text/javascript"), "{head}");
    assert_eq!(body, b"app()");
    let answer = ask(port, "GET /assets/../index.html HTTP/1.1\r\n\r\n");
    assert!(split(&answer).0.starts_with("HTTP/1.1 404"));
    server.stop();
}

#[test]
fn names_what_each_file_is() {
    for (path, expected) in [
        ("/index.html", "text/html; charset=utf-8"),
        ("/browser-network.mjs", "text/javascript; charset=utf-8"),
        ("/qemu-system-xtensa.wasm", "application/wasm"),
        ("/assets/font.woff2", "font/woff2"),
        ("/card.img", "application/octet-stream"),
        ("/README", "application/octet-stream"),
    ] {
        assert_eq!(content_type(path), expected, "{path}");
    }
}

#[test]
fn refuses_paths_it_could_not_match_exactly() {
    let file = std::path::Path::new("Cargo.toml");
    for path in [
        "card.img",
        "/a/../card.img",
        "/card img",
        "/card.img?x",
        "/%2e%2e",
    ] {
        assert!(serve(&[(path, file)], None, None).is_err(), "{path}");
    }
}

#[test]
fn takes_the_preferred_port_when_free_and_another_when_not() {
    let first = serve(&[], None, None).expect("serves");
    let taken = first.port();
    let second = serve(&[], None, Some(taken)).expect("serves elsewhere");
    assert_ne!(second.port(), taken);
    first.stop();
    let third = serve(&[], None, Some(taken)).expect("serves");
    assert_eq!(third.port(), taken);
}
