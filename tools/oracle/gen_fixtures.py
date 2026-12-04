"""Writes the fixtures of ricemath-phys-stats and their MANIFEST.

Run from the repository root (well under 3 minutes):

    nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/cases.tsv (f64), cases_f32.tsv (f32) and MANIFEST. Stops (exit 1) when
routes O and S differ, when the float model gives an error where route O gives a value, or
when a row cannot be computed.

A row holds one component of the result of one case: `function`, `case` (the name of the
case), `args` (the comma list of the inputs as text: counts are whole numbers, the other
inputs are rounded to the type), `index` (the component of the result vector), `error` (`-`,
`NoValue` or `InvalidInput:<name>`), `o` (route O), `scale`, `k` and `x` (route X or `-`). A
result `y` passes route O when `|y - o| <= k eps scale` (`eps` of the type of the file).
"""

from __future__ import annotations

import argparse
import dataclasses
import hashlib
import importlib
import math
import pathlib
import platform
import sys
from typing import TYPE_CHECKING, Any, cast

import mpmath
import numpy as np
import scipy
from mpmath import mp, mpf

# The generator's scientific dependencies are installed only in the oracle environment.
# pyright: reportMissingImports=false

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")

if TYPE_CHECKING:
    from collections.abc import Callable

VERSION = "1.1"
ASYMPTOTIC_FNS = {"p_value_from_q", "p_value_q_tilde", "cls_from_q", "expected_cls_limit"}
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
COLUMNS = ["function", "case", "args", "index", "error", "o", "scale", "k", "x"]
TYPES = {"f64": (fm.F64, 2.0**-52, np.float64), "f32": (fm.F32, 2.0**-23, np.float32)}
S_LIMIT = mpf(10) ** -25
X_DROP = 1e-6
MARGIN = {"f64": mpf(10) ** -9, "f32": mpf(10) ** -4}
NAN = float("nan")
INF = float("inf")
COUNT = "i"  # marks a count argument in an argument pattern

