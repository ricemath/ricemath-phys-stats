"""Proves: every scenario of tests/features/physstats_java_measured.feature has a Java check.

The checks run in java/src/test/java/com/ricemath/physstats/MeasuredTest.java (run by
tools/gate.sh). This file, plain pytest because pytest-bdd is not installed here, checks
the scenario names.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FEATURE = ROOT / "tests/features/physstats_java_measured.feature"
JAVA = ROOT / "java/src"
PKG = "com/ricemath/physstats"


def scenarios() -> list[str]:
    """Return the scenario names of the feature file."""
    return re.findall(r"^\s*Scenario: (.+)$", FEATURE.read_text(), re.MULTILINE)


def test_each_scenario_has_a_java_check() -> None:
    """Each scenario name appears in MeasuredTest.java."""
    source = (JAVA / "test/java" / PKG / "MeasuredTest.java").read_text()
    names = scenarios()
    assert len(names) == 4
    for name in names:
        assert f"Scenario: {name}" in source

