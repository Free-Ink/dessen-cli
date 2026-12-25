# Changelog

What changed in each release of dsn, newest first. `dsn changelog --write`
adds a release's section from the git history, to edit as you like. A tag's
GitHub release takes its section as its notes.

## v0.3.0

- `dsn new` makes a complete app: model, views, unit tests, icon, goldens at
  three sizes and a budget that passes `dsn check --budget`; with no website
  or email address its identifier is `com.example.<name>`. CI runs a fresh
  one through every gate.
- `dsn new` asks a short form, with a default for each question: how the
  app is driven (keys and touch, touch only, keys only), whether it needs
  PSRAM, whether it is a Home screen launcher, and a checklist of the
  devices to test on, whose screens become its golden sizes; then the
  answers to confirm. Flags skip their questions; `--yes` or no terminal
  takes every default, as before.
- The devices dsn knows are one file, `devices.toml` (brand, name, screen,
  chip, buttons, touch, PSRAM), read by `dsn new` and `dsn report`, which
  now lists the X4 Classic and the Waveshare ESP32-S3-ePaper-3.97 too; a
  contributor adds one with a pull request to it alone. `dsn new`'s "Not
  listed" asks for a device of your own and keeps it in the global
  settings' `[[devices]]` for next time.
- `dsn new --devices x4,eego_a4` names the devices to test on by id, your
  own included, and refuses one it does not know or that cannot run the app.
- An app `dsn new` makes that requires `psram` links within 128 KB
  (`APP_MEM=131072`), not 64 KB.
- docs/configuration.md lists every file and key of an app: `app.json`,
  `dsn.toml` and the global settings, the budget, `.cargo/config.toml`,
  `rust-toolchain.toml` and the scenario files.
- JSON Schemas for `app.json` and `dsn.toml` (`schemas/`), so an editor
  completes their keys: `dsn new` names them (`$schema`, `#:schema`),
  `dsn check` takes `$schema`, `dsn build` leaves it off the card's
  `manifest.json`, and `dsn config set` keeps the `#:schema` line.
- `dsn config` lists the keys that are not set too, each with what it is
  and what dsn does without it.

## v0.2.2

- `dsn test`, `dsn test --peaks` and `dsn check` run the walks side by
  side, one per core, each in a copy of dsn; what they print is the same,
  in the same order.
- `dsn test --peaks` and `dsn check` read each walk's trace as it comes,
  not again after every step: a long walk no longer takes four times as
  long to measure as to test.
- The runtime built into dsn is compiled with -O3: a few percent faster.
- The check that a walk draws the same picture twice runs at the golden
  sizes only.
- `dsn check` and `dsn test --peaks` keep the peaks in `build/peaks/` and
  take them again while nothing they come from changed: the app, its
  walks and fixtures, and dsn itself.

## v0.2.1

- `dsn check` reads every `.cargo/config.toml` cargo reads, from the
  app's folder up, not only the nearest. An app whose own config adds
  flags to its workspace's no longer fails with "does not link with
  dessen.ld".
- `dsn test`'s test build may ask for 1 MB, as the desktop gives (it was
  128 KB), so an app that requires PSRAM builds with the `inspect` feature.
- A walk with `covers` gives every book a stand-in cover, so its screens and
  the peaks show what an app's covers take.

