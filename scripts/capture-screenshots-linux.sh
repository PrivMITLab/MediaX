#!/usr/bin/env bash
# Capture real Linux desktop screenshots of MediaX using headless Xvfb + ImageMagick.
set -euo pipefail

EXE="${1:-target/release/MediaX}"
OUT_DIR="${2:-docs/screenshots/linux}"
mkdir -p "$OUT_DIR"

if ! [ -x "$EXE" ]; then
  echo "Binary not found or not executable: $EXE" >&2
  exit 1
fi

export DISPLAY=:99
Xvfb "$DISPLAY" -screen 0 1280x820x24 -nolisten tcp >/tmp/xvfb.log 2>&1 &
XVFB_PID=$!
trap 'kill "$XVFB_PID" 2>/dev/null || true' EXIT
sleep 1.2

# Page index -> filename (matches scripts/capture-screenshots.ps1 order).
PAGES=(
  "0:01-dashboard.png"
  "1:02-new-download.png"
  "6:04-queue.png"
  "7:05-playlists.png"
  "12:10-settings.png"
  "14:12-diagnostics.png"
)

for entry in "${PAGES[@]}"; do
  page="${entry%%:*}"
  file="${entry#*:}"
  echo "Capturing Linux page $page -> $OUT_DIR/$file"
  SLINT_BACKEND=winit-software MEDIAX_START_PAGE="$page" "$EXE" >/tmp/mediax-shot.log 2>&1 &
  APP_PID=$!
  sleep 2.8
  import -window root "$OUT_DIR/$file" || true
  kill "$APP_PID" 2>/dev/null || true
  wait "$APP_PID" 2>/dev/null || true
  sleep 0.4
done

ls -lh "$OUT_DIR"
