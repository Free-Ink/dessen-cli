//! The answers the server gives, as status lines and headers.

use std::fmt::Write;

/// A response head and, for errors, a short body; a file's bytes follow
/// the head separately.
#[derive(Debug)]
pub struct Response {
    status: u16,
    reason: &'static str,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
}

impl Response {
    /// A file of `length` bytes and `content_type`.
    pub fn file(content_type: &str, length: u64) -> Self {
        let mut headers = isolation();
        headers.extend([
            ("Content-Type", content_type.to_owned()),
            ("Content-Length", length.to_string()),
            // The page reads each file with one fetch.
            ("Accept-Ranges", "none".to_owned()),
            // A card written again must not come from a cache.
            ("Cache-Control", "no-store".to_owned()),
        ]);
        Self::new(200, "OK", headers, Vec::new())
    }

    /// An error, with a short body that says what it is.
    pub fn error(status: u16, reason: &'static str) -> Self {
        let body = format!("{status} {reason}\n").into_bytes();
        let mut headers = isolation();
        headers.extend([
            ("Content-Type", "text/plain; charset=utf-8".to_owned()),
            ("Content-Length", body.len().to_string()),
        ]);
        Self::new(status, reason, headers, body)
    }

    fn new(
        status: u16,
        reason: &'static str,
        headers: Vec<(&'static str, String)>,
        body: Vec<u8>,
    ) -> Self {
        Self {
            status,
            reason,
            headers,
            body,
        }
    }

    /// The status line and headers.
    pub fn head(&self) -> Vec<u8> {
        let mut text = format!("HTTP/1.1 {} {}\r\n", self.status, self.reason);
        for (name, value) in &self.headers {
            // Writing to a String cannot fail.
            let _ = write!(text, "{name}: {value}\r\n");
        }
        text.push_str("Connection: close\r\n\r\n");
        text.into_bytes()
    }

    pub fn body(&self) -> &[u8] {
        &self.body
    }
}

/// What every answer carries: the page is cross-origin isolated (the
/// emulator needs `SharedArrayBuffer`), and nothing it serves is for other
/// sites.
fn isolation() -> Vec<(&'static str, String)> {
    vec![
        ("Cross-Origin-Opener-Policy", "same-origin".to_owned()),
        ("Cross-Origin-Embedder-Policy", "require-corp".to_owned()),
        ("Cross-Origin-Resource-Policy", "same-origin".to_owned()),
    ]
}

#[cfg(test)]
mod tests;
