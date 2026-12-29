#!/usr/bin/env bash
# Capture a real Android emulator screenshot of MediaX after installing the APK.
set -euo pipefail

APK="${1:-android/app/build/outputs/apk/debug/app-debug.apk}"
OUT_DIR="${2:-docs/screenshots/android}"
mkdir -p "$OUT_DIR"

if ! [ -f "$APK" ]; then
  echo "APK not found: $APK" >&2
  exit 1
fi

echo "Waiting for Android emulator boot..."
adb wait-for-device
for _ in $(seq 1 90); do
  if [ "$(adb shell getprop sys.boot_completed | tr -d '\r')" = "1" ]; then
    break
  fi
  sleep 1
done

echo "Installing $APK..."
adb install -r "$APK"

echo "Launching MediaX MainActivity..."
adb shell am start -n com.privmitlab.mediax/.MainActivity
sleep 5

echo "Capturing screenshot -> $OUT_DIR/01-main.png"
adb exec-out screencap -p > "$OUT_DIR/01-main.png"
ls -lh "$OUT_DIR"
