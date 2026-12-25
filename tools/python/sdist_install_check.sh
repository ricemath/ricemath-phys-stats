#!/usr/bin/env bash
# Copyright 2026 Kevin J. Rice
# Install the Python source package into a new virtual environment with no built C library,
# check that the ctypes layer loads the pyo3 module file, then run the replay test on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

[[ $# -eq 2 ]] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shopt -s nullglob
archives=("$sdist_dir"/pyrmathphysstats-*.tar.gz)
[[ ${#archives[@]} -eq 1 ]] || { echo "expected one pyrmathphysstats .tar.gz in $sdist_dir" >&2; exit 1; }
archive="${archives[0]}"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
unset RICEMATH_PHYS_STATS_LIB PYTHONPATH

python3 -m venv --system-site-packages "$tmp/venv"
py="$tmp/venv/bin/python"
[[ -x "$py" ]] || py="$tmp/venv/Scripts/python.exe"

if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install -q --no-deps --no-build-isolation "$archive"
else
  mkdir "$tmp/src"
  tar -xzf "$archive" -C "$tmp/src"
  (cd "$tmp/src"/pyrmathphysstats-* && maturin build --release --offline --out "$tmp/wheels")
  "$py" -m pip install -q --no-deps --no-index --find-links "$tmp/wheels" pyrmathphysstats
fi

site="$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
if [[ -e "$site/pyrmathphysstats/_lib" ]]; then
  echo "the installed source package holds _lib/" >&2
  exit 1
fi

mkdir "$tmp/run"
cd "$tmp/run"
"$py" -I - <<'PY'
import importlib.util
import pyrmathphysstats._native as native
origin = importlib.util.find_spec("pyrmathphysstats._native_pyo3").origin
assert native.LIB._name == origin, f"ctypes layer loaded {native.LIB._name}, not the module file {origin}"
print("ctypes layer loaded the module file:", origin)
PY
RICEMATH_PHYS_STATS_RESULTS="$results" PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
  "$root/python/tests/test_replay.py"
echo "sdist install check passed: $archive"
