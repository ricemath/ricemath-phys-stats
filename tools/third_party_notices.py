"""Write the licence texts of the compiled-in crates into NOTICE.

A wheel, an npm package and a C archive contain machine code of other crates. Their licences ask
that the copyright notice goes with each copy. --write writes NOTICE; --check fails when it is old.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "==== Licence texts of the code that compiled packages contain ===="
STD = """Rust standard library (https://github.com/rust-lang/rust), MIT OR Apache-2.0
Copyright (c) The Rust Project Contributors
The permission notice is the MIT text of LICENSE-MIT."""


def tree(folder: Path) -> set[tuple[str, str]]:
    """Return normal non-proc-macro crates selected by Cargo for this workspace."""
    text = subprocess.run(
        [
            "/usr/bin/env",
            "cargo",
            "tree",
            "--workspace",
            "--edges=normal,no-proc-macro",
            "--prefix=none",
            "--locked",
            "--offline",
        ],
        cwd=folder,
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    return {tuple(line.split()[:2]) for line in text.splitlines() if line.strip()}


def metadata(folder: Path) -> dict:
    """Return Cargo metadata for the workspace or manifest rooted at folder."""
    text = subprocess.run(
        ["/usr/bin/env", "cargo", "metadata", "--format-version=1", "--locked", "--offline"],
        cwd=folder,
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    return json.loads(text)


def compiled_crates() -> dict[tuple[str, str], tuple[str, Path]]:
    """Return third-party packages in each locked build's resolved dependency closure."""
    found = {}
    locks = sorted(
        p
        for pattern in ("Cargo.lock", "*/Cargo.lock", "*/*/Cargo.lock")
        for p in ROOT.glob(pattern)
        if p.with_name("Cargo.toml").is_file()
    )
    for lock in locks:
        data = metadata(lock.parent)
        used = tree(lock.parent)
        for package in data["packages"]:
            own = package["source"] is None or package["name"].startswith("ricemath")
            if not own and (package["name"], "v" + package["version"]) in used:
                key = (package["name"], package["version"])
                folder = Path(package["manifest_path"]).parent
                found[key] = (package["license"] or "see the text", folder)
    return found


def licence_text(folder: Path) -> str:
    """Return the MIT text of a crate when it has one, or all its licence files."""
    names = ("LICEN", "COPY", "NOTICE")
    files = sorted(p for p in folder.iterdir() if p.is_file() and p.name.upper().startswith(names))
    if not files:
        message = f"third_party_notices: {folder.name} has no licence file; add its text by hand"
        raise SystemExit(message)
    chosen = [p for p in files if "MIT" in p.name.upper()] or files
    return "\n\n".join(p.read_text(encoding="utf-8").strip() for p in chosen)


def notice() -> str:
    """Return NOTICE with a new last section."""
    head = (ROOT / "NOTICE").read_text(encoding="utf-8").split(MARK)[0].rstrip()
    parts = [MARK, STD]
    for (name, version), (licence, folder) in sorted(compiled_crates().items()):
        parts.append(f"---- {name} {version} ({licence}) ----\n\n{licence_text(folder)}")
    lines = "\n\n".join([head, *parts]).splitlines()
    return "\n".join(line.rstrip() for line in lines) + "\n"


def main() -> int:
    """Write or check NOTICE."""
    path, new = ROOT / "NOTICE", notice()
    if "--write" in sys.argv:
        path.write_text(new, encoding="utf-8")
    elif path.read_text(encoding="utf-8") != new:
        print("NOTICE is old; run python3 -I tools/third_party_notices.py --write")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
