"""List C-header functions with a _u or _propagate form that have no Ada form.

Usage: ada_uncertain_missing.py HEADER_DIR ADA_DIR

Reads every *.h file of HEADER_DIR at run time. A function counts when the
header declares rm_phys_stats_<name>_u( or rm_phys_stats_<name>_propagate(
(or the _f32 form of them; the f32 form counts with its f64 form). An Ada
form is a function declared in an *.ads file whose name contains
"uncertain" under ADA_DIR. Prints the missing names, sorted, one per line.
Nothing is stored in a file.
"""
import pathlib
import re
import sys

C_FORM = re.compile(r"\brm_phys_stats_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\s*\(")
ADA_FUNC = re.compile(r"^\s*function\s+([A-Za-z0-9_]+)", re.IGNORECASE | re.MULTILINE)


def header_names(header_dir: str) -> set[str]:
    """Names with a _u or _propagate form in the headers."""
    names = set()
    for path in pathlib.Path(header_dir).rglob("*.h"):
        names.update(C_FORM.findall(path.read_text(encoding="utf-8")))
    return names


def ada_names(ada_dir: str) -> set[str]:
    """Lower-case function names of the Ada uncertain package specifications."""
    names = set()
    for path in pathlib.Path(ada_dir).rglob("*.ads"):
        if "uncertain" in path.name.lower():
            names.update(n.lower() for n in ADA_FUNC.findall(path.read_text(encoding="utf-8")))
    return names


def missing(header_dir: str, ada_dir: str) -> list[str]:
    """Sorted names present in the headers and absent in Ada."""
    return sorted(header_names(header_dir) - ada_names(ada_dir))


def main(argv: list[str]) -> int:
    """Print the missing names."""
    if len(argv) != 3:
        sys.stderr.write(__doc__ or "")
        return 2
    for name in missing(argv[1], argv[2]):
        print(name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
