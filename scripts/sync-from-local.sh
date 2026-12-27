#!/usr/bin/env bash
# Copies real Android sources from ~/tempad-tablet into this repo folder
# while skipping build artifacts, APKs, and debug.keystore.

set -euo pipefail

SRC="${1:-$HOME/tempad-tablet}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DST="$REPO_ROOT/tempad-tablet"

if [ ! -d "$SRC" ]; then
  echo "Source directory not found: $SRC" >&2
  exit 1
fi

mkdir -p "$DST/src"

[ -f "$SRC/AndroidManifest.xml" ] && cp "$SRC/AndroidManifest.xml" "$DST/"
[ -f "$SRC/build.sh" ] && cp "$SRC/build.sh" "$DST/"

if [ -d "$SRC/src" ]; then
  cp -r "$SRC/src/." "$DST/src/"
fi

echo "Synced TemPad Android sources from $SRC -> $DST"
echo "Skipped: build/, *.apk, debug.keystore"
echo "Reminder: check TemPadData.java for SHARED_SECRET before making the repo public."
