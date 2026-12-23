"""Reference partial derivatives of the uncertain forms (mpmath, 50 digits).

Writes tests/data/uncertain_reference.tsv. Run: python3 tools/oracle/uncertain_reference.py

Each function is written here from the formulas of spec/*.yaml and of the module headers
(never from the Rust derivatives). A partial derivative is the numerical derivative of that
formula by mpmath at 50 digits, whose step error is far below the 1e-9 relative tolerance of
the replay in tests/uncertain.rs. The functions: asimov_discovery_z, asimov_discovery_z_unc,
asimov_exclusion_z, p_value_from_q, p_value_q_tilde, cls_from_q, expected_cls_limit,
gross_vitells_p_global, trials_factor, sidak_p_global, li_ma_z (n_on, n_off fixed counts; the
only real input is alpha).

Line format (tab separated): function, output index, inputs (`;` separated), value, gradient
(`;` separated). Inputs are the real inputs of the `_propagate` form, in its order.
"""

from __future__ import annotations

import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any

import mpmath
from mpmath import mp, mpf

if TYPE_CHECKING:
    from collections.abc import Callable

Num = Any
mp.dps = 50


def sf(z: Num) -> Num:
    """Compute reference formula sf."""
    return mpmath.erfc(z / mpmath.sqrt(2)) / 2


def cdf(z: Num) -> Num:
    """Compute reference formula cdf."""
    return mpmath.erfc(-z / mpmath.sqrt(2)) / 2


def zinv(p: Num) -> Num:
    """Return z with sf(z) = p, by root search at full precision."""
    return mpmath.findroot(lambda z: sf(z) - p, mpmath.sqrt(2) * mpmath.erfinv(1 - 2 * p))


def h(x: Num) -> Num:
    """Compute reference formula h."""
    return (1 + x) * mpmath.log(1 + x) - x


def g(x: Num) -> Num:
    """Compute reference formula g."""
    return mpmath.log(1 + x) - x


def disc(s: Num, b: Num) -> Num:
    """Compute reference formula disc."""
    return mpmath.sqrt(2 * b * h(s / b))


def excl(s: Num, b: Num) -> Num:
    """Compute reference formula excl."""
    return mpmath.sqrt(-2 * b * g(s / b))


def disc_unc(s: Num, b: Num, sg: Num) -> Num:
    """Compute reference formula disc_unc."""
    s2 = sg * sg
    d = b * b + (s + b) * s2
    a = s * b / d
    bb = s2 * s / (b * (b + s2))
    c = b * b / s2
    return mpmath.sqrt(2 * ((s + b) * mpmath.log(1 + a) - c * mpmath.log(1 + bb)))


def qtilde_p(q: Num, m: Num) -> Num:
    """Compute reference formula qtilde_p."""
    z = mpmath.sqrt(q) if q <= m * m else (q + m * m) / (2 * m)
    return sf(z)


def qtilde_z(q: Num, m: Num) -> Num:
    """Compute reference formula qtilde_z."""
    return mpmath.sqrt(q) if q <= m * m else (q + m * m) / (2 * m)


def cls(q: Num, qa: Num) -> Num:
    """Compute reference formula cls."""
    return sf(mpmath.sqrt(q)) / cdf(mpmath.sqrt(qa) - mpmath.sqrt(q))


def exp_limit(sigma: Num, cl: Num, n: Num) -> Num:
    """Compute reference formula exp_limit."""
    return sigma * (zinv((1 - cl) * cdf(n)) + n)


def gv(q: Num, n_ref: Num, q_ref: Num) -> Num:
    """Compute reference formula gv."""
    return sf(mpmath.sqrt(q)) + n_ref * mpmath.exp(-(q - q_ref) / 2)


def tf(q: Num, n_ref: Num, q_ref: Num) -> Num:
    """Compute reference formula tf."""
    return gv(q, n_ref, q_ref) / sf(mpmath.sqrt(q))


