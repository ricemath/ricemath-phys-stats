#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, compilation, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: $tool is not installed" >&2; exit 1; }
done
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $(dirname "$stdlib")" >&2; exit 1; }

echo "Kotlin: generated files are current"
python3 tools/gen_kotlin.py --check

echo "Kotlin: build of the C library"
cargo build --release --offline --locked -p ricemath-phys-stats-capi
lib="$PWD/target/release/libricemath_phys_stats_capi.so"
[ -f "$lib" ] || { echo "Kotlin: $lib was not built" >&2; exit 1; }

out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/main" "$out/test" "$out/example"
echo "Kotlin: compile the Java classes and the Kotlin package"
javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/physstats/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/main" \
  kotlin/src/main/kotlin/com/ricemath/physstats/kotlin/*.kt
cp="$out/main:$out/java:$stdlib"

echo "Kotlin: compile the tests and the example"
kotlinc -Werror -jvm-target 22 -cp "$cp" -d "$out/test" kotlin/src/test/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$cp" -d "$out/example" kotlin/examples/Example.kt

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.phys-stats.lib="$lib" "$@"
}
for name in coverage replay errors page; do
  echo "Kotlin: test $name"
  run -cp "$out/test:$cp" TestMainKt "$name"
done

echo "Kotlin: the example matches the page"
run -cp "$out/example:$cp" ExampleKt > "$out/example-output.txt"
python3 - <<'PY'
import re
from pathlib import Path

page = Path("kotlin/README.md").read_text()
example = Path("kotlin/examples/Example.kt").read_text().strip()
assert example in page, "Kotlin example source differs from the page"
expected = re.search(r"```output\n(.*?)\n```", page, re.DOTALL)
assert expected is not None, "Kotlin example output missing"
got = Path("target/kotlin/example-output.txt").read_text()
assert expected[1] + "\n" == got, "Kotlin example output differs from the page"
PY
echo "Kotlin: all checks passed"
