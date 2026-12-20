#!/usr/bin/env bash
# Rebuilds background.tiff (the macOS .dmg window background) from
# background.html, at 1x and 2x so it stays sharp on Retina screens.
#
# Layout contract with tauri.macos.conf.json (bundle.macOS.dmg):
#   image 660x420; window 660x452 (Finder's title bar takes the other 32).
#   Icons at x=165 (app) and x=495 (Applications), y=185. Finder centres the
#   128px icon on that point and draws the 16pt label from y+78 to y+92, so
#   each tile is centred at y+19 and the arrow runs at y=185.
# Finder always draws the labels in black over a background picture, even
# in Dark Mode, so the background has to stay light.
#
# Needs Google Chrome and gui/node_modules (for the Geist font).
set -euo pipefail
cd "$(dirname "$0")"
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
for s in 1 2; do
  "$CHROME" --headless=new --disable-gpu --hide-scrollbars \
    --user-data-dir="$TMP/profile" --force-device-scale-factor=$s \
    --window-size=660,420 --virtual-time-budget=2000 \
    --screenshot="$TMP/bg@${s}x.png" "file://$PWD/background.html" >/dev/null 2>&1
done
rm -f background.tiff
tiffutil -cathidpicheck "$TMP/bg@1x.png" "$TMP/bg@2x.png" -out background.tiff >/dev/null
echo "wrote $(pwd)/background.tiff"
