#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

echo "Swift: generated files are current"
python3 -I tools/gen_swift.py --check

echo "Swift: build of the C library"
cargo build --release --offline --locked -p ricemath-phys-stats-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_phys_stats_capi.so" ] || { echo "Swift: the C library was not built" >&2; exit 1; }

out="$PWD/target/swift"
mkdir -p "$out"
# The replay data are files of the repository (tests/fixtures and tests/data); no step writes them.
flags=(--package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors
  -Xlinker -L"$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")

echo "Swift: build"
swift build "${flags[@]}"
echo "Swift: tests"
swift test "${flags[@]}" 2>&1 | tee "$out/test-output.txt"
if grep -Eiq "skipped|[1-9][0-9]* failures" "$out/test-output.txt"; then
  echo "Swift: a test was skipped or failed" >&2
  exit 1
fi
executed="$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*/\1/p' "$out/test-output.txt" | tail -n 1)"
if [ -z "$executed" ] || [ "$executed" -lt 1 ]; then
  echo "Swift: no test was executed" >&2
  exit 1
fi
echo "Swift: $executed tests executed"

echo "Swift: the example matches the page"
"$out/debug/RiceMathPhysStatsExample" > "$out/example-output.txt"
python3 - <<'PY'
import re
from pathlib import Path

page = Path("swift/README.md").read_text()
example = Path("swift/Sources/RiceMathPhysStatsExample/main.swift").read_text().strip()
assert example in page, "Swift example source differs from the page"
expected = re.search(r"```output\n(.*?)\n```", page, re.DOTALL)
assert expected is not None, "Swift example output missing"
got = Path("target/swift/example-output.txt").read_text()
assert expected[1] + "\n" == got, "Swift example output differs from the page"
PY
echo "Swift: all checks passed"
