#!/usr/bin/env bash
# Builds the WebAssembly module and copies it and the licence files into wasm/js/, so that
# wasm/js/ is the complete npm package @ricemath/fluid-compressible. The copied files are
# git-ignored. Usage: wasm/build-npm.sh (from anywhere). Publishes nothing.
set -euo pipefail
cd "$(dirname "$0")/.."
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
cp "$TARGET_DIR/wasm32-unknown-unknown/release/ricemath_fluid_compressible_wasm.wasm" wasm/js/compressible.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build-npm.sh: wasm/js/compressible.wasm and the licence files are in place"
