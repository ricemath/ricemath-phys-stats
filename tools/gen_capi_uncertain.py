"""Generate the scalar uncertainty exports and their C99 declarations.

Usage: python3 -I tools/gen_capi_uncertain.py [--check]

The table ROWS is the one list of in-scope single-output scalar functions.
The script rewrites the invocation block at the end of capi/src/scalar_u.rs
and the declaration block of capi/include/ricemath_phys_stats_uncertain.h,
between the marker lines. With --check it only reports a difference.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUST = ROOT / "capi/src/scalar_u.rs"
HEADER = ROOT / "capi/include/ricemath_phys_stats_uncertain.h"
RUST_BEGIN = "// BEGIN GENERATED: tools/gen_capi_uncertain.py"
RUST_END = "// END GENERATED"
C_BEGIN = "/* BEGIN GENERATED: tools/gen_capi_uncertain.py */"
C_END = "/* END GENERATED */"

# (module, name, count parameters in plain order, real inputs in plain order)
ROWS = [
    ("asimov", "asimov_discovery_z", [], ["s", "b"]),
    ("asimov", "asimov_discovery_z_unc", [], ["s", "b", "sigma_b"]),
    ("asimov", "asimov_exclusion_z", [], ["s", "b"]),
    ("normal", "normal_sf", [], ["z"]),
    ("normal", "normal_cdf", [], ["z"]),
    ("normal", "z_from_p", [], ["p"]),
    ("asymptotic", "cls_from_q", [], ["q", "q_asimov"]),
    ("asymptotic", "expected_cls_limit", [], ["sigma", "cl", "n_sigma"]),
    ("lee", "gross_vitells_p_global", [], ["q", "n_ref", "q_ref"]),
    ("lee", "trials_factor", [], ["q", "n_ref", "q_ref"]),
    ("lee", "sidak_p_global", [], ["p_local", "trials"]),
    ("onoff", "li_ma_z", ["n_on", "n_off"], ["alpha"]),
    ("onoff", "onoff_profile_b", ["n_on", "n_off"], ["tau", "s"]),
    ("onoff", "onoff_q", ["n_on", "n_off"], ["tau", "s"]),
    ("poisson", "poisson_pmf", ["n"], ["mu"]),
    ("poisson", "poisson_cdf", ["n"], ["mu"]),
    ("poisson", "poisson_sf", ["n"], ["mu"]),
    ("cls", "cls_upper_limit", ["n"], ["b", "cl"]),
    ("counting", "lr_discovery_z", ["n"], ["b"]),
    ("limits", "upper_limit", ["n"], ["cl"]),
    ("limits", "lower_limit", ["n"], ["cl"]),
]

# (module, name, count parameters, real inputs, number of output fields);
# outputs are one measured
# result each, gradients are row-major outputs by inputs.
MULTI = [
    ("asymptotic", "p_value_from_q", [], ["q"], 2),
    ("asymptotic", "p_value_q_tilde", [], ["q", "mu_over_sigma"], 2),
    ("counting", "discovery_p_value", ["n"], ["b"], 2),
    ("fc_poisson", "fc_interval", ["n"], ["b", "cl", "step", "mu_max"], 2),
    ("limits", "central_interval", ["n"], ["cl"], 2),
    ("cls", "cls_values", ["n"], ["s", "b"], 3),
    ("cls", "cls_expected_limits", [], ["b", "cl"], 5),
]
MULTI_RUST = ROOT / "capi/src/multi_u.rs"
C_MULTI_BEGIN = "/* BEGIN GENERATED MULTI: tools/gen_capi_uncertain.py */"


def multi_rust_block() -> str:
    """Return the multi-output macro invocations."""
    lines = [RUST_BEGIN]
    for module, name, counts, reals, outs in MULTI:
        base = f"rm_phys_stats_{name}"
        symbols = f"{base}_u, {base}_f32_u, {base}_propagate, {base}_f32_propagate"
        lines.extend(
            (
                f'multi!("{name}", {module}, {name}_u, {name}_propagate,',
                f"    [{symbols}],",
                (
                    f"    counts: [{', '.join(counts)}], "
                    f"reals: [{', '.join(reals)}], outputs: {outs});"
                ),
            )
        )
    lines.append(RUST_END)
    return "\n".join(lines) + "\n"


def multi_c_block() -> str:
    """Return the C99 declarations of the multi-output forms."""
    lines = [C_MULTI_BEGIN]
    for _, name, counts, reals, outs in MULTI:
        base = f"rm_phys_stats_{name}"
        n = len(reals)
        for suffix, real, meas, out in (
            ("", "double", "rm_measured", "rm_measured_out"),
            ("_f32", "float", "rm_measured_f32", "rm_measured_out_f32"),
        ):
            head = [f"uint32_t {c}" for c in counts]
            lines.append(
                f"/* {name}{suffix}: {outs} outputs; reals {', '.join(reals)}; "
                f"out_grad is {outs} x {n}, row-major. */"
            )
            args = [*head, *(f"{meas} {r}" for r in reals)]
            args += [f"{out} out[{outs}]", "RmPhysstatsErrorDetail *detail"]
            lines.append(f"int32_t {base}{suffix}_u({', '.join(args)});")
            args = [*head, f"const {real} value[{n}]", f"const {real} std_dev[{n}]"]
            args += [f"const {real} *corr", f"{out} out[{outs}]", f"{real} *out_grad"]
            args.append("RmPhysstatsErrorDetail *detail")
            lines.append(f"int32_t {base}{suffix}_propagate({', '.join(args)});")
    lines.append(C_END)
    return "\n".join(lines) + "\n"


def rust_block() -> str:
    """Return the macro invocations."""
    lines = [RUST_BEGIN]
    for module, name, counts, reals in ROWS:
        base = f"rm_phys_stats_{name}"
        symbols = f"{base}_u, {base}_f32_u, {base}_propagate, {base}_f32_propagate"
        lines.extend(
            (
                f'scalar!("{name}", {module}, {name}_u, {name}_propagate,',
                f"    [{symbols}],",
                f"    counts: [{', '.join(counts)}], reals: [{', '.join(reals)}]);",
            )
        )
    lines.append(RUST_END)
    return "\n".join(lines) + "\n"


def c_block() -> str:
    """Return the C99 declarations."""
    lines = [C_BEGIN]
    for _, name, counts, reals in ROWS:
        base = f"rm_phys_stats_{name}"
        n = len(reals)
        for suffix, real, meas, out in (
            ("", "double", "rm_measured", "rm_measured_out"),
            ("_f32", "float", "rm_measured_f32", "rm_measured_out_f32"),
        ):
            head = [f"uint32_t {c}" for c in counts]
            lines.append(
                f"/* {name}{suffix}: measured form; reals {', '.join(reals)}. */"
            )
            args = [*head, *(f"{meas} {r}" for r in reals)]
            args += [f"{out} *out", "RmPhysstatsErrorDetail *detail"]
            lines.append(f"int32_t {base}{suffix}_u({', '.join(args)});")
            args = [*head, f"const {real} value[{n}]", f"const {real} std_dev[{n}]"]
            args += [f"const {real} *corr", f"{out} *out", f"{real} *out_grad"]
            args.append("RmPhysstatsErrorDetail *detail")
            lines.append(f"int32_t {base}{suffix}_propagate({', '.join(args)});")
    lines.append(C_END)
    return "\n".join(lines) + "\n"


def replace(text: str, begin: str, end: str, block: str) -> str:
    """Replace the marked block, or insert it before the fallback anchor."""
    if begin in text:
        head, rest = text.split(begin, 1)
        tail = rest.split(end, 1)[1].lstrip("\n")
        return head + block + tail
    return text.rstrip("\n") + "\n" + block


def main() -> int:
    """Rewrite or check both files."""
    rust = replace(RUST.read_text(), RUST_BEGIN, RUST_END, rust_block())
    header_text = HEADER.read_text()
    anchor = "/* Static zero-terminated text for a note; never null. */"
    if C_BEGIN not in header_text:
        header_text = header_text.replace(anchor, C_BEGIN + C_END + "\n" + anchor)
    header = replace(header_text, C_BEGIN, C_END, c_block())
    multi_text = MULTI_RUST.read_text()
    multi_rust = replace(multi_text, RUST_BEGIN, RUST_END, multi_rust_block())
    if C_MULTI_BEGIN not in header:
        header = header.replace(
            C_END + "\n/* Static",
            C_END + "\n" + C_MULTI_BEGIN + C_END + "\n/* Static",
            1,
        )
    header = replace(header, C_MULTI_BEGIN, C_END, multi_c_block())
    if "--check" in sys.argv:
        same = (
            rust == RUST.read_text()
            and header == HEADER.read_text()
            and multi_rust == multi_text
        )
        print("current" if same else "capi uncertain declarations differ")
        return 0 if same else 1
    RUST.write_text(rust)
    MULTI_RUST.write_text(multi_rust)
    HEADER.write_text(header)
    return 0


if __name__ == "__main__":
    sys.exit(main())
