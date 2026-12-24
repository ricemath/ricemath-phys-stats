"""Exact-number check: no rounded decimal literal in the code of the files of tools/exact_scope.txt.

Standard library only. Run as `python3 -I tools/check_exact_numbers.py [--self-test]`.
"""

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCOPE = ROOT / "tools" / "exact_scope.txt"
IDENT_START = re.compile(r"[A-Za-z_]")
MARK = re.compile(r"^\s*(cited-begin|cited-end|cited|exact-ok-begin|exact-ok-end|exact-ok)\b\s*(:?)\s*(.*)$")
NUMBER = re.compile(
    r"(?P<int>[0-9][0-9_]*)(?P<dot>\.(?![.A-Za-z_])(?P<frac>[0-9][0-9_]*)?)?"
    r"(?P<exp>[eE][+-]?_*[0-9][0-9_]*)?(?P<suffix>[A-Za-z][A-Za-z0-9_]*)?"
)


class CheckError(Exception):
    """A rule of the check is broken."""


def strip_source(text):
    """Return (code, comments): code has comments, strings and char literals blanked; same line breaks."""
    code = []
    comments = {}
    i, n, line = 0, len(text), 1
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            comments.setdefault(line, []).append(text[i + 2 : j])
            i = j
        elif text.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            code.append("".join("\n" if ch == "\n" else " " for ch in text[i:j]))
            line += text.count("\n", i, j)
            i = j
        elif c in "rb" and re.match(r"b?r#*\"", text[i:i + 12]) and not (code and (code[-1][-1:].isalnum() or code[-1][-1:] == "_")):
            m = re.match(r"b?r(#*)\"", text[i:])
            end = text.find('"' + m.group(1), i + m.end())
            j = n if end < 0 else end + 1 + len(m.group(1))
            code.append("".join("\n" if ch == "\n" else " " for ch in text[i:j]))
            line += text.count("\n", i, j)
            i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            j = min(j + 1, n)
            code.append("".join("\n" if ch == "\n" else " " for ch in text[i:j]))
            line += text.count("\n", i, j)
            i = j
        elif c == "'":
            m = re.match(r"'(\\.[^']*|[^\\'])'", text[i:])
            if m:
                code.append(" " * len(m.group(0)))
                i += len(m.group(0))
            else:
                code.append(c)
                i += 1
        else:
            code.append(c)
            if c == "\n":
                line += 1
            i += 1
    return "".join(code), comments


def literals(code):
    """Yield (line, text) of each decimal literal in blanked code."""
    for lineno, row in enumerate(code.split("\n"), 1):
        pos = 0
        while pos < len(row):
            c = row[pos]
            prev = row[pos - 1] if pos else " "
            if c.isdigit() and not (prev.isalnum() or prev == "_"):
                if row.startswith(("0x", "0o", "0b"), pos):
                    m = re.compile(r"[0-9A-Za-z_]+").match(row, pos)
                    pos = m.end()
                    continue
                if prev == "." and not row[:pos].endswith(".."):
                    m = re.compile(r"[0-9]+").match(row, pos)
                    pos = m.end()
                    continue
                m = NUMBER.match(row, pos)
                suffix = m.group("suffix") or ""
                if m.group("exp") is None and suffix[:1] in ("e", "E"):
                    suffix = ""
                is_decimal = bool(m.group("dot") or m.group("exp") or suffix in ("f32", "f64"))
                if is_decimal:
                    yield lineno, m.group(0)
                pos = m.end()
            elif c.isalnum() or c == "_":
                m = re.compile(r"[A-Za-z0-9_]+").match(row, pos)
                pos = m.end()
            else:
                pos += 1


def value_of(token):
    """Exact value of a literal text (underscores and suffix are not part of the value)."""
    t = token.replace("_", "")
    t = re.sub(r"f(32|64)$", "", t)
    if t.endswith("."):
        t += "0"
    return Fraction(t.replace("E", "e"))


def is_binary_exact(token):
    """True when the decimal text is exact in binary, or is a power of ten with exponent 0 or more."""
    v = value_of(token)
    d = v.denominator
    return d & (d - 1) == 0


