#!/usr/bin/env bash
# Build the npm package contents of wasm/js/: the WebAssembly module and the licence files.
# The copied files are git-ignored. This script publishes nothing.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm" wasm/js/phys-stats.wasm
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$file" "wasm/js/$file"
done
echo "build-npm: wasm/js/phys-stats.wasm, LICENSE-MIT, LICENSE-APACHE and NOTICE are ready"
