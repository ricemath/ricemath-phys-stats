"""Proves: every scenario of tests/features/physstats_java_measured.feature has a Java check.

The checks run in java/src/test/java/com/ricemath/physstats/MeasuredTest.java (run by
tools/gate.sh). This file, plain pytest because pytest-bdd is not installed here, compiles
and runs that Java test when a JDK is present, and always checks the scenario names.
"""
import re
import shutil
import subprocess
import tempfile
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


def test_java_checks_pass() -> None:
    """Compile and run MeasuredTest when javac exists."""
    if shutil.which("javac") is None or shutil.which("java") is None:
        return
    with tempfile.TemporaryDirectory() as out:
        files = [str(p) for p in (JAVA / "main/java" / PKG).glob("*.java")]
        files.append(str(JAVA / "test/java" / PKG / "MeasuredTest.java"))
        subprocess.run(["javac", "--release", "22", "-d", out, *files], check=True, cwd=ROOT)
        run = subprocess.run(
            ["java", "-cp", out, "com.ricemath.physstats.MeasuredTest"],
            check=True, cwd=ROOT, capture_output=True, text=True,
        )
        assert "passed" in run.stdout
