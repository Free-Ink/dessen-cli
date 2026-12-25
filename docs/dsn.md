# dsn

`dsn`, the Dessen CLI, makes, checks, builds, tests and runs dessen apps. It
works on the app in the current folder (or `--app FOLDER`): a Cargo package
with an `app.json` and screen tests in `tests/`, as `dsn new` makes it.
`dsn run` and `dsn install` also take apps already built, however they were
made. The
dessen runtime the tests run apps on is compiled into it.

```sh
curl -fsSL https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/install.sh | sh
```

([installing.md](installing.md) says more). The dessen runtime is inside it; `dsn --version` names the dessen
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

Settings live in two files, read key by key:

1. **The app's own**, `dsn.toml` or `.dsn.toml` in the app's root (beside
   its Cargo.toml): the name is yours to pick, but not both at once. Its
   paths are relative to the app's root, so it can be committed: each app
   keeps its own firmware and card to test on, apart from every other app.
2. **The global one**, `~/.config/dsn/config.toml`
   (`$XDG_CONFIG_HOME/dsn/config.toml`, or the file `$DSN_CONFIG` names),
   with absolute paths: whatever the app's file leaves out.

Each board's firmware is a key of its own: an app can set `firmware.x4pro`
and still take `firmware.x3` from the global file.

```sh
dsn config                                      # every key: its value and file, or what dsn does without it
dsn config set firmware.x4pro ../builds/x4pro   # in an app: into its dsn.toml
dsn config set --global run.board x4pro         # into ~/.config/dsn/config.toml
dsn config path                                 # the file a change goes to
```

`dsn config set` and `unset`, and `dsn run --save`, change the app's file
when run in an app (making `dsn.toml` if it has neither), and the global one
with `--global` or outside an app. A path is given from the current folder,
as a shell would take it.

