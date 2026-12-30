"""Tests of tools/bibliography.py on a small sample repository.

Run with python3 -I tests/bibliography/test_bibliography.py. Standard library only.
"""

from __future__ import annotations

import importlib.util
import sys
import tempfile
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
SPEC = importlib.util.spec_from_file_location("bibliography", TOOL)
assert SPEC is not None
assert SPEC.loader is not None
bib = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bib)

RUST = """\
/// Doubles a number.
///
/// # Usage
/// Call it.
pub fn twice(x: u32) -> u32 {
    2 * x
}

/// Triples a number.
pub fn thrice(x: u32) -> u32 {
    3 * x
}
"""
WORKS = """\
[smith2000]
kind = "paper"
authors = ["Smith, A."]
title = "A paper"
year = 2000
checked = "no"
"""
FUNCS = """\
["twice"]
kind = "definition"
method = "docs/methods/demo.md#twice"

["thrice"]
kind = "published"
method = "docs/methods/demo.md#thrice"
refs = [ { work = "smith2000", locator = "missing", read = "none", role = "formula" } ]
"""
METHODS = """\
# Methods

## twice

Definition: twice x is x plus x.

## thrice

Source: Smith (2000), not read.
"""


def build(root: Path, rust: str = RUST) -> None:
    """Write a sample repository and its written files."""
    files = {
        "src/demo.rs": rust,
        "docs/bibliography/works.toml": WORKS,
        "docs/bibliography/functions.toml": FUNCS,
        "docs/bibliography/modules.txt": "demo\n",
        "docs/bibliography/first-gaps.txt": "thrice\ntwice\n",
        "docs/missing-citations.txt": "thrice\tnot read\n",
        "docs/methods/demo.md": METHODS,
    }
    for name, text in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    bib.main(["--write", "--root", str(root)])


def test_good_sample_passes() -> None:
    """Good sample passes."""
    with tempfile.TemporaryDirectory() as tmp:
        build(Path(tmp))
        assert bib.run_check(Path(tmp)) == []


def test_new_function_without_entry_fails_and_names_it() -> None:
    """New function without entry fails and names it."""
    errors = edit("src/demo.rs", "pub fn thrice", "pub fn fresh() {}\n\npub fn thrice")
    assert any(e.startswith("fresh: no entry") for e in errors), errors


def test_incomplete_function_must_be_in_gap_list() -> None:
    """Incomplete function must be in gap list."""
    errors = edit("docs/missing-citations.txt", "thrice\tnot read\n", "")
    assert any(e.startswith("thrice: not complete") for e in errors), errors


def test_gap_name_outside_first_gaps_fails() -> None:
    """Gap name outside first gaps fails."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        build(root)
        (root / "docs/bibliography/first-gaps.txt").write_text("twice\n", encoding="utf-8")
        errors = bib.run_check(root)
    assert any("thrice: not in first-gaps.txt" in e for e in errors), errors


def test_complete_function_in_gap_list_fails() -> None:
    """Complete function in gap list fails."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        build(root)
        (root / "docs/missing-citations.txt").write_text("thrice\tx\ntwice\tx\n", encoding="utf-8")
        errors = bib.run_check(root)
    assert any(e.startswith("twice: complete") for e in errors), errors


def edit(name: str, old: str, new: str) -> list[str]:
    """Change one text in one file of a good sample and give the faults."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        build(root)
        path = root / name
        path.write_text(path.read_text(encoding="utf-8").replace(old, new), encoding="utf-8")
        return bib.run_check(root)


def test_entry_for_missing_function_fails() -> None:
    """Entry for missing function fails."""
    errors = edit("docs/bibliography/functions.toml", '["twice"]', '["twicee"]')
    assert any(e.startswith("twicee: no such public function") for e in errors), errors


def test_ref_without_work_fails() -> None:
    """Ref without work fails."""
    errors = edit("docs/bibliography/functions.toml", 'work = "smith2000"', 'work = "nobody1999"')
    assert any("ref names no work" in e for e in errors), errors


def test_via_missing_fails() -> None:
    """Via missing fails."""
    errors = edit(
        "docs/bibliography/functions.toml",
        'locator = "missing", read = "none"',
        'locator = "p. 1", read = "via"',
    )
    assert any("via is missing" in e for e in errors), errors


def test_heading_missing_fails() -> None:
    """Heading missing fails."""
    errors = edit("docs/methods/demo.md", "## twice", "## once")
    assert any("method heading is missing" in e for e in errors), errors


def test_direct_ref_without_locator_fails() -> None:
    """Direct ref without locator fails."""
    errors = edit("docs/bibliography/functions.toml", 'read = "none"', 'read = "direct"')
    assert any("needs a locator" in e for e in errors), errors


def test_direct_ref_with_locator_is_complete() -> None:
    """Direct ref with locator is complete."""
    errors = edit(
        "docs/bibliography/functions.toml",
        'locator = "missing", read = "none"',
        'locator = "Eq. 3", read = "direct"',
    )
    assert any(e.startswith("thrice: complete") for e in errors), errors


def test_written_file_that_differs_fails() -> None:
    """A rustdoc that differs fails; the bib file is written, not compared."""
    bib_errors = edit("docs/bibliography/works.bib", "A paper", "Another paper")
    assert not any(e.startswith("docs/bibliography/works.bib") for e in bib_errors), bib_errors
    doc_errors = edit("src/demo.rs", "# References", "# Sources")
    assert any(e.startswith("src/demo.rs: out of date") for e in doc_errors), doc_errors


def test_spec_read_above_register_fails() -> None:
    """Spec read above register fails."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        build(root)
        spec = root / "spec" / "demo.yaml"
        spec.parent.mkdir()
        spec.write_text(
            'citations:\n  - source: "Smith"\n    work: smith2000\n    read: direct\n',
            encoding="utf-8",
        )
        errors = bib.run_check(root)
    assert any("more than the register says" in e for e in errors), errors


def test_type_accessor_entry_covers_methods() -> None:
    """Type accessor entry covers methods."""
    rust = "impl<T> Pair<T> {\n    /// Gets.\n    pub fn left(&self) {}\n}\n"
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        build(root, rust)
        assert "Pair::left" in bib.Register(root).public


def test_check_command_exit_code() -> None:
    """Check command exit code."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        build(root)
        assert bib.main(["--check", "--root", str(root)]) == 0
        (root / "docs/missing-citations.txt").write_text("", encoding="utf-8")
        assert bib.main(["--check", "--root", str(root)]) == 1


def main() -> int:
    """Run each test function and report."""
    tests = [fn for name, fn in sorted(globals().items()) if name.startswith("test_")]
    for fn in tests:
        fn()
    print(f"{len(tests)} tests ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
