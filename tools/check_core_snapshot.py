"""Check the vendored copy of ricemath-core against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file. A missing, extra,
changed or linked file fails and the file is named. Standard library only.
"""

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_listed(snap: Path) -> dict[str, str]:
    """Return the path -> sha256 map of the `file` lines of a SNAPSHOT."""
    listed: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    return listed


def check_listed(folder: Path, listed: dict[str, str]) -> list[str]:
    """Report each listed file that is missing, linked or changed."""
    problems = []
    for rel, digest in sorted(listed.items()):
        path = folder / rel
        if path.is_symlink():
            problems.append(f"{rel}: is a link")
        elif not path.is_file():
            problems.append(f"{rel}: missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed")
    return problems


def check(folder: Path) -> list[str]:
    """Return the list of problems (empty when the folder matches SNAPSHOT)."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file():
        return [f"{snap}: missing"]
    listed = read_listed(snap)
    problems = check_listed(folder, listed)
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if rel in listed or rel == "SNAPSHOT":
            continue
        if full.is_symlink():
            problems.append(f"{rel}: is a link")
        elif full.is_file():
            problems.append(f"{rel}: extra")
    return problems


def mutate(folder: Path, kind: str) -> str:
    """Break a fresh copy in one way and return the file name that must be named."""
    if kind == "changed":
        with (folder / "src" / "measured.rs").open("ab") as fh:
            fh.write(b" ")
        return "src/measured.rs"
    if kind == "missing":
        (folder / "src" / "dual.rs").unlink()
        return "src/dual.rs"
    if kind == "extra":
        (folder / "src" / "extra.rs").write_text("//\n", encoding="utf-8")
        return "src/extra.rs"
    (folder / "NOTICE").unlink()
    (folder / "NOTICE").symlink_to("README.md")
    return "NOTICE"


def self_test() -> str | None:
    """Break copies below target/ in four ways; each must fail and name the file."""
    work = ROOT / "target" / "core_snapshot_selftest"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    try:
        for kind in ("clean", "changed", "missing", "extra", "link"):
            dest = work / "copy"
            shutil.rmtree(dest, ignore_errors=True)
            shutil.copytree(DEFAULT, dest)
            name = None if kind == "clean" else mutate(dest, kind)
            problems = check(dest)
            if name is None and problems:
                return "clean copy failed"
            if name is not None and not any(p.startswith(f"{name}:") for p in problems):
                return f"{kind} file not named"
        return None
    finally:
        shutil.rmtree(work, ignore_errors=True)


def main(argv: list[str]) -> int:
    """Run the check or the self-test; return the exit code."""
    if argv[1:] == ["--self-test"]:
        error = self_test()
        if error:
            print(f"check_core_snapshot: self-test FAILED: {error}")
            return 1
        print("check_core_snapshot: self-test ok")
        return 0
    folder = Path(argv[1]) if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}")
    if problems:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
