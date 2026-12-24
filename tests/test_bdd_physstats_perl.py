# Copyright 2026 Kevin J. Rice
"""Given / When / Then checks of tests/features/physstats_perl.feature (plain pytest).

The project has no pytest-bdd. The numeric checks need the C library and FFI::Platypus; they are in
perl/t/04-uncertain.t, which the gate runs with prove. These tests check the code and the page.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PERL = ROOT / "perl"
DOC = (ROOT / "docs" / "perl.md").read_text()
MODULE = (PERL / "lib/Math/RiceMath/PhysStats/Uncertain.pm").read_text()
MAIN = (PERL / "lib/Math/RiceMath/PhysStats.pm").read_text()
FEATURE = (ROOT / "tests/features/physstats_perl.feature").read_text()
SCENARIOS = re.findall(r"Scenario: (.+)", FEATURE)


def test_scenarios_are_named() -> None:
    """Every scenario of the feature file has a name."""
    assert len(SCENARIOS) == 8
    assert "Perl documentation" in SCENARIOS


def test_plain_perl_compatibility() -> None:
    """Given plain calls, when they run, then the plain path comes first."""
    assert "grep { ref $_ } @_" in MAIN
    needs = 'croak "$name$suffix needs $want arguments"'
    assert MAIN.index(needs) < MAIN.index("Uncertain::propagate")
    assert "$call ||= ffi()" in MAIN


def test_perl_invalid_inputs_and_limits() -> None:
    """Given bad inputs or near limits, then the reasons are named."""
    assert "correlation would be lost" in MODULE
    assert "std_dev must be a finite number" in MODULE
    assert 'carp "near_limit:' in MODULE


def test_perl_jumps_use_undef_and_unavailable() -> None:
    """Given a lost output, then it is undef with a reason."""
    assert "$lost{$k}" in MODULE
    assert "unavailable" in MODULE


def test_perl_documentation() -> None:
    """Given docs/perl.md, then the structure matches the feature."""
    intro, _, rest = DOC.partition("## Numbers with uncertainty")
    assert rest, "uncertainty section exists"
    head = intro.split("## Functions")[0].lower()
    for word in ("uncertain", "std_dev", "measured", "gradient"):
        assert word not in head
    section = rest.split("\n## ")[0]
    assert "Plain calls do not change" in section
    assert "asimov_discovery_z( 10, 100 )" in section
    assert "std_dev => 5" in section
    assert "inputs of one call are independent" in section
    assert "g[i] * g[j] * cov[i][j]" in section


def test_perl_verification() -> None:
    """The Perl test file covers each case; the gate runs it with prove."""
    text = (PERL / "t" / "04-uncertain.t").read_text()
    for needle in ("tests/data/uncertain_reference.tsv", "near_limit", "correlation", "std_dev"):
        assert needle in text
    assert "t/04-uncertain.t" in (PERL / "MANIFEST").read_text()