def check_text(text, name):
    """Return the list of error messages for one file text (empty when it passes)."""
    kept = []
    for row in text.split("\n"):
        if row.strip() == "#[cfg(test)]":
            break
        kept.append(row)
    code, comments = strip_source("\n".join(kept))
    errors = []
    cited_open = ok_open = False
    state = {}
    for lineno in range(1, len(kept) + 1):
        for comment in comments.get(lineno, []):
            m = MARK.match(comment.strip())
            if not m:
                continue
            kind, colon, rest = m.groups()
            if kind.endswith("end"):
                if kind == "cited-end":
                    state.setdefault(lineno, set()).add("cited-end")
                else:
                    state.setdefault(lineno, set()).add("ok-end")
            elif not colon or not rest.strip():
                errors.append(f"{name}:{lineno}: mark `{kind}` has no text after the colon")
            else:
                state.setdefault(lineno, set()).add(kind)
    rows = code.split("\n")
    by_line = {}
    for lineno, token in literals(code):
        by_line.setdefault(lineno, []).append(token)
    for lineno in range(1, len(rows) + 1):
        marks = state.get(lineno, set())
        if "cited-begin" in marks:
            cited_open = True
        if "exact-ok-begin" in marks:
            ok_open = True
        for token in by_line.get(lineno, []):
            if is_binary_exact(token) or cited_open or ok_open or "cited" in marks or "exact-ok" in marks:
                continue
            errors.append(f"{name}:{lineno}: decimal literal {token} is not exact")
        if "cited-end" in marks:
            cited_open = False
        if "ok-end" in marks:
            ok_open = False
    return errors


def check_scope():
    """Check every file of the scope list; a missing file stops the check."""
    errors = []
    for entry in SCOPE.read_text(encoding="utf-8").splitlines():
        entry = entry.strip()
        if not entry:
            continue
        path = ROOT / entry
        if not path.is_file():
            raise CheckError(f"{entry}: listed in tools/exact_scope.txt but does not exist")
        errors += check_text(path.read_text(encoding="utf-8"), entry)
    return errors


def self_test():
    """Run cases for each form that passes, each form that fails and each token form."""
    def fn(body):
        return "pub fn f() -> f64 {\n" + body + "\n}\n"

    passing = [
        "let a = 1.0 / 3.0;",
        "let a = 0.5 + 1.5 + 0.125 + 2.0;",
        "let a = 1e3 + 1e0 + 1e30;",
        "let a = 3f64; let b = 1_000.0;",
        "let a = 0.1; // cited: Smith 2020, eq 3",
        "// cited-begin: Smith 2020, table 1\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
        "let a = 1e-30; // exact-ok: algorithm guard",
        "// exact-ok-begin: formula 1/7 to 17 digits\nlet a = 0.14285714285714285;\n// exact-ok-end",
        "let a = 1.; let q = 2.0e0;",
        "let a = 7; let b = 0xFF; let c = 0o17; let d = 0b101; let e = 1_000u32;",
        "let a = pair.0; let b = pair.0.1; let r = 1..2; let m = 1.max(2); let u = 3usize;",
        'let s = "0.3333333333333333"; let c = \'0\'; let t = r#"0.1"#; // 0.3333333333333333',
        "/* 0.3333333333333333 */ let a = 2;",
        "fn g<'a>(x: &'a f64) -> f64 { *x }",
    ]
    failing = [
        "let a = 0.3333333333333333;",
        "let a = 0.1;",
        "let a = 1e-7;",
        "let a = 2.5e-3;",
        "let a = 0.1f32;",
        "let a = 0.1_f64;",
        "let a = 0.1; // cited:",
        "let a = 0.5; // exact-ok:   ",
        "let a = 0.1; // cited-begin:",
        "// cited-begin: x\nlet a = 0.5;\n// cited-end\nlet b = 0.1;",
        "// exact-ok-begin: x\nlet a = 0.5;\n// exact-ok-end\nlet b = 0.1;",
        "let a = 0.1; // note: cited elsewhere",
    ]
    bad = []
    for body in passing:
        if check_text(fn(body), "case"):
            bad.append(f"should pass: {body!r}")
    for body in failing:
        if not check_text(fn(body), "case"):
            bad.append(f"should fail: {body!r}")
    tail = "pub fn f() {}\n#[cfg(test)]\nmod t { fn x() { let a = 0.1; } }\n"
    if check_text(tail, "case"):
        bad.append("test module must not be read")
    got = check_text(fn("let a = 0.3333333333333333;"), "src/x.rs")
    if got != ["src/x.rs:2: decimal literal 0.3333333333333333 is not exact"]:
        bad.append(f"message form: {got!r}")
    return bad


def main(argv):
    """Entry point."""
    if "--self-test" in argv:
        bad = self_test()
        for message in bad:
            print(f"check_exact_numbers: self-test: {message}")
        if bad:
            return 1
        print("check_exact_numbers: self-test ok")
        return 0
    try:
        errors = check_scope()
    except CheckError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    for message in errors:
        print(f"check_exact_numbers: {message}")
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
