//! `build/screens.html`: every walk's goldens, its pictures at the other sizes
//! and what changed, with the run's log under them.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::project::Project;
use crate::testing::goldens::{Goldens, size_suffix};
use crate::testing::spec;
use crate::testing::spec::lines::parse_size;

/// `build/screens.html`: each walk's golden at each of `sizes` (the golden
/// sizes), its other sizes, and its diff when it changed; the log under them.
pub(super) fn write_page(
    project: &Project,
    files: &[PathBuf],
    sizes: &[String],
    log: &str,
) -> Result<PathBuf> {
    let mut body = String::new();
    for file in files {
        let Ok(parsed) = spec::read_spec(&file.to_string_lossy()) else {
            continue;
        };
        let goldens: Vec<Goldens> = sizes
            .iter()
            .map(|size| Goldens::open(&parsed.golden_root(), &parsed.app, size))
            .collect();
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

/// One walk: its golden and what changed at each golden size, then its
/// pictures at the sizes without goldens.
pub(super) fn walk_section(
    project: &Project,
    app: &str,
    walk: &str,
    goldens: &[Goldens],
) -> String {
    let build = project.build_dir();
    let mut changed = false;
    let mut figures = String::new();
    for kept in goldens {
        let suffix = size_suffix(kept.size());
        if let Some(entry) = kept.find(walk) {
            let golden = kept.file(&entry.screen, "png");
            if golden.is_file() {
                let caption = format!("golden, {}", kept.size());
                figures.push_str(&figure(&build, &golden, &caption));
            }
        }
        let diff = build
            .join("screen-diffs")
            .join(app)
            .join(format!("{walk}{suffix}.png"));
        if diff.is_file() {
            changed = true;
            let caption = if suffix.is_empty() {
                "what changed".to_string()
            } else {
                format!("what changed, {}", kept.size())
            };
            figures.push_str(&figure(&build, &diff, &caption));
        }
    }
    let others = build.join("screens").join(app);
    if let Ok(entries) = std::fs::read_dir(&others) {
        let mut pictures: Vec<(PathBuf, String)> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter_map(|path| {
                let stem = path.file_stem()?.to_string_lossy().into_owned();
                let size = stem.strip_prefix(&format!("{walk}@"))?.to_string();
                Some((path, size))
            })
            // A size with goldens shows them, not a picture an earlier run left.
            .filter(|(_, size)| {
                parse_size(size).is_none() || !goldens.iter().any(|kept| kept.size() == size)
            })
            .collect();
        pictures.sort();
        for (picture, size) in pictures {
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
