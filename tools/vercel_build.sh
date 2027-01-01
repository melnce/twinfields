#!/usr/bin/env bash
# Builds the engine, then the play screen. Vercel's machines come without Rust.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo >/dev/null || curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$HOME/.cargo/bin:$PATH"
rustup target add wasm32-unknown-unknown
bash tools/build_engine.sh
cd app && npm run engine && npm run build
