#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
# have TOOL: succeeds when TOOL is on PATH (no message; callers decide how to skip).
have() { command -v "$1" >/dev/null 2>&1; }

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

for tool in aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck g++ gcc nm node perl perlcritic perltidy prove python3 qemu-aarch64 ruff rustup tsc; do
  require_tool "$tool"
done
require_target aarch64-unknown-linux-gnu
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

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'PY_RELEASE'
import json
from pathlib import Path
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit(f"gate: ERROR: {message}")


def citation_value(text, key):
    values = re.findall(rf"^{key}:[ \t]*(.*)$", text, re.MULTILINE)
    require(len(values) == 1, f"CITATION.cff must have one {key}")
    value = values[0].strip()
    if value.startswith('"'):
        return json.loads(value)
    if value.startswith("'") and value.endswith("'"):
        return value[1:-1].replace("''", "'")
    return value


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    require(citation_value(citation, "cff-version") == "1.2.0",
            "CITATION.cff cff-version must be 1.2.0")
    title = citation_value(citation, "title")
    require(isinstance(title, str) and bool(title), "CITATION.cff title must not be empty")
    require(citation_value(citation, "license") == "MIT OR Apache-2.0",
            "CITATION.cff license must be MIT OR Apache-2.0")
    fields = re.findall(r'^\s*(?:-\s+)?(orcid|doi|date-released):[ \t]*(.*)$',
                        citation, re.MULTILINE)
    for key, value in fields:
        require(value.strip() == '""', f"CITATION.cff {key} must stay blank")
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    require(isinstance(zenodo, dict), ".zenodo.json must contain an object")
    require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
    require(zenodo.get("license") == "MIT OR Apache-2.0",
            ".zenodo.json license must be MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        require(zenodo.get(key) == "", f".zenodo.json {key} must stay empty")
    creators = zenodo.get("creators")
    require(isinstance(creators, list) and bool(creators), ".zenodo.json needs creators")
    for creator in creators:
        require(isinstance(creator, dict) and creator.get("orcid") == "",
                ".zenodo.json creator orcid must stay empty")
except (OSError, ValueError) as error:
    sys.exit(f"gate: ERROR: release files: {error}")
PY_RELEASE

step "third-party compiled crate licence texts"
python3 -I tools/third_party_notices.py --check

step "wheels.yml: py-v* trigger, publish job, trusted publishing, pinned actions (plain-text check)"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "npm.yml: npm-v* tag, dry run on workflow_dispatch, environment npm, pinned actions"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "action pins: every uses: line pins a 40-hex commit, no nonexistent pypi publish pin"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "crates.io package: file list and size"
python3 -I <<'PY_PACKAGE'
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list (none: the crate tests read only tests/fixtures/).
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    sys.exit(f"gate: ERROR: crates.io package: {message}")


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra))
               for extra in EXTRA)


try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=False)
except OSError as error:
    fail(f"cargo package --list cannot run: {error}")
