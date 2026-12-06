# Changelog

What changed in each release of dsn, newest first. `dsn changelog --write`
adds a release's section from the git history, to edit as you like. A tag's
GitHub release takes its section as its notes.

## v0.1.0

The first release of dsn, the Dessen CLI: one tool to make, check, build,
test and run dessen apps for CrossPoint and FreeInk readers. The dessen
runtime (the VM, the FreeInk binding, and FreeInk's renderer and fonts) is
compiled in, so nothing else needs installing.

- `dsn new`: an xpui app from the Tally template, named after its folder or
  the name given. It comes with its manifest, screen tests, a changelog, and
  CI and release workflows. dsn asks for its title, description, authors,
  website and identifier.
- `dsn check`: the app's Cargo.toml, compiler, link settings, source, screen
  tests and image, and its manifest. The manifest has the menu entry and the
  keys a store will list the app by: `id`, `version`, `website`, `authors`,
  `contributors` and `icon`.
- `dsn build`: the release image and the folder to copy into `/plugins/` on
  a reader's card.
- `dsn report`: what an app costs: bytes on the card, memory, the boards that
  can run it, and the largest code. `--peaks` gives heap and stack use for
  each screen, and `--json` gives the same as data.
- `dsn test`: screen tests on the built-in runtime.
  - Walks are written in `.scenarios` files, with `check` lines.
  - Goldens are at 480×800, and coverage is counted.
  - dessen's screen standards are checked at every size.
  - Results go to `build/screens.html`.
- `dsn run`: the app on a reader's CrossPoint firmware, in eink-qemu, with
  `--headless` steps. Without eink-qemu, or with `--web`, it uses eink-qemu's
  web page, served from this machine with the firmware and an SD card that dsn
  writes.
- `dsn changelog`: a release's changes and thanks, from git, for
  `CHANGELOG.md` and a release's notes.
- `dsn check-update` and `dsn self-update`: newer releases, checked against
  their `SHA256SUMS` before they replace dsn.
- `dsn doctor` and `dsn config`: what dsn found, and its settings.
- The `dessen-test` GitHub Action: an app repository's checks, build and
  screen tests in CI.
- Builds for macOS (Apple silicon and Intel) and Linux (x86_64 and arm64),
  and `install.sh` to install them with one `curl` line.
