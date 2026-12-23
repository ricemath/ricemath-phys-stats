"""Generate the uncertainty inventory and 50-digit seam calculations from local mathematics."""

import re
import runpy
from collections.abc import Callable
from pathlib import Path
from typing import Protocol, Self

import mpmath as mp


class Real(Protocol):
    """Arithmetic contract for mpmath's context-created real-number class."""

    def __add__(self, _other: Self | int) -> Self:
        """Add a real or integer."""
        ...

    def __radd__(self, _other: int) -> Self:
        """Add an integer on the left."""
        ...

    def __sub__(self, _other: Self | int) -> Self:
        """Subtract a real or integer."""
        ...

    def __rsub__(self, _other: int) -> Self:
        """Subtract from an integer."""
        ...

    def __mul__(self, _other: Self | int) -> Self:
        """Multiply by a real or integer."""
        ...

    def __rmul__(self, _other: int) -> Self:
        """Multiply by an integer on the left."""
        ...

    def __truediv__(self, _other: Self | int) -> Self:
        """Divide by a real or integer."""
        ...

    def __rtruediv__(self, _other: int) -> Self:
        """Divide an integer by this value."""
        ...

    def __pow__(self, _other: int) -> Self:
        """Raise to an integer power."""
        ...

    def __neg__(self) -> Self:
        """Negate the value."""
        ...

    def __abs__(self) -> Self:
        """Return the absolute value."""
        ...

    def __le__(self, _other: Self | int) -> bool:
        """Compare with a real or integer."""
        ...


ROOT = Path(__file__).resolve().parents[2]