# (function, argument pattern, cases). A pattern letter: "i" a count (u32), "f" a float.
CASES: list[tuple[str, str, list[tuple]]] = [
    ("normal_sf", "f", [(-38.0,), (-8.0,), (-3.0,), (-1.0,), (-1e-5,), (0.0,), (1e-8,), (0.5,),
                        (1.0,), (2.0,), (3.0,), (5.0,), (7.0,), (10.0,), (13.0,), (20.0,),
                        (30.0,), (37.5,), (INF,), (NAN,)]),
    ("normal_cdf", "f", [(-37.5,), (-20.0,), (-10.0,), (-5.0,), (-2.0,), (-0.5,), (0.0,),
                         (1e-8,), (1.0,), (3.0,), (8.0,), (-INF,), (NAN,)]),
    ("z_from_p", "f", [(2.2250738585072014e-308,), (1e-300,), (1e-100,), (1e-30,),
                       (2.866515718791939e-7,), (1e-3,), (0.0227,), (0.1,), (0.3,), (0.4999,),
                       (0.5,), (0.5001,), (0.7,), (0.9,), (0.99,), (0.999999,), (0.0,), (1.0,),
                       (1.5,), (-0.1,), (NAN,), (INF,), (1e-310,)]),
    ("poisson_pmf", "if", [(0, 0.0), (3, 0.0), (0, 5.0), (1, 1e-9), (3, 2.0), (10, 3.2),
                           (15, 15.5), (16, 16.0), (17, 16.9), (20, 7.0), (50, 50.0),
                           (100, 30.0), (1000, 1000.0), (1000, 1100.0), (100000, 100300.0),
                           (1000000, 1000000.0), (1000000, 999000.5), (2, 1e-20),
                           (0, 700.0), (1000001, 1.0), (1, -1.0), (1, NAN), (1, INF),
                           (1, 1.5e7)]),
    ("poisson_cdf", "if", [(0, 0.0), (0, 1e-9), (2, 3.0), (10, 3.2), (3, 10.0), (15, 15.0),
                           (16, 15.7), (30, 10.0), (0, 50.0), (100, 150.0), (100, 70.0),
                           (1000, 1000.0), (1000, 900.0), (1000, 1100.0), (100000, 100000.0),
                           (1000000, 1002000.0), (1000000, 997000.0), (1000001, 1.0),
                           (2, -1.0), (2, NAN)]),
    ("poisson_sf", "if", [(0, 5.0), (1, 0.0), (1, 1e-9), (10, 3.2), (5, 10.0), (20, 20.0),
                          (21, 20.0), (50, 10.0), (1000, 1000.0), (1001, 1000.0),
                          (1100, 1000.0), (1000000, 1000000.0), (500, 400.5), (3, 1e-3),
                          (1000001, 1.0), (2, -1.0), (2, INF)]),
    ("upper_limit", "if", [(0, 0.9), (0, 0.95), (1, 0.6827), (1, 0.9), (2, 0.95), (3, 0.99),
                           (5, 0.9), (10, 0.95), (20, 0.6827), (50, 0.9), (100, 0.999),
                           (10000, 0.95), (1000001, 0.9), (3, 0.0), (3, 1.0), (3, NAN),
                           (3, 1.5)]),
    ("lower_limit", "if", [(0, 0.9), (1, 0.9), (1, 0.95), (2, 0.6827), (3, 0.99), (5, 0.9),
                           (10, 0.95), (20, 0.6827), (50, 0.9), (100, 0.999), (10000, 0.95),
                           (1000001, 0.9), (3, -0.5), (3, NAN)]),
    ("central_interval", "if", [(0, 0.9), (1, 0.6827), (2, 0.95), (5, 0.9), (10, 0.99),
                                (100, 0.6827), (1000, 0.95), (1000001, 0.9), (4, 1.0)]),
    ("asimov_discovery_z", "ff", [(0.0, 1.0), (1e-12, 1.0), (1e-6, 1.0), (1e-3, 100.0),
                                  (0.1, 1.0), (0.4999, 1.0), (0.5, 1.0), (0.6, 1.0), (1.0, 1.0),
                                  (5.0, 1.0), (10.0, 100.0), (100.0, 10.0), (1e6, 1.0),
                                  (3.0, 1e-3), (2.5e-8, 1e8), (-1.0, 1.0), (NAN, 1.0),
                                  (1.0, 0.0), (1.0, -1.0), (1.0, INF), (INF, 1.0),
                                  (1e300, 1e-300)]),
    ("asimov_discovery_z_unc", "fff", [(5.0, 10.0, 0.0), (5.0, 10.0, 1.0), (5.0, 10.0, 3.0),
                                       (5.0, 10.0, 10.0), (1e-6, 10.0, 1.0), (1e-3, 10.0, 0.1),
                                       (1.0, 100.0, 10.0), (50.0, 100.0, 10.0), (10.0, 1.0, 0.1),
                                       (100.0, 1000.0, 100.0), (1.0, 1.0, 1e-10),
                                       (1.0, 1.0, 1e-200), (2.0, 3.0, 1e5), (4.999, 10.0, 2.0),
                                       (5.001, 10.0, 2.0), (1.0, 2.0, -1.0), (1.0, 2.0, NAN),
                                       (-1.0, 2.0, 1.0), (1.0, 0.0, 1.0)]),
    ("asimov_exclusion_z", "ff", [(0.0, 1.0), (1e-12, 1.0), (1e-6, 1.0), (1e-3, 100.0),
                                  (0.3, 1.0), (0.5, 1.0), (0.6, 1.0), (2.0, 1.0), (10.0, 100.0),
                                  (100.0, 10.0), (1e6, 1.0), (2.5e-8, 1e8), (-1.0, 1.0),
                                  (1.0, 0.0), (NAN, 1.0)]),
    ("discovery_p_value", "if", [(1, 1e-9), (1, 0.5), (3, 1.0), (5, 0.2), (10, 3.2), (20, 5.0),
                                 (50, 10.0), (100, 50.0), (1000, 900.0), (4, 4.0), (3, 10.0),
                                 (1000, 700.0), (0, 1.0), (2, 0.0), (2, -1.0), (200, 1.0),
                                 (1000001, 1.0)]),
    ("lr_discovery_z", "if", [(0, 3.0), (1, 3.0), (3, 3.0), (4, 3.2), (3, 3.0000001),
                              (10, 3.2), (100, 50.0), (1000, 1000.5), (1000000, 999000.0),
                              (1, 1e-6), (5, 1e6), (2, 3.5), (1000001, 1.0), (1, 0.0),
                              (1, NAN)]),
    ("discovery_count", "ff", [(0.1, 3.0), (1.0, 3.0), (1.0, 5.0), (3.2, 5.0), (10.0, 5.0),
                               (100.0, 5.0), (1000.0, 3.0), (0.01, 5.0), (50.0, 2.0),
                               (10000.0, 5.0), (0.0, 3.0), (1.0, 0.0), (1.0, NAN),
                               (1e-30, 1.0)]),
    ("cls_values", "iff", [(0, 1.0, 0.0), (0, 2.3, 0.0), (0, 2.3, 3.0), (3, 5.0, 3.0),
                           (10, 5.0, 8.0), (5, 0.0, 2.0), (2, 10.0, 1.0), (50, 20.0, 40.0),
                           (0, 30.0, 10.0), (1000001, 1.0, 1.0), (1, -1.0, 1.0),
                           (1, 1.0, NAN)]),
    ("cls_upper_limit", "iff", [(0, 0.0, 0.95), (0, 3.0, 0.95), (1, 0.5, 0.9), (3, 2.0, 0.95),
                                (5, 3.2, 0.9), (10, 10.0, 0.95), (10, 2.0, 0.95),
                                (20, 30.0, 0.9), (100, 90.0, 0.95), (2, 10.0, 0.95),
                                (2, 1.0, 1.0), (2, -1.0, 0.9)]),
    ("cls_expected_limits", "ff", [(0.5, 0.95), (1.0, 0.95), (3.0, 0.95), (5.5, 0.9),
                                   (10.0, 0.95), (30.0, 0.95), (0.0, 0.95), (3.0, 0.0)]),
    ("fc_acceptance", "fff", [(0.0, 0.0, 0.9), (0.5, 3.0, 0.9), (1.0, 3.0, 0.9),
                              (2.5, 3.0, 0.9), (4.0, 0.0, 0.9), (10.0, 3.0, 0.9),
                              (0.7, 0.0, 0.95), (5.0, 0.5, 0.95), (20.0, 5.0, 0.68),
                              (50.0, 50.0, 0.9), (-1.0, 3.0, 0.9), (1.0, NAN, 0.9),
                              (1.0, 3.0, 1.0)]),
    ("fc_interval", "iffff", [(0, 0.0, 0.9, 0.01, 10.005), (0, 3.0, 0.9, 0.01, 10.005),
                                   (1, 0.0, 0.9, 0.01, 10.005), (3, 3.0, 0.9, 0.01, 15.005),
                                   (5, 1.0, 0.95, 0.01, 20.005), (10, 3.0, 0.9, 0.02, 30.01),
                                   (2, 5.0, 0.9, 0.01, 15.005), (4, 0.5, 0.68, 0.01, 15.005),
                                   (20, 0.0, 0.9, 0.01, 5.005), (3, 3.0, 0.9, 0.0, 15.0),
                                   (3, 3.0, 0.9, 1e-6, 15.0), (3, 3.0, 1.5, 0.01, 15.005)]),
    ("p_value_from_q", "f", [(0.0,), (1e-10,), (0.5,), (1.0,), (2.7055,), (3.84,), (9.0,),
                             (25.0,), (100.0,), (1400.0,), (-1.0,), (NAN,), (INF,)]),
    ("p_value_q_tilde", "ff", [(0.0, 1.0), (0.5, 1.0), (1.0, 1.0), (1.0000001, 1.0), (4.0, 1.0),
                               (9.0, 2.0), (25.0, 1.0), (0.3, 0.1), (10.0, 0.5), (100.0, 3.0),
                               (-1.0, 1.0), (1.0, 0.0), (1.0, NAN)]),
    ("cls_from_q", "ff", [(0.0, 0.0), (2.706, 2.706), (1.0, 4.0), (4.0, 1.0), (9.0, 16.0),
                          (16.0, 9.0), (2.706, 0.0), (25.0, 25.0), (100.0, 0.0),
                          (1500.0, 0.0), (-1.0, 1.0), (1.0, NAN)]),
    ("expected_cls_limit", "fff", [(1.0, 0.95, 0.0), (1.0, 0.95, -2.0), (1.0, 0.95, -1.0),
                                   (1.0, 0.95, 1.0), (1.0, 0.95, 2.0), (0.3, 0.9, 0.0),
                                   (2.0, 0.99, 1.0), (1.0, 0.95, -8.0), (1.0, 0.95, 10.0),
                                   (0.0, 0.95, 0.0), (1.0, 1.0, 0.0), (1.0, 0.95, NAN)]),
    ("li_ma_z", "iif", [(0, 0, 0.2), (0, 10, 0.2), (10, 0, 0.2), (10, 20, 0.5),
                        (10, 20, 0.5000001), (15, 40, 0.25), (100, 200, 0.4), (1000, 1000, 1.0),
                        (1000, 1001, 1.0), (5, 1000, 0.001), (1000000, 999000, 1.0),
                        (50, 10, 1.0), (3, 100, 0.1), (1, 1, 0.0), (1000001, 1, 1.0)]),
    ("onoff_profile_b", "iiff", [(0, 0, 1.0, 0.0), (10, 20, 2.0, 0.0), (10, 20, 2.0, 3.0),
                                 (10, 20, 2.0, 100.0), (0, 5, 1.0, 2.0), (5, 0, 1.0, 2.0),
                                 (100, 1000, 10.0, 1e-8), (100, 1000, 10.0, 1e8),
                                 (3, 7, 0.5, 1.5), (1, 1, 0.0, 1.0), (1, 1, 1.0, -1.0)]),
    ("onoff_q", "iiff", [(10, 20, 2.0, 0.0), (10, 20, 2.0, 3.0), (10, 20, 2.0, 30.0),
                         (0, 5, 1.0, 2.0), (5, 0, 1.0, 2.0), (100, 1000, 10.0, 1e-8),
                         (3, 7, 0.5, 1.5), (40, 100, 4.0, 15.0), (1000, 10, 0.01, 5.0),
                         (1, 1, NAN, 1.0)]),
    ("gross_vitells_p_global", "fff", [(0.0, 0.0, 0.0), (9.0, 0.0, 0.0), (16.0, 2.5, 1.0),
                                       (25.0, 10.0, 0.5), (36.0, 4.1, 1.0), (100.0, 1.0, 0.5),
                                       (4.0, 10.0, 1.0), (1400.0, 1.0, 0.0), (-1.0, 1.0, 0.0),
                                       (1.0, NAN, 0.0)]),
    ("trials_factor", "fff", [(9.0, 0.0, 0.0), (16.0, 2.5, 1.0), (25.0, 10.0, 0.5),
                              (36.0, 4.1, 1.0), (100.0, 1.0, 0.5), (4.0, 10.0, 1.0),
                              (1500.0, 1.0, 0.0), (1.0, 1.0, -1.0)]),
    ("sidak_p_global", "ff", [(0.0, 10.0), (1e-12, 100.0), (1e-7, 1000.0), (0.01, 10.0),
                              (0.5, 2.0), (1.0, 5.0), (0.3, 1.0), (1e-20, 1e6), (0.1, 1.5),
                              (-0.1, 2.0), (1.1, 2.0), (0.1, 0.5), (NAN, 2.0)]),
]

