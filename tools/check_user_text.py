#!/usr/bin/env python3
"""Check that the text a user reads has no words from the work on the library.

Standard library only. Run as `python3 -I tools/check_user_text.py`; add `--self-test` to
check the rules first.

It reads: README.md, CHANGELOG.md, */README.md, docs/*.md, the files of docs/pages/,
docs/guide/ and docs/validation/ (.md, .html, .txt), the citation fields of spec/*.yaml
(source, via, read, locator, note) and the doc comments (`///`, `//!`) of src/.

It fails, with file and line, on:
  1. `plan row` or `plan rows`;
  2. a task name: `PHYSSTAT-` and three more words in capitals joined by `-`;
  3. `Row ` or `task ` before a word in capitals that starts with `PHYSSTAT-`.

It does not read cobol/, code blocks (fenced with ```), PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ and docs/sources/: names such as `RM-...-OK` are real COBOL names there.
The key `row:` of a spec file is not read: no page shows it.

WORK_NOTES lists the work notes in docs/ that no page links to. They are not read, each with
its reason. Add a file here only when it is a work note that no page links to.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to: file (relative to the repository) -> reason.
WORK_NOTES: dict[str, str] = {}

TEXT_SUFFIXES = {".md", ".html", ".txt"}
CITATION_KEYS = ("source", "via", "read", "locator", "note")

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bPHYSSTAT-[A-Z0-9]+(?:-[A-Z0-9]+){2,}")
TASK_PREFIX = re.compile(r"\b(?:Row|task) PHYSSTAT-[A-Z0-9]+")
CITATION_LINE = re.compile(r"^\s*(?:-\s*)?(" + "|".join(CITATION_KEYS) + r"):")
DOC_COMMENT = re.compile(r"^\s*//[/!]")


def problems(line: str) -> list[str]:
    """Return the rule messages that one line breaks."""
    found = []
    if PLAN_ROW.search(line):
        found.append("plan row")
    if TASK_NAME.search(line):
        found.append("task name")
    if TASK_PREFIX.search(line):
        found.append("Row or task before a task name")
    return found


def scan_markdown(path: Path) -> list[tuple[int, str, str]]:
    """Scan a page, skipping lines inside fenced code blocks."""
    hits = []
    in_code = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if in_code:
            continue
        for message in problems(line):
            hits.append((number, message, line.strip()))
    return hits


def scan_spec(path: Path) -> list[tuple[int, str, str]]:
    """Scan the citation fields of a spec file."""
    hits = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not CITATION_LINE.match(line):
            continue
        for message in problems(line):
            hits.append((number, message, line.strip()))
    return hits


def scan_source(path: Path) -> list[tuple[int, str, str]]:
    """Scan the doc comments of a Rust file."""
    hits = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not DOC_COMMENT.match(line):
            continue
        for message in problems(line):
            hits.append((number, message, line.strip()))
    return hits


def page_files() -> list[Path]:
    """The pages and notes that a user reads, without the excluded folders."""
    files: list[Path] = []
    for name in ("README.md", "CHANGELOG.md"):
        if (ROOT / name).is_file():
            files.append(ROOT / name)
    files.extend(sorted(ROOT.glob("*/README.md")))
    files.extend(sorted((ROOT / "docs").glob("*.md")))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        base = ROOT / folder
        if base.is_dir():
            files.extend(
                sorted(p for p in base.rglob("*") if p.is_file() and p.suffix in TEXT_SUFFIXES)
            )
    return [f for f in files if f.relative_to(ROOT).as_posix() not in WORK_NOTES]


def run() -> int:
    failures = 0
    checked = 0
    for path in page_files():
        checked += 1
        for number, message, text in scan_markdown(path):
            failures += 1
            print(f"{path.relative_to(ROOT).as_posix()}:{number}: {message}: {text}")
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        checked += 1
        for number, message, text in scan_spec(path):
            failures += 1
            print(f"{path.relative_to(ROOT).as_posix()}:{number}: {message}: {text}")
    for path in sorted((ROOT / "src").rglob("*.rs")):
        checked += 1
        for number, message, text in scan_source(path):
            failures += 1
            print(f"{path.relative_to(ROOT).as_posix()}:{number}: {message}: {text}")
    if failures:
        print(f"check_user_text: {failures} problem(s) in the text of users")
        return 1
    print(f"check_user_text: ok ({checked} files)")
    return 0


def self_test() -> int:
    cases = [
        ("the plan row X is done", ["plan row"]),
        ("see the plan rows of 0.1", ["plan row"]),
        ("task PHYSSTAT-Z-BI-AND-GAUSSIAN-FELDMAN-COUSINS-RS", ["task name", "Row or task before a task name"]),
        ("the name PHYSSTAT-SVERIF-4-RECHECK-1 is listed", ["task name"]),
        ("Row PHYSSTAT-FOO here", ["Row or task before a task name"]),
        ("the cobol name RM-ABC-OK is real", []),
        ("PHYSSTAT-ONLY-ONE is short but PHYSSTAT-X", []),
        ("(not read)", []),
    ]
    bad = 0
    for text, want in cases:
        got = problems(text)
        if sorted(got) != sorted(want):
            bad += 1
            print(f"self-test FAILED: {text!r}: got {got}, want {want}")
    # The fenced code and the excluded folders are not read.
    sample = "```\nplan row\n```\n"
    tmp = ROOT / "tools" / "__self_test_fence.md"
    tmp.write_text(sample, encoding="utf-8")
    try:
        if scan_markdown(tmp):
            bad += 1
            print("self-test FAILED: a code block was scanned")
    finally:
        tmp.unlink()
    if bad:
        return 1
    print(f"check_user_text self-test: ok ({len(cases) + 1} cases)")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        sys.exit(self_test())
    sys.exit(run())