# Input rules and branch surfaces transcribed from the named local modules.
ROWS = {
    "normal_sf": ("z may be infinite, never NaN", "N; no internal formula switch"),
    "normal_cdf": ("z may be infinite, never NaN", "N; no internal formula switch"),
    "z_from_p": ("MIN_POSITIVE <= p < 1", "R at p=0.5; Newton stopping/rounding E"),
    "poisson_pmf": (
        "integer n in [0,10^6]; mean mu in [0,10^7]",
        (
            "P at mu=0; B at mu=9n/11 and 11n/9; n=0 and n<=15 are fixed "
            "integer branches; E"
        ),
    ),
    "poisson_cdf": (
        "integer n in [0,10^6]; mean mu in [0,10^7]",
        "P at mu=0; C at mu=n; inherited B in starting PMF; E",
    ),
    "poisson_sf": (
        "integer n in [0,10^6]; mean mu in [0,10^7]",
        (
            "P at mu=0; C at mu=n; inherited B at the starting count n or "
            "n-1; E; n=0 is constant"
        ),
    ),
    "upper_limit": (
        "integer n in [0,10^6]; 0 < cl < 1",
        "L implicit Poisson root; inherited P/B/C; solver E",
    ),
    "lower_limit": (
        "integer n in [0,10^6]; 0 < cl < 1",
        "L implicit Poisson root; inherited P/B/C; solver E; n=0 is constant zero",
    ),
    "central_interval": (
        "integer n in [0,10^6]; 0 < cl < 1",
        "L in each component at level (1+cl)/2; inherited P/B/C; solver E",
    ),
    "asimov_discovery_z": (
        "finite s>=0, b>0; finite s/b and output",
        "A at s/b=0.5; s=0 endpoint; E",
    ),
    "asimov_discovery_z_unc": (
        "finite s>=0, b>0, sigma_b>=0; finite output",
        (
            "U at s=0.5b; G at a=0.5 or bb=0.5; sigma_b squared underflow "
            "fallback; q2=0 clamp; E"
        ),
    ),
    "asimov_exclusion_z": (
        "finite s>=0, b>0; finite s/b and output",
        "A at s/b=0.5; s=0 endpoint; E",
    ),
    "discovery_p_value": (
        "integer 1<=n<=10^6; 0<b<=10^7; MIN_POSITIVE<=p<1",
        "C/B/R inherited through Poisson SF and inverse normal; error boundary E",
    ),
    "lr_discovery_z": (
        "integer n in [0,10^6]; 0<b<=10^7; finite excess ratio and output",
        (
            "D at b=n sign change; G at (n-b)/b=+/-0.5; h at -1 only "
            "approached as b grows; n=0 fixed; E"
        ),
    ),
    "discovery_count": (
        "out of scope: integer output; real b,z change a discrete count",
        "Q threshold SF(n,b)=Q(z); no real-valued propagation",
    ),
    "cls_values": (
        "integer n in [0,10^6]; s,b>=0; s+b<=10^7; CDF(n,b)>=MIN_POSITIVE",
        "C/B/P in CDF(n,b) and CDF(n,s+b); E",
    ),
    "cls_upper_limit": (
        "integer n in [0,10^6]; 0<=b<=10^7; 0<cl<1; CDF(n,b)>=MIN_POSITIVE",
        "L implicit CDF ratio root; C/B/P inherited; solver E",
    ),
    "cls_expected_limits": (
        "0<b<=10^7; 0<cl<1; quantile counts <=10^6; valid component limits",
        "Q at CDF(k,b)=Phi(j), j=-2,-1,0,1,2; each component also L/C/B/P/E",
    ),
    "fc_acceptance": (
        "out of scope: integer count range; ranked discrete acceptance set",
        "F rank ties, floor(mu+b), cumulative coverage=cl",
    ),
    "fc_interval": (
        (
            "integer n in [0,10^6]; 0<=b<=10^7; 0<cl<1; step>0; mu_max>=0; "
            "mu_max/step<=10^6; each grid mu+b<=10^7"
        ),
        (
            "F rank/coverage changes at each grid point; grid count changes "
            "at mu_max=k*step; interval touching last grid point or empty is "
            "an error"
        ),
    ),
    "p_value_from_q": ("finite q>=0", "T endpoint q=0 square root; normal tail N/E"),
    "p_value_q_tilde": (
        "finite q>=0, m=mu_over_sigma>0; finite z",
        "T at q=m^2, endpoint q=0; N/E",
    ),
    "cls_from_q": (
        (
            "finite q,q_asimov>=0; Phi(sqrt(q_asimov)-sqrt(q))>=MIN_POSITIVE;"
            " finite ratio"
        ),
        "T endpoints in both square roots; N/E",
    ),
    "expected_cls_limit": (
        (
            "finite sigma>0, 0<cl<1, finite n_sigma; "
            "MIN_POSITIVE<=(1-cl)*Phi(n_sigma)<1; finite output"
        ),
        "R when derived p=0.5; N/E",
    ),
    "li_ma_z": (
        "integer n_on,n_off in [0,10^6]; finite alpha>0; finite output",
        (
            "D at alpha=n_on/n_off; G at rel_on or rel_off=+/-0.5; h=-1 for "
            "zero counts; total count zero is constant; E"
        ),
    ),
    "onoff_profile_b": (
        "integer n_on,n_off in [0,10^6]; finite tau>0, s>=0; finite output",
        "O at (1+tau)*s=n_on+n_off; n_off=0 gives clamp max(N/(1+tau)-s,0); E",
    ),
    "onoff_q": (
        (
            "same limits as onoff_profile_b; positive expected counts for "
            "nonzero observed counts; finite output"
        ),
        (
            "O inherited; G at (n-e)/e=+/-0.5; fixed zero-count term; e=0 "
            "error if n>0; E"
        ),
    ),
    "gross_vitells_p_global": (
        "finite q,n_ref,q_ref>=0; finite up-crossing term",
        "V at Q(sqrt(q))+n_ref*exp(-(q-q_ref)/2)=1; T endpoint q=0; E",
    ),
    "trials_factor": (
        "same as gross_vitells_p_global; Q(sqrt(q))>=MIN_POSITIVE; finite ratio",
        "V inherited with division by local tail; T endpoint q=0; E",
    ),
    "sidak_p_global": (
        "finite p_local in [0,1]; finite trials>=1",
        "S endpoints p_local=0,1; no interior formula switch; E",
    ),
    "normal_sf_u": ("z may be infinite, never NaN", "N; uncertain form of normal_sf"),
    "normal_cdf_u": ("z may be infinite, never NaN", "N; uncertain form of normal_cdf"),
    "z_from_p_u": (
        "MIN_POSITIVE <= p < 1",
        "R at p=0.5; near_limit at the range edge; uncertain form of z_from_p",
    ),
    "normal_sf_propagate": (
        "z may be infinite, never NaN",
        "N; gradient form of normal_sf_u",
    ),
    "normal_cdf_propagate": (
        "z may be infinite, never NaN",
        "N; gradient form of normal_cdf_u",
    ),
    "z_from_p_propagate": (
        "MIN_POSITIVE <= p < 1",
        "R at p=0.5; gradient form of z_from_p_u",
    ),
    "poisson_pmf_u": (
        "integer n in [0,10^6]; mean mu in [0,10^7]",
        "smooth; near_limit at the range edge; exact slope; uncertain form of poisson_pmf",
    ),
    "poisson_pmf_propagate": (
        "integer n in [0,10^6]; mean mu in [0,10^7]",
        "smooth; near_limit at the range edge; exact slope; gradient form of poisson_pmf_u",
    ),
    "poisson_cdf_u": (
        "integer n in [0,10^6]; mean mu in [0,10^7]",
        "smooth; near_limit at the range edge; exact slope; uncertain form of poisson_cdf",
    ),
    "poisson_cdf_propagate": (
        "integer n in [0,10^6]; mean mu in [0,10^7]",
        "smooth; near_limit at the range edge; exact slope; gradient form of poisson_cdf_u",
    ),
    "poisson_sf_u": (
        "integer n in [0,10^6]; mean mu in [0,10^7]",
        "smooth; near_limit at the range edge; exact slope; uncertain form of poisson_sf",
    ),
    "poisson_sf_propagate": (
        "integer n in [0,10^6]; mean mu in [0,10^7]",
        "smooth; near_limit at the range edge; exact slope; gradient form of poisson_sf_u",
    ),
    "upper_limit_u": (
        "integer n in [0,10^6]; 0 < cl < 1",
        (
            "smooth; near_limit at the range edge; exact slope; implicit derivative of the root; "
            "uncertain form of upper_limit"
        ),
    ),
    "upper_limit_propagate": (
        "integer n in [0,10^6]; 0 < cl < 1",
        (
            "smooth; near_limit at the range edge; exact slope; implicit derivative of the root; "
            "gradient form of upper_limit_u"
        ),
    ),
    "lower_limit_u": (
        "integer n in [0,10^6]; 0 < cl < 1",
        (
            "smooth; near_limit at the range edge; exact slope; implicit derivative of the root; "
            "uncertain form of lower_limit"
        ),
    ),
    "lower_limit_propagate": (
        "integer n in [0,10^6]; 0 < cl < 1",
        (
            "smooth; near_limit at the range edge; exact slope; implicit derivative of the root; "
            "gradient form of lower_limit_u"
        ),
    ),
    "central_interval_u": (
        "integer n in [0,10^6]; 0 < cl < 1",
        (
            "smooth; near_limit at the range edge; exact slope; implicit derivative of the root; "
            "uncertain form of central_interval"
        ),
    ),
    "central_interval_propagate": (
        "integer n in [0,10^6]; 0 < cl < 1",
        (
            "smooth; near_limit at the range edge; exact slope; implicit derivative of the root; "
            "gradient form of central_interval_u"
        ),
    ),
    "new": ("out of scope: constructor of Measured", "checks std_dev only"),
    "exact": ("out of scope: constructor of Measured", "std_dev 0"),
    "value": ("out of scope: reader of Measured", "no formula"),
    "std_dev": ("out of scope: reader of Measured", "no formula"),
    "batch_kernel": (
        "out of scope: helper returning a kernel name",
        "feature and hardware dispatch",
    ),
    "onoff_profile_b_batch": (
        "out of scope: batch function taking slices",
        "scalar or SIMD dispatch; scalar lane behavior is O",
    ),
    "force_scalar_kernel": (
        "out of scope: SIMD testing helper with boolean input",
        "global kernel override",
    ),
}


