//! `dsn self-update`: a release's dsn for this platform, downloaded, checked
//! against the release's SHA256SUMS, tried, and put in this dsn's place.

use std::io::Read;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};

use crate::update::{CHECKSUMS, Release, Releases, TARGET};

/// The tarball with dsn for `target`.
pub fn tarball_name(target: &str) -> String {
    format!("dsn-{target}.tar.gz")
}

/// Puts `release`'s dsn at `program`, in place of what is there.
pub fn install(releases: &Releases, release: &Release, program: &Path) -> Result<()> {
    let name = tarball_name(TARGET);
    let sums = releases.download(release, CHECKSUMS)?;
    let expected = checksum_of(&String::from_utf8_lossy(&sums), &name)
        .with_context(|| format!("release {}'s {CHECKSUMS} has no {name}", release.tag))?;
    let tarball = releases.download(release, &name)?;
    let found = hex(&Sha256::digest(&tarball));
    ensure!(
        found.eq_ignore_ascii_case(&expected),
        "{name} is not the file the release lists (SHA-256 {found}, not {expected}): nothing was changed"
    );
    let binary = unpack(&tarball).with_context(|| format!("{name} has no dsn"))?;
    replace(program, &binary, &release.version)
}

/// The SHA-256 `sums` (as `sha256sum` writes them) gives for `name`.
pub fn checksum_of(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (sum, file) = line.split_once(char::is_whitespace)?;
        (file.trim().trim_start_matches('*') == name).then(|| sum.to_string())
    })
}

pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// The file named `dsn` in a gzipped tarball.
pub fn unpack(tarball: &[u8]) -> Result<Vec<u8>> {
    let mut archive = tar::Archive::new(GzDecoder::new(tarball));
    for entry in archive.entries().context("not a gzipped tarball")? {
        let mut entry = entry.context("a broken tarball")?;
        if entry.path().is_ok_and(|path| path == Path::new("dsn")) {
            let mut binary = Vec::new();
            entry.read_to_end(&mut binary).context("a broken tarball")?;
            return Ok(binary);
        }
    }
    bail!("no file named dsn in it")
}

/// Writes `binary` beside `program`, checks that it runs and says it is
/// `version`, then renames it over `program`: a broken download never
/// replaces a working dsn.
pub fn replace(program: &Path, binary: &[u8], version: &str) -> Result<()> {
    let folder = program.parent().context("dsn's own folder")?;
    let new = folder.join(format!(".dsn-{}.new", std::process::id()));
    let result = (|| {
        std::fs::write(&new, binary).with_context(|| {
            format!(
                "cannot write in {} (is it yours? install.sh can put dsn where you can write)",
                folder.display()
            )
        })?;
        make_runnable(&new)?;
        let output = Command::new(&new)
            .arg("--version")
            .output()
            .context("the new dsn does not run")?;
        let said = String::from_utf8_lossy(&output.stdout);
        ensure!(
            output.status.success() && said.split_whitespace().nth(1) == Some(version),
            "the new dsn says {:?}, not dsn {version}: nothing was changed",
            said.trim()
        );
        std::fs::rename(&new, program)
            .with_context(|| format!("cannot replace {}", program.display()))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    result
}

#[cfg(unix)]
fn make_runnable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .with_context(|| format!("cannot make {} runnable", path.display()))
}

#[cfg(not(unix))]
fn make_runnable(_path: &Path) -> Result<()> {
    Ok(())
}
