"""Gate check of the action pins in .github/workflows/*.yml (standard library only).

Run: python3 -I tools/check_action_pins.py [--self-test]
Every uses: owner/repo@<ref> line must pin a 40-character lowercase hex commit.
The known bad pin, pypa/gh-action-pypi-publish at aef6c9b6, does not exist
upstream and is refused by name. The check makes no network call.
"""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"
BAD_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"uses:\s*([^\s@#]+)@(\S+)")
SHA = re.compile(r"^[0-9a-f]{40}$")


def faults_in(name: str, text: str) -> list[str]:
    """Return one fault line per bad pin or malformed sha in a workflow text."""
    faults = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PIN in line:
            faults.append(f"{name}:{number}: pins the nonexistent commit {BAD_PIN}")
            continue
        match = USES.search(line)
        if match is None:
            continue
        action, ref = match.group(1), match.group(2)
        if not SHA.match(ref):
            faults.append(f"{name}:{number}: {action} is pinned to {ref!r}, not a 40-hex sha")
    return faults


def self_test() -> int:
    """Check the bad pin, a short sha and a correct file; return the exit code."""
    good = (
        "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
        " # v1.14.3\n"
    )
    cases = [
        ("bad pin", "      - uses: " + BAD_PIN + " # v1.14.3\n", True),
        ("short sha", "      - uses: actions/checkout@11bd719 # v4\n", True),
        ("correct file", good, False),
    ]
    failures = []
    with tempfile.TemporaryDirectory() as tmp:
        for label, text, expect_fault in cases:
            path = Path(tmp) / "case.yml"
            path.write_text(text, encoding="utf-8")
            found = faults_in(path.name, path.read_text(encoding="utf-8"))
            if bool(found) != expect_fault:
                failures.append(f"self-test {label}: expected fault={expect_fault}, got {found}")
    for failure in failures:
        print(f"check_action_pins: {failure}", file=sys.stderr)
    if failures:
        return 1
    print("check_action_pins: self-test ok (3 cases)")
    return 0


def main() -> int:
    """Check every workflow file and return the exit code."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    faults = []
    for path in sorted(WORKFLOWS.glob("*.yml")):
        rel = path.relative_to(ROOT).as_posix()
        faults.extend(faults_in(rel, path.read_text(encoding="utf-8")))
    for fault in faults:
        print(f"check_action_pins: {fault}", file=sys.stderr)
    if faults:
        return 1
    print("check_action_pins: all action pins are 40-hex commits")
    return 0


if __name__ == "__main__":
    sys.exit(main())
