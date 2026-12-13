"""Build python/README.md from docs/pages/functions.md, the stubs and real example runs.

Usage: python3 docs/worker-notes/gen_readme.py <repository root>
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(sys.argv[1]).resolve()
sys.path.insert(0, str(ROOT / "tools"))
import check_pages as cp

BASE = cp.BASE
FUNCS = (ROOT / "docs/pages/functions.md").read_text()
STUB = (ROOT / "python/pyrmathphysstats/__init__.pyi").read_text()
STUB = re.sub(
    r"\(\n((?:    .*\n)+)\)",
    lambda m: "(" + " ".join(x.strip() for x in m.group(1).splitlines()).rstrip(",") + ")",
    STUB,
)
SIG = {
    m.group(1): m.group(0)[4:-5]
    for m in re.finditer(r"^def (\w+)\(.*\) -> .*: \.\.\.$", STUB, re.M)
}
ENV = dict(
    os.environ,
    RICEMATH_PHYS_STATS_LIB=str(ROOT / "target/release/libricemath_phys_stats_capi.so"),
    PYTHONPATH=str(ROOT / "python"),
)

CALLS = {
    "normal_sf": "3.0", "normal_cdf": "1.96", "z_from_p": "0.05",
    "poisson_pmf": "10, 3.2", "poisson_cdf": "10, 3.2", "poisson_sf": "10, 3.2",
    "upper_limit": "0, 0.9", "lower_limit": "5, 0.9", "central_interval": "5, 0.9",
    "asimov_discovery_z": "10, 100", "asimov_discovery_z_unc": "10, 100, 10",
    "asimov_exclusion_z": "10, 100", "discovery_p_value": "10, 3.2",
    "lr_discovery_z": "10, 3.2", "discovery_count": "3.2, 5.0",
    "cls_values": "3, 2.0, 1.5", "cls_upper_limit": "3, 1.5, 0.95",
    "cls_expected_limits": "1.5, 0.95", "fc_acceptance": "2.0, 1.0, 0.9",
    "fc_interval": "3, 1.0, 0.9, 0.01, 15.0", "p_value_from_q": "9.0",
    "p_value_q_tilde": "9.0, 1.0", "cls_from_q": "4.0, 9.0",
    "expected_cls_limit": "1.0, 0.95, 0.0", "li_ma_z": "25, 100, 0.2",
    "onoff_profile_b": "25, 100, 5.0, 3.0", "onoff_q": "25, 100, 5.0, 3.0",
    "gross_vitells_p_global": "9.0, 3.0, 1.0", "trials_factor": "9.0, 3.0, 1.0",
    "sidak_p_global": "0.01, 5",
}
ORDER = list(re.findall(r"^### (\w+)$", FUNCS, re.M))
assert sorted(ORDER) == sorted(CALLS), set(ORDER) ^ set(CALLS)
HEAD = "import pyrmathphysstats as stats\n\n"


def run(code):
    r = subprocess.run(
        [sys.executable, "-"], input=code, capture_output=True, text=True, env=ENV,
        cwd=ROOT, timeout=30,
    )
    assert not r.stderr, (code, r.stderr)
    return r.stdout


def block(code):
    return "```python\n" + code + "```\n\nOutput:\n\n```text\n" + run(code) + "```\n"


def section_of(fn):
    m = re.search(r"^### " + fn + r"\n(.*?)(?=^#{2,3} |\Z)", FUNCS, re.M | re.S)
    return m.group(1)


def field(body, name):
    m = re.search(r"\*\*" + name + r"\*\*\s*(.*?)(?=\n\n\*\*|\Z)", body, re.S)
    return m.group(1).strip() if m else ""


def unit_of(text, typ):
    low = text.lower()
    if "standard deviation" in low:
        return "standard deviations"
    if "probability" in low or "p-value" in low or "fraction" in low:
        return "none (a fraction)"
    if typ == "int" or "count" in low:
        return "events"
    return "none"


def inputs_table(fn, body):
    types = dict(re.findall(r"(\w+): (\w+)", SIG[fn].split("->")[0]))
    rows, notes = [], []
    for line in field(body, "Inputs:").splitlines():
        line = line.strip()
        m = re.match(r"- `(\w+)`: (.*)", line)
        if not m:
            notes.append(line.lstrip("- "))
            continue
        name, rest = m.groups()
        sents = re.split(r"(?<=\.) ", rest)
        limits = " ".join(sents[1:]) or "see the meaning"
        rows.append(
            f"| `{name}` | `{types.get(name, 'float')}` | {unit_of(rest, types.get(name))} "
            f"| {sents[0]} | {limits} |"
        )
    out = "| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n" + "\n".join(rows)
    if notes:
        out += "\n\n" + " ".join(notes)
    return out


def errors_text(body):
    t = field(body, "It fails when:")
    t = t.replace("`Error::InvalidInput`", "`InvalidInputError`")
    t = t.replace("`Error::NoValue`", "`NoValueError`")
    out = []
    for p in re.split(r", or (?=an? |the |`)", t.rstrip(".")):
        if "InvalidInputError" in p:
            cause = re.sub(r"\s*\(`InvalidInputError`\)", "", p)
            out.append(
                f"- `InvalidInputError` (also a `ValueError`): {cause}. "
                "Give inputs inside the limits of the table."
            )
        elif "NoValueError" in p:
            cause = re.sub(r"\s*\(`NoValueError`\)", "", p)
            out.append(
                f"- `NoValueError` (also an `ArithmeticError`): {cause}. "
                "Change the inputs so that the result exists."
            )
        else:
            out.append("- " + p)
    return "\n".join(out)


def fn_section(fn):
    body = section_of(fn)
    m = re.search(r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\Z)", body, re.S)
    plain = " ".join(m.group(1).split())
    sig = SIG[fn].replace(": ...", "")
    rtype = SIG[fn].split("-> ")[1].replace(": ...", "")
    res = " ".join(field(body, "Result:").split())
    s = f"### `{fn}`\n\n- **In plain words:** {plain}\n- **Call:** `{sig}`\n"
    s += (
        f"- **Float32 form:** `{fn}_f32` has the same inputs. "
        "It rounds them to 32-bit floats first.\n"
    )
    s += "\n**Inputs:**\n\n" + inputs_table(fn, body) + "\n"
    s += f"\n**Result:** Python type `{rtype}`. {res}\n"
    s += "\n**Errors:**\n\n" + errors_text(body) + "\n"
    s += "\n**Example:**\n\n" + block(HEAD + f"print(stats.{fn}({CALLS[fn]}))\n")
    s += "\n**Method:** " + " ".join(field(body, "Method:").split()) + "\n"
    return s


def main():
    plain_lib = re.search(r"^## In plain words\n\n(.*?)\n\n", FUNCS, re.M | re.S).group(1)
    rep = json.loads((ROOT / "docs/validation-report.json").read_text())
    w64 = max(r["worst"] for r in rep if r["type"] == "f64")
    w32 = max(r["worst"] for r in rep if r["type"] == "f32")
    index = "| Function | Call |\n|---|---|\n" + "\n".join(
        f"| [`{fn}`](#{fn}) | `{SIG[fn].replace(': ...', '')}` |" for fn in ORDER
    )
    groups = re.findall(r"^## (.*)\n\n(.*)\n\n(?=###)", FUNCS, re.M)
    quick1 = block(
        HEAD + "p, z = stats.discovery_p_value(10, 3.2)\n"
        'print(f"p = {p:.6e}")\nprint(f"Z = {z:.4f}")\n'
        'print(f"Asimov Z = {stats.asimov_discovery_z(10, 100):.4f}")\n'
        'print(f"upper limit = {stats.upper_limit(0, 0.9):.4f}")\n'
    )
    quick2 = block(
        HEAD + "try:\n    stats.discovery_p_value(10, 0.0)\n"
        "except stats.InvalidInputError as error:\n"
        "    print(type(error).__name__, isinstance(error, ValueError))\n"
        "    print(error.name, error.position, error.kind_name)\n    print(error.reason)\n"
    )
    err_block = block(
        HEAD + 'try:\n    stats.normal_sf(float("nan"))\nexcept stats.PhysStatsError as error:\n'
        '    print(f"status={error.status} kind={error.kind} kind_name={error.kind_name}")\n'
        '    print(f"name={error.name} position={error.position}")\n'
        '    print(f"reason={error.reason}")\n'
    )
    parts = [
        f"# pyrmathphysstats\n\n{cp.LANGUAGES}\n\n{plain_lib}\n\n"
        "This Python package gives you these functions. It is for people who write Python. "
        "You need no knowledge of Rust.\n",
        "## Install\n\n```sh\npip install pyrmathphysstats\n```\n\n"
        "```python\nimport pyrmathphysstats\n```\n\n"
        "The package supports CPython 3.11 and later.\n"
        "One `abi3` wheel serves all these Python versions on a platform.\n"
        "Wheels are available for these platforms:\n\n"
        "- Linux x86_64 and aarch64 (manylinux and musllinux)\n"
        "- macOS x86_64 and arm64\n- Windows AMD64\n\n"
        "The wheel has no runtime dependency. It uses only the Python standard library.\n"
        f"For the build from source, read the [Python guide]({BASE}docs/python.md).\n",
        "## Quick start\n\nThis program uses 10 observed events over a known background "
        "of 3.2 expected events.\n"
        "It calculates the exact Poisson p-value and its one-sided Gaussian significance.\n"
        "It also calculates an Asimov significance and a classical upper limit.\n\n" + quick1
        + "\nThis program shows an error. A background of 0 is not allowed, "
        "so the call raises an exception.\n\n" + quick2,
        "## Functions\n\nEach function has a section below. "
        "Each function also has an `_f32` form.\n\n"
        "Functions that return several values give a plain Python `tuple`. "
        "The package has no result classes.\n\n" + index
        + "\n\nThe functions in each group:\n\n"
        + "\n".join(f"- **{g}:** {d}" for g, d in groups)
        + "\n\n" + "\n".join(fn_section(fn) for fn in ORDER),
        "## Errors\n\nEach numerical failure raises a subclass of `PhysStatsError`.\n"
        "`PhysStatsError` derives from `Exception`.\n\n"
        "- `InvalidInputError` (also a `ValueError`): an argument is outside its domain.\n"
        "- `NoValueError` (also an `ArithmeticError`): valid inputs have no representable result.\n"
        "- `NullPointerError`: a failure at the C boundary.\n"
        "- `PanicError` (also an `ArithmeticError`): the Rust core stopped with a panic.\n"
        "- `UnknownError`: an error kind that the package does not know.\n\n"
        "Each exception has these attributes:\n\n"
        "- `status`: the full error code.\n- `kind`: the error kind as a number.\n"
        "- `kind_name`: the error kind as text.\n"
        "- `name`: the name of the argument that failed. It can be empty.\n"
        "- `reason`: why the call failed.\n"
        "- `position`: the position of the argument, counted from 0. "
        "It is `None` when no argument is the cause.\n\n"
        "This code catches an error and reads these attributes:\n\n" + err_block
        + "\nA count that is not a whole number, or is out of range, raises `ValueError` "
        "before the call.\n"
        "A wrong argument name or a wrong number of arguments raises `TypeError`.\n"
        "If the package cannot load its native library, it raises `LibraryNotFoundError` "
        "(an `OSError`).\n",
        "## Number types\n\n"
        "- Functions without a suffix use 64-bit floats. A Python `float` is a 64-bit float.\n"
        "- The `_f32` forms round float inputs to 32-bit floats. "
        "They return the result as a Python `float`.\n"
        "- Counts `n`, `n_on` and `n_off` are unsigned 32-bit integers. "
        "A Python `float` with a whole value is also accepted.\n"
        "- `discovery_count` returns a Python `int`. `fc_acceptance` returns a pair of `int` "
        "values. All other results are `float` values or tuples of them.\n",
        "## Accuracy\n\nThe library was compared with high-precision reference values "
        "for 30 functions, in both float types.\n"
        "The reference values came from 60-digit arithmetic in mpmath, "
        "and from scipy and numpy where they have the function.\n"
        "An error is measured in units of the float rounding step times the size of the result.\n"
        f"The largest error found was {w64} such units for 64-bit floats "
        f"and {w32} for 32-bit floats.\n"
        "These numbers are measured errors. They are not a promise for all inputs.\n"
        "The Python package returns the same bits as the Rust core.\n"
        f"See the [validation report]({BASE}docs/validation-report.json).\n",
        "## Release notes\n\nThe newest release is first.\n\n"
        "### Unreleased\n\n"
        "- This page now explains each function, its inputs, its result and its errors.\n\n"
        "### Python 0.1.1 (2026-12-11)\n\n"
        "- First release of the package `pyrmathphysstats` on PyPI.\n"
        "- It calls the same 30 functions as the Rust crate, "
        "with 64-bit and 32-bit float values.\n\n"
        f"The full list of changes is in the [CHANGELOG]({BASE}CHANGELOG.md).\n",
        "## Help\n\nTo report a problem or ask a question, use the "
        "[issues page](https://github.com/ricemath/ricemath-phys-stats/issues).\n",
        "<!-- user-page -->\n\n" + cp.FOOTER,
    ]
    (ROOT / "python/README.md").write_text("\n".join(parts))


main()