def pmf(n: int, mu: Real) -> Real:
    """Poisson mass from its definition, independent of the Rust code."""
    return mp.exp(-mu) * mp.power(mu, n) / mp.factorial(n)


def cdf(n: int, mu: Real) -> Real:
    """Finite Poisson sum."""
    return mp.mpf(mp.fsum(pmf(k, mu) for k in range(n + 1)))


def sf(z: Real) -> Real:
    """One-sided Gaussian tail."""
    return mp.erfc(z / mp.sqrt(2)) / 2


def h(x: Real) -> Real:
    """Poisson deviance kernel, with its continuous zero-count extension."""
    return (1 + x) * mp.log1p(x) - x


def profile(s: Real) -> Real:
    """On/off quadratic root for n_on=10, n_off=20, tau=2."""
    return (mp.sqrt((3 * s - 30) ** 2 + 240 * s) - (3 * s - 30)) / 6


def unc_branch(s: Real, *, cancelled: bool) -> Real:
    """Evaluate either uncertainty branch at b=10, sigma_b=2."""
    b, variance = mp.mpf(10), mp.mpf(4)
    sb = s + b
    d = b * b + sb * variance
    a = s * b / d
    bb = variance * s / (b * (b + variance))
    cc = b * b / variance
    if cancelled:
        g_a, g_b = mp.log1p(a) - a, mp.log1p(bb) - bb
        q2 = (s * b) ** 2 / (d * (b + variance)) + sb * g_a - cc * g_b
    else:
        q2 = sb * mp.log1p(a) - cc * mp.log1p(bb)
    return mp.sqrt(2 * q2)


