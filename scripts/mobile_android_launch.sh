#!/usr/bin/env bash
# Install and launch the sample APK built by mobile_android_smoke.sh.
set -euo pipefail
WORK="${RUNNER_TEMP:-/tmp}/rg-mobile-android"
APK="$WORK/SampleApp/android/app/build/outputs/apk/debug/app-debug.apk"
test -f "$APK"

adb wait-for-device
adb shell input keyevent 82 >/dev/null 2>&1 || true
adb install -r "$APK"
adb shell am start -W -n com.rosegold.sampleapp/.MainActivity
sleep 4
OUT="$(adb shell run-as com.rosegold.sampleapp cat files/rosegold-output.txt | tr -d '\r')"
echo "$OUT"
echo "$OUT" | grep -q "hello from RoseGold"
SHOT="${RG_MOBILE_SHOT:-$WORK/android-sample.png}"
adb exec-out screencap -p > "$SHOT"
test -s "$SHOT"
