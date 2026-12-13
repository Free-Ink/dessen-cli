//! A write rehearsed before it is made: the reader's backup with the
//! planned segments applied, booted in eink-qemu, which must reach the
//! firmware's first screen (CrossPoint's Home) before the reader is touched.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::emulator::Board;
use crate::flash::Segment;

/// How long the rehearsal may take to boot, in seconds.
const BOOT_SECONDS: u32 = 180;

/// `base` (a whole flash) with every segment written over it.
pub fn patched(base: &[u8], segments: &[Segment]) -> Result<Vec<u8>> {
    let mut image = base.to_vec();
    for segment in segments {
        let start = segment.address as usize;
        let end = start + segment.bytes.len();
        let Some(region) = image.get_mut(start..end) else {
            bail!("{} at {start:#x} runs past the flash", segment.what);
        };
        region.copy_from_slice(&segment.bytes);
    }
    Ok(image)
}

/// Boots `image` on `board` in eink-qemu until its first screen is drawn.
/// Keeps the run's folder (its log and screen) when it fails.
pub fn rehearse(emulator: &Path, image: &[u8], board: Board) -> Result<()> {
    if !board.emulated() {
        bail!("eink-qemu has no {} to rehearse on", board.name());
    }
    let folder = std::env::temp_dir().join(format!("dsn-rehearsal-{}", std::process::id()));
    std::fs::create_dir_all(&folder)
        .with_context(|| format!("cannot make {}", folder.display()))?;
    let flash = folder.join(format!("{}-flash.bin", board.name()));
    std::fs::write(&flash, image).with_context(|| format!("cannot write {}", flash.display()))?;
    let run = folder.join("run");
    println!(
        "rehearsal  the reader's backup with the plan applied, booted in eink-qemu ({})",
        board.name()
    );
    let output = Command::new(emulator)
        .arg("run")
        .arg(&flash)
        .args(["--machine", board.name()])
        .arg("--out")
        .arg(&run)
        .arg(format!("timeout:{BOOT_SECONDS}"))
        .arg("ready")
        .arg("shot:rehearsal")
        .output()
        .with_context(|| format!("cannot run {}", emulator.display()))?;
    if output.status.success() {
        let _ = std::fs::remove_dir_all(&folder);
        println!("  booted     to its first screen");
        return Ok(());
    }
    let said = String::from_utf8_lossy(&output.stdout);
    match failure(&said) {
        Some(reason) => println!("  failed     {reason}"),
        None => {
            for line in String::from_utf8_lossy(&output.stderr)
                .lines()
                .rev()
                .take(6)
            {
                println!("  | {line}");
            }
        }
    }
    bail!(
        "the rehearsal did not boot ({}): its log and screen are in {}",
        output.status,
        run.display()
    )
}

/// Why eink-qemu's run failed: the `error` of its last JSON line.
pub fn failure(stdout: &str) -> Option<String> {
    stdout.lines().rev().find_map(|line| {
        let record: serde_json::Value = serde_json::from_str(line).ok()?;
        (record["type"] == "end")
            .then(|| record["error"].as_str().map(str::to_string))
            .flatten()
    })
}
