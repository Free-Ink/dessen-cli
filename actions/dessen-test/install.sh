#!/usr/bin/env bash
# Puts dsn on PATH, built from this repository, the one the action comes from,
# with the dessen runtime compiled in. Its sources: this repository's vendor/
# folders when they are checked out, else a clone of dessen at DESSEN_REF
# (master) and of the FreeInk SDK at the commit dessen pins
# (abi/.freeink-sync). DSN_BIN, when set, is a build of dsn to use instead.
set -euo pipefail
dir="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/dessen-cli"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mkdir -p "$dir"
if [ -n "${DSN_BIN:-}" ]; then
  cp "$DSN_BIN" "$dir/dsn"
else
  if [ ! -f "$here/vendor/dessen/vm/dessen_vm.c" ] && [ -z "${DESSEN_DIR:-}" ]; then
    rm -rf "$dir/src" && mkdir -p "$dir/src"
    git clone --quiet --depth 1 --branch "${DESSEN_REF:-master}" \
      https://github.com/Free-Ink/dessen "$dir/src/dessen"
    pin=$(tr -d '[:space:]' < "$dir/src/dessen/abi/.freeink-sync")
    git init --quiet "$dir/src/freeink-sdk"
    git -C "$dir/src/freeink-sdk" fetch --quiet --depth 1 \
      https://github.com/Free-Ink/freeink-sdk "$pin"
    git -C "$dir/src/freeink-sdk" checkout --quiet FETCH_HEAD
    export DESSEN_DIR="$dir/src/dessen" FREEINK_SDK_DIR="$dir/src/freeink-sdk"
  fi
  cargo install --locked --quiet --path "$here" --root "$dir/cargo"
  cp "$dir/cargo/bin/dsn" "$dir/dsn"
fi
"$dir/dsn" --version
if [ -n "${GITHUB_PATH:-}" ]; then echo "$dir" >> "$GITHUB_PATH"; fi
