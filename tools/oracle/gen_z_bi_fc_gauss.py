"""Reference values for onoff_p_bi, onoff_z_bi and the Gaussian Feldman-Cousins functions.

Run: python3 -I tools/oracle/gen_z_bi_fc_gauss.py > tests/data/z_bi_fc_gauss.tsv

The file shares no code with the crate. Each row is `kind<TAB>args<TAB>values` (numbers separated
by spaces). Every float argument is first rounded to float64 and then used exactly.

- `zbi`: `n_on|n_off|tau` gives `p z`. p is the exact binomial sum with fractions when
  n_on + n_off <= 60, else mpmath `betainc` at 45 digits. Z = sqrt(2) erfinv(1 - 2 p).
- `fcacc`: `m|cl` gives `x1 x2`, the acceptance interval of the order rule (R(x1) = R(x2),
  Phi(x2 - m) - Phi(x1 - m) = cl) by bisection at 45 digits.
- `fcint`: `x|cl` gives `m_lo m_hi`, the confidence interval by bisection over m.
- `fccov`: `m|cl` gives the coverage Phi(x2 - m) - Phi(x1 - m) of the oracle interval.
"""

from __future__ import annotations

from fractions import Fraction
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable

mp.mp.dps = 45


def fmt(v: object) -> str:
    """Write a number with 40 digits."""
    if isinstance(v, (int, str)):
        return str(v)
    return str(mp.nstr(v, 40))


def row(kind: str, args: list[str], vals: list) -> None:
    """Print one row."""
    print(kind + "\t" + "|".join(args) + "\t" + " ".join(fmt(v) for v in vals))


def phi(z: mp.mpf) -> mp.mpf:
    """Return the standard normal distribution function."""
    return mp.erfc(-z / mp.sqrt(2)) / 2


def sf(z: mp.mpf) -> mp.mpf:
    """Return the standard normal upper tail."""
    return mp.erfc(z / mp.sqrt(2)) / 2


_ZCACHE: dict = {}


def z_of_p(p: mp.mpf) -> mp.mpf:
    """Z with sf(Z) = p (p in (0, 1))."""
    key = mp.nstr(p, 50)
    if key not in _ZCACHE:
        _ZCACHE[key] = _z_of_p(p)
    return _ZCACHE[key]


def _z_of_p(p: mp.mpf) -> mp.mpf:
    digits = 60 + max(0, int(-mp.log10(p))) + 20
    with mp.workdps(digits):
        return mp.sqrt(2) * mp.erfinv(1 - 2 * p)


def p_exact(n_on: int, n_off: int, tau: Fraction) -> mp.mpf:
    """Return the binomial tail sum as an exact fraction."""
    n = n_on + n_off
    rho = 1 / (1 + tau)
    total = Fraction(0)
    for j in range(n_on, n + 1):
        total += Fraction(_binom(n, j)) * rho**j * (1 - rho) ** (n - j)
    return mp.mpf(total.numerator) / mp.mpf(total.denominator)


def _binom(n: int, k: int) -> int:
    out = 1
    for i in range(1, k + 1):
        out = out * (n - k + i) // i
    return out


def p_beta(n_on: int, n_off: int, tau: Fraction) -> mp.mpf:
    """I_rho(n_on, 1 + n_off) by mpmath."""
    rho = mp.mpf(1) / (1 + mp.mpf(tau.numerator) / mp.mpf(tau.denominator))
    return mp.betainc(n_on, 1 + n_off, 0, rho, regularized=True)


def accept(m: mp.mpf, cl: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the acceptance interval of the order rule for m > 0."""
    d = z_of_p((1 - cl) / 2)
    if m >= d:
        return m - d, m + d

    def tails(x1: mp.mpf) -> mp.mpf:
        return sf(mp.sqrt(m * m - 2 * x1 * m)) + sf(m - x1) - (1 - cl)

    hi, lo = mp.mpf(0), mp.mpf(-1)
    while tails(lo) > 0:
        hi, lo = lo, lo * 2
    for _ in range(110):
        mid = (lo + hi) / 2
        if tails(mid) > 0:
            hi = mid
        else:
            lo = mid
    x1 = (lo + hi) / 2
    return x1, m + mp.sqrt(m * m - 2 * x1 * m)


def interval(x: mp.mpf, cl: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the confidence interval of m for the value x."""
    d = z_of_p((1 - cl) / 2)

    def bisect(g: Callable[[mp.mpf], mp.mpf], top: mp.mpf) -> mp.mpf:
        lo, hi = mp.mpf(0), top
        for _ in range(110):
            mid = (lo + hi) / 2
            if g(mid) < 0:
                lo = mid
            else:
                hi = mid
        return (lo + hi) / 2

    m_hi = x + d if x >= 0 else bisect(lambda m: accept(m, cl)[0] - x, d)
    x2_zero = z_of_p(1 - cl) if cl > mp.mpf(1) / 2 else mp.mpf(0)
    if x <= x2_zero:
        m_lo = mp.mpf(0)
    elif x >= 2 * d:
        m_lo = x - d
    else:
        m_lo = bisect(lambda m: accept(m, cl)[1] - x, d)
    return m_lo, m_hi


def main() -> None:
    """Print every row."""
    print("# generator: tools/oracle/gen_z_bi_fc_gauss.py, mpmath", mp.__version__, "45 digits")
    zbi = [
        (1, 0, 1.0),
        (1, 1, 1.0),
        (2, 1, 0.5),
        (3, 0, 0.25),
        (0, 5, 1.0),
        (5, 5, 2.0),
        (10, 3, 0.5),
        (7, 20, 4.0),
        (20, 20, 1.0),
        (30, 10, 0.125),
        (12, 40, 3.0),
        (59, 1, 1.0),
        (1, 59, 1.0),
        (30, 30, 0.5),
        (60, 0, 8.0),
        (200, 100, 0.5),
        (1000, 5000, 4.0),
        (500, 400, 1.25),
        (1000, 0, 1.0),
        (2000, 1000, 2.0),
        (100, 1000000, 8000.0),
        (300, 200, 0.75),
        (40, 1, 0.1),
        (5, 100, 20.0),
    ]
    for n_on, n_off, tau in zbi:
        t = Fraction(tau)
        p = p_exact(n_on, n_off, t) if n_on + n_off <= 60 else p_beta(n_on, n_off, t)
        if n_on == 0:
            row("zbi", [str(n_on), str(n_off), repr(tau)], [mp.mpf(1), "nan"])
        else:
            z = -z_of_p(1 - p) if p > mp.mpf(1) / 2 else z_of_p(p)
            row("zbi", [str(n_on), str(n_off), repr(tau)], [p, z])
    for cl in (0.9, 0.95, 0.6827, 0.99):
        c = mp.mpf(cl)
        for m in (0.001, 0.05, 0.2, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 5.0, 10.0):
            x1, x2 = accept(mp.mpf(m), c)
            row("fcacc", [repr(m), repr(cl)], [x1, x2])
            row("fccov", [repr(m), repr(cl)], [phi(x2 - mp.mpf(m)) - phi(x1 - mp.mpf(m))])
        for x in (-3.0, -1.0, -0.5, 0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 5.0, 10.0):
            lo, hi = interval(mp.mpf(x), c)
            row("fcint", [repr(x), repr(cl)], [lo, hi])


if __name__ == "__main__":
    main()
