# Copyright 2026 Kevin J. Rice
"""Number-type selection and index coverage through the public package."""

from fractions import Fraction

import pyrmathphysstats as stats
import pytest


def test_integer_precision() -> None:
    """Given an inexact integer, when rounded input is requested, then it is refused."""
    with pytest.raises(ValueError, match="exactly"):
        stats.normal_sf(2**53 + 1)
    with pytest.raises(ValueError, match="exactly"):
        stats.asimov_discovery_z(2**53 + 1, 1.0)


def test_fraction_and_bool() -> None:
    """Fractions select rounded ratios; booleans and zero denominators are refused."""
    assert stats.normal_sf(Fraction(1, 2)) == stats.normal_sf(0.5)
    with pytest.raises(TypeError, match="bool"):
        stats.normal_sf(True)
    with pytest.raises(ZeroDivisionError):
        stats.normal_sf(Fraction(1, 0))


def test_numpy_selection() -> None:
    """All float32 real inputs select the existing f32 backend, including keyword calls."""
    np = pytest.importorskip("numpy")
    assert stats.normal_sf(z=np.float32(0.1)) == stats.normal_sf_f32(float(np.float32(0.1)))
    assert stats.normal_sf(1e40) == 0.0
    with pytest.raises(ValueError):
        stats.normal_sf_f32(1e40)