DISCRETE = {"discovery_count", "fc_acceptance", "fc_interval"}


def rnd(v: float, typ: str) -> float:
    """Return the value rounded to the type, as a Python float (inf when it overflows)."""
    with np.errstate(over="ignore"):
        return TYPES[typ][2](v)


def text(v: float) -> str:
    """Return a float as text that round-trips."""
    return repr(float(v))


def call(ar: object, fn: str, args: list) -> list:
    """Return the result vector of one function in one arithmetic."""
    f: Callable[..., Any] = getattr(fm, fn)
    with np.errstate(all="ignore"):
        out = f(ar, *args)
    return list(out) if isinstance(out, list) else [out]


def guarded(fn: Callable[[], Any]) -> tuple[str | None, Any]:
    """(error text or None, value)."""
    try:
        return None, fn()
    except fm.InvalidInputError as e:
        return f"InvalidInput:{e.args[0]}", None
    except fm.NoValueError:
        return "NoValue", None


def pow2_at_least(v: float) -> float:
    """Return the smallest power of two >= v, at least 16."""
    k = 16.0
    while k < v:
        k *= 2.0
    return k


def asymptotic_models(g: Gen, fn: str, model_args: list, label: str) -> list:
    """Return the larger float error across both perturbed erfc models."""
    models = []
    for direction in (-1.0, 1.0):
        def erfc(x: object, dir_value: float = direction) -> object:
            return _perturbed_erfc(g.typ, dir_value, cast("float", x))

        perturbed = dataclasses.replace(g.ar, erfc=erfc)
        perr, pmodel = guarded(lambda ar=perturbed: call(ar, fn, model_args))
        if perr is not None:
            msg = f"{g.typ} {fn} {label}: perturbed float model gives {perr}"
            raise SystemExit(msg)
        models.append(pmodel)
    return models


