//! What a served file is, by its name, as the page's files need it: a
//! module script must be JavaScript and WebAssembly `application/wasm`, or
//! the browser refuses them.

/// The Content-Type for a URL path.
pub fn content_type(url_path: &str) -> &'static str {
    let extension = url_path
        .rsplit_once('.')
        .map_or("", |(_, extension)| extension);
    match extension {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "webmanifest" => "application/manifest+json",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}
