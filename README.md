# Dessen CLI

`dsn`, the one tool for writing dessen apps: it makes an app, checks it,
builds it, reports what it costs, runs its screen tests and runs it on a
reader's own firmware in eink-qemu. The dessen runtime (the VM, the FreeInk
binding, and FreeInk's renderer and fonts) is compiled into it, so the screen
tests need nothing else installed.

| | |
|---|---|
| `src/` | **`dsn`**: one module per command (`src/commands/`), and the parts they share |
| `src/testing/` | The screen tests `dsn test` runs: scenarios, checks, goldens, the page of screens |
| `src/runtime/`, `native/`, `build.rs` | The dessen runtime, compiled in from dessen and the FreeInk SDK |
| `src/emulator/` | `dsn run`: eink-qemu's command-line tool, or its web page with a card dsn writes |
| `src/flash/` | `dsn flash`: a firmware onto a reader over USB, through espflash; `dsn device`: what a reader is, its backups and restore; per-reader profiles (the Picco guarded) |
| `src/monitor/`, `src/install/` | `dsn monitor`: the reader's log, crashes named; `dsn install`: the app onto its mounted card |
| `actions/dessen-test/` | The GitHub Action an app repository's CI uses: `dsn check`, `build`, `test` and `check --budget` |
| `templates/xpui-app/` | The app `dsn new` makes (its `Cargo.toml.template` becomes its `Cargo.toml`), tested as Tally |
| `docs/dsn.md` | Every `dsn` command |
| `docs/scenarios.md` | Walks, goldens, checks, coverage and the standards: the reference |

## Installing

```sh
curl -fsSL https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/install.sh | sh
```

[`install.sh`](install.sh) downloads the latest release's dsn for macOS or
Linux. It checks the download against the release's `SHA256SUMS` and puts dsn
in a folder already on `PATH` that you can write: `~/.local/bin`, `~/bin`,
`~/.cargo/bin` or `/usr/local/bin`, or where a dsn already is. It needs no
Rust, cargo or Homebrew. `DSN_INSTALL_DIR` names another folder, and
`DSN_VERSION=0.2.0` another release.

```sh
dsn check-update    # is there a newer dsn?
dsn self-update     # put it in this one's place (checked the same way)
```

Once dsn is on crates.io (not yet: its fatfs dependency is a git revision,
until fatfs 0.4.0 is released), `cargo binstall dessen-cli` (the same
binaries) and `cargo install dessen-cli` (compiled here: a C++ compiler and
about two minutes) will work too.

That is all: the dessen runtime and OpenSSL are inside `dsn`, and the Rust an
app builds with (its version and the `riscv32im-unknown-none-elf` target) is
installed by rustup from the app's own `rust-toolchain.toml` the first time
it builds. Nothing to clone.

`dsn check-update` and `dsn self-update` ask GitHub's API, which answers 60
requests an hour from one address without a token. Where an address is
shared (an office, a CI runner) and the hour's requests are used up, dsn says
so; a token raises the limit:

```sh
GH_TOKEN=$(gh auth token) dsn self-update   # or GITHUB_TOKEN
```

## dsn

```sh
mkdir word-game && cd word-game
dsn new                  # an xpui app named after the folder, with screen tests and CI
dsn check                # Cargo.toml, compiler, link settings, manifest, tests, memory budget
dsn test                 # the screen tests; build/screens.html shows them
dsn build                # build/plugin/word-game/: copy it into /plugins/ on the card
dsn report --peaks       # bytes on the card, memory, boards, largest code, heap and stack use
dsn report --by crate    # where the code comes from: by crate, file or type
dsn test --peaks         # the heap and stack each step of each walk uses
dsn report --update-budget   # write the memory budget dsn check holds the app to
dsn run                  # on a reader's firmware, in eink-qemu (or its web page)
dsn flash --board x4pro  # the board's firmware onto a reader plugged in over USB
dsn device               # what the readers on USB are (backup, restore, monitor)
dsn install              # build, then the app onto the reader's card (its USB Drive, or the card itself)
dsn install FOLDER       # an app already built (app.bin and manifest.json), or a folder of them
dsn monitor --reset      # the reader's log, a crash's addresses named
```