def _perturbed_erfc(typ: str, direction: float, x: float) -> object:
    """Return math.erfc with a tail error and two ulps in the chosen direction."""
    np_t = TYPES[typ][2]
    eps = TYPES[typ][1]
    target = np_t(INF if direction > 0 else -INF)
    value = np_t(math.erfc(x))
    value = np_t(value * (1.0 + direction * max(2.0, x * x) * eps))
    for _ in range(2):
        value = np.nextafter(value, target)
    return np_t(value)


def float_models(g: Gen, fn: str, model_args: list, label: str, model: list) -> list:
    """Select the float models used to measure the tolerance factor."""
    if fn not in ASYMPTOTIC_FNS:
        return [model]
    return asymptotic_models(g, fn, model_args, label)


class Gen:
    """Rows of one type."""

    def __init__(self, typ: str) -> None:
        """Start an empty file of type typ."""
        self.typ = typ
        self.ar, self.eps, self.np_t = TYPES[typ]
        self.rows: list[list[str]] = []
        self.worst: dict[str, float] = {}
        self.dropped: dict[str, int] = {}
        self.x_dropped = 0
        self.s_max = mpf(0)
        self.loose = 0

    def add(self, head: tuple[str, str, str], err: str | None, o: list | None,
            extra: tuple[list | None, list | None, list | None] = (None, None, None)) -> None:
        """Add the rows of one case: head is (fn, label, args text), extra is (scale, k, x)."""
        fn, label, args_txt = head
        scale, k, x = extra
        if err is not None:
            self.rows.append([fn, label, args_txt, "0", err, "-", "-", "-", "-"])
            return
        for i, ov in enumerate(o or []):
            sc = scale[i] if scale else abs(float(ov))
            kk = k[i] if k else 16.0
            xv = "-" if x is None or x[i] is None else text(x[i])
            self.rows.append([fn, label, args_txt, str(i), "-", text(float(ov)), text(sc),
                              text(kk), xv])

    def drop(self, fn: str) -> None:
        """Count a case left out for this type."""
        self.dropped[fn] = self.dropped.get(fn, 0) + 1