def upper(n: int, cl: Real) -> Real:
    """Solve the exact Poisson upper-limit equation."""
    return mp.findroot(lambda u: cdf(n, u) - (1 - cl), (n + 1, n + 6))


def lower(cl: Real) -> Real:
    """Solve the exact count-three lower-limit equation."""
    return mp.findroot(lambda u: cdf(2, u) - cl, (mp.mpf("0.2"), 2))


def cls_limit(background: Real, cl: Real) -> Real:
    """Exact count-three CLs root."""
    return mp.findroot(
        lambda s: cdf(3, s + background) / cdf(3, background) - (1 - cl), (2, 6)
    )


def signed_lr(background: Real) -> Real:
    """Signed deviance at count ten, with its removable zero."""
    if background == 10:
        return mp.mpf(0)
    return mp.sign(10 - background) * mp.sqrt(
        2 * (10 * mp.log(10 / background) - 10 + background)
    )


def li_ma(alpha: Real) -> Real:
    """Signed Li-Ma at counts ten and twenty."""
    if alpha == mp.mpf("0.5"):
        return mp.mpf(0)
    deviance = 10 * mp.log(10 * (1 + alpha) / (alpha * 30))
    deviance += 20 * mp.log(20 * (1 + alpha) / 30)
    return mp.sign(10 - 20 * alpha) * mp.sqrt(2 * deviance)


def seam(
    label: str,
    point: Real,
    left: Callable[[Real], Real],
    right: Callable[[Real], Real],
    std_dev: str = "0.01",
) -> str:
    """Calculate the step and the two partial slopes at a specified surface point."""
    jump = right(point) - left(point)
    dl, dr = mp.diff(left, point, addprec=150), mp.diff(right, point, addprec=150)
    kind = "corner" if abs(jump) <= mp.mpf(std_dev) / 100 else "jump"
    values = [str(mp.nstr(x, 15)) for x in (point, jump, dl, dr)]
    return "| " + " | ".join([label, *values, std_dev, kind]) + " |"


