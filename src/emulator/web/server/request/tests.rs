use crate::emulator::web::server::request::{HEAD_LIMIT, Malformed, Method, parse, read_head};

#[test]
fn reads_a_browser_get() {
    let request = parse(
        b"GET /card.img?v=2 HTTP/1.1\r\nHost: 127.0.0.1:8000\r\n\
          Origin: https://serialx.github.io\r\nSec-Fetch-Mode: cors\r\n\r\n",
    )
    .expect("parses");
    assert_eq!(request.method, Method::Get);
    assert_eq!(request.path, "/card.img");
    assert_eq!(request.origin.as_deref(), Some("https://serialx.github.io"));
}

#[test]
fn keeps_traversal_for_the_router_to_refuse() {
    let request = parse(b"GET /../etc/passwd HTTP/1.1\r\n\r\n").expect("parses");
    assert_eq!(request.path, "/../etc/passwd");
}

#[test]
fn names_other_methods() {
    let request = parse(b"DELETE /card.img HTTP/1.1\r\n\r\n").expect("parses");
    assert_eq!(request.method, Method::Other);
}

#[test]
fn refuses_malformed_heads() {
    for head in [
        &b"GET /card.img HTTP/1.1\r\n"[..],
        b"GET /card.img\r\n\r\n",
        b"GET http://127.0.0.1/card.img HTTP/1.1\r\n\r\n",
        b"GET /card.img HTTP/2\r\n\r\n",
        b"GET  /card.img HTTP/1.1\r\n\r\n",
        b"GET /card.img HTTP/1.1\r\nno colon\r\n\r\n",
        b"GET /\xff HTTP/1.1\r\n\r\n",
    ] {
        assert_eq!(
            parse(head),
            Err(Malformed),
            "{:?}",
            String::from_utf8_lossy(head)
        );
    }
}

#[test]
fn stops_reading_at_the_end_of_the_head() {
    let mut stream = &b"GET / HTTP/1.1\r\n\r\n"[..];
    assert_eq!(
        read_head(&mut stream).expect("reads"),
        b"GET / HTTP/1.1\r\n\r\n"
    );
}

#[test]
fn stops_reading_an_endless_head() {
    let endless = vec![b'a'; HEAD_LIMIT * 4];
    let head = read_head(&mut endless.as_slice()).expect("reads");
    assert!(head.len() >= HEAD_LIMIT && head.len() < HEAD_LIMIT + 1024);
    assert_eq!(parse(&head), Err(Malformed));
}