def typed_args(pattern: str, case: tuple, typ: str) -> tuple[list, list, str]:
    """(mp inputs, model inputs, args text) of one case."""
    mp_args, model_args, txt = [], [], []
    ar = TYPES[typ][0]
    for kind, v in zip(pattern, case, strict=True):
        if kind == COUNT:
            mp_args.append(v)
            model_args.append(v)
            txt.append(str(v))
        else:
            r = rnd(v, typ)
            mp_args.append(mpf(r.item()))  # mpmath does not accept numpy.float32
            model_args.append(ar.c(r))
            txt.append(text(r))
    return mp_args, model_args, ",".join(txt)


def label_of(fn: str, case: tuple) -> str:
    """Return a readable unique label: the inputs joined by _."""
    del fn
    return "_".join(str(v) for v in case).replace(" ", "")


def s_route(fn: str, a: list, o: list) -> list | None:
    """Route S values of one case (mp), or None when the function has none here."""
    s_map: dict[str, Callable[[], list]] = {
        "normal_sf": lambda: [fm.s_normal_sf(a[0])],
        "normal_cdf": lambda: [fm.s_normal_sf(-a[0])],
        "z_from_p": lambda: [fm.s_z_from_p(a[0])],
        "poisson_pmf": lambda: [fm.s_pmf(a[0], a[1])],
        "poisson_cdf": lambda: [fm.s_cdf(a[0], a[1])],
        "poisson_sf": lambda: [fm.s_sf(a[0], a[1])],
        "upper_limit": lambda: [fm.s_upper(a[0], 1 - a[1])],
        "lower_limit": lambda: [fm.s_lower(a[0], 1 - a[1])],
        "central_interval": lambda: [fm.s_lower(a[0], (1 - a[1]) / 2),
                                     fm.s_upper(a[0], (1 - a[1]) / 2)],
        "asimov_discovery_z": lambda: [mp.sqrt(2 * ((a[0] + a[1]) * mp.log(1 + a[0] / a[1])
                                                    - a[0]))],
        "asimov_discovery_z_unc": lambda: [fm.s_asimov_unc(a[0], a[1], s_sigma(a[2]))],
        "asimov_exclusion_z": lambda: [mp.sqrt(2 * (a[0] - a[1] * mp.log(1 + a[0] / a[1])))],
        "discovery_p_value": lambda: [fm.s_sf(a[0], a[1]),
                                      fm.s_z_from_p(fm.s_sf(a[0], a[1]))],
        "lr_discovery_z": lambda: [s_lr(a[0], a[1])],
        "cls_values": lambda: [fm.s_cdf(a[0], a[1] + a[2]), fm.s_cdf(a[0], a[2]),
                               fm.s_cdf(a[0], a[1] + a[2]) / fm.s_cdf(a[0], a[2])],
        "cls_upper_limit": lambda: [fm.s_cls_limit(a[0], a[1], 1 - a[2])],
        "p_value_from_q": lambda: [mp.gammainc(mpf(1) / 2, a[0] / 2)
                                   / (2 * mp.sqrt(mp.pi)), mp.sqrt(a[0])],
        "p_value_q_tilde": lambda: [fm.s_q_tilde_p(a[0], a[1]), o[1]],
        "cls_from_q": lambda: [fm.s_normal_sf(mp.sqrt(a[0]))
                               / (1 - fm.s_normal_sf(mp.sqrt(a[1]) - mp.sqrt(a[0])))],
        "expected_cls_limit": lambda: [s_expected(a[0], a[1], a[2])],
        "li_ma_z": lambda: [fm.s_li_ma(a[0], a[1], a[2])],
        "onoff_profile_b": lambda: [fm.s_onoff_b(a[0], a[1], a[2], a[3])],
        "onoff_q": lambda: [fm.s_onoff_q(a[0], a[1], a[2], a[3])],
        "gross_vitells_p_global": lambda: [mp.gammainc(mpf(1) / 2, a[0] / 2)
                                           / (2 * mp.sqrt(mp.pi))
                                           + a[1] * mp.exp((a[2] - a[0]) / 2)],
        "trials_factor": lambda: [1 + a[1] * mp.exp((a[2] - a[0]) / 2)
                                  * (2 * mp.sqrt(mp.pi)) / mp.gammainc(mpf(1) / 2, a[0] / 2)],
        "sidak_p_global": lambda: [s_sidak(a[0], a[1])],
    }
    if fn == "cls_expected_limits":
        counts = fm.cls_quantile_counts(fm.MP, a[0])
        return [fm.s_cls_limit(n, a[0], 1 - a[1]) for n in counts]
    f = s_map.get(fn)
    return None if f is None else f()


