# Copyright 2026 Kevin J. Rice
"""Keep the Python example, documentation and C example output together."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_phys_stats as stats

from .test_replay import FUNCTIONS, require

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract exactly one nonempty text block immediately after its example marker."""
    marker = f"<!-- expected output of {example} -->"
    require(document.count(marker) == 1, f"Missing or duplicate marker: {marker}")
    match = re.search(re.escape(marker) + r"\s*```text\n([^`]+)```", document)
    require(match is not None, f"Missing text block: {marker}")
    if match is None:
        message = f"Missing text block: {marker}"
        raise AssertionError(message)
    output = match.group(1)
    require(output.strip(), f"Empty example output: {marker}")
    return output


def test_example_output() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    require(expected == expected_output(c_document, "capi/examples/example.c"), "C block differs")
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    require(result.stdout == expected, f"Example output differs: {result.stdout!r}")
    require(not result.stderr, f"Unexpected example stderr: {result.stderr}")


def test_document_api_and_sections() -> None:
    """Given the guide, when checked, then all sections and public functions are present."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        require(f"## {section}\n" in document, f"Missing section: {section}")
    table = set(re.findall(r"^\| `([a-z][a-z0-9_]*)` \|", document, flags=re.MULTILINE))
    names = {name + suffix for name in FUNCTIONS for suffix in ("", "_f32")}
    require(names <= table, f"Missing numerical API entries: {names - table}")
    public_names = set(vars(stats)["__all__"])
    require(public_names <= table, f"Missing __all__ entries: {public_names - table}")
