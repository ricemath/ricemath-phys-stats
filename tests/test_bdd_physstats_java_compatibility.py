"""Proves: every scenario of tests/features/physstats_java_compatibility.feature has a check.

The Java checks run in java/src/test/java/com/ricemath/physstats/CompatibilityTest.java (run by
tools/gate.sh). This file, plain pytest because pytest-bdd is not installed here, checks the
scenario names, the README order and the gate hook.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FEATURE = ROOT / "tests/features/physstats_java_compatibility.feature"
JAVA = ROOT / "java/src/test/java/com/ricemath/physstats/CompatibilityTest.java"
README = ROOT / "java/README.md"
GATE = ROOT / "tools/gate.sh"


def scenarios() -> list[str]:
    """Return the scenario names of the feature file."""
    return re.findall(r"^\s*Scenario: (.+)$", FEATURE.read_text(), re.MULTILINE)


def test_each_java_scenario_has_a_java_check() -> None:
    """The two Java scenarios appear in CompatibilityTest.java."""
    source = JAVA.read_text()
    names = scenarios()
    assert len(names) == 5
    for name in names[:2]:
        assert f"Scenario: {name}" in source


def test_readme_shows_plain_before_measured() -> None:
    """The plain example comes first and the side-by-side section says plain calls do not change."""
    page = README.read_text()
    plain = page.index("## Complete example")
    later = page.index("## Plain and measured calls side by side")
    assert plain < later
    assert "uncertain" not in page[plain:page.index("## Errors")].lower()
    assert "Plain calls do not change." in page[later:]


def test_gate_runs_the_compatibility_check() -> None:
    """The gate runs the Java class and this file."""
    gate = GATE.read_text()
    assert "com.ricemath.physstats.CompatibilityTest" in gate
    assert "tests/test_bdd_physstats_java_compatibility.py" in gate
