"""Write the Kotlin wrapper files, the list of C calls with no wrapper and the page table.

Standard library only. Run `python3 tools/gen_kotlin.py` to write the files, or
`python3 tools/gen_kotlin.py --check` to fail when a written file differs from the generator.
The wrappers come from the public static methods of the Java classes PhysStats and RatioLimits.
The page table and the function sections come from the C headers and docs/pages/functions.md.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/physstats"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/physstats/kotlin"
HEADERS = [
    ROOT / "capi/include/ricemath_physstats.h",
    ROOT / "capi/include/ricemath_phys_stats_uncertain.h",
]
PAGE = ROOT / "kotlin/README.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
LIB_RS = ROOT / "src/lib.rs"
BEGIN = "<!-- generated: functions begin -->"
END = "<!-- generated: functions end -->"
NOTICE = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
NOTICE += "// Run `python3 tools/gen_kotlin.py` after a change of the Java package.\n"
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "when", "object", "typeof", "out", "if"}
TYPES = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "int[]": "IntArray",
    "double[][]": "Array<DoubleArray>",
    "PhysStatsException.Kind": "ErrorKind",
}
DEFAULTS = {
    "correlation": "null",
    "method": "0",
    "priorA": "0.5",
    "priorB": "0.5",
}
RATIO_DEFAULT_FUNCTIONS = {"count", "hardness", "countRatioInterval", "hardnessRatioInterval"}
METHOD_RE = re.compile(
    r"(?:/\*\*((?:(?!\*/).)*)\*/\s*)?public static "
    r"([\w.]+(?:<[\w.]+>)?(?:\[\])*) (\w+)\(([^)]*)\)\s*\{",
    re.DOTALL,
)
RECORD_RE = re.compile(r"public record (\w+)\(")
DECL_RE = re.compile(r"^[A-Za-z_][\w \*]*?\b(rm_\w+)\s*\(")


@dataclass
class Param:
    """One parameter of a Java method."""

    name: str
    jtype: str
    doc: str


@dataclass
class Method:
    """One public static Java method."""

    owner: str
    name: str
    ret: str
    params: list[Param]
    doc: str
    ret_doc: str


def camel(snake: str) -> str:
    """Return the camel case form of a snake case name."""
    head, *rest = snake.split("_")
    return head + "".join(part.capitalize() for part in rest)


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def ktype(jtype: str) -> str:
    """Return the Kotlin type of a Java type."""
    return TYPES.get(jtype, jtype)


def kname(name: str) -> str:
    """Return a Kotlin safe name."""
    return "`" + name + "`" if name in KEYWORDS else name


def clean_doc(text: str) -> str:
    """Return a Javadoc text on one line with the Kotlin page words."""
    lines = (line.strip().lstrip("*").strip() for line in text.splitlines())
    return " ".join(lines).replace("the Java user page", "the Kotlin user page").strip()


def split_doc(raw: str | None) -> tuple[str, dict[str, str], str]:
    """Split a Javadoc block into its text, the parameter texts and the return text."""
    if raw is None:
        return "", {}, ""
    body = "\n".join(line.strip().lstrip("*").strip() for line in raw.splitlines())
    parts = re.split(r"^@", body, flags=re.MULTILINE)
    text = clean_doc(parts[0])
    params: dict[str, str] = {}
    ret = ""
    for part in parts[1:]:
        tag, _, rest = part.partition(" ")
        if tag == "param":
            pname, _, ptext = rest.strip().partition(" ")
            params[pname] = clean_doc(ptext)
        elif tag == "return":
            ret = clean_doc(rest)
    return text, params, ret


def parse_param(text: str, docs: dict[str, str]) -> Param:
    """Return the parameter that a Java parameter text declares."""
    jtype, name = text.rsplit(" ", 1)
    return Param(name, jtype.strip(), docs.get(name, ""))


def parse_java(owner: str) -> list[Method]:
    """Return the public static methods of one Java class, in source order."""
    methods = []
    for m in METHOD_RE.finditer((JAVA / (owner + ".java")).read_text()):
        text, docs, ret_doc = split_doc(m[1])
        params = [parse_param(p.strip(), docs) for p in m[4].split(",") if p.strip()]
        methods.append(Method(owner, m[3], m[2], params, text, ret_doc))
    return methods


def records(owner: str) -> list[str]:
    """Return the names of the records that a Java class declares."""
    return RECORD_RE.findall((JAVA / (owner + ".java")).read_text())


def signature(method: Method) -> str:
    """Return the Kotlin signature (without a body) of a wrapper."""
    args = []
    for p in method.params:
        text = kname(p.name) + ": " + ktype(p.jtype)
        ratio = method.name in RATIO_DEFAULT_FUNCTIONS
        if p.name in DEFAULTS and (p.name == "correlation" or ratio):
            text = text.replace(": Array<DoubleArray>", ": Array<DoubleArray>?")
            text += " = " + DEFAULTS[p.name] + ("f" if p.jtype == "float" else "")
        args.append(text)
    return method.name + "(" + ", ".join(args) + "): " + ktype(method.ret)


def kdoc(method: Method, indent: str) -> str:
    """Return the KDoc block of a wrapper."""
    lines = [indent + "/**", indent + " * " + (method.doc or method.name + "."), indent + " *"]
    lines += [indent + " * @param " + kname(p.name) + " " + p.doc for p in method.params]
    if method.ret_doc:
        lines.append(indent + " * @return " + method.ret_doc)
    lines.append(indent + " */")
    return "\n".join(lines)


def wrapper(method: Method, alias: str) -> str:
    """Return the Kotlin source of one wrapper function."""
    call = alias + "." + method.name + "(" + ", ".join(kname(p.name) for p in method.params) + ")"
    return kdoc(method, "    ") + "\n    fun " + signature(method) + " = " + call + "\n"


def object_source(owner: str, methods: list[Method], doc: str) -> str:
    """Return the Kotlin source file of a wrapper object."""
    alias = "Java" + owner
    out = NOTICE + "package com.ricemath.physstats.kotlin\n\n"
    out += "import com.ricemath.physstats." + owner + " as " + alias + "\n\n"
    out += "/**\n * " + doc + "\n */\nobject " + owner + " {\n"
    out += "\n".join(wrapper(m, alias) for m in methods)
    return out + "}\n"


def types_source(ps_records: list[str]) -> str:
    """Return the Kotlin source file with the type names and the helper functions."""
    out = NOTICE + "package com.ricemath.physstats.kotlin\n\n"
    out += "import com.ricemath.physstats.PhysStats as JavaPhysStats\n"
    out += "import com.ricemath.physstats.RatioLimits as JavaRatioLimits\n\n"
    plain = [
        ("Measured", "com.ricemath.physstats.Measured", "A value with its standard deviation."),
        ("UncertainResult", "com.ricemath.physstats.UncertainResult",
         "A result with `value`, `stdDev`, `gradient` and `warnings`."),
        ("UncertainOutput", "com.ricemath.physstats.UncertainOutput",
         "One named output that is available or has a reason."),
        ("Warning", "com.ricemath.physstats.UncertainResult.Warning",
         "A note with `kind` and `input`."),
        ("PhysStatsException", "com.ricemath.physstats.PhysStatsException",
         "The error of a call, with `kind` and `detail`."),
        ("ErrorKind", "com.ricemath.physstats.PhysStatsException.Kind",
         "The category of an error."),
        ("Limits", "JavaRatioLimits.Limits", "A ratio interval with `low`, `high` and `kind`."),
    ]
    for name, target, doc in plain:
        out += "/** " + doc + " */\ntypealias " + name + " = " + target + "\n\n"
    for name in ps_records:
        out += "/** Result record `" + name + "` with the field names of the Java record. */\n"
        out += "typealias " + name + " = JavaPhysStats." + name + "\n\n"
    out += "/**\n * Make a [Measured] value.\n *\n * @param value the nominal value\n"
    out += " * @param stdDev the standard deviation; zero means an exact value\n"
    out += " * @return the measured value\n */\n"
    out += "fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)\n"
    return out


def header_names() -> list[str]:
    """Return the sorted names of the functions that the C headers declare."""
    names = set()
    for header in HEADERS:
        for line in header.read_text().splitlines():
            m = DECL_RE.match(line)
            if m:
                names.add(m[1])
    return sorted(names)


def split_cname(cname: str) -> tuple[str, str]:
    """Return the base name and the form of a C name: plain, f32, u or propagate."""
    base = re.sub(r"^rm_(phys_?stats)_", "", cname)
    for suffix, form in (("_f32_propagate", "f32_propagate"), ("_f32_u", "f32_u")):
        if base.endswith(suffix):
            return base.removesuffix(suffix), form
    for suffix, form in (("_propagate", "propagate"), ("_u", "u"), ("_f32", "f32")):
        if base.endswith(suffix) and cname.startswith("rm_phys_stats_") == (form != "f32"):
            return base.removesuffix(suffix), form
    return base, "plain"


def wrapped(methods: list[Method], cname: str) -> bool:
    """Return true when a wrapper function calls the C function."""
    base, form = split_cname(cname)
    name = camel(base)
    for m in methods:
        kinds = {p.jtype for p in m.params}
        has_float = any("float" in k for k in kinds)
        has_measured = "Measured" in kinds
        if form == "propagate" and m.name == name + "Propagate":
            return True
        if m.name != name:
            continue
        if form == "u" and has_measured:
            return True
        if form == "f32" and has_float:
            return True
        if form == "plain" and not has_float and not has_measured:
            return True
    return False


def reason(cname: str) -> str:
    """Return the reason why the Java package has no call for a C function."""
    if cname.endswith(("_ratio", "_i64")):
        return "the forms of this language come with its own task"
    form = split_cname(cname)[1]
    if form in {"f32_u", "f32_propagate"}:
        return "the Java package has no float form of the measured calls"
    if cname.endswith("note_text"):
        return "the Java package decodes each note itself and returns it as a warning"
    return "the Java package has no call for this function"


def tsv_source(methods: list[Method]) -> str:
    """Return the text of kotlin/not-in-this-package.tsv."""
    rows = [n + "\t" + reason(n) for n in header_names() if not wrapped(methods, n)]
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
    """Return the blocks of a function section that the Kotlin page keeps."""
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


def form_list(methods: list[Method], name: str) -> str:
    """Return the forms of one function that the wrapper has."""
    forms = []
    for m in methods:
        kinds = {p.jtype for p in m.params}
        if m.name == name + "Propagate":
            forms.append("`" + m.name + "` (arrays and correlation)")
        elif m.name == name and "Measured" in kinds:
            forms.append("`Measured` form (result with `stdDev` and notes)")
        elif m.name == name and any("float" in k for k in kinds):
            forms.append("`Float` form")
        elif m.name == name:
            forms.append("`Double` form")
    return ", ".join(forms)


def table_rows(methods: list[Method], funcs: dict[str, str]) -> str:
    """Return the rows of the function table, one for each C base name."""
    bases: dict[str, list[str]] = {}
    for cname in header_names():
        bases.setdefault(split_cname(cname)[0], []).append(cname)
    rows = []
    for base in sorted(bases):
        name = camel(base)
        blocks = keep_blocks(funcs.get(norm(base), ""))
        have = [c for c in bases[base] if wrapped(methods, c)]
        if have:
            cells = [
                "`" + name + "`",
                form_list(methods, name),
                inputs_cell(blocks),
                result_cell(blocks),
            ]
        else:
            cells = ["`" + name + "`", "not in this package", "none", "none"]
        rows.append("| " + " | ".join(cells) + " |")
    return "\n".join(rows) + "\n"


def function_sections(methods: list[Method], funcs: dict[str, str]) -> str:
    """Return the page sections, one for each Kotlin function name."""
    out = ""
    seen = list(
        dict.fromkeys(
            m.name
            for m in methods
            if m.owner == "PhysStats" and not m.name.endswith("Propagate")
        )
    )
    for name in seen:
        group = {name, name + "Propagate"}
        signatures = [signature(m) for m in methods if m.owner == "PhysStats" and m.name in group]
        blocks = keep_blocks(funcs.get(norm(name), ""))
        if not blocks:
            first = next(m for m in methods if m.name == name)
            blocks = ["**In plain words:** " + first.doc]
        out += "### " + name + "\n\n```kotlin\n" + "\n".join(signatures) + "\n```\n\n"
        out += "\n\n".join(blocks) + "\n\n"
    return out


def crate_missing(methods: list[Method]) -> str:
    """Return the names of the Rust functions that have no Kotlin name."""
    text = LIB_RS.read_text()
    names: list[str] = []
    for m in re.finditer(r"pub use \w+::\{([^}]*)\};", text):
        names += [n.strip() for n in m[1].split(",") if n.strip().islower()]
    names += re.findall(r"pub use batch::(\w+);", text)
    # Generated forms follow their plain functions in documentation and language bindings.
    generated = {
        n
        for path in (LIB_RS.parent.parent / "src/generated").glob("*.rs")
        for n in re.findall(r"^pub fn (\w+)\(", path.read_text(), re.MULTILINE)
    }
    names = [n for n in names if n not in generated]
    have = {norm(m.name) for m in methods}
    return ", ".join(n for n in names if n.islower() and norm(n) not in have)


def region(methods: list[Method]) -> str:
    """Return the generated region of the page."""
    funcs = sections(FUNCTIONS_MD.read_text())
    out = "## Function table\n\n"
    out += "Each line is one function. The `Double` form and the `Float` form share the line. "
    out += "The `Measured` form takes a value and a standard deviation for each real input.\n\n"
    out += "| Function | Forms | Inputs and units | Result and unit |\n|---|---|---|---|\n"
    out += table_rows(methods, funcs) + "\n## Functions\n\n"
    out += function_sections(methods, funcs)
    out += "Not in this language: " + crate_missing(methods) + "\n"
    return out


def page_source(methods: list[Method]) -> str:
    """Return the page text with the generated region in place."""
    text = PAGE.read_text()
    head, _, rest = text.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return head + BEGIN + "\n\n" + region(methods) + "\n" + END + tail


def main() -> int:
    """Write the generated files, or compare them with `--check`."""
    ps = parse_java("PhysStats")
    rl = parse_java("RatioLimits")
    files = {
        OUT / "PhysStats.kt": object_source(
            "PhysStats", ps, "Counting experiment statistics. Thin layer over the Java class."
        ),
        OUT / "RatioLimits.kt": object_source(
            "RatioLimits", rl, "Ratio limits of two counts. Thin layer over the Java class."
        ),
        OUT / "Types.kt": types_source(records("PhysStats")),
        TSV: tsv_source(ps + rl),
        PAGE: page_source(ps + rl),
    }
    bad = [p for p, text in files.items() if not p.is_file() or p.read_text() != text]
    if "--check" in sys.argv:
        for path in bad:
            print("gen_kotlin: differs from the generator: " + str(path.relative_to(ROOT)))
        return 1 if bad else 0
    OUT.mkdir(parents=True, exist_ok=True)
    for path, text in files.items():
        path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
