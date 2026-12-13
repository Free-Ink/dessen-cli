# Tally

A [dessen](https://github.com/Free-Ink/dessen) app for CrossPoint and FreeInk
readers, on [xpui](https://github.com/XPUI-Framework/xpui-framework), with
screen tests. Made with `dsn new`, from the
[Dessen CLI](https://github.com/Free-Ink/dessen-cli).

## What is here

| | |
|---|---|
| `src/main.rs` | The app's memory and the screen it opens on. |
| `src/screen.rs` | That screen: a number, Add One and Reset. Replace it with yours. |
| `app.json` | Its menu entry on the reader: title, description, and the boards it needs. Also its identifier, version and author, which a store will list it by. |
| `tests/tally.scenarios` | Its walks: one per screen and state, each with `check` lines that say what must be true there. |
| `tests/golden/tally/` | What each screen looks like at 480x800, the screen each walk ends on (`walks.txt`), and the dessen version that drew them. |
| `.github/workflows/test.yml` | CI: the Dessen CLI's `dessen-test` action checks, builds and tests the app. |
| `.github/workflows/release.yml` | A tag `v<version>`: tested, then released on GitHub with the card folder and the changelog. |
| `CHANGELOG.md` | What changed in each release, written by `dsn changelog --write`. |
| `rust-toolchain.toml`, `.cargo/config.toml` | The compiler, and how a dessen image is linked (RV32IMC, 64 KB; an app asks for 61,440 B at most). |

## Working on it

With [`dsn`](https://github.com/Free-Ink/dessen-cli) installed (its README
says how):

```sh
dsn check     # is everything in place: Cargo.toml, app.json, the tests
dsn test      # the screen tests, on the dessen runtime built into dsn
dsn build     # build/plugin/tally/: copy it into /plugins/ on the card
dsn report    # what the app costs: card, memory, boards, largest code
dsn test --peaks         # the heap and stack each step of each walk uses
dsn report --by crate    # where the code comes from
dsn run       # on a reader's firmware, in the eink-qemu emulator
```

A new screen writes its golden and fails on purpose: open the picture in
`tests/golden/tally/`, check that it shows what the walk names, and run
`dsn test` again. After a deliberate change, look at `build/screen-diffs/`,
then run `dsn test --update` and commit the goldens with the change.

Give every screen a walk, and every walk checks
(`check button "New" is style=prominent`, `check "Hyperion" below "Dune"`).
The format is the Dessen CLI's `docs/scenarios.md`. Writing a dessen app, the
screen standards and the API are in dessen's `docs/writing-apps.md`.

## Memory

An app may ask for 61,440 B at most, on every board (one whose `app.json`
`requires` `psram` gives up the boards without it, and may ask for what a
PSRAM board gives an app). `Cargo.toml`'s
`[package.metadata.dessen.budget]` is what Tally uses, and `dsn check` (and
CI) fails when one of its numbers grows past it plus its `slack`, or when
`xpui_dessen::heap!` or `xpui_dessen::stack!` in `src/main.rs` leaves less than 10 %
over what the walks use (more than 50 % is a warning). When growth is meant, `dsn report --update-budget`
writes the new numbers: commit them with the change. Before a change,
`dsn report --by crate --json > base.json`; after it,
`dsn report --against base.json` says what moved.

The app declares the standards `taps actions`. Its bar is xpui's
`NavigationScreen` bar; dessen's `bar` standard (8 px from the top, one line
plus 16 px tall) needs a bar of the app's own, as dessen-apps' `nook` draws.

## Releasing

1. Give `app.json` and `Cargo.toml` the new version.
2. Run `dsn changelog --title v1.2.0 --write` to add the release's changes to
   `CHANGELOG.md`, with thanks to the people who wrote them. Read it, then
   commit.
3. Push the tag: `git tag v1.2.0 && git push origin v1.2.0`.

The release workflow tests the app and checks that the tag is app.json's
version. It then publishes `tally-v1.2.0.zip` (the folder for `/plugins/`)
with that section of `CHANGELOG.md` as the release's notes.
