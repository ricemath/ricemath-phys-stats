#!/usr/bin/env python3
"""Check the user pages: docs/pages/functions.md and each page with the user-page line.

Standard library only. Run `python3 -I tools/check_pages.py` or add `--self-test`.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-phys-stats/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"


def _lang(label, url):
    return "[" + label + "](" + url + ")"


LANGUAGES = "**Languages:** " + " | ".join([
    _lang("Rust", BASE + "README.md"), _lang("Go", BASE + "go/README.md"),
    _lang("Python", BASE + "python/README.md"),
    _lang("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    _lang("C", BASE + "docs/c-api.md"), _lang("R (under construction)", UC + "r"),
    _lang("Perl", BASE + "docs/perl.md"), _lang("Java (under construction)", UC + "java"),
    _lang("Ada (under construction)", UC + "ada"),
    _lang("Kotlin (under construction)", UC + "kotlin"),
    _lang("Fortran (under construction)", UC + "fortran"),
    _lang("MATLAB and Octave", BASE + "docs/matlab.md"),
    _lang("C# and .NET (under construction)", UC + "csharp"),
    _lang("Excel", BASE + "docs/excel.md"), _lang("PHP (under construction)", UC + "php"),
    _lang("Swift (under construction)", UC + "swift"),
    _lang("Visual Basic (under construction)", UC + "vb"),
])
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
SPECIAL = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").lower()


def crate_functions(root):
    text = (root / "src" / "lib.rs").read_text()
    names = []
    for m in re.finditer(r"pub use \w+::\{([^}]*)\};", text):
        names += [n.strip() for n in m.group(1).split(",") if n.strip().islower()]
    return names


def sections(text):
    """Map the normalised header name to the text below it, up to the next header."""
    out, name, buf = {}, None, []
    for line in text.splitlines():
        h = re.match(r"#{1,6}\s+(.*)", line)
        if h:
            if name is not None:
                out[name] = "\n".join(buf)
            name = re.sub(r"[`()\s]", "", h.group(1))
            buf = []
        else:
            buf.append(line)
    if name is not None:
        out[name] = "\n".join(buf)
    return out


def plain(body):
    m = re.search(r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\Z)", body, re.S)
    return " ".join(m.group(1).split()) if m else None


def lookup(secs, fn):
    for k, v in secs.items():
        if k.lower().replace("_", "") in (norm(fn), "new" + norm(fn)):
            return v
    return None


def check_functions(text, funcs, page="docs/pages/functions.md"):
    errs = []
    secs = sections(text)
    for fn in funcs:
        body = secs.get(fn)
        if body is None:
            errs.append(page + ": no ### header for " + fn)
        elif not plain(body):
            errs.append(page + ": no In plain words paragraph for " + fn)
    return errs


def check_page(page, text, funcs, ref):
    errs = []
    special = page.endswith(SPECIAL)
    if LANGUAGES not in text:
        errs.append(page + ": the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(page + ": the footer text is missing or changed")
    if not special and "## Release notes" not in text:
        errs.append(page + ": no ## Release notes section")
    main = text.split("\n## Technical notes")[0]
    for word in BANNED:
        if word in main:
            errs.append(page + ": banned text: " + word)
    if special:
        return errs
    secs = sections(text)
    skipped = set()
    for m in re.finditer(r"^Not in this language:\s*(.*)$", text, re.M):
        skipped |= {norm(n.strip("` .")) for n in m.group(1).split(",")}
    for fn in funcs:
        body = lookup(secs, fn)
        if body is None:
            if norm(fn) not in skipped:
                errs.append(page + ": function not documented: " + fn)
        elif plain(body) != ref.get(fn):
            errs.append(page + ": plain words differ from functions.md for " + fn)
    return errs


def run(root):
    funcs = crate_functions(root)
    fpath = root / "docs/pages/functions.md"
    ftext = fpath.read_text()
    errs = check_functions(ftext, funcs)
    ref = {fn: plain(sections(ftext).get(fn, "")) for fn in funcs}
    files = [root / p for p in PAGES]
    files += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for f in files:
        if not f.is_file():
            continue
        text = f.read_text()
        rel = str(f.relative_to(root))
        if f.name in SPECIAL:
            errs += check_page(rel, text, funcs, ref)
        elif MARK in text:
            errs += check_page(rel, text, funcs, ref)
    return errs


def self_test():
    funcs = ["rafter_length", "slope"]
    good = ("# T\n" + LANGUAGES + "\n\n## Group\n### rafter_length\n**In plain words:** Says how long.\n\n"
            "### slope\n**In plain words:** Says how steep.\n\n## Release notes\nNone.\n\n"
            + FOOTER + MARK + "\n")
    page = good.replace("rafter_length", "RafterLength").replace("slope", "NewSlope")
    ref = {"rafter_length": "Says how long.", "slope": "Says how steep."}
    assert check_functions(good, funcs) == []
    assert check_page("p.md", page, funcs, ref) == []
    cases = {
        "missing section": (page.replace("### NewSlope", "### other"), "not documented"),
        "changed words": (page.replace("how long", "how far"), "plain words differ"),
        "missing footer": (page.replace("justanyone.com", "example.com"), "footer"),
        "banned text": (page.replace("None.", "See PLAN.md."), "banned"),
        "no languages": (page.replace("**Languages:**", "**Tongues:**"), "Languages"),
        "no release notes": (page.replace("## Release notes", "## Other"), "Release notes"),
    }
    for label, (text, want) in cases.items():
        errs = check_page("p.md", text, funcs, ref)
        assert any(want in e and "p.md" in e for e in errs), label
    skip = page.replace("### NewSlope", "### other") + "\nNot in this language: slope\n"
    assert check_page("p.md", skip, funcs, ref) == []
    tech = page.replace(MARK, "## Technical notes\nSee PLAN.md.\n" + MARK)
    assert check_page("p.md", tech, funcs, ref) == []
    assert check_functions(good.replace("### slope", "### x"), funcs)
    assert check_functions(good.replace("**In plain words:** Says how steep.", "Text."), funcs)
    print("check_pages self-test ok")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return 0
    errs = run(ROOT)
    for e in errs:
        print("check_pages: " + e)
    if not errs:
        print("check_pages: ok")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