def measurements() -> list[str]:
    """Measure representative surfaces; catalogue text defines the whole surface families."""
    half = mp.mpf("0.5")
    rows = [
        seam(
            "R: inverse normal, vary p",
            half,
            lambda p: mp.sqrt(2) * mp.erfinv(1 - 2 * p),
            lambda p: -mp.sqrt(2) * mp.erfinv(2 * p - 1),
        ),
        seam(
            "A discovery: b=10, vary s",
            mp.mpf(5),
            lambda s: mp.sqrt(20 * h(s / 10)),
            lambda s: mp.sqrt(20 * h(s / 10)),
        ),
        seam(
            "A exclusion: b=10, vary s",
            mp.mpf(5),
            lambda s: mp.sqrt(-20 * (mp.log1p(s / 10) - s / 10)),
            lambda s: mp.sqrt(-20 * (mp.log1p(s / 10) - s / 10)),
        ),
    ]
    rows.extend(seam("G: helper h, vary x", x, h, h) for x in (half, -half))
    rows.extend(
        seam("B: PMF n=10, vary mu", mu, lambda m: pmf(10, m), lambda m: pmf(10, m))
        for mu in (mp.mpf(90) / 11, mp.mpf(110) / 9)
    )
    rows += [
        seam(
            "C: CDF n=10, vary mu",
            mp.mpf(10),
            lambda m: cdf(10, m),
            lambda m: cdf(10, m),
        ),
        seam(
            "C: SF n=10, vary mu",
            mp.mpf(10),
            lambda m: 1 - cdf(9, m),
            lambda m: 1 - cdf(9, m),
        ),
        seam("T: m=2, vary q (z component)", mp.mpf(4), mp.sqrt, lambda q: (q + 4) / 4),
        seam(
            "T: m=2, vary q (p component)",
            mp.mpf(4),
            lambda q: sf(mp.sqrt(q)),
            lambda q: sf((q + 4) / 4),
        ),
        seam("O: profile, vary s", mp.mpf(10), profile, profile, "0.1"),
        seam(
            "O: n_off=0,N=10,tau=1, vary s",
            mp.mpf(5),
            lambda s: 5 - s,
            lambda _: mp.mpf(0),
            "0.1",
        ),
        seam(
            "S: p=1,trials=2, endpoint extension",
            mp.mpf(1),
            lambda p: 1 - (1 - p) ** 2,
            lambda _: mp.mpf(1),
        ),
    ]
    q = mp.mpf(4)
    threshold = (1 - sf(mp.sqrt(q))) * mp.exp(1)
    rows.append(
        seam(
            "V: q=4,q_ref=2, vary n_ref",
            threshold,
            lambda n: sf(mp.sqrt(q)) + n * mp.exp(-1),
            lambda _: mp.mpf(1),
        )
    )
    # Median quantile changes from count zero to count one at b=ln(2).
    b = mp.log(2)
    alpha = mp.mpf("0.1")

    def limit1(background: Real) -> Real:
        return mp.findroot(
            lambda s: mp.exp(-s) * (1 + background + s) / (1 + background) - alpha,
            (2, 4),
        )

    # At mu=1 the first ranked counts are 1 and 2; their mass is 1.5*exp(-1).
    rows.extend(
        (
            seam(
                "Q: median CLs,cl=0.9, vary b",
                b,
                lambda _: -mp.log(alpha),
                limit1,
                "0.1",
            ),
            seam(
                "F: n=0,b=0,step=1, vary cl at coverage before n=0",
                mp.mpf("1.5") * mp.exp(-1),
                lambda _: mp.mpf(0),
                lambda _: mp.mpf(1),
                "0.1",
            ),
        )
    )
    rows += [
        seam("N: SF, vary z at zero", mp.mpf(0), sf, sf),
        seam(
            "N: CDF, vary z at zero",
            mp.mpf(0),
            lambda z: 1 - sf(z),
            lambda z: 1 - sf(z),
        ),
        seam(
            "U: b=10,sigma_b=2, vary s",
            mp.mpf(5),
            lambda x: unc_branch(x, cancelled=True),
            lambda x: unc_branch(x, cancelled=False),
        ),
        seam("D: LR n=10, vary b", mp.mpf(10), signed_lr, signed_lr),
        seam("D: Li-Ma n_on=10,n_off=20, vary alpha", half, li_ma, li_ma),
    ]
    # At n=3 the tail summation switches at mean=3. Compose each exact inverse
    # with this confidence level to measure the propagated seam rather than a probe.
    cl_upper = 1 - cdf(3, mp.mpf(3))
    cl_lower = cdf(2, mp.mpf(3))
    rows += [
        seam(
            "L: upper n=3, vary cl at mu=3",
            cl_upper,
            lambda c: upper(3, c),
            lambda c: upper(3, c),
            "0.1",
        ),
        seam("L: lower n=3, vary cl at mu=3", cl_lower, lower, lower, "0.1"),
        seam(
            "L: central n=3 lower component, vary cl at B",
            2 * cdf(2, mp.mpf(27) / 11) - 1,
            lambda c: lower((1 + c) / 2),
            lambda c: lower((1 + c) / 2),
            "0.1",
        ),
    ]
    cl_cls = 1 - cdf(3, mp.mpf(3)) / cdf(3, mp.mpf(1))
    rows.append(
        seam(
            "L: CLs n=3,b=1, vary cl at s+b=3",
            cl_cls,
            lambda c: cls_limit(mp.mpf(1), c),
            lambda c: cls_limit(mp.mpf(1), c),
            "0.1",
        )
    )
    return rows


