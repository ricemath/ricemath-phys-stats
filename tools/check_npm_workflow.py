"""Gate check of .github/workflows/npm.yml (standard library only).

Run: python3 -I tools/check_npm_workflow.py [PATH] [--self-test]
The workflow starts on a tag npm-v* and on workflow_dispatch. Every npm publish line without
--dry-run must sit in a job that runs only on a tag npm-v*, and that job must use the environment
npm. The workflow must check the tag against wasm/js/package.json. A manual run runs
npm publish --dry-run. Every uses: line is pinned to a 40-hex commit with a version comment.
Each fault is printed with its file and line.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORKFLOW = ROOT / ".github" / "workflows" / "npm.yml"
PIN = re.compile(r"@[0-9a-f]{40}\s+# \S")
TAG_ONLY = "github.ref_type == 'tag'"

GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm install -g npm@11.5.1
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        env:
          GITHUB_REF_NAME: ${{ github.ref_name }}
        run: |
          expected="npm-v$(node -p "require('./wasm/js/package.json').version")"
          test "$GITHUB_REF_NAME" = "$expected"
      - name: Dry run of the publish
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm install -g npm@11.5.1
      - working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def job_owners(lines: list[str]) -> tuple[list[str | None], dict[str, list[int]]]:
    """Map each line index to its job name, and each job name to its line indexes."""
    owner: list[str | None] = [None] * len(lines)
    jobs: dict[str, list[int]] = {}
    in_jobs = False
    current = None
    for i, line in enumerate(lines):
        if re.match(r"^\S", line):
            in_jobs = line.startswith("jobs:")
            current = None
            continue
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line) if in_jobs else None
        if match:
            current = match.group(1)
            jobs[current] = []
        if current is not None:
            owner[i] = current
            jobs[current].append(i)
    return owner, jobs


def job_field(lines: list[str], indexes: list[int], key: str) -> str | None:
    """Return the value of a key at job level (four spaces), or None."""
    for i in indexes:
        match = re.match(rf"^    {key}:\s*(.*?)\s*$", lines[i])
        if match:
            return match.group(1)
    return None


def check_triggers(lines: list[str]) -> list[tuple[int, str]]:
    """Check the tag trigger and the manual trigger."""
    faults: list[tuple[int, str]] = []
    tag_lines = [i for i, line in enumerate(lines) if re.match(r"^    tags:", line)]
    tags = None
    if tag_lines:
        match = re.search(r"tags:\s*\[([^\]]*)\]", lines[tag_lines[0]])
        if match:
            tags = [item.strip().strip("'\"") for item in match.group(1).split(",")]
    if tags != ["npm-v*"]:
        line = tag_lines[0] + 1 if tag_lines else 0
        faults.append((line, f"tag trigger must be exactly ['npm-v*'], found {tags}"))
    if not any(re.match(r"^  workflow_dispatch:", line) for line in lines):
        faults.append((0, "workflow_dispatch trigger is missing"))
    return faults


def check_publish_lines(lines: list[str]) -> list[tuple[int, str]]:
    """Check every npm publish line that is not a dry run."""
    faults: list[tuple[int, str]] = []
    owner, jobs = job_owners(lines)
    for i, line in enumerate(lines):
        if line.lstrip().startswith("#") or not re.search(r"\bnpm publish\b", line):
            continue
        if "--dry-run" in line:
            continue
        job = owner[i]
        if job is None:
            faults.append((i + 1, "npm publish without --dry-run is outside any job"))
            continue
        job_if = job_field(lines, jobs[job], "if") or ""
        if TAG_ONLY not in job_if or "npm-v" not in job_if:
            faults.append((i + 1, (f"npm publish without --dry-run in job {job} can run on "
                                   "workflow_dispatch: its if: must require a tag npm-v*")))
        if job_field(lines, jobs[job], "environment") != "npm":
            faults.append((i + 1, f"publish job {job} has no environment: npm"))
    return faults


def check_tag_and_dry_run(lines: list[str]) -> list[tuple[int, str]]:
    """Check the manual dry run and the tag/version check."""
    faults: list[tuple[int, str]] = []
    if not any("npm publish --dry-run --access public" in line for line in lines):
        faults.append((0, "a manual run must run npm publish --dry-run --access public"))
    has_tag_check = any("npm-v" in line for line in lines)
    has_version_source = any("wasm/js/package.json" in line for line in lines)
    if not (has_tag_check and has_version_source):
        faults.append((0, ("tag/version check missing: the tag must equal npm-v + the version "
                           "of wasm/js/package.json")))
    return faults


def check_pins_and_npm_version(lines: list[str]) -> list[tuple[int, str]]:
    """Check that every action is pinned and that npm is an exact 11.x, 11.5.1 or later."""
    faults: list[tuple[int, str]] = []
    for i, line in enumerate(lines):
        if re.match(r"^\s*(- )?uses:", line) and not PIN.search(line):
            faults.append((i + 1, ("action must be pinned by a 40-character commit sha "
                                   "with a version comment")))
    found = 0
    for i, line in enumerate(lines):
        match = re.search(r"npm install -g npm@(\S+)", line)
        if not match:
            continue
        found += 1
        version = re.fullmatch(r"11\.(\d+)\.(\d+)", match.group(1))
        too_old = version is None or (int(version.group(1)), int(version.group(2))) < (5, 1)
        if too_old:
            faults.append((i + 1, ("npm version must be an exact 11.x, 11.5.1 or later, "
                                   f"found {match.group(1)}")))
    if found == 0:
        faults.append((0, "npm version is not installed"))
    return faults


def check(text: str) -> list[tuple[int, str]]:
    """Return (line, message) faults. Line 0 means the whole file."""
    lines = text.splitlines()
    return (check_triggers(lines) + check_publish_lines(lines)
            + check_tag_and_dry_run(lines) + check_pins_and_npm_version(lines))


def self_test() -> int:
    """Check the good text and one bad text per rule. Return the exit code."""
    cases = [
        ("good", GOOD, None),
        ("publish on dispatch",
         GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')",
                      "    if: always()"), "can run on workflow_dispatch"),
        ("publish without environment",
         GOOD.replace("    environment: npm\n", ""), "has no environment: npm"),
        ("tag pattern",
         GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag trigger must be exactly"),
        ("tag check missing",
         GOOD.replace("require('./wasm/js/package.json')", "require('./wasm/js/other.json')"),
         "tag/version check missing"),
        ("unpinned action",
         GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                      "actions/checkout@v4"), "40-character commit sha"),
        ("npm version",
         GOOD.replace("npm@11.5.1", "npm@11", 1), "npm version must be"),
    ]
    failed = 0
    for name, text, expected in cases:
        faults = check(text)
        ok = not faults if expected is None else any(expected in message for _, message in faults)
        if not ok:
            failed += 1
            print(f"self-test FAILED: {name}: {faults}", file=sys.stderr)
    if failed:
        return 1
    print(f"self-test ok: {len(cases)} cases")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one workflow file."""
    if "--self-test" in argv:
        return self_test()
    paths = [arg for arg in argv if not arg.startswith("--")]
    path = Path(paths[0]) if paths else WORKFLOW
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        print(f"{path}: cannot read: {error}", file=sys.stderr)
        return 1
    faults = check(text)
    for line, message in faults:
        where = f"{path}:{line}" if line else str(path)
        print(f"{where}: {message}", file=sys.stderr)
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
