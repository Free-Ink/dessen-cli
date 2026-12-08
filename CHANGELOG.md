# Changelog

What changed in each release of dsn, newest first. `dsn changelog --write`
adds a release's section from the git history, to edit as you like. A tag's
GitHub release takes its section as its notes.

## Unreleased

- Every board holds an app to 61,440 B, 64 KB less a 4 KB buffer: `dsn check`
  fails an image that asks for more, and an `APP_MEM` over 64 KB, and
  `dsn report` says so. There is no asking for more.
- `dsn report --by crate,file,type`: where the code comes from, from a side
  build with line tables (`build/attribution/`), each instruction charged to
  the innermost frame outside `core` and `alloc`; by crate, source folder,
  file and type (with copies and drop glue), and `.rodata` by kind (vtables,
  jump tables, strings, named data). `--json` adds `attribution`.
- `dsn test --peaks`: the heap, stack and instructions of every step of
  every walk, on the release image, each step on its own; the most per
  screen (named by its bar) and overall. `--json` too.
- A memory budget in Cargo.toml, `[package.metadata.dessen.budget]` (`asks`,
  `code`, `heap_peak`, `stack_peak`, `slack`): `dsn check` fails when one
  grows past it plus the slack, and when `dessen::heap!` or `dessen::stack!`
  leaves less than 10 % over the walks' peaks (more than 50 % is a warning).
  `dsn report --update-budget` writes it; `dsn check --budget` checks only
  the image and the budget, and the dessen-test action runs it. The template
  has one.
- `dsn report --against REPORT.json [--fail-on-growth N]`: what moved since a
  saved `--json` report, by section, crate, source folder and largest
  function.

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
