#!/bin/sh
# Installs dsn, the Dessen CLI, from its GitHub releases: no Rust, cargo or
# Homebrew needed. Later, `dsn self-update` keeps it up to date.
#
#   curl -fsSL https://raw.githubusercontent.com/Free-Ink/dessen-cli/main/install.sh | sh
#
# It puts dsn where a dsn already is, else in the first of ~/.local/bin,
# ~/bin, ~/.cargo/bin and /usr/local/bin that is on PATH and yours to write.
# DSN_INSTALL_DIR names another folder; DSN_VERSION (0.2.0) another release
# than the latest; DSN_RELEASES_URL a server with the same layout as GitHub's
# releases (a mirror, or a test). The download is checked against the
# release's SHA256SUMS.
set -eu

repository=Free-Ink/dessen-cli
releases=${DSN_RELEASES_URL:-https://github.com/$repository/releases}

say() { printf 'install.sh: %s\n' "$1" >&2; }
fail() { say "$1"; exit 1; }

case "$(uname -s) $(uname -m)" in
  "Darwin arm64") target=aarch64-apple-darwin ;;
  "Darwin x86_64") target=x86_64-apple-darwin ;;
  "Linux x86_64") target=x86_64-unknown-linux-gnu ;;
  "Linux aarch64" | "Linux arm64") target=aarch64-unknown-linux-gnu ;;
  *) fail "no dsn is built for $(uname -s) $(uname -m)" ;;
esac

if [ -n "${DSN_VERSION:-}" ]; then
  base="$releases/download/v${DSN_VERSION#v}"
else
  base="$releases/latest/download"
fi

if command -v curl >/dev/null 2>&1; then
  download() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
  download() { wget -q "$1" -O "$2"; }
else
  fail "needs curl or wget"
fi

if command -v sha256sum >/dev/null 2>&1; then
  sha256() { sha256sum "$1" | cut -d ' ' -f 1; }
elif command -v shasum >/dev/null 2>&1; then
  sha256() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
else
  fail "needs sha256sum or shasum, to check the download"
fi

on_path() { case ":$PATH:" in *":$1:"*) return 0 ;; esac; return 1; }

# Where dsn goes: no PATH to change, when a folder on it will do.
pick_folder() {
  if [ -n "${DSN_INSTALL_DIR:-}" ]; then
    echo "$DSN_INSTALL_DIR"
    return
  fi
  if existing=$(command -v dsn 2>/dev/null) && [ -w "$(dirname "$existing")" ]; then
    dirname "$existing"
    return
  fi
  for folder in "$HOME/.local/bin" "$HOME/bin" "$HOME/.cargo/bin" /usr/local/bin; do
    if on_path "$folder" && [ -d "$folder" ] && [ -w "$folder" ]; then
      echo "$folder"
      return
    fi
  done
  echo "$HOME/.local/bin"
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT INT TERM
tarball="dsn-$target.tar.gz"

say "downloading $base/$tarball"
download "$base/$tarball" "$work/$tarball" || fail "cannot download $base/$tarball"
download "$base/SHA256SUMS" "$work/SHA256SUMS" || fail "cannot download $base/SHA256SUMS"
expected=$(awk -v name="$tarball" '$2 == name || $2 == "*" name { print $1 }' "$work/SHA256SUMS")
[ -n "$expected" ] || fail "SHA256SUMS lists no $tarball"
[ "$(sha256 "$work/$tarball")" = "$expected" ] ||
  fail "$tarball is not the file the release lists: nothing was installed"
tar -xzf "$work/$tarball" -C "$work" dsn || fail "$tarball has no dsn"
version=$("$work/dsn" --version) || fail "the downloaded dsn does not run here"

folder=$(pick_folder)
mkdir -p "$folder" || fail "cannot make $folder"
cp "$work/dsn" "$folder/.dsn.new" || fail "cannot write in $folder (DSN_INSTALL_DIR names another folder)"
chmod 755 "$folder/.dsn.new"
mv -f "$folder/.dsn.new" "$folder/dsn"
say "installed $version in $folder"
if ! on_path "$folder"; then
  say "$folder is not on your PATH: run $folder/dsn, or add the folder to PATH in your shell's profile"
fi
