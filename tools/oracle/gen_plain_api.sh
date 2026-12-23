#!/usr/bin/env bash
# Regenerate compatibility pins from the current library and the test's snapshot routine.
set -euo pipefail
cd "$(dirname "$0")/../.."
nice -n 10 cargo build --offline --locked -j 2
libm_path=$(find target/debug -name 'liblibm-*.rlib' -print -quit)
test -n "$libm_path"
CARGO_MANIFEST_DIR="$PWD" nice -n 10 rustc --edition=2024 tools/oracle/gen_plain_api.rs \
  --extern ricemath_phys_stats=target/debug/libricemath_phys_stats.rlib \
  -L "dependency=$(dirname "$libm_path")" -o target/plain-api-generator
mkdir -p tests/data
target/plain-api-generator > tests/data/plain_api.txt
