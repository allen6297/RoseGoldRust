#!/usr/bin/env bash
# Build the iOS simulator embed library, link the C ABI smoke, and run it.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

ARCH="$(uname -m)"
if [[ "$ARCH" == "arm64" ]]; then
  TARGET="aarch64-apple-ios-sim"
  CLANG_TARGET="arm64-apple-ios-simulator"
else
  TARGET="x86_64-apple-ios"
  CLANG_TARGET="x86_64-apple-ios-simulator"
fi

cargo build -p rosegold-embed --locked --release --target "$TARGET"
LIB="$ROOT/target/$TARGET/release/librosegold.a"
SDK="$(xcrun --sdk iphonesimulator --show-sdk-path)"
OUT="${RUNNER_TEMP:-/tmp}/rg-embed-ios-smoke"
xcrun --sdk iphonesimulator clang -target "$CLANG_TARGET" -isysroot "$SDK" \
  -mios-simulator-version-min=13.0 -std=c11 \
  -I "$ROOT/crates/rosegold-embed/include" \
  -o "$OUT" "$ROOT/crates/rosegold-embed/smoke/host_smoke.c" "$LIB" \
  -lc++ -liconv -framework Foundation

DEVICE="$(xcrun simctl list devices available | awk -F '[()]' '/iPhone/ {print $2; exit}')"
if [[ -z "$DEVICE" ]]; then
  echo "no available iPhone simulator" >&2
  exit 1
fi
xcrun simctl boot "$DEVICE" >/dev/null 2>&1 || true
xcrun simctl bootstatus "$DEVICE" -b
xcrun simctl spawn "$DEVICE" "$OUT"