def s_sigma(sigma: mpf) -> mpf:
    """Sigma, or 0 when its square underflows in the type."""
    return mpf(0) if sigma * sigma < mpf(fm.TYPE_TINY["tiny"]) * fm.TYPE_TINY["eps"] / 2 else sigma


def s_lr(n: int, b: mpf) -> mpf:
    """Return the likelihood-ratio significance in its log form."""
    if n == 0:
        return -mp.sqrt(2 * b)
    q = 2 * (n * mp.log(n / b) - n + b)
    z = mp.sqrt(q)
    return z if n >= b else -z


def s_expected(sigma: mpf, cl: mpf, nn: mpf) -> mpf:
    """Return the expected CLs limit by findroot of the asymptotic CLs at mu_hat = N sigma."""
    alpha = 1 - cl

    def f(mu: mpf) -> mpf:
        # CLs(mu) with q_mu = ((mu - mu_hat) / sigma)^2 and q_mu,A = (mu / sigma)^2.
        a = (mu - nn * sigma) / sigma
        return fm.s_normal_sf(a) / (1 - fm.s_normal_sf(mu / sigma - a)) - alpha

    lo, hi = max(nn * sigma, mpf(0)) + mpf(10) ** -30, (abs(nn) + 20) * sigma
    return fm.bisect_inc(f, lo, hi)


def s_sidak(p: mpf, t: mpf) -> mpf:
    """1 - (1 - p)^t at 120 digits."""
    with mp.workdps(120):
        return 1 - (1 - mpf(p)) ** mpf(t)


def margin_ok(m: mpf, typ: str) -> bool:
    """Return True when a decision margin is safe for the type."""
    return m >= MARGIN[typ]


def gen_case(g: Gen, fn: str, pattern: str, case: tuple) -> None:
    """All rows of one case for the type of g."""
    a, model_args, txt = typed_args(pattern, case, g.typ)
    label = label_of(fn, case)
    if fn in DISCRETE:
        gen_discrete(g, fn, a, txt, label)
        return
    err, o = guarded(lambda: call(fm.MP, fn, a))
    if err is not None:
        g.add((fn, label, txt), err, None)
        return
    tiny, big = float(np.finfo(g.np_t).tiny), float(np.finfo(g.np_t).max)
    if any(v != 0 and (abs(v) < tiny or abs(v) > big) for v in o):
        g.drop(fn)
        return
    if fn == "cls_expected_limits" and not counts_margin_ok(a[0], g.typ):
        g.drop(fn)
        return
    merr, model = guarded(lambda: call(g.ar, fn, model_args))
    if merr is not None:
        msg = f"{g.typ} {fn} {label}: float model gives {merr}, route O a value"
        raise SystemExit(msg)
    models = float_models(g, fn, model_args, label, model)
    check_s_route(g, (fn, label), a, o)
    ks, scales = k_and_scales(g, fn, o, model, models)
    xs = x_route(g, fn, a, o)
    g.add((fn, label, txt), None, [float(v) for v in o], (scales, ks, xs))


def check_s_route(g: Gen, head: tuple[str, str], a: list, o: list) -> None:
    """Compare route O with route S and record the largest relative difference."""
    fn, label = head
    s = s_route(fn, a, o)
    if s is None:
        return
    for ov, sv in zip(o, s, strict=True):
        d = abs(ov - sv)
        lim = S_LIMIT * abs(ov) if ov != 0 else mpf(10) ** -40
        if d > lim:
            msg = f"{g.typ} {fn} {label}: route O {ov} and route S {sv} differ"
            raise SystemExit(msg)
        if ov != 0:
            g.s_max = max(g.s_max, d / abs(ov))


