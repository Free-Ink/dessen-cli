# dsn

`dsn`, the Dessen CLI, makes, checks, builds, tests and runs dessen apps. It
works on the app in the current folder (or `--app FOLDER`): a Cargo package
with an `app.json` and screen tests in `tests/`, as `dsn new` makes it. The
dessen runtime the tests run apps on is compiled into it.

```sh
curl -fsSL https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/install.sh | sh
```

(the README says more). The dessen runtime is inside it; `dsn --version` names the dessen
it carries.

| Command | What it does |
|---|---|
| `dsn new [NAME]` | Make a new app: an xpui app, its manifest, screen tests and CI |
| `dsn check` | Check the app's folder: Cargo.toml, compiler, link settings, manifest, tests, image |
| `dsn build` | Build the image for the device, and the folder to copy to the card |
| `dsn test` | Run the screen tests on the dessen runtime built in |
| `dsn report` | What the app costs: bytes on the card, memory, boards, largest code; `--by` where the code comes from, `--against` what moved, `--update-budget` the budget |
| `dsn run` | Run the app on a reader's firmware, in the eink-qemu emulator or its web page |
| `dsn doctor` | Check what dsn needs, and where it found it |
| `dsn config` | Show or change dsn's settings |
| `dsn changelog` | What changed in a release and who to thank, from git: for CHANGELOG.md and release notes |
| `dsn check-update` | Whether a newer dsn is released |
| `dsn self-update` | Replace this dsn with the latest release |

Exit codes: 0 when everything passed, 1 when a check or a screen test failed,
2 when dsn could not do what it was asked (with the reason on stderr).
`dsn run` exits with eink-qemu's code.

## Settings

`dsn config set KEY VALUE` keeps a setting in `~/.config/dsn/config.toml`
(`$XDG_CONFIG_HOME/dsn/config.toml`, or the file `$DSN_CONFIG` names). Paths
are kept absolute.

| Key | What |
|---|---|
| `emulator` | The eink-qemu command-line tool. Without it: `eink-qemu` on the PATH, else the macOS app's |
| `firmware.<board>` | A CrossPoint build with dessen apps, per board (`x3`, `x4`, `x4pro`, `picco`): a PlatformIO build folder (`.pio/build/default`) or a firmware `.bin` |
| `run.board` | The board `dsn run` starts when none is named |
| `run.card` | The SD card image `dsn run` starts from (a copy of it) |

`dsn doctor` says what it found, and where.

## dsn new

```sh
mkdir word-game && cd word-game && dsn new   # named after the empty folder
dsn new word-game                            # in a new folder word-game/
dsn new word-game --title "Word Game" --description "Find words in a grid" \
    --requires touch --author "Ana Lima <ana@example.org>" --website https://example.org --yes
```

Without a name, `dsn new` makes the app in the current folder, which must be
empty (a `.git` folder or Finder's `.DS_Store` do not count), and names it
after the folder: `Word Game` gives `word-game`. A name starts with a letter
and holds lowercase letters, digits, `-` and `_`.

It asks for the title (the menu shows it; Title Case, at most about 36
characters; `word-game` suggests `Word Game`) and the description (the line
under it), when there is a terminal to ask. `--requires touch,buttons,psram`
says what a board needs (nothing: any board), and `--home` offers the app as
the reader's Home screen.

Then it asks for the manifest's store keys (see [the manifest](#the-manifest)):

- **Author:** as `Name <email>`. Git's `user.name` and `user.email` are
  offered.
- **Website:** the app's own page.
- **Identifier:** suggested by the website (`https://example.org` gives
  `org.example.word-game`, `https://github.com/someone` gives
  `com.github.someone.word-game`), or else by the author's email address.

`-` leaves a key out. `--author` (once for each author), `--website` and
`--id` give them on the command line. With `--yes` nothing is asked: the
author is git's `user.name`, without an email address (the manifest is
published with the app), and the identifier is the suggested one. The
version is `0.1.0` in both `Cargo.toml` and `app.json`.

The app is the Dessen CLI's `templates/xpui-app`, Tally, renamed:

```
Cargo.toml, rust-toolchain.toml, .cargo/config.toml   how it builds
app.json                     its menu entry
src/main.rs                  its memory and the screen it opens on
src/screen.rs                that screen: a number, Add One and Reset
tests/<name>.scenarios       its walks, and the checks on each
.github/workflows/test.yml   CI with the dessen-test action
README.md
```

