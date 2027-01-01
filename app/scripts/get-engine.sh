#!/usr/bin/env bash
# Puts the built engine where the app imports it. Order: $1, this repo's own build.
set -euo pipefail
cd "$(dirname "$0")/.."
for d in "${1:-}" ../engine/dist; do
  if [ -n "$d" ] && [ -f "$d/riftbound.inline.js" ]; then
    mkdir -p src/wasm && cp "$d/riftbound.inline.js" "$d/riftbound.inline.d.ts" src/wasm/ && echo "engine from $d" && exit 0
  fi
done
echo "No engine build found. Run tools/build_engine.sh first." >&2; exit 1
