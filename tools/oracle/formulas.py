"""The oracle of the fixtures: the stated operations, route S and route X.

Route O and the float model: each function of the crate is written here once, generic over an
arithmetic `Ar`: with `MP` (mpmath at 60 digits) it gives route O; with `F64` or `F32` (numpy
scalars, one rounding per operation, the operation order of the stub docs) it is the float
model that measures the rounding error of the stated method (the tolerance factor k).
Route S: an independent mpmath calculation that does not use the stated operations
(incomplete gamma functions, quadrature, sorted sums, findroot, closed forms).
Route X: scipy.stats and numpy in float64 (a coarse check).

The formulas are written from the mathematics of the Poisson and normal distributions and of
the likelihood ratio. No code of a statistics package was read; scipy and mpmath are called
for values only.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from typing import TYPE_CHECKING

import mpmath
import numpy as np
from mpmath import mp, mpf
from scipy import stats
from scipy.optimize import brentq

if TYPE_CHECKING:
    from collections.abc import Callable

mp.dps = 60
MAX_COUNT = 1_000_000
MAX_MEAN = 10_000_000


class NoValueError(Exception):
    """The inputs are valid, but the function has no value (Error::NoValue)."""


class NotIntervalError(AssertionError):
    """Route S: the acceptance set is not an interval."""


class InvalidInputError(Exception):
    """An input is not valid (Error::InvalidInput); the argument is the name."""


@dataclass(frozen=True)
class Ar:
    """An arithmetic: a conversion, the libm functions used, the epsilon, the finite test."""

    c: Callable
    exp: Callable
    expm1: Callable
    log: Callable
    log1p: Callable
    sqrt: Callable
    erfc: Callable
    lgamma: Callable
    floor: Callable
    finite: Callable
    eps: object
    tiny: object


def _np(t: type) -> Ar:
    def wrap(f: Callable) -> Callable:
        return lambda x: t(f(float(x)))

    info = np.finfo(t)
    return Ar(
        t, np.exp, np.expm1, np.log, np.log1p, np.sqrt, wrap(math.erfc),
        wrap(math.lgamma), np.floor, np.isfinite, t(info.eps), t(info.tiny),
    )


MP = Ar(
    mpf, mp.exp, mp.expm1, mp.log, mp.log1p, mp.sqrt, mp.erfc,
    mp.loggamma, mp.floor, mpmath.isfinite, mpf(2) ** -200, None,
)
TYPE_TINY: dict[str, float] = {"tiny": float(np.finfo(np.float64).tiny),
                               "max": float(np.finfo(np.float64).max),
                               "eps": float(np.finfo(np.float64).eps)}


def tiny(ar: Ar) -> object:
    """Return the smallest positive normal value of the type (route O: of the type of the file)."""
    return mpf(TYPE_TINY["tiny"]) if ar is MP else ar.tiny
F64 = _np(np.float64)
F32 = _np(np.float32)


# ---------------------------------------------------------------- input checks (crate rules)


def is_nan(v: object) -> bool:
    """Return True for NaN (any arithmetic)."""
    return mpmath.isnan(v if isinstance(v, mpf) else mpf(float(v)))


def finite(v: object) -> bool:
    """Return True when the value is finite (any arithmetic)."""
    return mpmath.isfinite(v if isinstance(v, mpf) else mpf(float(v)))


def check_finite(name: str, v: object) -> None:
    """Error::InvalidInput(name) unless finite."""
    if not finite(v):
        raise InvalidInputError(name)


def check_nonneg(name: str, v: object) -> None:
    """Finite and at least 0."""
    check_finite(name, v)
    if v < 0:
        raise InvalidInputError(name)


def check_positive(name: str, v: object) -> None:
    """Finite and above 0."""
    check_finite(name, v)
    if v <= 0:
        raise InvalidInputError(name)


def check_mean(name: str, v: object) -> None:
    """Finite, at least 0, at most 1e7."""
    check_nonneg(name, v)
    if v > MAX_MEAN:
        raise InvalidInputError(name)


def check_count(name: str, n: int) -> None:
    """At most 1e6."""
    if n > MAX_COUNT:
        raise InvalidInputError(name)


def check_level(name: str, v: object) -> None:
    """Finite, in (0, 1)."""
    check_finite(name, v)
    if not (v > 0 and v < 1):
        raise InvalidInputError(name)


# ---------------------------------------------------------------- seed: normal


def n_sf(ar: Ar, z: object) -> object:
    """0.5 erfc(z / sqrt 2)."""
    return ar.c(0.5) * ar.erfc(z * frac_1_sqrt_2(ar))


def frac_1_sqrt_2(ar: Ar) -> object:
    """Return the constant 1/sqrt(2) of the type."""
    return mp.sqrt(2) / 2 if ar is MP else ar.c(1 / math.sqrt(2))


def tau(ar: Ar) -> object:
    """Return the constant 2 pi of the type."""
    return 2 * mp.pi if ar is MP else ar.c(2 * math.pi)


def normal_sf(ar: Ar, z: object) -> object:
    """normal_sf."""
    if is_nan(z):
        name = "z"
        raise InvalidInputError(name)
    return n_sf(ar, z)


def normal_cdf(ar: Ar, z: object) -> object:
    """normal_cdf."""
    if is_nan(z):
        name = "z"
        raise InvalidInputError(name)
    return ar.c(0.5) * ar.erfc(-z * frac_1_sqrt_2(ar))


def z_from_p(ar: Ar, p: object) -> object:
    """Newton steps on ln Q(z) - ln r from sqrt(-2 ln r)."""
    check_finite("p", p)
    if p < tiny(ar) or p >= 1:
        name = "p"
        raise InvalidInputError(name)
    one = ar.c(1)
    if p > ar.c(0.5):
        r, neg = one - p, True
    else:
        r, neg = p, False
    if r >= ar.c(0.5):
        return ar.c(0)
    lr = ar.log(r)
    c = one / ar.sqrt(tau(ar))
    z = ar.sqrt(-(ar.c(2) * lr))
    for _ in range(100):
        q = n_sf(ar, z)
        phi = ar.exp(-((z * z) * ar.c(0.5))) * c
        z_new = z + ((ar.log(q) - lr) * q) / phi
        if z_new < z:
            z = z_new
        else:
            break
    return -z if neg else z


# ---------------------------------------------------------------- seed: poisson


def stirlerr(ar: Ar, n: int) -> object:
    """Return ln n! - (n + 1/2) ln n + n - ln sqrt(2 pi) (route O: exact, no series)."""
    x = ar.c(n)
    if n <= 15 or ar is MP:
        ls = ar.c(0.5) * ar.log(tau(ar))
        return ((ar.lgamma(x + ar.c(1)) - (x + ar.c(0.5)) * ar.log(x)) + x) - ls
    one = ar.c(1)
    s0, s1, s2, s3, s4 = (one / ar.c(k) for k in (12, 360, 1260, 1680, 1188))
    x2 = x * x
    return (s0 - (s1 - (s2 - (s3 - s4 / x2) / x2) / x2) / x2) / x


def bd0(ar: Ar, x: object, mu: object) -> object:
    """X ln(x / mu) + mu - x without cancellation."""
    d = x - mu
    sm = x + mu
    if abs(d) < sm / ar.c(10):
        v = d / sm
        s = d * v
        ej = (ar.c(2) * x) * v
        v2 = v * v
        for j in range(1, 1001):
            ej = ej * v2
            t = ej / ar.c(2 * j + 1)
            s = s + t
            if abs(t) <= abs(s) * ar.eps:
                break
        return s
    return (x * ar.log(x / mu) + mu) - x


def pmf(ar: Ar, n: int, mu: object) -> object:
    """P(N = n) by the saddle-point form."""
    if mu <= 0:
        return ar.c(1) if n == 0 else ar.c(0)
    if n == 0:
        return ar.exp(-mu)
    x = ar.c(n)
    return ar.exp(-(stirlerr(ar, n) + bd0(ar, x, mu))) / ar.sqrt(tau(ar) * x)


def lower(ar: Ar, n: int, mu: object) -> object:
    """Sum of P(N = k), k = n down to 0."""
    t = pmf(ar, n, mu)
    s = t
    k = n
    while k > 0:
        t = (t * ar.c(k)) / mu
        s = s + t
        if t <= s * ar.eps:
            break
        k -= 1
    return s


def upper(ar: Ar, m: int, mu: object) -> object:
    """Sum of P(N = k), k = m upward."""
    t = pmf(ar, m, mu)
    s = t
    k = m
    while True:
        k += 1
        t = (t * mu) / ar.c(k)
        s = s + t
        if t <= s * ar.eps:
            break
    return s


def cdf(ar: Ar, n: int, mu: object) -> object:
    """P(N <= n)."""
    if mu <= 0:
        return ar.c(1)
    if ar.c(n) < mu:
        return lower(ar, n, mu)
    return ar.c(1) - upper(ar, n + 1, mu)


def sf(ar: Ar, n: int, mu: object) -> object:
    """P(N >= n)."""
    if n == 0:
        return ar.c(1)
    if mu <= 0:
        return ar.c(0)
    if ar.c(n) > mu:
        return upper(ar, n, mu)
    return ar.c(1) - lower(ar, n - 1, mu)


def poisson_pmf(ar: Ar, n: int, mu: object) -> object:
    """poisson_pmf."""
    check_count("n", n)
    check_mean("mu", mu)
    return pmf(ar, n, mu)


def poisson_cdf(ar: Ar, n: int, mu: object) -> object:
    """poisson_cdf."""
    check_count("n", n)
    check_mean("mu", mu)
    return cdf(ar, n, mu)


def poisson_sf(ar: Ar, n: int, mu: object) -> object:
    """poisson_sf."""
    check_count("n", n)
    check_mean("mu", mu)
    return sf(ar, n, mu)


# ---------------------------------------------------------------- seed: solver and limits


def root_decreasing(ar: Ar, f: Callable, lo: object, start: object) -> object:
    """Return the bracketing solver of src/solve.rs."""
    def value(x: object) -> object:
        v = f(x)
        if is_nan(v):
            raise NoValueError
        return v

    if value(lo) <= 0:
        return lo
    hi = start
    while value(hi) > 0:
        lo = hi
        hi = hi * ar.c(2)
        if not finite(hi):
            raise NoValueError
    for _ in range(4096):
        mid = lo + (hi - lo) * ar.c(0.5)
        if mid <= lo or mid >= hi:
            break
        if value(mid) > 0:
            lo = mid
        else:
            hi = mid
    return hi


def upper_at(ar: Ar, n: int, alpha: object) -> object:
    """Root of cdf(n, mu) - alpha."""
    return root_decreasing(ar, lambda mu: cdf(ar, n, mu) - alpha, ar.c(0), ar.c(n) + ar.c(1))


def lower_at(ar: Ar, n: int, alpha: object) -> object:
    """Root of alpha - sf(n, mu)."""
    if n == 0:
        return ar.c(0)
    return root_decreasing(ar, lambda mu: alpha - sf(ar, n, mu), ar.c(0), ar.c(n))


def upper_limit(ar: Ar, n: int, cl: object) -> object:
    """upper_limit."""
    check_count("n", n)
    check_level("cl", cl)
    return upper_at(ar, n, ar.c(1) - cl)


def lower_limit(ar: Ar, n: int, cl: object) -> object:
    """lower_limit."""
    check_count("n", n)
    check_level("cl", cl)
    return lower_at(ar, n, ar.c(1) - cl)


def central_interval(ar: Ar, n: int, cl: object) -> list:
    """central_interval."""
    check_count("n", n)
    check_level("cl", cl)
    alpha = (ar.c(1) - cl) * ar.c(0.5)
    return [lower_at(ar, n, alpha), upper_at(ar, n, alpha)]


# ---------------------------------------------------------------- shared stable helpers of rows


def g(ar: Ar, x: object) -> object:
    """ln(1 + x) - x: series for |x| <= 0.5, else ln_1p(x) - x."""
    if abs(x) <= ar.c(0.5):
        q = -x
        pw = q * q
        s = -(pw / ar.c(2))
        for k in range(3, 201):
            pw = pw * q
            t = pw / ar.c(k)
            s = s - t
            if abs(t) <= abs(s) * ar.eps:
                break
        return s
    return ar.log1p(x) - x


def h(ar: Ar, x: object) -> object:
    """(1 + x) ln(1 + x) - x for x >= -1."""
    one = ar.c(1)
    if x <= -one:
        return one
    if abs(x) <= ar.c(0.5):
        return x * x + (one + x) * g(ar, x)
    return (one + x) * ar.log1p(x) - x


def need_finite(v: object) -> object:
    """Error::NoValue unless finite (route O: unless within the range of the type)."""
    if not finite(v):
        raise NoValueError
    if isinstance(v, mpf) and abs(v) > TYPE_TINY["max"]:
        raise NoValueError
    return v


# ---------------------------------------------------------------- row ASIMOV-SIGNIFICANCE


def asimov_discovery_z(ar: Ar, s: object, b: object) -> object:
    """sqrt(2 b h(s / b))."""
    check_nonneg("s", s)
    check_positive("b", b)
    x = need_finite(s / b)
    return need_finite(ar.sqrt(ar.c(2) * (b * h(ar, x))))


def asimov_discovery_z_unc(ar: Ar, s: object, b: object, sigma_b: object) -> object:
    """Return the Asimov discovery significance with a background uncertainty sigma_b."""
    check_nonneg("s", s)
    check_positive("b", b)
    check_nonneg("sigma_b", sigma_b)
    s2 = sigma_b * sigma_b
    if ar is MP and s2 < mpf(TYPE_TINY["tiny"]) * TYPE_TINY["eps"] / 2:
        s2 = mpf(0)  # route O: the square underflows to 0 in the type
    if s2 <= 0:
        return asimov_discovery_z(ar, s, b)
    sb = s + b
    d = b * b + sb * s2
    a = (s * b) / d
    c = b + s2
    bb = (s2 * s) / (b * c)
    cc = (b * b) / s2
    if s <= ar.c(0.5) * b:
        hh = s * b
        lead = (hh * hh) / (d * c)
        q2 = (lead + sb * g(ar, a)) - cc * g(ar, bb)
    else:
        q2 = sb * ar.log1p(a) - cc * ar.log1p(bb)
    q2 = max(q2, ar.c(0))
    return need_finite(ar.sqrt(ar.c(2) * q2))


def asimov_exclusion_z(ar: Ar, s: object, b: object) -> object:
    """sqrt(-2 b g(s / b))."""
    check_nonneg("s", s)
    check_positive("b", b)
    x = need_finite(s / b)
    return need_finite(ar.sqrt(-(ar.c(2) * (b * g(ar, x)))))


# ---------------------------------------------------------------- row COUNTING-SIGNIFICANCE


def discovery_p_value(ar: Ar, n: int, b: object) -> list:
    """[p, z] of n events over the background b."""
    if n < 1 or n > MAX_COUNT:
        name = "n"
        raise InvalidInputError(name)
    check_positive("b", b)
    check_mean("b", b)
    p = sf(ar, n, b)
    if p < tiny(ar) or p >= 1:
        raise NoValueError
    return [p, z_from_p(ar, p)]


def lr_discovery_z(ar: Ar, n: int, b: object) -> object:
    """Signed sqrt(2 (n ln(n / b) - n + b))."""
    check_count("n", n)
    check_positive("b", b)
    check_mean("b", b)
    if n == 0:
        return -ar.sqrt(ar.c(2) * b)
    x = need_finite((ar.c(n) - b) / b)
    z = need_finite(ar.sqrt(ar.c(2) * (b * h(ar, x))))
    return -z if x < 0 else z


def discovery_count(ar: Ar, b: object, z: object) -> int:
    """Return the smallest n >= 1 with P(N >= n; b) <= Q(z)."""
    check_positive("b", b)
    check_mean("b", b)
    check_positive("z", z)
    p0 = n_sf(ar, z)
    hi = 1
    lo = 0
    while sf(ar, hi, b) > p0:
        lo = hi
        hi = 2 * hi
        if hi > MAX_COUNT:
            raise NoValueError
    while hi - lo > 1:
        mid = lo + (hi - lo) // 2
        if sf(ar, mid, b) <= p0:
            hi = mid
        else:
            lo = mid
    return hi


# ---------------------------------------------------------------- row CLS-METHOD


def cls_values(ar: Ar, n: int, s: object, b: object) -> list:
    """[CLsb, CLb, CLs]."""
    check_count("n", n)
    check_nonneg("s", s)
    check_mean("b", b)
    sb = s + b
    check_mean("s", sb)
    clsb = cdf(ar, n, sb)
    clb = cdf(ar, n, b)
    if clb < tiny(ar):
        raise NoValueError
    return [clsb, clb, clsb / clb]


def cls_limit_at(ar: Ar, n: int, b: object, alpha: object) -> object:
    """Root of cdf(n, s + b) / cdf(n, b) - alpha."""
    clb = cdf(ar, n, b)
    if clb < tiny(ar):
        raise NoValueError
    return root_decreasing(
        ar, lambda s: cdf(ar, n, s + b) / clb - alpha, ar.c(0), ar.c(n) + ar.c(1)
    )


def cls_upper_limit(ar: Ar, n: int, b: object, cl: object) -> object:
    """cls_upper_limit."""
    check_count("n", n)
    check_mean("b", b)
    check_level("cl", cl)
    return cls_limit_at(ar, n, b, ar.c(1) - cl)


def cls_quantile_counts(ar: Ar, b: object) -> list[int]:
    """Return the counts n_q of the expected limits, and nothing else."""
    out = []
    for zq in (-2, -1, 0, 1, 2):
        q = ar.c(0.5) if zq == 0 else normal_cdf(ar, ar.c(zq))
        n = 0
        while cdf(ar, n, b) < q:
            n += 1
            if n > MAX_COUNT:
                raise NoValueError
        out.append(n)
    return out


def cls_expected_limits(ar: Ar, b: object, cl: object) -> list:
    """Return the CLs limits at the counts n_q of the quantiles -2, -1, 0, 1, 2 sigma."""
    check_positive("b", b)
    check_mean("b", b)
    check_level("cl", cl)
    alpha = ar.c(1) - cl
    return [cls_limit_at(ar, n, b, alpha) for n in cls_quantile_counts(ar, b)]


# ---------------------------------------------------------------- row ASYMPTOTIC-PROFILE-LIKELIHOOD


def p_value_from_q(ar: Ar, q: object) -> list:
    """[Q(sqrt q), sqrt q]."""
    check_nonneg("q", q)
    z = ar.sqrt(q)
    return [n_sf(ar, z), z]


def p_value_q_tilde(ar: Ar, q: object, mos: object) -> list:
    """[p, z] of the statistic q~ with the boundary mu / sigma."""
    check_nonneg("q", q)
    check_positive("mu_over_sigma", mos)
    r = mos * mos
    z = ar.sqrt(q) if q <= r else (q + r) / (ar.c(2) * mos)
    z = need_finite(z)
    return [n_sf(ar, z), z]


def cls_from_q(ar: Ar, q: object, qa: object) -> object:
    """Q(sqrt q) / Phi(sqrt qA - sqrt q)."""
    check_nonneg("q", q)
    check_nonneg("q_asimov", qa)
    a = ar.sqrt(q)
    clsb = n_sf(ar, a)
    clb = ar.c(0.5) * ar.erfc(-(ar.sqrt(qa) - a) * frac_1_sqrt_2(ar))
    if clb < tiny(ar):
        raise NoValueError
    return need_finite(clsb / clb)


def expected_cls_limit(ar: Ar, sigma: object, cl: object, n_sigma: object) -> object:
    """Sigma (z_from_p(alpha Phi(N)) + N)."""
    check_positive("sigma", sigma)
    check_level("cl", cl)
    check_finite("n_sigma", n_sigma)
    alpha = ar.c(1) - cl
    p = alpha * normal_cdf(ar, n_sigma)
    if p < tiny(ar) or p >= 1:
        raise NoValueError
    return need_finite(sigma * (z_from_p(ar, p) + n_sigma))


# ---------------------------------------------------------------- row ON-OFF-PROFILE-LIKELIHOOD


def li_ma_z(ar: Ar, n_on: int, n_off: int, alpha: object) -> object:
    """Li-Ma significance as the sum of two nonnegative terms."""
    check_count("n_on", n_on)
    check_count("n_off", n_off)
    check_positive("alpha", alpha)
    if n_on + n_off == 0:
        return ar.c(0)
    one = ar.c(1)
    xon, xoff = ar.c(n_on), ar.c(n_off)
    nn = xon + xoff
    aoff = alpha * xoff
    d = xon - aoff
    e_on = (alpha * nn) / (one + alpha)
    e_off = nn / (one + alpha)
    x_on = d / (alpha * nn)
    x_off = -d / nn
    t = e_on * h(ar, x_on) + e_off * h(ar, x_off)
    z = need_finite(ar.sqrt(ar.c(2) * t))
    return -z if d < 0 else z


def onoff_profile_b(ar: Ar, n_on: int, n_off: int, tau_: object, s: object) -> object:
    """Return the conditional MLE of b for a given s (stable root of the quadratic)."""
    check_count("n_on", n_on)
    check_count("n_off", n_off)
    check_positive("tau", tau_)
    check_nonneg("s", s)
    xoff = ar.c(n_off)
    nn = ar.c(n_on) + xoff
    u = ar.c(1) + tau_
    bq = u * s - nn
    disc = bq * bq + ((ar.c(4) * u) * xoff) * s
    r = ar.sqrt(disc)
    b = (r - bq) / (ar.c(2) * u) if bq <= 0 else ((ar.c(2) * xoff) * s) / (bq + r)
    return need_finite(b)


def onoff_q(ar: Ar, n_on: int, n_off: int, tau_: object, s: object) -> object:
    """-2 ln of the profile likelihood ratio of the on/off model at s."""
    bb = onoff_profile_b(ar, n_on, n_off, tau_, s)
    e1 = s + bb
    e2 = tau_ * bb

    def term(n: int, e: object) -> object:
        if n == 0:
            return e
        if e <= 0:
            raise NoValueError
        return e * h(ar, (ar.c(n) - e) / e)

    return need_finite(ar.c(2) * (term(n_on, e1) + term(n_off, e2)))


# ---------------------------------------------------------------- row LOOK-ELSEWHERE


def gross_vitells_p_global(ar: Ar, q: object, n_ref: object, q_ref: object) -> object:
    """Q(sqrt q) + n_ref exp(-(q - q_ref) / 2)."""
    check_nonneg("q", q)
    check_nonneg("n_ref", n_ref)
    check_nonneg("q_ref", q_ref)
    p_local = n_sf(ar, ar.sqrt(q))
    e = (q - q_ref) * ar.c(0.5)
    return need_finite(p_local + n_ref * ar.exp(-e))


def trials_factor(ar: Ar, q: object, n_ref: object, q_ref: object) -> object:
    """p_global / p_local."""
    pg = gross_vitells_p_global(ar, q, n_ref, q_ref)
    p_local = n_sf(ar, ar.sqrt(q))
    if p_local < tiny(ar):
        raise NoValueError
    return need_finite(pg / p_local)


def sidak_p_global(ar: Ar, p: object, trials: object) -> object:
    """-expm1(trials ln_1p(-p))."""
    check_finite("p_local", p)
    if p < 0 or p > 1:
        name = "p_local"
        raise InvalidInputError(name)
    check_finite("trials", trials)
    if trials < 1:
        name = "trials"
        raise InvalidInputError(name)
    return -ar.expm1(trials * ar.log1p(-p))


# ---------------------------------------------------------------- row FELDMAN-COUSINS-POISSON
# Decisions only: the result is a pair of counts or of grid values, so there is no float
# model. The oracle records the smallest relative margin of each decision.


@dataclass
class FcCache:
    """Cached ln n! at the working precision (route O)."""

    lf: dict


FC = FcCache({})


def fc_pmf(n: int, m: mpf) -> mpf:
    """P(N = n; m) at the working precision (exp of the direct log form)."""
    if m <= 0:
        return mpf(1) if n == 0 else mpf(0)
    if n not in FC.lf:
        FC.lf[n] = mp.loggamma(n + 1)
    return mp.exp(n * mp.log(m) - m - FC.lf[n])


def fc_ratio(n: int, m: mpf, b: mpf) -> mpf:
    """R(n) = P(n; mu + b) / P(n; max(n, b))."""
    return fc_pmf(n, m) / fc_pmf(n, max(mpf(n), b))


def fc_accept(mu: mpf, b: mpf, cl: mpf) -> tuple[int, int, mpf]:
    """Return the acceptance interval [n1, n2] of mu and the smallest relative decision margin."""
    m = mu + b
    if m <= 0:
        return 0, 0, mpf(1)
    k0 = int(mp.floor(m))
    r0, r1 = fc_ratio(k0, m, b), fc_ratio(k0 + 1, m, b)
    margin = abs(r0 - r1) / max(r0, r1)
    start = k0 if r0 >= r1 else k0 + 1
    n1 = n2 = start
    s = fc_pmf(start, m)
    while s < cl:
        margin = min(margin, abs(s - cl) / cl)
        rr = fc_ratio(n2 + 1, m, b)
        if n1 > 0:
            rl = fc_ratio(n1 - 1, m, b)
            margin = min(margin, abs(rl - rr) / max(rl, rr))
        if n1 > 0 and rl >= rr:
            n1 -= 1
            s += fc_pmf(n1, m)
        else:
            n2 += 1
            s += fc_pmf(n2, m)
    margin = min(margin, abs(s - cl) / cl)
    return n1, n2, margin


def fc_accept_sorted(mu: mpf, b: mpf, cl: mpf) -> tuple[int, int]:
    """Route S: rank all n in 0..N by R (ties: lower n first), add until the sum reaches cl."""
    m = mu + b
    if m <= 0:
        return 0, 0
    top = int(m + 20 * mp.sqrt(m) + 40)
    ranked = sorted(range(top), key=lambda n: (-fc_ratio(n, m, b), n))
    s = mpf(0)
    chosen = []
    for n in ranked:
        chosen.append(n)
        s += fc_pmf(n, m)
        if s >= cl:
            break
    if sorted(chosen) != list(range(min(chosen), max(chosen) + 1)):
        raise NotIntervalError
    return min(chosen), max(chosen)


def fc_acceptance(mu: mpf, b: mpf, cl: mpf) -> tuple[list[int], mpf]:
    """fc_acceptance and its margin."""
    check_mean("mu", mu)
    check_mean("b", b)
    check_mean("mu", mu + b)
    check_level("cl", cl)
    n1, n2, margin = fc_accept(mu, b, cl)
    return [n1, n2], margin


def fc_interval(n: int, b: mpf, cl: mpf, step: mpf, mu_max: mpf) -> tuple[list, list, mpf]:
    """[k_lo, k_hi] grid indices of the Feldman-Cousins interval, the grid, and the margin."""
    check_count("n", n)
    check_mean("b", b)
    check_level("cl", cl)
    check_positive("step", step)
    check_nonneg("mu_max", mu_max)
    if mu_max / step > MAX_COUNT:
        name = "step"
        raise InvalidInputError(name)
    first = last = None
    k = 0
    margins = {}
    while k * step <= mu_max:
        n1, n2, mg = fc_accept(k * step, b, cl)
        margins[k] = mg
        if n1 <= n <= n2:
            if first is None:
                first = k
            last = k
        k += 1
    k_end = k - 1
    if first is None or last == k_end:
        raise NoValueError
    near = [margins[j] for j in (first - 1, first, last, last + 1) if j in margins]
    return [first, last], [first * step, last * step], min(near)


# ---------------------------------------------------------------- route S (independent mpmath)


def s_normal_sf(z: mpf) -> mpf:
    """Q(z) by the upper incomplete gamma function."""
    if z >= 0:
        return mp.gammainc(mpf(1) / 2, z * z / 2) / (2 * mp.sqrt(mp.pi))
    return 1 - s_normal_sf(-z)


def s_z_from_p(p: mpf) -> mpf:
    """Z by findroot on the incomplete gamma form."""
    if p == mpf(1) / 2:
        return mpf(0)
    x0 = mp.sqrt(-2 * mp.log(min(p, 1 - p)))
    sign = 1 if p < mpf(1) / 2 else -1
    r = min(p, 1 - p)
    z = mp.findroot(lambda t: mp.log(s_normal_sf(t)) - mp.log(r), x0 * mpf(0.9))
    return sign * z


def s_pmf(n: int, mu: mpf) -> mpf:
    """Direct log form."""
    if mu == 0:
        return mpf(1) if n == 0 else mpf(0)
    return mp.exp(n * mp.log(mu) - mu - mp.loggamma(n + 1))


def s_cdf(n: int, mu: mpf) -> mpf:
    """Regularized upper incomplete gamma Q(n + 1, mu)."""
    if mu == 0:
        return mpf(1)
    return mp.gammainc(n + 1, mu, mp.inf, regularized=True)


def s_sf(n: int, mu: mpf) -> mpf:
    """Regularized lower incomplete gamma P(n, mu)."""
    if n == 0:
        return mpf(1)
    if mu == 0:
        return mpf(0)
    return mp.gammainc(n, 0, mu, regularized=True)


def s_upper(n: int, alpha: mpf) -> mpf:
    """Return the upper limit by the incomplete gamma form."""
    x0 = n + 1 + 2 * mp.sqrt(n + 1)
    return bisect_inc(lambda m: s_cdf(n, m) - alpha, mpf(0), x0 * 4 + 50)


def s_lower(n: int, alpha: mpf) -> mpf:
    """Return the lower limit by the incomplete gamma form."""
    if n == 0:
        return mpf(0)
    return bisect_inc(lambda m: alpha - s_sf(n, m), mpf(0), mpf(n) * 4 + 50)


def bisect_inc(f: Callable, lo: mpf, hi: mpf) -> mpf:
    """Illinois (regula falsi) iteration on a falling f with f(lo) > 0 >= f(hi)."""
    flo, fhi = f(lo), f(hi)
    if flo <= 0:
        return lo
    side = 0
    x = (lo + hi) / 2
    for _ in range(4000):
        x_new = (lo * fhi - hi * flo) / (fhi - flo)
        if x_new == x:
            break
        x = x_new
        fx = f(x)
        if fx == 0:
            break
        if fx > 0:
            lo, flo = x, fx
            if side == 1:
                fhi /= 2
            side = 1
        else:
            hi, fhi = x, fx
            if side == -1:
                flo /= 2
            side = -1
        if hi - lo <= mpf(10) ** -58 * abs(hi):
            break
    return x


def s_cls_limit(n: int, b: mpf, alpha: mpf) -> mpf:
    """Return the Bayesian upper limit with a flat prior on s >= 0 (equal to CLs for a count)."""
    def post(s_up: mpf) -> mpf:
        tail = mp.gammainc(n + 1, s_up + b, mp.inf, regularized=True)
        whole = mp.gammainc(n + 1, b, mp.inf, regularized=True)
        return tail / whole

    return bisect_inc(lambda x: post(x) - alpha, mpf(0), mpf(n) * 4 + b + 60)


def s_li_ma(n_on: int, n_off: int, alpha: mpf) -> mpf:
    """Li-Ma in its textbook log form at 60 digits."""
    if n_on + n_off == 0:
        return mpf(0)
    nn = n_on + n_off
    t = mpf(0)
    if n_on > 0:
        t += n_on * mp.log((1 + alpha) / alpha * n_on / nn)
    if n_off > 0:
        t += n_off * mp.log((1 + alpha) * n_off / nn)
    z = mp.sqrt(2 * t)
    return z if n_on - alpha * n_off >= 0 else -z


def s_onoff_b(n_on: int, n_off: int, tau_: mpf, s: mpf) -> mpf:
    """B-hat-hat by findroot of the score equation."""
    def score(b: mpf) -> mpf:
        return n_on / (s + b) - 1 + n_off / b - tau_

    if n_off == 0:
        return max(mpf(0), mpf(n_on) / (1 + tau_) - s) if s == 0 else _zero_off(n_on, tau_, s)
    lo, hi = mpf(10) ** -50, mpf(n_on + n_off) + 10
    return bisect_inc(score, lo, hi)


def _zero_off(n_on: int, tau_: mpf, s: mpf) -> mpf:
    """B-hat-hat for n_off = 0: max of n_on ln(s + b) - (1 + tau) b over b >= 0."""
    b = mpf(n_on) / (1 + tau_) - s
    return max(mpf(0), b)


def s_onoff_q(n_on: int, n_off: int, tau_: mpf, s: mpf) -> mpf:
    """2 (ln L(s_hat, b_hat) - ln L(s, b_hat_hat)) by direct logs."""
    b = s_onoff_b(n_on, n_off, tau_, s)

    def ll(sv: mpf, bv: mpf) -> mpf:
        out = -(sv + bv) - tau_ * bv
        if n_on > 0:
            out += n_on * mp.log(sv + bv)
        if n_off > 0:
            out += n_off * mp.log(tau_ * bv)
        return out

    b_hat = mpf(n_off) / tau_
    s_hat = mpf(n_on) - b_hat
    return 2 * (ll(s_hat, b_hat) - ll(s, b))


def s_asimov_unc(s: mpf, b: mpf, sigma: mpf) -> mpf:
    """Return the Asimov discovery significance by maximizing the on/off likelihood numerically."""
    if sigma == 0:
        return mp.sqrt(2 * ((s + b) * mp.log(1 + s / b) - s))
    t = b / (sigma * sigma)
    n, m = s + b, t * b
    bb = (n + m) / (1 + t)
    q = 2 * (n * mp.log(n / bb) + m * mp.log(m / (t * bb)) - n - m + (1 + t) * bb)
    return mp.sqrt(q)


def s_q_tilde_p(q: mpf, mos: mpf) -> mpf:
    """P(q~ > q) by quadrature of the density of q~ (Cowan et al. 2011, the stated form)."""
    r = mos * mos

    def dens(x: mpf) -> mpf:
        if x <= r:
            return mp.exp(-x / 2) / (2 * mp.sqrt(2 * mp.pi * x))
        return mp.exp(-((x + r) ** 2) / (8 * r)) / (2 * mp.sqrt(2 * mp.pi) * mos)

    def tail(x0: mpf) -> mpf:
        # The density above r with its value at x0 taken out, so the quadrature is relative.
        a = x0 + r
        w = 4 * r / a
        head = mp.exp(-(a * a) / (8 * r)) / (2 * mp.sqrt(2 * mp.pi) * mos)
        rest = mp.quad(lambda t: mp.exp(-(2 * a * t + t * t) / (8 * r)),
                       [0, w, 4 * w, 16 * w, 64 * w, mp.inf])
        return head * rest

    if q <= r:
        return mp.quad(dens, [q, r]) + tail(r)
    return tail(q)


# ---------------------------------------------------------------- route X (scipy, float64)


def x_values(fn: str, args: list) -> list | None:
    """Route X: scipy.stats and numpy float64 values of the textbook forms, or None."""
    a = [float(v) for v in args]
    out = x_values_basic(fn, a)
    if out is None:
        try:
            out = x_values_rows(fn, a)
        except (ArithmeticError, ValueError):
            out = None
    if out is None:
        return None
    return [float(v) for v in out]


def x_values_basic(fn: str, a: list) -> list | None:
    """Route X of the distribution and classical limit functions, or None."""
    out: list | None = None
    if fn == "normal_sf":
        out = [stats.norm.sf(a[0])]
    elif fn == "normal_cdf":
        out = [stats.norm.cdf(a[0])]
    elif fn == "z_from_p":
        out = [stats.norm.isf(a[0])]
    elif fn == "poisson_pmf":
        out = [stats.poisson.pmf(int(a[0]), a[1])]
    elif fn == "poisson_cdf":
        out = [stats.poisson.cdf(int(a[0]), a[1])]
    elif fn == "poisson_sf":
        out = [stats.poisson.sf(int(a[0]) - 1, a[1])]
    elif fn == "upper_limit":
        out = [stats.chi2.ppf(a[1], 2 * int(a[0]) + 2) / 2]
    elif fn == "lower_limit":
        n = int(a[0])
        out = [0.0 if n == 0 else stats.chi2.ppf(1 - a[1], 2 * n) / 2]
    elif fn == "central_interval":
        n, al = int(a[0]), (1 - a[1]) / 2
        out = [0.0 if n == 0 else stats.chi2.ppf(al, 2 * n) / 2,
               stats.chi2.ppf(1 - al, 2 * n + 2) / 2]
    return out


def x_values_rows(fn: str, a: list) -> list | None:
    """Route X of the row functions."""
    if fn == "asimov_discovery_z":
        s, b = a
        return [math.sqrt(2 * ((s + b) * math.log1p(s / b) - s))]
    if fn == "asimov_exclusion_z":
        s, b = a
        return [math.sqrt(max(0.0, 2 * (s - b * math.log1p(s / b))))]
    if fn == "asimov_discovery_z_unc":
        s, b, sg = a
        if sg * sg == 0:
            return [math.sqrt(2 * ((s + b) * math.log1p(s / b) - s))]
        s2 = sg * sg
        t1 = (s + b) * math.log((s + b) * (b + s2) / (b * b + (s + b) * s2))
        t2 = b * b / s2 * math.log1p(s2 * s / (b * (b + s2)))
        return [math.sqrt(max(0.0, 2 * (t1 - t2)))]
    if fn == "discovery_p_value":
        p = stats.poisson.sf(int(a[0]) - 1, a[1])
        return [p, stats.norm.isf(p)]
    return x_values_lr(fn, a)


def x_values_lr(fn: str, a: list) -> list | None:
    """Route X of the likelihood ratio and CLs row functions."""
    if fn == "lr_discovery_z":
        n, b = int(a[0]), a[1]
        if n == 0:
            return [-math.sqrt(2 * b)]
        q = 2 * (n * math.log(n / b) - n + b)
        return [math.copysign(math.sqrt(max(q, 0.0)), n - b)]
    if fn == "discovery_count":
        b, z = a
        return [float(stats.poisson.isf(stats.norm.sf(z), b) + 1)]
    if fn == "cls_values":
        n, s, b = int(a[0]), a[1], a[2]
        x1, x2 = stats.poisson.cdf(n, s + b), stats.poisson.cdf(n, b)
        return [x1, x2, x1 / x2]
    return x_values_more(fn, a)


def x_values_more(fn: str, a: list) -> list | None:
    """Route X of the remaining row functions."""
    if fn == "cls_upper_limit":
        n, b, cl = int(a[0]), a[1], a[2]
        clb = stats.poisson.cdf(n, b)
        return [brentq(lambda s: stats.poisson.cdf(n, s + b) / clb - (1 - cl), 0, 10 * n + 60,
                       xtol=1e-14, rtol=1e-14)]
    if fn == "p_value_from_q":
        z = math.sqrt(a[0])
        return [stats.norm.sf(z), z]
    if fn == "p_value_q_tilde":
        q, mos = a
        z = math.sqrt(q) if q <= mos * mos else (q + mos * mos) / (2 * mos)
        return [stats.norm.sf(z), z]
    if fn == "cls_from_q":
        q, qa = a
        return [stats.norm.sf(math.sqrt(q)) / stats.norm.cdf(math.sqrt(qa) - math.sqrt(q))]
    if fn == "expected_cls_limit":
        sg, cl, nn = a
        return [sg * (stats.norm.ppf(1 - (1 - cl) * stats.norm.cdf(nn)) + nn)]
    return x_values_tail(fn, a)


def x_values_tail(fn: str, a: list) -> list | None:
    """Route X of the last row functions."""
    if fn == "li_ma_z":
        return [float(s_li_ma(int(a[0]), int(a[1]), mpf(a[2])))]
    if fn == "gross_vitells_p_global":
        q, n0, q0 = a
        return [stats.chi2.sf(q, 1) / 2 + n0 * math.exp(-(q - q0) / 2)]
    if fn == "trials_factor":
        q, n0, q0 = a
        pl = stats.chi2.sf(q, 1) / 2
        return [(pl + n0 * math.exp(-(q - q0) / 2)) / pl]
    if fn == "sidak_p_global":
        p, t = a
        return [1 - (1 - p) ** t]
    return None


def x_fc_interval(n: int, b: float, cl: float, step: float, mu_max: float) -> list | None:
    """Route X of fc_interval: numpy float64 with a full sort of R at each grid value."""
    kmax = math.floor(mu_max / step + 1e-9)
    first = last = None
    top = int(mu_max + b + 20 * math.sqrt(mu_max + b) + 40)
    ns = np.arange(top)
    for k in range(kmax + 1):
        m = k * step + b
        if m <= 0:
            lo_hi = (0, 0)
        else:
            p = stats.poisson.pmf(ns, m)
            r = p / stats.poisson.pmf(ns, np.maximum(ns, b))
            order = np.lexsort((ns, -r))
            cum = np.cumsum(p[order])
            cnt = int(np.searchsorted(cum, cl)) + 1
            sel = order[:cnt]
            lo_hi = (int(sel.min()), int(sel.max()))
        if lo_hi[0] <= n <= lo_hi[1]:
            if first is None:
                first = k
            last = k
    if first is None or last == kmax:
        return None
    return [first * step, last * step]
