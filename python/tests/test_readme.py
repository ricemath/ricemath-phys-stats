# Copyright 2026 Kevin J. Rice
"""Keep the PyPI readme of the package correct: example output, links and words."""

import re
import subprocess
import sys
from pathlib import Path

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
PYPROJECT = ROOT / "python" / "pyproject.toml"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
SECTIONS = (
    "## Install",
    "## Example",
    "## What you can calculate",
    "## Errors and number types",
    "## Accuracy",
    "## Rust core",
    "## Licence",
)


def readme_text() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


def example_blocks(text: str) -> tuple[str, str]:
    """Return the first python block and the first text block after it."""
    match = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", text, flags=re.DOTALL)
    if match is None:
        message = "README has no python block followed by a text block"
        raise AssertionError(message)
    return match.group(1), match.group(2)


def test_readme_example_output() -> None:
    """Given the README example, when it runs, then its output equals the README block."""
    code, expected = example_blocks(readme_text())
    result = subprocess.run(
        [sys.executable, "-"],
        input=code,
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=20,
    )
    require(result.stdout == expected, f"README example output differs: {result.stdout!r}")
    require(not result.stderr, f"Unexpected README example stderr: {result.stderr}")


def test_readme_sections_and_install() -> None:
    """Given the README, when read, then the title, sections and pip command are present."""
    text = readme_text()
    require(text.startswith("# pyrmathphysstats\n"), "README first line is not the package name")
    positions = [text.find(f"\n{section}\n") for section in SECTIONS]
    require(all(position >= 0 for position in positions), f"Missing section: {positions}")
    require(positions == sorted(positions), "README sections are not in the expected order")
    require("pip install pyrmathphysstats" in text, "README has no pip install command")
    require("MIT OR Apache-2.0" in text, "README has no licence expression")


def test_readme_links_are_absolute() -> None:
    """Given the README, when its links are read, then each starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)", readme_text())
    require(bool(links), "README has no links")
    relative = [link for link in links if not link.startswith("https://")]
    require(not relative, f"README has links that are not absolute: {relative}")


def test_readme_has_no_repository_work_text() -> None:
    """Given the README, when searched, then no repository work text occurs."""
    text = readme_text()
    found = [word for word in FORBIDDEN if word in text]
    require(not found, f"README has forbidden text: {found}")


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the urls are set."""
    text = PYPROJECT.read_text(encoding="utf-8")
    require('readme = "README.md"' in text, "pyproject.toml readme is not README.md")
    require("text = " not in text, "pyproject.toml still has inline readme text")
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        require(f'\n{key} = "https://' in text, f"pyproject.toml has no project url {key}")