def k_and_scales(g: Gen, fn: str, o: list, model: list, models: list) -> tuple[list, list]:
    """Return the tolerance factors k and the scales of the values of one case."""
    ks, scales = [], []
    for i, ov in enumerate(o):
        candidate_values = [candidate[i] for candidate in models]
        base_value = model[i]
        sc = abs(float(ov))
        if sc == 0:
            # o = 0: an absolute bound (scale 1) when the stated method gives a small value.
            e = max(abs(float(mv)) for mv in candidate_values) / g.eps
            if e == 0:
                ks.append(16.0)
                scales.append(0.0)
            else:
                base_e = abs(float(base_value)) / g.eps
                g.worst[fn] = max(g.worst.get(fn, 0.0), base_e)
                ks.append(pow2_at_least(4 * e))
                scales.append(1.0)
            continue
        e = max(float(abs(mpf(float(mv)) - ov) / (mpf(g.eps) * abs(ov)))
                for mv in candidate_values)
        base_e = float(abs(mpf(float(base_value)) - ov) / (mpf(g.eps) * abs(ov)))
        g.worst[fn] = max(g.worst.get(fn, 0.0), base_e)
        ks.append(pow2_at_least(4 * e))
        scales.append(sc)
    return ks, scales


def x_route(g: Gen, fn: str, a: list, o: list) -> list | None:
    """Return the route X values of one case, with None where X is dropped."""
    x = fm.x_values(fn, [float(v) for v in a])
    if x is None:
        return None
    xs = []
    for ov, xv in zip(o, x, strict=True):
        if math.isfinite(xv) and abs(xv - float(ov)) <= X_DROP * abs(float(ov)) + 1e-300:
            xs.append(xv)
        else:
            xs.append(None)
            g.x_dropped += 1
    return xs


def counts_margin_ok(b: mpf, typ: str) -> bool:
    """Return True when the quantile counts of cls_expected_limits are not near a tie."""
    for zq in (-2, -1, 0, 1, 2):
        q = mpf(1) / 2 if zq == 0 else 1 - fm.s_normal_sf(mpf(zq))
        n = 0
        while fm.s_cdf(n, b) < q:
            n += 1
        for m in (n - 1, n):
            if m >= 0 and abs(fm.s_cdf(m, b) - q) / q < MARGIN[typ]:
                return False
    return True


def gen_discrete(g: Gen, fn: str, a: list, txt: str, label: str) -> None:
    """Rows of the functions with counts or grid values as results."""
    head = (fn, label, txt)
    if fn == "discovery_count":
        gen_discovery_count(g, head, a)
        return
    with mp.workdps(30):
        if fn == "fc_acceptance":
            gen_fc_acceptance(g, head, a)
        else:
            gen_fc_interval(g, head, a)


def gen_discovery_count(g: Gen, head: tuple[str, str, str], a: list) -> None:
    """Rows of discovery_count."""
    fn = head[0]
    err, o = guarded(lambda: [fm.discovery_count(fm.MP, a[0], a[1])])
    if err is None:
        p0 = fm.s_normal_sf(a[1])
        n = o[0]
        ms = [abs(fm.s_sf(m, a[0]) - p0) / p0 for m in (n - 1, n) if m >= 1]
        if min(ms) < MARGIN[g.typ]:
            g.drop(fn)
            return
        x = fm.x_values(fn, [float(v) for v in a])
        xs = [x[0] if x and x[0] == n else None]
        g.add(head, None, [float(n)], ([0.0], [16.0], xs))
    else:
        g.add(head, err, None)


def gen_fc_acceptance(g: Gen, head: tuple[str, str, str], a: list) -> None:
    """Rows of fc_acceptance (inside the 30 digit context)."""
    fn, label, _ = head
    err, res = guarded(lambda: fm.fc_acceptance(a[0], a[1], a[2]))
    if err is not None:
        g.add(head, err, None)
        return
    (n1, n2), mg = res
    s1, s2 = fm.fc_accept_sorted(a[0], a[1], a[2])
    if (s1, s2) != (n1, n2):
        msg = f"{g.typ} {fn} {label}: route S {s1, s2} differs"
        raise SystemExit(msg)
    loose = not margin_ok(mg, g.typ)
    g.loose += loose
    sc = [1.0, 1.0] if loose else [0.0, 0.0]
    kk = [1.0625 / g.eps] * 2 if loose else [16.0, 16.0]
    g.add(head, None, [float(n1), float(n2)], (sc, kk, None))


