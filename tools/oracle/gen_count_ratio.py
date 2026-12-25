"""Reference values for the count ratio and hardness ratio limits (mpmath at 60 digits).

Run: python3 -I tools/oracle/gen_count_ratio.py > tests/data/count_ratio.tsv

The limits of the binomial fraction p = a / (a + b) are the roots of the binomial sums
(Clopper-Pearson), or the Wilson roots, or the Bayes quantiles of the beta law as a binomial
sum. Then r = p / (1 - p) * eb / ea and h = (r - 1) / (r + 1). A missing upper limit is `none`.
Each row is `kind<TAB>args<TAB>values`.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable

mp.mp.dps = 60


def fmt(v: object) -> str:
    """Write a number with 40 digits, or the word none."""
    if v is None:
        return "none"
    if isinstance(v, (int, str)):
        return str(v)
    return str(mp.nstr(v, 40))


def row(kind: str, args: list, vals: list) -> None:
    """Print one row."""
    print(kind + "\t" + "|".join(fmt(a) for a in args) + "\t" + " ".join(fmt(v) for v in vals))


def upper_tail(k: int, n: int, p: mp.mpf) -> mp.mpf:
    """Return P(K >= k) for K ~ Bin(n, p) by the sum."""
    return mp.fsum(mp.binomial(n, j) * p**j * (1 - p) ** (n - j) for j in range(k, n + 1))


def lower_tail(k: int, n: int, p: mp.mpf) -> mp.mpf:
    """Return P(K <= k) for K ~ Bin(n, p) by the sum."""
    return mp.fsum(mp.binomial(n, j) * p**j * (1 - p) ** (n - j) for j in range(k + 1))


def bisect(f: Callable[[mp.mpf], mp.mpf], target: mp.mpf, *, increasing: bool) -> mp.mpf:
    """Return x in (0, 1) with f(x) = target; f is monotone."""
    lo, hi = mp.mpf(0), mp.mpf(1)
    for _ in range(200):
        mid = (lo + hi) / 2
        if (f(mid) < target) == increasing:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def exact(k: int, n: int, al: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the Clopper-Pearson limits of p."""
    lo = mp.mpf(0) if k == 0 else bisect(lambda p: upper_tail(k, n, p), al / 2, increasing=True)
    hi = mp.mpf(1) if k == n else bisect(lambda p: lower_tail(k, n, p), al / 2, increasing=False)
    return lo, hi


def wilson(k: int, n: int, al: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the Wilson limits of p."""
    z = mp.sqrt(2) * mp.erfinv(1 - al)
    root = z * mp.sqrt(mp.mpf(k) * (n - k) / n + z * z / 4)
    lo = max((k + z * z / 2 - root) / (n + z * z), mp.mpf(0))
    hi = mp.mpf(1) if k == n else min((k + z * z / 2 + root) / (n + z * z), mp.mpf(1))
    return lo, hi


def bayes(k: int, n: int, al: mp.mpf, pa: mp.mpf, pb: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the equal-tailed Beta(k + pa, n - k + pb) limits of p."""
    a, b = k + pa, n - k + pb

    def cdf(x: mp.mpf) -> mp.mpf:
        return mp.betainc(a, b, 0, x, regularized=True)

    return bisect(cdf, al / 2, increasing=True), bisect(cdf, 1 - al / 2, increasing=True)


def ratio(p: mp.mpf, scale: mp.mpf) -> mp.mpf | None:
    """Return p / (1 - p) * scale, or None for p = 1."""
    return None if p >= 1 else p / (1 - p) * scale


def hardness(r: mp.mpf | None) -> mp.mpf:
    """Return (r - 1) / (r + 1); an absent r is 1."""
    return mp.mpf(1) if r is None else (r - 1) / (r + 1)


def main() -> None:
    """Print the rows."""
    print("# generator: tools/oracle/gen_count_ratio.py mpmath " + mp.__version__ + " dps 60")
    cases = [
        (5, 2, "1", "1", "0.9"),
        (5, 0, "1", "1", "0.9"),
        (0, 4, "1", "1", "0.9"),
        (3, 7, "2", "5", "0.683"),
        (12, 30, "3", "1", "0.95"),
        (80, 120, "1", "1.5", "0.683"),
        (200, 150, "4", "3", "0.99"),
    ]
    for a, b, ea, eb, cl in cases:
        al = 1 - mp.mpf(cl)
        scale = mp.mpf(eb) / mp.mpf(ea)
        n = a + b
        for method, (plo, phi), margs in [
            ("exact", exact(a, n, al), []),
            ("wilson", wilson(a, n, al), []),
            ("bayes", bayes(a, n, al, mp.mpf("0.5"), mp.mpf("0.5")), ["0.5", "0.5"]),
        ]:
            r_lo, r_hi = ratio(plo, scale) or mp.mpf(0), ratio(phi, scale)
            args = [a, b, ea, eb, cl, method, *margs]
            row("ratio", args, [r_lo, r_hi])
            row("hardness", args, [hardness(r_lo), hardness(r_hi)])


if __name__ == "__main__":
    main()
