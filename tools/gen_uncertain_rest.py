"""Write missing uncertainty forms and fixed-seed Monte Carlo tests from uncertain_rest.tsv."""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEAD = "// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.\n"


def signature(module: str, name: str) -> tuple[list[tuple[str, str]], int]:
    """Read a plain generic scalar/array signature, rejecting unsupported results."""
    text = (ROOT / "src" / f"{module}.rs").read_text()
    match = re.search(
        rf"\npub fn {name}<T: Float>\(([^)]*)\)\s*->\s*Result<(.+?), Error>\s*{{",
        text,
        re.DOTALL,
    )
    if not match:
        msg = f"{module}::{name}: unsupported signature"
        raise SystemExit(msg)
    params = [tuple(p.strip().split(":", 1)) for p in match[1].split(",") if p.strip()]
    params = [(p.strip(), t.strip()) for p, t in params]
    result = match[2].strip()
    array = re.fullmatch(r"\[T; (\d+)\]", result)
    if result != "T" and not array:
        msg = f"{module}::{name}: unsupported result {result}"
        raise SystemExit(msg)
    return params, int(array[1]) if array else 0


def wrapper(
    module: str, name: str, values: list[str], sds: list[str]
) -> tuple[str, str]:
    """Render one wrapper and its Monte Carlo test."""
    params, count = signature(module, name)
    if len(params) != len(values) or len(values) != len(sds):
        msg = f"{name}: argument count mismatch"
        raise SystemExit(msg)
    real = [p for p, t in params if t == "T"]
    args = ", ".join(
        f"{p}: Measured<T>" if t == "T" else f"{p}: {t}" for p, t in params
    )
    plain = ", ".join(f"{p}.value()" if t == "T" else p for p, t in params)
    inner = ", ".join(f"*{p}" if t == "T" else p for p, t in params)
    path = f"crate::{module}::{name}"
    body = f"{path}::<f64>({inner}).ok()"
    if not count:
        body += ".map(|r| [r])"
    names = ", ".join(f'"{p}"' for p in real)
    xs = ", ".join(f"{p}.value().to_f64()" for p in real)
    us = ", ".join(f"{p}.std_dev().to_f64()" for p in real)
    example = ", ".join(
        f"m({v}, {d})" if d != "-" else v for v, d in zip(values, sds, strict=True)
    )
    out = f"[Uncertain<T>; {count}]" if count else "Uncertain<T>"
    if count:
        end = f"""
    let mut out = [Uncertain {{ value: T::ZERO, std_dev: T::ZERO, warning }}; {count}];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {{
        o.value = v;
        o.std_dev = T::from_f64(d);
    }}
    Ok(out)
"""
    else:
        end = """
    let [d] = spread;
    Ok(Uncertain { value: plain_result, std_dev: T::from_f64(d), warning })
"""
    src = f"""
/// [`{name}`]({path}) with independent measured inputs.
///
/// The value has the bits of the plain result. Slopes use checked central differences.
/// Units and valid ranges are those of the plain function.
/// Precision: first-order propagation in f64; the final deviation rounds to T.
///
/// # Errors
/// The plain errors, or no single finite slope for an uncertain input.
///
/// # Examples
/// ```
/// use ricemath_phys_stats::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_phys_stats::uncertain_rest::{name}_u({example}).unwrap();
/// assert!({"r[0]" if count else "r"}.std_dev >= 0.0);
/// ```
///
/// # References
///
/// Same method as `{name}`; see its entry.
pub fn {name}_u<T: Float>({args}) -> Result<{out}, UncertainError> {{
    let plain_result = {path}({plain})?;
    let (spread, warning) = std_devs(
        |[{", ".join(real)}]: &[f64; {len(real)}]| {body},
        &[{names}], &[{xs}], &[{us}],
    )?;
    if spread.iter().any(|d| !T::from_f64(*d).is_finite()) {{
        return Err(UncertainError::Unavailable(Unavailable {{
            reason: "standard deviation out of range"
        }}));
    }}
{end}}}
"""
    crate = "ricemath_phys_stats"
    test_args = ", ".join(
        f"*{p}" if t == "T" else v for (p, t), v in zip(params, values, strict=True)
    )
    call = f"{crate}::{module}::{name}({test_args}).unwrap()"
    x = ", ".join(v for (_, t), v in zip(params, values, strict=True) if t == "T")
    u = ", ".join(d for (_, t), d in zip(params, sds, strict=True) if t == "T")
    got = "r.map(|r| (r.value, r.std_dev))" if count else "[(r.value, r.std_dev)]"
    test = f"""
#[test]
fn {name}_u_agrees_with_monte_carlo() {{
    let r = {crate}::uncertain_rest::{name}_u({example}).unwrap();
    let f = |[{", ".join(real)}]: &[f64; {len(real)}]| {call if count else "[" + call + "]"};
    check("{name}", [{x}], [{u}], f, {got});
}}
"""
    return src, test


TEST_HEAD = """//! Fixed-seed Monte Carlo tests of generated uncertainty forms.
use ricemath_phys_stats::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
fn check<const N: usize, const M: usize>(name: &str, x: [f64; N], u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M], got: [(f64, f64); M]) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) { *a += s * random.normal(); }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j]; sum[j] += d; square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!((got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}", got[j].1);
    }
}
fn m(v: f64, s: f64) -> Measured<f64> { Measured::new(v, s).unwrap() }
"""


