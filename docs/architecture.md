# How dsn is built

dsn is one Rust program with the dessen runtime compiled in. This page is the map of
its code and of how it builds that runtime. [CONTRIBUTING.md](../CONTRIBUTING.md) gets
a checkout building, and [AGENTS.md](../AGENTS.md) has the rules every change follows.

## The code

| | |
|---|---|
| `src/` | **`dsn`**: one module per command (`src/commands/`), and the parts they share |
| `src/testing/` | The screen tests `dsn test` runs: scenarios, checks, goldens, the page of screens |
| `src/runtime/`, `native/`, `build.rs` | The dessen runtime, compiled in from dessen and the FreeInk SDK |
| `src/emulator/` | `dsn run`: eink-qemu's command-line tool, or its web page with a card dsn writes; `apps/`: the app built, or apps already built |
| `src/flash/` | `dsn flash`: a firmware onto a reader over USB, through espflash; `dsn device`: what a reader is, its backups and restore; per-reader profiles (the Picco guarded) |
| `src/monitor/`, `src/install/` | `dsn monitor`: the reader's log, crashes named; `dsn install`: the app onto its mounted card |
| `actions/dessen-test/` | The GitHub Action an app repository's CI uses: `dsn check`, `build`, `test` and `check --budget` |
| `templates/xpui-app/` | The app `dsn new` makes (its `Cargo.toml.template` becomes its `Cargo.toml`), tested as Tally |
| `docs/dsn.md` | Every `dsn` command |
| `docs/scenarios.md` | Walks, goldens, checks, coverage and the standards: the reference |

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

## The dessen runtime it compiles in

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
`dsn 0.2.0 (dessen 0.2.0)`, the version new goldens record.

## Next

- dessen and the FreeInk SDK as git submodules in `vendor/`, so a checkout
  (and `cargo install --git`) builds with nothing beside it.
- A front end for app developers, such as a VS Code extension, runs on top of
  dsn: `dsn check`, `dsn test` and `dsn report --json`.
