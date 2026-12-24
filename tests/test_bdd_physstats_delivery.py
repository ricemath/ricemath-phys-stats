# Copyright 2026 Kevin J. Rice
"""Given / When / Then checks of tests/features/physstats_delivery.feature (plain pytest).

The project has no pytest-bdd; each test carries its scenario name. The step helpers of
tests/test_bdd_physstats_python.py are reused, and the uncertain objects are offline. The R
example runs in r/tests/testthat/test-delivery.R, which the gate runs after installing the package.
"""

import contextlib
import importlib
import io
import re
import runpy
import struct
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests"))
sys.path.insert(0, str(ROOT / "python"))
sys.path.insert(0, str(ROOT / "tools"))
stats = importlib.import_module("pyrmathphysstats")
base = importlib.import_module("test_bdd_physstats_python")

PAGES = ("python/README.md", "docs/python.md", "r/README.md")
MARKER = "## Numbers with uncertainty"
BLOCK = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
CALL = r"asimov_discovery_z\((?:M|m)easured\(10, 0\.5\), 100\)"


def split_page(path: str) -> tuple[str, str]:
    """Return the text before and the text from the uncertainty section."""
    head, marker, tail = (ROOT / path).read_text().partition(MARKER)
    assert marker, f"{path} has no uncertainty section"
    return head, marker + tail


def code_blocks(text: str, language: str) -> list[str]:
    """Return the code blocks of one language."""
    return [m.group(2) for m in BLOCK.finditer(text) if m.group(1) == language]


def test_plain_first_documentation() -> None:
    """Scenario: Plain-first documentation."""
    # Given the pages, When the order is checked, Then plain is first and the section pairs calls.
    for path in PAGES:
        head, section = split_page(path)
        first = (code_blocks(head, "python") + code_blocks(head, "r"))[0]
        assert "uncertain" not in first.lower(), path
        assert "keep their signatures" in " ".join(section.split()), path
    for path, language in (("python/README.md", "python"), ("r/README.md", "r")):
        code = code_blocks(split_page(path)[1], language)[0]
        plain = re.search(r"asimov_discovery_z\(10, 100\)", code)
        uncertain = re.search(CALL, code)
        assert plain is not None, path
        assert uncertain is not None, path
        assert plain.start() < uncertain.start(), path
    section = split_page("docs/python.md")[1]
    assert "stats.asimov_discovery_z(10, 100)" in section
    assert "stats.asimov_discovery_z(Measured(10, 0.5), 100)" in section


def test_executable_examples(tmp_path: Path) -> None:
    """Scenario: Executable examples."""
    # Given the documented example, When it runs, Then nominal bits match and std_dev matches.
    section = split_page("python/README.md")[1]
    script = tmp_path / "example.py"
    script.write_text(code_blocks(section, "python")[0])
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    assert out.getvalue().splitlines() == code_blocks(section, "text")[0].splitlines()
    grad = next(
        g
        for name, point, _, g in base.reference_rows()
        if name == "asimov_discovery_z" and point == [10.0, 100.0]
    )
    plain = stats.asimov_discovery_z(10, 100)
    got = stats.asimov_discovery_z(base.Lin(10.0, 0.5), 100.0)
    assert struct.pack("<d", got.nominal) == struct.pack("<d", plain)
    assert got.spread() == pytest.approx(abs(grad[0]) * 0.5, rel=1e-6)
    assert f"{abs(grad[0]) * 0.5:.6f}" == "0.048430"


def test_complete_binding_coverage() -> None:
    """Scenario: Complete binding coverage."""
    # Given the scope page, When bindings are checked, Then every in-scope function is covered.
    text = (ROOT / "docs/uncertainty-scope.md").read_text()
    names = re.findall(r"^\| `([a-z_0-9]+)` \| in scope \|", text, re.MULTILINE)
    readme = (ROOT / "python/README.md").read_text()
    r_readme = (ROOT / "r/README.md").read_text()
    r_source = (ROOT / "r/R/physstats.R").read_text()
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
    for absent in ("kotlin", "php", "swift", "vb"):
        assert not (ROOT / absent).exists(), absent


def test_generated_files_and_page_standards() -> None:
    """Scenario: Generated files and page standards."""
    # Given the final changes, When check_pages runs, Then it passes.
    check_pages = importlib.import_module("check_pages")
    assert check_pages.main() == 0
