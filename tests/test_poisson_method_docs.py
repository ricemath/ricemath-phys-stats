"""Proves: the language pages carry the Method text of docs/pages/functions.md.

Feature intent (tests/features/poisson_method_docs.feature, scenario
"Language pages carry the Method text of docs/pages/functions.md"), written as
plain pytest because pytest-bdd is not installed in this project.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = [
    "docs/c-api.md",
    "docs/excel.md",
    "docs/matlab.md",
    "docs/perl.md",
    "README.md",
    "go/README.md",
    "java/README.md",
    "python/README.md",
    "wasm/js/README.md",
]
OLD_SENTENCE = "It sums the terms or uses the incomplete gamma function"
METHOD_PREFIX = "It sums the terms outward from the largest term."


def method_after_heading(lines: list[str], name: str) -> str:
    """Return the Method line under the heading that names `name`."""
    start = -1
    for i, line in enumerate(lines):
        if line.startswith("#") and re.search(r"\b" + name + r"\b", line):
            start = i
            break
    assert start >= 0
    for line in lines[start + 1:]:
        if line.startswith("#"):
            break
        if "Method:**" in line:
            return re.sub(r"^[-\s]*\*\*Method:\*\*\s*", "", line).strip()
    return ""


def read_page(page: str) -> str:
    """Return the text of one page."""
    return (ROOT / page).read_text(encoding="utf-8")


def test_poisson_cdf_method_text_matches_functions_page() -> None:
    """Each page carries the poisson_cdf Method sentence of the functions page."""
    lines = read_page("docs/pages/functions.md").splitlines()
    expected = method_after_heading(lines, "poisson_cdf")
    assert expected.startswith(METHOD_PREFIX)
    for page in PAGES:
        assert expected in read_page(page)


def test_no_page_names_the_incomplete_gamma_function_for_poisson() -> None:
    """No page keeps the old Method sentence or names the incomplete gamma function."""
    for page in PAGES:
        text = read_page(page)
        assert OLD_SENTENCE not in text
        assert "incomplete gamma" not in text
