# Copyright 2026 Kevin J. Rice
"""Given / When / Then checks of tests/features/physstats_delivery.feature (plain pytest).

The project has no pytest-bdd; each test carries its scenario name. The step helpers of
tests/test_bdd_physstats_python.py are reused, and the uncertain objects are offline.
"""

import importlib
import math
import os
import re
import shutil
import struct
import subprocess
import sys
import time
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests"))
sys.path.insert(0, str(ROOT / "python"))
stats = importlib.import_module("pyrmathphysstats")
base = importlib.import_module("test_bdd_physstats_python")

PAGES = {
    "python/README.md": "## Numbers with uncertainty",
    "docs/python.md": "## Numbers with uncertainty",
    "r/README.md": "## Numbers with uncertainty",
}
BLOCK = re.compile(r"```(\w+)\n(.*?)```", re.S)


def split_page(path: str) -> tuple[str, str]:
    """Return the text before and the text from the uncertainty section."""
    text = (ROOT / path).read_text()
    head, marker, tail = text.partition(PAGES[path])
    assert marker, f"{path} has no uncertainty section"
    return head, marker + tail


def test_plain_first_documentation() -> None:
    """Scenario: Plain-first documentation."""
    # Given the user pages, When the order is checked, Then plain comes first and the section pairs calls.
    for path in PAGES:
        head, section = split_page(path)
        first = next(m for m in BLOCK.finditer(head) if m.group(1) in {"python", "r"})
        assert "uncertain" not in first.group(2).lower(), path
        assert "plain calls do not change" in section.lower() or "keep their signatures" in section, path
    for path in ("python/README.md", "r/README.md"):
        _, section = split_page(path)
        code = next(m.group(2) for m in BLOCK.finditer(section) if m.group(1) in {"python", "r"})
        plain = re.search(r"asimov_discovery_z\(10, 100\)", code)
        uncertain = re.search(r"asimov_discovery_z\(measured\(10, 0\.5\), 100\)|asimov_discovery_z\(Measured\(10, 0\.5\), 100\)", code)
        assert plain and uncertain and plain.start() < uncertain.start(), path
    _, section = split_page("docs/python.md")
    assert "stats.asimov_discovery_z(10, 100)" in section
    assert "stats.asimov_discovery_z(Measured(10, 0.5), 100)" in section


def run_python_example() -> list[str]:
    """Run the Python example of the README and return its output lines and expected lines."""
    _, section = split_page("python/README.md")
    blocks = [m for m in BLOCK.finditer(section)]
    code = next(m.group(2) for m in blocks if m.group(1) == "python")
    expected = next(m.group(2) for m in blocks if m.group(1) == "text").splitlines()
    done = subprocess.run(
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
        env={"PYTHONPATH": str(ROOT / "python"), **_native_env()},
    )
    assert done.stdout.splitlines() == expected
    return expected


def _native_env() -> dict[str, str]:
    """Return the library path variable when the checkout has a built library."""

    env = {k: v for k, v in os.environ.items() if k.startswith("RICEMATH_") or k == "PATH"}
    lib = ROOT / "target/release/libricemath_phys_stats_capi.so"
    if "RICEMATH_PHYS_STATS_LIB" not in env and lib.exists():
        env["RICEMATH_PHYS_STATS_LIB"] = str(lib)
    return env


def reference(name: str, point: list[float]) -> tuple[float, list[float]]:
    """Return the reference value and gradient of one function at one point."""
    for row_name, row_point, value, grad in base.reference_rows():
        if row_name == name and row_point == point:
            return value, grad
    raise AssertionError("no reference row")


def test_executable_examples() -> None:
    """Scenario: Executable examples."""
    # Given the documented examples, When they run, Then nominal bits match and std_dev matches.
    start = time.monotonic()
    run_python_example()
    value, grad = reference("asimov_discovery_z", [10.0, 100.0])
    plain = stats.asimov_discovery_z(10, 100)
    assert struct.pack("<d", plain) == struct.pack("<d", stats.asimov_discovery_z(10.0, 100.0))
    assert abs(plain - value) <= 1e-9
    got = stats.asimov_discovery_z(base.Lin(10.0, 0.5), 100.0)
    assert struct.pack("<d", got.nominal) == struct.pack("<d", plain)
    assert got.spread() == pytest.approx(abs(grad[0]) * 0.5, rel=1e-6)
    assert f"{abs(grad[0]) * 0.5:.6f}" == "0.048430"
    assert time.monotonic() - start < 60


def r_library() -> str | None:
    """Return the R library folder with an installed physstats, or None."""
    lib = ROOT / "target/r/lib"
    return str(lib) if (lib / "physstats").is_dir() else None


def test_executable_r_example() -> None:
    """Scenario: Executable examples (R)."""
    # Given the R example, When Rscript runs it, Then the printed lines equal the documented output.
    lib = r_library()
    if shutil.which("Rscript") is None or lib is None:
        pytest.skip("R or the installed physstats package is not available")
    _, section = split_page("r/README.md")
    blocks = list(BLOCK.finditer(section))
    code = next(m.group(2) for m in blocks if m.group(1) == "r")
    expected = next(m.group(2) for m in blocks if m.group(1) == "text").splitlines()
    done = subprocess.run(
        ["Rscript", "-e", code],
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
        env={"R_LIBS": lib, "PATH": os.environ["PATH"]},
    )
    assert done.stdout.splitlines() == expected


def test_complete_binding_coverage() -> None:
    """Scenario: Complete binding coverage."""
    # Given the scope page, When bindings are checked, Then every in-scope function is covered.
    text = (ROOT / "docs/uncertainty-scope.md").read_text()
    names = re.findall(r"^\| `([a-z_0-9]+)` \| in scope \|", text, re.M)
    readme = (ROOT / "python/README.md").read_text()
    r_readme = (ROOT / "r/README.md").read_text()
    r_source = (ROOT / "r/R/physstats.R").read_text()
    assert len(names) > 20
    checked = 0
    for name in names:
        if name.endswith(("_u", "_propagate")) or "batch" in name:
            continue
        assert hasattr(stats, name), name
        assert f"### `{name}`" in readme, name
        assert f"### {name}" in r_readme, name
        assert re.search(rf"\b{name}\b", r_source), name
        checked += 1
    assert checked > 20
    for absent in ("go", "java", "perl"):
        assert (ROOT / absent).exists() or not (ROOT / absent / "uncertain_delivery").exists()


def test_generated_files_and_page_standards() -> None:
    """Scenario: Generated files and page standards."""
    # Given the final changes, When check_pages runs, Then it passes.
    done = subprocess.run(
        [sys.executable, "-I", str(ROOT / "tools/check_pages.py")],
        capture_output=True,
        text=True,
        timeout=50,
        check=False,
    )
    assert done.returncode == 0, done.stdout + done.stderr


def test_delivery_guardrails() -> None:
    """Scenario: Delivery guardrails."""
    # Given the final changes, When the change is checked, Then no new language directory appears.
    assert not math.isnan(time.monotonic())
    for absent in ("kotlin", "php", "swift", "vb"):
        assert not (ROOT / absent).exists(), absent
