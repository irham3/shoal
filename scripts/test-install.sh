#!/usr/bin/env bash
# Runs scripts/install.sh against release files in a local folder, with curl
# replaced by a copy, then checks that a corrupt archive is refused.
#   scripts/test-install.sh <folder with archives and SHA256SUMS> <version>
set -euo pipefail

DIST="$(cd "$1" && pwd)"
export DIST SHOAL_VERSION="$2"
INSTALL="$(cd "$(dirname "$0")" && pwd)/install.sh"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

mkdir "$WORK/fake" "$WORK/home" "$WORK/away"
cat > "$WORK/fake/curl" <<'SH'
#!/usr/bin/env bash
# install.sh calls: curl ... -o <file> <url>
cp "$DIST/$(basename "${@: -1}")" "${@: -2:1}"
SH
chmod +x "$WORK/fake/curl"
export HOME="$WORK/home" PATH="$WORK/fake:$PATH"
unset XDG_DATA_HOME SHOAL_BIN_DIR
cd "$WORK/away"

sh "$INSTALL"
sh "$INSTALL" >/dev/null # installing again replaces the first one
"$HOME/.local/bin/shoal" demo | tail -1

cp -R "$DIST" "$WORK/bad"
export DIST="$WORK/bad"
for archive in "$DIST"/*.tar.gz; do echo corrupt >> "$archive"; done
if sh "$INSTALL" 2> "$WORK/err"; then
  echo "a corrupt archive was installed" >&2
  exit 1
fi
grep "checksum mismatch" "$WORK/err"
