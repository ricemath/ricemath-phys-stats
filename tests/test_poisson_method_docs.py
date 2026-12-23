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


def _method_after_heading(lines, name):
    """Return the **Method:** line that follows the heading naming `name`."""
    start = None
    for i, line in enumerate(lines):
        if line.startswith("#") and re.search(r"\b" + name + r"\b", line):
            start = i
            break
    assert start is not None, f"no heading for {name}"
    for line in lines[start + 1:]:
        if line.startswith("#"):
            break
        if "Method:**" in line:
            return line.strip()
    raise AssertionError(f"no Method line under {name}")


def _functions_method(name):
    lines = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8").splitlines()
    return _method_after_heading(lines, name)


def _method_text(line):
    """Strip list bullets and the bold label, keep the sentence text."""
    return re.sub(r"^[-\s]*\*\*Method:\*\*\s*", "", line).strip()


def test_poisson_cdf_method_text_matches_functions_page():
    expected = _method_text(_functions_method("poisson_cdf"))
    assert expected.startswith("It sums the terms outward from the largest term.")
    for page in PAGES:
        text = (ROOT / page).read_text(encoding="utf-8")
        assert expected in text, f"{page} lacks the poisson_cdf Method text"


def test_no_page_names_the_incomplete_gamma_function_for_poisson():
    for page in PAGES:
        text = (ROOT / page).read_text(encoding="utf-8")
        assert OLD_SENTENCE not in text, f"{page} still has the old Method sentence"
        assert "incomplete gamma" not in text, f"{page} names the incomplete gamma function"
