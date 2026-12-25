"""Gate check of .github/workflows/wheels.yml (standard library only).

Run: python3 -I tools/check_wheels_workflow.py [--self-test]
The workflow must start on a tag py-v* (and workflow_dispatch), never on a tag v*. The job
publish needs every build job (a job whose artifacts are all named extra- is not a build job), runs only on a py-v tag, uses the environment pypi with the
pyrmathphysstats url, checks the version against the tag, and is the only job with id-token. Every
uses: line is pinned to a 40-hex commit with a version comment.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORKFLOW = ROOT / ".github" / "workflows" / "wheels.yml"
PIN = re.compile(r"^[ \t]*(- )?uses: [^\s@]+@[0-9a-f]{40} # \S")
JOB = re.compile(r"^  [A-Za-z0-9_-]+:\s*$")
NEEDS = re.compile(r"^    needs:\s*(.+)$", re.MULTILINE)
# GitHub has retired these runner labels: a job on them never starts.
ARTIFACT = re.compile(r"uses: actions/upload-artifact@\S+[^\n]*\n\s+with:\n\s+name: (\S+)")
RETIRED = re.compile(r"macos-1[34](?![0-9])")


def split_jobs(lines: list[str], start: int) -> dict[str, str]:
    """Return the text of each job under the jobs: line at index start."""
    starts = [i for i in range(start + 1, len(lines)) if JOB.match(lines[i])]
    ends = [*starts[1:], len(lines)]
    return {
        lines[s].strip().rstrip(":"): "\n".join(lines[s:e])
        for s, e in zip(starts, ends, strict=True)
    }


def extra_only(body: str) -> bool:
    """Return True for a job that uploads artifacts and names every one of them extra-*."""
    names = ARTIFACT.findall(body)
    return bool(names) and all(name.startswith("extra-") for name in names)


def trigger_faults(lines: list[str]) -> list[str]:
    """Return the faults of the on: section."""
    top = [i for i, line in enumerate(lines) if line and not line.startswith((" ", "#"))]
    ends = [*top[1:], len(lines)]
    sections = {
        lines[s].split(":", 1)[0]: "\n".join(lines[s + 1 : e])
        for s, e in zip(top, ends, strict=True)
    }
    trigger = sections.get("on", "")
    faults = []
    tags = re.findall(r'^\s+- "?([^"\n]+?)"?\s*$', trigger, re.MULTILINE)
    if tags != ["py-v*"]:
        faults.append(f"tag trigger must be exactly py-v*, found {tags}")
    if re.search(r"^  workflow_dispatch:", trigger, re.MULTILINE) is None:
        faults.append("workflow_dispatch trigger is missing")
    if re.search(r"(?<![\w-])v\*", trigger) is not None:
        faults.append("a v* tag trigger is still present")
    return faults


def publish_faults(publish: str) -> list[str]:
    """Return the faults of the publish job text."""
    faults = []
    checks = [
        ("refs/tags/py-v", "publish must run only on a py-v tag"),
        (
            "url: https://pypi.org/p/pyrmathphysstats",
            "publish environment url must name pyrmathphysstats",
        ),
        ("pattern: wheels-*", "publish must download the artifacts wheels-*"),
        ("pypa/gh-action-pypi-publish@", "publish must use pypa/gh-action-pypi-publish"),
        ("packages-dir: dist", "publish must use packages-dir: dist"),
        (
            "pyrmathphysstats-*",
            "publish must check that every file in dist starts with pyrmathphysstats-",
        ),
        ("python/pyproject.toml", "publish must check the version of python/pyproject.toml"),
        ("py-v", "publish must compare the version with the py-v tag"),
    ]
    faults.extend(message for needle, message in checks if needle not in publish)
    if re.search(r"^      name: pypi\s*$", publish, re.MULTILINE) is None:
        faults.append("publish environment must be pypi")
    if re.search(r"^      id-token: write\s*$", publish, re.MULTILINE) is None:
        faults.append("publish must have id-token: write")
    return faults


def retired_runner_faults(name: str, text: str) -> list[str]:
    """Return a fault for each line of a workflow file that names a retired macOS runner."""
    return [
        f"{name}: line {number} names a retired runner: {line.strip()}"
        for number, line in enumerate(text.splitlines(), start=1)
        if RETIRED.search(line)
    ]


def check(text: str) -> list[str]:
    """Return every fault of the workflow text."""
    lines = text.splitlines()
    if "jobs:" not in lines:
        return ["no jobs: section"]
    faults = trigger_faults(lines)
    jobs_at = lines.index("jobs:")
    jobs = split_jobs(lines, jobs_at)
    # A job whose artifacts are all named extra-* is not published, so publish need not wait for it.
    build = [name for name, body in jobs.items() if name != "publish" and not extra_only(body)]
    if "publish" not in jobs:
        return [*faults, "job publish is missing"]
    if not build:
        faults.append("no build job")
    needs = NEEDS.search(jobs["publish"])
    named = re.findall(r"[\w-]+", needs.group(1)) if needs else []
    if any(name not in named for name in build):
        faults.append("publish must need every build job")
    faults.extend(publish_faults(jobs["publish"]))
    faults.extend(
        f"job {name} must not have id-token"
        for name, body in jobs.items()
        if name != "publish" and "id-token" in body
    )
    if "id-token" in "\n".join(lines[:jobs_at]):
        faults.append("top-level permissions must not have id-token")
    faults.extend(
        f"action is not pinned by a 40-hex commit with a version comment: {line.strip()}"
        for line in lines
        if re.match(r"^\s*(- )?uses:", line) and not PIN.match(line)
    )
    return faults


def self_test(text: str) -> list[str]:
    """Return the faults of the self-test: the real file passes, each broken copy fails."""
    errors = [f"real workflow: {f}" for f in check(text)]
    start = text.index("\n  publish:")
    broken = {
        "missing publish job": text[:start] + "\n",
        "unpinned action": text.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
            "actions/checkout@v4",
            1,
        ),
        "v* tag trigger": text.replace('- "py-v*"', '- "py-v*"\n      - "v*"', 1),
        "id-token on build job": text.replace(
            "jobs:\n  wheels:", "jobs:\n  wheels:\n    permissions:\n      id-token: write", 1
        ),
        "no version check": text.replace("python/pyproject.toml", "x.toml"),
        "extra job without extra- artifact": text.replace("name: extra-sdist", "name: sdist", 1),
        "publish without needs": text.replace("needs: wheels", "needs: []", 1),
    }
    errors.extend(
        f"self-test: {name} was not detected" for name, bad in broken.items() if not check(bad)
    )
    if not retired_runner_faults("copy", text + "\n# runs-on: macos-14\n"):
        errors.append("self-test: retired runner macos-14 was not detected")
    if retired_runner_faults("copy", text.replace("macos-15-intel", "macos-15-x", 1)):
        errors.append("self-test: a current runner name was reported as retired")
    return errors


def workflow_faults() -> list[str]:
    """Return the faults of every workflow file under .github/workflows/."""
    faults = []
    for path in sorted((ROOT / ".github" / "workflows").glob("*.yml")):
        name = path.relative_to(ROOT).as_posix()
        faults.extend(retired_runner_faults(name, path.read_text(encoding="utf-8")))
    return faults


def main() -> int:
    """Run the check, or the self-test with --self-test."""
    text = WORKFLOW.read_text(encoding="utf-8")
    faults = self_test(text) if "--self-test" in sys.argv else check(text)
    faults = [f"wheels.yml: {fault}" for fault in faults] + workflow_faults()
    for fault in faults:
        print(f"gate: ERROR: {fault}", file=sys.stderr)
    if not faults:
        print("wheels.yml: publish job on py-v tags, trusted publishing, pinned actions")
        print("workflows: no retired macOS runner names")
    return 1 if faults else 0


if __name__ == "__main__":
    raise SystemExit(main())
