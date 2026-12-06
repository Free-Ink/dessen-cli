//! `build/screens.html`: every walk's golden, its pictures at the other sizes
//! and what changed, with the run's log under them.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::project::Project;
use crate::testing::goldens::Goldens;
use crate::testing::spec;

/// `build/screens.html`: each walk's golden, its other sizes, and its diff
/// when it changed; the log under them.
pub(super) fn write_page(project: &Project, files: &[PathBuf], log: &str) -> Result<PathBuf> {
    let mut body = String::new();
    for file in files {
        let Ok(parsed) = spec::read_spec(&file.to_string_lossy()) else {
            continue;
        };
        let goldens = Goldens::open(&parsed.golden_root(), &parsed.app);
        let _ = writeln!(body, "<h2>{}</h2>", escape(&parsed.app));
        for walk in &parsed.walks {
            body.push_str(&walk_section(project, &parsed.app, &walk.name, &goldens));
        }
    }
    let page = format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>{} screens</title><style>{STYLE}</style></head><body>\
         <h1>{} screens</h1>{body}<h2>Log</h2><pre>{}</pre></body></html>\n",
        escape(&project.binary),
        escape(&project.binary),
        escape(log)
    );
    let path = project.build_dir().join("screens.html");
    std::fs::create_dir_all(project.build_dir())?;
    std::fs::write(&path, page).with_context(|| format!("cannot write {}", path.display()))?;
    Ok(path)
}

pub(super) const STYLE: &str = "body{font:14px system-ui,sans-serif;margin:24px;color:#111}\
    section{border-top:1px solid #ccc;padding:12px 0}\
    figure{display:inline-block;margin:0 16px 0 0;vertical-align:top}\
    figcaption{font-size:12px;color:#555}\
    img{border:1px solid #999;max-height:420px}\
    .changed h3{color:#b00}pre{background:#f4f4f4;padding:12px;overflow:auto}";

pub(super) fn walk_section(project: &Project, app: &str, walk: &str, goldens: &Goldens) -> String {
    let build = project.build_dir();
    let diff = build
        .join("screen-diffs")
        .join(app)
        .join(format!("{walk}.png"));
    let changed = diff.is_file();
    let mut figures = String::new();
    if let Some(entry) = goldens.find(walk) {
        let golden = goldens.dir().join(format!("{}.png", entry.screen));
        if golden.is_file() {
            figures.push_str(&figure(&build, &golden, "golden, 480x800"));
        }
    }
    if changed {
        figures.push_str(&figure(&build, &diff, "what changed"));
    }
    let others = build.join("screens").join(app);
    if let Ok(entries) = std::fs::read_dir(&others) {
        let mut pictures: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with(&format!("{walk}@")))
            })
            .collect();
        pictures.sort();
        for picture in pictures {
            let stem = picture.file_stem().unwrap_or_default().to_string_lossy();
            let size = stem.rsplit('@').next().unwrap_or_default().to_string();
            figures.push_str(&figure(&build, &picture, &size));
        }
    }
    let class = if changed { " class=\"changed\"" } else { "" };
    format!(
        "<section{class}><h3>{}{}</h3>{figures}</section>\n",
        escape(walk),
        if changed { ": changed" } else { "" }
    )
}

pub(super) fn figure(build: &Path, picture: &Path, caption: &str) -> String {
    format!(
        "<figure><img src=\"{}\" alt=\"{}\"><figcaption>{}</figcaption></figure>",
        escape(&relative(build, picture)),
        escape(caption),
        escape(caption)
    )
}

/// `picture` as a link from a page in `build`.
pub(super) fn relative(build: &Path, picture: &Path) -> String {
    if let Ok(inside) = picture.strip_prefix(build) {
        return inside.to_string_lossy().replace('\\', "/");
    }
    match build
        .parent()
        .and_then(|root| picture.strip_prefix(root).ok())
    {
        Some(beside) => format!("../{}", beside.to_string_lossy().replace('\\', "/")),
        None => picture.to_string_lossy().into_owned(),
    }
}

pub(super) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests;
