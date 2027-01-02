#!/bin/sh
# Builds the viewer: the world for the browser first, then the page around it.
# Needs: rustup target add wasm32-unknown-unknown, and node.
set -e
cd "$(dirname "$0")"
(cd .. && RUSTFLAGS="-C target-feature=+simd128" cargo build --release -p watch --target wasm32-unknown-unknown)
cp ../target/wasm32-unknown-unknown/release/watch.wasm world.wasm
[ -d node_modules ] || npm install
node build.mjs
