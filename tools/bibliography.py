"""Check and write the bibliography of the public functions.

`python3 -I tools/bibliography.py --check` finds each gap in the register and each written file
that is out of date. `--write` makes the written files: docs/bibliography/works.bib,
docs/pages/bibliography.md, the `# References` part of each rustdoc, a Sources line in
docs/pages/functions.md and one README line. The form of the register is in
docs/bibliography/README.md. Standard library only.
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BIB_TYPES = {"paper": "article", "book": "book", "report": "techreport"}
SELF_CONTAINED = {"definition", "derived"}
BASE = "https://github.com/ricemath/ricemath-phys-stats/blob/main/"
FN_LINE = re.compile(r"^(\s*)pub\s+(?:const\s+)?fn\s+(\w+)")
MOD_LINE = re.compile(r"^(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*\{")
IMPL_LINE = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:]+(?:<[^>]*>)?\s+for\s+)?(\w+)")
TRAIT_IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+[\w:]+(?:<[^>]*>)?\s+for\s+")


def slug(heading: str) -> str:
    """Give the anchor of a heading in the form of the code host."""
    text = re.sub(r"[^\w\s-]", "", heading.strip().strip("`").lower())
    return re.sub(r"\s", "-", text)


def public_functions(text: str) -> list[tuple[int, str]]:
    """List the line index and the full name of each public function of one Rust file."""
    found = []
    ctx: str | None = None
    skip = False
    for number, line in enumerate(text.splitlines()):
        if line.startswith("#[cfg(test)]"):
            break
        if line.startswith("}"):
            ctx, skip = None, False
        elif TRAIT_IMPL.match(line):
            skip = not line.rstrip().endswith("{}")
        elif (match := MOD_LINE.match(line)) or (match := IMPL_LINE.match(line)):
            ctx = match.group(1)
        elif (match := FN_LINE.match(line)) and not skip:
            name = match.group(2)
            found.append((number, f"{ctx}::{name}" if ctx and match.group(1) else name))
    return found


def read_toml(path: Path) -> dict:
    """Read one TOML file, or an empty table when it is missing."""
    if not path.is_file():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def read_list(path: Path) -> list[str]:
    """Read the lines of a list file without comments and blank lines."""
    if not path.is_file():
        return []
    lines = path.read_text(encoding="utf-8").splitlines()
    return [x for x in lines if x.strip() and not x.startswith("#")]


class Register:
    """The register of one checkout."""

    def __init__(self, root: Path) -> None:
        """Read the register files and scan the public functions of the modules in scope."""
        bib = root / "docs" / "bibliography"
        self.root = root
        self.works: dict = read_toml(bib / "works.toml")
        self.funcs: dict = read_toml(bib / "functions.toml")
        self.first = set(read_list(bib / "first-gaps.txt"))
        self.modules = read_list(bib / "modules.txt")
        self.gaps = {}
        for line in read_list(root / "docs" / "missing-citations.txt"):
            name, _, reason = line.partition("\t")
            self.gaps[name] = reason
        self.files = self.source_files()
        self.public = {}
        for path in self.files:
            for number, name in public_functions(path.read_text(encoding="utf-8")):
                self.public[name] = (path, number)

    def source_files(self) -> list[Path]:
        """List the Rust files of the modules in scope."""
        src = self.root / "src"
        files = []
        for module in self.modules:
            files += [src / f"{module}.rs", src / f"{module}_u.rs"]
            if (src / module).is_dir():
                files += sorted((src / module).glob("*.rs"))
        return [f for f in files if f.is_file()]

    def entry(self, name: str) -> tuple[str, dict] | None:
        """Find the entry of a function: its own, or the `Type::*` entry."""
        if name in self.funcs:
            return name, self.funcs[name]
        if "::" in name:
            star = name.split("::", 1)[0] + "::*"
            if star in self.funcs:
                return star, self.funcs[star]
        return None

    def section(self, method: str) -> str | None:
        """Give the text of the method section, or None when the heading is missing."""
        path, _, anchor = method.partition("#")
        file = self.root / path
        if not file.is_file():
            return None
        parts = re.split(r"^(?=## )", file.read_text(encoding="utf-8"), flags=re.MULTILINE)
        for part in parts:
            if part.startswith("## ") and slug(part.splitlines()[0][3:]) == anchor:
                return part
        return None

    def complete(self, name: str, seen: tuple[str, ...] = ()) -> bool:
        """Say whether a function is complete by the rule of the register."""
        found = self.entry(name)
        if found is None or name in seen:
            return False
        entry = found[1]
        kind = entry.get("kind")
        if kind == "same-as":
            return self.complete(entry.get("of", ""), (*seen, name))
        if kind in SELF_CONTAINED:
            text = self.section(entry.get("method", ""))
            return (
                text is not None
                and re.search(r"^(Definition|Derivation):", text, re.MULTILINE) is not None
            )
        return any(
            r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
            for r in entry.get("refs", [])
        )

    def work_read(self, key: str) -> str:
        """Give the best read state of a work over all the refs."""
        states = {
            r.get("read")
            for e in self.funcs.values()
            for r in e.get("refs", [])
            if r.get("work") == key
        }
        return next((s for s in ("direct", "via") if s in states), "none")


def check_entries(reg: Register) -> list[str]:
    """Check each entry of functions.toml."""
    errors = []
    for key, entry in reg.funcs.items():
        if key not in reg.public and not (
            key.endswith("::*") and any(p.startswith(key[:-1]) for p in reg.public)
        ):
            errors.append(f"{key}: no such public function in src/; remove the entry")
        kind = entry.get("kind")
        if kind not in KINDS:
            errors.append(f"{key}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if entry.get("refs"):
                errors.append(f"{key}: a same-as entry has no refs; remove them")
            if reg.entry(entry.get("of", "")) is None:
                errors.append(f"{key}: of = the plain function, which must have an entry")
        elif reg.section(entry.get("method", "")) is None:
            errors.append(
                f"{key}: method heading is missing; "
                f"write the section {entry.get('method', '(none)')}"
            )
        for ref in entry.get("refs", []):
            errors += check_ref(reg, key, ref)
    return errors


def check_ref(reg: Register, key: str, ref: dict) -> list[str]:
    """Check one ref of one entry."""
    errors = []
    if ref.get("work") not in reg.works:
        errors.append(f"{key}: ref names no work ({ref.get('work')}); add it to works.toml")
    read = ref.get("read")
    if read not in READS:
        errors.append(f"{key}: read must be direct, via or none")
    if ref.get("role") not in ROLES:
        errors.append(f"{key}: role must be one of {sorted(ROLES)}")
    if read == "via" and ref.get("via") not in reg.works:
        errors.append(f"{key}: via is missing; give the key of the work that was read")
    if read in ("direct", "via") and ref.get("locator") in (None, "", "missing"):
        errors.append(f"{key}: a {read} ref needs a locator; write the page, section or equation")
    return errors


def check_gaps(reg: Register) -> list[str]:
    """Check the public functions against the entries and the gap list."""
    errors = []
    for name in sorted(reg.public):
        if reg.entry(name) is None and name not in reg.gaps:
            errors.append(f"{name}: no entry; add an entry to functions.toml and a method section")
        elif reg.entry(name) is not None and not reg.complete(name) and name not in reg.gaps:
            errors.append(
                f"{name}: not complete; write its derivation or source, "
                "or add it to docs/missing-citations.txt"
            )
    for name, reason in reg.gaps.items():
        if name not in reg.public:
            errors.append(
                f"{name}: in docs/missing-citations.txt but no such public function in src/"
            )
        elif reg.complete(name):
            errors.append(f"{name}: complete; remove it from docs/missing-citations.txt")
        if name not in reg.first:
            errors.append(
                f"{name}: not in first-gaps.txt; "
                "the gap list may only hold the names of first-gaps.txt"
            )
        if not reason.strip():
            errors.append(f"{name}: the gap line needs a reason after a tab")
    return errors


def check_specs(reg: Register) -> list[str]:
    """Check that a spec citation with a work key does not say more than the register."""
    errors = []
    order = {"none": 0, "via": 1, "direct": 2}
    for spec in sorted((reg.root / "spec").glob("*.yaml")):
        work = None
        for line in spec.read_text(encoding="utf-8").splitlines():
            if line.startswith("  - source:"):
                work = None
            if match := re.match(r"\s+work:\s*(\S+)", line):
                work = match.group(1)
                if work not in reg.works:
                    errors.append(f"{spec.name}: work {work} is not in works.toml")
            match = re.match(r"\s+read:\s*(\S+)", line)
            if (
                match
                and work in reg.works
                and order.get(match.group(1), 0) > order[reg.work_read(str(work))]
            ):
                errors.append(
                    f"{spec.name}: read {match.group(1)} for {work} is more than the register says"
                )
    return errors


def person(author: str) -> str:
    """Give the family name of an author written as `Family, G.`."""
    return author.split(",", maxsplit=1)[0]


def short(reg: Register, key: str) -> str:
    """Give `Cowan et al. (2011)` for a work."""
    work = reg.works.get(key)
    if work is None:
        return key
    names = work.get("authors", [])
    who = person(names[0]) + (
        " et al." if len(names) > 2 else f" and {person(names[1])}" if len(names) == 2 else ""
    )
    return f"{who} ({work.get('year')})"


READ_WORDS = {"direct": "read directly", "via": "read through another work", "none": "not read"}


def ref_text(reg: Register, ref: dict, *, place: bool = True) -> str:
    """Write one ref in plain words; place=False leaves the locator out (the register keeps it)."""
    loc = ref.get("locator")
    where = "no locator yet" if loc in (None, "", "missing") else loc
    if not place and loc not in (None, "", "missing"):
        where = "the place is in the register"
    work = str(ref.get("work"))
    read = str(ref.get("read"))
    return f"{short(reg, work)}: {where}; {READ_WORDS.get(read, 'unknown')}"


def reference_lines(reg: Register, name: str) -> list[str]:
    """Write the text lines of the References section of one function."""
    entry = (reg.entry(name) or (name, {}))[1]
    if entry.get("kind") == "same-as":
        return [f"Same method as `{entry.get('of')}`; see its entry."]
    lines = [f"Method: `{entry.get('method')}`."]
    lines += [f"Source: {ref_text(reg, r, place=False)}." for r in entry.get("refs", [])]
    if not entry.get("refs"):
        lines.append("The definition or the derivation is in the method section.")
    if not reg.complete(name):
        lines.append("Status: a gap; its source or derivation is not complete.")
    return lines


def rewrite_rust(reg: Register, path: Path) -> str:
    """Give the text of one Rust file with the References sections of the register."""
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    for number, name in reversed(public_functions(text)):
        if reg.entry(name) is None:
            continue
        found = FN_LINE.match(lines[number])
        assert found is not None
        indent = found.group(1)
        end = number - 1
        while end >= 0 and lines[end].lstrip().startswith("#["):
            end -= 1
        start = end
        while start >= 0 and lines[start].lstrip().startswith("///"):
            start -= 1
        doc = lines[start + 1 : end + 1]
        if f"{indent}/// # References" in doc:
            at = doc.index(f"{indent}/// # References")
            nxt = next(
                (i for i in range(at + 1, len(doc)) if doc[i].lstrip().startswith("/// # ")),
                len(doc),
            )
            doc = doc[:at] + doc[nxt:]
        while doc and doc[-1].strip() == "///":
            doc.pop()
        block = [f"{indent}///", f"{indent}/// # References", f"{indent}///"]
        block += [f"{indent}/// {x}" for x in reference_lines(reg, name)]
        lines[start + 1 : end + 1] = doc + block
    return "\n".join(lines) + ("\n" if text.endswith("\n") else "")


def render_bib(reg: Register) -> str:
    """Write works.bib."""
    out = ["% Written by tools/bibliography.py --write from docs/bibliography/works.toml.", ""]
    for key, work in sorted(reg.works.items()):
        out.append(f"@{BIB_TYPES.get(work.get('kind'), 'misc')}{{{key},")
        fields = {
            "author": " and ".join(work.get("authors", [])),
            "title": work.get("title"),
            "year": work.get("year"),
            "journal": work.get("container"),
            "volume": work.get("volume"),
            "number": work.get("issue"),
            "pages": work.get("pages"),
            "publisher": work.get("publisher"),
            "edition": work.get("edition"),
            "doi": work.get("doi"),
            "url": work.get("url"),
            "note": f"checked: {work.get('checked')}",
        }
        out += [f"  {k} = {{{v}}}," for k, v in fields.items() if v not in (None, "")]
        out += ["}", ""]
    return "\n".join(out)


def render_page(reg: Register) -> str:
    """Write docs/pages/bibliography.md."""
    out = [
        "# Bibliography",
        "",
        (
            "Each work below is cited by a public function. "
            "The read state says whether the authors of this library read the work."
        ),
        "",
    ]
    for key, work in sorted(reg.works.items()):
        out += [
            f"## {key}",
            "",
            f"{'; '.join(work.get('authors', []))} ({work.get('year')}). {work.get('title')}.",
        ]
        if work.get("doi"):
            out.append(f"DOI: {work['doi']}.")
        out += [
            f"Publication data checked: {work.get('checked')}.",
            f"Read state: {READ_WORDS.get(reg.work_read(key), 'unknown')}.",
            "",
            "Functions that use it:",
            "",
        ]
        used = [
            (n, r)
            for n, e in sorted(reg.funcs.items())
            for r in e.get("refs", [])
            if r.get("work") == key
        ]
        out += [f"- `{n}` ({r.get('role')}): {ref_text(reg, r)}" for n, r in used] or ["- none"]
        out.append("")
    return "\n".join(out)


def counts(reg: Register) -> tuple[int, int, int]:
    """Count the public functions, the complete ones and the gaps."""
    names = list(reg.public)
    return len(names), sum(reg.complete(n) for n in names), sum(n in reg.gaps for n in names)


def rewrite_functions_page(reg: Register, text: str) -> str:
    """Give functions.md with one Sources line in each function section."""
    parts = re.split(r"^(?=#{2,3} )", text, flags=re.MULTILINE)
    for i, part in enumerate(parts):
        head = part.splitlines()[0] if part else ""
        if not head.startswith("### ") or reg.entry(head[4:].strip()) is None:
            continue
        name = head[4:].strip()
        body = [x for x in part.rstrip("\n").splitlines() if not x.startswith("**Sources:**")]
        while body and not body[-1].strip():
            body.pop()
        found = reg.entry(name)
        assert found is not None
        entry = found[1]
        link = BASE + entry["method"] if entry.get("method") else "docs/bibliography/functions.toml"
        said = [ref_text(reg, r) for r in entry.get("refs", [])] or ["no outside source"]
        status = "complete" if reg.complete(name) else "a gap"
        line = f"**Sources:** {'; '.join(said)}. [How it works]({link}) ({status})."
        if entry.get("kind") == "same-as":
            line = f"**Sources:** same method as `{entry.get('of')}` ({status})."
        parts[i] = "\n".join([*body, "", line]) + "\n\n"
    return "".join(parts)


def rewrite_readme(reg: Register, text: str) -> str:
    """Give README.md with the one Bibliography line under the Sources heading."""
    total, done, gaps = counts(reg)
    line = (
        f"**Bibliography:** {done} of {total} public functions have a complete source or "
        f"derivation and {gaps} are listed as gaps. "
        f"See [the bibliography]({BASE}docs/pages/bibliography.md)."
    )
    lines = text.splitlines()
    old = [i for i, x in enumerate(lines) if x.startswith("**Bibliography:**")]
    if old:
        del lines[old[0] - 1 : old[0] + 1]
    at = lines.index("## Sources")
    lines[at + 1 : at + 1] = ["", line]
    return "\n".join(lines) + "\n"


def generated(reg: Register) -> dict[Path, str]:
    """Give the text of each file that --write makes."""
    root = reg.root
    out = {
        root / "docs/bibliography/works.bib": render_bib(reg),
        root / "docs/pages/bibliography.md": render_page(reg),
    }
    for path in reg.files:
        out[path] = rewrite_rust(reg, path)
    page = root / "docs/pages/functions.md"
    if page.is_file():
        out[page] = rewrite_functions_page(reg, page.read_text(encoding="utf-8"))
    readme = root / "README.md"
    if readme.is_file() and "## Sources" in readme.read_text(encoding="utf-8").splitlines():
        out[readme] = rewrite_readme(reg, readme.read_text(encoding="utf-8"))
    return out


def run_check(root: Path) -> list[str]:
    """Run every check and give the list of faults."""
    reg = Register(root)
    errors = check_entries(reg) + check_gaps(reg) + check_specs(reg)
    for path, text in generated(reg).items():
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(
                f"{path.relative_to(root)}: out of date; "
                "run python3 -I tools/bibliography.py --write"
            )
    return errors


def main(argv: list[str]) -> int:
    """Run the command line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    args = parser.parse_args(argv)
    if args.write:
        for path, text in generated(Register(args.root)).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return 0
    errors = run_check(args.root)
    for error in errors:
        print(f"bibliography: {error}")
    if not errors:
        print("bibliography: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
