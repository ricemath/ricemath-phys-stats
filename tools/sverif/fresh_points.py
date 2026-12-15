"""Fresh oracle points for SVERIF-2 (a fixture generator like tools/oracle/).

Usage: python3 tools/sverif/fresh_points.py [--out FILE]

Draws inputs that are not in tests/fixtures/ (checked after rounding to f64 and f32) and writes
tests/sverif/generated/fresh_points.tsv. Missing oracle packages are an error;
the replay requires the generated file.
"""

from __future__ import annotations

import argparse
import dataclasses
import datetime as dt
import pathlib
import platform
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

try:
    import formulas as fm  # pyright: ignore[reportMissingImports]
    import gen_fixtures as gf  # pyright: ignore[reportMissingImports]
    import mpmath  # pyright: ignore[reportMissingImports]
    import scipy  # pyright: ignore[reportMissingImports]
except ImportError as exc:
    sys.exit(f"oracle packages missing ({exc}); no fresh points written")

# Inputs only (never reference values): main range, near each range end, each side of a switch.
# Pattern letters as in gen_fixtures.CASES: `i` count, `f` float.
FRESH = {
    "normal_sf": ("f", [(-12.3,), (-0.7,), (0.31,), (4.4,), (36.9,)]),
    "normal_cdf": ("f", [(-36.9,), (-4.4,), (-0.31,), (0.7,), (12.3,)]),
    "z_from_p": ("f", [(3e-250,), (1.7e-12,), (0.49999,), (0.50002,), (0.93,)]),
    "poisson_pmf": ("if", [(7, 4.3), (999_999, 1e6), (31, 30.5), (0, 12.5)]),
    "poisson_cdf": ("if", [(12, 11.5), (200, 199.9), (200, 200.1), (31, 33.7)]),
    "poisson_sf": ("if", [(12, 11.5), (200, 199.9), (200, 200.1), (5, 1e-3)]),
    "upper_limit": ("if", [(4, 0.9), (37, 0.8413), (0, 0.6827), (397, 0.95)]),
    "lower_limit": ("if", [(4, 0.9), (37, 0.8413), (1, 0.6827), (397, 0.95)]),
    "central_interval": ("if", [(4, 0.9), (37, 0.8413), (0, 0.6827)]),
    # D2.7: the last three points of each have s/b from 1e-12 to 1e-2, with sigma_b = 0.
    "asimov_discovery_z": ("ff", [(3.3, 2.9), (1e-9, 5.0), (40.0, 0.07),
                                  (7e-12, 7.0), (3e-6, 30.0), (0.05, 5.0)]),
    "asimov_discovery_z_unc": ("fff", [(3.3, 2.9, 0.4), (1e-9, 5.0, 1.1), (40.0, 7.0, 0.0),
                                       (7e-12, 7.0, 0.0), (3e-6, 30.0, 0.0), (0.05, 5.0, 0.0)]),
    "asimov_exclusion_z": ("ff", [(3.3, 2.9), (1e-9, 5.0), (40.0, 0.07)]),
    "discovery_p_value": ("if", [(12, 5.5), (1, 3.1), (400, 300.5)]),
    "lr_discovery_z": ("if", [(12, 5.5), (2, 3.1), (400, 300.5)]),
    "cls_values": ("iff", [(3, 2.2, 1.7), (0, 4.5, 0.6), (30, 9.5, 21.0)]),
    "cls_upper_limit": ("iff", [(3, 1.7, 0.95), (0, 0.6, 0.9), (30, 21.0, 0.99)]),
    "p_value_from_q": ("f", [(0.013,), (2.7,), (31.4,)]),
    "p_value_q_tilde": ("ff", [(0.013, 2.2), (2.7, 2.2), (31.4, 2.2)]),
    "cls_from_q": ("ff", [(0.9, 1.3), (6.1, 1.3), (11.0, 30.0)]),
    "li_ma_z": ("iif", [(37, 80, 0.5), (0, 12, 0.3), (400, 900, 0.4)]),
    "onoff_profile_b": ("iiff", [(37, 80, 2.0, 5.5), (0, 12, 3.3, 1.5), (12, 0, 0.7, 2.3)]),
    "onoff_q": ("iiff", [(37, 80, 2.0, 5.5), (0, 12, 3.3, 1.5), (12, 0, 0.7, 2.3)]),
    "gross_vitells_p_global": ("fff", [(9.3, 2.5, 0.8), (30.0, 4.1, 1.2), (5.3, 0.2, 0.4)]),
    "trials_factor": ("fff", [(9.3, 2.5, 0.8), (30.0, 4.1, 1.2), (5.3, 0.2, 0.4)]),
    "sidak_p_global": ("ff", [(1e-90, 37.0), (0.013, 12.0), (0.17, 3.5), (0.0013, 27.0)]),
    "discovery_count": ("ff", [(2.7, 3.1), (7.3, 4.2), (0.13, 2.1)]),
    "cls_expected_limits": ("ff", [(2.7, 0.91), (7.3, 0.93), (0.13, 0.89)]),
    "fc_acceptance": ("fff", [(1.3, 0.7, 0.91), (3.7, 1.2, 0.87), (0.3, 0.4, 0.93)]),
    "fc_interval": ("iffff", [(1, 0.7, 0.91, 0.2, 12.1),
                               (3, 1.2, 0.87, 0.25, 15.1),
                               (0, 0.4, 0.93, 0.125, 10.1)]),
    "expected_cls_limit": ("fff", [(1.3, 0.91, -1.3), (0.7, 0.93, 0.4), (2.1, 0.89, 1.7)]),
}