- `dsn run` runs apps already built, with no project and no build: an app
  made with Zig, C or Rust without xpui, or by dessen-apps' `make sd`. Run
  it in the app's folder (its `app.bin` and `manifest.json`, and any files
  beside them), or name that folder, its `app.bin` or a folder of such
  folders (`make sd`'s `build/sd/plugins/`) with `--app`. Each manifest is
  checked before the run, and every app goes on the card at
  `/plugins/<folder>/`. One app alone opens at boot; with several, open
  them from **Plugins**. A folder with a `Cargo.toml` in it is still the
  project, built first as before.
- A run of apps already built keeps its files (`--headless`'s shots, the
  web page's `card.img`) in `emulator/` in dsn's cache folder (`dsn/` in
  the system's, or `$DSN_CACHE`), so nothing is written beside the apps.
- `dsn test` keeps goldens at more sizes than 480x800: `[test] goldens =
  ["480x800", "552x768"]` in `dsn.toml` (or `dsn config set test.goldens
  480x800,552x768`). A walk is compared at each golden size it runs at; the
  480x800 goldens keep their names, the others sit beside them as
  `<screen>@552x768.png`, `.elements`, `walks@552x768.txt` and
  `version@552x768`, each size updated, deduplicated, stamped and checked by
  `dsn check` on its own. Unset, nothing changes. With scenario files named,
  `dsn test` reads the `--app` folder's `dsn.toml` when it is not in an app.

## v0.2.0

- `dsn install FOLDER…` installs apps already built, with no project and no
  build: an app's folder (`app.bin` and `manifest.json`, as `dsn build`
  leaves it) or a folder of them, as a card's `plugins/`. Each is checked as
  a built app is (manifest, `requires` for the board) before any is copied;
  `--home` takes one app.
- A walk's `@back` taps the rect the app gave `back_button` when the frame
  on screen shows no arrow (a popup a parked app drew alone), where a tap
  is Back, as on a device (`dessen_back_button` in the runtime's C
  interface).
- The compiled-in runtime is dessen's smaller call set: its desktop calls
  (`dsn_describe`, `dsn_panic`) are built in with `DESSEN_DESKTOP`, as a
  device's firmware leaves them out, and `host/Image.cpp` is now the
  desktop's `image_convert` (a JPEG or PNG made a 1-bit BMP, as a device's
  cover converter makes it). `dsn_fetch_to_sd` takes a request head (`GET <url>` and
  header lines); a `net=` fixture answers it with `x.status`, `x.require`
  (the request headers it needs, else 401) and `x.stall` (a server gone
  silent until `b` cancels it). See `docs/scenarios.md`. Build dsn against
  a dessen with the smaller call set.
- The text rule lets a fill hide where two texts meet: a popup drawn with
  the screen, its panel cutting through a line of the content, no longer
  reads as two texts on top of each other. Before, the fill had to cover
  the whole of the first text.
- `dsn flash` shows what it checks and what it found: the firmware's app
  description (project, version, build date, ESP-IDF), the reader's chip
  and revision, features, flash size, crystal, MAC and the app it boots now,
  the partition table with the firmware's slot marked, and each check as
  `ok` or `FAIL` with its numbers (the firmware's share of its slot, the
  table's end against the flash, the eFuses). It also checks that the
  partition table fits the reader's flash. `--dry-run` inspects a plugged-in
  reader the same way and writes nothing. The confirmation question and
  `--yes` are gone: running the command is the go-ahead.
- `dsn device` reads every reader on USB with nothing to set up: chip,
  revision, features, flash, crystal, MAC, security eFuses, the app it
  boots, which board it looks like, its backup and its partition table.
  `dsn device backup` copies a reader's whole flash, checked against the
  reader's own MD5, and `dsn device restore` writes it back (same MAC,
  chip and flash size only); `dsn device monitor` is `dsn monitor`.
- `dsn flash --board picco`, guarded: the app slot only, above a hard
  floor at 0xE0000; the reader's table must be the stock one entry for
  entry, and boot that slot; a backup of the whole flash first, and the
  write rehearsed on it in eink-qemu before the reader is touched; then a
  wait for CrossPoint's first log line. The secure download mode is
  checked on every board.
- `dsn install` says that it builds: its help, and a `built` line with the
  image and its size. It always ran `dsn build`'s release build first, so
  `dsn build` before it is never needed.
- `dsn install` writes the app's files over an earlier install and deletes
  nothing, so what the app saved in its folder (catalogs, caches) stays.
- `dsn install` checks the manifest's `requires` against the reader's
  board (`--board`, else `run.board`) before building, and refuses an app
  the board cannot drive; `--monitor` waits for the reader on USB and shows
  its log.
- `dsn install` settings: `install.to` (the card's folder; it need not be
  mounted when set), `install.home` and `install.eject`, with `--no-home`
  and `--eject` to override them for one run. On Linux the card is
  ejected too (`udisksctl unmount` and `power-off`, else `umount`), only
  when the folder is a mount point.
- `dsn device` and `dsn flash` show how much of each app slot its firmware
  takes, worked out from the image's segment headers, beside the slot's
  size.
- `dsn monitor` shows a reader's log over USB until Ctrl-C, like
  `pio device monitor`: `--reset` restarts it first, and with the
  firmware's ELF each code address a line names (a crash's backtrace or
  registers) is followed by its function and source line, C++ and Rust
  names demangled. A dessen app's panic stands out; when the reader
  restarts, the monitor waits for it. `dsn flash --monitor` follows the log
  after writing.
