"""Require Usage, Examples, See also, and (for Result returns) Errors on public functions.

Run from anywhere with python3 -I tools/lint/check_fn_docs.py. Only unrestricted
public functions are checked, including associated functions and qualified fn items.
The checker reads src/**/*.rs and reports the declaration line and missing sections.
Comments and string literals are masked before matching declarations; doc headings
inside fenced examples do not count. This checks source spelling, not macro expansions.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FUNCTION = re.compile(
    r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)\b"
)
LITERAL = re.compile(r'r(\#*)"|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', re.DOTALL)
ATTRIBUTE = re.compile(r"#\s*\[(?:[^\[\]]|\[[^\[\]]*\])*\]\s*$", re.DOTALL)


def blank(text: str) -> str:
    """Mask text without changing offsets or line numbers."""
    return re.sub(r"[^\n]", " ", text)


def mask_source(text: str) -> str:
    """Hide comments and literals, preserving nested block comments and raw strings."""
    parts = []
    pos = 0
    while pos < len(text):
        if text.startswith("//", pos):
            end = text.find("\n", pos)
            end = len(text) if end < 0 else end
        elif text.startswith("/*", pos):
            end = block_end(text, pos)
        elif match := LITERAL.match(text, pos):
            end = match.end()
            if match.group(1) is not None:
                close = text.find('"' + match.group(1), end)
                end = len(text) if close < 0 else close + 1 + len(match.group(1))
        else:
            parts.append(text[pos])
            pos += 1
            continue
        parts.append(blank(text[pos:end]))
        pos = end
    return "".join(parts)


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    pos = start + 2
    while pos < len(text) and depth:
        if text.startswith("/*", pos):
            depth += 1
            pos += 2
        elif text.startswith("*/", pos):
            depth -= 1
            pos += 2
        else:
            pos += 1
    return pos


def doc_sections(prefix: str) -> set[str]:
    """Read the preceding outer line-doc block, skipping item attributes."""
    prefix = prefix.rstrip()
    while match := ATTRIBUTE.search(prefix):
        prefix = prefix[: match.start()].rstrip()
    docs = []
    for line in reversed(prefix.splitlines()):
        stripped = line.lstrip()
        if not stripped.startswith("///") or stripped.startswith("////"):
            break
        docs.append(stripped[3:].strip())
    sections = set()
    fence = ""
    for line in reversed(docs):
        if fence:
            if re.fullmatch(re.escape(fence[0]) + "{" + str(len(fence)) + r",}\s*", line):
                fence = ""
        elif match := re.match(r"(`{3,}|~{3,})", line):
            fence = match.group()
        elif line.startswith("# "):
            sections.add(line[2:].rstrip("# "))
    return sections


def signature_end(masked: str, start: int) -> int:
    """Find the declaration terminator, allowing semicolons inside array types."""
    depth = 0
    for pos in range(start, len(masked)):
        char = masked[pos]
        if char in "([":
            depth += 1
        elif char in ")]":
            depth -= 1
        elif depth == 0 and char in ";{":
            return pos
    return len(masked)


def check_source(text: str) -> list[str]:
    """Return declaration lines, names, and missing sections for one Rust source."""
    masked = mask_source(text)
    faults = []
    for match in FUNCTION.finditer(masked):
        signature = masked[match.end() : signature_end(masked, match.end())]
        required = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*(?:\w+\s*::\s*)*Result\s*<", signature):
            required.append("Errors")
        sections = doc_sections(text[: match.start()])
        missing = [f"# {section}" for section in required if section not in sections]
        if missing:
            line = text.count("\n", 0, match.start()) + 1
            faults.append(f"{line}: {match.group(1)}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check every Rust file under src and return a failing status on missing docs."""
    faults = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation of their plain functions.
        if path.parent == ROOT / "src/generated":
            continue
        rel = path.relative_to(ROOT).as_posix()
        faults.extend(f"{rel}:{fault}" for fault in check_source(path.read_text(encoding="utf-8")))
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print("public function rustdoc sections: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
