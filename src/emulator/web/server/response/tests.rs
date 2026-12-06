use crate::emulator::web::server::response::Response;

fn head_text(response: &Response) -> String {
    String::from_utf8(response.head()).expect("ASCII")
}

#[test]
fn a_file_is_isolated_and_for_its_own_origin() {
    let head = head_text(&Response::file("application/wasm", 1234));
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
    for line in [
        "Cross-Origin-Opener-Policy: same-origin\r\n",
        "Cross-Origin-Embedder-Policy: require-corp\r\n",
        "Cross-Origin-Resource-Policy: same-origin\r\n",
        "Content-Type: application/wasm\r\n",
        "Content-Length: 1234\r\n",
        "Cache-Control: no-store\r\n",
    ] {
        assert!(head.contains(line), "{line:?} missing from {head:?}");
    }
    assert!(!head.contains("Access-Control"));
    assert!(head.ends_with("Connection: close\r\n\r\n"));
}

#[test]
fn an_error_says_what_it_is() {
    let response = Response::error(404, "Not Found");
    assert!(head_text(&response).starts_with("HTTP/1.1 404 Not Found\r\n"));
    assert_eq!(response.body(), b"404 Not Found\n");
}
