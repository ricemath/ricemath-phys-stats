"""List C-header functions with a _u or _propagate form that have no COBOL -U form.

Usage: cobol_uncertain_missing.py HEADER_DIR COBOL_DIR [--all]

Reads every *.h file of HEADER_DIR at run time. A function counts when the header declares
rm_phys_stats_<name>_u( or rm_phys_stats_<name>_propagate( (the _f32 form counts with its f64
form). A COBOL form is a CALL "rm_phys_stats_<name>_propagate" in a *.cpy file under COBOL_DIR.
Prints the missing names in header order, or every header name with --all. Nothing is stored.
"""
import pathlib
import re
import sys

C_FORM = re.compile(r"\brm_phys_stats_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)\s*\(")
COBOL_CALL = re.compile(r'CALL\s+"rm_phys_stats_([a-z0-9_]+?)(?:_f32)?_propagate"')


def header_names(header_dir: str) -> list[str]:
    """Names with a _u or _propagate form, in header order, each once."""
    names: list[str] = []
    for path in sorted(pathlib.Path(header_dir).rglob("*.h")):
        for name in C_FORM.findall(path.read_text(encoding="utf-8")):
            if name not in names:
                names.append(name)
    return names


def cobol_names(cobol_dir: str) -> set[str]:
    """Names called through a propagate form in the COBOL copybooks."""
    names: set[str] = set()
    for path in pathlib.Path(cobol_dir).rglob("*.cpy"):
        names.update(COBOL_CALL.findall(path.read_text(encoding="utf-8")))
    return names


def missing(header_dir: str, cobol_dir: str) -> list[str]:
    """Header names absent in COBOL, in header order."""
    have = cobol_names(cobol_dir)
    return [n for n in header_names(header_dir) if n not in have]


def main(argv: list[str]) -> int:
    """Print the missing names, or all names."""
    args = [a for a in argv[1:] if a != "--all"]
    if len(args) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    names = header_names(args[0]) if "--all" in argv else missing(args[0], args[1])
    for name in names:
        print(name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
