"""Reference values for the beta, fraction and Cash functions (mpmath at 60 digits).

Run: python3 -I tools/oracle/gen_fraction_cash.py > tests/data/fraction_cash.tsv

The file shares no code with the crate. Each row is `kind<TAB>args<TAB>values`, the numbers
separated by spaces. The definitions are the ones of the function docs: the regularized
incomplete beta function by mpmath `betainc`, quantiles by bisection of it, the Poisson
likelihood terms by their sums, the profiled background by the root of the score equation.
"""

from __future__ import annotations

import mpmath as mp

mp.mp.dps = 60


def fmt(v: object) -> str:
    """Write a number with 40 digits."""
    if isinstance(v, (int, str)):
        return str(v)
    return mp.nstr(v, 40)


def row(kind: str, args: list, vals: list) -> None:
    """Print one row."""
    print(kind + "\t" + "|".join(fmt(a) for a in args) + "\t" + " ".join(fmt(v) for v in vals))


def binom_tail(x: mp.mpf, a: mp.mpf, b: mp.mpf) -> mp.mpf:
    """I_x(a, b) for whole a and b as the binomial tail P(K >= a), K ~ Bin(a + b - 1, x)."""
    big_n = int(a + b - 1)
    k0 = int(a)
    ratio = x / (1 - x)

    def logp(k: int) -> mp.mpf:
        return (
            mp.loggamma(big_n + 1)
            - mp.loggamma(k + 1)
            - mp.loggamma(big_n - k + 1)
            + k * mp.log(x)
            + (big_n - k) * mp.log(1 - x)
        )

    if k0 > big_n * x:
        k, term, total = k0, mp.exp(logp(k0)), mp.mpf(0)
        while True:
            total += term
            term = term * (big_n - k) / (k + 1) * ratio
            k += 1
            if term < total * mp.mpf(10) ** -65 and k > big_n * x:
                return total
    k, term, total = k0 - 1, mp.exp(logp(k0 - 1)), mp.mpf(0)
    while k >= 0:
        total += term
        term = term * k / (big_n - k + 1) / ratio
        k -= 1
        if term < total * mp.mpf(10) ** -65 and k < big_n * x:
            break
    return 1 - total


def cdf(x: mp.mpf, a: mp.mpf, b: mp.mpf) -> mp.mpf:
    """Return the regularized incomplete beta function."""
    if a == int(a) and b == int(b) and a + b > 3000:
        return binom_tail(x, a, b)
    if x > (a + 1) / (a + b + 2):
        return 1 - mp.betainc(b, a, 0, 1 - x, regularized=True)
    return mp.betainc(a, b, 0, x, regularized=True)


def quantile(p: mp.mpf, a: mp.mpf, b: mp.mpf) -> mp.mpf:
    """Return the p quantile of the beta law by bisection."""
    lo, hi = mp.mpf(0), mp.mpf(1)
    for _ in range(220):
        mid = (lo + hi) / 2
        if cdf(mid, a, b) >= p:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2


def h(n: int, m: mp.mpf) -> mp.mpf:
    """Return the deviance term 2 (m - n + n ln(n / m)) of one bin."""
    if n == 0:
        return 2 * m
    return 2 * (m - n + n * mp.log(mp.mpf(n) / m))


def profile_b(n_on: int, n_off: int, tau: mp.mpf, s: mp.mpf) -> mp.mpf:
    """Return the best background: the positive root of the score equation."""
    u = 1 + tau
    big_n = n_on + n_off
    bq = u * s - big_n
    return (-bq + mp.sqrt(bq * bq + 4 * u * n_off * s)) / (2 * u)


def wterm(n_on: int, n_off: int, tau: mp.mpf, s: mp.mpf) -> mp.mpf:
    """Return the onoff deviance of one bin."""
    b = profile_b(n_on, n_off, tau, s)
    e_on, e_off = s + b, tau * b
    return h(n_on, e_on) + h(n_off, e_off)


