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
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
)
LABELS = (
    "**In plain words:**",
    "- **Call:**",
    "**Inputs:**",
    "**Result:**",
    "**Errors:**",
    "**Example:**",
    "**Method:**",
)
MAX_DESCRIPTION = 120
FUNCTION_COUNT = 35
MIN_EXAMPLES = 38
PAIR = re.compile(
    r"```python\n((?:(?!```).)*)```\n\nOutput:\n\n```text\n((?:(?!```).)*)```",
    flags=re.DOTALL,
)


def readme_text() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


def example_pairs(text: str) -> list[tuple[str, str]]:
    """Return each python block with the text block (its output) after it."""
    return PAIR.findall(text)


def run_example(code: str) -> subprocess.CompletedProcess[str]:
    """Run one example block in a fresh interpreter."""
    return subprocess.run(
        [sys.executable, "-"],
        input=code,
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=20,
    )


def test_readme_example_output() -> None:
    """Given the README examples, when each runs, then its output equals the block after it."""
    pairs = example_pairs(readme_text())
    require(len(pairs) >= MIN_EXAMPLES, f"README has too few example pairs: {len(pairs)}")
    for code, expected in pairs:
        result = run_example(code)
        require(result.stdout == expected, f"README example output differs: {result.stdout!r}")
        require(not result.stderr, f"Unexpected README example stderr: {result.stderr}")


def test_readme_has_a_section_for_each_function() -> None:
    """Given the README, when read, then each public function has a full section."""
    text = readme_text()
    stub = (ROOT / "python" / "pyrmathphysstats" / "__init__.pyi").read_text(encoding="utf-8")
    defs = re.findall(r"^def (\w+)\(", stub, flags=re.MULTILINE)
    names = list(
        dict.fromkeys(n for n in defs if not n.endswith("_f32")),
    )  # overloads repeat a name
    require(
        len(names) == FUNCTION_COUNT,
        f"Expected {FUNCTION_COUNT} functions in the stub: {len(names)}",
    )
    for name in names:
        pattern = rf"^### `{name}`\n(.*?)(?=^#{{2,3}} |\Z)"
        match = re.search(pattern, text, flags=re.MULTILINE | re.DOTALL)
        require(match is not None, f"README has no section for {name}")
        body = match.group(1) if match else ""
        missing = [label for label in LABELS if label not in body]
        require(not missing, f"Section {name} lacks {missing}")
        require(f"`{name}_f32`" in body, f"Section {name} does not name its _f32 form")
        require(f"](#{name})" in text, f"README index has no link to {name}")


def test_readme_sections_and_install() -> None:
    """Given the README, when read, then the title, sections and pip command are present."""
    text = readme_text()
    require(text.startswith("# pyrmathphysstats\n"), "README first line is not the package name")
    positions = [text.find(f"\n{section}\n") for section in SECTIONS]
    require(all(position >= 0 for position in positions), f"Missing section: {positions}")
    require(positions == sorted(positions), "README sections are not in the expected order")
    require("pip install pyrmathphysstats" in text, "README has no pip install command")
    require("<!-- user-page -->" in text, "README has no user-page line")
    require("justanyone.com" in text, "README has no footer")


def test_readme_links_are_absolute() -> None:
    """Given the README, when its links are read, then each is absolute or in the page."""
    links = re.findall(r"\]\(([^)]*)\)", readme_text())
    require(bool(links), "README has no links")
    relative = [link for link in links if not link.startswith(("https://", "#"))]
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
    match = re.search(r'^description = "(.*)"$', text, flags=re.MULTILINE)
    require(
        match is not None and len(match.group(1)) <= MAX_DESCRIPTION,
        "description is missing or too long",
    )
    require("\nkeywords = [" in text, "pyproject.toml has no keywords")
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        require(f'\n{key} = "https://' in text, f"pyproject.toml has no project url {key}")
