"""Tests of tools/bibliography.py on a small sample repository.

Run with python3 -I tests/bibliography/test_bibliography.py. Standard library only.
"""

from __future__ import annotations

import importlib.util
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
SPEC = importlib.util.spec_from_file_location("bibliography", TOOL)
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


class BibliographyTest(unittest.TestCase):
    """Each failure of --check, and the pass of a good sample."""

    def test_good_sample_passes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            build(Path(tmp))
            self.assertEqual(bib.run_check(Path(tmp)), [])

    def test_new_function_without_entry_fails_and_names_it(self) -> None:
        errors = self.edit("src/demo.rs", "pub fn thrice", "pub fn fresh() {}\n\npub fn thrice")
        self.assertTrue(any(e.startswith("fresh: no entry") for e in errors), errors)

    def test_incomplete_function_must_be_in_gap_list(self) -> None:
        errors = self.edit("docs/missing-citations.txt", "thrice\tnot read\n", "")
        self.assertTrue(any(e.startswith("thrice: not complete") for e in errors), errors)

    def test_gap_name_outside_first_gaps_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            build(root)
            (root / "docs/bibliography/first-gaps.txt").write_text("twice\n", encoding="utf-8")
            errors = bib.run_check(root)
        self.assertTrue(any("thrice: not in first-gaps.txt" in e for e in errors), errors)

    def test_complete_function_in_gap_list_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            build(root)
            (root / "docs/missing-citations.txt").write_text(
                "thrice\tx\ntwice\tx\n", encoding="utf-8"
            )
            errors = bib.run_check(root)
        self.assertTrue(any(e.startswith("twice: complete") for e in errors), errors)

    def edit(self, name: str, old: str, new: str) -> list[str]:
        """Change one text in one file of a good sample and give the faults."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            build(root)
            path = root / name
            path.write_text(path.read_text(encoding="utf-8").replace(old, new), encoding="utf-8")
            return bib.run_check(root)

    def test_entry_for_missing_function_fails(self) -> None:
        errors = self.edit("docs/bibliography/functions.toml", '["twice"]', '["twicee"]')
        self.assertTrue(
            any(e.startswith("twicee: no such public function") for e in errors), errors
        )

    def test_ref_without_work_fails(self) -> None:
        errors = self.edit(
            "docs/bibliography/functions.toml", 'work = "smith2000"', 'work = "nobody1999"'
        )
        self.assertTrue(any("ref names no work" in e for e in errors), errors)

    def test_via_missing_fails(self) -> None:
        errors = self.edit(
            "docs/bibliography/functions.toml",
            'locator = "missing", read = "none"',
            'locator = "p. 1", read = "via"',
        )
        self.assertTrue(any("via is missing" in e for e in errors), errors)

    def test_heading_missing_fails(self) -> None:
        errors = self.edit("docs/methods/demo.md", "## twice", "## once")
        self.assertTrue(any("method heading is missing" in e for e in errors), errors)

    def test_direct_ref_without_locator_fails(self) -> None:
        errors = self.edit("docs/bibliography/functions.toml", 'read = "none"', 'read = "direct"')
        self.assertTrue(any("needs a locator" in e for e in errors), errors)

    def test_direct_ref_with_locator_is_complete(self) -> None:
        errors = self.edit(
            "docs/bibliography/functions.toml",
            'locator = "missing", read = "none"',
            'locator = "Eq. 3", read = "direct"',
        )
        self.assertTrue(any(e.startswith("thrice: complete") for e in errors), errors)

    def test_written_file_that_differs_fails(self) -> None:
        errors = self.edit("docs/bibliography/works.bib", "A paper", "Another paper")
        self.assertTrue(
            any(e.startswith("docs/bibliography/works.bib: out of date") for e in errors), errors
        )

    def test_rustdoc_that_differs_fails(self) -> None:
        errors = self.edit("src/demo.rs", "# References", "# Sources")
        self.assertTrue(any(e.startswith("src/demo.rs: out of date") for e in errors), errors)

    def test_spec_read_above_register_fails(self) -> None:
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
        self.assertTrue(any("more than the register says" in e for e in errors), errors)

    def test_type_accessor_entry_covers_methods(self) -> None:
        rust = "impl<T> Pair<T> {\n    /// Gets.\n    pub fn left(&self) {}\n}\n"
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            build(root, rust)
            self.assertIn("Pair::left", bib.Register(root).public)

    def test_check_command_exit_code(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            build(root)
            self.assertEqual(bib.main(["--check", "--root", str(root)]), 0)
            (root / "docs/missing-citations.txt").write_text("", encoding="utf-8")
            self.assertEqual(bib.main(["--check", "--root", str(root)]), 1)


if __name__ == "__main__":
    unittest.main()
