#!/usr/bin/env bash
# Builds the browser engine into web/pkg.
#
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version 0.2.130
#
# The CLI version has to match the wasm-bindgen pinned in Cargo.toml.

set -euo pipefail
cd "$(dirname "$0")"

cargo build --release --target wasm32-unknown-unknown --lib

wasm-bindgen \
    --target web \
    --no-typescript \
    --out-dir web/pkg \
    target/wasm32-unknown-unknown/release/matrix.wasm

echo "built web/pkg/matrix_bg.wasm ($(du -h web/pkg/matrix_bg.wasm | cut -f1))"
echo "serve with: python3 -m http.server --directory web 8000"