def gen_fc_interval(g: Gen, head: tuple[str, str, str], a: list) -> None:
    """Rows of fc_interval (inside the 30 digit context)."""
    fn, label, _ = head
    err, res = guarded(lambda: fm.fc_interval(a[0], a[1], a[2], a[3], a[4]))
    if err is not None:
        g.add(head, err, None)
        return
    (k_lo, k_hi), vals, mg = res
    for k in (k_lo - 1, k_lo, k_hi, k_hi + 1):
        if k < 0:
            continue
        s1, s2 = fm.fc_accept_sorted(k * a[3], a[1], a[2])
        n1, n2, _ = fm.fc_accept(k * a[3], a[1], a[2])
        if (s1, s2) != (n1, n2):
            msg = f"{g.typ} {fn} {label}: route S differs at grid {k}"
            raise SystemExit(msg)
    loose = not margin_ok(mg, g.typ)
    g.loose += loose
    step = float(a[3])
    sc = [step, step] if loose else [abs(float(v)) for v in vals]
    kk = [1.0625 / g.eps] * 2 if loose else [16.0, 16.0]
    x = fm.x_fc_interval(a[0], float(a[1]), float(a[2]), step, float(a[4]))
    xs = None
    if x is not None:
        xs = [xv if abs(xv - float(v)) <= 1.0625 * step else None
              for xv, v in zip(x, vals, strict=True)]
    g.add(head, None, [float(v) for v in vals], (sc, kk, xs))


def header(g: Gen, date: str) -> list[str]:
    """Return the comment lines of a fixture file."""
    worst = ", ".join(f"{k} {v:.2f}" for k, v in sorted(g.worst.items()))
    dropped = ", ".join(f"{k} {v}" for k, v in sorted(g.dropped.items())) or "none"
    py = platform.python_version()
    eps = "2^-52" if g.typ == "f64" else "2^-23"
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {py}, mpmath "
         f"{mpmath.__version__}, numpy {np.__version__}, scipy {scipy.__version__}; date {date}"),
        (f"# type: {g.typ}; eps = {eps}; route O at 60 digits (30 digits for the decisions of "
         "fc_acceptance and fc_interval) from the inputs rounded to the type"),
        ("# route O: |y - o| <= k * eps * scale; a row with scale 0 must give o exactly; a row "
         "with o = 0 where the stated method gives a small value has scale 1 (absolute)"),
        ("# scale: |o| (0 for o = 0 and for the counts of discovery_count and fc_acceptance); "
         "for a decision with a margin below "
         f"{float(MARGIN[g.typ]):.0e} (fc_acceptance, fc_interval) the bound is one count or "
         "one grid step: scale 1 or step, k = 1.0625 / eps"),
        ("# k: the smallest power of two >= 4 * (largest error of the float model of the stated "
         "operations, in units of eps * scale), at least 16"),
        f"# largest error of the float model per function (eps * scale): {worst}",
        f"# decisions with the one-step bound: {g.loose}",
        ("# cases left out for this type (a result below the smallest normal value or above the "
         f"largest value of the type, or a near tie of a count): {dropped}"),
        ("# route X: scipy.stats and numpy float64 of the textbook forms; check "
         "|y - x| <= k * eps * scale + |x - o|; x dropped when |x - o| > 1e-06 |o| "
         f"(fc_interval: one step): {g.x_dropped} dropped"),
        f"# route S: largest |o - s| / |o| = {float(g.s_max):.2e} (limit 1e-25)",
        "# error: InvalidInput:<name> (the first argument that fails its rule) or NoValue",
    ]


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    FIX.mkdir(parents=True, exist_ok=True)
    names = {"f64": "cases.tsv", "f32": "cases_f32.tsv"}
    counts = {}
    for typ in ("f64", "f32"):
        g = Gen(typ)
        fm.TYPE_TINY["tiny"] = float(np.finfo(TYPES[typ][2]).tiny)
        fm.TYPE_TINY["max"] = float(np.finfo(TYPES[typ][2]).max)
        fm.TYPE_TINY["eps"] = float(np.finfo(TYPES[typ][2]).eps)
        for fn, pattern, cases in CASES:
            for case in cases:
                gen_case(g, fn, pattern, case)
        lines = [*header(g, date), "\t".join(COLUMNS)]
        lines += ["\t".join(r) for r in g.rows]
        (FIX / names[typ]).write_text("\n".join(lines) + "\n", encoding="utf-8")
        counts[typ] = len(g.rows)
        print(f"{typ}: {len(g.rows)} rows, dropped {g.dropped}, loose {g.loose}")
    manifest = ["# sha256 rows path (written by tools/oracle/gen_fixtures.py)"]
    manifest += [f"{sha(FIX / names[t])} {counts[t]} tests/fixtures/{names[t]}" for t in names]
    manifest += [f"{sha(HERE / f)} 0 tools/oracle/{f}" for f in ("formulas.py",
                                                                 "gen_fixtures.py")]
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
