// Copyright 2026 Kevin J. Rice
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = fileURLToPath(new URL("../", import.meta.url));

function check(args) {
  const result = spawnSync("python3", args, {
    cwd: root,
    env: { ...process.env, PYTHONPATH: `${root}python`, PYTHONDONTWRITEBYTECODE: "1" },
    encoding: "utf8",
    timeout: 10000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
}

test("a missing function, wrong example, and failed search are detected", () => {
  check(["tools/check_assistant.py", "pyrmathphysstats", "--self-test"]);
});

test("every original question finds its function and every live example matches", () => {
  check(["tools/check_assistant.py", "pyrmathphysstats"]);
});

test("the package resource opens with importlib.resources and equals the documentation", () => {
  check([
    "-c",
    "import runpy; runpy.run_path('python/tests/test_assistant.py')['test_package_assistant_resource']()",
  ]);
});
