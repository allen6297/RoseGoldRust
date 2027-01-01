#!/usr/bin/env bash
# Generate a sample Android app, assemble a debug APK, and launch it when a device is available.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

cargo build -p rosegold-cli --locked
RG="$ROOT/target/debug/rg"
WORK="${RUNNER_TEMP:-/tmp}/rg-mobile-android"
rm -rf "$WORK"
mkdir -p "$WORK"
(
  cd "$WORK"
  "$RG" mobile new SampleApp --android
  "$RG" mobile build --android SampleApp
)

SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [[ -z "$SDK" ]]; then
  echo "ANDROID_HOME is not set" >&2
  exit 1
fi
printf 'sdk.dir=%s\n' "$SDK" > "$WORK/SampleApp/android/local.properties"

GRADLE="${GRADLE:-gradle}"
(
  cd "$WORK/SampleApp/android"
  "$GRADLE" assembleDebug --no-daemon
)
APK="$WORK/SampleApp/android/app/build/outputs/apk/debug/app-debug.apk"
test -f "$APK"

if ! command -v adb >/dev/null 2>&1; then
  echo "adb not found; assembleDebug succeeded"
  exit 0
fi
if ! adb get-state >/dev/null 2>&1; then
  echo "no Android device or emulator; assembleDebug succeeded"
  exit 0
fi

adb install -r "$APK"
adb shell am start -n com.rosegold.sampleapp/.MainActivity
sleep 4
OUT="$(adb shell run-as com.rosegold.sampleapp cat files/rosegold-output.txt | tr -d '\r')"
echo "$OUT"
echo "$OUT" | grep -q "hello from RoseGold"
SHOT="${RG_MOBILE_SHOT:-$WORK/android-sample.png}"
adb exec-out screencap -p > "$SHOT" || true
