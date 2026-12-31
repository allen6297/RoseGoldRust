#!/usr/bin/env bash
# Build the embed library and run the C ABI smoke on the host.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
cargo build -p rosegold-embed --locked
LIB="$ROOT/target/debug/librosegold.a"
if [[ "${OS:-}" == "Windows_NT" ]]; then
  echo "embed_smoke.sh is the Unix host smoke; Windows CI builds the library only" >&2
  exit 0
fi
OUT="${TMPDIR:-/tmp}/rg-embed-smoke"
LIBS=(-lpthread -lm)
if [[ "$(uname -s)" == "Darwin" ]]; then
  LIBS+=(-lc++ -framework AppKit -framework Foundation -framework CoreGraphics -framework AudioToolbox)
else
  LIBS+=(-ldl)
fi
cc -std=c11 -Wall -Wextra -Werror -I "$ROOT/crates/rosegold-embed/include" \
  -o "$OUT" "$ROOT/crates/rosegold-embed/smoke/host_smoke.c" "$LIB" "${LIBS[@]}"
"$OUT"
