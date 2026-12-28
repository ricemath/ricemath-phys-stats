#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

echo "Visual Basic: build of the C library"
cargo build --release --offline --locked -p ricemath-phys-stats-capi
lib="$PWD/target/release/libricemath_phys_stats_capi.so"
[ -f "$lib" ] || { echo "Visual Basic: $lib was not built" >&2; exit 1; }

# The replay data are the committed files tests/fixtures/*.tsv and tests/data/*.tsv that the C# step reads.
mkdir -p target/vb target/vb/nosrc target/csharp/no-source
nosrc="$PWD/target/vb/nosrc"
for project in vb/tests/RiceMath.PhysStats.Vb.Tests.vbproj vb/example/Example.vbproj; do
  echo "Visual Basic: restore and build $project"
  dotnet restore "-p:RestoreSources=$nosrc" "$project" --verbosity quiet
  dotnet build -c Release -warnaserror --no-restore "-p:RestoreSources=$nosrc" --nologo --verbosity quiet "$project"
done

export RICEMATH_PHYS_STATS_LIB="$lib"
echo "Visual Basic: tests"
dotnet target/vb/bin/RiceMath.PhysStats.Vb.Tests/Release/net10.0/RiceMath.PhysStats.Vb.Tests.dll

echo "Visual Basic: the example matches the page"
dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example-output.txt
python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("vb/README.md").read_text()
example = Path("vb/example/Program.vb").read_text().strip()
assert example in page, "Visual Basic example source differs from the page"
expected = re.search(r"```output\n(.*?)\n```", page, re.DOTALL)
assert expected is not None, "Visual Basic example output missing"
got = Path("target/vb/example-output.txt").read_text()
assert expected[1] + "\n" == got, "Visual Basic example output differs from the page"
PY
echo "Visual Basic: all checks passed"
