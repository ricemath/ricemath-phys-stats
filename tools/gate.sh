#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [[ "$target" == "$1" ]]; then return 0; fi
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc nm node perl perlcritic perltidy prove python3 ruff rustup tsc; do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
perl -MFFI::Platypus -e1 2>/dev/null || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 2>/dev/null || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
uses_pattern='^[[:space:]]*(-[[:space:]]*)?uses:'
pinned_pattern='^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*@[[:xdigit:]]{40} # [^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [[ -f "$workflow" ]] || continue
  while IFS= read -r line || [[ -n "$line" ]]; do
    if [[ "$line" =~ $uses_pattern ]] && [[ ! "$line" =~ $pinned_pattern ]]; then
      fail "workflow action must be pinned by full commit hash: $workflow: $line"
    fi
  done < "$workflow"
done

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public function rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-phys-stats-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_phys_stats_capi.so | awk '$3 ~ /^rm_physstats_/ {print $3}' | sort > target/capi/exported.txt
sed -nE 's/^[^#]* (\*?)(rm_physstats_[a-zA-Z0-9_]+)\(.*/\2/p' capi/include/ricemath_physstats.h | sort > target/capi/declared.txt
diff -u target/capi/declared.txt target/capi/exported.txt

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_physstats.h"\n' > target/capi/header.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -x c++ -fsyntax-only target/capi/header.c

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm -o target/capi/example-static
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_phys_stats_capi -Wl,-rpath,"$PWD/target/release" -o target/capi/example-shared
target/capi/example-static > target/capi/example-static.txt
target/capi/example-shared > target/capi/example-shared.txt
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example-expected.txt
test -s target/capi/example-expected.txt
diff -u target/capi/example-expected.txt target/capi/example-static.txt
diff -u target/capi/example-expected.txt target/capi/example-shared.txt

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-phys-stats-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-phys-stats-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_phys_stats_wasm.wasm > target/wasm/example.txt
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
diff -u target/wasm/example-expected.txt target/wasm/example.txt

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-phys-stats-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" RICEMATH_PHYS_STATS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

mapfile -d '' PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0 | sort -z)

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
      exit 1
    fi
    if printf '%s\n' "$pod_output" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then
      printf '%s\n' "$pod_output"
      exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Check lint exception syntax before running perlcritic.
while IFS= read -r -d '' f; do
  perl -ne '
    if (/\#\#\s*no\s+critic\b/xms
        && !/\#\#\sno\scritic\s\([A-Za-z]\w*(?:::\w+)+(?:,\s*[A-Za-z]\w*(?:::\w+)+)*\)\s--\s\S/xms) {
      print STDERR "$ARGV:$.: lint exception needs a named policy and a reason\n";
      exit 1;
    }
  ' "$f"
done < <(find perl -type f -print0)
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-phys-stats-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-phys-stats-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" RICEMATH_PHYS_STATS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

printf '\nGATE GREEN\n'
