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
| `dsn check` | Check the app's folder: Cargo.toml, compiler, link settings, manifest, tests, image, memory budget |
| `dsn build` | Build the image for the device, and the folder to copy to the card |
| `dsn report` | What the app costs: bytes on the card, memory, boards, largest code; `--by` where the code comes from, `--against` what moved, `--update-budget` the budget |
| `dsn test` | Run the screen tests on the dessen runtime built in; `--peaks` the heap and stack each step uses |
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
  64 KB at most (an error above).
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
- **Image:** the built image's header is valid and asks for at most
  61,440 B, the ceiling of every board (64 KB less a 4 KB buffer kept free).
  There is no asking for more: an app that needs more is cut down.
- **Budget,** once both builds are there (`dsn build --test`): the release
  build against [the budget](#the-budget) in Cargo.toml, and
  `dessen::heap!` and `dessen::stack!` against the walks' peaks (as
  `dsn test --peaks` measures them):
  - a number past its budget plus the slack is an error;
  - a heap or stack less than 10 % over its peak is an error;
  - one more than 50 % over its peak is a warning, unless the test build
    needs it: room up to the test build's peak plus 10 % (rounded up to
    16 bytes) is never too much, since the test build (the `inspect`
    feature, which reports what each component draws) runs in the same
    `dessen::heap!` and `dessen::stack!`, and its screen tests would fail
    with less;
  - no budget is a warning.

`dsn check --budget` checks only the image and the budget, and fails when the
builds are not there: the dessen-test action runs it after `dsn test`.

Errors exit 1; warnings do not.

### The budget

What the app may use, in bytes, in its Cargo.toml:

```toml
[package.metadata.dessen.budget]
asks = 28096        # the memory the image asks for
code = 23136        # .text
heap_peak = 624     # the most heap a walk's step uses
stack_peak = 2164   # the most stack
slack = 256         # how far each may grow before dsn check fails
```

Every key is optional; `slack` is 0 without one. `dsn report --update-budget`
builds the app and its test build, runs every walk step by step, and writes
the numbers it measured (the slack kept, 256 B when new); the rest of
Cargo.toml, comments too, stays as it was. Run it when growth is meant, and
commit the table with the change that caused it. An app without walks gets
no `heap_peak` or `stack_peak`.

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
  card     24,562 B  app.bin 24,444 B, manifest.json 118 B
  memory   28,096 B  asked for: 27.4 KB of the 61,440 B ceiling of every board
  flash         0 B  an app lives on the card and runs in memory

  where the memory goes
    code       23,136 B  82.3 %  .text
    constants   1,111 B   3.9 %  .rodata
    data          196 B   0.6 %  .data
    zeroed        824 B   2.9 %  .bss, with the heap's 816 B
    stack       2,824 B  10.0 %  dessen::stack!(2816), rounded up to 16 bytes

  boards (every one: at most 61,440 B, 64 KB less a 4 KB buffer)
    ok   X3, X4 (ESP32-C3, no PSRAM)
    ok   X4 Pro, Picco (PSRAM)

  largest functions and data
      2,588 B  function <xpui::screen::runtime::Runtime<tally::screen::Tally>>::build
      …

  peaks, run with the keys nnnccnnppb
    480x800    heap 624 B of 800 B, stack 2,164 B of 2,824 B
    1072x1448  heap 624 B of 800 B, stack 2,164 B of 2,824 B
```

Each line of the report means:

- **card:** what the app's folder takes on the SD card.
- **memory:** what the image header asks the VM for. The firmware allocates
  exactly that when the app starts. 61,440 B is the most any app may ask
  for, on every board.
- **flash:** an app takes no flash. The firmware's dessen runtime costs about
  7 KB of flash once, for every app.
- **where the memory goes:** the sections of the ELF. The heap of
  `dessen::heap!` is in `.bss`; the stack is the rest, from the end of `.bss`
  to the top.
- **boards:** every board holds an app to the 61,440 B ceiling: apps must
  run on boards without PSRAM. An app that `requires` `psram` fits only
  boards with it.
- **largest:** the biggest functions and data, demangled, to know where to
  cut. `--top N` lists more.
- **peaks** (`--peaks`): the dessen runtime fills the heap and the stack with
  a pattern, runs the app with `--keys` (`c` confirm, `b` back, `p` previous,
  `n` next, `t<x>,<y>;` a tap) at two screen sizes, and reports how far it
  wrote into each. `dsn test --peaks` measures the walks instead, step by
  step.

`--json` prints the same as JSON, for other programs. `--no-build` reports on
the images already built.

### Where the code comes from: --by

`--by crate,file,type` (any of them) builds the app a second time, into
`build/attribution/`, with line tables (`debuginfo=limited`) and otherwise
as the release build, and charges each instruction of `.text` through
DWARF's chain of inlined calls to the innermost frame outside `core` and
`alloc`: an `Iterator::map` inlined into xpui's layout is xpui's. Crates
come from `cargo metadata`, the same rule for every crate. When the side
build's `.text` or `.rodata` differs from the release build's, the report
warns that its numbers are near, not exact.

```
  code by crate (each instruction charged to the innermost frame outside core and alloc)
     15,496 B  66.9 %  xpui
      2,452 B  10.5 %  xpui-dessen
      1,624 B   7.0 %  core
      1,160 B   5.0 %  dessen
      1,000 B   4.3 %  alloc
        632 B   2.7 %  compiler-builtins
        460 B   1.9 %  xpui-chrome
        280 B   1.2 %  tally
         32 B   0.1 %  (no debug info)

  code by crate and top source folder
      5,296 B  22.8 %  xpui screen/
      3,256 B  14.0 %  xpui host/
      …

  code by type (functions: every copy of a generic)
      7,576 B  32.7 %   14 fns  xpui::screen::runtime::Runtime  (Driver)
      1,208 B   5.2 %    3 fns  xpui::layout::stack::Stack
      …

  drop glue by type
        232 B   1.0 %    1 fns  xpui::screen::navigation::NavigationScreen
      …

  constants (.rodata, 1,111 B)
        200 B  vtables (5)
        200 B    View (5)
        344 B  jump tables (6)
         60 B  strings (2)
          0 B  named data (0)
        507 B  other