- `dsn install` builds the app and copies it to `/plugins/<app>/` on the
  reader's card mounted on this computer: the reader's USB Drive (X4 Pro,
  X4C, EEGO A4, Paper Mono, Metalio) or the card in a card reader. The card
  is found by its `.crosspoint` folder (`--to PATH` names it); `--home`
  makes the app the Home screen; the card is ejected after (macOS).
- `dsn flash` writes a CrossPoint firmware onto a reader over USB (X3, X4,
  X4 Pro, EEGO A4, Sticky), with no PlatformIO, Python or esptool installed:
  dsn carries espflash's library. The firmware comes from the settings as
  for `dsn run` (`firmware.<board>`, `--firmware`, `--save`). It writes the
  firmware alone by default, into the slot the reader's own partition table
  names, with the boot data that starts it; `--full` writes the bootloader
  and partition table too. Before writing it checks the reader's chip, every
  image's chip, that secure boot and flash encryption are off, and that the
  layout keeps no recovery partition; it shows the plan and writes
  it, with no question (`--dry-run` writes nothing and needs no reader). The BOOX Picco is refused: its maker's boot area must not change.
  `eego_a4` and `sticky` are boards for `dsn flash` and the settings;
  `dsn run` says eink-qemu has no such machine.
- `dsn run` turns Wi-Fi on and saves eink-qemu's network on the card's copy,
  so an app's `wifi_connect` joins it with nothing to set up (the window,
  `--headless` and `--web`). `--no-wifi` runs without it; `run.wifi = false`
  in `dsn.toml` makes that the default and `--wifi` turns it on for one run.
- Each app can have its own settings: `dsn.toml` or `.dsn.toml` (either
  name, not both) in its root, read before `~/.config/dsn/config.toml` key
  by key, with paths relative to the app so the file can be committed. Each
  app then tests on its own firmware and card. In an app, `dsn config set`
  and `unset` write its file; `--global` writes the global one. `dsn config`
  shows each value with the file it comes from, and `dsn doctor` names both
  files.
- `dsn run --save` keeps `--firmware` as the board's firmware in the app's
  `dsn.toml` (`firmware.<board>`, the key `dsn config set` writes), so the
  next `dsn run --board` finds it. A board with no firmware set says so and
  names `--save`.
- Measuring the peaks says what it is doing: `dsn check` (once both builds
  are there), `dsn report --update-budget` and `dsn test --peaks` run every
  walk one step at a time, which takes more than a minute for the OPDS
  browser's 364 walk runs, and used to print nothing meanwhile. A terminal
  sees `measuring the peaks: 37/364 app/walk@size` counting up in place,
  cleared before the report; CI and pipes get one line saying how many runs
  are coming. The runner no longer prints `text_input initial: …` during
  dsn's walks (it was meant for a person typing at the desktop runner).
