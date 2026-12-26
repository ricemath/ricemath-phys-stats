#!/usr/bin/env python3
"""Check the vendored copy of ricemath-core against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file. A missing, extra,
changed or linked file fails and the file is named. Python standard library only.
"""
import hashlib
import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def check(folder):
    """Return the list of problems (empty when the folder matches SNAPSHOT)."""
    problems = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap):
        return [f"{snap}: missing"]
    listed = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if len(parts) == 3 and parts[0] == "file":
                listed[parts[2]] = parts[1]
    for rel, digest in sorted(listed.items()):
        path = os.path.join(folder, rel)
        if os.path.islink(path):
            problems.append(f"{rel}: is a link")
        elif not os.path.isfile(path):
            problems.append(f"{rel}: missing")
        else:
            with open(path, "rb") as fh:
                if hashlib.sha256(fh.read()).hexdigest() != digest:
                    problems.append(f"{rel}: changed")
    for base, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(base, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                if rel not in listed:
                    problems.append(f"{rel}: is a link")
            elif os.path.isfile(full) and rel != "SNAPSHOT" and rel not in listed:
                problems.append(f"{rel}: extra")
    return problems


def self_test():
    """Change, remove, add and link a file in copies below target/; each must fail."""
    work = os.path.join(ROOT, "target", "core_snapshot_selftest")
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    try:
        def fresh():
            dest = os.path.join(work, "copy")
            shutil.rmtree(dest, ignore_errors=True)
            shutil.copytree(DEFAULT, dest)
            return dest

        if check(fresh()):
            return "clean copy failed"
        d = fresh()
        with open(os.path.join(d, "src", "measured.rs"), "ab") as fh:
            fh.write(b" ")
        if not any("src/measured.rs" in p and "changed" in p for p in check(d)):
            return "changed byte not named"
        d = fresh()
        os.remove(os.path.join(d, "src", "dual.rs"))
        if not any("src/dual.rs" in p for p in check(d)):
            return "missing file not named"
        d = fresh()
        with open(os.path.join(d, "src", "extra.rs"), "w", encoding="utf-8") as fh:
            fh.write("//\n")
        if not any("src/extra.rs" in p for p in check(d)):
            return "extra file not named"
        d = fresh()
        os.remove(os.path.join(d, "NOTICE"))
        os.symlink("README.md", os.path.join(d, "NOTICE"))
        if not any("NOTICE" in p and "link" in p for p in check(d)):
            return "linked file not named"
        return None
    finally:
        shutil.rmtree(work, ignore_errors=True)


def main(argv):
    if argv[1:] == ["--self-test"]:
        error = self_test()
        if error:
            print(f"check_core_snapshot: self-test FAILED: {error}")
            return 1
        print("check_core_snapshot: self-test ok")
        return 0
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}")
    if problems:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
