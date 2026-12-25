//! The template's files, carried in dsn, and how they are renamed for an app.

use std::path::PathBuf;

use crate::report::boards::{APP_MEMORY, PSRAM_LINK, ceiling};
use crate::scaffold::NewApp;
use crate::scaffold::choices::{golden_sizes, keeps_keys_walks, keeps_touch_walks};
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
        "tests/tally.scenarios" => with_sizes(&for_boards(text, app), &golden_sizes(&app.devices))
            .replace(TEMPLATE_TITLE, title)
            .replace(TEMPLATE_NAME, name),
        "README.md" => with_pictures(text, &golden_sizes(&app.devices))
            .replace(TEMPLATE_TITLE, title)
            .replace(TEMPLATE_NAME, name),
        "Cargo.toml" | "tests/unit/Cargo.toml" => text
            .replace(TEMPLATE_TITLE, title)
            .replace(TEMPLATE_NAME, name),
        "dsn.toml" => with_goldens(text, &golden_sizes(&app.devices)),
        ".cargo/config.toml" if app.manifest.requires.iter().any(|need| need == "psram") => {
            with_psram_link(text)
        }
        _ => text.to_string(),
    };
    let path = path.replace(
        &format!("{TEMPLATE_NAME}.scenarios"),
        &format!("{name}.scenarios"),
    );
    (PathBuf::from(path), rendered)
}

/// The template's link settings for an app that requires psram: linked
/// within [`PSRAM_LINK`], not 64 KB, and a comment that says why.
fn with_psram_link(config: &str) -> String {
    let every_board = "# dessen's link script, in at most the 64 KB a dessen app gets: the link fails\n\
                       # past APP_MEM. `dsn check` holds what it asks for to 61,440 B, the ceiling of\n\
                       # every board.\n";
    let psram = format!(
        "# dessen's link script, in at most {} KB: the link fails past APP_MEM. The\n\
         # app requires psram, so it runs on devices with PSRAM alone, which give an\n\
         # app up to {} MB; {} KB is what dsn new links it within, and dsn's\n\
         # screen tests run it there. Raise APP_MEM below for more: `dsn check`\n\
         # holds it to what a PSRAM device gives an app.\n",
        PSRAM_LINK / 1024,
        ceiling(true) / (1024 * 1024),
        PSRAM_LINK / 1024,
    );
    config.replace(every_board, &psram).replace(
        &format!("--defsym=APP_MEM={APP_MEMORY}"),
        &format!("--defsym=APP_MEM={PSRAM_LINK}"),
    )
}

/// The settings with `goldens` at `sizes`.
fn with_goldens(settings: &str, sizes: &[String]) -> String {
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
fn with_pictures(readme: &str, sizes: &[String]) -> String {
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
            let kept = sizes.iter().any(|kept| kept == size) && shown < PICTURES;
            shown += usize::from(kept);
            kept
        })
        .collect()
}

/// The most pictures the README shows side by side.
const PICTURES: usize = 2;

/// The scenarios without the paragraphs (walks between blank lines) on a
/// board the app does not need tests on: the ones with keys alone,
/// `board=buttons`, unless a device with keys alone at their screen (the
/// Xteink X3's) is among its devices and can run it; the touch-only ones,
/// `board=touch`, when it requires keys or none of its devices has touch.
fn for_boards(scenarios: &str, app: &NewApp) -> String {
    let requires = &app.manifest.requires;
    let keys_walks = keeps_keys_walks(requires, &app.devices);
    let touch_walks = keeps_touch_walks(requires, &app.devices);
    scenarios
        .split("\n\n")
        .filter(|paragraph| {
            let left_out_keys = !keys_walks && paragraph.contains("board=buttons");
            let left_out_touch = !touch_walks && paragraph.contains("board=touch");
            !left_out_keys && !left_out_touch
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The scenarios with each golden size no walk runs at added to the file's
/// `sizes`, so its goldens are compared: a device's screen the template
/// does not run at.
fn with_sizes(scenarios: &str, goldens: &[String]) -> String {
    let run: Vec<&str> = scenarios
        .split_whitespace()
        .filter_map(|word| word.strip_prefix("sizes="))
        .flat_map(|sizes| sizes.split(','))
        .chain(
            scenarios
                .lines()
                .filter_map(|line| line.strip_prefix("sizes = "))
                .flat_map(str::split_whitespace),
        )
        .collect();
    let missing: Vec<&str> = goldens
        .iter()
        .map(String::as_str)
        .filter(|size| !run.contains(size))
        .collect();
    if missing.is_empty() {
        return scenarios.to_string();
    }
    scenarios
        .split_inclusive('\n')
        .map(|line| match line.strip_prefix("sizes = ") {
            Some(sizes) => format!("sizes = {} {}\n", sizes.trim_end(), missing.join(" ")),
            None => line.to_string(),
        })
        .collect()
}
