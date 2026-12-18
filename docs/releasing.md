# Releasing dsn

1. Give Cargo.toml the new version, for example `0.3.0`.
2. Give `CHANGELOG.md` a section for it, `## v0.3.0`:
   - **with entries written by hand** under `## Unreleased`, rename that heading;
   - **without**, run `dsn changelog --title v0.3.0 --write` for a section made
     from the git history, and edit it as you like.

     It replaces the `Unreleased` section, so don't use it over entries
     written by hand.

   Commit both files.
3. Push the commit, then the tag `v0.3.0`.

The release builds against dessen's `master`, so a dessen change that dsn needs
is merged and released there first.

The tag runs `.github/workflows/release.yml`. It builds dsn for macOS (Apple
silicon and Intel) and Linux (x86_64 and arm64), then makes a GitHub release
with:

- the binaries, as `dsn-<target>.tar.gz`;
- their `SHA256SUMS`;
- `install.sh`;
- its notes: `CHANGELOG.md`'s section for the tag, as written, else the
  changes since the last tag (`dsn changelog --release-notes`).

That release is what `install.sh`, `dsn self-update` and `cargo binstall --git`
download ([installing.md](installing.md)). `cargo publish`, from a checkout with
`vendor/` in place, would put the crate on crates.io, once its fatfs dependency
is a release.
