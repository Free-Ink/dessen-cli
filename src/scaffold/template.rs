//! The template's files, carried in dsn, and how they are renamed for an app.

use std::path::PathBuf;

use crate::scaffold::NewApp;
use crate::scaffold::names::type_name;

/// The template's name for itself, as a package and as a title.
pub(super) const TEMPLATE_NAME: &str = "tally";

pub(super) const TEMPLATE_TITLE: &str = "Tally";

macro_rules! template_file {
    ($path:literal) => {
        (
            $path,
            include_str!(concat!("../../templates/xpui-app/", $path)),
        )
    };
}

/// The template's files, but its manifest (made from what `dsn new` is told)
/// and its goldens. Its Cargo.toml is kept as `Cargo.toml.template`: cargo
/// leaves a folder with a Cargo.toml of its own out of dsn's package, so a
/// dsn built from crates.io would have no template.
pub(super) const TEMPLATE: [(&str, &str); 11] = [
    (
        "Cargo.toml",
        include_str!("../../templates/xpui-app/Cargo.toml.template"),
    ),
    template_file!("rust-toolchain.toml"),
    template_file!(".cargo/config.toml"),
    template_file!(".gitignore"),
    template_file!(".github/workflows/test.yml"),
    template_file!(".github/workflows/release.yml"),
    template_file!("README.md"),
    template_file!("CHANGELOG.md"),
    template_file!("src/main.rs"),
    template_file!("src/screen.rs"),
    template_file!("tests/tally.scenarios"),
];

/// One template file, renamed for the app.
pub(super) fn render(path: &str, text: &str, app: &NewApp) -> (PathBuf, String) {
    let name = app.name.as_str();
    let title = app.manifest.title.as_str();
    let quoted_title = format!("\"{title}\"");
    let quoted_template = format!("\"{TEMPLATE_TITLE}\"");
    let rendered = match path {
        // The title the bar shows, then the struct behind it.
        "src/main.rs" => text
            .replace(&format!("//! {TEMPLATE_TITLE}:"), &format!("//! {title}:"))
            .replace(TEMPLATE_TITLE, &type_name(name)),
        "src/screen.rs" => text
            .replace(&quoted_template, &quoted_title)
            .replace(TEMPLATE_TITLE, &type_name(name)),
        "README.md" | "tests/tally.scenarios" | "Cargo.toml" => text
            .replace(TEMPLATE_TITLE, title)
            .replace(TEMPLATE_NAME, name),
        _ => text.to_string(),
    };
    let path = path.replace(
        &format!("{TEMPLATE_NAME}.scenarios"),
        &format!("{name}.scenarios"),
    );
    (PathBuf::from(path), rendered)
}