- An app whose `app.json` `requires` `psram` is held to what a PSRAM board
  gives an app (4 MB, CrossPoint's `MAX_APP_MEMORY` there), not to the
  61,440 B ceiling: by `dsn check` (the image, and `APP_MEM` up to 4 MB),
  `dsn report` and `--update-budget`. A board without PSRAM reports it
  `unsupported: the app requires psram`. Every other app keeps the ceiling.
  The PSRAM board is named for all of them, from CrossPoint's
  `platformio.ini`: X4 Pro, X4C, Sticky, Paper Mono, Metalio, EEGO A4 and
  Picco (every ESP32-S3); the X3 and X4 (ESP32-C3) have none. Where
  `APP_MEM` is set twice, `dsn check` reads the largest.
- The screen tests' board has PSRAM (the compiled-in runner's new
  `has_psram`), so an app that requires `psram` runs in `dsn test` and
  `dsn report --peaks`. Build dsn against a dessen whose runner knows
  `psram`.
- `dsn check` reads an app's scenario files together, as `dsn test --update`
  does: a golden is stale only when no scenario file of the app has its
  walk, and a walk that never runs at 480x800 needs no golden. An app with
  two files sharing one golden folder (the OPDS browser's) no longer hears
  that each file's goldens are gone, and that walks drawn at other sizes
  alone have none yet.
- `dsn new` makes an app on today's xpui 0.2: its buttons are `Button`
  (xpui's `PushButton` is renamed), its stack is `stack!(2288)`, 25 % over
  what its walks use where 2,816 B drew `dsn check`'s warning past 50 %, and
  its budget is what it uses now (asks 22,560 B, code 18,074 B, heap peak
  704 B, stack peak 1,828 B). `Button` is a name the app's own type cannot
  take. The template's goldens show xpui's grey selection fill, and the
  walk by keys shares add's picture (`walks.txt`), so a new app's first test
  fails on two new goldens, not three.
- `dsn test --update` keeps the goldens of every scenario file of an app:
  files beside each other that name one app share its golden folder, and an
  update from one of them no longer rewrites `walks.txt` from that file alone
  and removes the other files' pictures. `walks.txt` now lists the walks in
  the order of their files' names.
- The screen checks read a solid light-grey rounded fill (`DSN_LIGHT_GRAY`)
  as a selection highlight, xpui's focus look, not as a button: a focused
  solid button with the grey round it is one button (no more `button "Retry"
  is 2 things`), and a focused tag's grey capsule is no tap target (`taps`).
  Goldens whose `.elements` recorded the highlight as a button lose it (bless
  them). A dithered grey, a dark grey or a grey outline counts as before.
- `dsn test` builds its test image with `--cfg dessen_panic_message`, so a
  walk whose app panics shows dessen's whole message and where (`app
  panicked: index out of bounds: the len is 3 but the index is 7 at
  src/main.rs:28:16`), not only the size of a failed allocation. The release
  image is built as before, byte for byte.
- A walk whose app panicked says why, as its first problem: `app
  panicked: out of memory: 1024 bytes`, or with the app built with
  `--cfg dessen_panic_message`, the message and where
  (`index out of bounds: the len is 3 but the index is 7 at
  src/main.rs:28:16`). `dsn run` prints the same line when the firmware
  logs one. Build dsn against a dessen with `dsn_panic(text)` (call 6).
- Apps may build for RV32IMC: dessen's VM decodes the compressed
  instructions when built with `DVM_RVC=1`, and they make an app's code about
  a quarter smaller. dsn builds for the target the app's `.cargo/config.toml`
  names (`[build] target`), `riscv32im-unknown-none-elf` when it names none,
  the instruction set a device's VM runs (`DVM_RVC=0`, its default); the
  template is on riscv32im. `dsn check` takes `riscv32imc-unknown-none-elf`
  too (no longer an error), fails any other target, and warns of an image
  with compressed instructions, which a device's default VM refuses.
  `dsn report` and `dsn check` name the instruction set from the image
  header's compressed bit (`dessen API 1, RV32IMC`; `--json` adds
  `compressed`), and `--by` charges 2-byte instructions as 2 bytes. The
  compiled-in runtime is dessen's with `DVM_RVC=1`, so the screen tests run
  either: build dsn against a dessen with RV32C.
- `dsn check` takes xpui-dessen as an xpui app's route to the device: an app needs dessen or xpui-dessen, and one with both is warned (xpui-dessen's `system`, `heap!` and `stack!` replace a direct dessen dependency). Messages name `heap!` and `stack!` without a crate. The xpui template depends on xpui-dessen alone.
- Every board holds an app to 61,440 B, 64 KB less a 4 KB buffer: `dsn check`
  fails an image that asks for more, and an `APP_MEM` over 64 KB, and
  `dsn report` says so. There is no asking for more.
- `dsn report --by crate,file,type`: where the code comes from, from a side
  build with line tables (`build/attribution/`), each instruction charged to
  the innermost frame outside `core` and `alloc`; by crate, source folder,
  file and type (with copies and drop glue), and `.rodata` by kind (vtables,
  jump tables, strings, named data). `--json` adds `attribution`.
- `dsn test --peaks`: the heap, stack and instructions of every step of
  every walk, on the release image, each step on its own; the most per
  screen (named by its bar) and overall. `--json` too.
- A memory budget in Cargo.toml, `[package.metadata.dessen.budget]` (`asks`,
  `code`, `heap_peak`, `stack_peak`, `slack`): `dsn check` fails when one
  grows past it plus the slack, and when `dessen::heap!` or `dessen::stack!`
  leaves less than 10 % over the walks' peaks (more than 50 % is a warning).
  `dsn report --update-budget` writes it; `dsn check --budget` checks only
  the image and the budget, and the dessen-test action runs it. The template
  has one.
- `dsn report --against REPORT.json [--fail-on-growth N]`: what moved since a
  saved `--json` report, by section, crate, source folder and largest
  function.
- A walk's `@Label` also taps a reported `button` by its name when no drawn
  text reads it, so icon buttons (an xpui `BarButton`) are tapped by name.
- Texts are read through the clip they were drawn under: a golden's
  `.elements`, `@Label` taps, a walk's `expect`, the text checks and the
  intent checks see only the words that show, so a row scrolled out of a
  list is not "on screen". Goldens with partly hidden text record the
  shown part.

## v0.1.0

The first release of dsn, the Dessen CLI: one tool to make, check, build,
test and run dessen apps for CrossPoint and FreeInk readers. The dessen
runtime (the VM, the FreeInk binding, and FreeInk's renderer and fonts) is
compiled in, so nothing else needs installing.

- `dsn new`: an xpui app from the Tally template, named after its folder or
  the name given. It comes with its manifest, screen tests, a changelog, and
  CI and release workflows. dsn asks for its title, description, authors,
  website and identifier.
- `dsn check`: the app's Cargo.toml, compiler, link settings, source, screen
  tests and image, and its manifest. The manifest has the menu entry and the
  keys a store will list the app by: `id`, `version`, `website`, `authors`,
  `contributors` and `icon`.
- `dsn build`: the release image and the folder to copy into `/plugins/` on
  a reader's card.
- `dsn report`: what an app costs: bytes on the card, memory, the boards that
  can run it, and the largest code. `--peaks` gives heap and stack use for
  each screen, and `--json` gives the same as data.
- `dsn test`: screen tests on the built-in runtime.
  - Walks are written in `.scenarios` files, with `check` lines.
  - Goldens are at 480×800, and coverage is counted.
  - dessen's screen standards are checked at every size.
  - Results go to `build/screens.html`.
- `dsn run`: the app on a reader's CrossPoint firmware, in eink-qemu, with
  `--headless` steps. Without eink-qemu, or with `--web`, it uses eink-qemu's
  web page, served from this machine with the firmware and an SD card that dsn
  writes.
- `dsn changelog`: a release's changes and thanks, from git, for
  `CHANGELOG.md` and a release's notes.
- `dsn check-update` and `dsn self-update`: newer releases, checked against
  their `SHA256SUMS` before they replace dsn.
- `dsn doctor` and `dsn config`: what dsn found, and its settings.
- The `dessen-test` GitHub Action: an app repository's checks, build and
  screen tests in CI.
- Builds for macOS (Apple silicon and Intel) and Linux (x86_64 and arm64),
  and `install.sh` to install them with one `curl` line.
