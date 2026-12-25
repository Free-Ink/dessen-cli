# Dessen CLI: agent guide

`dsn`, the tool for writing dessen apps, with the dessen runtime compiled in.
Read [README.md](README.md) and [docs/architecture.md](docs/architecture.md) first.

## Map

One package, one binary. A module is one file, `name.rs`, until it has parts
or tests; then it is a folder, `name/mod.rs` with its parts beside it and its
unit tests in `name/tests.rs` (never a `name.rs` beside a `name/` folder:
clippy's `self_named_module_files` refuses it).

```
src/main.rs              the module list; runs commands::dispatch
src/cli.rs               the command line: global --app, one variant per command
src/commands/            one module per command, each with its own Arguments:
                         new, check, build, report, test, run, doctor, config
src/project/             the app: Cargo.toml, manifest, tests, build paths
  project/check/         dsn check: cargo, toolchain, linking, menu entry, source, screens, budget
  project/manifest/      app.json and its rules; store.rs: id, version, authors…; icon.rs
src/compile/             cargo builds; card_folder.rs: build/plugin/<app>/
src/image/               the ELF reader, objcopy -O binary, the image header
src/report/              footprint, boards, numbers, the text report; peaks.rs runs the app
  attribution/           --by: DWARF inline chains to crates, files, types; .rodata kinds
  budget/                [package.metadata.dessen.budget]: read, written, judged
  diff/                  --against: what moved since a saved report
src/runtime/             the dessen runtime, compiled in (build.rs, native/)
  ffi.rs                 the C interface: the only `unsafe` in the crate
  session/               one app run: events, pictures, peaks
src/testing/             the screen tests
  player.rs              one walk's run, on a runtime session
  trace/                 reading the trace: draw calls, reports, frames
  checks/                every frame (screen, fit, text); standards; elements
  intent/                `check` lines: parse, judge, relations
  spec/                  scenario files; lines.rs: one line's parsing
  goldens/               goldens; saving.rs: when one may change
  pictures/              1-bit PNGs, comparison with a tolerance, diff pictures
  engine/                walks, live checks, comparison, reports; steps.rs: one step at a time
  peaks/                 dsn test --peaks: per step and per screen, named by the bar
  request.rs             what `dsn test` asks for; page/: build/screens.html
src/emulator/            dsn run; apps/: what goes on the card, built here or already built
  desktop.rs             eink-qemu's command-line tool
  web/                   its web page: staging.rs (the card), mirror/ (the page, kept),
                         server/ (one origin: the page, firmware and card; the link)
  card/                  MBR + FAT32 card images (fatfs)
src/scaffold/            dsn new: templates/xpui-app renamed; choices.rs: what the
                         answers decide (requires, devices, goldens, walks)
src/devices/             devices.toml (the devices dsn knows, carried in dsn) and the
                         user's own [[devices]]: read and checked
src/settings/, tools.rs  dsn's settings; finding eink-qemu and cargo
src/changelog/           dsn changelog: history.rs reads git, github.rs who wrote it; CHANGELOG.md
src/update/              dsn's releases on GitHub; install.rs: self-update's download and swap
src/github/              GitHub's API, read only: the client both use
install.sh               the curl installer (the same release files)
build.rs                 compiles the runtime; writes compile_commands.json for clangd
.vscode/, .zed/          point clangd at it (CONTRIBUTING.md)
actions/dessen-test/     the GitHub Action: install.sh builds dsn
templates/xpui-app/      the app dsn new makes; Cargo.toml.template is its Cargo.toml
tests/end-to-end/        scenarios scripts/end-to-end.sh runs
docs/scenarios.md        the reference: walks, goldens, checks, coverage, standards
docs/configuration.md    every file and key of an app (tests hold it to the code)
schemas/                 JSON Schemas of app.json and dsn.toml, for editors (tests
                         hold them to the manifest rules and the settings)
docs/dsn.md              every dsn command
```

## Rules

1. **Small modules, one job each.** A command is a module with its own
   `Arguments`; a file that does two things becomes two. Items are reached by
   one path: `pub mod` children, no re-exports, imports of the defining
   module.
2. **dessen draws; this repository judges.** Nothing here renders a pixel: a
   picture is what the runtime's session drew with FreeInk's renderer. If a
   check needs something the session does not say, extend dessen's
   `host/Session` and `native/dessen_runtime` together, not a guess here.
3. **Messages, exit codes and files are an interface.** dessen-apps'
   `make screens`, the action and app repositories read them, and goldens
   are committed in every app. A change to what is printed or written is
   deliberate, documented in `docs/scenarios.md`, and checked against
   dessen-apps' `make test` (237 walks).
4. **Never bless a golden you have not opened**, and never raise the tolerance
   to make a test pass.
5. **A test that fails on broken code.** Every change to a check, the trace
   reader, the goldens, the diff or the card comes with a unit test. Break the
   code on purpose once to see the test fail.
6. `cargo fmt`, `cargo clippy --all-targets` with no warnings, `cargo test`
   and both `scripts/` end-to-end runs, before calling anything done.
   `unsafe` only in `src/runtime/ffi.rs`.
7. **Names say what they hold.** No identifier of one character, anywhere
   (clippy.toml allows none), and no abbreviation where a word fits. Clippy's
   pedantic lints are on; an `#[allow]` or `#[expect]` carries its reason.
8. **dsn never changes what it was not asked to.** `dsn run` works on a copy
   of the card; settings live in dsn's own file; `dsn new` refuses a folder
   that is not empty. A template change keeps `dsn new` working:
   `src/scaffold/template.rs` renames the template's files, and its tests say
   how.