HAND_TESTS = "use ricemath_phys_stats::{RatioMethod, cash, count_ratio};\n#[test]\nfn ratios_match_analytic_derivatives_and_plain_bits() {\n    let (lo, hi) = count_ratio::count_ratio_interval_u(\n        5,\n        12,\n        m(2.0, 0.006),\n        m(3.0, 0.012),\n        0.9,\n        RatioMethod::Exact,\n    )\n    .unwrap();\n    let (a, b) =\n        count_ratio::count_ratio_interval(5, 12, 2.0_f64, 3.0, 0.9, RatioMethod::Exact).unwrap();\n    let relative = libm::hypot(0.003, 0.004);\n    for (r, v) in [(lo, a), (hi.unwrap(), b.unwrap())] {\n        assert_eq!(r.value.to_bits(), v.to_bits());\n        assert!((r.std_dev - v * relative).abs() <= 1e-6 * r.std_dev);\n    }\n    let h = count_ratio::hardness_ratio_interval_u(\n        5,\n        12,\n        m(2.0, 0.006),\n        m(3.0, 0.012),\n        0.9,\n        RatioMethod::Exact,\n    )\n    .unwrap();\n    let plain =\n        count_ratio::hardness_ratio_interval(5, 12, 2.0_f64, 3.0, 0.9, RatioMethod::Exact).unwrap();\n    for ((r, v), ratio) in h.into_iter().zip(plain).zip([a, b.unwrap()]) {\n        assert_eq!(r.value.to_bits(), v.to_bits());\n        let expected = 2.0 * ratio / (1.0 + ratio).powi(2) * relative;\n        assert!((r.std_dev - expected).abs() <= 1e-6 * expected);\n    }\n}\n#[test]\nfn absent_ratio_limit_stays_absent_and_hardness_endpoint_is_exact() {\n    let (_, hi) = count_ratio::count_ratio_interval_u(\n        5,\n        0,\n        m(2.0, 0.006),\n        m(3.0, 0.012),\n        0.9,\n        RatioMethod::Exact,\n    )\n    .unwrap();\n    assert!(hi.is_none());\n    let h = count_ratio::hardness_ratio_interval_u(\n        5,\n        0,\n        m(2.0, 0.006),\n        m(3.0, 0.012),\n        0.9,\n        RatioMethod::Exact,\n    )\n    .unwrap();\n    assert_eq!(h[1].value.to_bits(), 1.0_f64.to_bits());\n    assert_eq!(h[1].std_dev.to_bits(), 0.0_f64.to_bits());\n}\n#[test]\nfn wstat_matches_envelope_derivatives_and_plain_bits() {\n    let mut work = [0.0; 2];\n    let signals = [m(3.0, 0.009), m(1.0, 0.003)];\n    let r = cash::wstat_u(&[10, 3], &[20, 4], m(2.0, 0.006), &signals, &mut work).unwrap();\n    assert_eq!(\n        r.value.to_bits(),\n        cash::wstat(&[10, 3], &[20, 4], 2.0_f64, &[3.0, 1.0])\n            .unwrap()\n            .to_bits()\n    );\n    let mut variance = 0.0;\n    let mut gt = 0.0;\n    for (on, off, s, sd) in [(10, 20, 3.0, 0.009), (3, 4, 1.0, 0.003)] {\n        let b = ricemath_phys_stats::onoff_profile_b(on, off, 2.0, s).unwrap();\n        let gs = 2.0 * (1.0 - f64::from(on) / (s + b));\n        gt += 2.0 * (b - f64::from(off) / 2.0);\n        variance += (gs * sd).powi(2);\n    }\n    let expected = libm::sqrt(variance + (gt * 0.006).powi(2));\n    assert!((r.std_dev - expected).abs() <= 1e-6 * expected);\n    assert!(cash::wstat_u(&[1], &[2], m(2.0, 0.0), &[m(1.0, 0.0)], &mut []).is_err());\n}\n"


def main() -> int:
    """Write or check rustfmt-normalized generated files."""
    sources, tests = [], []
    for line in (ROOT / "tools/uncertain_rest.tsv").read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        name, values, sds = line.split("\t")
        module, name = name.split("::")
        src, test = wrapper(module, name, values.split("; "), sds.split("; "))
        sources.append(src)
        tests.append(test)
    header = """//! Generated uncertainty forms for scalar and fixed-array results.
use crate::Float;
use crate::numeric_slope::std_devs;
use crate::uncertain::{Measured, Uncertain, UncertainError, Unavailable};
"""
    files = {
        ROOT / "src/generated/uncertain_rest.rs": HEAD + header + "".join(sources),
        ROOT / "tests/uncertain_rest.rs": HEAD
        + TEST_HEAD
        + "".join(tests)
        + HAND_TESTS,
    }
    stale = []
    for path, body in files.items():
        final = subprocess.run(  # executable is the repository's formatter
            [
                "/usr/bin/env",
                "rustfmt",
                "--edition",
                "2024",
                "--emit",
                "stdout",
            ],
            input=body,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        if path.exists() and path.read_text() == final:
            continue
        stale.append(str(path.relative_to(ROOT)))
        if "--check" not in sys.argv:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(final)
    print(f"{len(sources)} forms; {stale or 'no files'} stale")
    return int(bool(stale) and "--check" in sys.argv)


if __name__ == "__main__":
    raise SystemExit(main())
