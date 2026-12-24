# Screen tests: scenarios, goldens and checks

`dsn test` runs an app's **walks**, lists of events that each bring the app
to one screen or state, and checks what they draw. The dessen runtime
compiled into dsn (dessen's interpreter, FreeInk binding and runner) runs the
app and draws with FreeInk's own framebuffer target and real fonts. The
target is `DisplayTarget`: real glyphs, dithered greys, icons.

Each walk runs at 480×800, 800×480 and 1448×1072, in a fresh session and a
fixed world: the clock stopped at 2025-11-24 16:00 UTC, the zone UTC, and the
random numbers seeded with 7. A tap on a label (`@New`) is found on the screen
the walk has reached when the tap comes. At every size:
- every frame keeps the [rules every screen keeps](#rules-every-screen-keeps-and-the-screen-standards);
- the screen it ends on meets the app's standards and its [checks](#checks-what-is-where).

At the golden sizes (`test.goldens`, else 480x800) every walk runs twice,
the second time on a fresh copy of its storage, and must draw the same
picture both times (standard 9).

## An app's folder

| Path | What |
|---|---|
| `build/<app>.bin` | The app's test build (or name an image before its scenario file) |
| `tests/<app>.scenarios` | Its walks and checks |
| `tests/golden/<app>/` | Its goldens, beside the scenario file: a `.png` and an `.elements` per screen, `walks.txt`, `version`; at another golden size the same with `@<size>` before the extension |
| `build/screens/<app>/` | Written: the pictures of the sizes without goldens |
| `build/screen-diffs/<app>/` | Written: a diff image for each screen that changed |

## Goldens

**Goldens are at 480×800**, the size most boards have, unless the app's
settings name more sizes (below). At a golden size the screen a walk ends on
is compared with its golden in `golden/<app>/`, beside the scenario file:

| Golden | Compared how | Fails when |
| --- | --- | --- |
| `<screen>.png`, the picture | Ink matched to ink within **1 px** | Any ink moved further, appeared or disappeared. A diff image goes to `build/screen-diffs/<app>/<walk>.png`: red is what broke, black is unchanged, blue is only in the golden, grey is only now. |
| `<screen>.elements`, where each text's words and each button are | Every **text** and **button** found again by its label | One moved or resized by more than 1 px, is missing, or is new. The report names each one: `text 'How to Play' moved +0,+2`. |
| `walks.txt`, per walk: the screen it ends on and how it ends | Exactly | The walk ends differently: it waits where it used to leave, exits with another code, or launches something else (`[launch reader /books/dune.epub]`). |

A screen is stored once however many walks end on it, named after the first
of them. Root, Back from a pushed screen and a page turned back all end on
`root`. So do walks that leave the app from it (Back, opening a book). The app
draws nothing new as it leaves, so what they test is the ending in
`walks.txt`, and their picture is the screen they left from. A change to one
screen changes one pair of files.

The other sizes commit nothing: their pictures are left in
`build/screens/<app>/<walk>@<size>.png` for a look. Look at them when a change
could reach landscape or a large panel differently.

### Goldens at more sizes

An app whose screens must hold at another size too (the EEGO A4's 552×768)
names its golden sizes in its `dsn.toml` ([dsn.md](dsn.md#settings)):

```toml
[test]
goldens = ["480x800", "552x768"]
```

Unset, it is `["480x800"]`. A walk is compared at each golden size it runs at
(its `sizes=`, or the file's `sizes =`): give the walks the size too. The
480×800 goldens keep their names; those of any other size sit beside them in
the same folder, with the size before the extension: `<screen>@552x768.png`,
`<screen>@552x768.elements`, `walks@552x768.txt` and `version@552x768`. Each
size is a set of goldens of its own, kept by every rule here: its screens
stored once, a new one failing its first run, `--update` rewriting what
differs and dropping its goldens no walk ends on (another size's are left
alone), its own `version`, and its diff images as
`build/screen-diffs/<app>/<walk>@<size>.png`. A golden size leaves no picture
in `build/screens/`.

How a screen is drawn is not a test: a new framework is expected to draw the
same screen with different calls. The tolerance is `SCREEN_TOLERANCE` (1 by
default; 0 makes it exact).

A new walk that ends on a new screen writes its golden on the first run and
**fails**, so nobody commits a picture they never looked at. Open the PNG,
then run again. One that ends on a screen already recorded is added to
`walks.txt` and passes.

When a screen fails:
- **It moved and you meant it:** look at the diff image and the element list,
  then run with `--update` for that app only (`--only <app>`). Commit the
  goldens with the change. An update rewrites only the screens that changed,
  and drops the screens no walk ends on any more.
- **It moved and you did not mean it:** that is the regression this is for.
  The element list says what moved and by how much.

Never edit a golden by hand, never update without opening the pictures, and
never raise `SCREEN_TOLERANCE` to make a failure go away.

### Which dessen drew a golden

Each app's golden folder holds `version`, the dessen that drew it (`dessen
0.2.0`; `dsn --version` names the dessen it carries), and `version@<size>`
for each other golden size. A new screen and `--update` write it; a
plain run leaves it alone.

When a picture differs from a golden another version drew, the failure says
so: "the golden was drawn by dessen 0.1.0 and this is dessen 0.2.0: a
renderer change, not a broken screen?". A run notes the old version even when
every picture still matches. A dessen whose pictures change (a FreeInk SDK
bump, a renderer fix) gets a new version, so an app sees why its goldens
moved.

## Scenario files

```
# a comment, on its own line or after two spaces
app = nook_xpui                     the image: build/<app>.bin
manifest = apps/nook_xpui.json      optional: the manifest whose "requires" the board must meet
board = touch                       the default board for every walk (both)
sizes = 480x800 800x480 1448x1072   the default sizes
standards = bar taps actions        the standards checked
coverage = full                     every reported thing must be named by a check (or: report)

walk plant sizes=480x800 expect="1 of 7 plants" : t173,291
walk help pushed expect="How to Play" : @?
check "How to Play" below "Rules"
```

| Event | Meaning |
| --- | --- |
| `c` `b` `p` `n` | Confirm, Back, Prev (Up), Next (Down) |
| `^` `v` `<` `>` | Swipe up, down, left, right |
| `t240,400` / `t50%,40%` | A tap, in pixels or as a share of the screen |
| `T240,400` | A long press |
| `@Label` / `@"Two Words"` | A tap on the shown words of the text that reads that, on the screen as it is then (words a clip hides can't be tapped); else on the middle of a reported `button` by that name (an icon button, which draws no words) |
| `@@Label` | A long press on it |
| `@back` | A tap on the back arrow: three 3 px strokes in the bar, or else the leading square of a reported `button` with `role=back` (an xpui bar's arrow and title) |
| `type:secret` | An answer to a text prompt |

| Walk option | Meaning |
| --- | --- |
| `expect="text"` | Text the final screen must show. A walk that missed its target fails as "did not reach its screen", not as a changed picture. Give it to every walk with a pixel tap. |
| `board=touch\|buttons\|both` | The board's input. Every board has PSRAM, so an app whose manifest `requires` `psram` runs. |
| `fs=<folder>` | The storage root: a copy of this folder, named relative to the scenario file (`fs=fixtures/full-shelf`), made fresh for each run, so the app never writes to your tests. Several folders, `fs=a,b`, are copied one over the other. `fs=empty` is an empty storage root; without `fs=` the app has no storage. |
| `net=<folder>` | The network fixtures, a folder named the same way (dessen's `DESSEN_NET_ROOT`): a request for `https://example.test/api/x`, `dsn_net_request`'s or `dsn_fetch_to_sd`'s (whose request is a head, `GET <url>` and its `Name: value` header lines), reads `<folder>/example.test/api/x`, and optional files beside it answer as a server would: `x.status` its HTTP status (else 200). A download (`dsn_fetch_to_sd`) also reads `x.require`, the request headers it needs (`Name: value` lines, by name and exact value), else it answers 401, and `x.stall`, a server gone silent: the download waits until it is cancelled, so a walk that ends there shows the app's own popup, and `b` stops it as Back does on a device (`DSN_ERR_CANCELLED`, no file kept). A download saves a 2xx only; a 401 or 403 is `DSN_ERR_DENIED`. The characters a Windows file name cannot hold (`\ : * ? " < > \|` and control characters) are `%XX` in the file's name, so fixtures check out anywhere: `https://example.test/list?page=2` reads `example.test/list%3Fpage=2`. |
| `covers` | Every book has a cover: `dsn_book_cover` answers with a stand-in picture (3:4, of the height asked for). Without it no book has one. The peaks count what the covers take. |
| `sizes=480x800,...` | Run at these sizes only. |
| `pushed` | The screen is pushed, so it needs a back arrow. |
| `skip=fit,bar` | Checks not run on this walk; say why in a comment. |

Prefer `@Label` taps to coordinates: they find their target wherever it is
drawn, so the walk reaches the same screen after the layout changes. Where
nothing labelled is there (a sudoku cell, a die's result), use pixels, one
walk per size, with `expect=`.

### Test data

An app's test data lives in its own tests, as folders a walk points at; dsn
and dessen know no app's data. The storage folder also holds what the
firmware would hand the app on a device, read by dessen's desktop services by
one rule, the same for every app: files under `.dessen/` in the storage root.
`.dessen/shelf.tsv` is the shelf (`dsn_recents`, `dsn_recent_shelf`,
`dsn_book_progress`), a book a line:

```
/books/dune.epub	Dune	Frank Herbert	37
/books/neuromancer.epub	Neuromancer	William Gibson	-1
```

Path, title, author and progress, separated by tabs: a path of 1 to 511 bytes
from `/`, a title and an author of up to 255 bytes, a progress of 0 to 100
for a book opened (the recent books, first, in the file's order) or -1 for
one only added. A blank line is an entry the firmware could not read; an
empty file, an empty shelf. A line that breaks these rules fails the walk,
naming the file and line. Without the file (or without `fs=`) the runner's
own shelf stays: Dune and Hyperion opened, Neuromancer added. dessen's
`docs/writing-apps.md` ("Test data") is the reference.

```
walk empty fs=fixtures/empty-shelf expect="No Recent Books" :
walk sign-in fs=fixtures/account net=fixtures/server : c type:secret
walk no-books fs=fixtures/log,fixtures/empty-shelf :
```

## The command line

```
dsn test [--update] [--walk WALK] [--sizes WxH,...] [--show] [--open]
dsn test [--update] [--walk APP[/WALK]] [--sizes WxH,...] [--show] [APP.bin] SCENARIO_FILE...
dsn test --standards | --coverage [...]
```

- Without files, `dsn test` builds the app in the folder and runs every
  `tests/*.scenarios` on its test build.
- With files, each `APP.bin` runs the scenario files after it, instead of
  `build/<app>.bin`; `--app DIR` says where `build/` and the manifests are
  (default: the current folder). Goldens are always beside the scenario file.
  The golden sizes (`test.goldens`) come from the settings of the app in or
  above that folder, else from the folder's own `dsn.toml`.
- `--show` prints each walk's last screen: its draw calls and reports.
- `UPDATE_GOLDENS=1` is `--update`; `SCREEN_TOLERANCE` sets the tolerance.

It exits 0 when every walk passes, 1 when one fails, and 2 on a scenario file
or image it cannot read.

## Rules every screen keeps, and the screen standards

Every frame of every walk must:

- **`screen`:** draw nothing off the screen;
- **`fit`:** give every text a box at least its font's line tall. Shorter
  draws nothing on a device: the "blank UI" bug, measured here with the real
  fonts;
- **`text`:** keep every text's words inside the screen's width, and no two
  texts' words on top of each other, unless a fill drawn between them hides
  where the first meets the second (a dialog or a popup over the screen it
  opened from, even one cutting through a line of it).

An app's `standards = ...` line lists the screen standards it meets (dessen's
`docs/writing-apps.md`), checked on the screen each walk ends on. These are
exact: the bar starts at 8 px, not 9.

| Name | Checks |
| --- | --- |
| `bar` | The bar starts 8 px from the top and is a body line + 16 px tall; a `pushed` screen has a back arrow (three 3 px strokes) and a rule under the bar |
| `taps` | Buttons (capsules) are at least the bar's height and 8 px apart, and none is within 2 px of a rule |
| `actions` | At most three actions in the bar, at most one solid (primary) button |

`--standards` lists what each app still breaks, and compares nothing. When an
app passes one, add it to its `standards =` line, and from then on it cannot
regress.

The checks see draw calls, so they rely on how things are drawn: a capsule is
a rect rounded by half its height, a rule is a 1 px line or fill. A badge
drawn as a capsule counts as a button. A solid light-grey rounded fill is a
selection highlight (xpui's focus look), not a button: the control's own
outline, text or solid fill says what it is, so a focused button is one
button, with the highlight behind it or around it.

## Checks: what, is, where

Goldens record where things are; a **check** says what should be true, in
words, and survives a layout change that keeps it true. Write them under a
walk, one a line; each runs on the screen the walk ends on, at every size:

```
walk root expect="0 of 7 plants" :
check "Shelf 1" left of "0 of 7 plants"
check button "New" is style=bordered
check toggle "Wi-Fi" is state=on
check not "Import" is shown
```

A check has three parts:

- **What:** a quoted label (`"Dune"`), a kind and a label
  (`button "New"`), or a kind alone when there is one (`grid`). Where several
  match, `#1`, `#2`... counts them in reading order (`text "0" #2`). Without a
  kind, a reported thing is found first, then a button, then a text, so
  `"New"` is the button, not the words on it.
- **Is:** `is shown`, `is missing`, or `is key=value` (several, and
  `key="two words"`).
- **Where:** a relation to another thing (below).

`not` in front turns a check around. A failing check says what it found, in
the check's words: `"Hyperion" is not below "Dune": 214 < 254`.

Texts and buttons come from the draw calls, so every app can be checked
without changing it. A text has `font` (`small`, `body`, `title`) and `bold`
(`yes`, `no`). A button (a capsule with a label) has `style` (`prominent`,
`bordered`).

Everything else is what the app reports with `dsn_describe`: its kind, label
and properties. It is a desktop call: dsn's runtime has it, and a device's
firmware leaves it out (the call answers -1 there). In an xpui app's test build (its `inspect` feature) every xpui
component reports itself. What an app draws itself, it reports with
`xpui::describe!`, which a shipped build compiles to nothing.

A report of a text or a button that the draw calls show too is one thing. It
has both one's properties and is placed where it was drawn. `--show` prints
a walk's reports with its draw calls (`describe ...` lines).

| Relation | Holds when |
| --- | --- |
| `below` / `above` | its top is at or under the other's bottom / its bottom at or over the other's top (touching counts) |
| `left of` / `right of` | the same, sideways |
| `inside` | its box is within the other's (edges may touch) |
| `in one row with` / `in one column with` | each one's middle lies within the other's height / width |
| `aligned left with` / `aligned right with` / `aligned top with` / `aligned bottom with` | those edges within 1 px |
| `centered with` | the horizontal middles within 1 px |
| `at least as tall as` / `at least as wide as` | its height / width at or over the other's: a key against the bar |

Keep a check to what is true at every size the walk runs at, or give the walk
`sizes=`.

**Coverage.** `--coverage` lists, per screen, the things the app reports that
no check names, and a total per app, at each golden size (or a walk's first
size, when it runs at none). An
app that reports everything it draws can declare `coverage = full`. From then
on, a reported thing that no check names fails its screen, at every size:
`button 'New' at 317,8 87x50 is reported and no check names it`. Texts do not
count, reported or not: their words are pinned by the goldens and `expect=`.

**Adding a relation:** add one entry to `RELATIONS` in
`src/testing/intent/relations.rs`: its words, when it holds, and what to say
when it does not. Add a row to the table above. Add cases to
`src/testing/intent/tests.rs` where it holds and where it does not, including
its edge. Break the predicate on purpose and a test must fail.

## In CI: the dessen-test action

An app in a repository of its own tests its screens with
`actions/dessen-test` and nothing else in its workflow.

```yaml
steps:
  - uses: actions/checkout@v4
  - uses: Free-Ink/dessen-cli/actions/dessen-test@main
```

The action does three things:
- **Installs dsn:** builds it from this repository, with the dessen runtime
  compiled in from dessen (its `dessen` input: a branch or tag, `master` by
  default) and the FreeInk SDK commit that dessen pins.
- **Checks, builds and tests the app:** `dsn check`, then `dsn build --test`:
  the app's release build (held to the memory it asks for, 64 KB by default)
  and its test build (the `inspect` feature, 1 MB allowed on the desktop,
  and dessen's whole panic message),
  with the app's own `rust-toolchain.toml`. Then `dsn test` runs every walk
  in `tests/*.scenarios`.
- **Holds it to its memory:** `dsn check --budget` fails when the release
  build asks for more than 61,440 B, the ceiling of every board (for an app
  that `requires` `psram`, what a PSRAM board gives an app), when a
  number in the app's [budget](dsn.md#the-budget) grows past it plus its
  slack, or when `heap!` or `stack!` leaves less than 10 %
  over the walks' peaks.
- **Reports:** `dsn report` goes into the job's summary.

Its inputs are `dessen`, `app` (the app's folder, `.` by default) and
`locked` (build what `Cargo.lock` names). To try the action out locally,
`DESSEN_DIR` points `install.sh` at a dessen checkout, and `DSN_BIN` at a
build of dsn. When a screen
fails, the diff images are uploaded as the `screen-diffs` artifact.

`dsn new` makes such a repository (from `templates/xpui-app/`): a small
XPUI app with walks, checks, `coverage = full`, and a CI workflow: this
action, and a job of fmt, clippy and the unit tests.
On a desktop, `dsn test` runs the same walks; [`dsn.md`](dsn.md) has every
command.

The results do not depend on the machine. The clock, the time zone and the
random numbers are fixed, and the pictures come from FreeInk's own renderer,
not the OS's fonts. Goldens made on macOS pass on Linux.

## What this cannot catch

- **The device's renderer and fonts.** dsn draws with FreeInk's desktop
  target and bundled fonts, not the firmware's: greys, thick lines, some
  corners and above all the fonts differ on a device. dessen's
  `docs/renderer-differences.md` lists each difference. A screen test proves
  layout measured from the screen and line heights, and the app's logic; the
  simulator or a device shows the pixels.
- **The panel.** The picture is the framebuffer, before the e-paper refresh.
- **Unreached screens.** A screen no walk reaches is not tested.
