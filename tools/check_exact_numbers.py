"""Exact-number check: no rounded decimal literal in the files of tools/exact_scope.txt.

Standard library only. Run as `python3 -I tools/check_exact_numbers.py [--self-test]`.
"""

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCOPE = ROOT / "tools" / "exact_scope.txt"
MARK = re.compile(
    r"^(cited-begin|cited-end|cited|exact-ok-begin|exact-ok-end|exact-ok)\b\s*(:?)\s*(.*)$",
)
NUMBER = re.compile(
    r"(?P<int>[0-9][0-9_]*)(?P<dot>\.(?![.A-Za-z_])(?P<frac>[0-9][0-9_]*)?)?"
    r"(?P<exp>[eE][+-]?_*[0-9][0-9_]*)?(?P<suffix>[A-Za-z][A-Za-z0-9_]*)?",
)
RAW_OPEN = re.compile(r'b?r(#*)"')
CHAR = re.compile(r"'(\\.[^']*|[^\\'])'")
WORD = re.compile(r"[A-Za-z0-9_]+")
DIGITS = re.compile(r"[0-9]+")


class CheckError(Exception):
    """A rule of the check is broken."""


def blank(chunk: str) -> str:
    """Return the chunk with each character but the line breaks replaced by a space."""
    return "".join("\n" if ch == "\n" else " " for ch in chunk)


def block_end(text: str, start: int) -> int:
    """Return the index after the (nested) block comment that starts at `start`."""
    depth, j = 1, start + 2
    while j < len(text) and depth:
        if text.startswith("/*", j):
            depth, j = depth + 1, j + 2
        elif text.startswith("*/", j):
            depth, j = depth - 1, j + 2
        else:
            j += 1
    return j


def string_end(text: str, start: int) -> int:
    """Return the index after the string literal that starts at `start`."""
    j = start + 1
    while j < len(text) and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    return min(j + 1, len(text))


def raw_end(text: str, start: int) -> int | None:
    """Return the index after a raw string that starts at `start`, or None."""
    if start and (text[start - 1].isalnum() or text[start - 1] == "_"):
        return None
    opened = RAW_OPEN.match(text, start)
    if not opened:
        return None
    end = text.find('"' + opened.group(1), opened.end())
    return len(text) if end < 0 else end + 1 + len(opened.group(1))


def skip_span(text: str, i: int) -> int | None:
    """Return the end of a block comment, string or char literal at `i`, or None."""
    if text.startswith("/*", i):
        return block_end(text, i)
    if text[i] in "rb":
        return raw_end(text, i)
    if text[i] == '"':
        return string_end(text, i)
    if text[i] == "'":
        found = CHAR.match(text, i)
        return found.end() if found else None
    return None


def strip_source(text: str) -> tuple[str, dict[int, list[str]]]:
    """Return (code, comments): code has comments, strings and chars blanked; same line breaks."""
    code: list[str] = []
    comments: dict[int, list[str]] = {}
    i, line = 0, 1
    while i < len(text):
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = len(text) if j < 0 else j
            comments.setdefault(line, []).append(text[i + 2 : j])
            i = j
            continue
        j = skip_span(text, i)
        if j is None:
            code.append(text[i])
            line += text[i] == "\n"
            i += 1
        else:
            code.append(blank(text[i:j]))
            line += text.count("\n", i, j)
            i = j
    return "".join(code), comments


def must_match(pattern: re.Pattern[str], row: str, pos: int) -> re.Match[str]:
    """Match a pattern at pos; the scanner guarantees that it matches."""
    found = pattern.match(row, pos)
    if found is None:
        message = f"no token at column {pos}"
        raise CheckError(message)
    return found


def scan_row(row: str, lineno: int) -> list[tuple[int, str]]:
    """Return (line, text) of each decimal literal in one blanked row."""
    found: list[tuple[int, str]] = []
    pos = 0
    while pos < len(row):
        prev = row[pos - 1] if pos else " "
        if not (row[pos].isalnum() or row[pos] == "_"):
            pos += 1
        elif (
            not row[pos].isdigit()
            or prev.isalnum()
            or prev == "_"
            or row.startswith(("0x", "0o", "0b"), pos)
        ):
            pos = must_match(WORD, row, pos).end()
        elif prev == "." and not row[:pos].endswith(".."):
            pos = must_match(DIGITS, row, pos).end()
        else:
            number = must_match(NUMBER, row, pos)
            suffix = number.group("suffix") or ""
            if number.group("dot") or number.group("exp") or suffix in ("f32", "f64"):
                found.append((lineno, number.group(0)))
            pos = number.end()
    return found


def literals(code: str) -> dict[int, list[str]]:
    """Return the decimal literals of blanked code by line number."""
    by_line: dict[int, list[str]] = {}
    for lineno, row in enumerate(code.split("\n"), 1):
        for line, token in scan_row(row, lineno):
            by_line.setdefault(line, []).append(token)
    return by_line


