"""Generate compatibility bits from the current crate, not accuracy reference values."""

import os
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main() -> None:
    """Compile the shared read-only snapshot routine and save its standard output."""
    subprocess.run(
        ["nice", "-n", "10", "cargo", "build", "--offline", "--locked", "-j", "2"],
        cwd=ROOT, check=True,
    )
    target = ROOT / "target/debug"
    library = target / "libricemath_phys_stats.rlib"
    dependencies = sorted({p.parent for p in target.rglob("liblibm-*.rlib")})
    source = (ROOT / "tests/plain_api_unchanged.rs").read_text()
    source = "\n".join(line for line in source.splitlines() if not line.startswith("//!"))
    source += '\nfn main() { use std::io::Write; std::io::stdout().write_all(snapshot().unwrap().as_bytes()).unwrap(); }\n'
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder)
        rust = path / "generate.rs"
        rust.write_text(source)
        command = ["nice", "-n", "10", "rustc", "--edition=2024", str(rust),
                   "--extern", f"ricemath_phys_stats={library}", "-o", str(path / "generate")]
        for dependency in dependencies:
            command += ["-L", f"dependency={dependency}"]
        subprocess.run(command, env=os.environ | {"CARGO_MANIFEST_DIR": str(ROOT)}, check=True)
        data = subprocess.check_output([str(path / "generate")], cwd=ROOT)
    output = ROOT / "tests/data/plain_api.txt"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_bytes(data)


if __name__ == "__main__":
    main()
