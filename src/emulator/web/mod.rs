//! eink-qemu's web page, for a machine without eink-qemu installed: dsn
//! writes the card itself and serves the page (a kept copy of
//! <https://serialx.github.io/eink-qemu/>, [`mirror`]), the firmware and the
//! card from this machine, and opens the page with links to both. It runs
//! until Ctrl-C.
//!
//! The page comes from 127.0.0.1 too because Chrome lets a public page read
//! from this machine only after the visitor allows Local network access,
//! which the hosted page cannot even ask for (a service worker runs it).

pub mod mirror;
pub mod server;
pub mod staging;

use std::path::Path;

use anyhow::{Context, Result};

use crate::emulator::Launch;
use crate::emulator::web::mirror::{Mirror, UPSTREAM, cache_dir};
use crate::emulator::web::server::link::PageLink;
use crate::emulator::web::server::serve;
use crate::emulator::web::staging::{firmware_file, write_card};
use crate::project::Project;
use crate::{clock, tools};

/// The port dsn serves the page on when it is free: the page keeps its own
/// settings per origin, so the same port keeps them from run to run.
pub const PREFERRED_PORT: u16 = 8417;

/// Serves the firmware and a card with the app on it, opens the page, and
/// waits until dsn is stopped.
pub fn run(project: &Project, plugin: &Path, launch: &Launch) -> Result<i32> {
    let firmware = firmware_file(&launch.firmware)?;
    let out = project.build_dir().join("emulator").join(format!(
        "{}-{}-web",
        clock::stamp(),
        launch.board.name()
    ));
    std::fs::create_dir_all(&out).with_context(|| format!("cannot make {}", out.display()))?;
    let card = out.join("card.img");
    write_card(project, plugin, launch, &card)?;
    let files = [
        ("/firmware.bin", firmware.as_path()),
        ("/card.img", card.as_path()),
    ];
    let kept = cache_dir().context("no folder to keep eink-qemu's page in")?;
    let mirror = Mirror::new(UPSTREAM, &kept);
    let server = serve(&files, Some(mirror), Some(PREFERRED_PORT))
        .context("cannot serve the page, the firmware and the card")?;
    let origin = server.origin();
    let link = PageLink {
        origin: &origin,
        flash: "/firmware.bin",
        sd: "/card.img",
        board: launch.board,
        turbo: launch.turbo.then_some(true),
        wifi: Some(launch.wifi),
        ghosting: None,
    }
    .to_string();
    println!("page      {link}");
    if tools::open_link(&link).is_err() {
        println!("          (open it in a browser)");
    }
    println!(
        "firmware  {}\ncard      {}\n\nServing eink-qemu's page with the firmware and the card until \
         Ctrl-C. The page comes from {UPSTREAM}/ and is kept in {} (the first run \
         fetches about 20 MB).",
        firmware.display(),
        card.display(),
        kept.display()
    );
    server.wait();
    Ok(0)
}
