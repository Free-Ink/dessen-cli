# Installing dsn

```sh
curl -fsSL https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/install.sh | sh
```

[`install.sh`](../install.sh) downloads the latest release's dsn for macOS or
Linux. It checks the download against the release's `SHA256SUMS` and puts dsn
in a folder already on `PATH` that you can write: `~/.local/bin`, `~/bin`,
`~/.cargo/bin` or `/usr/local/bin`, or where a dsn already is. It needs no
Rust, cargo or Homebrew. `DSN_INSTALL_DIR` names another folder, and
`DSN_VERSION=0.2.0` another release.

```sh
dsn check-update    # is there a newer dsn?
dsn self-update     # put it in this one's place (checked the same way)
```

With [cargo-binstall](https://github.com/cargo-bins/cargo-binstall), the same
release binaries:

```sh
cargo binstall --git https://github.com/Free-Ink/dessen-cli dessen-cli
```

It reads the version from this repository's `Cargo.toml` and downloads that
release's binary, with no compiling.

dsn isn't on crates.io yet: its fatfs dependency is a git revision until fatfs
0.4.0 is released. After that, `cargo binstall dessen-cli` and `cargo install
dessen-cli` (compiled on your machine: a C++ compiler and about two minutes)
will work too.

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
