//! Reading an HTTP/1.x request head and the little of it the server needs.

use std::io::{self, Read};

/// The longest request head read; a browser's is a few hundred bytes.
pub const HEAD_LIMIT: usize = 16 * 1024;
const HEAD_END: &[u8] = b"\r\n\r\n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
    Other,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub method: Method,
    /// The target without its query: `/card.img?v=2` asks for `/card.img`.
    pub path: String,
    pub origin: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Malformed;

/// The bytes up to the blank line that ends the head (or all there was, up
/// to [`HEAD_LIMIT`]).
pub fn read_head(stream: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut head = Vec::new();
    let mut chunk = [0_u8; 1024];
    while head.len() < HEAD_LIMIT && !contains_end(&head) {
        let count = stream.read(&mut chunk)?;
        if count == 0 {
            break;
        }
        head.extend_from_slice(&chunk[..count]);
    }
    Ok(head)
}

fn contains_end(bytes: &[u8]) -> bool {
    bytes
        .windows(HEAD_END.len())
        .any(|window| window == HEAD_END)
}

pub fn parse(bytes: &[u8]) -> Result<Request, Malformed> {
    let end = bytes
        .windows(HEAD_END.len())
        .position(|window| window == HEAD_END)
        .ok_or(Malformed)?;
    let head = std::str::from_utf8(&bytes[..end]).map_err(|_| Malformed)?;
    let mut lines = head.split("\r\n");
    let mut request = parse_request_line(lines.next().ok_or(Malformed)?)?;
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(Malformed)?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("origin") {
            request.origin = Some(value.to_owned());
        }
    }
    Ok(request)
}

fn parse_request_line(line: &str) -> Result<Request, Malformed> {
    let mut parts = line.split(' ');
    let (Some(method), Some(target), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Malformed);
    };
    if !version.starts_with("HTTP/1.") || !target.starts_with('/') {
        return Err(Malformed);
    }
    let path = target.split(['?', '#']).next().unwrap_or_default();
    let method = match method {
        "GET" => Method::Get,
        "HEAD" => Method::Head,
        _ => Method::Other,
    };
    Ok(Request {
        method,
        path: path.to_owned(),
        origin: None,
    })
}

#[cfg(test)]
mod tests;