def generate() -> str:
    """Render the local source inventory and the measured seam catalogue."""
    page = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    text = [
        "# Numbers with uncertainty: scope",
        page["LANGUAGES"],
        "",
        (
            "Plain numeric calls retain their signatures and result bits. "
            "This page maps where a future uncertainty value needs special "
            "care. Counts remain exact; only real inputs are candidates for "
            "propagation."
        ),
        "",
        "## Function inventory",
        "",
        (
            "All real inputs below must be finite unless stated otherwise. "
            "MIN_POSITIVE is the smallest positive normal value of the chosen"
            " type. Small fixed arrays of real results count as records. An "
            "integer input stays fixed while a real input varies."
        ),
        "",
        "| Function | Decision | Input limits | Seams and source |",
        "|---|---|---|---|",
    ]
    modules = {}
    for path in sorted((ROOT / "src").glob("*.rs")):
        source = path.read_text().split("#[cfg(test)]")[0]
        for name in re.findall(r"pub fn (\w+)", source):
            modules[name] = path.stem
    if set(modules) != set(ROWS):
        message = f"inventory mismatch: {set(modules) ^ set(ROWS)}"
        raise ValueError(message)
    for name, (limits, seams) in ROWS.items():
        status = limits if limits.startswith("out of scope:") else "in scope"
        domain = "not applicable" if status != "in scope" else limits
        text.append(
            f"| `{name}` | {status} | {domain} | {seams}; [source](../src/{modules[name]}.rs) |"
        )
    float_source = (
        (ROOT / "src/float.rs")
        .read_text()
        .split("pub trait Float", 1)[1]
        .split("\n}", 1)[0]
    )
    text.extend(
        f"| `{name}` | out of scope: sealed Float implementation helper "
        "| trait contract | [source](../src/float.rs) |"
        for name in re.findall(r"fn (\w+)\(", float_source)
    )
    text += [
        "",
        "## Seams",
        (
            f"Generated with mpmath {mp.__version__}; precision 50 decimal digits "
            "(extra guard precision for numerical differentiation)."
        ),
        "",
        (
            "A seam is a change of formula, sign, clamp, integer row or "
            "numerical regime. The labels in the inventory refer to the "
            "families below. Smooth formula switches still use the requested "
            "label corner. A jump means the absolute step exceeds 1% of the "
            "stated typical output std_dev. The illustrative std_dev is 0.01 "
            "for dimensionless results, 0.1 for means; callers must compare "
            "against their own output uncertainty. These choices do not "
            "promise an experimental uncertainty."
        ),
        "",
        (
            "The table gives right minus left value and partial slopes with "
            "respect to the named varying input; other inputs stay fixed. "
            "Values use mpmath at 50 decimal digits. Display uses 15 "
            "significant digits. Zero steps at algebraically identical "
            "formula switches are mathematical limits, not a claim that "
            "adjacent floating point outputs have equal bits. There is no "
            "source text beyond the local formulas. Regenerate with `python3 "
            "-I tools/oracle/gen_uncertainty_scope.py`."
        ),
        "",
        (
            "| Seam and slice | Coordinate | Value step | Left slope | Right "
            "slope | Typical std_dev | Result |"
        ),
        "|---|---|---|---|---|---|---|",
    ]
    with mp.workdps(50):
        text += measurements()
    text += [
        "",
        "### Surface families and endpoint limits",
        "",
        (
            "- N: erfc has no internal library formula seam. normal_sf slope "
            "is -exp(-z²/2)/sqrt(2π), normal_cdf has the opposite slope. Both"
            " approach slope zero at infinite endpoints. Internal libm "
            "approximation regions belong to the math implementation, rather "
            "than a public-function regime."
        ),
        (
            "- R: reflection at p=1/2 has zero step and slope -sqrt(2π) on "
            "both sides. The derived-p seam of expected_cls_limit inherits "
            "this smooth join by the chain rule."
        ),
        (
            "- A/G/U: g=log(1+x)-x switches from its series at abs(x)=1/2; "
            "h=(1+x)log(1+x)-x has slope log(1+x) on both sides. At h's x=-1 "
            "endpoint value is 1 and the right slope is -infinity; x<-1 is an"
            " unreachable extension for positive observed counts. For b "
            "fixed, discovery and exclusion have value zero at s=0 and right "
            "slope 1/sqrt(b). The uncertainty form has right slope "
            "1/sqrt(b+sigma_b²). U switches its cancelled and direct "
            "expressions at s=b/2; both represent the same function and have "
            "zero mathematical step. Its g calls switch when "
            "a=s*b/(b²+(s+b)*sigma_b²) or bb=sigma_b²*s/(b*(b+sigma_b²)) "
            "reaches 1/2. The q2 clamp touches zero at s=0; sigma_b=0 "
            "fallback joins with zero step and sigma_b slope zero. Squaring "
            "underflow activates the same fallback in a tiny type-dependent "
            "interval (E)."
        ),
        (
            "- B: the bd0 series is used when abs(n-mu)<(n+mu)/10, hence "
            "boundaries mu=9n/11 and 11n/9. The exact deviance and its series"
            " have identical limits and derivative 1-n/mu. Multiplication and"
            " the chain rule give the PMF slopes measured above. The stirlerr"
            " change at integer n=15/16 and integer zero-count cases do not "
            "define a seam in a real input; n is fixed."
        ),
        (
            "- P/C: at mu=0, PMF right slopes are -1 for n=0, +1 for n=1 and "
            "0 otherwise; CDF is 1 with right slope -1 only for n=0; SF is 1 "
            "for n=0, else 0 with right slope +1 only for n=1. The domain has"
            " no left value. Complementary-tail switches at mu=n have zero "
            "step, CDF slope -PMF(n,mu), SF slope PMF(n-1,mu). B is inherited"
            " at the starting count of each tail. The domain endpoints at "
            "10^7 have only the interior derivative."
        ),
        (
            "- L: implicit roots have no new mathematical jump: for "
            "CDF(n,u)=1-cl, du/dcl=1/PMF(n,u). Lower limits use SF(n,l)=1-cl,"
            " dl/dcl=-1/PMF(n-1,l), or zero when n=0. For CLs, "
            "CDF(n,s+b)/CDF(n,b)=1-cl, ds/dcl=CDF(n,b)/PMF(n,s+b). Input "
            "derivatives follow implicit differentiation. Internal doubling "
            "and bisection only select probes (E)."
        ),
        (
            "- D: signed deviance crosses zero at b=n with slope -1/sqrt(n) "
            "for n>0. Li-Ma crosses at alpha=n_on/n_off with slope "
            "-n_off/sqrt(alpha*(n_on+n_off)); these are zero-step joins. The "
            "h series switches inherit G through each relative residual. The "
            "zero-total-count branch is constant in alpha."
        ),
        (
            "- T: q=m² has zero step, dz/dq=1/(2m) on both sides, "
            "dp/dq=-exp(-m²/2)/(2m*sqrt(2π)); varying m instead gives dz/dm=0"
            " on both sides at the join. At q=0, z's right slope is +infinity"
            " and p's is -infinity. cls_from_q inherits singular endpoint "
            "slopes in either square root; these are domain boundaries, not "
            "two-sided jumps."
        ),
        (
            "- O: both quadratic-root forms agree at (1+tau)*s=N. For n_off>0"
            " their derivatives agree; at fixed tau, "
            "db/ds=(n_off-(1+tau)*b)/(2*(1+tau)*b+(1+tau)*s-N). For n_off=0 "
            "the root clamps at max(N/(1+tau)-s,0), with slopes -1 and 0. "
            "onoff_q inherits the root and deviance seams. At expected count "
            "zero, a nonzero observed count gives an error, not a finite "
            "jump. A zero observed count uses the continuous term e with "
            "slope 1."
        ),
        (
            "- V: at raw global probability=1 the output is continuous. For "
            "any varying input x the left/raw slope is "
            "d[Q(sqrt(q))+n_ref*exp(-(q-q_ref)/2)]/dx, and the clamped side "
            "has slope zero. trials_factor divides each branch by Q(sqrt(q));"
            " apply the quotient rule. At q=0 the local-tail derivative is "
            "singular."
        ),
        (
            "- S: Sidak has slope trials*(1-p)^(trials-1), including the "
            "endpoint limit 1 for trials=1 and 0 for trials>1 at p=1. At p=0 "
            "the right slope is trials. These are one-sided domain limits."
        ),
        (
            "- Q: each expected-band quantile changes from k to k+1 when "
            "CDF(k,b)=Phi(j), for j=-2,-1,0,1,2. At a threshold the step is "
            "L(k+1,b,cl)-L(k,b,cl); slopes on either side are the "
            "corresponding fixed-count implicit derivatives. The measured "
            "median example is a jump. The integer-output discovery_count has"
            " analogous threshold surfaces but is excluded from propagation."
        ),
        (
            "- F: every FC grid point changes membership at a likelihood-rank"
            " tie or when accumulated accepted probability crosses cl. Grid "
            "endpoint results are k*step: between membership changes, slopes "
            "in b and cl are zero and the slope in step is the selected "
            "integer k. A selected-index change has step "
            "(k_right-k_left)*step, a jump for the typical std_dev above when"
            " step=1. mu_max=k*step changes the scanned grid; reaching the "
            "last selected grid point returns an error rather than a finite "
            "two-sided result. The coverage example above uses mu=1, where "
            "count 1 ranks first and count 2 ranks second and count 0 ranks third; the zero "
            "observation enters above cl=1.5*exp(-1). These families describe all"
            " grid points, rather than a finite list of data-dependent "
            "thresholds."
        ),
        (
            "- E: finite precision adds roundoff staircases, series "
            "termination when term<=sum*epsilon, tail underflow, square "
            "underflow, and root termination at adjacent representable "
            "numbers. These have no universal 50-digit two-sided derivative. "
            "Their locations depend on type and intermediate rounding; the "
            "50-digit table describes the underlying mathematical branches. A"
            " MIN_POSITIVE check, invalid-input limit, nonfinite intermediate"
            " or solver cap has an error on one side: no numeric step or "
            "slope exists there. Do not propagate across an error boundary. A"
            " tiny caller std_dev can make even a rounding step exceed its 1%"
            " threshold; the table's classification must then be reevaluated."
        ),
        "",
        "## Functions",
        "",
    ]
    reference = (ROOT / "docs/pages/functions.md").read_text()
    sections = page["sections"](reference)
    for name in page["crate_functions"](ROOT):
        text += [
            f"### {name}",
            "",
            f"**In plain words:** {page['plain'](sections[name])}",
            "",
        ]
    text += [
        "## Release notes",
        "",
        (
            "Added the plain-call compatibility baseline and the uncertainty "
            "scope inventory. No scalar library code changes."
        ),
        "",
        page["FOOTER"],
        page["MARK"],
        "",
    ]
    return "\n".join(text)


if __name__ == "__main__":
    (ROOT / "docs/uncertainty-scope.md").write_text(generate())