def sidak(p: Num, n: Num) -> Num:
    """Compute reference formula sidak."""
    return 1 - (1 - p) ** n


def lima(n_on: int, n_off: int) -> Callable[[Num], Num]:
    """Return Li-Ma Z as a function of alpha."""

    def f(alpha: Num) -> Num:
        """Li-Ma Z."""
        n = n_on + n_off
        t = n_on * mpmath.log((1 + alpha) / alpha * n_on / n) if n_on else mpf(0)
        t += n_off * mpmath.log((1 + alpha) * n_off / n) if n_off else mpf(0)
        sign = 1 if n_on - alpha * n_off >= 0 else -1
        return sign * mpmath.sqrt(2 * t)

    return f


def pq_p(q: Num) -> Num:
    """P value from q."""
    return sf(mpmath.sqrt(q))


def pq_z(q: Num) -> Num:
    """Z from q."""
    return mpmath.sqrt(q)


CASES = [
    ("asimov_discovery_z", [disc], [(10, 100), (0.3, 1), (5, 2), (100, 4)]),
    ("asimov_exclusion_z", [excl], [(10, 100), (0.3, 1), (5, 2), (100, 4)]),
    (
        "asimov_discovery_z_unc",
        [disc_unc],
        [(10, 100, 5), (3, 4, 1), (30, 20, 8), (50, 40, 2)],
    ),
    (
        "p_value_from_q",
        [pq_p, pq_z],
        [(0.5,), (4,), (9,), (25,)],
    ),
    (
        "p_value_q_tilde",
        [qtilde_p, qtilde_z],
        [(1, 2), (3, 2), (9, 2), (16, 1.5), (0.2, 3)],
    ),
    ("cls_from_q", [cls], [(2, 6), (0.5, 4), (9, 16), (1, 1.5)]),
    (
        "expected_cls_limit",
        [exp_limit],
        [(1, 0.95, 0), (2, 0.9, 1), (1.5, 0.95, -1), (1, 0.6, 0.5), (1, 0.99, 2)],
    ),
    (
        "gross_vitells_p_global",
        [gv],
        [(9, 3, 1), (16, 2, 0.5), (4, 5, 1), (25, 1, 0)],
    ),
    ("trials_factor", [tf], [(9, 3, 1), (16, 2, 0.5), (4, 5, 1)]),
    ("sidak_p_global", [sidak], [(0.01, 5), (0.1, 3.5), (0.5, 2)]),
]


def line(name: str, idx: object, f: Callable[..., Num], point: tuple) -> str:
    """Format one reference row."""
    args = [mpf(str(x)) for x in point]
    value = f(*args)
    grad = []
    for i in range(len(args)):

        def partial(x: Num, i: int = i) -> Num:
            """Vary input i."""
            a = args.copy()
            a[i] = x
            return f(*a)

        grad.append(mpmath.diff(partial, args[i]))

    def fmt(v: Num) -> str:
        """Format at 45 digits."""
        return str(mpmath.nstr(v, 45, strip_zeros=False))

    return "\t".join(
        [
            name,
            str(idx),
            ";".join(str(x) for x in point),
            fmt(value),
            ";".join(fmt(x) for x in grad),
        ]
    )


def main(out: Path) -> None:
    """Write the reference table to out."""
    rows = ["# Generated by tools/oracle/uncertain_reference.py; do not edit."]
    for name, outs, points in CASES:
        for point in points:
            for idx, f in enumerate(outs):
                rows.append(line(name, idx, f, point))
    for n_on, n_off, alpha in [(10, 20, 0.4), (30, 10, 0.2), (5, 40, 0.25), (50, 50, 0.3)]:
        row = line("li_ma_z", 0, lima(n_on, n_off), (alpha,))
        rows.append(row.replace("li_ma_z\t0\t", f"li_ma_z\t{n_on}:{n_off}\t", 1))
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[2]
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else root / "tests/data/uncertain_reference.tsv")
