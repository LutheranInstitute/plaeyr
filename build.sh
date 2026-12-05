#!/usr/bin/env sh
set -e
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/plaeyr.wasm ./plaeyr.wasm
echo "Serve with: python3 -m http.server 8000  then open http://localhost:8000"
