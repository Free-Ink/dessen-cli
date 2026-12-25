# Tally

A number, a button that adds one to it and one that starts again: the
smallest app with a model, views, screen tests and unit tests, made with
`dsn new` as a starting point. Replace it with yours, one piece at a time.

<p>
  <img src="tests/golden/tally/three-by-keys.png" width="240" alt="Tally at 480x800: three taps, Add One selected">
  <img src="tests/golden/tally/root@552x768.png" width="240" alt="Tally on the EEGO A4: no taps yet, Reset selected">
  <img src="tests/golden/tally/x3-add@528x792.png" width="240" alt="Tally on the Xteink X3: one tap, Add One selected">
</p>

It is a [dessen](https://github.com/Free-Ink/dessen) app: a RISC-V program the
reader's firmware runs in a sandbox, from the SD card. It is written in Rust on
[XPUI](https://github.com/XPUI-Framework/xpui-framework), a UI Framework for
e-paper, and built, tested and run with `dsn`, the
[Dessen CLI](https://github.com/Free-Ink/dessen-cli). Its manifest,
[`app.json`](app.json), holds its title, description, identifier, version and
icon. The pictures above are its screen tests' goldens: `dsn test` draws them.
Every key of `app.json`, `dsn.toml` and the budget in `Cargo.toml` is in the
Dessen CLI's
[configuration reference](https://github.com/Free-Ink/dessen-cli/blob/main/docs/configuration.md).

## In numbers

| | |
|---|---|
| Memory asked for | about 31,500 B of the 61,440 B every board gives, one without PSRAM too |
| Image | about 27,700 B, of which the app's own code is about 400 B and XPUI's about 20,300 B |
| Heap | peaks at 800 B of 1,024 |
| Stack | peaks at 1,780 B of 2,560 |
| Source | 181 lines of Rust |
| Tests | a walk for every screen and state, by keys and by taps, each with its checks; 3 unit tests |

`dsn report` has the exact bytes, `dsn report --peaks` the heap and stack.

## Using it

| | |
|---|---|
| **Up / Down** | Selects Reset or Add One. |
| **Confirm** | Presses the selected button. |
| **Back** | Leaves the app. |
| **Tap a button** | Selects it, then presses it. |

It starts at 0, with Reset selected on a reader with keys and nothing selected
on one with a touchscreen only. The bar says how many taps so far: "No taps
yet", "1 tap", "12 taps". It works with keys alone (the Xteink X3 and X4) and
with touch alone; `requires` in `app.json` names what a board must have when
an app cannot do without it.

## How it works

```
src/main.rs              heap!, stack!, and the start
src/model/count.rs       the count and its words, worked out when it changes
src/screen.rs            the screen: the bar, the counter; what a button asks for
src/views/counter.rs     the number over Reset and Add One
tests/tally.scenarios    the screen tests: a walk for every screen, by taps and keys
tests/golden/tally/      what each walk's screen looks like, at the golden sizes
tests/unit/              the unit tests: the model, built on the computer
```

- **Model and views apart.** `Count` holds the number and its words; it knows
  nothing of the screen. `Counter` takes the words ready and only lays them
  out. The screen puts them in XPUI's `NavigationScreen` and turns a
  button's message into a change of the count.
- **Composed, not placed.** The screen is stacks of XPUI components: no
  positions, so it holds at every size, in portrait and landscape.
- **Keys and taps.** XPUI moves the selection with Up and Down, shows it as a
  grey fill, and presses the selected button on Confirm; a tap selects a
  button, then presses it.
- **Unit tests on the computer.** `tests/unit` is a small crate of the app's
  workspace that builds `src/model` with `#[path]` for the computer
  (`target = "host-tuple"` in its `.cargo/config.toml`), so its tests run with
  plain `cargo test`. Keep the model free of screen calls and it stays
  testable this way.

## Build, run, test

With [`dsn`](https://github.com/Free-Ink/dessen-cli) installed (its README
says how), from this folder:

```sh
dsn build                     # build/tally.bin and the card folder, build/plugin/tally/
dsn test                      # the screen tests
dsn check                     # manifest, icon, settings, goldens, memory budget
dsn report --peaks            # bytes, memory, the largest functions; the peaks
dsn run --board x4            # on CrossPoint's firmware, in the eink-qemu emulator
cd tests/unit && cargo test   # the unit tests
```

- **The first `dsn test`** writes the goldens and fails on purpose: open each
  picture in `tests/golden/tally/`, check that it shows what its walk says,
  then run `dsn test` again and commit them. After a deliberate change, look
  at `build/screen-diffs/`, then run `dsn test --update`.
- **Screen tests** ([`tests/tally.scenarios`](tests/tally.scenarios)) start
  the app, add one and three with the keys and with taps, reset both ways,
  and leave with Back. Their checks place the bar, the number and the
  buttons, and say which button is selected. They run at 480x800, 800x480,
  552x768 and 1448x1072 on a board with keys and touch, and with touch
  alone; the X3's walks run at its 528x792, keys alone. The goldens are kept
  at the screens of the devices the app is tested on (`dsn.toml`): 480x800
  (most of them, the Xteink X4 and X4 Pro among them), the EEGO Reader A4's
  552x768 and the Xteink X3's 528x792. `dsn new` asks which devices, and
  leaves out the walks on a board the manifest's `requires` rules out or
  none of them has. The format is the Dessen CLI's `docs/scenarios.md`;
  the screen standards are in dessen's `docs/writing-apps.md`.
- **Unit tests** ([`tests/unit`](tests/unit)) cover the start, each tap and
  its words, and Reset.
- **Lints:** `cargo fmt --check`; `cargo clippy --release -- -D warnings`
  and the same with `--features inspect` (the test build); in `tests/unit`,
  `cargo clippy --all-targets -- -D warnings`.
- **On a reader:** copy `build/plugin/tally/` into `/plugins/` on the card;
  it opens from the firmware's Plugins menu. `dsn run` needs a CrossPoint
  build with dessen apps (`dsn doctor` says what is missing).
- **Memory:** an app asks for 61,440 B at most on every board (one whose
  `app.json` `requires` `psram` may ask for what a PSRAM board gives).
  `Cargo.toml`'s `[package.metadata.dessen.budget]` is what the app uses;
  `dsn check` (and CI) fails when a number grows past it plus its `slack`, or
  when `heap!` or `stack!` in `src/main.rs` leaves less than 10 % over the
  walks' peaks (more than 50 % is a warning). When growth is meant,
  `dsn report --update-budget` writes the new numbers: commit them with the
  change. `dsn report --by crate` says where the code comes from.
- **CI:** `.github/workflows/test.yml` runs the Dessen CLI's `dessen-test`
  action on every push and pull request: `dsn check`, the builds, every walk,
  and `dsn check --budget`.

## Releasing

1. Before the first release, check `app.json`'s `id`: a store knows the app
   by it, and it never changes after. `dsn new` writes `com.example.<name>`
   when it has no website or email address to make one from; give it a
   domain you own (`org.example.word-game`).
2. Give `app.json` and `Cargo.toml` the new version.
3. Run `dsn changelog --title v1.2.0 --write` to add the release's changes to
   `CHANGELOG.md`, with thanks to the people who wrote them. Read it, then
   commit.
4. Push the tag: `git tag v1.2.0 && git push origin v1.2.0`.

The release workflow (`.github/workflows/release.yml`) tests the app and
checks that the tag is app.json's version. It then publishes
`tally-v1.2.0.zip` (the folder for `/plugins/`) with that section of
`CHANGELOG.md` as the release's notes.
