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

echo "assembleDebug succeeded: $APK"
if command -v adb >/dev/null 2>&1 && adb get-state >/dev/null 2>&1; then
  bash "$(dirname "$0")/mobile_android_launch.sh"
else
  echo "no Android device or emulator attached; launch runs in the emulator CI step"
fi
