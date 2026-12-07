#!/usr/bin/env bash
# Stage the FigIran Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
# package.sh stages bin/figiran-nightly alongside bin/figiran for tar/AppImage; remove it from
# the Arch handoff so arch-package.sh can rename bin/figiran -> bin/figiran-nightly cleanly.
rm -f "$stage/bin/figiran-nightly"
mkdir "$stage/bin/.figiran-nightly"
mv "$stage/bin/figiran" "$stage/bin/.figiran-nightly/figiran"
awk -v real='"$(dirname "$0")/.figiran-nightly/figiran"' '{ gsub(/@REAL_BIN@/, real); print }' \
  "$here/nightly-package-launch.sh" >"$stage/bin/figiran"
chmod 755 "$stage/bin/figiran"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
