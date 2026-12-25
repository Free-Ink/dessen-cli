#!/bin/sh
# dsn end to end: the template app (Tally) and an app `dsn new` makes, built,
# reported on and tested on the dessen runtime built into dsn; with FIRMWARE
# set, run on it in eink-qemu too.
#
#   scripts/dsn-end-to-end.sh DESSEN_CHECKOUT XPUI_FOLDER
#
# DESSEN_CHECKOUT's sdk/rust is the dessen crate the apps build with. XPUI_FOLDER holds
# checkouts of xpui, xpui-chrome and xpui-backends with the `inspect` feature
# (until it is on their main branches). FIRMWARE, when set, is an X3
# CrossPoint build with dessen apps (a .pio/build/default folder).
#
# Works in a temporary folder outside this workspace (cargo would take the
# apps for its members), with settings of its own (DSN_CONFIG), and removes it
# when it passes; prints "dsn end to end: PASS".
set -e
[ $# -eq 2 ] || { echo "usage: $0 DESSEN_CHECKOUT XPUI_FOLDER" >&2; exit 2; }
here=$(cd "$(dirname "$0")/.." && pwd)
dessen=$(cd "$1" && pwd)
xpui=$(cd "$2" && pwd)
cargo build --release --quiet --manifest-path "$here/Cargo.toml"
dsn="$here/target/release/dsn"
root=$(mktemp -d "${TMPDIR:-/tmp}/dsn-end-to-end.XXXXXX")
fail() { echo "dsn-end-to-end.sh: $1 (in $root)" >&2; exit 1; }
export DSN_CONFIG="$root/config.toml"

patch() { # patch APP_FOLDER: local checkouts instead of the git dependencies
  cat > "$1/.cargo/local.toml" <<EOF
[patch."https://github.com/Free-Ink/dessen"]
dessen = { path = "$dessen/sdk/rust" }
[patch."https://github.com/XPUI-Framework/xpui-framework"]
xpui = { path = "$xpui/xpui" }
[patch."https://github.com/XPUI-Framework/xpui-chrome"]
xpui-chrome = { path = "$xpui/xpui-chrome" }
[patch."https://github.com/XPUI-Framework/xpui-backends"]
xpui-dessen = { path = "$xpui/xpui-backends/dessen" }
EOF
}

# The template: it checks clean, builds a card folder, reports, and passes
# its walks; a broken golden fails them.
cp -R "$here/templates/xpui-app" "$root/tally"
mv "$root/tally/Cargo.toml.template" "$root/tally/Cargo.toml"
mv "$root/tally/tests/unit/Cargo.toml.template" "$root/tally/tests/unit/Cargo.toml"
patch "$root/tally"
cd "$root/tally"
out=$("$dsn" check) || fail "the template checks clean: $out"
echo "$out" | grep -q '0 problems, 0 warnings' || fail "the template has no warnings: $out"
"$dsn" build >/dev/null 2>&1 || fail "the template builds"
[ -f build/plugin/tally/app.bin ] && [ -f build/plugin/tally/manifest.json ] ||
  fail "the card folder has app.bin and manifest.json"
# manifest.json is app.json without "$schema", which only an editor reads.
grep -q '"\$schema"' app.json || fail "the template's manifest names its schema"
grep -v '"\$schema"' app.json | cmp -s - build/plugin/tally/manifest.json ||
  fail "manifest.json is app.json without \$schema"
# The icon the manifest names: checked, and put in the card folder beside it.
echo "$out" | grep -q 'icon tally.png' || fail "dsn check looks at the icon: $out"
cmp -s tally.png build/plugin/tally/tally.png || fail "the card folder has the icon"
out=$("$dsn" report --no-build --peaks) || fail "the report runs: $out"
echo "$out" | grep -q 'ok   X3, X4' || fail "the report says the X3 can run it: $out"
echo "$out" | grep -q '480x800    heap' || fail "the report has the peaks: $out"
"$dsn" report --no-build --json | grep -q '"memory":' || fail "the report is JSON"
out=$("$dsn" test 2>&1) || fail "the template's walks pass: $out"
echo "$out" | grep -q '40 walks, 0 failed' || fail "every walk ran: $out"
[ -f build/screens.html ] || fail "the test writes build/screens.html"
cp tests/golden/tally/add-by-keys.png tests/golden/tally/root.png
"$dsn" test --no-build >/dev/null 2>&1 && fail "a broken golden fails the test"
grep -q 'class="changed"><h3>root: changed' build/screens.html ||
  fail "the page marks the changed walk"
cp "$here/templates/xpui-app/tests/golden/tally/root.png" tests/golden/tally/root.png

# A new app: made, its first test writes its goldens and fails on them alone
# (the walks that end on a screen another walk drew pass), the second passes.
cd "$root"
"$dsn" new word-game --description "Find words in a grid" --requires touch \
  --author "Ana Lima" --website https://example.org --yes >/dev/null ||
  fail "dsn new makes an app"
"$dsn" new word-game --description "Again" --yes >/dev/null 2>&1 &&
  fail "dsn new refuses a folder that is not empty"
patch "$root/word-game"
cd "$root/word-game"
grep -q '"requires": \[' app.json || fail "the manifest has requires"
grep -q '"id": "org.example.word-game"' app.json || fail "the website suggests the identifier"
grep -q '"version": "0.1.0"' app.json || fail "the manifest has the package's version"
grep -q '"icon": "word-game.png"' app.json && [ -f word-game.png ] || fail "the manifest names the icon beside it"
grep -q '"Ana Lima"' app.json || fail "the manifest credits the author"
grep -q '<' app.json && fail "dsn new --yes adds no email address it was not given"
"$dsn" check >/dev/null || fail "a new app checks clean"
grep -q 'Some("Word Game")' src/screen.rs || fail "the app's title is the one asked for"
out=$("$dsn" test 2>&1) && fail "a new app's first test fails: its goldens are new"
echo "$out" | grep -q '36 walks, 8 failed' || fail "only the walks with new goldens fail: $out"
echo "$out" | grep -q 'leave@480x800: recorded: it ends on root' ||
  fail "a walk that ends on root's screen shares it: $out"
[ -f tests/golden/word-game/root.png ] || fail "the first test writes the goldens"
out=$("$dsn" test --no-build 2>&1) || fail "the second test passes: $out"
# Its first release: the changelog names it and thanks its author (by name:
# the app has no GitHub remote).
git init --quiet && git add -A &&
  git -c user.name="Ana Lima" -c user.email=ana@example.org -c commit.gpgsign=false \
    commit --quiet -m "Start the word game" && git tag v0.1.0 || fail "git takes the app"
"$dsn" changelog --write >/dev/null || fail "dsn changelog writes CHANGELOG.md"
grep -q '^## v0.1.0 (' CHANGELOG.md &&
  grep -q '^- Start the word game (Thanks Ana Lima)$' CHANGELOG.md || fail "the changelog has the release: $(cat CHANGELOG.md)"

# In an empty folder, `dsn new` takes the folder's name.
mkdir "$root/Bird Watch" && cd "$root/Bird Watch"
"$dsn" new --yes >/dev/null || fail "dsn new in an empty folder makes an app there"
grep -q '^name = "bird-watch"' Cargo.toml || fail "the folder names the app"
grep -q '"title": "Bird Watch"' app.json || fail "the title comes from the name"
grep -q '"id": "com.example.bird-watch"' app.json || fail "with no website or email, a stand-in identifier"
[ -f tests/bird-watch.scenarios ] || fail "its walks are named after it"
"$dsn" new --yes >/dev/null 2>&1 && fail "dsn new refuses a folder with an app in it"

# On a reader's firmware: the app opens at boot and takes a key.
if [ -n "$FIRMWARE" ]; then
  cd "$root/tally"
  "$dsn" config set firmware.x3 "$FIRMWARE" >/dev/null
  "$dsn" run --headless --turbo ready press:down wait-screen press:confirm wait-screen shot:added \
    >/dev/null 2>&1 || fail "dsn run runs the app on the firmware"
  grep -q '"screen":"DessenApp"' build/emulator/*/run.jsonl || fail "the app opens at boot"
  [ -f build/emulator/*/shots/added.png ] || fail "the run keeps its shots"
  # Built without cargo, as make sd leaves it: run as it is, from its app.bin,
  # with the run's files in dsn's cache and none beside the app.
  mkdir -p "$root/sd/plugins" && cp -R build/plugin/tally "$root/sd/plugins/"
  cd "$root"
  DSN_CACHE="$root/cache" "$dsn" run --app sd/plugins/tally/app.bin --headless --turbo \
    ready shot:app >/dev/null 2>&1 || fail "dsn run runs an app already built"
  grep -q '"screen":"DessenApp"' cache/emulator/*/run.jsonl || fail "the built app opens at boot"
  [ "$(ls -A sd/plugins)" = tally ] && [ "$(ls -A sd/plugins/tally)" = "$(ls -A tally/build/plugin/tally)" ] ||
    fail "nothing is written beside the built app"
fi
rm -rf "$root"
echo "dsn end to end: PASS"
