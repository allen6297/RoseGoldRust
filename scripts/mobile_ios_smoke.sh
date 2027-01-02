#!/usr/bin/env bash
# Generate a sample iOS app, build it for the simulator, launch it, and check output.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

cargo build -p rosegold-cli --locked
RG="$ROOT/target/debug/rg"
WORK="${RUNNER_TEMP:-/tmp}/rg-mobile-ios"
rm -rf "$WORK"
mkdir -p "$WORK"
(
  cd "$WORK"
  "$RG" mobile new SampleApp --ios
  "$RG" mobile build --ios SampleApp
)

PROJ="$WORK/SampleApp"
xcodebuild -project "$PROJ/ios/SampleApp.xcodeproj" -scheme SampleApp \
  -sdk iphonesimulator -configuration Debug \
  -derivedDataPath "$WORK/DerivedData" \
  CODE_SIGNING_ALLOWED=NO build

APP="$(find "$WORK/DerivedData/Build/Products" -name 'SampleApp.app' -type d | head -1)"
test -d "$APP"

DEVICE="$(xcrun simctl list devices available | awk -F '[()]' '/iPhone/ {print $2; exit}')"
if [[ -z "$DEVICE" ]]; then
  echo "no available iPhone simulator" >&2
  exit 1
fi
xcrun simctl boot "$DEVICE" >/dev/null 2>&1 || true
xcrun simctl bootstatus "$DEVICE" -b
xcrun simctl install "$DEVICE" "$APP"
xcrun simctl launch "$DEVICE" com.rosegold.sampleapp
sleep 3
DATA="$(xcrun simctl get_app_container "$DEVICE" com.rosegold.sampleapp data)"
OUT="$DATA/Documents/rosegold-output.txt"
test -f "$OUT"
grep -q "hello from RoseGold" "$OUT"
grep -q "ui ready" "$OUT"
grep -q "mobile ready" "$OUT"
SHOT="${RG_MOBILE_SHOT:-$WORK/ios-sample.png}"
xcrun simctl io "$DEVICE" screenshot "$SHOT"
test -s "$SHOT"
echo "ios sample output:"
cat "$OUT"
