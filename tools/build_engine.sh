#!/bin/bash
# Builds the WebAssembly engine and the files the play screen loads into engine/dist (or the folder given).
set -e
cd "$(dirname "$0")/../engine"; out="${1:-dist}"; mkdir -p "$out"
cargo build --release --lib --target wasm32-unknown-unknown
w=target/wasm32-unknown-unknown/release/riftbound_engine.wasm
cp $w "$out/"; cp js/riftbound.js js/riftbound.d.ts "$out/"
{ echo "const WASM = \"$(base64 -w0 $w)\";"; sed -e 's/^function defaultUrl.*$//' -e 's/const bytes = src instanceof.*$/const bytes = src instanceof ArrayBuffer || ArrayBuffer.isView(src) ? src/' -e 's/: await (await fetch(src ?? defaultUrl())).arrayBuffer();/: src ? await (await fetch(src)).arrayBuffer() : Uint8Array.from(atob(WASM), c => c.charCodeAt(0));/' js/riftbound.js; } > "$out/riftbound.inline.js"
cp "$out/riftbound.d.ts" "$out/riftbound.inline.d.ts"
ls -la "$out"
