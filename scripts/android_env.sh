#!/usr/bin/env bash
# Export NDK compiler variables for RoseGold Android cross builds.
set -euo pipefail

find_ndk() {
  if [[ -n "${ANDROID_NDK_HOME:-}" && -d "${ANDROID_NDK_HOME}" ]]; then
    echo "$ANDROID_NDK_HOME"
    return
  fi
  if [[ -n "${ANDROID_NDK_ROOT:-}" && -d "${ANDROID_NDK_ROOT}" ]]; then
    echo "$ANDROID_NDK_ROOT"
    return
  fi
  local sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
  if [[ -n "$sdk" && -d "$sdk/ndk" ]]; then
    ls -d "$sdk"/ndk/* | sort | tail -1
    return
  fi
  return 1
}

NDK="$(find_ndk)"
PREBUILT=""
for cand in "$NDK"/toolchains/llvm/prebuilt/*; do
  if [[ -d "$cand" ]]; then
    PREBUILT="$cand"
    break
  fi
done
if [[ -z "$PREBUILT" ]]; then
  echo "Android NDK llvm prebuilt toolchain not found under $NDK" >&2
  exit 1
fi

API="${ROSEGOLD_ANDROID_API:-24}"
export ANDROID_NDK_HOME="$NDK"
export PATH="$PREBUILT/bin:$PATH"
export CC_aarch64_linux_android="$PREBUILT/bin/aarch64-linux-android${API}-clang"
export AR_aarch64_linux_android="$PREBUILT/bin/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
export CC_x86_64_linux_android="$PREBUILT/bin/x86_64-linux-android${API}-clang"
export AR_x86_64_linux_android="$PREBUILT/bin/llvm-ar"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$CC_x86_64_linux_android"
export CC_armv7_linux_androideabi="$PREBUILT/bin/armv7a-linux-androideabi${API}-clang"
export AR_armv7_linux_androideabi="$PREBUILT/bin/llvm-ar"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$CC_armv7_linux_androideabi"
echo "ANDROID_NDK_HOME=$ANDROID_NDK_HOME" >&2
