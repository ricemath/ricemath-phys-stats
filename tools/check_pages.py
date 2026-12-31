"""Check the user pages: docs/pages/functions.md and each page with the user-page line.

Standard library only. Run `python3 -I tools/check_pages.py` or add `--self-test`.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-phys-stats/blob/main/"


def _lang(label: str, url: str) -> str:
    """Return one Markdown link."""
    return "[" + label + "](" + url + ")"


LANGUAGES = "**Languages:** " + " | ".join(
    [
        _lang("Rust", BASE + "README.md"),
        _lang("Go", BASE + "go/README.md"),
        _lang("Python", BASE + "python/README.md"),
        _lang("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
        _lang("C", BASE + "docs/c-api.md"),
        _lang("R", BASE + "r/README.md"),
        _lang("Perl", BASE + "docs/perl.md"),
        _lang("Java", BASE + "java/README.md"),
        _lang("Ada", BASE + "docs/ada.md"),
        _lang("Kotlin", BASE + "kotlin/README.md"),
        _lang("Fortran", BASE + "fortran/README.md"),
        _lang("COBOL", BASE + "cobol/README.md"),
        _lang("MATLAB and Octave", BASE + "docs/matlab.md"),
        _lang("C# and .NET", BASE + "csharp/README.md"),
        _lang("Excel", BASE + "docs/excel.md"),
        _lang("PHP", BASE + "php/README.md"),
        _lang("Swift", BASE + "swift/README.md"),
        _lang("Visual Basic", BASE + "vb/README.md"),
    ]
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n"
)
MARK = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "java/README.md",
    "csharp/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "r/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
]
PREP = "<!-- package: in preparation -->"
SPECIAL = ("functions.md", "under-construction.md")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:nuget|maven\s+central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def crate_functions(root: Path) -> list[str]:
    """Return the function names that src/lib.rs re-exports."""
    text = (root / "src" / "lib.rs").read_text()
    names = []
    for m in re.finditer(r"pub use \w+::\{([^}]*)\};", text):
        names += [n.strip() for n in m.group(1).split(",") if n.strip().islower()]
    names += re.findall(r"pub use batch::(\w+);", text)
    # Generated forms follow their plain functions in documentation and language bindings.
    generated = {
        n
        for path in (root / "src/generated").glob("*.rs")
        for n in re.findall(r"^pub fn (\w+)\(", path.read_text(), re.MULTILINE)
    }
    names = [n for n in names if n not in generated]
    return [name for name in names if name.islower()]


HEADER = "capi/include/ricemath_physstats.h"


def header_functions(root: Path) -> set[str]:
    """Return the function names that the C header declares (rm_physstats_<name>)."""
    text = (root / HEADER).read_text()
    names = re.findall(r"\brm_physstats_(\w+)\s*\(", text)
    return {n.removesuffix("_f32") for n in names}


def check_missing_claims(root: Path, pages: list[str], names: set[str]) -> list[str]:
    """Fault when a page says the C library lacks a function that the C header declares."""
    errs = []
    for rel in pages:
        f = root / rel
        if not f.is_file():
            continue
        for num, line in enumerate(f.read_text().splitlines(), 1):
            pat = r"\bC library\b[^.]*\b(does not|do not|doesn't|don't|not yet)\b"
            if not re.search(pat, line):
                continue
            for name in re.findall(r"`(\w+)`", line):
                if name in names:
                    msg = f"{rel}:{num}: says {name} is missing, but {HEADER} declares it"
                    errs.append(msg)
    return errs


def sections(text: str) -> dict[str, str]:
    """Map each header name to the text below it, up to the next header."""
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


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section."""
    m = re.search(r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    return " ".join(m.group(1).split()) if m else None


def lookup(secs: dict[str, str], fn: str) -> str | None:
    """Find the section of a function; allow a New prefix."""
    for k, v in secs.items():
        if k.lower().replace("_", "") in (norm(fn), "new" + norm(fn)):
            return v
    return None


def check_functions(
    text: str, funcs: list[str], page: str = "docs/pages/functions.md"
) -> list[str]:
    """Check that each function has a section with plain words."""
    errs = []
    secs = sections(text)
    for fn in funcs:
        body = secs.get(fn)
        if body is None:
            errs.append(page + ": no ### header for " + fn)
        elif not plain(body):
            errs.append(page + ": no In plain words paragraph for " + fn)
    return errs


def check_shell(page: str, text: str) -> list[str]:
    """Check the Languages line, the footer, the release notes and the banned text."""
    errs = []
    if LANGUAGES not in text:
        errs.append(page + ": the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(page + ": the footer text is missing or changed")
    if not page.endswith(SPECIAL) and "## Release notes" not in text:
        errs.append(page + ": no ## Release notes section")
    main = text.split("\n## Technical notes", 1)[0]
    errs += [page + ": banned text: " + w for w in BANNED if w in main]
    for number, line in enumerate(text.splitlines(), 1):
        if REGISTRY_ABSENCE.search(line):
            errs.append(f"{page}:{number}: registry absence claim")
    return errs


def check_page(page: str, text: str, funcs: list[str], ref: dict[str, str | None]) -> list[str]:
    """Check one user page against functions.md."""
    errs = check_shell(page, text)
    if page.endswith(SPECIAL) or PREP in text:
        return errs
    secs = sections(text)
    skipped: set[str] = set()
    for m in re.finditer(r"^Not in this language:\s*(.*)$", text, re.MULTILINE):
        skipped |= {norm(n.strip("` .")) for n in m.group(1).split(",")}
    for fn in funcs:
        body = lookup(secs, fn)
        if body is None and norm(fn) not in skipped:
            errs.append(page + ": function not documented: " + fn)
        elif body is not None and plain(body) != ref.get(fn):
            errs.append(page + ": plain words differ from functions.md for " + fn)
    return errs


def run(root: Path) -> list[str]:
    """Check all pages under root and return the faults."""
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
        if f.name in SPECIAL or MARK in text:
            errs += check_page(rel, text, funcs, ref)
        else:
            for number, line in enumerate(text.splitlines(), 1):
                if REGISTRY_ABSENCE.search(line):
                    errs.append(f"{rel}:{number}: registry absence claim")
    errs += check_uncertainty_guide(root, ftext)
    all_pages = [str(f.relative_to(root)) for f in files if f.is_file()]
    errs += check_missing_claims(root, all_pages, header_functions(root))
    return errs


GUIDE = "docs/guide/numbers-with-an-uncertainty.md"


def check_uncertainty_guide(root: Path, ftext: str) -> list[str]:
    """Check the uncertainty guide: it exists, has its sections and is linked."""
    page = root / GUIDE
    if not page.is_file():
        return [GUIDE + ": the page is missing"]
    text = page.read_text()
    errs = [GUIDE + ": banned text: " + w for w in BANNED if w in text]
    heads = [ln for ln in text.splitlines() if ln.startswith("## ")]
    if heads[1:2] != ["## Without uncertainty nothing changes"]:
        errs.append(GUIDE + ": the second section is not 'Without uncertainty nothing changes'")
    if "numbers-with-an-uncertainty.md" not in (root / "docs/guide/index.md").read_text():
        errs.append("docs/guide/index.md: no link to the uncertainty guide")
    if "numbers-with-an-uncertainty.md" not in ftext:
        errs.append("docs/pages/functions.md: no link to the uncertainty guide")
    for name in (*PAGES, "docs/perl.md", "docs/matlab.md", "docs/excel.md", "docs/ada.md"):
        file = root / name
        if name == "csharp/README.md":
            continue  # C# has no uncertain calls in scope
        if not file.is_file():
            continue
        body = file.read_text()
        if PREP not in body and "numbers-with-an-uncertainty" not in body:
            errs.append(name + ": no link to the uncertainty guide")
    return errs


def self_test() -> None:
    """Check that each kind of fault is found."""
    funcs = ["rafter_length", "slope"]
    good = (
        "# T\n" + LANGUAGES + "\n\n## Group\n### rafter_length\n"
        "**In plain words:** Says how long.\n\n"
        "### slope\n**In plain words:** Says how steep.\n\n## Release notes\nNone.\n\n"
        + FOOTER
        + MARK
        + "\n"
    )
    page = good.replace("rafter_length", "RafterLength").replace("slope", "NewSlope")
    ref: dict[str, str | None] = {"rafter_length": "Says how long.", "slope": "Says how steep."}
    assert not check_functions(good, funcs)
    assert not check_page("p.md", page, funcs, ref)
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
    registry_page = page.replace("Says how long.", "The package is not on NuGet yet.")
    registry_errs = check_page("registry.md", registry_page, funcs, ref)
    assert any("registry.md:" in e and "registry absence claim" in e for e in registry_errs)
    skip = page.replace("### NewSlope", "### other") + "\nNot in this language: slope\n"
    assert not check_page("p.md", skip, funcs, ref)
    notes = "\n\n## Release notes\nNo release yet.\n\n"
    prep = "# T\n" + LANGUAGES + "\n" + PREP + notes + FOOTER
    assert not check_page("p.md", prep + MARK + "\n", funcs, ref)
    bare = prep.replace(PREP, "") + MARK + "\n"
    assert check_page("p.md", bare, funcs, ref), "page without marker"
    tech = page.replace(MARK, "## Technical notes\nSee PLAN.md.\n" + MARK)
    assert not check_page("p.md", tech, funcs, ref)
    hdr = {"beta_cdf", "cash"}
    assert not check_missing_claims(ROOT, [], hdr)
    tmp = Path(__import__("tempfile").mkdtemp())
    (tmp / "p.md").write_text("The C library does not have `beta_cdf` yet.\n")
    assert check_missing_claims(tmp, ["p.md"], hdr), "missing claim not found"
    (tmp / "p.md").write_text("The library has `beta_cdf`. `cash` is not available in Ada.\n")
    assert not check_missing_claims(tmp, ["p.md"], hdr), "false fault"
    assert check_functions(good.replace("### slope", "### x"), funcs)
    assert check_functions(good.replace("**In plain words:** Says how steep.", "Text."), funcs)
    print("check_pages self-test ok")


def main() -> int:
    """Run the check."""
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