if run.returncode != 0:
    fail(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".crate.tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, larger than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY_PACKAGE

step "crates.io package: unpack the .crate file and run its tests with no python3, node or git"
ROOT_GATE="$PWD"
rm -rf target/package-gate
# The tests bake in CARGO_MANIFEST_DIR; a build kept from an earlier temporary folder would read
# fixtures at a path that no longer exists.
rm -rf target/package-test
pkg_tmp="$(mktemp -d "${TMPDIR:-/tmp}/physstats-package.XXXXXX")"
mkdir "$pkg_tmp/src" "$pkg_tmp/bin"
if cargo package --no-verify --allow-dirty --offline --target-dir target/package-gate >/dev/null 2>&1; then
  pkg_crates=(target/package-gate/package/ricemath-phys-stats-*.crate)
  { [[ ${#pkg_crates[@]} -eq 1 && -f "${pkg_crates[0]}" ]]; } || fail "expected exactly one .crate file"
  tar -xzf "${pkg_crates[0]}" -C "$pkg_tmp/src"
else
  # The shared number crate is not on the registry yet, so cargo cannot make the .crate file.
  # Copy the files that `cargo package --list` names; point the patch at the checked copy.
  echo "NOTE: cargo package cannot resolve ricemath-core; using the file list of the package"
  python3 -I - "$ROOT_GATE" "$pkg_tmp/src/ricemath-phys-stats-copy" <<'PY_COPY'
import re
import shutil
import subprocess
import sys
from pathlib import Path

root, dest = Path(sys.argv[1]), Path(sys.argv[2])
listing = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=True, cwd=root).stdout
for name in listing.split():
    if name in ("Cargo.toml.orig", ".cargo_vcs_info.json"):
        continue
    target = dest / name
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(root / name, target)
manifest = (dest / "Cargo.toml").read_text()
manifest = re.sub(r"(?m)^(members|exclude) = .*\n", "", manifest)
manifest = manifest.replace('path = "vendor/generated/num-core"',
                            f'path = "{root / "vendor/generated/num-core"}"')
(dest / "Cargo.toml").write_text(manifest)
PY_COPY
fi
for tool_name in cargo rustc cc gcc ld as ar; do
  tool_path="$(command -v "$tool_name" || true)"
  if [[ -n "$tool_path" ]]; then ln -s "$tool_path" "$pkg_tmp/bin/$tool_name"; fi
done
for tool_name in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool_name" > "$pkg_tmp/bin/$tool_name"
  chmod +x "$pkg_tmp/bin/$tool_name"
done
pkg_dirs=("$pkg_tmp"/src/ricemath-phys-stats-*)
pkg_log="$pkg_tmp/test.log"
pkg_status=0
(cd "${pkg_dirs[0]}" && PATH="$pkg_tmp/bin" HOME="$HOME" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" CARGO_TARGET_DIR="$ROOT_GATE/target/package-test" cargo test --offline) > "$pkg_log" 2>&1 || pkg_status=$?
if [[ $pkg_status -ne 0 ]]; then cat "$pkg_log"; fi
pkg_total=0
while IFS= read -r pkg_line; do
  if [[ "$pkg_line" =~ ^test\ result:\ ok\.\ ([0-9]+)\ passed ]]; then pkg_total=$((pkg_total + BASH_REMATCH[1])); fi
done < "$pkg_log"
rm -f "$pkg_tmp/bin/"* "$pkg_tmp/test.log"
rm -rf "$pkg_tmp/src"
rmdir "$pkg_tmp/bin" "$pkg_tmp"
[[ $pkg_status -eq 0 ]] || fail "tests of the unpacked package failed (exit $pkg_status)"
echo "unpacked package: $pkg_total tests passed"
[[ $pkg_total -gt 0 ]] || fail "the unpacked package ran 0 tests"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "user text: no plan row, no task name in the pages, the citations and the doc comments"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "user pages: function sections, plain words, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "bibliography register: entries, method sections, gap list, written files (standard-library check)"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check

step "public function rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "exact numbers: no rounded decimal literal in the files of tools/exact_scope.txt"
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py

step "vendored ricemath-core matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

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

step "benchmark document and README regression tests"
cargo test --offline --locked $J --bench batch --bench plain_calls

step "cargo test --features simd (AVX2 kernels, forced scalar kernel)"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd

step "aarch64 NEON kernels (clippy, batch tests under qemu-aarch64)"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
  cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }; }

step "Go: build, vet, standard library only (go/)"
if have_go "build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  for copy in go/testdata/fixtures/*; do
    name=${copy##*/}
    cmp -s "$copy" "tests/fixtures/$name" || fail "fixture differs: tests/fixtures/$name and $copy"
  done
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "formatters"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "static analysis"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "Go: the module alone (a copy of go/ outside the repository)"
if have_go "the module alone"; then
  tmp=$(mktemp -d)
  git archive --format=tar HEAD go > "$tmp/go.tar"
  tar -xf "$tmp/go.tar" -C "$tmp"
  (
    cd "$tmp/go"
    unset RICEMATH_REPO_TESTS
    export CGO_ENABLED=0
    test "$(go list -m)" = ricemath.com/phys-stats
    go build ./...
    go vet ./...
    go test -count=1 ./...
    go mod tidy -diff
  )
  rm -rf "$tmp"
fi

# Ada (ada/): every step prints one SKIPPED line when its tool is missing. Objects go to target/ada.
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
ADA_OBJ="$PWD/target/ada"
# The gnatcheck wrapper is not on the default PATH; put it first when its folder exists.
[[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]] && export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
have_ada() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed; $2"; return 1; }; }

step "Ada: build with warnings as errors (ada/)"
if have_ada gprbuild "build"; then
  gprbuild -q -P ada/ricemath_phys_stats.gpr -XADA_OBJ_DIR="$ADA_OBJ"
fi

step "Ada: gnatformat --check"
if have_ada gnatformat "format check"; then
  gnatformat --check -P ada/ricemath_phys_stats.gpr -XADA_OBJ_DIR="$ADA_OBJ"
  gnatformat --check -P ada/tests/ricemath_phys_stats_tests.gpr -XADA_OBJ_DIR="$ADA_OBJ"
fi

step "Ada: gnatcheck"
if have_ada gnatcheck "rules check"; then
  gnatcheck_out="$ADA_OBJ/lib/gnatcheck.out"
  rm -f "$gnatcheck_out"
  if ! gnatcheck_log="$(gnatcheck -q -P ada/ricemath_phys_stats.gpr -XADA_OBJ_DIR="$ADA_OBJ" -rules -from="$PWD/ada/gnatcheck.rules" 2>&1)"; then
    # gnatcheck -q prints no finding; its findings are in the report file of the object folder.
    if [[ -f "$gnatcheck_out" ]] && grep -E '[^[:space:]]+\.(ads|adb|ada):[0-9]+:[0-9]+' "$gnatcheck_out"; then
      printf 'gate: findings of gnatcheck in %s are listed above\n' "$gnatcheck_out"
    else
      printf 'gate: no finding with file, line and column in %s\n' "$gnatcheck_out" >&2
      printf 'gate: output of gnatcheck:\n%s\n' "${gnatcheck_log:-(empty)}" >&2
    fi
    fail "gnatcheck found rule violations; the findings are listed above"
  fi
fi

step "Ada: gnatprove level 2 (silver) on the SPARK units"
if have_ada gnatprove "proof"; then
  gnatprove -P ada/ricemath_phys_stats.gpr -XADA_OBJ_DIR="$ADA_OBJ" --level=2 --mode=all -j2
fi

step "Ada: AUnit tests (Float and Long_Float)"
if have_ada gprbuild "tests"; then
  if [[ ! -f /usr/share/gpr/aunit.gpr && -z "${ADA_AUNIT:-}" ]]; then
    fail "AUnit is not installed (no /usr/share/gpr/aunit.gpr); the Ada tests cannot be built"
  fi
  gprbuild -q -P ada/tests/ricemath_phys_stats_tests.gpr -XADA_OBJ_DIR="$ADA_OBJ"
  "$ADA_OBJ/tests/run_tests"
fi
[[ -z "$(find ada \( -name "*.o" -o -name "*.ali" -o -name obj -o -name alire \) -print -quit)" ]] || fail "the Ada build left files under ada/"

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_keep.py --check
python3 -I tools/gen_keep.py --self-test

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

step "C library: optional uncertainty header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_phys_stats_capi.so | awk '$3 ~ /^rm_phys_stats_/ {print $3}' | sort > target/capi/exported-u.txt
sed -nE 's/^[^#]* (\*?)(rm_phys_stats_[a-zA-Z0-9_]+)\(.*/\2/p' capi/include/ricemath_phys_stats_uncertain.h | sort > target/capi/declared-u.txt
diff -u target/capi/declared-u.txt target/capi/exported-u.txt

step "C library: optional header is valid C99 and C++11 in either order, layout and notes"
printf '#include "ricemath_phys_stats_uncertain.h"\n' > target/capi/header-u.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header-u.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -x c++ -fsyntax-only target/capi/header-u.c
for order in "" "-DSECOND_FIRST"; do
  cc -std=c99 -Wall -Wextra -Werror -pedantic $order -I capi/include -I capi/tests capi/tests/uncertain_abi.c target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm -o target/capi/uncertain-abi
  target/capi/uncertain-abi
  c++ -std=c++11 -Wall -Wextra -Werror -pedantic $order -I capi/include -I capi/tests -x c++ -fsyntax-only capi/tests/uncertain_abi.c
done

step "C library: C99 smoke test, static and shared library"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c -L target/release -lricemath_phys_stats_capi -Wl,-rpath,"$PWD/target/release" -o target/capi/smoke-shared
target/capi/smoke-shared
cc -std=c99 -Wall -Wextra -Werror -pedantic -DOVERFLOW=3 -DUNDERFLOW=4 -DDOMAIN=1 -I capi/include capi/tests/smoke.c target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm -o target/capi/smoke-predefined
target/capi/smoke-predefined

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

step "R: build, install and test the package of r/"
gate_path="$PATH" PATH="$HOME/.local/rlang/bin:$PATH" # this R has testthat
require_tool R && require_tool Rscript
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
mkdir -p target/r/lib
(cd target/r && R CMD build ../../r)
RICEMATH_PHYSSTATS_ROOT="$PWD" R CMD INSTALL --library=target/r/lib target/r/physstats_*.tar.gz
R_LIBS="$PWD/target/r/lib" RICEMATH_PHYSSTATS_ROOT="$PWD" Rscript -e 'library(testthat); library(physstats); test_dir("r/tests/testthat", package = "physstats", load_package = "installed", stop_on_failure = TRUE)'
PATH="$gate_path"

step "Fortran: module and test dispatch are generated from the header (fortran/)"
python3 -I fortran/generate.py --check

step "Fortran: build with warnings as errors, fixture replay, example output as in the README"
require_tool gfortran
require_tool fpm
FORTRAN_FLAGS="-Wall -Wextra -Werror -Wno-compare-reals"
FORTRAN_LINK="-L$PWD/target/release -Wl,-rpath,$PWD/target/release"
(cd fortran && fpm test --flag "$FORTRAN_FLAGS" --link-flag "$FORTRAN_LINK")
mkdir -p target/fortran
(cd fortran && fpm run --example example --flag "$FORTRAN_FLAGS" --link-flag "$FORTRAN_LINK") > target/fortran/run.txt
sed -n '/^z = /p; /^invalid_input /p' target/fortran/run.txt > target/fortran/output.txt
awk '
  $0 == "<!-- expected output of fortran/example/example.f90 -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' fortran/README.md > target/fortran/expected.txt
test -s target/fortran/expected.txt
diff -u target/fortran/expected.txt target/fortran/output.txt

step "COBOL: copybooks and the test dispatch are generated from the header (cobol/)"
python3 -I cobol/generate.py --check
python3 -I tools/gen_cobol_uncertain_docs.py --check

step "COBOL: every function with an uncertainty form has a -U entry (coverage test)"
PYTHONDONTWRITEBYTECODE=1 python3 -m pytest -q -p no:cacheprovider tests/test_bdd_cobol_uncertain_coverage.py

step "COBOL: GnuCOBOL 3 or later, fixture replay, example output as in the README"
require_tool cobc
cobc_text=$(cobc --version)
cobc_re='GnuCOBOL\) ([0-9]+)'
if [[ ! "$cobc_text" =~ $cobc_re ]]; then
  fail "cobc is not GnuCOBOL 3 or later"
fi
if [[ "${BASH_REMATCH[1]}" -lt 3 ]]; then
  fail "cobc is not GnuCOBOL 3 or later (${BASH_REMATCH[1]})"
fi
mkdir -p target/cobol
COBOL_LIB="$PWD/target/release"
cobc -x -free -fstatic-call -I cobol/copybooks -I cobol/test \
  cobol/test/replay.cob cobol/test/shim.c \
  -o target/cobol/replay \
  -L "$COBOL_LIB" -lricemath_phys_stats_capi -Q "-Wl,-rpath,$COBOL_LIB"
target/cobol/replay
cobc -x -free -fstatic-call -I cobol/copybooks \
  cobol/example/example.cob \
  -o target/cobol/example \
  -L "$COBOL_LIB" -lricemath_phys_stats_capi -Q "-Wl,-rpath,$COBOL_LIB"
target/cobol/example > target/cobol/example.txt
awk '
  $0 == "<!-- expected output of cobol/example/example.cob -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > target/cobol/expected.txt
test -s target/cobol/expected.txt
diff -u target/cobol/expected.txt target/cobol/example.txt
cobc -x -free -fstatic-call -I cobol/copybooks \
  cobol/example/uncertain.cob \
  -o target/cobol/uncertain \
  -L "$COBOL_LIB" -lricemath_phys_stats_capi -Q "-Wl,-rpath,$COBOL_LIB"
target/cobol/uncertain > target/cobol/uncertain.txt
awk '
  $0 == "<!-- expected output of cobol/example/uncertain.cob -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > target/cobol/uncertain-expected.txt
test -s target/cobol/uncertain-expected.txt
diff -u target/cobol/uncertain-expected.txt target/cobol/uncertain.txt

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-phys-stats-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-phys-stats-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node wasm/tests/z_bi_fc_gauss.mjs target/wasm/ricemath_phys_stats_wasm.wasm
node wasm/tests/count_ratio.mjs target/wasm/ricemath_phys_stats_wasm.wasm
node --test wasm/tests/readme.mjs
node --test wasm/tests/measured.mjs target/wasm/ricemath_phys_stats_wasm.wasm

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

step "Python: package name prefix is pyrmath"
# The two halves of each old prefix are split so that this file does not name the prefix itself.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python

step "Python: pyo3 extension module builds on its own (python/pyo3, own Cargo.lock)"
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
cargo clippy --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml -- -D warnings
cargo fmt --manifest-path python/pyo3/Cargo.toml --check

step "Python: public names of pyrmathphysstats have complete types (pyright --verifytypes, 100 percent)"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathphysstats --ignoreexternal

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-phys-stats-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" RICEMATH_PHYS_STATS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: maturin wheel (pyo3 module and ctypes layer), install, import and replay"
if command -v maturin >/dev/null 2>&1; then
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  rm -rf target/wheels target/wheel-venv target/wheel-run
  # Run in python/ so that maturin reads python/pyproject.toml; offline and locked like the rest.
  (cd python && maturin build --quiet --release --offline --locked --compatibility linux -i python3 \
    --out "$OLDPWD/target/wheels")
  mapfile -t WHEELS < <(find target/wheels -maxdepth 1 -name 'pyrmathphysstats-*.whl' | sort)
  [[ ${#WHEELS[@]} -eq 1 ]] || fail "expected exactly one pyrmathphysstats wheel, found ${#WHEELS[@]}"
  WHEEL="$PWD/${WHEELS[0]}"
  [[ "$(basename "$WHEEL")" == pyrmathphysstats-0.1.2-cp311-abi3-*.whl ]] || fail "unexpected wheel name: $WHEEL"
  python3 -m venv --without-pip --system-site-packages target/wheel-venv
  WHEEL_PY="$PWD/target/wheel-venv/bin/python"
  "$WHEEL_PY" -m pip install -q --no-deps --no-index "$WHEEL"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_PHYS_STATS_LIB PYTHONPATH
    location=$("$WHEEL_PY" -c 'import pyrmathphysstats._native_pyo3 as m; print(m.__file__)')
    [[ "$location" == */target/wheel-venv/*/pyrmathphysstats/_native_pyo3.abi3.so ]] \
      || fail "pyrmathphysstats._native_pyo3 imported from $location, not the venv"
    # importlib mode keeps pytest from adding the checkout's python/ folder to sys.path.
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_PHYS_STATS_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      PYRMATHPHYSSTATS_WHEEL="$WHEEL" \
      "$WHEEL_PY" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
      "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
  )
else
  echo "SKIPPED: maturin is not installed"
fi

step "Python: source package holds the Rust sources and no built library; install it with no C library"
if command -v maturin >/dev/null 2>&1; then
  rm -rf target/sdist-out
  python3 -I - <<'PY_CLEAN_LICENSE_COPIES'
from pathlib import Path

for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    copied = Path("python") / name
    if copied.is_file():
        copied.unlink()
PY_CLEAN_LICENSE_COPIES
  (cd python && maturin sdist --out "$OLDPWD/target/sdist-out")
  python3 -I - <<'PYSDIST'
import re
import tarfile
from pathlib import Path

archives = sorted(Path("target/sdist-out").glob("pyrmathphysstats-*.tar.gz"))
assert len(archives) == 1, f"expected one source package, found {archives}"
with tarfile.open(archives[0]) as tar:
    names = [m.name.split("/", 1)[1] for m in tar.getmembers() if "/" in m.name]
for needed in ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
               "python/pyo3/Cargo.toml", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
               "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    assert needed in names, f"source package lacks {needed}"
bad = [n for n in names if re.search(r"\.(so|dylib|dll|a|lib|pyd)$", n)]
assert not bad, f"source package holds built files: {bad}"
PYSDIST
  start=$SECONDS
  env -u RICEMATH_PHYS_STATS_LIB -u PYTHONPATH bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
  (( SECONDS - start < 120 )) || fail "the source package install check took $((SECONDS - start)) seconds (limit 120)"
  (cd python/pyo3 && cargo check --offline --locked --quiet --no-default-features --features free-threaded)
else
  echo "SKIPPED: maturin is not installed"
fi

mapfile -d '' PERL_FILES < <(/usr/bin/find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -print0 | sort -z)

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

step "Perl: standalone CPAN tarball outside the repository"
python3 -I <<'PY_PERL_DIST'
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

library = next((path.resolve() for name in (
    "libricemath_phys_stats_capi.so", "libricemath_phys_stats_capi.dylib",
    "ricemath_phys_stats_capi.dll", "libricemath_phys_stats_capi.dll",
) if (path := Path("target/release") / name).is_file()), None)
if library is None:
    raise SystemExit("gate: ERROR: native library missing for standalone Perl test")
env = os.environ.copy()
for key in tuple(env):
    if key.startswith("RICEMATH_") and key.endswith("_RESULTS"):
        del env[key]
env["RICEMATH_PHYSSTATS_LIB"] = str(library)
with tempfile.TemporaryDirectory(prefix="physstats-cpan-") as scratch:
    source = Path(scratch) / "source"
    shutil.copytree("perl", source)
    for command in (["perl", "Makefile.PL"], ["make", "distcheck"], ["make", "dist"]):
        subprocess.run(command, cwd=source, env=env, check=True, timeout=50)
    archive = source / "Math-RiceMath-PhysStats-v0.1.2.tar.gz"
    unpacked = Path(scratch) / "unpacked"
    unpacked.mkdir()
    subprocess.run(["tar", "-xzf", str(archive), "-C", str(unpacked)],
                   check=True, timeout=10)
    dist = unpacked / "Math-RiceMath-PhysStats-v0.1.2"
    for command in (["perl", "Makefile.PL"], ["make", "test"]):
        subprocess.run(command, cwd=dist, env=env, check=True, timeout=50)
    bare_env = env.copy()
    bare_env.pop("RICEMATH_PHYSSTATS_LIB", None)
    bare_env.pop("RICEMATH_PHYS_STATS_LIB", None)
    subprocess.run(["make", "test"], cwd=dist, env=bare_env, check=True, timeout=50)
PY_PERL_DIST

step "MATLAB: generated files match the C header"
MATLAB_START=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
printf "MATLAB generation: %s seconds\n" "$((SECONDS - MATLAB_START))"
MATLAB_LINT_START=$SECONDS
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
while IFS= read -r -d '' f; do
  perl -ne '
    if ((/mh:ignore_style/ && !/mh:ignore_style -- \S/)
        || (/pragma Justify/ && !/pragma Justify\(mh_metric, "[^"]+", "[^"\s][^"]*"\);/)) {
      die "$ARGV:$.: MATLAB lint exception needs a reason\n";
    }
  ' "$f"
done < <(find matlab -name '*.m' -print0)
if have mh_style; then mh_style matlab/; fi
if have mh_lint; then mh_lint matlab/; fi
if have mh_metric; then mh_metric --ci matlab/; fi
printf "MATLAB miss_hit: %s seconds\n" "$((SECONDS - MATLAB_LINT_START))"
MATLAB_C_START=$SECONDS
step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  MATLAB_SYS=$(mkoctfile -p OCTINCLUDEDIR)
  MATLAB_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
  if have gcc; then gcc -std=c99 $MATLAB_WARN $MATLAB_INC -isystem "$MATLAB_SYS" -c matlab/src/mex_core.c -o /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_SYS"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC --include="$MATLAB_SYS/mex.h" matlab/src/mex_core.c; fi
fi
printf "MATLAB C lint: %s seconds\n" "$((SECONDS - MATLAB_C_START))"
MATLAB_TEST_START=$SECONDS
step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-phys-stats-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_physstats_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-phys-stats-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_PHYS_STATS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
printf "MATLAB build/tests: %s seconds\n" "$((SECONDS - MATLAB_TEST_START))"
printf 'MATLAB steps: %s seconds\n' "$((SECONDS - MATLAB_START))"

EXCEL_START=$SECONDS
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
xhave() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && xhave node; then node excel/tools/addin.mjs functions-json --check; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi
step "Excel: tsc --strict --noEmit"
if xhave tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --target ES2022 --module ESNext --moduleResolution Bundler --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else echo "SKIPPED: @types/node is not installed"; fi
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
EXCEL_TS=$(find excel \( -name '*.ts' -o -name '*.mjs' \) | sort)
for f in $EXCEL_TS; do
  perl -ne 'if (/eslint-disable/ && !/eslint-disable-next-line [@\w\/-]+ -- \S/) { die "$ARGV:$.: eslint-disable needs a rule and a reason\n"; }' "$f"
done
if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ] && xhave eslint; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else echo "SKIPPED: eslint with typescript-eslint is not installed"; fi
if xhave prettier; then prettier --config excel/package.json --check excel; fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ] && xhave node; then node excel/tools/addin.mjs check-manifest; else echo "SKIPPED: excel/manifest.xml does not exist yet"; fi
step "Excel: custom functions under Node over the wasm module"
if xhave node && [ -f target/wasm/ricemath_phys_stats_wasm.wasm ]; then
  RICEMATH_PHYS_STATS_WASM="$PWD/target/wasm/ricemath_phys_stats_wasm.wasm" RICEMATH_PHYS_STATS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
else echo "SKIPPED: node or the wasm target is missing"; fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && xhave tsc; then node excel/tools/addin.mjs build target/excel/dist; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - EXCEL_START))"

XLL_START=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  command -v "$XLL_CC" >/dev/null 2>&1 || { echo "SKIPPED: $XLL_CC is not installed"; return 1; }
  rustup target list --installed | grep -qx "$XLL_TARGET" || { echo "SKIPPED: Rust target $XLL_TARGET is not installed"; return 1; }
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-phys-stats-capi
fi
printf 'XLL static library: %s seconds\n' "$((SECONDS - XLL_START))"
XLL_PHASE=$SECONDS
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-phys-stats-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1) || { printf '%s\n' "$XLL_NATIVE_OUTPUT"; exit 1; }
  NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_phys_stats_capi.a"
  # Thread-local UDF results need GCC support; keep it inside the XLL.
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_physstats.xll
  $XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
  # The unwind table of the full API makes the raw dump larger than the checker's buffer.
  # Give the checker the dump without that table; the import list is unchanged.
  XLL_OBJDUMP=$(command -v x86_64-w64-mingw32-objdump)
  XLL_OBJDUMP_DIR=$(mktemp -d)
  {
    printf '#!/bin/sh\n'
    printf '%s "$@" | sed "/^The Function Table/,\\$d"\n' "$XLL_OBJDUMP"
  } > "$XLL_OBJDUMP_DIR/x86_64-w64-mingw32-objdump"
  chmod +x "$XLL_OBJDUMP_DIR/x86_64-w64-mingw32-objdump"
  PATH="$XLL_OBJDUMP_DIR:$PATH" node excel-xll/tests/check-imports.mjs target/xll/ricemath_physstats.xll
  rm -r "$XLL_OBJDUMP_DIR"
fi
printf 'XLL cross build: %s seconds\n' "$((SECONDS - XLL_PHASE))"
XLL_PHASE=$SECONDS
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_SYS=$($XLL_CC -print-file-name=libkernel32.a)
  XLL_SYS=$(cd "$(dirname "$XLL_SYS")/../include" && pwd)
  if xhave clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS"
  fi
  if xhave cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
printf 'XLL C lint: %s seconds\n' "$((SECONDS - XLL_PHASE))"
XLL_PHASE=$SECONDS
step "XLL: UDF harness under wine"
if xll_ready && xhave wine; then
  cargo run --offline --locked $J --quiet -p ricemath-phys-stats-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_physstats.xll target/xll/fixture_results.tsv tests/fixtures
fi
printf 'XLL wine harness: %s seconds\n' "$((SECONDS - XLL_PHASE))"
printf 'XLL steps: %s seconds\n' "$((SECONDS - XLL_START))"

JAVA_START=$SECONDS
step "Java: required JDK tools, release 22 compilation and strict Javadoc"
for tool in javac java javadoc jar; do require_tool "$tool"; done
mkdir -p target/java/classes target/java/tests target/java/example
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/physstats/*.java
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/tests java/src/test/java/com/ricemath/physstats/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/doc java/src/main/java/com/ricemath/physstats/*.java
step "Java: POM metadata, bundled jar and replay without a library override"
java -cp target/java/tests com.ricemath.physstats.PackagingTest
java -cp target/java/classes:target/java/tests com.ricemath.physstats.MeasuredTest
java --enable-native-access=ALL-UNNAMED -Dricemath.phys-stats.lib="$PWD/target/release/libricemath_phys_stats_capi.so" -cp target/java/classes:target/java/tests com.ricemath.physstats.ZBiFcGaussTest
node --test java/packaging.test.mjs
case "$(uname -s)" in
  Linux) java_os=linux; java_file=libricemath_phys_stats_capi.so ;;
  Darwin) java_os=macos; java_file=libricemath_phys_stats_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) java_os=windows; java_file=ricemath_phys_stats_capi.dll ;;
  *) fail "unsupported Java jar platform: $(uname -s)" ;;
esac
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  aarch64|arm64) java_arch=aarch64 ;;
  *) fail "unsupported Java jar architecture: $(uname -m)" ;;
esac
java_native="target/java/resources/native/$java_os-$java_arch"
mkdir -p "$java_native" target/java/resources/META-INF
cp "target/release/$java_file" "$java_native/"
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/resources/META-INF/
jar --create --file target/java/ricemath-phys-stats.jar -C target/java/classes . -C target/java/resources .
# Class files alone keep the legacy loader failure probes independent of the bundled jar.
java --enable-native-access=ALL-UNNAMED -cp target/java/classes:target/java/tests com.ricemath.physstats.LoaderTest "$PWD/target/release/$java_file"
java --enable-native-access=ALL-UNNAMED -Dricemath.phys-stats.lib="$PWD/target/release/$java_file" -cp target/java/classes:target/java/tests com.ricemath.physstats.UncertainTest tests/data/uncertain_reference.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.phys-stats.lib="$PWD/target/release/$java_file" -cp target/java/classes:target/java/tests com.ricemath.physstats.CompatibilityTest
PYTHONDONTWRITEBYTECODE=1 python3 -m pytest -q -p no:cacheprovider tests/test_bdd_physstats_java_compatibility.py
env -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS -u RICEMATH_PHYS_STATS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath-phys-stats.jar:target/java/tests com.ricemath.physstats.BindingTest
env -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS -u RICEMATH_PHYS_STATS_LIB java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath-phys-stats.jar:target/java/tests com.ricemath.physstats.LoaderTest --bundled
step "Java: user example matches the page"
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-phys-stats.jar -d target/java/example java/examples/Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.phys-stats.lib="$PWD/target/release/libricemath_phys_stats_capi.so" -cp target/java/ricemath-phys-stats.jar:target/java/example Example > target/java/example-output.txt
python3 - <<'PYJAVA'
from pathlib import Path
import re
page = Path("java/README.md").read_text()
example = Path("java/examples/Example.java").read_text().strip()
assert example in page, "Java example source differs from the page"
expected = re.search(r"```output\n(.*?)\n```", page, re.DOTALL)
assert expected is not None, "Java example output missing"
assert expected[1] + "\n" == Path("target/java/example-output.txt").read_text(), "Java example output differs from the page"
PYJAVA
printf 'Java steps: %s seconds\n' "$((SECONDS - JAVA_START))"

CSHARP_START=$SECONDS
step "C#: required dotnet tool, strict build without a package source, format check"
require_tool dotnet
mkdir -p target/csharp/no-source
for csharp_project in src/RiceMath.PhysStats.csproj tests/RiceMath.PhysStats.Tests.csproj examples/Example.csproj; do
  dotnet restore --source "$PWD/target/csharp/no-source" "csharp/$csharp_project" --verbosity quiet
  dotnet build --no-restore -warnaserror --nologo --verbosity quiet "csharp/$csharp_project"
  dotnet format --verify-no-changes --no-restore "csharp/$csharp_project"
done
case "$(uname -s)" in
  Linux) csharp_file=libricemath_phys_stats_capi.so ;;
  Darwin) csharp_file=libricemath_phys_stats_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) csharp_file=ricemath_phys_stats_capi.dll ;;
  *) fail "unsupported C# platform: $(uname -s)" ;;
esac
step "C#: replay, coverage, error, loader and thread tests"
RICEMATH_PHYS_STATS_LIB="$PWD/target/release/$csharp_file" dotnet target/csharp/bin/RiceMath.PhysStats.Tests/Debug/net10.0/RiceMath.PhysStats.Tests.dll
step "C#: user example matches the page"
RICEMATH_PHYS_STATS_LIB="$PWD/target/release/$csharp_file" dotnet target/csharp/bin/Example/Debug/net10.0/Example.dll > target/csharp/example-output.txt
python3 - <<'PYCS'
from pathlib import Path
import re
page = Path("csharp/README.md").read_text()
example = Path("csharp/examples/Example.cs").read_text().strip()
assert example in page, "C# example source differs from the page"
expected = re.search(r"```output\n(.*?)\n```", page, re.DOTALL)
assert expected is not None, "C# example output missing"
assert expected[1] + "\n" == Path("target/csharp/example-output.txt").read_text(), "C# example output differs from the page"
PYCS
step "C#: pack the NuGet package for this platform and replay it from a local folder"
case "$(uname -m)" in
  x86_64|AMD64) csharp_arch=x64 ;;
  aarch64|arm64) csharp_arch=arm64 ;;
  *) fail "unsupported C# architecture: $(uname -m)" ;;
esac
case "$(uname -s)" in
  Linux) csharp_rid="linux-$csharp_arch" ;;
  Darwin) csharp_rid="osx-$csharp_arch" ;;
  *) csharp_rid="win-$csharp_arch" ;;
esac
cargo_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf target/csharp/pack target/csharp/native target/csharp/packages
mkdir -p "target/csharp/native/$csharp_rid/native"
cp "target/release/$csharp_file" "target/csharp/native/$csharp_rid/native/$csharp_file"
dotnet pack --no-restore --nologo --verbosity quiet -p:NativeDir="$PWD/target/csharp/native" csharp/src/RiceMath.PhysStats.csproj
csharp_package="target/csharp/pack/RiceMath.PhysStats.$cargo_version.nupkg"
test -f "$csharp_package" || fail "C# package version differs from Cargo.toml: $csharp_package is missing"
python3 -I - "$csharp_package" "$csharp_rid" "$csharp_file" "$cargo_version" <<'PYPACK'
import re
import sys
import zipfile

package, rid, native, version = sys.argv[1:5]
with zipfile.ZipFile(package) as nupkg:
    names = nupkg.namelist()
    nuspec = nupkg.read("RiceMath.PhysStats.nuspec").decode()
    assert f"runtimes/{rid}/native/{native}" in names, "native library missing from the package"
    assert "README.md" in names, "readme missing from the package"
    assert "lib/net10.0/RiceMath.PhysStats.xml" in names, "XML documentation missing from the package"
for tag, want in [("version", version), ("id", "RiceMath.PhysStats"), ("readme", "README.md")]:
    got = re.search(rf"<{tag}>([^<]*)</{tag}>", nuspec)
    assert got and got[1] == want, f"nuspec {tag} is not {want}"
assert re.search(r'<license type="expression">MIT OR Apache-2.0</license>', nuspec), "licence missing"
assert re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-phys-stats"', nuspec), "repository missing"
assert "<dependency " not in nuspec, "the package has a dependency"
PYPACK
csharp_feed="$PWD/target/csharp/pack"
dotnet restore --packages "$PWD/target/csharp/packages" -p:PackageFeed="$csharp_feed" -p:PackageVersion="$cargo_version" csharp/tests/RiceMath.PhysStats.Tests.csproj --verbosity quiet
dotnet build --no-restore -warnaserror --nologo --verbosity quiet -p:PackageFeed="$csharp_feed" -p:PackageVersion="$cargo_version" csharp/tests/RiceMath.PhysStats.Tests.csproj
env -u RICEMATH_PHYS_STATS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH dotnet target/csharp/bin/RiceMath.PhysStats.Tests-package/Debug/net10.0/RiceMath.PhysStats.Tests.dll
step "C#: nuget.yml publishes only on a v* tag, pins every action and calls no workflow of another repository"
python3 -I - <<'PYNUGET'
import re
from pathlib import Path

text = Path(".github/workflows/nuget.yml").read_text()
assert re.search(r"tags: \['v\*'\]", text), "nuget.yml must start on v* tags"
assert text.count("tags:") == 1, "nuget.yml has more than one tag filter"
assert "environment: nuget" in text, "nuget.yml must publish from the environment nuget"
publish = text.split("\n  publish:", 1)[1]
assert "startsWith(github.ref, 'refs/tags/v')" in publish, "the publish job must need a v* tag"
assert "secrets.NUGET_API_KEY" in publish and "is not set" in publish, "the publish job must stop when its secret is not set"
assert "already on NuGet" in publish, "the publish job must skip a version that is on NuGet"
for number, line in enumerate(text.splitlines(), start=1):
    match = re.search(r"uses:\s*(\S+)", line)
    if match:
        assert "ricemath/" not in match[1] and ".github/workflows/" not in match[1], f"nuget.yml:{number}: workflow of another repository"
        assert re.fullmatch(r"[^@]+@[0-9a-f]{40}", match[1]), f"nuget.yml:{number}: action is not pinned to a full commit id"
PYNUGET
printf 'C# steps: %s seconds\n' "$((SECONDS - CSHARP_START))"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
