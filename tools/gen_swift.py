"""Write the Swift wrapper files, the replay table of the tests and the page table.

Standard library only. Run `python3 tools/gen_swift.py` to write the files, or
`python3 tools/gen_swift.py --check` to fail when a written file differs from the generator.
The wrappers come from the C headers. The page table comes from the C headers and
docs/pages/functions.md.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "swift/Sources/RiceMathPhysStats"
TESTS = ROOT / "swift/tests/RiceMathPhysStatsTests"
HEADERS = [
    ROOT / "capi/include/ricemath_physstats.h",
    ROOT / "capi/include/ricemath_phys_stats_uncertain.h",
]
PAGE = ROOT / "swift/README.md"
TSV = ROOT / "swift/not-in-this-package.tsv"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
LIB_RS = ROOT / "src/lib.rs"
BEGIN = "<!-- generated: functions begin -->"
END = "<!-- generated: functions end -->"
NOTICE = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
NOTICE += "// Run `python3 tools/gen_swift.py` after a change of the C headers.\n\n"
HAND_WRITTEN = {"error_kind", "error_kind_name", "version", "note_text"}
ELEM = {"double": "Double", "float": "Float", "uint32_t": "UInt32"}
DECL_RE = re.compile(r"^(?:int32_t|const char \*)\s*(rm_\w+)\((.*)\);")
RATIO = {"count_ratio_interval", "hardness_ratio_interval"}
FIELDS = {
    2: ("lower", "upper"),
    3: ("clsb", "clb", "cls"),
    5: ("minusTwoSigma", "minusOneSigma", "median", "plusOneSigma", "plusTwoSigma"),
}


@dataclass
class Param:
    """One parameter of a C function."""

    kind: str
    ctype: str
    name: str
    size: int = 0

    @property
    def label(self) -> str:
        """Return the Swift label of the parameter."""
        return {"value": "values", "std_dev": "stdDevs", "corr": "correlation"}.get(
            self.name, camel(self.name)
        )


@dataclass
class Func:
    """One C function of the headers."""

    cname: str
    base: str
    form: str
    params: list[Param] = field(default_factory=list)

    @property
    def single(self) -> str:
        """Return the Swift element type of the real numbers of the function."""
        return "Float" if "f32" in self.form else "Double"

    @property
    def suffix(self) -> str:
        """Return the type suffix of the Swift names of the function."""
        return "F32" if "f32" in self.form else ""

    @property
    def name(self) -> str:
        """Return the Swift name of the function."""
        extra = "Propagate" if self.form.endswith("propagate") else ""
        return camel(self.base) + extra

    def of(self, *kinds: str) -> list[Param]:
        """Return the parameters of the given kinds."""
        return [p for p in self.params if p.kind in kinds]


def camel(snake: str) -> str:
    """Return the camel case form of a snake case name."""
    head, *rest = snake.split("_")
    return head + "".join(part.capitalize() for part in rest)


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def parse_param(text: str) -> Param:
    """Return the parameter that a C parameter text declares."""
    text = text.strip()
    rules = [
        (r"RmPhysstatsErrorDetail \*detail", "detail", 0, 0, 0),
        (r"(\w+) \(\*(\w+)\)\[(\d+)\]", "out_arr", 1, 2, 3),
        (r"rm_measured_out(?:_f32)? \*(\w+)", "mout", 0, 1, 0),
        (r"rm_measured_out(?:_f32)? (\w+)\[(\d+)\]", "mout", 0, 1, 2),
        (r"rm_measured(?:_f32)? (\w+)", "measured", 0, 1, 0),
        (r"const (\w+) (\w+)\[(\d+)\]", "vals", 1, 2, 3),
        (r"const (\w+) \*corr", "corr", 1, 0, 0),
        (r"const (\w+) \*(\w+)", "array", 1, 2, 0),
        (r"(\w+) \*out_grad", "grad", 1, 0, 0),
        (r"(\w+) \*(out)", "out", 1, 2, 0),
        (r"size_t len", "len", 0, 0, 0),
        (r"uint32_t (\w+)", "count", 0, 1, 0),
        (r"(double|float) (\w+)", "real", 1, 2, 0),
    ]
    for pattern, kind, tpos, npos, spos in rules:
        m = re.fullmatch(pattern, text)
        if m:
            ctype = m[tpos] if tpos else ""
            name = {"detail": "detail", "corr": "corr", "grad": "out_grad", "len": "len"}.get(kind)
            name = name or (m[npos] if npos else "out")
            return Param(kind, ctype, name, int(m[spos]) if spos else 1)
    message = "cannot read the C parameter: " + text
    raise ValueError(message)


def split_cname(cname: str) -> tuple[str, str]:
    """Return the base name and the form (plain, f32, u, f32_u, propagate, f32_propagate)."""
    if cname.startswith("rm_physstats_"):
        base = cname.removeprefix("rm_physstats_")
        if base.endswith("_f32"):
            return base.removesuffix("_f32"), "f32"
        return base, "plain"
    base = cname.removeprefix("rm_phys_stats_")
    for suffix in ("_f32_propagate", "_f32_u", "_propagate", "_u"):
        if base.endswith(suffix):
            return base.removesuffix(suffix), suffix.removeprefix("_")
    return base, "plain"


def parse_headers() -> list[Func]:
    """Return the functions of the C headers, in header order."""
    funcs = []
    for header in HEADERS:
        for line in header.read_text().splitlines():
            m = DECL_RE.match(line)
            if not m:
                continue
            base, form = split_cname(m[1])
            if base in HAND_WRITTEN:
                continue
            params = [parse_param(p) for p in m[2].split(",") if p.strip() != "void"]
            funcs.append(Func(m[1], base, form, params))
    return funcs


def header_names() -> list[str]:
    """Return the sorted names of all functions that the C headers declare."""
    names = set()
    for header in HEADERS:
        names |= {m[1] for line in header.read_text().splitlines() if (m := DECL_RE.match(line))}
    return sorted(names)


def result_type(func: Func) -> str:
    """Return the Swift result type of a function."""
    out = func.of("out", "out_arr", "mout")[0]
    if func.form.endswith("propagate"):
        return "PropagationResult" + func.suffix
    if func.form.endswith("u"):
        unit = "UncertainResult" + func.suffix
        return (
            unit
            if out.size == 1 and out.kind == "mout" and not is_array(func)
            else "[" + unit + "]"
        )
    if out.kind == "out":
        return ELEM[out.ctype]
    return struct_name(func, out)


def is_array(func: Func) -> bool:
    """Return true when the measured output is an array of several results."""
    return func.of("mout")[0].size > 1


def struct_name(func: Func, out: Param) -> str:
    """Return the name of the Swift struct for an array output."""
    if func.base in RATIO:
        return "RatioInterval" + func.suffix
    if out.size == 2 and "p_value" in func.base:
        return "PValueZ" + func.suffix
    kind = {2: "Interval", 3: "ClsValues", 5: "ExpectedLimits"}[out.size]
    if out.ctype == "uint32_t":
        kind = "Count" + kind
    return kind + func.suffix


def swift_params(func: Func) -> list[str]:
    """Return the Swift parameter declarations of a wrapper."""
    one = func.single
    out = []
    for p in func.params:
        if p.kind == "real":
            out.append(p.label + ": " + one)
        elif p.kind == "count":
            out.append(camel(p.name) + ": UInt32")
        elif p.kind == "array":
            out.append(camel(p.name) + ": [" + ELEM[p.ctype] + "]")
        elif p.kind == "measured":
            out.append(camel(p.name) + ": Measured" + func.suffix)
        elif p.kind == "vals":
            out.append(p.label + ": [" + one + "]")
        elif p.kind == "corr":
            out.append("correlation: [" + one + "]? = nil")
    return out


def signature(func: Func) -> str:
    """Return the Swift signature of a wrapper, without the body."""
    args = ", ".join(swift_params(func))
    return "public static func " + func.name + "(" + args + ") throws -> " + result_type(func)


def c_args(func: Func) -> str:
    """Return the argument list of the C call."""
    first = (func.of("array") or [None])[0]
    args = []
    for p in func.params:
        if p.kind in {"real", "count"}:
            args.append(camel(p.name) if p.kind == "count" else p.label)
        elif p.kind == "len" and first is not None:
            args.append(camel(first.name) + ".count")
        elif p.kind in {"array", "vals"}:
            args.append(
                p.label + ".baseAddress" if p.kind == "vals" else camel(p.name) + ".baseAddress"
            )
        elif p.kind == "measured":
            label = camel(p.name)
            type_name = "rm_measured" + ("_f32" if func.suffix else "")
            args.append(type_name + "(value: " + label + ".value, std_dev: " + label + ".stdDev)")
        elif p.kind == "corr":
            args.append("correlation")
        elif p.kind == "grad":
            args.append("&grad")
        elif p.kind == "detail":
            args.append("&detail")
        else:
            args.append("&out")
    return ", ".join(args)


def out_decl(func: Func) -> list[str]:
    """Return the Swift lines that declare the output storage."""
    out = func.of("out", "out_arr", "mout")[0]
    one = func.single
    lines = []
    if func.form.endswith("u") or func.form.endswith("propagate"):
        unit = "rm_measured_out" + ("_f32" if func.suffix else "")
        lines.append(
            "var out = [" + unit + "](repeating: " + unit + "(), count: " + str(out.size) + ")"
        )
        if func.form.endswith("propagate"):
            reals = func.of("vals")[0].size
            lines.append(
                "var grad = [" + one + "](repeating: 0, count: " + str(reals * out.size) + ")"
            )
    elif out.kind == "out":
        lines.append("var out: " + ELEM[out.ctype] + " = 0")
    else:
        tup = "(" + ", ".join([ELEM[out.ctype]] * out.size) + ")"
        lines.append("var out: " + tup + " = (" + ", ".join(["0"] * out.size) + ")")
    return [*lines, "var detail = RmPhysstatsErrorDetail()"]


def guards(func: Func) -> list[str]:
    """Return the Swift lines that check the lengths of the array arguments."""
    arrays = func.of("array")
    lines = []
    for other in arrays[1:]:
        label = camel(other.name)
        lines.append("guard " + camel(arrays[0].name) + ".count == " + label + ".count else {")
        lines.append('    throw PhysStatsError.lengthMismatch("' + other.name + '")')
        lines.append("}")
    vals = func.of("vals")
    if vals:
        size = vals[0].size
        lines.append("guard values.count == " + str(size) + " else {")
        lines.append('    throw PhysStatsError.lengthMismatch("value")')
        lines.append("}")
        lines.append("guard stdDevs.count == " + str(size) + " else {")
        lines.append('    throw PhysStatsError.lengthMismatch("std_dev")')
        lines.append("}")
        lines.append(
            "guard correlation == nil || correlation?.count == " + str(size * size) + " else {"
        )
        lines.append('    throw PhysStatsError.lengthMismatch("corr")')
        lines.append("}")
    return lines


def call_lines(func: Func) -> list[str]:
    """Return the Swift lines that call the C function and keep its code."""
    openers = [
        camel(p.name) + ".withUnsafeBufferPointer { " + camel(p.name) + " in"
        for p in func.of("array")
    ]
    openers += [p.label + ".withUnsafeBufferPointer { " + p.label + " in" for p in func.of("vals")]
    if func.of("corr"):
        openers.append("withOptionalPointer(correlation) { correlation in")
    call = func.cname + "(" + c_args(func) + ")"
    if not openers:
        return ["let code = " + call]
    lines = ["let code = " + openers[0]]
    lines += ["    " * i + "    " + text for i, text in enumerate(openers[1:])]
    pad = "    " * len(openers)
    lines.append(pad + call)
    lines += ["    " * (len(openers) - 1 - i) + "}" for i in range(len(openers))]
    return lines


def return_lines(func: Func) -> list[str]:
    """Return the Swift lines that check the code and return the result."""
    out = func.of("out", "out_arr", "mout")[0]
    suffix = func.suffix
    unit = "UncertainResult" + suffix
    build = (
        "{ " + unit + "(value: $0.value, stdDev: $0.std_dev, note: PhysStats.noteText($0.note)) }"
    )
    if func.base in RATIO and func.form in {"plain", "f32"}:
        name = struct_name(func, out)
        return [
            "if code & 255 == 6 { return " + name + "(lower: out.0, upper: nil) }",
            "try PhysStats.check(code, detail)",
            "return " + name + "(lower: out.0, upper: out.1)",
        ]
    lines = ["try PhysStats.check(code, detail)"]
    if func.form.endswith("propagate"):
        lines.append(
            "return PropagationResult" + suffix + "(outputs: out.map" + build + ", gradient: grad)"
        )
    elif func.form.endswith("u"):
        mapped = "out.map" + build
        lines.append("return " + (mapped if result_type(func).startswith("[") else mapped + "[0]"))
    elif out.kind == "out":
        lines.append("return out")
    else:
        names = FIELDS[out.size]
        if out.size == 2 and "p_value" in func.base:
            names = ("p", "z")
        pairs = ", ".join(n + ": out." + str(i) for i, n in enumerate(names))
        lines.append("return " + struct_name(func, out) + "(" + pairs + ")")
    return lines


def wrapper(func: Func) -> str:
    """Return the Swift source of one wrapper function."""
    body = guards(func) + out_decl(func) + call_lines(func) + return_lines(func)
    text = "    /// Call `" + func.cname + "`.\n"
    text += "    " + signature(func) + " {\n"
    return text + "".join("        " + line + "\n" for line in body) + "    }\n"


def struct_fields(name: str) -> tuple[str, ...]:
    """Return the field names of a result struct."""
    if name.startswith("PValueZ"):
        return ("p", "z")
    if name.startswith("RatioInterval"):
        return ("lower", "upper")
    if "ClsValues" in name:
        return FIELDS[3]
    if "ExpectedLimits" in name:
        return FIELDS[5]
    return FIELDS[2]


def struct_source(name: str, ctype: str) -> str:
    """Return the Swift source of one result struct."""
    names = struct_fields(name)
    one = ELEM[ctype]
    out = "/// Result `" + name + "` of a call with several outputs.\n"
    out += "public struct " + name + ": Sendable, Equatable {\n"
    for n in names:
        optional = "?" if name.startswith("RatioInterval") and n == "upper" else ""
        out += "    public let " + n + ": " + one + optional + "\n"
    out += (
        "\n    public init("
        + ", ".join(
            n + ": " + one + ("?" if name.startswith("RatioInterval") and n == "upper" else "")
            for n in names
        )
        + ") {\n"
    )
    out += "".join("        self." + n + " = " + n + "\n" for n in names)
    return out + "    }\n}\n"


def used_structs(funcs: list[Func]) -> dict[str, str]:
    """Return the result struct names with their element C types."""
    found: dict[str, str] = {}
    for func in funcs:
        if func.form in {"plain", "f32"}:
            out = func.of("out", "out_arr")[0]
            if out.kind == "out_arr":
                found[struct_name(func, out)] = out.ctype
    return dict(sorted(found.items()))


def sources(funcs: list[Func]) -> dict[Path, str]:
    """Return the generated Swift source files of the package."""
    plain = [f for f in funcs if f.form in {"plain", "f32"}]
    measured = [f for f in funcs if f.form not in {"plain", "f32"}]
    results = NOTICE + "".join(struct_source(n, t) + "\n" for n, t in used_structs(funcs).items())
    files = {SRC / "Results.swift": results.rstrip("\n") + "\n"}
    for name, group in (("PhysStatsPlain", plain), ("PhysStatsUncertain", measured)):
        text = NOTICE + "import CRiceMathPhysStats\n\nextension PhysStats {\n"
        text += "\n".join(wrapper(f) for f in group) + "}\n"
        files[SRC / (name + ".swift")] = text
    files[TESTS / "GeneratedDispatch.swift"] = dispatch_source(funcs)
    return files


def to_double(func: Func, out: Param) -> str:
    """Return the Swift expression that turns a plain result into an array of Double."""
    if out.kind == "out":
        return "[Double(r)]"
    names = struct_fields(struct_name(func, out))
    if func.base in RATIO:
        return "[Double(r.lower), r.upper.map { Double($0) } ?? Double.nan]"
    return "[" + ", ".join("Double(r." + n + ")" for n in names) + "]"


def plain_case(func: Func, *, single: bool) -> list[str]:
    """Return the Swift lines of one case of the plain dispatch for one type."""
    out = func.of("out", "out_arr")[0]
    args = []
    index = 0
    for p in func.params:
        if p.kind == "real":
            args.append(
                p.label
                + ": "
                + ("Float(a[" if single else "a[")
                + str(index)
                + "]"
                + (")" if single else "")
            )
            index += 1
        elif p.kind == "count":
            args.append(camel(p.name) + ": try count(a[" + str(index) + '], "' + p.name + '")')
            index += 1
    call = "try PhysStats." + func.name + "(" + ", ".join(args) + ")"
    return ["let r = " + call, "return " + to_double(func, out)]


def dispatch_source(funcs: list[Func]) -> str:
    """Return the Swift test source with the replay dispatch."""
    plain = [f for f in funcs if f.form == "plain" and not f.of("array")]
    singles = {f.base: f for f in funcs if f.form == "f32" and not f.of("array")}
    text = NOTICE + "import RiceMathPhysStats\n\n"
    text += "/// Call a plain function by its C name; nil when the name is unknown.\n"
    text += (
        "func dispatchPlain(_ name: String, single: Bool, _ a: [Double]) throws -> [Double]? {\n"
    )
    text += "    switch name {\n"
    for func in plain:
        need = len([p for p in func.params if p.kind in {"real", "count"}])
        text += '    case "' + func.base + '":\n'
        text += "        guard a.count == " + str(need) + " else { throw arity(name, a.count) }\n"
        text += "        if single {\n"
        if func.base in singles:
            text += "".join(
                "            " + line + "\n" for line in plain_case(singles[func.base], single=True)
            )
        else:
            text += "            return nil\n"
        text += "        }\n"
        text += "".join("        " + line + "\n" for line in plain_case(func, single=False))
    text += "    default:\n        return nil\n    }\n}\n\n"
    return text + uncertain_dispatch(funcs)


def uncertain_case(func: Func, prop: Func) -> list[str]:
    """Return the Swift lines of one case of the uncertain dispatch."""
    counts = [camel(p.name) + ": c[" + str(i) + "]" for i, p in enumerate(func.of("count"))]
    reals = [
        camel(p.name) + ": Measured(value: v[" + str(i) + "], stdDev: d[" + str(i) + "])"
        for i, p in enumerate(func.of("measured"))
    ]
    first = ", ".join(counts + reals)
    second = ", ".join([*counts, "values: v", "stdDevs: d", "correlation: nil"])
    wrap = "m" if result_type(func).startswith("[") else "[m]"
    size = str(len(func.of("count")))
    return [
        "let m = try PhysStats." + func.name + "(" + first + ")",
        "let p = try PhysStats." + prop.name + "(" + second + ")",
        "let out = c.count > " + size + " ? Int(c[" + size + "]) : 0",
        "return UncertainCase(measured: "
        + wrap
        + ", propagated: p, output: out, counts: "
        + size
        + ")",
    ]


def uncertain_dispatch(funcs: list[Func]) -> str:
    """Return the Swift source of the dispatch of the measured forms."""
    props = {f.base: f for f in funcs if f.form == "propagate"}
    text = "/// Call the measured form and the propagate form by the C name; nil when unknown.\n"
    text += "func dispatchUncertain(\n"
    text += "    _ name: String, _ c: [UInt32], _ v: [Double], _ d: [Double]\n"
    text += ") throws -> UncertainCase? {\n    switch name {\n"
    for func in funcs:
        if func.form != "u":
            continue
        text += '    case "' + func.base + '":\n'
        text += "".join("        " + line + "\n" for line in uncertain_case(func, props[func.base]))
    return text + "    default:\n        return nil\n    }\n}\n"


def wrapped(funcs: list[Func], cname: str) -> bool:
    """Return true when a generated or hand written wrapper calls the C function."""
    return cname in {f.cname for f in funcs} or split_cname(cname)[0] in HAND_WRITTEN


def tsv_source(funcs: list[Func]) -> str:
    """Return the text of swift/not-in-this-package.tsv."""
    rows = [
        n + "\tno Swift call is written for this function"
        for n in header_names()
        if not wrapped(funcs, n)
    ]
    return "".join(row + "\n" for row in rows)


def sections(text: str) -> dict[str, str]:
    """Map each normalised header name of a page to the text below it."""
    out: dict[str, str] = {}
    name = None
    buf: list[str] = []
    for line in text.splitlines():
        head = re.match(r"#{1,6}\s+(.*)", line)
        if head:
            if name is not None:
                out[name] = "\n".join(buf)
            name = norm(re.sub(r"[`()\s]", "", head[1]))
            buf = []
        else:
            buf.append(line)
    if name is not None:
        out[name] = "\n".join(buf)
    return out


def keep_blocks(body: str) -> list[str]:
    """Return the blocks of a function section that the Swift page keeps."""
    wanted = (
        "**In plain words:**",
        "**Inputs:**",
        "**Result:**",
        "**It fails when:**",
        "**Method:**",
    )
    blocks = [b.strip() for b in re.split(r"\n\s*\n", body)]
    return [b for b in blocks if b.startswith(wanted)]


def first_sentence(text: str) -> str:
    """Return the text up to its first full stop."""
    return text.split(". ", 1)[0].rstrip(".").replace("|", "/")


def inputs_cell(blocks: list[str]) -> str:
    """Return the table cell with the inputs and their units."""
    for block in blocks:
        if block.startswith("**Inputs:**"):
            lines = block.splitlines()[1:]
            items = [first_sentence(line[2:]) for line in lines if line[:2] == "- "]
            return "; ".join(items)
    return "none"


def result_cell(blocks: list[str]) -> str:
    """Return the table cell with the result and its unit."""
    for block in blocks:
        if block.startswith("**Result:**"):
            return first_sentence(block.removeprefix("**Result:**").strip())
    return "text"


def bases(funcs: list[Func]) -> dict[str, list[Func]]:
    """Group the functions by C base name, in sorted order."""
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        groups.setdefault(func.base, []).append(func)
    return dict(sorted(groups.items()))


def form_text(group: list[Func]) -> str:
    """Return the forms of one function that the wrapper has."""
    names = {
        "plain": "`Double`",
        "f32": "`Float`",
        "u": "`Measured`",
        "f32_u": "`MeasuredF32`",
        "propagate": "`" + group[0].name + "Propagate`",
        "f32_propagate": "`Float` arrays",
    }
    return ", ".join(names[f.form] for f in group if f.form in names)


def table_rows(funcs: list[Func], texts: dict[str, str]) -> str:
    """Return the rows of the function table, one for each C base name."""
    rows = []
    for base, group in bases(funcs).items():
        blocks = keep_blocks(texts.get(norm(base), ""))
        cells = [
            "`" + camel(base) + "`",
            form_text(group),
            inputs_cell(blocks),
            result_cell(blocks),
        ]
        rows.append("| " + " | ".join(cells) + " |")
    return "\n".join(rows) + "\n"


def function_sections(funcs: list[Func], texts: dict[str, str]) -> str:
    """Return the page sections, one for each Swift function name."""
    out = ""
    for base, group in bases(funcs).items():
        blocks = keep_blocks(texts.get(norm(base), ""))
        if not blocks:
            blocks = ["**In plain words:** " + base.replace("_", " ") + "."]
        sigs = [signature(f) for f in group if f.form in {"plain", "f32", "u", "propagate"}]
        out += "### " + camel(base) + "\n\n```swift\n" + "\n".join(sigs) + "\n```\n\n"
        out += "\n\n".join(blocks) + "\n\n"
    return out


def crate_missing(funcs: list[Func]) -> str:
    """Return the names of the Rust functions that have no Swift name."""
    text = LIB_RS.read_text()
    names: list[str] = []
    for m in re.finditer(r"pub use \w+::\{([^}]*)\};", text):
        names += [n.strip() for n in m[1].split(",") if n.strip().islower()]
    names += re.findall(r"pub use batch::(\w+);", text)
    have = {norm(f.base) for f in funcs}
    return ", ".join(n for n in names if n.islower() and norm(n) not in have)


def region(funcs: list[Func]) -> str:
    """Return the generated region of the page."""
    texts = sections(FUNCTIONS_MD.read_text())
    out = "## Function table\n\n"
    out += "Each line is one function. The `Double` form and the `Float` form share the line. "
    out += "The `Measured` form takes a value and a standard deviation for each real input.\n\n"
    out += "| Function | Forms | Inputs and units | Result and unit |\n|---|---|---|---|\n"
    out += table_rows(funcs, texts) + "\n## Functions\n\n"
    out += function_sections(funcs, texts)
    return out + "Not in this language: " + crate_missing(funcs) + "\n"


def page_source(funcs: list[Func]) -> str:
    """Return the page text with the generated region in place."""
    text = PAGE.read_text()
    head, _, rest = text.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return head + BEGIN + "\n\n" + region(funcs) + "\n" + END + tail


def main() -> int:
    """Write the generated files, or compare them with `--check`."""
    funcs = parse_headers()
    files = sources(funcs)
    files[TSV] = tsv_source(funcs)
    if BEGIN in PAGE.read_text():
        files[PAGE] = page_source(funcs)
    bad = [p for p, text in files.items() if not p.is_file() or p.read_text() != text]
    if "--check" in sys.argv:
        for path in bad:
            print("gen_swift: differs from the generator: " + str(path.relative_to(ROOT)))
        return 1 if bad else 0
    for path in bad:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(files[path])
    return 0


if __name__ == "__main__":
    sys.exit(main())
