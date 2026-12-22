# Copyright 2026 Kevin J. Rice
"""Keep the PyPI sidebar documents correct: files, links, project urls and examples."""

import math
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any

import pyrmathphysstats as stats
import pytest

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-phys-stats/blob/main/"
DOCS = ("docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md")
URLS = {
    "Install": DOCS[0],
    "Wheels": DOCS[1],
    "Python notes": DOCS[2],
    "Changelog": "CHANGELOG.md",
}
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def read(name: str) -> str:
    """Return the text of a repository file."""
    return (ROOT / name).read_text(encoding="utf-8")


def python_blocks() -> list[object]:
    """Return each runnable python block of the install guide and the notes."""
    blocks = []
    for name in (DOCS[0], DOCS[2]):
        found = re.findall(r"^```python\n(.*?)^```", read(name), flags=re.DOTALL | re.MULTILINE)
        blocks += [
            pytest.param(code, id=f"{name}-{number}")
            for number, code in enumerate(found)
            if code.splitlines()[0] != "# not run"
        ]
    return blocks


@pytest.mark.parametrize("name", DOCS)
def test_document_title_links_and_words(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no work text."""
    text = read(name)
    require(text.startswith("# "), f"{name} does not start with a title")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        if not link.startswith(("https://", "#")):
            target = (ROOT / name).parent / link.partition("#")[0]
            require(target.exists(), f"{name}: broken link {link}")
    found = [word for word in FORBIDDEN if word in text]
    require(not found, f"{name} has forbidden text: {found}")


def test_project_urls_and_readme_links() -> None:
    """Given pyproject.toml and the readme, when read, then they link the main branch."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    for key, name in URLS.items():
        require(urls.get(key) == BASE + name, f"wrong project url {key}: {urls.get(key)}")
        require((ROOT / name).is_file(), f"{name} is missing")
    text = read("python/README.md")
    guide = "docs/python.md"
    require(f"]({BASE}{guide})" in text, f"README does not link {guide}")


def test_install_guide_facts() -> None:
    """Given the install guide, when read, then it has the commands and the variable."""
    text = read(DOCS[0])
    gate = "maturin build --quiet --release --offline --locked --compatibility linux -i python3"
    require(gate in read("tools/gate.sh"), "the gate build command changed")
    for fact in (
        "pip install pyrmathphysstats",
        'requires-python = ">=3.11"',
        gate.replace(" --quiet", ""),
        "RICEMATH_PHYS_STATS_LIB",
        "LibraryNotFoundError",
        "source .venv/bin/activate",
        ".venv\\Scripts\\Activate.ps1",
    ):
        require(fact in text, f"install guide lacks {fact}")


def test_wheel_table_matches_the_workflow() -> None:
    """Given the platform table, when compared, then each listed platform has a build."""
    workflow = read(".github/workflows/wheels.yml")
    rows = re.findall(r"^\| (?:Linux|macOS|Windows).*`cp311-abi3`", read(DOCS[1]), re.MULTILINE)
    for row in rows:
        fields = [field.strip() for field in row.split("|")]
        system, cpu = fields[1:3]
        if system.startswith("Linux"):
            prefix = "musllinux_1_2" if "musl" in system else "manylinux2014"
            name = f"{prefix}_{cpu}"
        elif system == "macOS":
            name = f"macos-{cpu}"
        else:
            name = "windows-x64" if cpu == "AMD64" else f"windows-{cpu}"
        require(name in workflow, f"documented platform has no build: {row}")


@pytest.mark.parametrize("code", python_blocks())
def test_python_block_runs(code: str) -> None:
    """Given a python block, when it runs with the test environment, then it succeeds."""
    result = subprocess.run(
        [sys.executable, "-"],
        input=code,
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=20,
    )
    require(result.returncode == 0, result.stderr)


def test_notes_statements_hold() -> None:
    """Given the notes, when the package is called, then the stated behaviour occurs."""
    with pytest.raises(stats.InvalidInputError):
        stats.poisson_pmf(1, math.nan)
    bad_counts: tuple[Any, ...] = (math.nan, math.inf, 2.5, "2", [2])
    for count in bad_counts:
        with pytest.raises(ValueError, match="uint32"):
            stats.poisson_pmf(count, 1.0)
    require(stats.normal_sf(3) == pytest.approx(stats.normal_sf(3.0)), "int is not accepted")
    require((len(stats.__all__), len(stats.PART_TWO)) == (32, 28), "name lists differ")
    counts = stats.fc_acceptance(1.0, 2.0, 0.9)
    require(all(isinstance(value, int) for value in counts), f"not int counts: {counts}")
    require(isinstance(stats.discovery_count(3.2, 3.0), int), "discovery_count is not int")
