#!/bin/sh
# dsn test end to end, on the dessen runtime built into dsn: coverage = full,
# and goldens that record the dessen version that drew them.
#
#   scripts/end-to-end.sh DESSEN_CHECKOUT
#
# The checkout needs build/drawtest.bin (`make` in it). drawtest reports a
# button "Go", a rule and a text. It draws past the edges on purpose, so the
# scenarios skip the live checks. Works in target/end-to-end/, with copies of
# the scenarios (goldens are written beside them); prints "end to end: PASS".
set -e
[ $# -eq 1 ] || { echo "usage: $0 DESSEN_CHECKOUT" >&2; exit 2; }
here=$(cd "$(dirname "$0")/.." && pwd)
D=$(cd "$1" && pwd)
cargo build --release --quiet --manifest-path "$here/Cargo.toml"
dsn="$here/target/release/dsn"
app="$D/build/drawtest.bin"
root="$here/target/end-to-end"
fail() { echo "end-to-end.sh: $1" >&2; exit 1; }
rm -rf "$root" && mkdir -p "$root" && cp "$here"/tests/end-to-end/*.scenarios "$root/"
cases="$root"
t() { "$dsn" test --app "$root" "$@"; }

# coverage = full: every reported thing named by a check passes; one that is
# not fails its screen, and says which.
t "$app" "$cases/coverage-full.scenarios" >/dev/null ||
  fail "coverage = full with every reported thing checked passes"
out=$(t "$app" "$cases/coverage-partial.scenarios") &&
  fail "coverage = full with a reported thing no check names fails"
echo "$out" | grep -q 'rule at 0,400 40x20 is reported and no check names it' ||
  fail "the unchecked thing is named: $out"

# Goldens record the version that drew them; a picture that differs from what
# another version drew is reported as that.
golden="$cases/golden/drawtest"
run() { t "$app" "$cases/version.scenarios"; }
now="dessen $("$dsn" --version | sed 's/.*(dessen \(.*\))/\1/')"
run >/dev/null && fail "a new golden must fail its first run"
[ "$(cat "$golden/version")" = "$now" ] || fail "a new golden is stamped '$now'"
run >/dev/null || fail "the second run passes"

echo 'dessen 0.0.9' > "$golden/version"
run >/dev/null || fail "another version drew the same picture: it still passes"
out=$(run)
echo "$out" | grep -q "note  drawtest: its goldens were drawn by dessen 0.0.9; this is $now" || fail "the old version is noted"
cp "$here/templates/xpui-app/tests/golden/tally/root.png" "$golden/draws.png"
out=$(run) && fail "a picture that differs fails"
echo "$out" | grep -q "the golden was drawn by dessen 0.0.9 and this is $now: a renderer change" ||
  fail "the difference is reported as a version change: $out"
echo "$out" | grep -q 'pixels of ink moved' && fail "not as moved pixels"

t --update "$app" "$cases/version.scenarios" >/dev/null
[ "$(cat "$golden/version")" = "$now" ] || fail "an update restamps"
run >/dev/null || fail "and then it passes"
echo "end to end: PASS"
