//! The folder that goes on the reader's card: `<app>/app.bin`, `manifest.json`
//! and the icon it names.

use std::fs::{copy, create_dir_all, remove_dir_all};
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::compile::Built;
use crate::project::Project;
use crate::project::manifest::icon_of;

/// `build/plugin/<app>/`, with `app.bin`, `manifest.json` and its icon: the
/// folder to copy into `/plugins/` on the card.
pub fn stage(project: &Project, release: &Built) -> Result<PathBuf> {
    let folder = project.plugin_dir();
    if folder.exists() {
        remove_dir_all(&folder).with_context(|| format!("cannot empty {}", folder.display()))?;
    }
    create_dir_all(&folder).with_context(|| format!("cannot make {}", folder.display()))?;
    copy(&release.image, folder.join("app.bin"))
        .with_context(|| format!("cannot copy {}", release.image.display()))?;
    copy(&project.manifest, folder.join("manifest.json")).with_context(|| {
        format!(
            "cannot copy the manifest, {} (dsn check says what it needs)",
            project.manifest.display()
        )
    })?;
    if let Some(icon) = icon_of(&project.manifest)
        && let Some(file) = icon.file_name()
    {
        copy(&icon, folder.join(file)).with_context(|| {
            format!(
                "cannot copy the icon the manifest names, {}",
                icon.display()
            )
        })?;
    }
    Ok(folder)
}