def is_exact(token: str) -> bool:
    """Say whether the decimal text is exact in binary (a power of ten 1eN, N >= 0, is exact)."""
    text = re.sub(r"f(32|64)$", "", token.replace("_", ""))
    if text.endswith("."):
        text += "0"
    denominator = Fraction(text.replace("E", "e")).denominator
    return denominator & (denominator - 1) == 0


def read_marks(comments: dict[int, list[str]], name: str) -> tuple[dict[int, set[str]], list[str]]:
    """Return the marks by line and the errors of marks with no text."""
    marks: dict[int, set[str]] = {}
    errors: list[str] = []
    for lineno, items in comments.items():
        for comment in items:
            found = MARK.match(comment.strip())
            if not found:
                continue
            kind, colon, rest = found.groups()
            if kind.endswith("-end") or (colon and rest.strip()):
                marks.setdefault(lineno, set()).add(kind)
            else:
                errors.append(f"{name}:{lineno}: mark `{kind}` has no text after the colon")
    return marks, errors


def code_part(text: str) -> str:
    """Return the text up to the line that is `#[cfg(test)]`."""
    kept = []
    for row in text.split("\n"):
        if row.strip() == "#[cfg(test)]":
            break
        kept.append(row)
    return "\n".join(kept)


def check_text(text: str, name: str) -> list[str]:
    """Return the error messages for one file text (empty when it passes)."""
    code, comments = strip_source(code_part(text))
    marks, errors = read_marks(comments, name)
    by_line = literals(code)
    open_marks: set[str] = set()
    for lineno in range(1, code.count("\n") + 2):
        here = marks.get(lineno, set())
        open_marks |= {kind[:-6] for kind in here if kind.endswith("-begin")}
        covered = bool(open_marks | here)
        errors.extend(
            f"{name}:{lineno}: decimal literal {token} is not exact"
            for token in by_line.get(lineno, [])
            if not (covered or is_exact(token))
        )
        open_marks -= {kind[:-4] for kind in here if kind.endswith("-end")}
    return errors


def check_scope() -> list[str]:
    """Check every file of the scope list; a missing file stops the check."""
    errors: list[str] = []
    for entry in SCOPE.read_text(encoding="utf-8").splitlines():
        name = entry.strip()
        if not name:
            continue
        path = ROOT / name
        if not path.is_file():
            message = f"{name}: listed in tools/exact_scope.txt but does not exist"
            raise CheckError(message)
        errors += check_text(path.read_text(encoding="utf-8"), name)
    return errors


PASSING = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5 + 1.5 + 0.125 + 2.0;",
    "let a = 1e3 + 1e0 + 1e30;",
    "let a = 3f64; let b = 1_000.0;",
    "let a = 0.1; // cited: Smith 2020, eq 3",
    "// cited-begin: Smith 2020, table 1\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
    "let a = 1e-30; // exact-ok: algorithm guard",
    "// exact-ok-begin: formula 1/7\nlet a = 0.14285714285714285;\n// exact-ok-end",
    "let a = 1.; let q = 2.0e0;",
    "let a = 7; let b = 0xFF; let c = 0o17; let d = 0b101; let e = 1_000u32;",
    "let a = pair.0; let b = pair.0.1; let r = 1..2; let m = 1.max(2); let u = 3usize;",
    'let s = "0.3333333333333333"; let c = \'0\'; let t = r#"0.1"#; // 0.3333333333333333',
    "/* 0.3333333333333333 */ let a = 2;",
    "fn g<'a>(x: &'a f64) -> f64 { *x }",
]
FAILING = [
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


def wrap(body: str) -> str:
    """Put a body in a function."""
    return "pub fn f() -> f64 {\n" + body + "\n}\n"


def self_test() -> list[str]:
    """Run cases for each form that passes, each form that fails and each token form."""
    bad = [f"should pass: {b!r}" for b in PASSING if check_text(wrap(b), "case")]
    bad += [f"should fail: {b!r}" for b in FAILING if not check_text(wrap(b), "case")]
    tail = "pub fn f() {}\n#[cfg(test)]\nmod t { fn x() { let a = 0.1; } }\n"
    if check_text(tail, "case"):
        bad.append("test module must not be read")
    got = check_text(wrap("let a = 0.3333333333333333;"), "src/x.rs")
    if got != ["src/x.rs:2: decimal literal 0.3333333333333333 is not exact"]:
        bad.append(f"message form: {got!r}")
    return bad


def main(argv: list[str]) -> int:
    """Run the self-test or the check; return the exit code."""
    if "--self-test" in argv:
        bad = self_test()
        for message in bad:
            print(f"check_exact_numbers: self-test: {message}")
        if not bad:
            print("check_exact_numbers: self-test ok")
        return 1 if bad else 0
    try:
        errors = check_scope()
    except CheckError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    for message in errors:
        print(f"check_exact_numbers: {message}")
    if not errors:
        print("check_exact_numbers: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