`dsn config` also lists the keys that are not set, each with what it is
and what dsn does without it. Every key, its values and its default:
[configuration.md](configuration.md#dsntoml-and-the-global-settings).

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

When there is a terminal to ask, it asks a short form, each question with
its default ready (Return takes it):

- **Title:** the menu shows it; Title Case, at most about 36 characters
  (`word-game` suggests `Word Game`). **Description:** the line under it.
- **How it is driven,** picked with the arrow keys: keys and touch (the
  default: no `requires`), touch only (`requires` `touch`) or keys only
  (`buttons`).
- **Whether it needs PSRAM:** no (the default), or yes (`requires`
  `psram`: never on the Xteink X3 or X4). Such an app links within 128 KB,
  `--defsym=APP_MEM=131072` in its `.cargo/config.toml`, not 64 KB: one
  line to raise, up to what a PSRAM board gives an app (4 MB), which `dsn
  check` holds it to.
- **Whether it is a Home screen launcher:** no (the default), or yes
  (`home`).
- **The devices to test on,** a checklist (Space ticks) of the devices
  that can run the app, each with its screen, all ticked: the ones dsn
  knows ([`devices.toml`](configuration.md#devicestoml-the-devices-dsn-knows))
  and your own. Their screens are the golden sizes in `dsn.toml`, and the
  walks on a board none of them has are left out. The last entry, **Not
  listed**, asks for a device dsn does not know: its brand, its name, its
  screen in portrait (`600x960`), and whether it has buttons, touch and
  PSRAM. It is saved in the global settings' `[[devices]]`
  ([configuration.md](configuration.md#dsntoml-and-the-global-settings)),
  marked "your own" the next time, and the app is tested on it as on any
  other. It is for the screen tests alone: `dsn run` and `dsn flash` know
  only their own boards.

`--requires touch,buttons,psram` answers how it is driven and PSRAM at once,
`--home` the launcher question, and `--devices x4,eego_a4` the devices, by
id: a known device's `id` in `devices.toml`, or for one of your own its
brand and name in lower case, joined by `_` (`acme_reader_6`; `dsn config`
shows it). An id dsn does not know, or a device that cannot run the app
(`--requires touch` and the `x4`), is an error that lists the ones it can
take. Then it asks for the manifest's store
keys (see [the manifest](#the-manifest)):

- **Author:** as `Name <email>`. Git's `user.name` and `user.email` are
  offered.
- **Website:** the app's own page.
- **Identifier:** suggested by the website (`https://example.org` gives
  `org.example.word-game`, `https://github.com/someone` gives
  `com.github.someone.word-game`), or else by the author's email address,
  or else `com.example.word-game`, a stand-in to replace with a domain the
  author owns before the first release.

`-` leaves a key out. `--author` (once for each author), `--website` and
`--id` give them on the command line. Last it shows the answers and asks
whether to make the app; no makes nothing and exits 1. With `--yes`, or
without a terminal (CI, a pipe), nothing is asked and every answer takes
its default: no `requires` but the ones `--requires` names, every device
that can run the app (your own too), the author git's `user.name` without an email address
(the manifest is published with the app), and the suggested identifier. The
version is `0.1.0` in both `Cargo.toml` and `app.json`. The manifest's
`$schema` and the `#:schema` line of `dsn.toml` let an editor complete their
keys ([configuration.md](configuration.md#editor-completion)).

The app is the Dessen CLI's `templates/xpui-app`, Tally, renamed:

```
Cargo.toml, rust-toolchain.toml, .cargo/config.toml   how it builds
app.json, <name>.png         its menu entry and its icon
dsn.toml                     its golden sizes, one per device's screen
src/main.rs                  its heap, stack and the screen it opens on
src/model/                   the count and its words, as plain data
src/views/                   the number over Reset and Add One
src/screen.rs                the screen: the bar, the counter, the messages
tests/<name>.scenarios       its walks, by keys and by taps, and their checks
tests/unit/                  unit tests of the model, run with cargo test
.github/workflows/           CI with the dessen-test action, lints and unit
                             tests; a release on a tag
README.md, CHANGELOG.md
```

Its walks run on a board with keys and touch, with touch alone, and with
the Xteink X3's keys alone at 528x792; the walks on a board the app's
`requires` rules out, or none of its devices has, are left out (touch or
psram rule out the X3, and buttons touch alone; the X3's walks need the X3
picked, the touch-alone ones a device with touch). A golden size no walk
runs at, the screen of a device of your own, joins the scenarios' `sizes`. It has no goldens: the first `dsn test` writes
them in `tests/golden/<name>/` and fails on purpose, so that someone looks
at them. After that it passes `dsn check` (also `--budget`, after a build)
with no warnings, and clippy.

## dsn check

Looks at everything a build, a test and a card need, and says what is wrong
and what to do about it:

- **Cargo.toml:** it depends on `dessen`, has the `inspect` feature, and has
  a release profile that aborts on panic and optimizes for size.
- **Compiler:** `rust-toolchain.toml` pins one and names the app's target:
  `[build] target` in its `.cargo/config.toml`, `riscv32im-unknown-none-elf`
  (the default, which a device's VM runs) or `riscv32imc-unknown-none-elf`
  (compressed instructions, about a quarter smaller, which only a VM built
  with `DVM_RVC=1` runs). Any other target is an error.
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
  - Every walk run at a golden size (480x800, or `test.goldens`) has a
    golden there.
  - No golden belongs to a walk that is gone from every scenario file of
    the app (files beside each other that name one app share its goldens),
    at each golden size.
- **Link settings:** `.cargo/config.toml` links with `dessen.ld`, and its
  `APP_MEM` is at most 64 KB; for an app that `requires` `psram`, at most
  what a PSRAM board gives an app (4 MB). Where `APP_MEM` is set twice, the
  largest is checked.
- **Image:** the built image's header is valid and asks for at most
  61,440 B, the ceiling of every board (64 KB less a 4 KB buffer kept free).
  An app that needs more is cut down, or, until it can be, gives up the
  boards without PSRAM: its manifest `requires` `psram`, and it is held to
  what a PSRAM board gives an app (4 MB) instead. An image with compressed
  instructions (RV32IMC) is a warning: a device's VM is built without them
  (`DVM_RVC=0`, the default) and refuses it. dsn's own runtime has them, so
  its screen tests run both.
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

What the app may use, in bytes, in its Cargo.toml's
`[package.metadata.dessen.budget]`: `asks`, `code`, `heap_peak`,
`stack_peak` and `slack` ([configuration.md](configuration.md#packagemetadatadessenbudget)
says what each holds).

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

Only `title` is needed. Each other key, when present, must hold what it
says: every key, its type, values and who reads it is in
[configuration.md](configuration.md#appjson-the-manifest). `$schema` is for
an editor; `dsn build` leaves it out of the card's `manifest.json`.

## dsn build

Builds the release image with the app's own toolchain (`cargo build --release
--target riscv32im-unknown-none-elf`, or the target its `.cargo/config.toml`
names, into `build/release/`). Then it cuts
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
tally (dessen API 1, RV32IM)
  card     19,392 B  app.bin 19,280 B, manifest.json 112 B
  memory   22,560 B  asked for: 22 KB of the 61,440 B ceiling of every board
  flash         0 B  an app lives on the card and runs in memory

  where the memory goes
    code       18,074 B  80.1 %  .text
    constants   1,143 B   5.0 %  .rodata
    data           60 B   0.2 %  .data
    zeroed        992 B   4.3 %  .bss, with the heap's 816 B
    stack       2,288 B  10.1 %  stack!(2288), rounded up to 16 bytes

  boards (every one: at most 61,440 B, 64 KB less a 4 KB buffer)
    ok   Xteink X3, Xteink X4 (ESP32-C3, no PSRAM)
    ok   BOOX Picco, EEGO Reader A4, M5Stack Paper Mono, Metalio E-Ink 4, Seeed Sticky, Waveshare ESP32-S3-ePaper-3.97, Xteink X4 Classic, Xteink X4 Pro (ESP32-S3, PSRAM)

  largest functions and data
      2,218 B  function <xpui::screen::runtime::Runtime<dyn xpui::screen::runtime::page::Page<tally::screen::Msg>>>::build
      …

  peaks, run with the keys nnnccnnppb
    480x800    heap 704 B of 800 B, stack 1,828 B of 2,288 B
    1072x1448  heap 704 B of 800 B, stack 1,828 B of 2,288 B
```

Each line of the report means:

- **card:** what the app's folder takes on the SD card.
- **memory:** what the image header asks the VM for. The firmware allocates
  exactly that when the app starts. 61,440 B is the most any app may ask
  for, on every board; an app that `requires` `psram`, what a PSRAM board
  gives an app (4 MB).
- **flash:** an app takes no flash. The firmware's dessen runtime costs about
  7 KB of flash once, for every app.
- **where the memory goes:** the sections of the ELF. The heap of
  `dessen::heap!` is in `.bss`; the stack is the rest, from the end of `.bss`
  to the top.
- **boards:** every board holds an app to the 61,440 B ceiling: apps must
  run on boards without PSRAM. An app that `requires` `psram` is held to
  what a PSRAM board gives it instead, and a board without PSRAM says
  `unsupported: the app requires psram`. The boards are the devices dsn
  knows ([`devices.toml`](configuration.md#devicestoml-the-devices-dsn-knows)),
  one line for each chip: the ESP32-C3 ones (X3, X4) have no PSRAM; every
  ESP32-S3 one has it.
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

Builds the test image (the `inspect` feature on, 1 MB allowed, and
`--cfg dessen_panic_message`, so a walk whose app panics says the message
and where: `app panicked: index out of bounds: the len is 3 but the index
is 7 at src/main.rs:28:16`) and runs every walk in `tests/*.scenarios` on
the dessen runtime built in. The release image is built without it. Each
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

The walks run side by side, one per core, each in a copy of dsn that runs
one walk after another (`dsn worker`, internal: the help leaves it out).
What is printed comes in the walks' order, as when they ran one by one.

The check that a walk draws the same picture twice runs at the golden
sizes.

Every run writes `build/screens.html`: each walk's golden at each golden
size, its pictures at the other sizes, and what changed, with the log under
them. `--open` opens it.

The golden sizes are `test.goldens` in the settings ([Settings](#settings)):
the app's `dsn.toml`, then the global file. With scenario files named, they
are those of the app in or above the folder (`--app`), else of that folder's
own `dsn.toml` or `.dsn.toml`: a repository of several apps keeps the key in
its root and runs `dsn test --app . …` there.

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

The peaks are kept in `build/peaks/`, one file per image, and the next
`dsn check` or `dsn test --peaks` takes them again, without a walk, while
nothing they come from changed: this dsn (its
version, the runtime's and its own bytes), the release and test images,
where the heap and stack are, the walks asked for, and every scenario file
with the manifest and the `fs=` and `net=` folders it names. Anything else
a walk reads is not in that list: delete `build/peaks/` when the peaks
must be measured again.

`dsn test IMAGE.bin SCENARIOS...` runs scenario files on images named one by
one, as a repository of several apps does (dessen-apps' `make screens`);
`--walk APP` or `APP/WALK` then picks one app or walk.

## dsn run

```sh
dsn config set firmware.x3 ~/crosspoint-reader/.pio/build/default
dsn run                                  # a window: use the app by hand
dsn run --board x4pro --firmware ~/builds/x4pro --save   # run it, and keep it in the app's dsn.toml
dsn run --board x4pro --headless ready touch:220,160 wait-screen shot:added
dsn run --app build/sd/plugins/hello_xpui     # an app built without cargo, as make sd leaves it
dsn run --app build/sd/plugins                # every app in it, on one card
```

Each board's firmware is kept in the settings (`firmware.<board>`, the
app's `dsn.toml` first, see [Settings](#settings)): `--board` alone finds it
there. A board with none set stops with a message saying so. `--firmware
PATH` runs another one; add `--save` to keep it in the app's `dsn.toml` as
that board's firmware from then on (written before the run starts, so a
failed run keeps it too). `dsn config set` and `unset` change the same
setting by hand.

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
against a newer `DSN_API_VERSION` does not load, and neither does an RV32IMC
app on firmware whose VM was built without compressed instructions
(`DVM_RVC=0`, the default) or is from before them: build such an app for
`riscv32im-unknown-none-elf`, the default.

- **The window** (the default): eink-qemu's desktop window, with interactive
  timing. The app is used with the keys and the mouse there.
- **`--headless`:** runs the given eink-qemu steps (`eink-qemu steps` lists
  them; the default is `ready shot:app`) and keeps what they saw in
  `build/emulator/<time>-<board>/`: `shots/`, every frame, the firmware's
  log, and `report.html`.
- **`--turbo`:** quicker, without the device's timing.
- **Wi-Fi** is on: eink-qemu's network (`PICSimLabWifi`, open) is saved on
  the card's copy (`/.crosspoint/wifi.json`, as CrossPoint saves a network
  it joined), so the app's `wifi_connect` joins it with nothing to set up,
  and reaches the internet and this machine (10.0.2.2) through it. The
  card's own saved networks are left out of the copy: their passwords are
  tied to the reader that saved them. `--no-wifi` runs without it, to see how
  the app does offline; `run.wifi = false` in the app's `dsn.toml` makes that
  the default, and `--wifi` turns it back on for one run.

**Apps already built.** An app built some other way (Zig, C, Rust without
xpui, `make sd` in dessen-apps) runs as it is, with nothing built: give
`--app` its folder (its `app.bin` and `manifest.json`, and any files beside
them), its `app.bin`, or a folder of such folders (`make sd`'s
`build/sd/plugins/`), or run `dsn run` in one of those folders. A folder that
holds a `Cargo.toml` is always the project, built as above. Each manifest is
checked, as the firmware reads it, before the run; a file other than
`app.bin` is refused. Each app goes onto the card at `/plugins/<folder>/`;
the Home screen opens it at boot only when it is alone, so with several,
open them from **Plugins**. The run's files (`--headless`'s shots, the web
page's `card.img`) go in `emulator/` in dsn's cache folder (`dsn/` in the
system's, or `$DSN_CACHE`), never beside the apps. The settings are the
global ones, or those of an app's project the folder is in.

When the app panics, the firmware logs why and `dsn run` prints it at the
end (not with `--web`): `app panicked: out of memory: 1024 bytes
(/plugins/<app>/app.bin)`. `dsn test` shows the same line as the walk's
first problem.
- **`--web`:** eink-qemu's web page (<https://serialx.github.io/eink-qemu/>),
  even with the tool installed; it is also what `dsn run` does without the
  tool. dsn writes the card itself (`build/emulator/<time>-<board>-web/card.img`,
  64 MB, or a copy of `--card` with the app added) and serves it, the
  firmware's `firmware.bin` and the page itself from 127.0.0.1 (port 8417 when
  it is free), then opens the page with links to both. It serves until Ctrl-C.
  The page is a copy dsn keeps of the hosted one (in `dsn/eink-qemu` in the
  system's cache folder, or `eink-qemu` in `$DSN_CACHE`): the first run fetches it, about
  20 MB, and later runs only ask whether it changed, and work offline. Served
  from this machine, the page needs no browser permission; the hosted page
  would need Chrome's Local network access to read the files, and cannot ask
  for it. The page has no `--headless` or steps.

## dsn flash

```sh
dsn flash --board x4pro                          # firmware.x4pro from the settings
dsn flash --board x3 --firmware ~/builds/x3 --save
dsn flash --board x4pro --dry-run                # what would be written, no reader needed
dsn flash --board x4pro --firmware ~/Downloads/firmware.bin --monitor
```

Writes a CrossPoint firmware onto a reader plugged in over USB, with nothing
else installed: no PlatformIO, Python or esptool (dsn carries espflash). The
firmware comes from the settings as for `dsn run` (`firmware.<board>`,
`--firmware PATH`, `--save`): a build folder (`bootloader.bin`,
`partitions.bin`, `firmware.bin`), its `firmware.factory.bin`, or a
`firmware.bin` alone. The boards: `x3`, `x4`, `x4pro`, `eego_a4`,
`sticky` and `picco` (guarded, below).

The reader is found by Espressif's USB vendor ID (`--port` names it when
several are plugged in, or it is not found), put into its ROM loader, and
checked before anything is written:

- its chip is the board's (ESP32-C3 for the X3 and X4, ESP32-S3 for the
  others), and so is every image's;
- secure boot and flash encryption are off (with either on, an image nobody
  signed may never start: dsn writes nothing), and the loader is not in its
  secure download mode;
- the partition table ends within the reader's flash;
- the firmware fits its slot, and the partition table keeps no recovery app
  beside it (a maker's layout dsn leaves alone).

By default only the firmware is written, into the slot the reader's own
partition table names, then the boot data that starts it (Arduino's
`boot_app0`): the bootloader and the table stay as they are. **`--full`**
writes the build's bootloader and partition table too, as
`pio run -t upload` does, for a reader laid out differently. dsn shows what
goes where and writes it: running the command is the go-ahead. The card, its books and the reader's settings are
not touched. A write cut short leaves the reader in its ROM loader, which
cannot be erased: run `dsn flash` again.

Only `firmware.bin` is needed (`bootloader.bin` and `partitions.bin` only
for `--full`), and nothing ties it to dessen or to an app folder: any
CrossPoint build for the board, such as one downloaded to try a change, is
flashed the same way, from anywhere. **`--monitor`** shows the reader's log
once it restarts, as `dsn monitor` does.

Everything dsn finds is shown as it goes: the firmware (its size, and the
project, version, build date and ESP-IDF its app description names), the
reader (chip and revision, features, flash size, crystal, MAC, and the app
it boots now with its description), the partition table the firmware goes
by with its slot marked, then each check with what it found (`ok` or
`FAIL`), the plan, and the write. A failed check stops it: nothing is
written and the reader restarts.

**`--dry-run`** does all of that and writes nothing: with the reader when
one is plugged in, else from the build alone (with a build folder: a
`firmware.bin` alone goes where the reader's table says).

The **BOOX Picco** is guarded. Its maker asked CrossPoint to leave its
bootloader, partition table, boot data and `safeboot` recovery partition as
they are, so on top of the checks above:

1. **App slot only.** Only `firmware.bin` is written, at `0xE0000` (the
   stock `app` slot), and nothing below that address: not the boot data,
   never `--full`. The plan is checked against this floor again on its
   way to the reader.
2. **Stock layout.** The reader's partition table must be the Picco's
   stock one, entry for entry (`partitions_picco.csv` in CrossPoint).
3. **It boots that slot.** The boot data must already start `app` (as the
   stock firmware and CrossPoint leave it), so the firmware written is the
   one that starts.
4. **eFuses**, as above.
5. **A backup first.** The first time dsn sees the reader (by MAC), it
   copies its whole flash (16 MB) and checks the copy against the MD5 the
   reader computes itself. A later flash reuses it while the boot area is
   unchanged, else takes a new one. `dsn device restore` writes it back.
6. **Flash settings.** The firmware's flash mode and size are shown beside
   the bootloader's, which are the ones used.
7. **A rehearsal.** The backup, with the plan applied, is booted in
   eink-qemu's Picco: nothing is written unless it reaches its first
   screen. eink-qemu is needed for this.
8. **After the write**, espflash checks every byte's MD5, and dsn waits for
   CrossPoint's first log line.

On Linux the serial port needs permission (the `dialout` or `uucp` group).
If dsn cannot reach the loader, start the reader in download mode by hand
(its maker says how) and run it again.

## dsn device

```sh
dsn device                           # every reader on USB: what it is
dsn device backup                    # its whole flash, into dsn's backups
dsn device backup --to picco.bin
dsn device restore                   # its newest backup, written back
dsn device restore picco.bin
dsn device monitor --reset           # its log (the same as dsn monitor)
```

Reads every reader on USB (or `--port`) with nothing to set up, no board
and no firmware: its chip and revision, features, flash size and crystal,
MAC, security eFuses (secure boot, flash encryption, download mode), the app
it boots with its name, version and build date, which board it looks like
(by chip, and the Picco by its stock layout), its newest backup, and its
partition table. Each reader restarts afterwards. `dsn flash` shows the same
before it writes.

**`backup`** copies the reader's whole flash, as esptool's
`read_flash 0 ALL` does, and checks the copy against the MD5 the reader
computes itself. Beside the image, `<image>.toml` says what it is: MAC,
chip, flash size, MD5, when. Backups are kept per reader, by MAC, in
`$DSN_BACKUPS`, else `$XDG_DATA_HOME/dsn/backups`, else
`~/.local/share/dsn/backups`. **`restore`** writes one back over the whole
flash, after checking the image is still the one taken (MD5), and that it
was taken from this reader (MAC), the same chip, the same flash size.

## dsn monitor

```sh
dsn monitor --board x4pro            # the log, with crashes named from firmware.x4pro's ELF
dsn monitor --reset                  # restart the reader first, to see it boot
```

The reader's log over USB until Ctrl-C, as `pio device monitor` shows it
(`dsn device monitor` is the same command).
The reader is found as for `dsn flash` (`--port` names it). With the
firmware's ELF (`firmware.elf` in the board's build folder from the
settings, or beside `--firmware`'s `.bin`), every code address a line names
is followed by the function and source line it was in, inlined frames
included, so a crash's backtrace or registers (`Backtrace:`, `MEPC`, `RA`)
read as code. The ELF must be the build the reader runs. A dessen app's
panic (`[DSN] App panicked: ...`) stands out in red. When the reader
restarts or is unplugged, the monitor waits for it and goes on. In USB
Drive mode the port belongs to the drive: no log until the reader leaves it.

## dsn install

```sh
dsn install                          # build, then onto the one CrossPoint card mounted here
dsn install --to /Volumes/READER --home
dsn config set install.to /Volumes/READER   # then dsn install alone
dsn install --board x3 --monitor            # check requires for the X3; then its log
dsn install ~/Downloads/word-game           # an app built elsewhere, as it was sent
dsn install .                               # in an app's folder already built: as it is
dsn install sd/plugins --board x4pro        # every built app in a folder
```

Builds the app, the same release build as `dsn build` (so there is no
need to run that first), and copies its card folder to `/plugins/<app>/` on the
reader's card while it is mounted on this computer: the reader's **USB
Drive** (boards with USB mass storage: X4 Pro, X4C, EEGO A4, Paper Mono,
Metalio), or the card itself in a card reader, for any board. A mounted
card is found by its `.crosspoint` folder (`/Volumes` on macOS, `/media`
and `/run/media` on Linux, drive letters on Windows); `--to PATH`, or the
settings' `install.to`, names one.
The app's files are written over an earlier install's, and nothing is
deleted: what the app saved beside them stays. Nothing else on the card
changes. **`--home`** also makes it the Home screen (as `dsn run` does), so
it opens at boot. Then the card is ejected, so the reader takes it back:
`diskutil eject` on macOS; on Linux `udisksctl unmount` and `power-off`, as
the file manager does, else `umount`; on Windows dsn says to eject it. Only
a mount point is ejected, never the disk a folder sits on. `--no-eject`
leaves it mounted. `--home`/`--no-home` and `--eject`/`--no-eject` override
the settings' `install.home` and `install.eject` for one run.

Before building, the manifest's `requires` is checked against the reader's
board (`--board`, else `run.board`): an app the board cannot drive is not
installed, as the reader would not open it. Every board has buttons; the
X4 Pro, Picco, EEGO A4 and Sticky have touch and PSRAM, the X3 and X4
neither. With no board known, dsn says what the app requires and goes on.
**`--monitor`** then waits for the reader on USB (its card back in it, or
out of USB Drive) and shows its log, as `dsn monitor` does.

**Built apps.** Given folders, `dsn install` builds nothing and needs no
project: it installs apps as they were built, say one a developer sent you
to try before its code is out. Each folder is a built app, its `app.bin`
and `manifest.json` (and any files beside them), as `dsn build` leaves it
in `build/plugin/<app>/`; or a folder of them, as a card's `plugins/`. An
app goes to `/plugins/<folder's name>/`. Every app's manifest and
`requires` are checked before any is copied, so one the reader would
refuse leaves the card as it was. `--home` takes one app. The folders must
be named, the current one as `.`: with none, `dsn install` builds the app
here, and in a folder with no `Cargo.toml` that holds apps already built
it says so and names the command (`dsn install .`).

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
dsn 0.2.0
  ok    settings: /Users/me/.config/dsn/config.toml
  ok    cargo: /Users/me/.cargo/bin/cargo
  ok    rustup: /Users/me/.cargo/bin/rustup
  ok    runtime: dessen 0.2.0, built in
  ok    emulator: /Applications/eink-qemu.app/Contents/MacOS/eink-qemu (eink-qemu 0.9.3, where it is usually installed)
  ok    firmware.x3: /Users/me/crosspoint-reader/.pio/build/default
```