It has no goldens: the first `dsn test` writes them in `tests/golden/<name>/`
and fails on purpose, so that someone looks at them.

## dsn check

Looks at everything a build, a test and a card need, and says what is wrong
and what to do about it:

- **Cargo.toml:** it depends on `dessen`, has the `inspect` feature, and has
  a release profile that aborts on panic and optimizes for size.
- **Compiler:** `rust-toolchain.toml` pins one and names `riscv32im-unknown-none-elf`.
  `riscv32imc` is an error, since the VM decodes no compressed instructions.
- **Linking:** `.cargo/config.toml` links with `dessen.ld`, and `APP_MEM` is
  64 KB at most.
- **Manifest:**
  - `app.json` is valid JSON with a title and a description.
  - `requires` names only `touch`, `buttons` and `psram`.
  - `home` is true or false.
  - Each store key present holds what it says (see [the manifest](#the-manifest)).
  - The version is the one in Cargo.toml (a warning).
  - The icon, if named, is beside it.
  - No other keys.
  - The title is in Title Case and at most about 36 characters.
- **Source:** `src/main.rs` forbids unsafe code.
- **Screen tests:**
  - Every scenario file parses.
  - Its `manifest =` file exists.
  - Every walk has a golden.
  - No golden belongs to a walk that is gone.
- **Image:** the built image's header is valid and asks for 64 KB at most.

Errors exit 1; warnings do not.

## The manifest

`app.json`, `manifest.json` on the card, is the app's menu entry. It also says
what a store will list the app by.

```json
{
  "title": "Word Game",
  "description": "Find words in a grid",
  "id": "org.example.word-game",
  "version": "0.1.0",
  "website": "https://example.org/word-game",
  "authors": ["Ana Lima <ana@example.org>"],
  "contributors": ["Bo Chen <bo@example.org>", "Cy Diaz"],
  "icon": "icon.png",
  "requires": ["touch"]
}
```

| Key | What it holds |
|---|---|
| `title` | The menu's label, in Title Case. Needed. |
| `description` | The line under the title. |
| `requires` | What a board needs to run the app: `touch`, `buttons`, `psram`. |
| `home` | `true` offers the app as the reader's Home screen. |
| `id` | Reverse-DNS: lower-case parts split by dots, the first ones a domain the author owns. It stays the same for the app's life. |
| `version` | As Cargo writes one: `1.2.0`, `1.2.0-beta.1`. For a Rust app, the same as Cargo.toml's. |
| `website` | The app's own page: `https://…`. |
| `authors` | Who made it, as Cargo's `authors` were: `"Name <email>"`, or `"Name"`. |
| `contributors` | People who helped since, written the same, credited beside the authors. |
| `icon` | A PNG beside the manifest, 64×64, in black, white and at most two greys, opaque. `dsn build` puts it in the card folder. The firmware does not show it yet. |

Only `title` is needed. Each other key, when present, must hold what the table
says.

## dsn build

Builds the release image with the app's own toolchain (`cargo build --release
--target riscv32im-unknown-none-elf`, into `build/release/`). Then it cuts
`build/<app>.bin` out of the ELF, as `objcopy -O binary` does, and stages the
folder for the card:

```
build/plugin/<app>/app.bin
build/plugin/<app>/manifest.json
build/plugin/<app>/icon.png        if the manifest names an icon
```

Copy that folder into `/plugins/` on the reader's card. CrossPoint also reads
`/.crosspoint/plugins/` and `/.plugins/`; turn on **Settings → Connectivity →
Plugins**, then open **Home → Plugins → the app**. `--test` also builds the
test image (`build/<app>.test.bin`), and `--locked` builds what `Cargo.lock`
names. A build stops if the manifest has errors the firmware would trip on.

The same image as the dessen-apps Makefile builds, byte for byte. An app
whose manifest is not `app.json` beside its Cargo.toml names it:

```toml
[package.metadata.dessen]
manifest = "../../nook_xpui.json"
```

## dsn report

```
tally (dessen API 1)
  card     24,054 B  app.bin 23,964 B, manifest.json 90 B
  memory   30,144 B  asked for: 29.4 KB of the 64 KB every app gets
  flash         0 B  an app lives on the card and runs in memory

  where the memory goes
    code       22,612 B   75.0 %  .text
    constants   1,156 B    3.8 %  .rodata
    data          196 B    0.6 %  .data
    zeroed      2,076 B    6.8 %  .bss, with the heap's 2,064 B
    stack       4,100 B   13.6 %  dessen::stack!(4096), rounded up to 16 bytes

  boards
    ok   X3, X4 (ESP32-C3, no PSRAM)   up to 128 KB
    ok   X4 Pro, Picco (PSRAM)         up to 4 MB

  largest functions and data
      2,288 B  function <xpui::screen::runtime::Runtime<tally::Tally> as …>::loop_
      …

  peaks, run with the keys nnnccnnppb
    480x800    heap 624 B of 2,048 B, stack 2,024 B of 4,100 B
    1072x1448  heap 624 B of 2,048 B, stack 2,024 B of 4,100 B
```

Each line of the report means:

- **card:** what the app's folder takes on the SD card.
- **memory:** what the image header asks the VM for. The firmware allocates
  exactly that when the app starts.
- **flash:** an app takes no flash. The firmware's dessen runtime costs about
  7 KB of flash once, for every app.
- **where the memory goes:** the sections of the ELF. The heap of
  `dessen::heap!` is in `.bss`; the stack is the rest, from the end of `.bss`
  to the top.
- **boards:** what CrossPoint lets an app ask for: 128 KB on boards without
  PSRAM, 4 MB on boards with it. An app that `requires` `psram` fits only the
  latter.
- **largest:** the biggest functions and data, demangled, to know where to
  cut. `--top N` lists more.
- **peaks** (`--peaks`): the dessen runtime fills the heap and the stack with
  a pattern, runs the app with `--keys` (`c` confirm, `b` back, `p` previous,
  `n` next, `t<x>,<y>;` a tap) at two screen sizes, and reports how far it
  wrote into each. Size `dessen::heap!` and `dessen::stack!` from these, with
  room to spare.

`--json` prints the same as JSON, for other programs. `--no-build` reports on
the image already built.

## dsn test

Builds the test image (the `inspect` feature on, 128 KB allowed) and runs
every walk in `tests/*.scenarios` on the dessen runtime built in. Each
scenario file's goldens are beside it, in `golden/<app>/`.
[`scenarios.md`](scenarios.md) is the format and what is checked. An app that
keeps its tests elsewhere names the folder:

```toml
[package.metadata.dessen]
tests = "checks"
```

- `--update`: rewrite the goldens that differ, after looking at the diffs.
- `--walk NAME`: run only that walk.
- `--sizes 480x800,…`: run only those screen sizes.
- `--show`: print each walk's last trace.
- `--standards`: list what the app still breaks of the screen standards.
- `--coverage`: list what the checks name of what each screen reports.

Every run writes `build/screens.html`: each walk's golden, its pictures at the
other sizes, and what changed, with the log under them. `--open` opens it.

`dsn test IMAGE.bin SCENARIOS...` runs scenario files on images named one by
one, as a repository of several apps does (dessen-apps' `make screens`);
`--walk APP` or `APP/WALK` then picks one app or walk.

## dsn run

```sh
dsn config set firmware.x3 ~/crosspoint-reader/.pio/build/default
dsn run                                  # a window: use the app by hand
dsn run --board x4pro --headless ready touch:220,160 wait-screen shot:added
```

Builds the release image and stages its card folder, then starts the board's
firmware in eink-qemu: its command-line tool when it is installed, else its
web page (below). The app goes onto a copy of the card at
`/plugins/<app>/`. The card is a blank one, or `--card IMAGE` (`run.card`);
that image itself never changes.

The app also becomes the firmware's Home screen (`customHomeApp` in
`/.crosspoint/settings.json`, with plugins on), so it opens at boot. With a
card of your own, its other settings are kept. When the app exits, the
firmware falls back to its own Home. `--no-open` only puts the app on the
card: open it from **Plugins**.

The firmware must be a CrossPoint build with dessen apps (branch
`feat/dessen-apps`), from the same dessen ABI as the app. An app built
against a newer `DSN_API_VERSION` does not load.

- **The window** (the default): eink-qemu's desktop window, with interactive
  timing. The app is used with the keys and the mouse there.
- **`--headless`:** runs the given eink-qemu steps (`eink-qemu steps` lists
  them; the default is `ready shot:app`) and keeps what they saw in
  `build/emulator/<time>-<board>/`: `shots/`, every frame, the firmware's
  log, and `report.html`.
- **`--turbo`:** quicker, without the device's timing.
- **`--web`:** eink-qemu's web page (<https://serialx.github.io/eink-qemu/>),
  even with the tool installed; it is also what `dsn run` does without the
  tool. dsn writes the card itself (`build/emulator/<time>-<board>-web/card.img`,
  64 MB, or a copy of `--card` with the app added) and serves it, the
  firmware's `firmware.bin` and the page itself from 127.0.0.1 (port 8417 when
  it is free), then opens the page with links to both. It serves until Ctrl-C.
  The page is a copy dsn keeps of the hosted one (in `dsn/eink-qemu` in the
  system's cache folder, or `$DSN_CACHE`): the first run fetches it, about
  20 MB, and later runs only ask whether it changed, and work offline. Served
  from this machine, the page needs no browser permission; the hosted page
  would need Chrome's Local network access to read the files, and cannot ask
  for it. The page has no `--headless` or steps.

## dsn changelog

```sh
dsn changelog                               # the changes since the last tag, printed
dsn changelog --title v1.2.0 --write        # into CHANGELOG.md, before tagging v1.2.0
dsn changelog --from v1.0.0 --to v1.1.0     # any range
```

Reads the git history of the current folder's repository, an app's or any
other:

- **What it covers:** `--to` (HEAD by default) back to the tag before it, or
  to `--from`.
- **One line per change:** a merged pull request is one line, its title and
  number (`Search a catalogue (#14)`). A commit made straight on the main
  branch is one line, its subject. A pull request merged without its title
  (GitHub's "Default message" setting) lists its commits, each with the
  pull request's number.
- **Thanks:** each line thanks the people who wrote its commits, and their
  `Co-authored-by:` lines, once each: `@someone` when GitHub knows their
  account, else by name. It is not whoever pressed merge, and bots are left
  out.

```
## v1.2.0 (2026-12-06)

- Fix the title (Thanks @ana-lima)
- Search a catalogue (#14) (Thanks @bo and @cy-diaz)
```

The accounts come from GitHub's API when `origin` is on github.com: one
request (read only) for the release's commits. `GH_TOKEN` or `GITHUB_TOKEN`
is sent with it when set: a private repository needs one, and it raises
GitHub's hourly limit for requests. An email address
GitHub hides (`123+someone@users.noreply.github.com`) names the account
without asking. If GitHub cannot answer (offline, or commits not pushed),
dsn says so and thanks by name. `--offline` never asks.

The title is `--title`, else the tag on `--to`, else `Unreleased`. `--write`
puts the section into `CHANGELOG.md` (or the file it names): in place of the
section with the same title or of `Unreleased`, else above the newest
release. `--release-notes` prints a GitHub release's notes: the section
`CHANGELOG.md` has for the release, as written there (edits and all), else
the one git gives, without its heading. An app's release workflow and dsn's
own use it.

## dsn check-update and dsn self-update

```
$ dsn check-update
dsn 0.2.0 is out (this is 0.1.0): dsn self-update installs it
$ dsn self-update
dsn 0.1.0 -> 0.2.0 (/Users/me/.local/bin/dsn)
```

They read the latest release of `Free-Ink/dessen-cli` on GitHub. `self-update`
then does four things:

1. It downloads `dsn-<target>.tar.gz` for this platform.
2. It checks the download against the release's `SHA256SUMS`.
3. It runs the new dsn once, to see that it says the new version.
4. It renames it over this dsn.

A failed step changes nothing. `--force` installs the latest release even if
it is not newer. dsn needs to be able to write in its own folder. Without a
token, GitHub answers 60 requests an hour from one address; when they are
used up, both commands say so and when they come back. A token in
`GH_TOKEN` or `GITHUB_TOKEN` raises the limit.

## dsn doctor

```
dsn 0.1.0
  ok    settings: /Users/me/.config/dsn/config.toml
  ok    cargo: /Users/me/.cargo/bin/cargo
  ok    rustup: /Users/me/.cargo/bin/rustup
  ok    runtime: dessen 0.1.0, built in
  ok    emulator: /Applications/eink-qemu.app/Contents/MacOS/eink-qemu (eink-qemu 0.9.3, where it is usually installed)
  ok    firmware.x3: /Users/me/crosspoint-reader/.pio/build/default
```
