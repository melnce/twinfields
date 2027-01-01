#!/usr/bin/env bash
# Puts the built engine where the app imports it. Order: $1, this repo's own build.
set -euo pipefail
cd "$(dirname "$0")/.."
for d in "${1:-}" ../engine/dist; do
  if [ -n "$d" ] && [ -f "$d/riftbound.inline.js" ]; then
    mkdir -p src/wasm && cp "$d/riftbound.inline.js" "$d/riftbound.inline.d.ts" src/wasm/
    # The page and the bot's worker share one copy of the WebAssembly, so split the code from the bytes.
    grep '^const WASM = ' "$d/riftbound.inline.js" | sed 's/^const/export const/' > src/wasm/bytes.js; echo 'export const WASM: string;' > src/wasm/bytes.d.ts
    grep -v '^const WASM = ' "$d/riftbound.inline.js" | sed 's/atob(WASM)/atob("")/' > src/wasm/engine.js; cp "$d/riftbound.inline.d.ts" src/wasm/engine.d.ts
    echo "engine from $d"; exit 0
  fi
done
echo "No engine build found. Run tools/build_engine.sh first." >&2; exit 1
