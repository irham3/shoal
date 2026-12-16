#!/usr/bin/env bash
# Rebuilds the third-party wasm in targets/ from pinned upstream commits.
# Maintainers only: the quick start uses the committed wasm and needs none of this.
#
# Needs git and a Rust 1.76.0 toolchain with the wasm32-unknown-unknown target.
# Point TOOLCHAIN_BIN at that toolchain's bin directory, for example
#   TOOLCHAIN_BIN=~/.rustup/toolchains/1.76.0-aarch64-apple-darwin/bin scripts/build-targets.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TOOLCHAIN_BIN="${TOOLCHAIN_BIN:-$HOME/.rustup/toolchains/1.76.0-$(uname -m | sed 's/arm64/aarch64/')-apple-darwin/bin}"
if [[ ! -x "$TOOLCHAIN_BIN/cargo" ]]; then
  echo "No cargo in $TOOLCHAIN_BIN. Set TOOLCHAIN_BIN to a Rust 1.76.0 bin directory." >&2
  exit 1
fi
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

build() { # dir
  (cd "$1" && PATH="$TOOLCHAIN_BIN:$PATH" RUSTC="$TOOLCHAIN_BIN/rustc" \
    "$TOOLCHAIN_BIN/cargo" build --quiet --target wasm32-unknown-unknown --release)
}

git clone --quiet https://github.com/CometDEX/comet-contracts-v1 "$WORK/comet"
for commit in ef4cbfad d2fa3a4b; do
  git -C "$WORK/comet" checkout --quiet "$commit"
  build "$WORK/comet/contracts"
  cp "$WORK/comet/target/wasm32-unknown-unknown/release/contracts.wasm" "$ROOT/targets/comet-$commit.wasm"
done

git clone --quiet https://github.com/soroswap/core "$WORK/soroswap"
git -C "$WORK/soroswap" checkout --quiet 2adfed2
build "$WORK/soroswap/contracts/token"
build "$WORK/soroswap/contracts/pair"
cp "$WORK/soroswap/contracts/pair/target/wasm32-unknown-unknown/release/soroswap_pair.wasm" \
  "$ROOT/targets/soroswap-pair-2adfed2.wasm"

echo "Built. Compare with the sha256 column in targets/*/SOURCE.md:"
(cd "$ROOT/targets" && shasum -a 256 ./*.wasm)
