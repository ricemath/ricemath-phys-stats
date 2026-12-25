# Copyright 2026 Kevin J. Rice
"""C ABI declarations in export order; no numerical implementation."""

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path

from ._missing import LibraryNotFoundError


class ErrorDetail(c.Structure):
    """Caller-owned RmPhysstatsErrorDetail, including native alignment."""

    _fields_ = [
        ("code", c.c_int32),
        ("set", c.c_uint32),
        ("expected", c.c_uint64),
        ("found", c.c_uint64),
        ("index", c.c_uint64),
        ("expected_value", c.c_double),
        ("found_value", c.c_double),
        ("field", c.c_char * 32),
        ("reason", c.c_char * 128),
    ]


# Name, Rust parameter names, output width (negative denotes uint32).
FUNCTIONS = (
    ("asimov_discovery_z", "s b", 1),
    ("asimov_discovery_z_unc", "s b sigma_b", 1),
    ("asimov_exclusion_z", "s b", 1),
    ("normal_sf", "z", 1),
    ("normal_cdf", "z", 1),
    ("z_from_p", "p", 1),
    ("p_value_from_q", "q", 2),
    ("p_value_q_tilde", "q mu_over_sigma", 2),
    ("cls_from_q", "q q_asimov", 1),
    ("expected_cls_limit", "sigma cl n_sigma", 1),
    ("gross_vitells_p_global", "q n_ref q_ref", 1),
    ("trials_factor", "q n_ref q_ref", 1),
    ("sidak_p_global", "p_local trials", 1),
    ("li_ma_z", "n_on n_off alpha", 1),
    ("onoff_profile_b", "n_on n_off tau s", 1),
    ("onoff_q", "n_on n_off tau s", 1),
    ("poisson_pmf", "n mu", 1),
    ("poisson_cdf", "n mu", 1),
    ("poisson_sf", "n mu", 1),
    ("cls_values", "n s b", 3),
    ("cls_upper_limit", "n b cl", 1),
    ("cls_expected_limits", "b cl", 5),
    ("discovery_p_value", "n b", 2),
    ("lr_discovery_z", "n b", 1),
    ("discovery_count", "b z", -1),
    ("fc_acceptance", "mu b cl", -2),
    ("fc_interval", "n b cl step mu_max", 2),
    ("upper_limit", "n cl", 1),
    ("lower_limit", "n cl", 1),
    ("central_interval", "n cl", 2),
    ("onoff_p_bi", "n_on n_off tau", 1),
    ("onoff_z_bi", "n_on n_off tau", 1),
    ("fc_gauss_acceptance", "m cl", 2),
    ("fc_gauss_interval", "x cl", 2),
    ("fc_gauss_interval_sigma", "x sigma cl", 2),
)
PROTOTYPES = [
    ("rm_physstats_error_kind", [c.c_int32], c.c_int32),
    ("rm_physstats_error_kind_name", [c.c_int32], c.c_char_p),
    ("rm_physstats_version", [], c.c_char_p),
]
for _name, _params, _width in FUNCTIONS:
    for _suffix, _real in (("", c.c_double), ("_f32", c.c_float)):
        _scalar = c.c_uint32 if _width < 0 else _real
        _out = _scalar if abs(_width) == 1 else _scalar * abs(_width)
        PROTOTYPES.append(
            (
                "rm_physstats_" + _name + _suffix,
                [c.c_uint32 if p in {"n", "n_on", "n_off"} else _real for p in _params.split()]
                + [c.POINTER(_out), c.POINTER(ErrorDetail)],
                c.c_int32,
            ),
        )


def module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it, or None when it is absent."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin).resolve() if spec and spec.origin else None


def load() -> c.CDLL:
    """Load the explicit path, else _lib/, else the checkout library, else the module file."""
    filename = {
        "darwin": "libricemath_phys_stats_capi.dylib",
        "win32": "ricemath_phys_stats_capi.dll",
    }.get(sys.platform, "libricemath_phys_stats_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target/release" / filename
    explicit = os.environ.get("RICEMATH_PHYS_STATS_LIB")
    found = bundled if bundled.is_file() else default
    path = Path(explicit).resolve() if explicit else found
    module = module_file()
    try:
        try:
            library = c.CDLL(str(path))
        except OSError:
            # The pyo3 module file holds the same C exports (python/pyo3/src/keep.rs).
            if explicit or module is None:
                raise
            library = c.CDLL(str(module))
    except OSError as error:
        message = (
            f"Cannot load RICEMATH_PHYS_STATS_LIB={explicit!r}; "
            f"installed wheel library: {bundled}; checkout default: {default}; "
            f"pyo3 module file: {module}"
        )
        raise LibraryNotFoundError(message) from error
    for name, args, result in PROTOTYPES:
        function = getattr(library, name)
        # ctypes reads both attributes on every call, so they are set by name here.
        for attribute, value in (("argtypes", args), ("restype", result)):
            setattr(function, attribute, value)
    return library


LIB = load()
