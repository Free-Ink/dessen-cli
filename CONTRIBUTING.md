# Contributing to the Dessen CLI

Thank you for helping. This page gets you from a fresh machine to a change
ready for review. [README.md](README.md) says what dsn is,
[docs/architecture.md](docs/architecture.md) how it is built, and
[AGENTS.md](AGENTS.md) has the map of the code and the rules every change
follows. Read both before your first change.

## What you need

- **Rust**, through [rustup](https://rustup.rs) (stable). Apps that dsn
  builds name their own toolchain and target, and rustup installs them when
  needed.
- **A C++17 compiler.** On macOS, Xcode or its command-line tools
  (`xcode-select --install`). On Linux, `build-essential` or your
  distribution's equivalent.
- **git**, and **Python 3** if you change dessen's call list.

## The checkouts

dsn compiles the dessen runtime into itself, from dessen's sources and the
FreeInk SDK's. Clone the three repositories side by side:

```sh
mkdir freeink && cd freeink
git clone https://github.com/Free-Ink/dessen
git clone https://github.com/Free-Ink/freeink-sdk
git -C freeink-sdk checkout "$(cat dessen/abi/.freeink-sync)"   # the commit dessen pins
git clone https://github.com/Free-Ink/dessen-cli
cd dessen-cli
cargo build
```

`build.rs` finds `dessen` beside this checkout (or beside a folder above it),
and `freeink-sdk` beside dessen. To use checkouts elsewhere, set `DESSEN_DIR`
and `FREEINK_SDK_DIR`. The first build also compiles OpenSSL, which takes a
few minutes. After that, a build recompiles the runtime only when dessen, the
SDK or `native/` change.

To run the dsn you built:

```sh
cargo run -- doctor
cargo run -- test --app ../some-app
cargo install --locked --path .        # as `dsn`, in ~/.cargo/bin
```

Set `DSN_CONFIG=/tmp/dsn-config.toml` to keep a trial's settings away from
your own (`~/.config/dsn/config.toml`).

## Your editor

rust-analyzer handles the Rust. For C and C++, clangd needs to know how each
file is compiled. A build writes that to `compile_commands.json` at the root
of the checkout (git ignores it). It covers `native/`, and dessen's and the
SDK's sources too. So from `native/dessen_runtime.cpp`, "go to definition"
on `Session` opens dessen's `host/Session.h`, and works inside it.

dessen and the SDK live outside this folder, where clangd would not look for
the file. The editor settings here point clangd at it:

- **VS Code:** install the recommended extensions, rust-analyzer and clangd
  (`.vscode/extensions.json`). `.vscode/settings.json` passes clangd the
  file. If Microsoft's C/C++ extension is installed too, let clangd turn off
  its IntelliSense when it asks, so the two do not compete.
- **Zed:** nothing to install. `.zed/settings.json` passes clangd the file.

The file appears after the first `cargo build`, or when rust-analyzer first
checks the project. If it goes missing, run `touch build.rs && cargo build`.

On macOS, clangd must know the C++ library of your Xcode's SDK. An older
clangd, such as the clangd 17 that Zed downloads when none is on your `PATH`,
reports errors inside the SDK's headers (`__builtin_clzg`). Use Xcode's:
`xcrun --find clangd` gives its path. Put that path in your editor's user
settings: `"clangd.path"` in VS Code, or `lsp.clangd.binary.path` in Zed.

## Checks before a pull request

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
shellcheck install.sh                  # when you change it
```

CI runs these four on every push. Two longer scripts also run dsn the way app
authors do. Run them when you change what dsn builds, tests, prints or
writes:

```sh
# dsn test on dessen's drawtest app: run `make` in dessen first. It needs
# the RISC-V compiler dessen's AGENTS.md describes.
sh scripts/end-to-end.sh ../dessen

# The template app and a new app: check, build, report, test, changelog.
# The second folder holds clones of XPUI-Framework's xpui-framework (cloned
# as xpui), xpui-chrome and xpui-backends. Set FIRMWARE to a CrossPoint build
# with dessen apps to run it in eink-qemu too.
FIRMWARE=… sh scripts/dsn-end-to-end.sh ../dessen ../xpui-checkouts
```

dessen-apps' `make test` (237 walks) is the reference for anything the screen
tests print or write. A change there is deliberate, and documented in
`docs/scenarios.md`.

`rustfmt.toml`, `clippy.toml` and `[lints]` in `Cargo.toml` set the rules:
clippy's pedantic lints, `unsafe` only in `src/runtime/ffi.rs`, and no name of
one character. `cargo test -- --ignored`, with `DSN_ELF_DIR` and
`DSN_IMAGE_DIR` set, also checks that dsn cuts images as `llvm-objcopy` does
(dessen-apps' `build/xpui/riscv32im-unknown-none-elf/release` and `build`).

The screen tests are a port of the C++ engine dessen had (`dessen test`,
`host/screentest/`). Before it was dropped, a side-by-side run compared the
two on dessen's 237 walks over 8 apps, unbroken and broken on purpose, with
and without `--update`, in every mode: both printed the same, exited the same
and left the same files. Moving from `dessen play` in another process to the
runtime compiled in kept every answer and every picture byte for byte.

## Writing something new

These are the rules in [AGENTS.md](AGENTS.md), in short:

- **A module does one thing.** A command is `src/commands/<name>.rs` with
  its own `Arguments`. It is a variant in `src/cli.rs` and a line in
  `commands::dispatch`, and `docs/dsn.md` documents it. A module with parts
  or tests is a folder: `name/mod.rs`, its parts, and `name/tests.rs`.
- **A test that fails on broken code.** Every change to a check, the trace
  reader, the goldens, the card or the changelog comes with a unit test. Break
  the code on purpose once, and see the test fail.
- **Names say what they hold.** No identifier is one character long. Clippy's
  pedantic lints are on, and an `#[allow]` says why.
- **Never bless a golden you have not opened**, and never raise a tolerance
  to make a test pass.
- **dessen draws; dsn judges.** If a check needs something the runtime does
  not say, change dessen's `host/Session` and `native/dessen_runtime`
  together, in pull requests to both repositories.
- **Keep other people's files as they are.** Change what your work needs,
  and leave the rest's formatting alone.

## Pull requests and the changelog

Open pull requests against `main`. Each merged pull request becomes one line
in the next release's notes (`dsn changelog`). That line is the pull
request's title, and it thanks the people who wrote the commits. So write
the title as the line you would want to read: "Search a catalogue", not
"Fix stuff". Keep one subject per pull request.

## License

dsn is MIT licensed ([LICENSE](LICENSE)). By contributing, you agree that
your contribution is licensed the same way.