def input_key(fn: str, text: str, typ: str) -> tuple:
    """Compare numeric inputs after rounding, independently of decimal formatting."""
    pattern = FRESH[fn][0]
    values = tuple(int(v) if kind == "i" else float(gf.rnd(float(v), typ))
                   for kind, v in zip(pattern, text.split(","), strict=True))
    return fn, values


def fixture_inputs() -> set:
    """Return fixture inputs rounded to both target types."""
    seen = set()
    for name in ("cases.tsv", "cases_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            fields = line.split("\t")
            if len(fields) == 9 and not line.startswith(("#", "function")):
                seen.update((typ, input_key(fields[0], fields[2], typ)) for typ in gf.TYPES)
    return seen


def primitive_bounds(g: gf.Gen, fn: str, pattern: str, case: tuple, start: int) -> None:
    """Include a two-ulp lgamma rounding envelope in the independent float model.

    The small-count Stirling remainder subtracts lgamma from a similar-sized term;
    a single platform math.lgamma evaluation does not measure that sensitivity.
    Both directions are evaluated, without calling the crate or observing its output.
    The existing fourfold margin and power-of-two rounding still determine k.
    """
    if fn in gf.DISCRETE or not g.rows[start:] or g.rows[start][4] != "-":
        return
    args, model_args, _ = gf.typed_args(pattern, case, g.typ)
    oracle = gf.call(fm.MP, fn, args)
    model = gf.call(g.ar, fn, model_args)
    models = gf.float_models(g, fn, model_args, gf.label_of(fn, case), model)
    for direction in (-gf.INF, gf.INF):
        def lgamma(x: object, target: float = direction) -> object:
            value = g.ar.lgamma(x)
            for _ in range(2):
                value = gf.np.nextafter(value, g.np_t(target))
            return value

        arithmetic = dataclasses.replace(g.ar, lgamma=lgamma)
        models.append(gf.call(arithmetic, fn, model_args))
    factors, scales = gf.k_and_scales(g, fn, oracle, model, models)
    for row, factor, scale in zip(g.rows[start:], factors, scales, strict=True):
        row[6], row[7] = gf.text(scale), gf.text(factor)


def main() -> None:
    """Generate all types using the existing independent oracle and float model."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    opt = ap.parse_args()
    seen = fixture_inputs()
    stamp = dt.datetime.now(tz=dt.UTC).date()
    lines = [(f"# generator: tools/sverif/fresh_points.py 2.0; python {platform.python_version()}; "
             f"mpmath {mpmath.__version__}; numpy {gf.np.__version__}; "
             f"scipy {scipy.__version__}; date {stamp}")]
    for typ in gf.TYPES:
        g = gf.Gen(typ)
        info = gf.np.finfo(g.np_t)
        fm.TYPE_TINY.update(tiny=float(info.tiny), max=float(info.max), eps=float(info.eps))
        for fn, (pattern, cases) in FRESH.items():
            print(f"generating {typ} {fn}", flush=True)
            count = 0
            for case in cases:
                texts = {t: gf.typed_args(pattern, case, t)[2] for t in gf.TYPES}
                if any((t, input_key(fn, txt, t)) in seen for t, txt in texts.items()):
                    continue
                before = len(g.rows)
                gf.gen_case(g, fn, pattern, case)
                if any(row[4] != "-" for row in g.rows[before:]):
                    del g.rows[before:]
                    g.drop(fn)
                primitive_bounds(g, fn, pattern, case, before)
                count += len(g.rows) > before
            if count < 3:
                sys.exit(f"{typ} {fn}: only {count} fresh cases (need at least 3)")
        lines.extend(gf.header(g, str(stamp)))
        lines.append("# fresh float model also evaluates lgamma at +/-2 ulps; "
                     "k uses the largest error and the existing fourfold margin")
        if typ == "f64":
            lines.append("type\t" + "\t".join(gf.COLUMNS))
        lines.extend(typ + "\t" + "\t".join(row) for row in g.rows)
    out = pathlib.Path(opt.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n")
    print(f"wrote fresh f64 and f32 rows to {out}")


if __name__ == "__main__":
    with mpmath.workdps(60):
        main()
