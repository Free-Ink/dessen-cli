//! The template's files, carried in dsn, and how they are renamed for an app.

use std::path::PathBuf;

use crate::scaffold::NewApp;
use crate::scaffold::choices::{golden_sizes, keeps_touch_walks, keeps_x3_walks};
use crate::scaffold::names::type_name;
use crate::testing::engine::options::GOLDEN_SIZE;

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

/// The template's files, but its manifest (made from what `dsn new` is told),
/// its icon (bytes, `ICON`) and its goldens. Its Cargo.toml files are kept as
/// `Cargo.toml.template`: cargo leaves a folder with a Cargo.toml of its own
/// out of dsn's package, so a dsn built from crates.io would have no template.
pub(super) const TEMPLATE: [(&str, &str); 20] = [
    (
        "Cargo.toml",
        include_str!("../../templates/xpui-app/Cargo.toml.template"),
    ),
    template_file!("rust-toolchain.toml"),
    template_file!(".cargo/config.toml"),
    template_file!(".gitignore"),
    template_file!(".github/workflows/test.yml"),
    template_file!(".github/workflows/release.yml"),
    template_file!("dsn.toml"),
    template_file!("README.md"),
    template_file!("CHANGELOG.md"),
    template_file!("src/main.rs"),
    template_file!("src/model/mod.rs"),
    template_file!("src/model/count.rs"),
    template_file!("src/screen.rs"),
    template_file!("src/views/mod.rs"),
    template_file!("src/views/counter.rs"),
    template_file!("tests/tally.scenarios"),
    (
        "tests/unit/Cargo.toml",
        include_str!("../../templates/xpui-app/tests/unit/Cargo.toml.template"),
    ),
    template_file!("tests/unit/.cargo/config.toml"),
    template_file!("tests/unit/src/lib.rs"),
    template_file!("tests/unit/src/tests.rs"),
];

/// The template's icon, written beside the manifest under the name the
/// manifest gives it.
pub(super) const ICON: &[u8] = include_bytes!("../../templates/xpui-app/tally.png");

/// A new app's icon: `<name>.png`.
pub fn icon_name(name: &str) -> String {
    format!("{name}.png")
}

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
        "tests/tally.scenarios" => for_boards(text, app)
            .replace(TEMPLATE_TITLE, title)
            .replace(TEMPLATE_NAME, name),
        "README.md" => with_pictures(text, &golden_sizes(&app.readers))
            .replace(TEMPLATE_TITLE, title)
            .replace(TEMPLATE_NAME, name),
        "Cargo.toml" | "tests/unit/Cargo.toml" => text
            .replace(TEMPLATE_TITLE, title)
            .replace(TEMPLATE_NAME, name),
        "dsn.toml" => with_goldens(text, &golden_sizes(&app.readers)),
        _ => text.to_string(),
    };
    let path = path.replace(
        &format!("{TEMPLATE_NAME}.scenarios"),
        &format!("{name}.scenarios"),
    );
    (PathBuf::from(path), rendered)
}

/// The settings with `goldens` at `sizes`.
fn with_goldens(settings: &str, sizes: &[&str]) -> String {
    let quoted: Vec<String> = sizes.iter().map(|size| format!("\"{size}\"")).collect();
    let goldens = format!("goldens = [{}]", quoted.join(", "));
    settings
        .lines()
        .map(|line| {
            if line.starts_with("goldens = ") {
                goldens.as_str()
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// The README with the first [`PICTURES`] of its pictures of goldens that
/// the app has: one at a size it keeps none at is left out.
fn with_pictures(readme: &str, sizes: &[&str]) -> String {
    let mut shown = 0;
    readme
        .split_inclusive('\n')
        .filter(|line| {
            let Some(picture) = line.trim_start().strip_prefix("<img src=\"") else {
                return true;
            };
            let file = picture.split('"').next().unwrap_or_default();
            let size = file
                .rsplit_once('@')
                .and_then(|(_, rest)| rest.strip_suffix(".png"))
                .unwrap_or(GOLDEN_SIZE);
            let kept = sizes.contains(&size) && shown < PICTURES;
            shown += usize::from(kept);
            kept
        })
        .collect()
}

/// The most pictures the README shows side by side.
const PICTURES: usize = 2;

/// The scenarios without the paragraphs (walks between blank lines) on a
/// board the app does not need tests on: the X3's, `board=buttons`, unless
/// the X3 is among its readers and can run it; the touch-only one,
/// `board=touch`, when it requires keys or none of its readers has touch.
fn for_boards(scenarios: &str, app: &NewApp) -> String {
    let requires = &app.manifest.requires;
    let x3_walks = keeps_x3_walks(requires, &app.readers);
    let touch_walks = keeps_touch_walks(requires, &app.readers);
    scenarios
        .split("\n\n")
        .filter(|paragraph| {
            let left_out_x3 = !x3_walks && paragraph.contains("board=buttons");
            let left_out_touch = !touch_walks && paragraph.contains("board=touch");
            !left_out_x3 && !left_out_touch
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}
