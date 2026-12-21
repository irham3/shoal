#!/bin/sh
# Installs a prebuilt shoal on Linux or macOS, without root:
#   curl -fsSL https://github.com/irham3/shoal/releases/latest/download/install.sh | sh
#
# The release goes to ~/.local/share/shoal and a link to ~/.local/bin/shoal.
# Optional: SHOAL_VERSION=v1.2.3 picks a release, SHOAL_BIN_DIR another link folder.
set -eu

REPO="https://github.com/irham3/shoal"

fail() {
  echo "shoal install: $1" >&2
  exit 1
}

fetch() { # url file
  curl -fsSL --proto '=https' --tlsv1.2 -o "$2" "$1" || fail "cannot download $1"
}

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -d ' ' -f 1
}

# Everything runs from main, so a download cut short does nothing.
main() {
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64 | Linux-amd64) triple=x86_64-unknown-linux-musl ;;
    Linux-aarch64 | Linux-arm64) triple=aarch64-unknown-linux-musl ;;
    Darwin-arm64) triple=aarch64-apple-darwin ;;
    Darwin-x86_64) triple=x86_64-apple-darwin ;;
    *) fail "no prebuilt binary for $(uname -s) $(uname -m), see $REPO/releases" ;;
  esac

  version="${SHOAL_VERSION:-}"
  if [ -z "$version" ]; then
    latest="$(curl -fsSLI --proto '=https' --tlsv1.2 -o /dev/null -w '%{url_effective}' "$REPO/releases/latest")" ||
      fail "cannot reach $REPO"
    version="${latest##*/}"
  fi
  echo "$version" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+$' || fail "'$version' is not a release like v1.2.3"

  name="shoal-$version-$triple"
  data="${XDG_DATA_HOME:-$HOME/.local/share}/shoal"
  bin="${SHOAL_BIN_DIR:-$HOME/.local/bin}"
  if [ -e "$bin/shoal" ] && [ ! -L "$bin/shoal" ]; then
    fail "$bin/shoal exists and is not a link made by this script. Move it away first"
  fi

  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  echo "Downloading $name"
  fetch "$REPO/releases/download/$version/$name.tar.gz" "$tmp/$name.tar.gz"
  fetch "$REPO/releases/download/$version/SHA256SUMS" "$tmp/SHA256SUMS"
  want="$(awk -v file="$name.tar.gz" '$2 == file { print $1 }' "$tmp/SHA256SUMS")"
  [ -n "$want" ] || fail "SHA256SUMS does not list $name.tar.gz"
  [ "$(sha256 "$tmp/$name.tar.gz")" = "$want" ] || fail "checksum mismatch for $name.tar.gz"

  tar -xzf "$tmp/$name.tar.gz" -C "$tmp"
  mkdir -p "$data" "$bin"
  rm -rf "${data:?}/$name"
  mv "$tmp/$name" "$data/$name"
  ln -sf "$data/$name/shoal" "$bin/shoal"

  echo "Installed $("$bin/shoal" version) to $bin/shoal"
  case ":$PATH:" in
    *":$bin:"*) echo "Try it: shoal demo" ;;
    *)
      echo "Try it: $bin/shoal demo"
      echo "To type just 'shoal', add this to your shell profile: export PATH=\"$bin:\$PATH\""
      ;;
  esac
}

main
