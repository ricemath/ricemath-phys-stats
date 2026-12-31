"""Check and join the per-module number-form inventories.

Usage (always with ``python3 -I tools/gen_number_forms.py``)::

  --write MODULE...     write the files of these modules
  --check [--complete]  compare the files with the code
  --join                write docs/number-forms.tsv from the lists

Module inventories are tab-separated files in ``docs/number-forms``.  The
formula, example, and reason columns are maintained by a person; generated
source files are never edited by hand.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = (
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
)
HEAD = "\t".join(COLUMNS) + "\n"
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)(?:<[^ (]*>)?\(", re.MULTILINE)


def modules() -> list[str]:
    """Return source modules that define public functions."""
    source = ROOT / "src"
    return [
        path.relative_to(source).with_suffix("").as_posix()
        for path in sorted(source.rglob("*.rs"))
        if path.parent.name != "generated"
        and path.relative_to(source).as_posix() not in {"lib.rs", "number.rs"}
        and FUNCTION.search(
            path.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
        )
    ]


def listed() -> list[str]:
    """Return modules with an inventory file."""
    if not LISTS.is_dir():
        return []
    return sorted(
        path.relative_to(LISTS).with_suffix("").as_posix()
        for path in LISTS.rglob("*.tsv")
    )


def joined(names: list[str]) -> str:
    """Build the aggregate inventory."""
    output = "module\t" + HEAD
    for name in names:
        path = LISTS / f"{name}.tsv"
        for line in path.read_text(encoding="utf-8").splitlines()[1:]:
            if not line.startswith("#"):
                output += f"{name}\t{line}\n"
    return output


def check(*, complete: bool) -> None:
    """Validate inventories and any generated artifacts they describe."""
    names = listed()
    absent = sorted(set(modules()) - set(names))
    errors = (
        [
            f"{name}: no docs/number-forms/{name}.tsv; run --write {name}"
            for name in absent
        ]
        if complete
        else []
    )
    for name in names:
        path = LISTS / f"{name}.tsv"
        lines = path.read_text(encoding="utf-8").splitlines()
        if not lines or lines[0] != HEAD.rstrip("\n"):
            errors.append(f"{path.relative_to(ROOT)}: invalid header")
            continue
        for line_number, line in enumerate(lines[1:], 2):
            if line.startswith("#"):
                continue
            cells = line.split("\t")
            if len(cells) != len(COLUMNS):
                errors.append(
                    f"{path.relative_to(ROOT)}:{line_number}: expected {len(COLUMNS)} columns"
                )
            elif "?" in cells:
                errors.append(f"{path.relative_to(ROOT)}: {cells[0]}: replace the `?`")
    if JOINED.is_file():
        current = JOINED.read_text(encoding="utf-8").splitlines()
        used = {line.split("\t", 1)[0] for line in current[1:] if "\t" in line}
        included = [name for name in names if name in used]
        expected = joined(included).splitlines()
        if current != expected:
            errors.append(
                "docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join"
            )
    if errors:
        sys.exit("\n".join(errors))
    print(
        f"number forms: ok, {len(names)} modules; without a list: {' '.join(absent) or 'none'}"
    )


def write(names: list[str]) -> None:
    """Create inventory headers for explicitly requested modules."""
    for name in names:
        path = LISTS / f"{name}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        if not path.exists():
            path.write_text(HEAD, encoding="utf-8")


def main() -> None:
    """Run the requested operation."""
    args = sys.argv[1:]
    if args and args[0] == "--write" and len(args) > 1:
        write(args[1:])
    elif args == ["--join"]:
        JOINED.write_text(
            joined([name for name in modules() if (LISTS / f"{name}.tsv").is_file()]),
            encoding="utf-8",
        )
    elif args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