```

- **crate:** what is left in `core` and `alloc` is code no other crate's
  frame wraps. Code without line tables (memset, memcpy, the start-up
  assembly) is listed by function.
- **file:** each crate's top source folder (`xpui screen/`), then each file.
- **type:** functions by the type they are a method of, with how many copies
  (one a generic instantiation) and the traits implemented; then drop glue
  by the type dropped.
- **constants:** `.rodata` by what it holds: vtables (a drop, size and align
  header then function pointers; by trait when the symbol names one), jump
  tables (addresses into one function), strings, named data, and the rest.

`--json` adds them as `attribution`.

### What moved: --against

```sh
dsn report --by crate --json > base.json      # before the change
dsn report --against base.json --fail-on-growth 512
```

lists what moved since the saved report: the sections, then (when both have
`attribution`) the crates and source folders, then the largest functions
and data in both, those new among the largest and those no longer among
them. `--fail-on-growth N` exits 1 when the memory asked for or any section
grew by more than N bytes. `--json` adds the movement as `against`.

```
  since base.json
    sections
        +1,952 B    18,592 B -> 20,544 B    asks
        +1,952 B    15,284 B -> 17,236 B    image
        +1,900 B    14,452 B -> 16,352 B    code
           +52 B       832 B -> 884 B       constants
    crates
        +1,720 B     9,652 B -> 11,372 B    xpui
          +108 B       520 B -> 628 B       core
      …
    source folders
        +1,496 B           - -> 1,496 B     xpui layout/
      …
    new among the largest
           668 B  <xpui::layout::stack::VStack<()> as xpui::view::engine::Node<()>>::measure
    no longer among the largest
           648 B  <xpui::screen::navigation::bar::Bar>::new
dsn: a section grew by 1952 B, more than --fail-on-growth 512
```

### The budget: --update-budget

`--update-budget` writes [the budget](#the-budget) from this build and its
walks' peaks, then says what `dsn check` would of the heap and stack it
sets aside. It fails, the table written all the same, when the app asks for
more than the ceiling or its heap or stack is too tight.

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
- `--peaks`: measure the heap and stack each step of each walk uses (below).

Every run writes `build/screens.html`: each walk's golden, its pictures at the
other sizes, and what changed, with the log under them. `--open` opens it.

### Heap and stack per step: --peaks

`dsn test --peaks` builds the release and test images, and runs every walk
(`--walk`, `--sizes` pick some) on the release image, the one a reader runs,
with the heap and stack painted. After each step (the start, then each
event) it measures how far the step wrote into each, then paints them again,
so each step is measured on its own; and it counts the instructions the step
ran. Each walk runs first on the test image, since the release image
reports nothing: that run finds where taps on words (`@Label`) land, and the
title each step's bar reports. A step is named by the screen it ends on, that
title, whole even where a narrow screen draws it cut short (`Ca…` at
480 px is still `Catalogs`), so one screen is one row at every size.
Without a test image a screen is named by the title it draws, and a walk
cannot tap on words.

```
peaks per step: heap, stack, instructions run
  tally/add@480x800
    start     Tally   heap     624 B  stack   2,164 B       50,289
    @Add One  Tally   heap     624 B  stack   2,164 B       55,491
  tally/leave@480x800
    start     Tally   heap     624 B  stack   2,164 B       50,289
    b         Tally   heap     624 B  stack   1,716 B        6,579

per screen, the most one step used
  Tally   heap     624 B  stack   2,164 B       55,699  (12 steps)

most: heap 624 B of 800 B (tally/root@480x800 start)
      stack 2,164 B of 2,824 B (tally/root@480x800 start)
      55,699 instructions in one step (tally/add-by-keys@480x800 c)
```

The heap is the highest byte written in `dessen::heap!`'s arena, and so
counts what a step left allocated before it; the stack is the deepest byte
written. `--json` prints the same as data. `dsn check` holds
`dessen::heap!` and `dessen::stack!` to these peaks, and the budget's
`heap_peak` and `stack_peak` are their maxima.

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