`dsn doctor` says what it found: the compiler, the dessen runtime built in,
[eink-qemu](https://github.com/serialx/eink-qemu) and a CrossPoint build with
dessen apps for `dsn run`. Without eink-qemu installed, `dsn run` opens
[its web page](https://serialx.github.io/eink-qemu/), served from this
machine with the firmware and a card (dsn keeps a copy of the page).
[`docs/dsn.md`](docs/dsn.md) has every command.

## Building it: the dessen runtime

`build.rs` compiles dessen's interpreter, its FreeInk binding and desktop
runner (`host/Session.cpp` and what it needs), and the FreeInk SDK's renderer,
through a small C interface (`native/dessen_runtime.h`). It finds them in:

1. `DESSEN_DIR` and `FREEINK_SDK_DIR`, when set;
2. else `vendor/dessen` and `vendor/freeink-sdk` in this checkout: what the
   published crate carries (only the files compiled, `include` in
   Cargo.toml), and what CI checks out;
3. else a `dessen` checkout beside this one (or beside a folder above it),
   and `freeink-sdk` beside dessen, as dessen's own Makefile expects.

It needs a C++17 compiler. zlib and OpenSSL are compiled in (OpenSSL with the
default `vendored-openssl` feature; `--no-default-features` links the
system's libcrypto instead). `dsn --version` names the dessen it carries:
`dsn 0.1.0 (dessen 0.1.0)`, the version new goldens record.

## Releasing

1. Give Cargo.toml the new version.
2. Run `dsn changelog --title v0.2.0 --write`. Edit the section as you
   like, then commit `CHANGELOG.md`.
3. Push the tag `v0.2.0`.

The tag runs `.github/workflows/release.yml`. It builds dsn for macOS (Apple
silicon and Intel) and Linux (x86_64 and arm64), then makes a GitHub release
with:

- the binaries, as `dsn-<target>.tar.gz`;
- their `SHA256SUMS`;
- `install.sh`;
- its notes: `CHANGELOG.md`'s section for the tag, as written, else the
  changes since the last tag (`dsn changelog --release-notes`).

That release is what `install.sh` and `dsn self-update` download (and `cargo
binstall`, once dsn is on crates.io). `cargo publish`, from a checkout with `vendor/` in place, puts the
crate on crates.io.

## How it fits with dessen

```
dessen (C, C++)                          Dessen CLI (Rust)
  VM + binding + FreeInk renderer  --->    dsn: compiles them in, runs apps
  build/dessen: the plain runner           in process; scenarios, checks,
                                           goldens, coverage, standards
```

Pixels have to come from FreeInk's own renderer and fonts, which are C++, so
the drawing stays in dessen's sources; dsn compiles them in and asks a session
for its draw calls, `dsn_describe` reports and frames
(`src/runtime/session/mod.rs`). Everything that judges what was drawn lives here.

dessen-apps, the xpui apps, builds `dsn` from a checkout of this repository
beside it and runs every walk with `dsn test`: `make screens` there.

## Tests

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings   # pedantic, and no one-letter names
cargo test                                  # the unit tests
scripts/end-to-end.sh ~/Developer/Freeink/dessen            # dsn test: coverage, golden versions
scripts/dsn-end-to-end.sh ~/Developer/Freeink/dessen ~/xpui # every command on the template and a new app
```

`rustfmt.toml`, `clippy.toml` and `[lints]` in `Cargo.toml` set the rules:
clippy's pedantic lints, `unsafe` only in `src/runtime/ffi.rs`, and no name of
one character. `cargo test -- --ignored` with `DSN_ELF_DIR` and
`DSN_IMAGE_DIR` set also checks that dsn cuts images as `llvm-objcopy` does
(dessen-apps' `build/xpui/riscv32im-unknown-none-elf/release` and `build`).

`end-to-end.sh` needs `build/drawtest.bin` in the dessen checkout (`make`
there). dessen-apps' `make test` runs every xpui app's walks through
`dsn test`, 237 of them.

The screen tests are a port of the C++ engine dessen had (`dessen test`,
`host/screentest/`). Before it was dropped, a side-by-side run compared the
two on dessen's 237 walks over 8 apps, unbroken and broken on purpose, with
and without `--update`, in every mode: both printed the same, exited the same
and left the same files. Moving from `dessen play` in another process to the
runtime compiled in kept every answer and every picture byte for byte.

## Next

- The template, and so `dsn new`'s apps and the action's first run, needs
  xpui's `inspect` feature on xpui's and xpui-backends' `main`. Until it is
  merged, they build only against local checkouts: a `[patch]` in the app's
  `.cargo/local.toml`, as dessen-apps' `.cargo/local.toml.example` shows.
- dessen and the FreeInk SDK as git submodules in `vendor/`, so a checkout
  (and `cargo install --git`) builds with nothing beside it.
- A front end for app developers, such as a VS Code extension, runs on top of
  dsn: `dsn check`, `dsn test` and `dsn report --json`.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md): the checkouts, the build, your editor
(VS Code or Zed, with go to definition into dessen's C++), and the checks
before a pull request.

## License

MIT, as the FreeInk SDK: see [LICENSE](LICENSE).
