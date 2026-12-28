#!/usr/bin/env bash
# Gate of the PHP package: generated files, syntax, tests and the example of the page.
set -euo pipefail
here=${BASH_SOURCE[0]}
case "$here" in */*) here=${here%/*} ;; *) here=. ;; esac
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: version 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the ffi extension is not loaded" >&2; exit 1; }

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-phys-stats-capi
library="$PWD/target/release/libricemath_phys_stats_capi.so"
[ -f "$library" ] || { echo "PHP: $library was not built" >&2; exit 1; }

# The replay data is committed in tests/data; the tests read it there.
mkdir -p target/php

while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' | sort)

for test in coverage replay errors loader page; do
  echo "PHP test: $test"
  RICEMATH_PHYS_STATS_LIB="$library" php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
done

echo "PHP example"
RICEMATH_PHYS_STATS_LIB="$library" php -d ffi.enable=1 php/examples/example.php > target/php/example-output.txt
echo "PHP gate passed"
