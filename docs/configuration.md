# Configuration: every file and key of an app

Each file of an app that holds settings, every key in it, and who reads it.
`dsn new` writes all of them. What a command does with them is in
[dsn.md](dsn.md); how walks and goldens work, in [scenarios.md](scenarios.md).

| File | What it holds | Read by |
|---|---|---|
| [`app.json`](#appjson-the-manifest) | The menu entry: title, description, what a board needs, store keys, icon | The firmware (as the card's `manifest.json`), dsn, a store |
| [`dsn.toml`](#dsntoml-and-the-global-settings) or `.dsn.toml` | dsn's settings for this app: firmware, card, golden sizes | dsn |
| `~/.config/dsn/config.toml` | dsn's settings for every app, under the app's own | dsn |
| [`Cargo.toml`](#cargotoml) | The package; under `[package.metadata.dessen]`, where the manifest and tests are, and the memory budget | cargo, dsn |
| [`.cargo/config.toml`](#cargoconfigtoml) | The target and the link flags | cargo; dsn check reads them |
| [`rust-toolchain.toml`](#rust-toolchaintoml) | The compiler and the target it installs | rustup; dsn check reads it |
| [`tests/*.scenarios`](#scenario-files) | The screen tests: settings, then walks and their checks | dsn test, dsn check |

## Editor completion

The files `dsn new` writes name a JSON Schema, so an editor completes their
keys, shows what each one is and marks a wrong value as you type:

- `app.json` starts with `"$schema":
  "https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/schemas/app.schema.json"`.
  VS Code, Zed and JetBrains editors read it as it is.
- `dsn.toml` starts with `#:schema
  https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/schemas/dsn.schema.json`,
  as taplo reads it (Even Better TOML in VS Code, and any editor running
  taplo's language server). The same schema fits `.dsn.toml` and the global
  `config.toml`. `dsn config set` keeps the line, and adds it to a file that
  has none.

Both schemas are in this repository, [`schemas/`](../schemas); dsn's tests
hold them to the keys dsn reads, so neither can name a key dsn does not take
or leave one out. To add the line to an older app, copy it from above.

## app.json, the manifest

The app's menu entry, beside its Cargo.toml (or where
[`[package.metadata.dessen] manifest`](#packagemetadatadessen) says). `dsn
build` copies it into the card folder as `manifest.json`, leaving `$schema`
out. Only `title` is needed; every other key, when present, must hold what
the table says. `dsn check` reads it as the firmware will: a wrong value is
an error (`dsn build` stops on one), a key it does not know a warning.

| Key | Type | Values | Absent | Read by |
|---|---|---|---|---|
| `$schema` | string | The address of [`schemas/app.schema.json`](../schemas/app.schema.json) | No completion | Editors; left off the card |
| `title` | string | The menu's label, in Title Case, at most about 36 characters (longer, or a lower-case word, is a warning) | Needed: an error | The firmware's menu |
| `description` | string | The line under the title: what the app is for | A warning | The firmware's menu |
| `id` | string | Reverse-DNS, lower-case parts split by dots, at most 128 characters: `org.example.word-game`. The first parts are a domain you own; it never changes after the first release | No identifier | A store |
| `version` | string | As Cargo writes one, `1.2.0` or `1.2.0-beta.1`; the same as Cargo.toml's (a warning if not) | No version | A store; the template's release workflow checks a tag against it |
| `website` | string | `https://…` or `http://…` | No page | A store |
| `authors` | list of strings | `"Name <email>"` or `"Name"` | No one credited | A store |
| `contributors` | list of strings | Written as `authors` | No one credited | A store |
| `icon` | string | A PNG's file name beside the manifest: 64×64, black, white and at most two greys, opaque | No icon | `dsn build` copies it into the card folder; the firmware does not show it yet |
| `requires` | list of strings | `touch`, `buttons`, `psram`: what a board must have to run the app. Both `touch` and `buttons` is a warning (only boards with both run it) | Every board runs it | The firmware; `dsn test` (a walk on a board without it fails); `dsn check` and `dsn report` (`psram` raises the memory ceiling) |
| `home` | boolean | `true` offers the app as the reader's Home screen | `false` | The firmware |

```json
{
  "$schema": "https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/schemas/app.schema.json",
  "title": "Word Game",
  "description": "Find words in a grid",
  "id": "org.example.word-game",
  "version": "0.1.0",
  "website": "https://example.org/word-game",
  "authors": ["Ana Lima <ana@example.org>"],
  "contributors": ["Bo Chen <bo@example.org>", "Cy Diaz"],
  "icon": "word-game.png",
  "requires": ["touch"]
}
```

`dsn new` asks how the app is driven (keys and touch: no `requires`; touch
only: `touch`; keys only: `buttons`), whether it needs PSRAM (`psram`) and
whether it is a launcher (`home`); `--requires` and `--home` answer on the
command line.

## dsn.toml and the global settings

dsn's settings live in two files with the same keys, read key by key:

1. **The app's own**, `dsn.toml` or `.dsn.toml` beside its Cargo.toml (not
   both). Its paths are relative to the app, so it can be committed.
2. **The global one**, `~/.config/dsn/config.toml` (`$XDG_CONFIG_HOME/dsn/config.toml`,
   or the file `$DSN_CONFIG` names), with absolute paths: whatever the app's
   file leaves out.

`dsn config` shows every key, set or not, and the file each value comes
from; `dsn config set KEY VALUE` and `dsn config unset KEY` change the app's
file (`--global`: the global one); `dsn config path` names the file a change
goes to. An unknown key is an error: dsn will not run on a file it cannot
read whole.

| Key | Type | Values | Unset |
|---|---|---|---|
| `emulator` | path | The eink-qemu command-line tool `dsn run` starts | `eink-qemu` on the PATH, else the macOS app's |
| `firmware.<board>` | path, per board | A CrossPoint build with dessen apps: a PlatformIO build folder (`.pio/build/default`) or a firmware `.bin`. Boards: `x3`, `x4`, `x4pro`, `picco`, and for `dsn flash` alone `eego_a4`, `sticky`. Each board is a key of its own | `dsn run` and `dsn flash` need `--firmware` |
| `run.board` | board | The board `dsn run` and `dsn flash` use when none is named | The only board with a firmware |
| `run.card` | path | The SD card image `dsn run` starts from (a copy of it; the image is never changed) | A blank card |
| `run.wifi` | boolean | Wi-Fi in the emulator, with its network saved on the card; `--wifi` / `--no-wifi` decide for one run | `true` |
| `install.to` | path | The card's folder as mounted, for `dsn install` (need not be mounted when set) | The one CrossPoint card mounted |
| `install.home` | boolean | `dsn install` makes the app the reader's Home screen | `false` |
| `install.eject` | boolean | `dsn install` ejects the card after | `true` |
| `test.goldens` | list of sizes | The screen sizes `dsn test` keeps goldens at, `WIDTHxHEIGHT`, at least one, none twice ([scenarios.md](scenarios.md#goldens-at-more-sizes)). `dsn config set test.goldens 480x800,552x768` | `["480x800"]` |

```toml
#:schema https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/schemas/dsn.schema.json
emulator = "/opt/eink-qemu/bin/eink-qemu"

[firmware]
x4pro = "../../CrossPoint/builds/x4pro"

[run]
board = "x4pro"
card = "tests/cards/sample.img"
wifi = false

[install]
to = "/Volumes/READER"
home = true
eject = false

[test]
goldens = ["480x800", "552x768"]
```

`dsn new` writes `test.goldens` from the readers you test on, one size per
screen: 480x800 (Xteink X4 and X4 Pro, BOOX Picco, Sticky), the Xteink X3's
528x792 (its 792x528 panel in portrait) and the EEGO A4's 552x768. It offers
the readers that can run the app (touch or PSRAM leaves out the X3 and X4),
all of them ticked.

## Cargo.toml

The package, as cargo reads it. `dsn check` also needs:

- a dependency on `xpui-dessen` (an XPUI app) or `dessen` (both is a
  warning: XPUI's app reaches the device through `xpui-dessen` alone);
- an `inspect` feature, which the test build turns on so the scenarios'
  checks can name components;
- a `[profile.release]` with `panic = "abort"` and `opt-level = "z"`.

### [package.metadata.dessen]

| Key | Type | Values | Unset | Read by |
|---|---|---|---|---|
| `manifest` | path | The manifest, from the folder of Cargo.toml | `app.json` | dsn |
| `tests` | path | The folder of the scenario files, from the folder of Cargo.toml | `tests` | dsn |

### [package.metadata.dessen.budget]

The memory the app may use, in bytes. `dsn check` (after `dsn build --test`)
and `dsn check --budget` fail when a number grows past its budget plus the
slack; `dsn report --update-budget` writes the numbers it measures, leaving
the rest of the file as it was ([dsn.md](dsn.md#the-budget)). Every key is
optional; a key not listed here is an error.

| Key | Type | What it holds | Unset |
|---|---|---|---|
| `asks` | bytes | The memory the image header asks for | Not held |
| `code` | bytes | The code, `.text` | Not held |
| `heap_peak` | bytes | The most heap one step of the walks used | Not held |
| `stack_peak` | bytes | The most stack one step of the walks used | Not held |
| `slack` | bytes | How far each may grow past its number before the check fails | `0` (`--update-budget` writes 256 in a new table) |

```toml
[package.metadata.dessen.budget]
asks = 31472
code = 26568
heap_peak = 800
stack_peak = 1780
slack = 256
```

## .cargo/config.toml

How cargo builds the app for the reader. What the template sets, and why:

| Setting | Why |
|---|---|
| `include = [{ path = "local.toml", optional = true }]` | `.cargo/local.toml`, kept out of git, holds a `[patch]` table to build against local checkouts of XPUI or dessen |
| `[build] target = "riscv32im-unknown-none-elf"` | The reader's VM runs RV32IM. `riscv32imc-unknown-none-elf` (compressed instructions, about a quarter smaller) runs only on a VM built with `DVM_RVC=1`; `dsn check` warns about it, and refuses any other target |
| `-C link-arg=-Tdessen.ld` | dessen's link script: the image header and the memory layout. `dsn check` fails without it |
| `-C link-arg=--defsym=APP_MEM=65536` | The 64 KB an app links within: the link fails past it. `dsn check` fails above 64 KB (above what a PSRAM board gives an app, 4 MB, when the manifest `requires` `psram`) |
| `-C link-arg=--defsym=APP_STACK=8192` | The image asks only for what it uses, code through `.bss` plus this much stack, and `APP_MEM` becomes the most it may grow to. `dessen::stack!` in `src/main.rs` wins over it |
| `--cfg xpui_static_host` | XPUI reaches its host by name, not through a vtable, so the app links only the drawing it uses |
| `-C link-arg=--icf=all` | The linker folds identical functions |
| `-C llvm-args=-inline-threshold=23` | Inline a little more than `opt-level = "z"`: smaller and faster on the VM. `dsn check` warns when it is missing; measure 20 to 26 again when the toolchain moves |

`dsn check` reads every `.cargo/config.toml` cargo reads, from the app's
folder up, and checks the flags cargo would pass. `tests/unit/.cargo/config.toml`
sets `[build] target = "host-tuple"`, so the unit tests build for the
computer.

## rust-toolchain.toml

| Key | What the template sets |
|---|---|
| `channel` | The compiler XPUI is built with, pinned (`1.100.1`) |
| `components` | `rustfmt`, `clippy`, and `llvm-tools` (its `llvm-objcopy` cuts the image out of the ELF) |
| `targets` | `riscv32im-unknown-none-elf`, so rustup installs it. `dsn check` fails without the file, and when it does not name the app's target |

## Scenario files

`tests/<app>.scenarios`: settings first, then walks, each with its checks
under it. [scenarios.md](scenarios.md#scenario-files) says what each walk
option and event does; the keys are these.

Settings, one `key = value` a line:

| Key | Values | Unset |
|---|---|---|
| `app` | The image's name: `build/<app>.bin` | Needed |
| `manifest` | The manifest whose `requires` each walk's board must meet, from the app's folder | No manifest: every board runs it |
| `board` | `touch`, `buttons` or `both`: the default board of every walk | `both` |
| `sizes` | The default sizes, `WIDTHxHEIGHT`, split by spaces | `480x800 800x480 1448x1072` |
| `standards` | `bar`, `taps`, `actions`: the screen standards checked | None |
| `coverage` | `full` (every reported thing must be named by a check) or `report` | `report` |

Walk options, after the walk's name and before ` : `:

| Option | Values | Unset |
|---|---|---|
| `expect="text"` | Text the walk's last screen must show | Nothing expected |
| `board=` | `touch`, `buttons` or `both` | The file's `board` |
| `sizes=` | Sizes split by commas: `sizes=480x800,552x768` | The file's `sizes` |
| `fs=` | Storage folders beside the scenario file, split by commas, or `empty` | No storage |
| `net=` | A folder of network fixtures beside the scenario file | No network |
| `covers` | Every book has a stand-in cover | No covers |
| `pushed` | The screen is pushed: it needs a back arrow | Not pushed |
| `skip=` | Checks not run on this walk, split by commas | Every check |

`dsn new` keeps the template's walks for the boards the app can be driven
on and the readers you test on: the walks with touch alone go when the app
`requires` `buttons` or no reader picked has touch, and the Xteink X3's
walks (keys alone, at 528x792) go unless the X3 is picked.

## Environment

| Variable | What |
|---|---|
| `DSN_CONFIG` | The global settings file, in place of `~/.config/dsn/config.toml` |
| `XDG_CONFIG_HOME` | Where the global settings are, `dsn/config.toml` in it |
| `DSN_CACHE`, `XDG_CACHE_HOME` | Where dsn keeps what it makes outside an app: `$DSN_CACHE`, else `dsn/` in the system's cache folder |
| `DSN_BACKUPS`, `XDG_DATA_HOME` | Where `dsn device backup` keeps backups: `$DSN_BACKUPS`, else `$XDG_DATA_HOME/dsn/backups`, else `~/.local/share/dsn/backups` |
| `UPDATE_GOLDENS` | `1` is `dsn test --update` |
| `SCREEN_TOLERANCE` | `dsn test`'s tolerance in pixels (1) |
