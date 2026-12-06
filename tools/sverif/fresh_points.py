"""Fresh oracle points for SVERIF-2 (a fixture generator like tools/oracle/).

Usage: python3 tools/sverif/fresh_points.py [--upstream-src PATH] [--out FILE]

Imports the oracle modules (read only), draws inputs that are not in tests/fixtures/ (checked after
rounding to f64 and to f32), and writes tests/sverif/generated/fresh_points.tsv: one row per
point with the oracle value (17 significant digits) and the upstream value or `-`.
A missing package is reported as `SKIPPED: <what>` and no file is written.
"""

from __future__ import annotations

import argparse
import datetime as dt
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

try:
    import formulas as fm
    import gen_fixtures as gf
    import mpmath
    import scipy
except ImportError as exc:  # no network may be available: report and stop
    print(f"SKIPPED: oracle packages missing ({exc}); no fresh points written")
    sys.exit(0)

# Inputs only (never reference values): main range, near each range end, each side of a switch.
# Pattern letters as in gen_fixtures.CASES: `i` count, `f` float.
FRESH = {
    "normal_sf": ("f", [(-12.3,), (-0.7,), (0.31,), (4.4,), (36.9,)]),
    "normal_cdf": ("f", [(-36.9,), (-4.4,), (-0.31,), (0.7,), (12.3,)]),
    "z_from_p": ("f", [(3e-250,), (1.7e-12,), (0.49999,), (0.50002,), (0.93,)]),
    "poisson_pmf": ("if", [(7, 4.3), (999_999, 1e6), (31, 30.5), (0, 12.5)]),
    "poisson_cdf": ("if", [(12, 11.5), (200, 199.9), (200, 200.1), (999_999, 9.9e6)]),
    "poisson_sf": ("if", [(12, 11.5), (200, 199.9), (200, 200.1), (5, 1e-3)]),
    "upper_limit": ("if", [(4, 0.9), (37, 0.8413), (0, 0.6827), (999_999, 0.95)]),
    "lower_limit": ("if", [(4, 0.9), (37, 0.8413), (1, 0.6827), (999_999, 0.95)]),
    "central_interval": ("if", [(4, 0.9), (37, 0.8413), (0, 0.6827)]),
    "asimov_discovery_z": ("ff", [(3.3, 2.9), (1e-9, 5.0), (40.0, 0.07)]),
    "asimov_discovery_z_unc": ("fff", [(3.3, 2.9, 0.4), (1e-9, 5.0, 1.1), (40.0, 7.0, 0.0)]),
    "asimov_exclusion_z": ("ff", [(3.3, 2.9), (1e-9, 5.0), (40.0, 0.07)]),
    "discovery_p_value": ("if", [(12, 5.5), (0, 3.1), (400, 300.5)]),
    "lr_discovery_z": ("if", [(12, 5.5), (2, 3.1), (400, 300.5)]),
    "cls_values": ("iff", [(3, 2.2, 1.7), (0, 4.5, 0.6), (30, 9.5, 21.0)]),
    "cls_upper_limit": ("iff", [(3, 1.7, 0.95), (0, 0.6, 0.9), (30, 21.0, 0.99)]),
    "p_value_from_q": ("f", [(0.013,), (2.7,), (31.4,)]),
    "p_value_q_tilde": ("ff", [(0.013, 2.2), (2.7, 2.2), (31.4, 2.2)]),
    "cls_from_q": ("ff", [(0.9, 1.3), (6.1, 1.3), (11.0, 30.0)]),
    "li_ma_z": ("iif", [(37, 80, 0.5), (0, 12, 0.3), (400, 900, 0.4)]),
    "onoff_profile_b": ("iiff", [(37, 80, 2.0, 5.5), (0, 12, 3.3, 1.5)]),
    "onoff_q": ("iiff", [(37, 80, 2.0, 5.5), (0, 12, 3.3, 1.5)]),
    "gross_vitells_p_global": ("fff", [(9.3, 2.5, 0.8), (30.0, 4.1, 1.2)]),
    "trials_factor": ("fff", [(9.3, 2.5, 0.8), (30.0, 4.1, 1.2)]),
    "sidak_p_global": ("ff", [(1e-300, 37.0), (0.013, 12.0)]),
}


def fixture_inputs() -> set:
    """Return the inputs of tests/fixtures/ as (function, text of the args)."""
    seen = set()
    for name in ("cases.tsv", "cases_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            f = line.split("\t")
            if len(f) == 9 and not line.startswith(("#", "function")):
                seen.add((f[0], f[2]))
    return seen


def main() -> None:
    """Write the file of fresh points."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    opt = ap.parse_args()
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
    mpmath.mp.dps = 60
    seen = fixture_inputs()
    up = scipy.__version__
    stamp = dt.datetime.now(tz=dt.UTC).date()
    lines = [
        (
            f"# generator: tools/sverif/fresh_points.py {stamp} "
            f"mpmath {mpmath.__version__} upstream {up}"
        ),
        "function\targs\toracle\tupstream",
    ]
    for fn, (pattern, cases) in FRESH.items():
        for case in cases:
            keys = []
            for typ in ("f64", "f32"):
                _, _, txt = gf.typed_args(pattern, case, typ)
                keys.append((fn, txt))
            if any(k in seen for k in keys):
                continue
            a, _, txt = gf.typed_args(pattern, case, "f64")
            try:
                o = gf.call(fm.MP, fn, a)
            except (
                fm.InvalidInputError,
                ArithmeticError,
                ValueError,
            ) as exc:  # an error case: record the type name
                lines.append(f"{fn}\t{txt}\t{type(exc).__name__}\t-")
                continue
            val = ",".join(mpmath.nstr(v, 17) for v in o)
            lines.append(f"{fn}\t{txt}\t{val}\t-")
    pathlib.Path(opt.out).write_text("\n".join(lines) + "\n")
    print(f"wrote {len(lines) - 2} rows to {opt.out}")


if __name__ == "__main__":
    main()
