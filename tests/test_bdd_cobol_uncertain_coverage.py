# Copyright 2026 Kevin J. Rice
"""Given / When / Then checks of tests/features/cobol_uncertain_coverage.feature (plain pytest).

The project has no pytest-bdd. The exception list lives here, in the code, not in a settings file.
"""

import importlib.util
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADERS = ROOT / "capi/include"
COBOL = ROOT / "cobol"
FEATURE = (ROOT / "tests/features/cobol_uncertain_coverage.feature").read_text()

# Functions that cannot have a COBOL -U form, each with its reason. "Not written yet" is no reason.
# Every function of the header has a form today, so the list is empty.
EXCEPTIONS: dict[str, str] = {}


def _load(name: str):
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


TOOL = _load("cobol_uncertain_missing")


def test_header_and_cobol_agree() -> None:
    """Given the header and cobol/, then every uncertainty form has a -U entry or a reason."""
    names = TOOL.header_names(str(HEADERS))
    assert len(names) >= 28
    assert [n for n in TOOL.missing(str(HEADERS), str(COBOL)) if n not in EXCEPTIONS] == []


def test_exceptions_are_real_and_reasoned() -> None:
    """Given the exception list, then each entry is a header name, is missing, and has a reason."""
    names = TOOL.header_names(str(HEADERS))
    missing = TOOL.missing(str(HEADERS), str(COBOL))
    for name, reason in EXCEPTIONS.items():
        assert name in names
        assert name in missing
        assert len(reason.split()) >= 3
        assert not re.search(r"not (written|done|implemented) yet", reason, re.IGNORECASE)


def test_removed_form_is_found(tmp_path: Path) -> None:
    """Given a fake header and cobol/ tree with one form removed, then the tool names it."""
    inc, cob = tmp_path / "include", tmp_path / "cobol"
    inc.mkdir()
    cob.mkdir()
    (inc / "t.h").write_text(
        "int rm_phys_stats_alpha_u(double a);\n"
        "int rm_phys_stats_alpha_f32_propagate(float a);\n"
        "int rm_phys_stats_beta_propagate(double a);\n"
    )
    (cob / "a.cpy").write_text('CALL "rm_phys_stats_alpha_propagate"\n')
    assert TOOL.missing(str(inc), str(cob)) == ["beta"]
    (cob / "a.cpy").write_text("")
    result = subprocess.run(
        [sys.executable, "-I", str(ROOT / "tools/cobol_uncertain_missing.py"), str(inc), str(cob)],
        capture_output=True,
        text=True,
        check=True,
    )
    assert result.stdout.split() == ["alpha", "beta"]


def test_gate_runs_the_tests() -> None:
    """Given tools/gate.sh, then it runs this test and the page check."""
    gate = (ROOT / "tools/gate.sh").read_text()
    assert "tests/test_bdd_cobol_uncertain_coverage.py" in gate
    assert "tools/gen_cobol_uncertain_docs.py --check" in gate


def test_scenarios_are_named() -> None:
    """The feature file names five scenarios."""
    assert len(re.findall(r"Scenario: ", FEATURE)) == 5


def test_page_and_changelog() -> None:
    """Given the page and changelog, then each function has two examples and a line exists."""
    page = (ROOT / "docs/cobol.md").read_text()
    for name in TOOL.header_names(str(HEADERS)):
        assert f"### {name}\n" in page
        section = page.split(f"### {name}\n", 1)[1].split("\n### ", 1)[0]
        assert "Plain call" in section
        assert "With an uncertainty" in section
    log = (ROOT / "CHANGELOG.md").read_text()
    assert "coverage test" in log
    assert "COBOL" in log
