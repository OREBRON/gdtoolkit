#!/usr/bin/env bash
# Packs the release binary of a target into dist/.
# Usage: scripts/package.sh <target> <name>
set -euo pipefail

folder="gdtoolkit-$(scripts/version.sh)-$2"
binary="target/$1/release/gdtoolkit"
mkdir -p "dist/$folder"

if [[ $1 == *windows* ]]; then
  cp "$binary.exe" README.md "dist/$folder/"
  (cd dist && 7z a "$folder.zip" "$folder")
else
  cp "$binary" README.md "dist/$folder/"
  tar -czf "dist/$folder.tar.gz" -C dist "$folder"
fi
rm -r "dist/$folder"