def expected(m: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the mean and the variance of the C statistic term of one bin."""
    width = 12 * mp.sqrt(m)
    ns = [n for n in range(int(m + width + 41)) if n >= m - width]
    pm = {n: mp.exp(-m + n * mp.log(m) - mp.loggamma(n + 1)) for n in ns}
    mean = sum(pm[n] * h(n, m) for n in ns)
    var = sum(pm[n] * (h(n, m) - mean) ** 2 for n in ns)
    return mean, var


def main() -> None:
    """Print the rows."""
    print("# generator: tools/oracle/gen_fraction_cash.py mpmath " + mp.__version__ + " dps 60")
    for x, a, b in [
        ("0.3", 1, 1),
        ("0.5", "2.5", "3.5"),
        ("0.01", "0.5", 200),
        ("0.9", 50, 5),
        ("0.5", 500000, 500001),
        ("0.4985", 500000, 500001),
        ("0.0012", 2, 1000),
        ("0.3333", 700000, 1400000),
        ("0.7", "0.001", "0.001"),
        ("0.999", 30, "0.7"),
    ]:
        row("beta_cdf", [x, a, b], [cdf(mp.mpf(x), mp.mpf(a), mp.mpf(b))])
    for p, a, b in [("0.1587", 3, 7), ("0.5", 1, 1), ("0.975", "0.5", "10.5"), ("0.025", 20, 5)]:
        row("beta_quantile", [p, a, b], [quantile(mp.mpf(p), mp.mpf(a), mp.mpf(b))])
    cases = [(0, 5, "0.683"), (3, 10, "0.9"), (10, 10, "0.95"), (7, 30, "0.683"), (1, 2, "0.99")]
    for k, n, cl in cases:
        al = 1 - mp.mpf(cl)
        for pa, pb in [(1, 1), ("0.5", "0.5")]:
            a, b = k + mp.mpf(pa), n - k + mp.mpf(pb)
            row("bayes", [k, n, cl, pa, pb], [quantile(al / 2, a, b), quantile(1 - al / 2, a, b)])
        a, b = k + 1, n - k + 1
        row("median", [k, n, 1, 1], [quantile(mp.mpf(1) / 2, a, b)])
        lo = mp.mpf(0) if k == 0 else quantile(al / 2, k, n - k + 1)
        hi = mp.mpf(1) if k == n else quantile(1 - al / 2, k + 1, n - k)
        row("exact", [k, n, cl], [lo, hi])
        z = mp.sqrt(2) * mp.erfinv(1 - al)
        hi_w = (k + z * z / 2 + z * mp.sqrt(mp.mpf(k) * (n - k) / n + z * z / 4)) / (n + z * z)
        lo_w = (k + z * z / 2 - z * mp.sqrt(mp.mpf(k) * (n - k) / n + z * z / 4)) / (n + z * z)
        row("wilson", [k, n, cl], [max(lo_w, mp.mpf(0)), min(hi_w, mp.mpf(1))])
    counts, model = [3, 0, 12, 5], ["2.5", "1.25", "9", "6.5"]
    mm = [mp.mpf(m) for m in model]
    row(
        "cash",
        [" ".join(map(str, counts)), " ".join(model)],
        [2 * sum(m - n * mp.log(m) for n, m in zip(counts, mm, strict=True))],
    )
    row(
        "cstat",
        [" ".join(map(str, counts)), " ".join(model)],
        [sum(h(n, m) for n, m in zip(counts, mm, strict=True))],
    )
    for m in ["0.3", "4", "55", "10000"]:
        row("cstat_expected", [m], list(expected(mp.mpf(m))))
    on, off, sig = [10, 3, 0, 7], [20, 4, 5, 0], ["3", "1", "0", "2.5"]
    tau = mp.mpf("2")
    row(
        "wstat",
        [" ".join(map(str, on)), " ".join(map(str, off)), 2, " ".join(sig)],
        [sum(wterm(a, c, tau, mp.mpf(s)) for a, c, s in zip(on, off, sig, strict=True))],
    )


if __name__ == "__main__":
    main()
