# Dessen CLI

**`dsn`: from an idea to an app on your e-paper reader, with one tool.**

[![ci](https://github.com/Free-Ink/dessen-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/Free-Ink/dessen-cli/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/Free-Ink/dessen-cli)](https://github.com/Free-Ink/dessen-cli/releases/latest)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

[dessen](https://github.com/Free-Ink/dessen) runs small apps inside an e-paper reader's
firmware, with no reflashing. `dsn` is how you make them: it creates an app, checks it,
tests its screens, tells you what it costs, runs it in an emulator, and installs it on
your reader. The dessen runtime is compiled in, so the screens you test are drawn by the
reader's own renderer and fonts, with nothing else to install.

## Install

On macOS or Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/install.sh | sh
```

Or, with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

```sh
cargo binstall --git https://github.com/Free-Ink/dessen-cli dessen-cli
```

Both download the release binary and check it, and neither needs Rust. `dsn self-update`
keeps it current. More: [docs/installing.md](docs/installing.md).

## From zero to your reader

```sh
mkdir word-game && cd word-game
dsn new        # an app named after the folder, with screen tests and CI
dsn test       # every screen, at every size; build/screens.html shows them
dsn run        # in eink-qemu, on a CrossPoint build with dessen
dsn install    # build, then copy it onto the reader's card
```

`dsn new` asks a few questions (how the app is driven, whether it needs
PSRAM, the devices to test on), then gives you a working app written with
[XPUI](https://github.com/XPUI-Framework/xpui-framework), screen tests that pass, and a
GitHub workflow that runs them, ready to change. Every key of the files it
writes: [docs/configuration.md](docs/configuration.md).

## What dsn does

| | |
|---|---|
| **Start** | `dsn new` makes an app; `dsn doctor` checks your setup |
| **Check** | `dsn check`: the package, the compiler, link settings, the manifest, the tests and the memory budget |
| **Test** | `dsn test` walks every screen at 480×800, 800×480 and 1448×1072, and compares the pictures and the elements with goldens |
| **Measure** | `dsn report`: bytes on the card, memory, the boards it fits, and where the code comes from, by crate, file or type. `dsn test --peaks`: heap and stack at every step |
| **Run** | `dsn run`: on a reader's firmware in [eink-qemu](https://github.com/serialx/eink-qemu), or its web page with no install |
| **Ship** | `dsn build` for the card folder; `dsn install` onto a mounted card, also for apps others built |
| **Reader** | `dsn flash` puts a firmware on a reader over USB. `dsn device` says what's plugged in, with backup and restore. `dsn monitor` shows its log, with crashes named |
| **Release** | `dsn changelog` writes a release's notes from git, and thanks the people who wrote it |

Every command: [docs/dsn.md](docs/dsn.md).

## Screen tests you can read

A walk is the keys and taps that reach a screen. A check says in words what the screen
must show. From the app `dsn new` makes:

```
walk add-by-keys expect="1 tap" : n c
check bar "Tally" is detail="1 tap"
check text "1" above button "Add One"
check button "Add One" is focused=yes

walk add board=touch expect="1 tap" : @"Add One"
check button "Reset" is focused=no
```

dsn also holds every screen to the e-paper screen standards: tap sizes, the bar, the
actions. Coverage tells you when a screen shows something no check names. The format:
[docs/scenarios.md](docs/scenarios.md).

## CI in one step

An app's repository tests itself on every push:

```yaml
- uses: Free-Ink/dessen-cli/actions/dessen-test@main
```

The action runs `dsn check`, `dsn build`, `dsn test` and the memory budget. `dsn new`
writes the workflow for you, and a release workflow that publishes the card folder when
you push a tag.

## Readers

| Board | Reader | `dsn run` | `dsn flash` |
|---|---|:---:|:---:|
| `x3`, `x4` | Xteink X3, X4 (ESP32-C3, keys) | ✓ | ✓ |
| `x4pro` | Xteink X4 Pro (ESP32-S3, PSRAM, touch and keys) | ✓ | ✓ |
| `picco` | BOOX Picco (ESP32-S3, PSRAM, touch) | ✓ | ✓, guarded |
| `eego_a4` | EEGOREAD A4 (ESP32-S3, PSRAM) | | ✓ |
| `sticky` | Seeed reTerminal Sticky (ESP32-S3, PSRAM) | | ✓ |

On the Picco, `dsn flash` checks the reader's fingerprint, backs up the app slot and
rehearses the write before it writes, and never touches the boot area.

`dsn new` and `dsn report` know more devices than these, from
[`devices.toml`](devices.toml); to add one, see
[Adding a device](docs/configuration.md#adding-a-device).

## Documentation

| | |
|---|---|
| [docs/dsn.md](docs/dsn.md) | Every command and its options |
| [docs/scenarios.md](docs/scenarios.md) | Walks, checks, goldens, coverage and the standards |
| [docs/configuration.md](docs/configuration.md) | Every file and key of an app: `app.json`, `dsn.toml`, the budget, the scenario files; the JSON Schemas editors complete them with |
| [docs/installing.md](docs/installing.md) | Installing and updating dsn |
| [docs/architecture.md](docs/architecture.md) | How dsn is built: its code, and the dessen runtime it compiles in |
| [docs/releasing.md](docs/releasing.md) | Releasing a new dsn |
| [CONTRIBUTING.md](CONTRIBUTING.md) | From a fresh machine to a pull request |

## The family

| Project | What it is |
|---|---|
| [dessen](https://github.com/Free-Ink/dessen) | The runtime: the interpreter, the device binding and the C, Rust and Zig SDKs |
| **Dessen CLI** (this repository) | `dsn`, the tool |
| [XPUI](https://github.com/XPUI-Framework/xpui-framework) | A declarative UI framework for e-paper apps |
| [dessen-apps](https://github.com/Free-Ink/dessen-apps) | Apps built with XPUI, tested with dsn |

## License

MIT, as the FreeInk SDK: see [LICENSE](LICENSE).
