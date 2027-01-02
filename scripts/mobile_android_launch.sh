#!/usr/bin/env bash
# Install and launch the sample APK built by mobile_android_smoke.sh.
set -euo pipefail
WORK="${RUNNER_TEMP:-/tmp}/rg-mobile-android"
APK="$WORK/SampleApp/android/app/build/outputs/apk/debug/app-debug.apk"
test -f "$APK"

adb wait-for-device
adb shell input keyevent 82 >/dev/null 2>&1 || true
adb logcat -c || true
adb install -r "$APK"
adb shell am start -W -n com.rosegold.sampleapp/.MainActivity

OUT=""
for _ in $(seq 1 30); do
  if OUT="$(adb shell run-as com.rosegold.sampleapp cat files/rosegold-output.txt 2>/dev/null | tr -d '\r')" \
    && [[ -n "$OUT" ]]; then
    break
  fi
  sleep 1
done

if [[ -z "$OUT" ]]; then
  echo "sample app did not write rosegold-output.txt" >&2
  adb shell run-as com.rosegold.sampleapp ls -l files || true
  adb logcat -d | grep -E "sampleapp|rosegold|AndroidRuntime|DEBUG" || adb logcat -d -t 400 || true
  exit 1
fi

echo "$OUT"
if ! echo "$OUT" | grep -q "hello from RoseGold"; then
  echo "sample output did not contain the expected line" >&2
  adb logcat -d -t 200 || true
  exit 1
fi
if ! echo "$OUT" | grep -q "ui ready"; then
  echo "sample app did not mount a native view" >&2
  adb logcat -d -t 200 || true
  exit 1
fi
if ! echo "$OUT" | grep -q "mobile ready"; then
  echo "sample app did not report mobile extras" >&2
  adb logcat -d -t 200 || true
  exit 1
fi
SHOT="${RG_MOBILE_SHOT:-$WORK/android-sample.png}"
adb exec-out screencap -p > "$SHOT"
test -s "$SHOT"
UI=""
for _ in $(seq 1 8); do
  if adb shell uiautomator dump /sdcard/rg-ui.xml >/dev/null 2>&1; then
    UI="$(adb shell cat /sdcard/rg-ui.xml | tr -d '\r')"
    break
  fi
  sleep 1
done
if [[ -z "$UI" ]]; then
  UI="$(adb shell dumpsys activity top | tr -d '\r')"
fi
echo "$UI" > "$WORK/android-ui.xml"
if ! echo "$UI" | grep -q "Count 0"; then
  echo "native Android view did not show the counter" >&2
  echo "$UI" >&2
  adb logcat -d -t 200 || true
  exit 1
fi
if ! echo "$UI" | grep -qi "Add"; then
  echo "native Android view did not show the Add button" >&2
  exit 1
fi
